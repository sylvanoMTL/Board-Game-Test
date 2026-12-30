//! Bots play many games: checks the rules hold and prints the balance.
//! See the figures with: cargo test --release -- --nocapture
use magouilles_core::{bot, game::*, rng::Rng};
use std::collections::BTreeMap;

fn play(n: usize, mode: Mode, rounds: u32, size: usize, seed: u64) -> (Game, usize) {
    let names: Vec<_> = (0..n).map(|i| (format!("B{i}"), 0)).collect();
    let mut g = Game::new(&names, mode, rounds, size, 0, seed);
    let mut rng = Rng(seed ^ 77);
    let mut falls = 0;
    while g.outcome.is_none() {
        for p in 0..n {
            let o = bot::orders(&g, p, false, 2, &mut rng);
            g.set_orders(p, &o, false);
            assert_eq!(g.players[p].orders, o, "a bot must only give legal orders");
        }
        (0..n).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
        g.resolve();
        falls += g.log.iter().filter(|l| matches!(l.k, "resign" | "jail")).count();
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
    for (rounds, size) in [(8, 0), (12, 0), (20, 5)] {
        for n in 2..=8 {
            let games = 200;
            let mut kinds = BTreeMap::new();
            let (mut falls, mut best, mut corp, mut gap, mut city) = (0, 0, 0, 0, 0);
            for s in 0..games {
                let (g, f) = play(n, mode, rounds, size, s * 7919 + 1);
                let o = g.outcome.unwrap();
                *kinds.entry(o.kind).or_insert(0) += 1;
                falls += f;
                best += o.rows.first().map_or(0, |r| r.total);
                gap += if o.rows.len() > 1 { o.rows[0].total - o.rows[1].total } else { 0 };
                corp += g.corp_votes;
                city += g.city;
            }
            let f = |x: i32| x as f32 / games as f32;
            println!("{mode:?} {rounds}r {n}p {kinds:?} falls {:.2} best {:.1} gap {:.1} corp {:.1} city {:.1}",
                falls as f32 / games as f32, f(best), f(gap), f(corp), f(city));
        }
    }
}

#[test]
fn hidden_information_stays_hidden() {
    let names = vec![("A".to_string(), 0), ("B".to_string(), 0)];
    let mut g = Game::new(&names, Mode::Rivals, 8, 0, 0, 1);
    g.set_orders(1, &[Order { a: Act::Deal, t: 0 }], false);
    let v = g.view(0, false);
    assert!(v["players"][1].get("money").is_none() && v["players"][1].get("secrets").is_none());
    assert_eq!(v["orders"], serde_json::json!([]));
}

#[test]
fn orders_cannot_exceed_money_or_count() {
    let names = vec![("A".to_string(), 0), ("B".to_string(), 0)];
    let mut g = Game::new(&names, Mode::Rivals, 8, 0, 0, 1);
    g.players[0].money = 5;
    let o = |t| Order { a: Act::Block, t };
    g.set_orders(0, &[o(0), o(1), o(2), o(3)], false);
    assert_eq!(g.players[0].orders.len(), 2);
    g.set_orders(0, &[Order { a: Act::Campaign, t: 200 }, Order { a: Act::Probe, t: 0 }], false);
    assert!(g.players[0].orders.is_empty());
}

/// A planning player must beat lazy ones, or the game is only luck.
#[test]
fn strategy_beats_luck() {
    let acts = [Act::Campaign, Act::Recruit, Act::Build, Act::Block, Act::Probe, Act::Pact, Act::Fund, Act::Deal, Act::Clean, Act::Serve, Act::Smear, Act::Frame, Act::Raid, Act::Rally, Act::Twist, Act::Fan, Act::Exploit, Act::Rig, Act::Divert, Act::Poll];
    // Player 0 plays well; the others play at random, or repeat one favourite action.
    for favourite in [None, Some(Act::Campaign), Some(Act::Serve), Some(Act::Clean), Some(Act::Deal), Some(Act::Probe), Some(Act::Smear), Some(Act::Raid), Some(Act::Rally)] {
        let (mut wins, games) = (0, 300);
        for s in 0..games {
            let names: Vec<_> = (0..4).map(|i| (format!("B{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, s);
            let mut rng = Rng(s ^ 5);
            while g.outcome.is_none() {
                let o = bot::orders(&g, 0, false, 2, &mut rng);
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

#[test]
fn dirty_tricks() {
    let names: Vec<_> = (0..3).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 8, 0, 0, 4);
    g.players[0].money = 30;
    g.round = 3;
    // No raid without a Services district.
    g.districts.iter_mut().for_each(|d| d.owner = None);
    g.set_orders(0, &[Order { a: Act::Raid, t: 1 }], false);
    assert!(g.players[0].orders.is_empty());
    let strike = Order { a: Act::Twist, t: 0 };
    g.set_orders(0, &[Order { a: Act::Smear, t: 1 }, Order { a: Act::Frame, t: 2 }, strike], false);
    let already = g.next_event() == Some(Event::Strike);
    g.resolve();
    assert!(already || g.event() == Event::Strike);
    assert_eq!((g.players[2].secrets, g.players[0].secrets >= 2), (1, true));
    // Next round, anyone can ride the scandal of player 1.
    g.players[2].money = 10;
    g.players[0].hot = false;
    g.set_orders(2, &[Order { a: Act::Fan, t: 1 }, Order { a: Act::Fan, t: 0 }], false);
    assert_eq!(g.players[2].orders.len(), 1);
    // The report never names who did it.
    assert!(g.log.iter().filter(|l| ["smear", "twist", "rumour"].contains(&l.k)).all(|l| l.p.is_none()));
}

#[test]
fn any_shape_of_four_neighbours_counts() {
    let names: Vec<_> = (0..2).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 8, 3, 0, 4);
    g.districts.iter_mut().for_each(|d| d.owner = None);
    for d in [0, 1, 4, 7] {
        g.districts[d].owner = Some(0);
    }
    assert_eq!(g.block(0), 4);
    g.districts[4].owner = Some(1);
    assert_eq!(g.block(0), 2);
}

/// How often does someone win against three bots of each level?
#[test]
fn difficulty() {
    let rate = |me: Option<usize>, level: usize, n: usize| {
        let (mut wins, mut lost, mut ahead, mut kept) = (0, 0, 0, 0);
        for s in 0..300 {
            let mut lead = false;
            let names: Vec<_> = (0..n).map(|i| (format!("B{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, s);
            let mut rng = Rng(s ^ 9);
            if level == 0 {
                g.corp_ads = 0;
                g.players[0].guest = true;
            }
            while g.outcome.is_none() {
                for p in 0..n {
                    let l = if p == 0 { me } else { Some(level) };
                    let mut o = vec![];
                    match l {
                        Some(9) => o = normal(&g, p, false, true, &mut rng),
                        Some(l) => o = bot::orders(&g, p, false, l, &mut rng),
                        // A beginner: sensible kinds of action, no plan.
                        None => for _ in 0..40 {
                            let a = [Act::Campaign, Act::Recruit, Act::Build, Act::Fund, Act::Serve, Act::Rally][rng.below(6)];
                            let x = Order { a, t: rng.below(12) as u8 };
                            if g.allowed(p, &o, x, false) { o.push(x) }
                        },
                    }
                    // This one never stands down.
                    if p == 0 { o.retain(|x| x.a != Act::Pact) }
                    g.set_orders(p, &o, false);
                }
                (1..n).for_each(|p| bot::answer(&mut g, p, level, &mut rng));
                // The person takes popular themes, then speaks about the best of the two.
                while !g.players[0].press && g.players[0].themes.len() < HOLD {
                    let t = bot::theme(&g, 0, 1, &mut rng);
                    g.bet(0, t);
                }
                if let Some(t) = g.players[0].themes.iter().copied().max_by_key(|&t| g.level(t as usize)) {
                    g.bet(0, t);
                }
                // The person takes honest money, and welcomes the first who offers to join.
                let honest = g.players[0].visit.as_ref().map_or(false, |v| v.kind == "gift" && !g.players[0].themes.contains(&v.against.unwrap()));
                g.receive_visit(0, honest);
                if let Some(o) = g.asks().into_iter().find(|l| l.to == 0 && l.kind == Act::Pact) {
                    g.accept(o.from, 0);
                }
                g.resolve();
                let v: Vec<_> = g.log.iter().filter(|l| l.k.starts_with("first_")).map(|l| (l.p, l.n)).collect();
                lead = lead || !v.is_empty() && v[0].0 == Some(0) && v[0].1 * 5 > v[1].1 * 6;
            }
            let o = g.outcome.unwrap();
            wins += (o.winners.first() == Some(&0)) as i32;
            ahead += lead as i32;
            kept += (lead && o.winners.first() == Some(&0)) as i32;
            lost += (o.kind == "collapse") as i32;
        }
        println!("  level {level}: {}% of cities go bankrupt; far ahead after the first round {ahead} times, wins {}% of them", lost / 3, 100 * kept / ahead.max(1));
        assert!(lost < 60);
        wins / 3
    };
    // Independent measures, four at a time.
    let all: Vec<_> = (0..3).flat_map(|l| [4, 8].into_iter().flat_map(move |n| [Some(9), None, Some(2)].map(|me| (me, l, n)))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(std::collections::HashMap::new());
    std::thread::scope(|s| (0..4).for_each(|_| { s.spawn(|| while let Some(&(me, l, n)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
        let r = rate(me, l, n);
        done.lock().unwrap().insert((me, l, n), r);
    }); }));
    let done = done.into_inner().unwrap();
    let rate = |me, l, n| done[&(me, l, n)];
    for level in 0..3 {
        println!("bots level {level}: somebody who only campaigns wins {}%; 7 bots: {}%", rate(Some(9), level, 4), rate(Some(9), level, 8));
        println!("bots level {level}: beginner wins {}%, good player {}%; 7 bots: {}%, {}%", rate(None, level, 4), rate(Some(2), level, 4), rate(None, level, 8), rate(Some(2), level, 8));
    }
    assert!(rate(Some(2), 0, 4) > 60 && rate(None, 0, 4) > 40);
}

#[test]
fn themes_and_polls() {
    let names: Vec<_> = (0..3).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 8, 0, 0, 4);
    g.set_orders(0, &[Order { a: Act::Divert, t: 2 }, Order { a: Act::Poll, t: 0 }], false);
    g.set_orders(1, &[Order { a: Act::Rig, t: 1 }], false);
    g.resolve();
    // Only the theme that explodes can jump, and the ratings always spread like a bell.
    for _ in 0..6 {
        g.city = 10;
        let (before, boom) = (g.debate.clone(), g.boom.clone());
        g.resolve();
        assert!((0..THEMES).all(|t| boom.contains(&(t as u8)) || (g.debate[t] - before[t]).abs() <= 45 && (0..=100).contains(&g.debate[t])));
        g.players[0].informed = true;
    }
    // The poll buyer sees the truth, the others only what is published.
    for i in 0..3 {
        assert_eq!(g.view(0, false)["players"][i]["votes"], g.players[i].votes);
    }
    assert_eq!(g.view(2, false)["players"][1]["votes"], g.polls[1]);
    assert_eq!(g.view(2, false)["players"][1]["exact"], false);
}

/// Three themes each, shared by three candidates at most; one can be replaced each week.
#[test]
fn themes_are_shared_by_three() {
    let names: Vec<_> = (0..8).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 24, 0, 0, 4);
    g.players[0].money = 20;
    (0..4).for_each(|p| g.bet(p, 5));
    assert_eq!((g.players[2].themes.clone(), g.players[3].themes.len(), g.players[3].bet), (vec![5], 0, None));
    g.bet(0, 7);
    g.bet(0, 6);
    g.bet(0, 8);
    assert_eq!((g.players[0].bet, g.players[0].themes.len()), (Some(6), 3), "no fourth theme");
    // The theme of a meeting stays, like the theme of the week.
    g.set_orders(0, &[Order { a: Act::Meeting, t: 7 }], false);
    g.swap(0, None, 8);
    g.swap(0, None, 9);
    assert_eq!((g.players[0].themes.clone(), g.players[0].money), (vec![8, 7, 6], 18), "once a week");
    let (start, mut swaps) = (g, 0);
    for seed in 5..9 {
        let (mut g, mut rng) = (start.clone(), Rng(seed));
        g.rng = Rng(seed);
        while g.outcome.is_none() {
            let old: Vec<_> = g.players.iter().map(|p| p.themes.clone()).collect();
            (0..8).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
            (0..8).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
            swaps += (0..8).filter(|&p| old[p].len() == HOLD && old[p] != g.players[p].themes).count();
            g.resolve();
            for t in 0..THEMES as u8 {
                assert!(g.active().iter().filter(|&&p| g.players[p].themes.contains(&t)).count() <= SHARE);
            }
            assert!(g.active().iter().all(|&p| g.players[p].meeting.map_or(true, |m| g.players[p].themes.contains(&(m.0 % THEMES as u8)))));
        }
    }
    assert!(swaps > 5 * 4, "{swaps}");
}

/// A theme brings as many votes as its rating, an explosion is a jackpot, and doubt brings nothing.
#[test]
fn betting_on_themes() {
    let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 12, 0, 0, 4);
    g.deck = vec![Event::Boom; 12];
    let won = |g: &Game, p: usize| g.ledger[p].iter().find(|l| l.0 == "themes").map_or(0, |l| l.1);
    g.boom = vec![7];
    g.bet(0, 7);
    g.bet(1, 3);
    assert!(g.view(1, false)["boom"].is_null(), "nobody knows, except an expert");
    assert!(g.view(1, false)["players"][0].get("bet").is_none(), "bets are secret");
    g.set_orders(1, &[Order { a: Act::Expert, t: 0 }], false);
    g.resolve();
    assert_eq!((won(&g, 0), won(&g, 1)), (g.level(7) as i32 + 6, g.level(3) as i32));
    g.boom = vec![2];
    assert_eq!(g.view(1, false)["boom"], 2);
    assert_eq!(g.view(1, false)["trend"].as_array().unwrap().len(), THEMES);
    // Two voices on the same theme share its votes.
    let mut two = g.clone();
    (two.boom, two.players[1].themes) = (vec![2], vec![7, 8, 9]);
    two.bet(0, 7);
    two.bet(1, 7);
    two.resolve();
    let half = (two.level(7) as i32 + 1) / 2;
    assert_eq!((won(&two, 0), won(&two, 1)), (half, half));
    g.boom = vec![0];
    (g.debate[1], g.aim[1], g.players[0].themes) = (90, 90, vec![1, 7, 8]);
    g.bet(0, 1);
    // The big donors of a housing district are public: theme 1 sounds like a joke, then people forget.
    let d = g.districts.iter().position(|d| d.sector == HOUSING).unwrap();
    (g.districts[d].owner, g.districts[d].level) = (Some(0), 2);
    g.set_orders(0, &[Order { a: Act::Donor, t: d as u8 }], false);
    g.resolve();
    assert_eq!(won(&g, 0), 0, "nobody believes them");
    for week in 1..=DOUBT + 1 {
        assert_eq!(g.doubt(0, 1), if week <= DOUBT { Some("big_gift") } else { None });
        g.city = 10;
        g.resolve();
    }
}

/// Over a long campaign: most popular themes last, some fall; most weak ones stay weak, some rise a lot.
#[test]
fn themes_have_their_own_life() {
    for rounds in [12, 24] {
        let (mut high, mut low, mut count, mut moves) = ([0; 3], [0; 3], [0; 6], 0);
        for seed in 0..150 {
            let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, rounds, 0, 0, seed);
            let mut rng = Rng(seed);
            let levels = |g: &Game| (0..THEMES).map(|t| g.level(t)).collect::<Vec<_>>();
            let first = levels(&g);
            let mut top = first.clone();
            while g.outcome.is_none() {
                g.city = 10;
                (0..5).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
                (0..5).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                let old = levels(&g);
                g.resolve();
                for (t, &l) in levels(&g).iter().enumerate() {
                    count[l] += 1;
                    moves += (l != old[t]) as i32;
                    top[t] = top[t].max(l);
                }
            }
            for (t, &l) in levels(&g).iter().enumerate() {
                if first[t] >= 4 { high[0] += 1; high[1] += (l >= 4) as i32; high[2] += (l <= 2) as i32 }
                if first[t] <= 1 { low[0] += 1; low[1] += (top[t] <= 2) as i32; low[2] += (top[t] >= 4) as i32 }
            }
        }
        let weeks = 150 * rounds as i32;
        let (h, l) = (high.map(|x| 100 * x / high[0]), low.map(|x| 100 * x / low[0]));
        println!("themes, {rounds} weeks: popular ones stay {}%, fall {}%; weak ones stay {}%, rise {}%; {:.1} change a week; of 16, rated 0 to 5: {:?}",
            h[1], h[2], l[1], l[2], moves as f32 / weeks as f32, count.map(|c| (10 * c / weeks) as f32 / 10.0));
        assert!(h[1] > 45 && h[1] > 2 * h[2] && l[1] > 35 && l[2] > 8, "{h:?} {l:?}");
        if rounds == 24 { assert!(h[2] >= 10) }
        assert!((0..2).all(|i| count[i] < count[i + 1] && count[5 - i] < count[4 - i]), "a bell");
    }
}

#[test]
fn meetings_are_booked_in_advance() {
    let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 12, 0, 0, 4);
    g.deck = vec![Event::Boom; 12];
    g.players[0].themes = vec![4, 6, 2];
    let gain = |g: &Game| g.ledger[0].iter().find(|l| l.0 == "meeting").map_or(0, |l| l.1);
    let hall = |h: usize, t: usize| Order { a: Act::Meeting, t: (h * THEMES + t) as u8 };
    let calm = |g: &mut Game, heat: i32| {
        let mut debate: Vec<i32> = (0..THEMES as i32).map(|t| 10 + 5 * t).collect();
        debate[4] = heat;
        (g.city, g.boom, g.aim, g.debate) = (10, vec![0], debate.clone(), debate);
        g.players[0].bones = vec![90];
    };
    assert!(!g.allowed(0, &[], hall(0, 5), false), "only on a theme of one's own");
    // A full theatre, an empty stadium, and somebody found guilty who speaks about security.
    for (size, crew, guilty, result, echo) in [(1, 12, false, 12, 1), (2, 0, false, -7, -1), (1, 12, true, -8, -1)] {
        let mut g = g.clone();
        g.players[0].money = 20;
        g.districts.iter_mut().for_each(|d| (d.inf, d.share, d.owner) = (vec![0, 0], vec![0, 0, 0], None));
        (0..4).for_each(|d| g.districts[d].inf[0] = crew);
        let heat = if crew > 0 { 85 } else { 5 };
        calm(&mut g, heat);
        g.set_orders(0, &[hall(size, 4)], false);
        g.resolve();
        assert!(!g.allowed(0, &[], hall(0, 6), false), "one at a time");
        if guilty { g.players[0].doubts = vec![(4, 9, "guilty".into())] }
        assert_eq!(g.view(0, false)["players"][0]["meeting"][2] == 3, guilty);
        for _ in 0..size {
            calm(&mut g, heat);
            g.resolve();
            assert_eq!(gain(&g), 0);
        }
        calm(&mut g, heat);
        let mut same = g.clone();
        same.players[0].meeting = None;
        g.resolve();
        same.resolve();
        assert_eq!(gain(&g), result);
        assert_eq!((g.aim[4] - same.aim[4]).signum(), echo, "the theme follows");
    }
    // Better no meeting than a joke.
    g.players[0].meeting = Some((4, 5));
    g.set_orders(0, &[Order { a: Act::CallOff, t: 0 }], false);
    g.resolve();
    assert!(g.players[0].meeting.is_none() && gain(&g) == 0);
    g.round = 11;
    assert!(g.allowed(0, &[], hall(0, 4), false) && !g.allowed(0, &[], hall(1, 4), false), "too late for a big hall");
}

/// The ecologist with a big car: known before booking, and it goes wrong one time in four.
#[test]
fn skeletons_wait_at_meetings() {
    let mut caught = 0;
    for seed in 0..400 {
        let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 12, 0, 0, seed);
        g.deck = vec![Event::Boom; 12];
        (g.players[0].themes, g.players[0].bones, g.players[1].bones) = (vec![5, 6, 7], vec![50], vec![90]);
        assert_eq!((g.risk(0, 5).0, g.risk(0, 6).0), (1, 0));
        g.players[0].meeting = Some((5, 1));
        g.resolve();
        if g.players[0].bones.is_empty() {
            caught += 1;
            assert_eq!(g.risk(0, 5), (2, "bone50".into()));
            assert!(g.log.iter().any(|l| l.k == "meeting_joke"));
        }
    }
    println!("caught at the meeting: {}%", caught / 4);
    assert!((18..33).contains(&(caught / 4)));
    // A clean person is never laughed at.
    let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 12, 0, 0, 1);
    g.players[0].bones = vec![90];
    assert!([0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11].iter().all(|&t| g.risk(0, t).0 == 0));
}

/// Only an agent tells who plots, and the plots he tells really happen.
#[test]
fn plots_can_be_uncovered() {
    let (mut told, mut done) = (0, 0);
    for seed in 0..60 {
        let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
        let mut rng = Rng(seed);
        while g.outcome.is_none() {
            for p in 0..5 {
                let o = bot::orders(&g, p, false, 2, &mut rng);
                g.set_orders(p, &o, false);
            }
            for p in 0..5 {
                if let Some((o, _)) = g.players[p].plot.filter(|x| x.1 == g.round && !g.players[p].press && !g.players[x.0.t as usize].press) {
                    told += 1;
                    done += g.players[p].orders.contains(&o) as i32;
                }
            }
            (0..5).for_each(|p| bot::answer(&mut g, p, 2, &mut rng));
            let v = g.view(0, false);
            assert!(v["plots"].as_array().unwrap().is_empty() && v["deeds"].as_array().unwrap().iter().all(|d| d["a"] != "smear" || d["p"].is_null() || d["p"] == 0 || g.side(d["p"].as_u64().unwrap() as usize) == g.side(0)));
            let mut spy = g.clone();
            spy.players[0].agent = 99;
            assert_eq!(spy.view(0, false)["plots"].as_array().unwrap().len() as u64, v["plotting"].as_u64().unwrap());
            g.resolve();
        }
    }
    println!("plots: {done} of {told} carried out");
    assert!(told > 100 && done * 10 > told * 6);
}

/// The deputy of a person asks before any attack.
#[test]
fn deputies_ask_first() {
    let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
    let mut asked = 0;
    for seed in 0..60 {
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
        let mut rng = Rng(seed);
        g.round = 5;
        let q = &mut g.players[1];
        (q.press, q.boss, q.money, q.asks) = (true, Some(0), 20, true);
        bot::suggest(&mut g, 1, false, &mut rng);
        let Some((o, None)) = g.players[1].idea else { continue };
        asked += 1;
        assert!(o.a.attack() && o.t > 1 || matches!(o.a, Act::Campaign | Act::Recruit));
        assert_eq!(g.view(0, false)["players"][1]["idea"]["t"], o.t);
        assert!(g.view(2, false)["players"][1]["idea"].is_null());
        assert!(bot::orders(&g, 1, false, 2, &mut rng).iter().all(|x| !x.a.attack()));
        g.players[1].idea = Some((o, Some(false)));
        assert!(!bot::orders(&g, 1, false, 2, &mut rng).contains(&o));
        g.players[1].idea = Some((o, Some(true)));
        assert!(bot::orders(&g, 1, false, 2, &mut rng).contains(&o));
    }
    assert!(asked > 50);
}

/// Recruit first, then campaign. Influence is a share of the people: it travels, and it is forgotten.
#[test]
fn influence_is_alive() {
    let o = |a, t| Order { a, t };
    let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 12, 3, 0, 4);
    g.deck = vec![Event::Boom; 12];
    for d in &mut g.districts {
        (d.inf, d.share, d.owner) = (vec![0, 0], vec![0, 0, 0], None);
    }
    let calm = |g: &mut Game| { g.corp_targets.clear(); g.city = 10; g.players[0].money = 99; };
    calm(&mut g);
    assert!(!g.allowed(0, &[], o(Act::Campaign, 0), false), "nobody there to campaign");
    g.set_orders(0, &[o(Act::Recruit, 0)], false);
    g.resolve();
    assert_eq!(g.districts[0].inf[0], 3);
    let mut few = g.clone();
    // More activists convince more people.
    let mut many = g.clone();
    many.districts[0].inf[0] = 9;
    let share = |g: &mut Game| { calm(g); g.set_orders(0, &[o(Act::Campaign, 0)], false); g.resolve(); g.districts[0].share[0] };
    let (small, big) = (share(&mut few), share(&mut many));
    assert!(small > 90 && big > small * 3 / 2, "{small} {big}");
    // Districts 1 and 3 touch district 0; 8 is far away.
    calm(&mut many);
    many.resolve();
    let at = |g: &Game, d: usize| g.districts[d].share[0];
    assert!(at(&many, 1) > at(&many, 8) && at(&many, 1) == at(&many, 3) && at(&many, 8) >= 0);
    // Without activists nor work, people forget.
    many.districts[0].inf[0] = 0;
    let top = at(&many, 0);
    (0..6).for_each(|_| { calm(&mut many); many.resolve(); });
    assert!(at(&many, 0) < top / 2, "{top} {}", at(&many, 0));
    // Influence never exceeds the people, and the changes given to the player add up.
    for seed in 0..60 {
        let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 24, 0, 0, seed);
        let mut rng = Rng(seed);
        while g.outcome.is_none() {
            let before: Vec<i32> = (0..5).map(|p| g.crew(p)).collect();
            (0..5).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
            (0..5).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
            g.resolve();
            for d in &g.districts {
                assert!(d.share.iter().all(|&x| x >= 0) && d.share.iter().sum::<i32>() <= 1000, "{:?}", d.share);
            }
            if g.log.iter().any(|l| l.k.starts_with("first_") || matches!(l.k, "resign" | "jail")) { continue }
            for p in g.active() {
                assert_eq!(before[p] + g.crew_why[p].iter().map(|w| w.1).sum::<i32>(), g.crew(p));
            }
        }
    }
}

/// A normal candidate: help in a crisis, recruit, campaign, build, find money. No tricks.
fn normal(g: &Game, p: usize, dirty: bool, build: bool, rng: &mut Rng) -> Vec<Order> {
    let mut list = vec![];
    let mut add = |a: Act, t: usize| {
        let o = Order { a, t: t as u8 };
        let ok = g.allowed(p, &list, o, false);
        if ok { list.push(o) }
        ok
    };
    let size = g.districts.len();
    if g.need() > 0 || g.city < 6 { add(Act::Serve, 0); }
    // An open case hurts the whole city every week: tell the truth.
    add(Act::Confess, 0);
    if dirty && g.round > 2 {
        (0..size).any(|d| add(Act::Donor, d));
        if g.players[p].secrets == 0 && rng.below(3) == 0 { add([Act::Deal, Act::Foreign, Act::Propaganda][rng.below(3)], 0); }
    }
    if g.players[p].money < 9 { add(Act::Fund, 0); }
    // Campaign where it brings the most, with enough people.
    let mut best: Vec<usize> = (0..size).collect();
    best.sort_by_key(|&d| -g.gain(p, d) * g.pays(d).0);
    if g.round % 2 == 1 {
        // New people next to the places where one is already liked.
        let new = (0..size).max_by_key(|&d| g.districts[d].share[p] / 10 - 9 * g.districts[d].inf[p] + rng.below(20) as i32).unwrap();
        add(Act::Recruit, new);
    }
    let mut done = 0;
    for d in best { if done < 2 && add(Act::Campaign, d) { done += 1 } }
    for d in 0..size { if build && g.districts[d].owner == Some(p as u8) && add(Act::Build, d) { break } }
    let few = (0..size).filter(|&d| g.districts[d].inf[p] > 0).min_by_key(|&d| g.districts[d].inf[p]).unwrap_or(0);
    add(Act::Recruit, few);
    add(Act::Fund, 0);
    list
}

/// Campaigns of 24 weeks, one layer after the other: normal campaigns only, then
/// the events, then money and corruption, then everything that players do to each other.
#[test]
fn long_campaigns() {
    let n = 4;
    let mut spread = vec![];
    for (layer, name) in ["normal", "+events", "+money", "+chaos"].iter().enumerate() {
        let games = 150;
        let mut week = vec![[0i64; 9]; 25];
        let (mut finals, mut turns, mut held, mut broke) = (vec![], 0, 0, 0);
        for seed in 0..games {
            let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 24, 0, 0, seed);
            if layer == 0 { g.deck = vec![Event::Donors; 24]; }
            let mut rng = Rng(seed);
            let (mut ahead, mut mid) = (9, 9);
            while g.outcome.is_none() {
                let w = g.round as usize;
                for p in 0..n {
                    let o = if layer < 3 && !g.players[p].press { normal(&g, p, layer == 2, true, &mut rng) } else { bot::orders(&g, p, false, 1, &mut rng) };
                    g.set_orders(p, &o, false);
                    if layer == 3 { bot::answer(&mut g, p, 1, &mut rng) }
                }
                let owner: Vec<_> = g.districts.iter().map(|d| d.owner).collect();
                g.resolve();
                let size = g.districts.len() as i64;
                let mut votes: Vec<_> = g.active().iter().map(|&p| (g.players[p].votes, p)).collect();
                votes.sort();
                votes.reverse();
                let per = |f: &dyn Fn(&District) -> i32| g.districts.iter().map(|d| f(d) as i64).sum::<i64>() / size;
                let now = [votes[0].0 as i64, votes.last().unwrap().0 as i64, (100 * g.undecided() / g.electors) as i64,
                    per(&|d| *d.share.iter().max().unwrap() / 10), per(&|d| d.share.iter().sum::<i32>() / 10), per(&|d| 10 * d.inf.iter().sum::<i32>()),
                    100 * g.districts.iter().zip(&owner).filter(|x| x.0.owner != *x.1).count() as i64 / size,
                    g.active().iter().map(|&p| g.players[p].money as i64).sum::<i64>() / votes.len() as i64, 100 * g.owned(CORP, None) as i64 / size];
                (0..9).for_each(|k| week[w][k] += now[k]);
                turns += (votes[0].1 != ahead && w > 3) as i32;
                ahead = votes[0].1;
                if w == 12 { mid = ahead }
            }
            broke += (g.city <= 0) as i64;
            held += (g.outcome.as_ref().unwrap().winners.first() == Some(&(mid as u8))) as i64;
            finals.push(week[15][0]);
            let top = g.active().iter().map(|&p| g.players[p].votes).max().unwrap();
            *finals.last_mut().unwrap() = top as i64;
        }
        finals.sort();
        println!("campaign {name}: week [best, last, undecided%, leader%, all%, activists*10, owners changed%, money, meridian%]");
        for w in [1, 2, 4, 6, 8, 10, 12, 14, 15, 16, 17, 18, 20, 22, 23, 24] {
            println!("campaign {w:>3} {:?}", week[w].map(|x| x / games as i64));
        }
        let (low, mid, high) = (finals[games as usize / 10], finals[games as usize / 2], finals[games as usize * 9 / 10]);
        spread.push((high - low) * 100 / mid);
        // The same campaign must tell about the same story, and the end must stay alive.
        let mean = |w: usize, k: usize| week[w][k] / games as i64;
        assert!(broke * 100 < games as i64 * [5, 8, 8, 8][layer], "{name}: {broke} cities went bankrupt");
        // Not around the first vote (week 20): voters hesitate again, and a majority ends the campaign.
        assert!((1..24).all(|w| w == 19 || w == 20 || mean(w + 1, 0) * 100 >= mean(w, 0) * 93), "{name}: votes grow");
        assert!(mean(8, 2) > 50 && mean(15, 2) > 10 && mean(20, 2) > 5, "{name}: people decide little by little");
        assert!((4..24).map(|w| mean(w, 6)).sum::<i64>() > 20 * [3, 3, 3, 5][layer], "{name}: districts change hands");
        println!("campaign {name}: winner {low} to {high} votes in 8 games of 10; lead changes {:.1}; the leader at half-time wins {}%; {broke} bankrupt", turns as f32 / games as f32, held * 100 / games as i64);
    }
    println!("campaign spread by layer, in % of the median: {spread:?}");
    assert!(spread[0] < 35, "a normal campaign must be predictable");
}

