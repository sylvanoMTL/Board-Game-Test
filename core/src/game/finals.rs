//! From the cities to the grand final: what the qualified bring with them.
use super::*;

/// Votes, money, activists and credibility won in the city, from the first to the fourth, for 24 weeks.
const PRIZE: [[i32; 4]; 4] = [[60, 40, 12, 15], [20, 15, 6, 10], [10, 8, 3, 5], [0, 0, 0, 0]];

/// A shorter final needs less: its votes are fewer.
pub fn prize(rank: usize, rounds: u32) -> [i32; 4] {
    let p = PRIZE[rank.min(3)];
    let part = |n: i32| (n * rounds as i32 + 12) / 24;
    [part(p[0]), part(p[1]), part(p[2]), p[3]]
}

#[derive(Clone, Serialize)]
pub struct Carry {
    pub city: String,
    pub rank: usize, // 0 = first
    pub prize: [i32; 4],
}

impl Game {
    /// The deputy who goes to the final with the mayor: who stood down and brought the most votes,
    /// or else who helped the most, or else the choice of the mayor.
    pub fn second(&self) -> Option<usize> {
        let o = self.outcome.as_ref()?;
        o.deputies.iter().filter(|d| !self.players[d.p as usize].jail)
            .min_by_key(|d| (["joined", "helped", "chosen"].iter().position(|w| *w == d.why), -self.players[d.p as usize].brought)).map(|d| d.p as usize)
    }
    /// Who goes to the final first: the mayor, one deputy, the other candidates by points,
    /// then those who left the race, by votes. Nobody comes out of jail for it.
    pub fn ranking(&self) -> Vec<usize> {
        let Some(o) = &self.outcome else { return vec![] };
        let mut out: Vec<usize> = (0..self.starters).filter(|&p| self.players[p].press && !self.players[p].jail).collect();
        out.sort_by_key(|&p| -self.players[p].first.max(self.players[p].brought));
        let mut l: Vec<usize> = vec![];
        for p in o.firsts.iter().map(|&p| p as usize).chain(self.second()).chain(o.rows.iter().map(|r| r.p as usize)).chain(out) {
            if !l.contains(&p) { l.push(p) }
        }
        l
    }
    /// `p` was `old` in another city: same past, and a prize for the rank there.
    pub fn carry(&mut self, p: usize, old: &Player, city: &str, rank: usize) {
        let [votes, money, crew, faith] = prize(rank, self.rounds);
        let q = &mut self.players[p];
        q.votes += votes;
        q.money += money;
        q.faith = (old.faith + faith).clamp(40, 100);
        // The truth and the skeletons follow, week 0 = before. What was planted does not.
        q.dirt = old.dirt.iter().filter(|d| d.0 != "planted").map(|d| (d.0, 0, d.2)).collect();
        q.secrets = q.dirt.len() as i32;
        q.bones = old.bones.clone();
        q.carry = Some(Carry { city: city.into(), rank, prize: [votes, money, crew, faith] });
        self.polls[p] = q.votes;
        if let Some(home) = self.districts.iter_mut().find(|d| d.inf[p] > 0) {
            home.inf[p] += crew;
        }
    }
    /// What `p` knew about the others, `moved` = their new places.
    pub fn remember(&mut self, p: usize, old: &Player, moved: impl Fn(u8) -> Option<usize>) {
        for f in &old.files {
            let Some(t) = moved(f.p) else { continue };
            let dirt = f.dirt.iter().filter(|d| d.0 != "planted" && self.players[t].dirt.iter().any(|x| (x.0, x.2) == (d.0, d.2))).map(|d| (d.0, 0, d.2)).collect();
            self.players[p].files.push(File { p: t as u8, week: 0, dirt, bones: f.bones.clone(), quiet: f.quiet.clone() });
        }
    }
}
