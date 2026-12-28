//! Hands made of code for either of the two: they read the world and press what a
//! person would, so a test can fill a page from its first step to its pay. They
//! turn no faster than a hand does, take a moment to see who is there and do not
//! aim true, so what they show of the balance holds for people as well.

mod opera;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::gear::{Gear, Kit, thrown};
use crate::mate::{Order, Reply};
use crate::minds::{HEEDS, unit};
use crate::pages::{Odds, Way};
use crate::climbs::Grasp;
use crate::people::{Kind, Mind, Person, shows, wrapped};
use crate::place::{Ground, Room, Stand};
use crate::traps::Lamp;
use crate::player::{Player, Task};
use crate::{AIM, CROUCH, Case, DRAW, FIRE, GEAR, POINT, Phase, RELOAD, RUN, SLOTS, SWAP, USE, World, within};

/// The most the view turns in a step, in counts of the mouse.
const TURN: f32 = 30.0;
/// Steps from someone coming in sight to the first shot at them.
const REACTS: u32 = 16;

/// By the glass at the gallery's bar.
const BAR: Vec2 = vec2(36.45, 14.2);

/// Where the work of a place's pages is done.
pub(crate) struct Post {
    /// The locked door by the room where the mark is alone: its name, where one stands
    /// to pick it, where it is and the way to face there. Then where the other of the
    /// two waits, and the way a lure goes from there.
    private: &'static str,
    by: Vec2,
    door: Vec2,
    faces: f32,
    watch: Vec2,
    lure: f32,
    /// East of here they leave by where the other waited.
    past: Option<f32>,
    /// The way in of a loud page, the same three, where one stands off it while the
    /// other works and while a charge is set, and out of the way of one on the safe.
    pub(crate) dock: &'static str,
    dock_by: Vec2,
    dock_at: Vec2,
    off: [Vec2; 2],
    back: [Vec2; 2],
    /// Where the two hold the safe, and what each watches: who keeps the drill going
    /// first.
    hold: [(Vec2, Vec2); 2],
    pub(crate) out: Vec2,
}

const HALDEN: Post = Post {
    private: "private",
    by: vec2(17.2, 16.1),
    door: vec2(17.2, 15.0),
    faces: 1.6,
    watch: vec2(17.2, 22.6),
    lure: 2.2,
    past: None,
    dock: "dock",
    dock_by: vec2(53.0, 11.9),
    dock_at: vec2(52.0, 11.9),
    off: [vec2(54.4, 13.4), vec2(54.6, 18.0)],
    back: [vec2(54.3, 21.6), vec2(47.4, 13.8)],
    hold: [(vec2(51.0, 11.2), vec2(53.0, 12.4)), (vec2(48.2, 11.2), vec2(45.5, 13.0))],
    out: vec2(54.0, 23.0),
};

const PIER: Post = Post {
    private: "private",
    by: vec2(28.6, 21.1),
    door: vec2(28.6, 20.0),
    faces: -1.6,
    watch: vec2(22.6, 24.6),
    lure: 2.6,
    past: Some(23.4),
    dock: "gate",
    dock_by: vec2(35.0, 4.8),
    dock_at: vec2(36.0, 4.8),
    off: [vec2(33.4, 7.4), vec2(29.6, 5.0)],
    back: [vec2(28.0, 6.0), vec2(56.0, 12.4)],
    hold: [(vec2(60.6, 6.8), vec2(58.0, 14.0)), (vec2(57.0, 9.2), vec2(50.0, 10.0))],
    out: vec2(59.6, 34.0),
};

const LODGE: Post = Post {
    private: "private",
    by: vec2(41.6, 20.9),
    door: vec2(41.6, 22.0),
    faces: -1.6,
    watch: vec2(40.2, 16.9),
    lure: 3.1,
    past: None,
    dock: "lift",
    dock_by: vec2(54.8, 23.0),
    dock_at: vec2(54.8, 22.0),
    off: [vec2(52.6, 26.6), vec2(55.0, 28.6)],
    back: [vec2(53.0, 28.4), vec2(52.2, 16.6)],
    hold: [(vec2(56.8, 15.4), vec2(54.8, 22.0)), (vec2(55.0, 16.4), vec2(50.0, 16.7))],
    out: vec2(52.6, 7.4),
};

/// The same place when the work is in the house: its front door is not locked.
const HOUSE: Post = Post { dock: "front", out: vec2(10.6, 38.0), ..LODGE };

/// The opera house, by its stage door's side and the strongroom.
const OPERA: Post = Post {
    private: "manager",
    dock: "dock",
    dock_by: vec2(33.5, 9.1),
    dock_at: vec2(33.5, 10.0),
    off: [vec2(37.0, 6.0), vec2(28.0, 7.4)],
    back: [vec2(28.4, 7.0), vec2(20.8, 28.8)],
    hold: [(vec2(17.6, 27.8), vec2(22.0, 24.6)), (vec2(18.0, 31.2), vec2(22.0, 35.6))],
    out: vec2(69.4, 56.0),
    ..LODGE
};

/// In a training room there is no such work.
const SCHOOL: Post = Post { dock: "", out: vec2(8.0, 8.0), ..LODGE };

pub(crate) fn post(world: &World) -> &'static Post {
    if !world.page().papers.is_empty() {
        return &HOUSE;
    }
    match world.page().ground {
        Ground::Halden => &HALDEN,
        Ground::Pier => &PIER,
        Ground::Lodge => &LODGE,
        Ground::Opera => &OPERA,
        Ground::Room(_) => &SCHOOL,
    }
}

/// How a bot goes about a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// As the page asks.
    Asked,
    /// Shooting whoever there is, whatever the page asks.
    Wild,
    /// By what hangs over his head, or by the place's other way: a glass at the bar, or
    /// the edge of the quay. A name dead of bad luck.
    Lamp,
    Poison,
    /// Not there: the other plays alone.
    Away,
    /// Beside a player, as `mate` has it.
    Along,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bot {
    pub(crate) seat: usize,
    style: Style,
    way: Vec<Vec2>,
    to: Vec3,
    /// What they climb on the way there, and whether up.
    line: Option<(u8, bool)>,
    /// Steps since the way was looked for, and where they stood a moment ago.
    since: u32,
    was: Vec2,
    stuck: u32,
    /// Who they are shooting at, and for how many steps they have seen them.
    pub(crate) target: Option<usize>,
    pub(crate) seen: u32,
    tossed: u32,
    /// Whether they have been at the box of the house's power.
    cut: bool,
    /// What the player asked of one who comes along, how long ago, and what was said to it.
    pub order: Option<Order>,
    pub(crate) asked: u32,
    pub(crate) said: Option<(Reply, u8)>,
    /// Steps since there was anyone to fight.
    pub(crate) calm: u32,
    /// Where they take whom they drag: nothing found yet, or nowhere to be reached.
    pub(crate) bin: Option<Option<Vec3>>,
    /// The open window they mean to go through to get to the player.
    pub(crate) sill: Option<u8>,
}

