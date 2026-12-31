use magouilles_core::hub::Hub;
use serde_json::{json, Value};
use std::collections::HashMap;

struct Net {
    hub: Hub,
    last: HashMap<u64, Value>,
    now: u64,
}
impl Net {
    fn send(&mut self, c: u64, v: Value) {
        self.hub.receive(c, &v.to_string(), self.now);
        self.collect();
    }
    /// Start, and let everybody choose their themes.
    fn start(&mut self) {
        self.send(1, json!({"m":"start"}));
        while self.last[&1]["table"]["phase"] == "draft" {
            self.wait(1000);
        }
    }
    fn collect(&mut self) {
        for (c, s) in std::mem::take(&mut self.hub.out) {
            self.last.insert(c, serde_json::from_str(&s).unwrap());
        }
    }
    fn wait(&mut self, ms: u64) {
        self.now += ms;
        self.hub.tick(self.now);
        self.collect();
    }
    fn join(&mut self, c: u64, code: &str) {
        self.send(c, json!({"m":"join","code":code,"token":format!("secret-{c}"),"name":format!("P{c}"),"look":c}));
    }
}
fn net(people: u64, set: Value) -> (Net, String) {
    let mut n = Net { hub: Hub::new(3), last: HashMap::new(), now: 1000 };
    n.join(1, "");
    let code = n.last[&1]["code"].as_str().unwrap().to_string();
    for c in 2..=people {
        n.join(c, &code);
    }
    n.send(1, json!({"m":"settings","s":set}));
    (n, code)
}

#[test]
fn round_ends_when_all_are_ready_or_time_is_up() {
    let (mut n, _) = net(2, json!({"mode":"rivals","rounds":8,"secs":60,"bots":0,"tables":0}));
    n.send(2, json!({"m":"start"}));
    assert!(n.last[&2]["table"].is_null(), "only the host starts");
    n.start();
    n.send(1, json!({"m":"orders","list":[{"a":"fund"}],"ready":true}));
    assert_eq!(n.last[&1]["table"]["phase"], "plan");
    assert_eq!(n.last[&2]["table"]["game"]["orders"], json!([]), "plans are secret");
    // Everybody is ready: the clock jumps, but a week lasts 15 seconds.
    n.send(2, json!({"m":"orders","list":[],"ready":true}));
    let t = n.last[&1]["table"].clone();
    assert!(t["phase"] == "plan" && t["left"].as_u64().unwrap() <= 15_000, "{}", t["left"]);
    // Somebody changes their mind: the full time is back.
    n.send(2, json!({"m":"orders","list":[],"ready":false}));
    assert!(n.last[&1]["table"]["left"].as_u64().unwrap() > 60_000);
    n.wait(50_000);
    assert_eq!(n.last[&1]["table"]["phase"], "plan");
    n.send(2, json!({"m":"orders","list":[],"ready":true}));
    assert_eq!(n.last[&1]["table"]["phase"], "report", "no more waiting");
    let bonus = |c| n.last[&c]["table"]["game"]["ledger"].as_array().unwrap().iter().any(|l| l[0] == "quick" && l[2] == 2);
    assert!(bonus(1) && !bonus(2), "only for whoever finished in the first half");
    n.wait(30_000);
    assert_eq!(n.last[&1]["table"]["phase"], "plan");
    // A minute, and 15 seconds for visitors and proposals.
    n.wait(61_000);
    assert_eq!(n.last[&1]["table"]["phase"], "plan");
    n.wait(15_000);
    assert_eq!(n.last[&1]["table"]["phase"], "report");
}

#[test]
fn reconnecting_gives_the_seat_back_and_latecomers_are_press() {
    let (mut n, code) = net(3, json!({"mode":"rivals","rounds":8,"secs":60,"bots":0,"tables":0}));
    n.start();
    // Nobody stands down in the first two weeks.
    while n.last[&1]["table"]["game"]["round"] != 3 || n.last[&1]["table"]["phase"] != "plan" {
        n.wait(5_000);
    }
    let seat = n.last[&2]["table"]["game"]["me"].clone();
    n.hub.disconnect(2, n.now);
    n.send(20, json!({"m":"join","code":code,"token":"secret-2","name":"P2","look":2}));
    assert_eq!(n.last[&20]["table"]["game"]["me"], seat);
    n.join(9, &code);
    let g = &n.last[&9]["table"]["game"];
    assert_eq!(g["players"][g["me"].as_u64().unwrap() as usize]["press"], true);
    n.join(30, "ZZZZ");
    assert_eq!(n.last[&30]["error"], "unknown");
}

