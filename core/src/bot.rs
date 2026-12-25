//! A simple opponent. It only uses what a human could see or guess.
use crate::game::*;
use crate::rng::Rng;

/// Level 0 is easy, 1 normal, 2 hard: easier bots choose less well and do less.
pub fn orders(g: &Game, p: usize, linked: bool, level: usize, rng: &mut Rng) -> Vec<Order> {
    let me = &g.players[p];
    let max = if me.press { PRESS_ORDERS } else { g.actions - (level == 0) as usize };
    let noise = [500, 350, 50][level.min(2)];
    let mut list = vec![];
    // A story about me: deny what is false, buy silence if rich, or else apologise.
    if let Some(s) = &me.story {
        let a = if s.fake { Act::Deny } else if s.votes > 3 && me.money >= s.hush() + 6 && level > 0 { Act::Hush } else { Act::Sorry };
        list.push(Order { a, t: 0 });
    }
    let max = max + list.len();
    // Everybody does their share in a crisis: people make the difference.
    let n = g.active().len().max(1) as i32;
    let share = (g.need() + n) / (2 * n);
    for _ in 0..share {
        let o = Order { a: Act::Serve, t: 0 };
        if !me.press && (level < 2 || g.city < 8) && g.allowed(p, &list, o, linked) {
            list.push(o);
        }
    }
    while list.len() < max {
        let mut options: Vec<(i32, Order)> = vec![];
        let mut add = |score: i32, a: Act, t: usize| {
            let o = Order { a, t: t as u8 };
            if g.allowed(p, &list, o, linked) {
                options.push((score, o));
            }
        };
        let last = g.round == g.rounds;
        let spent: i32 = list.iter().map(|o| g.price(p, *o)).sum();
        let cash = me.money - spent;
        for (i, d) in g.districts.iter().enumerate() {
            let mine = d.inf[p] + 2 * list.iter().filter(|o| o.a == Act::Campaign && o.t as usize == i).count() as i32;
            let rival = d.inf.iter().enumerate().filter(|x| x.0 != p).map(|x| *x.1).max().unwrap_or(0).max(d.corp);
            let ambition = (me.agenda == d.sector || g.owned(p as u8, Some(d.sector)) > 0) as i32 * 2;
            let value = d.level as i32 * 2 + ambition + 3;
            let gap = rival - mine;
            // Worth it when it takes the lead or protects a narrow one.
            // Allies see each other's plans and stay out of the way.
            let ally = me.ally.map(|a| &g.players[a as usize].orders);
            let shared = ally.map_or(false, |l| l.contains(&Order { a: Act::Campaign, t: i as u8 }));
            let gap = if shared { 9 } else { gap };
            let push = if gap >= 0 && gap < 2 { 5 } else if gap < 0 && gap > -2 { 1 } else if gap == 2 { 1 } else { -6 };
            add(value + push, Act::Campaign, i);
            if d.owner == Some(p as u8) {
                add(8 + ambition - d.level as i32 * 2 - last as i32 * 3, Act::Build, i);
            } else if d.owner.is_some() || g.corp_targets.contains(&(i as u8)) {
                add(d.level as i32 * 2 + g.corp_targets.contains(&(i as u8)) as i32 * 2, Act::Block, i);
            }
            add(3 + (d.owner == me.endorsed) as i32 * 2, Act::Spotlight, i);
        }
        let mean = g.active().iter().map(|&i| g.polls[i]).sum::<i32>() / g.active().len().max(1) as i32;
        for i in 0..g.players.len() {
            let lead = (g.polls[i] - mean).clamp(-3, 4);
            add(g.rumour * 2 + lead + (g.event() == Event::Leaks) as i32 * 2, Act::Probe, i);
            add(6 - lead.max(0), Act::Pact, i);
            // An ally who runs away with the election is no longer useful.
            add(if g.polls[i] > g.polls[p] + 25 { 6 } else { -20 }, Act::Break, i);
            let dirt = me.secrets * 3;
            if level > 0 {
                add(1 + lead - dirt, Act::Smear, i);
                add(lead - dirt, Act::Frame, i);
                add(g.rumour + lead - 2, Act::Raid, i);
                add(5 + lead, Act::Fan, i);
            }
            add(4 + g.rumour, Act::Check, i);
            add(4 + lead + (me.endorsed == Some(i as u8)) as i32 * 2, Act::Endorse, i);
        }
        let poor = if cash < 4 { 6 } else if cash < 8 { 2 } else { -3 } - last as i32 * 6;
        add(4 + poor, Act::Fund, 0);
        add(5 + poor - me.secrets * 2 - (g.event() == Event::Audit) as i32 * 8, Act::Deal, 0);
        add(me.secrets * 3 + (g.event() == Event::Audit && me.secrets > 0) as i32 * 6, Act::Clean, 0);
        let danger = 10 - g.city;
        // Even easy bots care about the city.
        let serve = if g.need() > 0 { 9 + danger + (noise as i32 / 40).min(6) } else { danger - 2 };
        let already = list.iter().filter(|o| o.a == Act::Serve).count() as i32;
        add(serve - already * 5, Act::Serve, 0);
        add(3, Act::Export, 0);
        if level > 0 {
            add(1 + danger - me.secrets * 3, Act::Exploit, 0);
        }
        let top = g.hottest()[0];
        for &t in &me.themes {
            add(if me.themes.contains(&top) { -4 } else { 5 }, Act::Divert, t as usize);
        }
        if level > 0 {
            add(1 - me.secrets * 3, Act::Rig, p);
        }
        let known = g.districts.iter().filter(|d| d.inf[p] > 0).count() as i32;
        add(known * 2 - 2, Act::Rally, 0);
        add(if me.press { 3 } else { -me.secrets * 3 }, Act::Twist, rng.below(STRINGS.len()));
        add(20, Act::Comeback, 0);
        // Pick the best after a little noise, so bots stay unpredictable.
        let pick = options.into_iter().max_by_key(|x| x.0 * 10 + rng.below(noise) as i32);
        match pick {
            Some((_, o)) => list.push(o),
            None => break,
        }
    }
    list
}

/// Bots like pacts, except with somebody who is clearly ahead.
pub fn answer(g: &mut Game, p: usize, rng: &mut Rng) {
    let mine: Vec<u8> = g.offers().iter().filter(|o| o.1 as usize == p).map(|o| o.0).collect();
    let me = &g.players[p];
    let mut friendly = |&f: &u8| {
        let mate = g.mode == Mode::Coop || g.mode == Mode::Teams && g.players[f as usize].team == me.team;
        mate || g.polls[f as usize] <= me.votes + 6 && rng.below(4) > 0
    };
    if let Some(from) = mine.into_iter().find(|f| friendly(f)) {
        g.accept(from, p as u8);
    }
}
