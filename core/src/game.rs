//! The rules of one table. Everyone plans in secret at the same time,
//! then `resolve` plays all the orders together.
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

mod backers;
mod files;
mod finals;
mod justice;
mod lies;
mod talks;
pub use backers::*;
pub use files::*;
pub use finals::*;
pub use justice::*;
pub use lies::*;
pub use talks::*;

pub const CORP: u8 = 255; // Meridian, the automatic rival
pub const COMEBACK: i32 = 5; // credibility needed to run again
/// What somebody who runs again starts with, in percent of the average candidate: votes, activists.
const RETURN: (i32, i32) = (70, 40);
pub const RESIGN_AT: i32 = 6; // secrets that end a career when exposed
pub const MAX_CITY: i32 = 10;

// Sectors
pub const BUSINESS: u8 = 0;
pub const HOUSING: u8 = 1;
pub const MEDIA: u8 = 2;
pub const WORKS: u8 = 3;
pub const NATURE: u8 = 4; // wild, it brings votes; built, money
pub const JUSTICE: u8 = 5; // institutions: less suspicion
pub const SECTORS: usize = 6;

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
pub const BROADCAST: Place = (MEDIA, 0); // flattering polls, and people believe you more
pub const UNIVERSITY: Place = (MEDIA, 1); // a real poll every round
pub const MUSEUM: Place = (MEDIA, 2); // votes every round
pub const THEATRE: Place = (MEDIA, 3); // public events give more votes
pub const PRINT: Place = (MEDIA, 4); // rumours hurt more
pub const POWER: Place = (WORKS, 0); // the others pay their bills
pub const HOSPITAL: Place = (WORKS, 1); // helping gives more votes
pub const POLICE: Place = (WORKS, 2); // free raids, and they take half as much from you
pub const FIRE: Place = (WORKS, 3); // helping counts more, no crisis damage
pub const STATION: Place = (WORKS, 4); // cheaper campaigns
pub const AIRPORT: Place = (BUSINESS, 5); // visitors give more
pub const GARDENS: Place = (HOUSING, 5); // one more activist each time
pub const STUDIOS: Place = (MEDIA, 5); // better posters
pub const STADIUM: Place = (WORKS, 5); // more people at meetings
pub const FARMLAND: Place = (NATURE, 0); // legal donors give more
pub const FOREST: Place = (NATURE, 1); // votes while it is wild
pub const BEACH: Place = (NATURE, 2); // tourists
pub const VINEYARD: Place = (NATURE, 3); // agreements bring more votes
pub const LAKE: Place = (NATURE, 4); // less suspicion
pub const WIND: Place = (NATURE, 5); // money every week
pub const TOWN_HALL: Place = (JUSTICE, 0); // votes every week
pub const COURTHOUSE: Place = (JUSTICE, 1); // silence is cheaper
pub const PRISON: Place = (JUSTICE, 2); // you hear who is suspected
pub const EMBASSY: Place = (JUSTICE, 3); // help from abroad leaves one secret less
pub const MINISTRY: Place = (JUSTICE, 4); // your theme brings 1 more vote
pub const ARCHIVES: Place = (JUSTICE, 5); // investigations are free and better

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    // on a district
    Recruit,  // activists, who live there
    Campaign, // needs activists there
    Build,
    Favor, // the same, by the company of a friend: cheap, and a skeleton
    Block,
    // on a person
    Probe,
    Pact,   // stand down for somebody and become their deputy
    Invite, // ask somebody to stand down for you
    Promise, // cooperate, and stand down for them later
    Trust,   // cooperate, and they stand down for you later
    Smear, // fake rumour: votes lost now
    Frame, // fake scandal: plants a secret
    Raid,  // police search
    Fan,   // make a fresh scandal worse
    Lean,  // bribe the police or the judge of a known case
    Rig,   // fake poll, against someone or in your own favour
    // on yourself or the city
    Fund,
    Deal,
    Clean,
    Serve,
    Relief, // a big gift to the city
    Export,
    Rally,
    Poll,    // know the real votes next round
    Divert,  // change the subject of the debate
    Exploit, // bet on the failure of the crisis
    Twist, // decide the next event
    Dig,        // look for a skeleton in the closet of somebody, and keep it for later
    Reveal,     // bring out everything found about somebody
    Meeting,    // book a hall in advance, t = its size * THEMES + the theme
    CallOff,    // the meeting, which is free
    Break,      // stop cooperating, dismiss a deputy or leave the candidate; free
    Expert,     // a political scientist, who foresees the debate
    Agent,      // a secret agent, who tells who plots against whom
    Posters,    // t = budget: small, medium, big
    Propaganda, // lies: more votes, and a secret
    Donor,      // a gift from a company, t = its sector
    Kickback,   // a contract against illegal money
    Foreign,    // help from abroad: influence everywhere, and secrets
    // answers to a story about yourself; they are free moves
    Hush,  // pay for silence
    Sorry, // apologise
    Deny,
    Sue, // a false story: find its author
    // a criminal case, about real secrets
    Bribe,   // pay everybody who knows, once more
    Confess,
    Cover,   // pull strings: less suspicion
    Accuse,  // from jail, before the judge
    Plead,   // an innocent in jail: out one week earlier
    // press only
    Check,
    Endorse,
    Donate, // the press gives money to a candidate
    Spotlight,
    Comeback,
}

impl Act {
    /// A new floor, honest or not.
    pub fn builds(self) -> bool {
        matches!(self, Act::Build | Act::Favor)
    }
    /// Buying silence takes an action; the other answers are free.
    fn free(self) -> bool {
        self.answer() && self != Act::Hush || matches!(self, Act::CallOff | Act::Break | Act::Bribe | Act::Confess)
    }
    /// Something done against somebody.
    pub fn attack(self) -> bool {
        matches!(self, Act::Probe | Act::Smear | Act::Frame | Act::Raid | Act::Fan | Act::Check | Act::Dig | Act::Reveal | Act::Rig | Act::Lean)
    }
    /// Everybody knows who did it: the victim can strike back.
    pub fn open_attack(self) -> bool {
        matches!(self, Act::Probe | Act::Raid | Act::Fan | Act::Check | Act::Reveal)
    }
    /// A proposal to another candidate.
    pub fn talk(self) -> bool {
        matches!(self, Act::Pact | Act::Invite | Act::Promise | Act::Trust)
    }
    /// An answer to a story about yourself.
    pub fn answer(self) -> bool {
        matches!(self, Act::Hush | Act::Sorry | Act::Deny | Act::Sue)
    }
}

const ALL_ACTS: [Act; 53] = [
    Act::Plead,
    Act::Reveal, Act::Lean, Act::Break,
    Act::Relief,
    Act::Donate,
    Act::Cover, Act::Accuse,
    Act::Promise, Act::Trust,
    Act::CallOff, Act::Bribe, Act::Confess,
    Act::Foreign,
    Act::Recruit,
    Act::Dig,
    Act::Meeting, Act::Expert, Act::Agent, Act::Posters, Act::Propaganda, Act::Donor, Act::Kickback,
    Act::Hush, Act::Sorry, Act::Deny, Act::Sue,    Act::Invite,    Act::Rig, Act::Poll, Act::Divert,    Act::Fan, Act::Exploit,    Act::Smear, Act::Frame, Act::Raid, Act::Rally,
    Act::Campaign, Act::Build, Act::Favor, Act::Block, Act::Probe, Act::Pact, Act::Fund, Act::Deal, Act::Clean,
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
    Storm,    // campaigns convince half as many people
    Accident, // one district loses confidence in everybody
}
use Event::*;
const CRISES: [Event; 4] = [Flood, Strike, Hospital, Blackout];
const NEWS: [Event; 10] = [Polls, Grants, Audit, Boom, Festival, Baby, Leaks, Donors, Storm, Accident];

/// Events that people can bring about.
pub const STRINGS: [Event; 8] = [Strike, Polls, Grants, Audit, Festival, Leaks, Donors, Boom];

/// Themes of the public debate: jobs, housing, education, health, security, environment, sport, science,
/// culture, transport, taxes, tourism, justice, food, digital, pensions.
pub const THEMES: usize = 16;

/// Everybody holds 3 themes, and at most 2 candidates share one.
pub const HOLD: usize = 3;
pub const SHARE: usize = 3;
/// Price to replace a theme by a free one, once a week.
pub const SWAP: i32 = 2;

/// People rate each theme from 0 to 5, which is also the votes it brings each week.
/// Behind it, the heat goes from 0 to 100, and always spreads like a bell: mean, deviation.
const BELL: (f32, f32) = (50.0, 26.0);
/// Each week, how far a theme goes towards its aim (percent), and the chance of the week.
const PULL: i32 = 25;
const CHANCE: i32 = 4;
/// Chances per week, in 1000: a popular theme starts to fall, a weak one starts to rise.
const TURN: (usize, usize) = (14, 7);
const BET_PUSH: i32 = 2;
/// Extra votes for a bet on a theme in the spotlight.
const JACKPOT: i32 = 6;
/// Themes in the spotlight each week, rather popular ones, and what it adds to their rating.
const STARS: usize = 3;
const SHINE: i32 = 6;

/// Weeks during which nobody believes a candidate about a theme, after a story or a gift.
pub const DOUBT: u32 = 5;
/// Themes that somebody found guilty had better avoid: security, taxes, justice.
const GUILTY: [u8; 3] = [4, 10, 12];
/// Theme on which the gift of each company looks bad: taxes, housing, culture, environment, food, justice.
pub const GIFT: [u8; SECTORS] = [10, 1, 8, 5, 13, 12];
/// The same for each skeleton: the first field of each line of web/bones.js, where their words are too.
fn clash(b: u16) -> [u8; 2] {
    static LIST: std::sync::LazyLock<Vec<[u8; 2]>> = std::sync::LazyLock::new(|| {
        let themes = |l: &str| { let (a, b) = l.split_once('|')?.0.split_once(' ')?; Some([a.parse().ok()?, b.parse().ok()?]) };
        include_str!("../../web/bones.js").lines().filter_map(themes).collect()
    });
    LIST[b as usize]
}
/// A meeting moves the heat of its theme by this much, times the size of the hall: joke, empty, half, full.
const ECHO: [i32; 4] = [-8, -4, 1, 6];
/// Votes lost when people laugh, times the size of the hall.
const JOKE: i32 = 4;
/// Chances in 100 that a skeleton comes out during a meeting on the wrong theme.
pub const CAUGHT: usize = 25;

/// Halls for a meeting: price, weeks of preparation, votes if full, people needed.
const HALLS: [(i32, u32, i32, i32); 3] = [(3, 1, 6, 40), (7, 2, 12, 65), (12, 3, 20, 90)];
/// Influence is a share of the people of a district, out of 1000. The rest is undecided.
/// A campaign convinces a part of everybody there: a base, and more for each activist.
const CAMPAIGN: (i32, i32, i32) = (50, 23, 310); // base, per activist, at most
/// Activists needed in a district before a campaign, and how many come at once.
pub const TEAM: i32 = 2;
const RECRUITS: i32 = 3;
/// Each week, without any action: activists talk, people forget, and opinions travel
/// from the districts that touch this one, then from the whole city.
const TALK: (i32, i32) = (7, 90); // per activist, at most
const FORGET: i32 = 30;
/// Power wears out: whoever has a big share of a district loses more of it each week.
const WEAR: i32 = 200;
/// Activists paid with 1 money a week.
const PER_PAY: i32 = 7;
/// Silence costs more to the rich: each one who knows asks for a part, in percent, of their money above this.
const GREED: (i32, i32) = (15, 20);
/// Money kept for each action of the week without any cost, then the part of the rest spent every week.
const RESERVE: i32 = 10;
const IDLE: i32 = 33;
const NEAR: i32 = 120;
const CITY: i32 = 40;
/// Meridian campaigns too: people sent each time, then like a candidate, but less.
const CORP_CAMPAIGN: (i32, i32, i32) = (30, 8, 70);
/// Influence lost everywhere with a scandal, and lost by all where the city fails, in percent.
const SHAME: i32 = 12;
const ANGER: i32 = 25;
/// Influence won everywhere with help from abroad, out of 1000.
const ABROAD: i32 = 40;
/// Share needed to lead a district.
pub const LEADER: i32 = 80;
/// Money that each floor of a building brings every week to the leader alone.
const RENT: i32 = 2;
/// The company of a friend: a part of the price, and floors at once.
pub const FAVOR: (i32, u8) = (3, 2);
/// The votes and money of a district, times these, are divided by influence.
const POOL: (i32, i32) = (5, 2);
/// Each week the most influential side attracts 1 activist in 8 from the others,
/// and 1 in 10 gives up where their side does nothing.
const ATTRACT: i32 = 8;
const GIVE_UP: i32 = 10;
/// Activists needed to win one more undecided voter a week.
const PER_VOTE: i32 = 6;
/// Weeks of work of an expert or an agent.
const HIRED: u32 = 3;

