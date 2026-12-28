//! What investigations found about each rival, and what to do with it.
use super::*;

/// The file of one rival, as its owner knows it.
#[derive(Clone, Default, Serialize)]
pub struct File {
    pub p: u8,
    pub week: u32,                        // last look, 0 = never
    pub dirt: Vec<(&'static str, u32)>,   // secrets found then; empty = nothing
    pub bones: Vec<u8>,                   // skeletons dug up
    pub quiet: Vec<u8>,                   // those that a bribe kept out of the papers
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
    pub(super) fn note(&mut self, p: usize, t: usize, dirt: Option<Vec<(&'static str, u32)>>, bone: Option<u8>) {
        let week = self.round;
        let mut to = vec![p, self.side(p)];
        to.dedup();
        for q in to {
            let f = self.file(q, t);
            f.bones.extend(bone);
            if let Some(d) = &dirt {
                (f.week, f.dirt) = (week, d.clone());
            }
        }
    }
    /// The papers were paid to say nothing about this skeleton of `t`.
    pub(super) fn silence(&mut self, t: usize, bone: u8) {
        for f in self.players.iter_mut().flat_map(|p| &mut p.files) {
            if f.p as usize == t && f.bones.contains(&bone) {
                f.quiet.push(bone);
            }
        }
    }
    /// Do the secrets found still count? They end in public: a confession, a trial, money given back.
    /// The police want such a proof. A deputy can use the file of the candidate.
    pub fn proof(&self, p: usize, t: usize) -> bool {
        let real = |d: &(&'static str, u32)| d.0 != "planted" && self.players[t].dirt.contains(d);
        [p, self.side(p)].iter().any(|&q| self.players[q].files.iter().any(|f| f.p as usize == t && f.dirt.iter().any(real)))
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
        if q.hot && !q.press {
            list.push((Some(Act::Fan), "fan"));
        }
        if self.proof(p, t) {
            let police = self.owned(lead as u8, Some(WORKS)) > 0 || self.sectors() <= WORKS as usize;
            list.push(if q.press { (Some(Act::Probe), "again") }
                else if !police { (None, "services") }
                else if q.case.as_ref().map_or(false, |c| c.step >= 2) && self.at_stake(t) { (Some(Act::Raid), "jail") }
                else { (Some(Act::Raid), "raid") });
        } else if file.map_or(false, |f| f.week > 0 && f.dirt.is_empty() && self.round <= f.week + 3) {
            list.push((None, "nothing"));
        } else {
            // Without a clue, look first: the police cost votes when there is nothing.
            let clue = self.hint(p, t);
            list.push(match clue { Some(0) => (None, "clean"), Some(_) => (Some(Act::Probe), "smell"), None => (Some(Act::Probe), "look") });
        }
        if !q.press && !q.bones.is_empty() {
            list.push((Some(Act::Dig), "dig"));
        }
        if list.iter().filter(|x| x.0.is_some()).count() > 1 {
            list.push((None, "combo"));
        }
        if !q.press && self.corrupt(t) && me.case.is_none() {
            list.push((Some(Act::Lean), "lean"));
        }
        // They will answer.
        if self.players[lead].real() > 0 && list.iter().any(|x| matches!(x.0, Some(Act::Raid | Act::Probe | Act::Dig))) {
            list.push((None, "careful"));
        }
        list
    }
    /// How suspicious somebody looks, for those who have a way to know.
    pub fn hint(&self, p: usize, t: usize) -> Option<i32> {
        (self.players[p].jail || self.has(p, PRISON) || self.round <= self.players[p].agent).then(|| self.smell(t))
    }
}
