//! The rules of one table. Everyone plans in secret at the same time,
//! then `resolve` plays all the orders together.
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const CORP: u8 = 255; // Meridian, the automatic rival
pub const PRESS_ORDERS: usize = 2; // actions per round for the press
pub const COMEBACK: i32 = 5; // credibility needed to run again
pub const RESIGN_AT: i32 = 3; // secrets that end a career when exposed
pub const MAX_CITY: i32 = 10;

// Sectors
pub const BUSINESS: u8 = 0;
pub const HOUSING: u8 = 1;
pub const MEDIA: u8 = 2;
pub const WORKS: u8 = 3;

/// Every place has its own power for its leader: (sector, column).
/// The words are `power00`... in web/text.js.
pub type Place = (u8, usize);
pub const EXCHANGE: Place = (BUSINESS, 0); // interest on savings
pub const HARBOUR: Place = (BUSINESS, 1); // raising money gives more
pub const TECH: Place = (BUSINESS, 2); // cheaper building
pub const MARKET: Place = (BUSINESS, 3); // money for each pair of districts
pub const DOCKS: Place = (BUSINESS, 4); // shady deals give more
pub const HILLSIDE: Place = (HOUSING, 0); // rich donors
pub const RIVERSIDE: Place = (HOUSING, 1); // cheaper public events
pub const OLD_TOWN: Place = (HOUSING, 2); // influence fades less
pub const LANES: Place = (HOUSING, 3); // better campaigns in Housing
pub const PARKSIDE: Place = (HOUSING, 4); // votes every round
pub const BROADCAST: Place = (MEDIA, 0); // flattering polls
pub const UNIVERSITY: Place = (MEDIA, 1); // a real poll every round
pub const MUSEUM: Place = (MEDIA, 2); // votes every round
pub const THEATRE: Place = (MEDIA, 3); // public events give more votes
pub const PRINT: Place = (MEDIA, 4); // rumours hurt more
pub const POWER: Place = (WORKS, 0); // the others pay their bills
pub const HOSPITAL: Place = (WORKS, 1); // helping gives more votes
pub const POLICE: Place = (WORKS, 2); // free raids, and none against you
pub const FIRE: Place = (WORKS, 3); // helping counts more, no crisis damage
pub const STATION: Place = (WORKS, 4); // cheaper campaigns

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    // on a district
    Campaign,
    Build,
    Block,
    // on a person
    Probe,
    Pact,  // offer an alliance
    Break, // end the alliance
    Smear, // fake rumour: votes lost now
    Frame, // fake scandal: plants a secret
    Raid,  // police search
    Fan,   // make a fresh scandal worse
    Rig,   // fake poll, against someone or in your own favour
    // on yourself or the city
    Fund,
    Deal,
    Clean,
    Serve,
    Export,
    Rally,
    Poll,    // know the real votes next round
    Divert,  // change the subject of the debate
    Exploit, // bet on the failure of the crisis
    Twist, // decide the next event
    // answers to a story about yourself; they are free moves
    Hush,  // pay for silence
    Sorry, // apologise
    Deny,
    // press only
    Check,
    Endorse,
    Spotlight,
    Comeback,
}

impl Act {
    /// An answer to a story does not use up an action.
    pub fn answer(self) -> bool {
        matches!(self, Act::Hush | Act::Sorry | Act::Deny)
    }
}