impl Bot {
    pub fn new(seat: usize, style: Style) -> Bot {
        Bot {
            seat,
            style,
            way: Vec::new(),
            to: Vec3::ZERO,
            line: None,
            since: 0,
            was: Vec2::ZERO,
            stuck: 0,
            target: None,
            seen: 0,
            tossed: 0,
            cut: false,
            order: None,
            asked: 0,
            said: None,
            calm: 9999,
            bin: None,
            sill: None,
        }
    }

    /// What they hold in the step after `world`.
    pub fn input(&mut self, world: &World) -> Input {
        if self.style == Style::Away {
            return Input::AWAY;
        }
        let press_a = Input { a: !world.prev_inputs[self.seat].a, ..Input::NONE };
        if world.player(self.seat).is_none() {
            // The first thing they press brings them in.
            return press_a;
        }
        match world.phase {
            Phase::Book { ready } => return if ready[self.seat] { Input::NONE } else { press_a },
            Phase::Over { .. } => return Input::NONE,
            Phase::On => {}
        }
        let Some(player) = world.player(self.seat).filter(|player| player.is_up()) else {
            // On their knees they still shoot.
            let Some(player) = world.player(self.seat).filter(|player| player.fights_on()) else {
                return Input::NONE;
            };
            let foe = self.foe(world, player).filter(|&k| self.style != Style::Along || Self::is_fair(world, k));
            self.seen = if foe.is_some() && foe == self.target { self.seen + 1 } else { 0 };
            self.target = foe;
            let input = foe.map_or(Input::NONE, |foe| self.shoot(world, player, foe));
            return Input { left: false, right: false, up: false, down: false, ..input };
        };
        self.stuck = if player.pos.distance(self.was) < 0.004 { self.stuck + 1 } else { 0 };
        self.was = player.pos;
        self.since += 1;
        self.tossed += 1;
        match (self.style, world.page().way) {
            (Style::Along, _) => self.along(world, player),
            (Style::Asked | Style::Lamp | Style::Poison, Way::Quiet) => self.quiet(world, player),
            _ => self.loud(world, player),
        }
    }

    /// Presses `act` anew: held one step in two.
    pub fn tap(&self, world: &World, input: Input, act: Act) -> Input {
        if world.prev_inputs[self.seat].held(act) { input } else { input.holding(act) }
    }

    /// Turns the view to `heading` and `tilt`.
    pub fn turn(world: &World, player: &Player, heading: f32, tilt: f32) -> Input {
        let speed = world.tuning.look_speed * (1.0 - 0.45 * player.aim);
        let counts = |by: f32| (by / speed).clamp(-TURN, TURN) as i16;
        let look = (counts(wrapped(heading - player.heading)), counts(player.tilt - tilt));
        Input { look, ..Input::NONE }
    }

    /// Walks to `to`, looking where they go.
    pub fn walk(&mut self, world: &World, player: &Player, to: impl Stand, run: bool) -> Input {
        let to = to.feet();
        if let Some(input) = self.climbs(world, player, to) {
            return input;
        }
        if player.at().far(to) < 0.35 {
            return Input::NONE;
        }
        if self.way.is_empty() || self.to.far(to) > 0.8 || self.stuck > 40 || self.since > 240 {
            // A guest keeps to where guests may be, but for where they are and go to.
            let ground = world.ground();
            let own = [ground.room(player.at()), ground.room(to)];
            let shuns: Vec<Room> = if world.page().way == Way::Quiet && !player.wanted && world.alarm.is_none() && player.wears.is_none() {
                ground.rooms().map(|(room, _)| room).chain(ground.spots.over.iter().map(|(room, ..)| *room)).filter(|room| !room.is_public() && !own.contains(room)).collect()
            } else {
                Vec::new()
            };
            self.way = ground.way_round(player.at(), to, Some(&world.leaves), &shuns);
            self.to = to;
            self.since = 0;
            self.stuck = 0;
        }
        self.along_way(world, player, run)
    }

    /// Along the way they have found.
    fn along_way(&mut self, world: &World, player: &Player, run: bool) -> Input {
        while self.way.first().is_some_and(|next| next.distance(player.pos) < 0.3) {
            self.way.remove(0);
        }
        let Some(&next) = self.way.first() else {
            return Input::NONE;
        };
        let heading = (next - player.pos).angle();
        let input = Self::turn(world, player, heading, -0.05);
        let off = wrapped(heading - player.heading).abs();
        let input = Input { up: off < 0.7, ..input };
        if run && off < 0.4 { input.holding(RUN) } else { input }
    }

    /// Up or down what they hold on to, or to the next thing there is to climb where no
    /// stair leads to `to`. None while their feet will do.
    fn climbs(&mut self, world: &World, player: &Player, to: Vec3) -> Option<Input> {
        let ground = world.ground();
        if player.climb.is_some() || !player.is_standing() {
            return Some(Input::NONE);
        }
        if let Some(grip) = player.grip {
            let up = self.line.filter(|(line, _)| *line == grip.line).map_or(to.z > player.z + 0.5, |(_, up)| up);
            return Some(Input { up, down: !up, ..Input::NONE });
        }
        if ground.lines.is_empty() || (to.z - player.z).abs() < 0.8 && to.z < 1.0 && self.line.is_none() {
            return None;
        }
        if world.tick.is_multiple_of(30) || self.to.far(to) > 0.8 {
            let light = !world.is_laden(self.seat);
            self.line = ground.next_line(player.at(), to, light);
        }
        let Some((k, up)) = self.line else {
            let stays = self.style == Style::Along && to.z > player.z - 0.8;
            if player.z < 0.8 || stays || ground.part(player.at()) == ground.part(to) {
                return None;
            }
            // On top of something with no way off it but over its edge.
            let faces = Self::turn(world, player, (to.ground() - player.pos).angle(), 0.0);
            let off = matches!(world.task(self.seat), Some(Task::Lower | Task::Vault));
            return Some(if off && !player.spent { faces.holding(USE) } else { Input { up: true, ..faces } });
        };
        let line = &ground.lines[usize::from(k)];
        let (Some(foot), Some(head)) = (line.foot, line.head) else {
            return None;
        };
        let by = if up { foot } else { head };
        self.to = to;
        if player.at().far(by) > 0.4 {
            // On foot to where it begins.
            if self.way.is_empty() || self.way.last().is_none_or(|last| last.distance(by.ground()) > 0.6) || self.stuck > 40 {
                self.way = ground.way_round(player.at(), by, Some(&world.leaves), &[]);
                self.stuck = 0;
            }
            return Some(self.along_way(world, player, false));
        }
        self.way.clear();
        let faces = Self::turn(world, player, (line.from.ground() - player.pos).angle(), 0.0);
        let ours = |task: Task| task == Task::Grasp { line: k };
        if world.task(self.seat).is_some_and(ours) && !player.spent {
            return Some(Input::NONE.holding(USE));
        }
        Some(if player.crouched { self.tap(world, faces, CROUCH) } else { faces })
    }

