//! Serves the web page and relays messages between browsers and the hub.
//! Double-click it: the game opens in your browser, friends use the link.
use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, ConnectInfo, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use magouilles_core::hub::{Hub, VERSION};
use futures_util::{SinkExt, StreamExt};
use std::{
    collections::HashMap,
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::mpsc;

struct App {
    hub: Hub,
    peers: HashMap<u64, mpsc::Sender<String>>,
    count: u64,
    files: HashMap<String, String>, // games of today and their file
}
type Shared = Arc<Mutex<App>>;

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64
}

impl App {
    fn deliver(&mut self) {
        for (conn, text) in std::mem::take(&mut self.hub.out) {
            if let Some(tx) = self.peers.get(&conn) {
                // A peer too slow to read is dropped; the page reconnects by itself.
                if tx.try_send(text).is_err() {
                    self.peers.remove(&conn);
                }
            }
        }
    }
}

/// Links to this computer on its local networks, Wi-Fi and cable, the most likely first.
fn lan(port: u16) -> Vec<String> {
    // The address used to go out (nothing is sent).
    let main = std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| s.connect("192.0.2.1:80").and_then(|_| s.local_addr()))
        .map(|a| a.ip());
    let mut list: Vec<std::net::IpAddr> = main.into_iter().filter(|ip| !ip.is_loopback()).collect();
    for i in if_addrs::get_if_addrs().unwrap_or_default() {
        // Skip the networks that only exist inside this computer.
        let name = i.name.to_lowercase();
        let inside = ["docker", "veth", "br-", "virbr", "vethernet", "vmware", "vmnet", "virtualbox", "vboxnet", "wsl"];
        if let std::net::IpAddr::V4(ip) = i.ip() {
            if ip.is_private() && !list.contains(&ip.into()) && !inside.iter().any(|x| name.contains(x)) {
                list.push(ip.into());
            }
        }
    }
    list.iter().map(|ip| format!("http://{ip}:{port}")).collect()
}

/// The games played are kept in a folder next to the program, one file each.
fn folder() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default().join("Magouilles-parties")
}
/// File names, the last game first: 0012_Port-Clair_cf5fe02.json
fn games() -> Vec<String> {
    let mut l: Vec<String> = std::fs::read_dir(folder()).into_iter().flatten().flatten()
        .filter_map(|f| f.file_name().into_string().ok()).filter(|n| n.ends_with(".json") && n[..n.len() - 5].split('_').count() == 3).collect();
    l.sort_by_key(|n| std::cmp::Reverse(n.split('_').next().and_then(|x| x.parse::<u32>().ok())));
    l
}
impl App {
    /// Write the games that have moved. A week that cannot be written changes nothing for the players.
    fn save(&mut self) {
        for (key, city, text) in self.hub.logs.iter_mut().flat_map(std::mem::take) {
            let name = self.files.entry(key).or_insert_with(|| {
                let last = games().first().and_then(|n| n.split('_').next()?.parse::<u32>().ok()).unwrap_or(0);
                format!("{:04}_{}_{}.json", last + 1, city.replace([' ', '_'], "-"), VERSION.split(' ').last().unwrap_or(""))
            });
            let _ = std::fs::create_dir_all(folder()).and_then(|_| std::fs::write(folder().join(name), text));
        }
    }
}
/// Only for the computer that hosts: a log tells every secret.
async fn list(ConnectInfo(from): ConnectInfo<SocketAddr>) -> Response {
    if !from.ip().is_loopback() { return StatusCode::FORBIDDEN.into_response() }
    let at = |n: &String| std::fs::metadata(folder().join(n)).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
    Json((folder().display().to_string(), games().into_iter().map(|n| (at(&n), n)).collect::<Vec<_>>())).into_response()
}
async fn one(ConnectInfo(from): ConnectInfo<SocketAddr>, Path(name): Path<String>) -> Response {
    if !from.ip().is_loopback() { return StatusCode::FORBIDDEN.into_response() }
    match games().contains(&name).then(|| std::fs::read_to_string(folder().join(&name))) {
        Some(Ok(text)) => ([(header::CONTENT_TYPE, "application/json")], text).into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

fn open_browser(url: &str) {
    let (cmd, args): (&str, Vec<&str>) = if cfg!(windows) {
        ("cmd", vec!["/C", "start", "", url])
    } else if cfg!(target_os = "macos") {
        ("open", vec![url])
    } else {
        ("xdg-open", vec![url])
    };
    let _ = std::process::Command::new(cmd).args(args).stderr(std::process::Stdio::null()).spawn();
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // PORT is set by hosting services; at home we use 8080 and open the browser.
    let port = std::env::var("PORT").ok().and_then(|p| p.parse::<u16>().ok());
    let seed = now() ^ (std::process::id() as u64) << 40 ^ &port as *const _ as u64;
    let mut hub = Hub::new(seed);
    // At home only: a hosting service forgets its files.
    hub.logs = port.is_none().then(Vec::new);
    let app: Shared = Arc::new(Mutex::new(App { hub, peers: HashMap::new(), count: 0, files: HashMap::new() }));

    let timer = app.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let mut a = timer.lock().unwrap();
            a.hub.tick(now());
            a.deliver();
            a.save();
        }
    });

    let file = |kind: &'static str, body: &'static str| get(move || async move { ([(header::CONTENT_TYPE, kind)], body) });
    let router = Router::new()
        .route("/", file("text/html; charset=utf-8", include_str!("../../web/index.html")))
        .route("/style.css", file("text/css", include_str!("../../web/style.css")))
        .route("/bones.js", file("text/javascript", include_str!("../../web/bones.js")))
        .route("/text.js", file("text/javascript", include_str!("../../web/text.js")))
        .route("/art.js", file("text/javascript", include_str!("../../web/art.js")))
        .route("/app.js", file("text/javascript", include_str!("../../web/app.js")))
        .route("/lan", get(move || async move { Json(lan(port.unwrap_or(8080))) }))
        .route("/games", get(list))
        .route("/games/{name}", get(one))
        .route("/qr", get(qr))
        .route("/ws", get(ws))
        .with_state(app);

    let address = format!("0.0.0.0:{}", port.unwrap_or(8080));
    let listener = match tokio::net::TcpListener::bind(&address).await {
        Ok(l) => l,
        Err(_) => {
            // Most likely the game is already running: just show it.
            println!("Port {address} is busy. / Le port est déjà utilisé.");
            return open_browser("http://localhost:8080");
        }
    };
    // The games played before the new name of the program.
    if !folder().exists() { let _ = std::fs::rename(folder().with_file_name("Coalition-parties"), folder()); }
    println!("\n  MAGOUILLES ET CHÂTIMENTS / BRIBE AND PUNISHMENT\n");
    println!("  You / Vous          : http://localhost:{}", port.unwrap_or(8080));
    for link in lan(port.unwrap_or(8080)) {
        println!("  Same network / Même box : {link}");
    }
    println!("\n  Keep this window open while you play. / Gardez cette fenêtre ouverte pendant la partie.\n");
    if port.is_none() {
        open_browser("http://localhost:8080");
    }
    axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap();
}

