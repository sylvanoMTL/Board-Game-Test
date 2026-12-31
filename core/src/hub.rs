//! Rooms, tables and timers. The transport (WebSocket or browser) only calls
//! `receive`, `disconnect` and `tick`, then delivers what is in `out`.
use crate::{bot, game::*, rng::Rng};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

/// The version, and the exact state of the program when it is known.
pub const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"), " ", env!("COMMIT"));
const MAX_MEMBERS: usize = 64;
const MAX_ROOMS: usize = 500;
const TABLE: usize = 8;
/// When the host chooses the number of cities.
const BIG_TABLE: usize = 32;
const KEEP_EMPTY_MS: u64 = 10 * 60 * 1000;
const CITIES: [&str; 8] = ["Port-Clair", "Valmont", "Northgate", "Belleroche", "Eastbrook", "Rivemont", "Halden", "Marlow"];
const BOTS: [&str; 40] = ["Alma", "Hugo", "Nadia", "Oscar", "Ines", "Felix", "Mei", "Samir", "Clara", "Kofi", "Zoe", "Emil",
    "Lena", "Tariq", "Rosa", "Ivan", "Aiko", "Paul", "Fatou", "Luis", "Greta", "Omar", "Linh", "Noah",
    "Nora", "Diego", "Yuki", "Leon", "Amara", "Victor", "Selma", "Ravi", "Elsa", "Bruno", "Maya", "Jonas", "Salma", "Anton", "Chiara", "Idris"];

#[derive(Deserialize)]
#[serde(tag = "m", rename_all = "snake_case")]
enum Msg {
    /// Empty code: create a room.
    Join { code: String, token: String, name: String, look: u32 },
    Settings { s: Settings },
    Start,
    Orders { list: Vec<Order>, ready: bool },
    Themes { list: Vec<u8> },
    Swap { old: Option<u8>, t: u8 },
    /// Yes or no to what deputy `p` suggests.
    Idea { p: usize, yes: bool },
    Bones { list: Vec<u16> },
    /// Before the week: the answer to a proposal (the one who leads chooses a common theme if there is none),
    /// that choice alone, a promise to keep or not, and the visitor.
    Answer { from: u8, yes: bool, theme: Option<u8> },
    Choose { p: usize, theme: u8 },
    Keep { yes: bool },
    /// The free seat of deputy: a promise during the campaign, a decision at the end.
    Seat { p: usize },
    Visit { yes: bool },
    Next,
    /// The log of the campaign, once it can no longer help anybody to cheat.
    Log,
    Say { k: u8, t: Option<u8> },
    Final,
    Lobby,
    Leave,
}

#[derive(Clone, Deserialize, serde::Serialize)]
struct Settings {
    mode: Mode,
    rounds: u32,
    secs: u32, // 0 = no timer
    bots: usize,
    tables: usize, // 0 = automatic
    #[serde(default)]
    size: usize, // districts per sector, 0 = automatic
    #[serde(default)]
    actions: usize, // 0 = automatic
    #[serde(default)]
    level: usize, // of the bots: 0 easy, 1 normal, 2 hard
    #[serde(default = "one")]
    corp: usize, // 1 with Meridian, 0 without
    #[serde(default = "ten")]
    qualify: i32, // % of the votes cast to stay for the second round
}
fn one() -> usize {
    1
}
fn ten() -> i32 {
    QUALIFY
}
impl Settings {
    fn game(&self, names: &[(String, u32)], mode: Mode, seed: u64) -> Game {
        let mut g = Game::new(names, mode, self.rounds, self.size, self.actions, seed);
        // Together, Meridian is the opponent.
        g.qualify = self.qualify.clamp(5, 25);
        // Bots do not all play the same way.
        for (p, q) in g.players.iter_mut().enumerate() {
            q.style = Some((bot::STYLES[((seed >> 8) as usize % 6 + 5 * p) % 6], bot::TASTE));
        }
        if self.corp == 0 && mode != Mode::Coop {
            g.no_corp();
        }
        g
    }
}

struct Member {
    token: String,
    name: String,
    look: u32,
    conn: Option<u64>,
    seat: Option<(usize, usize)>, // table, player
    stars: i32, // experience: elected as a deputy in earlier campaigns
}