    /// Goes to `at` and holds `use` there for `task`, facing `face`.
    pub fn work(&mut self, world: &World, player: &Player, at: impl Stand, face: impl Stand, wanted: impl Fn(Task) -> bool) -> Input {
        let (at, face) = (at.feet(), face.feet().ground());
        let ours = player.doing.is_some_and(|doing| wanted(doing.task)) || world.task(self.seat).is_some_and(&wanted);
        if ours && !player.spent {
            return Input::NONE.holding(USE);
        }
        if player.at().far(at) > 0.45 {
            return self.walk(world, player, at, false);
        }
        Self::turn(world, player, (face - player.pos).angle(), -0.05)
    }

    /// Uses the gear at `k` of the belt; what is thrown goes to `at`.
    pub fn use_gear(&mut self, world: &World, player: &Player, k: usize, at: Option<Vec3>) -> Input {
        if usize::from(player.pick) != k {
            return self.tap(world, Input::NONE, SLOTS[2 + k]);
        }
        if !player.belt[k].gear.is_thrown() {
            return self.tap(world, Input::NONE, GEAR);
        }
        let (to, up) = at.map_or((Vec2::ZERO, 0.0), |at| (at.ground() - player.pos, at.z - player.z));
        let (heading, tilt) = (if to.length() > 0.3 { to.angle() } else { player.heading }, throw_tilt(to.length(), up));
        let off = wrapped(heading - player.heading).abs() + (tilt - player.tilt).abs();
        let input = Self::turn(world, player, heading, tilt);
        // Held while they turn to it, and let go of once it is there.
        if off < 0.08 && player.wind > 8 {
            self.tossed = 0;
            input
        } else {
            input.holding(GEAR)
        }
    }

    /// The gear that would get them out of what they are in, if they have it.
    pub(crate) fn in_need(&mut self, world: &World, player: &Player, foe: Option<usize>) -> Option<Input> {
        let lure = matches!(player.belt[usize::from(player.pick)].gear, Gear::Rock | Gear::Ringer);
        if player.wind > 0 && !lure {
            let at = foe.map(|foe| world.people[foe].at());
            let gear = player.belt[usize::from(player.pick)].gear;
            return Some(self.use_gear(world, player, usize::from(player.pick), if gear == Gear::Smoke { None } else { at }));
        }
        if player.mend > 0 {
            return Some(Input { down: true, ..Input::NONE });
        }
        let k = world.suggests(self.seat)?;
        let at = foe.map(|foe| world.people[foe].at());
        match player.belt[k].gear {
            Gear::Medkit | Gear::Rounds | Gear::Jammer => Some(self.use_gear(world, player, k, None)),
            Gear::Flash if self.tossed > 240 && at.is_some_and(|at| (4.0..11.0).contains(&at.far(player.at()))) => {
                Some(self.use_gear(world, player, k, at))
            }
            // Between them and one who is down.
            Gear::Smoke if self.tossed > 240 => Some(self.use_gear(world, player, k, None)),
            _ => None,
        }
    }

    fn mark(world: &World) -> Option<&Person> {
        world.people.first().filter(|person| person.is_up())
    }

    /// In, by one after the other, the name alone in his office, and out again.
    fn quiet(&mut self, world: &World, player: &Player) -> Input {
        let at = post(world);
        let ground = world.ground();
        // A guard who has made sure of them is stopped before he has called.
        let caller = world.people.iter().position(|person| {
            person.is_up() && person.drowsy.is_none() && (person.calling.is_some() || matches!(person.mind, Mind::Fight { .. }))
                && person.at().far(player.at()) < 20.0
                && ground.sees(player.eye(), person.chest(), &world.leaves)
        });
        self.seen = if caller.is_some() && caller == self.target { self.seen + 1 } else { 0 };
        self.target = caller;
        if let Some(input) = self.in_need(world, player, caller) {
            return input;
        }
        if let Some(caller) = caller
            && player.doing.is_none()
        {
            return self.shoot(world, player, caller);
        }
        if player.drawn {
            return self.tap(world, Input::NONE, DRAW);
        }
        if world.page().twins.is_some() {
            return self.both(world, player);
        }
        if world.page().alive {
            return self.bring(world, player);
        }
        if let Some(asleep) = world.people.first().filter(|person| person.sleeps() && !world.tally.mark && !person.hidden) {
            return self.work(world, player, asleep.at(), asleep.at(), |task| matches!(task, Task::Finish { .. }));
        }
        if world.page().ground == Ground::Opera {
            return self.at_the_opera(world, player);
        }
        let Some(vale) = Self::mark(world) else {
            if world.page().ground == Ground::Pier && player.pos.x > 36.2 {
                // Behind the boxes, not by those who stand about under the crane.
                let by = match (player.pos.x, player.pos.y) {
                    (x, y) if x > 52.0 && y > 28.6 => vec2(54.2, 27.9),
                    (x, _) if x > 45.6 => vec2(45.2, 28.6),
                    (x, _) if x > 38.2 => vec2(37.6, 30.6),
                    _ => vec2(34.0, 34.0),
                };
                return self.walk(world, player, by, world.alarm.is_some());
            }
            // Out as they came, at a guest's pace, unless it has gone wrong.
            if ground.room(player.at()) == ground.spots.alone[0].room {
                return self.walk(world, player, at.by, false);
            }
            // Not back through his room, though it is the shorter way.
            if at.past.is_some_and(|x| player.pos.x > x) {
                return self.walk(world, player, at.watch, false);
            }
            return self.walk(world, player, world.page().exit.center(), world.alarm.is_some());
        };
        if matches!(self.style, Style::Lamp | Style::Poison) {
            return match (self.seat, world.page().ground) {
                (1, Ground::Halden) => self.by_bad_luck(world, player, vale),
                (1, Ground::Pier) => self.at_the_sea(world, player, vale),
                (_, Ground::Halden) => self.beside(world, player),
                (1, Ground::Lodge) => self.at_the_ledge(world, player, vale),
                (_, Ground::Pier | Ground::Lodge | Ground::Opera | Ground::Room(_)) => self.walk(world, player, at.watch, false),
            };
        }
        let door = &world.leaves[ground.door(at.private)];
        let alone = ground.room(vale.at()) == ground.spots.alone[0].room && vale.wait > 0 && vale.way.is_empty()
            && !world.people.iter().any(|person| person.kind.is_armed() && person.is_up() && ground.room(person.at()) == ground.spots.alone[0].room);
        // Whoever could see a hand at the private door.
        let near = world.player(1).filter(|_| self.seat == 0 && world.mate.is_none()).map_or(player.pos, |sable| sable.pos);
        let spot = if near.distance(at.by) < 1.8 { near } else { at.by };
        let looks = |person: &Person| {
            person.is_up() && shows(ground, &world.leaves, person.eye(), spot, 1.7)
                && person.pos.distance(spot) < if person.kind.is_armed() { 22.0 } else { HEEDS }
                && wrapped((spot - person.pos).angle() - person.heading).abs() < 1.7
        };
        let watched = world.people.iter().any(|person| looks(person) && !(alone && person.kind == Kind::Mark));
        if self.seat == 0 && hands(world) == 2 {
            // Wren looks at the pictures, and draws off a guard who stands about.
            let guard = world.people.iter().find(|person| person.kind == Kind::Guard && person.mind == Mind::Calm && looks(person));
            // A phone that rings holds him longer than a rock.
            let rings = player.belt.iter().position(|pouch| pouch.gear == Gear::Ringer && pouch.left > 0);
            let lure = rings.or(if player.belt[0].left > 0 { Some(0) } else { None });
            let ready = (alone || door.locked) && player.pos.distance(at.watch) < 0.5 && self.tossed > 600 && guard.is_some();
            if let Some(k) = lure.filter(|_| ready || player.wind > 0) {
                if usize::from(player.pick) != k {
                    return self.tap(world, Input::NONE, SLOTS[2 + k]);
                }
                let heading = at.lure;
                if wrapped(heading - player.heading).abs() < 0.1 {
                    self.tossed = 0;
                    return self.tap(world, Input::NONE, GEAR);
                }
                return Self::turn(world, player, heading, 0.1);
            }
            return self.walk(world, player, at.watch, false);
        }
        if door.locked {
            if watched && player.pos.distance(at.by) < 1.8 {
                return Self::turn(world, player, at.faces, 0.0);
            }
            return self.work(world, player, at.by, at.door, |task| matches!(task, Task::Pick { .. }));
        }
        let inside = ground.room(player.at()) == ground.spots.alone[0].room;
        if inside || alone && !watched {
            let behind = vale.at() - (Vec2::from_angle(vale.heading) * 0.9).at_height(0.0);
            return self.work(world, player, behind, vale.at(), |task| matches!(task, Task::Subdue { .. }));
        }
        if player.pos.distance(at.by) > 0.5 {
            return self.walk(world, player, at.by, false);
        }
        Self::turn(world, player, at.faces, 0.0)
    }

