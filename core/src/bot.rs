//! A simple opponent. It only uses what a human could see or guess.
use crate::game::*;
use crate::rng::Rng;

pub fn orders(g: &Game, p: usize, linked: bool, rng: &mut Rng) -> Vec<Order> {
    let me = &g.players[p];
    let max = if me.press { PRESS_ORDERS } else { ORDERS };
    let mut list = vec![];
    while list.len() < max {
        let mut options: Vec<(i32, Order)> = vec![];
        let mut add = |score: i32, a: Act, t: usize| {
            let o = Order { a, t: t as u8 };
            if g.allowed(p, &list, o, linked) {
                options.push((score, o));
            }
        };
        let last = g.round == g.rounds;
        let spent: i32 = list.iter().map(|o| g.cost(*o)).sum();
        let cash = me.money - spent;
        for (i, d) in g.districts.iter().enumerate() {
            let mine = d.inf[p] + 2 * list.iter().filter(|o| o.a == Act::Campaign && o.t as usize == i).count() as i32;
            let rival = d.inf.iter().enumerate().filter(|x| x.0 != p).map(|x| *x.1).max().unwrap_or(0).max(d.corp);
            let ambition = (me.agenda == d.sector || g.owned(p as u8, Some(d.sector)) > 0) as i32 * 2;
            let value = d.level as i32 * 2 + ambition + 3;
            let gap = rival - mine;
            // Worth it when it takes the lead or protects a narrow one.
            let push = if gap >= 0 && gap < 2 { 5 } else if gap < 0 && gap > -2 { 1 } else if gap == 2 { 1 } else { -6 };
            add(value + push, Act::Campaign, i);
            if d.owner == Some(p as u8) {
                add(8 + ambition - d.level as i32 * 2 - last as i32 * 3, Act::Build, i);
            } else if d.owner.is_some() || g.corp_targets.contains(&(i as u8)) {
                add(d.level as i32 * 2 + g.corp_targets.contains(&(i as u8)) as i32 * 2, Act::Block, i);
            }
            add(3 + (d.owner == me.endorsed) as i32 * 2, Act::Spotlight, i);
        }
        let mean = g.active().iter().map(|&i| g.players[i].votes).sum::<i32>() / g.active().len().max(1) as i32;
        for (i, q) in g.players.iter().enumerate() {
            let lead = (q.votes - mean).clamp(-3, 4);
            add(g.rumour * 2 + lead + (g.event() == Event::Leaks) as i32 * 2, Act::Probe, i);
            add(6 - lead.max(0), Act::Pact, i);
            add(4 + g.rumour, Act::Check, i);
            add(4 + lead + (me.endorsed == Some(i as u8)) as i32 * 2, Act::Endorse, i);
        }
        let poor = if cash < 4 { 6 } else if cash < 8 { 2 } else { -3 } - last as i32 * 6;
        add(4 + poor, Act::Fund, 0);
        add(5 + poor - me.secrets * 2 - (g.event() == Event::Audit) as i32 * 8, Act::Deal, 0);
        add(me.secrets * 3 + (g.event() == Event::Audit && me.secrets > 0) as i32 * 6, Act::Clean, 0);
        let danger = 10 - g.city;
        let serve = if g.need() > 0 { 7 + danger } else { danger - 2 };
        let already = list.iter().filter(|o| o.a == Act::Serve).count() as i32;
        add(serve - already * 5, Act::Serve, 0);
        add(3, Act::Export, 0);
        add(3, Act::Twist, 0);
        add(20, Act::Comeback, 0);
        // Pick the best after a little noise, so bots stay unpredictable.
        let pick = options.into_iter().max_by_key(|x| x.0 * 10 + rng.below(50) as i32);
        match pick {
            Some((_, o)) => list.push(o),
            None => break,
        }
    }
    list
}
