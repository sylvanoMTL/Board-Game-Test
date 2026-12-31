//! One check for each incoherence found while playing or reading the rules.
use magouilles_core::{game::*, hub::Hub};
use serde_json::{json, Value};

fn game(n: usize, mode: Mode, round: u32) -> Game {
    let people: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&people, mode, 24, 44, 6, 5);
    if mode == Mode::Rivals { g.no_corp() }
    (g.round, g.deck) = (round, vec![Event::Boom; 24]);
    for p in 0..n {
        g.players[p].themes = (0..3).map(|k| (p + k) as u8).collect();
        (g.players[p].votes, g.players[p].money, g.players[p].bones) = (200, 50, vec![0, 160, 320]);
    }
    g
}
fn o(a: Act, t: usize) -> Order { Order { a, t: t as u8 } }
/// `p` will be judged this week, with enough secrets for jail.
fn on_trial(g: &mut Game, p: usize) {
    (g.players[p].secrets, g.players[p].dirt) = (RESIGN_AT, vec![("deal", 1, 0); RESIGN_AT as usize]);
    g.players[p].case = Some(Case { step: 3, left: 1, why: "tip", by: None, finders: vec![], paid: 0, charges: vec![], trail: vec![], bought: 0 });
}
fn said(g: &Game, k: &str) -> bool { g.log.iter().any(|l| l.k == k) }

