//! How many candidates are still in the race, week after week, and why the others left. A measure, not a check.
use magouilles_core::{bot, game::*, rng::Rng};
use std::collections::BTreeMap;

#[test]
#[ignore = "a measure, not a check"]
fn still_in_the_race() {
    let games: u64 = std::env::var("GAMES").map_or(200, |m| m.parse().unwrap());
    for (n, size, level) in [(8, 46, 0), (8, 46, 1), (8, 46, 2), (5, 44, 1), (16, 66, 1), (16, 66, 2)] {
        let run = |c: u64| {
            let (mut alive, mut why) = (vec![0; 25], BTreeMap::new());
            for seed in (0..games / 4).map(|i| 4 * i + c) {
                let people: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
                let mut g = Game::new(&people, Mode::Rivals, 24, size, 8, seed);
                g.no_corp();
                let mut rng = Rng(seed);
                while g.outcome.is_none() {
                    for p in 0..n { let o = bot::orders(&g, p, false, level, &mut rng); g.set_orders(p, &o, false); }
                    (0..n).for_each(|p| bot::answer(&mut g, p, level, &mut rng));
                    let (week, before) = (g.round as usize, g.active().len());
                    g.resolve();
                    alive[week] += g.active().len();
                    for w in &g.city_why { *why.entry((w.0, 50)).or_insert(0) += w.1 }
                    // Many started: never fewer than three before the first vote.
                    assert!(week >= 20 || g.active().len() >= before.min(3), "seed {seed} week {week}");
                    for l in g.log.iter().filter(|l| matches!(l.k, "join" | "jail" | "resign" | "broke" | "comeback" | "quit" | "first_out")) {
                        *why.entry((l.k, (week / 4 * 4).min(20))).or_insert(0) += 1;
                    }
                    if g.log.iter().any(|l| l.k == "jail") && g.players.iter().all(|q| q.press) { alive[0] += 1 }
                }
                *why.entry((if g.round > 21 { "second round" } else if g.round < 20 { "city fell" } else { "one round" }, 24)).or_insert(0) += 1;
            }
            (alive, why)
        };
        let parts: Vec<_> = std::thread::scope(|s| (0..4).map(|c| s.spawn(move || run(c))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let mean = |w: usize| parts.iter().map(|p| p.0[w]).sum::<usize>() as f32 / games as f32;
        let mut why = BTreeMap::new();
        for (k, v) in parts.iter().flat_map(|p| &p.1) { *why.entry(k).or_insert(0) += v }
        println!("alive, {n} players level {level}: {}", [5, 8, 11, 14, 17, 20, 21, 24].map(|w| format!("w{w} {:.1}", mean(w))).join(", "));
        println!("   who left, from week: {:?}", why.iter().map(|(k, v)| (k.0, k.1, *v as f32 / games as f32)).collect::<Vec<_>>());
    }
}
