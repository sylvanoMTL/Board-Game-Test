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
                    // What the police, the judge and the lies did in a whole game.
                    for l in g.log.iter().filter(|l| matches!(l.k, "smear" | "sue" | "raid_ok" | "raid_no" | "raid_lead" | "push_lead" | "dropped" | "wrong" | "release" | "summon" | "trial" | "confess" | "judge")) {
                        *why.entry((l.k, 99)).or_insert(0) += 1;
                    }
                    for l in g.log.iter().filter(|l| l.k == "truth") { *why.entry((if l.t == Some(3) { "truth at the judge" } else { "truth at the police" }, 99)).or_insert(0) += 1 }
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

/// One person plays in a given way against 7 bots: what the false cases do to them.
#[test]
#[ignore = "a measure, not a check"]
fn honest_or_liar() {
    let games: u64 = std::env::var("GAMES").map_or(200, |m| m.parse().unwrap());
    for way in ["bot", "clean", "passive", "liar", "prober"] {
        let run = |c: u64| {
            let mut all: BTreeMap<&'static str, f32> = BTreeMap::new();
            for seed in (0..games / 4).map(|i| 4 * i + c) {
                let people: Vec<_> = (0..8).map(|i| (format!("P{i}"), 0)).collect();
                let mut g = Game::new(&people, Mode::Rivals, 24, 46, 8, seed);
                g.no_corp();
                let mut rng = Rng(seed);
                while g.outcome.is_none() {
                    for p in 0..8 {
                        let mut o = bot::orders(&g, p, false, 1, &mut rng);
                        if p == 0 && way != "bot" {
                            o.retain(|&x| g.sin(0, x) == 0);
                        }
                        if p == 0 && way == "passive" {
                            o.retain(|x| x.a != Act::Sue && x.a != Act::Clean);
                        }
                        if p == 0 && matches!(way, "liar" | "prober") && !g.players[0].press {
                            // Always a rumour, or an investigation, about somebody ahead, then the police, then the judge.
                            let mut l: Vec<usize> = (1..8).filter(|&t| !g.players[t].press).collect();
                            l.sort_by_key(|&t| -g.polls[t]);
                            let trick = if way == "liar" { Act::Smear } else { Act::Probe };
                            let lies = [Act::Raid, trick].into_iter().filter_map(|a| l.iter().map(|&t| Order { a, t: t as u8 }).find(|&x| g.allowed(0, &[], x, false)));
                            o = lies.collect::<Vec<_>>().into_iter().chain(o).collect();
                        }
                        g.set_orders(p, &o, false);
                    }
                    (0..8).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                    g.resolve();
                    for l in &g.log {
                        let (mine, me) = (l.p == Some(0), l.t == Some(0));
                        let k = match l.k {
                            "smear" | "sue" | "raid_ok" | "raid_no" | "raid_lead" | "push_lead" if me => l.k,
                            "dropped" | "wrong" | "release" | "jail" | "fined" | "summon" | "trial" if mine => l.k,
                            "truth" if mine => if l.t == Some(3) { "truth judge" } else { "truth police" },
                            _ => continue,
                        };
                        *all.entry(k).or_insert(0.0) += 1.0;
                    }
                }
                let o = g.outcome.as_ref().unwrap();
                *all.entry("MAYOR").or_insert(0.0) += (o.mayor == Some(0)) as u8 as f32 * 100.0;
                *all.entry("WINS").or_insert(0.0) += o.winners.contains(&0) as u8 as f32 * 100.0;
            }
            all
        };
        let parts: Vec<_> = std::thread::scope(|s| (0..4).map(|c| s.spawn(move || run(c))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let mut all = BTreeMap::new();
        for (k, v) in parts.iter().flatten() { *all.entry(*k).or_insert(0.0) += v / games as f32 }
        println!("{way}: {:?}", all);
    }
}