#[derive(PartialEq, Clone, Copy)]
enum Phase {
    Draft, // themes are chosen one by one
    Plan,
    Report,
    Over,
}

/// The shortest week when several people play against the clock.
const PACE: u64 = 15_000;

struct Table {
    city: String,
    game: Game,
    phase: Phase,
    started: u64,
    deadline: Option<u64>,
    end: Option<u64>, // the deadline, unless everybody is ready before
    ready: Vec<bool>,
    since: Vec<u64>, // ready since when
    tape: Vec<Value>, // each week: the orders, then what happened
    from: Vec<(usize, usize)>, // in the final: the city and the seat that each player comes from
    seats: Vec<&'static str>, // person, bot
    says: Vec<Value>,
    said: u32,
}

struct Room {
    members: Vec<Member>,
    set: Settings,
    tables: Vec<Table>,
    is_final: bool,
    past: Vec<Value>, // the logs of the cities, once the final starts
    born: u64,
    kept: usize, // weeks already given to `Hub::logs`
    empty_since: Option<u64>,
}

pub struct Hub {
    rooms: HashMap<String, Room>,
    conns: HashMap<u64, String>, // connection -> room code
    rng: Rng,
    now: u64,
    pub out: Vec<(u64, String)>,
    pub logs: Option<Vec<(String, String, String)>>, // game, city, log: only if somebody keeps them
}

impl Hub {
    pub fn new(seed: u64) -> Hub {
        Hub { rooms: HashMap::new(), conns: HashMap::new(), rng: Rng(seed), now: 0, out: vec![], logs: None }
    }

    pub fn receive(&mut self, conn: u64, text: &str, now: u64) {
        self.now = now;
        let Ok(msg) = serde_json::from_str::<Msg>(text) else { return };
        if let Msg::Join { code, token, name, look } = msg {
            return self.join(conn, code, token, name, look);
        }
        let Some(code) = self.conns.get(&conn).cloned() else { return };
        let Some(room) = self.rooms.get_mut(&code) else { return };
        let Some(me) = room.members.iter().position(|m| m.conn == Some(conn)) else { return };
        let host = room.host() == Some(me);
        match msg {
            Msg::Settings { s } if host && room.tables.is_empty() => {
                room.set = Settings {
                    rounds: s.rounds.clamp(4, 24),
                    secs: if s.secs == 0 { 0 } else { s.secs.clamp(15, 300) },
                    bots: s.bots.min(MAX_MEMBERS - 1),
                    tables: s.tables.min(TABLE),
                    ..s
                };
            }
            Msg::Start if host && room.tables.is_empty() => room.start(now, &mut self.rng),
            Msg::Final if host && room.can_final() => room.start_final(now, &mut self.rng),
            Msg::Lobby if host && room.over() => {
                // A deputy who wins starts the next campaign better known and better funded.
                for m in &mut room.members {
                    let Some((t, p)) = m.seat else { continue };
                    let game = &room.tables[t].game;
                    if game.outcome.as_ref().map_or(false, |o| o.deputies.iter().any(|d| d.p as usize == p)) {
                        m.stars = (m.stars + 1).min(3);
                    }
                }
                room.tables.clear();
                room.is_final = false;
                room.members.retain(|m| m.conn.is_some());
                room.members.iter_mut().for_each(|m| m.seat = None);
            }
            Msg::Orders { list, ready } => {
                let linked = room.linked();
                if let Some((t, p)) = room.members[me].seat {
                    let table = &mut room.tables[t];
                    if table.phase == Phase::Plan {
                        table.game.set_orders(p, &list, linked);
                        if !table.ready[p] {
                            table.since[p] = now;
                        }
                        table.ready[p] = ready;
                    }
                }
            }
            Msg::Themes { list } => {
                if let Some((t, p)) = room.members[me].seat {
                    let table = &mut room.tables[t];
                    match (list.first(), table.phase) {
                        (Some(&x), Phase::Plan) => table.game.bet(p, x),
                        (Some(&x), Phase::Draft) => table.pick(p, x, now),
                        _ => {}
                    }
                }
            }
            Msg::Swap { old, t: x } => {
                if let Some((t, p)) = room.members[me].seat {
                    if room.tables[t].phase == Phase::Plan {
                        room.tables[t].game.swap(p, old, x);
                    }
                }
            }
            Msg::Idea { p: from, yes } => {
                if let Some((t, p)) = room.members[me].seat {
                    let q = room.tables[t].game.players.get_mut(from).filter(|q| q.boss == Some(p as u8));
                    if let Some(idea) = q.and_then(|q| q.idea.as_mut()) {
                        idea.1 = Some(yes);
                    }
                }
            }
            Msg::Bones { list } => {
                if let Some((t, p)) = room.members[me].seat {
                    room.tables[t].game.set_bones(p, &list);
                }
            }
            Msg::Answer { .. } | Msg::Choose { .. } | Msg::Keep { .. } | Msg::Visit { .. } => {
                let Some((t, p)) = room.members[me].seat.filter(|s| room.tables[s.0].phase == Phase::Plan) else { return };
                let game = &mut room.tables[t].game;
                match msg {
                    Msg::Answer { from, yes, theme } => game.reply(p, from, yes, theme),
                    Msg::Choose { p: other, theme } => game.choose(p, other, theme),
                    Msg::Keep { yes } => game.keep(p, yes),
                    Msg::Visit { yes } => game.receive_visit(p, yes),
                    _ => {}
                }
            }
            Msg::Seat { p: other } => {
                let Some((t, p)) = room.members[me].seat else { return };
                let game = &mut room.tables[t].game;
                if game.outcome.is_some() { game.appoint(p, other) } else { game.promise(p, other) }
            }
            Msg::Log => {
                if room.can_log() {
                    self.out.push((conn, json!({ "log": room.log() }).to_string()));
                }
                return;
            }
            Msg::Next => {
                if let Some((t, p)) = room.members[me].seat {
                    if room.tables[t].phase == Phase::Report {
                        room.tables[t].ready[p] = true;
                    }
                }
            }
            Msg::Say { k, t } => {
                if let Some((i, p)) = room.members[me].seat {
                    let table = &mut room.tables[i];
                    table.said += 1;
                    table.says.push(json!({"id": table.said, "p": p, "k": k, "t": t}));
                    if table.says.len() > 8 {
                        table.says.remove(0);
                    }
                }
            }
            Msg::Leave => {
                self.conns.remove(&conn);
                room.quit(me);
            }
            _ => return,
        }
        self.advance(&code);
        self.publish(&code);
    }

