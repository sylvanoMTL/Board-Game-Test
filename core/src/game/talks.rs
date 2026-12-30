//! Before each week: a visitor, proposals between candidates, and promises to keep or not.
use super::*;

/// Chances of a visit each week, in 100: an honest gift, a shady deal, a petition.
const VISITS: [i32; 3] = [35, 30, 15];
/// The theme that the companies of each sector like. They fear the one of GIFT.
const LIKES: [u8; SECTORS] = [0, 9, 14, 4, 11, 15];
/// An agreement: votes for both, and heat for their common themes.
const AGREE: (i32, i32) = (3, 10);
/// A refusal: votes that go from the one refused to the one who refuses.
const REFUSE: i32 = 2;
/// Votes lost by whoever proposes an alliance, then makes a deal with somebody else.
const EXPOSED: i32 = 6;
/// Each week, the one who will stay pays this to the one who promised to stand down.
const SUPPORT: i32 = 2;
/// A broken promise costs this share of the votes, in percent. A kept one brings more voters.
const BROKEN: i32 = 10;
const KEPT: i32 = 15;
/// Breaking up in the open, before the day of the promise, costs less: share of the votes, in percent.
const QUIT: i32 = 5;

/// Somebody at the door. Kinds: gift, shady, petition.
#[derive(Clone, Serialize)]
pub struct Visit {
    pub kind: &'static str,
    pub d: u8, // their district
    pub theme: u8,
    pub against: Option<u8>, // the theme they do not like
    pub money: i32,
    pub votes: i32,
    pub yes: Option<bool>,
}

/// A proposal, on the desk of `to`.
#[derive(Clone, Copy)]
pub struct Letter {
    pub from: u8,
    pub to: u8,
    pub kind: Act, // Pact, Invite: now. Promise, Trust: later.
    pub yes: Option<bool>,
    pub void: &'static str, // why it was not possible any more when `to` answered
}
impl Letter {
    /// The one who stays a candidate, and the one who stands down.
    pub fn sides(&self) -> (usize, usize) {
        let (a, b) = (self.from as usize, self.to as usize);
        if matches!(self.kind, Act::Pact | Act::Promise) { (b, a) } else { (a, b) }
    }
    fn later(&self) -> bool {
        matches!(self.kind, Act::Promise | Act::Trust)
    }
}

/// `other` promised to stand down for `lead` in week `due`.
#[derive(Clone, Serialize)]
pub struct Truce {
    pub lead: u8,
    pub other: u8,
    pub due: u32,
    pub keep: Option<bool>,
}

impl Game {
    pub fn common(&self, a: usize, b: usize) -> Vec<u8> {
        self.players[a].themes.iter().copied().filter(|t| self.players[b].themes.contains(t)).collect()
    }
    /// Themes that `lead` can choose so that both share one: `other` follows.
    pub fn bridges(&self, lead: usize, other: usize) -> Vec<u8> {
        let list: Vec<u8> = self.players[lead].themes.iter().copied().filter(|&t| self.free(other, t)).collect();
        if !list.is_empty() {
            return list;
        }
        (0..THEMES as u8).filter(|t| self.active().iter().all(|&p| !self.players[p].themes.contains(t))).collect()
    }
    /// No alliance without a common theme, but one can be found. Journalists have none.
    fn close(&self, lead: usize, other: usize) -> bool {
        self.players[other].press || !self.common(lead, other).is_empty() || !self.bridges(lead, other).is_empty()
    }
    /// When promises have to be kept: at the next vote.
    pub fn due(&self) -> u32 {
        self.due_from(self.round)
    }
    pub fn due_from(&self, week: u32) -> u32 {
        self.first_vote().filter(|&v| week < v).unwrap_or(self.rounds - 1)
    }
    pub fn truce(&self, p: usize) -> Option<&Truce> {
        self.truces.iter().find(|t| t.lead as usize == p || t.other as usize == p)
    }
    /// Do these two play in the same team?
    pub fn mates(&self, a: usize, b: usize) -> bool {
        self.mode == Mode::Coop || self.mode == Mode::Teams && self.players[a].team == self.players[b].team
    }
    /// Do these two cooperate?
    pub fn friends(&self, a: usize, b: usize) -> bool {
        a == b || self.truce(a).map_or(false, |t| [t.lead, t.other].contains(&(b as u8)))
    }
    /// A district led by whoever `p` cooperates with: no campaign there, but they can build together.
    pub fn friendly(&self, p: usize, d: usize) -> bool {
        let owner = self.districts[d].owner.map(|o| o as usize);
        owner.map_or(false, |o| o != self.side(p) && self.friends(self.side(p), o))
    }
    /// Can this proposal be made, or accepted, now?
    pub fn possible(&self, l: &Letter) -> bool {
        let (lead, other) = l.sides();
        if !self.close(lead, other) {
            return false;
        }
        if l.later() {
            self.can_join(other, lead) && !self.players[other].press && self.due() > self.round && self.truce(lead).is_none() && self.truce(other).is_none()
        } else {
            self.can_join(other, lead)
        }
    }

