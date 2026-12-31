//! A simple opponent. It only uses what a human could see or guess.
use crate::game::*;
use crate::rng::Rng;

/// Main ideas of a campaign: on the ground, themes and meetings, money, dirty tricks, alliances, the city.
pub const STYLES: [&[Act]; 6] = [
    &[Act::Recruit, Act::Campaign, Act::Build, Act::Block],
    &[Act::Meeting, Act::Divert, Act::Rally, Act::Expert, Act::Posters],
    &[Act::Donor, Act::Kickback, Act::Deal, Act::Build, Act::Favor],
    &[Act::Dig, Act::Reveal, Act::Smear, Act::Fan, Act::Frame, Act::Lean],
    &[Act::Invite, Act::Trust, Act::Promise, Act::Campaign],
    &[Act::Serve, Act::Clean, Act::Campaign],
];
/// How much a bot prefers the actions of its style.
pub const TASTE: i32 = 4;

/// Level 0 is easy, 1 normal, 2 hard: easier bots choose less well and do less.
/// The deputies of a person always do their best.
pub fn orders(g: &Game, p: usize, linked: bool, level: usize, rng: &mut Rng) -> Vec<Order> {
    let me = &g.players[p];
    // A deputy thinks for the candidate.
    let lead = g.side(p);
    let level = if me.boss.is_some() && (me.asks || g.players[lead].guest) { 2 } else { level };
    let rest = [1 + rng.below(2), 1, 0][level.min(2)];
    let max = if me.press && me.boss.is_none() { g.max(p) } else { g.max(p).saturating_sub(rest).max(1) };
    // How dirty: a normal deal counts for one.
    let dirt = (me.secrets + 1) / 2;
    let noise = [250, 200, 50][level.min(2)];
    let mood = rng.below(2) == 0;
    // Easy bots are tempted too, but not every week.
    let bold = level > 0 || rng.below(100) < 80;
    let mut list = vec![];
    // A story about me: deny what is false, buy silence if rich, or else apologise.
    if let Some(s) = &me.story {
        let a = if s.fake && me.money >= 5 && (level == 0 || dares(g, p)) { Act::Sue } else if s.fake { Act::Deny } else if s.votes > 3 && me.money >= g.hush(p) + 6 && level > 0 { Act::Hush } else { Act::Sorry };
        list.push(Order { a, t: 0 });
    }
    // A false case: a complaint, unless one was just made. Then open books, see below.
    let sue = Order { a: Act::Sue, t: 0 };
    if me.sham.is_some() && me.money >= 3 && (level > 0 || mood) && g.allowed(p, &list, sue, linked) {
        list.push(sue);
    }
    // A case: pay as long as it is worth it, or else confess before it gets worse.
    if let Some(c) = &me.case {
        let rich = me.money >= g.toll(p) * c.left.min(2);
        let pay = Order { a: Act::Bribe, t: 0 };
        let able = rich && bold && c.step < 3 && g.allowed(p, &list, pay, linked);
        // Many hope that it will pass: then the police come, and the judge.
        if able || rng.below(100) >= [50, 45, 20][level.min(2)] {
            list.push(if able { pay } else { Order { a: Act::Confess, t: 0 } });
        }
    }
    // Better no meeting than a joke.
    if me.meeting.map_or(false, |m| g.risk(p, m.0 % THEMES as u8).0 == 2) {
        list.push(Order { a: Act::CallOff, t: 0 });
    }
    // Only silence takes an action.
    let max = max + list.iter().filter(|o| o.a != Act::Hush).count();
    // What was prepared for this week, or approved by the candidate.
    let ready = me.plot.filter(|x| x.1 == g.round).map(|x| x.0).or(me.idea.filter(|x| x.1 == Some(true)).map(|x| x.0));
    if let Some(o) = ready.filter(|&o| g.allowed(p, &list, o, linked)) {
        list.push(o);
    }
    // Everybody does their share in a crisis: people make the difference.
    let n = g.active().len().max(1) as i32;
    // In a crowd, everybody rounds up, or nobody does enough.
    let share = (g.need() + if n > 7 { 2 * n - 1 } else { n }) / (2 * n);
    // But some count on the others, unless the city is in danger.
    let lazy = g.city > 6 && g.need() > 0 && rng.below(100) < [8, 20, 20][level.min(2)];
    // When it could fall, one more each.
    let share = if lazy { 0 } else { share + (g.city < 5 && g.need() > 0) as i32 };
    for _ in 0..share {
        let o = Order { a: Act::Serve, t: 0 };
        if !me.press && (level < 2 || g.city < 8) && g.allowed(p, &list, o, linked) {
            list.push(o);
        }
    }
    // An eye for an eye: one of the attackers of last week pays, one way or another. The other extra actions serve the campaign.
    if let Some(&by) = g.avenge(p).iter().max_by_key(|&&q| g.polls[q as usize]).filter(|_| !me.asks) {
        let mut ways = if bold { vec![Act::Smear, Act::Fan, Act::Lean, Act::Raid, Act::Dig, Act::Probe] } else { vec![Act::Dig, Act::Probe] };
        rng.shuffle(&mut ways);
        ways.insert(0, Act::Reveal);
        list.extend(ways.into_iter().map(|a| Order { a, t: by }).find(|&o| wise(g, o) && g.sin(p, o) + me.secrets < RESIGN_AT - 1 && g.allowed(p, &list, o, linked)));
    }
    let max = max + g.avenge(p).len();
    let fear = me.heat / 8 + g.pace(p) / 3 + dirt * 2 + me.case.is_some() as i32 * 9 + (g.event() == Event::Audit) as i32 * 8;
    // A new floor pays every week: worth it as long as there is time. If it costs too much, a friend helps.
    let mut sites: Vec<_> = (0..g.districts.len()).filter(|&d| g.districts[d].owner == Some(lead as u8) && g.districts[d].level < 3).collect();
    sites.sort_by_key(|&d| (g.districts[d].level, -g.districts[d].share[lead]));
    for d in sites.into_iter().take(2) {
        let [full, cheap] = [Act::Build, Act::Favor].map(|a| Order { a, t: d as u8 });
        let (cash, price) = (me.money - g.spent(p, &list), g.price(p, full));
        let o = if price * 2 > cash && fear + list.iter().filter(|o| o.a == Act::Favor).count() as i32 * 2 < 5 + level as i32 { cheap } else { full };
        let worth = 2 * (g.rounds - g.round) as i32 > g.price(p, o) && g.price(p, o) + 4 <= cash;
        if worth && list.len() < max && rng.below(100) < [50, 70, 90][level.min(2)] && g.allowed(p, &list, o, linked) {
            list.push(o);
        }
    }
    // There is always some scandal in a big city: it matters less.
    let rumour = g.rumour * 8 / g.starters.max(8) as i32;
    // Everybody wants the buildings of whoever leads the race.
    let top = g.active().into_iter().max_by_key(|&q| g.polls[q]).filter(|&q| q != lead && !g.friends(lead, q));
    // Far ahead: everybody goes after them, by all means.
    let far = top.filter(|&q| { let next = g.active().into_iter().filter(|&x| x != q).map(|x| g.polls[x]).max().unwrap_or(0); g.polls[q] * 4 > next * 5 && g.round > quiet(g.rounds) });
    while list.len() < max {
        let mut options: Vec<(i32, Order)> = vec![];
        let mut add = |score: i32, a: Act, t: usize| {
            let o = Order { a, t: t as u8 };
            // Not what the candidate refused.
            if me.idea != Some((o, Some(false))) && wise(g, o) && g.allowed(p, &list, o, linked) {
                let taste = me.style.map_or(0, |(s, taste)| s.contains(&a) as i32 * taste * (1 + noise as i32 / 100));
                options.push((score + taste, o));
            }
        };
        let last = g.round == g.rounds;
        let spent = g.spent(p, &list);
        let cash = me.money - spent;
        for (i, d) in g.districts.iter().enumerate() {
            let ambition = (me.agenda == d.sector || g.owned(p as u8, Some(d.sector)) > 0) as i32 * 2;
            let (mine, gain) = (d.share[lead], g.gain(lead, i));
            let rival = d.share.iter().enumerate().filter(|x| x.0 != lead).map(|x| *x.1).max().unwrap_or(0);
            // Worth it when it takes the lead or protects a narrow one.
            let push = if mine <= rival && mine + gain > rival { 4 } else if (rival..rival + 80).contains(&mine) { 2 } else { 0 };
            // Enough visits: time for something else.
            let bored = me.routine * level as i32;
            let prize = if top.is_some() && d.owner == top.map(|q| q as u8) { d.level as i32 * 2 } else { 0 };
            add(d.level as i32 + ambition + push + gain / 25 + prize - bored, Act::Campaign, i);
            // Activists first: where some people already listen, and a few places at a time.
            let team = d.inf[lead];
            add(6 + ambition + d.level as i32 + mine / 100 + (mine + 100 > rival) as i32 * 2 + prize - 3 * team / 2 - last as i32 * 9 - bored, Act::Recruit, i);
            if g.friendly(p, i) {
                add(5 - d.level as i32 * 2 - last as i32 * 3, Act::Build, i);
            } else if d.owner == Some(lead as u8) {
                add(8 + ambition - d.level as i32 * 2 - last as i32 * 3, Act::Build, i);
            } else if d.owner.map_or(false, |o| o == CORP || !g.mates(p, o as usize)) || g.corp_targets.contains(&(i as u8)) {
                add(d.level as i32 * 2 + prize + g.corp_targets.contains(&(i as u8)) as i32 * 2, Act::Block, i);
            }
            add(3 + (d.owner == me.endorsed) as i32 * 2, Act::Spotlight, i);
        }
        let mean = g.active().iter().map(|&i| g.polls[i]).sum::<i32>() / g.active().len().max(1) as i32;
        for i in 0..g.players.len() {
            // Nobody betrays whoever they cooperate with.
            let ahead = (g.polls[i] - mean).clamp(-3, 4) + (far == Some(i)) as i32 * 5 - 60 * (i != p && g.friends(lead, g.side(i))) as i32;
            add(-(me.asks as i32) * 80 + rumour * 2 + ahead + (g.event() == Event::Leaks) as i32 * 2 - (me.boss.is_some() && rumour < 2) as i32 * 40 - g.players[i].press as i32 * 30, Act::Probe, i);
            // Better be deputy than nothing.
            // Nobody gives up early: a full race is more fun.
            let hopeless = me.press || mood && late(g) && behind(g, p) && (g.polls[i] > me.votes || g.players[i].guest);
            // They go where the ideas are close, and where there is room for them.
            let taste = g.transfer(p, i).0 / 5 - 6 * g.deputies(i).len() as i32 + g.players[i].guest as i32 * 20;
            add(if hopeless { taste } else { -40 }, Act::Pact, i);
            add(if g.polls[i] * 2 < me.votes && late(g) { 6 } else { -40 }, Act::Invite, i);
            // Cooperate with somebody whose ideas are close; the one behind promises to stand down.
            // Easy bots only think of the person.
            let near = g.common(p, i).len() as i32 * 2 + mood as i32 * 3 - 4 - (level == 0 && !g.players[i].guest) as i32 * 90;
            add(if g.polls[i] > me.votes { near } else { -9 }, Act::Promise, i);
            add(if g.polls[i] < me.votes { near } else { -9 }, Act::Trust, i);
            // What was found waits for the right moment: a weak image, a scandal, or the week before a vote.
            let found = g.held(p, i).len() as i32 + g.fresh(p, i) as i32;
            if found > 0 {
                let vote = [g.first_vote(), Some(g.rounds)].contains(&Some(g.round + 1));
                add(3 * found + ahead + (g.echo(i, Some(lead as u8)).0 - 60) / 4 + (g.players[i].hot as i32 + vote as i32) * 4, Act::Reveal, i);
            }
            // Candidates prepare these long before; a deputy may have to ask first.
            if me.boss.is_some() && !me.asks {
                add(ahead + 3, Act::Dig, i);
            }
            if me.boss.is_some() && !me.asks && bold {
                // With no career left to lose, a deputy goes for the strongest rival.
                add(12 + ahead, Act::Smear, i);
                add(ahead, Act::Frame, i);
                add(14 + ahead, Act::Fan, i);
            } else if me.boss.is_none() && bold {
                add(5 + ahead, Act::Fan, i);
            }
            // Strike while others do, or with a friend: it doubles the damage.
            if bold && me.boss.is_none() && !me.press && g.players[i].hot {
                add(3 + ahead + level as i32, Act::Dig, i);
                add(ahead + level as i32, Act::Smear, i);
            }
            if bold && me.boss.is_none() && !me.press {
                add(ahead + 2 - dirt, Act::Smear, i);
                add(ahead + 2 - dirt * 2, Act::Frame, i);
            }
            // Bribe the judge of the strongest, but not with a full closet.
            if bold {
                // Whoever sent the police or went to the judge without a proof had better make sure.
                add(4 + ahead - dirt * 4 + g.bold(p, i) as i32 * 12, Act::Lean, i);
            }
            // In jail, only accuse somebody who smells bad.
            add(if g.smell(i) > 1 { 9 } else { -90 }, Act::Accuse, i);
            add(4 + rumour, Act::Check, i);
            // Loyal to those already helped, or who promised something.
            let loyal = (g.owes(i, p) / 2).min(4) + (g.players[i].seat == Some(p as u8)) as i32 * 4;
            add(4 + ahead + loyal, Act::Endorse, i);
            add(ahead + loyal + (cash > 9) as i32 * 3, Act::Donate, i);
        }
        let poor = if cash < 4 { 6 } else if cash < 8 { 2 } else { -3 } - last as i32 * 6;
        add(4 + poor, Act::Fund, 0);
// Dirty money pays better, but the danger grows fast.
        (0..DEALS.len()).for_each(|t| add([4, 6, 7][t] + poor - fear * [1, 1, 2][t], Act::Deal, t));
        // Pull strings before it blows up.
        if level > 0 {
            add((me.heat - 45) / 4, Act::Cover, 0);
        }
        // One skeleton each time, while it is still possible.
        let left = g.amends(p).len() as i32 - list.iter().filter(|o| o.a == Act::Clean).count() as i32;
        add((left + 1) / 2 * (3 + 2 * me.record) + (g.event() == Event::Audit && left > 0) as i32 * 6, Act::Clean, 0);
        let danger = 10 - g.city;
        // With a proof, the police find something.
        for t in 0..g.players.len() {
            let known = g.proof(p, t);
            // On the word of a rumour, it is a bet: against somebody strong, whom people do not believe much.
            let step = 2 + g.shaky(t) as i32;
            let bet = 2 * level as i32 + (g.polls[t] - mean).clamp(-6, 4) + (top == Some(t)) as i32 * 20 - g.odds(t, step, false) / 12 - 90 * (me.asks || level == 0) as i32;
            add(if known { [4, 10, 13][level.min(2)] } else { bet }, Act::Raid, t);
        }
        // Accused for nothing: open books help the truth.
        if me.sham.is_some() && !list.iter().any(|o| o.a == Act::Clean) {
            add(14, Act::Clean, 0);
        }
        add(40, Act::Plead, 0);
        // Even easy bots care about the city.
        let serve = if g.need() > 0 { 9 + danger + (noise as i32 / 40).min(6) - lazy as i32 * 40 } else if g.city < 6 { danger * 3 } else { danger * 2 - 2 };
        let already = list.iter().filter(|o| o.a == Act::Serve).count() as i32;
        add(serve - already * 5, Act::Serve, 0);
        for size in 0..3 {
            let price = g.price(p, Order { a: Act::Relief, t: size });
            add(if g.city <= 6 && cash >= price + 10 && level > 0 { 2 * danger + size as i32 } else { -90 }, Act::Relief, size as usize);
        }
        add(3, Act::Export, 0);
        if bold {
            add(if g.city > 4 { 1 + danger - dirt * 3 } else { -90 }, Act::Exploit, 0);
        }
        if let Some(t) = me.bet {
            add(3 - g.level(t as usize) as i32, Act::Divert, t as usize);
        }
        // A hall that can be filled; the big ones once well known.
        for hall in 0..3 {
            if let Some(&t) = me.themes.iter().max_by_key(|&&t| g.level(t as usize) as i32 - 3 * g.risk(p, t).0 as i32) {
                let fine = g.forecast(p, hall, t) == 2;
                add(if fine { 7 + level as i32 + (2 + (level > 1) as i32) * hall as i32 - 4 * g.risk(p, t).0 as i32 } else { -9 }, Act::Meeting, hall * THEMES + t as usize);
            }
        }
        if bold {
            add(1 - dirt * 3, Act::Rig, p);
        }
        // A tour helps the small teams, not the big ones.
        let small = g.districts.iter().filter(|d| (1..5).contains(&d.inf[p])).count() as i32;
        add(small + 1, Act::Rally, 0);
        add(if me.press { 3 } else { -dirt * 3 }, Act::Twist, rng.below(STRINGS.len()));
        add(20, Act::Comeback, 0);
        let open = 10 * g.undecided() / g.electors.max(1);
        for size in 0..3 {
            add(open - [6, 3, 0][level.min(2)] + (cash > 14) as i32 * size as i32 * 2 - (cash < 10) as i32 * 4, Act::Posters, size);
        }
        for (i, d) in g.districts.iter().enumerate() {
            // Not from a company that spoils the theme of the week.
            let theme = GIFT[d.sector as usize];
            let spoils = d.level >= 2 && (me.bet == Some(theme) || me.meeting.map_or(false, |m| m.0 % THEMES as u8 == theme));
            add(3 + poor + g.gift(i) / 3 - 5 * spoils as i32, Act::Donor, i);
        }
        for s in 0..g.sectors() {
            if bold {
                add(7 + poor - 2 * fear, Act::Kickback, s);
            }
        }
        if bold {
            add(open - 2 - dirt * 4, Act::Propaganda, 0);
            add(5 - dirt * 5, Act::Foreign, 0);
        }
        // Greedy, but not to the point where the first trial means jail, and wiser after each conviction.
        let sins = |list: &[Order]| list.iter().map(|&o| g.sin(p, o)).sum::<i32>();
        let left = RESIGN_AT - 1 - 2 * me.record - me.secrets - sins(&list);
        options.retain(|x| { let n = g.sin(p, x.1); n == 0 || n <= left });
        // Pick the best after a little noise, so bots stay unpredictable.
        // First the best target of each action, then the action: many targets do not make it more likely.
        let mut best: Vec<(i32, (i32, Order))> = vec![];
        for x in options {
            let v = x.0 * 10 + rng.below(noise / 3 + 1) as i32;
            match best.iter_mut().find(|b| b.1.1.a == x.1.a) {
                Some(b) => if v > b.0 { *b = (v, x) },
                None => best.push((v, x)),
            }
        }
        let pick = best.into_iter().map(|b| b.1).max_by_key(|x| x.0 * 10 + rng.below(noise) as i32);
        match pick {
            Some((s, o)) if s > -60 => list.push(o),
            _ => break,
        }
    }
    list
}