/// One person and a city of bots: once the person has finished, the final comes soon.
#[test]
fn nobody_waits_for_a_city_of_bots() {
    let (mut n, _) = net(1, json!({"mode":"rivals","rounds":8,"secs":60,"bots":9,"tables":2}));
    n.start();
    for _ in 0..200 {
        match n.last[&1]["table"]["phase"].as_str() {
            Some("over") => break,
            Some("report") => n.send(1, json!({"m":"next"})),
            _ => n.send(1, json!({"m":"orders","list":[{"a":"serve","t":0}],"ready":true})),
        }
        n.wait(500);
    }
    assert_eq!((&n.last[&1]["table"]["phase"], &n.last[&1]["all_over"]), (&json!("over"), &json!(false)));
    for _ in 0..40 { n.wait(500) }
    assert_eq!(n.last[&1]["can_final"], true);
}

#[test]
fn twenty_people_play_linked_tables_then_a_final() {
    let (mut n, _) = net(20, json!({"mode":"rivals","rounds":8,"secs":30,"bots":0,"tables":0}));
    n.start();
    // Bots take over most seats, so that things happen.
    for c in 4..=20 {
        n.hub.disconnect(c, n.now);
    }
    assert_eq!(n.last[&1]["tables"].as_array().unwrap().len(), 3);
    let mut ripple = false;
    for _ in 0..200 {
        n.wait(20_000);
        ripple |= n.last.values().any(|v| v["table"]["game"]["log"].to_string().contains("from_"));
        if n.last[&1]["all_over"] == true {
            break;
        }
    }
    assert_eq!(n.last[&1]["can_final"], true);
    assert!(ripple, "tables must influence each other");
    n.send(1, json!({"m":"final"}));
    let players = n.last[&1]["table"]["game"]["players"].as_array().unwrap().clone();
    assert_eq!(players.iter().filter(|p| p["press"] == false).count(), 6);
    assert_eq!(players.len(), 20, "everybody takes part in the final");
}

#[test]
fn a_pact_offer_waits_for_an_answer() {
    let (mut n, _) = net(3, json!({"mode":"rivals","rounds":8,"secs":60,"bots":0,"tables":0}));
    n.start();
    // Nobody stands down in the first two weeks.
    while n.last[&1]["table"]["game"]["round"] != 3 || n.last[&1]["table"]["phase"] != "plan" {
        // Everybody helps, or the city would be bankrupt before the end.
        for i in 1..=3 {
            n.send(i, json!({"m":"orders","list":[{"a":"serve","t":0},{"a":"serve","t":0}],"ready":false}));
        }
        n.wait(5_000);
    }
    let seat = |n: &Net, c: u64| n.last[&c]["table"]["game"]["me"].as_u64().unwrap();
    let (one, two) = (seat(&n, 1), seat(&n, 2));
    // Two proposals in the same week: each has its own answer, before the next one.
    let three = seat(&n, 3);
    for i in 1..=3 {
        let list = if i != 2 { json!([{"a":"pact","t":two}, {"a":"serve","t":0}]) } else { json!([{"a":"serve","t":0}, {"a":"serve","t":0}]) };
        n.send(i, json!({"m":"orders","list":list,"ready":true}));
    }
    n.wait(15_000);
    assert_eq!(n.last[&2]["table"]["phase"], "report");
    (1..=3).for_each(|i| n.send(i, json!({"m":"next"})));
    assert_eq!(n.last[&2]["table"]["phase"], "plan");
    let desk = |n: &Net, c: u64| n.last[&c]["table"]["game"]["desk"].clone();
    assert_eq!(desk(&n, 2)["letters"].as_array().unwrap().len(), 2);
    assert_eq!(desk(&n, 1)["letters"], json!([]), "only the person asked can see it");
    n.send(2, json!({"m":"answer","from":three,"yes":false,"theme":null}));
    assert_eq!(desk(&n, 2)["letters"].as_array().unwrap().len(), 1);
    // The one who stays chooses the common theme when there is none.
    let theme = desk(&n, 2)["letters"][0]["bridges"].get(0).cloned().unwrap_or(Value::Null);
    n.send(2, json!({"m":"answer","from":one,"yes":true,"theme":theme}));
    assert_eq!(desk(&n, 2)["letters"], json!([]));
    if !theme.is_null() {
        for c in [1, 2] {
            let g = &n.last[&c]["table"]["game"];
            assert!(g["players"][seat(&n, c) as usize]["themes"].as_array().unwrap().contains(&theme), "the other follows");
            assert_eq!(g["max"], 3, "it takes one action from both");
        }
    }
    (1..=3).for_each(|i| n.send(i, json!({"m":"orders","list":[{"a":"serve","t":0}],"ready":true})));
    n.wait(15_000);
    let log = n.last[&2]["table"]["game"]["log"].to_string();
    assert!(log.contains("\"join\"") && log.contains("\"pact_no\""), "{log}");
}