#[test]
fn nobody_pays_for_being_right_too_late() {
    let mut g = game(5, Mode::Rivals, 6);
    on_trial(&mut g, 1);
    g.players[0].files = vec![File { p: 1, week: 5, dirt: vec![("deal", 1, 0)], bones: vec![], quiet: vec![] }];
    let calm = { let mut g = g.clone(); g.resolve(); (g.players[0].money, g.players[0].votes) };
    let mut police = g.clone();
    g.players[0].orders = vec![o(Act::Probe, 1)];
    g.resolve();
    assert!(g.players[1].jail && said(&g, "late") && !said(&g, "probe_no"));
    assert_eq!((g.players[0].money, g.players[0].votes), calm);
    // The judge has the case: the police have nothing left to do, but a file still counts.
    police.players[0].orders = vec![o(Act::Raid, 1)];
    police.resolve();
    assert!(said(&police, "judge") && !said(&police, "raid_ok") && !said(&police, "late"));
    // Like everybody who brings the truth out, a part of the voters lost comes to them.
    assert!(police.players[0].votes > calm.1 + 2);
}
/// Everybody can read who did what in a case.
#[test]
fn a_case_keeps_its_trail() {
    let mut g = game(5, Mode::Rivals, 6);
    (g.players[1].secrets, g.players[1].dirt) = (4, vec![("deal", 1, 0), ("deal", 1, 0), ("lie", 2, 1), ("lie", 2, 1)]);
    g.players[0].files = vec![File { p: 1, week: 5, dirt: vec![("deal", 1, 0)], bones: vec![], quiet: vec![] }];
    g.players[1].case = Some(Case { step: 1, left: 2, why: "probe", by: Some(2), finders: vec![], paid: 0, charges: vec![], trail: vec![(5, "probe", Some(2), 1)], bought: 0 });
    g.districts[0].owner = Some(0);
    g.districts[0].sector = WORKS;
    g.players[0].orders = vec![o(Act::Raid, 1)];
    let harm = g.harm(1);
    g.resolve();
    let c = g.players[1].case.clone().unwrap();
    assert_eq!(c.trail.iter().map(|x| (x.1, x.2, x.3)).collect::<Vec<_>>(), [("probe", Some(2), 1), ("step", None, 2), ("raid", Some(0), 3)]);
    assert!(c.charges == [("lie", 2, 1)] && c.extra() == 0, "one charge weighs nothing more");
    // Everybody sees it, and a second bribe makes the judge harder. Silence takes one more week.
    assert!(g.judge(1) && g.view(3, false)["players"][1]["trail"].as_array().unwrap().len() == 3);
    g.players[1].money = 200;
    g.players[1].orders = vec![o(Act::Bribe, 0)];
    g.players[0].orders = vec![o(Act::Raid, 1)];
    g.resolve();
    let d = g.players[1].case.as_ref().unwrap();
    assert!(d.charges.len() == 2 && d.extra() == 1 && d.left >= c.left && g.harm(1) > harm);
    // The same proof counts once.
    g.players[1].dirt.retain(|d| d.0 != "bribe");
    assert!(g.charge(0, 1).is_none() && !g.allowed(0, &[], o(Act::Raid, 1), false));
}
#[test]
fn nobody_follows_somebody_to_jail() {
    for (from, to) in [(0, 1), (1, 0)] {
        let mut g = game(5, Mode::Rivals, 6);
        on_trial(&mut g, 1);
        let kind = if from == 0 { Act::Pact } else { Act::Invite };
        g.letters = vec![Letter { from, to, kind, yes: Some(true), void: "" }];
        g.resolve();
        assert!(g.players[1].jail && !g.players[0].press && said(&g, "talk_void"));
    }
}
#[test]
fn the_last_two_keep_what_they_paid_for() {
    let mut g = game(3, Mode::Rivals, 6);
    g.players[2].press = true;
    on_trial(&mut g, 1);
    assert!(!g.at_stake(1), "no jail announced");
    g.players[1].files = vec![File { p: 0, bones: vec![0], ..File::default() }];
    g.players[1].orders = vec![o(Act::Reveal, 0)];
    g.resolve();
    assert!(!g.players[1].jail && said(&g, "reveal"));
}
#[test]
fn partners_who_leave_are_no_partners() {
    let mut g = game(5, Mode::Rivals, 6);
    on_trial(&mut g, 1);
    g.truces = vec![Truce { lead: 0, other: 1, due: 20, keep: None }];
    g.resolve();
    assert!(g.truces.is_empty() && said(&g, "truce_out"));
}
#[test]
fn whoever_stands_down_brings_the_actions_of_the_week() {
    let run = |posters: bool| {
        let mut g = game(5, Mode::Rivals, 6);
        g.letters = vec![Letter { from: 0, to: 1, kind: Act::Pact, yes: Some(true), void: "" }];
        g.players[0].orders = if posters { vec![o(Act::Posters, 2)] } else { vec![] };
        g.resolve();
        assert_eq!(g.players[0].boss, Some(1));
        g.players[1].votes
    };
    assert!(run(true) > run(false), "the posters work for the new team");
}
#[test]
fn whoever_resigned_leads_nothing() {
    let mut g = game(5, Mode::Rivals, 6);
    (g.players[1].votes, g.districts[3].share[1], g.districts[3].inf[1]) = (-50, 900, 9);
    g.resolve();
    assert!(g.players[1].press && g.districts.iter().all(|d| d.owner != Some(1)));
}
#[test]
fn in_a_duel_only_one_wins() {
    let mut g = game(2, Mode::Rivals, 24);
    g.players[0].votes = 300;
    g.resolve();
    assert_eq!(g.outcome.unwrap().winners, [0]);
}
#[test]
fn a_team_plays_together() {
    let mut g = game(4, Mode::Teams, 6);
    // Partners do not stop each other.
    let d = (0..16).find(|&d| g.districts[d].inf[0] > 0).unwrap();
    g.players[0].orders = vec![o(Act::Recruit, d)];
    g.players[2].orders = vec![o(Act::Block, d)];
    let before = g.districts[d].inf[0];
    g.resolve();
    assert!(g.districts[d].inf[0] > before && g.advice(0, 2).is_empty());
    // Losing the weakest does not help: 0 and 2 would have the better mean without 2.
    let mut g = game(4, Mode::Teams, 24);
    for (p, v) in [400, 300, 0, 300].into_iter().enumerate() { g.players[p].votes = v }
    g.players[2].press = true;
    g.resolve();
    assert_eq!(g.outcome.unwrap().winners, [1, 3]);
}
#[test]
fn people_are_asked_while_they_can_answer() {
    let mut g = game(5, Mode::Rivals, 24);
    let can = |g: &Game| g.allowed(0, &[], o(Act::Invite, 1), false);
    assert!(can(&g), "a bot answers at once");
    g.people = vec![true; 5];
    assert!(!can(&g));
}
#[test]
fn the_plan_survives_a_lost_connection() {
    let mut hub = Hub::new(3);
    let mut now = 1000;
    let send = |hub: &mut Hub, c: u64, v: Value, now: u64| -> Value {
        hub.receive(c, &v.to_string(), now);
        std::mem::take(&mut hub.out).into_iter().filter(|x| x.0 == 1).last().map_or(Value::Null, |x| serde_json::from_str(&x.1).unwrap())
    };
    let s = send(&mut hub, 1, json!({"m":"join","code":"","token":"secret-1","name":"A","look":1}), now);
    let code = s["code"].as_str().unwrap().to_string();
    send(&mut hub, 2, json!({"m":"join","code":code,"token":"secret-2","name":"B","look":1}), now);
    let mut s = send(&mut hub, 1, json!({"m":"start"}), now);
    while s["table"]["phase"] == "draft" {
        now += 1000;
        hub.tick(now);
        s = send(&mut hub, 1, json!({"m":"say","k":0,"t":null}), now);
    }
    send(&mut hub, 2, json!({"m":"orders","list":[{"a":"fund","t":0}],"ready":true}), now);
    hub.disconnect(2, now);
    now += 16_000;
    s = send(&mut hub, 1, json!({"m":"orders","list":[],"ready":true}), now);
    assert_eq!(s["table"]["phase"], "report");
    let seat = s["members"][1]["table"].as_u64();
    assert_eq!(seat, Some(0));
    // The week as it was played is in the log.
    hub.receive(2, "{}", now);
    let s = send(&mut hub, 2, json!({"m":"join","code":code,"token":"secret-2","name":"B","look":1}), now);
    drop(s);
    hub.receive(2, &json!({"m":"next"}).to_string(), now);
    let mine = std::mem::take(&mut hub.out).into_iter().filter(|x| x.0 == 2).last().map(|x| serde_json::from_str::<Value>(&x.1).unwrap()).unwrap();
    let ledger = mine["table"]["game"]["ledger"].to_string();
    assert!(ledger.contains("funds") && !ledger.contains("spent"), "{ledger}");
}
#[test]
fn an_accusation_is_no_proposal() {
    let mut g = game(5, Mode::Rivals, 6);
    g.people = vec![true; 5];
    (g.players[1].jail, g.players[0].secrets, g.players[0].dirt) = (true, 1, vec![("deal", 1, 0)]);
    g.set_orders(1, &[o(Act::Accuse, 0)], true);
    assert_eq!(g.players[1].orders.len(), 1);
    assert!(g.asks().is_empty());
    g.resolve();
    assert!(g.letters.is_empty() && said(&g, "accuse_ok"));
}
#[test]
fn judges_can_be_bribed() {
    let mut g = game(5, Mode::Rivals, 6);
    (g.players[1].secrets, g.players[1].dirt) = (2, vec![("deal", 1, 0); 2]);
    let ask = |g: &Game| g.allowed(0, &[], o(Act::Lean, 1), false);
    assert!(!ask(&g), "no case");
    g.players[1].case = Some(Case { step: 1, left: 2, why: "tip", by: None, finders: vec![], paid: 0, charges: vec![], trail: vec![], bought: 0 });
    assert!(!ask(&g), "nobody knows yet");
    g.players[1].case.as_mut().unwrap().step = 2;
    let (toll, harm) = (g.toll(1), g.harm(1));
    g.players[0].orders = vec![o(Act::Lean, 1)];
    assert_eq!(g.taken(2, o(Act::Lean, 1)), Some("gone"));
    let mut calm = g.clone();
    calm.players[0].orders.clear();
    (g.resolve(), calm.resolve());
    // This week already, and until the end. The one who paid has a secret more.
    assert!(g.players[1].votes < calm.players[1].votes);
    assert_eq!((g.players[1].case.as_ref().unwrap().bought, g.players[0].secrets), (1, 4));
    assert!(said(&g, "lean") && g.avenge(1).is_empty(), "nobody knows who did it");
    assert!(g.toll(1) > toll && g.harm(1) > harm);
    g.players[0].money = 50;
    // Then the judge, by somebody who has no case.
    assert!(g.players[1].case.as_ref().unwrap().step == 3 && ask(&g));
    g.players[0].case = g.players[1].case.clone();
    assert!(!ask(&g));
    // Too late if silence was bought for good: the money comes back.
    let mut g = game(5, Mode::Rivals, 6);
    (g.players[1].secrets, g.players[1].dirt) = (1, vec![("deal", 1, 0)]);
    g.players[1].case = Some(Case { step: 2, left: 1, why: "tip", by: None, finders: vec![], paid: 0, charges: vec![], trail: vec![], bought: 0 });
    (g.players[0].orders, g.players[1].orders) = (vec![o(Act::Lean, 1)], vec![o(Act::Bribe, 0)]);
    g.resolve();
    assert!(said(&g, "late") && g.players[0].secrets == 0);
}
#[test]
fn one_closet_for_old_and_new_skeletons() {
    let (mut old, mut new) = (0, 0);
    for seed in 0..200 {
        let mut g = game(5, Mode::Rivals, 6);
        g.rng.0 = seed;
        (g.players[1].secrets, g.players[1].dirt) = (3, vec![("deal", 1, 0); 3]);
        g.players[0].orders = vec![o(Act::Dig, 1)];
        g.resolve();
        if said(&g, "dig_new") {
            new += 1;
            // The proof waits too, until it is brought out.
            assert!(g.held(0, 1).is_empty() && g.players[1].case.is_none() && g.fresh(0, 1));
            g.players[0].orders = vec![o(Act::Reveal, 1)];
            g.resolve();
            assert!(g.players[1].case.is_some() && !g.fresh(0, 1));
        } else {
            old += 1;
            assert!(g.held(0, 1).len() == 1 && !g.fresh(0, 1));
        }
    }
    assert!((25..80).contains(&new) && old > new, "{new} {old}");
}
#[test]
fn whoever_runs_again_brings_faithful_activists() {
    let mut g = game(5, Mode::Rivals, 6);
    (g.players[1].press, g.players[1].cred, g.players[1].votes) = (true, COMEBACK, 0);
    for d in &mut g.districts { (d.inf[1], d.inf[0]) = (0, 2) }
    g.players[1].orders = vec![o(Act::Comeback, 0)];
    g.resolve();
    assert!(!g.players[1].press && g.players[1].votes > 100 && g.crew(1) > 0);
}

