//! The training rooms: a small place for each thing one can do, to try it in before it
//! counts. The book opens them with `use`, beside its pages. Here is how a room goes:
//! its scenes, each laid out anew when something goes wrong, and each an engine's
//! `Lesson` that the world itself shows done. `rooms` has the rooms.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::gear::Kit;
use crate::pages::Page;
use crate::people::{Kind, Mind, Person, steps, struck};
use crate::place::{Building, Gap, M, Spots, Stuff, Trim, Hung, WALL};
use crate::player::{Felt, Player};
use crate::{Event, FIRE, Phase, RELOAD, SEATS, USE, World, bot};

pub use crate::rooms::COURSES;

/// How many rooms there are.
pub const COUNT: usize = 20;

/// A training room: a page of its own with nothing to pay, a place of its own, and what
/// is done there.
pub struct Course {
    pub page: Page,
    /// What it teaches, in a few words, for the list.
    pub teaches: &'static str,
    /// Whether someone made of code comes along with one who is alone: where it takes two.
    pub with: bool,
    pub kit: Kit,
    pub spots: Spots,
    /// What stands in it beside its four walls.
    pub build: fn(&mut Building),
    /// Boards to shoot at, and which way each faces.
    pub boards: &'static [(Vec2, f32)],
    pub scenes: &'static [Scene],
}

/// One thing to do in a room.
pub struct Scene {
    /// Where the two are put as it is laid, everything else new too. None goes on from
    /// where the last one ended.
    pub at: Option<(Vec2, f32)>,
    /// Where they are put as it is set out anew, for one that goes on from where the last
    /// ended and needs nothing that was done before it.
    pub back: Option<(Vec2, f32)>,
    /// What they carry from here on, in place of the room's own kit.
    pub kit: Option<Kit>,
    /// Puts in place what it is about.
    pub set: fn(&mut World),
    /// Goes on at every step of it.
    pub each: fn(&mut World),
    pub lesson: Lesson<World>,
    /// Where each step of the lesson points, if it does.
    pub points: &'static [fn(&World) -> Option<Vec3>],
    /// What went wrong, if something did that is no matter elsewhere.
    pub fails: fn(&World) -> Option<&'static str>,
}

/// How the two get on in a room.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub room: u8,
    pub scene: u8,
    /// Whether the scene has been set out, and steps since.
    pub laid: bool,
    /// Whether that put the two at its start, so the picture is dark for a moment.
    pub anew: bool,
    pub since: u32,
    pub lessons: Lessons,
    /// What went wrong, until it is set out once more.
    pub again: Option<Again>,
    /// Steps each of the two has held `start`, since they pressed it in here.
    pub taps: [u8; SEATS],
    /// Steps since the scene was done.
    pub passed: Option<u32>,
    /// Steps each board lies yet, and how many fell since the scene began, and by the head.
    pub boards: Vec<u32>,
    pub felled: u16,
    pub heads: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Again {
    pub why: String,
    pub left: u32,
}

/// How long a word on what went wrong stands, how long one on what went well, and how
/// long a board lies.
const AGAIN: u32 = steps(2.2);
const PASSED: u32 = steps(1.0);
const LIES: u32 = steps(2.5);
/// How long the picture is dark as a scene is set out.
pub const FADES: u32 = 18;
/// How long the one who comes along is waited for.
const WAITS: u32 = 40;
/// How long the sheet at the end stands before a button turns it.
const READ: u32 = steps(0.7);
/// How long a press of `start` is that sets the scene out anew: a longer one is on its
/// way out of the room.
const TAP: u8 = 24;
/// How long someone is at a scene before the card says that they can.
pub const STUCK: u32 = steps(40.0);