    /// Every proposal among the orders of this week.
    pub fn asks(&self) -> Vec<Letter> {
        let list = (0..self.players.len()).flat_map(|p| {
            self.players[p].orders.iter().filter(|o| o.a.talk()).map(move |o| Letter { from: p as u8, to: o.t, kind: o.a, yes: None, void: "" })
        });
        list.collect()
    }
    /// Bots answer at once; people find the proposals before their next week.
    pub fn accept(&mut self, from: u8, to: u8) {
        if self.asks().iter().any(|l| (l.from, l.to) == (from, to)) {
            self.accepted.push((from, to));
        }
    }

    /// Both share a theme from now on: `lead` chose it. It takes an action from each.
    fn align(&mut self, lead: usize, other: usize, theme: Option<u8>, week: u32) {
        let list = self.bridges(lead, other);
        let best = list.iter().copied().max_by_key(|&t| self.debate[t as usize]);
        let Some(t) = theme.filter(|t| list.contains(t)).or(best) else { return };
        for p in [lead, other] {
            if !self.players[p].themes.contains(&t) {
                let worst = |p: usize| {
                    self.players[p].themes.iter().copied().filter(|&x| !self.tied(p, x)).min_by_key(|&x| self.debate[x as usize])
                };
                let old = self.spare(p).or(worst(p));
                let q = &mut self.players[p];
                q.themes.retain(|&x| Some(x) != old);
                q.themes.push(t);
                if q.bet == old {
                    q.bet = Some(t);
                }
            }
            self.players[p].busy = week;
            // The plan must fit again.
            let list = std::mem::take(&mut self.players[p].orders);
            self.set_orders(p, &list, true);
        }
    }