/// Nothing is forever: cooperation, deputies. But it costs votes and belief.
#[test]
fn agreements_can_be_broken() {
    let cooperate = || {
        let mut g = game(3, Mode::Rivals, 6);
        g.round = 6;
        (g.players[0].themes, g.players[1].themes) = (vec![1, 2, 3], vec![1, 4, 5]);
        g.truces.push(Truce { lead: 0, other: 1, due: 11, keep: None });
        g
    };
    let end = Order { a: Act::Break, t: 1 };
    let (mut a, mut b) = (cooperate(), cooperate());
    assert!(a.allowed(0, &[], end, false) && !a.allowed(0, &[], Order { a: Act::Break, t: 2 }, false));
    assert_eq!(a.price(0, end), 0);
    a.set_orders(0, &[end], false);
    assert_eq!(a.players[0].orders.len(), 1);
    a.resolve();
    b.resolve();
    assert!(a.truces.is_empty() && b.truces.len() == 1);
    assert!(a.players[0].votes < b.players[0].votes && a.players[0].faith < b.players[0].faith);
    assert!(a.avenge(1).contains(&0), "the other one can answer");
    // On the day of the promise, it is too late.
    let mut late = cooperate();
    late.round = 11;
    assert!(!late.allowed(0, &[], end, false));
    // A deputy too, on both sides, and then runs again if the first vote is still to come.
    for (who, t) in [(0, 1), (1, 0)] {
        let mut g = cooperate();
        g.truces.clear();
        (g.players[1].press, g.players[1].votes, g.players[1].boss, g.players[1].endorsed) = (true, 0, Some(0), Some(0));
        g.set_orders(who, &[Order { a: Act::Break, t }], false);
        g.resolve();
        assert_eq!((g.players[1].boss, g.deputies(0).len()), (None, 0), "asked by {who}");
        assert!(g.players[0].votes > 0 && g.log.iter().any(|l| l.k == "quit"));
        // Half of what the deputy brought leaves too.
        let mut g = cooperate();
        (g.players[0].votes, g.players[1].brought, g.players[1].press, g.players[1].boss) = (400, 200, true, Some(0));
        assert_eq!((g.parting(who, t as usize), g.parting(t as usize, who)), (100, 100));
    }
}