impl Course {
    /// The room with its walls round it.
    pub fn raise(&self) -> Building {
        let mut b = Building::default();
        let (wide, deep) = (self.spots.wide, self.spots.deep);
        // To the north a place may be open, over an edge.
        let top = if self.spots.edge.is_some() { 2.95 } else { 0.15 };
        for x in [0.15, wide - 0.15] {
            b.wall(false, x, top, deep - 0.15, Stuff::Panel, &[] as &[(f32, f32, Gap)]);
        }
        b.wall(true, deep - 0.15, 0.0, wide, Stuff::Panel, &[]);
        if self.spots.edge.is_none() {
            b.wall(true, 0.15, 0.0, wide, Stuff::Panel, &[]);
        }
        (self.build)(&mut b);
        for (_, [x0, y0, x1, y1]) in self.spots.rooms.iter().filter(|(room, _)| room.is_inside()) {
            // Lamps, one to so many meters.
            let count = ((y1 - y0) / 5.0).ceil().max(1.0) as u32;
            for k in 0..count {
                let y = y0 + (y1 - y0) * (k as f32 + 0.5) / count as f32;
                let at = vec3((x0 + x1) / 2.0, y, WALL - 0.06);
                b.hung.push(Hung { at, size: vec3((x1 - x0) * 0.6, 0.2, 0.08), kind: Trim::Lamp });
            }
        }
        b
    }
}

impl Scene {
    /// Where the two are put as it is set out anew.
    pub fn start(&self) -> Option<(Vec2, f32)> {
        self.at.or(self.back)
    }
}

impl Run {
    /// The board a line meets first: which, how far along, and whether by its head.
    pub(crate) fn meets(&self, from: Vec3, to: Vec3) -> Option<(usize, f32, bool)> {
        let up = self.course().boards.iter().enumerate().filter(|(k, _)| self.boards.get(*k) == Some(&0));
        up.filter_map(|(k, (at, _))| struck(from, to, *at, 1.8).map(|(share, head)| (k, share, head)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub fn at(room: u8) -> Run {
        let room = room % COUNT as u8;
        Run { room, boards: vec![0; COURSES[usize::from(room)].boards.len()], ..Run::default() }
    }

    pub fn course(&self) -> &'static Course {
        &COURSES[usize::from(self.room) % COUNT]
    }

    pub fn scene(&self) -> &'static Scene {
        let scenes = self.course().scenes;
        &scenes[usize::from(self.scene).min(scenes.len() - 1)]
    }

    /// The last scene up to the one they are at that is as `test` has it, or the first.
    fn last(&self, test: fn(&Scene) -> bool) -> usize {
        let scenes = self.course().scenes;
        (0..=usize::from(self.scene).min(scenes.len() - 1)).rev().find(|&k| test(&scenes[k])).unwrap_or(0)
    }

    /// The scene to begin at once more: the one they are at, if it can be set out anew.
    fn from(&self) -> usize {
        self.last(|scene| scene.start().is_some())
    }

    pub fn kit(&self) -> &'static Kit {
        let course = self.course();
        let own = (self.last(|scene| scene.at.is_some())..=usize::from(self.scene)).rev().find_map(|k| course.scenes.get(k)?.kit.as_ref());
        own.unwrap_or(&course.kit)
    }

    /// Where a seat stands as the scene begins: the second beside the first.
    pub fn start(&self, seat: usize) -> (Vec2, f32) {
        let (at, heading) = self.course().scenes[self.from()].start().unwrap_or((self.course().page.starts[0].0, self.course().page.starts[0].1));
        (at + Vec2::from_angle(heading).perpendicular() * (seat as f32 * 1.1), heading)
    }

    pub fn check(&self) -> Result<(), String> {
        let scenes = self.course().scenes;
        if usize::from(self.scene) >= scenes.len() {
            return Err(format!("room {} has no scene {}", self.room, self.scene));
        }
        let lessons: Vec<_> = scenes.iter().map(|scene| scene.lesson).collect();
        self.lessons.check(&lessons)
    }

    /// The line of the step they are at, which step of the room it is, and how many there are.
    pub fn told(&self) -> (LessonStep<World>, usize, usize) {
        let scenes = self.course().scenes;
        let count = |scenes: &[Scene]| scenes.iter().map(|scene| scene.lesson.steps.len()).sum::<usize>();
        let scene = self.scene();
        let at = self.lessons.now(std::slice::from_ref(&scene.lesson)).map_or(if self.passed.is_some() { scene.lesson.steps.len() - 1 } else { 0 }, |now| now.index);
        (scene.lesson.steps[at], count(&scenes[..usize::from(self.scene)]) + at, count(scenes))
    }
}

