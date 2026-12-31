//! The game: two hired killers fill the pages of a book of contracts, together.
//! `docs/plan.md` is what it is to be.
//!
//! `place` is the ground, `people` everyone in it, `minds` what they think, `player`
//! one of the two, `pages` the contracts, and this file the match: who is hit, what
//! a hand does, and when a page is filled. `gear` is what the two carry, `belt` how
//! they use it and `things` what is thrown and dropped. `view` and `hud` draw it and
//! `bot` plays it. Lengths are meters in the rules and eight units a meter in the scene.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use belt::is_spent;
use gear::{DROWSY, Gear, Kit, Row, SIDES};
use kept::Kept;
use look::{Look, PLAYERS};
use minds::{Around, BEHIND, Noise};
use pages::{DRILL, HASTE, JAMS, MOST_HEAVIES, Odds, PAGES, Page, Tally, STOPS, WAVE_EVERY, WAVES, Way, void};
use people::{Kind, Mind, Person, Role, STEP, steps, stop, struck, wrapped};
use place::{BODY, Ground, LOW, Leaf, Place, Stand, TALL, place};
use player::{ALONE, BLEED, Doing, Felt, Player, Task, Turns, WINDED};
use cameras::Lens;
use climbs::Climb;
use fires::Fire;
use nests::Marksman;
use pings::Ping;
use training::Run;
use things::{Blast, Cloud, Drop, Thing};
use traps::{Trap, Traps};
use windows::Pane;

pub mod acts;
pub mod areas;
pub mod belt;
pub mod bodies;
pub mod bot;
pub mod cameras;
pub mod climbs;
pub mod dark;
pub mod dress;
pub mod figure;
pub mod fires;
pub mod gallery;
pub mod gear;
pub mod hud;
pub mod kept;
pub mod lessons;
pub mod letters;
pub mod lodge;
pub mod look;
pub mod mate;
pub mod menu;
pub mod minds;
pub mod nests;
pub mod opera;
pub mod pages;
pub mod panel;
pub mod people;
pub mod place;
pub mod plan;
pub mod pier;
pub mod pings;
pub mod player;
pub mod rooms;
pub mod school;
pub mod things;
pub mod town;
pub mod training;
pub mod traps;
pub mod view;
pub mod windows;
pub mod words;

/// The canvas, in pixels.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);
/// The players of a match.
pub const SEATS: usize = 2;
pub const NAMES: [&str; SEATS] = ["Wren", "Sable"];

pub const FIRE: Act = Act::of(World::ACTIONS, "fire");
pub const AIM: Act = Act::of(World::ACTIONS, "aim");
pub const USE: Act = Act::of(World::ACTIONS, "use");
pub const RUN: Act = Act::of(World::ACTIONS, "run");
pub const CROUCH: Act = Act::of(World::ACTIONS, "crouch");
pub const RELOAD: Act = Act::of(World::ACTIONS, "reload");
pub const DRAW: Act = Act::of(World::ACTIONS, "draw");
pub const SWAP: Act = Act::of(World::ACTIONS, "swap");
pub const GEAR: Act = Act::of(World::ACTIONS, "gear");
pub const POINT: Act = Act::of(World::ACTIONS, "point");
pub const PLAN: Act = Act::of(World::ACTIONS, "plan");
pub const SLOWER: Act = Act::of(World::ACTIONS, "slower");
pub const FASTER: Act = Act::of(World::ACTIONS, "faster");
/// The places of the inventory: two guns, then the belt.
pub const SLOTS: [Act; 5] = [
    Act::of(World::ACTIONS, "slot_1"),
    Act::of(World::ACTIONS, "slot_2"),
    Act::of(World::ACTIONS, "slot_3"),
    Act::of(World::ACTIONS, "slot_4"),
    Act::of(World::ACTIONS, "slot_5"),
];

/// The numbers a person tunes while watching. `tuning.toml` is the only place the
/// values live, and says what each does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub bg_color: Color,
    /// The page a match opens on, and whether it is begun at once.
    pub page: u8,
    pub begin: bool,
    /// Whether one who has not been in a training room yet is asked in first.
    pub welcome: bool,
    /// A training room in place of the page, from 1; 0 for none.
    pub room: u8,
    /// Easy 0, fair 1, hard 2.
    pub odds: u8,
    pub look_speed: f32,
    pub view_angle: f32,
}

impl Tuning {
    /// As a player finds it who has been here before: at the book, with no first screen.
    pub fn at_the_book() -> Tuning {
        Tuning { welcome: false, ..Tuning::default() }
    }
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step. A place is in meters.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Opened { page: u8 },
    /// One of the two put on someone else's clothes.
    Changed { by: u8, x: f32, y: f32 },
    /// One of the two changed what they wear, or its color.
    Dressed { seat: u8 },
    Shot { by: Option<u8>, gun: u8, x: f32, y: f32 },
    Dry { by: u8 },
    Reloaded { by: u8, x: f32, y: f32 },
    Drew { by: u8 },
    /// A shot met a wall.
    Struck { x: f32, y: f32 },
    Hit { person: u8, by: u8, head: bool },
    Killed { person: u8, by: u8 },
    Subdued { person: u8, by: u8, x: f32, y: f32 },
    Hurt { seat: u8 },
    Downed { seat: u8 },
    Revived { seat: u8 },
    Lost { seat: u8 },
    Alerted { person: u8, x: f32, y: f32 },
    BodyFound { person: u8, by: u8 },
    Alarm,
    Picked { door: u8, x: f32, y: f32 },
    DoorOpened { x: f32, y: f32 },
    /// A window's latch gave, and one of the two went through one.
    Forced { x: f32, y: f32 },
    Climbed { by: u8, x: f32, y: f32 },
    Step { by: u8, runs: bool, x: f32, y: f32 },
    /// One of the two came down from somewhere.
    Thud { by: u8, x: f32, y: f32 },
    /// Someone who went over an edge is down.
    Dropped { x: f32, y: f32 },
    /// The hand is on another place of the belt.
    Picks { by: u8 },
    /// One of the two set how their view turns.
    Turned { by: u8 },
    Threw { by: u8, x: f32, y: f32 },
    Landed { gear: Gear, x: f32, y: f32 },
    /// A rock met someone.
    Bonked { person: u8, by: u8, x: f32, y: f32 },
    /// One of the two shoved someone.
    Shoved { by: u8, x: f32, y: f32 },
    /// A dart met someone, and the first that did when `first`.
    Darted { person: u8, by: u8, first: bool, x: f32, y: f32 },
    Asleep { person: u8, x: f32, y: f32 },
    /// A shield took it.
    Blocked { x: f32, y: f32 },
    /// It went to pieces.
    ShieldBroke { x: f32, y: f32 },
    /// One with a long rifle is at a balcony, has the line on one of the two, or is down.
    Marksman { x: f32, y: f32 },
    Lined { seat: u8 },
    MarksmanDown { by: u8 },
    /// One in plates is among those who come.
    Plated,
    /// Those who come threw a flash.
    Tossed { x: f32, y: f32 },
    /// One of them has stopped the drill.
    DrillStopped,
    Glass { x: f32, y: f32 },
    Rang { x: f32, y: f32 },
    Answered { x: f32, y: f32 },
    Smoked { x: f32, y: f32 },
    Flashed { x: f32, y: f32 },
    SetDown { by: u8, x: f32, y: f32 },
    Blasted { x: f32, y: f32 },
    Jammed { by: u8 },
    Drank { x: f32, y: f32 },
    LampLoose { x: f32, y: f32 },
    LampFell { x: f32, y: f32 },
    Mishap { person: u8, x: f32, y: f32 },
    Mended { seat: u8 },
    /// Rocks or rounds went into a pocket.
    Took { by: u8, x: f32, y: f32 },
    Hid { person: u8, x: f32, y: f32 },
    DrillStarted,
    DrillJammed,
    SafeOpen,
    CaseTaken { by: u8 },
    /// A box of papers is alight, is put out by one of those who come, or is ash.
    Lit { x: f32, y: f32 },
    FireOut { x: f32, y: f32 },
    Ash { x: f32, y: f32 },
    /// A bag is in the boat.
    BagAway { by: u8 },
    /// Someone went into the sea.
    Splash { x: f32, y: f32 },
    /// Someone goes over a wall with nothing behind it.
    Fell { x: f32, y: f32 },
    /// The guns on the ridge bring the snow down.
    Ridge,
    /// The helicopter is on its way in.
    Rotor,
    /// The lamps indoors go out, and come on again.
    PowerCut { x: f32, y: f32 },
    PowerBack { x: f32, y: f32 },
    /// A camera has made something out, and one is no more.
    CameraSaw { x: f32, y: f32 },
    CameraBroke { x: f32, y: f32 },
    /// One of the two points something out.
    Pointed { by: u8, x: f32, y: f32 },
    Wave { number: u8 },
    Filled { pay: i32 },
    /// A guard's foot comes down near one of the two.
    Tread { near: bool, x: f32, y: f32 },
    /// A guard has begun to wonder about something.
    Wondered { x: f32, y: f32 },
    /// A new stamp comes down on the page.
    Stamped,
    Void,
    /// A board of a training room is hit, and falls.
    Board { by: u8, x: f32, y: f32 },
    /// A step of a training room is done, one has to be done again, and a whole room is.
    Passed,
    Again,
    /// Someone had a step of one set out anew.
    Restarted,
    Learnt { room: u8 },
    Joined { seat: u32 },
    Left { seat: u32 },
}

/// Where a match is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Phase {
    /// The book is open: a page is chosen, and each says when they are ready.
    Book { ready: [bool; SEATS] },
    On,
    /// The page is filled, or void for `why`. `since` counts the steps.
    /// `new` are the stamps the page did not bear before.
    Over { why: Option<String>, pay: i32, new: u8, since: u32 },
}

/// The safe of a loud page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Drill {
    pub on: bool,
    /// Steps it has turned.
    pub turned: u32,
    /// How often it has jammed, and whether it is now.
    pub jams: u8,
    pub jammed: bool,
    /// A charge has done a part of its work.
    pub blown: bool,
    /// Steps one of those who come has had a hand on it.
    pub meddled: u32,
    pub open: bool,
}

/// A case or a bag from the safe: nowhere yet, on the floor, with a player, or away.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Case {
    InSafe,
    Floor { at: Vec3 },
    With { seat: u8 },
    Away,
}

/// The line of a shot, seen for a moment.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    pub from: Vec3,
    pub to: Vec3,
    pub left: u8,
    /// Whether it met a body.
    pub red: bool,
}

/// What one of the two did on a page, to be read side by side at its end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deeds {
    /// Whom they put down, dead or asleep, and how often by the head.
    pub down: u16,
    pub heads: u16,
    /// Shots, and how many of them met someone.
    pub shots: u16,
    pub met: u16,
    /// How often they fell, and brought the other back.
    pub fell: u16,
    pub back: u16,
}

/// The whole state of the game. The place is no part of it but for its doors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub tick: u32,
    pub page: u8,
    /// How hard the next page is made, and the best each page has paid so far.
    pub odds: Odds,
    pub best: Vec<i32>,
    /// The stamps each page bears, a bit for each of its feats.
    pub stamps: Vec<u8>,
    pub phase: Phase,
    pub players: Vec<Option<Player>>,
    pub prev_inputs: Vec<Input>,
    /// Who has touched anything yet. One who plays alone has a second seat that holds
    /// nothing and is not away, so a seat is taken only once a hand is on it.
    pub woken: [bool; SEATS],
    /// Whether someone made of code comes along with one who plays alone, and that one,
    /// while they do.
    pub with: bool,
    pub mate: Option<bot::Bot>,
    /// What each of the two wears, which is theirs to choose while the book is open.
    pub looks: [Look; SEATS],
    /// What each takes to a page, by the page's kind, and the row of the book they
    /// are at.
    pub kits: [[Kit; 2]; SEATS],
    pub rows: [Row; SEATS],
    pub people: Vec<Person>,
    pub leaves: Vec<Leaf>,
    /// Steps since the alarm.
    pub alarm: Option<u32>,
    pub waves: u8,
    pub tally: Tally,
    pub deeds: [Deeds; SEATS],
    pub drill: Drill,
    pub cases: Vec<Case>,
    /// How each box of papers fares, where the page has any.
    pub fires: Vec<Fire>,
    pub traces: Vec<Trace>,
    pub things: Vec<Thing>,
    pub clouds: Vec<Cloud>,
    pub blasts: Vec<Blast>,
    pub drops: Vec<Drop>,
    /// How each window is.
    pub panes: Vec<Pane>,
    /// Steps for which no call gets out.
    pub jam: u32,
    pub traps: Traps,
    /// Steps until the one of two marks who is left hears of the other.
    pub hears: Option<u32>,
    /// The cameras, in the order the place has them.
    pub lenses: Vec<Lens>,
    /// What each of the two points out.
    pub pings: [Option<Ping>; SEATS],
    /// Steps each has held the button of the plan: it is up from `plan::HELD` on.
    pub plans: [u8; SEATS],
    /// Steps for which all who play have held `start`, to let a page go.
    pub quits: u8,
    /// How each likes their view to turn, and steps for which it still says so.
    pub turns: [Turns; SEATS],
    pub turned: [u8; SEATS],
    /// One with a long rifle over a loud page, and steps until the next.
    pub marksman: Option<Marksman>,
    pub nest_due: u32,
    /// Steps since what takes the two away was called.
    pub called: u32,
    /// Steps the lamps indoors are still out.
    pub dark: u32,
    /// What each of the two has been told.
    #[serde(default)]
    pub lessons: [Lessons; SEATS],
    /// Steps everyone left has stood at the way out, the page's work done.
    pub leaving: u32,
    /// The training room the book is open at or the two are in, if it is not a page.
    #[serde(default)]
    pub training: Option<Run>,
    /// The training rooms that have been gone through, a bit for each.
    #[serde(default)]
    pub learnt: u32,
    /// What it is to each of the two where they stand: public, the staff's or private.
    #[serde(default)]
    pub areas: [areas::Stood; SEATS],
    /// The first screen, while it is up: which of its two choices it is at.
    #[serde(default)]
    pub greets: Option<u8>,
}