    pub fn disconnect(&mut self, conn: u64, now: u64) {
        self.now = now;
        let Some(code) = self.conns.remove(&conn) else { return };
        let Some(room) = self.rooms.get_mut(&code) else { return };
        if let Some(m) = room.members.iter_mut().find(|m| m.conn == Some(conn)) {
            m.conn = None; // a bot plays until they are back
        }
        self.advance(&code);
        self.publish(&code);
    }

    /// Call a few times per second.
    pub fn tick(&mut self, now: u64) {
        self.now = now;
        let codes: Vec<String> = self.rooms.keys().cloned().collect();
        for code in codes {
            if self.advance(&code) {
                self.publish(&code);
            }
            self.keep(&code);
        }
        self.rooms.retain(|_, r| {
            if r.members.iter().any(|m| m.conn.is_some()) {
                r.empty_since = None;
                return true;
            }
            now.saturating_sub(*r.empty_since.get_or_insert(now)) < KEEP_EMPTY_MS
        });
    }

    fn join(&mut self, conn: u64, code: String, token: String, name: String, look: u32) {
        let name: String = name.trim().chars().filter(|c| !c.is_control()).take(14).collect();
        let name = if name.is_empty() { "?".to_string() } else { name };
        let mut code = code.trim().to_uppercase();
        let mut error = |e: &str| self.out.push((conn, json!({ "error": e }).to_string()));
        if token.len() < 8 || token.len() > 64 {
            return error("token");
        }
        if code.is_empty() {
            if self.rooms.len() >= MAX_ROOMS {
                return error("full");
            }
            let letters = b"ABCDEFGHJKLMNPRSTUVWXYZ";
            while code.is_empty() || self.rooms.contains_key(&code) {
                code = (0..4).map(|_| letters[self.rng.below(letters.len())] as char).collect();
            }
            let set = Settings { mode: Mode::Rivals, rounds: 24, secs: 90, bots: 3, tables: 0, size: 44, actions: 6, level: 0, corp: 0, qualify: QUALIFY };
            self.rooms.insert(code.clone(), Room { members: vec![], set, tables: vec![], is_final: false, past: vec![], born: 0, kept: 0, empty_since: None });
        }
        let Some(room) = self.rooms.get_mut(&code) else { return error("unknown") };
        let known = room.members.iter().position(|m| m.token == token);
        if known.is_none() && room.members.len() >= MAX_MEMBERS {
            return error("full");
        }
        // One connection sits in one room only.
        if let Some(old) = self.conns.insert(conn, code.clone()) {
            if old != code {
                if let Some(m) = self.rooms.get_mut(&old).and_then(|r| r.members.iter_mut().find(|m| m.conn == Some(conn))) {
                    m.conn = None;
                }
            }
        }
        let room = self.rooms.get_mut(&code).unwrap();
        match known {
            Some(i) => {
                if let Some(old) = room.members[i].conn.replace(conn).filter(|c| *c != conn) {
                    self.conns.remove(&old);
                    self.out.push((old, json!({"error": "elsewhere"}).to_string()));
                }
            }
            None => {
                // Latecomers enter a running game as journalists, at the smallest table.
                let mut seat = None;
                if let Some(t) = (0..room.tables.len())
                    .filter(|&t| room.tables[t].phase != Phase::Over)
                    .min_by_key(|&t| room.tables[t].game.players.len())
                {
                    let p = room.tables[t].game.add_press(name.clone(), look);
                    room.tables[t].ready.push(false);
                    room.tables[t].since.push(0);
                    seat = Some((t, p));
                }
                room.members.push(Member { token, name, look, conn: Some(conn), seat, stars: 0 });
            }
        }
        self.publish(&code);
    }