/// A person who wins gives the free seat alone: never to somebody who did not help, unless asked.
#[test]
fn the_mayor_decides_who_gets_the_last_seat() {
    for person in [true, false] {
        let mut g = game(4, Mode::Rivals, 20);
        g.people = vec![person, false, false, false];
        g.round = g.rounds;
        g.players[0].votes = 5000;
        g.resolve();
        let o = g.outcome.clone().unwrap();
        assert_eq!((o.mayor, o.deputies.len()), (Some(0), !person as usize));
        g.appoint(0, 2);
        assert!(g.outcome.unwrap().winners.contains(&2));
    }
}

/// People who cooperate do not attack each other in the open: they break up first.
#[test]
fn no_open_attack_on_a_partner() {
    let mut g = game(3, Mode::Rivals, 8);
    (g.players[0].themes, g.players[1].themes) = (vec![1, 2, 3], vec![1, 4, 5]);
    g.players[0].money = 90;
    g.players[0].files = [1, 2].map(|p| File { p, bones: vec![0], ..File::default() }).to_vec();
    let dig = |t| Order { a: Act::Reveal, t };
    assert!(g.allowed(0, &[], dig(1), false));
    g.truces.push(Truce { lead: 0, other: 1, due: 11, keep: None });
    assert!(!g.allowed(0, &[], dig(1), false) && g.allowed(0, &[], dig(2), false));
    assert!(g.allowed(0, &[], Order { a: Act::Smear, t: 1 }, false), "a rumour, in the shadows");
    assert!(g.allowed(0, &[], Order { a: Act::Dig, t: 1 }, false), "and a look into the closet");
    assert_eq!(g.advice(0, 1), vec![(None, "partner")]);
}