/// A shot to be worked out: who fired it, if one of the people, and with what gun.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub person: Option<usize>,
    pub from: Vec3,
    pub toward: Vec3,
    pub damage: f32,
    pub gun: u8,
}

/// How fast one who runs over an edge goes up: enough for a gap of three meters.
const LEAPS: f32 = 2.6;

/// For how long `start` is held to let a page go.
pub const QUITS: u8 = 75;

/// Whether a circle of `wide` about `at` reaches into `rect`.
pub fn within(rect: Rect, at: Vec2) -> bool {
    at.x >= rect.x && at.x <= rect.right() && at.y >= rect.y && at.y <= rect.bottom()
}

impl World {
    pub fn page(&self) -> &'static Page {
        match &self.training {
            Some(run) => &run.course().page,
            None => &PAGES[self.page as usize % PAGES.len()],
        }
    }

    /// How hard it is made now: a training room is the same on any odds.
    pub fn hard(&self) -> Odds {
        if self.training.is_some() { Odds::Fair } else { self.odds }
    }

    /// The place of the page the book is open at.
    pub fn ground(&self) -> &'static Place {
        place(self.page().ground)
    }

    pub fn player(&self, seat: usize) -> Option<&Player> {
        self.players.get(seat)?.as_ref()
    }

    /// Those who still play.
    pub fn left(&self) -> impl Iterator<Item = (usize, &Player)> {
        (self.players.iter().enumerate())
            .filter_map(|(seat, player)| player.as_ref().map(|player| (seat, player)))
            .filter(|(_, player)| !player.lost)
    }

    /// The kit a seat takes to the page the book is open at.
    pub fn kit(&self, seat: usize) -> &Kit {
        if let Some(run) = &self.training {
            return run.kit();
        }
        &self.kits[seat % SEATS][self.page().way as usize]
    }

    /// Which of what was in the safe a seat carries.
    pub fn carries(&self, seat: usize) -> Option<usize> {
        self.cases.iter().position(|case| *case == Case::With { seat: seat as u8 })
    }

    fn mark(&self) -> Option<&Person> {
        self.people.first()
    }

    /// What a mark is called: the page's own name, or one of the two.
    pub fn mark_name(&self, k: usize) -> &'static str {
        self.page().twins.and_then(|names| names.get(k).copied()).unwrap_or(self.page().mark)
    }

    /// The marks who are still alive.
    pub fn marks_left(&self) -> impl Iterator<Item = (usize, &Person)> {
        self.people.iter().enumerate().filter(|(_, person)| person.kind == Kind::Mark && !person.is_dead())
    }

    /// Whether the page's names are dead, and whether one of two has yet to hear.
    fn count_marks(&mut self) {
        if self.page().alive {
            // `judge` sees to it.
            return;
        }
        let left = self.marks_left().count();
        // In a training room there may be none at all.
        self.tally.mark = left == 0 && (self.training.is_none() || self.people.iter().any(|person| person.kind == Kind::Mark));
        if left == 1 && self.page().twins.is_some() && self.hears.is_none() {
            self.hears = Some(match (self.left().count(), &self.mate) {
                (1, _) => pages::HEARS_ALONE,
                (_, Some(_)) => pages::HEARS_WITH,
                _ => pages::HEARS,
            });
        }
    }

    /// The one of two who is left hears of the other, and is gone.
    fn step_twins(&mut self, events: &mut Vec<Event>) {
        let Some(left) = self.hears.filter(|_| !self.tally.mark) else {
            return;
        };
        self.hears = Some(left.saturating_sub(1));
        // Once they have heard they run, as soon as they can.
        if left > 1 {
            return;
        }
        let page = self.page();
        let Some((k, _)) = self.marks_left().next() else {
            return;
        };
        let person = &mut self.people[k];
        if person.is_unaware() {
            person.way.clear();
            person.mind = minds::run_off(page);
            events.push(Event::Alerted { person: k as u8, x: person.pos.x, y: person.pos.y });
        }
    }

    /// What the page asks is done, but for getting away.
    pub fn done(&self) -> bool {
        self.training.is_none() && self.tally.mark
            && match self.page().way {
                Way::Quiet => true,
                Way::Loud => self.tally.loot >= self.page().loot.least,
            }
    }

    /// Sets the page's people and the two where it begins.
    pub fn open_page(&mut self) {
        if self.training.is_some() {
            return self.open_room();
        }
        let page = self.page();
        self.phase = Phase::On;
        let extra = (self.odds == Odds::Hard).then_some(&page.extra);
        self.people = page.roles.iter().chain(extra).enumerate().map(|(k, role)| Person::new(role, k as u8)).collect();
        // No two evenings run to the same minute.
        for (k, person) in self.people.iter_mut().enumerate() {
            // Nor do the guests and the staff of a quiet one begin where they did the last time.
            if let Some(role) = page.role(k as u8).filter(|role| role.kind.is_bystander() && role.minds.is_none() && page.way == Way::Quiet) {
                let stop = self.rng.range_i32(0, role.round.len() as i32) as usize;
                let at = role.round[stop];
                if page.starts.iter().all(|(start, _)| start.distance(at.at) > 13.0) {
                    (person.pos, person.heading, person.stop, person.wait) = (at.at, at.facing, stop as u16, steps(at.seconds));
                }
            }
            person.wait = (person.wait as f32 * self.rng.range_f32(0.3, 1.0)) as u32;
        }
        self.clear_place();
        self.alarm = None;
        self.waves = 0;
        self.tally = Tally::default();
        self.deeds = Default::default();
        self.drill = Drill::default();
        self.cases = if page.papers.is_empty() { vec![Case::InSafe; page.loot.count.into()] } else { Vec::new() };
        self.fires = vec![Fire::default(); page.papers.len()];
        self.traces.clear();
        self.jam = 0;
        self.leaving = 0;
        self.quits = 0;
        // Who comes along begins anew as well: what they were asked was of the last page.
        self.mate = self.mate.take().map(|_| bot::Bot::new(1, bot::Style::Along));
        self.hears = None;
        for seat in 0..SEATS {
            if self.players[seat].is_some() {
                self.players[seat] = Some(self.fresh(seat));
            }
        }
    }

    /// Before the safe, on its floor.
    pub fn safe(&self) -> Vec3 {
        let spots = &self.ground().spots;
        spots.safe.at_height(spots.high.safe)
    }

    /// The middle of the drill on the front of the safe, which looks south everywhere.
    pub fn drill_at(&self) -> Vec3 {
        self.safe() + vec3(0.0, -0.32, 1.02)
    }

    /// Where those who would stop the drill go: they halt half a meter short of it, with the
    /// drill at their hands.
    pub fn drill_foot(&self) -> Vec3 {
        self.safe() + vec3(0.0, 0.1, 0.0)
    }

    /// Whether a player is where the page is left.
    pub fn is_out(&self, player: &Player) -> bool {
        let page = self.page();
        within(page.exit, player.pos) && (page.exit_up - 1.0..page.exit_up + 2.5).contains(&player.z)
    }

    /// Whoever lies there or falls comes to a floor, and those who come down hard are
    /// heard and found where they lie.
    fn step_falls(&mut self, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let ground = self.ground();
        for person in self.people.iter_mut().filter(|person| person.is_down() && !person.hidden) {
            if let Some(deep) = person.sink(ground).filter(|deep| *deep > 1.0) {
                noises.push(Noise { at: person.at(), reach: 9.0 + deep, alarming: false, lure: true });
                events.push(Event::Dropped { x: person.pos.x, y: person.pos.y });
            }
        }
    }

    /// Hurts one who came down hard. Plates are no help.
    pub(crate) fn bruise(&mut self, seat: usize, much: f32, events: &mut Vec<Event>) {
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        let (armor, at) = (std::mem::take(&mut player.armor), player.pos);
        self.hurt(seat, much, at, events);
        if let Some(player) = self.players[seat].as_mut() {
            player.armor = armor;
        }
    }

    /// The page's place as it is before anyone has been there.
    fn clear_place(&mut self) {
        self.leaves = self.ground().leaves();
        self.panes = vec![Pane::Shut; self.ground().panes.len()];
        self.things.clear();
        self.clouds.clear();
        self.blasts.clear();
        self.drops.clear();
        self.traps = Traps::SET;
        self.dark = 0;
        self.pings = [None; SEATS];
        self.marksman = None;
        self.nest_due = 0;
        self.called = 0;
        self.lenses = vec![Lens::default(); self.ground().spots.cameras.len()];
    }

    fn fresh(&self, seat: usize) -> Player {
        let page = self.page();
        let (at, heading) = match &self.training {
            Some(run) => run.start(seat),
            None => page.starts[seat],
        };
        let mut player = Player::new(at, heading, *self.kit(seat));
        if self.training.is_some() {
            // On top of whatever stands there.
            player.z = self.ground().floor(at.at_height(20.0));
        }
        if seat == 1 && self.mate.is_some() && page.way == Way::Quiet {
            // They come along without what would show.
            player.armor = 0.0;
        }
        player
    }

    fn comings_and_goings(&mut self, inputs: &[Input; SEATS], events: &mut Vec<Event>) {
        for (seat, input) in inputs.iter().enumerate() {
            self.woken[seat] |= !input.away && *input != Input::NONE;
            let id = seat as u32;
            if let Some(player) = self.players[seat].take_if(|_| input.away) {
                if let Some(k) = self.carries(seat) {
                    let spots = &self.ground().spots;
                    // Not every training room has a safe: there it lies where they stood.
                    let safe = (spots.safe + vec2(0.0, 0.8)).at_height(spots.high.safe);
                    self.cases[k] = Case::Floor { at: if self.training.is_some() { player.at() } else { safe } };
                }
                for person in self.people.iter_mut().filter(|person| person.dragged == Some(seat as u8)) {
                    person.dragged = None;
                }
                for person in self.people.iter_mut().filter(|person| person.mind == (Mind::Held { by: seat as u8 })) {
                    person.mind = Mind::Calm;
                }
                events.push(Event::Left { seat: id });
            } else if !input.away && self.woken[seat] && self.players[seat].is_none() {
                self.players[seat] = Some(self.fresh(seat));
                // What they hold as they come is not pressed anew.
                self.prev_inputs[seat] = *input;
                self.unready(seat);
                events.push(Event::Joined { seat: id });
            }
        }
    }

    /// Whoever sits down at the book has not said yet that they are ready.
    pub(crate) fn unready(&mut self, seat: usize) {
        if let Phase::Book { ready } = &mut self.phase {
            ready[seat] = false;
        }
    }

    fn step_book(&mut self, pressed: &[Input; SEATS], events: &mut Vec<Event>) {
        let Phase::Book { mut ready } = self.phase else {
            return;
        };
        if self.step_welcome(pressed, &mut ready, events) || self.step_list(pressed, &mut ready, events) {
            return;
        }
        let mut turned = false;
        for (seat, pressed) in pressed.iter().enumerate().filter(|(seat, _)| self.players[*seat].is_some()) {
            let by = i32::from(pressed.down) - i32::from(pressed.up) + pressed.wheel.signum();
            if by != 0 {
                self.rows[seat] = self.rows[seat].next(by);
            }
            // At the row of the one who comes along, their things are chosen there.
            let whose = if self.rows[seat] == Row::Mate && self.mate.is_some() { 1 } else { seat };
            let was = self.looks[whose];
            if pressed.left != pressed.right {
                let by = if pressed.left { -1 } else { 1 };
                match self.rows[seat] {
                    Row::Page => {
                        self.page = (i32::from(self.page) + by).rem_euclid(PAGES.len() as i32) as u8;
                        turned = true;
                    }
                    Row::Odds => {
                        self.odds = self.odds.next(by);
                        ready = [false; SEATS];
                        events.push(Event::Picks { by: seat as u8 });
                    }
                    // There is nothing to choose while a friend sits there.
                    Row::Mate => {
                        self.with ^= self.mate.is_some() || self.players[1].is_none();
                        events.push(Event::Picks { by: seat as u8 });
                    }
                    Row::Outfit => self.looks[seat] = self.looks[seat].next_outfit(by),
                    Row::Color => self.looks[seat] = self.looks[seat].next_paint(by),
                    Row::Mouse => {
                        self.turns[seat] = self.turns[seat].faster(by);
                        events.push(Event::Picks { by: seat as u8 });
                    }
                    row => {
                        let way = PAGES[self.page as usize].way as usize;
                        self.kits[seat][way] = self.kits[seat][way].turned(row, by);
                        events.push(Event::Picks { by: seat as u8 });
                    }
                }
            }
            if pressed.held(SWAP) && whose != seat {
                let way = PAGES[self.page as usize].way as usize;
                self.kits[whose][way] = self.kits[whose][way].turned(Row::Kit, 1);
                events.push(Event::Picks { by: seat as u8 });
            } else if pressed.held(SWAP) {
                self.looks[seat] = self.looks[seat].next_outfit(1);
            }
            if pressed.held(RELOAD) && self.rows[seat] == Row::Mouse {
                self.turns[seat].flipped ^= true;
                events.push(Event::Picks { by: seat as u8 });
            } else if pressed.held(RELOAD) {
                self.looks[whose] = self.looks[whose].next_paint(1);
            }
            if self.looks[whose] != was {
                events.push(Event::Dressed { seat: seat as u8 });
            }
            ready[seat] ^= pressed.a || pressed.start;
        }
        if turned {
            ready = [false; SEATS];
            self.turn_leaf();
        }
        self.phase = Phase::Book { ready };
        if self.all_ready(ready) {
            self.open_page();
            events.push(Event::Opened { page: self.page });
        }
    }

    /// Whether everyone who is there has said they are ready.
    pub(crate) fn all_ready(&self, ready: [bool; SEATS]) -> bool {
        let mut here = (0..SEATS).filter(|&seat| self.players[seat].is_some()).peekable();
        here.peek().is_some() && here.all(|seat| ready[seat])
    }

    /// The picture behind the book is of the page's own place, and those of the page
    /// before are not in it.
    pub(crate) fn turn_leaf(&mut self) {
        self.clear_place();
        self.people.clear();
        self.cases.clear();
        self.traces.clear();
        for seat in 0..SEATS {
            if self.players[seat].is_some() {
                self.players[seat] = Some(self.fresh(seat));
            }
        }
    }

    /// What `use` would do now for a seat.
    pub fn task(&self, seat: usize) -> Option<Task> {
        let player = self.player(seat).filter(|player| player.is_up())?;
        if player.grip.is_some() || !player.is_standing() {
            // With both hands on a wall there is little else one can do.
            return self.at_window(player).or_else(|| self.at_climb(seat));
        }
        let (at, feet) = (player.pos, player.at());
        let ahead = Vec2::from_angle(player.heading);
        // In front of them, or as good as under them.
        let near = |to: Vec3, reach: f32| {
            let way = to.ground() - at;
            (to.z - feet.z).abs() < 1.2 && way.length() < reach && (way.length() < 0.7 || way.normalized().dot(ahead) > 0.25)
        };
        let reaches = |to: Vec3| self.ground().reaches(feet, to, &self.leaves);
        let high = &self.ground().spots.high;
        if player.dragging.is_some() {
            if self.page().alive && player.dragging == Some(0) {
                return Some(Task::Drop);
            }
            let bin = self.ground().spots.bins.iter().position(|bin| bin.on().far(feet) < 2.1);
            return Some(bin.map_or(Task::Drop, |bin| Task::Hide { bin: bin as u8 }));
        }
        if let Some((other, _)) = self.left().find(|(other, them)| *other != seat && them.down.is_some() && near(them.at(), 1.7) && reaches(them.at())) {
            return Some(Task::Revive { seat: other as u8 });
        }
        let nearest = |test: &dyn Fn(&Person) -> bool, reach: f32| {
            (self.people.iter().enumerate())
                .filter(|(_, person)| test(person) && near(person.at(), reach) && reaches(person.at()))
                .min_by(|a, b| a.1.pos.distance(at).total_cmp(&b.1.pos.distance(at)))
                .map(|(k, _)| k as u8)
        };
        let from_behind = |person: &Person| {
            person.is_unaware() && wrapped((at - person.pos).angle() - person.heading).abs() > BEHIND
        };
        // One who sees nothing is taken from any side.
        let taken = |person: &Person| from_behind(person)
            // Whoever is wanted alive and runs is caught by who runs faster.
            || self.page().alive && person.kind == Kind::Mark && person.is_up() && !person.is_unaware()
            || person.is_dazed() && !matches!(person.kind, Kind::Heavy | Kind::Plated)
            || person.kind == Kind::Shield && person.is_up() && wrapped((at - person.pos).angle() - person.heading).abs() > BEHIND;
        if let Some(person) = self.to_push(seat)
        {
            return Some(Task::Push { person });
        }
        if let Some(person) = nearest(&taken, 1.45) {
            return Some(Task::Subdue { person });
        }
        // And one who stands before them and knows them is shoved.
        let armed = |person: &Person| person.kind.is_armed() && matches!(person.mind, Mind::Fight { .. });
        if player.winded == 0
            && let Some(person) = nearest(&armed, 1.3)
        {
            return Some(Task::Shove { person });
        }
        if let Some(person) = nearest(&|person| person.kind == Kind::Mark && person.sleeps() && !self.tally.mark && !self.page().alive, 1.6) {
            return Some(Task::Finish { person });
        }
        let ground = self.ground();
        let door = (ground.doors.iter().zip(&self.leaves))
            .position(|(door, leaf)| leaf.locked && near(door.foot(), 1.5 + (door.high - door.low).length() * 0.3));
        if let Some(door) = door {
            return Some(Task::Pick { door: door as u8 });
        }
        if self.page().way == Way::Loud {
            if let Some(fire) = self.unlit(|at| near(at, 1.8) && reaches(at)) {
                return Some(Task::Light { fire });
            }
            if near(self.ground().spots.safe.at_height(high.safe), 1.7) && self.cases.contains(&Case::InSafe) && self.carries(seat).is_none() {
                if self.drill.open {
                    return Some(Task::Take);
                }
                if self.drill.jammed {
                    return Some(Task::Fix);
                }
                if !self.drill.on {
                    return Some(Task::Drill);
                }
            }
            if self.carries(seat).is_none()
                && self.cases.iter().any(|case| matches!(case, Case::Floor { at } if near(*at, 1.6)))
            {
                return Some(Task::Lift);
            }
        }
        for (trap, task) in [(Trap::Tin, Task::Tin), (Trap::Glass, Task::Pour), (Trap::Winch, Task::Winch), (Trap::Fuses, Task::Fuses)] {
            if self.is_set(seat, trap) && trap.on(&ground.spots).is_some_and(|at| near(at, 1.45)) {
                return Some(task);
            }
        }
        let bag = self.things.iter().position(|thing| {
            thing.gear == Gear::Rounds && near(thing.at, 1.5)
                && player.arms.iter().any(|arm| arm.spare + arm.gun().clip < arm.most())
        });
        if let Some(thing) = bag {
            return Some(Task::Fill { thing: thing as u8 });
        }
        // Whoever is to be brought along comes before what else lies there.
        if self.page().alive && self.people.first().is_some_and(|mark| mark.sleeps() && !mark.hidden && mark.dragged.is_none() && near(mark.at(), 1.7) && reaches(mark.at())) {
            return Some(Task::Grab { person: 0 });
        }
        let body = nearest(&|person| person.is_body() && person.dragged.is_none() && person.fall >= 1.0, 1.7)
            .filter(|_| self.page().way == Way::Quiet);
        // A gun they have not got, if it lies nearer than the body.
        let gun = (self.drops.iter().enumerate())
            .filter(|(_, lies)| near(lies.at, 1.4) && player.arms.iter().all(|arm| arm.gun != lies.arm.gun))
            .min_by(|a, b| a.1.at.far(feet).total_cmp(&b.1.at.far(feet)));
        if let Some((drop, lies)) = gun
            && body.is_none_or(|body| self.people[body as usize].at().far(feet) > lies.at.far(feet))
        {
            return Some(Task::Arm { drop: drop as u8 });
        }
        body.map(|person| Task::Grab { person }).or_else(|| self.at_window(player)).or_else(|| self.at_climb(seat))
    }

    /// Whose clothes a seat could take here: one who lies there, dressed as someone
    /// they do not pass for now.
    pub fn clothes(&self, seat: usize) -> Option<Task> {
        // Once all of a loud page knows, clothes hide no one, and the button is for guns.
        if self.page().way == Way::Loud && self.alarm.is_some() {
            return None;
        }
        let player = self.player(seat).filter(|player| player.is_up() && player.dragging.is_none())?;
        let near = self.people.iter().enumerate().filter(|(_, person)| {
            person.is_body() && person.fall >= 1.0 && person.dragged.is_none() && person.at().far(player.at()) < 1.7
                && self.ground().reaches(player.at(), person.at(), &self.leaves)
                && person.clothes().is_some_and(|outfit| !player.passes_for(outfit))
        });
        near.min_by(|a, b| a.1.pos.distance(player.pos).total_cmp(&b.1.pos.distance(player.pos)))
            .map(|(k, _)| Task::Dress { person: k as u8 })
    }

    /// How long `task` takes a seat, by what is on their belt.
    pub fn takes(&self, seat: usize, task: Task) -> u32 {
        let has = |gear| self.player(seat).is_some_and(|player| player.has(gear));
        match task {
            Task::Pick { .. } | Task::Force { .. } if has(Gear::LockGun) => task.takes() / 5,
            Task::Fix if has(Gear::LockGun) => task.takes() / 4,
            Task::Revive { .. } if has(Gear::Medkit) => task.takes() / 3,
            _ => task.takes(),
        }
    }

    /// Lets go of whoever a seat holds, who turns on them, or runs.
    fn let_go(&mut self, seat: usize) {
        let at = self.players[seat].as_ref().map_or(Vec3::ZERO, Player::at);
        let page = self.page();
        for person in self.people.iter_mut().filter(|person| person.mind == (Mind::Held { by: seat as u8 })) {
            person.mind = match person.kind {
                Kind::Mark => minds::run_off(page),
                kind if kind.is_armed() => Mind::Fight { seen: at, ago: 0 },
                _ => Mind::Cower,
            };
        }
    }

    /// Steps a hand held on `use`, or on what changes clothes.
    fn step_hands(&mut self, seat: usize, input: &Input, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let by = seat as u8;
        let dresses = if input.held(SWAP) { self.clothes(seat) } else { None };
        let held = input.held(USE) || dresses.is_some();
        let task = dresses.or_else(|| self.task(seat));
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        if !held {
            player.spent = false;
        }
        let before = player.doing;
        // One who is being subdued is held where they are, so the task goes on.
        let task = match before.map(|doing| doing.task) {
            Some(Task::Subdue { person }) if self.people[person as usize].mind == (Mind::Held { by }) => {
                Some(Task::Subdue { person })
            }
            // Nor does one who turns to go get away from a hand on his back.
            Some(Task::Push { person }) if self.people[person as usize].is_unaware() => Some(Task::Push { person }),
            Some(Task::Pull { person }) if self.people[person as usize].is_up() => Some(Task::Pull { person }),
            _ => task,
        };
        let doing = match (held && !player.spent && player.is_up(), task) {
            (true, Some(task)) if player.climb.is_none() => {
                let since = before.filter(|doing| doing.task == task).map_or(0, |doing| doing.held);
                Some(Doing { task, held: since + 1 })
            }
            _ => None,
        };
        player.doing = doing;
        if let Some(Doing { task: Task::Subdue { person }, .. }) = before
            && doing.is_none_or(|doing| doing.task != Task::Subdue { person })
            && self.people[person as usize].mind == (Mind::Held { by })
        {
            // Let go of too soon: they turn on the one who held them.
            self.let_go(seat);
        }
        let Some(doing) = doing else {
            return;
        };
        if let Task::Subdue { person } = doing.task {
            let person = &mut self.people[person as usize];
            person.mind = Mind::Held { by };
            person.way.clear();
        }
        if doing.held < self.takes(seat, doing.task) {
            return;
        }
        let ground = self.ground();
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        player.doing = None;
        player.spent = true;
        let at = player.at();
        match doing.task {
            Task::Revive { seat: other } => {
                // Quick with a medkit, which is spent on it.
                if let Some(kit) = player.belt.iter_mut().find(|pouch| pouch.gear == Gear::Medkit && pouch.left > 0) {
                    kit.left -= 1;
                }
                if let Some(them) = self.players[other as usize].as_mut() {
                    them.down = None;
                    them.crouched = false;
                    them.health = 60.0;
                    them.hurt = 0;
                    events.push(Event::Revived { seat: other });
                }
            }
            Task::Subdue { person: id } => {
                let alive = self.page().alive;
                let person = &mut self.people[id as usize];
                let dead = person.kind == Kind::Mark && !alive;
                person.put_down(dead, at);
                // Let down softly, on their face.
                person.onto = 1.0;
                self.count_marks();
                events.push(Event::Subdued { person: id, by, x: at.x, y: at.y });
                noises.push(Noise::soft(at, 2.5));
                self.drop_gun(id as usize);
            }
            Task::Shove { person: id } => {
                let person = &mut self.people[id as usize];
                player.winded = WINDED;
                // In armor they stand faster, but long enough for a shot or two.
                person.daze(steps(if person.kind.is_heavy() { 1.0 } else { 1.8 }), at);
                let way = (person.pos - at.ground()).normalized() * 0.15;
                let to = ground.pushed(person.at() + way.at_height(0.0), 0.3, &self.leaves, false);
                let before = std::mem::replace(&mut person.pos, to);
                person.stay_on(ground, before);
                events.push(Event::Shoved { by, x: at.x, y: at.y });
                noises.push(Noise::soft(at, 5.0));
            }
            Task::Finish { person: id } => {
                self.people[id as usize].mind = Mind::Down { dead: true };
                self.count_marks();
                events.push(Event::Subdued { person: id, by, x: at.x, y: at.y });
            }
            Task::Dress { person: id } => {
                let person = &mut self.people[id as usize];
                player.wears = person.clothes();
                self.tally.dressed = true;
                person.stripped = true;
                // In other clothes they are someone else, to all who did not see it.
                let eye = player.eye();
                let seen = self.people.iter().any(|person| {
                    person.kind.is_armed() && person.is_up() && !person.is_dazed() && person.at().far(at) < 24.0
                        && wrapped((at.ground() - person.pos).angle() - person.heading).abs() < 1.4
                        && ground.sees(person.eye(), eye, &self.leaves)
                });
                if !seen {
                    player.wanted = false;
                    for person in &mut self.people {
                        person.notice[seat] = 0.0;
                    }
                }
                events.push(Event::Changed { by, x: at.x, y: at.y });
            }
            Task::Tin => {
                player.poison = true;
                self.traps.tin_taken = true;
                events.push(Event::Took { by, x: at.x, y: at.y });
            }
            Task::Pour => {
                player.poison = false;
                self.traps.glass = true;
                events.push(Event::SetDown { by, x: at.x, y: at.y });
            }
            Task::Winch => self.loose_lamp(events),
            Task::Fuses => self.cut_power(noises, events),
            Task::Push { person } => self.push(person as usize, noises, events),
            Task::Arm { drop } => self.take_gun(seat, drop as usize, events),
            Task::Fill { thing } => self.fill_from(seat, thing as usize, events),
            Task::Pick { door } => {
                self.leaves[door as usize].locked = false;
                events.push(Event::Picked { door, x: at.x, y: at.y });
            }
            Task::Force { pane } => {
                self.panes[pane as usize] = Pane::Up;
                events.push(Event::Forced { x: at.x, y: at.y });
                noises.push(Noise::soft(at, 3.0));
            }
            Task::Climb { pane } => {
                let climb = self.players[seat].as_ref().and_then(|player| self.through(player, pane as usize));
                if let (Some(climb), Some(player)) = (climb, self.players[seat].as_mut()) {
                    player.climb = Some(climb);
                    player.grip = None;
                    player.reload = 0;
                    events.push(Event::Climbed { by, x: at.x, y: at.y });
                    noises.push(Noise::soft(at, 2.5));
                }
            }
            Task::Drill => {
                self.drill.on = true;
                events.push(Event::DrillStarted);
            }
            Task::Light { fire } => self.light(fire.into(), noises, events),
            Task::Fix => {
                self.drill.jammed = false;
                events.push(Event::DrillStarted);
            }
            Task::Take | Task::Lift => {
                let case = match doing.task {
                    Task::Take => self.cases.iter().position(|case| *case == Case::InSafe),
                    _ => self.case_by(at).map(|(k, _)| k),
                };
                if let Some(k) = case {
                    self.cases[k] = Case::With { seat: by };
                }
                events.push(Event::CaseTaken { by });
            }
            Task::Vault | Task::Mount | Task::Lower | Task::Grasp { .. } | Task::Leap { .. } => self.climb_by(seat, doing.task, noises, events),
            Task::Pull { person } => self.pull(seat, person as usize, noises, events),
            Task::Grab { person } => {
                player.dragging = Some(person);
                player.drawn = false;
                self.people[person as usize].dragged = Some(by);
            }
            Task::Drop => {
                if let Some(person) = player.dragging.take() {
                    self.people[person as usize].dragged = None;
                }
            }
            Task::Hide { bin } => {
                if let Some(id) = player.dragging.take() {
                    let person = &mut self.people[id as usize];
                    person.dragged = None;
                    person.hidden = true;
                    (person.pos, person.z) = (ground.spots.bins[bin as usize].at, ground.spots.bins[bin as usize].z);
                    events.push(Event::Hid { person: id, x: at.x, y: at.y });
                }
            }
        }
    }

    /// A shot from `from` along `toward`: the first person, player or wall it meets,
    /// and what is behind a person when it goes through.
    fn shoot(&mut self, by: Option<u8>, shot: Shot, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let ground = self.ground();
        let Shot { person, from, toward, damage, gun } = shot;
        let gun = &gear::GUNS[gun as usize];
        let reach = 70.0;
        let far = from + toward * reach;
        let wall = ground.ray(from, far, &self.leaves).map(|met| met.share);
        enum Met {
            Wall,
            Person(usize, bool),
            Player(usize),
            Marksman(bool),
            Board(usize, bool),
        }
        let mut through: [Option<usize>; 2] = [person, None];
        loop {
            let mut share = wall.unwrap_or(1.0);
            let mut met = wall.map(|_| Met::Wall);
            for (k, one) in self.people.iter().enumerate() {
                if through.contains(&Some(k)) || !one.is_up() {
                    continue;
                }
                if let Some((at, head)) = struck(from, far, one.at(), one.tall())
                    && at < share
                {
                    share = at;
                    met = Some(Met::Person(k, head));
                }
            }
            for (seat, player) in self.players.iter().enumerate() {
                let Some(player) = player else {
                    continue;
                };
                // The two do not hit each other.
                if by.is_some() || !player.is_up() {
                    continue;
                }
                if let Some((at, _)) = struck(from, far, player.at(), player.tall())
                    && at < share
                {
                    share = at;
                    met = Some(Met::Player(seat));
                }
            }
            if by.is_some()
                && let Some((at, head)) = self.meets_marksman(from, far)
                && at < share
            {
                share = at;
                met = Some(Met::Marksman(head));
            }
            if by.is_some()
                && let Some((k, at, head)) = self.training.as_ref().and_then(|run| run.meets(from, far))
                && at < share
            {
                share = at;
                met = Some(Met::Board(k, head));
            }
            let to = from + toward * (reach * share);
            let red = matches!(met, Some(Met::Person(..) | Met::Player(_) | Met::Marksman(_)));
            if self.traces.len() < 64 && !gun.is_dart() {
                self.traces.push(Trace { from, to, left: 7, red });
            }
            self.break_panes(from, to, noises, events);
            self.break_cameras(from, to, events);
            if by.is_some() && self.traps.meets_lamp(&ground.spots, from, to).is_some() {
                self.loose_lamp(events);
            }
            match met {
                // Eight pellets in a wall are one sound, or two, not eight at once.
                Some(Met::Wall) if events.iter().filter(|event| matches!(event, Event::Struck { .. })).count() > 1 => {}
                Some(Met::Wall) => events.push(Event::Struck { x: to.x, y: to.y }),
                Some(Met::Person(k, head)) => {
                    // Guards' own shots do no harm to those on their side.
                    if let Some(by) = by {
                        // A shield covers all but the feet and what looks over it.
                        let shield = self.people[k].shielded(from) && (0.36..1.6).contains(&(to.z - self.people[k].z));
                        if shield && !gun.pierces {
                            self.batter(k, damage, from, events);
                            if let Some(player) = self.players.get_mut(usize::from(by)).and_then(Option::as_mut) {
                                player.feels(Felt::Stopped);
                            }
                            return;
                        }
                        let plates = self.people[k].plates(from, head);
                        if plates < 1.0 {
                            events.push(Event::Blocked { x: to.x, y: to.y });
                            // What does not go through still shoves: a shotgun close by stops his fire.
                            let person = &mut self.people[k];
                            if gun.pellets > 1 && from.ground().distance(person.pos) < 9.0 {
                                (person.until, person.burst) = (person.until.max(50), 0);
                            }
                        }
                        let damage = if shield { damage * 0.6 } else { damage * if gun.pierces { plates.max(0.6) } else { plates } };
                        if gun.is_dart() {
                            self.dart(k, by, head, events);
                        } else {
                            self.hit(k, by, head, damage, from, events);
                        }
                        if gun.pierces && through[1].is_none() {
                            through[1] = Some(k);
                            continue;
                        }
                    }
                }
                Some(Met::Marksman(head)) => self.hit_marksman(by.unwrap_or(0), head, if gun.is_dart() { 999.0 } else { damage }, events),
                Some(Met::Board(k, head)) => self.hit_board(by.unwrap_or(0), k, head, events),
                Some(Met::Player(seat)) => self.hurt(seat, damage * self.hard().hits(), from.ground(), events),
                None => {}
            }
            return;
        }
    }

    /// A shot meets the shield of `k`, which goes to pieces once it has taken enough.
    fn batter(&mut self, k: usize, damage: f32, from: Vec3, events: &mut Vec<Event>) {
        let person = &mut self.people[k];
        let (x, y) = (person.pos.x, person.pos.y);
        person.shield -= damage;
        if person.shield > 0.0 {
            events.push(Event::Blocked { x, y });
        } else {
            person.shield = 0.0;
            person.daze(steps(1.6), from);
            events.push(Event::ShieldBroke { x, y });
        }
    }

    /// A dart meets someone: they put a hand to it, and a moment later they sleep.
    fn dart(&mut self, k: usize, by: u8, head: bool, events: &mut Vec<Event>) {
        let person = &mut self.people[k];
        let at = person.pos;
        if person.kind.is_heavy() {
            // It does not go through.
            events.push(Event::Struck { x: at.x, y: at.y });
            return;
        }
        let left = if head { DROWSY / 2 } else { DROWSY };
        let first = person.drowsy.is_none();
        person.drowsy = Some(person.drowsy.map_or(left, |had| had.min(left)));
        events.push(Event::Darted { person: k as u8, by, first, x: at.x, y: at.y });
    }

    fn hit(&mut self, k: usize, by: u8, head: bool, damage: f32, from: Vec3, events: &mut Vec<Event>) {
        let (id, page) = (k as u8, self.page());
        let person = &mut self.people[k];
        let damage = match (head, person.kind) {
            (true, Kind::Heavy | Kind::Shield) => damage * 2.6,
            (true, Kind::Plated) => damage * 1.5,
            (true, _) => 999.0,
            (false, _) => damage,
        };
        let plated = person.plates(from, head) < 1.0;
        person.health -= damage;
        events.push(Event::Hit { person: id, by, head });
        let left = person.health > 0.0;
        if let Some(player) = self.players.get_mut(usize::from(by)).and_then(Option::as_mut) {
            player.feels(if !left { Felt::Killed } else if head { Felt::Head } else if plated { Felt::Stopped } else { Felt::Hit });
        }
        if left {
            person.jolted(from);
            person.way.clear();
            person.mind = match person.kind {
                Kind::Guard | Kind::Heavy | Kind::Shield | Kind::Plated => Mind::Fight { seen: from, ago: 0 },
                Kind::Mark => minds::run_off(page),
                _ => Mind::Cower,
            };
            // It puts them off their aim.
            if person.kind != Kind::Plated {
                person.aim = (person.aim - 0.35).max(0.0);
                person.until = person.until.max(12);
            }
            return;
        }
        person.put_down(true, from);
        let kind = person.kind;
        self.drop_gun(k);
        match kind {
            Kind::Mark => self.count_marks(),
            Kind::Guard | Kind::Heavy | Kind::Shield | Kind::Plated => self.tally.guards += 1,
            Kind::Guest | Kind::Clerk => self.tally.bystanders += 1,
        }
        events.push(Event::Killed { person: id, by });
    }

    fn hurt(&mut self, seat: usize, damage: f32, from: Vec2, events: &mut Vec<Event>) {
        let (alone, ground) = (self.left().count() == 1, self.ground());
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        // Armor takes the most of it while it lasts.
        let taken = (damage * 0.75).min(player.armor);
        player.armor -= taken;
        player.health -= damage - taken;
        player.hurt = 0;
        player.hurt_from = from;
        events.push(Event::Hurt { seat: seat as u8 });
        if player.health > 0.0 {
            return;
        }
        player.health = 0.0;
        self.tally.downs += 1;
        player.doing = None;
        player.aim = 0.0;
        player.wind = 0;
        player.mend = 0;
        player.crouched = false;
        // Nor do they hold on to anything. Over the valley the other has them by the arm.
        if let Some(grip) = player.grip.take() {
            let line = &ground.lines[usize::from(grip.line)];
            if ground.is_void(player.pos)
                && let Some(at) = ground.over_ledge(line, grip.along)
            {
                (player.pos, player.z) = (at.ground(), at.z);
            }
        }
        let dragged = player.dragging.take();
        let at = player.at();
        if alone && player.second {
            player.lost = true;
        } else {
            player.down = Some(if alone { ALONE } else { BLEED });
        }
        let lost = player.lost;
        self.let_go(seat);
        if let Some(person) = dragged {
            self.people[person as usize].dragged = None;
        }
        if let Some(k) = self.carries(seat) {
            self.cases[k] = Case::Floor { at: at.ground().at_height(self.ground().floor(at)) };
        }
        events.push(if lost { Event::Lost { seat: seat as u8 } } else { Event::Downed { seat: seat as u8 } });
    }

    /// A seat's guns: drawn, changed, loaded and fired.
    fn step_arms(&mut self, seat: usize, input: &Input, pressed: &Input, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let by = seat as u8;
        let ground = self.ground();
        let changes = self.clothes(seat).is_some();
        let Some(player) = self.players[seat].as_mut().filter(|player| player.is_up() || player.fights_on()) else {
            return;
        };
        // On their knees they have the one gun, and are glad of it.
        let down = player.down.is_some();
        player.until = player.until.saturating_sub(1);
        player.fired = player.fired.saturating_add(1);
        player.threw = player.threw.saturating_add(1);
        player.blind = player.blind.saturating_sub(1);
        let at = player.at();
        if player.reload > 0 {
            player.reload -= 1;
            if player.reload == 0 {
                let k = player.arm as usize;
                let arm = &mut player.arms[k];
                let gun = arm.gun();
                let room = if gun.singly { 1 } else { gun.clip };
                let more = (gun.clip - arm.clip).min(arm.spare).min(room);
                arm.clip += more;
                arm.spare -= more;
                if gun.singly && arm.clip < gun.clip && arm.spare > 0 {
                    player.reload = gun.reload;
                }
                events.push(Event::Reloaded { by, x: at.x, y: at.y });
            }
        }
        if player.dragging.is_some() || player.doing.is_some() || player.mend > 0 || player.wind > 0 {
            return;
        }
        if pressed.held(DRAW) && !down {
            player.drawn = !player.drawn;
            player.reload = 0;
            events.push(Event::Drew { by });
        }
        // The other gun, or the one of a number: the long one first, then the short.
        let last = player.arms.len() - 1;
        let other = (usize::from(player.arm) + 1) % player.arms.len();
        let long = player.arms.iter().position(|arm| arm.gun().is_long());
        let wanted = if down {
            None
        } else if pressed.held(SWAP) && last > 0 && !changes {
            Some(other)
        } else if pressed.held(SLOTS[0]) {
            long
        } else if pressed.held(SLOTS[1]) {
            player.arms.iter().position(|arm| !arm.gun().is_long())
        } else {
            None
        };
        if let Some(wanted) = wanted
            && (wanted != usize::from(player.arm) || !player.drawn)
        {
            player.change_to(wanted);
            events.push(Event::Drew { by });
        }
        let gun = player.held().gun();
        if pressed.held(RELOAD) && player.reload == 0 && player.held().clip < gun.clip && player.held().spare > 0 {
            player.reload = gun.reload;
            player.drawn = true;
        }
        // A gun not yet out comes out as they aim or pull the trigger.
        if !player.drawn && (pressed.held(FIRE) || pressed.held(AIM)) {
            player.drawn = true;
            player.until = 12;
            events.push(Event::Drew { by });
            return;
        }
        let pulls = if gun.auto { input.held(FIRE) } else { pressed.held(FIRE) };
        if pulls && gun.singly && player.reload > 0 && player.held().clip > 0 {
            // One loaded round by round fires what is in it.
            player.reload = 0;
        }
        if !pulls || player.until > 0 || player.reload > 0 || !player.drawn {
            return;
        }
        let k = player.arm as usize;
        if player.arms[k].clip == 0 {
            player.until = 14;
            if player.arms[k].spare > 0 {
                player.reload = gun.reload;
            } else if last > 0 && !down && !is_spent(&player.arms[other]) {
                // Nothing left for it: the other comes to hand by itself.
                player.change_to(other);
                events.push(Event::Drew { by });
            } else {
                events.push(Event::Dry { by });
            }
            return;
        }
        player.arms[k].clip -= 1;
        player.until = gun.every;
        player.fired = 0;
        // Along the middle of the view to what it meets, then there from the gun.
        let (eye, looks) = player.camera(ground, &self.leaves);
        let muzzle = player.muzzle();
        let steady = player.aim * (1.0 - 0.3 * (player.speed() / player::WALK).min(1.0)) + 0.12 * player.crouch;
        let steady = if down { steady * 0.5 } else { steady };
        let strays = gun.strays.1 + (gun.strays.0 - gun.strays.1) * steady.min(1.0);
        player.tilt = (player.tilt + gun.kick * (1.0 - 0.4 * player.crouch)).min(0.9);
        let kick = gun.kick * self.rng.range_f32(-0.35, 0.35);
        player.heading = wrapped(player.heading + kick);
        // What stands between the view and the player is not aimed at.
        let start = eye + looks * (muzzle - eye).dot(looks).max(0.0);
        let far = start + looks * 70.0;
        let mut share = ground.ray(start, far, &self.leaves).map_or(1.0, |met| met.share);
        share = share.min(self.traps.meets_lamp(&ground.spots, start, far).unwrap_or(1.0));
        for person in self.people.iter().filter(|person| person.is_up()) {
            if let Some((met, _)) = struck(start, far, person.at(), person.tall()) {
                share = share.min(met);
            }
        }
        share = share.min(self.training.as_ref().and_then(|run| run.meets(start, far)).map_or(1.0, |(_, met, _)| met));
        let aimed = start + looks * (70.0 * share);
        let line = minds::unit(aimed - muzzle);
        let right = line.ground().perpendicular().normalized();
        let gun_id = player.held().gun;
        noises.push(Noise::shot(at, gun.heard));
        events.push(Event::Shot { by: Some(by), gun: gun_id, x: at.x, y: at.y });
        self.tally.shots = self.tally.shots.saturating_add(1);
        if !SIDES.contains(&gun_id) {
            self.tally.long = self.tally.long.saturating_add(1);
        }
        for _ in 0..gun.pellets {
            let aside = self.rng.range_f32(-strays, strays);
            let up = self.rng.range_f32(-strays, strays);
            let toward = minds::unit(line + (right * aside).at_height(up));
            let shot = Shot { person: None, from: muzzle, toward, damage: gun.damage, gun: gun_id };
            self.shoot(Some(by), shot, noises, events);
        }
    }

    fn step_player(&mut self, seat: usize, input: &Input, pressed: &Input, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        // One made of code turns as the game is made to.
        let turns = if seat == 1 && self.mate.is_some() { Turns::default() } else { self.turns[seat] };
        let turns = turns.of(self.tuning.look_speed);
        let ground = self.ground();
        let alone = self.left().count() == 1;
        let laden = self.page().loot.count > 1 && self.carries(seat).is_some();
        let eyes = self.eyes_on(seat);
        let tended = self.left().any(|(_, them)| them.doing.is_some_and(|doing| doing.task == Task::Revive { seat: seat as u8 }));
        let Some(player) = self.players[seat].as_mut().filter(|player| !player.lost) else {
            return;
        };
        player.hurt = player.hurt.saturating_add(1);
        player.winded = player.winded.saturating_sub(1);
        player.felt = player.felt.map(|(felt, ago)| (felt, ago + 1)).filter(|(_, ago)| *ago < 24);
        let leaps = player.climb.and_then(|climb| climb.on);
        let climbs = player.step_climb(ground);
        if let Some(person) = leaps.filter(|_| player.climb.is_none()) {
            // Down on to someone, or beside them, which is only a fall.
            let deep = 1.0;
            if !self.lands_on(seat, usize::from(person), noises, events) {
                self.comes_down(seat, deep, noises, events);
            }
        }
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        if let Some(left) = player.down {
            player.step_down(input, turns, tended);
            if player.climb.is_none() {
                player.pos = ground.pushed(player.at() + (player.vel * STEP).at_height(0.0), BODY, &self.leaves, true);
                player.settle(ground);
            }
            if left > 0 {
                player.down = Some(left - 1);
            } else if alone && !player.second {
                player.second = true;
                player.down = None;
                player.crouched = false;
                player.health = 60.0;
                player.hurt = 0;
                events.push(Event::Revived { seat: seat as u8 });
            } else {
                (player.lost, player.fall, player.vel) = (true, 1.0, Vec2::ZERO);
                events.push(Event::Lost { seat: seat as u8 });
            }
            return;
        }
        player.fall = (player.fall - 0.04).max(0.0);
        if player.hurt > steps(5.0) {
            player.health = (player.health + 0.25).min(100.0);
        }
        let grips = player.grip.is_some();
        // No one gets up under something low.
        let stands = !player.crouched || climbs::stands_up(ground, player.at());
        if pressed.held(CROUCH) && !grips && stands {
            player.crouched = !player.crouched;
        }
        if climbs || grips {
            // Hands and feet are taken; the eyes are not.
            player.look(input, turns);
            player.crouch = (player.crouch + if player.crouched { 0.09 } else { -0.09 }).clamp(0.0, 1.0);
            player.aim = (player.aim - 0.09).max(0.0);
            if grips && !climbs {
                self.step_grip(seat, input, pressed, noises, events);
            }
            return;
        }
        let laden = laden && !player.crouched;
        let run = input.held(RUN) && !input.held(AIM);
        if run && player.speed() > 1.0 && stands {
            player.crouched = false;
        }
        let (stride, was, flies) = (player.stride, player.vel, !player.is_standing());
        player.step_moves(input, run, input.held(AIM), turns, laden, eyes);
        if flies {
            // In the air one goes on as one went, and turns that but a little.
            let change = player.vel - was;
            player.vel = was + if change.length() > 0.06 { change.normalized() * 0.06 } else { change };
            player.stride = stride;
        }
        let to = player.pos + player.vel * STEP;
        let size = (BODY, player.needs());
        let mut pushed = ground.pushed_as(to.at_height(player.z), size, &self.leaves, true);
        // Whoever walks stops where the floor does, and goes along its edge. Whoever runs
        // goes on over it, with a leap.
        let ends = |at: Vec2| ground.floor(at.at_height(player.z)) < player.z - 0.95;
        if !flies && ends(pushed) {
            if run && player.speed() > 3.4 && ground.fits_as(player.over(0.4), 0.2, TALL) {
                player.rise = LEAPS;
            } else if let Some(&along) = [vec2(pushed.x, player.pos.y), vec2(player.pos.x, pushed.y)].iter().find(|at| !ends(**at) && ground.fits_as(at.at_height(player.z), BODY - 0.02, size.1)) {
                pushed = along;
            } else {
                pushed = player.pos;
            }
        }
        if flies && !ground.holds_well(pushed) {
            pushed = player.pos;
        }
        if pushed.distance(to) > 1e-4 {
            // Along the wall, and never faster than they came: a wall throws no one back.
            let vel = (pushed - player.pos) * 60.0;
            let most = player.speed();
            player.vel = if vel.length() > most { vel.normalized() * most } else { vel };
        }
        player.pos = pushed;
        if flies && pushed.distance(to) > 0.01 && player.rise < 0.5 {
            // Against a wall in the air, hands go up for its top.
            let past = ground.past(player.at(), Vec2::from_angle(was.angle())).filter(|past| past.way == climbs::Move::Mount);
            if let Some(past) = past.filter(|past| past.peak - player.z > 0.4 && was.length() > 0.8) {
                player.climb = Some(Climb::new(player.at(), past.to, past.way, past.peak));
                noises.push(Noise::soft(player.at(), 4.0));
                events.push(Event::Climbed { by: seat as u8, x: player.pos.x, y: player.pos.y });
                return;
            }
        }
        if let Some(deep) = player.settle(ground) {
            self.comes_down(seat, deep, noises, events);
        }
        let Some(player) = self.players[seat].as_mut().filter(|player| player.is_up()) else {
            return;
        };
        // A foot comes down twice a stride.
        let (pace, at) = (player.speed(), player.pos);
        if pace > 0.6 && player.is_standing() && ((stride * 2.0) as u32 != (player.stride * 2.0) as u32) {
            let reach = if pace > 3.6 { 6.5 } else if player.crouched { 0.0 } else { 1.2 };
            if reach > 0.0 {
                noises.push(Noise::soft(player.at(), reach));
                events.push(Event::Step { by: seat as u8, runs: pace > 3.6, x: at.x, y: at.y });
            }
        }
        if let Some(person) = player.dragging {
            let behind = at + Vec2::from_angle(player.heading) * 1.15;
            let person = &mut self.people[person as usize];
            let way = (behind - person.pos) * 0.2;
            // Never so far in one step that it is through a wall, and what is held fast
            // slips from the hand.
            person.pos += way * (0.1 / way.length().max(0.1));
            person.pos = ground.pushed(person.at(), 0.2, &self.leaves, true);
            person.heading = (at - person.pos).angle();
            if person.at().far(player.at()) > 2.2 {
                person.dragged = None;
                player.dragging = None;
            }
        }
        // Whom they look at down their sights, both know of for a while.
        if let Some(player) = self.players[seat].as_ref()
            && (self.tick as usize + seat).is_multiple_of(6)
        {
            let (eye, looks) = (player.eye(), player.looks());
            for person in self.people.iter_mut().filter(|person| person.is_up()) {
                let way = person.chest() - eye;
                let far = way.length();
                let is_mark = person.kind == Kind::Mark;
                let straight = if is_mark { 0.90 } else if player.aim > 0.5 { 0.985 } else { 2.0 };
                if far < 45.0 && way.dot(looks) > far * straight && ground.sees(eye, person.chest(), &self.leaves) {
                    person.marked = steps(if is_mark { 25.0 } else { 9.0 });
                }
            }
        }
    }

    pub(crate) fn raise_alarm(&mut self, events: &mut Vec<Event>) {
        if self.alarm.is_some() {
            return;
        }
        self.alarm = Some(0);
        self.tally.alarm = true;
        self.tally.seen = true;
        events.push(Event::Alarm);
        for player in self.players.iter_mut().flatten().filter(|player| player.drawn && player.wears.is_none()) {
            player.wanted = true;
        }
        let page = self.page();
        let near = self.left().next().map_or(self.ground().spots.front.at_height(0.0), |(_, player)| player.at());
        for person in self.people.iter_mut().filter(|person| person.is_unaware()) {
            person.way.clear();
            person.mind = match person.kind {
                Kind::Guard | Kind::Heavy | Kind::Shield | Kind::Plated => Mind::Check { at: near, left: steps(5.0) },
                Kind::Mark => minds::run_off(page),
                _ => Mind::Cower,
            };
        }
    }

    /// The loud page's drill, and those who come.
    fn step_loud(&mut self, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        if self.drill.on && !self.drill.open && !self.drill.jammed {
            self.drill.turned += 1;
            if self.drill.turned.is_multiple_of(60) {
                noises.push(Noise::shot(self.safe(), 16.0));
            }
            if JAMS.get(self.drill.jams as usize).is_some_and(|&at| self.drill.turned >= at) {
                self.drill.jams += 1;
                self.drill.jammed = true;
                events.push(Event::DrillJammed);
            }
            if self.drill.turned >= DRILL {
                self.drill.open = true;
                events.push(Event::SafeOpen);
            }
            // One of those who come who gets a hand to it stops it.
            let hand = self.people.iter().any(|person| {
                person.kind.is_heavy() && person.is_up() && !person.is_dazed() && person.at().far(self.safe()) < 1.5
            });
            self.drill.meddled = if hand { self.drill.meddled + 1 } else { 0 };
            if self.drill.meddled > STOPS && !self.drill.open && !self.drill.jammed {
                self.drill.meddled = 0;
                self.drill.jammed = true;
                events.push(Event::DrillStopped);
            }
        }
        self.step_fires(events);
        // To a training room come those it has asked for, and no more.
        let Some(since) = self.alarm.filter(|_| self.training.is_none()) else {
            return;
        };
        // A jammer stops the clock too, and one step is not to count twice.
        if self.jam > 0 || since % WAVE_EVERY != WAVE_EVERY / 2 {
            return;
        }
        let here = self.left().count();
        let up = self.people.iter().filter(|person| person.kind.is_heavy() && person.is_up()).count();
        let each = WAVES[usize::from(self.waves).min(WAVES.len() - 1)] as usize;
        let come = (each * here.max(1)).div_ceil(2) + here / 2;
        // One made of code is worth less than a friend.
        let come = come - usize::from(self.mate.is_some() && come > 2);
        // Nor do as many come where the two have to be in two places.
        let come = come - usize::from(!self.page().papers.is_empty() && here > 1 && self.mate.is_none());
        let come = (come as i32 + self.odds.more()).max(1) as usize;
        let come = come.min(MOST_HEAVIES.saturating_sub(up));
        self.waves = self.waves.saturating_add(1);
        events.push(Event::Wave { number: self.waves });
        // By the way in farthest from either player.
        let place = self.ground();
        let mut ways: Vec<(f32, Vec2)> = (place.spots.come_in.iter())
            .map(|&at| (self.left().map(|(_, player)| player.pos.distance(at)).fold(999.0, f32::min), at))
            .collect();
        ways.sort_by(|a, b| b.0.total_cmp(&a.0));
        const ROUND: &[people::Stop] = &[stop(0.0, 0.0, 0.0, 1.0)];
        // One in plates with every third, and never two at once.
        let first = self.odds.plated();
        let plated = self.waves >= first && (self.waves - first).is_multiple_of(3) && !self.people.iter().any(|person| person.kind == Kind::Plated && person.is_up());
        if plated && come > 0 {
            events.push(Event::Plated);
        }
        for k in 0..come {
            // From the second wave one comes behind a shield, and later two.
            let shields = usize::from(self.waves > 1) + usize::from(self.waves > 4);
            let kind = if k < shields { Kind::Shield } else if k + 1 == come && plated { Kind::Plated } else { Kind::Heavy };
            let role = Role { kind, look: k as u8 % 2, round: ROUND, from: 0, minds: None };
            let mut heavy = Person::new(&role, u8::MAX);
            // And one of the others has flashes to throw.
            heavy.flashes = if k == shields && self.waves > 2 { 2 } else { 0 };
            let at = ways[k % 2].1;
            // Side by side, and not over the fence.
            let by = at + vec2(0.0, k as f32 * 0.8 - 1.0);
            let within = |by: Vec2| vec2(by.x.clamp(0.8, place.spots.wide - 0.8), by.y.clamp(0.8, place.spots.deep - 0.8));
            // Nor in what stands there: round and round from it until there is room.
            let round = (0..40).map(|j| within(by + Vec2::from_angle(j as f32 * 2.4) * (0.15 * j as f32)));
            let by = round.into_iter().find(|&by| place.fits(by, 0.3) && place.walks(at, by)).unwrap_or(at);
            heavy.pos = place.pushed(by, 0.3, &self.leaves, false);
            let seen = self.left().next().map_or(self.safe(), |(_, player)| player.at());
            heavy.mind = Mind::Fight { seen, ago: 400 };
            heavy.heading = (seen.ground() - at).angle();
            // In the place of one long down and out of sight, so there are never many.
            let old = self.people.iter().position(|person| person.kind.is_heavy() && person.is_down() && person.fall >= 1.0);
            match old.filter(|_| self.people.len() >= 40) {
                Some(old) => self.people[old] = heavy,
                None => self.people.push(heavy),
            }
        }
    }

    fn end(&mut self, why: Option<&str>, events: &mut Vec<Event>) {
        let pay = if why.is_some() { 0 } else { pages::total(&pages::pay_on(self.page(), &self.tally, self.odds)) };
        let best = &mut self.best[self.page as usize % PAGES.len()];
        *best = pay.max(*best);
        let stamps = &mut self.stamps[self.page as usize % PAGES.len()];
        let earned = if why.is_some() { 0 } else { kept::stamps(&PAGES[self.page as usize % PAGES.len()], &self.tally, self.odds) };
        let new = earned & !*stamps;
        *stamps |= earned;
        events.push(if why.is_some() { Event::Void } else { Event::Filled { pay } });
        self.phase = Phase::Over { why: why.map(str::to_string), pay, new, since: 0 };
    }

    /// Whose doing the step's events were.
    fn count_deeds(&mut self, events: &[Event]) {
        let (mut met, mut fired) = ([false; SEATS], [false; SEATS]);
        for event in events {
            match *event {
                Event::Killed { by, .. } | Event::Subdued { by, .. } | Event::Darted { by, first: true, .. } | Event::MarksmanDown { by } => {
                    self.deeds[usize::from(by) % SEATS].down += 1;
                }
                _ => {}
            }
            match *event {
                Event::Shot { by: Some(by), .. } => {
                    self.deeds[usize::from(by) % SEATS].shots += 1;
                    fired[usize::from(by) % SEATS] = true;
                }
                Event::Hit { by, head, .. } => {
                    self.deeds[usize::from(by) % SEATS].heads += u16::from(head);
                    met[usize::from(by) % SEATS] = true;
                }
                Event::Darted { by, .. } => met[usize::from(by) % SEATS] = true,
                // One past help from the first shot was never down before.
                Event::Lost { seat } if self.players[usize::from(seat) % SEATS].as_ref().is_some_and(|player| player.down.is_none()) => {
                    self.deeds[usize::from(seat) % SEATS].fell += 1;
                }
                Event::Downed { seat } => self.deeds[usize::from(seat) % SEATS].fell += 1,
                Event::Revived { seat } if self.players[1 - usize::from(seat) % SEATS].as_ref().is_some_and(Player::is_up) => {
                    self.deeds[1 - usize::from(seat) % SEATS].back += 1;
                }
                _ => {}
            }
        }
        for (deeds, (met, fired)) in self.deeds.iter_mut().zip(met.into_iter().zip(fired)) {
            deeds.met += u16::from(met && fired);
        }
    }

    /// A bag brought to the way out is away, and a hand free for the next.
    pub(crate) fn bags_away(&mut self, events: &mut Vec<Event>) {
        let page = self.page();
        for (seat, player) in self.players.iter().enumerate().filter_map(|(seat, player)| Some((seat, player.as_ref()?))) {
            if page.loot.count > 1 && player.is_up() && self.is_out(player)
                && let Some(case) = self.cases.iter_mut().find(|case| **case == Case::With { seat: seat as u8 })
            {
                *case = Case::Away;
                events.push(Event::BagAway { by: seat as u8 });
            }
        }
    }

    /// Whoever sleeps, is wanted alive and is at the car is as good as in it.
    pub(crate) fn bring_in(&mut self, events: &mut Vec<Event>) {
        let page = self.page();
        let Some(name) = self.people.first().filter(|name| page.alive && !self.tally.mark && name.sleeps()) else {
            return;
        };
        let by = name.dragged;
        let there = by.and_then(|by| self.player(usize::from(by))).is_some_and(|player| self.is_out(player));
        if there || within(page.exit, name.pos) && name.z < 1.0 {
            self.tally.mark = true;
            (self.people[0].hidden, self.people[0].dragged) = (true, None);
            for player in self.players.iter_mut().flatten().filter(|player| player.dragging == Some(0)) {
                player.dragging = None;
            }
            events.push(Event::BagAway { by: by.unwrap_or(0) });
        }
    }

    fn judge(&mut self, escaped: bool, events: &mut Vec<Event>) {
        if self.training.is_some() {
            return self.step_room(escaped, events);
        }
        let page = self.page();
        self.bags_away(events);
        let away = |case: &&Case| matches!(case, Case::Away) || page.loot.count == 1 && matches!(case, Case::With { .. });
        if page.papers.is_empty() {
            self.tally.loot = self.cases.iter().filter(away).count() as u8;
        }
        if let Some(why) = void(page.way, &self.tally) {
            return self.end(Some(why), events);
        }
        if page.alive && !self.tally.mark && self.people[0].is_dead() {
            return self.end(Some("DEAD, AND WORTH NOTHING"), events);
        }
        self.bring_in(events);
        if escaped && !self.tally.mark {
            return self.end(Some("THE NAME ON THE PAGE GOT AWAY"), events);
        }
        let up = self.left().filter(|(_, player)| player.is_up()).count();
        let waits = self.left().any(|(_, player)| player.down.is_some_and(|_| self.left().count() == 1 && !player.second));
        if up == 0 && !waits {
            return self.end(Some("BOTH ARE DOWN"), events);
        }
        if self.mate.is_some() && self.players[0].as_ref().is_none_or(|player| player.lost) {
            return self.end(Some("YOU BLED OUT"), events);
        }
        // One made of code keeps no one waiting.
        let made = self.mate.is_some();
        let all_out = self.left().all(|(seat, player)| player.is_up() && self.is_out(player) || made && seat == 1);
        if self.drill.open && page.ride.is_some() {
            self.called = self.called.saturating_add(1);
            if self.rides_in() == Some(pages::NEARS) {
                events.push(Event::Rotor);
            }
        }
        let there = self.rides_in().is_none_or(|left| left == 0);
        self.leaving = if self.done() && all_out && there { self.leaving + 1 } else { 0 };
        // Longer where there is more to go back for.
        let more = page.loot.count > 1 && self.tally.loot < page.loot.count;
        let waits = if !more { steps(1.5) } else if page.papers.is_empty() { steps(5.0) } else { steps(2.5) };
        if self.leaving >= waits {
            self.end(None, events);
        }
    }

    /// Steps until the guns on the ridge go again, where there are any.
    pub fn guns_in(&self) -> Option<u32> {
        let every = self.ground().spots.guns?;
        Some(every - self.tally.steps % every)
    }

    /// Whether their roll is over all else now.
    pub fn is_drowned(&self) -> bool {
        self.ground().spots.guns.is_some_and(|every| self.tally.steps >= every && self.tally.steps % every < pages::ROLLS)
    }

    /// Steps until what takes the two away is there, on a page where it has to come.
    pub fn rides_in(&self) -> Option<u32> {
        let ride = self.page().ride?;
        Some(ride.saturating_sub(self.called))
    }

    /// Neither the two nor those who fight stand in one another: each gives way, a little at each step, so
    /// that no one is ever stopped by someone in a door.
    fn keep_apart(&mut self) {
        const ROOM: f32 = 0.56;
        const GIVES: f32 = 0.03;
        let ground = self.ground();
        // The way from one to the other, and how much of it each gives.
        let gives = |a: Vec2, b: Vec2| {
            let way = b - a;
            let far = way.length();
            let out = if far > 0.01 { way * (1.0 / far) } else { vec2(1.0, 0.0) };
            (far < ROOM).then(|| out * ((ROOM - far) * 0.5).min(GIVES))
        };
        let stands = |player: &Player| player.is_up() && player.doing.is_none() && !player.is_climbing() && player.is_standing() && player.dragging.is_none();
        if let [Some(one), Some(two)] = &mut self.players[..]
            && one.is_up() && two.is_up()
            && (one.z - two.z).abs() < 1.0
            && let Some(give) = gives(one.pos, two.pos)
        {
            for (player, give) in [(one, give * -1.0), (two, give)] {
                if stands(player) {
                    let to = ground.pushed_as(player.at() + give.at_height(0.0), (BODY, player.needs()), &self.leaves, true);
                    if ground.floor(to.at_height(player.z)) > player.z - 0.6 {
                        player.pos = to;
                    }
                }
            }
        }
        for k in 1..self.people.len() {
            let (before, after) = self.people.split_at_mut(k);
            let person = &mut after[0];
            if !person.is_up() {
                continue;
            }
            let high = person.z;
            for other in before.iter_mut().filter(|other| other.is_up() && (other.z - high).abs() < 1.0) {
                let Some(give) = gives(other.pos, person.pos) else {
                    continue;
                };
                for (person, give) in [(&mut *other, give * -1.0), (&mut *person, give)] {
                    // Who is calm has places to be, and would never get to one that is taken.
                    if matches!(person.mind, Mind::Fight { .. }) {
                        let to = ground.pushed(person.at() + give.at_height(0.0), 0.24, &self.leaves, false);
                        let before = std::mem::replace(&mut person.pos, to);
                        person.stay_on(ground, before);
                    }
                }
            }
        }
    }

    fn step_on(&mut self, inputs: &[Input; SEATS], pressed: &[Input; SEATS], events: &mut Vec<Event>) {
        self.tally.steps += 1;
        if self.jam == 0 {
            self.alarm = self.alarm.map(|since| since.saturating_add(1));
        }
        self.jam = self.jam.saturating_sub(1);
        for blast in &mut self.blasts {
            blast.age += 1;
        }
        self.blasts.retain(|blast| blast.age < 40);
        for trace in &mut self.traces {
            trace.left -= 1;
        }
        self.traces.retain(|trace| trace.left > 0);
        let mut noises = Vec::new();
        for seat in 0..SEATS {
            self.step_player(seat, &inputs[seat], &pressed[seat], &mut noises, events);
        }
        self.keep_apart();
        for seat in 0..SEATS {
            self.step_hands(seat, &inputs[seat], &mut noises, events);
            // On a sill both hands are taken.
            let climbs = self.player(seat).is_some_and(|player| player.is_climbing());
            let (input, pressed) = if climbs { (&Input::NONE, &Input::NONE) } else { (&inputs[seat], &pressed[seat]) };
            self.step_belt(seat, input, pressed, &mut noises, events);
            self.step_arms(seat, input, pressed, &mut noises, events);
        }
        self.step_things(&mut noises, events);
        self.step_traps(&mut noises, events);
        self.step_falls(&mut noises, events);
        self.step_dark(events);
        self.step_twins(events);
        for seat in 0..SEATS {
            if pressed[seat].held(POINT) || pressed[seat].held(USE) && inputs[seat].held(AIM) && self.player(seat).is_some_and(|player| player.drawn) {
                self.point_out(seat, events);
            }
        }
        self.step_pings();
        if self.page().way == Way::Loud {
            self.step_loud(&mut noises, events);
            self.step_nests(events);
        }

        // The doors: anyone who may opens one.
        let next = |person: &Person| person.way.first().copied().unwrap_or(person.pos);
        let near: Vec<(Vec3, Option<Vec2>)> = (self.people.iter().filter(|person| person.is_up()).map(|person| (person.at(), Some(next(person)))))
            .chain(self.left().map(|(_, player)| (player.at(), None)))
            .collect();
        let shut: Vec<bool> = self.leaves.iter().map(|leaf| leaf.open == 0.0).collect();
        self.ground().step_doors(&mut self.leaves, &near);
        for (k, shut) in shut.into_iter().enumerate() {
            if shut && self.leaves[k].open > 0.0 {
                let at = self.ground().doors[k].middle();
                events.push(Event::DoorOpened { x: at.x, y: at.y });
            }
        }

        // While the snow comes down on the ridge no one hears a thing.
        if let Some(every) = self.ground().spots.guns
            && self.tally.steps.is_multiple_of(every)
        {
            events.push(Event::Ridge);
        }
        if self.is_drowned() {
            noises.clear();
        }
        // What those who come would put a stop to: the drill, or the fires.
        let mut tend = self.fires_by();
        if self.drill.on && !self.drill.open && !self.drill.jammed {
            tend.push(self.drill_foot());
        }
        let around = Around {
            place: self.ground(),
            leaves: &self.leaves,
            players: &self.players,
            page: self.page(),
            tick: self.tick,
            since: self.tally.steps,
            alarm: self.alarm,
            noises: &noises,
            clouds: &self.clouds,
            jammed: self.jam > 0,
            dark: self.is_dark(),
            wary: self.hard().wary(),
            tend: &tend,
        };
        let sent = if self.page().way == Way::Quiet { cameras::step(&mut self.lenses, &mut self.people, &around) } else { Vec::new() };
        let came = minds::step(&mut self.people, &around, &mut self.rng);
        self.send_by_camera(&sent, events);
        for id in came.asleep {
            let person = &mut self.people[id];
            let ahead = person.pos + Vec2::from_angle(person.heading) * -1.0;
            person.put_down(false, ahead);
            events.push(Event::Asleep { person: id as u8, x: person.pos.x, y: person.pos.y });
            self.drop_gun(id);
        }
        for (by, body) in came.found {
            if !self.people[body].found {
                self.people[body].found = true;
                self.tally.found += u16::from(!self.people[body].mishap);
                events.push(Event::BodyFound { person: body as u8, by: by as u8 });
            }
        }
        for id in came.alerted {
            let at = self.people[id].at();
            events.push(Event::Alerted { person: id as u8, x: at.x, y: at.y });
            // Whom they made sure of, they know again.
            for (seat, player) in self.players.iter_mut().enumerate() {
                if let Some(player) = player
                    && self.people[id].notice[seat] >= 1.0
                {
                    player.wanted = true;
                    self.tally.seen = true;
                }
            }
            // Others near hear them call out.
            for other in 0..self.people.len() {
                let person = &mut self.people[other];
                if other != id && person.is_unaware() && minds::heard_from(person.at(), at) < 9.0 {
                    person.way.clear();
                    person.mind = Mind::Look { at, left: steps(1.2) };
                    if person.kind.is_armed() {
                        person.mind = Mind::Check { at, left: steps(4.0) };
                    }
                }
            }
        }
        // Whoever is sure of one of the two knows them from then on.
        for (seat, player) in self.players.iter_mut().enumerate() {
            if let Some(player) = player {
                player.wanted |= self.people.iter().any(|person| person.kind.is_armed() && person.is_up() && person.notice[seat] >= 1.0);
            }
        }
        if came.called.is_some() {
            self.raise_alarm(events);
        }
        for (id, to) in came.tosses {
            self.people[id].flings = people::FLINGS;
            self.toss(id, to, events);
        }
        for shot in came.shots {
            self.people[shot.person].kicks = people::KICKS;
            let gun = match self.people[shot.person].kind {
                Kind::Heavy | Kind::Plated => gear::RIFLE,
                Kind::Shield => gear::REVOLVER,
                _ => gear::PISTOL,
            };
            events.push(Event::Shot { by: None, gun, x: shot.from.x, y: shot.from.y });
            let shot = Shot { person: Some(shot.person), from: shot.from, toward: shot.toward, damage: shot.damage, gun };
            // What breaks now is heard at the next step's end by no one: they fight.
            self.shoot(None, shot, &mut Vec::new(), events);
        }
        self.step_words(events);
        self.judge(came.escaped, events);
    }
}