    /// One name, alive: a hand on her where she is let alone, and down the west side to
    /// the car, while the other sees to the guard who walks there.
    fn bring(&mut self, world: &World, player: &Player) -> Input {
        let (ground, mark, exit) = (world.ground(), &world.people[0], world.page().exit.center());
        if world.tally.mark {
            return self.walk(world, player, exit, world.alarm.is_some());
        }
        let takes = self.seat == 1 || hands(world) == 1;
        if player.dragging == Some(0) {
            // Past each window, and round the corner, only while no one looks that way.
            let seen = |spot: Vec2| {
                world.people.iter().any(|person| {
                    person.is_up() && person.pos.distance(spot) < if person.kind.is_armed() { 24.0 } else { 14.0 }
                        && wrapped((spot - person.pos).angle() - person.heading).abs() < 1.5
                        && shows(ground, &world.leaves, person.eye(), spot, 1.5)
                })
            };
            let waits = [33.0, 28.0, 19.6, 13.4].iter().any(|&stop| {
                (stop - 0.4..stop + 0.6).contains(&player.pos.y) && [2.0, 4.0, 6.0, 8.0].iter().any(|ahead| seen(vec2(2.0, stop - ahead)))
            });
            if waits && player.pos.x < 5.0 {
                return Input::NONE;
            }
            return self.walk(world, player, exit, false);
        }
        // First whoever walks the west side, from behind where he stops, and into the bin.
        let bin = ground.spots.bins[1].at;
        if player.dragging.is_some() {
            return self.work(world, player, bin, bin, |task| matches!(task, Task::Hide { .. }));
        }
        let walks = &world.people[1];
        if (self.seat == 0 || hands(world) == 1) && !walks.hidden && world.alarm.is_none() && mark.is_up() {
            if walks.is_down() {
                return self.work(world, player, walks.at(), walks.at(), |task| task == Task::Grab { person: 1 });
            }
            if walks.is_unaware() && walks.way.is_empty() && walks.pos.x < 4.0 && walks.wait > 90 || player.doing.is_some() {
                let behind = walks.at() - (Vec2::from_angle(walks.heading) * 0.9).at_height(0.0);
                return self.work(world, player, behind, walks.at(), |task| matches!(task, Task::Subdue { .. }));
            }
            return self.walk(world, player, vec2(5.6, 8.6), false);
        }
        if mark.sleeps() && mark.dragged.is_none() && takes {
            return self.work(world, player, mark.at(), mark.at(), |task| task == Task::Grab { person: 0 });
        }
        let rail = ground.spots.edge.unwrap_or(mark.pos);
        if takes {
            if mark.is_up() && mark.pos.distance(rail) < 0.8 && mark.way.is_empty() {
                let behind = mark.at() - (Vec2::from_angle(mark.heading) * 0.9).at_height(0.0);
                return self.work(world, player, behind, mark.at(), |task| matches!(task, Task::Subdue { .. }));
            }
            return self.walk(world, player, vec2(1.4, 31.4), false);
        }
        self.walk(world, player, vec2(6.4, 9.6), false)
    }

