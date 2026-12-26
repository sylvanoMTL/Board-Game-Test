//! A simple opponent. It only uses what a human could see or guess.
use crate::game::*;
use crate::rng::Rng;

/// Level 0 is easy, 1 normal, 2 hard: easier bots choose less well and do less.
/// Deputies always do their best, whoever they work for.
pub fn orders(g: &Game, p: usize, linked: bool, level: usize, rng: &mut Rng) -> Vec<Order> {
    let me = &g.players[p];
    // A deputy thinks for the candidate.
    let lead = g.side(p);
    let level = if me.boss.is_some() { 2 } else { level };
    let rest = [1 + rng.below(2), rng.below(2), 0][level.min(2)];
    let max = if me.press { PRESS_ORDERS } else { (g.actions - rest).max(1) };
    let noise = [900, 450, 50][level.min(2)];
    let mood = rng.below(2) == 0;
    let mut list = vec![];
    // A story about me: deny what is false, buy silence if rich, or else apologise.
    if let Some(s) = &me.story {
        let a = if s.fake && me.money >= 5 { Act::Sue } else if s.fake { Act::Deny } else if s.votes > 3 && me.money >= s.hush() + 6 && level > 0 { Act::Hush } else { Act::Sorry };
        list.push(Order { a, t: 0 });
    }
    // Only silence takes an action.
    let max = max + list.iter().filter(|o| o.a != Act::Hush).count();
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
            let mine = d.inf[lead] + 2 * list.iter().filter(|o| o.a == Act::Campaign && o.t as usize == i).count() as i32;
            let rival = d.inf.iter().enumerate().filter(|x| x.0 != lead).map(|x| *x.1).max().unwrap_or(0).max(d.corp);
            let ambition = (me.agenda == d.sector || g.owned(p as u8, Some(d.sector)) > 0) as i32 * 2;
            let value = d.level as i32 * 2 + ambition + 3;
            let gap = rival - mine;
            // Worth it when it takes the lead or protects a narrow one.
            let push = (d.owner == Some(CORP) && (0..2).contains(&gap)) as i32 * 3 + if gap >= 0 && gap < 2 { 5 } else if gap < 0 && gap > -2 { 1 } else if gap == 2 { 1 } else { -6 };
            add(value + push, Act::Campaign, i);
            if d.owner == Some(lead as u8) {
                add(8 + ambition - d.level as i32 * 2 - last as i32 * 3, Act::Build, i);
            } else if d.owner.is_some() || g.corp_targets.contains(&(i as u8)) {
                add(d.level as i32 * 2 + g.corp_targets.contains(&(i as u8)) as i32 * 2, Act::Block, i);
            }
            add(3 + (d.owner == me.endorsed) as i32 * 2, Act::Spotlight, i);
        }
        let mean = g.active().iter().map(|&i| g.polls[i]).sum::<i32>() / g.active().len().max(1) as i32;
        for i in 0..g.players.len() {
            let ahead = (g.polls[i] - mean).clamp(-3, 4);
            add(g.rumour * 2 + ahead + (g.event() == Event::Leaks) as i32 * 2 - (me.boss.is_some() && g.rumour < 2) as i32 * 40, Act::Probe, i);
            // Better be deputy than nothing.
            let hopeless = me.press || mood && behind(g, p) && (g.polls[i] > me.votes || g.players[i].guest);
            // They go where the ideas are close, not to the strongest.
            let taste = g.transfer(p, i).0 / 5 - ahead + g.players[i].guest as i32 * 20;
            add(if hopeless { taste } else { -40 }, Act::Pact, i);
            add(if g.polls[i] * 2 < me.votes && g.round * 3 > g.rounds { 6 } else { -40 }, Act::Invite, i);
            let dirt = me.secrets * 3;
            add(ahead + if level > 0 { 3 } else { -1 }, Act::Dig, i);
            if level > 0 {
                // With no career left to lose, a deputy goes for the strongest rival.
                let bold = me.boss.is_some() as i32 * 9;
                add(1 + ahead + bold - dirt, Act::Smear, i);
                add(ahead - dirt, Act::Frame, i);
                // A deputy does not gamble with the votes of the candidate.
                add(if me.boss.is_some() { -40 } else { g.rumour + ahead - 2 }, Act::Raid, i);
                add(5 + ahead + bold, Act::Fan, i);
            }
            add(4 + g.rumour, Act::Check, i);
            add(4 + ahead + (me.endorsed == Some(i as u8)) as i32 * 2, Act::Endorse, i);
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
        // The undecided are worth more early: activists come back every week.
        let left = (g.rounds - g.round) as i32;
        let open = 10 * g.undecided() / g.electors.max(1);
        add(open + left.min(6) - 7 - me.crew / 3, Act::Recruit, 0);
        for size in 0..3 {
            add(open - 3 + (cash > 14) as i32 * size as i32 * 2 - (cash < 10) as i32 * 4, Act::Posters, size);
        }
        for s in 0..4 {
            let led = g.owned(p as u8, Some(s as u8));
            add(5 + poor + led.min(3), Act::Donor, s);
            if level > 0 {
                add(4 + poor - me.secrets * 6, Act::Kickback, s);
            }
        }
        if level > 0 {
            add(open - 2 - me.secrets * 4, Act::Propaganda, 0);
        }
        // Leave a forgotten theme for one that everybody talks about.
        let new = top as usize;
        for (k, &old) in me.themes.iter().enumerate() {
            let better = g.debate[new] + 2 * g.trend[new] - g.debate[old as usize] - 2 * g.trend[old as usize];
            add(if left > 2 { better / 10 - 1 } else { -9 }, Act::Adopt, k * THEMES + new);
        }
        // Pick the best after a little noise, so bots stay unpredictable.
        let pick = options.into_iter().max_by_key(|x| x.0 * 10 + rng.below(noise) as i32);
        match pick {
            Some((_, o)) => list.push(o),
            None => break,
        }
    }
    list
}

/// Is it time to think about standing down? In the second round only two can really win.
/// Before, somebody who will not qualify had better join a team early.
fn behind(g: &Game, p: usize) -> bool {
    let active = g.active();
    let rank = active.iter().filter(|&&i| i != p && g.polls[i] > g.players[p].votes).count();
    let runoff = g.first_vote().map_or(false, |v| g.round > v);
    if runoff { rank >= 2 } else { active.len() > 3 && rank >= g.seats() && g.round * 5 >= g.rounds * 2 }
}

/// Bots welcome a deputy, and stand down for somebody who is clearly ahead.
pub fn answer(g: &mut Game, p: usize, rng: &mut Rng) {
    let votes = g.players[p].votes;
    let late = behind(g, p);
    let yes = g.offers().into_iter().find(|&(f, t, stand_down)| {
        let theirs = g.polls[f as usize];
        t as usize == p && (!stand_down || late && votes < theirs || votes * 3 < theirs * 2 && rng.below(3) > 0)
    });
    if let Some((from, ..)) = yes {
        g.accept(from, p as u8);
    }
}