    /// Give the logs that hide nothing any more to whoever wants to keep them.
    fn keep(&mut self, code: &str) {
        let (Some(logs), Some(room)) = (&mut self.logs, self.rooms.get_mut(code)) else { return };
        let left = room.members.iter().all(|m| m.conn.is_none());
        let weeks = room.weeks();
        if weeks > room.kept && (left || room.can_log()) {
            room.kept = weeks;
            // One file for the whole campaign, with the name of the city of the host.
            let city = room.members.iter().find_map(|m| m.seat).map_or("", |s| &room.tables[s.0].city);
            logs.push((format!("{code} {}", room.born), city.to_string(), room.log().to_string()));
        }
    }

    /// Move the tables whose time is up or whose players are all ready.
    fn advance(&mut self, code: &str) -> bool {
        let now = self.now;
        let Some(room) = self.rooms.get_mut(code) else { return false };
        let linked = room.linked();
        let mut changed = false;
        // Everybody has finished: the cities of bots hurry up, or people would wait for the final.
        let mut seats = room.members.iter().filter(|m| m.conn.is_some()).filter_map(|m| m.seat).peekable();
        let waiting = seats.peek().is_some() && seats.all(|s| room.tables[s.0].phase == Phase::Over);
        for t in 0..room.tables.len() {
            let humans: Vec<usize> =
                room.members.iter().filter(|m| m.conn.is_some()).filter_map(|m| m.seat).filter(|s| s.0 == t).map(|s| s.1).collect();
            let table = &mut room.tables[t];
            if table.seats.is_empty() {
                table.seats = (0..table.game.players.len()).map(|p| if humans.contains(&p) { "person" } else { "bot" }).collect();
            }
            table.game.people = (0..table.game.players.len()).map(|p| humans.contains(&p)).collect();
            // Bots choose after a moment, people have 20 seconds. Half of it, or less, in a crowd.
            let (think, wait) = match table.game.players.len() { 0..=TABLE => (20_000, 700), 9..=16 => (10_000, 200), _ => (6_000, 50) };
            while let (Phase::Draft, Some(p)) = (table.phase, table.game.draft.first().map(|&p| p as usize)) {
                let human = humans.contains(&p);
                if human && table.deadline.is_none() && room.set.secs > 0 {
                    table.deadline = Some(now + think);
                    changed = true;
                }
                if if human { table.deadline.map_or(true, |d| now < d) } else { now < table.started + wait } {
                    break;
                }
                let x = bot::theme(&table.game, p, room.set.level, &mut self.rng);
                table.pick(p, x, now);
                changed = true;
            }
            if table.phase == Phase::Draft {
                if table.game.draft.is_empty() {
                    // A bit more time to discover the first week.
                    table.plan(now, if room.set.secs == 0 { 0 } else { room.set.secs + 30 });
                    changed = true;
                }
                continue;
            }
            // Nothing left to say after a false accusation from jail.
            let all_ready = humans.iter().all(|&p| table.ready[p] || table.game.players[p].struck && table.phase == Phase::Plan);
            // Several people against the clock: a week lasts a little, even if everybody is fast.
            let race = room.set.secs > 0 && humans.len() > 1 && table.phase == Phase::Plan;
            let hold = race && all_ready && now < table.started + PACE;
            if race {
                let deadline = if hold { table.end.map(|e| e.min(table.started + PACE)) } else { table.end };
                changed |= table.deadline != deadline;
                table.deadline = deadline;
            }
            let late = table.deadline.map_or(false, |d| now >= d);
            let all_ready = all_ready && !hold;
            // A table of bots only keeps a visible pace for its neighbours.
            let done = late || if humans.is_empty() { linked && (waiting || now >= table.started + 8000) } else { all_ready };
            if !done || table.phase == Phase::Over {
                continue;
            }
            changed = true;
            if table.phase == Phase::Report {
                // A little more time for the visitors and the proposals.
                table.plan(now, if room.set.secs == 0 { 0 } else { room.set.secs + 15 });
                continue;
            }
            if table.phase == Phase::Plan {
                // A plan made before the connection was lost stays as it is.
                let planned = |p: &usize| table.ready[*p] || !table.game.players[*p].orders.is_empty();
                let mut bots: Vec<usize> = (0..table.game.players.len()).filter(|p| !humans.contains(p) && !planned(p)).collect();
                for &p in &humans {
                    table.game.players[p].plot = None;
                }
                // Not always the same one first.
                self.rng.shuffle(&mut bots);
                for &p in &bots {
                    table.game.players[p].asks = table.game.players[p].boss.map_or(false, |b| humans.contains(&(b as usize)));
                    let o = bot::orders(&table.game, p, linked, room.set.level, &mut self.rng);
                    table.game.set_orders(p, &o, linked);
                }
                for &p in &bots {
                    bot::answer(&mut table.game, p, room.set.level, &mut self.rng);
                }
                for &p in &humans {
                    if race && table.ready[p] && table.since[p] <= table.half() {
                        table.game.quick(p);
                    }
                }
            }
            let mut week = table.game.record();
            week["ready"] = json!((0..table.ready.len()).map(|p| table.ready[p].then(|| table.since[p].saturating_sub(table.started) / 1000)).collect::<Vec<_>>());
            table.game.resolve();
            week["log"] = json!(table.game.log);
            week["ledger"] = json!(table.game.ledger);
            table.tape.push(week);
            for p in 0..table.game.players.len() {
                table.game.players[p].idea = None;
                if !humans.contains(&p) {
                    bot::suggest(&mut table.game, p, linked, &mut self.rng);
                }
            }
            table.ready.iter_mut().for_each(|r| *r = false);
            table.started = now;
            if table.game.outcome.is_some() {
                table.phase = Phase::Over;
                table.deadline = None;
            } else {
                table.phase = Phase::Report;
                let reading = now + 5000 + 900 * (table.game.log.len() as u64).min(14);
                table.deadline = if room.set.secs == 0 { None } else { Some(reading) };
            }
            let ripples = std::mem::take(&mut table.game.ripples);
            if linked {
                // The next city still playing gets the consequences.
                let n = room.tables.len();
                let next = (1..n).map(|i| (t + i) % n).find(|&i| room.tables[i].phase != Phase::Over);
                if let Some(i) = next {
                    room.tables[i].game.inbox.extend(ripples);
                }
            }
        }
        changed
    }

