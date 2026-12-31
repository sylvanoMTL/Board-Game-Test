//! Secrets always come out in the end: suspicion grows, vendettas start, and some go to jail.
use super::*;

/// Suspicion, from 0 to 100, when a case opens: each week at least this, and more for each secret.
const PACE: (i32, i32) = (8, 4);
/// Somebody looked into your affairs: more suspicion.
const PRYING: i32 = 15;
/// Pulling strings lowers it, for a price that grows each time.
const COVER: i32 = 40;
/// The first conviction costs this share of the harm, in percent, and each one more adds this.
const LADDER: (i32, i32) = (60, 60);
/// The same for the fine, in percent of the money.
const FINE: (i32, i32) = (50, 25);
/// A rumour that somebody survived costs 1 vote a week, during this time.
pub const SCAR: u32 = 6;
/// Votes lost each week of it.
pub fn sting(votes: i32) -> i32 { 1 + votes.max(0) / 200 }
/// Chances that a complaint brings the police to the closet of its author: for each thing in it, and at most.
const SEARCH: (i32, i32) = (15, 60);
pub(super) enum Find { Bone(u16), Bribe }
/// Whoever was helped by somebody in jail: votes lost in percent, and suspicion.
pub const STAIN: (i32, i32) = (8, 25);
/// Votes lost by a candidate, in percent, when the police search a deputy, or at the trial.
const SHADE: i32 = 3;
/// Votes for somebody accused for nothing, or whose accuser goes to jail.
const PITY: i32 = 3;
/// Extra actions at most, one for each attacker of last week.
const VENDETTAS: usize = 3;

/// What remains of a story: who started it, votes lost so far, weeks left.
#[derive(Clone, Serialize)]
pub struct Scar {
    pub by: u8,
    pub known: bool, // does the victim know who it was?
    pub lost: i32,
    pub weeks: u32,
    pub fake: bool, // a false story costs less
}

impl Game {
    /// Suspicion added each week.
    pub fn pace(&self, p: usize) -> i32 {
        let (q, n) = (&self.players[p], self.players[p].real());
        if n == 0 || q.jail || q.case.is_some() || self.round <= q.peace.max(quiet(self.rounds)) {
            return 0;
        }
        // Friends in the institutions, or a quiet house by the lake.
        let calm = 3 * self.owned(p as u8, Some(JUSTICE)).min(3) + 5 * self.has(p, LAKE) as i32;
        let pace = (PACE.0 + PACE.1 * n - calm).max(4);
        // People forget those who are out, and newspapers love a week of leaks.
        if q.press { pace / 2 } else if self.event() == Leaks { pace * 2 } else { pace }
    }
    pub fn cover_price(&self, p: usize) -> i32 {
        2 + self.players[p].real() + 2 * self.players[p].covered
    }
    /// What people feel about somebody, from 0 to 3.
    pub fn smell(&self, p: usize) -> i32 {
        let q = &self.players[p];
        if q.case.is_some() { 3 } else if q.real() == 0 { 0 } else { (q.heat + 10) / 40 + 1 }.min(3)
    }
    /// Judges are harder with those they already know, in percent.
    pub fn ladder(&self, p: usize) -> i32 {
        LADDER.0 + LADDER.1 * self.players[p].record.min(3)
    }
    pub fn fine(&self, p: usize) -> i32 {
        (FINE.0 + FINE.1 * self.players[p].record).min(100)
    }
    /// The prison takes one person in four on a big map.
    pub fn full(&self) -> bool {
        self.starters > 8 && self.players.iter().filter(|q| q.jail).count() * 4 >= self.starters
    }
    /// Would a trial mean jail? Not for a first small case, nor when the prison is full.
    pub fn at_stake(&self, p: usize) -> bool {
        !self.full() && (self.players[p].record > 0 || self.players[p].real() >= RESIGN_AT) && (self.players[p].press || self.crowded())
    }

    /// Suspicion of the week. Returns those whose secrets come out.
    pub(super) fn suspicion(&mut self, shield: &[bool], pried: &[i32]) -> Vec<usize> {
        let mut out = vec![];
        for p in 0..self.players.len() {
            let pace = self.pace(p);
            let q = &mut self.players[p];
            if q.real() == 0 {
                q.heat /= 2;
            } else if pace > 0 && !shield[p] {
                q.heat += pace + PRYING * pried[p];
                if q.heat >= 100 {
                    out.push(p);
                }
            }
        }
        out
    }
    pub(super) fn cover(&mut self, p: usize) {
        let q = &mut self.players[p];
        q.heat = (q.heat - COVER).max(0);
        q.covered += 1;
    }

    /// Those who attacked `p` last week: each gives one extra action, for anything, three at most.
    pub fn avenge(&self, p: usize) -> Vec<u8> {
        // No grudge against somebody in jail, or who has joined the team since.
        let free = |by: usize| !self.players[by].jail && self.side(by) != self.side(p);
        self.players[p].revenge.iter().filter(|r| r.1 == self.round && !self.players[p].jail && free(r.0 as usize)).map(|r| r.0).collect()
    }
    /// The one attacked can look into the affairs of the attacker, and of their team, for free.
    pub(super) fn owed(&self, p: usize, o: Order) -> bool {
        matches!(o.a, Act::Dig | Act::Probe) && (o.t as usize) < self.players.len() && self.avenge(p).iter().any(|&by| self.side(by as usize) == self.side(o.t as usize))
    }
    pub(super) fn provoke(&mut self, by: usize, t: usize) {
        let next = self.round + 1;
        let q = &mut self.players[t];
        q.revenge.retain(|r| r.1 >= next - 1);
        let same = |r: &&(u8, u32)| r.1 == next;
        if !q.jail && q.revenge.iter().filter(same).count() < VENDETTAS && !q.revenge.contains(&(by as u8, next)) {
            q.revenge.push((by as u8, next));
        }
    }