/// A deputy who wins starts the next campaign with an advantage.
#[test]
fn deputies_gain_experience() {
    for level in 0..60 {
        let (mut n, _) = net(1, json!({"mode":"rivals","rounds":8,"secs":60,"bots":3,"tables":0,"level":level % 3}));
        n.start();
        for _ in 0..60 {
            let t = n.last[&1]["table"].clone();
            if n.last[&1]["all_over"] == true {
                break;
            }
            let g = &t["game"];
            let me = g["me"].as_u64().unwrap() as usize;
            let mut to = 0;
            for (i, p) in g["players"].as_array().unwrap().iter().enumerate() {
                if i != me && p["press"] == false && p["votes"].as_i64() >= g["players"][to]["votes"].as_i64() {
                    to = i;
                }
            }
            match t["phase"].as_str().unwrap() {
                "plan" => n.send(1, json!({"m":"orders","list":[{"a":"pact","t":to}],"ready":true})),
                _ => n.send(1, json!({"m":"next"})),
            }
        }
        let g = n.last[&1]["table"]["game"].clone();
        let won = g["outcome"]["winners"].as_array().unwrap().contains(&g["me"]);
        if won && !g["players"][g["me"].as_u64().unwrap() as usize]["boss"].is_null() {
            n.send(1, json!({"m":"lobby"}));
            assert_eq!(n.last[&1]["members"][0]["stars"], 1);
            n.start();
            let g = &n.last[&1]["table"]["game"];
            assert_eq!(g["players"][g["me"].as_u64().unwrap() as usize]["votes"], 9);
            return;
        }
    }
    panic!("no deputy ever won");
}

