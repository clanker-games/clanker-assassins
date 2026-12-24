//! The game: two hired killers fill the pages of a book of contracts, together.
//! `docs/plan.md` is what it is to be.
//!
//! `place` is the ground, `people` everyone in it, `minds` what they think, `player`
//! one of the two, `pages` the contracts, and this file the match: who is hit, what
//! a hand does, and when a page is filled. `view` and `hud` draw it and `bot` plays
//! it. Lengths are meters in the rules and eight units a meter in the scene.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use look::{Look, PLAYERS};
use minds::{Around, BEHIND, Noise};
use pages::{COME_IN, DRILL, HASTE, JAMS, MOST_HEAVIES, PAGES, Page, Tally, WAVE_EVERY, WAVES, Way, void};
use people::{Kind, Mind, Person, Role, STEP, steps, stop, struck, wrapped};
use place::{BINS, BODY, Leaf, SAFE, place};
use player::{ALONE, BLEED, Doing, Player, Task};

pub mod bot;
pub mod figure;
pub mod hud;
pub mod look;
pub mod minds;
pub mod pages;
pub mod people;
pub mod place;
pub mod player;
pub mod view;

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
pub const COIN: Act = Act::of(World::ACTIONS, "coin");

/// The numbers a person tunes while watching. `tuning.toml` is the only place the
/// values live, and says what each does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub bg_color: Color,
    /// The page a match opens on, and whether it is begun at once.
    pub page: u8,
    pub begin: bool,
    pub look_speed: f32,
    pub view_angle: f32,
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
    Step { x: f32, y: f32 },
    Coin { x: f32, y: f32 },
    Hid { person: u8, x: f32, y: f32 },
    DrillStarted,
    DrillJammed,
    SafeOpen,
    CaseTaken { by: u8 },
    Wave { number: u8 },
    Filled { pay: i32 },
    Void,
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
    Over { why: Option<String>, pay: i32, since: u32 },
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
    pub open: bool,
}

/// The case: nowhere yet, on the floor, with a player, or in the van.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Case {
    InSafe,
    Floor { at: Vec2 },
    With { seat: u8 },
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

/// A coin in the air or on the floor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tossed {
    pub at: Vec3,
    pub vel: Vec3,
    pub left: u32,
}

/// The whole state of the game. The place is no part of it but for its doors.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub tick: u32,
    pub page: u8,
    pub phase: Phase,
    pub players: Vec<Option<Player>>,
    pub prev_inputs: Vec<Input>,
    /// Who has touched anything yet. One who plays alone has a second seat that holds
    /// nothing and is not away, so a seat is taken only once a hand is on it.
    pub woken: [bool; SEATS],
    /// What each of the two wears, which is theirs to choose while the book is open.
    pub looks: [Look; SEATS],
    pub people: Vec<Person>,
    pub leaves: Vec<Leaf>,
    /// Steps since the alarm.
    pub alarm: Option<u32>,
    pub waves: u8,
    pub tally: Tally,
    pub drill: Drill,
    pub case: Case,
    pub traces: Vec<Trace>,
    pub coins: Vec<Tossed>,
    /// Steps everyone left has stood at the way out, the page's work done.
    pub leaving: u32,
}

/// Whether a circle of `wide` about `at` reaches into `rect`.
pub fn within(rect: Rect, at: Vec2) -> bool {
    at.x >= rect.x && at.x <= rect.right() && at.y >= rect.y && at.y <= rect.bottom()
}

impl World {
    pub fn page(&self) -> &'static Page {
        &PAGES[self.page as usize % PAGES.len()]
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

    fn mark(&self) -> Option<&Person> {
        self.people.first()
    }

    /// What the page asks is done, but for getting away.
    pub fn done(&self) -> bool {
        self.tally.mark
            && match self.page().way {
                Way::Quiet => true,
                Way::Loud => matches!(self.case, Case::With { .. }),
            }
    }

    /// Sets the page's people and the two where it begins.
    pub fn open_page(&mut self) {
        let page = self.page();
        self.phase = Phase::On;
        self.people = page.roles.iter().enumerate().map(|(k, role)| Person::new(role, k as u8)).collect();
        // No two evenings run to the same minute.
        for person in &mut self.people {
            person.wait = (person.wait as f32 * self.rng.range_f32(0.3, 1.0)) as u32;
        }
        self.leaves = place().leaves();
        self.alarm = None;
        self.waves = 0;
        self.tally = Tally::default();
        self.drill = Drill::default();
        self.case = Case::InSafe;
        self.traces.clear();
        self.coins.clear();
        self.leaving = 0;
        for seat in 0..SEATS {
            if self.players[seat].is_some() {
                self.players[seat] = Some(self.fresh(seat));
            }
        }
    }

