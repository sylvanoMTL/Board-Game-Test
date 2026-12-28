use coalition_core::{bot, game::*, rng::Rng};
// Is one district critical? Give it to the same candidate all along, and count the wins.
// cargo test --release -p coalition-core --test places -- --ignored --nocapture
// MODE: tricks (the rivals attack a lot), hunter (the candidate does), rival (a rival holds the place). GAMES: how many. FROM: first district.
fn run(hold: Option<usize>, mode: &str, c: u64, games: u64) -> [i32; 5] {
    let mut r = [0; 5];
    for seed in (0..games / 4).map(|i| 4 * i + c) {
        let n = 4;
        let people: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&people, Mode::Rivals, 24, 44, 6, seed);
        g.no_corp();
        let mut rng = Rng(seed);
        let me = (seed / 4) as usize % n;
        for p in 0..n { let s = rng.below(6) as u8; g.players[p].style = Some((if mode == "tricks" && p != me || mode == "hunter" && p == me { 3 } else { s }, bot::TASTE)) }
        let holder = if mode == "rival" { (me + 1) % n } else { me };
        while g.outcome.is_none() {
            if let Some(d) = hold {
                if g.round >= 3 && !g.players[holder].press {
                    let d = &mut g.districts[d];
                    d.share.iter_mut().for_each(|s| *s = 0);
                    d.share[holder] = 600;
                    d.owner = Some(holder as u8);
                    d.inf[holder] = d.inf.iter().copied().max().unwrap().max(3);
                }
            }
            for p in 0..n { let o = bot::orders(&g, p, false, 2, &mut rng); g.set_orders(p, &o, false); }
            (0..n).for_each(|p| bot::answer(&mut g, p, 2, &mut rng));
            g.resolve();
            r[2] += g.log.iter().filter(|l| l.k == "raid_ok" && l.t == Some(me as u8)).count() as i32;
            r[3] += g.log.iter().filter(|l| l.k == "raid_ok" && l.p == Some(me as u8)).count() as i32;
        }
        let o = g.outcome.as_ref().unwrap();
        r[0] += (o.firsts.first() == Some(&(me as u8))) as i32;
        r[1] += g.players[me].votes;
        r[4] += 1;
    }
    r
}
#[test]
#[ignore = "a measure, not a check"]
fn places() {
    let mode = std::env::var("MODE").unwrap_or_default();
    let mode = mode.as_str();
    let from: usize = std::env::var("FROM").map_or(0, |m| m.parse().unwrap());
    let games: u64 = std::env::var("GAMES").map_or(600, |m| m.parse().unwrap());
    for hold in std::iter::once(None).chain((from..16).map(Some)) {
        let parts: Vec<_> = std::thread::scope(|s| (0..4).map(|c| s.spawn(move || run(hold, mode, c, games))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let t = |i: usize| parts.iter().map(|p| p[i]).sum::<i32>();
        let n = t(4) as f32;
        println!("{mode} place {hold:?}: wins {:.1}% votes {:.0} raided {:.2} raids {:.2}", 100.0 * t(0) as f32 / n, t(1) as f32 / n, t(2) as f32 / n, t(3) as f32 / n);
    }
}