/// One rule for all dirty money, and punishments that add up.
#[test]
fn dirty_money_leaves_traces() {
    assert_eq!(DEALS.map(traces), [1, 2, 4]);
    let mut g = game(3, Mode::Rivals, 6);
    g.players[0].orders = (0..3).map(|t| o(Act::Deal, t)).collect();
    let hoped: i32 = g.players[0].orders.iter().map(|&x| g.sin(0, x)).sum();
    g.resolve();
    assert_eq!((hoped, g.players[0].secrets), (7, 7));
    assert!([Act::Smear, Act::Rig, Act::Frame, Act::Lean].map(|a| g.sin(0, o(a, 1))) == [0, 1, 2, 4]);
    // The same crime, again and again.
    let price: Vec<_> = (0..3).map(|n| { g.players[0].record = n; (g.harm(0), g.fine(0)) }).collect();
    assert!(price.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 < w[1].1), "{price:?}");
}

/// A deputy can be searched, judged and jailed, and the candidate pays too.
#[test]
fn the_police_visit_deputies() {
    let mut g = game(5, Mode::Rivals, 8);
    (g.players[1].press, g.players[1].boss, g.players[1].helped) = (true, Some(2), vec![2]);
    (g.players[1].secrets, g.players[1].dirt, g.players[1].money) = (RESIGN_AT, vec![("deal", 1, 0); RESIGN_AT as usize], 20);
    g.players[1].case = Some(Case { step: 1, left: 2, why: "probe", by: Some(0), finders: vec![], paid: 0, charges: vec![], trail: vec![], bought: 0 });
    g.players[2].votes = 200;
    assert!(!g.allowed(0, &[], o(Act::Raid, 1), false), "no proof yet");
    g.players[0].files = vec![File { p: 1, week: g.round, dirt: vec![("deal", 1, 0)], bones: vec![], quiet: vec![] }];
    g.districts[0].owner = Some(0);
    g.districts[0].sector = WORKS;
    assert!(g.allowed(0, &[], o(Act::Raid, 1), false));
    g.set_orders(0, &[o(Act::Raid, 1)], false);
    g.resolve();
    assert!(g.log.iter().any(|l| l.k == "shade" && l.p == Some(2) && l.n > 2), "{:?}", g.log);
    assert!(g.players[1].case.as_ref().map_or(false, |c| c.step == 3), "a step on its own, another with the police");
}

