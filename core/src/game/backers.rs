//! Out of the race, but not of the game: help a finalist, and become a deputy.
use super::*;

/// Points of favour needed for the seat that goes to the best helper.
pub const EARN: i32 = 3;
/// Money given to a candidate, and points for it.
pub const DONATE: (i32, i32) = (4, 2);

/// A deputy of the new mayor, and why: joined, helped or chosen.
#[derive(Clone, Serialize)]
pub struct Deputy {
    pub p: u8,
    pub why: &'static str,
}

impl Game {
    /// `p` helped `t`, in plain sight.
    pub(super) fn favour(&mut self, p: usize, t: usize, n: i32) {
        if p != t && self.players[p].press {
            let list = &mut self.players[p].favours;
            match list.iter_mut().find(|f| f.0 as usize == t) {
                Some(f) => f.1 = (f.1 + n).max(0),
                None => list.push((t as u8, n.max(0))),
            }
        }
    }
    pub fn owes(&self, t: usize, p: usize) -> i32 {
        self.players[p].favours.iter().find(|f| f.0 as usize == t).map_or(0, |f| f.1)
    }

    /// A candidate promises the free seat to somebody out of the race. The same again: no promise.
    pub fn promise(&mut self, p: usize, t: usize) {
        if self.can_promise(p, t) {
            let seat = &mut self.players[p].seat;
            *seat = if *seat == Some(t as u8) { None } else { Some(t as u8) };
        }
    }
    pub fn can_promise(&self, p: usize, t: usize) -> bool {
        let free = |q: &Player| q.press && !q.jail && q.boss.is_none();
        self.mode == Mode::Rivals && self.outcome.is_none() && !self.players[p].press && self.players.get(t).map_or(false, free)
    }

    /// Those the mayor can still choose.
    pub fn eligible(&self) -> Vec<u8> {
        // In a duel, the loser does not win too.
        let Some(o) = self.outcome.as_ref().filter(|o| o.mayor.is_some() && self.starters > 2) else { return vec![] };
        (0..self.players.len() as u8)
            .filter(|p| !self.players[*p as usize].jail && !o.firsts.contains(p) && !o.deputies.iter().any(|d| d.p == *p && d.why != "chosen"))
            .collect()
    }
    /// The team of the new mayor: those who stood down, the best helper, and one free choice.
    pub(super) fn crown(&mut self) {
        let Some(o) = self.outcome.as_ref().filter(|o| o.kind == "player" && !o.firsts.is_empty()) else { return };
        let (mayor, firsts) = (o.firsts[0] as usize, o.firsts.clone());
        let all: Vec<u8> = (0..self.players.len() as u8).collect();
        let mut team: Vec<Deputy> = all.iter()
            .filter(|&&p| self.players[p as usize].boss.map_or(false, |b| firsts.contains(&b)))
            .map(|&p| Deputy { p, why: "joined" }).collect();
        let best = all.iter().copied()
            .filter(|&p| { let q = &self.players[p as usize]; q.press && !q.jail && q.boss.is_none() && self.owes(mayor, p as usize) >= EARN })
            .max_by_key(|&p| (self.owes(mayor, p as usize), self.players[p as usize].first));
        team.extend(best.map(|p| Deputy { p, why: "helped" }));
        let o = self.outcome.as_mut().unwrap();
        (o.mayor, o.deputies) = (Some(mayor as u8), team);
        // Unless the mayor decides otherwise: the promise, or the most useful, or the strongest.
        let list = self.eligible();
        let word = self.players[mayor].seat.filter(|p| list.contains(p));
        // A person decides alone: nobody gets in without having helped.
        let person = self.people.get(mayor) == Some(&true);
        let pick = word.or(list.into_iter().filter(|&p| !person || self.owes(mayor, p as usize) > 0).max_by_key(|&p| { let q = &self.players[p as usize]; (self.owes(mayor, p as usize), q.first.max(q.votes)) }));
        self.team_wins();
        if let Some(p) = pick {
            self.appoint(mayor, p as usize);
        }
    }
    /// The free choice of the mayor, promise or not.
    pub fn appoint(&mut self, me: usize, t: usize) {
        let ok = self.eligible().contains(&(t as u8));
        let promised = self.players[me].seat;
        let Some(o) = self.outcome.as_mut().filter(|o| ok && o.mayor == Some(me as u8)) else { return };
        o.deputies.retain(|d| d.why != "chosen");
        o.deputies.push(Deputy { p: t as u8, why: "chosen" });
        o.broken = promised.filter(|p| !o.deputies.iter().any(|d| d.p == *p));
        self.team_wins();
    }
    /// The mayor and all the deputies win.
    fn team_wins(&mut self) {
        if let Some(o) = &mut self.outcome {
            o.winners = o.firsts.iter().copied().chain(o.deputies.iter().map(|d| d.p)).collect();
        }
    }
}