/// Is it time to think about standing down? In the second round only two can really win.
/// Before, somebody who will not qualify had better join a team early.
/// The last third before the first vote, with enough candidates left for a second round: time to think of standing down.
fn late(g: &Game) -> bool {
    let vote = g.first_vote().unwrap_or(g.rounds);
    g.round > vote || g.round * 3 > vote * 2 && g.active().len() > 3
}
fn behind(g: &Game, p: usize) -> bool {
    let active = g.active();
    let rank = active.iter().filter(|&&i| i != p && g.polls[i] > g.players[p].votes).count();
    let runoff = g.first_vote().map_or(false, |v| g.round > v);
    if runoff { rank >= 2 } else { active.len() > 3 && rank >= 2 && (!g.enough(g.players[p].votes) || active.iter().any(|&i| g.polls[i] * 2 > g.players[p].votes * 3)) && g.round * 5 >= g.rounds * 2 }
}

/// Whom to attack: rather those who are ahead in the polls.
fn target(g: &Game, p: usize, rng: &mut Rng) -> Option<usize> {
    (0..g.players.len()).filter(|&t| g.rival(p, t) && !g.friends(g.side(p), g.side(t))).max_by_key(|&t| g.polls[t] + rng.below(40) as i32)
}

/// A deputy suggests something to the candidate, who decides.
pub fn suggest(g: &mut Game, p: usize, linked: bool, rng: &mut Rng) {
    // Work for the candidate comes before fights: where the race is close, or where nobody knocks on doors yet.
    if let Some(b) = g.players[p].boss.filter(|_| rng.below(100) < 60) {
        let close = |d: usize| (0..g.players.len()).filter(|&q| q != b as usize).map(|q| g.districts[d].share[q]).max().unwrap_or(0) - g.districts[d].share[b as usize];
        let best = (0..g.districts.len()).min_by_key(|&d| (close(d).abs() + rng.below(60) as i32, d)).unwrap_or(0);
        let work = [Act::Campaign, Act::Recruit].map(|a| Order { a, t: best as u8 });
        if let Some(o) = work.into_iter().find(|&o| g.allowed(p, &[], o, linked)) {
            g.players[p].idea = Some((o, None));
            return;
        }
    }
    let t = target(g, p, rng);
    let mut acts = [Act::Raid, Act::Fan, Act::Reveal, Act::Dig, Act::Probe, Act::Smear, Act::Frame, Act::Lean];
    rng.shuffle(&mut acts);
    let mut ideas = acts.iter().filter_map(|&a| t.map(|t| Order { a, t: t as u8 }));
    g.players[p].idea = ideas.find(|&o| g.players[p].boss.is_some() && wise(g, o) && g.allowed(p, &[], o, linked)).map(|o| (o, None));
}