/// What rooms were called until v0.3, and are now: a save has them by their names.
const CALLED: [(&str, &str); 10] = [
    ("HANDS", "TAKING OUT GUARDS"),
    ("A ROCK", "DISTRACTIONS"),
    ("BORROWED CLOTHES", "DISGUISES"),
    ("CAMERAS AND LAMPS", "CAMERAS AND LIGHTS"),
    ("BAD LUCK", "ACCIDENTS"),
    ("UNDER THE GUNS", "COVERING NOISE"),
    ("TWO NAMES", "TWO TARGETS"),
    ("ALIVE", "TAKEN ALIVE"),
    ("THOSE WHO COME", "TOUGH GUARDS"),
    ("POINT IT OUT", "MARKING TARGETS"),
];

/// The names of the rooms in `learnt`, for the save, and back.
pub fn names(learnt: u32) -> Vec<String> {
    COURSES.iter().enumerate().filter(|(k, _)| learnt >> k & 1 == 1).map(|(_, course)| course.page.name.to_string()).collect()
}

pub fn learnt(names: &[String]) -> u32 {
    let names: Vec<&str> = names.iter().map(|name| CALLED.iter().find(|(was, _)| was == name).map_or(name.as_str(), |(_, is)| is)).collect();
    COURSES.iter().enumerate().filter(|(_, course)| names.contains(&course.page.name)).fold(0, |all, (k, _)| all | 1 << k)
}

/// Each step of every room is something a run may come to.
pub fn goals(world: &World, goals: &mut Goals) {
    let none = Lessons::default();
    for (k, course) in COURSES.iter().enumerate() {
        let run = world.training.as_ref().filter(|run| usize::from(run.room) == k);
        for scene in course.scenes {
            run.map_or(&none, |run| &run.lessons).goals(std::slice::from_ref(&scene.lesson), goals);
        }
    }
}

/// What begins a room, and whatever else one says yes to: a click as well, since that is
/// what a hand on a mouse tries first.
fn begins(pressed: &Input) -> bool {
    pressed.a || pressed.start || pressed.held(FIRE)
}

impl World {
    /// The first screen: into the first training room, or to the contracts. True while
    /// it is up, and the book under it has nothing to do.
    pub(crate) fn step_welcome(&mut self, pressed: &[Input; SEATS], ready: &mut [bool; SEATS], events: &mut Vec<Event>) -> bool {
        let Some(at) = self.greets else {
            return false;
        };
        let hands = if self.mate.is_some() { 1 } else { SEATS };
        for seat in (0..hands).filter(|&seat| self.players[seat].is_some()) {
            let pressed = &pressed[seat];
            if pressed.up || pressed.down || pressed.wheel != 0 {
                self.greets = Some(1 - at.min(1));
                events.push(Event::Picks { by: seat as u8 });
                break;
            }
            // The button that opens training in the book does so here.
            let trains = pressed.held(USE);
            if trains || begins(pressed) {
                self.greets = None;
                if trains || at == 0 {
                    self.training = Some(Run::at(0));
                    self.turn_leaf();
                    // With a friend, once they have said so too.
                    *ready = [false; SEATS];
                    ready[seat] = true;
                    self.phase = Phase::Book { ready: *ready };
                    if self.all_ready(*ready) {
                        self.open_page();
                    }
                }
                events.push(Event::Opened { page: self.page });
                break;
            }
        }
        true
    }