    fn publish(&mut self, code: &str) {
        let now = self.now;
        let Some(room) = self.rooms.get(code) else { return };
        let members: Vec<Value> = room
            .members
            .iter()
            .map(|m| json!({"name": m.name, "look": m.look, "on": m.conn.is_some(), "stars": m.stars, "table": m.seat.map(|s| s.0)}))
            .collect();
        let tables: Vec<Value> = room
            .tables
            .iter()
            .map(|t| {
                let mut best: Vec<(i32, &str)> = {
                    let g = &t.game;
                    let votes = |i: usize| if g.outcome.is_some() { g.players[i].votes } else { g.polls[i] };
                    g.active().into_iter().map(|i| (votes(i), g.players[i].name.as_str())).collect()
                };
                best.sort_by_key(|x| -x.0);
                json!({"city": t.city, "round": t.game.round, "health": t.game.city, "over": t.phase == Phase::Over, "top": best.first()})
            })
            .collect();
        for (i, m) in room.members.iter().enumerate() {
            let Some(conn) = m.conn else { continue };
            let table = m.seat.map(|(t, p)| {
                let x = &room.tables[t];
                let on: Vec<bool> = (0..x.game.players.len())
                    .map(|q| room.members.iter().any(|m| m.seat == Some((t, q)) && m.conn.is_some()))
                    .collect();
                json!({
                    "id": t, "city": x.city, "says": x.says, "ready": x.ready, "human": on,
                    "phase": match x.phase { Phase::Draft => "draft", Phase::Plan => "plan", Phase::Report => "report", Phase::Over => "over" },
                    "quick": if x.phase == Phase::Plan && on.iter().filter(|x| **x).count() > 1 { x.half().saturating_sub(now) } else { 0 },
                    "left": x.deadline.map(|d| d.saturating_sub(now)),
                    "can_log": room.can_log(),
                    "game": x.game.view(p, room.linked()),
                })
            });
            let state = json!({
                "version": VERSION, "code": code, "you": i, "host": room.host(), "members": members, "set": room.set,
                "tables": tables, "table": table, "is_final": room.is_final, "prize": (0..room.each()).map(|k| prize(k, room.set.rounds)).collect::<Vec<_>>(), "can_final": room.can_final(), "all_over": room.over(),
            });
            self.out.push((conn, state.to_string()));
        }
    }
}