const ALL_ACTS: [Act; 28] = [
    Act::Hush, Act::Sorry, Act::Deny,    Act::Break,    Act::Rig, Act::Poll, Act::Divert,    Act::Fan, Act::Exploit,    Act::Smear, Act::Frame, Act::Raid, Act::Rally,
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

/// Events that people can bring about.
pub const STRINGS: [Event; 8] = [Strike, Polls, Grants, Audit, Festival, Leaks, Donors, Boom];

/// Themes of the public debate: jobs, housing, education, health, safety, environment,
/// sport, science, culture, transport, taxes, tourism.
pub const THEMES: usize = 12;

impl Event {
    /// Theme that everybody talks about after this event.
    fn theme(self) -> usize {
        match self {
            Boom | Donors => 0,
            Baby | Grants => 1,
            Polls => 2,
            Hospital => 3,
            Leaks => 4,
            Flood => 5,
            Blackout => 7,
            Festival => 8,
            Strike => 9,
            Audit => 10,
        }
    }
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
    pub dirt: Vec<(&'static str, u32)>, // where the secrets come from: kind, week
    pub story: Option<Story>,
    pub agenda: u8,
    pub team: u8,
    pub press: bool,
    pub hot: bool, // in the headlines since last round
    pub themes: Vec<u8>, // the three themes of the programme
    pub informed: bool,  // paid for a real poll
    pub cred: i32,
    pub endorsed: Option<u8>,
    pub served: i32,
    pub pacts: i32, // weeks spent in an alliance
    pub ally: Option<u8>,
    pub built: i32,
    pub last_pact: Option<u8>, // just broke up: no new alliance with them this week
    pub orders: Vec<Order>,
}

impl Player {
    /// Nobody cares about the secrets of a former candidate.
    fn retire(&mut self) {
        (self.secrets, self.story, self.hot) = (0, None, false);
        self.dirt.clear();
    }
}

#[derive(Clone, Serialize)]
pub struct District {
    pub sector: u8,
    pub level: u8,
    pub inf: Vec<i32>, // influence of each player
    pub corp: i32,     // influence of Meridian
    pub owner: Option<u8>,
}

/// A scandal that everybody will read next week, unless its victim reacts.
#[derive(Clone, Serialize, Debug)]
pub struct Story {
    pub why: &'static str, // probe, check, audit, rumour
    pub by: Option<u8>,
    pub votes: i32,
    pub secrets: i32,
    pub fake: bool,
    pub dirt: Vec<(&'static str, u32)>,
}
impl Story {
    pub fn hush(&self) -> i32 { 3 + self.votes }
    pub fn sorry(&self) -> i32 { (self.votes + 1) / 2 }
    pub fn deny(&self) -> i32 {
        if !self.fake { self.votes + 2 } else { (self.why == "rumour") as i32 }
    }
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

/// Weeks at the start without attacks.
pub fn quiet(rounds: u32) -> u32 {
    (rounds / 6).clamp(2, 3)
}

#[derive(Clone)]
pub struct Game {
    pub mode: Mode,
    pub round: u32,
    pub rounds: u32,
    pub actions: usize, // per round, for a politician
    pub city: i32,
    pub players: Vec<Player>,
    pub districts: Vec<District>,
    pub corp_votes: i32,
    pub corp_ads: i32, // votes Meridian buys each round, 0 in easy games
    pub corp_targets: Vec<u8>, // announced one round ahead
    pub deck: Vec<Event>,      // deck[round-1] is the current event
    pub debate: Vec<i32>,      // attention given to each theme, 0 to 100
    pub trend: Vec<i32>,       // how much each theme moves per round
    pub accepted: Vec<(u8, u8)>, // pact offers accepted this round: from, to
    pub polls: Vec<i32>,       // published votes: approximate, sometimes faked
    pub extra_need: i32,       // trouble sent by another table
    pub free_probe: bool,
    pub rumour: i32, // shady deals made last round, anonymous
    pub log: Vec<Line>,
    pub ripples: Vec<Ripple>, // to send, emptied by the hub
    pub inbox: Vec<Ripple>,   // received, applied at the end of the round
    pub starters: usize,
    pub ledger: Vec<Vec<(&'static str, i32, i32)>>, // why votes and money changed this week
    snap: Vec<(i32, i32)>,
    pub city_was: i32,
    pub city_why: Vec<(&'static str, i32)>,
    pub outcome: Option<Outcome>,
    pub rng: Rng,
}

impl Game {
    pub fn new(names: &[(String, u32)], mode: Mode, rounds: u32, size: usize, actions: usize, seed: u64) -> Game {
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
                dirt: vec![],
                story: None,
                agenda: agendas[i % 8],
                team: (i % 2) as u8,
                press: false,
                hot: false,
                themes: vec![],
                informed: false,
                cred: 0,
                endorsed: None,
                served: 0,
                pacts: 0,
                ally: None,
                built: 0,
                last_pact: None,
                orders: vec![],
            })
            .collect();
        // 12, 16 or 20 districts; a bigger city gives more actions. 0 = automatic
        let columns = if size == 0 { if n <= 4 { 3 } else { 4 } } else { size.clamp(3, 5) };
        let actions = if actions == 0 { columns } else { actions.clamp(2, 6) };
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
            if (i + 1) % 4 == 0 {
                rng.shuffle(&mut c);
                rng.shuffle(&mut w);
            }
        }
        // Nothing that digs up secrets while the campaign is still quiet.
        let calm = quiet(rounds) as usize;
        for i in 0..=calm {
            if matches!(deck[i], Audit | Leaks) {
                if let Some(j) = (calm + 1..deck.len()).find(|&j| NEWS.contains(&deck[j]) && !matches!(deck[j], Audit | Leaks)) {
                    deck.swap(i, j);
                }
            }
        }
        // One central theme, the others a little behind.
        let mut debate: Vec<i32> = (0..THEMES).map(|_| 15 + rng.below(35) as i32).collect();
        debate[rng.below(THEMES)] = 70;
        let trend = (0..THEMES).map(|_| rng.below(9) as i32 - 4).collect();
        let mut g = Game {
            debate,
            trend,
            accepted: vec![],
            polls: vec![5; n],
            mode,
            round: 1,
            rounds,
            actions,
            city: 8,
            players,
            districts,
            corp_votes: 5,
            corp_ads: 3,
            corp_targets: vec![],
            deck,
            extra_need: 0,
            free_probe: false,
            rumour: 0,
            log: vec![],
            ripples: vec![],
            inbox: vec![],
            starters: n,
            ledger: vec![vec![]; n],
            snap: vec![],
            city_was: 8,
            city_why: vec![],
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
            name, look, votes: 0, money: 0, secrets: 0, dirt: vec![], story: None, press: true, hot: false, themes: vec![], informed: false, cred: 0, endorsed: None,
            served: 0, pacts: 0, ally: None, built: 0, last_pact: None, orders: vec![], agenda: p.agenda, team: 2,
        };
        self.players.push(p);
        self.polls.push(0);
        self.ledger.push(vec![]);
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
    /// Does player `p` lead this place?
    pub fn has(&self, p: usize, place: Place) -> bool {
        let cols = self.districts.len() / 4;
        place.1 < cols && self.districts[place.0 as usize * cols + place.1].owner == Some(p as u8)
    }

    /// Size of the largest group of touching districts, any shape.
    pub fn block(&self, p: u8) -> usize {
        let cols = self.districts.len() / 4;
        let mut seen = vec![false; self.districts.len()];
        let mut best = 0;
        for i in 0..seen.len() {
            let (mut todo, mut size) = (vec![i], 0);
            while let Some(d) = todo.pop() {
                if seen[d] || self.districts[d].owner != Some(p) {
                    continue;
                }
                seen[d] = true;
                size += 1;
                if d % cols > 0 { todo.push(d - 1) }
                if d % cols + 1 < cols { todo.push(d + 1) }
                if d >= cols { todo.push(d - cols) }
                if d + cols < seen.len() { todo.push(d + cols) }
            }
            best = best.max(size);
        }
        best
    }

    /// Effort the city needs to get through the crisis.
    pub fn need(&self) -> i32 {
        if self.event().crisis().is_none() {
            return 0;
        }
        let n = self.active().len().max(1) as i32;
        (n * 13 + 9) / 10 * self.actions as i32 / 3 + 1 + self.extra_need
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
            Act::Serve | Act::Export | Act::Frame => 3,
            Act::Smear | Act::Fan | Act::Poll | Act::Divert => 2,
            Act::Rig => 3,
            Act::Raid => 4,
            Act::Rally => if self.event() == Festival { 2 } else { 4 },
            _ => 0,
        }
    }

    pub fn price(&self, p: usize, o: Order) -> i32 {
        // The press does not pay to change the news.
        let base = self.cost(o);
        let off = match o.a {
            Act::Twist if !self.players[p].press => -3,
            Act::Build if self.has(p, TECH) => 1,
            Act::Campaign if self.has(p, STATION) => 1,
            Act::Rally if self.has(p, RIVERSIDE) => 2,
            Act::Raid if self.has(p, POLICE) => base,
            Act::Hush => -self.players[p].story.as_ref().map_or(0, |s| s.hush()),
            _ => 0,
        };
        (base - off).max(0)
    }

    /// Can player `p` add order `o` to `list`?
    pub fn allowed(&self, p: usize, list: &[Order], o: Order, linked: bool) -> bool {
        let me = &self.players[p];
        let t = o.t as usize;
        let person = t < self.players.len() && t != p && !self.players[t].press;
        let district = t < self.districts.len();
        let same = list.iter().filter(|x| **x == o).count();
        let twice = list.iter().any(|x| x.a == o.a);
        if list.iter().filter(|x| !x.a.answer()).count() >= if o.a.answer() { 99 } else if me.press { PRESS_ORDERS } else { self.actions } {
            return false;
        }
        if list.iter().map(|x| self.price(p, *x)).sum::<i32>() + self.price(p, o) > me.money {
            return false;
        }
        if o.a.answer() {
            return me.story.is_some() && !list.iter().any(|x| x.a.answer());
        }
        // The campaign starts gently.
        let attack = matches!(o.a, Act::Probe | Act::Smear | Act::Frame | Act::Raid | Act::Fan | Act::Check) || o.a == Act::Rig && t != p;
        let digs = o.a == Act::Twist && STRINGS.get(t).map_or(false, |e| matches!(e, Audit | Leaks));
        if attack && self.round <= quiet(self.rounds) || digs && self.round < quiet(self.rounds) {
            return false;
        }
        let press_act = matches!(o.a, Act::Check | Act::Endorse | Act::Spotlight | Act::Comeback);
        if press_act != me.press && o.a != Act::Twist {
            return false;
        }
        let rival = person && self.mode != Mode::Coop && !(self.mode == Mode::Teams && self.players[t].team == me.team);
        // Allies leave each other alone, unless they break up first.
        let ally = me.ally.filter(|_| !list.iter().any(|x| x.a == Act::Break));
        let theirs = district && ally.is_some() && self.districts[t].owner == ally;
        let rival = rival && ally != Some(o.t);
        match o.a {
            Act::Campaign | Act::Build | Act::Block if theirs => false,
            Act::Break => !twice && me.ally == Some(o.t),
            Act::Campaign => district,
            Act::Build => {
                // You lead it, or you campaign there first and hope to.
                let mine = district && (self.districts[t].owner == Some(p as u8) || list.contains(&Order { a: Act::Campaign, t: o.t }));
                mine && same == 0 && self.districts[t].level < 3
            }
            Act::Block => district && same == 0,
            Act::Probe | Act::Smear | Act::Frame => rival && same == 0,
            Act::Rig => !twice && self.mode != Mode::Coop && (rival || t == p),
            Act::Divert => !twice && t < THEMES,
            Act::Fan => rival && same == 0 && self.players[t].hot,
            Act::Exploit => !twice && self.event().crisis().is_some() && self.mode != Mode::Coop,
            // The police only listen to those who lead a Services district.
            Act::Raid => rival && !twice && self.owned(p as u8, Some(WORKS)) > 0 && !self.has(t, POLICE),
            Act::Twist => !twice && t < STRINGS.len() && self.next_event().map_or(false, |e| e != STRINGS[t]),
            Act::Pact => person && !twice && me.ally.is_none() && self.players[t].ally.is_none() && me.last_pact != Some(o.t),
            Act::Clean | Act::Poll | Act::Rally | Act::Export => !twice && (o.a != Act::Export || linked),
            Act::Check => person && same == 0 && self.mode != Mode::Coop,
            Act::Endorse => person && !twice,
            Act::Spotlight => district && same == 0,
            Act::Comeback => !twice && me.cred >= COMEBACK && self.first_vote().map_or(true, |v| self.round <= v),
            Act::Fund | Act::Deal | Act::Serve => true,
            Act::Hush | Act::Sorry | Act::Deny => false, // see above
        }
    }

    /// Keep only the legal orders, in the sequence given.
    pub fn set_orders(&mut self, p: usize, wanted: &[Order], linked: bool) {
        let mut ok = vec![];
        for o in wanted.iter().take(self.actions + 1) {
            if self.allowed(p, &ok, *o, linked) {
                ok.push(*o);
            }
        }
        self.players[p].orders = ok;
    }

    /// The programme is chosen once, during the first round.
    pub fn set_themes(&mut self, p: usize, list: &[u8]) {
        let mut l = list.to_vec();
        l.sort();
        l.dedup();
        if self.round == 1 && l.len() == 3 && l.iter().all(|&t| (t as usize) < THEMES) {
            self.players[p].themes = l;
        }
    }

    /// Themes from the most to the least discussed.
    pub fn hottest(&self) -> Vec<u8> {
        let mut l: Vec<u8> = (0..THEMES as u8).collect();
        l.sort_by_key(|&t| -self.debate[t as usize]);
        l
    }

    /// Week of the first vote, at two thirds of the campaign. Only when it makes sense.
    pub fn first_vote(&self) -> Option<u32> {
        if self.mode == Mode::Rivals && self.starters >= 3 { Some((self.rounds * 2 + 1) / 3) } else { None }
    }
    /// How many candidates qualify for the second round.
    pub fn seats(&self) -> usize {
        match self.active().len() {
            0..=3 => 2,
            4 | 5 => 3,
            _ => 4,
        }
    }

    /// First round: the best qualify and keep half of their votes; the others join the press
    /// and, if their ally qualified, call their voters to support them.
    fn election(&mut self) {
        let mut rank = self.active();
        rank.sort_by_key(|&p| (-self.players[p].votes, -self.players[p].served, p));
        let seats = self.seats().min(rank.len());
        let (ins, outs) = rank.split_at(seats);
        for &p in &rank {
            let v = self.players[p].votes;
            self.say(if ins.contains(&p) { "first_in" } else { "first_out" }, Some(p), None, v);
        }
        for &p in ins {
            self.players[p].votes = (self.players[p].votes / 2).max(1);
        }
        self.corp_votes /= 2;
        self.book("half");
        for &p in outs {
            let ally = self.players[p].ally.map(|a| a as usize).filter(|a| ins.contains(a));
            if let Some(a) = ally {
                let v = self.players[p].votes.max(0) / 4;
                self.players[a].votes += v;
                self.players[a].ally = None;
                self.say("transfer", Some(p), Some(a), v);
                self.book("transfer");
            }
            for d in &mut self.districts {
                if let Some(a) = ally {
                    d.inf[a] = (d.inf[a] + d.inf[p] / 2).min(9);
                }
                d.inf[p] = 0;
                if d.owner == Some(p as u8) {
                    d.owner = None;
                }
            }
            let q = &mut self.players[p];
            q.retire();
            (q.press, q.votes, q.money, q.cred, q.ally, q.endorsed) = (true, 0, 0, 0, None, ally.map(|a| a as u8));
        }
        self.update_owners();
        self.book("out");
        for &p in ins {
            self.polls[p] = self.players[p].votes;
        }
    }

    /// Write down what changed since the last call, under a name the page can explain.
    fn book(&mut self, why: &'static str) {
        let now: Vec<(i32, i32)> = self.players.iter().map(|p| (p.votes, p.money)).collect();
        for p in 0..now.len() {
            let (v, m) = (now[p].0 - self.snap[p].0, now[p].1 - self.snap[p].1);
            if v != 0 || m != 0 {
                self.ledger[p].push((why, v, m));
            }
        }
        self.snap = now;
    }

    fn hide(&mut self, p: usize, kind: &'static str) {
        self.players[p].secrets += 1;
        let week = self.round;
        self.players[p].dirt.push((kind, week));
    }

    /// Last week's stories: silence was bought, or they come out now.
    /// Returns who has to resign, and whose story is over.
    fn stories(&mut self, bought: &mut Vec<(usize, Story)>) -> (Vec<usize>, Vec<bool>) {
        let (mut fallen, mut over) = (vec![], vec![false; self.players.len()]);
        for p in 0..self.players.len() {
            let Some(s) = self.players[p].story.take() else { continue };
            let answer = self.players[p].orders.iter().map(|o| o.a).find(|a| a.answer());
            let loss = match answer {
                Some(Act::Hush) => 0,
                Some(Act::Sorry) => s.sorry(),
                Some(Act::Deny) => s.deny(),
                _ => s.votes,
            };
            self.players[p].votes -= loss;
            let line = match answer {
                Some(Act::Hush) => "hush",
                Some(Act::Sorry) => "sorry",
                Some(Act::Deny) if s.fake => "deny_ok",
                Some(Act::Deny) => "deny_no",
                _ => "scandal",
            };
            self.say(line, Some(p), None, loss);
            over[p] = matches!(line, "hush" | "deny_ok");
            if s.secrets >= RESIGN_AT && matches!(line, "scandal" | "deny_no") {
                fallen.push(p);
            }
            if line == "hush" {
                self.players[p].money -= s.hush();
                bought.push((p, s));
            }
        }
        (fallen, over)
    }

    fn heal(&mut self, why: &'static str, n: i32) {
        let n = n.min(MAX_CITY - self.city);
        if n != 0 {
            self.city += n;
            self.city_why.push((why, n));
        }
    }

    /// Pact offers that are waiting for a yes or a no: (from, to).
    pub fn offers(&self) -> Vec<(u8, u8)> {
        let all: Vec<(u8, u8)> = (0..self.players.len())
            .flat_map(|p| self.players[p].orders.iter().filter(|o| o.a == Act::Pact).map(move |o| (p as u8, o.t)))
            .collect();
        all.iter().copied().filter(|&(p, t)| !all.contains(&(t, p))).collect()
    }

    /// One offer can be accepted per round; accepting costs no action.
    pub fn accept(&mut self, from: u8, to: u8) {
        let free = |p: u8| self.players[p as usize].ally.is_none();
        if self.offers().contains(&(from, to)) && free(from) && free(to) && !self.accepted.iter().any(|a| a.1 == to) {
            self.accepted.push((from, to));
        }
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
        // Meridian keeps up with bigger cities and longer games.
        let count = count * self.actions / 3 + (self.round as usize - 1) / 5;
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
        self.ledger.iter_mut().for_each(|l| l.clear());
        self.city_why.clear();
        self.city_was = self.city;
        self.snap = self.players.iter().map(|p| (p.votes, p.money)).collect();
        let event = self.event();
        let need = self.need();
        let was_press: Vec<bool> = self.players.iter().map(|p| p.press).collect();
        let all: Vec<(usize, Order)> =
            (0..self.players.len()).flat_map(|p| self.players[p].orders.iter().map(move |o| (p, *o))).collect();
        let paid: Vec<i32> = all.iter().map(|(p, o)| self.price(*p, *o)).collect();
        for ((p, _), c) in all.iter().zip(&paid).filter(|x| !x.0 .1.a.answer()) {
            self.players[*p].money -= c;
        }
        let with = |a: Act| all.iter().filter(move |x| x.1.a == a).map(|x| (x.0, x.1.t as usize)).collect::<Vec<_>>();

        self.book("spent");
        let mut bought = vec![];
        let (mut fallen, over) = self.stories(&mut bought);
        self.book("scandal");
        // Broken alliances come first: they are public, and voters dislike it.
        for p in &mut self.players {
            p.last_pact = None;
        }
        for (p, t) in with(Act::Break) {
            if self.players[p].ally == Some(t as u8) {
                self.players[p].ally = None;
                self.players[t].ally = None;
                self.players[p].last_pact = Some(t as u8);
                self.players[t].last_pact = Some(p as u8);
                self.players[p].votes -= 2;
                self.say("break", Some(p), Some(t), 2);
            }
        }
        self.book("alliance");

        // Who has no programme yet takes the hot topic and two others.
        for p in 0..self.players.len() {
            if self.players[p].themes.is_empty() && !self.players[p].press {
                let mut l = self.hottest();
                let mut rest = l.split_off(1);
                self.rng.shuffle(&mut rest);
                l.extend(&rest[..2]);
                l.sort();
                self.players[p].themes = l;
            }
            self.players[p].informed = false;
        }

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

        self.book("block");

        // 2. Campaigns, Meridian included.
        let push = if event == Polls { 3 } else { 2 };
        let campaigns = with(Act::Campaign);
        // Two allies never fight for the same district: the weaker steps aside and is refunded.
        let aside = |g: &Game, p: usize, d: usize| {
            let inf = &g.districts[d].inf;
            g.players[p].ally.map(|a| a as usize).map_or(false, |a| campaigns.contains(&(a, d)) && (inf[a], p) > (inf[p], a))
        };
        let leave: Vec<bool> = campaigns.iter().map(|&(p, d)| aside(self, p, d)).collect();
        for (&(p, d), leave) in campaigns.iter().zip(leave) {
            if leave {
                let i = all.iter().position(|x| *x == (p, Order { a: Act::Campaign, t: d as u8 })).unwrap();
                self.players[p].money += paid[i];
                self.say("aside", Some(p), Some(d), 0);
                continue;
            }
            if !stopped(p, d) {
                let push = push + (self.districts[d].sector == HOUSING && self.has(p, LANES)) as i32;
                let i = &mut self.districts[d].inf[p];
                *i = (*i + push).min(9);
                self.say("campaign", Some(p), Some(d), push);
            }
        }
        // Public events make you a little better known everywhere you already are.
        for (p, _) in with(Act::Rally) {
            for d in self.districts.iter_mut().filter(|d| d.inf[p] > 0) {
                d.inf[p] = d.inf[p].max((d.inf[p] + 1).min(5));
            }
            let v = if self.has(p, THEATRE) { 3 } else { 1 };
            self.players[p].votes += v;
            self.say("rally", Some(p), None, v);
        }
        self.book("rally");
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
                let i = all.iter().position(|x| *x == (p, o)).unwrap();
                self.players[p].money += paid[i];
                self.say("build_no", Some(p), Some(d), 0);
            } else {
                self.districts[d].level += 1;
                self.players[p].built += 1;
                let l = self.districts[d].level as i32;
                self.say("build", Some(p), Some(d), l);
            }
        }

        if self.round % 2 == 0 {
            let mine = (0..self.districts.len()).filter(|&d| self.districts[d].owner == Some(CORP) && self.districts[d].level < 3);
            if let Some(d) = mine.min_by_key(|&d| self.districts[d].level) {
                self.districts[d].level += 1;
                self.say("corp_build", None, Some(d), 0);
            }
        }

        self.book("refund");
        // 4. Money, clean or not.
        let fund = if event == Donors { 6 } else { 4 };
        for (p, _) in with(Act::Fund) {
            self.players[p].money += fund + self.has(p, HARBOUR) as i32 * 2;
        }
        let deals = with(Act::Deal);
        for (p, _) in &deals {
            self.players[*p].money += 8 + self.has(*p, DOCKS) as i32 * 3;
            self.hide(*p, "deal");
        }
        // Every dirty trick leaves a trace: one secret.
        let (smears, frames) = (with(Act::Smear), with(Act::Frame));
        let strings: Vec<_> = with(Act::Twist).into_iter().filter(|x| !was_press[x.0]).collect();
        let exploits = with(Act::Exploit);
        let rigs = with(Act::Rig);
        for (p, _) in smears.iter().chain(&frames).chain(&strings).chain(&exploits).chain(&rigs) {
            self.hide(*p, "trick");
        }
        self.rumour = (deals.len() + smears.len() + frames.len() + strings.len() + exploits.len() + rigs.len()) as i32;
        if self.rumour > 0 {
            self.say("rumour", None, None, self.rumour);
        }

        self.book("funds");
        // 5. Coming clean protects you this round.
        let mut shield = vec![false; self.players.len()];
        for (p, _) in with(Act::Clean) {
            shield[p] = true;
            let q = &mut self.players[p];
            q.secrets = (q.secrets - 2).max(0);
            // Real secrets go first: what others planted can be denied.
            q.dirt.sort_by_key(|d| d.0 == "planted");
            q.dirt.drain(..q.dirt.len().min(2));
            self.players[p].votes += 1;
            self.say("clean", Some(p), None, 0);
        }

        self.book("clean");
        let mut shield_talk: Vec<bool> = shield.iter().zip(&over).map(|(a, b)| *a || *b).collect();
        // Fake rumours. At most two hurt the same person in a round.
        let mut hurt = vec![0; self.players.len()]; // votes at stake
        for &(p, t) in &smears {
            if shield[t] {
                self.players[p].votes -= 3;
                self.say("smear_shield", Some(p), Some(t), 3);
            } else if hurt[t] < 6 {
                hurt[t] += 3 + self.has(p, PRINT) as i32;
                self.say("smear", None, Some(t), 0);
            }
        }

        self.book("smear");
        // Changing the subject; media districts make you louder. It also ends the talk about you.
        for (p, _) in with(Act::Poll) {
            self.players[p].informed = true;
        }
        for (p, t) in with(Act::Divert) {
            let force = 12 + (self.owned(p as u8, Some(MEDIA)) > 0) as i32 * 6;
            self.debate[t] = (self.debate[t] + force).min(100);
            self.trend[t] += 3;
            shield_talk[p] = true;
            self.say("divert", Some(p), Some(t), force);
        }

        // Riding last round's scandal, unless the person comes clean.
        let mut fanned = vec![0; self.players.len()];
        for (p, t) in with(Act::Fan) {
            if shield_talk[t] {
                self.say("fan_no", Some(p), Some(t), 0);
            } else {
                self.players[p].votes += 1;
                if fanned[t] < 2 {
                    fanned[t] += 1;
                    self.players[t].votes -= 2;
                }
                self.say("fan", Some(p), Some(t), 2);
            }
        }

        self.book("fan");
        // 6. Investigations, by rivals, by the press, or by the auditors.
        let mut pacts = with(Act::Pact);
        let yes: Vec<_> = std::mem::take(&mut self.accepted).iter().map(|&(p, t)| (t as usize, p as usize)).collect();
        pacts.extend(yes);
        let secrets: Vec<i32> = self.players.iter().map(|p| p.secrets).collect();
        let mut exposed = vec![0; self.players.len()];
        let mut source: Vec<(&'static str, Option<u8>)> = vec![("rumour", None); self.players.len()];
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
                source[t] = ("probe", Some(p as u8));
                self.say(if betrayal > 0 { "probe_betray" } else { "probe_ok" }, Some(p), Some(t), gain);
            } else {
                self.players[p].votes -= 1;
                self.say("probe_no", Some(p), Some(t), 1);
            }
        }
        for (p, t) in with(Act::Check) {
            if !shield[t] && secrets[t] > 0 {
                exposed[t] = exposed[t].max(secrets[t] * 2);
                source[t] = ("check", Some(p as u8));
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
                    source[p] = ("audit", None);
                }
            }
        }
        self.book("probe");
        // Police raids: money seized from the guilty, shame on you if innocent.
        let mut raided = vec![false; self.players.len()];
        for (p, t) in with(Act::Raid) {
            if secrets[t] > 0 && !shield[t] {
                let loot = if raided[t] { 0 } else { (self.players[t].money / 2).min(10) };
                raided[t] = true;
                self.players[t].money -= loot;
                self.players[p].votes += 2;
                self.say("raid_ok", Some(p), Some(t), loot);
            } else {
                self.players[p].votes -= 3;
                self.say("raid_no", Some(p), Some(t), 3);
            }
        }
        self.book("raid");
        // What was found is printed next week, which leaves time to react. On the eve
        // of a vote there is no time: the damage is immediate, but halved.
        let eve = self.round == self.rounds || self.first_vote() == Some(self.round);
        for p in 0..self.players.len() {
            if exposed[p] == 0 && hurt[p] == 0 {
                continue;
            }
            let found = exposed[p] > 0;
            let q = &mut self.players[p];
            // A rumour is easy to deny, unless there is something to hide.
            let planted = q.dirt.iter().filter(|d| d.0 == "planted").count() as i32;
            let story = Story {
                why: source[p].0,
                by: source[p].1,
                votes: exposed[p] + hurt[p],
                secrets: if found { secrets[p] } else { 0 },
                fake: planted >= q.secrets,
                dirt: if found { std::mem::take(&mut q.dirt) } else { vec![] },
            };
            if found {
                q.secrets = 0;
            }
            if eve {
                let v = story.sorry();
                self.players[p].votes -= v;
                self.say("eve", Some(p), None, v);
            } else {
                self.players[p].story = Some(story);
            }
        }
        // Bought silence: the secrets stay hidden, and the bribe is one more.
        for (p, s) in bought {
            let q = &mut self.players[p];
            q.secrets += s.secrets;
            q.dirt.extend(s.dirt);
            self.hide(p, "bribe");
        }

        for p in 0..self.players.len() {
            self.players[p].hot = self.players[p].story.is_some() || raided[p];
        }
        // Planted evidence can be found from next round on, unless they come clean.
        for &(_, t) in &frames {
            self.hide(t, "planted");
        }

        self.book("scandal");
        // 7. Alliances: one at a time, until somebody breaks it.
        for &(p, t) in &pacts {
            let free = self.players[p].ally.is_none() && self.players[t].ally.is_none();
            if pacts.contains(&(t, p)) && free {
                for (a, b) in [(p, t), (t, p)] {
                    self.players[a].ally = Some(b as u8);
                    self.players[a].votes += 1;
                    self.players[a].money += 2;
                }
                self.say("pact", Some(p), Some(t), 2);
            } else if self.players[p].ally != Some(t as u8) {
                self.say("pact_no", Some(p), Some(t), 0);
            }
        }
        // Allies recommend each other to their voters.
        for p in self.players.iter_mut().filter(|p| p.ally.is_some()) {
            p.votes += 1;
            p.pacts += 1;
        }
        self.book("alliance");

        // 8. Serving the city, and the crisis if there is one.
        let serves = with(Act::Serve);
        let effort: i32 = serves.iter().map(|(p, _)| 2 + self.owned(*p as u8, Some(WORKS)).min(2) + self.has(*p, FIRE) as i32).sum();
        for (p, _) in &serves {
            self.players[*p].served += 1;
            self.players[*p].votes += self.has(*p, HOSPITAL) as i32;
        }
        if let Some(sector) = event.crisis() {
            let need = need + 2 * exploits.len().min(2) as i32;
            let solved = effort >= need;
            for (p, _) in &exploits {
                self.players[*p].votes += if solved { -2 } else { 4 };
            }
            if !exploits.is_empty() {
                self.say("exploit", None, None, need);
            }
            for (p, _) in &serves {
                self.players[*p].votes += if solved { 3 } else { 1 };
            }
            if solved {
                self.heal("crisis_ok", 1);
                self.say("crisis_ok", None, None, effort);
                self.ripples.push(Ripple::Relief);
            } else {
                self.heal("crisis_no", -3);
                for p in self.active() {
                    self.players[p].votes -= 1;
                }
                let safe = self.active().into_iter().find(|&p| self.has(p, FIRE)).map(|p| p as u8);
                for d in self.districts.iter_mut().filter(|d| d.sector == sector && (safe.is_none() || d.owner != safe)) {
                    d.level = d.level.saturating_sub(1);
                }
                self.say("crisis_no", None, None, effort);
            }
            self.extra_need = 0;
        } else if !serves.is_empty() {
            for (p, _) in &serves {
                self.players[*p].votes += 1;
            }
            self.heal("serve", 1);
            self.say("serve", None, None, serves.len() as i32);
        }
        for (p, _) in with(Act::Export) {
            self.players[p].votes += 2;
            self.ripples.push(Ripple::Trouble);
            self.say("export", Some(p), None, 2);
        }

        self.book("help");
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
        // The next event, decided by the press or by someone in the shadows.
        let twists = with(Act::Twist);
        for (p, _) in twists.iter().filter(|x| was_press[x.0]) {
            self.players[*p].cred += 1;
        }
        if !twists.is_empty() {
            let (p, e) = twists[self.rng.below(twists.len())];
            self.deck[self.round as usize] = STRINGS[e];
            self.say("twist", Some(p).filter(|_| was_press[p]), None, 0);
        }

        self.book("press");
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
        self.book("districts");
        // Special places.
        let active = self.active();
        for &p in &active {
            let mut money = 0;
            if self.has(p, EXCHANGE) { money += (self.players[p].money / 8).min(3) }
            if self.has(p, MARKET) { money += self.owned(p as u8, None) / 2 }
            if self.has(p, HILLSIDE) { money += 2 }
            if self.has(p, POWER) { money += (active.len() as i32 - 1).clamp(1, 4) }
            self.players[p].money += money;
            self.players[p].votes += self.has(p, PARKSIDE) as i32 + self.has(p, MUSEUM) as i32;
        }
        self.book("places");
        for s in 0..4u8 {
            let size = self.districts.len() as i32 / 4;
            for p in self.active() {
                if self.owned(p as u8, Some(s)) == size {
                    self.players[p].votes += 3;
                    self.say("sector", Some(p), Some(s as usize), 3);
                }
            }
        }
        for p in self.active() {
            if (0..4).all(|s| self.owned(p as u8, Some(s)) > 0) {
                self.players[p].votes += 2;
                self.say("mixed", Some(p), None, 2);
            }
            if self.block(p as u8) >= 4 {
                self.players[p].votes += 2;
                self.say("block", Some(p), None, 2);
            }
        }
        if self.owned(CORP, None) * 5 >= self.districts.len() as i32 * 2 {
            self.heal("corp_grip", -1);
            self.say("corp_grip", None, None, 1);
        }

        self.book("lines");
        // The three hottest themes bring votes to those who defend them.
        let hot = self.hottest();
        for (rank, gain) in [(0, 3), (1, 2), (2, 1)] {
            for p in self.active() {
                if self.players[p].themes.contains(&hot[rank]) {
                    self.players[p].votes += gain;
                }
            }
            self.say("debate", None, Some(hot[rank] as usize), gain);
        }
        self.corp_votes += self.corp_ads;
        // Then the debate drifts slowly: trends turn little by little, news push a theme,
        // very hot themes tire people and forgotten ones come back.
        self.trend[event.theme()] += 5;
        for i in 0..THEMES {
            let turn = self.rng.below(5) as i32 - 2;
            let pull = if self.debate[i] > 70 { -3 } else if self.debate[i] < 15 { 2 } else { 0 };
            self.trend[i] = (self.trend[i] + turn + pull).clamp(-8, 8);
            self.debate[i] = (self.debate[i] + self.trend[i]).clamp(0, 100);
        }

        self.book("themes");
        // Published polls are never exact. Voters like to follow the leader.
        for p in 0..self.players.len() {
            let v = self.players[p].votes;
            let blur = 2 + v / 10;
            let shine = self.has(p, BROADCAST) as i32 * 5;
            self.polls[p] = (v + self.rng.below(2 * blur as usize + 1) as i32 - blur + shine).max(0);
        }
        for &(p, t) in &rigs {
            let step = 5 + self.players[t].votes / 5;
            self.polls[t] = (self.polls[t] + if p == t { step } else { -step }).max(0);
        }
        if let Some(&p) = self.active().iter().max_by_key(|&&p| self.polls[p]) {
            self.players[p].votes += 2;
            self.say("lead", Some(p), None, 2);
        }

        self.book("poll");
        // Voters forget: strong positions fade unless they are maintained.
        let steady = self.active().into_iter().find(|&p| self.has(p, OLD_TOWN));
        for d in &mut self.districts {
            for (p, i) in d.inf.iter_mut().chain(std::iter::once(&mut d.corp)).enumerate() {
                let keep = if Some(p) == steady { 5 } else { 3 };
                if *i > keep {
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
            q.retire();
            q.votes = 0;
            q.cred = 0;
            q.endorsed = None;
            q.money = 0;
            if let Some(a) = q.ally.take() {
                self.players[a as usize].ally = None;
            }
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

        self.book("career");
        // 12. Allowance, with a hand for whoever is last.
        let active = self.active();
        for &p in &active {
            if !was_press[p] {
                self.players[p].money += self.actions as i32;
            }
        }
        if let Some(&last) = active.iter().min_by_key(|&&p| self.players[p].votes) {
            self.players[last].money += 2;
        }

        self.book("allowance");
        if self.first_vote() == Some(self.round) && self.city > 0 {
            self.election();
        }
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
        let long = self.rounds as i32;
        match q.agenda {
            s @ 0..=3 => (self.owned(p as u8, Some(s)), 2),
            4 => (q.served, long / 2),
            5 => (q.pacts, long / 2),
            6 => (q.built, (long / 2).min(8)),
            _ => (self.owned(p as u8, None), 4),
        }
    }

    pub fn agenda_bonus(&self) -> i32 {
        self.rounds as i32 * 3 / 4
    }

    fn finish(&mut self) {
        let mut rows: Vec<Row> = self
            .active()
            .into_iter()
            .map(|p| {
                let q = &self.players[p];
                let (now, goal) = self.agenda(p);
                let agenda = if now >= goal { self.agenda_bonus() } else { 0 };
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
                self.heal("from_relief", 1);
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
                let exact = i == me || over || self.players[me].informed || self.has(me, UNIVERSITY);
                let mut v = json!({
                    "name": p.name, "look": p.look, "votes": if exact { p.votes } else { self.polls[i] }, "exact": exact,
                    "themes": if i == me || self.round > 1 || over { p.themes.clone() } else { vec![] }, "press": p.press, "ally": p.ally, "hot": p.hot, "guarded": self.has(i, POLICE),
                    "team": if self.mode == Mode::Teams { Some(p.team) } else { None },
                    "led": self.owned(i as u8, None),
                });
                if i == me || over {
                    let (now, goal) = self.agenda(i);
                    v["money"] = p.money.into();
                    v["secrets"] = p.secrets.into();
                    v["dirt"] = json!(p.dirt);
                    v["story"] = p.story.as_ref().map_or(Value::Null, |s| json!({
                        "why": s.why, "by": s.by, "votes": s.votes, "fake": s.fake, "dirt": s.dirt,
                        "ruin": s.secrets >= RESIGN_AT, "price": s.hush(), "hush": 0, "sorry": s.sorry(), "deny": s.deny(),
                    }));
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
                let single = !matches!(a, Act::Campaign | Act::Build | Act::Block | Act::Spotlight | Act::Twist | Act::Break | Act::Rig | Act::Divert | Act::Fan | Act::Smear | Act::Frame | Act::Raid | Act::Probe | Act::Pact | Act::Check | Act::Endorse);
                if !(single && t > 0) && self.allowed(me, orders, Order { a, t: t as u8 }, linked) {
                    can.push(json!([a, t]));
                }
            }
        }
        // Allies share their plans.
        let ally_orders = self.players[me].ally.map(|a| &self.players[a as usize].orders);
        let price = |a: Act| self.price(me, Order { a, t: 0 });
        let build: Vec<i32> = (0..self.districts.len()).map(|t| self.price(me, Order { a: Act::Build, t: t as u8 })).collect();
        json!({
            "can": can, "max": if self.players[me].press { PRESS_ORDERS } else { self.actions },
            "ally_orders": ally_orders, "first_vote": self.first_vote(), "seats": self.seats(),
            "ledger": self.ledger[me], "city_was": self.city_was, "city_why": self.city_why,
            "quiet": quiet(self.rounds),
            "strings": STRINGS, "debate": self.debate, "trend": self.trend,
            "offers": self.offers().iter().filter(|o| o.1 as usize == me).map(|o| o.0).collect::<Vec<_>>(),
            "asked": self.offers().iter().any(|o| o.0 as usize == me), "hottest": self.hottest(),
            "bonus": self.agenda_bonus(), "block": self.block(me as u8),
            "cash": self.players[me].money - orders.iter().map(|o| self.price(me, *o)).sum::<i32>(),
            "price": {"campaign": price(Act::Campaign), "block": price(Act::Block), "probe": price(Act::Probe),
                "serve": price(Act::Serve), "export": price(Act::Export), "build": build,
                "smear": price(Act::Smear), "rig": price(Act::Rig), "poll": price(Act::Poll), "divert": price(Act::Divert), "fan": price(Act::Fan), "frame": price(Act::Frame), "raid": price(Act::Raid), "rally": price(Act::Rally), "twist": price(Act::Twist)},
            "mode": self.mode, "round": self.round, "rounds": self.rounds, "city": self.city,
            "me": me, "players": players, "districts": self.districts,
            "corp": {"votes": self.corp_votes, "targets": self.corp_targets, "led": self.owned(CORP, None)},
            "event": self.event(), "next": self.next_event(), "need": self.need(),
            "free_probe": self.free_probe, "linked": linked, "log": self.log,
            "orders": self.players[me].orders, "outcome": self.outcome,
        })
    }
}