    /// Two names, one to each of the two, and a hand on both at one time.
    fn both(&mut self, world: &World, player: &Player) -> Input {
        let alone = hands(world) == 1;
        let ground = world.ground();
        // What each has to do: their own name, or whoever is left.
        let of = |seat: usize| {
            let own = world.marks_left().find(|(k, _)| *k == seat);
            if alone { own.or_else(|| world.marks_left().next()) } else { own }
        };
        // Whoever lies there goes into the nearest bin.
        let bin = |at: Vec2| {
            let bins = ground.spots.bins.iter().map(|bin| bin.at);
            bins.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))).unwrap_or(at)
        };
        if player.dragging.is_some() {
            let bin = bin(player.pos);
            return self.work(world, player, bin, bin, |task| matches!(task, Task::Hide { .. }));
        }
        let lies = world.people.iter().take(2).find(|person| {
            person.is_dead() && !person.hidden && !person.found && !person.mishap && person.dragged.is_none() && person.at().far(player.at()) < 6.0
        });
        if let Some(lies) = lies.filter(|_| world.alarm.is_none()) {
            return self.work(world, player, lies.at(), lies.at(), |task| matches!(task, Task::Grab { .. }));
        }
        let Some((k, mark)) = of(self.seat) else {
            return self.walk(world, player, world.page().exit.center(), world.alarm.is_some());
        };
        if mark.sleeps() {
            return self.work(world, player, mark.at(), mark.at(), |task| matches!(task, Task::Finish { .. }));
        }
        let spot = world.page().roles[k].round[2].at;
        let there = |mark: &Person| is_there(world, mark);
        let other = if alone { None } else { of(1 - self.seat) };
        let far = player.at().far(mark.at()) > 16.0;
        if far || !there(mark) || other.is_some_and(|(_, other)| !there(other)) {
            // Not gone while a hand could be on him, but back once he goes on.
            return self.walk(world, player, WAITS[k], false);
        }
        let behind = mark.at() - (Vec2::from_angle(mark.heading) * 0.95).at_height(0.0);
        debug_assert!(spot.distance(mark.pos) < 1.0);
        if player.at().far(behind) > 0.5 {
            return self.walk(world, player, behind, false);
        }
        // Both hands at once.
        let ready = other.is_none_or(|(_, other)| {
            let behind = other.at() - (Vec2::from_angle(other.heading) * 0.95).at_height(0.0);
            world.player(1 - self.seat).is_some_and(|them| them.at().far(behind) < 0.7)
        });
        if ready || player.doing.is_some() {
            return self.work(world, player, behind, mark.at(), |task| matches!(task, Task::Subdue { .. }));
        }
        Self::turn(world, player, mark.heading, 0.0)
    }

    /// The other's part of it: a rock behind the man at the bar as the poison goes in.
    fn beside(&mut self, world: &World, player: &Player) -> Input {
        let post = if self.style == Style::Lamp { HALDEN.watch } else { vec2(31.6, 14.4) };
        let ready = world.player(1).is_some_and(|sable| sable.poison && sable.pos.distance(BAR) < 0.5);
        let far = Self::mark(world).is_some_and(|vale| vale.pos.distance(BAR) > 7.0);
        if (ready && far && self.tossed > 420 || player.wind > 0) && player.belt[0].left > 0 {
            return self.use_gear(world, player, 0, Some(vec3(38.6, 18.8, 0.0)));
        }
        // Out of rocks: those thrown lie where they fell.
        let lies = world.things.iter().find(|thing| thing.gear == Gear::Rock && thing.still.is_some());
        if let Some(lies) = lies.filter(|_| player.belt[0].left == 0 && ready) {
            return self.walk(world, player, lies.at.ground(), false);
        }
        if player.pos.distance(post) > 0.5 { self.walk(world, player, post, false) } else { Self::turn(world, player, 1.2, 0.0) }
    }

    /// At the end of the quay when he comes to look at the sea, or at the crane when he
    /// comes to look at his cargo.
    fn at_the_sea(&mut self, world: &World, player: &Player, mark: &Person) -> Input {
        let ground = world.ground();
        if self.style == Style::Poison {
            let rail = ground.spots.edge.unwrap_or(mark.pos);
            if mark.pos.distance(rail) < 0.8 && mark.way.is_empty() {
                let behind = mark.at() - (Vec2::from_angle(mark.heading) * 0.9).at_height(0.0);
                return self.work(world, player, behind, mark.at(), |task| matches!(task, Task::Push { .. }));
            }
            return self.walk(world, player, vec2(1.4, 31.4), false);
        }
        if world.traps.lamp != Lamp::Up {
            return self.walk(world, player, world.page().exit.center(), false);
        }
        // First a docker's clothes, from the one who is alone in the baggage room.
        let docker = world.people.iter().find(|person| {
            person.kind == Kind::Clerk && ground.room(person.at()) == Room::Baggage && !person.hidden && person.dragged.is_none()
        });
        if !player.passes_as_staff() {
            let Some(docker) = docker else {
                return self.walk(world, player, vec2(14.4, 18.4), false);
            };
            if docker.is_down() {
                if world.clothes(self.seat).is_some() {
                    return Input::NONE.holding(SWAP);
                }
                return self.walk(world, player, docker.at(), false);
            }
            let armed = world.people.iter().any(|person| person.kind.is_armed() && person.is_up() && person.at().far(docker.at()) < 7.0);
            let still = docker.way.is_empty() && docker.wait > 150;
            // Not while he and his minder are in the house.
            let away = !ground.room(mark.at()).is_inside();
            if !armed && still && away || player.doing.is_some() || ground.room(player.at()) == Room::Baggage {
                let behind = docker.at() - (Vec2::from_angle(docker.heading) * 0.9).at_height(0.0);
                return self.work(world, player, behind, docker.at(), |task| matches!(task, Task::Subdue { .. }));
            }
            return self.walk(world, player, vec2(14.4, 18.4), false);
        }
        // Then he goes into the luggage cage.
        if player.dragging.is_some() {
            let cage = ground.spots.bins[0].at;
            return self.work(world, player, cage, cage, |task| matches!(task, Task::Hide { .. }));
        }
        if let Some(docker) = docker.filter(|docker| docker.is_down()) {
            return self.work(world, player, docker.at(), docker.at(), |task| matches!(task, Task::Grab { .. }));
        }
        let winch = ground.spots.winch;
        let post = winch + vec2(0.0, 0.8);
        if player.pos.distance(post) > 0.45 {
            // Wide of the guard at the gate, who would know a face from near.
            let by = match player.pos.x {
                x if x < 16.0 && player.pos.y < 29.4 => vec2(14.4, 30.6),
                x if x < 33.4 => vec2(33.9, 34.0),
                x if x < 37.4 => vec2(38.0, 33.0),
                _ => post,
            };
            return self.walk(world, player, by, false);
        }
        if world.is_under_lamp(mark.at()) && mark.way.is_empty() || player.doing.is_some() {
            return self.work(world, player, post, winch, |task| task == Task::Winch);
        }
        Self::turn(world, player, -1.57, 0.0)
    }

    /// At the end of the terrace when she comes to look over the wall.
    fn at_the_ledge(&mut self, world: &World, player: &Player, mark: &Person) -> Input {
        let ledge = world.ground().spots.edge.unwrap_or(mark.pos);
        if mark.pos.distance(ledge) < 0.8 && mark.way.is_empty() {
            let behind = mark.at() - (Vec2::from_angle(mark.heading) * 0.9).at_height(0.0);
            return self.work(world, player, behind, mark.at(), |task| matches!(task, Task::Push { .. }));
        }
        self.walk(world, player, vec2(44.6, 6.8), false)
    }

    /// Through the staff's door when no guard looks, and at the winch or the tin.
    fn by_bad_luck(&mut self, world: &World, player: &Player, vale: &Person) -> Input {
        let ground = world.ground();
        // Whether a guard would see one who stood at `spot`.
        let sees_within = |spot: Vec2, far: f32| {
            world.people.iter().any(|person| {
                person.is_up() && person.pos.distance(spot) < if person.kind.is_armed() { far } else { 5.0 }
                    && wrapped((spot - person.pos).angle() - person.heading).abs() < 1.25
                    && shows(ground, &world.leaves, person.eye(), spot, 1.7)
            })
        };
        let seen = |spot: Vec2| sees_within(spot, 22.0);
        let hall = vec2(30.0, 13.4);
        let within_reach = ground.room(player.at()) == Room::Corridor;
        let waits = |bot: &mut Bot| {
            if player.pos.distance(hall) > 0.5 { bot.walk(world, player, hall, false) } else { Self::turn(world, player, 1.6, 0.0) }
        };
        // No guard walks the corridor, or is the next to.
        let quiet_there = !world.people.iter().any(|person| {
            let round = world.page().role(person.role).map_or(&[][..], |role| role.round);
            let next = if round.is_empty() { person.pos } else { round[person.stop as usize % round.len()].at };
            person.kind == Kind::Guard && person.is_up() && person.minds.is_none()
                && [person.pos, next].into_iter().any(|at| ground.room(at) == Room::Corridor)
        });
        // Whether the cameras look elsewhere while one goes in for so long, to `to` and back.
        let unfilmed = |to: Vec2, back: bool| {
            let door = vec2(30.0, 11.4);
            let there = door.distance(to) / 2.6 * 60.0;
            (0..24).all(|k| {
                let after = 20.0 + k as f32 * 10.0;
                let gone = ((after - 20.0) / there).min(1.0);
                let left = if back { ((after - 20.0 - there - 60.0) / there).clamp(0.0, 1.0) } else { 0.0 };
                if left >= 1.0 {
                    return true;
                }
                !world.is_filmed(door + (to - door) * (gone - left), after as u32)
            })
        };
        if self.style == Style::Lamp {
            let winch = ground.spots.winch;
            let post = winch + vec2(0.0, -0.75);
            if world.traps.lamp != Lamp::Up {
                return self.walk(world, player, world.page().exit.center(), false);
            }
            if player.pos.distance(post) > 0.45 {
                // Not while he goes by there: he comes out of his office that way.
                let soon = vale.stop <= 1;
                let clear = soon && !seen(vec2(30.0, 11.0)) && !seen(vec2(26.0, 10.6)) && !seen(post) && quiet_there && unfilmed(post, false);
                return if within_reach || clear { self.walk(world, player, post, false) } else { waits(self) };
            }
            let under = world.is_under_lamp(vale.at()) && vale.way.is_empty() && vale.wait > 70;
            if under || player.doing.is_some() {
                return self.work(world, player, post, winch, |task| task == Task::Winch);
            }
            return Self::turn(world, player, 1.57, 0.0);
        }
        let (Some(tin), Some(glass)) = (ground.spots.tin, ground.spots.glass.map(Vec3::ground)) else {
            return Input::NONE;
        };
        let shelf = tin + vec2(0.0, 0.65);
        if !world.traps.tin_taken {
            let clear = matches!(vale.stop, 0..=2) && !seen(vec2(30.0, 11.0)) && !seen(vec2(32.0, 10.6)) && !seen(shelf) && quiet_there && unfilmed(shelf, true);
            return if within_reach || clear {
                self.work(world, player, shelf, tin, |task| task == Task::Tin)
            } else {
                waits(self)
            };
        }
        if player.poison {
            if player.pos.distance(BAR) > 0.45 {
                return self.walk(world, player, BAR, false);
            }
            // One far off makes nothing of it in the moment it takes.
            let clear = !sees_within(BAR, 12.0) && vale.pos.distance(BAR) > 7.0;
            if clear || player.doing.is_some() {
                return self.work(world, player, BAR, glass, |task| task == Task::Pour);
            }
            return Self::turn(world, player, (glass - player.pos).angle(), 0.0);
        }
        self.walk(world, player, world.page().exit.center(), false)
    }

    /// Whom they shoot at now: the nearest armed one they can see, or the name.
    pub(crate) fn foe(&self, world: &World, player: &Player) -> Option<usize> {
        let ground = world.ground();
        let eye = player.over(player.tall() - 0.15);
        (world.people.iter().enumerate())
            .filter(|(_, person)| person.is_up() && (person.kind.is_armed() || person.kind == Kind::Mark || self.style == Style::Wild))
            .filter(|(_, person)| person.at().far(player.at()) < 38.0)
            .filter(|(_, person)| ground.sees(eye, person.over(person.tall() - 0.45), &world.leaves))
            // One behind a shield last, unless he is upon them.
            .min_by(|a, b| {
                // And one in plates first from behind, and late from ahead.
                let far = |person: &Person| {
                    let plates = person.plates(player.pos, false);
                    let less = if person.shielded(player.pos) || plates < 1.0 { 8.0 } else if plates > 1.0 { -12.0 } else { 0.0 };
                    person.at().far(player.at()) + less
                };
                far(a.1).total_cmp(&far(b.1))
            })
            .map(|(k, _)| k)
    }

    pub(crate) fn shoot(&mut self, world: &World, player: &Player, foe: usize) -> Input {
        let person = &world.people[foe];
        let (eye, _) = player.camera(world.ground(), &world.leaves);
        // A hand wanders about what it aims at.
        let clock = world.tick as f32 * 0.05 + self.seat as f32 * 2.0;
        let far = person.at().far(player.at());
        let wander = 0.10 + 0.012 * far;
        let aside = Vec2::from_angle(player.heading).perpendicular() * (trig::sin_cos(clock).0 * wander);
        // Under a shield, where the feet are.
        let tall = if person.shielded(player.pos) && far < 14.0 { 0.16 } else { person.tall() - 0.5 };
        let at = (person.pos + aside).at_height(person.z + tall + trig::sin_cos(clock * 1.37).0 * wander);
        let way = unit(at - eye);
        let (heading, tilt) = (way.ground().angle(), trig::atan2(way.z, way.ground().length()));
        let input = Self::turn(world, player, heading, tilt).holding(AIM);
        let off = wrapped(heading - player.heading).abs() + (tilt - player.tilt).abs();
        // They step aside while they shoot, and back from one who is close.
        let side = (world.tick / 50 + self.seat as u32) % 4;
        let input = Input { left: side == 0, right: side == 2, down: far < 4.0, ..input };
        // The other is told of a shield.
        let input = if self.seen == 20 && person.kind == Kind::Shield { input.holding(POINT) } else { input };
        // A shotgun waits until it is of use.
        let gun = player.held().gun();
        let near = gun.pellets == 1 || far < 14.0;
        // Not through one of the staff, nor so near past them.
        let ahead = Vec2::from_angle(player.heading);
        let risks = self.style != Style::Wild && world.people.iter().any(|other| {
            let to = other.pos - player.pos;
            let along = to.dot(ahead);
            // Shot spreads, and goes on past whom it was for.
            let (past, wide) = if gun.pellets > 1 { (12.0, 0.05) } else { (6.0, 0.03) };
            other.kind.is_bystander() && other.is_up() && along > 0.5 && along < far + past
                && to.perpendicular().dot(ahead).abs() < 0.45 + wide * along
        });
        if off < 0.05 && self.seen > REACTS && player.aim > 0.8 && near && !risks {
            if gun.auto { input.holding(FIRE) } else { self.tap(world, input, FIRE) }
        } else {
            Input { up: !near, ..input }
        }
    }

    /// The one on a balcony whose line is on them: a shot back, or a few steps aside.
    pub(crate) fn answer(&mut self, world: &World, player: &Player) -> Option<Input> {
        world.lined(self.seat)?;
        let man = world.marksman.as_ref()?;
        let nest = world.ground().spots.nests[usize::from(man.nest)];
        let (eye, _) = player.camera(world.ground(), &world.leaves);
        let clock = world.tick as f32 * 0.05 + self.seat as f32 * 2.0;
        let wander = vec3(trig::sin_cos(clock).0, trig::sin_cos(clock * 0.7).0, trig::sin_cos(clock * 1.37).0) * 0.3;
        let way = unit(nest + vec3(0.0, 0.0, 1.0) + wander - eye);
        let (heading, tilt) = (way.ground().angle(), trig::atan2(way.z, way.ground().length()));
        let input = Self::turn(world, player, heading, tilt).holding(AIM);
        // A few steps one way, and a few back.
        let side = (world.tick / 70).is_multiple_of(2);
        let input = Input { left: side, right: !side, ..input };
        let gun = player.held().gun();
        if gun.pellets > 1 {
            // A long way for a shotgun: the other gun, if there is one.
            return Some(if player.arms.len() > 1 { self.tap(world, input, SWAP) } else { input });
        }
        let off = wrapped(heading - player.heading).abs() + (tilt - player.tilt).abs();
        if player.held().clip == 0 {
            return Some(self.tap(world, input, RELOAD));
        }
        Some(if off < 0.03 && player.aim > 0.8 { if gun.auto { input.holding(FIRE) } else { self.tap(world, input, FIRE) } } else { input })
    }

    /// With a charge on the belt: on the dock's door or the safe's, then back, then
    /// again.
    pub(crate) fn blow(&mut self, world: &World, player: &Player) -> Option<Input> {
        let post = post(world);
        let set = world.things.iter().find(|thing| thing.gear == Gear::Charge && usize::from(thing.by) == self.seat);
        if let Some(set) = set {
            let at = set.at.ground();
            let clear = world.left().all(|(_, them)| them.pos.distance(at) > 4.6);
            // One who comes along has said so, and gives the player longer.
            if clear || self.tossed > if self.style == Style::Along { 780 } else { 420 } {
                let k = player.belt.iter().position(|pouch| pouch.gear == Gear::Charge)?;
                return Some(self.use_gear(world, player, k, None));
            }
            // By the wall beside it, out of its way.
            let back = post.back[usize::from(at.distance(world.ground().spots.safe) < 3.0)];
            return Some(self.walk(world, player, back, true));
        }
        if self.style == Style::Wild {
            return None;
        }
        let k = player.belt.iter().position(|pouch| pouch.gear == Gear::Charge && pouch.left > 0)?;
        let locked = world.leaves[world.ground().door(post.dock)].locked;
        let front = world.ground().spots.safe;
        let up = world.ground().spots.high.safe;
        let safe = world.drill.on && !world.drill.blown && !world.drill.open && world.drill.turned > 120;
        let (at, face) = if locked { (post.dock_by, post.dock_at) } else if safe { (front + vec2(0.0, 0.9), front) } else { return None };
        let at = at.at_height(if locked { 0.0 } else { up });
        if player.at().far(at) > 0.45 {
            return Some(self.walk(world, player, at, true));
        }
        let heading = (face - player.pos).angle();
        if wrapped(heading - player.heading).abs() > 0.1 {
            return Some(Self::turn(world, player, heading, -0.05));
        }
        self.tossed = 0;
        Some(self.use_gear(world, player, k, None))
    }

    /// The name, the safe and the van, through whoever is there.
    fn loud(&mut self, world: &World, player: &Player) -> Input {
        let post = post(world);
        let ground = world.ground();
        // First the lamps, where the box is on their way in.
        let fuses = ground.spots.fuses;
        self.cut |= world.is_dark() || world.alarm.is_some() || player.pos.distance(fuses) > 9.0;
        if !self.cut && self.seat == 1 && world.page().way == Way::Loud && !player.wanted {
            return self.work(world, player, fuses + ground.spots.fuses_out * 0.65, fuses, |task| task == Task::Fuses);
        }
        let foe = self.foe(world, player);
        self.seen = if foe.is_some() && foe == self.target { self.seen + 1 } else { 0 };
        self.target = foe;
        // With a bag they run on, but from one who is close.
        let bags = world.page().loot.count > 1;
        let laden = bags && (world.done() || world.carries(self.seat).is_some());
        // Nor does one on a roof stand there to be shot at, with the rope before them.
        let roofs = world.done() && player.z > 7.0;
        let foe = foe.filter(|&foe| !(laden || roofs) || world.people[foe].at().far(player.at()) < if roofs { 6.0 } else { 13.0 });
        if player.crouched {
            return self.tap(world, Input::NONE, CROUCH);
        }
        if player.doing.is_none() && foe.is_none_or(|foe| world.people[foe].at().far(player.at()) > 12.0)
            && (world.carries(self.seat).is_none() && !world.done() || within(world.page().exit, player.pos))
            && let Some(input) = self.answer(world, player)
        {
            return input;
        }
        if let Some(foe) = foe
            && player.doing.is_none()
        {
            if let Some(input) = self.in_need(world, player, Some(foe)) {
                return input;
            }
            return self.shoot(world, player, foe);
        }
        if let Some(input) = self.in_need(world, player, foe) {
            return input;
        }
        let arm = player.held();
        // The long gun again, once there is time.
        if player.arms.len() > 1 && player.arm == 1 && player.arms[0].spare > 0 {
            return self.tap(world, Input::NONE, SWAP);
        }
        if arm.clip * 2 < arm.gun().clip && arm.spare > 0 && player.reload == 0 {
            return self.tap(world, Input::NONE, RELOAD);
        }
        if let Some((_, them)) = world.left().find(|(other, them)| *other != self.seat && them.down.is_some()) {
            return self.work(world, player, them.at(), them.at(), |task| matches!(task, Task::Revive { .. }));
        }
        // Hurt, they wait where no one is for what comes back.
        if player.health < 45.0 && player.hurt < 420 && !roofs {
            return Self::turn(world, player, player.heading + 0.4, 0.0);
        }
        if world.page().way == Way::Quiet {
            // Wild: from room to room, after anyone.
            let next = world.people.iter().filter(|person| person.is_up());
            let next = next.min_by(|a, b| a.at().far(player.at()).total_cmp(&b.at().far(player.at())));
            return next.map_or(Input::NONE, |next| self.walk(world, player, next.at(), true));
        }
        if let Some(input) = self.blow(world, player) {
            return input;
        }
        if world.leaves[ground.door(post.dock)].locked {
            let dock = |task| matches!(task, Task::Pick { .. });
            // Whoever has no charge stands back for the one who has.
            let charges = world.left().any(|(seat, them)| them.has(Gear::Charge) && (seat == self.seat || world.mate.is_none()));
            if !charges && (self.seat == 0 || hands(world) == 1) {
                return self.work(world, player, post.dock_by, post.dock_at, dock);
            }
            return self.walk(world, player, post.off[usize::from(charges)], true);
        }
        // A last box is worth waiting for while both are well.
        let stays = world.fires.iter().any(|fire| fire.lit) && world.left().all(|(_, them)| them.is_up() && them.health > 70.0);
        if world.done() && !stays {
            if within(world.page().exit, player.pos) && player.pos.distance(post.out) < 1.5 {
                return Self::turn(world, player, -1.57, 0.0);
            }
            // From the opera house over the front roof and down the rope: those who come don't climb.
            let rope = ground.lines.iter().position(|line| line.kind == Grasp::Rope).filter(|_| player.pos.y < 47.6);
            if let Some((k, head)) = rope.and_then(|k| Some((k as u8, ground.lines[k].foot?))) {
                if player.grip.is_some_and(|grip| grip.line == k) {
                    return Input::NONE;
                }
                if player.at().far(head) > 1.0 {
                    return self.walk(world, player, head, true);
                }
                return self.work(world, player, head, ground.lines[usize::from(k)].to, |task| task == Task::Grasp { line: k });
            }
            return self.walk(world, player, post.out, true);
        }
        if let Some(mark) = Self::mark(world) {
            return self.walk(world, player, mark.at(), true);
        }
        if !world.fires.is_empty() {
            return self.burn(world, player);
        }
        // Bags: both take one, bring it to the way out and come back while there is need.
        if world.page().loot.count > 1 && world.drill.open {
            if world.carries(self.seat).is_some() {
                return self.walk(world, player, post.out, true);
            }
            if world.cases.contains(&Case::InSafe) {
                let safe = world.safe();
                let side = vec3(if self.seat == 0 { -0.5 } else { 0.5 }, 0.55, 0.0);
                return self.work(world, player, safe + side, safe, |task| task == Task::Take);
            }
        }
        let lies = world.cases.iter().find_map(|case| match case {
            Case::Floor { at } if world.carries(self.seat).is_none() => Some(*at),
            _ => None,
        });
        if let Some(at) = lies {
            return self.work(world, player, at, at, |task| task == Task::Lift);
        }
        let safe = world.safe();
        let front = safe + vec3(0.0, 0.5, 0.0);
        let needs_hand = !world.drill.on || world.drill.jammed || world.drill.open;
        let keeper = self.seat == 1 || hands(world) == 1;
        if needs_hand && keeper {
            return self.work(world, player, front, safe, |task| matches!(task, Task::Drill | Task::Fix | Task::Take));
        }
        // They hold the store: one watches its inner door, the other the dock.
        let (post, watches) = post.hold[usize::from(!keeper)];
        if player.pos.distance(post) > 0.5 {
            return self.walk(world, player, post, true);
        }
        let (swing, _) = trig::sin_cos(world.tick as f32 * 0.03);
        let input = Self::turn(world, player, (watches - player.pos).angle() + swing * 0.35, 0.0);
        if player.drawn { input } else { self.tap(world, input, DRAW) }
    }
}