    /// The list of rooms, while the book is open: `use` turns to it and back. True if the
    /// book is at it, and its pages have nothing to do.
    pub(crate) fn step_list(&mut self, pressed: &[Input; SEATS], ready: &mut [bool; SEATS], events: &mut Vec<Event>) -> bool {
        // Who comes along has no say in it.
        let hands = if self.mate.is_some() { 1 } else { SEATS };
        let here = |world: &World, seat: usize| seat < hands && world.players[seat].is_some();
        if (0..SEATS).any(|seat| here(self, seat) && pressed[seat].held(USE)) {
            self.training = match self.training {
                Some(_) => None,
                None => Some(Run::at(self.next_room(0))),
            };
            *ready = [false; SEATS];
            self.phase = Phase::Book { ready: *ready };
            self.turn_leaf();
            events.push(Event::Opened { page: self.page });
            return true;
        }
        let Some(room) = self.training.as_ref().map(|run| run.room) else {
            return false;
        };
        let by: i32 = (0..SEATS).filter(|&seat| here(self, seat))
            .map(|seat| {
                let pressed = &pressed[seat];
                i32::from(pressed.down || pressed.right) - i32::from(pressed.up || pressed.left) + pressed.wheel.signum()
            })
            .sum();
        if by != 0 {
            self.training = Some(Run::at((i32::from(room) + by.signum()).rem_euclid(COUNT as i32) as u8));
            *ready = [false; SEATS];
            self.turn_leaf();
            events.push(Event::Picks { by: 0 });
        }
        for seat in 0..SEATS {
            if self.players[seat].is_some() {
                ready[seat] ^= begins(&pressed[seat]);
            }
        }
        self.phase = Phase::Book { ready: *ready };
        if self.all_ready(*ready) {
            self.open_page();
            events.push(Event::Opened { page: self.page });
        }
        true
    }

    /// The first room from `room` on that has not been gone through, or `room` itself.
    fn next_room(&self, room: u8) -> u8 {
        (room..COUNT as u8).chain(0..room).find(|k| self.learnt >> k & 1 == 0).unwrap_or(room % COUNT as u8)
    }

    /// Goes into the room the list is at. Its first scene is set out once whoever comes
    /// along is there.
    pub(crate) fn open_room(&mut self) {
        let Some(run) = &self.training else {
            return;
        };
        self.training = Some(Run::at(run.room));
        self.phase = Phase::On;
        self.set_out();
        if let Some(run) = &mut self.training {
            run.laid = false;
        }
    }

    /// Back to the list.
    pub(crate) fn leave_room(&mut self) {
        let room = self.training.as_ref().map_or(0, |run| run.room);
        self.training = Some(Run::at(room));
        self.phase = Phase::Book { ready: [false; SEATS] };
        self.quits = 0;
        self.turn_leaf();
    }

    /// Everything as it is before anyone has been there, and the two at the scene's start.
    fn set_out(&mut self) {
        self.clear_place();
        self.people.clear();
        self.cases.clear();
        self.traces.clear();
        self.fires = vec![Default::default(); self.page().papers.len()];
        self.drill = Default::default();
        self.alarm = None;
        self.waves = 0;
        self.jam = 0;
        self.hears = None;
        self.leaving = 0;
        self.quits = 0;
        self.tally = Default::default();
        self.deeds = Default::default();
        self.mate = self.mate.take().map(|_| bot::Bot::new(1, bot::Style::Along));
        for seat in 0..SEATS {
            if self.players[seat].is_some() {
                self.players[seat] = Some(self.fresh(seat));
            }
        }
    }

    /// Begins the scene the run is at, from the last one that is set out anew where
    /// something went `wrong`.
    fn lay(&mut self, wrong: bool) {
        let Some(run) = &mut self.training else {
            return;
        };
        if wrong {
            run.scene = run.from() as u8;
        }
        let scenes = run.course().scenes;
        let ahead = &scenes[usize::from(run.scene)..];
        run.lessons.taken.retain(|taken| !ahead.iter().any(|scene| scene.lesson.name == taken.lesson));
        let scene = run.scene();
        (run.laid, run.since, run.again, run.passed) = (true, 0, None, None);
        (run.felled, run.heads) = (0, 0);
        run.anew = wrong || scene.at.is_some();
        if run.anew {
            run.boards.fill(0);
            self.set_out();
        }
        (scene.set)(self);
    }