impl Event {
    /// Theme that everybody talks about after this event.
    fn theme(self) -> usize {
        match self {
            Boom | Donors => 0,
            Baby | Grants => 1,
            Polls => 2,
            Hospital => 3,
            Leaks => 4,
            Flood | Storm => 5,
            Blackout => 7,
            Festival => 8,
            Strike | Accident => 9,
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

/// Spread the heat of the themes like a bell again, whatever moved them.
fn bell(heat: &mut [i32]) {
    let n = heat.len() as f32;
    let mean = heat.iter().sum::<i32>() as f32 / n;
    let wide = (heat.iter().map(|&x| (x as f32 - mean).powi(2)).sum::<f32>() / n).sqrt().max(1.0);
    heat.iter_mut().for_each(|x| *x = (BELL.0 + (*x as f32 - mean) * BELL.1 / wide).round().clamp(0.0, 100.0) as i32);
}

#[derive(Clone)]
pub struct Player {
    pub name: String,
    pub look: u32,
    pub votes: i32,
    pub money: i32,
    pub secrets: i32,
    pub dirt: Vec<Dirt>, // where the secrets come from
    pub story: Option<Story>,
    pub case: Option<Case>,
    pub peace: u32, // no new case before the end of this week
    pub lead: Option<Lead>, // a rumour that the police can follow
    pub sham: Option<Sham>, // a false case
    pub cell: Option<Cell>, // in jail for nothing
    pub agenda: u8,
    pub team: u8,
    pub press: bool,
    pub guest: bool, // easy games: the bots like to join this person
    pub hot: bool, // in the headlines since last round
    pub themes: Vec<u8>, // the themes this person holds
    pub swapped: bool,   // already replaced one this week
    pub busy: u32,       // the week when an agreement takes one action
    pub visit: Option<Visit>,
    pub bet: Option<u8>, // the theme of the week, kept until changed
    pub doubts: Vec<(u8, u32, String)>, // theme, last week, and why (a word of text.js): nobody believes them
    pub meeting: Option<(u8, u32)>, // hall, week
    pub fame: i32,       // full meetings in a row
    pub expert: u32,     // last week of the expert
    pub agent: u32,      // last week of the secret agent
    pub plot: Option<(Order, u32)>, // what a bot prepares, and when
    pub idea: Option<(Order, Option<bool>)>, // what a deputy suggests, and the answer
    pub asks: bool,      // this deputy asks before any attack
    pub informed: bool,  // paid for a real poll
    pub cred: i32,
    pub endorsed: Option<u8>,
    pub favours: Vec<(u8, i32)>, // out of the race: help given to each candidate
    pub seat: Option<u8>,        // to whom this candidate promises to be deputy
    pub first: i32,              // votes when they left the race
    pub served: i32,
    pub pacts: i32,         // weeks with a deputy
    pub boss: Option<u8>,   // the candidate this deputy works for
    pub pool: i32,          // voters of an eliminated candidate, who wait for advice
    pub trust: u32,         // no false story before the end of this week
    pub planter: Option<u8>, // who planted false evidence
    pub built: i32,
    pub bones: Vec<u16>,  // skeletons still in the closet
    pub offer: Vec<u16>,   // those to choose from at the start
    pub heat: i32,        // suspicion, 0 to 100
    pub brought: i32,     // votes that a deputy brought to the candidate
    pub covered: i32,     // times this person pulled strings
    pub record: i32,      // times found guilty
    pub jail: bool,
    pub struck: bool,     // false accusation from jail: silent for good
    pub rumours: Vec<(u8, u32)>, // spread by this person: about whom, and the week
    pub revenge: Vec<(u8, u32)>, // who looked into their affairs, and the week to answer
    pub helped: Vec<u8>,
    pub style: Option<(&'static [Act], i32)>, // what a bot prefers, see `bot::STYLES`, and how much
    pub faith: i32, // how much people believe them, 0 to 100
    pub path: Vec<(i32, i32)>, // polls and faith at the end of each week
    pub routine: i32, // weeks in a row spent mostly at people's doors
    pub fickle: u32, // times they were caught with two offers at once
    pub files: Vec<File>, // what they found about the others
    pub scars: Vec<Scar>,
    pub donors: [u32; SECTORS], // week when each company can give again
    pub carry: Option<Carry>, // in a grand final: where they come from
    pub orders: Vec<Order>,
}

impl Player {
    /// Secrets that are true: what rivals planted can be disproved.
    pub fn real(&self) -> i32 {
        (self.secrets - self.dirt.iter().filter(|d| d.0 == "planted").count() as i32).max(0)
    }
    /// The end of a career, but not of the secrets.
    fn retire(&mut self) {
        (self.story, self.hot) = (None, false);
        (self.lead, self.sham) = (None, None);
        (self.meeting, self.plot, self.idea) = (None, None, None);
        self.doubts.clear();
    }
}

#[derive(Clone, Serialize)]
pub struct District {
    pub sector: u8,
    pub level: u8,
    pub rest: u32,     // week when its people can give again
    pub inf: Vec<i32>, // activists of each player
    pub corp: i32,     // people of Meridian
    pub share: Vec<i32>, // influence of each player out of 1000, Meridian at the end
    pub was: Vec<i32>,   // the same last week
    pub near: Vec<i32>,  // what came from the other districts last week
    pub owner: Option<u8>,
    pub with: Option<u8>, // built here while cooperating with the leader: they share the rent
}

/// A bribe: its kind, the week, and the number of its funny name.
pub type Dirt = (&'static str, u32, u16);

/// A scandal that everybody will read next week, unless its victim reacts.
#[derive(Clone, Serialize, Debug)]
pub struct Story {
    pub why: &'static str, // probe, check, audit, rumour
    pub by: Option<u8>,
    pub finders: Vec<u8>, // everybody who brought it out
    pub votes: i32,
    pub base: i32, // the same without the storm
    pub storm: i32, // damage is multiplied by this
    pub secrets: i32,
    pub fake: bool,         // costs nothing
    pub author: Option<u8>, // who made up a false story; never shown
    pub dirt: Vec<Dirt>,
    pub bones: Vec<u16>, // the skeletons found
}
impl Story {
    pub fn hush(&self) -> i32 { 2 + self.votes.min(8) }
    /// An apology calms the storm: never worse than the attacks one by one.
    pub fn sorry(&self) -> i32 { ((self.votes + 1) / 2).min(self.base) }
    /// Without any answer, it all depends on how far the story goes, in percent.
    pub fn loud(&self, echo: i32) -> i32 { (self.votes * echo + 50) / 100 }
    /// Secrets that a lie leaves behind: nothing to pay today, but each big story needs more lies.
    pub fn lies(&self) -> i32 {
        if self.fake { 0 } else { 3 + self.storm.ilog2() as i32 }
    }
}

/// What a deputy brought to the candidate. Only their team can see it.
#[derive(Clone, Serialize, Debug)]
pub struct Aid {
    pub p: u8,
    pub what: &'static str,
    pub t: u8, // district or person
    pub votes: i32,
    pub money: i32,
}

/// Skeletons in the closet: old stories, 160 small ones, 160 medium ones, then 160 big ones.
/// Enough for 32 people who choose among 15 each, without ever reading the same one.
/// Each of the three sizes: money it once brought, votes lost if a rival digs it up.
pub const BONES: usize = 480;
const BONE: [(i32, i32); 3] = [(2, 6), (4, 10), (7, 16)];
/// How big a skeleton is: 0, 1 or 2.
pub fn bulk(b: u16) -> usize {
    b as usize * BONE.len() / BONES
}
/// Skeletons of each size that a player can choose from.
const OFFER: usize = 5;
const DIG_GAIN: i32 = 2;
/// How much people believe a new candidate, and what comes back each quiet week.
pub const FAITH: i32 = 80;
const HEAL: i32 = 3;
/// Belief lost: a scandal without skeleton, a skeleton (the smallest, and more for each size),
/// a step of a case, a trial, a broken word, a lie found out.
const BLOW: i32 = 8;
const BLOW_BONE: (i32, i32) = (12, 6);
const BLOW_TRIAL: i32 = 30;
const BLOW_WORD: i32 = 12;
const BLOW_LIE: i32 = 6;
/// People get tired of the same visits: strength lost each week in a row, in percent, and at most.
const BORED: (i32, i32) = (10, 50);
/// Influence won in the whole city by a full meeting of each size, and by posters, out of 1000.
const FAME: [i32; 3] = [20, 40, 65];
const SEEN: [i32; 3] = [8, 17, 28];
/// Money for those who finish their week in the first half of the time.
pub const QUICK: i32 = 2;
/// A storm: each other kind of attack on the same person in the same week doubles the damage,
/// up to this share of their votes.
const STORM: i32 = 4;
/// Flames and rumours also cost this percentage of the votes; skeletons 1 to 3.
const WOUND: i32 = 2;
/// Percentage of the votes cast needed to stay for the second round, as in French cities.
pub const QUALIFY: i32 = 10;

/// Votes that any district brings to its leader each week.
pub const LEAD: i32 = 2;

/// Votes for taking a district back from Meridian.
const FREED: i32 = 4;

/// Posters, for each budget: price, and votes if everybody was undecided.
const POSTERS: [(i32, i32); 3] = [(3, 3), (6, 6), (10, 9)];
const PROPAGANDA: i32 = 10;
/// A gift to the city: money, then points of health. In a crisis, it also counts as this many points of help for each 10 money.
const RELIEF: [(i32, i32); 3] = [(10, 2), (20, 5), (30, 10)];
const RESCUE: i32 = 6;
/// Votes for each point of health repaired by a gift.
const THANKS: i32 = 2;
/// Credibility for a gift, and again for each point of health repaired.
const PRAISE: i32 = 2;
/// Weeks before the same company gives again.
const DONOR_REST: u32 = 5;
/// Legal gift of the people of a district to whoever leads it, for each size of its buildings.
const GIFTS: [i32; 4] = [5, 8, 11, 15];
/// From this size, the donors are so big that people talk about it.
const BIG: u8 = 2;
/// Dirty money: a small, medium or big deal; a commission, and more for each district led in the sector.
pub const DEALS: [i32; 3] = [7, 15, 30];
const COMMISSION: (i32, i32) = (22, 8);
/// The same rule for all dirty money, won or paid as a bribe: one secret for each 7 money.
pub fn traces(money: i32) -> i32 {
    ((money + 3) / 7).max(1)
}
/// New secrets are better hidden than old stories, this many times.
const HIDDEN: usize = 6;
/// Points lost at the end for each secret.
const SPOT: i32 = 3;
/// Coming clean means giving the money back with interest: this much for a fresh skeleton, and how many times a week.
/// Only while it is recent: this many weeks. Old stories stay in the closet: money does not buy the past.
pub const PAY_BACK: (i32, usize, u32) = (9, 3, 3);

/// Real secrets become a case: the press first, then the police, then a judge, then the trial.
#[derive(Clone, Serialize, Debug)]
pub struct Case {
    pub step: i32, // 1 press, 2 police, 3 judge
    pub left: i32, // payments needed to bury it
    pub why: &'static str,
    pub by: Option<u8>,
    pub finders: Vec<u8>, // everybody who brought it out
    pub paid: i32, // for silence, so far
    pub charges: Vec<Dirt>, // what the case is about, and what rivals brought since: each one after the first adds a quarter to the penalties
    pub trail: Vec<(u32, &'static str, Option<u8>, i32)>, // week, what happened, by whom, step after it
    pub bought: i32, // bribes paid by rivals: each adds as much again to the price of silence and to the penalties
}
impl Case {
    /// Quarters added to the penalties.
    pub fn extra(&self) -> i32 {
        (self.charges.len() as i32 - 1).clamp(0, CHARGES)
    }
}
/// Charges that count after the first one.
const CHARGES: i32 = 4;
/// Share of the votes that a trial costs for each secret, and at most, in percent.
const HARM: (i32, i32) = (5, 60);
/// Price to bribe the police or the judge against somebody.
const LEAN: i32 = 30;
/// Payments to bury a new case, and chances in 100 that somebody talks after each one.
const BURY: i32 = 2;
const LEAK: usize = 30;
/// Chances to find secrets: at least, and more for each one.
const FIND: (i32, i32) = (20, 8);
/// Weeks of peace once it is buried.
const PEACE: u32 = 3;

/// An attack of the last weeks, for the barometer.
#[derive(Clone, Copy, Debug)]
pub struct Deed {
    pub p: u8,
    pub a: Act,
    pub t: u8,
    pub week: u32,
}

/// Votes and money that every deputy brings each week.
const HELP: (i32, i32) = (2, 3);

/// One line of the round report. The client owns the words (EN/FR).
#[derive(Clone, Serialize, Debug)]
pub struct Line {
    pub tale: Option<(&'static str, u16)>, // the bribe it is about
    pub k: &'static str,
    pub p: Option<u8>,
    pub t: Option<u8>,
    pub n: i32,
}
impl Line {
    /// Only for the eyes of `p` and their team.
    fn quiet(&self) -> bool { matches!(self.k, "dig" | "dig_new" | "dug" | "search_no") }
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
    pub firsts: Vec<u8>,
    pub mayor: Option<u8>,
    pub deputies: Vec<Deputy>,
    pub early: Option<i32>, // elected at the first round, with this percentage
    pub broken: Option<u8>, // the mayor had promised them a seat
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
    pub cols: usize, // districts of each sector
    pub city: i32,
    pub players: Vec<Player>,
    pub districts: Vec<District>,
    pub corp: bool, // does Meridian play?
    pub qualify: i32, // % of the votes cast to stay for the second round
    pub corp_votes: i32,
    pub corp_ads: i32, // votes Meridian buys each round, 0 in easy games
    pub corp_targets: Vec<u8>, // announced one round ahead
    pub guess: Vec<(usize, usize)>, // before the campaign, only polls: rating, chances in 100 that it is right
    pub draft: Vec<u8>,        // whose turn it is to choose a theme, then the next ones
    pub deck: Vec<Event>,      // deck[round-1] is the current event
    pub debate: Vec<i32>,      // heat of each theme, 0 to 100
    pub aim: Vec<i32>,         // where each theme is going
    pub boom: Vec<u8>, // the themes in the spotlight this week, still unknown
    pub shone: Vec<u8>, // those of last week
    pub deeds: Vec<Deed>,
    pub struck: Option<u8>,    // district of this week's accident
    pub accepted: Vec<(u8, u8)>, // proposals accepted this week by bots: from, to
    pub letters: Vec<Letter>,    // proposals to people
    pub truces: Vec<Truce>,
    pub people: Vec<bool>,       // who answers before the week; the others are bots
    spoils: Vec<(usize, i32)>, // votes won by those who brought a scandal out
    early: Vec<(usize, &'static str, i32, i32)>, // votes and money that came before the week
    pub polls: Vec<i32>,       // published votes: approximate, sometimes faked
    pub extra_need: i32,       // trouble sent by another table
    pub free_probe: bool,
    pub rumour: i32, // shady deals made last round, anonymous
    pub log: Vec<Line>,
    tales: Vec<&'static str>, // each bribe has its own funny name: how many of each kind so far
    pub ripples: Vec<Ripple>, // to send, emptied by the hub
    pub inbox: Vec<Ripple>,   // received, applied at the end of the round
    pub starters: usize,
    pub aid: Vec<Aid>, // what the deputies did this week
    doomed: usize, // candidates who leave at the end of this week
    pub electors: i32, // all the voters: undecided at first
    pub ledger: Vec<Vec<(&'static str, i32, i32)>>, // why votes and money changed this week
    snap: Vec<(i32, i32)>,
    pub city_was: i32,
    pub city_why: Vec<(&'static str, i32)>,
    pub crew_why: Vec<Vec<(&'static str, i32)>>, // why the activists of each player changed
    pub outcome: Option<Outcome>,
    pub rng: Rng,
}

impl Game {
    pub fn new(names: &[(String, u32)], mode: Mode, rounds: u32, size: usize, actions: usize, seed: u64) -> Game {
        let mut rng = Rng(seed);
        let n = names.len();
        let mut agendas: Vec<u8> = (0..8).collect();
        rng.shuffle(&mut agendas);
        let players: Vec<Player> = names
            .iter()
            .enumerate()
            .map(|(i, (name, look))| Player {
                name: name.clone(),
                look: *look,
                votes: 5,
                money: 15,
                guest: false,
                secrets: 0,
                dirt: vec![],
                story: None,
                case: None,
                lead: None,
                sham: None,
                cell: None,
                peace: 0,
                // Nobody can stand down in the other modes.
                agenda: match agendas[i % 8] {
                    5 if mode != Mode::Rivals || n < 3 => 4,
                    3 if (30..40).contains(&size) => 7, // no Services there
                    a => a,
                },
                team: (i % 2) as u8,
                press: false,
                hot: false,
                themes: vec![],
                doubts: vec![],
                swapped: false, busy: 0, visit: None,
                bet: None,
                meeting: None,
                fame: 0,
                expert: 0,
                agent: 0,
                plot: None,
                idea: None,
                asks: false,
                informed: false,
                cred: 0,
                endorsed: None,
                served: 0,
                pacts: 0,
                boss: None,
                pool: 0,
                trust: 0,
                planter: None,
                built: 0,
                bones: vec![],
                offer: vec![],
                favours: vec![], seat: None, first: 0, heat: 0, brought: 0, covered: 0, record: 0, jail: false, struck: false, rumours: vec![], revenge: vec![], helped: vec![], files: vec![], style: None, faith: FAITH, path: vec![], routine: 0, fickle: 0, scars: vec![], donors: [0; SECTORS], carry: None,
                orders: vec![],
            })
            .collect();
        // From 3 x 3 to 6 x 6 districts: two digits, sectors then districts of each. One digit: 4 sectors. 0 = automatic
        let size = match size { 0 => if n <= 4 { 43 } else { 44 }, 1..=9 => 40 + size, _ => size };
        // Two districts each, or nearly.
        let size = if n > 24 { 69 } else if n > 16 { 68 } else if n > 12 { 66 } else if n > 8 { size.max(55) } else { size };
        let (sectors, columns) = ((size / 10).clamp(3, SECTORS), (size % 10).clamp(3, 9));
        // A bigger city gives more actions.
        let tiles = sectors * columns;
        let auto = [(12, 4), (16, 5), (20, 6), (25, 7)].iter().find(|x| tiles <= x.0).map_or(8, |x| x.1);
        let actions = if actions == 0 { auto } else { actions.clamp(2, 8) };
        let districts = (0..tiles)
            .map(|i| District {
                sector: (i / columns) as u8,
                level: 0,
                rest: 0,
                inf: vec![0; n],
                share: vec![0; n + 1],
                was: vec![0; n + 1],
                near: vec![0; n + 1],
                corp: 0,
                owner: None,
                with: None,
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
            if matches!(deck[i], Audit | Leaks | Accident) {
                if let Some(j) = (calm + 1..deck.len()).find(|&j| NEWS.contains(&deck[j]) && !matches!(deck[j], Audit | Leaks | Accident)) {
                    deck.swap(i, j);
                } else {
                    deck[i] = Festival;
                }
            }
        }
        // A few popular themes, a few weak ones, most of them in between.
        let mut debate: Vec<i32> = (0..THEMES).map(|_| rng.bell(100)).collect();
        bell(&mut debate);
        let mut g = Game {
            aim: debate.clone(),
            debate,
            boom: vec![],
            shone: vec![],
            deeds: vec![],
            struck: None,
            accepted: vec![],
            letters: vec![],
            truces: vec![],
            people: vec![],
            spoils: vec![],
            early: vec![],
            polls: vec![5; n],
            mode,
            round: 1,
            rounds,
            actions,
            cols: columns,
            city: 8,
            players,
            districts,
            corp: true,
            qualify: QUALIFY,
            corp_votes: 5,
            corp_ads: 3,
            corp_targets: vec![],
            guess: vec![],
            draft: vec![],
            deck,
            extra_need: 0,
            free_probe: false,
            rumour: 0,
            log: vec![],
            tales: vec![],
            ripples: vec![],
            inbox: vec![],
            starters: n,
            aid: vec![],
            doomed: 0,
            electors: rounds as i32 * (n as i32 + 1) * (9 + rounds as i32 / 2 + (rounds as i32 - 12).max(0) / 2)
                * (100 + 4 * (tiles as i32 - 16).max(0)) / 100, // more people in a big city
            ledger: vec![vec![]; n],
            snap: vec![],
            city_was: 8,
            city_why: vec![],
            crew_why: vec![vec![]; n],
            outcome: None,
            rng,
        };
        // Everybody starts at home, with a few friends.
        let mut homes: Vec<usize> = (0..g.districts.len()).collect();
        g.rng.shuffle(&mut homes);
        for p in 0..n {
            let d = &mut g.districts[homes[p]];
            (d.inf[p], d.share[p], d.was[p]) = (4, 100, 100);
        }
        g.update_owners();
        g.aim_corp();
        g.deal(seed, 0);
        g
    }

    /// A latecomer joins as a journalist.
    pub fn add_press(&mut self, name: String, look: u32) -> usize {
        let mut p = self.players[0].clone();
        p = Player {
            name, look, votes: 0, money: 0, guest: false, secrets: 0, dirt: vec![], story: None, case: None, lead: None, sham: None, cell: None, peace: 0, press: true, hot: false, themes: vec![], doubts: vec![], swapped: false, busy: 0, visit: None, bet: None, meeting: None, fame: 0, expert: 0, agent: 0, plot: None, idea: None, asks: false, informed: false, cred: 0, endorsed: None,
            served: 0, pacts: 0, boss: None, pool: 0, trust: 0, planter: None, built: 0, bones: vec![], offer: vec![], favours: vec![], seat: None, first: 0, heat: 0, brought: 0, covered: 0, record: 0, jail: false, struck: false, rumours: vec![], revenge: vec![], helped: vec![], files: vec![], style: None, faith: FAITH, path: vec![], routine: 0, fickle: 0, scars: vec![], donors: [0; SECTORS], carry: None, orders: vec![], agenda: p.agenda, team: 2,
        };
        self.players.push(p);
        self.polls.push(0);
        self.ledger.push(vec![]);
        for d in &mut self.districts {
            let n = d.inf.len();
            d.inf.push(0);
            d.share.insert(n, 0);
            d.was.insert(n, 0);
            d.near.insert(n, 0);
        }
        self.crew_why.push(vec![]);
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
    pub fn sectors(&self) -> usize {
        self.districts.len() / self.cols
    }
    /// Does player `p` lead this place?
    pub fn has(&self, p: usize, place: Place) -> bool {
        let cols = self.cols;
        place.1 < cols && place.0 < self.sectors() as u8 && self.districts[place.0 as usize * cols + place.1].owner == Some(p as u8)
    }

    /// Size of the largest group of touching districts, any shape.
    pub fn block(&self, p: u8) -> usize {
        let cols = self.cols;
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
        (n * 13 + 9) / 10 * self.actions as i32 / 4 + 1 + self.extra_need
    }

    pub fn cost(&self, o: Order) -> i32 {
        match o.a {
            Act::Campaign | Act::Block => 2,
            Act::Recruit => 3,
            Act::Build | Act::Favor => {
                let level = self.districts.get(o.t as usize).map_or(0, |d| d.level as i32);
                let grant = if self.event() == Grants { 2 } else { 0 };
                3 + 3 * level - grant
            }
            Act::Probe => if self.free_probe || self.event() == Leaks { 0 } else { 2 },
            Act::Serve | Act::Export => 3,
            // Dirty tricks, from the smallest to the biggest.
            Act::Smear | Act::Propaganda => 7,
            Act::Rig | Act::Twist => 10,
            Act::Frame => 15,
            Act::Fan | Act::Poll | Act::Divert => 2,
            Act::Expert => 3,
            Act::Meeting => HALLS[(o.t as usize / THEMES).min(2)].0,
            Act::Posters => POSTERS[(o.t as usize).min(2)].0,
            Act::Relief => RELIEF[(o.t as usize).min(2)].0,
            Act::Dig | Act::Agent => 4,
            Act::Donate => DONATE.0,
            Act::Raid => 4,
            Act::Lean => LEAN,
            Act::Rally => if self.event() == Festival { 1 } else { 3 },
            _ => 0,
        }
    }

    pub fn price(&self, p: usize, o: Order) -> i32 {
        if o.a.builds() {
            let full = (self.cost(o) + self.floors(p) - self.has(p, TECH) as i32).max(0);
            return if o.a == Act::Favor { full / FAVOR.0 } else { full };
        }
        // The press does not pay to change the news.
        let base = self.cost(o);
        let off = match o.a {
            _ if self.owed(p, o) => base,
            Act::Probe if self.has(self.side(p), ARCHIVES) => base,
            Act::Cover => -self.cover_price(p),
            Act::Twist if self.players[p].press => base,
            Act::Campaign if self.has(p, STATION) => 1,
            Act::Rally if self.has(p, RIVERSIDE) => 2,
            Act::Raid if self.has(self.side(p), POLICE) => base,
            Act::Sue => -3,
            Act::Bribe => -self.toll(p),
            Act::Hush => -self.hush(p),
            _ => 0,
        };
        (base - off).max(0)
    }

    /// Floors in the districts that `p` leads. Each one makes the next ones 1 more expensive.
    pub fn floors(&self, p: usize) -> i32 {
        self.districts.iter().filter(|d| d.owner == Some(p as u8)).map(|d| d.level as i32).sum()
    }

    /// The skeletons that `p` can still get rid of by coming clean, in the order they go, with their price:
    /// what others planted, then the fresh ones, the most urgent first. After a few weeks, it is too late.
    /// A rigged building is there for all to see: it costs more, like a new floor.
    pub fn amends(&self, p: usize) -> Vec<(i32, Dirt)> {
        let mut l: Vec<_> = self.players[p].dirt.iter().copied()
            .filter(|d| d.0 == "planted" || d.1 > 0 && self.round <= d.1 + PAY_BACK.2)
            .map(|d| (if d.0 == "planted" { 0 } else if d.0 == "favor" { PAY_BACK.0 + self.floors(p) } else { PAY_BACK.0 }, d)).collect();
        l.sort_by_key(|&(price, d)| (price, d.1));
        l
    }
    /// Money that these orders cost all together.
    pub fn spent(&self, p: usize, list: &[Order]) -> i32 {
        let times = list.iter().filter(|o| o.a == Act::Clean).count();
        list.iter().map(|o| self.price(p, *o)).sum::<i32>() + if times > 0 { self.amends(p).iter().take(times).map(|c| c.0).sum() } else { 0 }
    }

    /// Actions of `p` this week.
    pub fn max(&self, p: usize) -> usize {
        let q = &self.players[p];
        if q.struck { 0 } else if q.jail { 1 } else if q.cell.is_some() { CELL } else if q.press { ((self.actions + 1) / 2).max(2) } else { self.actions - (q.busy == self.round) as usize }
    }
    /// Can player `p` add order `o` to `list`?
    pub fn allowed(&self, p: usize, list: &[Order], o: Order, linked: bool) -> bool {
        let me = &self.players[p];
        let t = o.t as usize;
        let person = t < self.players.len() && t != p && !self.players[t].press;
        let district = t < self.districts.len();
        let same = list.iter().filter(|x| **x == o).count();
        let twice = list.iter().any(|x| x.a == o.a);
        if list.iter().filter(|x| !x.a.free()).count() >= if o.a.free() { 99 } else { self.max(p) + self.avenge(p).len() } {
            return false;
        }
        if self.spent(p, list) + if o.a == Act::Clean { self.spent(p, &vec![o; same + 1]) - self.spent(p, &vec![o; same]) } else { self.price(p, o) } > me.money {
            return false;
        }
        if o.a.answer() {
            let sue = me.sham.as_ref().map_or(false, |s| !s.sued) || me.story.as_ref().map_or(false, |s| s.fake);
            return if o.a == Act::Sue { sue } else { me.story.is_some() } && !list.iter().any(|x| x.a.answer());
        }
        if matches!(o.a, Act::Bribe | Act::Confess) {
            return me.case.is_some() && !list.iter().any(|x| matches!(x.a, Act::Bribe | Act::Confess));
        }
        // In jail: one voice, before the judge.
        if me.jail || o.a == Act::Accuse {
            return me.jail && !me.struck && o.a == Act::Accuse && t < self.players.len() && t != p && !self.players[t].jail;
        }
        // Innocent, and in jail: no meeting, no agreement, but a voice.
        if o.a == Act::Plead {
            return !twice && me.cell.as_ref().map_or(false, |c| !c.cried);
        }
        if me.cell.is_some() && (o.a.talk() || matches!(o.a, Act::Meeting | Act::Rally)) {
            return false;
        }
        if o.a == Act::Cover {
            return !twice && me.case.is_none() && me.real() > 0 && me.heat > 0;
        }
        // Not in the open against somebody you cooperate with. In the shadows, it happens.
        if o.a.open_attack() && t < self.players.len() && self.friends(self.side(p), t) {
            return false;
        }
        // Secrets do not disappear with a career.
        if matches!(o.a, Act::Probe | Act::Raid | Act::Lean) && t < self.players.len() && self.players[t].press {
            let open = same == 0 && self.round > quiet(self.rounds) && !self.players[t].jail && self.side(t) != self.side(p) && (!me.press || me.boss.is_some()) && self.mode != Mode::Coop;
            return open && self.taken(p, o).is_none() && match o.a {
                Act::Raid => !twice && self.brings(p, t),
                Act::Lean => me.case.is_none() && self.corrupt(t),
                _ => true,
            };
        }
        if o.a == Act::Break {
            return same == 0 && t < self.players.len() && self.bound(p, t);
        }
        if o.a == Act::CallOff {
            return me.meeting.is_some() && !twice;
        }
        if person && self.taken(p, o).is_some() {
            return false;
        }
        // The campaign starts gently.
        let attack = o.a.attack() && (o.a != Act::Rig || t != p);
        let digs = o.a == Act::Twist && STRINGS.get(t).map_or(false, |e| matches!(e, Audit | Leaks));
        if attack && self.round <= quiet(self.rounds) || digs && self.round < quiet(self.rounds) {
            return false;
        }
        // People answer the week after: not once the vote is over.
        if o.a.talk() && self.people.get(t) == Some(&true) && (self.round >= self.rounds || matches!(o.a, Act::Promise | Act::Trust) && self.due_from(self.round + 1) <= self.round + 1) {
            return false;
        }
        let press_act = matches!(o.a, Act::Check | Act::Endorse | Act::Donate | Act::Spotlight | Act::Comeback);
        // People who cooperate do not campaign against each other.
        if matches!(o.a, Act::Recruit | Act::Campaign) && district && self.friendly(p, t) {
            return false;
        }
        // A deputy campaigns, pays and works for the candidate.
        if me.boss.is_some() {
            return match o.a {
                Act::Recruit => district && same == 0,
                Act::Campaign => district && same == 0 && self.districts[t].inf[self.side(p)] >= TEAM,
                Act::Block => district && same == 0,
                Act::Fund | Act::Serve => true,
                // Their own career is over: they can do the dirty work, as long as they can pay.
                Act::Probe | Act::Fan | Act::Smear | Act::Frame | Act::Raid | Act::Dig | Act::Reveal | Act::Lean => {
                    let ok = person && me.boss != Some(o.t) && same == 0;
                    ok && match o.a {
                        Act::Fan => self.players[t].hot,
                        Act::Lean => self.corrupt(t),
                        Act::Raid => !twice && self.brings(p, t),
                        Act::Probe => true,
                        Act::Dig => self.unknown(p, t) > 0,
                        Act::Reveal => self.loaded(p, t),
                        _ => self.round > self.players[t].trust,
                    }
                }
                _ => false,
            };
        }
        if press_act != me.press && o.a != Act::Twist && o.a != Act::Pact {
            return false;
        }
        let rival = person && self.mode != Mode::Coop && !(self.mode == Mode::Teams && self.players[t].team == me.team);
        match o.a {
            Act::Recruit => district && same == 0,
            // Somebody has to knock on the doors.
            Act::Campaign => district && same == 0 && self.districts[t].inf[p] >= TEAM,
            Act::Build | Act::Favor => {
                // You lead it, or you campaign there first and hope to.
                let mine = district && (self.districts[t].owner == Some(p as u8) || self.friendly(p, t) || list.contains(&Order { a: Act::Campaign, t: o.t }));
                mine && !list.iter().any(|x| x.a.builds() && x.t == o.t) && self.districts[t].level < 3
            }
            Act::Block => district && same == 0,
            Act::Probe => rival && same == 0,
            Act::Dig => rival && same == 0 && self.unknown(p, t) > 0,
            Act::Reveal => rival && same == 0 && self.loaded(p, t),
            // Nobody believes a second false story so soon.
            Act::Smear | Act::Frame => rival && same == 0 && self.round > self.players[t].trust,
            Act::Rig => !twice && self.mode != Mode::Coop && (rival || t == p),
            Act::Divert => !twice && t < THEMES,
            Act::Fan => rival && same == 0 && self.players[t].hot,
            // Not while having a case too: the judge is watching.
            Act::Lean => rival && same == 0 && me.case.is_none() && self.corrupt(t),
            Act::Exploit => !twice && self.event().crisis().is_some() && self.mode != Mode::Coop,
            // The police only listen to those who lead a Services district, and bring a proof.
            Act::Raid => rival && !twice && self.brings(p, t),
            Act::Twist => !twice && t < STRINGS.len() && self.next_event().map_or(false, |e| e != STRINGS[t]),
            // One proposal of each kind per week, and one per person.
            Act::Pact | Act::Invite | Act::Promise | Act::Trust => person && !twice && !list.iter().any(|x| x.a.talk() && x.t == o.t)
                && self.possible(&Letter { from: p as u8, to: o.t, kind: o.a, yes: None, void: "" }),
            // Too late once there is a case.
            // Once even with nothing to hide, then once for each skeleton.
            Act::Clean => me.case.is_none() && same < PAY_BACK.1 && (same == 0 || same < self.amends(p).len()),
            Act::Poll | Act::Rally | Act::Export => !twice && (o.a != Act::Export || linked),
            Act::Check => person && same == 0 && self.mode != Mode::Coop,
            Act::Endorse => person && !twice,
            Act::Donate => person && same == 0 && self.mode != Mode::Coop,
            Act::Spotlight => district && same == 0,
            Act::Comeback => !twice && me.cred >= COMEBACK && self.first_vote().map_or(true, |v| self.round <= v),
            Act::Fund | Act::Serve => true,
            Act::Deal => t < DEALS.len() && same == 0,
            Act::Meeting => !twice && t < 3 * THEMES && me.meeting.is_none() && me.themes.contains(&(o.t % THEMES as u8)) && self.round + HALLS[t / THEMES].1 <= self.rounds,
            Act::Expert => !twice && self.round >= me.expert,
            Act::Agent => !twice && self.round >= me.agent && self.mode != Mode::Coop,
            Act::Posters => !twice && t < POSTERS.len(),
            // In a crisis, more money is more help. Without one, no gift larger than what is broken.
            Act::Relief => !twice && t < RELIEF.len() && (self.need() > 0 || self.city + if t > 0 { RELIEF[t - 1].1 } else { 0 } < MAX_CITY),
            Act::Propaganda | Act::Foreign => !twice,
            Act::Donor => district && same == 0 && self.districts[t].owner == Some(p as u8) && self.round >= self.districts[t].rest,
            // Only somebody with power there can give them a contract.
            Act::Kickback => !twice && t < self.sectors() && self.round >= me.donors[t] && self.owned(p as u8, Some(o.t)) > 0,
            Act::Hush | Act::Sorry | Act::Deny | Act::Sue | Act::CallOff | Act::Break | Act::Bribe | Act::Confess | Act::Cover | Act::Accuse | Act::Plead => false, // see above
        }
    }

    /// First come, first served, while everybody is planning: why is this one already gone?
    /// The police come once, and a team does not do the same thing twice.
    pub fn taken(&self, p: usize, o: Order) -> Option<&'static str> {
        if !matches!(o.a, Act::Dig | Act::Reveal | Act::Raid | Act::Probe | Act::Fan | Act::Smear | Act::Frame | Act::Lean) {
            return None;
        }
        // A suggestion that was accepted is a plan too.
        let same = |q: usize| self.players[q].orders.contains(&o) || self.players[q].idea == Some((o, Some(true)));
        let who: Vec<_> = (0..self.players.len()).filter(|&q| q != p && same(q)).collect();
        if who.iter().any(|&q| self.side(q) == self.side(p)) {
            return Some("ally");
        }
        // The same people, the same victim: nobody listens before some weeks.
        if o.a == Act::Smear && (0..self.players.len()).any(|q| self.side(q) == self.side(p) && self.players[q].rumours.iter().any(|r| r.0 == o.t && self.round < r.1 + SCAR)) {
            return Some("told");
        }
        let places = match o.a {
            Act::Raid | Act::Lean => 1,
            _ => usize::MAX,
        };
        (!who.is_empty() && who.len() >= places).then_some("gone")
    }

    /// Keep only the legal orders, in the sequence given.
    pub fn set_orders(&mut self, p: usize, wanted: &[Order], linked: bool) {
        let mut ok = vec![];
        for o in wanted.iter().take(3 * self.actions + 6) {
            if self.allowed(p, &ok, *o, linked) {
                ok.push(*o);
            }
        }
        self.players[p].orders = ok;
    }

    /// The theme of the week: a free bet on what people will talk about.
    pub fn bet(&mut self, p: usize, t: u8) {
        if self.players[p].themes.contains(&t) || self.take(p, t) {
            self.players[p].bet = Some(t);
        }
    }
    /// The themes that will be in the spotlight: mostly popular ones, sometimes a surprise.
    fn stars(&mut self) -> Vec<u8> {
        let mut list = vec![];
        while list.len() < STARS {
            let tickets: Vec<u8> = (0..THEMES as u8).filter(|t| !list.contains(t)).flat_map(|t| vec![t; (self.level(t as usize) + 1).pow(3)]).collect();
            list.push(tickets[self.rng.below(tickets.len())]);
        }
        list
    }
    /// Can `p` have this theme? Not if three others already do.
    pub fn free(&self, p: usize, t: u8) -> bool {
        let holders = self.active().into_iter().filter(|&q| self.players[q].themes.contains(&t)).count();
        (t as usize) < THEMES && !self.players[p].press && !self.players[p].themes.contains(&t) && holders < self.share()
    }
    /// Candidates on the same theme, at most: more on a big map, so that everybody finds three.
    pub fn share(&self) -> usize {
        (SHARE + (self.starters > 8) as usize).max(3 * self.starters / THEMES + 1)
    }
    fn take(&mut self, p: usize, t: u8) -> bool {
        let ok = self.free(p, t) && self.players[p].themes.len() < HOLD;
        if ok {
            self.players[p].themes.push(t);
        }
        ok
    }
    /// Before the first week, each takes one theme in turn; every other round goes backwards.
    pub fn start_draft(&mut self) {
        // The polls may be wrong, more or less often, by 1 or 2 points.
        self.guess = (0..THEMES).map(|t| {
            let (real, sure) = (self.level(t) as i32, 50 + 10 * self.rng.below(5));
            let wrong = [-2, -1, -1, 1, 1, 2][self.rng.below(6)];
            let shown = if self.rng.below(100) < sure { real } else if (0..=5).contains(&(real + wrong)) { real + wrong } else { real - wrong };
            (shown as usize, sure)
        }).collect();
        let mut order: Vec<u8> = self.active().iter().map(|&p| p as u8).collect();
        self.rng.shuffle(&mut order);
        let back: Vec<u8> = order.iter().rev().copied().collect();
        self.draft = (0..HOLD).flat_map(|k| if k % 2 == 0 { order.clone() } else { back.clone() }).collect();
    }
    /// The one whose turn it is takes a theme.
    pub fn pick(&mut self, p: usize, t: u8) {
        if self.draft.first() == Some(&(p as u8)) && self.take(p, t) {
            self.draft.remove(0);
            // Speak about the most popular one, until told otherwise.
            self.players[p].bet = self.players[p].themes.iter().copied().max_by_key(|&t| self.seen(t as usize));
        }
    }
    /// The theme that `p` can give up: the least useful, but not the one of the week, nor of a meeting.
    pub fn spare(&self, p: usize) -> Option<u8> {
        let q = &self.players[p];
        let used = |t: u8| q.bet == Some(t) || self.tied(p, t);
        q.themes.iter().copied().filter(|&t| q.themes.len() == HOLD && !used(t)).min_by_key(|&t| if self.doubt(p, t).is_some() { -1 } else { self.debate[t as usize] })
    }
    /// A meeting is announced on this theme, or a cooperation needs it.
    pub fn tied(&self, p: usize, t: u8) -> bool {
        let q = &self.players[p];
        let partner = self.truce(p).map(|x| if x.lead as usize == p { x.other } else { x.lead } as usize);
        partner.map_or(false, |b| self.common(p, b) == [t]) || q.meeting.map_or(false, |m| m.0 % THEMES as u8 == t) || q.orders.iter().any(|o| o.a == Act::Meeting && o.t % THEMES as u8 == t)
    }
    /// Replace that theme, or the one that `p` gives up.
    pub fn swap(&mut self, p: usize, old: Option<u8>, t: u8) {
        let spent: i32 = self.players[p].orders.iter().map(|o| self.price(p, *o)).sum();
        let old = old.filter(|&x| self.players[p].themes.len() == HOLD && self.players[p].themes.contains(&x) && !self.tied(p, x)).or(self.spare(p));
        let Some(old) = old.filter(|_| self.free(p, t)) else { return };
        let q = &mut self.players[p];
        if !q.swapped && q.money - spent >= SWAP {
            q.themes.iter_mut().filter(|x| **x == old).for_each(|x| *x = t);
            (q.money, q.swapped) = (q.money - SWAP, true);
            if q.bet == Some(old) {
                q.bet = Some(t);
            }
        }
    }
    /// What people see: from 0 to 5.
    pub fn level(&self, t: usize) -> usize {
        (self.debate[t].max(0) as usize + 10) / 20
    }
    /// What everybody can see: polls during the draft, then the real ratings.
    pub fn seen(&self, t: usize) -> usize {
        if self.draft.is_empty() { self.level(t) } else { self.guess[t].0 }
    }
    /// Nobody believes `p` about this theme: why?
    pub fn doubt(&self, p: usize, t: u8) -> Option<&str> {
        self.players[p].doubts.iter().find(|d| d.0 == t && d.1 >= self.round).map(|d| d.2.as_str())
    }
    fn lose_faith(&mut self, p: usize, t: u8, weeks: u32, why: String) {
        let until = self.round + weeks;
        let list = &mut self.players[p].doubts;
        if !list.iter().any(|d| d.0 == t && d.1 >= until) {
            list.retain(|d| d.0 != t);
            list.push((t, until, why));
        }
    }
    /// A true story is known by all: some themes sound like a joke for a while.
    fn discredit(&mut self, p: usize, bones: &[u16], guilty: bool, weeks: u32) {
        for t in GUILTY.into_iter().filter(|_| guilty) {
            self.lose_faith(p, t, weeks, "guilty".into());
        }
        for &b in bones {
            clash(b).into_iter().for_each(|t| self.lose_faith(p, t, weeks, format!("bone{b}")));
        }
    }
    /// Is a meeting of `p` on this theme a bad idea? 2: people will laugh. 1: a skeleton could come out. And why.
    pub fn risk(&self, p: usize, t: u8) -> (u8, String) {
        let q = &self.players[p];
        if let Some(why) = self.doubt(p, t) {
            return (2, why.into());
        }
        // A story that comes out this week, unless silence is bought.
        if let Some(s) = q.story.as_ref().filter(|s| !s.fake && !q.orders.iter().any(|o| o.a == Act::Hush)) {
            if let Some(b) = s.bones.iter().find(|&&b| clash(b).contains(&t)) {
                return (2, format!("bone{b}"));
            }
        }
        if q.case.is_some() && GUILTY.contains(&t) && !q.orders.iter().any(|o| o.a == Act::Bribe) {
            return (2, "guilty".into());
        }
        q.bones.iter().find(|&&b| clash(b).contains(&t)).map_or((0, String::new()), |b| (1, format!("bone{b}")))
    }
    /// Activists of `p` in the whole city.
    pub fn crew(&self, p: usize) -> i32 {
        self.districts.iter().map(|d| d.inf[p]).sum()
    }
    /// How many people would come to a meeting on a theme now.
    fn crowd(&self, p: usize, t: u8) -> i32 {
        let q = &self.players[p];
        30 + self.crew(p).min(45) + 5 * self.owned(p as u8, None).min(6) + 8 * q.fame.min(3) + 5 * self.deputies(p).len() as i32
            + 4 * self.level(t as usize) as i32 - 20 * q.hot as i32 + 15 * self.has(p, STADIUM) as i32
    }
    /// 0 empty, 1 half full, 2 full.
    pub fn hall(&self, crowd: i32, t: usize) -> usize {
        (crowd * 10 >= HALLS[t].3 * 6) as usize + (crowd >= HALLS[t].3) as usize
    }
    /// The same, 3 if people would laugh.
    pub fn forecast(&self, p: usize, hall: usize, t: u8) -> usize {
        if self.risk(p, t).0 == 2 { 3 } else { self.hall(self.crowd(p, t), hall) }
    }
    /// Can `p` do harm to `t`?
    pub fn rival(&self, p: usize, t: usize) -> bool {
        let (a, b) = (&self.players[p], &self.players[t]);
        p != t && !b.press && self.mode != Mode::Coop && !(self.mode == Mode::Teams && a.team == b.team) && self.side(p) != t
    }

    /// The skeletons are chosen once too. What they brought at the time pays for the campaign.
    /// Other skeletons in each game: every size is dealt like a deck of cards.
    /// Cities of the same evening share one deck: `skip` people were served before.
    pub fn deal(&mut self, seed: u64, skip: usize) {
        let mut cards = Rng(seed ^ 0xB0E5);
        self.players.iter_mut().for_each(|p| p.offer.clear());
        for z in 0..BONE.len() {
            let mut deck: Vec<u16> = (0..BONES as u16).filter(|&b| bulk(b) == z).collect();
            cards.shuffle(&mut deck);
            for (i, p) in self.players.iter_mut().enumerate() {
                p.offer.extend((0..OFFER).map(|k| deck[((skip + i) * OFFER + k) % deck.len()]));
            }
        }
    }
    pub fn set_bones(&mut self, p: usize, list: &[u16]) {
        let mut l = list.to_vec();
        l.sort();
        l.dedup();
        let q = &mut self.players[p];
        if self.round == 1 && q.bones.is_empty() && q.carry.is_none() && !q.press && l.len() == 3 && l.iter().all(|b| q.offer.contains(b)) {
            q.money += l.iter().map(|&b| BONE[bulk(b)].0).sum::<i32>();
            q.bones = l;
        }
    }

    /// Themes from the most to the least discussed.
    pub fn hottest(&self) -> Vec<u8> {
        let mut l: Vec<u8> = (0..THEMES as u8).collect();
        l.sort_by_key(|&t| -self.debate[t as usize]);
        l
    }

    /// Week of the first vote: 85% of the campaign, the liveliest part, and two weeks at least for the second round. Only when it makes sense.
    pub fn first_vote(&self) -> Option<u32> {
        if self.mode == Mode::Rivals && self.starters >= 3 { Some(((self.rounds * 85 + 50) / 100).min(self.rounds - 2)) } else { None }
    }
    /// Votes cast, those of Meridian included. The undecided do not count.
    fn cast(&self) -> i32 {
        (self.corp_votes + self.active().iter().map(|&p| self.players[p].votes.max(0)).sum::<i32>()).max(1)
    }
    /// More than half of the votes cast: elected at once. Who, and their percentage.
    pub fn majority(&self) -> Option<(usize, i32)> {
        let cast = self.cast();
        self.active().into_iter().find(|&p| self.players[p].votes * 2 > cast).map(|p| (p, self.players[p].votes * 100 / cast))
    }
    /// Is this enough for the second round? The best two always stay.
    pub fn enough(&self, votes: i32) -> bool {
        votes * 100 >= self.qualify * self.cast()
    }
    /// First round: the best qualify, but a quarter of their voters hesitate again. The others
    /// join the press. Half of their voters pick a finalist with close ideas, the rest wait for advice.
    fn election(&mut self) {
        let mut rank = self.active();
        rank.sort_by_key(|&p| (-self.players[p].votes, -self.players[p].served, p));
        let seats = rank.iter().filter(|&&p| self.enough(self.players[p].votes)).count().max(2).min(rank.len());
        let cast = self.cast();
        let (ins, outs) = rank.split_at(seats);
        for &p in &rank {
            let v = self.players[p].votes;
            self.say(if ins.contains(&p) { "first_in" } else { "first_out" }, Some(p), Some((v.max(0) * 100 / cast) as usize), v);
        }
        for &p in ins {
            self.players[p].votes = (self.players[p].votes * 3 / 4).max(1);
        }
        self.corp_votes = self.corp_votes * 3 / 4;
        self.book("half");
        let mut moved = vec![0; self.players.len()];
        for &p in outs {
            let shared = |t: usize| 1 + 2 * self.players[p].themes.iter().filter(|x| self.players[t].themes.contains(x)).count() as i32;
            let (half, all) = (self.players[p].votes.max(0) / 2, ins.iter().map(|&t| shared(t)).sum::<i32>());
            ins.iter().for_each(|&t| moved[t] += half * shared(t) / all.max(1));
            self.dismiss(p);
            for d in &mut self.districts {
                (d.inf[p], d.share[p]) = (0, 0);
                if d.owner == Some(p as u8) {
                    d.owner = None;
                }
            }
            let q = &mut self.players[p];
            q.first = q.votes;
            q.retire();
            (q.press, q.pool, q.votes, q.money, q.cred, q.endorsed) = (true, q.votes / 2, 0, q.money / 2, 0, None);
        }
        self.update_owners();
        self.book("out");
        for &p in ins {
            self.players[p].votes += moved[p];
        }
        self.book("moved");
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

    fn stash(&mut self, p: usize, kind: &'static str, n: i32) {
        if n > 0 {
            self.tales.push(kind);
            let tale = self.tales.iter().filter(|k| **k == kind).count() as u16 + self.players[0].bones.first().copied().unwrap_or(0);
            (0..n).for_each(|_| self.hide(p, kind, tale));
        }
    }
    /// Secrets that an action leaves behind.
    pub fn sin(&self, p: usize, o: Order) -> i32 {
        let me = &self.players[p];
        match o.a {
            // A deputy takes the risk alone, and the press only tells stories.
            _ if me.press => 0,
            Act::Deal => traces(DEALS[(o.t as usize).min(2)]),
            Act::Kickback => traces(self.commission(p, o.t as usize)),
            Act::Hush => traces(self.hush(p)),
            Act::Favor => 1,
            Act::Foreign => 3 - self.has(p, EMBASSY) as i32,
            // A rumour leaves no trace; the rest does.
            Act::Lean | Act::Frame | Act::Rig | Act::Twist | Act::Exploit | Act::Propaganda => traces(self.cost(o)),
            _ => 0,
        }
    }
    fn hide(&mut self, p: usize, kind: &'static str, tale: u16) {
        self.players[p].secrets += 1;
        let week = self.round;
        self.players[p].dirt.push((kind, week, tale));
    }

    /// Last week's stories: silence was bought, or they come out now.
    /// Returns who has to resign, and whose story is over.
    fn stories(&mut self, bought: &mut Vec<(usize, Story, i32)>, found: &mut Vec<(usize, justice::Find, Option<u8>)>) -> (Vec<usize>, Vec<bool>) {
        let (mut fallen, mut over) = (vec![], vec![false; self.players.len()]);
        // As announced: before anything else moves.
        let echo: Vec<i32> = (0..self.players.len()).map(|p| self.echo(p, self.players[p].story.as_ref().and_then(|s| s.by)).0).collect();
        for p in 0..self.players.len() {
            let answer = self.players[p].orders.iter().map(|o| o.a).find(|a| a.answer());
            // The false case started by a rumour: a complaint names its author.
            let liar = if answer == Some(Act::Sue) { self.complain(p) } else { None };
            let Some(s) = self.players[p].story.take() else {
                if let Some(a) = liar {
                    self.players[p].money -= 3;
                    self.sue(p, self.side(a));
                }
                continue;
            };
            if s.fake {
                // False: nothing to lose. A complaint finds the author.
                over[p] = true;
                self.players[p].trust = self.round + 3;
                // One vote a week. After a complaint, it is over in a week.
                let sued = answer == Some(Act::Sue);
                self.scar(p, s.author, sued, Some(if sued { 1 } else { SCAR }));
                if !sued {
                    // A whole false scandal is more convincing than a rumour.
                    self.believe(p, if s.dirt.is_empty() { 0 } else { -BLOW / 2 });
                }
                match s.author.map(|a| self.side(a as usize)).filter(|&a| answer == Some(Act::Sue) && !self.players[a].press) {
                    Some(a) => self.sue(p, a),
                    None => self.say("deny_ok", Some(p), None, 0),
                }
                if answer == Some(Act::Sue) {
                    self.players[p].money -= 3;
                    // Everybody knows that it was a lie.
                    self.players[p].lead = None;
                    // But the police look everywhere.
                    let risk = self.search(p);
                    match self.searched(p) {
                        Some(f) => {
                            self.say("search", Some(p), None, 0);
                            found.push((p, f, s.author));
                        }
                        None if risk > 0 => self.say("search_no", Some(p), None, risk),
                        None => {}
                    }
                }
                continue;
            }
            let loss = match answer {
                Some(Act::Hush | Act::Deny) => 0,
                Some(Act::Sorry) => s.sorry(),
                _ => s.loud(echo[p]),
            };
            self.players[p].votes -= loss;
            if loss > 0 {
                self.shame(p, if answer == Some(Act::Sorry) { SHAME / 2 } else { SHAME * echo[p] / 100 });
            }
            if loss > 0 {
                let blow = if s.bones.is_empty() { BLOW } else { s.bones.iter().map(|&b| BLOW_BONE.0 + BLOW_BONE.1 * bulk(b) as i32).sum() };
                self.believe(p, -blow * (2 + s.storm.ilog2() as i32) * if answer == Some(Act::Sorry) { 50 } else { echo[p] } / 200);
            }
            for &b in &s.bones {
                if answer == Some(Act::Hush) {
                    // Never printed, and nobody can dig it up again. The bribe is a new secret.
                    self.silence(p, b);
                } else {
                    self.say("skeleton", Some(p), None, b as i32);
                    self.stain("skeleton", 1);
                }
            }
            if answer != Some(Act::Hush) {
                self.discredit(p, &s.bones, s.secrets > 0, if answer == Some(Act::Sorry) { DOUBT / 2 } else { DOUBT });
            }
            let line = match answer {
                Some(Act::Hush) => "hush",
                Some(Act::Sorry) => "sorry",
                Some(Act::Deny) => "deny_no",
                _ => "scandal",
            };
            if line == "deny_no" {
                self.stash(p, "lie", s.lies());
            }
            self.say(line, Some(p), None, loss);
            self.spoils(p, &s.finders, loss);
            over[p] = line == "hush";
            self.scar(p, s.by.or(s.author), s.by.is_some(), None);
            if s.secrets >= RESIGN_AT && line == "scandal" && (self.players[p].press || self.crowded()) {
                self.doomed += !self.players[p].press as usize;
                fallen.push(p);
            }
            if line == "hush" {
                let price = s.hush() + self.greed(p);
                self.players[p].money -= price;
                bought.push((p, s, price));
            }
        }
        (fallen, over)
    }

    fn sue(&mut self, p: usize, liar: usize) {
        if !self.players[liar].press {
            self.players[liar].votes -= 3;
        }
        self.players[p].votes += 2;
        self.say("sue", Some(p), Some(liar), 3);
    }

    /// People believe `p` more or less.
    fn believe(&mut self, p: usize, n: i32) {
        let q = &mut self.players[p];
        q.faith = (q.faith + n).clamp(0, 100);
    }
    /// What the words of `p` are worth, in percent: 100 for a new candidate.
    pub fn pull(&self, p: usize) -> i32 {
        60 + self.players[p].faith / 2
    }
    /// A scandal costs confidence in every district.
    fn shame(&mut self, p: usize, percent: i32) {
        for d in &mut self.districts {
            d.share[p] = d.share[p] * (100 - percent) / 100;
        }
    }

    fn heal(&mut self, why: &'static str, n: i32) {
        let n = n.min(MAX_CITY - self.city);
        if n != 0 {
            self.city += n;
            self.city_why.push((why, n));
        }
    }

    /// Corruption hurts the whole city: 1 for all the scandals of a week, 2 with a trial.
    /// Never more than 1 on a big map, where something happens every week.
    fn stain(&mut self, why: &'static str, n: i32) {
        let n = if self.starters > 8 { 1 } else { n };
        let past: i32 = self.city_why.iter().filter(|w| matches!(w.0, "case" | "trial" | "skeleton")).map(|w| -w.1).sum();
        self.heal(why, -(n - past).max(0));
    }

    /// Who acts for whom: a deputy acts for the candidate.
    pub fn side(&self, p: usize) -> usize {
        self.players[p].boss.map_or(p, |b| b as usize)
    }
    pub fn deputies(&self, p: usize) -> Vec<usize> {
        (0..self.players.len()).filter(|&i| self.players[i].boss == Some(p as u8)).collect()
    }

    /// So many candidates stay in the race: at least three until the first vote when many started.
    pub fn least(&self) -> usize {
        2 + (self.starters > 4 && self.first_vote().map_or(false, |v| self.round <= v)) as usize
    }

    /// Can the race lose one more candidate?
    pub fn crowded(&self) -> bool {
        self.active().len() > self.least() + self.doomed
    }

    /// Can `p` stand down for `t`? Two deputies each before the first vote, three after.
    /// The eliminated may join a finalist too, as long as their voters listen.
    pub fn can_join(&self, p: usize, t: usize) -> bool {
        let (a, b) = (&self.players[p], &self.players[t]);
        let runoff = self.first_vote().map_or(false, |v| self.round > v);
        self.mode == Mode::Rivals && p != t && !b.press && self.round > quiet(self.rounds) && self.round <= self.rounds
            && a.cell.is_none() && if a.press { a.boss.is_none() && a.pool > 0 } else { self.crowded() }
            && self.deputies(t).len() < 2 + runoff as usize
    }

    /// Share of the people of `p` who feel close to `t`, in percent.
    fn fans(&self, p: usize, t: usize) -> i32 {
        let shared = self.players[p].themes.iter().filter(|x| self.players[t].themes.contains(x)).count() as i32;
        (55 + 10 * shared + 5 * self.owned(p as u8, None)).min(90)
    }

    /// Share of the voters of `p` who would follow them to `t`, in percent, and how many.
    pub fn transfer(&self, p: usize, t: usize) -> (i32, i32) {
        let a = &self.players[p];
        // The first deputy brings their voters. The next ones bring half as many: a big team worries people.
        let rate = self.fans(p, t) / if self.deputies(t).is_empty() { 1 } else { 2 };
        (rate, if a.press { a.pool } else { a.votes.max(0) } * rate / 100)
    }

    /// `p` stands down: some voters follow, the others hesitate again.
    fn join(&mut self, p: usize, t: usize, more: i32) {
        let rate = (self.transfer(p, t).0 + more).min(95);
        // Activists and influence follow in full.
        let people = (self.fans(p, t) + more).min(95);
        let votes = if self.players[p].press { self.players[p].pool } else { self.players[p].votes.max(0) } * rate / 100;
        let mut moved = 0;
        let lost = if self.players[p].press { 0 } else { self.players[p].votes - votes };
        self.players[t].votes += votes;
        // Half of the campaign money follows; the rest pays for the deputy's own actions.
        let gift = self.players[p].money / 2;
        self.players[p].money -= gift;
        self.players[t].money += gift;
        for d in &mut self.districts {
            let n = d.inf[p] * people / 100;
            moved += n;
            d.inf[t] += n;
            d.share[t] += d.share[p] * people / 100;
            (d.inf[p], d.share[p]) = (0, 0);
            if d.owner == Some(p as u8) {
                d.owner = Some(t as u8);
            }
        }
        self.help(p, t);
        // Those who helped the one who stands down helped the new one.
        for i in 0..self.players.len() {
            let n = self.owes(p, i);
            self.favour(i, t, n);
        }
        self.crew_why[t].push(("join", moved));
        self.update_owners();
        let q = &mut self.players[p];
        q.retire();
        q.brought = votes;
        (q.press, q.votes, q.pool, q.cred, q.boss, q.endorsed) = (true, 0, 0, 0, Some(t as u8), Some(t as u8));
        // Their own deputies follow while there is room.
        for i in self.deputies(p) {
            let room = self.deputies(t).len() < 3;
            let new = if room { Some(t as u8) } else { None };
            (self.players[i].boss, self.players[i].endorsed) = (new, new);
        }
        self.say("join", Some(p), Some(t), votes);
        self.aid.push(Aid { p: p as u8, what: "join", t: t as u8, votes, money: gift });
        if lost > 0 {
            self.say("hesitate", Some(p), None, lost);
        }
    }

    /// Note what a deputy did for the candidate; nothing for the others.
    fn aid(&mut self, p: usize, what: &'static str, t: usize, votes: i32, money: i32) {
        if self.players[p].boss.is_some() {
            self.aid.push(Aid { p: p as u8, what, t: t as u8, votes, money });
        }
    }

    /// The candidate is out: the deputies are free again.
    fn dismiss(&mut self, p: usize) {
        for i in self.deputies(p) {
            (self.players[i].boss, self.players[i].endorsed) = (None, None);
        }
    }

    /// Voters who have not chosen yet.
    pub fn undecided(&self) -> i32 {
        (self.electors - self.corp_votes - self.active().iter().map(|&p| self.players[p].votes.max(0)).sum::<i32>()).max(0)
    }

    /// Votes won among the undecided. When few are left, some voters of the others listen too.
    fn reach(&self, n: i32) -> i32 {
        (n * self.undecided().max(self.electors * 2 / 5) + self.electors / 2) / self.electors.max(1)
    }
    /// What the people of a district give to its leader, in all legality. Build to attract bigger donors.
    pub fn gift(&self, d: usize) -> i32 {
        2 * self.districts[d].owner.map_or(false, |p| p != CORP && self.has(p as usize, FARMLAND)) as i32 + GIFTS[self.districts[d].level as usize] + (self.event() == Donors) as i32 * 3
    }
    /// What a company pays under the table.
    fn commission(&self, p: usize, sector: usize) -> i32 {
        COMMISSION.0 + COMMISSION.1 * self.owned(p as u8, Some(sector as u8)).min(3)
    }
    /// What each witness asks, on top, to somebody rich.
    fn greed(&self, p: usize) -> i32 {
        (self.players[p].money - GREED.1).max(0) * GREED.0 / 100
    }
    /// The price of silence in the papers.
    pub fn hush(&self, p: usize) -> i32 {
        self.players[p].story.as_ref().map_or(0, |s| s.hush() + self.greed(p))
    }
    /// A rich campaign has expensive habits: offices, cars, advisers.
    pub fn habits(&self, p: usize) -> i32 {
        (self.players[p].money - RESERVE * self.actions as i32).max(0) * IDLE / 100
    }
    /// The price of silence this week: everybody who knows has to be paid.
    pub fn toll(&self, p: usize) -> i32 {
        self.players[p].case.as_ref().map_or(0, |c| c.step * (3 + self.players[p].real() + self.greed(p)) * if self.has(p, COURTHOUSE) { 2 } else { 3 } * (1 + c.bought) / 3)
    }
    /// Is there somebody left to bribe in the case of `t`? Once for the police, once for the judge.
    /// Only a case that everybody knows: the press alone cannot be bought.
    pub fn corrupt(&self, t: usize) -> bool {
        self.players[t].case.as_ref().map_or(false, |c| c.step > 1 && c.bought < c.step - 1) || self.unbribed(t)
    }
    /// Votes lost if the case goes to trial. The higher you are, the harder you fall.
    pub fn harm(&self, p: usize) -> i32 {
        let (n, votes) = (self.players[p].real(), self.players[p].votes.max(0));
        let more = self.players[p].case.as_ref().map_or(4, |c| 4 * (1 + c.bought) + c.extra());
        if self.players[p].press { 0 } else { (4 + 3 * n + votes * (HARM.0 * n).min(HARM.1) / 100) * self.ladder(p) / 100 * more / 4 }
    }
    /// Chances in 100 that somebody who looks for secrets finds them: many are hard to hide.
    pub fn found(&self, p: usize) -> i32 {
        let n = self.players[p].secrets;
        if n == 0 || self.round <= self.players[p].peace { 0 } else { (FIND.0 + FIND.1 * n + self.players[p].heat / 4).min(95) }
    }
    /// Remember who did what in the case of `p`.
    fn trail(&mut self, p: usize, what: &'static str, by: Option<u8>) {
        let week = self.round;
        if let Some(c) = &mut self.players[p].case {
            c.trail.push((week, what, by, c.step));
        }
    }
    /// The case is with the judge: the police have done their part, the judge wants the file.
    pub fn judge(&self, t: usize) -> bool {
        self.players[t].case.as_ref().map_or(false, |c| c.step == 3)
    }
    /// Somebody found real secrets: a new case, or an old one that gets worse.
    /// A search by the police brings the case to the police at once.
    /// Another bribe brought to them during a case is one more charge.
    fn accuse(&mut self, p: usize, why: &'static str, by: Option<u8>, police: bool) {
        let q = &mut self.players[p];
        let known = q.case.as_ref().map_or(&[][..], |c| &c.charges);
        let new = q.dirt.iter().rev().find(|d| d.0 != "planted" && !known.contains(d)).copied().filter(|_| q.case.is_none() || police);
        match &mut q.case {
            Some(c) => {
                (c.step, c.left) = ((c.step + 1).min(3), c.left + (c.step < 3 || new.is_some()) as i32);
                c.charges.extend(new);
                let n = 25 * c.extra();
                if let (Some(d), true) = (new, n > 0) {
                    self.say("charge", Some(p), None, n);
                    self.log.last_mut().unwrap().tale = Some((d.0, d.2));
                }
            }
            None => {
                self.players[p].case = Some(Case { step: 1 + police as i32, left: BURY + police as i32, why, by, finders: vec![], paid: 0, charges: new.into_iter().collect(), trail: vec![], bought: 0 });
                // The quiet weeks bought last time are over.
                self.players[p].peace = 0;
            }
        }
        self.trail(p, why, by);
        self.players[p].heat = 0;
        // Old lies come out with the rest.
        let lies = self.players[p].dirt.iter().filter(|d| d.0 == "lie").count() as i32;
        self.believe(p, -BLOW_LIE * lies);
    }
    /// The answers of the week to the cases. Returns who goes to jail.
    fn cases(&mut self, tolls: &[i32]) -> Vec<usize> {
        let mut ruined = vec![];
        for p in 0..self.players.len() {
            let (toll, harm, stake, fine) = (tolls[p], self.harm(p), self.at_stake(p), self.fine(p));
            let Some(mut c) = self.players[p].case.take() else { continue };
            let [paid, sorry] = [Act::Bribe, Act::Confess].map(|a| self.players[p].orders.iter().any(|o| o.a == a));
            if paid {
                c.left -= 1;
                c.paid += toll;
                self.players[p].money -= toll;
                if c.left == 0 {
                    // Killed in the egg. The secrets are still there, and the bribes are new ones.
                    self.players[p].peace = self.round + PEACE;
                    self.stash(p, "bribe", traces(c.paid));
                    self.scar(p, c.by, true, None);
                    self.say("hush", Some(p), None, 0);
                    continue;
                }
                if self.rng.below(100) < LEAK {
                    // Somebody talked: one more person to pay, and one more time.
                    (c.step, c.left) = ((c.step + 1).min(3), c.left + 1);
                    c.trail.push((self.round, "talk", None, c.step));
                    self.say("talk", Some(p), None, c.step);
                }
                self.players[p].case = Some(c);
                continue;
            }
            // Everything comes out, sooner or later. The sooner, the cheaper.
            let trial = !sorry && c.step == 3;
            let loss = if trial { harm } else if sorry { harm * (c.step + 2).min(4) / 4 } else { harm / 5 };
            self.players[p].votes -= loss;
            self.discredit(p, &[], true, if sorry { DOUBT / 2 } else { DOUBT });
            self.believe(p, -if trial { BLOW_TRIAL } else { BLOW });
            if !trial && !sorry {
                c.step += 1;
                c.left += 1;
                c.trail.push((self.round, "step", None, c.step));
                self.say("case", Some(p), Some(c.step as usize), loss);
                self.expose(p);
                self.spoils(p, &c.finders, loss);
                self.stain("case", 1);
                self.players[p].case = Some(c);
                continue;
            }
            self.shame(p, if trial { SHAME } else { SHAME / 2 });
            if trial {
                self.stain("trial", 2);
                self.shade(p);
            }
            self.say(if trial { "trial" } else { "confess" }, Some(p), None, loss);
            self.expose(p);
            self.spoils(p, &c.finders, loss);
            self.scar(p, c.by, true, None);
            let q = &mut self.players[p];
            q.record += 1;
            q.dirt.retain(|d| d.0 == "planted");
            q.secrets = q.dirt.len() as i32;
            q.money -= q.money.max(0) * fine / 100;
            // Confessing saves nobody the third time.
            let candidate = !self.players[p].press;
            if (trial && stake || self.players[p].record > 2 && !self.full()) && (!candidate || self.crowded()) {
                self.doomed += candidate as usize;
                ruined.push(p);
            }
        }
        ruined
    }

    /// There are only so many voters. When nearly all have chosen, a vote won by one
    /// is a vote lost by the others.
    fn settle(&mut self) {
        let most = self.electors * 95 / 100;
        let sum = self.corp_votes + self.active().iter().map(|&p| self.players[p].votes.max(0)).sum::<i32>();
        if sum <= most {
            return;
        }
        for p in self.active() {
            if self.players[p].votes > 0 {
                self.players[p].votes = (self.players[p].votes * most / sum).max(1);
                self.polls[p] = self.polls[p] * most / sum;
            }
        }
        self.corp_votes = self.corp_votes * most / sum;
    }

    fn say(&mut self, k: &'static str, p: Option<usize>, t: Option<usize>, n: i32) {
        let u = |x: usize| x.min(255) as u8;
        self.log.push(Line { k, p: p.map(u), t: t.map(u), n, tale: None });
    }
    /// The last line was about the latest bribe of `t`: say its name.
    fn expose(&mut self, t: usize) {
        let tale = self.players[t].dirt.iter().rev().find(|d| d.0 != "planted").map(|d| (d.0, d.2));
        self.log.last_mut().unwrap().tale = tale;
    }

    /// The candidates are alone in the city.
    pub fn no_corp(&mut self) {
        (self.corp, self.corp_votes, self.corp_ads) = (false, 0, 0);
        self.corp_targets.clear();
    }
    fn aim_corp(&mut self) {
        if !self.corp {
            return;
        }
        let n = self.active().len();
        let count = match self.mode {
            Mode::Coop => 1 + (n + 1) / 2,
            _ => 1 + (n + 1) / 3,
        };
        // Meridian keeps up with bigger cities and longer games.
        let count = count * self.actions / 3 + (self.round as usize - 1) / 12;
        // Prefer the districts that are weakly held.
        let mut list: Vec<(i32, u8)> = (0..self.districts.len())
            .map(|i| {
                let d = &self.districts[i];
                let top = d.share[..d.inf.len()].iter().max().copied().unwrap_or(0) / 100;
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
        self.aid.clear();
        self.city_why.clear();
        self.crew_why.iter_mut().for_each(|l| l.clear());
        for d in &mut self.districts {
            d.was = d.share.clone();
        }
        self.city_was = self.city;
        self.snap = self.players.iter().map(|p| (p.votes, p.money)).collect();
        for (p, why, votes, money) in std::mem::take(&mut self.early) {
            self.ledger[p].push((why, votes, money));
        }
        // Already paid during the week.
        for p in 0..self.players.len() {
            if self.players[p].swapped {
                self.ledger[p].push(("swap", 0, -SWAP));
            }
        }
        let event = self.event();
        let need = self.need();
        let was_press: Vec<bool> = self.players.iter().map(|p| p.press).collect();
        // In any order: a place around the table is no advantage.
        let mut turn: Vec<usize> = (0..self.players.len()).collect();
        self.rng.shuffle(&mut turn);
        let all: Vec<(usize, Order)> = turn.iter().flat_map(|&p| self.players[p].orders.iter().map(move |o| (p, *o))).collect();
        let paid: Vec<i32> = all.iter().map(|(p, o)| self.price(*p, *o)).collect();
        for ((p, _), c) in all.iter().zip(&paid).filter(|x| !x.0 .1.a.answer() && x.0 .1.a != Act::Bribe) {
            self.players[*p].money -= c;
        }

        let tolls: Vec<i32> = (0..self.players.len()).map(|p| self.toll(p)).collect();
        // What the police were told when they left.
        let leads: Vec<Option<Lead>> = (0..self.players.len()).map(|t| self.players[t].lead.clone().filter(|_| self.lead(t))).collect();
        let shaky: Vec<bool> = (0..self.players.len()).map(|t| self.shaky(t)).collect();
        self.book("spent");
        let (mut bought, mut searches) = (vec![], vec![]);
        let (mut fallen, over) = self.stories(&mut bought, &mut searches);
        self.book("scandal");
        let guilty: Vec<bool> = self.players.iter().map(|q| q.real() > 0).collect();
        let mut filed = vec![];
        // Bribed police and judges are harder at once.
        for (p, o) in all.iter().filter(|x| x.1.a == Act::Lean) {
            let t = o.t as usize;
            if self.players[t].sham.is_some() {
                self.corrupted(*p, t);
            } else if self.corrupt(t) {
                let c = self.players[t].case.as_mut().unwrap();
                c.bought += 1;
                let step = c.step as usize;
                self.trail(t, "lean", None);
                self.say("lean", Some(t), Some(step), 50);
            }
        }
        // A file for the judge counts at once: heavier penalties, and silence takes one more week.
        // Not from somebody who hears their own verdict this week.
        let tried = |g: &Game, p: usize| g.judge(p) && !g.players[p].orders.iter().any(|o| o.a == Act::Bribe);
        for (p, o) in all.iter().filter(|x| x.1.a == Act::Raid && self.judge(x.1.t as usize) && !tried(self, x.0)).cloned().collect::<Vec<_>>() {
            let t = o.t as usize;
            // Two people may bring the same proof: it counts once.
            let Some(d) = self.charge(p, t) else { continue };
            let c = self.players[t].case.as_mut().unwrap();
            c.charges.push(d);
            c.left += 1;
            let n = 25 * c.extra();
            c.finders.push(p as u8);
            self.trail(t, "file", Some(p as u8));
            let s = self.side(p);
            self.players[s].votes += 2;
            self.aid(p, "judge", t, 2, 0);
            self.say("judge", Some(p), Some(t), n);
            self.log.last_mut().unwrap().tale = Some((d.0, d.2));
            filed.push(t);
        }
        let mut jailed = self.cases(&tolls);
        // An election needs two candidates: the last ones only pay.
        let mut left = self.active().len();
        jailed.retain(|&p| self.players[p].press || left > 2 && { left -= 1; true });
        // The verdict comes first: whoever goes to jail attacks nobody that week.
        let (mut all, mut paid): (Vec<_>, Vec<_>) = all.into_iter().zip(paid).filter(|((p, o), _)| !((o.a.attack() || o.a == Act::Block) && jailed.contains(p))).unzip();
        // Whoever has just been judged, or has just confessed, cannot be investigated for the same facts.
        let judged = |g: &Game, t: usize| t < guilty.len() && guilty[t] && g.players[t].real() == 0;
        self.book("case");
        let push: Vec<_> = all.iter().filter(|x| x.1.a == Act::Raid).map(|x| (x.0, x.1.t as usize)).collect();
        self.shams(&push, &mut filed);
        self.book("sham");
        for i in (0..all.len()).rev() {
            let (p, o) = all[i];
            // The false case that this one wanted to push is already over.
            let gone = o.a == Act::Raid && shaky[o.t as usize] && !self.shaky(o.t as usize) && self.players[o.t as usize].case.is_none();
            // A bribe is no use when silence has just been bought for good.
            let buried = o.a == Act::Lean && self.players[o.t as usize].case.is_none() && self.players[o.t as usize].real() > 0;
            if o.a == Act::Raid && filed.contains(&(o.t as usize)) {
                continue;
            }
            if buried || gone || matches!(o.a, Act::Raid | Act::Probe | Act::Check | Act::Accuse) && judged(self, o.t as usize) {
                self.players[p].money += paid[i];
                self.say("late", Some(p), Some(o.t as usize), paid[i]);
                all.remove(i);
                paid.remove(i);
            }
        }
        let (all, paid) = (all, paid);
        self.book("refund");
        let with = |a: Act| all.iter().filter(move |x| x.1.a == a).map(|x| (x.0, x.1.t as usize)).collect::<Vec<_>>();
        for (p, _) in with(Act::Plead) {
            let next = self.round + 1;
            if let Some(c) = &mut self.players[p].cell {
                (c.until, c.cried) = ((c.until - 1).max(next), true);
                self.say("plead", Some(p), None, 0);
            }
        }
        for (p, _) in with(Act::Cover) {
            self.cover(p);
        }
        self.book("case");
        for (p, n) in std::mem::take(&mut self.spoils) {
            self.players[p].votes += n;
        }
        self.book("spoils");
        let recent = self.round;
        self.deeds.retain(|d| d.week + 3 > recent);
        self.deeds.extend(all.iter().filter(|x| x.1.a.attack() && x.1.t as usize != x.0).map(|x| Deed { p: x.0 as u8, a: x.1.a, t: x.1.t, week: recent }));
        for p in 0..self.players.len() {
            // Who has not chosen speaks about something people already discuss.
            let list = self.hottest();
            for t in list {
                self.take(p, t);
            }
            if self.players[p].bet.is_none() {
                self.players[p].bet = self.players[p].themes.first().copied();
            }
            self.players[p].swapped = false;
            self.players[p].informed = false;
            // Those who arrived late, as press, were offered nothing.
            if self.round == 1 && self.players[p].bones.is_empty() && self.players[p].offer.len() >= 3 && self.players[p].carry.is_none() {
                let mut l = self.players[p].offer.clone();
                self.rng.shuffle(&mut l);
                self.set_bones(p, &l[..3]);
            }
        }
        self.book("bones");
        for (p, _) in with(Act::Expert) {
            self.players[p].expert = self.round + HIRED;
        }
        for (p, _) in with(Act::Agent) {
            self.players[p].agent = self.round + HIRED;
        }
        let were: Vec<usize> = (0..THEMES).map(|t| self.level(t)).collect();
        for (p, _) in with(Act::CallOff) {
            // The prison may have done it already.
            let Some((t, _)) = self.players[p].meeting.take() else { continue };
            self.say("call_off", Some(p), Some(t as usize), 0);
        }
        for (p, t) in with(Act::Meeting) {
            if self.players[p].cell.is_some() { continue }
            let week = self.round + HALLS[t / THEMES].1;
            self.players[p].meeting = Some((t as u8, week));
            self.say("booked", Some(p), Some(t), week as i32);
        }

        for p in self.active() {
            let list = &self.players[p].orders;
            let doors = list.iter().filter(|o| matches!(o.a, Act::Recruit | Act::Campaign)).count();
            let q = &mut self.players[p];
            q.routine = if doors * 2 > self.actions { (q.routine + 1).min(BORED.1 / BORED.0) } else { (q.routine - 2).max(0) };
        }
        // 1. Blocks stop everybody else in that district.
        let blocks = with(Act::Block);
        let side: Vec<usize> = (0..self.players.len()).map(|p| self.side(p)).collect();
        let friend: Vec<Vec<bool>> = side.iter().map(|&a| side.iter().map(|&b| self.friends(a, b) || self.mates(a, b)).collect()).collect();
        let stopped = |p: usize, d: usize| blocks.iter().any(|b| b.1 == d && !friend[b.0][p]);
        let targets = std::mem::take(&mut self.corp_targets);
        for &(p, d) in &blocks {
            let hits = all.iter().filter(|(q, o)| !friend[*q][p] && o.t as usize == d && (o.a.builds() || matches!(o.a, Act::Recruit | Act::Campaign))).count()
                + targets.contains(&(d as u8)) as usize;
            if hits > 0 {
                self.players[side[p]].votes += 1;
                self.say("block_ok", Some(p), Some(d), hits as i32);
            } else {
                self.say("block_no", Some(p), Some(d), 0);
            }
        }

        self.book("block");

        // 2. Campaigns, Meridian included.
        let taken: Vec<usize> = (0..self.districts.len()).filter(|&d| self.districts[d].owner == Some(CORP)).collect();
        for (p, d) in with(Act::Recruit) {
            if !stopped(p, d) {
                let n = RECRUITS + self.has(side[p], GARDENS) as i32;
                self.districts[d].inf[side[p]] += n;
                self.crew_why[side[p]].push(("came", n));
                self.say("recruit", Some(p), Some(d), n);
                self.aid(p, "recruit", d, 0, 0);
            }
        }
        // All the campaigns of a district convince at the same time.
        let mut talk = vec![vec![0; self.players.len() + 1]; self.districts.len()];
        for (p, d) in with(Act::Campaign) {
            if !stopped(p, d) {
                talk[d][side[p]] += self.campaign(side[p], d);
                self.say("campaign", Some(p), Some(d), 0);
                self.aid(p, "campaign", d, 0, 0);
            }
        }
        // Public events make you a little better known everywhere you already are.
        for (p, _) in with(Act::Rally) {
            for d in self.districts.iter_mut().filter(|d| d.inf[p] > 0) {
                if d.inf[p] < 5 {
                    d.inf[p] += 1;
                    self.crew_why[p].push(("came", 1));
                }
            }
            let v = if self.has(p, THEATRE) { 3 } else { 1 };
            self.players[p].votes += v;
            self.say("rally", Some(p), None, v);
        }
        self.book("rally");
        for &d in &targets {
            let d = d as usize;
            if !blocks.iter().any(|b| b.1 == d) {
                let force = 1;
                self.districts[d].corp += force;
                *talk[d].last_mut().unwrap() += (CORP_CAMPAIGN.0 + CORP_CAMPAIGN.1 * self.districts[d].corp).min(CORP_CAMPAIGN.2);
                self.say("corp", None, Some(d), force);
            }
        }
        for (p, _) in with(Act::Foreign) {
            talk.iter_mut().for_each(|t| t[p] += ABROAD);
        }
        for (d, t) in talk.iter().enumerate() {
            self.convince(d, t);
        }
        self.update_owners();
        for d in taken {
            if let Some(p) = self.districts[d].owner.filter(|&p| p != CORP) {
                self.players[p as usize].votes += FREED;
                self.say("freed", Some(p as usize), Some(d), FREED);
            }
        }
        self.book("freed");

        // 3. Building needs the lead in the district. The opening ceremony brings votes.
        let mut openings = vec![];
        let (honest, mut favors) = (with(Act::Build), 0);
        for (i, (p, d)) in honest.iter().copied().chain(with(Act::Favor)).enumerate() {
            let o = Order { a: if i < honest.len() { Act::Build } else { Act::Favor }, t: d as u8 };
            let shared = self.friendly(p, d);
            if stopped(p, d) || self.districts[d].owner != Some(p as u8) && !shared || self.districts[d].level > 2 {
                let i = all.iter().position(|x| *x == (p, o)).unwrap();
                self.players[p].money += paid[i];
                self.say("build_no", Some(p), Some(d), 0);
            } else {
                let old = self.districts[d].level;
                let new = (old + if o.a == Act::Favor { FAVOR.1 } else { 1 }).min(3);
                self.districts[d].level = new;
                self.players[p].built += (new - old) as i32;
                if o.a == Act::Favor {
                    self.stash(p, "favor", 1);
                    favors += 1;
                }
                // Nobody cheers when nature disappears.
                let v = if self.districts[d].sector == NATURE { 1 } else { (old + 1..=new).map(|l| l as i32 + 2).sum() };
                openings.push((p, v));
                if shared {
                    self.districts[d].with = Some(p as u8);
                    openings.push((self.districts[d].owner.unwrap() as usize, v));
                }
                self.say("build", Some(p), Some(d), v);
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
        for (p, v) in openings {
            self.players[p].votes += v;
        }
        self.book("build");
        // 4. Money, clean or not.
        let fund = if event == Donors { 6 } else { 4 };
        for (p, _) in with(Act::Fund) {
            // A deputy raises money for the candidate.
            let sum = fund + self.has(side[p], HARBOUR) as i32 * 2;
            self.players[side[p]].money += sum;
            self.aid(p, "fund", 0, 0, sum);
        }
        let deals = with(Act::Deal);
        for &(p, t) in &deals {
            self.players[p].money += DEALS[t] + self.has(p, DOCKS) as i32 * 3;
            self.stash(p, "deal", traces(DEALS[t]));
        }
        self.book("funds");
        for (p, d) in with(Act::Donor) {
            let sum = self.gift(d);
            self.players[p].money += sum;
            self.districts[d].rest = self.round + DONOR_REST;
            // Small donors do not shock anybody; the list of the big ones is public.
            if self.districts[d].level >= BIG {
                self.lose_faith(p, GIFT[self.districts[d].sector as usize], DOUBT, "big_gift".into());
            }
            self.say("donor", Some(p), Some(d), sum);
        }
        let kickbacks = with(Act::Kickback);
        for &(p, t) in &kickbacks {
            let sum = self.commission(p, t);
            self.players[p].money += sum;
            self.players[p].donors[t] = self.round + DONOR_REST;
            self.stash(p, "kickback", traces(sum));
        }
        let abroad = with(Act::Foreign);
        for &(p, _) in &abroad {
            self.stash(p, "foreign", self.sin(p, Order { a: Act::Foreign, t: 0 }));
        }
        let lies = with(Act::Propaganda);
        for &(p, _) in &lies {
            self.stash(p, "propaganda", self.sin(p, Order { a: Act::Propaganda, t: 0 }));
        }
        self.book("donors");
        // Every dirty trick leaves a trace.
        let (smears, frames) = (with(Act::Smear), with(Act::Frame));
        let strings: Vec<_> = with(Act::Twist).into_iter().filter(|x| !was_press[x.0]).collect();
        let exploits = with(Act::Exploit);
        let (rigs, leans) = (with(Act::Rig), with(Act::Lean));
        for (p, o) in all.iter().filter(|x| matches!(x.1.a, Act::Frame | Act::Twist | Act::Exploit | Act::Rig | Act::Lean) && !was_press[x.0]) {
            self.stash(*p, "trick", traces(self.cost(*o)));
        }
        self.rumour = (deals.len() + smears.len() + frames.len() + strings.len() + exploits.len() + rigs.len() + leans.len() + kickbacks.len() + lies.len() + abroad.len() + favors) as i32;
        if self.rumour > 0 {
            self.say("rumour", None, None, self.rumour);
        }

        // 5. Coming clean protects you this round.
        let mut shield = vec![false; self.players.len()];
        for (p, _) in with(Act::Clean) {
            // The money goes back, one skeleton each time.
            let next = self.amends(p).into_iter().next();
            let q = &mut self.players[p];
            // Too late to give it back once the case is open.
            if let Some((price, dirt)) = next.filter(|c| c.0 <= q.money && q.case.is_none()) {
                q.money -= price;
                let i = q.dirt.iter().position(|d| *d == dirt).unwrap();
                q.dirt.remove(i);
                q.secrets = q.dirt.len() as i32;
            }
            // Honesty impresses once a week.
            if shield[p] { continue }
            shield[p] = true;
            q.doubts.clear();
            q.votes += 1;
            self.believe(p, BLOW);
            self.players[p].lead = None;
            self.say("clean", Some(p), None, 0);
        }

        self.book("clean");
        // Why nobody listens to the rest of the story: 1 it is over, 2 open books, 3 another subject.
        let mut shield_talk: Vec<i32> = shield.iter().zip(&over).map(|(a, b)| if *a { 2 } else { *b as i32 }).collect();
        // Fake rumours. At most two hurt the same person in a round.
        let mut hurt = vec![0; self.players.len()]; // votes at stake
        for &(p, t) in &smears {
            self.players[p].rumours.push((t as u8, self.round));
            if !shield[t] {
                self.whisper(p, t, false);
            }
            if shield[t] {
                self.players[side[p]].votes -= 3;
                self.say("smear_shield", Some(p), Some(t), 3);
            } else if hurt[t] < 6 {
                hurt[t] += 3 + self.has(side[p], PRINT) as i32;
                self.say("smear", None, Some(t), 0);
                self.aid(p, "smear", t, 0, 0);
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
            self.aim[t] = (self.aim[t] + force).min(100);
            shield_talk[p] = 3;
            self.say("divert", Some(p), Some(t), force);
        }

        // Riding last round's scandal, unless the person comes clean.
        let mut fanned = vec![0; self.players.len()];
        let mut burnt = vec![0; self.players.len()]; // votes lost to the flames
        let mut kinds = vec![0; self.players.len()]; // of attacks on each person
        for (p, t) in with(Act::Fan) {
            if shield_talk[t] > 0 {
                self.say("fan_no", Some(p), Some(t), shield_talk[t]);
            } else {
                // A part of the disappointed voters follow the one who blows on it.
                let n = 2 + self.players[t].votes.max(0) * WOUND / 100;
                self.players[side[p]].votes += if fanned[t] < 2 { (n * self.voice(side[p]).0 / 100).max(1) } else { 1 };
                if fanned[t] < 2 {
                    fanned[t] += 1;
                    self.players[t].votes -= n;
                    burnt[t] += n;
                }
                self.say("fan", Some(p), Some(t), 2 + self.players[t].votes.max(0) * WOUND / 100);
                self.aid(p, "fan", t, 1, 0);
            }
        }

        self.book("fan");
        // 6. Investigations, by rivals, by the press, or by the auditors.
        let secrets: Vec<i32> = self.players.iter().map(|p| p.secrets).collect();
        let real: Vec<i32> = self.players.iter().map(|p| p.real()).collect();
        let mut exposed = vec![0; self.players.len()];
        let mut source: Vec<(&'static str, Option<u8>)> = vec![("rumour", None); self.players.len()];
        // Everybody who found something about each one this week: they share the voters.
        let mut finders: Vec<Vec<u8>> = vec![vec![]; self.players.len()];
        for (p, t) in with(Act::Probe) {
            if shield[t] {
                self.players[side[p]].votes -= 2;
                self.players[t].votes += 2;
                self.say("probe_shield", Some(p), Some(t), 2);
                self.note(p, t, Some(vec![]), None);
            } else if (self.rng.below(100) as i32) < self.found(t) + 25 * (self.found(t) > 0 && self.has(side[p], ARCHIVES)) as i32 {
                let gain = secrets[t] / 2 + 2;
                exposed[t] = exposed[t].max(secrets[t] * 2 + self.owned(side[p] as u8, Some(MEDIA)).min(3));
                self.players[side[p]].votes += gain;
                source[t] = ("probe", Some(p as u8));
                finders[t].push(p as u8);
                self.say("probe_ok", Some(p), Some(t), gain);
                self.expose(t);
                self.note(p, t, Some(self.players[t].dirt.clone()), None);
                self.aid(p, "probe", t, gain, 0);
            } else {
                self.players[side[p]].votes -= 1;
                self.say("probe_no", Some(p), Some(t), 1);
                self.note(p, t, Some(vec![]), None);
                self.aid(p, "probe", t, -1, 0);
            }
        }
        for (p, t) in with(Act::Check) {
            if !shield[t] && (self.rng.below(100) as i32) < self.found(t) {
                exposed[t] = exposed[t].max(secrets[t] * 2);
                source[t] = ("check", Some(p as u8));
                finders[t].push(p as u8);
                self.players[p].cred += 2;
                self.say("check_ok", Some(p), Some(t), 2);
                self.expose(t);
                self.note(p, t, Some(self.players[t].dirt.clone()), None);
            } else {
                self.say("check_no", Some(p), Some(t), 0);
            }
        }
        // One closet for the old stories and the new secrets: digging finds one or the other.
        // Among the old ones the smallest comes first. Nobody else knows what was found.
        for (p, t) in with(Act::Dig) {
            let held = self.held(p, t);
            let next = self.players[t].bones.iter().copied().find(|b| !held.contains(b));
            let old = HIDDEN * self.unknown(p, t);
            let new = real[t] > 0 && !shield[t] && !self.proof(p, t) && self.rng.below(old + real[t] as usize) >= old;
            if new {
                self.say("dig_new", Some(p), Some(t), 0);
                self.expose(t);
                self.note(p, t, Some(self.players[t].dirt.clone()), None);
            } else if next.is_some() {
                self.say("dig", Some(p), Some(t), 0);
                self.note(p, t, None, next);
            } else {
                continue;
            }
            self.aid(p, "dig", t, 0, 0);
            if !self.log.iter().any(|l| l.k == "dug" && l.p == Some(t as u8)) {
                self.say("dug", Some(t), None, 0);
            }
        }
        // The right moment: everything found about somebody comes out at once.
        let mut dug: Vec<Vec<u16>> = vec![vec![]; self.players.len()];
        // Several people with the same proofs bring them out together, and share the voters.
        let out: Vec<_> = with(Act::Reveal).into_iter().map(|(p, t)| (p, t, self.held(p, t), self.fresh(p, t) && !shield[t] && exposed[t] == 0)).collect();
        for (p, t, bones, new) in out {
            if bones.is_empty() && !new {
                self.say("late", Some(p), Some(t), 0);
                continue;
            }
            self.players[t].bones.retain(|b| !bones.contains(b));
            for b in bones {
                if !dug[t].contains(&b) { dug[t].push(b) }
            }
            finders[t].push(p as u8);
            if new {
                exposed[t] = secrets[t] * 2;
                source[t] = ("probe", Some(p as u8));
            } else if source[t].1.is_none() {
                source[t] = ("bone", Some(p as u8));
            }
            self.players[side[p]].votes += DIG_GAIN;
            self.say("reveal", Some(p), Some(t), DIG_GAIN);
            self.aid(p, "reveal", t, DIG_GAIN, 0);
        }
        for (p, t) in with(Act::Accuse) {
            if self.testify(p, t) {
                exposed[t] = exposed[t].max(1);
                source[t] = ("accused", Some(p as u8));
                finders[t].push(p as u8);
            }
        }
        // What the police found after a complaint. Whoever started the rumour has a part of the voters lost.
        for (p, find, author) in searches {
            match find {
                justice::Find::Bone(b) => dug[p].push(b),
                justice::Find::Bribe if real[p] > 0 => exposed[p] = exposed[p].max(1),
                _ => continue,
            }
            finders[p].extend(author);
            if source[p].1.is_none() { source[p] = ("search", author) }
        }
        // An eye for an eye.
        let mut pried = vec![0; self.players.len()];
        for &(p, o) in all.iter().filter(|x| x.1.a.open_attack()) {
            pried[o.t as usize] += (o.a != Act::Fan) as i32;
            self.provoke(p, o.t as usize);
        }
        if event == Audit {
            for p in 0..self.players.len() {
                if !shield[p] && !self.players[p].jail && real[p] > 0 && (self.rng.below(100) as i32) < self.found(p) {
                    exposed[p] = exposed[p].max(secrets[p] * 2);
                    source[p] = ("audit", None);
                }
            }
        }
        self.book("probe");
        // Police raids: money seized from the guilty, shame on you if innocent.
        let mut raided = vec![false; self.players.len()];
        for (p, t) in with(Act::Raid).into_iter().filter(|x| !filed.contains(&x.1)) {
            if (leads[t].is_some() || shaky[t]) && !shield[t] && !self.proof(p, t) {
                // Without a proof: nothing seized, nothing said, whatever is true.
                self.say(if shaky[t] { "push_lead" } else { "raid_lead" }, Some(p), Some(t), 0);
                self.aid(p, "raid", t, 0, 0);
                if real[t] > 0 {
                    raided[t] = true;
                    finders[t].push(p as u8);
                    finders[t].extend(leads[t].iter().flat_map(|l| &l.by));
                    self.players[t].lead = None;
                } else if let Some(l) = &leads[t] {
                    self.frame_up(p, t, l);
                }
            } else if real[t] > 0 && !shield[t] {
                let loot = if raided[t] { 0 } else { (self.players[t].money / 2).min(10) / (1 + self.has(t, POLICE) as i32) };
                raided[t] = true;
                finders[t].push(p as u8);
                self.players[t].money -= loot;
                self.players[side[p]].votes += 2;
                self.aid(p, "raid", t, 2, 0);
                self.say("raid_ok", Some(p), Some(t), loot);
                self.expose(t);
                self.shade(t);
                self.note(p, t, Some(self.players[t].dirt.clone()), None);
            } else {
                self.players[side[p]].votes -= 3;
                self.aid(p, "raid", t, -3, 0);
                self.say("raid_no", Some(p), Some(t), 3);
                self.note(p, t, Some(vec![]), None);
            }
        }
        self.book("raid");
        // What was found is printed next week, which leaves time to react. On the eve
        // of a vote there is no time: the damage is immediate, but halved.
        let eve = self.round == self.rounds || self.first_vote() == Some(self.round);
        // The more secrets, the more people talk, even if no rival looks for them.
        let out = self.suspicion(&shield, &pried);
        for p in 0..self.players.len() {
            if exposed[p] == 0 && out.contains(&p) {
                exposed[p] = 1;
                source[p] = ("tip", None);
            }
            // A false scandal comes out on its own the week after.
            if exposed[p] == 0 && !shield[p] && !self.players[p].press && self.players[p].dirt.iter().any(|d| d.0 == "planted" && d.1 < self.round) {
                exposed[p] = 1;
                source[p] = ("tip", None);
            }
            if raided[p] {
                exposed[p] = 1;
                if !matches!(source[p].0, "probe" | "check") {
                    let by = with(Act::Raid).iter().find(|x| x.1 == p).map(|x| x.0);
                    source[p] = (if by.map_or(false, |b| self.proof(b, p)) { "raid" } else { "lead" }, by.map(|b| b as u8));
                }
            }
            if exposed[p] > 0 && self.players[p].press && real[p] == 0 {
                exposed[p] = 0;
            }
            let kinds_now = [fanned[p] > 0, hurt[p] > 0, !dug[p].is_empty(), exposed[p] > 0 && matches!(source[p].0, "probe" | "check"), raided[p]];
            kinds[p] = kinds_now.iter().filter(|x| **x).count() as i32;
            if fanned[p] > 0 && kinds[p] > 1 {
                // What people already talk about gets louder at once.
                let more = (burnt[p] * ((1 << (kinds[p] - 1).min(3)) - 1)).min(self.players[p].votes.max(0) / STORM);
                self.players[p].votes -= more;
            }
            if kinds[p] > 1 {
                self.say("storm", None, Some(p), 1 << (kinds[p] - 1).min(3));
            }
            if exposed[p] > 0 && real[p] > 0 && !self.players[p].jail {
                self.accuse(p, source[p].0, source[p].1, raided[p] || source[p].0 == "search");
                if let Some(c) = &mut self.players[p].case { c.finders.extend(&finders[p]) }
                exposed[p] = 0;
                if self.round == self.rounds {
                    // Too late to react: a part of the harm, right before the vote.
                    let v = self.harm(p) / 2;
                    self.players[p].votes -= v;
                    self.say("eve", Some(p), None, v);
                }
            }
            if exposed[p] == 0 && hurt[p] == 0 && dug[p].is_empty() {
                continue;
            }
            let found = exposed[p] > 0;
            let old = dug[p].iter().map(|&b| BONE[bulk(b)].1).sum::<i32>();
            let author = smears.iter().find(|x| x.1 == p && !found).map(|x| x.0 as u8);
            let q = &mut self.players[p];
            // Whoever has nothing to hide has nothing to lose.
            let clean = real[p] == 0;
            let fake = clean && dug[p].is_empty();
            // The more people like somebody, the more they have to lose.
            let part = dug[p].iter().map(|&b| 2 + 2 * bulk(b) as i32).sum::<i32>() + (hurt[p] > 0 && !clean) as i32 * 2 * WOUND;
            let base = old + q.votes.max(0) * part / 100 + if clean { 0 } else { (exposed[p] - 2 * (secrets[p] - real[p])).max(0) + hurt[p] };
            let storm = 1 << (kinds[p] - 1).clamp(0, 3);
            let story = Story {
                why: source[p].0,
                by: source[p].1,
                finders: finders[p].clone(),
                votes: (base * storm).min((q.votes / STORM).max(base)),
                base,
                storm,
                secrets: if found { real[p] } else { 0 },
                fake,
                author: if found { q.planter.take() } else { author },
                dirt: if found { std::mem::take(&mut q.dirt) } else { vec![] },
                bones: dug[p].clone(),
            };
            if found {
                q.secrets = 0;
            }
            if eve {
                let v = story.sorry() * self.echo(p, story.by).0 / 100;
                for &b in &story.bones {
                    self.say("skeleton", Some(p), None, b as i32);
                    self.stain("skeleton", 1);
                }
                if !fake {
                    self.discredit(p, &story.bones, story.secrets > 0, DOUBT);
                }
                self.players[p].votes -= v;
                if v > 0 {
                    self.shame(p, SHAME / 2);
                    self.believe(p, -BLOW / 2);
                    // Those who found it win the voters lost, before the vote.
                    self.spoils(p, &story.finders, v);
                    for (q, n) in std::mem::take(&mut self.spoils) {
                        self.players[q].votes += n;
                    }
                }
                self.say(if fake { "deny_ok" } else { "eve" }, Some(p), None, v);
            } else {
                self.players[p].story = Some(story);
            }
        }
        // Bought silence: the secrets stay hidden, and the bribe leaves new ones.
        for (p, s, price) in bought {
            let q = &mut self.players[p];
            q.secrets += s.secrets;
            q.dirt.extend(s.dirt.into_iter().filter(|d| d.0 != "planted"));
            self.stash(p, "bribe", traces(price));
        }

        for p in 0..self.players.len() {
            self.players[p].hot = self.players[p].story.is_some() || self.players[p].case.as_ref().map_or(false, |c| c.step > 1) || self.players[p].sham.is_some() || raided[p];
        }
        // Planted evidence can be found from next round on, unless they come clean.
        for &(p, t) in &frames {
            self.players[t].planter = Some(p as u8);
            self.whisper(p, t, true);
            self.aid(p, "frame", t, 0, 0);
            self.hide(t, "planted", 0);
        }

        self.book("scandal");
        // 7. Those who stand down, when both agree.
        self.talks(&jailed);
        for p in self.active() {
            let team = self.deputies(p);
            self.players[p].pacts += !team.is_empty() as i32;
            for i in team {
                self.players[p].votes += HELP.0;
                self.players[p].money += HELP.1;
                self.aid(i, "week", 0, HELP.0, HELP.1);
            }
        }
        self.book("team");
        self.ache();
        self.book("scar");

        // 8. Serving the city, and the crisis if there is one.
        // Those who joined somebody this very week already work for them.
        for (p, _) in with(Act::Serve) {
            self.aid(p, "serve", 0, 0, 0);
        }
        // Whoever stood down this week acts for the new team.
        let gifts: Vec<_> = with(Act::Relief).into_iter().map(|(p, t)| (self.side(p), t)).collect();
        let exploits: Vec<_> = exploits.into_iter().map(|(p, t)| (self.side(p), t)).collect();
        let serves: Vec<_> = with(Act::Serve).into_iter().map(|(p, t)| (self.side(p), t)).collect();
        let effort: i32 = serves.iter().map(|(p, _)| 2 + self.owned(*p as u8, Some(WORKS)).min(2) + self.has(*p, FIRE) as i32).sum();
        let effort = effort + gifts.iter().map(|g| RESCUE * (g.1 as i32 + 1)).sum::<i32>();
        for (p, _) in &serves {
            self.players[*p].served += 1;
            self.believe(*p, 1);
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
            for (p, _) in serves.iter().chain(&gifts) {
                self.players[*p].votes += if solved { 3 } else { 1 };
            }
            if solved {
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
                // People are angry with everybody in charge.
                for d in self.districts.iter_mut().filter(|d| d.sector == sector) {
                    d.share.iter_mut().for_each(|x| *x = *x * (100 - ANGER) / 100);
                }
                self.say("crisis_no", None, None, effort);
            }
            self.extra_need = 0;
        } else if !serves.is_empty() {
            for (p, _) in &serves {
                self.players[*p].votes += 2;
            }
            // The whole city together does better than one person.
            self.heal("serve", if serves.len() * 2 >= self.active().len() { 2 } else { 1 });
            self.say("serve", None, None, serves.len() as i32);
        }
        // People remember who saved the city: what counts is what the gift really repaired.
        let asked: i32 = gifts.iter().map(|g| RELIEF[g.1].1).sum();
        let done = asked.min(MAX_CITY - self.city);
        self.heal("relief", done);
        for (p, t) in gifts {
            let part = (RELIEF[t].1 * done + asked / 2) / asked;
            self.players[p].votes += self.reach(THANKS * part);
            self.players[p].served += 1;
            self.believe(p, PRAISE * (1 + part));
            self.say("relief", Some(p), None, 100 * part / MAX_CITY);
        }
        for (p, _) in with(Act::Export) {
            let lead = self.side(p);
            self.players[lead].votes += 2;
            self.ripples.push(Ripple::Trouble);
            self.say("export", Some(p), None, 2);
        }

        // Whoever has lost their candidate this week still helped, but has no voters.
        self.players.iter_mut().filter(|q| q.press).for_each(|q| q.votes = 0);
        self.book("help");
        // 9. The press.
        let mut lit = vec![1; self.districts.len()];
        for (p, d) in with(Act::Spotlight) {
            lit[d] = 2;
            self.players[p].cred += 1;
            self.say("spotlight", Some(p), Some(d), 0);
            if let Some(t) = self.districts[d].owner.filter(|&t| t != CORP) {
                self.favour(p, t as usize, 1);
            }
        }
        for (p, t) in with(Act::Donate) {
            let t = self.side(t);
            self.help(p, t);
            self.favour(p, t, DONATE.1);
            self.players[t].money += DONATE.0;
            self.say("donate", Some(p), Some(t), DONATE.0);
        }
        for (p, t) in with(Act::Endorse) {
            let t = self.side(t);
            // Out of the race this very week, and alone.
            if self.players[t].press {
                continue;
            }
            self.help(p, t);
            self.favour(p, t, 2);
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
        // 10. Districts pay everybody, in proportion to their influence.
        let mut due = vec![(0, 0); self.players.len() + 1];
        for i in 0..self.districts.len() {
            let (votes, money) = self.pays(i);
            for (p, x) in self.districts[i].share.iter().enumerate() {
                due[p].0 += x * votes * lit[i];
                due[p].1 += x * money * lit[i];
            }
        }
        // It has no voters of its own: most of its people follow the money.
        self.corp_votes += due.pop().unwrap().0 * 6 / 10000;
        for p in self.active() {
            self.players[p].votes += (due[p].0 + 500) / 1000;
            self.players[p].money += (due[p].1 + 500) / 1000;
        }
        self.book("districts");
        for d in 0..self.districts.len() {
            for (p, money) in self.rents(d) {
                self.players[p].money += money;
            }
        }
        self.book("rent");
        // Special places.
        let active = self.active();
        for &p in &active {
            let mut money = 0;
            if self.has(p, EXCHANGE) { money += (self.players[p].money / 8).min(3) }
            if self.has(p, MARKET) { money += self.owned(p as u8, None) / 2 }
            if self.has(p, HILLSIDE) { money += 2 }
            if self.has(p, POWER) { money += (active.len() as i32 - 1).clamp(1, 4) }
            if self.has(p, WIND) { money += 2 }
            if self.has(p, BEACH) { money += (self.owned(p as u8, Some(NATURE)) + self.owned(p as u8, Some(HOUSING))).min(3) }
            self.players[p].money += money;
            self.players[p].votes += self.has(p, PARKSIDE) as i32 + self.has(p, MUSEUM) as i32 + 2 * self.has(p, TOWN_HALL) as i32
                + 2 * (self.has(p, FOREST) && self.districts[FOREST.0 as usize * self.cols + FOREST.1].level == 0) as i32;
        }
        self.book("places");
        for s in 0..self.sectors() as u8 {
            let size = self.cols as i32;
            for p in self.active() {
                if self.owned(p as u8, Some(s)) == size {
                    self.players[p].votes += 3;
                    self.say("sector", Some(p), Some(s as usize), 3);
                }
            }
        }
        for p in self.active() {
            // Four different sectors, or all of them in a small town.
            if (0..self.sectors() as u8).filter(|&s| self.owned(p as u8, Some(s)) > 0).count() >= self.sectors().min(4) {
                self.players[p].votes += 2;
                self.say("mixed", Some(p), None, 2);
            }
            if self.block(p as u8) >= 4 {
                self.players[p].votes += 2;
                self.say("block", Some(p), None, 2);
            }
        }
        if self.owned(CORP, None) * 2 >= self.districts.len() as i32 {
            self.heal("corp_grip", -1);
            self.say("corp_grip", None, None, 1);
        }

        self.book("lines");
        // Posters, lies and activists only move the undecided. Everybody counts the same ones.
        let mut won = vec![];
        for (p, t) in with(Act::Posters).into_iter().map(|(p, t)| (self.side(p), t)).filter(|x| !self.players[x.0].press).collect::<Vec<_>>() {
            let v = self.reach(POSTERS[t].1) + 2 * self.has(p, STUDIOS) as i32;
            won.push((p, v));
            self.famous(p, SEEN[t]);
            self.say("posters", Some(p), None, v);
        }
        for p in lies.iter().map(|x| self.side(x.0)).filter(|&p| !self.players[p].press).collect::<Vec<_>>() {
            won.push((p, self.reach(PROPAGANDA)));
            self.famous(p, SEEN[2]);
        }
        let talks: Vec<_> = self.active().into_iter().map(|p| (p, self.reach(self.crew(p) / PER_VOTE))).collect();
        for (p, v) in won {
            self.players[p].votes += v;
        }
        self.book("posters");
        for (p, v) in talks {
            self.players[p].votes += v;
        }
        self.book("crew");
        self.corp_votes += self.corp_ads;
        // Themes: what people talk about moves a little every week.
        self.debate[event.theme()] += 8;
        self.aim[event.theme()] += 8;
        for t in self.active().into_iter().filter_map(|p| self.players[p].bet.filter(|&t| self.doubt(p, t).is_none())).collect::<Vec<_>>() {
            self.debate[t as usize] += BET_PUSH;
        }
        for i in 0..THEMES {
            // Most popular themes last, but some fall; most weak ones stay weak, but some rise.
            if self.level(i) >= 4 && self.rng.below(1000) < TURN.0 {
                self.aim[i] = 5 + self.rng.below(35) as i32;
            } else if self.level(i) <= 2 && self.rng.below(1000) < TURN.1 {
                self.aim[i] = 65 + self.rng.below(36) as i32;
            }
            self.debate[i] += (self.aim[i] - self.debate[i]) * PULL / 100 + self.rng.bell(CHANCE);
            self.aim[i] = (self.aim[i] + self.rng.bell(1)).clamp(0, 100);
        }
        if self.boom.is_empty() {
            self.boom = self.stars();
        }
        self.shone = std::mem::take(&mut self.boom);
        for t in self.shone.clone().into_iter().map(|t| t as usize) {
            if self.level(t) <= 1 {
                // Nobody expected it. A fashion, or something deeper.
                (self.debate[t], self.aim[t]) = (95, if self.rng.below(2) == 0 { 85 } else { 30 });
                self.say("boomed", None, Some(t), JACKPOT);
            } else {
                self.debate[t] += SHINE;
            }
            self.say("star", None, Some(t), JACKPOT);
        }
        bell(&mut self.debate);
        // Those who speak about the same theme share its votes.
        let voices: Vec<u8> = self.active().into_iter().filter_map(|p| self.players[p].bet.filter(|&t| self.doubt(p, t).is_none())).collect();
        for p in self.active() {
            let Some(t) = self.players[p].bet else { continue };
            let trusted = self.doubt(p, t).is_none();
            let with = voices.iter().filter(|x| **x == t).count().max(1) as i32;
            let worth = self.level(t as usize) as i32 + self.shone.contains(&t) as i32 * JACKPOT;
            let gain = if trusted { (worth + with - 1) / with + self.has(p, MINISTRY) as i32 } else { 0 };
            let gain = (gain * self.pull(p) + 50) / 100;
            self.players[p].votes += gain;
            self.say(if trusted { "bet" } else { "bet_no" }, Some(p), Some(t as usize), gain);
        }
        self.book("themes");
        self.boom = self.stars();
        // Meetings booked for this week. A good one helps the theme too, a bad one harms both.
        for p in self.active() {
            let Some((code, _)) = self.players[p].meeting.filter(|m| m.1 <= self.round) else { continue };
            let (hall, t) = (code as usize / THEMES, code % THEMES as u8);
            let size = hall as i32 + 1;
            let mut joke = self.doubt(p, t).is_some();
            // The past sometimes waits in front of the hall.
            let bone = self.players[p].bones.iter().copied().find(|&b| clash(b).contains(&t));
            if let Some(b) = bone.filter(|_| !joke && self.rng.below(100) < CAUGHT) {
                joke = true;
                self.players[p].bones.retain(|&x| x != b);
                self.discredit(p, &[b], false, DOUBT);
                self.say("caught", Some(p), Some(t as usize), b as i32);
            }
            let crowd = self.crowd(p, t) + self.rng.below(21) as i32 - 10;
            let k = if joke { 0 } else { 1 + self.hall(crowd, hall) };
            let v = [-JOKE * size, -1 - 2 * size, HALLS[hall].2 / 2, HALLS[hall].2][k];
            let q = &mut self.players[p];
            (q.meeting, q.votes) = (None, q.votes + v);
            q.fame = [0, 0, q.fame, q.fame + 1][k];
            if k > 1 {
                self.famous(p, FAME[hall] / (4 - k as i32));
            }
            self.believe(p, [-BLOW, 0, 0, HEAL][k]);
            for heat in [&mut self.debate, &mut self.aim] {
                heat[t as usize] = (heat[t as usize] + ECHO[k] * size).clamp(0, 100);
            }
            self.say(["meeting_joke", "meeting_no", "meeting_half", "meeting_ok"][k], Some(p), Some(code as usize), v.abs());
        }
        self.book("meeting");
        for t in 0..THEMES {
            let now = self.level(t);
            if now != were[t] {
                self.say(if now > were[t] { "theme_up" } else { "theme_down" }, None, Some(t), now as i32);
            }
        }
        // Published polls are never exact. Voters like to follow the leader.
        for p in 0..self.players.len() {
            let v = self.players[p].votes;
            let blur = 2 + v / 10;
            let shine = self.has(p, BROADCAST) as i32 * 5;
            self.polls[p] = (v + self.rng.below(2 * blur as usize + 1) as i32 - blur + shine).max(0);
        }
        for &(p, t) in rigs.iter().filter(|x| !self.players[x.1].press).collect::<Vec<_>>() {
            let step = 5 + self.players[t].votes * 3 / 10;
            // Voters like a winner.
            let n = 3 + self.players[t].votes.max(0) * WOUND / 100;
            self.players[t].votes += if p == t { n } else { -n };
            self.polls[t] = (self.polls[t] + if p == t { step } else { -step }).max(0);
        }
        // Time heals, after a week without a new blow. Being on television helps.
        for p in 0..self.players.len() {
            if self.has(p, BROADCAST) {
                self.believe(p, HEAL);
            }
            let (poll, q) = (self.polls[p], &mut self.players[p]);
            if q.faith < FAITH && q.faith >= q.path.last().map_or(FAITH, |x| x.1) {
                q.faith = (q.faith + HEAL).min(FAITH);
            }
            q.path.push((poll, q.faith));
        }
        if let Some(&p) = self.active().iter().max_by_key(|&&p| self.polls[p]) {
            self.players[p].votes += 2;
            self.say("lead", Some(p), None, 2);
        }

        self.book("poll");
        if let Some(d) = self.struck.take() {
            self.districts[d as usize].share.iter_mut().for_each(|x| *x = *x * 2 / 3);
            self.say("accident", None, Some(d as usize), 0);
        }
        // Activists of all sides talk to each other.
        let busy: Vec<(usize, usize)> = all.iter().filter(|x| x.1.a.builds() || matches!(x.1.a, Act::Recruit | Act::Campaign | Act::Block)).map(|x| (side[x.0], x.1.t as usize)).collect();
        let shows: Vec<usize> = with(Act::Rally).iter().map(|x| x.0).collect();
        let steady = self.active().into_iter().find(|&p| self.has(p, OLD_TOWN));
        self.mingle(&busy, &shows, steady);
        self.spread();

        // 11. Falls and comebacks: nobody leaves the table.
        for p in turn {
            if !self.players[p].press && self.players[p].votes <= 0 && !fallen.contains(&p) && !jailed.contains(&p) {
                // The last ones hang on.
                if self.crowded() { (self.doomed += 1, fallen.push(p)); } else { self.players[p].votes = 1 }
            }
        }
        self.doomed = 0;
        for &p in &jailed {
            self.imprison(p);
        }
        for &p in fallen.iter().filter(|p| !jailed.contains(p)) {
            self.dismiss(p);
            let q = &mut self.players[p];
            q.press = true;
            q.first = q.votes;
            q.retire();
            q.votes = 0;
            q.cred = 0;
            q.endorsed = None;
            q.money = 0;
            for d in &mut self.districts {
                d.inf[p] /= 2;
                d.share[p] /= 2;
                if d.owner == Some(p as u8) {
                    d.owner = None;
                }
            }
            self.ripples.push(Ripple::Scandal);
            self.say("resign", Some(p), None, 0);
        }
        self.book("career");
        // The week was still played together: those who break up do it at the end.
        for (p, t) in with(Act::Break) {
            self.part(p, t);
        }
        self.book("quit");
        self.tidy();
        // Influence faded and some people left: the lead may have changed.
        self.update_owners();
        let active = self.active();
        let mean = active.iter().map(|&p| self.players[p].votes).sum::<i32>() / active.len().max(1) as i32;
        let crew = active.iter().map(|&p| self.crew(p)).sum::<i32>() / active.len().max(1) as i32;
        for (p, _) in with(Act::Comeback) {
            // Their old themes may be taken: two free ones come back next week.
            // Whoever has just joined somebody stays there.
            if self.players[p].jail || self.players[p].boss.is_some() { continue }
            let q = &mut self.players[p];
            (q.themes, q.bet) = (vec![], None);
            (q.press, q.pool) = (false, 0);
            q.votes = (mean * RETURN.0 / 100).max(5);
            q.money = 10;
            q.cred = 0;
            if q.team > 1 {
                q.team = (p % 2) as u8;
            }
            let v = q.votes;
            // Some faithful activists come too, where people liked them best.
            let faithful = crew * RETURN.1 / 100;
            let mut best: Vec<usize> = (0..self.districts.len()).collect();
            best.sort_by_key(|&d| (-self.districts[d].share[p], self.districts[d].inf.iter().sum::<i32>(), d));
            for k in 0..faithful {
                self.districts[best[k as usize % 3]].inf[p] += 1;
            }
            self.crew_why[p].push(("back", faithful));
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
        // A deputy is paid. Voters who wait for advice lose patience.
        for q in &mut self.players {
            q.money += if q.boss.is_some() { 5 } else { 2 * (q.press && !q.jail) as i32 };
            q.pool /= 2;
        }
        if let Some(&last) = active.iter().min_by_key(|&&p| self.players[p].votes) {
            self.players[last].money += 2;
        }

        self.book("allowance");
        for &p in &active {
            let pay = (self.crew(p) / PER_PAY).min(self.players[p].money.max(0));
            self.players[p].money -= pay;
        }
        self.book("wages");
        for &p in &active {
            self.players[p].money -= self.habits(p);
        }
        self.book("habits");
        self.settle();
        self.book("churn");
        // Everybody is warned when the health of the city falls under half, then to 20%.
        let fell = |mark: i32| self.city_was > mark && self.city <= mark && self.city > 0;
        if let Some(k) = if fell(2) { Some("city_low") } else if fell(4) { Some("city_half") } else { None } {
            self.say(k, None, None, self.city * 100 / MAX_CITY);
        }
        let vote = self.first_vote() == Some(self.round) && self.city > 0;
        let elected = self.majority().filter(|_| vote);
        if vote && elected.is_none() {
            self.election();
        }
        self.tidy();
        self.free_probe = false;
        for p in &mut self.players {
            p.orders.clear();
        }
        if self.city <= 0 || self.round >= self.rounds || elected.is_some() {
            self.finish(elected);
        } else {
            self.round += 1;
            if self.event() == Accident {
                self.struck = Some(self.rng.below(self.districts.len()) as u8);
            }
            self.aim_corp();
            self.sort_letters();
            self.visits();
            for r in std::mem::take(&mut self.inbox) {
                self.receive(r);
            }
        }
    }

    /// Votes and money that a district gives this week, all players together.
    pub fn pays(&self, d: usize) -> (i32, i32) {
        let (s, l) = (self.districts[d].sector, self.districts[d].level as i32);
        let (mut votes, mut money) = match s {
            BUSINESS => (LEAD, 2 + 2 * l),
            HOUSING => (LEAD + 1 + l, 0),
            // The more you build there, the less people like it.
            NATURE => (LEAD + 3 - l, 1 + 2 * l),
            _ => (LEAD + l, 1),
        };
        if self.event() == Boom && s == BUSINESS || self.event() == Baby && s == HOUSING {
            (votes, money) = (votes * 2, money * 2);
        }
        if self.event() == Festival && s == MEDIA {
            votes += 2;
        }
        (votes * POOL.0, money * POOL.1)
    }

    /// Money that the buildings of a district give its leader each week.
    pub fn rent(&self, d: usize) -> i32 {
        RENT * self.districts[d].level as i32
    }
    /// Who gets it: two people who cooperate share what they built together.
    pub fn rents(&self, d: usize) -> Vec<(usize, i32)> {
        let Some(p) = self.districts[d].owner.filter(|&p| p != CORP).map(|p| p as usize) else { return vec![] };
        let all = self.rent(d);
        match self.districts[d].with.map(|q| q as usize).filter(|&q| q != p && self.friends(p, q)) {
            Some(q) => vec![(p, all - all / 2), (q, all / 2)],
            None => vec![(p, all)],
        }
    }
    /// What `p` gets and pays each week without doing anything, if nothing changes.
    pub fn budget(&self, p: usize) -> [(&'static str, i32); 5] {
        let all = 0..self.districts.len();
        let share: i32 = all.clone().map(|d| self.districts[d].share[p] * self.pays(d).1).sum();
        let rent = all.flat_map(|d| self.rents(d)).filter(|r| r.0 == p).map(|r| r.1).sum();
        [("allowance", self.actions as i32), ("districts", (share + 500) / 1000), ("rent", rent), ("wages", -self.crew(p) / PER_PAY), ("habits", -self.habits(p))]
    }

    /// Strength lost by the campaigns of `p`, in percent.
    pub fn bored(&self, p: usize) -> i32 {
        (self.players[p].routine * BORED.0).min(BORED.1)
    }
    /// Known a little better everywhere.
    fn famous(&mut self, p: usize, force: i32) {
        let mut parts = vec![0; self.players.len() + 1];
        parts[p] = force;
        (0..self.districts.len()).for_each(|d| self.convince(d, &parts));
    }
    /// Those who brought the scandal of `t` out share the voters lost: the better their voice, the more they win.
    fn spoils(&mut self, t: usize, finders: &[u8], lost: i32) {
        let mut list: Vec<usize> = finders.iter().map(|&p| self.side(p as usize)).filter(|&p| p != self.side(t) && !self.players[p].press).collect();
        list.sort();
        list.dedup();
        let voices: Vec<i32> = list.iter().map(|&p| self.voice(p).0).collect();
        let all = voices.iter().sum::<i32>().max(1);
        for (p, v) in list.into_iter().zip(voices).filter(|_| lost > 1) {
            let n = (lost * v * v / all / 100).max(1);
            self.spoils.push((p, n));
            self.say("spoils", Some(p), None, n);
            self.famous(p, SEEN[1] * v / all);
        }
    }
    /// A small reward for those who decide fast.
    pub fn quick(&mut self, p: usize) {
        self.players[p].money += QUICK;
        self.early.push((p, "quick", 0, QUICK));
    }
    /// Part of the people that a campaign of `p` convinces there, out of 1000.
    fn campaign(&self, p: usize, d: usize) -> i32 {
        let bonus = (self.districts[d].sector == HOUSING && self.has(p, LANES)) as i32 * 50;
        let force = ((CAMPAIGN.0 + CAMPAIGN.1 * self.districts[d].inf[p]).min(CAMPAIGN.2) + bonus) * (100 - self.bored(p)) / 100 * self.pull(p) / 100;
        match self.event() {
            Polls => force * 3 / 2,
            Storm => force / 2,
            _ => force,
        }
    }
    /// What it would add to the influence of `p`: those already convinced do not count.
    pub fn gain(&self, p: usize, d: usize) -> i32 {
        self.campaign(p, d) * (1000 - self.districts[d].share[p]) / 1000
    }

    /// Everybody convinces a part of the people at the same time: the undecided and the others alike.
    fn convince(&mut self, d: usize, parts: &[i32]) {
        let sum: i32 = parts.iter().sum();
        let all = sum.max(900);
        for (x, part) in self.districts[d].share.iter_mut().zip(parts) {
            // When too many talk at once, they share 90% of the people.
            let (lost, won) = if sum > 900 { (900, part * 900 / all) } else { (sum, *part) };
            *x = *x * (1000 - lost) / 1000 + won;
        }
    }

    /// Opinions travel: a district looks like its neighbours in the end, and a little like the city.
    fn spread(&mut self) {
        let (cols, size) = (self.cols, self.districts.len());
        let old: Vec<Vec<i32>> = self.districts.iter().map(|d| d.share.clone()).collect();
        for d in 0..size {
            let next: Vec<usize> = (0..size).filter(|&i| (i % cols).abs_diff(d % cols) + (i / cols).abs_diff(d / cols) == 1).collect();
            for p in 0..old[d].len() {
                let near = next.iter().map(|&i| old[i][p]).sum::<i32>() / next.len() as i32;
                let city = old.iter().map(|x| x[p]).sum::<i32>() / size as i32;
                let come = ((near - old[d][p]) * NEAR + (city - old[d][p]) * CITY) / 1000;
                self.districts[d].near[p] = come;
                self.districts[d].share[p] = ((old[d][p] + come) * (1000 - FORGET - WEAR * old[d][p] / 1000) / 1000).max(0);
            }
        }
        for d in 0..size {
            let parts: Vec<i32> = self.districts[d].inf.iter().chain([&self.districts[d].corp]).map(|n| (n * TALK.0).min(TALK.1)).collect();
            self.convince(d, &parts);
        }
    }

    /// Activists influence each other: the strongest side of a district attracts some of the others.
    /// Where a side does nothing, some of its people give up.
    fn mingle(&mut self, busy: &[(usize, usize)], shows: &[usize], steady: Option<usize>) {
        self.update_owners();
        let n = self.players.len();
        for d in 0..self.districts.len() {
            let mut people: Vec<i32> = self.districts[d].inf.iter().copied().chain([self.districts[d].corp]).collect();
            let share = &self.districts[d].share;
            let top = *share.iter().max().unwrap();
            let first: Vec<usize> = (0..=n).filter(|&p| share[p] == top && top >= LEADER).collect();
            for p in 0..=n {
                if first.len() == 1 && first[0] != p {
                    let go = (people[p] + 4) / ATTRACT;
                    people[p] -= go;
                    people[first[0]] += go;
                    if go > 0 && p < n { self.crew_why[p].push(("lost", -go)) }
                    if go > 0 && first[0] < n { self.crew_why[first[0]].push(("won", go)) }
                }
            }
            for p in 0..=n {
                if !busy.contains(&(p, d)) && !shows.contains(&p) && steady != Some(p) {
                    let go = people[p] / GIVE_UP;
                    people[p] -= go;
                    if go > 0 && p < n { self.crew_why[p].push(("tired", -go)) }
                }
            }
            self.districts[d].corp = people.pop().unwrap();
            self.districts[d].inf = people;
        }
    }

    /// Strongest influence leads; on a tie the current leader stays.
    fn update_owners(&mut self) {
        let n = self.players.len();
        for d in &mut self.districts {
            let runs = |p: usize| p == n || !self.players[p].press;
            let top = (0..=n).filter(|&p| runs(p)).map(|p| d.share[p]).max().unwrap_or(0);
            if top < LEADER {
                d.owner = None;
                continue;
            }
            let best: Vec<u8> = (0..=n).filter(|&p| runs(p) && d.share[p] == top).map(|p| if p < n { p as u8 } else { CORP }).collect();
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
            5 => (q.pacts, (long / 4).max(2)),
            6 => (q.built, (long / 2).min(8)),
            _ => (self.owned(p as u8, None), 4),
        }
    }

    pub fn agenda_bonus(&self) -> i32 {
        self.rounds as i32 * 3 / 4
    }

    /// `elected`: at the first round, with a majority.
    fn finish(&mut self, elected: Option<(usize, i32)>) {
        let mut rows: Vec<Row> = self
            .active()
            .into_iter()
            .map(|p| {
                let q = &self.players[p];
                let (now, goal) = self.agenda(p);
                let agenda = if now >= goal { self.agenda_bonus() } else { 0 };
                let (savings, secrets) = (q.money / 5, -SPOT * q.real() - q.case.as_ref().map_or(0, |c| self.harm(p) * c.step / 4));
                Row { p: p as u8, votes: q.votes, agenda, savings, secrets, total: q.votes + agenda + savings + secrets }
            })
            .collect();
        rows.sort_by_key(|r| (-r.total, r.p));
        let best = rows.first().map_or(0, |r| r.total);
        // Whoever left the race still counts: a team does not get stronger by losing somebody.
        let mean = |list: Vec<i32>, all: usize| list.iter().sum::<i32>() / all.max(1) as i32;
        let corp = self.corp_votes;
        let (kind, winners) = if let Some((p, _)) = elected {
            ("player", vec![p as u8])
        } else if self.city <= 0 {
            // The city is bankrupt: whoever served it most is put in charge.
            let top = self.active().iter().map(|&p| self.players[p].served).max().unwrap_or(0);
            if self.mode == Mode::Coop || top == 0 {
                ("collapse", vec![])
            } else {
                ("collapse", rows.iter().filter(|r| self.players[r.p as usize].served == top).map(|r| r.p).take(1).collect())
            }
        } else if self.mode == Mode::Coop {
            let ours = mean(rows.iter().map(|r| r.total).collect(), self.starters);
            if ours > corp { ("coop", (0..self.players.len() as u8).filter(|&p| !self.players[p as usize].jail).collect()) } else { ("corp", vec![]) }
        } else if corp > best {
            ("corp", vec![])
        } else if self.mode == Mode::Teams {
            let of = |t: u8| mean(rows.iter().filter(|r| self.players[r.p as usize].team == t).map(|r| r.total).collect(), (0..self.starters).filter(|&p| self.players[p].team == t).count());
            let t = (of(1) > of(0)) as u8;
            ("team", (0..self.players.len() as u8).filter(|&p| self.players[p as usize].team == t && !self.players[p as usize].jail).collect())
        } else {
            ("player", rows.iter().filter(|r| r.total == best).map(|r| r.p).collect())
        };
        self.letters.clear();
        self.outcome = Some(Outcome { kind, firsts: winners.clone(), winners, mayor: None, deputies: vec![], broken: None, early: elected.map(|e| e.1), rows });
        self.crown();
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
    /// The week about to happen, for the log of the campaign. No names.
    pub fn record(&self) -> Value {
        let players: Vec<_> = self.players.iter().enumerate().map(|(p, q)| json!({
            "votes": q.votes, "poll": self.polls[p], "money": q.money, "faith": q.faith, "honesty": self.honesty(p), "secrets": q.secrets, "crew": self.crew(p), "led": self.owned(p as u8, None),
            "themes": q.themes, "case": q.case.as_ref().map(|c| c.step), "story": q.story.as_ref().map(|s| (s.why, s.votes, s.storm)), "press": q.press, "jail": q.jail, "boss": q.boss, "sham": q.sham.as_ref().map(|s| s.step), "cell": q.cell.is_some(),
            "orders": q.orders.iter().map(|o| (o.a, o.t)).collect::<Vec<_>>(), "bones": q.bones,
        })).collect();
        json!({"week": self.round, "event": self.event(), "city": self.city, "players": players})
    }
    pub fn view(&self, me: usize, linked: bool) -> Value {
        let over = self.outcome.is_some();
        let players: Vec<Value> = self
            .players
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let exact = i == me || over || self.players[me].informed || self.truce(me).map_or(false, |t| [t.lead, t.other].contains(&(i as u8))) || self.has(me, UNIVERSITY);
                let taken: Vec<_> = [Act::Dig, Act::Reveal, Act::Raid, Act::Probe, Act::Fan, Act::Smear, Act::Frame, Act::Lean].iter().filter_map(|&a| self.taken(me, Order { a, t: i as u8 }).map(|w| (a, w))).collect();
                let mut v = json!({
                    "name": p.name, "look": p.look, "faith": p.faith, "honesty": self.honesty(i), "pull": self.pull(i), "path": p.path.iter().rev().take(6).rev().collect::<Vec<_>>(), "votes": if exact { p.votes } else { self.polls[i] }, "exact": exact,
                    "themes": p.themes, "doubts": p.doubts.iter().filter(|d| d.1 >= self.round).collect::<Vec<_>>(), "press": p.press, "boss": p.boss, "deputies": self.deputies(i), "trusted": self.round <= p.trust, "idea": p.idea.filter(|x| p.boss == Some(me as u8) && self.allowed(i, &[], x.0, linked)).map(|x| json!({"a": x.0.a, "t": x.0.t, "yes": x.1})), "waiting": p.pool, "hot": p.hot,
                    "team": if self.mode == Mode::Teams { Some(p.team) } else { None },
                    "ally": self.truce(i).map(|t| if t.lead as usize == i { t.other } else { t.lead }), "common": self.common(me, i),
                    "cell": p.cell.is_some(), "lead": self.lead(i), "shaky": self.shaky(i), "odds": [self.odds(i, 2, i == me), self.odds(i, 3, i == me)], "jail": p.jail, "struck": p.struck, "record": p.record, "fickle": p.fickle, "favours": p.favours, "seat": p.seat, "can_seat": self.can_promise(me, i), "smell": self.hint(me, i),
                    "taken": taken, "file": self.players[me].files.iter().find(|f| f.p as usize == i), "proof": self.proof(me, i), "charge": self.charge(me, i).is_some(), "held": self.held(me, i), "fresh": self.fresh(me, i), "unknown": self.unknown(me, i), "echo": self.echo(i, Some(me as u8).filter(|_| i != me)), "advice": self.advice(me, i), "voice": self.voice(i),
                    // Who did what, once everybody knows about the case. Only the suspect knows about the bribes paid.
                    "trail": if let Some(s) = &p.sham { Some(s.trail.iter().collect::<Vec<_>>()) } else { p.case.as_ref().filter(|c| i == me || c.step > 1 || self.proof(me, i)).map(|c| c.trail.iter().filter(|x| i == me || x.1 != "talk").collect::<Vec<_>>()) },
                    "court": p.case.as_ref().filter(|_| self.proof(me, i)).map(|c| (c.step, self.at_stake(i))),
                    // Without a proof, nobody can tell a true case from a false one.
                    "bench": if self.shaky(i) { Some((p.sham.as_ref().map_or(2, |s| s.step), self.bribes(i), vec![], 0)) } else { p.case.as_ref().filter(|c| c.step > 1).map(|c| (c.step, c.bought, c.charges.clone(), 25 * c.extra())) },
                    // A part of the votes lost goes to those who moved the case forward.
                    "share": p.case.as_ref().filter(|c| c.step > 1 && !self.shaky(i)).map(|c| c.finders.iter().any(|&f| self.side(f as usize) == self.side(me))),
                    "part": if self.bound(me, i) { self.parting(me, i) } else { 0 }, "led": self.owned(i as u8, None), "crew": self.crew(i), "closet": p.bones.len(), "carry": p.carry,
                });
                if self.side(i) == self.side(me) {
                    v["money"] = p.money.into();
                }
                if i == me || over {
                    let (now, goal) = self.agenda(i);
                    v["money"] = p.money.into();
                    v["secrets"] = p.secrets.into();
                    v["dirt"] = json!(p.dirt);
                    v["bones"] = json!(p.bones);
                    v["known"] = json!(p.bones.iter().map(|&b| self.finders(i, b)).collect::<Vec<_>>());
                    v["offer"] = json!(p.offer);
                    v["story"] = p.story.as_ref().map_or(Value::Null, |s| json!({
                        "why": s.why, "by": s.by, "votes": s.votes, "storm": s.storm, "base": s.base, "fake": s.fake, "dirt": s.dirt, "bones": s.bones,
                        "risk": self.search(i), "sting": justice::sting(p.votes), "ruin": s.secrets >= RESIGN_AT, "price": self.hush(i), "hush": 0, "sorry": s.sorry(), "lies": s.lies(), "loud": s.loud(self.echo(i, s.by).0), "echo": self.echo(i, s.by), "shame": SHAME * self.echo(i, s.by).0 / 100, "calm": SHAME / 2, "doubt": DOUBT,
                    }));
                    v["case"] = p.case.as_ref().map_or(Value::Null, |c| json!({
                        "step": c.step, "left": c.left, "bought": c.bought, "charges": c.charges, "extra": 25 * c.extra(), "why": c.why, "by": c.by, "toll": self.toll(i), "harm": self.harm(i),
                        "sorry": self.harm(i) * (c.step + 2).min(4) / 4, "next": self.harm(i) / 5, "ruin": self.at_stake(i), "last": p.record >= 2 && !self.full(), "talk": LEAK,
                    }));
                    v["sham"] = p.sham.as_ref().map_or(Value::Null, |s| json!({"step": s.step, "left": s.left, "fresh": s.fresh, "sued": s.sued, "bought": self.bribes(i)}));
                    v["cried"] = json!(p.cell.as_ref().map(|c| c.cried));
                    v["stakes"] = json!([self.harm(i), self.fine(i), self.at_stake(i)]);
                    v["heat"] = json!([p.heat, self.pace(i), self.cover_price(i)]);
                    v["revenge"] = json!(self.avenge(i));
                    v["scars"] = json!(p.scars.iter().filter(|s| s.weeks > 0).map(|s| json!([Some(s.by).filter(|_| s.known), s.weeks])).collect::<Vec<_>>());
                    v["bet"] = json!(p.bet);
                    v["meeting"] = json!(p.meeting.map(|(t, w)| (t, w, self.forecast(i, t as usize / THEMES, t % THEMES as u8))));
                    v["cred"] = p.cred.into();
                    v["agenda"] = json!([p.agenda, now, goal]);
                }
                v
            })
            .collect();
        // Everything the page needs to show the possible moves, so it holds no rules.
        let orders = &self.players[me].orders;
        let mut can = vec![];
        for a in ALL_ACTS {
            for t in 0..if a == Act::Meeting { 3 * THEMES } else { self.districts.len().max(self.players.len()).max(THEMES) } {
                // These need no target; every other action can be aimed at anything.
                let single = matches!(a, Act::CallOff | Act::Bribe | Act::Confess | Act::Cover | Act::Plead | Act::Foreign | Act::Expert | Act::Agent | Act::Propaganda | Act::Hush | Act::Sorry | Act::Deny | Act::Sue
                    | Act::Poll | Act::Exploit | Act::Rally | Act::Fund | Act::Clean | Act::Serve | Act::Export | Act::Comeback);
                if !(single && t > 0) && self.allowed(me, orders, Order { a, t: t as u8 }, linked) {
                    can.push(json!([a, t]));
                }
            }
        }
        // What the agent and the expert know. Without them: only how tense it is.
        let q = &self.players[me];
        let (spy, foresee) = (self.round <= q.agent || over, self.round <= q.expert);
        let deeds: Vec<Value> = self.deeds.iter().rev().filter_map(|d| {
            let open = d.a.open_attack();
            let known = open || spy || self.side(d.p as usize) == self.side(me);
            let felt = matches!(d.a, Act::Smear | Act::Lean) || d.a == Act::Frame && d.t as usize == me;
            (known || felt).then(|| json!({"p": Some(d.p).filter(|_| known), "a": d.a, "t": d.t, "week": d.week}))
        }).collect();
        let plots: Vec<Value> = (0..self.players.len()).filter(|&p| self.side(p) != self.side(me))
            .filter_map(|p| self.players[p].plot.map(|(o, w)| (p, o, w)))
            .filter(|&(p, o, w)| w >= self.round && !self.players[p].press && self.rival(p, o.t as usize))
            .map(|(p, o, w)| json!({"p": p, "a": o.a, "t": o.t, "week": w})).collect();
        // Allies share their plans.
        let team = self.side(me);
        let ally_orders: Vec<Order> = (0..self.players.len()).filter(|&p| p != me && self.side(p) == team).flat_map(|p| self.players[p].orders.clone()).collect();
        let topics: Vec<Value> = q.themes.iter().map(|&t| {
            let ((risk, why), halls) = (self.risk(me, t), [0, 1, 2].map(|h| self.forecast(me, h, t)));
            json!({"t": t, "risk": risk, "why": why, "halls": halls})
        }).collect();
        let firms: Vec<i32> = (0..self.sectors()).map(|s| self.commission(me, s)).collect();
        let gifts: Vec<i32> = (0..self.districts.len()).map(|d| self.gift(d)).collect();
        let price = |a: Act| self.price(me, Order { a, t: 0 });
        let sins: serde_json::Map<String, Value> = ALL_ACTS.iter().filter(|&&a| a == Act::Hush && q.story.is_some() || self.sin(me, Order { a, t: 0 }) > 0 && a != Act::Hush)
            .map(|&a| (json!(a).as_str().unwrap().into(), json!((0..self.districts.len()).map(|t| self.sin(me, Order { a, t: t as u8 })).collect::<Vec<_>>()))).collect();
        let sites = |a: Act| (0..self.districts.len()).map(|t| self.price(me, Order { a, t: t as u8 })).collect::<Vec<_>>();
        json!({
            "cols": self.cols, "can": can, "max": self.max(me),
            "ally_orders": ally_orders, "first_vote": self.first_vote(), "qualify": self.qualify, "bored": self.bored(me), "quick": QUICK,
            "ledger": self.ledger[me], "city_was": self.city_was, "city_why": self.city_why,
            "quiet": quiet(self.rounds),
            "rent": (0..self.districts.len()).map(|d| self.rent(d)).collect::<Vec<_>>(), "floor": RENT, "budget": self.budget(me), "floors": self.floors(me), "favor": FAVOR,
            "draft": self.draft, "share": self.share(), "swap": SWAP, "swapped": self.players[me].swapped,
            "strings": STRINGS, "guess": self.guess, "debate": (0..THEMES).map(|t| self.seen(t)).collect::<Vec<_>>(), "tied": self.players[me].themes.iter().filter(|&&t| self.tied(me, t)).collect::<Vec<_>>(), "caught": CAUGHT, "gift": GIFT, "doubt": DOUBT, "jackpot": JACKPOT,
            "expert": q.expert.saturating_sub(self.round) + foresee as u32, "trend": if foresee { self.aim.iter().zip(&self.debate).map(|(a, d)| (a - d > 12) as i32 - (a - d < -12) as i32).collect() } else { vec![] }, "boom": self.boom.first().filter(|_| foresee), "shone": self.shone,
            "agent": q.agent.saturating_sub(self.round) + (self.round <= q.agent) as u32, "deeds": deeds, "plotting": plots.len(), "plots": if spy { plots } else { vec![] },
            "halls": (0..3).map(|t| (HALLS[t].1, HALLS[t].2)).collect::<Vec<_>>(), "topics": topics, "attract": ATTRACT, "give_up": GIVE_UP, "team": TEAM, "recruits": RECRUITS + self.has(self.side(me), GARDENS) as i32, "per_vote": PER_VOTE, "per_pay": PER_PAY, "reserve": RESERVE * self.actions as i32, "idle": IDLE, "relief": RELIEF.map(|x| 100 * x.1 / MAX_CITY), "rescue": RESCUE, "praise": RELIEF.map(|x| PRAISE * (1 + x.1.min(MAX_CITY - self.city))), "thanks": self.reach(THANKS), "leader": LEADER / 10, "crew_why": self.crew_why[me],
            "gain": (0..self.districts.len()).map(|d| self.gain(team, d) / 10).collect::<Vec<_>>(), "pays": (0..self.districts.len()).map(|d| self.pays(d)).collect::<Vec<_>>(),
            "desk": self.desk(me),
            "rates": (0..self.players.len()).map(|t| self.transfer(me, t)).collect::<Vec<_>>(),
            "aid": self.aid.iter().filter(|a| self.side(a.p as usize) == team).collect::<Vec<_>>(), "help": HELP,
            "electors": self.electors, "undecided": self.undecided(),
            "bonus": self.agenda_bonus(), "block": self.block(me as u8),
            "cash": self.players[me].money - self.spent(me, orders), "amends": self.amends(me),
            "price": {"dig": price(Act::Dig), "expert": price(Act::Expert), "agent": price(Act::Agent), "meeting": HALLS.map(|h| h.0), "propaganda": price(Act::Propaganda), "foreign": price(Act::Foreign), "posters": POSTERS.map(|x| x.0), "campaign": price(Act::Campaign), "recruit": price(Act::Recruit), "block": price(Act::Block), "probe": price(Act::Probe),
                "serve": price(Act::Serve), "clean": self.amends(me).get(orders.iter().filter(|o| o.a == Act::Clean).count()).map_or(0, |c| c.0), "relief": RELIEF.map(|x| x.0), "export": price(Act::Export), "build": sites(Act::Build), "favor": sites(Act::Favor),
                "smear": price(Act::Smear), "rig": price(Act::Rig), "poll": price(Act::Poll), "divert": price(Act::Divert), "fan": price(Act::Fan), "frame": price(Act::Frame), "raid": price(Act::Raid), "lean": price(Act::Lean), "rally": price(Act::Rally), "twist": price(Act::Twist)},
            "reach": {"posters": POSTERS.map(|x| self.reach(x.1)), "propaganda": self.reach(PROPAGANDA), "crew": self.reach(self.crew(me) / PER_VOTE)},
            "bone": BONE, "gifts": gifts, "next_gifts": GIFTS, "big": BIG, "firms": firms, "deals": DEALS, "stain": justice::STAIN.0, "sins": sins, "resign": RESIGN_AT, "pay_back": PAY_BACK, "donors": self.players[me].donors,
            "freed": FREED, "mode": self.mode, "round": self.round, "rounds": self.rounds, "city": self.city,
            "me": me, "players": players, "districts": self.districts,
            "corp": {"on": self.corp, "votes": self.corp_votes, "targets": self.corp_targets, "led": self.owned(CORP, None)},
            "event": self.event(), "next": self.next_event().map(|e| if e == Accident { json!("surprise") } else { json!(e) }), "struck": self.struck, "abroad": ABROAD / 10, "need": self.need(),
            "free_probe": self.free_probe, "linked": linked, "log": self.log.iter().filter(|l| over || !l.quiet() || l.p.map_or(false, |p| self.side(p as usize) == self.side(me))).collect::<Vec<_>>(),
            "orders": self.players[me].orders, "outcome": self.outcome, "eligible": self.eligible(), "ranking": self.ranking(), "second": self.second(), "earn": EARN,
        })
    }
}
