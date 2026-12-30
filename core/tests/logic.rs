//! An inspector: many games between bots and wild players, who try anything the game allows.
//! After each week, what everybody sees has to make sense.
use magouilles_core::{bot, game::*, rng::Rng};
use serde_json::Value;
use std::collections::BTreeMap;

type Notes = BTreeMap<String, (u32, String)>;

fn note(all: &mut Notes, ok: bool, what: &str, where_: String) {
    if !ok {
        all.entry(what.into()).or_insert((0, where_)).0 += 1;
    }
}

/// What a wild player does: answers at random, then random actions among those offered.
fn wild(g: &mut Game, p: usize, rng: &mut Rng, all: &mut Notes, id: &str) {
    let yes = |rng: &mut Rng| rng.below(2) == 0;
    for t in g.to_choose(p) {
        let list = g.bridges(p, t);
        if !list.is_empty() { let t2 = list[rng.below(list.len())]; g.choose(p, t, t2) }
    }
    let ask: Vec<u8> = g.letters.iter().filter(|l| l.to as usize == p && l.yes.is_none()).map(|l| l.from).collect();
    for from in ask { let y = yes(rng); g.reply(p, from, y, None) }
    let y = yes(rng);
    g.keep(p, y);
    g.receive_visit(p, y);
    if !g.players[p].press && g.players[p].bet.is_none() {
        for t in 0..20 { if g.free(p, t) { g.bet(p, t) } }
    }
    if rng.below(3) == 0 { let t = rng.below(g.players.len()); g.promise(p, t) }
    if rng.below(4) == 0 && !g.players[p].press { let t = rng.below(20) as u8; g.swap(p, None, t) }
    g.set_orders(p, &[], false);
    for _ in 0..12 {
        let can = g.view(p, false)["can"].clone();
        let can = can.as_array().unwrap();
        if can.is_empty() { break }
        // First the kind of action, then the target, so that rare ones come out too.
        let kinds: Vec<&Value> = { let mut k: Vec<&Value> = can.iter().map(|c| &c[0]).collect(); k.dedup(); k };
        let kind = kinds[rng.below(kinds.len())];
        let same: Vec<&Value> = can.iter().filter(|c| &c[0] == kind).collect();
        let c = same[rng.below(same.len())];
        let o = Order { a: serde_json::from_value(c[0].clone()).unwrap(), t: c[1].as_u64().unwrap() as u8 };
        let mut list = g.players[p].orders.clone();
        // Like the page: never more than the money.
        let cost: i32 = list.iter().chain([&o]).map(|x| g.price(p, *x)).sum();
        note(all, cost <= g.players[p].money, &format!("offered without the money: {:?}", o.a), format!("{id} week {} p{p}", g.round));
        list.push(o);
        g.set_orders(p, &list, false);
        note(all, g.players[p].orders == list, &format!("offered, then refused: {:?}", o.a), format!("{id} week {} p{p} {list:?} kept {:?}", g.round, g.players[p].orders));
    }
}

