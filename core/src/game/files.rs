//! What investigations found about each rival, and what to do with it.
use super::*;

/// A scandal always makes some noise; from the second number, it is time to bring it out. In percent.
const QUIETEST: i32 = 40;
pub const LOUD: i32 = 75;

/// The file of one rival, as its owner knows it.
#[derive(Clone, Default, Serialize)]
pub struct File {
    pub p: u8,
    pub week: u32,                        // last look, 0 = never
    pub dirt: Vec<Dirt>,                  // secrets found then; empty = nothing
    pub bones: Vec<u16>,                  // skeletons dug up
    pub quiet: Vec<u16>,                  // those that a bribe kept out of the papers
}

impl Game {
    fn file(&mut self, p: usize, t: usize) -> &mut File {
        let list = &mut self.players[p].files;
        let i = list.iter().position(|f| f.p as usize == t).unwrap_or_else(|| {
            list.push(File { p: t as u8, ..File::default() });
            list.len() - 1
        });
        &mut list[i]
    }
    /// Write down what a look into the affairs of `t` found. A deputy tells the candidate.
    pub(super) fn note(&mut self, p: usize, t: usize, dirt: Option<Vec<Dirt>>, bone: Option<u16>) {
        let week = self.round;
        let mut to = vec![p, self.side(p)];
        to.dedup();
        for q in to {
            let left = self.players[t].dirt.clone();
            let f = self.file(q, t);
            f.bones.extend(bone);
            if let Some(d) = &dirt {
                // A look that finds nothing does not erase what was found before and still counts.
                f.dirt.retain(|x| x.0 != "planted" && left.contains(x));
                if !d.is_empty() || f.dirt.is_empty() {
                    (f.week, f.dirt) = (week, d.clone());
                }
            }
        }
    }
    /// The papers were paid to say nothing about this skeleton of `t`.
    pub(super) fn silence(&mut self, t: usize, bone: u16) {
        for f in self.players.iter_mut().flat_map(|p| &mut p.files) {
            if f.p as usize == t && f.bones.contains(&bone) {
                f.quiet.push(bone);
            }
        }
    }
    /// Do the secrets found still count? They end in public: a confession, a trial, money given back.
    /// The police want such a proof. A deputy can use the file of the candidate.
    /// The police only listen to a team that leads a Services district.
    pub fn police(&self, p: usize) -> bool {
        self.owned(self.side(p) as u8, Some(WORKS)) > 0 || self.sectors() <= WORKS as usize
    }
    pub fn proof(&self, p: usize, t: usize) -> bool {
        let real = |d: &Dirt| d.0 != "planted" && self.players[t].dirt.contains(d);
        [p, self.side(p)].iter().any(|&q| self.players[q].files.iter().any(|f| f.p as usize == t && f.dirt.iter().any(real)))
    }

    /// A proof that is not in the case yet: one more charge.
    pub fn charge(&self, p: usize, t: usize) -> Option<Dirt> {
        let known = self.players[t].case.as_ref().map_or(&[][..], |c| &c.charges);
        let new = |d: &&Dirt| d.0 != "planted" && self.players[t].dirt.contains(d) && !known.contains(d);
        [p, self.side(p)].iter().flat_map(|&q| &self.players[q].files).filter(|f| f.p as usize == t).flat_map(|f| f.dirt.iter().rev()).find(new).copied()
    }
    /// The police want a proof, or at least a rumour. The judge wants a new one.
    pub fn brings(&self, p: usize, t: usize) -> bool {
        if self.judge(t) { self.charge(p, t).is_some() } else { self.police(p) && if let Some(s) = &self.players[t].sham { s.step == 2 } else { self.proof(p, t) || self.lead(t) || self.shaky(t) } }
    }