    /// A press of `start` in a room, let go of soon: the scene is set out anew, whichever
    /// of the two it was. True if it was.
    pub(crate) fn step_again(&mut self, inputs: &[Input; SEATS], pressed: &[Input; SEATS], events: &mut Vec<Event>) -> bool {
        // Who comes along has no say in it.
        let hands = if self.mate.is_some() { 1 } else { SEATS };
        let Some(run) = &mut self.training else {
            return false;
        };
        let mut again = false;
        for seat in 0..hands {
            let held = run.taps[seat];
            run.taps[seat] = if !inputs[seat].start {
                again |= (1..TAP).contains(&held);
                0
            } else if held > 0 || pressed[seat].start {
                held.saturating_add(1)
            } else {
                0
            };
        }
        if !again || !run.laid || run.passed.is_some() {
            return false;
        }
        self.lay(true);
        events.push(Event::Restarted);
        true
    }

    /// A step of a room, once everything in it has moved.
    pub(crate) fn step_room(&mut self, escaped: bool, events: &mut Vec<Event>) {
        self.bags_away(events);
        self.bring_in(events);
        let alone = self.players[1].is_none();
        let Some(run) = &mut self.training else {
            return;
        };
        run.since = run.since.saturating_add(1);
        for lies in &mut run.boards {
            *lies = lies.saturating_sub(1);
        }
        if !run.laid {
            if !(run.course().with && alone && run.since < WAITS) {
                self.lay(false);
            }
            return;
        }
        let scene = run.scene();
        if let Some(passed) = &mut run.passed {
            *passed += 1;
            if *passed < PASSED {
                return;
            }
            run.scene += 1;
            if usize::from(run.scene) < run.course().scenes.len() {
                return self.lay(false);
            }
            run.scene -= 1;
            let room = run.room;
            self.learnt |= 1 << room;
            self.phase = Phase::Over { why: None, pay: 0, new: 0, since: 0 };
            events.push(Event::Learnt { room });
            return;
        }
        if let Some(again) = &mut run.again {
            again.left = again.left.saturating_sub(1);
            if again.left == 0 {
                self.lay(true);
            }
            return;
        }
        (scene.each)(self);
        let mut run = self.training.take().unwrap_or_default();
        // The tests read the room, so it is in place while they do.
        self.training = Some(Run { lessons: Lessons::default(), ..run.clone() });
        let lesson = std::slice::from_ref(&scene.lesson);
        let before = run.lessons.now(lesson).map_or(0, |now| now.index);
        run.lessons.step(lesson, self);
        if run.lessons.finished(&scene.lesson) {
            run.passed = Some(0);
            events.push(Event::Passed);
        } else if let Some(why) = (scene.fails)(self).or_else(|| self.goes_wrong(escaped)) {
            run.again = Some(Again { why: why.to_string(), left: AGAIN });
            events.push(Event::Again);
        } else if run.lessons.now(lesson).is_some_and(|now| now.index > before) {
            events.push(Event::Passed);
        }
        self.training = Some(run);
    }