fn check(g: &Game, all: &mut Notes, id: &str, was: &Game, start: &[(i32, i32)]) {
    let n = g.players.len();
    let at = |p: usize| format!("{id} week {} p{p} {}", g.round, g.log.iter().filter(|l| l.p == Some(p as u8) || l.t == Some(p as u8)).map(|l| format!("{}({:?},{:?},{})", l.k, l.p, l.t, l.n)).collect::<Vec<_>>().join(" "));
    let over = g.outcome.is_some();
    let mut rich = g.clone();
    rich.players.iter_mut().for_each(|q| q.money = 99);
    for (p, q) in g.players.iter().enumerate() {
        let crew = g.crew(p);
        let led = g.owned(p as u8, None);
        if q.jail {
            note(all, q.press && q.votes == 0 && q.money == 0 && q.secrets == 0, "in jail with votes, money or secrets", at(p));
            note(all, crew == 0 && led == 0, "in jail with activists or districts", at(p));
            note(all, q.boss.is_none() && g.deputies(p).is_empty(), "in jail and in a team", at(p));
            note(all, q.case.is_none() && q.story.is_none() && !q.hot, "in jail and still in the news", at(p));
            note(all, q.meeting.is_none() && q.idea.is_none() && q.plot.is_none(), "in jail with plans", at(p));
        }
        if q.press {
            note(all, led == 0, "out of the race but leads districts", at(p));
            note(all, g.truce(p).is_none(), "out of the race but cooperates", at(p));
            note(all, q.votes == 0, "out of the race with votes", format!("{} {:?}", at(p), g.ledger[p]));
            note(all, q.meeting.is_none(), "out of the race with a meeting", at(p));
            note(all, g.deputies(p).is_empty(), "out of the race with deputies", at(p));
        } else {
            note(all, q.boss.is_none(), "a candidate who is a deputy", at(p));
            note(all, over || q.votes > 0, "a candidate without votes", at(p));
            note(all, over || g.round < 8 || crew > 0 || q.votes < 100, "many votes and no activist", at(p));
            note(all, q.seat.map_or(true, |s| !g.players[s as usize].jail), "a seat promised to somebody in jail", at(p));
            note(all, q.seat.map_or(true, |s| g.players[s as usize].press && g.players[s as usize].boss.is_none()), "a seat promised to a candidate or a deputy", at(p));
        }
        note(all, q.money >= 0, "money below zero", at(p));
        note(all, (0..=100).contains(&q.faith), "credibility out of 0 to 100", at(p));
        note(all, q.secrets == q.dirt.len() as i32, "secrets do not match the list", at(p));
        note(all, q.case.is_none() || q.real() > 0, "a case without a secret", at(p));
        note(all, !q.hot || q.story.is_some() || q.case.is_some() || q.sham.is_some() || g.log.iter().any(|l| l.t == Some(p as u8) && l.k == "raid_ok"), "in the news for nothing", at(p));
        note(all, q.themes.len() <= 3 && { let mut t = q.themes.clone(); t.sort(); t.dedup(); t.len() == q.themes.len() }, "themes twice or too many", at(p));
        if let Some(b) = q.boss {
            note(all, !g.players[b as usize].press && !g.players[b as usize].jail, "deputy of somebody out of the race", at(p));
        }
        // What everybody reads about gains must add up.
        let sum = g.ledger[p].iter().fold(start[p], |s, l| (s.0 + l.1, s.1 + l.2));
        note(all, sum == (q.votes, q.money), "the table of the week does not add up", format!("{} {:?} {:?}", at(p), start[p], g.ledger[p]));
        let moved: i32 = g.crew_why[p].iter().map(|x| x.1).sum();
        note(all, q.press || was.players[p].press && !q.press || crew - was.crew(p) == moved, "activists change without a reason", format!("{} {} -> {crew} {:?}", at(p), was.crew(p), g.crew_why[p]));
        for r in g.avenge(p) {
            note(all, !g.players[r as usize].jail, "vendetta against somebody in jail", at(p));
            note(all, r as usize != p && g.side(r as usize) != g.side(p), "vendetta inside a team", at(p));
        }
        // Advice that cannot be followed.
        if !over {
            for t in (0..n).filter(|&t| t != p) {
                for (a, why) in g.advice(p, t) {
                    // Whoever has the money can do it.
                    if let Some(a) = a { note(all, rich.allowed(p, &[], Order { a, t: t as u8 }, false), &format!("advice that is not possible: {a:?} {why}"), at(p)) }
                }
            }
            if q.jail { note(all, g.view(p, false)["can"].as_array().unwrap().iter().all(|c| c[0] == "accuse"), "in jail but can act", at(p)) }
        }
    }
    // Whoever is out of the race can only join a team, and takes nothing back.
    for l in g.letters.iter().filter(|l| l.yes.is_none() && !over) {
        let (from, to) = (&g.players[l.from as usize], &g.players[l.to as usize]);
        note(all, !from.jail && !to.jail, "an offer from or to jail", at(l.from as usize));
        note(all, !from.press || l.kind == Act::Pact && g.void(l) != "withdrawn", &format!("an offer of somebody out of the race: {:?} {}", l.kind, g.void(l)), at(l.from as usize));
        note(all, g.void(l) != "changed", "an offer that nobody can accept", at(l.from as usize));
    }
    // The news: the same thing is not told twice, and says what happened.
    for (i, l) in g.log.iter().enumerate() {
        let (a, b) = (l.p.map(|p| p as usize), l.t.map(|t| t as usize));
        let at = || format!("{id} week {} {}", g.round, g.log.iter().filter(|x| x.p == l.p || x.t == l.p || x.k == l.k).map(|l| format!("{}({:?},{:?},{})", l.k, l.p, l.t, l.n)).collect::<Vec<_>>().join(" "));
        let once = matches!(l.k, "join" | "jail" | "truce" | "comeback" | "case" | "trial" | "resign" | "lead" | "quit" | "broke" | "accuse_ok" | "accuse_no" | "first_in" | "first_out" | "mixed" | "block");
        note(all, !once || !g.log[..i].iter().any(|x| (x.k, x.p, x.t, x.n) == (l.k, l.p, l.t, l.n)), &format!("the same news twice: {}", l.k), at());
        let person = |x: Option<usize>| x.and_then(|x| g.players.get(x));
        match l.k {
            "jail" => note(all, person(a).unwrap().jail, "told in jail but free", at()),
            "comeback" => note(all, !person(a).unwrap().press || g.log.iter().any(|x| matches!(x.k, "jail" | "first_out" | "resign" | "join") && x.p == l.p), "runs again but out", at()),
            "join" => note(all, person(a).unwrap().boss.is_some() || g.log.iter().any(|x| matches!(x.k, "quit" | "jail") || matches!(x.k, "join" | "resign" | "first_out") && x.p == l.t), "joined nobody", at()),
            "truce" => note(all, over || g.truces.iter().any(|x| Some(x.other as usize) == a && Some(x.lead as usize) == b) || g.log.iter().any(|x| matches!(x.k, "quit" | "truce_end" | "truce_out" | "broke" | "join")), "cooperation told but not there", at()),
            // Nobody attacks somebody who was already in jail, nor their own team.
            "probe_ok" | "probe_no" | "probe_shield" | "dig" | "dig_new" | "reveal" | "raid_ok" | "raid_no" | "fan" | "check_ok" | "check_no" => {
                let (Some(x), Some(y)) = (a, b.filter(|&y| y < n)) else { continue };
                note(all, !was.players[y].jail, &format!("attack on somebody in jail: {}", l.k), at());
                note(all, was.side(x) != was.side(y), &format!("attack inside a team: {}", l.k), at());
            }
            _ => {}
        }
    }
    for (p, q) in g.players.iter().enumerate() {
        note(all, g.deputies(p).len() <= 3, "too many deputies", at(p));
        note(all, over || q.orders.is_empty(), "orders kept for the next week", at(p));
        note(all, q.pool >= 0 && (q.press || q.pool == 0), "voters who wait for a candidate", at(p));
        note(all, q.scars.iter().all(|s| s.by as usize != p), "hurt by oneself", at(p));
        note(all, was.players[p].jail <= q.jail, "out of jail", at(p));
        note(all, was.players[p].struck <= q.struck, "speaks again after a lie to the judge", at(p));
    }
    // After jail or the vote, no more news of that person as a candidate.
    for (i, l) in g.log.iter().enumerate().filter(|x| matches!(x.1.k, "jail" | "first_out" | "resign" | "join")) {
        for x in g.log[i + 1..].iter().filter(|x| x.p == l.p && matches!(x.k, "mixed" | "block" | "lead" | "bet" | "sector" | "spoils" | "posters" | "rally" | "campaign" | "recruit" | "build" | "meeting_ok" | "meeting_half" | "meeting_no" | "meeting_joke" | "booked" | "first_in" | "truce")) {
            note(all, l.k == "resign" && x.k == "campaign", &format!("{} after {}", x.k, l.k), format!("{id} week {} {}", g.round, g.log.iter().filter(|x| x.p == l.p || x.t == l.p).map(|l| format!("{}({:?},{:?},{})", l.k, l.p, l.t, l.n)).collect::<Vec<_>>().join(" ")));
        }
    }
    // What each one sees and can do.
    if !over && g.round % 4 == 0 {
        for p in 0..n {
            let v = g.view(p, false);
            let t = |k: &str| v[k].clone();
            for c in v["can"].as_array().unwrap() {
                let (a, i) = (c[0].as_str().unwrap(), c[1].as_u64().unwrap() as usize);
                let other = g.players.get(i);
                if matches!(a, "pact" | "invite" | "promise" | "trust" | "endorse" | "donate" | "break") {
                    note(all, other.map_or(false, |q| !q.jail && i != p), &format!("can {a} with somebody in jail or nobody"), at(p));
                }
                if matches!(a, "smear" | "frame" | "raid" | "fan" | "dig" | "reveal" | "probe" | "lean" | "check") {
                    note(all, other.map_or(false, |q| !q.jail && g.side(i) != g.side(p)), &format!("can {a} somebody in jail or a friend"), at(p));
                }
                if matches!(a, "raid" | "fan" | "lean") {
                    let q = other.unwrap();
                    note(all, a != "fan" || q.hot, "can fan without a scandal", at(p));
                    note(all, a != "lean" || q.case.is_some() || q.sham.is_some(), "can bribe the judge without a case", at(p));
                }
            }
            note(all, t("cash").as_i64().unwrap() >= 0, "cash below zero", at(p));
            note(all, t("undecided").as_i64().unwrap() >= 0, "undecided below zero", at(p));
            for l in t("desk")["letters"].as_array().unwrap() {
                let kind = l["kind"].as_str().unwrap().to_string();
                note(all, matches!(kind.as_str(), "pact" | "invite" | "promise" | "trust"), &format!("letter {kind}"), at(p));
                note(all, l["votes"].as_i64().unwrap() >= 0, "a letter with votes below zero", at(p));
            }
            for (i, q) in t("players").as_array().unwrap().iter().enumerate() {
                let out = g.players[i].press;
                note(all, q["ally"].is_null() || !out, "seen as an ally but out", at(i));
                note(all, !g.players[i].jail || q["boss"].is_null() && q["can_seat"] == false, "in jail, with a boss or a seat", at(i));
            }
        }
    }
    for t in &g.truces {
        note(all, t.lead != t.other && t.due >= g.round, "a truce that is over or with oneself", at(t.lead as usize));
        note(all, over || !g.common(t.lead as usize, t.other as usize).is_empty(), "cooperation without a common theme", format!("{} {:?} {:?} was {:?} {:?}", at(t.other as usize), g.players[t.lead as usize].themes, g.players[t.other as usize].themes, was.players[t.lead as usize].themes, was.players[t.other as usize].themes));
    }
    for l in &g.letters {
        let (a, b) = (&g.players[l.from as usize], &g.players[l.to as usize]);
        note(all, !a.jail && !b.jail, "a proposal from or to jail", at(l.from as usize));
        note(all, matches!(l.kind, Act::Pact | Act::Invite | Act::Promise | Act::Trust), "a proposal that is none", at(l.from as usize));
        note(all, l.yes.is_some() || g.void(l).is_empty() || g.round > 1, "a proposal void at once", at(l.from as usize));
        note(all, !over, "a proposal after the end", at(l.from as usize));
    }
    // In the news of the week: those who were already in jail do nothing but accuse.
    for l in &g.log {
        let cell = |p: Option<u8>| p.map_or(false, |p| was.players.get(p as usize).map_or(false, |q| q.jail));
        if !matches!(l.k, "accuse_ok" | "late" | "accuse_no" | "campaign" | "case" | "lean" | "dig" | "skeleton" | "recruit" | "star" | "booked" | "sector" | "crisis_no" | "crisis_ok") {
            note(all, !cell(l.p), &format!("somebody in jail acts: {}", l.k), at(l.p.unwrap_or(0) as usize));
        }
    }
    for (d, x) in g.districts.iter().enumerate() {
        note(all, x.inf.iter().all(|&i| i >= 0) && x.share.iter().all(|&i| i >= 0), "a negative number in a district", format!("{id} week {} d{d}", g.round));
    }
    let sum: i32 = g.active().iter().map(|&p| g.players[p].votes).sum();
    note(all, sum + g.corp_votes <= g.electors, "more votes than voters", format!("{id} week {} {sum} of {}", g.round, g.electors));
    if let Some(o) = &g.outcome {
        if o.kind == "player" && g.round >= g.rounds {
            note(all, o.rows.iter().filter(|r| o.firsts.contains(&r.p)).all(|r| o.rows.iter().all(|x| x.total <= r.total)), "the mayor is not first", id.into());
        }
        let mut w = o.winners.clone();
        w.sort();
        w.dedup();
        note(all, w.len() == o.winners.len(), "the same winner twice", id.into());
        let jailed = |p: &u8| g.players[*p as usize].jail;
        note(all, !o.winners.iter().any(jailed), "a winner in jail", format!("{id} {:?}", o.winners));
        note(all, !g.eligible().iter().any(jailed), "a deputy to choose who is in jail", id.into());
        if o.kind == "player" {
            for p in 0..n { note(all, g.players[p].boss.map_or(true, |b| !o.firsts.contains(&b)) || o.winners.contains(&(p as u8)), "a deputy of the mayor who does not win", format!("{id} p{p}")) }
        }
    }
}