/// A complaint brings the police to one's own closet: is it worth it? Less than weeks of rumour, most of the time.
fn dares(g: &Game, p: usize) -> bool {
    let votes = g.players[p].votes.max(0);
    let weeks = SCAR as i32 * sting(votes);
    g.search(p) * (13 + votes / 50 + weeks) < 100 * (weeks + 1)
}
/// Nobody listens to whoever fans a story that is about to be answered.
fn wise(g: &Game, o: Order) -> bool {
    o.a != Act::Fan || g.burning(o.t as usize)
}
/// Like everybody else, bots only see the ratings from 0 to 5.
fn hope(g: &Game, p: usize, t: u8) -> i32 {
    let others = g.active().into_iter().filter(|&q| q != p && g.players[q].themes.contains(&t)).count() as i32;
    // Votes are shared with those who speak about it too.
    if g.doubt(p, t).is_some() { -30 } else { 8 * g.seen(t as usize) as i32 - 5 * others }
}
/// A free theme for `p`.
pub fn theme(g: &Game, p: usize, level: usize, rng: &mut Rng) -> u8 {
    (0..THEMES as u8).filter(|&t| g.free(p, t)).max_by_key(|&t| hope(g, p, t) + rng.below([40, 25, 15][level.min(2)]) as i32).unwrap()
}

