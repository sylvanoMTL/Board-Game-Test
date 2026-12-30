//! What is each action worth? Many games with the settings of the menu, where each bot loves or refuses
//! one action, drawn at random. A measure, not a check:
//! GAMES=10000 cargo test --release -p magouilles-core --test survey -- --ignored --nocapture
//! To look closer: ACTS=Recruit,Posters PLAYERS=4
use magouilles_core::{bot, game::*, rng::Rng};
use std::collections::BTreeMap;

const TRIED: [Act; 36] = [
    Act::Campaign, Act::Recruit, Act::Build, Act::Block, Act::Rally, Act::Meeting, Act::Posters, Act::Divert, Act::Expert,
    Act::Agent, Act::Poll, Act::Fund, Act::Donor, Act::Kickback, Act::Deal, Act::Foreign, Act::Propaganda, Act::Export,
    Act::Serve, Act::Relief, Act::Exploit, Act::Clean, Act::Cover, Act::Probe, Act::Raid, Act::Dig, Act::Reveal, Act::Fan,
    Act::Smear, Act::Rig, Act::Frame, Act::Lean, Act::Twist, Act::Invite, Act::Promise, Act::Trust,
];

type Sums = BTreeMap<String, [f64; 3]>;
/// Games, wins, and the wins that luck alone would give.
fn add(sum: &mut Sums, k: String, x: [f64; 3]) {
    let e = sum.entry(k).or_default();
    (0..3).for_each(|i| e[i] += x[i]);
}

fn play(seed: u64, tried: &'static [Act], players: Option<usize>, sum: &mut Sums) {
    let mut rng = Rng(seed * 7919 + 1);
    let n = players.unwrap_or([2, 3, 4, 4, 5, 6, 8, 8, 12, 16][rng.below(10)]);
    let (rounds, size, actions, level) = ([12, 16, 24, 24][rng.below(4)], [33, 44, 44, 55, 66][rng.below(5)], [4, 6, 6, 8][rng.below(4)], 1 + rng.below(2));
    let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, rounds, size, actions, seed);
    if rng.below(4) > 0 { g.no_corp() }
    let what: Vec<_> = (0..n).map(|_| (rng.below(tried.len()), rng.below(3))).collect();
    for (p, &(k, how)) in what.iter().enumerate() {
        g.players[p].style = Some(match how { 0 => (bot::STYLES[k % 6], bot::TASTE), 1 => (std::slice::from_ref(&tried[k]), 5), _ => (std::slice::from_ref(&tried[k]), -400) });
    }
    let mut used = vec![BTreeMap::<String, f64>::new(); n];
    let (mut leads, mut top, mut half) = (0.0, 99, None);
    while g.outcome.is_none() {
        // Like in a real game: not always the same one first.
        let mut turn: Vec<usize> = (0..n).collect();
        rng.shuffle(&mut turn);
        for &p in &turn {
            let o = bot::orders(&g, p, false, level, &mut rng);
            g.set_orders(p, &o, false);
            for o in &g.players[p].orders { *used[p].entry(format!("{:?}", o.a)).or_default() += 1.0 }
        }
        turn.iter().for_each(|&p| bot::answer(&mut g, p, level, &mut rng));
        g.resolve();
        if let Some(l) = g.active().into_iter().max_by_key(|&p| g.players[p].votes) {
            leads += (l != top) as i32 as f64;
            top = l;
            if g.round == rounds / 2 { half = Some(l as u8) }
        }
    }
    let o = g.outcome.as_ref().unwrap();
    for k in ["all".into(), format!("{n:>2} players"), format!("{rounds} weeks"), format!("size {size}"), format!("{actions} actions"), format!("level {level}")] {
        add(sum, format!("end {k}: {}", if g.city <= 0 { "city fell" } else { "vote" }), [1.0, leads, g.city as f64]);
    }
    if o.firsts.is_empty() { return }
    let fair = o.firsts.len() as f64 / n as f64;
    if let Some(h) = half { add(sum, format!("leader at half, {n:>2} players"), [1.0, o.firsts.contains(&h) as i32 as f64, fair]) }
    for p in 0..n {
        let won = o.firsts.contains(&(p as u8)) as i32 as f64;
        let (k, how) = what[p];
        let kind = match how { 0 => format!("style {}", k % 6), 1 => format!("loves {:?}", tried[k]), _ => format!("never {:?}", tried[k]) };
        for k in [kind, format!("place {p} of {n:>2}"), format!("jail {}", g.players[p].jail)] { add(sum, k, [1.0, won, fair]) }
        // How often by the winners, and by the others.
        for (k, v) in &used[p] { add(sum, format!("used {k}"), [0.0, v * won, v * (1.0 - won)]) }
        add(sum, "used".into(), [0.0, won, 1.0 - won]);
    }
}

#[test]
#[ignore = "a measure, not a check"]
fn value_of_each_action() {
    let games: u64 = std::env::var("GAMES").map_or(400, |m| m.parse().unwrap());
    let players = std::env::var("PLAYERS").ok().map(|x| x.parse().unwrap());
    // All of them, or a few.
    let list = std::env::var("ACTS").unwrap_or_default();
    let tried: &'static [Act] = TRIED.into_iter().filter(|a| list.is_empty() || list.split(',').any(|x| x == format!("{a:?}"))).collect::<Vec<_>>().leak();
    let parts: Vec<Sums> = std::thread::scope(|s| {
        let work: Vec<_> = (0..4).map(|c| s.spawn(move || { let mut x = Sums::new(); (0..games / 4).for_each(|i| play(4 * i + c, tried, players, &mut x)); x })).collect();
        work.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut sum = Sums::new();
    for (k, v) in parts.into_iter().flatten() { add(&mut sum, k, v) }
    let all = sum["used"];
    for (k, v) in &sum {
        if k.starts_with("end") { println!("{k}: {} games, {:.1} changes of leader, city {:.1}", v[0], v[1] / v[0], v[2] / v[0]) }
        else if k.starts_with("used") { println!("{k}: winners {:.2} times a game, others {:.2}", v[1] / all[1], v[2] / all[2]) }
        // 100 is what luck alone gives.
        else { println!("{k}: {:.0} (± {:.0}, {} times)", 100.0 * v[1] / v[2], 100.0 * v[1].sqrt().max(1.0) / v[2], v[0]) }
    }
}
