//! False cases: a rumour, the police, the judge, and who pays when the lie comes out.
use magouilles_core::game::*;

fn o(a: Act, t: usize) -> Order { Order { a, t: t as u8 } }
fn said(g: &Game, k: &str, p: usize) -> Option<i32> { g.log.iter().find(|l| l.k == k && l.p == Some(p as u8)).map(|l| l.n) }
/// Six honest candidates. The first four each lead a Services district.
fn game(week: u32, faith: i32) -> Game {
    let people: Vec<_> = (0..6).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&people, Mode::Rivals, 24, 44, 6, 5);
    g.no_corp();
    (g.round, g.deck) = (week, vec![Event::Boom; 24]);
    for p in 0..6 {
        g.players[p].themes = (0..3).map(|k| (p + k) as u8).collect();
        (g.players[p].votes, g.players[p].money, g.players[p].bones) = (1000, 200, vec![0, 160, 320]);
    }
    g.electors = 100_000;
    g.players[5].faith = faith;
    lead(&mut g);
    g
}
fn lead(g: &mut Game) {
    for p in 0..4 { (g.districts[p].sector, g.districts[p].owner, g.districts[p].share[p]) = (WORKS, Some(p as u8), 900) }
}
/// One week, and nobody forgets their district nor what people think of the last one.
fn week(g: &mut Game, orders: &[(usize, Order)]) {
    let faith = g.players[5].faith;
    for &(p, x) in orders {
        assert!(g.allowed(p, &g.players[p].orders, x, false), "{p} {x:?} week {}", g.round);
        g.players[p].orders.push(x);
    }
    g.resolve();
    lead(g);
    if g.players[5].sham.is_some() { g.players[5].faith = faith }
}
/// Rumour by 0, police by 1, judge by 2: the case is with the judge.
fn at_the_judge(faith: i32) -> Game {
    // The police see through it, or not: try until they do not.
    (0..200).map(|seed| {
        let mut g = game(6, faith);
        g.rng = magouilles_core::rng::Rng(seed);
        week(&mut g, &[(0, o(Act::Smear, 5))]);
        week(&mut g, &[(1, o(Act::Raid, 5))]);
        week(&mut g, &[(2, o(Act::Raid, 5))]);
        g
    }).find(|g| g.players[5].sham.as_ref().map_or(false, |s| s.step == 3)).unwrap()
}

#[test]
fn a_rumour_is_enough_for_the_police() {
    let mut g = game(6, 60);
    assert!(!g.allowed(1, &[], o(Act::Raid, 5), false), "no proof, no rumour: no police");
    week(&mut g, &[(0, o(Act::Smear, 5))]);
    assert!(g.lead(5) && g.allowed(1, &[], o(Act::Raid, 5), false));
    assert!(!g.allowed(4, &[], o(Act::Raid, 5), false), "the police only listen to those who lead a Services district");
    let mut guilty = g.clone();
    week(&mut g, &[(1, o(Act::Raid, 5))]);
    // The same with somebody who does hide something: nobody else can tell the difference.
    (guilty.players[5].secrets, guilty.players[5].dirt) = (1, vec![("deal", 2, 0)]);
    week(&mut guilty, &[(1, o(Act::Raid, 5))]);
    assert!(g.players[5].case.is_none() && g.shaky(5) && guilty.players[5].case.as_ref().unwrap().step == 2 && guilty.shaky(5));
    let [a, b] = [&g, &guilty].map(|g| { let v = g.view(3, false); let p = v["players"][5].clone(); (p["bench"].clone(), p["trail"].clone(), p["shaky"].clone(), p["honesty"].clone(), p["hot"].clone(), p["advice"].clone(), v["log"].as_array().unwrap().iter().filter(|l| l["k"] == "raid_lead").count()) });
    assert_eq!(a, b);
    // The one who made it up wins votes too when it was true.
    assert_eq!(guilty.players[5].case.as_ref().unwrap().finders, [1, 0]);
}

#[test]
fn the_truth_at_the_police_costs_a_fine() {
    let mut g = game(6, 100);
    (g.players[5].faith, g.rng) = (100, magouilles_core::rng::Rng(1));
    week(&mut g, &[(0, o(Act::Smear, 5))]);
    week(&mut g, &[(1, o(Act::Raid, 5))]);
    assert_eq!(g.odds(5, 2, true), g.players[5].faith / 2);
    g.players[5].orders = vec![o(Act::Clean, 0), o(Act::Sue, 0)];
    assert_eq!((g.odds(5, 2, true), g.odds(5, 2, false)), ((g.players[5].faith / 2 + 40).min(95), g.players[5].faith / 2), "others do not see what the victim prepares");
    g.players[5].orders.clear();
    // Whatever the dice say, one of these weeks shows the truth.
    let (g, votes) = (0..50).map(|s| { let mut h = g.clone(); h.rng = magouilles_core::rng::Rng(s); let v = h.players[0].votes; week(&mut h, &[(5, o(Act::Clean, 0)), (5, o(Act::Sue, 0))]); (h, v) }).find(|(h, _)| said(h, "truth", 5).is_some()).unwrap();
    assert_eq!(said(&g, "fined", 0), Some((votes - 3) * 3 / 100));
    assert_eq!(said(&g, "fined", 1).map(|n| n / 10), Some(2), "2% for whoever only sent the police");
    assert!(g.players[5].sham.is_none() && g.players[0].case.is_none() && g.players[1].case.is_none());
    assert!(g.avenge(5).contains(&0) && g.avenge(5).contains(&1));
    assert!(!g.allowed(3, &[], o(Act::Smear, 5), false), "nobody believes another rumour for six weeks");
}