    fn fresh(&self, seat: usize) -> Player {
        let page = self.page();
        let (at, heading) = page.starts[seat];
        Player::new(at, heading, page.arms(), page.armor())
    }

    fn comings_and_goings(&mut self, inputs: &[Input; SEATS], events: &mut Vec<Event>) {
        for (seat, input) in inputs.iter().enumerate() {
            self.woken[seat] |= !input.away && *input != Input::NONE;
            let id = seat as u32;
            if input.away && self.players[seat].is_some() {
                self.players[seat] = None;
                if self.case == (Case::With { seat: seat as u8 }) {
                    self.case = Case::InSafe;
                    self.drill.open = true;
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
                events.push(Event::Joined { seat: id });
            }
        }
    }

    fn step_book(&mut self, pressed: &[Input; SEATS], events: &mut Vec<Event>) {
        let Phase::Book { mut ready } = self.phase else {
            return;
        };
        let mut turned = false;
        for (seat, pressed) in pressed.iter().enumerate().filter(|(seat, _)| self.players[*seat].is_some()) {
            if pressed.left || pressed.right {
                self.page = (self.page + 1) % PAGES.len() as u8;
                turned = true;
            }
            let was = self.looks[seat];
            if pressed.held(SWAP) {
                self.looks[seat] = self.looks[seat].next_outfit();
            }
            if pressed.held(RELOAD) {
                self.looks[seat] = self.looks[seat].next_paint(1);
            }
            if self.looks[seat] != was {
                events.push(Event::Dressed { seat: seat as u8 });
            }
            ready[seat] ^= pressed.a || pressed.start;
        }
        if turned {
            ready = [false; SEATS];
        }
        self.phase = Phase::Book { ready };
        let here = (0..SEATS).filter(|&seat| self.players[seat].is_some());
        if here.clone().next().is_some() && here.clone().all(|seat| ready[seat]) {
            self.open_page();
            events.push(Event::Opened { page: self.page });
        }
    }

    /// What `use` would do now for a seat.
    pub fn task(&self, seat: usize) -> Option<Task> {
        let player = self.player(seat).filter(|player| player.is_up())?;
        let at = player.pos;
        let ahead = Vec2::from_angle(player.heading);
        // In front of them, or as good as under them.
        let near = |to: Vec2, reach: f32| {
            let way = to - at;
            way.length() < reach && (way.length() < 0.7 || way.normalized().dot(ahead) > 0.25)
        };
        if player.dragging.is_some() {
            let bin = BINS.iter().position(|bin| bin.at.distance(at) < 2.1);
            return Some(bin.map_or(Task::Drop, |bin| Task::Hide { bin: bin as u8 }));
        }
        if let Some((other, _)) = self.left().find(|(other, them)| *other != seat && them.down.is_some() && near(them.pos, 1.7)) {
            return Some(Task::Revive { seat: other as u8 });
        }
        let nearest = |test: &dyn Fn(&Person) -> bool, reach: f32| {
            (self.people.iter().enumerate())
                .filter(|(_, person)| test(person) && near(person.pos, reach))
                .min_by(|a, b| a.1.pos.distance(at).total_cmp(&b.1.pos.distance(at)))
                .map(|(k, _)| k as u8)
        };
        let from_behind = |person: &Person| {
            person.is_unaware() && wrapped((at - person.pos).angle() - person.heading).abs() > BEHIND
        };
        if let Some(person) = nearest(&from_behind, 1.45) {
            return Some(Task::Subdue { person });
        }
        let ground = place();
        let door = (ground.doors.iter().zip(&self.leaves))
            .position(|(door, leaf)| leaf.locked && near(door.middle(), 1.5 + (door.high - door.low).length() * 0.3));
        if let Some(door) = door {
            return Some(Task::Pick { door: door as u8 });
        }
        if self.page().way == Way::Loud {
            if near(SAFE, 1.7) && self.case == Case::InSafe {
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
            if let Case::Floor { at: case } = self.case
                && near(case, 1.6)
            {
                return Some(Task::Lift);
            }
        }
        nearest(&|person| person.is_body() && person.dragged.is_none() && person.fall >= 1.0, 1.7)
            .filter(|_| self.page().way == Way::Quiet)
            .map(|person| Task::Grab { person })
    }

    /// Steps a hand held on `use`.
    fn step_hands(&mut self, seat: usize, held: bool, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let by = seat as u8;
        let task = self.task(seat);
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
            _ => task,
        };
        let doing = match (held && !player.spent && player.is_up(), task) {
            (true, Some(task)) => {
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
            let at = self.players[seat].as_ref().map_or(Vec2::ZERO, |player| player.pos);
            let person = &mut self.people[person as usize];
            person.mind = if person.kind.is_armed() { Mind::Fight { seen: at, ago: 0 } } else { Mind::Cower };
        }
        let Some(doing) = doing else {
            return;
        };
        if let Task::Subdue { person } = doing.task {
            let person = &mut self.people[person as usize];
            person.mind = Mind::Held { by };
            person.way.clear();
        }
        if doing.held < doing.task.takes() {
            return;
        }
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        player.doing = None;
        player.spent = true;
        let at = player.pos;
        match doing.task {
            Task::Revive { seat: other } => {
                if let Some(them) = self.players[other as usize].as_mut() {
                    them.down = None;
                    them.health = 60.0;
                    them.hurt = 0;
                    events.push(Event::Revived { seat: other });
                }
            }
            Task::Subdue { person: id } => {
                let person = &mut self.people[id as usize];
                let dead = person.kind == Kind::Mark;
                person.put_down(dead, at);
                // Let down softly, on their face.
                person.onto = 1.0;
                self.tally.mark |= dead;
                events.push(Event::Subdued { person: id, by, x: at.x, y: at.y });
                noises.push(Noise { at, reach: 2.5, alarming: false });
            }
            Task::Pick { door } => {
                self.leaves[door as usize].locked = false;
                events.push(Event::Picked { door, x: at.x, y: at.y });
            }
            Task::Drill => {
                self.drill.on = true;
                events.push(Event::DrillStarted);
            }
            Task::Fix => {
                self.drill.jammed = false;
                events.push(Event::DrillStarted);
            }
            Task::Take | Task::Lift => {
                self.case = Case::With { seat: by };
                self.tally.case = true;
                events.push(Event::CaseTaken { by });
            }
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
                    person.pos = BINS[bin as usize].at;
                    events.push(Event::Hid { person: id, x: at.x, y: at.y });
                }
            }
        }
    }

