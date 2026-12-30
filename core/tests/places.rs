use magouilles_core::{bot, game::*, rng::Rng};
// Is one district critical? Give it to the same candidate all along, and count the wins.
// cargo test --release -p magouilles-core --test places -- --ignored --nocapture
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
        for p in 0..n { let s = rng.below(6); g.players[p].style = Some((bot::STYLES[if mode == "tricks" && p != me || mode == "hunter" && p == me { 3 } else { s }], bot::TASTE)) }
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

/// Dirty money every week, then public apologies: is it a sure way to win? RIVALS: level of the bots.
#[test]
#[ignore = "a measure, not a check"]
fn apologies() {
    let games: u64 = std::env::var("GAMES").map_or(600, |m| m.parse().unwrap());
    let rivals: usize = std::env::var("RIVALS").map_or(2, |m| m.parse().unwrap());
    for (name, dirty, times, most) in [("bot", 0, 0, 0), ("honest, by hand", 9, 0, 0), ("a deal every week", 1, 9, 99), ("a deal, clean after 2 apologies", 1, 2, 99), ("two deals, clean after 2", 2, 2, 99), ("a deal, clean after 1", 1, 1, 99),
        ("one secret at a time, clean after 2", 1, 2, 0), ("two secrets at a time, clean after 2", 1, 2, 1), ("one secret, clean after 1", 1, 1, 0), ("only when poor, clean after 2", 1, 2, 50)] {
        let run = |c: u64| {
            let mut r = [0i64; 7];
            for seed in (0..games / 4).map(|i| 4 * i + c) {
                let people: Vec<_> = (0..4).map(|i| (format!("P{i}"), 0)).collect();
                let mut g = Game::new(&people, Mode::Rivals, 24, 44, 6, seed);
                g.no_corp();
                let mut rng = Rng(seed);
                for p in 0..4 { g.players[p].style = Some((bot::STYLES[rng.below(6)], bot::TASTE)) }
                while g.outcome.is_none() {
                    for p in 0..4 {
                        let mut o = bot::orders(&g, p, false, if p == 0 { 2 } else { rivals }, &mut rng);
                        if p == 0 && dirty > 0 && !g.players[0].press {
                            let q = &g.players[0];
                            let bad = dirty < 9 && q.record < times && q.case.is_none() && if most == 50 { q.money < 14 } else { q.secrets <= most };
                            o.retain(|x| !matches!(x.a, Act::Deal | Act::Kickback | Act::Foreign | Act::Propaganda | Act::Fund | Act::Donor | Act::Clean | Act::Cover | Act::Bribe | Act::Confess | Act::Pact) && !x.a.answer());
                            let able = |a: Act, t: usize| g.allowed(0, &[], Order { a, t: t as u8 }, false).then_some(Order { a, t: t as u8 });
                            let mut first = vec![];
                            if g.players[0].case.is_some() { first.push(Order { a: Act::Confess, t: 0 }) }
                            if let Some(s) = &g.players[0].story { first.push(Order { a: if s.fake { Act::Deny } else { Act::Sorry }, t: 0 }) }
                            if !bad {
                                let gift = (0..16).filter(|&d| able(Act::Donor, d).is_some()).max_by_key(|&d| g.gift(d));
                                if g.players[0].money < 14 { first.extend(gift.map(|d| Order { a: Act::Donor, t: d as u8 }).or(able(Act::Fund, 0))) }
                            } else if g.round < 23 {
                                if let Some(k) = (0..4).find_map(|s| able(Act::Kickback, s)) { first.push(k) }
                                while first.iter().filter(|x| matches!(x.a, Act::Kickback | Act::Deal)).count() < dirty { first.push(Order { a: Act::Deal, t: 0 }) }
                            }
                            o.splice(0..0, first);
                        }
                        g.set_orders(p, &o, false);
                    }
                    (0..4).for_each(|p| bot::answer(&mut g, p, 2, &mut rng));
                    g.resolve();
                    let mine = |k: &str| g.log.iter().filter(|l| l.k == k && l.p == Some(0)).count() as i64;
                    r[2] += mine("sorry");
                    r[3] += mine("jail");
                    if g.round == 13 { (r[4], r[5]) = (r[4] + g.players[0].money as i64, r[5] + g.players[0].faith as i64) }
                }
                r[0] += (g.outcome.as_ref().unwrap().firsts.first() == Some(&0)) as i64;
                r[1] += g.players[0].votes as i64;
                r[6] += 1;
            }
            r
        };
        let parts: Vec<_> = std::thread::scope(|s| (0..4).map(|c| s.spawn(move || run(c))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let t = |i: usize| parts.iter().map(|p| p[i]).sum::<i64>() as f32 / parts.iter().map(|p| p[6]).sum::<i64>() as f32;
        println!("money {name}: wins {:.1}% votes {:.0} apologies {:.1} jail {:.2}; week 12: money {:.0} credibility {:.0}", 100.0 * t(0), t(1), t(2), t(3), t(4), t(5));
    }
}
