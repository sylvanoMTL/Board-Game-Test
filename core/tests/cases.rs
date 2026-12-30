//! Plays whole games and checks that nothing about a case is forgotten, or kept too long.
use magouilles_core::{bot, game::*, rng::Rng};

#[test]
fn cases_and_files_stay_in_step() {
    let mut seen = 0;
    for seed in 0..200 {
        let mut rng = Rng(seed * 7 + 1);
        let n = 3 + rng.below(8);
        let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 24, 44, 6, seed);
        while g.outcome.is_none() {
            for p in 0..n {
                let o = bot::orders(&g, p, false, 2, &mut rng);
                g.set_orders(p, &o, false);
            }
            (0..n).for_each(|p| bot::answer(&mut g, p, 2, &mut rng));
            let was = g.clone();
            g.resolve();
            let id = format!("game {seed}, week {}", was.round);
            for (p, q) in g.players.iter().enumerate() {
                if let Some(c) = &q.case {
                    seen += 1;
                    assert!(q.real() > 0 && !q.jail, "{id}: nothing left to judge for {p}");
                    assert!(c.trail.last().map(|x| x.3) == Some(c.step) && c.bought < c.step.max(1), "{id}: wrong step for {p}");
                    assert!(was.players[p].case.as_ref().map_or(true, |b| (b.step, b.left, b.trail.len()) != (c.step, c.left, c.trail.len())), "{id}: the case of {p} is stuck");
                    assert!(c.step < 2 || g.found(p) > 0, "{id}: the case of {p} is public, but nobody can find anything");
                }
                assert!(q.sham.is_none() || q.case.is_none() && q.cell.is_none() && !q.press, "{id}: {p} has a false case and something else");
                assert!(q.cell.is_none() || q.case.is_none() && !q.press && g.outcome.is_none(), "{id}: {p} is in jail and elsewhere");
                for t in 0..n {
                    let same = was.players[t].dirt.iter().all(|d| g.players[t].dirt.contains(d));
                    assert!(!was.proof(p, t) || g.proof(p, t) || !same || was.side(p) != g.side(p), "{id}: {p} forgot the proof about {t}");
                }
            }
        }
    }
    assert!(seen > 1000);
}