impl Bot {
    /// Boxes of papers: a wing each, each box lit and then kept until it is ash.
    fn burn(&mut self, world: &World, player: &Player) -> Input {
        let alone = hands(world) == 1;
        let next = |lit: bool, own: bool| {
            let left = world.papers().filter(|(k, _, fire)| !fire.is_ash() && fire.lit == lit && (!own || alone || k / 2 == self.seat));
            left.min_by(|a, b| a.1.by.distance(player.pos).total_cmp(&b.1.by.distance(player.pos)))
        };
        // The next of one's own while one burns, and then what the other has left.
        if let Some((k, papers, _)) = next(false, true).or_else(|| next(true, true).is_none().then(|| next(false, false)).flatten()) {
            return self.work(world, player, papers.foot(), papers.at, |task| task == Task::Light { fire: k as u8 });
        }
        let Some((_, papers, _)) = next(true, true).or_else(|| next(true, false)) else {
            return Input::NONE;
        };
        // With nothing left to light they are back to back, by what burns nearest the other.
        let other = world.left().find(|(seat, them)| *seat != self.seat && them.is_up()).filter(|_| !alone && self.seat == 1);
        let (to, reach) = other.map_or((papers.by, 1.0), |(_, them)| (them.pos, 3.0));
        if to.distance(player.pos) > reach {
            return self.walk(world, player, to, true);
        }
        let input = Self::turn(world, player, player.heading + 0.05, 0.0);
        if player.drawn { input } else { self.tap(world, input, DRAW) }
    }
}