impl Room {
    fn host(&self) -> Option<usize> {
        self.members.iter().position(|m| m.conn.is_some())
    }
    fn linked(&self) -> bool {
        self.tables.len() > 1
    }
    fn over(&self) -> bool {
        !self.tables.is_empty() && self.tables.iter().all(|t| t.phase == Phase::Over)
    }
    fn can_final(&self) -> bool {
        self.linked() && self.over()
    }
    /// How many players of each table go to the final.
    fn each(&self) -> usize {
        (TABLE / self.tables.len().max(1)).clamp(1, 4)
    }
    fn quit(&mut self, i: usize) {
        if self.tables.is_empty() {
            self.members.remove(i);
        } else {
            // The seat stays, played by a bot; the person may join again.
            self.members[i].conn = None;
        }
    }

    /// The whole campaign: every city, then the final.
    fn log(&self) -> Value {
        json!({"version": VERSION, "settings": self.set, "games": self.past.iter().cloned().chain(self.tables.iter().map(Table::log)).collect::<Vec<_>>()})
    }
    fn weeks(&self) -> usize {
        self.past.iter().map(|g| g["weeks"].as_array().map_or(0, Vec::len)).chain(self.tables.iter().map(|t| t.tape.len())).sum()
    }
    /// A log tells every secret: only at the end, or for somebody who plays alone.
    fn can_log(&self) -> bool {
        self.over() || !self.linked() && self.tables.iter().any(|t| t.game.outcome.is_some()) || self.members.len() == 1 && !self.tables.is_empty()
    }
    /// Share humans and bots between tables of 2 to 8, or up to 32 when the host asks for fewer cities.
    fn start(&mut self, now: u64, rng: &mut Rng) {
        self.members.retain(|m| m.conn.is_some());
        (self.past, self.born, self.kept) = (vec![], now, 0);
        let humans = self.members.len();
        let total = (humans + self.set.bots).clamp(2, MAX_MEMBERS);
        let least = total.div_ceil(if self.set.tables > 0 { BIG_TABLE } else { TABLE });
        let count = self.set.tables.clamp(least, (total / 2).max(least));
        let mut order: Vec<usize> = (0..humans).collect();
        rng.shuffle(&mut order);
        let mut names: Vec<Vec<(String, u32)>> = vec![vec![]; count];
        let mut bots = BOTS.to_vec();
        rng.shuffle(&mut bots);
        // The names of the people come last: nobody meets a bot with the name of a friend.
        bots.sort_by_key(|b| self.members.iter().any(|m| m.name.eq_ignore_ascii_case(b)));
        for i in 0..total {
            let t = i % count;
            if i < humans {
                let m = &mut self.members[order[i]];
                m.seat = Some((t, names[t].len()));
                names[t].push((m.name.clone(), m.look));
            } else {
                names[t].push((bots[(i - humans) % bots.len()].to_string(), rng.next() as u32));
            }
        }
        self.tables = names
            .iter()
            .enumerate()
            .map(|(i, n)| Table::new(CITIES[i % CITIES.len()], self.set.game(n, self.set.mode, rng.next()), now, &self.set))
            .collect();
        // Nobody reads the skeleton of somebody else, in any city.
        let (cards, mut served) = (rng.next(), 0);
        for t in &mut self.tables {
            t.game.deal(cards, served);
            served += t.game.players.len();
        }
        for m in &self.members {
            if let Some((t, p)) = m.seat {
                let q = &mut self.tables[t].game.players[p];
                q.guest = self.set.level == 0;
                q.votes += 4 * m.stars;
                q.money += 4 * m.stars;
            }
        }
    }