impl Game for World {
    const NAME: &'static str = "assassins";
    const TITLE: &'static str = "Assassins";

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    /// What is written over the scene is drawn at the window's own size.
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    const GPU_SCENE: bool = true;
    const MENU: MenuLook = menu::LOOK;
    const LOOK: bool = true;
    /// For the wheel.
    const KEYS: bool = true;

    const PLAYERS: u32 = SEATS as u32;
    const NETCODE: Netcode = Netcode::Rollback;
    const JOIN_RUNNING: Joining = Joining::Friends;
    /// How far a sound carries, in the scene's units.
    const HEARING: f32 = 420.0;

    /// New ones go at the end: a replay has them by their place.
    const ACTIONS: &'static [Action] = &[
        Action::new("fire", "Fire").key(Bind::MouseLeft).pad(Bind::PadRT),
        Action::new("aim", "Aim").key(Bind::MouseRight).pad(Bind::PadLT),
        Action::new("use", "Use, subdue, pick up").key(Bind::E).pad(Bind::PadWest),
        Action::new("run", "Run").key(Bind::Shift).pad(Bind::PadLeftStick),
        // In a browser Ctrl and W together shut the tab, and no page can keep that.
        Action::new("crouch", "Crouch")
            .key(Bind::C)
            .key(if cfg!(target_arch = "wasm32") { Bind::X } else { Bind::Ctrl })
            .pad(Bind::PadEast),
        Action::new("reload", "Reload, change your color").key(Bind::R).pad(Bind::PadRB),
        Action::new("draw", "Draw or put away the gun").key(Bind::Q).pad(Bind::PadNorth),
        Action::new("swap", "Other gun, change your outfit").key(Bind::F).pad(Bind::PadLB),
        Action::new("gear", "Throw or use what is in hand on the belt").key(Bind::G).key(Bind::MouseMiddle).pad(Bind::PadRightStick),
        // On a pad: `use` while one aims.
        Action::new("point", "Point something out").key(Bind::V),
        // On a pad: `reload`, held.
        Action::new("plan", "Hold up the plan").key(Bind::Tab).key(Bind::M),
        // In the menu too, for a pad has no button left.
        Action::new("slower", "Turn slower").key(Bind::Minus).menu(),
        Action::new("faster", "Turn faster").key(Bind::Equal).menu(),
        Action::new("slot_1", "Long gun").key(Bind::Digit1),
        Action::new("slot_2", "Sidearm").key(Bind::Digit2),
        Action::new("slot_3", "Belt: rocks").key(Bind::Digit3),
        Action::new("slot_4", "Belt: first gear").key(Bind::Digit4),
        Action::new("slot_5", "Belt: second gear").key(Bind::Digit5),
    ];

    /// Every file in `assets/`, by its path from that folder. A test fails on a
    /// file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile { name: "palette.txt", bytes: include_bytes!("../assets/palette.txt") },
        AssetFile { name: "people.mesh", bytes: include_bytes!("../assets/people.mesh") },
        AssetFile { name: "props.mesh", bytes: include_bytes!("../assets/props.mesh") },
        AssetFile { name: "sounds.toml", bytes: include_bytes!("../assets/sounds.toml") },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let start = place(PAGES[tuning.page as usize % PAGES.len()].ground);
        let mut world = World {
            rng: Rng::new(seed),
            tick: 0,
            page: tuning.page % PAGES.len() as u8,
            odds: Odds::ALL[usize::from(tuning.odds) % 3],
            best: vec![0; PAGES.len()],
            stamps: vec![0; PAGES.len()],
            phase: Phase::Book { ready: [false; SEATS] },
            players: vec![None; SEATS],
            prev_inputs: vec![Input::NONE; SEATS],
            woken: [true, false],
            with: true,
            mate: None,
            looks: PLAYERS,
            kits: [0, 1].map(|seat| [Way::Quiet, Way::Loud].map(|way| Kit::first(way, seat))),
            rows: [Row::Page; SEATS],
            people: Vec::new(),
            leaves: start.leaves(),
            alarm: None,
            waves: 0,
            tally: Tally::default(),
            deeds: Default::default(),
            drill: Drill::default(),
            cases: Vec::new(),
            fires: Vec::new(),
            traces: Vec::new(),
            things: Vec::new(),
            clouds: Vec::new(),
            blasts: Vec::new(),
            drops: Vec::new(),
            panes: vec![Pane::Shut; start.panes.len()],
            jam: 0,
            traps: Traps::SET,
            hears: None,
            lenses: vec![Lens::default(); start.spots.cameras.len()],
            pings: [None; SEATS],
            marksman: None,
            nest_due: 0,
            called: 0,
            plans: [0; SEATS],
            quits: 0,
            turns: [Turns::default(); SEATS],
            turned: [0; SEATS],
            dark: 0,
            lessons: Default::default(),
            leaving: 0,
            training: tuning.room.checked_sub(1).map(Run::at),
            learnt: 0,
            areas: Default::default(),
            greets: (tuning.welcome && !tuning.begin && tuning.room == 0).then_some(0),
            tuning,
        };
        world.clear_place();
        world.players[0] = Some(world.fresh(0));
        if world.tuning.begin {
            world.open_page();
        }
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.step_players(&[*input, Input::AWAY], events);
    }

    fn step_players(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        let before = events.len();
        let mut inputs: [Input; SEATS] =
            std::array::from_fn(|seat| inputs.get(seat).copied().unwrap_or(Input::AWAY));
        self.tick = self.tick.wrapping_add(1);
        self.step_mate(&mut inputs);
        self.comings_and_goings(&inputs, events);
        let pressed: [Input; SEATS] = std::array::from_fn(|seat| inputs[seat].newly_pressed(&self.prev_inputs[seat]));
        self.prev_inputs = inputs.to_vec();
        for (seat, press) in pressed.iter().enumerate() {
            self.turned[seat] = self.turned[seat].saturating_sub(1);
            let by = i32::from(press.held(FASTER)) - i32::from(press.held(SLOWER));
            if by != 0 {
                self.turns[seat] = self.turns[seat].faster(by);
                self.turned[seat] = 120;
                events.push(Event::Turned { by: seat as u8 });
            }
        }
        for (held, input) in self.plans.iter_mut().zip(&inputs) {
            *held = match (input.held(PLAN), input.held(RELOAD)) {
                (true, _) => plan::HELD,
                (_, true) => (*held + 1).min(plan::HELD),
                _ => 0,
            };
        }
        let again = self.phase == Phase::On && self.step_again(&inputs, &pressed, events);
        match &mut self.phase {
            _ if again => {}
            Phase::Book { .. } => self.step_book(&pressed, events),
            Phase::On => {
                self.step_on(&inputs, &pressed, events);
                // All who play hold it, not one for the other.
                let made = self.mate.is_some();
                let held = (0..SEATS).filter(|&seat| self.players[seat].is_some() && !(made && seat == 1)).all(|seat| inputs[seat].start);
                self.quits = if held { self.quits.saturating_add(1) } else { 0 };
                if self.quits >= QUITS && self.phase == Phase::On && self.training.is_some() {
                    self.leave_room();
                } else if self.quits >= QUITS && self.phase == Phase::On {
                    self.end(Some("LET GO"), events);
                }
            }
            Phase::Over { .. } if self.training.is_some() => self.step_learnt(&pressed, events),
            Phase::Over { since, new, .. } => {
                *since += 1;
                if (0..new.count_ones()).any(|k| *since == kept::lands(k)) {
                    events.push(Event::Stamped);
                }
                let may = *since > steps(1.5);
                if may && pressed.iter().any(|pressed| pressed.a || pressed.start) {
                    self.phase = Phase::Book { ready: [false; SEATS] };
                } else if may && pressed.iter().any(|pressed| pressed.held(USE)) {
                    // To the training rooms, for what went wrong.
                    self.phase = Phase::Book { ready: [false; SEATS] };
                    self.step_list(&pressed, &mut [false; SEATS], events);
                } else if may && pressed.iter().any(|pressed| pressed.held(RELOAD)) {
                    // The same again, without the book.
                    self.open_page();
                    events.push(Event::Opened { page: self.page });
                }
            }
        }
        self.count_deeds(&events[before..]);
        self.step_areas();
        if self.phase == Phase::On {
            self.step_bodies();
        }
        // What a first player is told on a page waits while they are in a training room.
        for seat in (0..SEATS).filter(|_| self.training.is_none()) {
            let mut told = std::mem::take(&mut self.lessons[seat]);
            told.step(lessons::of(seat), self);
            self.lessons[seat] = told;
        }
    }

    fn draw(&self, d: &mut DrawList) {
        self.draw_seat(0, d);
    }

    fn draw_seat(&self, seat: u32, d: &mut DrawList) {
        view::draw(self, seat as usize, d);
        hud::draw(self, seat as usize, d);
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, menu, d);
    }

    /// The launcher's time played is that of the pages and the training rooms: not the first
    /// screen, the book or the sheet at the end of either, nor one who came into a match and has
    /// touched nothing yet, whose seat is empty or Sable's still.
    fn in_play(&self, seat: u32) -> bool {
        let seat = seat as usize;
        let made = seat == 1 && self.mate.is_some();
        self.phase == Phase::On && self.player(seat).is_some() && !made
    }

    /// As a page is begun, with the kits it was begun with, and as it is over.
    fn saves(event: &Event) -> bool {
        matches!(event, Event::Opened { .. } | Event::Filled { .. } | Event::Void | Event::Turned { .. } | Event::Learnt { .. })
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&Kept::of(self)))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        let begin = tuning.begin;
        let mut world = World::new(seed, Tuning { begin: false, ..tuning });
        world.tuning.begin = begin;
        save.read::<Kept>()?.put(&mut world);
        world.clear_place();
        world.players[0] = Some(world.fresh(0));
        if begin {
            world.open_page();
        }
        Ok(world)
    }

    fn sound(event: &Event) -> Option<&'static str> {
        Self::sound_seat(event, 0)
    }

    fn sound_seat(event: &Event, seat: u32) -> Option<&'static str> {
        let own = |by: u8| u32::from(by) == seat;
        Some(match *event {
            Event::Opened { .. } => "page",
            Event::Dressed { seat } if own(seat) => "draw",
            Event::Shot { gun: 0, .. } => "shot_quiet",
            Event::Shot { gun: 1, .. } => "shot_pistol",
            Event::Shot { gun: 2, .. } => "shot_rifle",
            Event::Shot { gun: 3, .. } => "shot_shotgun",
            Event::Shot { gun: 4, .. } => "shot_carbine",
            Event::Shot { gun: 5, .. } => "shot_long",
            Event::Shot { gun: 6, .. } => "shot_revolver",
            Event::Shot { .. } => "shot_dart",
            Event::Dry { by } if own(by) => "dry",
            Event::Reloaded { .. } => "reload",
            Event::Drew { by } if own(by) => "draw",
            Event::Struck { .. } => "struck",
            Event::Hit { by, .. } if own(by) => "hit",
            Event::Killed { by, .. } if own(by) => "killed",
            Event::Subdued { .. } => "subdued",
            Event::Hurt { seat: hurt } if own(hurt) => "hurt",
            Event::Downed { .. } | Event::Lost { .. } => "downed",
            Event::Revived { .. } => "revived",
            Event::Alerted { .. } => "alerted",
            Event::BodyFound { .. } => "found",
            Event::Alarm => "alarm",
            Event::Picked { .. } | Event::Forced { .. } => "picked",
            Event::Climbed { .. } => "changed",
            Event::DoorOpened { .. } => "door",
            // One's own shoes, and the other's lower still: they are always about.
            Event::Step { by, .. } if !own(by) => "step_other",
            Event::Step { runs: true, .. } => "step_run",
            Event::Step { .. } => "step",
            Event::Thud { .. } => "landed",
            Event::Dropped { .. } => "fell",
            Event::Changed { .. } => "changed",
            Event::Picks { by } if own(by) => "draw",
            Event::Threw { .. } => "threw",
            Event::Landed { gear: Gear::Rock, .. } => "rock",
            Event::Landed { .. } => "landed",
            Event::Bonked { .. } | Event::Shoved { .. } => "bonked",
            Event::Darted { .. } => "darted",
            Event::Asleep { .. } => "asleep",
            Event::Glass { .. } => "glass",
            Event::Blocked { .. } => "blocked",
            Event::ShieldBroke { .. } => "shield_broke",
            Event::Tossed { .. } => "tossed",
            Event::DrillStopped => "drill_jam",
            Event::Rang { .. } => "ring",
            Event::Answered { .. } => "answered",
            Event::Smoked { .. } => "smoke",
            Event::Flashed { .. } => "flash",
            Event::SetDown { .. } => "set_down",
            Event::Blasted { .. } => "blast",
            Event::Jammed { .. } => "jammed",
            Event::Drank { .. } => "drank",
            Event::LampLoose { .. } => "lamp_loose",
            Event::LampFell { .. } => "lamp_fell",
            Event::Mishap { .. } => "asleep",
            Event::Mended { .. } => "mended",
            Event::Took { by, .. } if own(by) => "took",
            Event::Hid { .. } => "hid",
            Event::DrillStarted => "drill_start",
            Event::DrillJammed => "drill_jam",
            Event::SafeOpen => "safe_open",
            Event::CaseTaken { .. } => "case",
            Event::Lit { .. } => "lit",
            Event::FireOut { .. } => "fire_out",
            Event::Ash { .. } => "ash",
            Event::BagAway { .. } => "bag_away",
            Event::Splash { .. } => "splash",
            Event::Fell { .. } => "fell",
            Event::Ridge => "ridge",
            Event::Rotor => "rotor",
            Event::PowerCut { .. } => "power_cut",
            Event::PowerBack { .. } => "power_back",
            Event::CameraSaw { .. } => "camera_saw",
            Event::CameraBroke { .. } => "camera_broke",
            Event::Pointed { .. } => "pointed",
            Event::Board { by, .. } if own(by) => "hit",
            Event::Passed => "stamp",
            Event::Again => "wonders",
            Event::Restarted => "page",
            Event::Learnt { .. } => "filled",
            Event::Wave { .. } => "wave",
            Event::Marksman { .. } => "marksman",
            Event::Lined { seat } if own(seat) => "lined",
            Event::MarksmanDown { by } if own(by) => "killed",
            Event::Plated => "plated",
            Event::Filled { .. } => "filled",
            Event::Stamped => "stamp",
            Event::Wondered { .. } => "wonders",
            Event::Tread { near: true, .. } => "tread",
            Event::Tread { .. } => "tread_far",
            Event::Void => "void",
            _ => return None,
        })
    }

    fn sound_place(event: &Event) -> Option<[f32; 3]> {
        let at = |x: f32, y: f32| Some([x * place::M, y * place::M, 1.4 * place::M]);
        match *event {
            Event::Shot { by: None, x, y, .. }
            | Event::Struck { x, y }
            | Event::Subdued { x, y, .. }
            | Event::Alerted { x, y, .. }
            | Event::Wondered { x, y }
            | Event::Tread { x, y, .. }
            | Event::Picked { x, y, .. }
            | Event::Forced { x, y }
            | Event::Climbed { x, y, .. }
            | Event::DoorOpened { x, y }
            | Event::Step { x, y, .. }
            | Event::Thud { x, y, .. }
            | Event::Dropped { x, y }
            | Event::Changed { x, y, .. }
            | Event::Threw { x, y, .. }
            | Event::Landed { x, y, .. }
            | Event::Bonked { x, y, .. }
            | Event::Shoved { x, y, .. }
            | Event::Darted { x, y, .. }
            | Event::Asleep { x, y, .. }
            | Event::Glass { x, y }
            | Event::Splash { x, y }
            | Event::Fell { x, y }
            | Event::PowerCut { x, y }
            | Event::PowerBack { x, y }
            | Event::CameraBroke { x, y }
            | Event::Blocked { x, y }
            | Event::ShieldBroke { x, y }
            | Event::Marksman { x, y }
            | Event::Tossed { x, y }
            | Event::Rang { x, y }
            | Event::Answered { x, y }
            | Event::Smoked { x, y }
            | Event::Flashed { x, y }
            | Event::SetDown { x, y, .. }
            | Event::Blasted { x, y }
            | Event::Drank { x, y }
            | Event::LampLoose { x, y }
            | Event::LampFell { x, y }
            | Event::Mishap { x, y, .. }
            | Event::Lit { x, y }
            | Event::FireOut { x, y }
            | Event::Hid { x, y, .. } => at(x, y),
            _ => None,
        }
    }

    fn listener(&self, seat: u32) -> Option<Listener> {
        let player = self.player(seat as usize)?;
        Some(view::camera(self, seat as usize).listener(player.eye() * place::M))
    }

    fn voices(&self, seat: u32, voices: &mut Voices) {
        if self.phase != Phase::On {
            return;
        }
        if self.drill.on && !self.drill.open && !self.drill.jammed {
            voices.play("drill").level(0.9).place(((self.safe() + vec3(0.0, 0.0, 1.0)) * place::M).into());
        }
        for (_, papers, _) in self.papers().filter(|(_, _, fire)| fire.lit) {
            voices.play("fire").level(0.9).place((papers.at * place::M).into());
        }
        if self.alarm.is_some_and(|since| since < steps(12.0)) {
            voices.play("bell").level(0.5);
        }
        // What is outside: over the water's edge or in the wind, and little of it indoors.
        if let Some(player) = self.player(seat as usize) {
            let place = self.ground();
            let inside = if place.room(player.at()).is_inside() { 0.22 } else { 1.0 };
            match self.page().ground {
                Ground::Halden | Ground::Opera | Ground::Room(_) => {}
                Ground::Pier => {
                    let far = (36.0 - player.pos.y).max(0.0);
                    voices.play("sea").level(0.75 * inside * (1.0 - far / 46.0).max(0.25)).since(self.tally.steps.into());
                }
                Ground::Lodge => {
                    let blows = if self.page().ride.is_some() { 1.0 } else { 0.5 };
                    voices.play("wind").level(blows * inside).since(self.tally.steps.into());
                }
            }
        }
        // The music: the evening's own until something goes wrong, or a slow heart where
        // the house is shut, and drums once it is up. It sinks while one is down.
        let down = self.player(seat as usize).is_some_and(|player| !player.is_up());
        let much = if down { 0.4 } else { 1.0 };
        match (self.page().way, self.alarm) {
            (_, Some(since)) => voices.play("siege").level(0.42 * much).since(since.into()),
            (Way::Quiet, None) => voices.play("evening").level(0.35 * much).since(self.tally.steps.into()),
            (Way::Loud, None) => voices.play("prowl").level(0.4 * much).since(self.tally.steps.into()),
        };
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        let ground = self.ground();
        for (seat, told) in self.lessons.iter().enumerate() {
            told.check(lessons::of(seat))?;
        }
        for (seat, player) in self.players.iter().enumerate() {
            let Some(player) = player else {
                continue;
            };
            if !(player.pos.x.is_finite() && player.pos.y.is_finite()) || !ground.holds(player.pos) {
                return Err(format!("player {seat} is at {:?}", player.pos));
            }
            if !player.is_climbing() && !ground.fits_as(player.at(), BODY - 0.08, LOW) {
                return Err(format!("player {seat} is in something at {:?}", player.at()));
            }
            let hangs = player.is_climbing() && ground.spots.edge.is_some();
            if !(if hangs { -3.0 } else { -0.1 }..60.0).contains(&player.z) || player.is_standing() && !player.is_climbing() && player.z - ground.floor(player.at()) > 0.9 {
                return Err(format!("player {seat} stands on nothing at {:?}", player.at()));
            }
            if player.dragging.is_some_and(|person| !self.people.get(person as usize).is_some_and(Person::is_body)) {
                return Err(format!("player {seat} drags {:?}, who is no body", player.dragging));
            }
        }
        for (k, person) in self.people.iter().enumerate() {
            if !(person.pos.x.is_finite() && person.pos.y.is_finite()) || !ground.holds(person.pos) {
                return Err(format!("person {k} is at {:?}", person.pos));
            }
            if person.is_up() && person.z - ground.floor(person.at()) > 0.9 {
                return Err(format!("person {k} stands on nothing at {:?}, {:?}", person.at(), person.mind));
            }
            // Feet are a hair under a stair they go up, and the next step a little more.
            let feet = person.pos.at_height(person.z.max(ground.floor(person.at())) + 0.04);
            if person.is_up() && !ground.fits(person.at(), 0.12) && !ground.fits(feet, 0.12) {
                return Err(format!("person {k} is in something at {:?}, {:?}", person.pos, person.mind));
            }
            if let Mind::Held { by } = person.mind
                && !self.player(by as usize).is_some_and(|player| {
                    matches!(player.doing, Some(Doing { task: Task::Subdue { person }, .. }) if person as usize == k)
                })
            {
                return Err(format!("person {k} is held by player {by}, who does not hold them"));
            }
        }
        if self.phase == Phase::On && self.training.is_none() && self.mark().is_none() {
            return Err("the page has no mark".to_string());
        }
        if let Some(run) = &self.training {
            run.check()?;
        }
        if self.tally.steps > HASTE * 100 {
            return Err("a page has gone on for hours".to_string());
        }
        Ok(())
    }

    /// What a run may come to: the ends of a page, and what is on the way there.
    fn goals(&self, goals: &mut Goals) {
        goals.reach("page_open", self.phase == Phase::On);
        goals.reach("alarm", self.alarm.is_some());
        goals.reach("mark_dead", self.tally.mark);
        goals.reach("filled", self.training.is_none() && matches!(self.phase, Phase::Over { why: None, .. }));
        goals.reach("void", matches!(self.phase, Phase::Over { why: Some(_), .. }));
        self.lessons[0].goals(lessons::of(0), goals);
        training::goals(self, goals);
    }

    /// A stretch of walking, with a look round, a shot, a hand on something.
    fn next_move(&self, rng: &mut Rng) -> Option<Move> {
        let held = if self.phase == Phase::On {
            [
                "up", "up", "up", "up+run", "up+run", "up+left", "up+right", "left", "right", "down", "use", "aim+fire",
                "up+fire", "crouch", "gear", "gear", "up+gear", "draw", "swap", "reload", "a", "a", "slot_4", "slot_5",
            ][rng.index(24)]
        } else {
            ["a", "right", "left", "down", "down", "swap", "reload"][rng.index(7)]
        };
        let turn = if rng.chance(0.5) { format!("~{},{} ", rng.range_i32(-500, 500), rng.range_i32(-60, 60)) } else { String::new() };
        let script = format!("{turn}{held}:{} wait", rng.range_i32(2, 90));
        let script = Script::parse_for::<World>(&script)
            .unwrap_or_else(|error| panic!("a stretch of walking is a script: {error:?}"));
        Some(Move::new(script))
    }
}