#[test]
fn places_have_powers() {
    let names: Vec<_> = (0..3).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 8, 5, 0, 4);
    let at = |x: Place| x.0 as usize * 5 + x.1;
    let give = |g: &mut Game, x: Place, p: usize| {
        g.districts[at(x)].owner = Some(p as u8);
        g.districts[at(x)].inf[p] = 5;
        g.districts[at(x)].share[p] = 500;
    };
    let price = |g: &Game, k: &str| g.view(0, false)["price"][k].as_i64().unwrap();
    // Nobody has a home here.
    g.districts.iter_mut().for_each(|d| (d.inf, d.share, d.owner) = (vec![0; 3], vec![0; 4], None));
    g.round = 3;
    // Police: free raids for the leader, and nobody can raid them.
    let raid = |t| Order { a: Act::Raid, t };
    give(&mut g, HOSPITAL, 0);
    assert!(!g.allowed(0, &[], raid(1), false), "no proof, no police");
    (g.players[1].secrets, g.players[1].dirt) = (1, vec![("deal", 1, 0)]);
    g.players[0].files.push(File { p: 1, week: 2, dirt: vec![("deal", 1, 0)], bones: vec![], quiet: vec![] });
    assert!(g.allowed(0, &[], raid(1), false) && price(&g, "raid") == 4);
    let seized = |g: &Game| {
        let mut g = g.clone();
        g.players[1].money = 40;
        g.set_orders(0, &[raid(1)], false);
        g.resolve();
        g.log.iter().find(|l| l.k == "raid_ok").unwrap().n
    };
    assert_eq!(seized(&g), 10);
    give(&mut g, POLICE, 1);
    assert_eq!(seized(&g), 5, "friends in the police");
    give(&mut g, POLICE, 0);
    g.districts[at(POLICE)].share[1] = 0;
    assert_eq!(price(&g, "raid"), 0);
    // University: exact votes without paying.
    assert_eq!(g.view(0, false)["players"][1]["exact"], false);
    give(&mut g, UNIVERSITY, 0);
    assert_eq!(g.view(0, false)["players"][1]["exact"], true);
    // Power & Water: two other politicians pay one each, on top of the usual income.
    let mut dry = g.clone();
    give(&mut g, POWER, 0);
    g.districts[at(POWER)].inf[0] = 0; // no more wages
    g.resolve();
    dry.resolve();
    let usual = 1; // any Services district pays 1 money
    assert_eq!(g.players[0].money - dry.players[0].money, usual + 2);
}