/// The rest of the week of a bot: a theme to bet on, a plot two weeks ahead, and answers.
/// Bots welcome a deputy, and stand down for somebody who is clearly ahead.
pub fn answer(g: &mut Game, p: usize, level: usize, rng: &mut Rng) {
    // A finalist promises the free seat of deputy to somebody useful, whom nobody courts yet.
    if g.first_vote().map_or(false, |v| g.round > v) && g.players[p].seat.is_none() {
        let courted = |t: usize| g.players.iter().filter(|q| q.seat == Some(t as u8)).count() as i32;
        let best = (0..g.players.len()).filter(|&t| g.can_promise(p, t)).max_by_key(|&t| 3 * g.owes(p, t) + g.players[t].first / 20 - 8 * courted(t));
        if let Some(t) = best {
            g.promise(p, t);
        }
    }
    if !g.players[p].press {
        while g.players[p].themes.len() < HOLD {
            let t = theme(g, p, level, rng);
            g.bet(p, t);
        }
        let mine = g.players[p].themes.clone();
        // Easy bots do not always see which one is the best.
        let blind = [40, 12, 1][level.min(2)];
        let best = *mine.iter().max_by_key(|&&t| hope(g, p, t) + rng.below(blind) as i32).unwrap();
        g.bet(p, best);
        // A much better theme is worth its price.
        let (new, old) = (theme(g, p, level, rng), mine.iter().map(|&t| hope(g, p, t)).min().unwrap());
        if level > 0 && hope(g, p, new) > old + 15 && g.players[p].money > 8 && rng.below(2) == 0 {
            g.swap(p, None, new);
            g.bet(p, new);
        }
        let week = g.round + 2;
        if g.players[p].plot.map_or(true, |x| x.1 <= g.round) {
            let acts = [Act::Dig, Act::Probe, Act::Smear, Act::Frame];
            let shy = level == 0 && rng.below(100) >= 80;
            let a = acts[rng.below(if shy { 2 } else { 4 })];
            // Too many secrets already: no more dirty work.
            let safe = g.players[p].secrets < 3 || matches!(a, Act::Dig | Act::Probe);
            let keen = safe && week > quiet(g.rounds) && week <= g.rounds && rng.below(100) < [30, 60, 85][level.min(2)];
            let t = target(g, p, rng);
            // What is due this week stays known until it happens.
            let next = t.filter(|_| keen).map(|t| (Order { a, t: t as u8 }, week));
            if next.is_some() || g.players[p].plot.map_or(false, |x| x.1 < g.round) {
                g.players[p].plot = next;
            }
        }
    }
    // The visitor: honest money unless it spoils a theme, dirty money when poor and clean.
    let q = &g.players[p];
    if let Some(v) = q.visit.clone() {
        let yes = match v.kind {
            "gift" => v.against.map_or(true, |t| !q.themes.contains(&t)),
            "shady" => level > 0 && q.money < 10 && q.secrets == 0 && q.case.is_none(),
            _ => q.money > 12,
        };
        // Easy bots miss half of these chances.
        g.receive_visit(p, yes && (level > 0 || rng.below(2) == 0));
    }
    // A promise to keep, or not.
    if let Some(t) = g.truce(p).filter(|t| t.other as usize == p && t.due == g.round) {
        let yes = g.players[p].guest || g.players[p].votes < g.polls[t.lead as usize] && rng.below(100) < [90, 70, 50][level.min(2)];
        g.keep(p, yes);
    }
    // Proposals of this week, and those left by somebody who is away.
    let old: Vec<Letter> = g.letters.iter().copied().filter(|l| l.to as usize == p && l.yes.is_none()).collect();
    for l in old {
        let yes = likes(g, p, &l, rng);
        g.reply(p, l.from, yes, None);
    }
    for l in g.asks().into_iter().filter(|l| l.to as usize == p) {
        if likes(g, p, &l, rng) {
            g.accept(l.from, l.to);
            if l.sides().1 == p {
                break;
            }
        }
    }
}

fn likes(g: &Game, p: usize, l: &Letter, rng: &mut Rng) -> bool {
    let (votes, theirs) = (g.players[p].votes, g.polls[l.from as usize]);
    // Once bitten, twice shy.
    let fickle = g.players[l.from as usize].fickle;
    if fickle > 0 && rng.below(3) < fickle as usize {
        return false;
    }
    match l.kind {
        Act::Pact => true,
        // A person who asks always has a chance.
        Act::Invite if g.people.get(l.from as usize) != Some(&true) && !late(g) => false,
        // Few give up before the end, even when asked nicely.
        Act::Invite if !late(g) && rng.below(5) > 0 => false,
        Act::Invite => behind(g, p) && votes < theirs || votes * 3 < theirs * 2 && rng.below(3) > 0,
        Act::Promise => rng.below(10) < 7,
        _ => votes < theirs && rng.below(10) < 6,
    }
}
