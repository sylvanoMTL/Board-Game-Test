//! The rules of one table. Everyone plans in secret at the same time,
//! then `resolve` plays all the orders together.
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const CORP: u8 = 255; // Meridian, the automatic rival
pub const ORDERS: usize = 3; // actions per round for a politician
pub const PRESS_ORDERS: usize = 2; // actions per round for the press
pub const COMEBACK: i32 = 5; // credibility needed to run again
pub const RESIGN_AT: i32 = 3; // secrets that end a career when exposed
pub const MAX_CITY: i32 = 10;
const AGENDA_BONUS: i32 = 6;

// Sectors
pub const BUSINESS: u8 = 0;
pub const HOUSING: u8 = 1;
pub const MEDIA: u8 = 2;
pub const WORKS: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    // on a district
    Campaign,
    Build,
    Block,
    // on a person
    Probe,
    Pact,
    // on yourself or the city
    Fund,
    Deal,
    Clean,
    Serve,
    Export,
    // press only
    Check,
    Endorse,
    Spotlight,
    Twist,
    Comeback,
}

const ALL_ACTS: [Act; 15] = [
    Act::Campaign, Act::Build, Act::Block, Act::Probe, Act::Pact, Act::Fund, Act::Deal, Act::Clean,
    Act::Serve, Act::Export, Act::Check, Act::Endorse, Act::Spotlight, Act::Twist, Act::Comeback,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Order {
    pub a: Act,
    #[serde(default)]
    pub t: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Rivals,
    Teams,
    Coop,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    // crises: the city needs help this round
    Flood,
    Strike,
    Hospital,
    Blackout,
    // news: a rule changes this round
    Polls,
    Grants,
    Audit,
    Boom,
    Festival,
    Baby,
    Leaks,
    Donors,
}
use Event::*;
const CRISES: [Event; 4] = [Flood, Strike, Hospital, Blackout];
const NEWS: [Event; 8] = [Polls, Grants, Audit, Boom, Festival, Baby, Leaks, Donors];

impl Event {
    /// Sector damaged when the crisis is not solved.
    pub fn crisis(self) -> Option<u8> {
        match self {
            Flood => Some(HOUSING),
            Strike => Some(BUSINESS),
            Hospital => Some(WORKS),
            Blackout => Some(MEDIA),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct Player {
    pub name: String,
    pub look: u32,
    pub votes: i32,
    pub money: i32,
    pub secrets: i32,
    pub agenda: u8,
    pub team: u8,
    pub press: bool,
    pub cred: i32,
    pub endorsed: Option<u8>,
    pub served: i32,
    pub pacts: i32,
    pub built: i32,
    pub last_pact: Option<u8>,
    pub orders: Vec<Order>,
}

#[derive(Clone, Serialize)]
pub struct District {
    pub sector: u8,
    pub level: u8,
    pub inf: Vec<i32>, // influence of each player
    pub corp: i32,     // influence of Meridian
    pub owner: Option<u8>,
}

/// One line of the round report. The client owns the words (EN/FR).
#[derive(Clone, Serialize, Debug)]
pub struct Line {
    pub k: &'static str,
    pub p: Option<u8>,
    pub t: Option<u8>,
    pub n: i32,
}

/// Something that spills over to the neighbour table.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ripple {
    Trouble, // their next crisis is harder
    Relief,  // their city gets healthier
    Scandal, // investigations are free there next round
}

#[derive(Clone, Serialize)]
pub struct Outcome {
    pub kind: &'static str, // player, team, coop, corp, collapse
    pub winners: Vec<u8>,
    pub rows: Vec<Row>,
}
#[derive(Clone, Serialize)]
pub struct Row {
    pub p: u8,
    pub votes: i32,
    pub agenda: i32,
    pub savings: i32,
    pub secrets: i32,
    pub total: i32,
}

#[derive(Clone)]
pub struct Game {
    pub mode: Mode,
    pub round: u32,
    pub rounds: u32,
    pub city: i32,
    pub players: Vec<Player>,
    pub districts: Vec<District>,
    pub corp_votes: i32,
    pub corp_targets: Vec<u8>, // announced one round ahead
    pub deck: Vec<Event>,      // deck[round-1] is the current event
    pub extra_need: i32,       // trouble sent by another table
    pub free_probe: bool,
    pub rumour: i32, // shady deals made last round, anonymous
    pub log: Vec<Line>,
    pub ripples: Vec<Ripple>, // to send, emptied by the hub
    pub inbox: Vec<Ripple>,   // received, applied at the end of the round
    pub outcome: Option<Outcome>,
    pub rng: Rng,
}

impl Game {
    pub fn new(names: &[(String, u32)], mode: Mode, rounds: u32, seed: u64) -> Game {
        let mut rng = Rng(seed);
        let n = names.len();
        let mut agendas: Vec<u8> = (0..8).collect();
        rng.shuffle(&mut agendas);
        let players = names
            .iter()
            .enumerate()
            .map(|(i, (name, look))| Player {
                name: name.clone(),
                look: *look,
                votes: 5,
                money: 10,
                secrets: 0,
                agenda: agendas[i % 8],
                team: (i % 2) as u8,
                press: false,
                cred: 0,
                endorsed: None,
                served: 0,
                pacts: 0,
                built: 0,
                last_pact: None,
                orders: vec![],
            })
            .collect();
        // 12 districts, 16 for the bigger tables
        let columns = if n <= 4 { 3 } else { 4 };
        let districts = (0..columns * 4)
            .map(|i| District {
                sector: (i / columns) as u8,
                level: 0,
                inf: vec![0; n],
                corp: 0,
                owner: None,
            })
            .collect();
        // Each pair of rounds holds one crisis and one news, in random order.
        let (mut c, mut w) = (CRISES.to_vec(), NEWS.to_vec());
        rng.shuffle(&mut c);
        rng.shuffle(&mut w);
        let mut deck = vec![];
        for i in 0..(rounds as usize + 1) / 2 {
            let pair = [w[i % w.len()], c[i % c.len()]];
            let flip = i > 0 && rng.below(2) == 1;
            deck.push(pair[flip as usize]);
            deck.push(pair[!flip as usize]);
        }
        let mut g = Game {
            mode,
            round: 1,
            rounds,
            city: 8,
            players,
            districts,
            corp_votes: 5,
            corp_targets: vec![],
            deck,
            extra_need: 0,
            free_probe: false,
            rumour: 0,
            log: vec![],
            ripples: vec![],
            inbox: vec![],
            outcome: None,
            rng,
        };
        g.aim_corp();
        g
    }

    /// A latecomer joins as a journalist.
    pub fn add_press(&mut self, name: String, look: u32) -> usize {
        let mut p = self.players[0].clone();
        p = Player {
            name, look, votes: 0, money: 0, secrets: 0, press: true, cred: 0, endorsed: None,
            served: 0, pacts: 0, built: 0, last_pact: None, orders: vec![], agenda: p.agenda, team: 2,
        };
        self.players.push(p);
        self.districts.iter_mut().for_each(|d| d.inf.push(0));
        self.players.len() - 1
    }

    pub fn active(&self) -> Vec<usize> {
        (0..self.players.len()).filter(|&i| !self.players[i].press).collect()
    }
    pub fn event(&self) -> Event {
        self.deck[(self.round - 1) as usize]
    }
    pub fn next_event(&self) -> Option<Event> {
        if self.round < self.rounds { self.deck.get(self.round as usize).copied() } else { None }
    }
    pub fn owned(&self, p: u8, sector: Option<u8>) -> i32 {
        self.districts.iter().filter(|d| d.owner == Some(p) && sector.map_or(true, |s| d.sector == s)).count() as i32
    }
    /// Effort the city needs to get through the crisis.
    pub fn need(&self) -> i32 {
        if self.event().crisis().is_none() {
            return 0;
        }
        let n = self.active().len().max(1) as i32;
        (n * 13 + 9) / 10 + 1 + self.extra_need
    }

    pub fn cost(&self, o: Order) -> i32 {
        match o.a {
            Act::Campaign | Act::Block => 2,
            Act::Build => {
                let level = self.districts.get(o.t as usize).map_or(0, |d| d.level as i32);
                let grant = if self.event() == Grants { 2 } else { 0 };
                4 + 2 * level - grant
            }
            Act::Probe => if self.free_probe || self.event() == Leaks { 0 } else { 2 },
            Act::Serve | Act::Export => 3,
            _ => 0,
        }
    }

    /// Can player `p` add order `o` to `list`?
    pub fn allowed(&self, p: usize, list: &[Order], o: Order, linked: bool) -> bool {
        let me = &self.players[p];
        let t = o.t as usize;
        let person = t < self.players.len() && t != p && !self.players[t].press;
        let district = t < self.districts.len();
        let same = list.iter().filter(|x| **x == o).count();
        let twice = list.iter().any(|x| x.a == o.a);
        if list.len() >= if me.press { PRESS_ORDERS } else { ORDERS } {
            return false;
        }
        if list.iter().map(|x| self.cost(*x)).sum::<i32>() + self.cost(o) > me.money {
            return false;
        }
        let press_act = matches!(o.a, Act::Check | Act::Endorse | Act::Spotlight | Act::Twist | Act::Comeback);
        if press_act != me.press {
            return false;
        }
        match o.a {
            Act::Campaign => district,
            Act::Build => {
                // You lead it, or you campaign there first and hope to.
                let mine = district && (self.districts[t].owner == Some(p as u8) || list.contains(&Order { a: Act::Campaign, t: o.t }));
                mine && same == 0 && self.districts[t].level < 3
            }
            Act::Block => district && same == 0,
            Act::Probe => {
                let mate = self.mode == Mode::Teams && person && self.players[t].team == me.team;
                person && same == 0 && self.mode != Mode::Coop && !mate
            }
            Act::Pact => person && !twice && me.last_pact != Some(o.t),
            Act::Clean | Act::Twist | Act::Export => !twice && (o.a != Act::Export || linked),
            Act::Check => person && same == 0 && self.mode != Mode::Coop,
            Act::Endorse => person && !twice,
            Act::Spotlight => district && same == 0,
            Act::Comeback => !twice && me.cred >= COMEBACK,
            Act::Fund | Act::Deal | Act::Serve => true,
        }
    }

    /// Keep only the legal orders, in the sequence given.
    pub fn set_orders(&mut self, p: usize, wanted: &[Order], linked: bool) {
        let mut ok = vec![];
        for o in wanted.iter().take(ORDERS) {
            if self.allowed(p, &ok, *o, linked) {
                ok.push(*o);
            }
        }
        self.players[p].orders = ok;
    }

    fn say(&mut self, k: &'static str, p: Option<usize>, t: Option<usize>, n: i32) {
        let u = |x: usize| x.min(255) as u8;
        self.log.push(Line { k, p: p.map(u), t: t.map(u), n });
    }

    fn aim_corp(&mut self) {
        let n = self.active().len();
        let count = match self.mode {
            Mode::Coop => 1 + (n + 1) / 2,
            _ => 1 + (n + 1) / 3,
        };
        // Prefer the districts that are weakly held.
        let mut list: Vec<(i32, u8)> = (0..self.districts.len())
            .map(|i| {
                let d = &self.districts[i];
                let top = d.inf.iter().max().copied().unwrap_or(0);
                let mine = (d.owner == Some(CORP)) as i32 * 4;
                (top + mine - d.level as i32 + self.rng.below(5) as i32, i as u8)
            })
            .collect();
        list.sort();
        self.corp_targets = list.iter().take(count).map(|x| x.1).collect();
    }

    /// Play every order of the round at the same time.
    pub fn resolve(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        self.log.clear();
        let event = self.event();
        let need = self.need();
        let was_press: Vec<bool> = self.players.iter().map(|p| p.press).collect();
        let all: Vec<(usize, Order)> =
            (0..self.players.len()).flat_map(|p| self.players[p].orders.iter().map(move |o| (p, *o))).collect();
        for (p, o) in &all {
            let c = self.cost(*o);
            self.players[*p].money -= c;
        }
        let with = |a: Act| all.iter().filter(move |x| x.1.a == a).map(|x| (x.0, x.1.t as usize)).collect::<Vec<_>>();

        // 1. Blocks stop everybody else in that district.
        let blocks = with(Act::Block);
        let stopped = |p: usize, d: usize| blocks.iter().any(|b| b.1 == d && b.0 != p);
        let targets = std::mem::take(&mut self.corp_targets);
        for &(p, d) in &blocks {
            let hits = all.iter().filter(|(q, o)| *q != p && o.t as usize == d && matches!(o.a, Act::Campaign | Act::Build)).count()
                + targets.contains(&(d as u8)) as usize;
            if hits > 0 {
                self.players[p].votes += 1;
                self.say("block_ok", Some(p), Some(d), hits as i32);
            } else {
                self.say("block_no", Some(p), Some(d), 0);
            }
        }

        // 2. Campaigns, Meridian included.
        let push = if event == Polls { 3 } else { 2 };
        for (p, d) in with(Act::Campaign) {
            if !stopped(p, d) {
                let i = &mut self.districts[d].inf[p];
                *i = (*i + push).min(9);
                self.say("campaign", Some(p), Some(d), push);
            }
        }
        for &d in &targets {
            let d = d as usize;
            if !blocks.iter().any(|b| b.1 == d) {
                let force = 2;
                self.districts[d].corp = (self.districts[d].corp + force).min(9);
                self.say("corp", None, Some(d), force);
            }
        }
        self.update_owners();

        // 3. Building needs the lead in the district.
        for (p, d) in with(Act::Build) {
            let o = Order { a: Act::Build, t: d as u8 };
            if stopped(p, d) || self.districts[d].owner != Some(p as u8) {
                self.players[p].money += self.cost(o);
                self.say("build_no", Some(p), Some(d), 0);
            } else {
                self.districts[d].level += 1;
                self.players[p].built += 1;
                let l = self.districts[d].level as i32;
                self.say("build", Some(p), Some(d), l);
            }
        }

        // 4. Money, clean or not.
        let fund = if event == Donors { 6 } else { 4 };
        for (p, _) in with(Act::Fund) {
            self.players[p].money += fund;
        }
        let deals = with(Act::Deal);
        for (p, _) in &deals {
            self.players[*p].money += 8;
            self.players[*p].secrets += 1;
        }
        self.rumour = deals.len() as i32;
        if self.rumour > 0 {
            self.say("rumour", None, None, self.rumour);
        }

        // 5. Coming clean protects you this round.
        let mut shield = vec![false; self.players.len()];
        for (p, _) in with(Act::Clean) {
            shield[p] = true;
            self.players[p].secrets = (self.players[p].secrets - 2).max(0);
            self.players[p].votes += 1;
            self.say("clean", Some(p), None, 0);
        }

        // 6. Investigations, by rivals, by the press, or by the auditors.
        let pacts = with(Act::Pact);
        let secrets: Vec<i32> = self.players.iter().map(|p| p.secrets).collect();
        let mut exposed = vec![0; self.players.len()];
        for (p, t) in with(Act::Probe) {
            if shield[t] {
                self.players[p].votes -= 2;
                self.players[t].votes += 2;
                self.say("probe_shield", Some(p), Some(t), 2);
            } else if secrets[t] > 0 {
                let betrayal = pacts.contains(&(t, p)) as i32 * 2;
                let gain = secrets[t] + 1;
                exposed[t] = exposed[t].max(secrets[t] * 2 + self.owned(p as u8, Some(MEDIA)).min(3) + betrayal);
                self.players[p].votes += gain;
                self.say(if betrayal > 0 { "probe_betray" } else { "probe_ok" }, Some(p), Some(t), gain);
            } else {
                self.players[p].votes -= 1;
                self.say("probe_no", Some(p), Some(t), 1);
            }
        }
        for (p, t) in with(Act::Check) {
            if !shield[t] && secrets[t] > 0 {
                exposed[t] = exposed[t].max(secrets[t] * 2);
                self.players[p].cred += 2;
                self.say("check_ok", Some(p), Some(t), 2);
            } else {
                self.say("check_no", Some(p), Some(t), 0);
            }
        }
        if event == Audit {
            for p in 0..self.players.len() {
                if !shield[p] && secrets[p] > 0 {
                    exposed[p] = exposed[p].max(secrets[p] * 2);
                }
            }
        }
        let mut fallen = vec![];
        for p in 0..self.players.len() {
            if exposed[p] > 0 {
                self.players[p].votes -= exposed[p];
                self.players[p].secrets = 0;
                self.say("scandal", Some(p), None, exposed[p]);
                if secrets[p] >= RESIGN_AT {
                    fallen.push(p);
                }
            }
        }

        // 7. Pacts pay only when both sides chose each other.
        for p in &mut self.players {
            p.last_pact = None;
        }
        for &(p, t) in &pacts {
            if pacts.contains(&(t, p)) {
                self.players[p].votes += 2;
                self.players[p].money += 2;
                self.players[p].pacts += 1;
                self.players[p].last_pact = Some(t as u8);
                if p < t {
                    self.say("pact", Some(p), Some(t), 2);
                }
            } else {
                self.say("pact_no", Some(p), Some(t), 0);
            }
        }

        // 8. Serving the city, and the crisis if there is one.
        let serves = with(Act::Serve);
        let effort: i32 = serves.iter().map(|(p, _)| 2 + self.owned(*p as u8, Some(WORKS)).min(2)).sum();
        for (p, _) in &serves {
            self.players[*p].served += 1;
        }
        if let Some(sector) = event.crisis() {
            let solved = effort >= need;
            for (p, _) in &serves {
                self.players[*p].votes += if solved { 3 } else { 1 };
            }
            if solved {
                self.city += 1;
                self.say("crisis_ok", None, None, effort);
                self.ripples.push(Ripple::Relief);
            } else {
                self.city -= 3;
                for p in self.active() {
                    self.players[p].votes -= 1;
                }
                for d in self.districts.iter_mut().filter(|d| d.sector == sector) {
                    d.level = d.level.saturating_sub(1);
                }
                self.say("crisis_no", None, None, effort);
            }
            self.extra_need = 0;
        } else if !serves.is_empty() {
            for (p, _) in &serves {
                self.players[*p].votes += 1;
            }
            self.city += 1;
            self.say("serve", None, None, serves.len() as i32);
        }
        for (p, _) in with(Act::Export) {
            self.players[p].votes += 2;
            self.ripples.push(Ripple::Trouble);
            self.say("export", Some(p), None, 2);
        }

        // 9. The press.
        let mut lit = vec![1; self.districts.len()];
        for (p, d) in with(Act::Spotlight) {
            lit[d] = 2;
            self.players[p].cred += 1;
            self.say("spotlight", Some(p), Some(d), 0);
        }
        for (p, t) in with(Act::Endorse) {
            self.players[t].votes += 1;
            self.players[p].cred += 1;
            self.players[p].endorsed = Some(t as u8);
            self.say("endorse", Some(p), Some(t), 1);
        }
        for (p, _) in with(Act::Twist) {
            self.players[p].cred += 1;
            let r = self.round as usize;
            if r < self.rounds as usize {
                let pool = if self.deck[r].crisis().is_some() { CRISES.to_vec() } else { NEWS.to_vec() };
                let other: Vec<Event> = pool.into_iter().filter(|e| *e != self.deck[r]).collect();
                self.deck[r] = other[self.rng.below(other.len())];
                self.say("twist", Some(p), None, 0);
            }
        }

        // 10. Districts pay their leader.
        for i in 0..self.districts.len() {
            let (s, l, owner) = (self.districts[i].sector, self.districts[i].level as i32, self.districts[i].owner);
            let (mut money, mut votes) = match s {
                BUSINESS => (2 + 2 * l, 0),
                HOUSING => (0, 1 + l),
                _ => (1, l),
            };
            if event == Boom && s == BUSINESS || event == Baby && s == HOUSING {
                money *= 2;
                votes *= 2;
            }
            if event == Festival && s == MEDIA {
                votes += 2;
            }
            match owner {
                Some(CORP) => self.corp_votes += 1 + l,
                Some(p) => {
                    self.players[p as usize].money += money * lit[i];
                    self.players[p as usize].votes += votes * lit[i];
                }
                None => {}
            }
        }
        for s in 0..4u8 {
            let size = self.districts.len() as i32 / 4;
            for p in self.active() {
                if self.owned(p as u8, Some(s)) == size {
                    self.players[p].votes += 3;
                    self.say("sector", Some(p), Some(s as usize), 3);
                }
            }
        }
        if self.owned(CORP, None) * 3 >= self.districts.len() as i32 {
            self.city -= 1;
            self.say("corp_grip", None, None, 1);
        }

        // Voters forget: strong positions fade unless they are maintained.
        for d in &mut self.districts {
            for i in d.inf.iter_mut().chain(std::iter::once(&mut d.corp)) {
                if *i > 3 {
                    *i -= 1;
                }
            }
        }

        // 11. Falls and comebacks: nobody leaves the table.
        for p in self.active() {
            if self.players[p].votes <= 0 && !fallen.contains(&p) {
                fallen.push(p);
            }
        }
        for &p in &fallen {
            let q = &mut self.players[p];
            q.press = true;
            q.votes = 0;
            q.cred = 0;
            q.endorsed = None;
            q.money = 0;
            for d in &mut self.districts {
                d.inf[p] /= 2;
                if d.owner == Some(p as u8) {
                    d.owner = None;
                }
            }
            self.ripples.push(Ripple::Scandal);
            self.say("resign", Some(p), None, 0);
        }
        let active = self.active();
        let mean = active.iter().map(|&p| self.players[p].votes).sum::<i32>() / active.len().max(1) as i32;
        for (p, _) in with(Act::Comeback) {
            let q = &mut self.players[p];
            q.press = false;
            q.votes = (mean * 7 / 10).max(5);
            q.money = 10;
            q.cred = 0;
            if q.team > 1 {
                q.team = (p % 2) as u8;
            }
            let v = q.votes;
            self.say("comeback", Some(p), None, v);
        }

        // 12. Allowance, with a hand for whoever is last.
        let active = self.active();
        for &p in &active {
            if !was_press[p] {
                self.players[p].money += 3;
            }
        }
        if let Some(&last) = active.iter().min_by_key(|&&p| self.players[p].votes) {
            self.players[last].money += 2;
        }

        self.city = self.city.min(MAX_CITY);
        self.free_probe = false;
        for p in &mut self.players {
            p.orders.clear();
        }
        if self.city <= 0 || self.round >= self.rounds {
            self.finish();
        } else {
            self.round += 1;
            self.aim_corp();
            for r in std::mem::take(&mut self.inbox) {
                self.receive(r);
            }
        }
    }

    /// Strongest influence leads; on a tie the current leader stays.
    fn update_owners(&mut self) {
        for d in &mut self.districts {
            let top = d.inf.iter().copied().max().unwrap_or(0).max(d.corp);
            if top == 0 {
                continue;
            }
            let mut best: Vec<u8> = (0..d.inf.len()).filter(|&p| d.inf[p] == top).map(|p| p as u8).collect();
            if d.corp == top {
                best.push(CORP);
            }
            if best.len() == 1 {
                d.owner = Some(best[0]);
            } else if !d.owner.map_or(false, |o| best.contains(&o)) {
                d.owner = None;
            }
        }
    }

    /// Progress and goal of the secret ambition of player `p`.
    pub fn agenda(&self, p: usize) -> (i32, i32) {
        let q = &self.players[p];
        match q.agenda {
            s @ 0..=3 => (self.owned(p as u8, Some(s)), 2),
            4 => (q.served, 4),
            5 => (q.pacts, 3),
            6 => (q.built, 4),
            _ => (self.owned(p as u8, None), 4),
        }
    }

    fn finish(&mut self) {
        let mut rows: Vec<Row> = self
            .active()
            .into_iter()
            .map(|p| {
                let q = &self.players[p];
                let (now, goal) = self.agenda(p);
                let agenda = if now >= goal { AGENDA_BONUS } else { 0 };
                let (savings, secrets) = (q.money / 5, -2 * q.secrets);
                Row { p: p as u8, votes: q.votes, agenda, savings, secrets, total: q.votes + agenda + savings + secrets }
            })
            .collect();
        rows.sort_by_key(|r| (-r.total, r.p));
        let best = rows.first().map_or(0, |r| r.total);
        let mean = |v: Vec<i32>| if v.is_empty() { 0 } else { v.iter().sum::<i32>() / v.len() as i32 };
        let corp = self.corp_votes;
        let (kind, winners) = if self.city <= 0 {
            // The city is bankrupt: whoever served it most is put in charge.
            let top = self.active().iter().map(|&p| self.players[p].served).max().unwrap_or(0);
            if self.mode == Mode::Coop || top == 0 {
                ("collapse", vec![])
            } else {
                ("collapse", rows.iter().filter(|r| self.players[r.p as usize].served == top).map(|r| r.p).take(1).collect())
            }
        } else if self.mode == Mode::Coop {
            let ours = mean(rows.iter().map(|r| r.total).collect());
            if ours > corp { ("coop", (0..self.players.len() as u8).collect()) } else { ("corp", vec![]) }
        } else if corp > best {
            ("corp", vec![])
        } else if self.mode == Mode::Teams {
            let of = |t: u8| mean(rows.iter().filter(|r| self.players[r.p as usize].team == t).map(|r| r.total).collect());
            let t = (of(1) > of(0)) as u8;
            ("team", (0..self.players.len() as u8).filter(|&p| self.players[p as usize].team == t).collect())
        } else {
            // A journalist who backed the winner shares the victory.
            let first: Vec<u8> = rows.iter().filter(|r| r.total == best).map(|r| r.p).collect();
            let mut w = first.clone();
            for (i, q) in self.players.iter().enumerate() {
                if q.press && q.endorsed.map_or(false, |e| first.contains(&e)) {
                    w.push(i as u8);
                }
            }
            ("player", w)
        };
        self.outcome = Some(Outcome { kind, winners, rows });
    }

    fn receive(&mut self, r: Ripple) {
        match r {
            Ripple::Trouble => {
                self.extra_need = (self.extra_need + 2).min(4);
                self.say("from_trouble", None, None, 2);
            }
            Ripple::Relief => {
                self.city = (self.city + 1).min(MAX_CITY);
                self.say("from_relief", None, None, 1);
            }
            Ripple::Scandal => {
                self.free_probe = true;
                self.say("from_scandal", None, None, 0);
            }
        }
    }

    /// What player `me` is allowed to see.
    pub fn view(&self, me: usize, linked: bool) -> Value {
        let over = self.outcome.is_some();
        let players: Vec<Value> = self
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let mut v = json!({
                    "name": p.name, "look": p.look, "votes": p.votes, "press": p.press,
                    "team": if self.mode == Mode::Teams { Some(p.team) } else { None },
                    "led": self.owned(i as u8, None),
                });
                if i == me || over {
                    let (now, goal) = self.agenda(i);
                    v["money"] = p.money.into();
                    v["secrets"] = p.secrets.into();
                    v["cred"] = p.cred.into();
                    v["agenda"] = json!([p.agenda, now, goal]);
                    v["last_pact"] = json!(p.last_pact);
                }
                v
            })
            .collect();
        // Everything the page needs to show the possible moves, so it holds no rules.
        let orders = &self.players[me].orders;
        let mut can = vec![];
        for a in ALL_ACTS {
            for t in 0..self.districts.len().max(self.players.len()) {
                let single = !matches!(a, Act::Campaign | Act::Build | Act::Block | Act::Spotlight | Act::Probe | Act::Pact | Act::Check | Act::Endorse);
                if !(single && t > 0) && self.allowed(me, orders, Order { a, t: t as u8 }, linked) {
                    can.push(json!([a, t]));
                }
            }
        }
        let price = |a: Act| self.cost(Order { a, t: 0 });
        let build: Vec<i32> = (0..self.districts.len()).map(|t| self.cost(Order { a: Act::Build, t: t as u8 })).collect();
        json!({
            "can": can, "max": if self.players[me].press { PRESS_ORDERS } else { ORDERS },
            "cash": self.players[me].money - orders.iter().map(|o| self.cost(*o)).sum::<i32>(),
            "price": {"campaign": price(Act::Campaign), "block": price(Act::Block), "probe": price(Act::Probe),
                "serve": price(Act::Serve), "export": price(Act::Export), "build": build},
            "mode": self.mode, "round": self.round, "rounds": self.rounds, "city": self.city,
            "me": me, "players": players, "districts": self.districts,
            "corp": {"votes": self.corp_votes, "targets": self.corp_targets, "led": self.owned(CORP, None)},
            "event": self.event(), "next": self.next_event(), "need": self.need(),
            "free_probe": self.free_probe, "linked": linked, "log": self.log,
            "orders": self.players[me].orders, "outcome": self.outcome,
        })
    }
}
