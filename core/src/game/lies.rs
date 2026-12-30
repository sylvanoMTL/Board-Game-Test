//! A case made of lies: a rumour is enough to send the police to somebody who hides nothing.
//! When the lie comes out, it falls on everybody who took part. If it does not, an innocent goes to jail.
use super::*;

/// A rumour or false evidence going round: the police may act on it.
#[derive(Clone)]
pub struct Lead {
    pub by: Vec<u8>, // who made it up; never shown
    pub until: u32,
    pub framed: bool, // with false evidence: harder to see through
}

/// The false case itself. Only its victim knows that it is false.
#[derive(Clone)]
pub struct Sham {
    pub step: i32,   // 2 police, 3 judge, like a real one
    pub left: i32,   // weeks before the police give up
    pub fresh: bool, // each step looks for the truth once
    pub framed: bool,
    pub sued: bool,
    pub parts: Vec<(u8, &'static str)>, // who did what
    pub trail: Vec<(u32, &'static str, Option<u8>, i32)>,
}
impl Sham {
    fn bribed(&self, step: i32) -> bool { self.parts.iter().any(|x| x.1 == ["lean2", "lean3"][(step - 2) as usize]) }
}

/// An innocent in jail, who is still a candidate.
#[derive(Clone)]
pub struct Cell {
    pub until: u32, // secret
    pub cried: bool,
    votes: i32,              // before
    others: Vec<(usize, i32)>, // and those of the others then
    parts: Vec<(u8, &'static str)>,
}

/// Weeks before the police give up, when nobody goes to the judge.
const GIVE: i32 = 2;
/// Points of chance for the truth: open books, a complaint; and against it: false evidence, a bribe.
const HONEST: [i32; 4] = [25, 15, -20, -40];
/// The lie comes out at the police: votes lost in percent, credibility.
fn fined(what: &str) -> (i32, i32) { if what == "police" { (2, 5) } else { (3, 10) } }
/// At the judge: bribes added to the closet for each part.
fn weight(what: &str) -> i32 { match what { "rumour" => 2, "police" | "judge" => 1, _ => 4 } }
/// An innocent in jail: votes lost in percent, weeks at least and at most, credibility lost by the guilty.
const WRONG: (i32, u32, u32, i32) = (15, 3, 6, 30);
/// Actions from there.
pub const CELL: usize = 2;
/// Votes given back: at most this much more than before, in percent.
const GROWN: i32 = 250;

impl Game {
    /// Something is being said about `t`: the police can go and see.
    pub fn lead(&self, t: usize) -> bool {
        self.players[t].lead.as_ref().map_or(false, |l| self.round <= l.until)
    }
    /// A case that started without any proof, still with the police: true or false? Only its victim knows.
    pub fn shaky(&self, t: usize) -> bool {
        self.players[t].sham.is_some() || self.players[t].case.as_ref().map_or(false, |c| c.why == "lead" && c.step == 2)
    }
    /// Did `p` send the police or go to the judge in this case, without any proof?
    pub fn bold(&self, p: usize, t: usize) -> bool {
        let q = &self.players[t];
        let trail = q.sham.as_ref().map(|s| &s.trail).or(q.case.as_ref().filter(|c| c.why == "lead").map(|c| &c.trail));
        trail.map_or(false, |l| l.iter().any(|x| x.2 == Some(p as u8))) && !self.proof(p, t)
    }
    /// Chances in 100 that the police (2) or the judge (3) see that it is a lie. The others do not know everything.
    pub fn odds(&self, t: usize, step: i32, inside: bool) -> i32 {
        let q = &self.players[t];
        let plan = |a: Act| inside && q.orders.iter().any(|o| o.a == a);
        let s = q.sham.as_ref();
        let framed = inside && s.map_or(false, |s| s.framed);
        let sued = s.map_or(false, |s| s.sued) || plan(Act::Sue);
        let bought = s.map_or(false, |s| s.bribed(step)) || q.case.as_ref().map_or(false, |c| c.bought >= step - 1);
        let more: i32 = [plan(Act::Clean), sued, framed, bought].iter().zip(HONEST).map(|(on, n)| *on as i32 * n).sum();
        (q.faith / if step == 2 { 2 } else { 1 } + more).clamp(5, 95)
    }
    /// The police or the judge of a false case can be bought like the others.
    pub(super) fn unbribed(&self, t: usize) -> bool {
        self.players[t].sham.as_ref().map_or(false, |s| !s.bribed(s.step))
    }
    /// Bribes already paid, as everybody knows.
    pub(super) fn bribes(&self, t: usize) -> i32 {
        let q = &self.players[t];
        // The next one is possible when this is less than the step minus one.
        q.sham.as_ref().map_or(q.case.as_ref().map_or(0, |c| c.bought), |s| s.step - 2 + s.bribed(s.step) as i32)
    }
    /// Something new is being said about `t`.
    pub(super) fn whisper(&mut self, p: usize, t: usize, framed: bool) {
        let until = self.round + SCAR;
        match self.players[t].lead.as_mut().filter(|l| l.until >= until - 1) {
            Some(l) => (l.by.push(p as u8), l.framed |= framed),
            None => ((), self.players[t].lead = Some(Lead { by: vec![p as u8], until, framed })),
        };
    }
    /// The police come on the word of a rumour, and find nothing: the case goes on.
    pub(super) fn frame_up(&mut self, p: usize, t: usize, lead: &Lead) {
        let mut parts: Vec<_> = lead.by.iter().map(|&b| (b, "rumour")).collect();
        parts.push((p as u8, "police"));
        self.players[t].lead = None;
        self.players[t].sham = Some(Sham { step: 2, left: GIVE, fresh: true, framed: lead.framed, sued: false, parts, trail: vec![(self.round, "lead", Some(p as u8), 2)] });
    }
    pub(super) fn corrupted(&mut self, p: usize, t: usize) {
        let week = self.round;
        let Some(s) = &mut self.players[t].sham else { return };
        s.parts.push((p as u8, if s.step == 2 { "lean2" } else { "lean3" }));
        s.trail.push((week, "lean", None, s.step));
        let step = s.step as usize;
        self.say("lean", Some(t), Some(step), 50);
    }
    /// Who made it up? A complaint tells, once.
    pub(super) fn complain(&mut self, p: usize) -> Option<usize> {
        let s = self.players[p].sham.as_mut().filter(|s| !s.sued)?;
        s.sued = true;
        s.parts.iter().find(|x| x.1 == "rumour").map(|x| x.0 as usize)
    }

    /// The false cases of the week: the truth, one more step, or nothing. `push` = who goes to the judge about whom.
    pub(super) fn shams(&mut self, push: &[(usize, usize)], pushed: &mut Vec<usize>) {
        for p in 0..self.players.len() {
            // Before anything else, the truth about those who are already in jail.
            if self.players[p].cell.as_ref().map_or(false, |c| self.round >= c.until) {
                self.release(p);
            }
            let Some(mut s) = self.players[p].sham.take() else { continue };
            // In the meantime, there is something to find: the rumour was right after all.
            if self.players[p].real() > 0 {
                let finders = s.parts.iter().map(|x| x.0).collect();
                let charges = self.players[p].dirt.iter().rev().find(|d| d.0 != "planted").copied().into_iter().collect();
                self.players[p].case = Some(Case { step: s.step, left: s.step + 1, why: "lead", by: None, finders, paid: 0, charges, trail: s.trail, bought: 0 });
                continue;
            }
            let odds = { self.players[p].sham = Some(s.clone()); self.odds(p, s.step, true) };
            self.players[p].sham = None;
            if s.fresh && (self.rng.below(100) as i32) < odds {
                self.say("truth", Some(p), Some(s.step as usize), 0);
                self.unmask(p, &s.parts, s.step == 3, false);
                continue;
            }
            s.fresh = false;
            if s.step == 3 {
                self.wrong(p, s.parts);
                continue;
            }
            match push.iter().find(|x| x.1 == p) {
                Some(&(by, _)) => {
                    (s.step, s.fresh) = (3, true);
                    s.parts.push((by as u8, "judge"));
                    s.trail.push((self.round, "push", Some(by as u8), 3));
                    pushed.push(p);
                    self.say("push_lead", Some(by), Some(p), 0);
                }
                None => s.left -= 1,
            }
            if s.left > 0 || s.step == 3 {
                self.players[p].sham = Some(s);
            } else {
                self.say("dropped", Some(p), None, 0);
            }
        }
    }

    /// The lie is out: everybody who took part pays, once for each part.
    /// At the police, a fine. At the judge, or once an innocent was in jail, their own case, already with the judge.
    fn unmask(&mut self, p: usize, parts: &[(u8, &'static str)], judge: bool, jailed: bool) {
        let mut who: Vec<usize> = parts.iter().map(|x| x.0 as usize).collect();
        who.sort();
        who.dedup();
        for q in who.into_iter().filter(|&q| !self.players[q].jail && self.side(q) != self.side(p)).collect::<Vec<_>>() {
            let mine: Vec<&'static str> = parts.iter().filter(|x| x.0 as usize == q).map(|x| x.1).collect();
            self.provoke(q, p);
            if judge {
                self.summon(q, p, &mine, jailed);
                continue;
            }
            // A deputy has no votes: the candidate pays.
            let s = self.side(q);
            let (votes, faith) = mine.iter().map(|w| fined(w)).fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
            let loss = if self.players[s].press { 0 } else { (self.players[s].votes.max(0) * votes / 100).max(votes) };
            self.players[s].votes -= loss;
            self.believe(s, -faith);
            self.give(p, loss / 2);
            self.say("fined", Some(q), Some(p), loss);
            if mine.contains(&"lean2") && self.players[q].real() > 0 {
                self.accuse(q, "truth", Some(p as u8), true);
            }
        }
        let q = &mut self.players[p];
        q.faith = if jailed { 100 } else { (q.faith + 10).min(100) };
        (q.trust, q.lead) = (self.round + SCAR, None);
    }
    fn give(&mut self, p: usize, n: i32) {
        if !self.players[p].press { self.players[p].votes += n }
    }
    /// As if somebody had found it in their closet: a case, directly with the judge. All the ways out are still there.
    fn summon(&mut self, q: usize, p: usize, mine: &[&'static str], jailed: bool) {
        let mut charges = vec![];
        for &w in mine {
            // A bribe already left its traces, except for a deputy.
            let left = self.players[q].dirt.iter().rev().find(|d| w.starts_with("lean") && d.0 == "trick" && !charges.contains(*d)).copied();
            if left.is_none() {
                self.stash(q, "slander", weight(w));
            }
            charges.extend(left.or(self.players[q].dirt.last().copied()));
        }
        if jailed {
            charges.push(("innocent", self.round, p as u16));
            self.believe(q, -WRONG.3);
        }
        let by = p as u8;
        let x = &mut self.players[q];
        (x.peace, x.heat) = (0, 0);
        match &mut x.case {
            Some(c) => {
                (c.step, c.left) = (3, c.left + 1);
                c.charges.extend(charges);
                c.finders.push(by);
            }
            None => x.case = Some(Case { step: 3, left: BURY + 1, why: "truth", by: Some(by), finders: vec![by], paid: 0, charges, trail: vec![], bought: 0 }),
        }
        self.trail(q, "truth", Some(by));
        self.say("summon", Some(q), Some(p), 25 * self.players[q].case.as_ref().unwrap().extra());
        if self.round == self.rounds {
            // Too late to react: a part of the harm, right before the vote.
            let v = self.harm(q) / 2;
            self.players[q].votes -= v;
            self.say("eve", Some(q), None, v);
        }
    }

    /// Nobody saw the lie: an innocent goes to jail, and stays in the race.
    fn wrong(&mut self, p: usize, parts: Vec<(u8, &'static str)>) {
        let votes = self.players[p].votes.max(0);
        let others: Vec<(usize, i32)> = self.active().into_iter().filter(|&q| q != p).map(|q| (q, self.players[q].votes)).collect();
        let lost = votes * WRONG.0 / 100;
        self.players[p].votes -= lost;
        for &(q, _) in &others {
            self.players[q].votes += lost / others.len() as i32;
        }
        let weeks = WRONG.1 + self.rng.below((WRONG.2 - WRONG.1 + 1) as usize) as u32;
        // The truth is known before the last vote.
        let until = (self.round + weeks).min(self.rounds - 1).max(self.round + 1);
        let q = &mut self.players[p];
        q.meeting = None;
        q.cell = Some(Cell { until, cried: false, votes, others, parts });
        self.say("wrong", Some(p), None, lost);
    }
    /// Free: believed by all, with the votes that the others won in the meantime.
    fn release(&mut self, p: usize) {
        let Some(c) = self.players[p].cell.take() else { return };
        let mut grown: Vec<i32> = c.others.iter().filter(|x| !self.players[x.0].press).map(|x| self.players[x.0].votes * 100 / x.1.max(1)).collect();
        grown.sort();
        let grown = grown.get(grown.len() / 2).map_or(100, |g| *g).clamp(100, GROWN);
        let back = if self.players[p].press { 0 } else { (c.votes * grown / 100 - self.players[p].votes).max(0) };
        self.players[p].votes += back;
        self.say("release", Some(p), None, back);
        self.unmask(p, &c.parts, true, true);
    }
}