#[test]
fn without_anybody_at_the_judge_it_ends() {
    let mut g = (0..50).map(|s| { let mut g = game(6, 5); g.rng = magouilles_core::rng::Rng(s); week(&mut g, &[(0, o(Act::Smear, 5))]); week(&mut g, &[(1, o(Act::Raid, 5))]); week(&mut g, &[]); g }).find(|g| g.players[5].sham.is_some()).unwrap();
    week(&mut g, &[]);
    assert!(said(&g, "dropped", 5).is_some() && !g.shaky(5) && said(&g, "fined", 0).is_none());
}

#[test]
fn the_truth_at_the_judge_sends_them_there() {
    // One person did everything, or three did one thing each: the punishments add up.
    let g = at_the_judge(40);
    let mut g = (0..50).map(|s| { let mut h = g.clone(); h.rng = magouilles_core::rng::Rng(s); week(&mut h, &[]); h }).find(|h| said(h, "truth", 5).is_some()).unwrap();
    for (p, secrets) in [(0, 2), (1, 1), (2, 1)] {
        let c = g.players[p].case.as_ref().unwrap();
        assert!(c.step == 3 && c.why == "truth" && c.finders == [5] && c.charges.len() == 1 && g.players[p].real() == secrets, "{p}");
    }
    // Silence can still be bought, a rival can still bribe the judge, and the trial comes at the end of the week.
    assert!(g.allowed(0, &[], o(Act::Bribe, 0), false) && g.allowed(0, &[], o(Act::Confess, 0), false) && g.allowed(3, &[], o(Act::Lean, 0), false));
    let votes = g.players[5].votes;
    week(&mut g, &[]);
    assert!(said(&g, "trial", 0).unwrap() > said(&g, "trial", 1).unwrap() && g.players[5].votes > votes);
}

#[test]
fn an_innocent_comes_back_with_everything() {
    let g = at_the_judge(5);
    let mut g = (0..50).map(|s| { let mut h = g.clone(); h.rng = magouilles_core::rng::Rng(s); h.players[5].meeting = Some((0, 12)); week(&mut h, &[(3, o(Act::Lean, 5)), (5, o(Act::CallOff, 0))]); h }).find(|h| h.players[5].cell.is_some()).unwrap();
    assert!(g.players[5].meeting.is_none());
    let (jailed, before) = (g.round - 1, said(&g, "wrong", 5).unwrap() * 100 / 15);
    let until = g.players[5].cell.as_ref().unwrap().until;
    assert!((3..=6).contains(&(until - jailed)), "{jailed} {until}");
    // Still a candidate, with two actions and no meeting.
    assert!(!g.players[5].press && !g.players[5].jail && g.max(5) == CELL && !g.allowed(5, &[], o(Act::Rally, 0), false) && g.allowed(5, &[], o(Act::Recruit, 0), false));
    assert!(g.view(0, false)["players"][5]["cell"] == true && g.view(0, false)["players"][5]["cried"].is_null(), "nobody knows when it ends");
    week(&mut g, &[(5, o(Act::Plead, 0))]);
    assert!(g.players[5].cell.as_ref().unwrap().until == until - 1 && !g.allowed(5, &[], o(Act::Plead, 0), false));
    (0..5).for_each(|p| g.players[p].votes = 1500);
    while g.players[5].cell.is_some() { week(&mut g, &[]) }
    assert_eq!(g.round, until, "out one week earlier");
    assert!(g.players[5].faith >= 95 && g.players[5].votes >= before * 14 / 10, "{} {before}", g.players[5].votes);
    // Everybody who took part, and one more charge for the innocent. The bribe was already in the closet.
    for (p, charges, secrets) in [(0, 2, 2), (1, 2, 1), (2, 2, 1), (3, 2, 4)] {
        let c = g.players[p].case.as_ref().unwrap();
        assert!(c.step == 3 && c.charges.len() == charges && g.players[p].real() == secrets, "{p} {:?} {}", c.charges, g.players[p].real());
    }
}

#[test]
fn a_second_deputy_brings_half() {
    let mut g = game(10, 80);
    let (alone, _) = g.transfer(1, 0);
    (g.players[2].press, g.players[2].boss) = (true, Some(0));
    assert_eq!(g.transfer(1, 0).0, alone / 2);
}