    /// A shot from `from` along `toward`: the first person, player or wall it meets.
    fn shoot(&mut self, by: Option<u8>, person: Option<usize>, from: Vec3, toward: Vec3, damage: f32, events: &mut Vec<Event>) {
        let ground = place();
        let reach = 70.0;
        let mut to = from + toward * reach;
        let mut share = 1.0;
        if let Some(met) = ground.ray(from, to, &self.leaves) {
            share = met.share;
        }
        enum Met {
            Wall,
            Person(usize, bool),
            Player(usize),
        }
        let mut met = if share < 1.0 { Some(Met::Wall) } else { None };
        for (k, one) in self.people.iter().enumerate() {
            if Some(k) == person || !one.is_up() {
                continue;
            }
            let tall = if one.mind == Mind::Cower { 1.2 } else { 1.8 };
            if let Some((at, head)) = struck(from, to, one.pos, tall)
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
            if let Some((at, _)) = struck(from, to, player.pos, player.tall())
                && at < share
            {
                share = at;
                met = Some(Met::Player(seat));
            }
        }
        to = from + toward * (reach * share);
        let red = matches!(met, Some(Met::Person(..) | Met::Player(_)));
        if self.traces.len() < 48 {
            self.traces.push(Trace { from, to, left: 7, red });
        }
        match met {
            Some(Met::Wall) => events.push(Event::Struck { x: to.x, y: to.y }),
            Some(Met::Person(k, head)) => {
                // Guards' own shots do no harm to those on their side.
                if let Some(by) = by {
                    self.hit(k, by, head, damage, from.ground(), events);
                }
            }
            Some(Met::Player(seat)) => self.hurt(seat, damage, from.ground(), events),
            None => {}
        }
    }

    fn hit(&mut self, k: usize, by: u8, head: bool, damage: f32, from: Vec2, events: &mut Vec<Event>) {
        let (id, page) = (k as u8, self.page());
        let person = &mut self.people[k];
        let damage = match (head, person.kind) {
            (true, Kind::Heavy) => damage * 2.6,
            (true, _) => 999.0,
            (false, _) => damage,
        };
        person.health -= damage;
        events.push(Event::Hit { person: id, by, head });
        if person.health > 0.0 {
            person.way.clear();
            person.mind = match person.kind {
                Kind::Guard | Kind::Heavy => Mind::Fight { seen: from, ago: 0 },
                Kind::Mark => minds::run_off(page),
                _ => Mind::Cower,
            };
            // It puts them off their aim.
            person.aim = (person.aim - 0.35).max(0.0);
            person.until = person.until.max(12);
            return;
        }
        person.put_down(true, from);
        match person.kind {
            Kind::Mark => self.tally.mark = true,
            Kind::Guard | Kind::Heavy => self.tally.guards += 1,
            Kind::Guest | Kind::Clerk => self.tally.bystanders += 1,
        }
        events.push(Event::Killed { person: id, by });
    }