/// The police come: the case is with the police, not with the press. A second time, it goes to the judge.
#[test]
fn the_police_open_the_case_at_the_police() {
    let mut g = game(5, Mode::Rivals, 8);
    (g.players[1].secrets, g.players[1].dirt) = (1, vec![("deal", 1, 0)]);
    g.players[0].files = vec![File { p: 1, week: g.round, dirt: vec![("deal", 1, 0)], bones: vec![], quiet: vec![] }];
    (g.districts[0].owner, g.districts[0].sector) = (Some(0), WORKS);
    assert!(!g.corrupt(1), "nobody to bribe yet");
    g.set_orders(0, &[o(Act::Raid, 1)], false);
    g.resolve();
    assert_eq!(g.players[1].case.as_ref().map(|c| c.step), Some(2), "{:?}", g.log);
    assert!(g.corrupt(1));
}

/// Somebody who arrives during the first week is press, and does not stop the game.
#[test]
fn late_in_the_first_week() {
    let people: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&people, Mode::Rivals, 24, 44, 6, 5);
    let late = g.add_press("Late".into(), 0);
    (0..3).for_each(|_| g.resolve());
    assert!(g.players[late].press && g.players[late].bones.is_empty() && g.players[0].bones.len() == 3);
}

/// Two people bring the same scandal out: the one with the better reputation wins more voters, wherever they sit.
#[test]
fn voters_go_to_the_best_reputation() {
    let won = |first: usize, second: usize, honest: usize| {
        let mut g = game(4, Mode::Rivals, 6);
        for p in [first, second] {
            g.players[p].files = vec![File { p: 3, bones: vec![0, 160], ..File::default() }];
            g.players[p].orders = vec![o(Act::Reveal, 3)];
        }
        let other = first + second - honest;
        (g.players[other].record, g.players[other].faith) = (2, 20);
        g.resolve();
        g.players.iter_mut().for_each(|q| q.orders.clear());
        g.resolve();
        let gain = |p: usize| g.ledger[p].iter().filter(|l| l.0 == "spoils").map(|l| l.1).sum::<i32>() + g.log.iter().filter(|l| l.k == "spoils" && l.p == Some(p as u8)).map(|l| l.n).sum::<i32>();
        (gain(honest), gain(other))
    };
    for (a, b, honest) in [(0, 1, 0), (0, 1, 1), (1, 2, 2)] {
        let (good, bad) = won(a, b, honest);
        assert!(good > bad && bad > 0, "{good} {bad}");
    }
}

/// Coming clean removes one fresh skeleton each time, three times a week, while it is recent.
/// Money buys neither the older ones nor the old stories.
#[test]
fn coming_clean_only_works_soon() {
    let week = |dirt: &[Dirt], money: i32, times: usize| {
        let mut g = game(4, Mode::Rivals, 10);
        (g.players[0].secrets, g.players[0].dirt) = (dirt.len() as i32, dirt.to_vec());
        (g.players[0].bones, g.players[0].money) = (vec![0, 160, 320], money);
        g.set_orders(0, &vec![o(Act::Clean, 0); times], false);
        let (n, spent) = (g.players[0].orders.len(), g.spent(0, &g.players[0].orders));
        g.resolve();
        assert_eq!(g.players[0].bones, [0, 160, 320], "the past stays");
        let left: Vec<u32> = g.players[0].dirt.iter().filter(|d| d.1 < 10).map(|d| d.1).collect();
        (n, spent, left)
    };
    assert_eq!(week(&[("deal", 9, 0), ("deal", 7, 0), ("deal", 6, 0)], 100, 1), (1, 9, vec![9, 6]), "the most urgent first");
    assert_eq!(week(&[("deal", 9, 0), ("deal", 7, 0), ("deal", 6, 0)], 100, 3), (2, 18, vec![6]), "week 6 is too old");
    assert_eq!(week(&[("deal", 9, 0); 5], 100, 5), (3, 27, vec![9, 9]), "three times at most");
    assert_eq!(week(&[("deal", 9, 0); 5], 20, 5).0, 2, "as many as the money allows");
    assert_eq!(week(&[("planted", 2, 0), ("deal", 0, 0)], 100, 5), (1, 0, vec![0]), "what others planted goes at any time");
    assert_eq!(week(&[], 100, 5).0, 1, "nothing to hide");
}