/// Three themes each, one at a time, and never four candidates on the same one.
#[test]
fn themes_are_chosen_in_turn() {
    for (people, bots, secs) in [(2, 0, 60), (3, 5, 60), (2, 6, 0)] {
        let (mut n, _) = net(people, json!({"mode":"rivals","rounds":8,"secs":secs,"bots":bots,"tables":1}));
        n.send(1, json!({"m":"start"}));
        let all = (people + bots) as usize;
        let turns: Vec<_> = n.last[&1]["table"]["game"]["draft"].as_array().unwrap().clone();
        let mut count = 0;
        while n.last[&1]["table"]["phase"] == "draft" {
            let g = n.last[&1]["table"]["game"].clone();
            let now = g["draft"][0].as_u64().unwrap();
            count += 1;
            assert!(count < 200, "it ends");
            let who = (1..=people).find(|c| n.last[c]["table"]["game"]["me"] == now);
            // Everybody asks for theme 5: only three can get it, and only in their turn.
            for c in 1..=people {
                n.send(c, json!({"m":"themes","list":[5]}));
            }
            if n.last[&1]["table"]["game"]["draft"].as_array().unwrap().len() == g["draft"].as_array().unwrap().len() {
                // Refused, or a bot is thinking.
                if let (Some(c), 0) = (who, secs) {
                    let taken = |t: u64| g["players"].as_array().unwrap().iter().filter(|p| p["themes"].as_array().unwrap().contains(&json!(t))).count();
                    let mine = g["players"][now as usize]["themes"].clone();
                    let t = (0..16).find(|&t| taken(t) < 3 && !mine.as_array().unwrap().contains(&json!(t))).unwrap();
                    n.wait(60_000);
                    assert_eq!(n.last[&c]["table"]["game"]["draft"][0], now, "no timer: we wait for people");
                    n.send(c, json!({"m":"themes","list":[t]}));
                } else {
                    n.wait(if who.is_some() { 20_000 } else { 700 });
                }
            }
        }
        let back: Vec<_> = turns[all..2 * all].iter().rev().cloned().collect();
        assert_eq!((turns.len(), &turns[..all]), (3 * all, &back[..]), "one each, then the other way round, and once more");
        let players = n.last[&1]["table"]["game"]["players"].as_array().unwrap().clone();
        for t in 0..16 {
            assert!(players.iter().filter(|p| p["themes"].as_array().unwrap().contains(&json!(t))).count() <= 3);
        }
        assert!(players.iter().all(|p| p["themes"].as_array().unwrap().len() == 3));
    }
}

/// The log tells every secret: never during a game between people, and without their names.
#[test]
fn the_log_waits_for_the_end() {
    let (mut n, _) = net(2, json!({"mode":"rivals","rounds":4,"secs":60,"bots":1,"tables":0}));
    n.start();
    n.send(1, json!({"m":"log"}));
    assert!(n.last[&1]["log"].is_null());
    while n.last[&1]["table"]["phase"] != "over" { n.wait(5_000) }
    let weeks = n.last[&1]["table"]["game"]["round"].as_u64().unwrap();
    n.send(1, json!({"m":"log"}));
    let all = n.last[&1]["log"].clone();
    assert!(all["version"].as_str().unwrap().starts_with('v') && all["games"].as_array().unwrap().len() == 1);
    let log = &all["games"][0];
    assert_eq!(log["weeks"].as_array().unwrap().len() as u64, weeks);
    assert_eq!(log["seats"].as_array().unwrap().len(), 3);
    assert!(log["weeks"][0]["players"][0]["votes"].is_number() && !log.to_string().contains("P1"));
    // Alone against bots, at any time.
    let (mut n, _) = net(1, json!({"mode":"rivals","rounds":8,"secs":60,"bots":3,"tables":0}));
    n.start();
    n.send(1, json!({"m":"log"}));
    assert_eq!(n.last[&1]["log"]["games"][0]["weeks"], json!([]));
}

/// One file tells everything: each city, then the final, and who comes from where.
#[test]
fn the_log_has_every_city_and_the_final() {
    let (mut n, _) = net(1, json!({"mode":"rivals","rounds":8,"secs":60,"bots":11,"tables":0}));
    n.hub.logs = Some(vec![]);
    n.start();
    for stage in 0..2 {
        while n.last[&1]["all_over"] != true {
            n.send(1, if n.last[&1]["table"]["phase"] == "report" { json!({"m":"next"}) } else { json!({"m":"orders","list":[{"a":"serve","t":0}],"ready":true}) });
            n.wait(5000);
        }
        if stage == 0 { n.send(1, json!({"m":"final"})) }
    }
    n.send(1, json!({"m":"log"}));
    let games = n.last[&1]["log"]["games"].as_array().unwrap().clone();
    assert_eq!(games.len(), 3);
    assert!(games.iter().all(|g| g["end"].is_object() && !g["weeks"].as_array().unwrap().is_empty()));
    let last = &games[2];
    assert_eq!((last["city"].as_str(), last["from"].as_array().unwrap().len()), (Some("Grand Final"), last["seats"].as_array().unwrap().len()));
    let me = last["seats"].as_array().unwrap().iter().position(|s| s == "person").unwrap();
    let from: (usize, usize) = serde_json::from_value(last["from"][me].clone()).unwrap();
    assert_eq!(games[from.0]["seats"][from.1], "person");
    let logs = n.hub.logs.take().unwrap();
    assert!(logs.iter().all(|l| l.0 == logs[0].0), "one file for the whole campaign");
    let kept: Value = serde_json::from_str(&logs.last().unwrap().2).unwrap();
    assert_eq!(kept["games"].as_array().unwrap().len(), 3);
}