fn play(seed: u64, all: &mut Notes) -> u32 {
    let mut rng = Rng(seed);
    // One game in 11 on a big map, with up to 16 players.
    let n = if seed % 11 == 0 { 9 + seed as usize % 8 } else { 2 + seed as usize % 7 };
    let mode = match seed % 10 { 8 => Mode::Teams, 9 => Mode::Coop, _ => Mode::Rivals };
    let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
    // Every length, size of the city and number of actions of the menu.
    let (rounds, size, actions) = ([8, 12, 16, 20, 24, 24][rng.below(6)], [33, 43, 44, 54, 55, 66][rng.below(6)], [4, 6, 6, 8][rng.below(4)]);
    let mut g = Game::new(&names, mode, rounds, size, actions, seed);
    if mode != Mode::Coop && seed % 3 > 0 { g.no_corp() }
    // From all bots to all wild.
    let people = rng.below(n + 1);
    g.people = (0..n).map(|p| p < people).collect();
    let id = format!("game {seed} ({mode:?}, {n} players, {people} wild, {rounds} weeks, {size})");
    let mut weeks = 0;
    while g.outcome.is_none() {
        let start: Vec<_> = g.players.iter().map(|q| (q.votes, q.money)).collect();
        for p in 0..n {
            if p < people { wild(&mut g, p, &mut rng, all, &id) } else {
                let o = bot::orders(&g, p, false, seed as usize % 3, &mut rng);
                g.set_orders(p, &o, false);
            }
        }
        for p in people..n { bot::answer(&mut g, p, seed as usize % 3, &mut rng) }
        for p in people..n { if g.players[p].boss.is_some() { bot::suggest(&mut g, p, false, &mut rng) } }
        let was = g.clone();
        g.resolve();
        weeks += 1;
        check(&g, all, &id, &was, &start);
    }
    weeks
}

/// More games: GAMES=20000 FROM=1000 cargo test --release -p magouilles-core --test logic -- --nocapture
#[test]
fn everything_makes_sense() {
    let read = |k: &str, or: u64| std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(or);
    let (games, from) = (read("GAMES", 400), read("FROM", 0));
    let parts: Vec<(u32, Notes)> = std::thread::scope(|s| {
        let work: Vec<_> = (0..4).map(|k| s.spawn(move || {
            let mut all = Notes::new();
            ((from + k..from + games).step_by(4).map(|seed| play(seed, &mut all)).sum(), all)
        })).collect();
        work.into_iter().map(|w| w.join().unwrap()).collect()
    });
    let (mut weeks, mut all) = (0, Notes::new());
    for (w, part) in parts {
        weeks += w;
        for (k, (n, x)) in part { all.entry(k).or_insert((0, x)).0 += n }
    }
    println!("{games} games, {weeks} weeks");
    for (k, (n, x)) in &all { println!("{n:>6} × {k}\n         {}", x.chars().rev().take(500).collect::<Vec<_>>().into_iter().rev().collect::<String>()) }
    assert!(all.is_empty(), "{} kinds of nonsense", all.len());
}