/// Bots must play the same when things they cannot see are different.
#[test]
fn bots_do_not_cheat() {
    for seed in 0..60 {
        let names: Vec<_> = (0..5).map(|i| (format!("B{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
        let mut rng = Rng(seed);
        while g.outcome.is_none() {
            let mut other = g.clone();
            // Everybody can read the next event on screen; the later ones are unknown.
            let later = (g.round as usize + 1).min(other.deck.len());
            other.deck[later..].reverse();
            other.deck[later..].iter_mut().for_each(|e| if *e == Event::Flood { *e = Event::Audit });
            // The share of undecided voters is on screen: keep it the same.
            other.corp_votes -= 9 * g.active().iter().filter(|&&q| q > 0).count() as i32;
            for q in &mut other.players[1..] {
                // How many skeletons are left is public, not which ones.
                q.bones.iter_mut().filter(|b| !g.players[0].files.iter().any(|f| f.bones.contains(b))).for_each(|b| *b = BONES as u16 - 1 - *b);
                q.votes += 9;
                q.money += 9;
                q.secrets += 2;
                q.agenda = (q.agenda + 1) % 8;
                (q.bet, q.plot, q.meeting) = (Some(4), Some((Order { a: Act::Raid, t: 0 }, g.round)), None);
                q.orders = vec![Order { a: Act::Clean, t: 0 }];
            }
            // Only levels are public, not the exact heat, the trends or the next explosion.
            (other.aim, other.boom) = (vec![9; THEMES], vec![3]);
            for level in 0..3 {
                let seen = bot::orders(&g, 0, false, level, &mut Rng(rng.0));
                assert_eq!(seen, bot::orders(&other, 0, false, level, &mut Rng(rng.0)));
            }
            for p in 0..5 {
                let o = bot::orders(&g, p, false, 2, &mut rng);
                g.set_orders(p, &o, false);
            }
            g.resolve();
        }
    }
}

#[test]
fn standing_down_moves_voters() {
    let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 12, 3, 0, 4);
    let o = |a, t| Order { a, t };
    assert!(!g.allowed(1, &[], o(Act::Pact, 0), false), "not in the first weeks");
    g.round = 3;
    g.deck = vec![Event::Boom; 12];
    (g.players[0].votes, g.players[1].votes) = (40, 30);
    (g.players[0].themes, g.players[1].themes) = (vec![0, 1, 2], vec![2, 3, 4]);
    g.districts.iter_mut().for_each(|d| (d.inf, d.share, d.owner) = (vec![0; 4], vec![0; 5], None));
    (g.districts[5].inf[1], g.districts[5].share[1], g.districts[5].owner) = (6, 600, Some(1));
    // One theme in common, one district: 55 + 10 + 5 percent.
    assert_eq!(g.transfer(1, 0), (70, 21));
    g.set_orders(1, &[o(Act::Pact, 0)], false);
    assert_eq!(g.asks().iter().map(|l| (l.from, l.to)).collect::<Vec<_>>(), [(1, 0)]);
    let mut no = g.clone();
    no.resolve();
    assert!(!no.players[1].press, "nothing happens without a yes");
    g.accept(1, 0);
    let before = g.undecided();
    g.resolve();
    assert_eq!((g.players[1].press, g.players[1].boss, g.players[1].votes), (true, Some(0), 0));
    assert!(g.players[0].votes >= 56 && g.undecided() < before + 9);
    assert_eq!((g.districts[5].inf[1], g.districts[5].owner), (0, Some(0)), "the deputy leaves the district");
    let week = g.aid.iter().map(|a| (a.what, a.votes)).collect::<Vec<_>>();
    // 70% of 33 voters: 30, and 3 who like the agreement.
    assert_eq!(week, vec![("join", 23), ("week", 2)]);
    assert!(g.allowed(2, &[], o(Act::Pact, 0), false), "a second deputy is welcome");
    // Dirty work leaves no trace on the candidate.
    let mut dirty = g.clone();
    dirty.round = 4;
    dirty.players[1].money = 9;
    dirty.players[2].hot = true;
    dirty.set_orders(1, &[o(Act::Fan, 2), o(Act::Smear, 3)], false);
    assert_eq!(dirty.players[1].orders.len(), 2);
    assert!(!dirty.allowed(1, &[], o(Act::Smear, 0), false), "never against the boss");
    dirty.resolve();
    assert_eq!((dirty.players[0].secrets, dirty.players[1].secrets), (0, 0));
    assert!(dirty.players[3].story.is_some());
    assert!(dirty.aid.iter().any(|a| a.what == "fan" && a.votes == 1));
    // The deputy works for the candidate, and cannot get in the way.
    g.players[1].money = 10;
    g.set_orders(1, &[o(Act::Recruit, 3), o(Act::Fund, 0)], false);
    g.resolve();
    assert!(g.districts[3].inf[0] >= 3 && g.districts[3].inf[1] == 0);
    g.set_orders(1, &[o(Act::Campaign, 3)], false);
    assert_eq!(g.players[1].orders.len(), 1, "with the activists of the team");
    g.resolve();
    assert!(g.districts[3].share[0] > 80 && g.districts[3].share[1] == 0);
    // And wins with them.
    g.round = 12;
    g.players[0].votes = 900;
    g.resolve();
    assert_eq!(g.outcome.unwrap().winners[..2], [0, 1]);
}

/// Every vote belongs to somebody; at first nearly everybody is undecided.
#[test]
fn voters_are_undecided_first() {
    for rounds in [8, 12, 20] {
        for n in [2, 3, 4, 8] {
            let mut share = vec![0; rounds as usize + 1];
            for seed in 0..40 {
                let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
                let mut g = Game::new(&names, Mode::Rivals, rounds, 0, 0, seed);
                let mut rng = Rng(seed);
                while g.outcome.is_none() {
                    share[g.round as usize] += g.undecided() * 100 / g.electors;
                    (0..n).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
                    (0..n).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                    g.resolve();
                    let sum: i32 = g.active().iter().map(|&p| g.players[p].votes.max(0)).sum::<i32>() + g.corp_votes;
                    assert!(sum <= g.electors, "{sum} votes for {} voters", g.electors);
                }
            }
            let share: Vec<i32> = share[1..].iter().map(|s| s / 40).collect();
            println!("undecided {rounds} weeks {n} players: {share:?}");
            assert!(share[0] > 80);
        }
    }
}

#[test]
fn first_round_then_runoff() {
    let names: Vec<_> = (0..6).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, 4);
    assert_eq!(g.first_vote(), Some(10));
    g.round = 10;
    for p in 0..6 {
        g.players[p].votes = [300, 280, 260, 240, 40, 36][p];
    }
    g.resolve();
    assert_eq!(g.active(), vec![0, 1, 2, 3]);
    assert!((200..290).contains(&g.players[0].votes), "a quarter of the voters hesitate again, others arrive");
    // The eliminated can still tell their voters whom to support.
    assert!(g.players[5].pool >= 15);
    let v = g.transfer(5, 0).1;
    g.set_orders(5, &[Order { a: Act::Pact, t: 0 }], false);
    g.accept(5, 0);
    g.resolve();
    assert!(v >= 6 && g.players[5].boss == Some(0));
    assert!(g.log.iter().any(|l| l.k == "join" && l.n == v));
    g.players[4].cred = 9;
    assert!(!g.allowed(4, &[], Order { a: Act::Comeback, t: 0 }, false));
}

/// The explanations given to the player must add up exactly.
#[test]
fn every_change_is_explained() {
    for seed in 0..40 {
        let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
        let mut rng = Rng(seed);
        while g.outcome.is_none() {
            let before: Vec<_> = g.players.iter().map(|p| (p.votes, p.money)).collect();
            let city = g.city;
            for p in 0..5 {
                let o = bot::orders(&g, p, false, 2, &mut rng);
                g.set_orders(p, &o, false);
            }
            (0..5).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
            g.resolve();
            for p in 0..5 {
                let sum = g.ledger[p].iter().fold(before[p], |s, l| (s.0 + l.1, s.1 + l.2));
                let q = &g.players[p];
                assert!(!q.press || q.story.is_none(), "the press has no scandals");
                assert!(!q.jail || q.votes == 0 && q.secrets == 0 && g.crew(p) == 0, "nothing is left in jail");
                assert_eq!(sum, (g.players[p].votes, g.players[p].money), "{:?}", g.ledger[p]);
            }
            assert_eq!(city + g.city_why.iter().map(|w| w.1).sum::<i32>(), g.city);
        }
    }
}

/// Nobody loses votes to a scandal without a warning, a reason and a choice.
#[test]
fn scandals_warn_before_they_strike() {
    let names: Vec<_> = (0..3).map(|i| (format!("P{i}"), 0)).collect();
    let o = |a, t| Order { a, t };
    let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, 4);
    g.players[0].money = 40;
    assert!(!g.allowed(0, &[], o(Act::Probe, 1), false), "the start is quiet");
    g.round = 3;
    g.deck = vec![Event::Boom; 12];
    (g.players[1].secrets, g.players[1].dirt) = (2, vec![("deal", 1, 0), ("deal", 2, 0)]);
    g.set_orders(0, &[o(Act::Probe, 1), o(Act::Smear, 2)], false);
    // Secrets are found more often when there are many, never when there are none.
    let hits = |n: i32| (0..300).filter(|&seed| {
        let mut t = g.clone();
        (t.rng, t.players[1].secrets, t.players[1].dirt) = (Rng(seed), n, vec![("deal", 1, 0); n as usize]);
        t.resolve();
        t.players[1].case.is_some()
    }).count();
    let (none, one, three) = (hits(0), hits(1), hits(3));
    println!("traces: {:?}", DEALS.map(traces));
    println!("secrets found: {}% with one, {}% with three", one / 3, three / 3);
    assert!(none == 0 && one > 60 && three > one + 40);
    g = (0..99).map(|seed| { let mut t = g.clone(); t.rng = Rng(seed); t.resolve(); t }).find(|t| t.players[1].case.is_some()).unwrap();
    assert!(g.ledger.iter().flatten().all(|l| l.0 != "scandal"), "only a warning");
    let case = g.players[1].case.clone().unwrap();
    assert_eq!((case.why, case.by, case.step, case.left), ("probe", Some(0), 1, 2));
    let loss = |g: &Game, p: usize| g.ledger[p].iter().find(|l| l.0 == "scandal").map_or((0, 0), |l| (l.1, l.2));
    let court = |g: &Game| g.ledger[1].iter().find(|l| l.0 == "case").map_or((0, 0), |l| (l.1, l.2));
    (g.players[1].money, g.players[1].votes) = (40, 100);
    // Confess at once: three quarters of the harm. The case is over, and so are the secrets.
    let harm = g.harm(1);
    let mut said = g.clone();
    let mut list = vec![o(Act::Fund, 0); g.actions];
    list.push(o(Act::Confess, 0));
    said.set_orders(1, &list, false);
    assert_eq!(said.players[1].orders.len(), list.len(), "confessing is free");
    said.resolve();
    assert_eq!((court(&said), said.players[1].secrets, said.players[1].case.is_none()), ((-harm * 3 / 4, -20), 0, true), "and half of the money");
    // Pay: once is never enough, and each time everybody who knows has to be paid.
    let mut paid = g.clone();
    paid.set_orders(1, &[o(Act::Bribe, 0)], false);
    paid.resolve();
    assert_eq!(court(&paid), (0, -g.toll(1)));
    let c = paid.players[1].case.clone().expect("never in one week");
    assert!((c.step, c.left) == (1, 1) || (c.step, c.left) == (2, 2));
    while paid.players[1].case.is_some() {
        paid.players[1].money = 100;
        (paid.city, paid.deck) = (10, vec![Event::Boom; 12]);
        paid.set_orders(1, &[o(Act::Bribe, 0)], false);
        paid.resolve();
    }
    assert!((3..20).contains(&paid.players[1].secrets), "buried, but the bribes leave new secrets: {}", paid.players[1].secrets);
    // Say nothing: police, judge, trial. Half of the money is taken, and a career can end.
    let mut mute = g.clone();
    (mute.players[1].secrets, mute.players[1].dirt) = (RESIGN_AT, vec![("deal", 2, 0); RESIGN_AT as usize]);
    for step in [2, 3] {
        (mute.city, mute.deck) = (10, vec![Event::Boom; 12]);
        mute.resolve();
        assert_eq!(mute.players[1].case.as_ref().unwrap().step, step);
        assert!(court(&mute).0 < 0 && !mute.players[1].press);
    }
    mute.resolve();
    assert!(mute.players[1].press && mute.log.iter().any(|l| l.k == "trial"));
    assert!(g.allowed(1, &vec![o(Act::Fund, 0); g.actions], o(Act::Bribe, 0), false), "money, not an action");
    // A false rumour, denied by somebody with clean hands.
    assert!(g.players[2].story.as_ref().unwrap().fake);
    let mut court = g.clone();
    court.players[2].money = 9;
    court.set_orders(2, &[o(Act::Sue, 0)], false);
    court.resolve();
    assert_eq!((loss(&court, 2), loss(&court, 0)), ((2, -3), (-3, 0)), "the author pays");
    g.resolve();
    assert_eq!(loss(&g, 2), (0, 0), "clean hands lose nothing");
    assert!(!g.allowed(0, &[], o(Act::Smear, 2), false), "and are left in peace for a while");
}