    /// What is wrong in any room.
    fn goes_wrong(&self, escaped: bool) -> Option<&'static str> {
        let quiet = self.page().way == crate::pages::Way::Quiet;
        if self.players.iter().flatten().any(|player| player.lost) || self.left().all(|(_, player)| !player.is_up()) {
            Some("You went down.")
        } else if quiet && self.alarm.is_some() {
            Some("A guard called for help.")
        } else if escaped {
            Some("The target got away.")
        } else if self.page().alive && self.people.first().is_some_and(|name| name.kind == Kind::Mark && name.is_dead()) {
            Some("She has to stay alive.")
        } else {
            None
        }
    }

    /// The sheet at the end of a room: on to the next, the same again, or the list.
    pub(crate) fn step_learnt(&mut self, pressed: &[Input; SEATS], events: &mut Vec<Event>) {
        let (Phase::Over { since, .. }, Some(room)) = (&mut self.phase, self.training.as_ref().map(|run| run.room)) else {
            return;
        };
        *since += 1;
        if *since < READ {
            return;
        }
        let any = |test: &dyn Fn(&Input) -> bool| pressed.iter().any(test);
        if any(&|pressed| pressed.held(RELOAD)) {
            self.open_room();
        } else if any(&begins) && usize::from(room) + 1 < COUNT {
            self.training = Some(Run::at(room + 1));
            self.open_room();
        } else if any(&|pressed| pressed.held(USE) || begins(pressed)) {
            return self.leave_room();
        } else {
            return;
        }
        events.push(Event::Opened { page: self.page });
    }

    /// A shot of one of the two knocks a board over.
    pub(crate) fn hit_board(&mut self, by: u8, k: usize, head: bool, events: &mut Vec<Event>) {
        let Some(run) = &mut self.training else {
            return;
        };
        let at = run.course().boards[k].0;
        run.boards[k] = LIES;
        run.felled += 1;
        run.heads += u16::from(head);
        if let Some(player) = self.players.get_mut(usize::from(by)).and_then(Option::as_mut) {
            player.feels(if head { Felt::Head } else { Felt::Hit });
        }
        events.push(Event::Board { by, x: at.x, y: at.y });
    }

    /// Where the step they are at points.
    pub fn points(&self) -> Option<Vec3> {
        let run = self.training.as_ref().filter(|run| run.laid && run.passed.is_none() && run.again.is_none())?;
        let scene = run.scene();
        let now = run.lessons.now(std::slice::from_ref(&scene.lesson))?;
        scene.points.get(now.index).and_then(|point| point(self))
    }

    /// Puts the one numbered `k` of the page's people where they begin, for a scene.
    pub(crate) fn puts(&mut self, k: usize) -> &mut Person {
        let role = &self.page().roles[k];
        self.people.push(Person::new(role, k as u8));
        self.people.last_mut().expect("one was just put there")
    }

    /// The players who are there.
    pub(crate) fn both(&mut self) -> impl Iterator<Item = &mut Player> {
        self.players.iter_mut().flatten()
    }
}

/// Whether anyone is at `at`, or as good as.
pub(crate) fn there(world: &World, at: Vec2, near: f32) -> bool {
    world.left().any(|(_, player)| player.is_up() && player.pos.distance(at) < near)
}

/// How sure of either of the two the surest there is.
pub(crate) fn surest(world: &World) -> f32 {
    world.people.iter().filter(|person| person.kind.is_armed() && person.is_up()).flat_map(|person| person.notice).fold(0.0, f32::max)
}

/// Someone who should have seen nothing has.
pub(crate) fn seen(world: &World) -> Option<&'static str> {
    let sure = |person: &Person| person.is_up() && (person.kind.is_armed() && matches!(person.mind, Mind::Fight { .. }) || person.kind == Kind::Mark && matches!(person.mind, Mind::Flee { .. } | Mind::Cower));
    world.people.iter().any(sure).then_some("They caught you.")
}

/// The boards of a room: a flat shape of a person on a foot, upright or down.
pub fn draw_boards(d: &mut DrawList, world: &World) {
    let Some(run) = &world.training else {
        return;
    };
    for (k, (at, faces)) in run.course().boards.iter().enumerate() {
        let lies = run.boards.get(k).copied().unwrap_or(0);
        // Down at once, and up again over its last quarter of a second.
        let down = if lies > LIES - 8 { (LIES - lies) as f32 / 8.0 } else { (lies as f32 / 15.0).min(1.0) };
        let turn = Turn3::about_z(*faces) * Turn3::about(vec3(0.0, 1.0, 0.0), -down * 1.45);
        let mut part = |up: f32, out: f32, wide: f32, tall: f32, thick: f32, color: u32| {
            let on = at.at_height(0.06) * M + turn.apply(vec3(out, 0.0, up) * M);
            d.block(on, vec3(thick, wide, tall) * M, Color::hex(color)).orient(turn).tag("board", k as u32);
        };
        part(0.36, 0.0, 0.1, 0.72, 0.05, 0x6a_4a_30);
        part(1.02, 0.0, 0.5, 0.86, 0.06, 0xd8_b0_70);
        part(1.61, 0.0, 0.3, 0.32, 0.06, 0xd8_b0_70);
        part(1.08, 0.035, 0.26, 0.26, 0.02, 0xc0_40_30);
        part(1.61, 0.035, 0.16, 0.16, 0.02, 0xc0_40_30);
        d.block(at.at_height(0.04) * M, vec3(0.5, 0.6, 0.08) * M, Color::hex(0x4a_40_38)).turn(*faces);
    }
}