/// A look that fails does not erase a proof that still counts; one that is settled goes away.
#[test]
fn a_failed_look_keeps_the_proof() {
    let (mut kept, mut failed) = (0, 0);
    for seed in 0..60 {
        let mut g = game(4, Mode::Rivals, 12);
        g.rng = magouilles_core::rng::Rng(seed);
        (g.players[1].secrets, g.players[1].dirt) = (1, vec![("deal", 1, 0)]);
        g.players[0].files = vec![];
        let look = |g: &mut Game| { g.players[0].orders = vec![o(Act::Probe, 1)]; g.resolve() };
        look(&mut g);
        if !g.proof(0, 1) { continue }
        look(&mut g);
        if g.players[1].dirt.contains(&("deal", 1, 0)) && g.log.iter().any(|l| l.k == "probe_no" && l.p == Some(0)) {
            failed += 1;
            kept += g.proof(0, 1) as i32;
        }
    }
    assert!(failed > 3 && kept == failed, "{kept} of {failed}");
}
/// A new case ends the calm bought with the last one: there is something to find again.
#[test]
fn a_new_case_can_be_investigated() {
    let mut g = game(4, Mode::Rivals, 12);
    (g.players[1].secrets, g.players[1].dirt) = (3, vec![("deal", 1, 0); 3]);
    g.players[1].peace = 14;
    assert_eq!(g.found(1), 0);
    (g.players[2].press, g.players[2].jail) = (true, true);
    g.players[2].orders = vec![o(Act::Accuse, 1)];
    g.resolve();
    assert!(g.players[1].case.is_some() && g.found(1) > 0);
}

/// Each floor makes the next one more expensive. The company of a friend is cheap and fast, and leaves a skeleton.
#[test]
fn a_friend_is_never_free() {
    let mut g = game(4, Mode::Rivals, 10);
    g.deck[9] = Event::Boom;
    g.districts.iter_mut().for_each(|d| (d.owner, d.level) = (None, 0));
    (g.districts[1].owner, g.districts[1].level) = (Some(0), 3);
    (g.districts[2].owner, g.districts[3].owner) = (Some(0), Some(0));
    (g.districts[2].share[0], g.districts[3].share[0]) = (600, 600);
    (g.players[0].money, g.players[0].secrets, g.players[0].dirt) = (60, 0, vec![]);
    let extra = g.floors(0) - g.has(0, TECH) as i32;
    assert_eq!((g.floors(0), g.price(0, o(Act::Build, 2)), g.price(0, o(Act::Favor, 2))), (3, 3 + extra, (3 + extra) / 3));
    // One building site a week in each district.
    g.set_orders(0, &[o(Act::Build, 2), o(Act::Favor, 2), o(Act::Favor, 3)], false);
    assert_eq!(g.players[0].orders, [o(Act::Build, 2), o(Act::Favor, 3)]);
    g.resolve();
    assert_eq!((g.districts[2].level, g.districts[3].level), (1, 2), "two floors at once");
    assert_eq!((g.players[0].secrets, &g.players[0].dirt[0].0, g.players[0].dirt[0].1), (1, &"favor", 10));
    assert_eq!(g.amends(0)[0].0, PAY_BACK.0 + g.floors(0), "a building is hard to hide");
    // The others see the floors, not the skeleton.
    let seen = |me: usize| g.view(me, false)["players"][0]["dirt"].to_string().contains("favor");
    assert!(seen(0) && !seen(1), "a secret is out");
}

/// Each bribe has its own name: one for all the traces of the same deal, another for the next deal.
#[test]
fn each_bribe_has_a_name() {
    let mut g = game(4, Mode::Rivals, 10);
    for p in 0..2 { g.set_orders(p, &[o(Act::Deal, 2)], false) }
    g.resolve();
    let name = |p: usize| g.players[p].dirt.iter().map(|d| d.2).collect::<Vec<_>>();
    let (a, b) = (name(0), name(1));
    assert!(a.len() > 1 && a.iter().all(|n| *n == a[0]) && a[0] != b[0], "{a:?} {b:?}");
}