#[test]
fn no_digging_at_the_start() {
    for seed in 0..300 {
        for rounds in [8, 12, 24] {
            let g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, rounds, 0, 0, seed);
            assert!(g.deck[..=quiet(rounds) as usize].iter().all(|e| !matches!(e, Event::Audit | Event::Leaks | Event::Accident)));
        }
    }
}

/// Trailing bots offer to join early, and deputies do more than campaign.
#[test]
fn bots_make_useful_deputies() {
    let (mut acts, mut weeks, mut asked) = (std::collections::BTreeMap::new(), 0, vec![]);
    let games = 200;
    for seed in 0..games {
        let names: Vec<_> = (0..6).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
        g.players[0].guest = true;
        let mut rng = Rng(seed);
        let mut first = None;
        while g.outcome.is_none() {
            for p in 0..6 {
                let mut o = bot::orders(&g, p, false, if p == 0 { 1 } else { 0 }, &mut rng);
                o.retain(|x| p > 0 || !matches!(x.a, Act::Pact | Act::Invite));
                g.set_orders(p, &o, false);
            }
            (1..6).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
            if let Some(o) = g.asks().into_iter().find(|l| l.to == 0 && l.kind == Act::Pact) {
                first = first.or(Some(g.round));
                g.accept(o.from, 0);
            }
            g.resolve();
            weeks += g.aid.iter().filter(|a| a.what == "week").count();
            g.aid.iter().for_each(|a| *acts.entry(a.what).or_insert(0) += 1);
        }
        asked.extend(first);
    }
    asked.sort();
    println!("deputies, {weeks} weeks: {acts:?}; offers in {} of {games} games, usually week {}", asked.len(), asked[asked.len() / 2]);
    assert!(asked.len() as u64 > games / 2 && asked[asked.len() / 2] <= 10);
    assert!(["smear", "fan", "reveal", "probe"].iter().filter_map(|k| acts.get(k)).sum::<usize>() * 6 > weeks);
}

/// Activists and posters win the undecided, never the voters of the others.
#[test]
fn only_the_undecided_listen() {
    let names: Vec<_> = (0..3).map(|i| (format!("P{i}"), 0)).collect();
    let o = |a, t| Order { a, t };
    let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, 4);
    g.deck = vec![Event::Boom; 12];
    let crew = g.crew(0);
    g.set_orders(0, &[o(Act::Recruit, 0), o(Act::Recruit, 0), o(Act::Posters, 1), o(Act::Posters, 2)], false);
    assert_eq!(g.players[0].orders.len(), 2, "one budget a week");
    let gain = |g: &Game, k: &str| g.ledger[0].iter().find(|l| l.0 == k).map_or(0, |l| l.1);
    let mut full = g.clone();
    g.resolve();
    assert_eq!((crew, g.crew(0), gain(&g, "crew"), gain(&g, "posters")), (4, 7, 1, 6));
    full.players[1].votes = full.electors - 20;
    full.resolve();
    assert_eq!((gain(&full, "crew"), gain(&full, "posters")), (0, 2), "few are left to convince");
    // Only the people of my districts give, more in big buildings, once in a while.
    g.districts.iter_mut().for_each(|d| d.owner = None);
    assert!(!g.allowed(0, &[], o(Act::Kickback, 0), false) && !g.allowed(0, &[], o(Act::Donor, 0), false));
    (g.districts[0].owner, g.districts[0].share[0]) = (Some(0), 900);
    let gifts = [0, 1, 2, 3].map(|l| { g.districts[0].level = l; g.gift(0) });
    assert!(gifts.windows(2).all(|w| w[0] < w[1]), "{gifts:?}");
    g.set_orders(0, &[o(Act::Donor, 0), o(Act::Kickback, 0)], false);
    g.resolve();
    assert!(gain(&g, "donors") == 0 && g.players[0].secrets == g.sin(0, o(Act::Kickback, 0)).max(4));
    assert!(!g.allowed(0, &[], o(Act::Donor, 0), false) && !g.allowed(0, &[], o(Act::Kickback, 0), false), "not every week");
}

/// Skeletons bring money at the start, and cost votes once dug up.
#[test]
fn skeletons_in_the_closet() {
    let names: Vec<_> = (0..3).map(|i| (format!("P{i}"), 0)).collect();
    let o = |a, t| Order { a, t };
    let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, 4);
    let cash = g.players[1].money;
    // 5 of each size to choose from, never the same ones for two players, and other ones in the next game.
    let offers: Vec<Vec<u16>> = g.players.iter().map(|p| p.offer.clone()).collect();
    assert!(offers.iter().all(|l| l.len() == 15 && (0..3).all(|z| l[5 * z..5 * z + 5].iter().all(|&b| bulk(b) == z))));
    assert!(offers[0].iter().all(|b| !offers[1].contains(b)) && offers[0] != Game::new(&names, Mode::Rivals, 12, 0, 0, 5).players[0].offer);
    // Two cities of 16 the same evening: 480 skeletons, all different.
    let many: Vec<_> = (0..16).map(|i| (format!("P{i}"), 0)).collect();
    let mut all: Vec<u16> = (0..2).flat_map(|t| {
        let mut g = Game::new(&many, Mode::Rivals, 12, 0, 0, t);
        g.deal(7, 16 * t as usize);
        g.players.into_iter().flat_map(|p| p.offer)
    }).collect();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 32 * 15);
    g.players[1].offer = (0..3).flat_map(|z| (0..5).map(move |k| 160 * z + k)).collect();
    g.set_bones(1, &[320, 0, 479]);
    g.set_bones(1, &[320, 0]);
    assert!(g.players[1].bones.is_empty(), "three, no less");
    g.set_bones(1, &[320, 0, 160]);
    g.set_bones(1, &[4, 320, 321]);
    assert_eq!((g.players[1].money - cash, g.players[1].bones.clone()), (13, vec![0, 160, 320]));
    assert!(g.view(0, false)["players"][1].get("bones").is_none(), "they are secret");
    g.deck = vec![Event::Boom; 12];
    g.resolve();
    assert!(g.players.iter().all(|p| p.bones.len() == 3));
    assert!(!g.allowed(0, &[], o(Act::Dig, 1), false), "the start is quiet");
    g.round = 4;
    for (answer, lost, left) in [(None, 0, 2), (Some(Act::Sorry), 3, 2), (Some(Act::Hush), 0, 2)] {
        let mut g = g.clone();
        g.players[1].money = 20;
        g.set_orders(0, &[o(Act::Dig, 1)], false);
        g.resolve();
        // Found, and kept: only the finder knows what, and the victim that somebody was there.
        assert!(g.players[1].story.is_none() && g.avenge(1).is_empty() && g.held(0, 1) == [0] && g.unknown(0, 1) == 2);
        let told = |g: &Game, p: usize, k: &str| g.view(p, false)["log"].as_array().unwrap().iter().any(|l| l["k"] == k);
        assert_eq!([0, 1, 2].map(|p| (told(&g, p, "dig"), told(&g, p, "dug"))), [(true, false), (false, true), (false, false)]);
        assert_eq!(g.view(1, false)["players"][1]["known"], serde_json::json!([[], null, null]));
        assert!(g.allowed(0, &[], o(Act::Reveal, 1), false) && !g.allowed(2, &[], o(Act::Reveal, 1), false));
        g.set_orders(0, &[o(Act::Reveal, 1)], false);
        g.resolve();
        assert_eq!(g.avenge(1), [0]);
        let s = g.players[1].story.clone().unwrap();
        assert_eq!((s.why, s.bones.clone(), s.votes, s.fake), ("bone", vec![0], 6, false));
        let lost = if answer.is_none() { s.loud(g.echo(1, Some(0)).0) } else { lost };
        assert!(answer.is_some() || (3..=6).contains(&lost), "{lost}");
        g.set_orders(1, &answer.map(|a| o(a, 0)).into_iter().collect::<Vec<_>>(), false);
        g.resolve();
        let loss = g.ledger[1].iter().find(|l| l.0 == "scandal").map_or(0, |l| -l.1);
        assert_eq!((loss, g.players[1].bones.len()), (lost, left), "{answer:?}");
        // Its name is in the papers, unless silence was bought.
        let quiet = answer == Some(Act::Hush);
        assert_eq!((g.log.iter().any(|l| l.k == "skeleton"), g.players[0].files[0].quiet.len()), (!quiet, quiet as usize));
    }
}

/// The same skeleton never comes out twice, whatever people answer.
#[test]
fn a_skeleton_is_dug_up_once() {
    let mut hushed = 0;
    for seed in 0..60 {
        let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
        let (mut g, mut rng, mut dug) = (Game::new(&names, Mode::Rivals, 24, 44, 6, seed), Rng(seed), [0; 5]);
        while g.outcome.is_none() {
            for p in 0..5 { let list = bot::orders(&g, p, false, 2, &mut rng); g.set_orders(p, &list, false); }
            g.resolve();
            for l in g.log.iter().filter(|l| l.k == "skeleton") { dug[l.p.unwrap() as usize] += 1 }
        }
        assert!(dug.iter().all(|&n| n <= 3), "{dug:?}");
        for f in g.players.iter().flat_map(|p| &p.files) {
            let mut b = f.bones.clone();
            b.sort();
            b.dedup();
            assert_eq!(b.len(), f.bones.len());
            hushed += f.quiet.len();
        }
    }
    assert!(hushed > 0, "somebody paid for silence");
}

/// Whoever leads a district is the strongest there, or equal to the strongest.
#[test]
fn the_strongest_leads() {
    let (mut wrong, mut ties, mut all) = (0, 0, 0);
    for seed in 0..150 {
        let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
        let mut rng = Rng(seed);
        while g.outcome.is_none() {
            (0..5).for_each(|p| { let o = bot::orders(&g, p, false, 2, &mut rng); g.set_orders(p, &o, false); });
            (0..5).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
            g.resolve();
            for d in &g.districts {
                let power = |o: u8| d.share[if o == CORP { 5 } else { o as usize }];
                let top = *d.share.iter().max().unwrap();
                let firsts = d.share.iter().filter(|&&i| i == top && top >= LEADER).count();
                all += 1;
                ties += (firsts > 1) as i32;
                wrong += if top == 0 { d.owner.is_some() } else { d.owner.map_or(firsts == 1, |o| power(o) < top) } as i32;
            }
        }
    }
    println!("districts: {wrong} led by the wrong person, {ties} ties, of {all}");
    assert_eq!(wrong, 0);
}

#[test]
fn building_brings_votes() {
    let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 12, 0, 0, 4);
    (g.districts[0].owner, g.districts[0].share[0], g.players[0].money) = (Some(0), 900, 20);
    for votes in [3, 4] {
        g.set_orders(0, &[Order { a: Act::Build, t: 0 }], false);
        g.resolve();
        assert!(g.ledger[0].contains(&("build", votes, 0)));
    }
}