    /// Chances in 100 that the police find something at home when `p` files a complaint: they look on both sides.
    pub fn search(&self, p: usize) -> i32 {
        (SEARCH.0 * (self.players[p].bones.len() as i32 + self.players[p].real())).min(SEARCH.1)
    }
    /// What they find: one skeleton, or one bribe.
    pub(super) fn searched(&mut self, p: usize) -> Option<Find> {
        if self.rng.below(100) as i32 >= self.search(p) { return None }
        let q = &mut self.players[p];
        let i = self.rng.below(q.bones.len() + q.real() as usize);
        Some(if i < q.bones.len() { Find::Bone(q.bones.remove(i)) } else { Find::Bribe })
    }

    /// `p` survived what `by` started, but people remember: for 6 weeks, or for these weeks if it was false.
    pub(super) fn scar(&mut self, p: usize, by: Option<u8>, known: bool, lie: Option<u32>) {
        let Some(by) = by.filter(|&b| b as usize != p && !self.players[b as usize].jail) else { return };
        let list = &mut self.players[p].scars;
        match list.iter_mut().find(|s| s.by == by) {
            // The truth hurts more than a lie.
            Some(s) if lie.is_some() && !s.fake && s.weeks > 0 => {}
            Some(s) => (s.weeks, s.known, s.fake) = (lie.unwrap_or(SCAR), known || s.known && s.weeks > 0, lie.is_some()),
            None => list.push(Scar { by, known, lost: 0, weeks: lie.unwrap_or(SCAR), fake: lie.is_some() }),
        }
    }
    pub(super) fn ache(&mut self) {
        for p in self.active() {
            let (mut n, votes) = (0, self.players[p].votes.max(0));
            for s in self.players[p].scars.iter_mut().filter(|s| s.weeks > 0).take(2) {
                // After a complaint, everybody knows that it was false.
                let loss = if s.fake && s.known { 1 } else { sting(votes) };
                (s.weeks, s.lost) = (s.weeks - 1, s.lost + loss);
                n += loss;
            }
            self.players[p].votes -= n;
        }
    }

    /// Remember who helped whom: jail also harms the ones who were helped.
    pub(super) fn help(&mut self, p: usize, t: usize) {
        if p != t && !self.players[p].helped.contains(&(t as u8)) {
            self.players[p].helped.push(t as u8);
        }
    }

    /// The troubles of a deputy in the news also cost votes to the candidate.
    pub(super) fn shade(&mut self, p: usize) {
        let Some(t) = self.players[p].boss.map(|b| b as usize) else { return };
        let loss = (self.players[t].votes * SHADE / 100).max(2);
        self.players[t].votes -= loss;
        self.say("shade", Some(t), Some(p), loss);
    }

    /// Out for good: no votes, no money, no influence.
    pub(super) fn imprison(&mut self, p: usize) {
        self.say("jail", Some(p), None, 0);
        self.dismiss(p);
        let helped = std::mem::take(&mut self.players[p].helped);
        let q = &mut self.players[p];
        q.retire();
        (q.press, q.jail, q.boss, q.endorsed) = (true, true, None, None);
        (q.votes, q.money, q.pool, q.cred, q.secrets, q.heat, q.case) = (0, 0, 0, 0, 0, 0, None);
        q.dirt.clear();
        q.scars.clear();
        q.cell = None;
        for d in &mut self.districts {
            (d.inf[p], d.share[p]) = (0, 0);
            if d.owner == Some(p as u8) {
                d.owner = None;
            }
        }
        for t in helped.into_iter().map(|t| t as usize) {
            if !self.players[t].press {
                let loss = (self.players[t].votes * STAIN.0 / 100).max(3).min(self.players[t].votes - 1).max(0);
                self.players[t].votes -= loss;
                self.players[t].heat += STAIN.1;
                self.say("stain", Some(t), Some(p), loss);
            }
        }
        // Who believes them now? The people they attacked win back what they lost, and more.
        for t in self.active() {
            let list = &mut self.players[t].scars;
            if let Some(i) = list.iter().position(|s| s.by as usize == p) {
                let gain = list.remove(i).lost + PITY;
                self.players[t].votes += gain;
                self.say("cleared", Some(t), Some(p), gain);
            }
        }
    }

    /// From jail, before the judge: if it is true, a case; if not, silence for good.
    pub(super) fn testify(&mut self, p: usize, t: usize) -> bool {
        let guilty = self.players[t].real() > 0;
        if !guilty {
            self.players[p].struck = true;
            self.players[t].votes += if self.players[t].press { 0 } else { PITY };
        }
        self.say(if guilty { "accuse_ok" } else { "accuse_no" }, Some(p), Some(t), PITY);
        guilty
    }
}