    /// The answer of `p` to the proposal of `from`. It cannot be taken back.
    pub fn reply(&mut self, p: usize, from: u8, yes: bool, theme: Option<u8>) {
        let Some(i) = self.letters.iter().position(|l| l.to as usize == p && l.from == from && l.yes.is_none()) else { return };
        let l = self.letters[i];
        if yes && !self.open(&l) {
            return;
        }
        self.letters[i].void = self.void(&l);
        self.letters[i].yes = Some(yes);
        let (lead, other) = l.sides();
        // The one who stays chooses the theme: now, or in their own window.
        let human = self.people.get(lead).copied().unwrap_or(false);
        if yes && self.lacks(lead, other) && (lead == p || !human) {
            self.align(lead, other, theme, self.round);
        }
    }
    fn lacks(&self, lead: usize, other: usize) -> bool {
        !self.players[other].press && self.common(lead, other).is_empty()
    }
    /// Possible, and not against something already accepted.
    pub fn open(&self, l: &Letter) -> bool {
        let (lead, other) = l.sides();
        let agreed: Vec<(usize, usize)> = self.letters.iter().filter(|x| x.yes == Some(true)).map(|x| x.sides()).collect();
        let promised = self.letters.iter().any(|x| x.yes == Some(true) && x.later() && l.later() && [lead, other].iter().any(|&p| x.sides().0 == p || x.sides().1 == p));
        self.possible(l) && !promised && !agreed.iter().any(|a| a.1 == other || a.1 == lead || a.0 == other)
    }
    /// Why an offer cannot be accepted any more: "withdrawn" when its author made another deal
    /// since, "taken" when `to` did, "changed" when it is nobody's fault, or "" if it still can.
    pub fn void(&self, l: &Letter) -> &'static str {
        if self.open(l) {
            return "";
        }
        // A deal with a third person.
        let bound = |p: u8, with: u8| {
            let truce = self.truce(p as usize).map_or(false, |t| t.lead != with && t.other != with);
            truce || self.players[p as usize].boss.map_or(false, |b| b != with)
                || self.letters.iter().any(|x| x.yes == Some(true) && (x.from == p && x.to != with || x.to == p && x.from != with))
        };
        if bound(l.to, l.from) { "taken" } else if bound(l.from, l.to) { "withdrawn" } else { "changed" }
    }
    /// Agreements that wait for `lead` to choose the common theme.
    pub fn to_choose(&self, lead: usize) -> Vec<usize> {
        self.letters.iter().filter(|l| l.yes == Some(true)).map(|l| l.sides()).filter(|&(a, b)| a == lead && self.lacks(a, b)).map(|x| x.1).collect()
    }
    pub fn choose(&mut self, lead: usize, other: usize, theme: u8) {
        if self.to_choose(lead).contains(&other) && self.bridges(lead, other).contains(&theme) {
            self.align(lead, other, Some(theme), self.round);
        }
    }
    /// Can `p` break up with `t`: cooperation, or a team? On the day of the promise, the answer is yes or no.
    pub fn bound(&self, p: usize, t: usize) -> bool {
        let team = |a: usize, b: usize| self.players[a].boss == Some(b as u8);
        p != t && (team(p, t) || team(t, p) || self.friends(p, t) && self.truce(p).map_or(false, |x| self.round < x.due))
    }
    /// The votes it costs: a few percent, or half of what a deputy brought.
    pub fn parting(&self, p: usize, t: usize) -> i32 {
        let (boss, other) = if self.players[p].boss == Some(t as u8) { (t, p) } else { (p, t) };
        let few = self.players[boss].votes * QUIT / 100;
        let back = if self.players[other].boss == Some(boss as u8) { self.players[other].brought / 2 } else { 0 };
        few.max(back).max(3).min((self.players[boss].votes - 1).max(0))
    }
    /// It costs votes and belief, and the other one has a reason for revenge.
    pub(super) fn part(&mut self, p: usize, t: usize) {
        if !self.bound(p, t) {
            return;
        }
        self.truces.retain(|x| ![x.lead, x.other].contains(&(p as u8)) || ![x.lead, x.other].contains(&(t as u8)));
        let lost = self.parting(p, t);
        let loser = if self.players[p].boss == Some(t as u8) { t } else { p };
        self.players[loser].votes -= lost;
        for (a, b) in [(p, t), (t, p)] {
            if self.players[a].boss == Some(b as u8) {
                // Their voters wait for a new advice.
                (self.players[a].boss, self.players[a].endorsed, self.players[a].idea, self.players[a].pool) = (None, None, None, lost);
            }
        }
        self.believe(p, -BLOW_WORD);
        self.provoke(p, t);
        self.say("quit", Some(p), Some(t), lost);
    }
    /// Nobody cooperates with somebody who is out; the free seat is for somebody who is.
    pub(super) fn tidy(&mut self) {
        for t in std::mem::take(&mut self.truces) {
            let (lead, other) = (t.lead as usize, t.other as usize);
            if self.players[lead].press || self.players[other].press {
                let (out, stays) = if self.players[lead].press { (lead, other) } else { (other, lead) };
                self.say("truce_out", Some(out), Some(stays), 0);
            } else {
                self.truces.push(t);
            }
        }
        let free: Vec<bool> = self.players.iter().map(|q| q.press && !q.jail && q.boss.is_none()).collect();
        for q in &mut self.players {
            q.seat = q.seat.filter(|&s| !q.press && free[s as usize]);
        }
    }
    /// Before the new week: offers that nobody can accept any more disappear, above all when somebody is out.
    /// Only a candidate who made another deal in the meantime has to face it.
    pub(super) fn sort_letters(&mut self) {
        let out = |p: u8| self.players[p as usize].press;
        let gone = |l: &Letter| l.yes.is_none() && match self.void(l) { "" => false, "changed" => true, _ => out(l.from) || out(l.to) };
        let kept = self.letters.iter().filter(|l| !gone(l)).copied().collect();
        self.letters = kept;
    }
    /// Will `p` keep the promise?
    pub fn keep(&mut self, p: usize, yes: bool) {
        let now = self.round;
        self.truces.iter_mut().filter(|t| t.other as usize == p && t.due == now).for_each(|t| t.keep = Some(yes));
    }

    /// Both agree.
    fn seal(&mut self, l: &Letter) {
        if !self.possible(l) {
            self.say("talk_void", Some(l.from as usize), Some(l.to as usize), 0);
            return;
        }
        let (lead, other) = l.sides();
        if self.lacks(lead, other) {
            self.align(lead, other, None, self.round + 1);
        }
        for p in [lead, other] {
            self.players[p].votes += if self.players[p].press { 0 } else { AGREE.0 + 2 * self.has(p, VINEYARD) as i32 };
        }
        for t in self.common(lead, other) {
            self.aim[t as usize] += AGREE.1;
        }
        if l.later() {
            let due = self.due();
            self.help(lead, other);
            self.help(other, lead);
            self.truces.push(Truce { lead: lead as u8, other: other as u8, due, keep: None });
            self.say("truce", Some(other), Some(lead), due as i32);
        } else {
            self.join(other, lead, 0);
        }
    }
    fn refuse(&mut self, l: &Letter) {
        let (a, b) = (l.from as usize, l.to as usize);
        match l.void {
            "changed" => return,
            // Two offers at the same time: everybody hears about it, and their word counts less.
            "withdrawn" => {
                let lost = EXPOSED.min(self.players[a].votes.max(0));
                self.players[a].votes -= lost;
                self.players[b].votes += if self.players[b].press { 0 } else { REFUSE };
                self.players[a].fickle += 1;
                self.believe(a, -BLOW_WORD);
                if let Some(t) = self.players[a].themes.iter().copied().max_by_key(|&t| self.debate[t as usize]) {
                    self.lose_faith(a, t, DOUBT, "fickle".into());
                }
                self.say("exposed", Some(a), Some(b), lost);
                return;
            }
            _ => {}
        }
        let lost = if self.players[a].press || self.players[b].press { 0 } else { REFUSE.min(self.players[a].votes.max(0)) };
        self.players[a].votes -= lost;
        self.players[b].votes += lost;
        self.say(match l.kind { Act::Pact => "pact_no", Act::Invite => "invite_no", _ => "truce_no" }, Some(a), Some(b), lost);
    }

    /// Everything agreed or refused this week.
    /// Nobody stands down for somebody who goes to jail, nor the other way round.
    pub(super) fn talks(&mut self, jailed: &[usize]) {
        let yes = std::mem::take(&mut self.accepted);
        let cell = |a: u8, b: u8| jailed.contains(&(a as usize)) || jailed.contains(&(b as usize));
        for l in std::mem::take(&mut self.letters) {
            if cell(l.from, l.to) {
                self.say("talk_void", Some(l.from as usize), Some(l.to as usize), 0);
            } else if l.yes == Some(true) { self.seal(&l) } else { self.refuse(&l) }
        }
        // In any order: the first ones around the table have no advantage.
        let mut list = self.asks();
        self.rng.shuffle(&mut list);
        for (i, l) in list.iter().enumerate() {
            let same = |x: &Letter| (x.from, x.to) == (l.to, l.from) && x.sides() == l.sides() && x.later() == l.later();
            // Both proposed the same thing: once is enough.
            if list[..i].iter().any(same) {
                continue;
            }
            if cell(l.from, l.to) {
                self.say("talk_void", Some(l.from as usize), Some(l.to as usize), 0);
                continue;
            }
            let person = |p: usize| self.people.get(p).copied().unwrap_or(false);
            let agreed = yes.contains(&(l.from, l.to)) || list.iter().any(same);
            let (lead, other) = l.sides();
            // Two offers of bots at a time are enough for one person.
            if !agreed && !person(l.from as usize) && person(l.to as usize) && self.letters.iter().filter(|x| x.to == l.to && !person(x.from as usize)).count() > 1 {
                continue;
            }
            if self.round < self.rounds && (person(l.to as usize) && !agreed || agreed && person(lead) && self.lacks(lead, other)) {
                self.letters.push(Letter { yes: agreed.then_some(true), ..*l });
            } else if agreed {
                self.seal(l);
            } else {
                self.refuse(l);
            }
        }
        self.book("talks");
        for t in std::mem::take(&mut self.truces) {
            let (lead, other) = (t.lead as usize, t.other as usize);
            if self.players[lead].press || self.players[other].press {
                continue;
            }
            if cell(t.lead, t.other) {
                self.truces.push(t); // it ends with the week
            } else if self.round < t.due {
                // Each common theme helps both.
                let n = self.common(lead, other).len() as i32;
                let pay = SUPPORT.min(self.players[lead].money.max(0));
                (self.players[lead].votes, self.players[lead].money) = (self.players[lead].votes + n, self.players[lead].money - pay);
                (self.players[other].votes, self.players[other].money) = (self.players[other].votes + n, self.players[other].money + pay);
                self.truces.push(t);
            } else if !self.can_join(other, lead) {
                self.say("truce_end", Some(other), Some(lead), 0);
            } else if t.keep == Some(true) {
                self.join(other, lead, KEPT);
            } else {
                let loss = (self.players[other].votes * BROKEN / 100).max(3);
                self.players[other].votes -= loss;
                for x in self.common(lead, other) {
                    self.lose_faith(other, x, DOUBT, "broke".into());
                }
                self.say("broke", Some(other), Some(lead), loss);
                self.believe(other, -BLOW_WORD);
            }
        }
        self.book("truce");
    }

    /// Who comes to see each candidate before the new week.
    pub(super) fn visits(&mut self) {
        self.players.iter_mut().for_each(|q| q.visit = None);
        for p in self.active() {
            let mut roll = self.rng.below(100) as i32;
            let kind = VISITS.iter().position(|&n| { roll -= n; roll < 0 });
            let d = self.rng.below(self.districts.len());
            let (s, level) = (self.districts[d].sector as usize, self.districts[d].level as i32);
            let extra = 3 * self.has(p, AIRPORT) as i32;
            let own = self.players[p].themes.get(self.rng.below(HOLD)).copied();
            self.players[p].visit = match (kind, own) {
                (Some(0), _) => Some(Visit { kind: "gift", d: d as u8, theme: LIKES[s], against: Some(GIFT[s]), money: 4 + 2 * level + extra, votes: 0, yes: None }),
                (Some(1), _) => Some(Visit { kind: "shady", d: d as u8, theme: LIKES[s], against: Some(GIFT[s]), money: 12 + 3 * level + extra, votes: 0, yes: None }),
                (Some(2), Some(t)) => Some(Visit { kind: "petition", d: d as u8, theme: t, against: None, money: -4, votes: 3, yes: None }),
                _ => None,
            };
        }
    }
    /// Yes or no to the visitor, once: money and effects come at once.
    pub fn receive_visit(&mut self, p: usize, yes: bool) {
        let spent: i32 = self.players[p].orders.iter().map(|o| self.price(p, *o)).sum();
        let q = &mut self.players[p];
        let Some(v) = q.visit.as_mut().filter(|v| v.yes.is_none()) else { return };
        if yes && q.money - spent + v.money.min(0) < 0 {
            return;
        }
        v.yes = Some(yes);
        if !yes {
            return;
        }
        let v = v.clone();
        q.money += v.money;
        q.votes += v.votes;
        self.early.push((p, "visit", v.votes, v.money));
        self.aim[v.theme as usize] += 12;
        if let Some(t) = v.against {
            match v.kind {
                // Honest money is public.
                "gift" if self.players[p].themes.contains(&t) => self.lose_faith(p, t, DOUBT, "big_gift".into()),
                "shady" => {
                    self.aim[t as usize] -= 12;
                    self.stash(p, "visit", traces(v.money));
                }
                _ => {}
            }
        }
    }

    /// What `me` has to settle before the week.
    pub fn desk(&self, me: usize) -> serde_json::Value {
        let letters: Vec<_> = self.letters.iter().filter(|l| l.to as usize == me && l.yes.is_none()).map(|l| {
            let (lead, other) = l.sides();
            let (rate, votes) = self.transfer(other, lead);
            json!({"p": l.from, "kind": l.kind, "lead": lead == me, "rate": rate, "votes": votes, "money": self.players[l.from as usize].money / 2,
                "common": self.common(lead, other), "bridges": if self.lacks(lead, other) { self.bridges(lead, other) } else { vec![] }, "void": self.void(l)})
        }).collect();
        let choose: Vec<_> = self.to_choose(me).into_iter().map(|p| json!({"p": p, "bridges": self.bridges(me, p)})).collect();
        json!({"letters": letters, "choose": choose, "visit": self.players[me].visit, "visit_sin": self.players[me].visit.as_ref().map(|v| traces(v.money)), "truce": self.truce(me),
            "due": self.due(), "agree": AGREE.0, "refuse": REFUSE, "exposed": EXPOSED, "support": SUPPORT, "broken": BROKEN, "word": BLOW_WORD})
    }
}