/// Money: where it comes from, what a building pays back, and whether building is a good plan.
#[test]
fn money_and_buildings() {
    let mut rng = Rng(1);
    for n in [4, 7] {
        let mut from: BTreeMap<&str, i32> = BTreeMap::new();
        let mut hand = vec![0; 13];
        let (mut weeks, mut stuck, mut eaten) = (0, 0, 0);
        // For each sector: buildings, their price, money and votes won in the next 4 and 6 weeks.
        let mut pay = [[0f32; 5]; 4];
        for seed in 0..150 {
            let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
            while g.outcome.is_none() {
                for p in 0..n {
                    let o = bot::orders(&g, p, false, 1, &mut rng);
                    g.set_orders(p, &o, false);
                    bot::answer(&mut g, p, 1, &mut rng);
                }
                // The same city with one more building: what changes for its leader?
                if g.round == 4 {
                    for d in 0..g.districts.len() {
                        let Some(p) = g.districts[d].owner.filter(|&p| p != CORP && g.districts[d].level == 0).map(|p| p as usize) else { continue };
                        let (mut a, mut b) = (g.clone(), g.clone());
                        b.districts[d].level += 1;
                        let row = &mut pay[g.districts[d].sector as usize];
                        row[0] += 1.0;
                        row[1] += g.cost(Order { a: Act::Build, t: d as u8 }) as f32;
                        for w in 0..6 {
                            for x in [&mut a, &mut b] {
                                // The donors of the district give more to a bigger one.
                                x.set_orders(p, &[Order { a: Act::Donor, t: d as u8 }], false);
                                x.resolve();
                            }
                            if w == 3 { row[2] += (b.players[p].money - a.players[p].money) as f32 }
                        }
                        row[3] += (b.players[p].money - a.players[p].money) as f32;
                        row[4] += (b.players[p].votes - a.players[p].votes) as f32;
                    }
                }
                for p in g.active() {
                    weeks += 1;
                    hand[g.round as usize] += g.players[p].money;
                    stuck += (g.players[p].money < 4) as i32;
                }
                g.resolve();
                g.ledger.iter().flatten().for_each(|l| *from.entry(l.0).or_insert(0) += l.2);
                for p in g.active() {
                    let sum: i32 = g.ledger[p].iter().filter(|l| ["allowance", "districts", "rent", "wages"].contains(&l.0)).map(|l| l.2).sum();
                    eaten += (sum <= 0) as i32;
                }
            }
        }
        println!("money, {n} players: the activists eat all the income in {}% of the weeks", 100 * eaten / weeks);
        assert!(eaten * 100 < weeks * 3);
        let mut from: Vec<_> = from.into_iter().map(|(k, v)| (10 * v / weeks, k)).filter(|x| x.0 != 0).collect();
        from.sort();
        println!("money, {n} players: tenths a week for one person {from:?}");
        println!("money, {n} players: less than 4 in hand {}% of the time; in hand by week {:?}", 100 * stuck / weeks, &hand.iter().map(|h| h / (150 * n as i32)).collect::<Vec<_>>()[1..]);
        let of = |k: &str| from.iter().find(|x| x.1 == k).map_or(0, |x| x.0);
        assert!(of("districts") + of("rent") > -of("wages"), "districts and buildings pay the activists");
        for (s, r) in pay.iter().enumerate() {
            println!("money, {n} players: a building in sector {s} costs {:.1}, brings {:.1} in 4 weeks, {:.1} in 6, and {:.1} votes", r[1] / r[0], r[2] / r[0], r[3] / r[0], r[4] / r[0]);
            assert!(r[2] > r[1] * 0.6, "a first floor pays back most of its price in 4 weeks, even left alone");
        }
    }
    // The same normal campaign, with and without buildings.
    let (mut wins, mut cash, mut built) = ([0; 2], [0; 2], 0);
    for seed in 0..400 {
        let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
        let mut rng = Rng(seed);
        while g.outcome.is_none() {
            for p in 0..4 {
                let o = if g.players[p].press { bot::orders(&g, p, false, 1, &mut rng) } else { normal(&g, p, false, p % 2 == 0, &mut rng) };
                g.set_orders(p, &o, false);
            }
            g.resolve();
            if g.round == 8 { (0..4).for_each(|p| cash[p % 2] += g.players[p].money) }
        }
        built += g.players[0].built + g.players[2].built;
        wins[g.outcome.unwrap().winners[0] as usize % 2] += 1;
    }
    println!("money: builders win {}% (half would be equal), {:.1} buildings each; in hand in week 8: {} with, {} without", wins[0] / 4, built as f32 / 800.0, cash[0] / 800, cash[1] / 800);
    assert!(cash[0] > cash[1], "buildings bring money");
}

/// Influence must show in the votes.
#[test]
fn districts_make_votes() {
    let mut why: BTreeMap<&str, i32> = BTreeMap::new();
    let (mut most, mut others, mut first, mut games) = (0, 0, 0, 0);
    for n in [4, 6, 8] {
        for seed in 0..900 {
            let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
            let mut rng = Rng(seed);
            while g.round < 8 && g.outcome.is_none() {
                (0..n).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
                g.resolve();
                g.ledger.iter().flatten().filter(|l| l.1 > 0).for_each(|l| *why.entry(l.0).or_insert(0) += l.1);
            }
            let list = g.active();
            // Only somebody who clearly has the most influence in the city.
            let mut led: Vec<_> = list.iter().map(|&p| (g.districts.iter().map(|d| d.share[p]).sum::<i32>(), p)).collect();
            led.sort();
            let (top, p) = led[led.len() - 1];
            if top * 4 < led[led.len() - 2].0 * 5 { continue }
            games += 1;
            most += g.players[p].votes;
            others += list.iter().filter(|&&q| q != p).map(|&q| g.players[q].votes).sum::<i32>() / (list.len() as i32 - 1);
            first += list.iter().all(|&q| g.players[q].votes <= g.players[p].votes) as i32;
        }
    }
    let all: i32 = why.values().sum();
    let mut why: Vec<_> = why.into_iter().map(|(k, v)| (100 * v / all, k)).collect();
    why.sort();
    why.reverse();
    println!("most influence: {} votes, the others {}, first in {}% of {games} games. Votes come from {why:?}", most / games, others / games, first * 100 / games);
    assert!(first * 100 / games > 50 && most * 6 > others * 7);
}

#[test]
fn beating_meridian_pays() {
    let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 12, 0, 0, 4);
    (g.districts[0].owner, g.districts[0].inf[0], g.districts[0].share) = (Some(CORP), 6, vec![200, 0, 250]);
    g.corp_targets.clear();
    g.set_orders(0, &[Order { a: Act::Campaign, t: 0 }], false);
    g.resolve();
    assert_eq!(g.districts[0].owner, Some(0));
    assert!(g.ledger[0].contains(&("freed", 4, 0)));
}

/// Leading the first round must be worth something, without deciding everything.
#[test]
fn the_first_round_matters() {
    for n in [4, 6] {
        let (mut won, mut easy, mut big) = (0, 0, 0);
        for seed in 0..300 {
            let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
            let mut rng = Rng(seed);
            let mut lead = (0, false);
            while g.outcome.is_none() {
                (0..n).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
                (0..n).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                g.resolve();
                let v: Vec<_> = g.log.iter().filter(|l| l.k.starts_with("first_")).map(|l| (l.p.unwrap(), l.n)).collect();
                if !v.is_empty() {
                    lead = (v[0].0, v[0].1 * 4 > v[1].1 * 5);
                }
            }
            let w = g.outcome.unwrap().winners.first() == Some(&lead.0);
            won += w as i32;
            big += lead.1 as i32;
            easy += (w && lead.1) as i32;
        }
        println!("first round, {n} players: the leader wins {}%, a comfortable leader {}% ({big} games)", won / 3, 100 * easy / big.max(1));
    }
}

/// Ways to raise money when short of it, played by somebody otherwise like the bots around: is crime worth it?
#[test]
fn money_and_risk() {
    let games = 4000;
    let (mut wins, mut ends) = (vec![], vec![]);
    for name in ["honest", "one secret at most", "greedy, pays", "greedy, confesses", "greedy, silent", "dirty, then clean"] {
        let (mut won, mut total, mut ruined, mut cases, mut paid, mut all) = (0, 0, 0, 0, 0, vec![]);
        for seed in 0..games {
            let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
            let mut rng = Rng(seed);
            while g.outcome.is_none() {
                for p in 0..4 {
                    let mut o = bot::orders(&g, p, false, if p == 0 { 2 } else { 1 }, &mut rng);
                    if p == 0 && !g.players[0].press {
                        let q = &g.players[0];
                        o.retain(|x| !matches!(x.a, Act::Deal | Act::Kickback | Act::Foreign | Act::Propaganda | Act::Smear | Act::Frame | Act::Rig | Act::Twist
                            | Act::Exploit | Act::Favor | Act::Clean | Act::Donor | Act::Fund | Act::Pact | Act::Bribe | Act::Confess) && !x.a.answer());
                        let able = |a: Act, t: usize| g.allowed(0, &[], Order { a, t: t as u8 }, false).then_some(Order { a, t: t as u8 });
                        let gift = (0..g.districts.len()).filter(|&d| able(Act::Donor, d).is_some()).max_by_key(|&d| g.gift(d));
                        let legal = gift.map(|d| Order { a: Act::Donor, t: d as u8 }).or(able(Act::Fund, 0));
                        let dirty = (0..4).find_map(|s| able(Act::Kickback, s)).or(able(Act::Deal, 0));
                        let raise = match name {
                            "honest" => legal,
                            "one secret at most" if q.secrets > 0 => legal,
                            "one secret at most" => able(Act::Deal, 0),
                            "dirty, then clean" if q.secrets > 1 => able(Act::Clean, 0),
                            _ => dirty,
                        };
                        if q.money < 14 || name == "dirty, then clean" && q.secrets > 1 { o.splice(0..0, raise); }
                        if q.case.is_some() && name != "greedy, silent" {
                            let pay = q.money >= g.toll(0) && name != "greedy, confesses";
                            paid += if pay { g.toll(0) } else { 0 };
                            o.insert(0, Order { a: if pay { Act::Bribe } else { Act::Confess }, t: 0 });
                        }
                        if let Some(s) = &q.story { o.insert(0, Order { a: if s.fake { Act::Deny } else { Act::Sorry }, t: 0 }) }
                    }
                    g.set_orders(p, &o, false);
                    bot::answer(&mut g, p, 1, &mut rng);
                }
                let (before, was) = (g.players[0].case.is_some(), g.players[0].press);
                g.resolve();
                cases += (!before && g.players[0].case.is_some()) as i32;
                ruined += (!was && g.log.iter().any(|l| matches!(l.k, "resign" | "jail") && l.p == Some(0))) as i32;
            }
            total += g.players[0].votes;
            all.push(g.players[0].votes);
            won += (g.outcome.as_ref().unwrap().winners.first() == Some(&0)) as i32;
        }
        all.sort();
        let n = games as i32;
        wins.push(100 * won / n);
        ends.push(100 * ruined / n);
        println!("raising money, {name}: wins {}%, {} votes ({} to {}), career ended {}%, {:.1} cases, {:.1} paid", 100 * won / n, total / n, all[games as usize / 10], all[games as usize * 9 / 10], 100 * ruined / n, cases as f32 / n as f32, paid as f32 / n as f32);
    }
    // Nobody finds a sure way to win, honest or not. Hoping that nobody notices is the worst idea.
    let honest = wins[0];
    assert!(wins.iter().all(|w| *w < honest + 9) && honest < wins[1] + 18 && honest < wins[3] + 14, "{wins:?}");
    assert!(wins[4] + 6 < honest && ends[4] > 2 && ends[..4].iter().all(|e| *e < 3), "{wins:?} {ends:?}");
}

/// Without Meridian, the candidates are alone in the city, and the campaign keeps its rhythm.
#[test]
fn the_city_without_meridian() {
    let mut open = [0; 2];
    for seed in 0..200 {
        for (k, with) in [true, false].into_iter().enumerate() {
            let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
            if !with { g.no_corp() }
            let mut rng = Rng(seed);
            while g.outcome.is_none() {
                (0..4).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
                (0..4).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                g.resolve();
                if !with {
                    assert!(g.corp_votes == 0 && g.corp_targets.is_empty() && g.log.iter().all(|l| !l.k.starts_with("corp")));
                    assert!(g.districts.iter().all(|d| d.owner != Some(CORP) && d.corp == 0 && *d.share.last().unwrap() == 0));
                }
            }
            open[k] += 100 * g.undecided() / g.electors;
        }
    }
    println!("undecided at the end: {}% with Meridian, {}% without", open[0] / 200, open[1] / 200);
    assert!(open[1] / 200 < 30);
}

/// Proposals: a common theme first, then both win; a refusal helps the one who refuses; promises can be broken.
#[test]
fn alliances_need_a_common_theme() {
    let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
    let o = |a: Act, t: usize| Order { a, t: t as u8 };
    let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, 7);
    (g.round, g.deck, g.people) = (4, vec![Event::Boom; 12], vec![true; 5]);
    for p in 0..5 {
        g.players[p].themes = (0..3).map(|k| (p * 3 + k) as u8).collect();
        (g.players[p].votes, g.players[p].money, g.players[p].bones) = (50 + p as i32, 20, vec![0, 160, 320]);
    }
    let line = |g: &Game, p: usize, k: &str| g.ledger[p].iter().find(|l| l.0 == k).map_or((0, 0), |l| (l.1, l.2));
    // 1 and 2 write to 0 in the same week, and 3 writes to 4.
    g.set_orders(1, &[o(Act::Promise, 0), o(Act::Trust, 0)], false);
    assert_eq!(g.players[1].orders.len(), 1, "one proposal per person");
    g.set_orders(2, &[o(Act::Trust, 0)], false);
    g.set_orders(3, &[o(Act::Invite, 4)], false);
    g.resolve();
    assert_eq!(g.letters.len(), 3);
    // No to the second. Yes to the first: 0 stays, so 0 chooses, and 1 follows, for good.
    g.reply(0, 2, false, None);
    let bridges = g.bridges(0, 1);
    assert_eq!(bridges, g.players[0].themes);
    g.reply(0, 1, true, Some(bridges[1]));
    g.reply(0, 1, false, None);
    assert_eq!(g.common(0, 1), vec![bridges[1]]);
    assert_eq!((g.max(0), g.max(1), g.max(2)), (g.actions - 1, g.actions - 1, g.actions));
    assert_eq!((g.players[1].themes.len(), g.letters[0].yes), (3, Some(true)));
    // 4 says yes, but it is 3 who stays and chooses.
    g.reply(4, 3, true, None);
    assert_eq!((g.to_choose(3), g.common(3, 4).len()), (vec![4], 0));
    let t = g.bridges(3, 4)[0];
    g.choose(3, 4, t);
    assert!(g.to_choose(3).is_empty() && g.players[4].themes.contains(&t));
    g.resolve();
    assert_eq!((line(&g, 0, "talks").0, line(&g, 1, "talks").0, line(&g, 2, "talks").0), (3 + 2, 3, -2));
    assert_eq!((g.players[4].boss, g.truces.len()), (Some(3), 1));
    assert!(g.truce(0).unwrap().due > g.round);
    // Until the vote: a common theme helps both, and the one who stays pays the other.
    g.resolve();
    assert_eq!((line(&g, 0, "truce"), line(&g, 1, "truce")), ((1, -2), (1, 2)));
    while g.round < g.truce(1).unwrap().due {
        g.city = 10;
        g.resolve();
    }
    // The promise: kept, or not.
    for keep in [true, false] {
        let mut g = g.clone();
        g.city = 10;
        let (votes, theme) = (g.players[1].votes, g.common(0, 1)[0]);
        g.keep(1, keep);
        g.resolve();
        assert!(g.truces.is_empty());
        if keep {
            assert_eq!(g.players[1].boss, Some(0));
        } else {
            assert_eq!(line(&g, 1, "truce").0, -(votes / 10).max(3));
            assert!(g.doubt(1, theme).is_some() && g.log.iter().any(|l| l.k == "broke"));
        }
    }
    // The visitor: an answer cannot be changed; dirty money leaves secrets.
    let visit = |kind| Visit { kind, d: 0, theme: 4, against: Some(1), money: 16, votes: 0, yes: None };
    for (kind, secrets) in [("gift", 0), ("shady", 2)] {
        let mut g = g.clone();
        g.players[0].visit = Some(visit(kind));
        let (cash, heat) = (g.players[0].money, g.aim[4]);
        g.receive_visit(0, true);
        g.receive_visit(0, true);
        assert_eq!((g.players[0].money, g.players[0].secrets, g.aim[4]), (cash + 16, secrets, heat + 12));
        assert_eq!(g.doubt(0, 1).is_some(), kind == "gift", "honest money is public");
        g.resolve();
        assert_eq!(line(&g, 0, "visit"), (0, 16));
    }
}