    /// The mayor of every table, a deputy, then the next places meet; everybody else covers the final as press.
    fn start_final(&mut self, now: u64, rng: &mut Rng) {
        let each = self.each();
        let mut names = vec![];
        let mut moved: HashMap<(usize, usize), usize> = HashMap::new();
        for (t, table) in self.tables.iter().enumerate() {
            for p in table.game.ranking().into_iter().take(each) {
                moved.insert((t, p), names.len());
                names.push((table.game.players[p].name.clone(), table.game.players[p].look));
            }
        }
        let mut game = self.set.game(&names, Mode::Rivals, rng.next());
        let mut came: Vec<((usize, usize), usize)> = moved.iter().map(|(&s, &p)| (s, p)).collect();
        for m in &mut self.members {
            let old = m.seat;
            let p = old.and_then(|s| moved.get(&s).copied()).unwrap_or_else(|| {
                let p = game.add_press(m.name.clone(), m.look);
                came.extend(old.map(|s| (s, p)));
                p
            });
            m.seat = Some((0, p));
        }
        // First the past of everybody, then what they know of each other.
        for (t, table) in self.tables.iter().enumerate() {
            for (rank, p) in table.game.ranking().into_iter().take(each).enumerate() {
                game.carry(moved[&(t, p)], &table.game.players[p], &table.city, rank);
            }
        }
        came.sort_by_key(|x| x.1);
        let from = came.iter().map(|x| x.0).collect();
        came.sort();
        for ((t, p), new) in came {
            game.remember(new, &self.tables[t].game.players[p], |x| moved.get(&(t, x as usize)).copied());
        }
        self.past = self.tables.iter().map(Table::log).collect();
        self.tables = vec![Table::new("Grand Final", game, now, &self.set)];
        self.tables[0].from = from;
        self.is_final = true;
    }
}

impl Table {
    fn new(city: &str, mut game: Game, now: u64, set: &Settings) -> Table {
        if set.level == 0 {
            game.corp_ads = 0;
        }
        let ready = vec![false; game.players.len()];
        game.start_draft();
        Table { city: city.into(), game, phase: Phase::Draft, started: now, deadline: None, end: None, since: vec![0; ready.len()], ready, tape: vec![], from: vec![], seats: vec![], says: vec![], said: 0 }
    }
    fn log(&self) -> Value {
        json!({"city": self.city, "seats": self.seats, "from": self.from, "weeks": self.tape, "end": self.game.outcome})
    }
    /// A theme for `p`, then the next one has their turn.
    fn pick(&mut self, p: usize, x: u8, now: u64) {
        let left = self.game.draft.len();
        self.game.pick(p, x);
        if self.game.draft.len() < left {
            (self.started, self.deadline) = (now, None);
        }
    }
    /// Finish before this moment to win the bonus.
    fn half(&self) -> u64 {
        self.end.map_or(0, |e| (self.started + e) / 2)
    }
    fn plan(&mut self, now: u64, secs: u32) {
        self.phase = Phase::Plan;
        self.started = now;
        self.deadline = if secs == 0 { None } else { Some(now + secs as u64 * 1000) };
        self.end = self.deadline;
        self.ready.iter_mut().for_each(|r| *r = false);
    }
}