async fn qr(Query(q): Query<HashMap<String, String>>) -> Response {
    let text = q.get("text").map_or("", |s| s.as_str());
    match qrcode::QrCode::new(text) {
        Ok(c) => {
            let svg = c.render::<qrcode::render::svg::Color>().min_dimensions(200, 200).build();
            ([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response()
        }
        Err(_) => axum::http::StatusCode::BAD_REQUEST.into_response(),
    }
}

async fn ws(up: WebSocketUpgrade, headers: HeaderMap, State(app): State<Shared>) -> Response {
    // Refuse pages of other sites that would try to use this computer's server.
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    let origin = headers.get(header::ORIGIN).and_then(|h| h.to_str().ok()).unwrap_or("");
    if !origin.is_empty() && origin.split("//").nth(1) != Some(host) {
        return axum::http::StatusCode::FORBIDDEN.into_response();
    }
    up.max_message_size(4096).on_upgrade(move |socket| peer(socket, app))
}

async fn peer(socket: WebSocket, app: Shared) {
    let (tx, mut rx) = mpsc::channel::<String>(64);
    let conn = {
        let mut a = app.lock().unwrap();
        a.count += 1;
        let c = a.count;
        a.peers.insert(c, tx);
        c
    };
    let (mut write, mut read) = socket.split();
    let mut ping = tokio::time::interval(Duration::from_secs(20));
    let (mut budget, mut heard) = (30.0f32, now());
    loop {
        tokio::select! {
            text = rx.recv() => match text {
                Some(t) => if write.send(Message::Text(t.into())).await.is_err() { break },
                None => break,
            },
            msg = read.next() => match msg {
                Some(Ok(Message::Text(t))) => {
                    // At most 10 messages per second on average.
                    budget = (budget + (now() - heard) as f32 / 100.0).min(30.0) - 1.0;
                    heard = now();
                    if budget > 0.0 {
                        let mut a = app.lock().unwrap();
                        a.hub.receive(conn, &t, now());
                        a.deliver();
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                _ => {}
            },
            _ = ping.tick() => if write.send(Message::Ping(Default::default())).await.is_err() { break },
        }
    }
    let mut a = app.lock().unwrap();
    a.peers.remove(&conn);
    a.hub.disconnect(conn, now());
    a.deliver();
}