/// Cities from 3 x 3 to 6 x 6: every campaign keeps its rhythm, and jail stays an accident.
#[test]
fn cities_of_every_size() {
    for size in [33, 43, 44, 45, 55, 66] {
        let (mut open, mut first, mut last, mut jail, mut poor, games) = (0, 0, 0, 0, 0, 40);
        for seed in 0..games {
            let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, size, 0, seed);
            assert_eq!((g.districts.len(), g.sectors()), ((size / 10) * (size % 10), size / 10));
            let mut rng = Rng(seed);
            while g.outcome.is_none() {
                (0..5).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
                (0..5).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                if g.round == 8 { open += 100 * g.undecided() / g.electors }
                poor += (g.players[0].money < 3) as i32;
                g.resolve();
            }
            last += 100 * g.undecided() / g.electors;
            first += g.players.iter().map(|q| q.votes).max().unwrap();
            jail += g.players.iter().filter(|q| q.jail).count();
        }
        let n = games as i32;
        println!("city {size}: {}% undecided in week 8, {}% at the end, winner {} votes, {:.2} in jail, poor {}% of the weeks", open / n, last / n, first / n, jail as f32 / n as f32, 100 * poor / 12 / n);
    }
}

/// Suspicion, vendettas, jail, and what follows.
#[test]
fn an_eye_for_an_eye() {
    let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
    let o = |a: Act, t: usize| Order { a, t: t as u8 };
    let mut g = Game::new(&names, Mode::Rivals, 24, 0, 0, 7);
    (g.round, g.deck) = (5, vec![Event::Boom; 24]);
    for p in 0..5 {
        g.players[p].themes = (0..3).map(|k| (p * 3 + k) as u8).collect();
        (g.players[p].votes, g.players[p].money, g.players[p].bones) = (100, 60, vec![0, 160, 320]);
    }
    let line = |g: &Game, p: usize, k: &str| g.ledger[p].iter().find(|l| l.0 == k).map_or((0, 0), |l| (l.1, l.2));
    let guilty = |g: &mut Game, p: usize, n: i32| (g.players[p].secrets, g.players[p].dirt) = (n, vec![("deal", 1, 0); n as usize]);
    // One secret always comes out in the end, sooner with more of them, later with friends.
    let weeks = |n: i32, cover: bool| {
        let mut g = g.clone();
        guilty(&mut g, 1, n);
        (1..19).find(|_| {
            g.city = 10;
            g.set_orders(1, if cover { &[Order { a: Act::Cover, t: 0 }] } else { &[] }, false);
            g.resolve();
            g.players[1].case.is_some()
        })
    };
    let (one, three) = (weeks(1, false).unwrap(), weeks(3, false).unwrap());
    println!("a case after {one} weeks with one secret, {three} with three");
    assert!(one > three && three >= 3 && one <= 9 && weeks(1, true).is_none());
    // 0 brings out a skeleton of 1, who gets one extra action, free against 0.
    g.players[0].files.push(File { p: 1, bones: vec![0], ..File::default() });
    g.set_orders(0, &[o(Act::Reveal, 1)], false);
    g.resolve();
    assert_eq!(g.avenge(1), [0]);
    let full = vec![o(Act::Fund, 0); g.actions];
    assert!(g.allowed(1, &full, o(Act::Dig, 0), false) && g.allowed(1, &full, o(Act::Recruit, 0), false) && !g.allowed(2, &full, o(Act::Dig, 0), false), "one more action, for anything");
    assert_eq!((g.price(1, o(Act::Dig, 0)), g.price(1, o(Act::Dig, 2)) > 0), (0, true));
    // Two attackers in the same week: two extra actions, but not three.
    let mut two = g.clone();
    two.players[1].revenge.push((2, two.round));
    let one = [&full[..], &[o(Act::Dig, 0)]].concat();
    assert!(two.allowed(1, &one, o(Act::Probe, 2), false) && !g.allowed(1, &one, o(Act::Probe, 2), false));
    let both = [&one[..], &[o(Act::Probe, 2)]].concat();
    assert!(!two.allowed(1, &both, o(Act::Probe, 0), false));
    // The story hurts for a while, even once it is over.
    g.set_orders(1, &[o(Act::Sorry, 0)], false);
    g.resolve();
    assert_eq!(line(&g, 1, "scar"), (-1, 0));
    // A first small case: a fine. A second one: jail, and the ones they helped suffer too.
    let trial = |g: &mut Game, p: usize| {
        g.players[p].case = Some(Case { step: 3, left: 1, why: "tip", by: None, finders: vec![], paid: 0, charges: vec![], trail: vec![], bought: 0 });
        g.city = 10;
        g.resolve();
    };
    guilty(&mut g, 0, 1);
    g.players[0].helped = vec![2];
    trial(&mut g, 0);
    assert!(!g.players[0].press && g.players[0].record == 1);
    guilty(&mut g, 0, 1);
    let lost = g.players[1].scars[0].lost;
    trial(&mut g, 0);
    let q = &g.players[0];
    assert!(q.jail && q.press && (q.votes, q.money, q.secrets, g.crew(0)) == (0, 0, 0, 0));
    assert!(g.districts.iter().all(|d| d.share[0] == 0 && d.owner != Some(0)));
    assert!(line(&g, 2, "career").0 <= -3, "guilty friends");
    assert!(line(&g, 1, "career").0 >= lost + 3 && g.players[1].scars.is_empty(), "the victim is believed at last");
    // From jail: one voice. True, a case opens. False, silence for good.
    guilty(&mut g, 3, 1);
    assert!(!g.allowed(0, &[], o(Act::Fund, 0), false) && !g.allowed(0, &[], o(Act::Comeback, 0), false) && g.allowed(0, &[], o(Act::Accuse, 3), false));
    g.set_orders(0, &[o(Act::Accuse, 3)], false);
    g.resolve();
    assert!(g.players[3].case.as_ref().map_or(false, |c| c.why == "accused") && !g.players[0].struck);
    g.set_orders(0, &[o(Act::Accuse, 4)], false);
    g.players[4].secrets = 0;
    g.resolve();
    assert!(g.players[0].struck && !g.allowed(0, &[], o(Act::Accuse, 3), false));
}

/// Before the campaign, the ratings are only polls: right as often as they say.
#[test]
fn first_ratings_are_polls() {
    let (mut right, mut said, mut all) = (0, 0, 0);
    for seed in 0..300 {
        let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 12, 0, 0, seed);
        g.start_draft();
        for t in 0..THEMES {
            all += 1;
            said += g.guess[t].1;
            right += (g.seen(t) == g.level(t)) as usize * 100;
        }
        g.draft.clear();
        assert!((0..THEMES).all(|t| g.seen(t) == g.level(t)));
    }
    println!("first ratings: right {}% of the time, {}% announced", right / all, said / all);
    assert!((right / all).abs_diff(said / all) < 4);
}

/// Out of the race: help a finalist, and become a deputy, by right or by the choice of the mayor.
#[test]
fn out_of_the_race_but_not_of_the_game() {
    let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
    let o = |a: Act, t: usize| Order { a, t: t as u8 };
    let mut g = Game::new(&names, Mode::Rivals, 12, 0, 8, 7);
    (g.round, g.deck) = (12, vec![Event::Boom; 12]);
    for p in 0..5 { (g.players[p].votes, g.players[p].money, g.players[p].themes) = (100 - 10 * p as i32, 20, vec![p as u8]) }
    for p in 2..5 { (g.players[p].press, g.players[p].votes, g.players[p].first) = (true, 0, 50 - p as i32) }
    g.players[0].votes = 300;
    assert_eq!((g.max(0), g.max(3)), (8, 4), "half of the actions");
    // The page offers these to everybody, whoever the target is.
    let offered = |g: &Game, me: usize, a: &str| g.view(me, false)["can"].as_array().unwrap().iter().filter(|c| c[0] == a).map(|c| c[1].as_u64().unwrap()).collect::<Vec<_>>();
    assert_eq!((offered(&g, 3, "donate"), offered(&g, 3, "endorse")), (vec![0, 1], vec![0, 1]));
    let mut jail = g.clone();
    jail.players[2].jail = true;
    assert_eq!(offered(&jail, 2, "accuse"), vec![0, 1, 3, 4]);
    // 3 helps 0 the most. 0 promises the free seat to 4, and 2 did nothing.
    g.set_orders(3, &[o(Act::Endorse, 0), o(Act::Donate, 0), o(Act::Donate, 1)], false);
    g.promise(0, 4);
    g.promise(0, 1);
    assert_eq!(g.players[0].seat, Some(4), "not to a rival still in the race");
    g.resolve();
    assert_eq!((g.owes(0, 3), g.owes(1, 3)), (4, 2));
    let team = |g: &Game| g.outcome.as_ref().unwrap().deputies.iter().map(|d| (d.p, d.why)).collect::<Vec<_>>();
    assert_eq!((g.outcome.as_ref().unwrap().mayor, team(&g)), (Some(0), vec![(3, "helped"), (4, "chosen")]));
    // The mayor can change their mind, only for the free seat, and nobody else can.
    g.appoint(1, 2);
    g.appoint(0, 3);
    assert_eq!(team(&g).len(), 2);
    g.appoint(0, 1);
    let out = g.outcome.as_ref().unwrap();
    assert_eq!((out.winners.clone(), out.broken), (vec![0, 3, 1], Some(4)));
}

/// How often do those out at the first vote end up deputies?
#[test]
fn seats_for_the_eliminated() {
    let (mut outs, mut seats, mut why, mut third) = (0, 0, std::collections::BTreeMap::new(), 0);
    for seed in 0..200 {
        let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
        let mut rng = Rng(seed);
        while g.outcome.is_none() {
            (0..5).for_each(|p| { let o = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &o, false); });
            (0..5).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
            g.resolve();
        }
        let out = g.outcome.as_ref().unwrap();
        let gone: Vec<usize> = (0..5).filter(|&p| g.players[p].press).collect();
        outs += gone.len();
        seats += gone.iter().filter(|&&p| out.winners.contains(&(p as u8))).count();
        let best = gone.iter().copied().max_by_key(|&p| g.players[p].first);
        third += best.map_or(false, |p| out.winners.contains(&(p as u8))) as i32;
        out.deputies.iter().for_each(|d| *why.entry(d.why).or_insert(0) += 1);
    }
    println!("eliminated: {}% become deputies, {}% of the best placed; {why:?} in 200 games", 100 * seats / outs, third / 2);
    assert!(seats * 100 / outs > 40);
}

/// Investigations are written in a file, which says when to call the police.
#[test]
fn a_file_on_each_rival() {
    let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
    let o = |a: Act, t: usize| Order { a, t: t as u8 };
    let mut g = Game::new(&names, Mode::Rivals, 24, 0, 0, 7);
    let first = |g: &Game, t: usize| g.advice(0, t).first().copied();
    assert_eq!(first(&g, 1), Some((None, "quiet")));
    (g.round, g.deck) = (5, vec![Event::Boom; 24]);
    for p in 0..4 {
        (g.players[p].votes, g.players[p].money, g.players[p].bones) = (100, 60, vec![0, 160, 320]);
        g.players[p].themes = (0..3).map(|k| (p * 3 + k) as u8).collect();
    }
    g.districts.iter_mut().for_each(|d| d.owner = None);
    (g.players[1].secrets, g.players[1].dirt) = (4, vec![("deal", 1, 0), ("bribe", 2, 0), ("deal", 3, 0), ("deal", 4, 0)]);
    assert_eq!(first(&g, 1), Some((Some(Act::Probe), "look")), "first a proof");
    // Found for sure, with the police in reach.
    g = (0..99).map(|seed| { let mut t = g.clone(); t.rng = Rng(seed); t.set_orders(0, &[o(Act::Probe, 1), o(Act::Dig, 2), o(Act::Probe, 3)], false); t.resolve(); t }).find(|t| t.players[1].case.is_some()).unwrap();
    let file = |g: &Game, t: u8| g.players[0].files.iter().find(|f| f.p == t).cloned().unwrap();
    assert_eq!((file(&g, 1).dirt.len(), file(&g, 1).week), (4, 5), "what, and when");
    assert_eq!((file(&g, 2).bones, file(&g, 3).dirt.len()), (vec![0], 0));
    assert_eq!(first(&g, 3), Some((None, "nothing")));
    assert!(g.players[2].files.is_empty(), "only for whoever looked");
    let works = 3 * g.cols;
    let near = |g: &Game| g.advice(0, 1).iter().any(|x| x.1 == "raid" || x.1 == "jail");
    g.districts[works].owner = None;
    g.districts[works..works + 4.min(g.cols)].iter_mut().for_each(|d| d.owner = None);
    assert!(!near(&g) && g.advice(0, 1).iter().any(|x| x.1 == "services"));
    g.districts[works].owner = Some(0);
    assert!(near(&g));
    // The police move the case forward, as the advice says.
    let step = g.players[1].case.as_ref().unwrap().step;
    let mut raid = g.clone();
    raid.set_orders(0, &[o(Act::Raid, 1)], false);
    raid.set_orders(1, &[o(Act::Bribe, 0)], false);
    raid.resolve();
    assert!(raid.players[1].case.as_ref().unwrap().step > step);
    // Once they confess, the file says so.
    g.set_orders(1, &[o(Act::Confess, 0)], false);
    g.resolve();
    assert!(!g.proof(0, 1) && !near(&g));
}

/// More than half of the votes cast at the first round: elected, no second round.
#[test]
fn majority_at_the_first_round() {
    let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
    for (votes, over) in [(900, true), (290, false)] {
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, 7);
        (g.round, g.deck) = (g.first_vote().unwrap(), vec![Event::Boom; 12]);
        for p in 0..4 { (g.players[p].votes, g.players[p].themes) = (if p == 1 { votes } else { 100 }, vec![p as u8]) }
        g.electors = 2000;
        g.resolve();
        assert_eq!(g.outcome.is_some(), over);
        if let Some(o) = &g.outcome {
            assert!(o.firsts == vec![1] && o.early > Some(50) && o.mayor == Some(1) && o.deputies.len() == 1);
            assert!(g.log.iter().all(|l| l.k != "first_out") && g.players.iter().all(|q| !q.press));
        }
    }
    for (n, strong) in [(3, false), (4, false), (5, false), (8, false), (3, true), (4, true), (5, true), (8, true)] {
        let mut early = 0;
        for seed in 0..100 {
            let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
            let mut rng = Rng(seed);
            while g.outcome.is_none() {
                (0..n).for_each(|p| { let o = bot::orders(&g, p, false, if p == 0 || !strong { 2 } else { 0 }, &mut rng); g.set_orders(p, &o, false); });
                (0..n).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                g.resolve();
            }
            early += g.outcome.unwrap().early.is_some() as i32;
        }
        println!("elected at the first round, {n} players, {}: {early}%", if strong { "one much stronger" } else { "equals" });
    }
}