    fn hurt(&mut self, seat: usize, damage: f32, from: Vec2, events: &mut Vec<Event>) {
        let alone = self.left().count() == 1;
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
        player.doing = None;
        player.aim = 0.0;
        player.crouched = false;
        let dragged = player.dragging.take();
        let at = player.pos;
        if alone && player.second {
            player.lost = true;
        } else {
            player.down = Some(if alone { ALONE } else { BLEED });
        }
        let lost = player.lost;
        if let Some(person) = dragged {
            self.people[person as usize].dragged = None;
        }
        if self.case == (Case::With { seat: seat as u8 }) {
            self.case = Case::Floor { at };
        }
        events.push(if lost { Event::Lost { seat: seat as u8 } } else { Event::Downed { seat: seat as u8 } });
    }

    /// Whether a seat has fired this step; their guns, reloads and coins.
    fn step_arms(&mut self, seat: usize, input: &Input, pressed: &Input, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let by = seat as u8;
        let ground = place();
        let Some(player) = self.players[seat].as_mut().filter(|player| player.is_up()) else {
            return;
        };
        player.until = player.until.saturating_sub(1);
        player.fired = player.fired.saturating_add(1);
        let at = player.pos;
        if player.reload > 0 {
            player.reload -= 1;
            if player.reload == 0 {
                let k = player.arm as usize;
                let arm = &mut player.arms[k];
                let more = (arm.gun().clip - arm.clip).min(arm.spare);
                arm.clip += more;
                arm.spare -= more;
                events.push(Event::Reloaded { by, x: at.x, y: at.y });
            }
        }
        if player.dragging.is_some() || player.doing.is_some() {
            return;
        }
        if pressed.held(DRAW) {
            player.drawn = !player.drawn;
            player.reload = 0;
            events.push(Event::Drew { by });
        }
        if pressed.held(SWAP) && player.arms.len() > 1 {
            player.arm = (player.arm + 1) % player.arms.len() as u8;
            player.drawn = true;
            player.reload = 0;
            player.until = 14;
            events.push(Event::Drew { by });
        }
        if pressed.held(COIN) && player.coins > 0 {
            player.coins -= 1;
            let looks = player.looks();
            let vel = looks * 9.0 + vec3(0.0, 0.0, 2.6);
            self.coins.push(Tossed { at: player.pos.at_height(1.55) + looks * 0.4, vel, left: steps(8.0) });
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
        if !pulls || player.until > 0 || player.reload > 0 || !player.drawn {
            return;
        }
        let k = player.arm as usize;
        if player.arms[k].clip == 0 {
            player.until = 14;
            if player.arms[k].spare > 0 {
                player.reload = gun.reload;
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
        let strays = gun.strays.1 + (gun.strays.0 - gun.strays.1) * steady.min(1.0);
        player.tilt = (player.tilt + gun.kick * (1.0 - 0.4 * player.crouch)).min(0.9);
        let kick = gun.kick * self.rng.range_f32(-0.35, 0.35);
        player.heading = wrapped(player.heading + kick);
        // What stands between the view and the player is not aimed at.
        let start = eye + looks * (muzzle - eye).dot(looks).max(0.0);
        let far = start + looks * 70.0;
        let mut share = ground.ray(start, far, &self.leaves).map_or(1.0, |met| met.share);
        for person in self.people.iter().filter(|person| person.is_up()) {
            if let Some((met, _)) = struck(start, far, person.pos, 1.8) {
                share = share.min(met);
            }
        }
        let aimed = start + looks * (70.0 * share);
        let line = minds::unit(aimed - muzzle);
        let right = line.ground().perpendicular().normalized();
        let aside = self.rng.range_f32(-strays, strays);
        let up = self.rng.range_f32(-strays, strays);
        let toward = minds::unit(line + (right * aside).at_height(up));
        let gun_id = player.held().gun;
        noises.push(Noise { at, reach: gun.heard, alarming: true });
        events.push(Event::Shot { by: Some(by), gun: gun_id, x: at.x, y: at.y });
        self.shoot(Some(by), None, muzzle, toward, gun.damage, events);
    }

    fn step_player(&mut self, seat: usize, input: &Input, pressed: &Input, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let look_speed = self.tuning.look_speed;
        let ground = place();
        let alone = self.left().count() == 1;
        let Some(player) = self.players[seat].as_mut().filter(|player| !player.lost) else {
            return;
        };
        player.hurt = player.hurt.saturating_add(1);
        if let Some(left) = player.down {
            player.fall = (player.fall + 0.03).min(1.0);
            player.vel = Vec2::ZERO;
            // They may still look about.
            player.heading = wrapped(player.heading + f32::from(input.look.0) * look_speed);
            player.tilt = (player.tilt - f32::from(input.look.1) * look_speed).clamp(-1.1, 0.9);
            if left > 0 {
                player.down = Some(left - 1);
            } else if alone && !player.second {
                player.second = true;
                player.down = None;
                player.health = 60.0;
                player.hurt = 0;
                events.push(Event::Revived { seat: seat as u8 });
            } else {
                player.lost = true;
                events.push(Event::Lost { seat: seat as u8 });
            }
            return;
        }
        player.fall = (player.fall - 0.04).max(0.0);
        if player.hurt > steps(5.0) {
            player.health = (player.health + 0.25).min(100.0);
        }
        if pressed.held(CROUCH) {
            player.crouched = !player.crouched;
        }
        let run = input.held(RUN) && !input.held(AIM);
        if run && player.speed() > 1.0 {
            player.crouched = false;
        }
        let stride = player.stride;
        player.step_moves(input, run, input.held(AIM), look_speed);
        let to = player.pos + player.vel * STEP;
        let pushed = ground.pushed(to, BODY, &self.leaves, true);
        if pushed.distance(to) > 1e-4 {
            player.vel = (pushed - player.pos) * 60.0;
        }
        player.pos = pushed;
        // A foot comes down twice a stride.
        let (pace, at) = (player.speed(), player.pos);
        if pace > 0.6 && ((stride * 2.0) as u32 != (player.stride * 2.0) as u32) {
            let reach = if pace > 3.6 { 6.5 } else if player.crouched { 0.0 } else { 1.2 };
            if reach > 0.0 {
                noises.push(Noise { at, reach, alarming: false });
                events.push(Event::Step { x: at.x, y: at.y });
            }
        }
        if let Some(person) = player.dragging {
            let behind = at + Vec2::from_angle(player.heading) * 1.15;
            let person = &mut self.people[person as usize];
            let way = behind - person.pos;
            person.pos += way * 0.2;
            person.pos = ground.pushed(person.pos, 0.2, &self.leaves, true);
            person.heading = (at - person.pos).angle();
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

    fn step_coins(&mut self, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let ground = place();
        for coin in &mut self.coins {
            coin.left = coin.left.saturating_sub(1);
            if coin.vel == Vec3::ZERO {
                continue;
            }
            coin.vel.z -= 11.0 * STEP;
            let to = coin.at + coin.vel * STEP;
            if let Some(met) = ground.ray(coin.at, to, &self.leaves) {
                let into = coin.vel.dot(met.out);
                coin.at = coin.at + (to - coin.at) * (met.share * 0.9) + met.out * 0.01;
                coin.vel = (coin.vel - met.out * (into * 1.4)) * 0.6;
                continue;
            }
            coin.at = to;
            if coin.at.z < 0.03 {
                coin.at.z = 0.03;
                let at = coin.at.ground();
                if coin.vel.z < -1.5 {
                    coin.vel = vec3(coin.vel.x * 0.4, coin.vel.y * 0.4, coin.vel.z * -0.3);
                    noises.push(Noise { at, reach: 9.0, alarming: false });
                    events.push(Event::Coin { x: at.x, y: at.y });
                } else {
                    coin.vel = Vec3::ZERO;
                }
            }
        }
        self.coins.retain(|coin| coin.left > 0);
    }

    fn raise_alarm(&mut self, events: &mut Vec<Event>) {
        if self.alarm.is_some() {
            return;
        }
        self.alarm = Some(0);
        self.tally.alarm = true;
        events.push(Event::Alarm);
        for player in self.players.iter_mut().flatten().filter(|player| player.drawn) {
            player.wanted = true;
        }
        let page = self.page();
        let near = self.left().next().map_or(vec2(30.0, 18.0), |(_, player)| player.pos);
        for person in self.people.iter_mut().filter(|person| person.is_unaware()) {
            person.way.clear();
            person.mind = match person.kind {
                Kind::Guard | Kind::Heavy => Mind::Check { at: near, left: steps(5.0) },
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
                noises.push(Noise { at: SAFE, reach: 16.0, alarming: true });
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
        }
        let Some(since) = self.alarm else {
            return;
        };
        if since % WAVE_EVERY != WAVE_EVERY / 2 {
            return;
        }
        let here = self.left().count();
        let up = self.people.iter().filter(|person| person.kind == Kind::Heavy && person.is_up()).count();
        let each = WAVES[usize::from(self.waves).min(WAVES.len() - 1)] as usize;
        let come = (each * here.max(1)).div_ceil(2) + here / 2;
        let come = come.min(MOST_HEAVIES.saturating_sub(up));
        self.waves += 1;
        events.push(Event::Wave { number: self.waves });
        // By the way in farthest from either player.
        let mut ways: Vec<(f32, Vec2)> = (COME_IN.iter())
            .map(|&at| (self.left().map(|(_, player)| player.pos.distance(at)).fold(999.0, f32::min), at))
            .collect();
        ways.sort_by(|a, b| b.0.total_cmp(&a.0));
        const ROUND: &[people::Stop] = &[stop(0.0, 0.0, 0.0, 1.0)];
        for k in 0..come {
            let role = Role { kind: Kind::Heavy, look: k as u8 % 2, round: ROUND, from: 0, minds: None };
            let mut heavy = Person::new(&role, u8::MAX);
            let at = ways[k % 2].1;
            heavy.pos = place().pushed(at + vec2(0.0, k as f32 * 0.8 - 1.0), 0.3, &self.leaves, false);
            let seen = self.left().next().map_or(vec2(48.0, 11.0), |(_, player)| player.pos);
            heavy.mind = Mind::Fight { seen, ago: 400 };
            heavy.heading = (seen - at).angle();
            // In the place of one long down and out of sight, so there are never many.
            let old = self.people.iter().position(|person| person.kind == Kind::Heavy && person.is_down() && person.fall >= 1.0);
            match old.filter(|_| self.people.len() >= 40) {
                Some(old) => self.people[old] = heavy,
                None => self.people.push(heavy),
            }
        }
    }

    fn end(&mut self, why: Option<&str>, events: &mut Vec<Event>) {
        let pay = if why.is_some() { 0 } else { pages::total(&pages::pay(self.page().way, &self.tally)) };
        events.push(if why.is_some() { Event::Void } else { Event::Filled { pay } });
        self.phase = Phase::Over { why: why.map(str::to_string), pay, since: 0 };
    }

    fn judge(&mut self, escaped: bool, events: &mut Vec<Event>) {
        let page = self.page();
        if let Some(why) = void(page.way, &self.tally) {
            return self.end(Some(why), events);
        }
        if escaped && !self.tally.mark {
            return self.end(Some("THE NAME ON THE PAGE GOT AWAY"), events);
        }
        let up = self.left().filter(|(_, player)| player.is_up()).count();
        let waits = self.left().any(|(_, player)| player.down.is_some_and(|_| self.left().count() == 1 && !player.second));
        if up == 0 && !waits {
            return self.end(Some("BOTH ARE DOWN"), events);
        }
        let all_out = self.left().all(|(_, player)| player.is_up() && within(page.exit, player.pos));
        self.leaving = if self.done() && all_out { self.leaving + 1 } else { 0 };
        if self.leaving >= steps(1.5) {
            self.end(None, events);
        }
    }

    fn step_on(&mut self, inputs: &[Input; SEATS], pressed: &[Input; SEATS], events: &mut Vec<Event>) {
        self.tally.steps += 1;
        self.alarm = self.alarm.map(|since| since.saturating_add(1));
        for trace in &mut self.traces {
            trace.left -= 1;
        }
        self.traces.retain(|trace| trace.left > 0);
        let mut noises = Vec::new();
        for seat in 0..SEATS {
            self.step_player(seat, &inputs[seat], &pressed[seat], &mut noises, events);
        }
        for seat in 0..SEATS {
            self.step_hands(seat, inputs[seat].held(USE), &mut noises, events);
            self.step_arms(seat, &inputs[seat], &pressed[seat], &mut noises, events);
        }
        self.step_coins(&mut noises, events);
        if self.page().way == Way::Loud {
            self.step_loud(&mut noises, events);
        }

        // The doors: anyone who may opens one.
        let near: Vec<(Vec2, bool)> = (self.people.iter().filter(|person| person.is_up()).map(|person| (person.pos, true)))
            .chain(self.left().map(|(_, player)| (player.pos, false)))
            .collect();
        let shut: Vec<bool> = self.leaves.iter().map(|leaf| leaf.open == 0.0).collect();
        place().step_doors(&mut self.leaves, &near);
        for (k, shut) in shut.into_iter().enumerate() {
            if shut && self.leaves[k].open > 0.0 {
                let at = place().doors[k].middle();
                events.push(Event::DoorOpened { x: at.x, y: at.y });
            }
        }

        let around = Around {
            place: place(),
            leaves: &self.leaves,
            players: &self.players,
            page: self.page(),
            tick: self.tick,
            alarm: self.alarm,
            noises: &noises,
        };
        let came = minds::step(&mut self.people, &around, &mut self.rng);
        for (by, body) in came.found {
            if !self.people[body].found {
                self.people[body].found = true;
                self.tally.found += 1;
                events.push(Event::BodyFound { person: body as u8, by: by as u8 });
            }
        }
        for id in came.alerted {
            let at = self.people[id].pos;
            events.push(Event::Alerted { person: id as u8, x: at.x, y: at.y });
            // Whom they made sure of, they know again.
            for (seat, player) in self.players.iter_mut().enumerate() {
                if let Some(player) = player
                    && self.people[id].notice[seat] >= 1.0
                {
                    player.wanted = true;
                }
            }
            // Others near hear them call out.
            for other in 0..self.people.len() {
                let person = &mut self.people[other];
                if other != id && person.is_unaware() && person.pos.distance(at) < 9.0 {
                    person.way.clear();
                    person.mind = Mind::Look { at, left: steps(1.2) };
                    if person.kind.is_armed() {
                        person.mind = Mind::Check { at, left: steps(4.0) };
                    }
                }
            }
        }
        if came.called.is_some() {
            self.raise_alarm(events);
        }
        for shot in came.shots {
            events.push(Event::Shot { by: None, gun: u8::from(self.people[shot.person].kind == Kind::Heavy) + 1, x: shot.from.x, y: shot.from.y });
            self.shoot(None, Some(shot.person), shot.from, shot.toward, shot.damage, events);
        }
        self.judge(came.escaped, events);
    }
}

impl Game for World {
    const NAME: &'static str = "assassins";
    const TITLE: &'static str = "Clanker Assassins";

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    /// What is written over the scene is drawn at the window's own size.
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    const GPU_SCENE: bool = true;
    const LOOK: bool = true;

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
        Action::new("crouch", "Crouch").key(Bind::C).key(Bind::Ctrl).pad(Bind::PadEast),
        Action::new("reload", "Reload, change your color").key(Bind::R).pad(Bind::PadRB),
        Action::new("draw", "Draw or put away the gun").key(Bind::Q).pad(Bind::PadNorth),
        Action::new("swap", "Other gun, change your outfit").key(Bind::F).pad(Bind::PadLB),
        Action::new("coin", "Toss a coin").key(Bind::G).pad(Bind::PadRightStick),
    ];

    /// Every file in `assets/`, by its path from that folder. A test fails on a
    /// file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile { name: "palette.txt", bytes: include_bytes!("../assets/palette.txt") },
        AssetFile { name: "people.mesh", bytes: include_bytes!("../assets/people.mesh") },
        AssetFile { name: "sounds.toml", bytes: include_bytes!("../assets/sounds.toml") },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut world = World {
            rng: Rng::new(seed),
            tick: 0,
            page: tuning.page % PAGES.len() as u8,
            phase: Phase::Book { ready: [false; SEATS] },
            players: vec![None; SEATS],
            prev_inputs: vec![Input::NONE; SEATS],
            woken: [true, false],
            looks: PLAYERS,
            people: Vec::new(),
            leaves: place().leaves(),
            alarm: None,
            waves: 0,
            tally: Tally::default(),
            drill: Drill::default(),
            case: Case::InSafe,
            traces: Vec::new(),
            coins: Vec::new(),
            leaving: 0,
            tuning,
        };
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
        let inputs: [Input; SEATS] =
            std::array::from_fn(|seat| inputs.get(seat).copied().unwrap_or(Input::AWAY));
        self.tick = self.tick.wrapping_add(1);
        self.comings_and_goings(&inputs, events);
        let pressed: [Input; SEATS] = std::array::from_fn(|seat| inputs[seat].newly_pressed(&self.prev_inputs[seat]));
        self.prev_inputs = inputs.to_vec();
        match &mut self.phase {
            Phase::Book { .. } => self.step_book(&pressed, events),
            Phase::On => self.step_on(&inputs, &pressed, events),
            Phase::Over { since, .. } => {
                *since += 1;
                if *since > steps(1.5) && pressed.iter().any(|pressed| pressed.a || pressed.start) {
                    self.phase = Phase::Book { ready: [false; SEATS] };
                }
            }
        }
    }

    fn draw(&self, d: &mut DrawList) {
        self.draw_seat(0, d);
    }

    fn draw_seat(&self, seat: u32, d: &mut DrawList) {
        view::draw(self, seat as usize, d);
        hud::draw(self, seat as usize, d);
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
            Event::Shot { .. } => "shot_rifle",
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
            Event::Picked { .. } => "picked",
            Event::DoorOpened { .. } => "door",
            Event::Step { .. } => "step",
            Event::Coin { .. } => "coin",
            Event::Hid { .. } => "hid",
            Event::DrillStarted => "drill_start",
            Event::DrillJammed => "drill_jam",
            Event::SafeOpen => "safe_open",
            Event::CaseTaken { .. } => "case",
            Event::Wave { .. } => "wave",
            Event::Filled { .. } => "filled",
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
            | Event::Picked { x, y, .. }
            | Event::DoorOpened { x, y }
            | Event::Step { x, y }
            | Event::Coin { x, y }
            | Event::Hid { x, y, .. } => at(x, y),
            _ => None,
        }
    }

    fn listener(&self, seat: u32) -> Option<Listener> {
        let player = self.player(seat as usize)?;
        Some(view::camera(self, seat as usize).listener(player.eye() * place::M))
    }

    fn voices(&self, _seat: u32, voices: &mut Voices) {
        if self.phase != Phase::On {
            return;
        }
        if self.drill.on && !self.drill.open && !self.drill.jammed {
            voices.play("drill").level(0.9).place((SAFE.at_height(1.0) * place::M).into());
        }
        if self.alarm.is_some_and(|since| since < steps(12.0)) {
            voices.play("bell").level(0.5);
        }
        // The evening's own music, low, until something goes wrong.
        if self.page().way == Way::Quiet && self.alarm.is_none() {
            voices.play("evening").level(0.35).since(self.tally.steps.into());
        }
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        let ground = place();
        let inside = |at: Vec2| at.x > 0.0 && at.y > 0.0 && at.x < place::WIDE && at.y < place::DEEP;
        for (seat, player) in self.players.iter().enumerate() {
            let Some(player) = player else {
                continue;
            };
            if !(player.pos.x.is_finite() && player.pos.y.is_finite()) || !inside(player.pos) {
                return Err(format!("player {seat} is at {:?}", player.pos));
            }
            if !ground.fits(player.pos, BODY - 0.08) {
                return Err(format!("player {seat} is in something at {:?}", player.pos));
            }
            if player.dragging.is_some_and(|person| !self.people.get(person as usize).is_some_and(Person::is_body)) {
                return Err(format!("player {seat} drags {:?}, who is no body", player.dragging));
            }
        }
        for (k, person) in self.people.iter().enumerate() {
            if !(person.pos.x.is_finite() && person.pos.y.is_finite()) || !inside(person.pos) {
                return Err(format!("person {k} is at {:?}", person.pos));
            }
            if person.is_up() && !ground.fits(person.pos, 0.12) {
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
        if self.phase == Phase::On && self.mark().is_none() {
            return Err("the page has no mark".to_string());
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
        goals.reach("filled", matches!(self.phase, Phase::Over { why: None, .. }));
        goals.reach("void", matches!(self.phase, Phase::Over { why: Some(_), .. }));
    }

    /// A stretch of walking, with a look round, a shot, a hand on something.
    fn next_move(&self, rng: &mut Rng) -> Option<Move> {
        let held = if self.phase == Phase::On {
            [
                "up", "up", "up", "up+run", "up+run", "up+left", "up+right", "left", "right", "down", "use", "aim+fire",
                "up+fire", "crouch", "coin", "draw", "swap", "reload",
            ][rng.index(18)]
        } else {
            ["a", "a", "right", "swap", "reload"][rng.index(5)]
        };
        let turn = if rng.chance(0.5) { format!("~{},{} ", rng.range_i32(-500, 500), rng.range_i32(-60, 60)) } else { String::new() };
        let script = format!("{turn}{held}:{} wait", rng.range_i32(2, 90));
        let script = Script::parse_for::<World>(&script)
            .unwrap_or_else(|error| panic!("a stretch of walking is a script: {error:?}"));
        Some(Move::new(script))
    }
}