/// How many there are who go about the page of their own accord: one who comes along
/// only follows.
fn hands(world: &World) -> usize {
    if world.mate.is_some() { 1 } else { world.left().count() }
}

/// Where one waits for either of two marks to be alone, and be out of the way.
pub(crate) const WAITS: [Vec2; 2] = [vec2(4.3, 20.8), vec2(56.0, 33.4)];

/// Whether one of two marks is where they are alone, and stays for a while.
pub(crate) fn is_there(world: &World, mark: &Person) -> bool {
    mark.pos.distance(spot_of(world, mark)) < 0.6 && mark.way.is_empty() && mark.wait > 200
}

/// Where one of two marks is alone.
fn spot_of(world: &World, mark: &Person) -> Vec2 {
    world.page().role(mark.role).map_or(mark.pos, |role| role.round[2].at)
}

/// How far up to look for a throw to come down `far` away.
pub fn throw_tilt(far: f32, up: f32) -> f32 {
    let lands = |tilt: f32| {
        let (sin, cos) = trig::sin_cos(tilt);
        let vel = thrown(vec3(cos, 0.0, sin));
        // From the height of a hand to the floor.
        let time = (vel.z + (vel.z * vel.z + 2.0 * 11.0 * (1.6 - up)).max(0.0).sqrt()) / 11.0;
        vel.x * time
    };
    let tilts = (0..60).map(|k| -1.05 + k as f32 * 0.028);
    tilts.min_by(|a, b| (lands(*a) - far).abs().total_cmp(&(lands(*b) - far).abs())).unwrap_or(0.0)
}