/// Scandals hurt the city, a skeleton has one finder, and crises matter.
#[test]
fn a_sick_city() {
    let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 24, 0, 0, 7);
    (g.round, g.deck, g.city) = (5, vec![Event::Boom; 24], 8);
    for p in 0..4 {
        (g.players[p].votes, g.players[p].money, g.players[p].bones) = (100, 60, vec![]);
        g.players[p].themes = (0..3).map(|k| (p * 3 + k) as u8).collect();
    }
    g.players[1].bones = vec![0];
    let dig = Order { a: Act::Dig, t: 1 };
    // Two rivals find the same skeleton: they bring it out together, for one scandal, and then it is worth nothing.
    let mut two = g.clone();
    two.players[1].bones = vec![0, 160];
    for p in [0, 2] { two.set_orders(p, &[dig], false) }
    two.resolve();
    assert_eq!((two.held(0, 1), two.held(2, 1), two.held(3, 1)), (vec![0], vec![0], vec![]));
    let out = Order { a: Act::Reveal, t: 1 };
    for p in [0, 2] { two.set_orders(p, &[out], false) }
    two.resolve();
    assert_eq!((two.players[1].bones.len(), two.players[1].story.as_ref().unwrap().bones.len()), (1, 1));
    assert_eq!(two.log.iter().filter(|l| l.k == "reveal").count(), 2);
    assert!(two.held(0, 1).is_empty() && !two.allowed(0, &[], out, false) && two.allowed(0, &[], dig, false));
    // Several at once, for a bigger scandal.
    two.players[1].bones = vec![160, 320];
    two.players[0].files[0].bones = vec![0, 160, 320];
    two.set_orders(0, &[out], false);
    two.resolve();
    assert_eq!(two.players[1].story.as_ref().unwrap().bones, [160, 320]);
    // An ally who does it already.
    let mut team = g.clone();
    let probe = Order { a: Act::Probe, t: 1 };
    (team.players[2].press, team.players[2].boss) = (true, Some(0));
    // Most of the time, allies offer to work for the candidate.
    let mut work = 0;
    for seed in 0..100 {
        let mut t = team.clone();
        bot::suggest(&mut t, 2, false, &mut Rng(seed));
        work += matches!(t.players[2].idea, Some((o, None)) if matches!(o.a, Act::Campaign | Act::Recruit)) as i32;
    }
    assert!((40..80).contains(&work), "{work}% of the ideas are work");
    team.players[2].idea = Some((probe, None));
    assert!(team.allowed(0, &[], probe, false));
    team.players[2].idea = Some((probe, Some(true)));
    assert!(!team.allowed(0, &[], probe, false) && team.taken(0, probe) == Some("ally"));
    assert!(team.allowed(3, &[], probe, false), "rivals can investigate too");
    g.set_orders(0, &[dig], false);
    g.resolve();
    assert!(!g.allowed(0, &[], dig, false), "nothing more to find");
    g.set_orders(0, &[out], false);
    g.resolve();
    g.city = 8;
    g.resolve();
    assert_eq!(g.city_why, vec![("skeleton", -1)]);
    // Real campaigns: how healthy is the city?
    for (rounds, n, level) in [(12, 4, 0), (12, 4, 2), (20, 5, 1), (24, 7, 1), (24, 3, 2)] {
        let games = 60;
        let (mut mean, mut low, mut end, mut fall, mut weeks, mut lost, mut crises) = (0, 0, 0, 0, 0, 0, 0);
        let mut why = std::collections::BTreeMap::new();
        for seed in 0..games {
            let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, rounds, 0, 0, seed);
            let mut rng = Rng(seed);
            let mut min = 10;
            while g.outcome.is_none() {
                (0..n).for_each(|p| { let o = bot::orders(&g, p, false, level, &mut rng); g.set_orders(p, &o, false); });
                (0..n).for_each(|p| bot::answer(&mut g, p, level, &mut rng));
                crises += g.event().crisis().is_some() as i32;
                g.resolve();
                lost += g.log.iter().any(|l| l.k == "crisis_no") as i32;
                for w in &g.city_why { *why.entry(w.0).or_insert(0) += w.1 }
                (mean, weeks, min) = (mean + g.city, weeks + 1, min.min(g.city));
            }
            (low, end, fall) = (low + min, end + g.city, fall + (g.city <= 0) as i32);
        }
        println!("health {rounds} weeks {n} players level {level}: mean {:.1}, lowest {:.1}, end {:.1}, bankrupt {}%, crises lost {}% of {crises}, {why:?}", mean as f32 / weeks as f32, low as f32 / games as f32, end as f32 / games as f32, fall * 100 / games as i32, lost * 100 / crises.max(1));
    }
}

/// An offer that falls through says why, and a double game can be exposed.
#[test]
fn two_faced_offers() {
    let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 24, 0, 0, 7);
    (g.round, g.deck, g.people) = (6, vec![Event::Boom; 24], vec![true, false, false, false, false]);
    for p in 0..5 {
        (g.players[p].votes, g.players[p].themes) = (100, (0..3).map(|k| (p * 3 + k) as u8).collect());
    }
    let l = Letter { from: 1, to: 0, kind: Act::Trust, yes: None, void: "" };
    let deal = |lead, other| Truce { lead, other, due: 16, keep: None };
    g.letters = vec![l];
    assert_eq!(g.void(&l), "");
    let why = |t: Option<Truce>, round: u32| { let mut x = g.clone(); x.truces.extend(t); x.round = round; x.void(&l) };
    assert_eq!([why(Some(deal(1, 2)), 6), why(Some(deal(0, 2)), 6), why(None, 24)], ["withdrawn", "taken", "changed"]);
    // Refusing: the double game costs much more than a normal refusal, and stays in memory.
    let mut votes = vec![];
    for t in [Some(deal(1, 2)), None] {
        let mut x = g.clone();
        x.truces.extend(t);
        x.reply(0, 1, true, None);
        assert_eq!(x.letters[0].yes, if x.truces.is_empty() { Some(true) } else { None }, "too late to accept");
        x.letters[0].yes = None;
        x.reply(0, 1, false, None);
        x.resolve();
        assert_eq!(x.log.iter().any(|l| l.k == "exposed"), !x.truces.is_empty());
        votes.push((x.players[1].fickle, x.players[1].doubts.len()));
    }
    assert_eq!(votes, [(1, 1), (0, 0)]);
}

/// 10% of the votes cast to stay for the second round, and always the best two.
#[test]
fn ten_percent_to_qualify() {
    let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
    // Votes just before the count: the last one is above or below 10%.
    for (votes, left) in [([400, 300, 200, 150, 60], 4), ([400, 300, 200, 200, 200], 5), ([480, 60, 50, 40, 30], 2)] {
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, 7);
        (g.round, g.deck, g.corp_votes) = (g.first_vote().unwrap(), vec![Event::Boom; 12], if left == 2 { 400 } else { 0 });
        g.districts.iter_mut().for_each(|d| d.owner = None);
        for p in 0..5 { (g.players[p].votes, g.players[p].themes) = (votes[p], vec![p as u8]) }
        g.electors = 3000;
        g.resolve();
        assert_eq!((g.active().len(), g.outcome.is_none()), (left, true), "{votes:?}");
        assert!(g.log.iter().filter(|l| l.k == "first_in").all(|l| l.t.unwrap() >= 10 || left == 2));
    }
    for (n, level, part) in [(3, 1, 10), (4, 0, 10), (4, 1, 10), (5, 1, 10), (8, 1, 10), (3, 1, 25), (4, 0, 25), (4, 1, 25), (5, 1, 25), (8, 1, 25)] {
        let (mut open, mut two, mut end, mut seen, mut firsts) = (0, 0, 0, 0, 0);
        for seed in 0..100 {
            let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, seed);
            g.qualify = part;
            let (mut rng, mut lead) = (Rng(seed), None);
            while g.outcome.is_none() {
                (0..n).for_each(|p| { let o = bot::orders(&g, p, false, level, &mut rng); g.set_orders(p, &o, false); });
                (0..n).for_each(|p| bot::answer(&mut g, p, level, &mut rng));
                g.resolve();
                let ins: Vec<_> = g.log.iter().filter(|l| l.k == "first_in").collect();
                if !ins.is_empty() {
                    (seen, open, two, lead) = (seen + 1, open + ins.len(), two + g.log.iter().filter(|l| l.k == "first_out").count(), ins[0].p);
                }
            }
            end += g.active().len();
            firsts += (lead.is_some() && g.outcome.unwrap().firsts.first() == lead.as_ref()) as i32;
        }
        println!("first round at {part}%, {n} players level {level}: {:.1} qualify, {:.1} out, {:.1} candidates at the end, the first one wins {}%", open as f32 / seen as f32, two as f32 / seen as f32, end as f32 / 100.0, firsts * 100 / seen);
    }
}

/// Several attacks in one week: how much does it cost to be hit, and which way out is best?
/// 500 campaigns for each case, on 4 threads.
#[test]
fn storms() {
    let ways = ["ignore", "sorry", "hush", "deny"];
    let attacks = [Act::Reveal, Act::Smear, Act::Fan, Act::Probe];
    let play = move |k: usize, way: usize, seed: u64| {
        let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 16, 0, 0, seed);
        let mut rng = Rng(seed);
        let (mut before, mut loss) = (0, 0);
        while g.outcome.is_none() {
            for p in 0..4 {
                let mut o = bot::orders(&g, p, false, 1, &mut rng);
                if p == 0 && g.round == 7 {
                    o.retain(|x| !x.a.answer());
                    // An answer is free: everybody does the same thing besides.
                    o.insert(0, Order { a: Act::Serve, t: 0 });
                    if way > 0 { o.insert(0, Order { a: [Act::Sorry, Act::Hush, Act::Deny][way - 1], t: 0 }) }
                }
                g.set_orders(p, &o, false);
            }
            (0..4).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
            if g.round == 6 {
                // Somebody with something to hide, and a rival who does it all.
                let q = &mut g.players[0];
                (q.bones, q.hot, q.story, q.money) = (vec![160], true, None, q.money.max(25));
                if q.secrets == 0 { (q.secrets, q.dirt) = (1, vec![("deal", 3, 0)]) }
                q.orders.retain(|x| !x.a.answer() && !matches!(x.a, Act::Clean | Act::Divert));
                for p in 1..4 { g.players[p].orders.retain(|x| !(x.a.attack() && x.t == 0)) }
                g.players[1].money += 20;
                g.players[1].files.push(File { p: 0, bones: vec![160], ..File::default() });
                g.players[1].orders.extend(attacks[..k].iter().map(|&a| Order { a, t: 0 }));
                before = g.players[0].votes;
            }
            g.resolve();
            if g.round == 8 && before != 0 { loss = 100 * (g.players[0].votes - before) / before.max(1); before = 0 }
        }
        (g.outcome.unwrap().firsts.first() == Some(&0), loss)
    };
    let start = std::time::Instant::now();
    let cases: Vec<(usize, usize)> = std::iter::once((0, 0)).chain((1..5).flat_map(|k| (0..4).map(move |w| (k, w)))).collect();
    let mut wins = std::collections::BTreeMap::new();
    for &(k, way) in &cases {
        let parts: Vec<_> = (0..4u64).map(|c| std::thread::spawn(move || (0..500).map(|i| play(k, way, 4 * i + c)).fold((0, 0), |a, r| (a.0 + r.0 as i32, a.1 + r.1)))).collect();
        let (won, loss) = parts.into_iter().map(|h| h.join().unwrap()).fold((0, 0), |a, r| (a.0 + r.0, a.1 + r.1));
        wins.insert((k, way), (won / 20, loss / 2000));
    }
    let time = start.elapsed().as_secs_f32();
    println!("storm: {} campaigns of 16 weeks in {time:.1} s ({:.1} s for 500)", 2000 * cases.len(), time / cases.len() as f32 / 4.0);
    println!("storm: nobody attacks: wins {}%, votes {:+}% in two weeks", wins[&(0, 0)].0, wins[&(0, 0)].1);
    for k in 1..5 {
        println!("storm: {k} attacks: {}", (0..4).map(|w| format!("{} wins {}% votes {:+}%", ways[w], wins[&(k, w)].0, wins[&(k, w)].1)).collect::<Vec<_>>().join("; "));
    }
    // Each attack more hurts more, and saying sorry is better than waiting.
    let lost = |k: usize, w: usize| wins[&(0, 0)].1 - wins[&(k, w)].1;
    assert!((1..4).all(|k| lost(k + 1, 0) > lost(k, 0)) && lost(3, 0) > 2 * lost(1, 0));
    assert!((2..5).all(|k| lost(k, 1) < lost(k, 0)));
    assert!((1..5).all(|k| wins[&(k, 1)].0 + 4 > wins[&(k, 0)].0));
}