/// Sixteen people on the same map, when the host asks for one city.
#[test]
fn sixteen_people_on_one_map() {
    let (mut n, _) = net(16, json!({"mode":"rivals","rounds":8,"secs":30,"bots":0,"tables":1}));
    n.start();
    let v = &n.last[&1];
    assert_eq!(v["tables"].as_array().unwrap().len(), 1);
    assert_eq!((v["table"]["game"]["players"].as_array().unwrap().len(), v["table"]["game"]["districts"].as_array().unwrap().len()), (16, 36));
}

/// Games are kept with their build. A log tells every secret: with several people, only at the end.
#[test]
fn games_are_kept_without_telling_secrets() {
    for people in [1, 2] {
        let (mut n, _) = net(people, json!({"mode":"rivals","rounds":8,"secs":60,"bots":2,"tables":0}));
        n.hub.logs = Some(vec![]);
        n.start();
        for _ in 0..400 {
            if n.last[&1]["all_over"] == true { break }
            for c in 1..=people {
                n.send(c, if n.last[&c]["table"]["phase"] == "report" { json!({"m":"next"}) } else { json!({"m":"orders","list":[{"a":"serve","t":0}],"ready":true}) });
            }
            n.wait(5000);
            let early = n.last[&1]["all_over"] == false && !n.hub.logs.as_ref().unwrap().is_empty();
            assert!(!early || people == 1, "a secret is out");
        }
        let logs = n.hub.logs.take().unwrap();
        assert!(logs.iter().all(|l| l.0 == logs[0].0), "one file for each game");
        let log: Value = serde_json::from_str(&logs.last().unwrap().2).unwrap();
        assert!(log["version"].as_str().unwrap().starts_with("v0") && log["games"][0]["end"].is_object());
        assert_eq!(log["games"][0]["weeks"].as_array().unwrap().len(), 8);
    }
}

/// 32 people on one map: a different name each, three themes, and a campaign that never stops.
#[test]
fn thirty_two_on_one_map() {
    let (mut n, _) = net(2, json!({"mode":"rivals","rounds":8,"secs":60,"bots":30,"tables":1}));
    n.start();
    let g = &n.last[&1]["table"]["game"];
    let names: std::collections::HashSet<_> = g["players"].as_array().unwrap().iter().map(|p| p["name"].to_string()).collect();
    assert_eq!((names.len(), g["districts"].as_array().unwrap().len()), (32, 54));
    for _ in 0..400 {
        if n.last[&1]["all_over"] == true { return }
        for c in 1..=2 {
            n.send(c, if n.last[&c]["table"]["phase"] == "report" { json!({"m":"next"}) } else { json!({"m":"orders","list":[{"a":"serve","t":0}],"ready":true}) });
        }
        n.wait(5000);
        assert!(n.last[&1]["table"]["game"]["players"].as_array().unwrap().iter().all(|p| p["themes"].as_array().unwrap().len() == 3 || p["press"] == true));
    }
    panic!("the campaign never ends");
}

/// In any city: they could meet in the final.
#[test]
fn no_bot_has_the_name_of_a_person() {
    for seed in 0..40 {
        let mut n = Net { hub: Hub::new(seed), last: HashMap::new(), now: 1000 };
        n.send(1, json!({"m":"join","code":"","token":"secret-1","name":"bruno","look":1}));
        n.send(1, json!({"m":"settings","s":{"mode":"rivals","rounds":8,"secs":60,"bots":20,"tables":1}}));
        n.start();
        let list = n.last[&1]["table"]["game"]["players"].as_array().unwrap().clone();
        assert!(list.len() > 8 && list.iter().filter(|p| p["name"].as_str().unwrap().eq_ignore_ascii_case("Bruno")).count() == 1);
    }
}