/// A false rumour: 1 vote a week for 6 weeks, or a single week after a complaint. The same victim, only every 6 weeks.
#[test]
fn a_false_rumour_has_a_fixed_price() {
    for (sue, weeks) in [(false, 6), (true, 1)] {
        let mut g = game(4, Mode::Rivals, 5);
        (g.players[0].money, g.players[1].money, g.players[1].votes, g.deck) = (60, 60, 900, vec![Event::Boom; 24]);
        g.players[1].bones.clear();
        g.set_orders(0, &[o(Act::Smear, 1)], false);
        assert_eq!(g.players[0].orders.len(), 1);
        g.resolve();
        g.players[0].money = 60;
        assert_eq!(g.taken(0, o(Act::Smear, 1)), Some("told"));
        assert!(g.taken(0, o(Act::Smear, 2)).is_none() && g.taken(2, o(Act::Smear, 1)).is_none());
        if sue { g.set_orders(1, &[o(Act::Sue, 0)], false) }
        let mut lost = vec![];
        for _ in 0..8 {
            g.resolve();
            lost.push(g.ledger[1].iter().filter(|l| l.0 == "scar").map(|l| l.1).sum::<i32>());
            assert_eq!(g.taken(0, o(Act::Smear, 1)).is_none(), g.round >= 11, "{}", g.round);
        }
        assert_eq!(lost.iter().filter(|n| **n < 0).count(), weeks, "{lost:?}");
        // The more votes, the more it costs; after a complaint, a single vote.
        if sue { assert_eq!(lost[0], -1) } else { assert!(lost.iter().take(6).all(|&n| (-9..=-4).contains(&n)), "{lost:?}") }
    }
}

/// A complaint brings the police to one's own closet too: no risk with nothing inside.
#[test]
fn a_complaint_is_a_risk() {
    let start = |bones: &[u16], seed: u64| {
        let mut g = game(4, Mode::Rivals, 5);
        (g.players[0].money, g.players[1].money, g.players[1].votes, g.deck) = (60, 60, 900, vec![Event::Boom; 24]);
        (g.players[1].bones, g.rng) = (bones.to_vec(), magouilles_core::rng::Rng(seed));
        g.set_orders(0, &[o(Act::Smear, 1)], false);
        g.resolve();
        assert!(g.players[1].story.as_ref().unwrap().fake);
        g
    };
    let sue = |mut g: Game| { g.set_orders(1, &[o(Act::Sue, 0)], false); g.resolve(); g };
    assert_eq!([0, 1, 2, 3].map(|n| start(&[0, 160, 320][..n], 1).search(1)), [0, 15, 30, 45]);
    assert!((0..60).all(|s| { let g = sue(start(&[], s)); g.players[1].story.is_none() && !g.log.iter().any(|l| l.k.starts_with("search")) }));
    // One skeleton comes out next week, and whoever spread the rumour is named, but has a part of the votes.
    let all: Vec<_> = (0..200).map(|s| sue(start(&[0, 160, 320], s))).collect();
    let found: Vec<_> = all.iter().filter(|g| g.players[1].story.is_some()).collect();
    assert!((60..120).contains(&found.len()), "{}", found.len());
    for g in &all {
        assert!(g.log.iter().any(|l| l.k == "sue" && l.t == Some(0)));
        assert_eq!(g.log.iter().any(|l| l.k == "search"), g.players[1].story.is_some());
    }
    let mut g = found[0].clone();
    let s = g.players[1].story.clone().unwrap();
    assert!(!s.fake && (s.why, s.by, s.bones.len(), g.players[1].bones.len()) == ("search", Some(0), 1, 2));
    g.resolve();
    assert!(g.log.iter().any(|l| l.k == "spoils" && l.p == Some(0)));
    // A bribe hidden since then: a case, with the police at once.
    let case = (0..60).find_map(|s| {
        let mut g = start(&[], s);
        (g.players[1].secrets, g.players[1].dirt) = (1, vec![("deal", 2, 0)]);
        Some(sue(g)).filter(|g| g.players[1].case.is_some())
    }).unwrap();
    let c = case.players[1].case.as_ref().unwrap();
    assert_eq!((c.step, c.why, &c.finders[..]), (2, "search", &[0][..]));
}

/// No money wasted: a gift larger than what is broken is not proposed, except in a crisis.
#[test]
fn a_gift_fits_what_is_broken() {
    let mut g = game(5, Mode::Rivals, 6);
    g.players[0].money = 100;
    for (city, sizes) in [(4, 3), (7, 2), (8, 1), (10, 0)] {
        g.city = city;
        assert!(g.need() == 0);
        assert_eq!((0..3).filter(|&t| g.allowed(0, &[], o(Act::Relief, t), false)).count(), sizes, "health {city}");
    }
}