/// What each penalty really costs: 500 campaigns, votes lost each time it strikes.
#[test]
fn price_of_penalties() {
    let start = std::time::Instant::now();
    let run = |c: u64| {
        let mut sum = std::collections::BTreeMap::<&'static str, (i32, i32, i32)>::new();
        let mut storms = [0; 9];
        let (mut fallen, mut weeks) = (0, 0);
        for seed in 0..125 {
            let n = 4 + (seed % 3) as usize;
            let names: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 16, 0, 0, 4 * seed + c);
            let mut rng = Rng(4 * seed + c);
            while g.outcome.is_none() {
                (0..n).for_each(|p| { let o = bot::orders(&g, p, false, (seed % 3) as usize, &mut rng); g.set_orders(p, &o, false); });
                (0..n).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                let was: Vec<_> = g.players.iter().map(|q| q.votes).collect();
                g.resolve();
                weeks += 1;
                g.log.iter().filter(|l| l.k == "storm").for_each(|l| storms[l.n as usize] += 1);
                for p in 0..n {
                    for l in g.ledger[p].iter().filter(|l| l.1 < 0 && was[p] > 0) {
                        let e = sum.entry(l.0).or_default();
                        *e = (e.0 + 1, e.1 - l.1, e.2 + (-100 * l.1) / was[p]);
                    }
                }
            }
            fallen += (g.city <= 0) as i32;
        }
        (sum, storms, fallen, weeks)
    };
    let parts: Vec<_> = std::thread::scope(|s| (0..4).map(|c| s.spawn(move || run(c))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    let mut all = std::collections::BTreeMap::<&'static str, (i32, i32, i32)>::new();
    for (k, v) in parts.iter().flat_map(|x| &x.0) {
        let e = all.entry(*k).or_default();
        *e = (e.0 + v.0, e.1 + v.1, e.2 + v.2);
    }
    let sum = |f: &dyn Fn(&(std::collections::BTreeMap<&'static str, (i32, i32, i32)>, [i32; 9], i32, i32)) -> i32| parts.iter().map(|x| f(x)).sum::<i32>();
    println!("penalty: 500 campaigns, {} weeks, {:.1} s; bankrupt {}%; storms x2 {}, x4 {}, x8 {}", sum(&|x| x.3), start.elapsed().as_secs_f32(), sum(&|x| x.2) / 5, sum(&|x| x.1[2]), sum(&|x| x.1[4]), sum(&|x| x.1[8]));
    let mut list: Vec<_> = all.into_iter().collect();
    list.sort_by_key(|x| -x.1 .1);
    for (k, (n, votes, share)) in list {
        println!("penalty {k:>10}: {:.1} times per campaign, {:.1} votes each, {}% of the votes", n as f32 / 500.0, votes as f32 / n as f32, share / n);
    }
}

/// Several ways to win, with the settings of the menu: each main idea of a campaign, against opponents who follow the others.
#[test]
fn many_ways_to_win() {
    let names = ["ground", "ideas", "money", "tricks", "alliances", "city", "no idea", "rigid", "ground!", "ideas!", "money!", "tricks!", "alliances!", "city!"];
    let run = |k: usize, c: u64| {
        let (mut won, mut votes) = (0, std::collections::BTreeMap::<&'static str, i32>::new());
        for seed in (0..150).map(|i| 4 * i + c) {
            let n = 4;
            let people: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&people, Mode::Rivals, 24, 44, 6, seed); // as in the menu
            g.no_corp();
            let mut rng = Rng(seed);
            let me = seed as usize % n;
            for p in 0..n { g.players[p].style = Some((bot::STYLES[rng.below(6)], bot::TASTE)) }
            g.players[me].style = if k < 6 { Some((bot::STYLES[k], bot::TASTE)) } else if k > 7 { Some((bot::STYLES[k - 8], 40)) } else { None };
            while g.outcome.is_none() {
                for p in 0..n {
                    let o = if p == me && k == 7 && !g.players[p].press { normal(&g, p, false, true, &mut rng) } else { bot::orders(&g, p, false, 2, &mut rng) };
                    g.set_orders(p, &o, false);
                }
                (0..n).for_each(|p| bot::answer(&mut g, p, 2, &mut rng));
                g.resolve();
                g.ledger[me].iter().for_each(|l| *votes.entry(l.0).or_default() += l.1.max(0));
            }
            won += (g.outcome.unwrap().firsts.first() == Some(&(me as u8))) as i32;
        }
        (won, votes)
    };
    let mut rates = vec![];
    for (k, name) in names.iter().enumerate() {
        let parts: Vec<_> = std::thread::scope(|s| (0..4).map(|c| s.spawn(move || run(k, c))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let mut votes = std::collections::BTreeMap::new();
        parts.iter().flat_map(|x| &x.1).for_each(|(k, v)| *votes.entry(*k).or_insert(0) += v);
        let all = votes.values().sum::<i32>().max(1);
        let mut from: Vec<_> = votes.into_iter().map(|(k, v)| (100 * v / all, k)).filter(|x| x.0 > 2).collect();
        from.sort();
        from.reverse();
        rates.push(parts.iter().map(|x| x.0).sum::<i32>() / 6);
        println!("way {name:>9}: wins {}% (equal: 25%), votes from {from:?}", rates[k]);
    }
    // No main idea is a trap or a sure win, and whoever never adapts (!) does worse.
    assert!(rates[..6].iter().all(|r| (15..=36).contains(r)), "{rates:?}");
    assert!(rates[7] < 32, "visits every week are not enough");
    let mean = |r: &[i32]| r.iter().sum::<i32>() / 6;
    println!("agile {}%, stubborn {}%", mean(&rates[..6]), mean(&rates[8..]));
    assert!(mean(&rates[8..]) + 4 < mean(&rates[..6]));
}

/// Does the campaign stay open? How often the leader of each week wins in the end.
#[test]
fn open_until_the_end() {
    let mut right = [0; 24];
    let (mut games, mut leads) = (0, 0);
    for seed in 0..300 {
        let people: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&people, Mode::Rivals, 24, 44, 6, seed);
        g.no_corp();
        let mut rng = Rng(seed);
        for p in 0..4 { g.players[p].style = Some((bot::STYLES[rng.below(6)], bot::TASTE)) }
        let mut first = vec![];
        while g.outcome.is_none() {
            for p in 0..4 { let o = bot::orders(&g, p, false, 2, &mut rng); g.set_orders(p, &o, false); }
            (0..4).for_each(|p| bot::answer(&mut g, p, 2, &mut rng));
            g.resolve();
            first.push(g.active().into_iter().max_by_key(|&p| g.players[p].votes).unwrap());
        }
        let Some(&w) = g.outcome.unwrap().firsts.first() else { continue };
        games += 1;
        leads += first.windows(2).filter(|x| x[0] != x[1]).count();
        for i in 0..24 { right[i] += (*first.get(i).unwrap_or(&(w as usize)) == w as usize) as i32 }
    }
    let rate = |w: usize| 100 * right[w - 1] / games;
    println!("open: the leader wins, week 4: {}%, 8: {}%, 12: {}%, 16: {}%, 20: {}%, 22: {}%; {:.1} changes of leader", rate(4), rate(8), rate(12), rate(16), rate(20), rate(22), leads as f64 / games as f64);
    assert!(rate(12) < 65, "nothing is decided at half-time");
}

/// A lie costs nothing today, but it leaves secrets.
#[test]
fn lies_are_paid_later() {
    let after = |a: Act| {
        let names: Vec<_> = (0..3).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 12, 0, 0, 4);
        g.no_corp();
        while g.round < 6 { g.city = 10; g.resolve() }
        g.city = 10;
        g.players[0].votes = 100;
        g.players[0].bones = vec![322];
        g.players[1].money = 30;
        g.players[1].files.push(File { p: 0, bones: vec![322], ..File::default() });
        g.set_orders(1, &[Order { a: Act::Reveal, t: 0 }], false);
        g.resolve();
        assert!(!g.players[0].story.as_ref().unwrap().fake);
        let was = g.players[0].secrets;
        g.set_orders(0, &[Order { a, t: 0 }], false);
        g.resolve();
        (g.ledger[0].iter().filter(|l| l.0 == "scandal").map(|l| l.1).sum::<i32>(), g.players[0].secrets - was, g.players[0].faith)
    };
    let (lie, sorry, silent) = (after(Act::Deny), after(Act::Sorry), after(Act::Fund));
    assert_eq!((lie.0, lie.1, lie.2), (0, 3, FAITH));
    assert!(sorry.0 < 0 && sorry.1 == 0 && silent.0 < sorry.0, "{sorry:?} {silent:?}");
    assert!(silent.2 < sorry.2 && sorry.2 < FAITH, "people remember");
}

/// What a skeleton costs, at once and later, with the settings of the menu.
#[test]
fn price_of_a_skeleton() {
    let ways = [None, Some(Act::Serve), Some(Act::Sorry), Some(Act::Hush), Some(Act::Deny)];
    let play = |way: Option<Act>, seed: u64| {
        let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
        let mut g = Game::new(&names, Mode::Rivals, 24, 44, 6, seed);
        g.no_corp();
        let mut rng = Rng(seed);
        let mut votes = vec![];
        while g.outcome.is_none() {
            for p in 0..4 {
                let mut o = bot::orders(&g, p, false, 2, &mut rng);
                if p == 0 && g.round == 9 {
                    o.retain(|x| !x.a.answer());
                    if let Some(a) = way { o.insert(0, Order { a, t: 0 }) }
                }
                if g.round < 9 { o.retain(|x| !(x.a.attack() && x.t == 0)) }
                g.set_orders(p, &o, false);
            }
            (0..4).for_each(|p| bot::answer(&mut g, p, 2, &mut rng));
            if g.round == 8 {
                let q = &mut g.players[0];
                (q.story, q.bones, q.money) = (None, vec![], q.money.max(25));
                if way.is_some() {
                    q.bones = vec![322];
                    g.players[1].money += 9;
                    g.players[1].files.push(File { p: 0, bones: vec![322], ..File::default() });
                    g.players[1].orders.push(Order { a: Act::Reveal, t: 0 });
                }
            }
            g.resolve();
            votes.push(g.players[0].votes);
        }
        let at = |w: usize| *votes.get(w - 1).unwrap_or(&0);
        [at(8), at(9), at(12), at(16), 100 * (g.outcome.unwrap().firsts.first() == Some(&0)) as i32]
    };
    let mut rows = vec![];
    for way in ways {
        let parts: Vec<_> = std::thread::scope(|s| (0..4u64).map(|c| s.spawn(move || (0..150).map(|i| play(way, 4 * i + c)).fold([0; 5], |mut a, r| { (0..5).for_each(|k| a[k] += r[k]); a }))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let row: Vec<i32> = (0..5).map(|k| parts.iter().map(|p| p[k]).sum::<i32>() / 600).collect();
        println!("skeleton, {way:?}: votes week 8: {}, 9: {}, 12: {}, 16: {}, wins {}%", row[0], row[1], row[2], row[3], row[4]);
        rows.push(row);
    }
}

/// People who cooperate leave the districts of the other alone, but can build there and share.
#[test]
fn allies_build_together() {
    let names: Vec<_> = (0..3).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 24, 0, 0, 4);
    let o = |a| Order { a, t: 0 };
    g.city = 10;
    g.round = 5;
    g.districts[0].owner = Some(1);
    g.districts[0].inf = vec![5, 30, 5];
    g.districts[0].share = vec![0, 900, 0, 0];
    g.players.iter_mut().for_each(|p| p.money = 50);
    assert!(g.allowed(0, &[], o(Act::Recruit), false) && !g.allowed(0, &[], o(Act::Build), false));
    g.truces.push(Truce { lead: 0, other: 1, due: 12, keep: None });
    assert!(![Act::Recruit, Act::Campaign].iter().any(|&a| g.allowed(0, &[], o(a), false)));
    assert!(g.allowed(0, &[], o(Act::Build), false) && g.allowed(1, &[], o(Act::Recruit), false) && g.allowed(2, &[], o(Act::Recruit), false));
    // A block protects the ally too, it does not stop them.
    g.set_orders(0, &[o(Act::Build), o(Act::Block)], false);
    let level = g.districts[0].level;
    g.resolve();
    let opening = |p: usize| g.ledger[p].iter().find(|l| l.0 == "build").map_or(0, |l| l.1);
    assert_eq!((g.districts[0].level, g.districts[0].with), (level + 1, Some(0)));
    assert!(opening(0) == opening(1));
    // While they cooperate, the money is shared.
    let all = g.rent(0);
    assert_eq!(g.rents(0), [(1, all - all / 2), (0, all / 2)]);
    g.truces.clear();
    assert_eq!(g.rents(0), [(1, all)]);
}

/// The rich pay more for silence, and money that sleeps melts.
#[test]
fn the_rich_pay_more() {
    let mut g = Game::new(&[("A".into(), 0), ("B".into(), 0)], Mode::Rivals, 24, 0, 0, 4);
    let mut price = |money: i32| {
        g.players[0].money = money;
        g.players[0].case = Some(Case { step: 3, left: 1, why: "probe", by: None, finders: vec![], paid: 0, charges: vec![], trail: vec![], bought: 0 });
        (g.toll(0), g.habits(0))
    };
    let (poor, rich) = (price(20), price(720));
    assert_eq!((poor.1, rich.0 - poor.0), (0, 3 * 105));
    assert!(rich.1 > 150, "{rich:?}");
}

/// Money must matter until the end: nobody should pay without thinking.
#[test]
fn money_matters_until_the_end() {
    for (size, seats) in [(44, 4), (66, 4), (66, 8)] {
        let mut rich = vec![vec![]; 25];
        for seed in 0..60 {
            let names: Vec<_> = (0..seats).map(|i| (format!("P{i}"), 0)).collect();
            let mut g = Game::new(&names, Mode::Rivals, 24, size, 6, seed);
            g.players[0].style = Some((bot::STYLES[2], 4));
            let mut rng = Rng(seed);
            while g.outcome.is_none() {
                (0..seats).for_each(|p| { let o = bot::orders(&g, p, false, if p == 0 { 2 } else { 0 }, &mut rng); g.set_orders(p, &o, false); });
                (0..seats).for_each(|p| bot::answer(&mut g, p, 1, &mut rng));
                let q = g.active().into_iter().map(|p| (g.players[p].money, g.crew(p), g.players[p].votes, g.budget(p).iter().map(|b| b.1).sum::<i32>())).max();
                rich[g.round as usize].extend(q);
                g.resolve();
            }
        }
        for week in [6, 12, 18, 23] {
            rich[week].sort();
            let l = &rich[week];
            assert!(l[l.len() / 2].0 < 260, "too much money to care");
            println!("city {size}, {seats} seats, week {week}: richest has (money, crew, votes, income) median {:?}, top {:?}", l[l.len() / 2], l[l.len() - 1]);
        }
    }
}

/// A big gift saves the city, and people remember it, for what it really repaired.
#[test]
fn a_gift_to_the_city() {
    let people: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
    let mut start = Game::new(&people, Mode::Rivals, 24, 44, 6, 4);
    start.deck = vec![Event::Boom; 24];
    start.players.iter_mut().for_each(|p| p.money = 60);
    let gift = |t| Order { a: Act::Relief, t };
    let after = |city: i32, orders: &[(usize, u8)]| {
        let mut g = start.clone();
        g.city = city;
        orders.iter().for_each(|&(p, t)| g.set_orders(p, &[gift(t)], false));
        g.resolve();
        let help = |p: usize| g.ledger[p].iter().find(|l| l.0 == "help").map_or(0, |l| l.1);
        (g.city, help(0), help(1), g.players[0].faith - start.players[0].faith)
    };
    let (city, votes, other, faith) = after(1, &[(0, 2)]);
    assert!(city == 10 && votes >= 15 && other == 0 && faith >= 18, "{votes} {faith}");
    let (city, less, ..) = after(1, &[(0, 1)]);
    assert!(city == 6 && less < votes && less > 5);
    let (city, half, same, _) = after(1, &[(0, 2), (1, 2)]);
    assert!(city == 10 && half == same && half < votes, "shared glory");
    start.city = 10;
    assert!(!start.allowed(0, &[], gift(0), false), "nothing to repair");
    // In a crisis, 20 money and nobody else is enough for four players.
    let mut g = start.clone();
    g.deck = vec![Event::Blackout; 24];
    g.set_orders(0, &[gift(1)], false);
    g.resolve();
    assert!(g.log.iter().any(|l| l.k == "crisis_ok"), "{:?}", g.need());
}

/// The verdict comes before the attacks: whoever goes to jail attacks nobody that week.
#[test]
fn no_attack_from_jail() {
    let names: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
    let mut seen = 0;
    for seed in 0..240 {
        let (mut g, mut rng) = (Game::new(&names, Mode::Rivals, 24, 44, 6, seed), Rng(seed));
        while g.outcome.is_none() {
            let before: Vec<bool> = g.players.iter().map(|p| p.jail).collect();
            for p in 0..4 { let list = bot::orders(&g, p, false, 1, &mut rng); g.set_orders(p, &list, false); }
            // Everybody attacks a neighbour, even with a trial coming.
            let tried: Vec<bool> = g.players.iter().map(|p| p.orders.iter().any(|o| o.a.attack())).collect();
            g.resolve();
            for p in (0..4).filter(|&p| g.players[p].jail) {
                assert!(!g.log.iter().any(|l| l.p == Some(p as u8) && matches!(l.k, "reveal" | "probe_ok" | "probe_no" | "raid_ok" | "raid_no" | "fan" | "judge")), "seed {seed}");
                assert!(g.outcome.is_some() || (0..4).all(|q| !g.avenge(q).contains(&(p as u8))));
                seen += (!before[p] && tried[p]) as i32;
            }
        }
    }
    assert!(seen > 0, "it happened");
}

/// Every attack in the open gives an extra action, and the team of the attacker can be looked into for free.
#[test]
fn an_open_attack_can_be_answered() {
    let names: Vec<_> = (0..5).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&names, Mode::Rivals, 24, 44, 6, 3);
    (g.round, g.deck) = (6, vec![Event::Boom; 24]);
    for p in 0..5 { (g.players[p].votes, g.players[p].money) = (100, 60) }
    g.players[1].hot = true;
    let o = |a, t| Order { a, t };
    g.set_orders(0, &[o(Act::Fan, 1)], false);
    g.set_orders(2, &[o(Act::Smear, 1)], false);
    g.resolve();
    assert_eq!(g.avenge(1), [0], "the flames, in the open; not the rumour, which is anonymous");
    g.view(1, false);
    // The attacker has become a deputy: their candidate can be looked into for free.
    (g.players[0].press, g.players[0].boss) = (true, Some(3));
    let free = |t| { let mut g = g.clone(); g.players[1].money = 0; g.allowed(1, &[], o(Act::Probe, t), false) };
    assert!(free(3) && !free(4));
}