/// What two bots come to on a page with the kits a player begins with: the world as
/// it ends, or after `most` steps.
pub fn play_out(page: u8, seed: u64, styles: [Style; 2], most: u32, each: impl FnMut(&World, &[crate::Event])) -> World {
    let way = crate::pages::PAGES[page as usize].way;
    play_with(page, seed, styles, [Kit::first(way, 0), Kit::first(way, 1)], most, each)
}

/// The same with `kits`.
pub fn play_with(page: u8, seed: u64, styles: [Style; 2], kits: [Kit; 2], most: u32, each: impl FnMut(&World, &[crate::Event])) -> World {
    play_on((page, Odds::Fair), seed, styles, kits, most, each)
}

/// The same on other odds.
pub fn play_on(
    (page, odds): (u8, Odds), seed: u64, styles: [Style; 2], kits: [Kit; 2], most: u32, mut each: impl FnMut(&World, &[crate::Event]),
) -> World {
    let tuning = crate::Tuning { page, odds: odds as u8, ..crate::Tuning::at_the_book() };
    let mut world = World::new(seed, tuning);
    world.kits = kits.map(|kit| [kit; 2]);
    let mut bots = [Bot::new(0, styles[0]), Bot::new(1, styles[1])];
    let mut events = Vec::new();
    for _ in 0..most {
        // One who comes along is in the world, for as long as the second seat is idle.
        let second = if styles[1] == Style::Along { Input::NONE } else { bots[1].input(&world) };
        let inputs = [bots[0].input(&world), second];
        events.clear();
        world.step_players(&inputs, &mut events);
        each(&world, &events);
        if matches!(world.phase, Phase::Over { .. }) {
            break;
        }
    }
    world
}