    /// Old skeletons of `t` that `p` or their candidate keeps for later: found, and not out yet.
    pub fn held(&self, p: usize, t: usize) -> Vec<u16> {
        let known = |b: &u16| [p, self.side(p)].iter().any(|&q| self.players[q].files.iter().any(|f| f.p as usize == t && f.bones.contains(b)));
        self.players[t].bones.iter().copied().filter(known).collect()
    }
    /// Old skeletons of `t` that `p` has not found yet. Everybody knows how many are left.
    pub fn unknown(&self, p: usize, t: usize) -> usize {
        self.players[t].bones.len() - self.held(p, t).len()
    }
    /// A proof that can still start a case.
    pub fn fresh(&self, p: usize, t: usize) -> bool {
        self.proof(p, t) && self.players[t].case.is_none() && self.round > self.players[t].peace
    }
    pub fn loaded(&self, p: usize, t: usize) -> bool {
        self.fresh(p, t) || !self.held(p, t).is_empty()
    }
    /// Has somebody found this skeleton of `p`? The agent also tells who.
    pub(super) fn finders(&self, p: usize, bone: u16) -> Option<Vec<usize>> {
        let who: Vec<usize> = (0..self.players.len()).filter(|&q| self.side(q) == q && self.held(q, p).contains(&bone)).collect();
        if who.is_empty() { None } else if self.round <= self.players[p].agent { Some(who) } else { Some(vec![]) }
    }
    /// How far a scandal about `t` goes, in percent, and why: a person who is believed, popular and strong
    /// in the media is well protected. Only from what everybody can see.
    pub fn echo(&self, t: usize, by: Option<u8>) -> (i32, [(&'static str, i32); 3]) {
        let theirs = by.map_or(0, |b| self.air(self.side(b as usize)));
        let why = [
            ("faith", -((self.players[t].faith - 40) / 2).clamp(0, 30)),
            ("polls", -(10 * self.polls[t] / self.mean()).clamp(0, 20)),
            ("media", (theirs - self.air(t)).clamp(-30, 30)),
        ];
        ((100 + why.iter().map(|w| w.1).sum::<i32>()).clamp(QUIETEST, 100), why)
    }

    /// The mean of the polls.
    fn mean(&self) -> i32 {
        let list = self.active();
        (list.iter().map(|&p| self.polls[p]).sum::<i32>() / list.len().max(1) as i32).max(1)
    }
    /// Weight of `p` in the media: the people who follow them there, in percent.
    fn air(&self, p: usize) -> i32 {
        let list: Vec<i32> = self.districts.iter().filter(|d| d.sector == MEDIA).map(|d| d.share[p]).collect();
        list.iter().sum::<i32>() / 10 / list.len().max(1) as i32
    }
    /// How honest `p` looks: only from what everybody knows. Hidden skeletons do not count, yet.
    pub fn honesty(&self, p: usize) -> i32 {
        let q = &self.players[p];
        let case = if q.sham.is_some() { 30 } else { q.case.as_ref().map_or(0, |c| if c.step > 1 { 30 } else { 15 }) };
        (100 - 25 * q.record - case - 10 * q.fickle as i32 - 10 * q.hot as i32).max(0)
    }
    /// The part of the voters lost in a scandal that `p` wins by bringing it out, in percent, and why.
    pub fn voice(&self, p: usize) -> (i32, [(&'static str, i32); 4]) {
        let why = [
            ("faith", self.players[p].faith * 3 / 10),
            ("polls", (25 * self.polls[p] / self.mean()).clamp(0, 45)),
            ("media", self.air(p).min(25)),
            ("honesty", (self.honesty(p) - 40) / 2),
        ];
        (why.iter().map(|w| w.1).sum::<i32>().clamp(QUIETEST, 100), why)
    }

    /// A case that lasts. A story of this week gets an answer first, most of the time.
    /// Nobody may guess from this that a case is false.
    pub fn burning(&self, t: usize) -> bool {
        self.players[t].story.is_none() && !self.shaky(t) && self.players[t].case.as_ref().map_or(false, |c| c.step > 1)
    }
    /// What to do against `t`, the best first: an action, or none, and why. Only from what `p` can know.
    pub fn advice(&self, p: usize, t: usize) -> Vec<(Option<Act>, &'static str)> {
        let (me, q, lead) = (&self.players[p], &self.players[t], self.side(p));
        if t == lead || self.side(t) == lead || self.mates(p, t) || self.players[t].jail || me.jail || me.press && me.boss.is_none() || self.mode == Mode::Coop {
            return vec![];
        }
        if self.round <= quiet(self.rounds) {
            return vec![(None, "quiet")];
        }
        if self.friends(lead, t) {
            return vec![(None, "partner")];
        }
        let mut list = vec![];
        let file = me.files.iter().find(|f| f.p as usize == t);
        if self.burning(t) && !q.press {
            list.push((Some(Act::Fan), "fan"));
        }
        // Found, and kept for the right moment.
        if !q.press && self.loaded(p, t) {
            let vote = [self.first_vote(), Some(self.rounds)].contains(&Some(self.round + 1));
            list.push(if q.hot || vote || self.echo(t, Some(lead as u8)).0 >= LOUD { (Some(Act::Reveal), "reveal") } else { (None, "hold") });
        }
        if self.proof(p, t) && (!self.judge(t) || self.charge(p, t).is_some()) {
            list.push(if self.judge(t) { (Some(Act::Raid), "judge") }
                else if !self.police(p) { if q.press { (Some(Act::Probe), "again") } else { (None, "services") } }
                else if q.case.as_ref().map_or(false, |c| c.step >= 2) && self.at_stake(t) { (Some(Act::Raid), "jail") }
                else { (Some(Act::Raid), if q.case.as_ref().map_or(false, |c| c.step == 2) { "push" } else { "raid" }) });
        } else if q.case.as_ref().map_or(false, |c| c.step > 1) && !self.shaky(t) {
            // Everybody knows that there is something.
            list.push((Some(Act::Probe), "public"));
        } else if file.map_or(false, |f| f.week > 0 && f.dirt.is_empty() && self.round <= f.week + 3) {
            list.push((None, "nothing"));
        } else {
            // Without a clue, look first: the police cost votes when there is nothing.
            let clue = self.hint(p, t);
            list.push(match clue { Some(0) => (None, "clean"), Some(_) => (Some(Act::Probe), "smell"), None => (Some(Act::Probe), "look") });
        }
        // No proof, but a rumour, or a case that started with one: a bet.
        if !self.proof(p, t) && self.brings(p, t) {
            list.push((Some(Act::Raid), if self.shaky(t) { "bet_judge" } else { "bet" }));
        }
        if !q.press && self.unknown(p, t) > 0 {
            list.push((Some(Act::Dig), "dig"));
        }
        if list.iter().filter(|x| x.0.is_some()).count() > 1 {
            list.push((None, "combo"));
        }
        if self.corrupt(t) && me.case.is_none() {
            list.push((Some(Act::Lean), "lean"));
        }
        // They will answer.
        if self.players[lead].real() > 0 && list.iter().any(|x| matches!(x.0, Some(Act::Raid | Act::Probe | Act::Reveal))) {
            list.push((None, "careful"));
        }
        list
    }
    /// How suspicious somebody looks, for those who have a way to know.
    pub fn hint(&self, p: usize, t: usize) -> Option<i32> {
        (self.players[p].jail || self.has(p, PRISON) || self.round <= self.players[p].agent).then(|| self.smell(t))
    }
}
