//! Bots play many games: checks the rules hold and prints the balance.
//! See the figures with: cargo test --release -- --nocapture
use coalition_core::{bot, game::*, rng::Rng};
use std::collections::BTreeMap;

fn play(n: usize, mode: Mode, seed: u64) -> (Game, usize) {
    let names: Vec<_> = (0..n).map(|i| (format!("B{i}"), 0)).collect();
    let mut g = Game::new(&names, mode, 8, seed);
    let mut rng = Rng(seed ^ 77);
    let mut falls = 0;
    while g.outcome.is_none() {
        for p in 0..n {
            let o = bot::orders(&g, p, false, &mut rng);
            g.set_orders(p, &o, false);
            assert_eq!(g.players[p].orders, o, "a bot must only give legal orders");
        }
        g.resolve();
        falls += g.log.iter().filter(|l| l.k == "resign").count();
        for p in &g.players {
            assert!(p.money >= 0 && p.secrets >= 0);
        }
        assert!(g.round <= g.rounds);
    }
    (g, falls)
}

#[test]
fn balance_rivals() {
    balance(Mode::Rivals)
}
#[test]
fn balance_teams() {
    balance(Mode::Teams)
}
#[test]
fn balance_coop() {
    balance(Mode::Coop)
}

fn balance(mode: Mode) {
    {
        for n in 2..=8 {
            let games = 400;
            let mut kinds = BTreeMap::new();
            let (mut falls, mut best, mut corp, mut gap, mut city) = (0, 0, 0, 0, 0);
            for s in 0..games {
                let (g, f) = play(n, mode, s * 7919 + 1);
                let o = g.outcome.unwrap();
                *kinds.entry(o.kind).or_insert(0) += 1;
                falls += f;
                best += o.rows.first().map_or(0, |r| r.total);
                gap += if o.rows.len() > 1 { o.rows[0].total - o.rows[1].total } else { 0 };
                corp += g.corp_votes;
                city += g.city;
            }
            let f = |x: i32| x as f32 / games as f32;
            println!("{mode:?} {n}p {kinds:?} falls {:.2} best {:.1} gap {:.1} corp {:.1} city {:.1}",
                falls as f32 / games as f32, f(best), f(gap), f(corp), f(city));
        }
    }
}

#[test]
fn hidden_information_stays_hidden() {
    let names = vec![("A".to_string(), 0), ("B".to_string(), 0)];
    let mut g = Game::new(&names, Mode::Rivals, 8, 1);
    g.set_orders(1, &[Order { a: Act::Deal, t: 0 }], false);
    let v = g.view(0, false);
    assert!(v["players"][1].get("money").is_none() && v["players"][1].get("secrets").is_none());
    assert_eq!(v["orders"], serde_json::json!([]));
}

#[test]
fn orders_cannot_exceed_money_or_count() {
    let names = vec![("A".to_string(), 0), ("B".to_string(), 0)];
    let mut g = Game::new(&names, Mode::Rivals, 8, 1);
    g.players[0].money = 5;
    let o = Order { a: Act::Campaign, t: 0 };
    g.set_orders(0, &[o, o, o, o], false);
    assert_eq!(g.players[0].orders.len(), 2);
    g.set_orders(0, &[Order { a: Act::Campaign, t: 200 }, Order { a: Act::Probe, t: 0 }], false);
    assert!(g.players[0].orders.is_empty());
}

/// A planning player must beat lazy ones, or the game is only luck.
#[test]
fn strategy_beats_luck() {
    let acts = [Act::Campaign, Act::Build, Act::Block, Act::Probe, Act::Pact, Act::Fund, Act::Deal, Act::Clean, Act::Serve];
    // Player 0 plays well; the others play at random, or repeat one favourite action.
    for favourite in [None, Some(Act::Campaign), Some(Act::Serve), Some(Act::Clean), Some(Act::Deal), Some(Act::Probe)] {
        let (mut wins, games) = (0, 300);
        for s in 0..games {
            let names: Vec<_> = (0..4).map(|i| (format!("B{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 8, s);
            let mut rng = Rng(s ^ 5);
            while g.outcome.is_none() {
                let o = bot::orders(&g, 0, false, &mut rng);
                g.set_orders(0, &o, false);
                for p in 1..4 {
                    let mut list = vec![];
                    for i in 0..60 {
                        let a = favourite.filter(|_| i < 20).unwrap_or(acts[rng.below(acts.len())]);
                        let o = Order { a, t: rng.below(12) as u8 };
                        if g.allowed(p, &list, o, false) {
                            list.push(o);
                        }
                    }
                    g.set_orders(p, &list, false);
                }
                g.resolve();
            }
            wins += g.outcome.unwrap().winners.contains(&0) as u32;
        }
        println!("against {favourite:?}: {:.0}% wins (luck alone: 25%)", wins as f32 * 100.0 / games as f32);
        assert!(wins * 100 / games as u32 > 45);
    }
}
