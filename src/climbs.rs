//! Up, down and over: ladders, pipes, ledges and ropes, what one vaults and what one
//! climbs on to, the way down over an edge, and falling. The two who play do all of it.
//! Everyone else keeps to the stairs, so what one climbs is where no one comes from, and
//! where one is seen at once by whoever looks.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::minds::{BEHIND, Noise};
use crate::people::{Kind, Mind, Person, STEP, steps, wrapped};
use crate::place::{BODY, LOW, Place, Room, STEP_UP, Stand, Stuff, TALL};
use crate::player::{Player, Task};
use crate::{CROUCH, Event, RUN, World};

/// What hands and feet hold on to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Grasp {
    /// Quick and plain to see, and good with a bag.
    Ladder,
    /// Slow and quiet, with both hands free of anything else.
    Pipe,
    /// Along a wall by the fingers, under the windows.
    Ledge,
    /// Down at a run, once, and heard.
    Rope,
}

/// A ladder, a pipe, a ledge or a rope. Those that stand go from their foot up.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub kind: Grasp,
    pub from: Vec3,
    pub to: Vec3,
    /// The way out from the wall it is on.
    pub out: Vec2,
    /// Where one gets on it below and off it above, where one can.
    pub foot: Option<Vec3>,
    pub head: Option<Vec3>,
}

/// How far under a ledge the feet hang, and under a rope, and how far under the head of a
/// ladder they are as one steps off.
const HANGS: f32 = 1.72;
const SWINGS: f32 = 1.95;
const STEPS_OFF: f32 = 1.05;

impl Line {
    pub fn long(&self) -> f32 {
        (self.to - self.from).length()
    }

    pub fn stands(&self) -> bool {
        matches!(self.kind, Grasp::Ladder | Grasp::Pipe)
    }

    pub fn is_ledge(&self) -> bool {
        self.kind == Grasp::Ledge
    }

    /// How far along it feet get.
    fn most(&self) -> f32 {
        if self.stands() { (self.long() - STEPS_OFF).max(0.0) } else { self.long() }
    }

    /// Where the feet are of one who is so far along it.
    pub fn feet(&self, along: f32) -> Vec3 {
        let on = self.from + (self.to - self.from) * (along / self.long()).clamp(0.0, 1.0);
        match self.kind {
            Grasp::Ladder | Grasp::Pipe => on + (self.out * 0.36).at_height(0.0),
            Grasp::Ledge => on + (self.out * 0.34).at_height(-HANGS),
            Grasp::Rope => on - vec3(0.0, 0.0, SWINGS),
        }
    }

    /// How far along it is nearest to `at`, as one sees it from above, or by its height.
    fn nearest(&self, at: Vec3) -> f32 {
        if self.stands() {
            return (at.z - self.from.z).clamp(0.0, self.most());
        }
        let way = (self.to - self.from).ground();
        let long = way.length().max(0.01);
        ((at.ground() - self.from.ground()).dot(way) / long).clamp(0.0, long)
    }
}

/// One who holds on to a line, and how far along it they are.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grip {
    pub line: u8,
    pub kind: Grasp,
    pub along: f32,
    /// How far they have come by hand, which is how their hands are seen to go.
    pub gone: f32,
}

/// How one gets over something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    /// Through a window.
    Sill,
    /// Over something low, or a fence, and down behind it.
    Vault,
    /// Up on to something, by the hands if it is high.
    Mount,
    /// Down over an edge, to let go once the arms are long.
    Lower,
    /// Down on to someone.
    Leap,
    /// From one hold to the next.
    Shift,
}

/// One who is on their way over something, and steps since they put a hand on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Climb {
    pub from: Vec3,
    pub to: Vec3,
    pub ago: u32,
    pub takes: u32,
    pub way: Move,
    /// How high the feet have to go.
    pub peak: f32,
    /// What they hold on to once they are there.
    pub grip: Option<Grip>,
    /// Whom they come down on.
    pub on: Option<u8>,
}

/// Steps it takes to get through a window, and how high the feet go.
pub const CLIMBS: u32 = 42;
const SILL: f32 = 0.62;
/// The highest thing one gets on to, with a jump and both hands, and the highest one
/// vaults.
pub const REACH: f32 = 2.65;
pub const VAULT: f32 = 1.35;
/// How far one lets oneself down by the arms, and falls from there without a scratch.
const ARMS: f32 = 1.9;
pub const SAFE: f32 = 3.3;
/// How deep it has to go down behind an edge to be the end of someone.
pub const DEADLY: f32 = 3.0;
const FALLS: f32 = 9.8;

impl Climb {
    pub fn new(from: Vec3, to: Vec3, way: Move, peak: f32) -> Climb {
        let takes = match way {
            Move::Sill => CLIMBS,
            Move::Vault => if peak - from.z > VAULT { 62 } else { 27 },
            Move::Mount => 16 + ((peak - from.z).max(0.0) * 17.0) as u32,
            Move::Lower => 46,
            Move::Leap => 14 + ((from.z - to.z).max(0.0) * 4.0) as u32,
            Move::Shift => 12,
        };
        Climb { from, to, ago: 0, takes, way, peak, grip: None, on: None }
    }

    /// Whether they hang by their hands from what they get up on or down from.
    pub fn by_hands(&self, z: f32) -> bool {
        let under = self.peak - z;
        match self.way {
            Move::Mount => (1.0..2.7).contains(&under) && self.share() > 0.12,
            Move::Lower => under > 1.0,
            _ => false,
        }
    }

    /// How far through it they are, 0 to 1.
    pub fn share(&self) -> f32 {
        (self.ago as f32 / self.takes as f32).min(1.0)
    }

    /// How far off the floor the feet are on a sill, for the picture.
    pub fn lift(&self) -> f32 {
        let (up, _) = trig::sin_cos(self.share() * std::f32::consts::PI);
        match self.way {
            Move::Sill => (up * 1.35).min(1.0) * SILL,
            _ => up * 0.5,
        }
    }

    /// Where the feet are.
    fn at(&self) -> Vec3 {
        let share = self.share();
        let ease = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let flat = |t: f32| (self.from + (self.to - self.from) * t).ground();
        let (sin, _) = trig::sin_cos(share * std::f32::consts::PI);
        match self.way {
            Move::Sill | Move::Shift => {
                let t = ease(share);
                let lift = if self.way == Move::Sill { self.lift() } else { 0.0 };
                flat(t).at_height(self.from.z + (self.to.z - self.from.z) * t + lift)
            }
            Move::Vault => {
                // Up to its top, over it, and down.
                let up = ease(share * 2.2);
                let down = ease((share - 0.55) / 0.45);
                let top = self.peak - 0.35 * (self.peak - self.from.z).min(1.0);
                flat(ease(share)).at_height(self.from.z + (top - self.from.z) * up + (self.to.z - top) * down)
            }
            Move::Mount => {
                let up = ease(share / 0.72);
                flat(ease((share - 0.5) / 0.5)).at_height(self.from.z + (self.to.z - self.from.z) * up)
            }
            Move::Lower => {
                let over = ease(share / 0.42);
                let up = (sin * 1.4).min(1.0) * (self.peak - self.from.z).max(0.0) * if share < 0.5 { 1.0 } else { (1.0 - share) * 2.0 };
                flat(over).at_height(self.from.z + (self.to.z - self.from.z) * ease((share - 0.3) / 0.7) + up)
            }
            Move::Leap => flat(share).at_height(self.from.z + 0.35 * sin + (self.to.z - self.from.z) * share * share),
        }
    }
}

/// What is ahead of someone and how they get past it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Past {
    pub to: Vec3,
    pub way: Move,
    pub peak: f32,
}

impl Place {
    /// Where one gets on a line and off it.
    pub(crate) fn lands(&self, line: &Line) -> (Option<Vec3>, Option<Vec3>) {
        let near = |end: Vec3, outs: &[f32]| {
            outs.iter().find_map(|&out| {
                let at = end.ground() + line.out * out;
                let z = self.floor(at.at_height(end.z + 0.3));
                let stands = (z - end.z).abs() < 0.7 && self.holds_well(at) && self.fits(at.at_height(z), BODY) && !matches!(self.room(at.at_height(z)), Room::Sea | Room::Drop);
                stands.then(|| at.at_height(z))
            })
        };
        match line.kind {
            Grasp::Ladder | Grasp::Pipe => (near(line.from, &[0.5, 0.7]), near(line.to, &[-0.5, -0.7, -0.95, 0.75, 1.0])),
            Grasp::Rope => (near(line.from - vec3(0.0, 0.0, 1.9), &[-0.5, 0.0, -0.9]), near(line.to - vec3(0.0, 0.0, SWINGS), &[0.0, 0.5, -0.5])),
            Grasp::Ledge => (None, None),
        }
    }

    /// Whether anything that stops a step has its place over `at`, and how high it is and
    /// how low it comes.
    fn stops_at(&self, at: Vec2, z: f32) -> Option<f32> {
        let over = self.solids_about(at).filter(|solid| {
            solid.stops(z, REACH + 0.4) && at.x > solid.low.x && at.x < solid.high.x && at.y > solid.low.y && at.y < solid.high.y
        });
        over.map(|solid| solid.high.z).reduce(f32::max)
    }

    /// Where the hands go on the way over something: the near edge of the top of it, or the
    /// brink one lets oneself down from.
    pub fn edge(&self, climb: &Climb) -> Vec3 {
        let (from, way) = (climb.from.ground(), (climb.to - climb.from).ground());
        let (far, ahead) = (way.length(), way.normalized());
        let mut on = (0..20).map(|k| 0.05 + 0.1 * k as f32).take_while(|off| *off < far + 0.1).map(|off| from + ahead * off);
        let met = match climb.way {
            Move::Lower => on.find(|at| self.floor(at.at_height(climb.peak + 0.05)) < climb.from.z - 0.5),
            _ => on.find(|&at| self.stops_at(at, climb.from.z).is_some()),
        };
        met.unwrap_or(from + way * 0.5).at_height(climb.peak)
    }

    /// How one at `at` who faces `ahead` gets past what is before them: over it, on to it,
    /// or down where the floor ends.
    pub fn past(&self, at: Vec3, ahead: Vec2) -> Option<Past> {
        let (here, z) = (at.ground(), at.z);
        let on = |far: f32| here + ahead * far;
        let step = |from: f32, count: u32| (0..count).map(move |k| from + 0.1 * k as f32);
        let barrier = step(0.32, 8).find_map(|far| self.stops_at(on(far), z).map(|top| (far, top)));
        let (near, top) = barrier.unwrap_or((0.3, z));
        let rise = top - z;
        if rise > REACH || !self.fits_as(at, 0.2, rise + LOW) {
            return None;
        }
        // Where the feet could come down: what is behind it, and what is on it.
        let clear = |to: Vec2| {
            let floor = self.floor(to.at_height(top + 0.02));
            let open = self.holds_well(to) && !matches!(self.room(to.at_height(floor)), Room::Sea | Room::Drop);
            (open && self.fits_as(to.at_height(floor), 0.27, LOW)).then_some(floor)
        };
        let behind = step(near + 0.3, 12).find_map(|far| clear(on(far)).filter(|floor| *floor < z + STEP_UP + 0.1).map(|floor| (far, floor)));
        let limit = if rise > VAULT { 0.95 } else { 1.25 };
        if let Some((far, floor)) = behind.filter(|(far, _)| barrier.is_some() && *far - near < limit) {
            if z - floor < 1.0 {
                return Some(Past { to: on(far).at_height(floor), way: Move::Vault, peak: top });
            }
            return self.lower(on, z, floor, far, if rise < VAULT { top } else { return None });
        }
        if barrier.is_none() {
            // The floor ends.
            let (far, floor) = step(0.3, 9).find_map(|far| {
                let floor = self.floor(on(far).at_height(z));
                (floor < z - 1.0).then_some((far + 0.3, floor))
            })?;
            return self.lower(on, z, floor, far, z);
        }
        let (far, floor) = step(near + 0.12, 8).find_map(|far| clear(on(far)).filter(|floor| *floor > z + STEP_UP).map(|floor| (far, floor)))?;
        Some(Past { to: on(far).at_height(floor), way: Move::Mount, peak: floor })
    }

    fn lower(&self, on: impl Fn(f32) -> Vec2, z: f32, floor: f32, far: f32, peak: f32) -> Option<Past> {
        let deep = z - floor;
        if deep > ARMS + SAFE {
            return None;
        }
        // Close by the edge, with room to hang there.
        let to = (0..4).map(|k| on(far + 0.1 * k as f32)).find(|&to| {
            let hangs = floor.max(z - ARMS);
            self.holds_well(to) && self.floor(to.at_height(z - 0.6)) < z - 0.9 && self.fits(to.at_height(hangs), 0.27)
        })?;
        Some(Past { to: to.at_height(floor.max(z - ARMS)), way: Move::Lower, peak })
    }

    /// Where one goes over who is pushed ahead from `at`: how far down it goes, if it goes
    /// down deep enough and there is no more than a rail before it.
    pub fn brink(&self, at: Vec3, ahead: Vec2) -> Option<(Vec2, f32)> {
        let here = at.ground();
        (3..=13).map(|k| here + ahead * (0.1 * k as f32)).find_map(|to| {
            let floor = self.floor(to.at_height(at.z));
            let free = floor < at.z - DEADLY && self.fits_as(to.at_height(at.z), 0.12, 1.2);
            let clear = free && self.sees(at + vec3(0.0, 0.0, 1.25), to.at_height(at.z + 1.25), &[]);
            clear.then_some((to, floor))
        })
    }

    /// The line one at `at` who faces `ahead` could take hold of, and where on it. `light`
    /// is one with their hands free.
    pub fn line_at(&self, at: Vec3, ahead: Vec2, light: bool) -> Option<Grip> {
        let here = at.ground();
        let gets = |line: &Line| -> Option<f32> {
            if !light && line.kind != Grasp::Ladder {
                return None;
            }
            let along = line.nearest(at);
            let on = line.from + (line.to - line.from) * (along / line.long());
            let (off, z) = (here - on.ground(), at.z);
            let far = off.length();
            let faces = far < 0.35 || ahead.dot(off) < -0.2 * far;
            match line.kind {
                Grasp::Ladder | Grasp::Pipe => {
                    let by_head = line.head.is_some_and(|head| head.far(at) < 0.75) && far < 1.4 && faces;
                    if by_head {
                        return Some(line.most());
                    }
                    let below = far < 0.95 && off.dot(line.out) > -0.05 && ahead.dot(line.out) < -0.35;
                    (below && z > line.from.z - 0.7 && z < line.to.z - STEPS_OFF).then_some(along)
                }
                Grasp::Ledge => {
                    if far > 0.95 {
                        return None;
                    }
                    let up = line.from.z - z;
                    let below = (1.1..2.6).contains(&up) && off.dot(line.out) > 0.0 && ahead.dot(line.out) < -0.45;
                    // Or down to it, from the floor it runs along.
                    let above = (-0.9..0.75).contains(&up) && off.dot(line.out) < 0.0 && ahead.dot(line.out) > 0.45;
                    (below || above).then_some(along)
                }
                Grasp::Rope => {
                    let start = line.from.ground().distance(here);
                    (start < 1.3 && (0.4..2.7).contains(&(line.from.z - z)) && ahead.dot(line.out) > 0.2).then_some(0.0)
                }
            }
        };
        let takes = |(k, line): (usize, &Line)| {
            let along = gets(line)?;
            let feet = line.feet(along);
            self.fits_as(feet, 0.2, LOW).then_some((feet.far(at), Grip { line: k as u8, kind: line.kind, along, gone: 0.0 }))
        };
        self.lines.iter().enumerate().filter_map(takes).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, grip)| grip)
    }

    /// Up from a ledge: where one stands then.
    pub(crate) fn over_ledge(&self, line: &Line, along: f32) -> Option<Vec3> {
        let on = line.from + (line.to - line.from) * (along / line.long());
        [0.45, 0.65, 0.9].into_iter().find_map(|deep| {
            let at = on.ground() - line.out * deep;
            let floor = self.floor(at.at_height(on.z + 0.9));
            ((-0.3..1.0).contains(&(floor - on.z)) && self.fits_as(at.at_height(floor), 0.26, LOW)).then(|| at.at_height(floor))
        })
    }

    /// The ledge outside a window, by the middle of it, and how far along it is.
    pub fn perch(&self, out: Vec2, sill: f32) -> Option<Grip> {
        let holds = |(k, line): (usize, &Line)| {
            let along = line.nearest(out.at_height(sill));
            let on = line.from + (line.to - line.from) * (along / line.long());
            (line.kind == Grasp::Ledge && on.ground().distance(out) < 0.75 && (-0.6..0.9).contains(&(sill - on.z)))
                .then_some(Grip { line: k as u8, kind: line.kind, along, gone: 0.0 })
        };
        self.lines.iter().enumerate().find_map(holds)
    }
}

impl World {
    /// What a hand could do to get a seat up, down or over from where they are.
    pub fn at_climb(&self, seat: usize) -> Option<Task> {
        let player = self.player(seat).filter(|player| player.climb.is_none() && player.is_standing())?;
        let ground = self.ground();
        let ahead = Vec2::from_angle(player.heading);
        if let Some(grip) = player.grip {
            let line = &ground.lines[usize::from(grip.line)];
            if let Some(person) = self.to_pull(line, grip.along) {
                return Some(Task::Pull { person });
            }
            if line.kind == Grasp::Ledge {
                return ground.over_ledge(line, grip.along).map(|_| Task::Mount);
            }
            return None;
        }
        if player.dragging.is_some() {
            return None;
        }
        if let Some(person) = self.to_leap(player) {
            return Some(Task::Leap { person });
        }
        if let Some(grip) = ground.line_at(player.at(), ahead, !self.is_laden(seat)) {
            return Some(Task::Grasp { line: grip.line });
        }
        ground.past(player.at(), ahead).map(|past| match past.way {
            Move::Vault => Task::Vault,
            Move::Lower => Task::Lower,
            _ => Task::Mount,
        })
    }

    /// Whether a seat has a heavy bag over their shoulder.
    pub fn is_laden(&self, seat: usize) -> bool {
        self.page().loot.count > 1 && self.carries(seat).is_some()
    }

    /// Whoever stands by the edge over one who hangs at it.
    fn to_pull(&self, line: &Line, along: f32) -> Option<u8> {
        if line.kind != Grasp::Ledge {
            return None;
        }
        let feet = line.feet(along);
        let k = self.people.iter().position(|person| {
            let up = person.z - line.from.z;
            person.is_up() && !person.kind.is_heavy() && (-0.3..1.0).contains(&up) && person.pos.distance(feet.ground()) < 1.4
                && (feet.ground() - person.pos).dot(line.out) > 0.0
                && self.ground().floor(feet + vec3(0.0, 0.0, 0.1)) < person.z - DEADLY
        })?;
        Some(k as u8)
    }

    /// Whoever is under one who looks down over an edge.
    pub fn to_leap(&self, player: &Player) -> Option<u8> {
        let ground = self.ground();
        let ahead = Vec2::from_angle(player.heading);
        let under = |person: &Person| {
            let (way, deep) = (person.pos - player.pos, player.z - person.z);
            let far = way.length();
            person.is_up() && !matches!(person.kind, Kind::Plated) && (1.5..7.0).contains(&deep) && far < 2.6 && (far < 0.6 || way.normalized().dot(ahead) > 0.4)
                && ground.floor(person.pos.at_height(player.z)) < person.z + 0.5
                && ground.sees(player.eye(), person.pos.at_height(player.eye().z), &self.leaves)
                && ground.sees(person.pos.at_height(player.eye().z), person.chest(), &self.leaves)
        };
        self.people.iter().position(under).map(|k| k as u8)
    }

    /// Whether `person` is one a seat could put over an edge they look out from.
    pub(crate) fn is_at_brink(&self, person: &Person, by: Vec2) -> bool {
        person.is_unaware() && person.speed < 0.2 && wrapped((by - person.pos).angle() - person.heading).abs() > BEHIND
            && self.ground().brink(person.at(), Vec2::from_angle(person.heading)).is_some()
    }

    /// A hand has done what `task` says to get a seat past something.
    pub(crate) fn climb_by(&mut self, seat: usize, task: Task, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let ground = self.ground();
        let light = !self.is_laden(seat);
        let on = match task {
            Task::Leap { person } => self.people.get(usize::from(person)).map(|person| person.at()),
            _ => None,
        };
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        let (at, ahead) = (player.at(), Vec2::from_angle(player.heading));
        let mut heard = 2.5;
        let climb = match (task, player.grip) {
            (Task::Mount, Some(grip)) => {
                let line = &ground.lines[usize::from(grip.line)];
                ground.over_ledge(line, grip.along).map(|to| Climb::new(at, to, Move::Mount, to.z))
            }
            (Task::Leap { person }, _) => on.map(|to| Climb { on: Some(person), ..Climb::new(at, to, Move::Leap, at.z) }),
            (Task::Grasp { .. }, _) => ground.line_at(at, ahead, light).map(|grip| {
                let line = &ground.lines[usize::from(grip.line)];
                let to = line.feet(grip.along);
                if line.kind == Grasp::Rope {
                    heard = 9.0;
                }
                let down = to.z < at.z - 0.3;
                Climb { grip: Some(grip), takes: if down { 34 } else { 18 }, ..Climb::new(at, to, if down { Move::Lower } else { Move::Shift }, at.z) }
            }),
            _ => ground.past(at, ahead).map(|past| {
                if past.peak - at.z > VAULT {
                    heard = 4.5;
                }
                Climb::new(at, past.to, past.way, past.peak)
            }),
        };
        let Some(climb) = climb else {
            return;
        };
        player.climb = Some(climb);
        player.grip = None;
        player.reload = 0;
        player.rise = 0.0;
        player.crouched &= !matches!(climb.way, Move::Lower);
        noises.push(Noise::soft(at, heard));
        events.push(Event::Climbed { by: seat as u8, x: at.x, y: at.y });
    }

    /// Steps one who holds on to something: along it, off it, or down.
    pub(crate) fn step_grip(&mut self, seat: usize, input: &Input, pressed: &Input, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let ground = self.ground();
        let light = !self.is_laden(seat);
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        let Some(mut grip) = player.grip else {
            return;
        };
        let line = &ground.lines[usize::from(grip.line)];
        if pressed.held(CROUCH) && !ground.is_void(line.feet(grip.along).ground()) {
            // Lets go.
            player.grip = None;
            player.rise = -0.01;
            return;
        }
        let ahead = Vec2::from_angle(player.heading);
        let go = ahead * -input.axis_y() + ahead.perpendicular() * input.axis_x();
        let run = input.held(RUN);
        let up = -input.axis_y();
        let busy = player.doing.is_some();
        let pace = match line.kind {
            _ if busy => 0.0,
            Grasp::Ladder if up < 0.0 && run => -5.0,
            Grasp::Ladder => up * if up > 0.0 { if light { 1.7 } else { 1.1 } } else { 2.2 },
            Grasp::Pipe => up * if up > 0.0 { 1.0 } else { 1.5 },
            Grasp::Ledge => go.dot((line.to - line.from).ground().normalized()) * 1.0,
            Grasp::Rope => (2.0 + grip.along * 1.6).min(8.0),
        };
        let was = grip.gone;
        grip.along += pace * STEP;
        grip.gone += pace.abs() * STEP;
        // A hand or a foot on the next hold.
        if (was / 0.55) as u32 != (grip.gone / 0.55) as u32 {
            let reach = match line.kind {
                Grasp::Ladder => if run && up < 0.0 { 5.0 } else { 2.2 },
                Grasp::Pipe | Grasp::Ledge => 0.9,
                Grasp::Rope => 9.0,
            };
            noises.push(Noise::soft(player.at(), reach));
            events.push(Event::Step { by: seat as u8, runs: false, x: player.pos.x, y: player.pos.y });
        }
        player.vel = Vec2::ZERO;
        player.facing = if line.kind == Grasp::Rope { line.out.angle() } else { (line.out * -1.0).angle() };
        let at = player.at();
        let most = line.most();
        if line.stands() {
            if grip.along >= most && up > 0.0
                && let Some(head) = line.head
            {
                player.climb = Some(Climb { takes: 34, ..Climb::new(at, head, Move::Mount, head.z) });
                player.grip = None;
                return;
            }
            let floor = ground.floor(at);
            if up < 0.0 && (grip.along <= 0.0 || at.z - floor < 0.12) {
                player.grip = None;
                (player.z, player.rise) = if at.z - floor < 0.6 { (floor, 0.0) } else { (at.z, -0.01) };
                return;
            }
            // On to a ledge that goes off beside it.
            let aside = go.dot(line.out.perpendicular());
            if aside.abs() > 0.5 && up.abs() < 0.5
                && let Some(next) = ground.next_hold(usize::from(grip.line), at, line.out.perpendicular() * aside.signum())
            {
                player.shift_to(ground, next);
                return;
            }
        } else if line.kind == Grasp::Ledge {
            if (grip.along < 0.0 || grip.along > most) && pace != 0.0 {
                // Round the corner, or on across a gap.
                let way = (line.to - line.from).ground().normalized() * pace.signum();
                if let Some(next) = ground.next_hold(usize::from(grip.line), at, way) {
                    player.shift_to(ground, next);
                    return;
                }
            }
            let climbs = go.dot(line.out).abs() > 0.6;
            if climbs && let Some(next) = ground.pipe_by(at) {
                player.shift_to(ground, next);
                return;
            }
        } else if grip.along >= most {
            // Off the end of the rope, on the run.
            player.vel = line.out * 4.0;
            player.grip = None;
            player.rise = -0.01;
            return;
        }
        grip.along = grip.along.clamp(0.0, most);
        let feet = line.feet(grip.along);
        if !ground.fits_as(feet, 0.16, LOW) {
            // Something is in the way.
            return;
        }
        (player.pos, player.z) = (feet.ground(), feet.z);
        player.grip = Some(grip);
    }

    /// One who leapt comes down on someone.
    pub(crate) fn lands_on(&mut self, seat: usize, k: usize, noises: &mut Vec<Noise>, events: &mut Vec<Event>) -> bool {
        let Some(at) = self.player(seat).map(Player::at) else {
            return false;
        };
        let alive = self.page().alive;
        let Some(person) = self.people.get_mut(k).filter(|person| person.is_up() && person.at().far(at) < 1.5) else {
            return false;
        };
        let by = seat as u8;
        if person.kind.is_heavy() {
            person.daze(steps(3.0), at);
            events.push(Event::Shoved { by, x: at.x, y: at.y });
            noises.push(Noise::soft(at, 7.0));
            return true;
        }
        let dead = person.kind == Kind::Mark && !alive;
        if person.mind == (Mind::Held { by: 1 - by }) {
            person.mind = Mind::Calm;
        }
        person.put_down(dead, at);
        person.onto = 1.0;
        self.count_marks();
        events.push(Event::Subdued { person: k as u8, by, x: at.x, y: at.y });
        noises.push(Noise::soft(at, 4.5));
        self.drop_gun(k);
        true
    }

    /// What a fall of `deep` meters does to a seat who comes down.
    pub(crate) fn comes_down(&mut self, seat: usize, deep: f32, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let Some(player) = self.player(seat) else {
            return;
        };
        let (at, soft) = (player.at(), player.crouched);
        // On to whoever is there.
        if deep > 1.2
            && let Some(k) = self.people.iter().position(|person| person.is_up() && person.at().far(at) < 0.85)
            && self.lands_on(seat, k, noises, events)
        {
            return;
        }
        if deep < 0.6 {
            return;
        }
        let reach = (1.5 + deep * 2.4) * if soft { 0.6 } else { 1.0 };
        noises.push(Noise::soft(at, reach));
        events.push(Event::Thud { by: seat as u8, x: at.x, y: at.y });
        if deep > SAFE {
            let hurt = (deep - SAFE) * 26.0 * if soft { 0.6 } else { 1.0 };
            self.bruise(seat, hurt, events);
        }
    }
}

impl Place {
    /// Another hold by the hands of one whose feet are at `at`, on the way `way`: the ledge
    /// round a corner or past a gap, or one beside a pipe.
    fn next_hold(&self, from: usize, at: Vec3, way: Vec2) -> Option<Grip> {
        let hands = at + vec3(0.0, 0.0, HANGS);
        let near = |(k, line): (usize, &Line)| {
            if k == from || line.kind != Grasp::Ledge {
                return None;
            }
            let along = line.nearest(hands);
            let on = line.from + (line.to - line.from) * (along / line.long());
            let off = (on - hands).ground();
            let feet = line.feet(along);
            let there = off.length() < 1.15 && (on.z - hands.z).abs() < 0.6 && ((feet.ground() - at.ground()).dot(way) > 0.05 || off.dot(way) > 0.05);
            (there && self.fits_as(feet, 0.16, LOW)).then_some((feet.far(at), Grip { line: k as u8, kind: line.kind, along, gone: 0.0 }))
        };
        self.lines.iter().enumerate().filter_map(near).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, grip)| grip)
    }

    /// A pipe or a ladder by the hands of one who hangs at a ledge.
    fn pipe_by(&self, at: Vec3) -> Option<Grip> {
        let near = |(k, line): (usize, &Line)| {
            let along = line.nearest(at);
            let by = line.stands() && line.from.ground().distance(at.ground()) < 0.95 && at.z > line.from.z - 0.2 && at.z < line.to.z - STEPS_OFF + 0.2;
            by.then_some(Grip { line: k as u8, kind: line.kind, along, gone: 0.0 })
        };
        self.lines.iter().enumerate().find_map(near)
    }
}

impl Place {
    /// What one climbs first to get from `from` to `to` where no stair goes, by its number,
    /// and whether up it. None where feet do it, or nothing does.
    pub fn next_line(&self, from: Vec3, to: Vec3, light: bool) -> Option<(u8, bool)> {
        let (here, there) = (self.part(from)?, self.part(to)?);
        if here == there {
            return None;
        }
        // The ends of every line, and which part of the place each is in.
        struct End {
            at: Vec3,
            part: u16,
            cost: f32,
            first: Option<(u8, bool)>,
        }
        let takes = |line: &&Line| line.foot.is_some() && line.head.is_some() && (light || line.kind == Grasp::Ladder);
        let mut ends = Vec::new();
        for (k, line) in self.lines.iter().enumerate().filter(|(_, line)| takes(line)) {
            for (at, up) in [(line.foot, true), (line.head, false)] {
                let at = at?;
                let part = self.part(at).unwrap_or(u16::MAX);
                let near = part == here;
                ends.push(End { at, part, cost: if near { from.far(at) } else { f32::MAX }, first: near.then_some((k as u8, up)) });
            }
        }
        // Few enough to go through over and over until nothing gets nearer.
        for _ in 0..ends.len().min(12) {
            for k in 0..ends.len() {
                if ends[k].first.is_none() {
                    continue;
                }
                let (over, down) = (k ^ 1, k % 2 == 1);
                let cost = ends[k].cost + ends[k].at.far(ends[over].at) * if down { 1.2 } else { 2.0 } + 1.5;
                // A rope goes one way.
                let rope = self.lines[usize::from(ends[k].first.map_or(0, |(line, _)| line))].kind == Grasp::Rope && down;
                if !rope && cost < ends[over].cost {
                    (ends[over].cost, ends[over].first) = (cost, ends[k].first);
                }
                for other in 0..ends.len() {
                    let cost = ends[k].cost + ends[k].at.far(ends[other].at);
                    if ends[other].part == ends[k].part && cost < ends[other].cost {
                        (ends[other].cost, ends[other].first) = (cost, ends[k].first);
                    }
                }
            }
        }
        let gets = ends.iter().filter(|end| end.part == there && end.first.is_some());
        gets.min_by(|a, b| (a.cost + a.at.far(to)).total_cmp(&(b.cost + b.at.far(to)))).and_then(|end| end.first)
    }
}

impl Player {
    fn shift_to(&mut self, ground: &Place, grip: Grip) {
        let to = ground.lines[usize::from(grip.line)].feet(grip.along);
        self.climb = Some(Climb { grip: Some(grip), ..Climb::new(self.at(), to, Move::Shift, self.z) });
        self.grip = None;
    }

    /// Whether their feet are on something.
    pub fn is_standing(&self) -> bool {
        self.rise == 0.0
    }

    /// Steps one who is on their way over something; false if they are on none.
    pub fn step_climb(&mut self, ground: &Place) -> bool {
        let Some(climb) = &mut self.climb else {
            return false;
        };
        climb.ago += 1;
        let climb = *climb;
        let at = climb.at();
        (self.pos, self.z) = (at.ground(), at.z);
        self.vel = Vec2::ZERO;
        self.rise = 0.0;
        let way = (climb.to - climb.from).ground();
        if way.length() > 0.12 {
            // Down over an edge they go with their face to it.
            let back = climb.way == Move::Lower && climb.share() > 0.3;
            self.facing = if back { (way * -1.0).angle() } else { way.angle() };
        }
        if climb.ago >= climb.takes {
            (self.pos, self.z) = (climb.to.ground(), climb.to.z);
            self.grip = climb.grip;
            self.climb = None;
            if self.grip.is_none() && self.z - ground.floor(self.at()) > 0.6 {
                // The arms were not long enough: the rest is a fall.
                self.rise = -0.01;
            }
        }
        true
    }

    /// Puts their feet on the floor, or lets them fall for a step. Says how deep they have
    /// fallen as they come down.
    pub fn settle(&mut self, ground: &Place) -> Option<f32> {
        let z = self.z;
        let deep = self.sink(ground);
        if self.z < z - 0.001 && !ground.fits_as(self.at(), BODY - 0.08, LOW) {
            // Beside something that was under their feet a moment ago: clear of it, or not
            // down at all where there is no room.
            let out = ground.pushed_as(self.at(), (BODY, LOW), &[], false);
            if ground.fits_as(out.at_height(self.z), BODY - 0.08, LOW) && ground.holds_well(out) {
                self.pos = out;
            } else {
                (self.z, self.rise) = (z, if z - ground.floor(self.at()) < 0.6 { 0.0 } else { -0.3 });
                return None;
            }
        }
        deep
    }

    fn sink(&mut self, ground: &Place) -> Option<f32> {
        let floor = ground.floor(self.at());
        if self.rise == 0.0 && self.z - floor < 0.6 {
            // Up or down a stair, not all at once.
            self.z = floor + (self.z - floor) * 0.7;
            if (self.z - floor).abs() < 0.004 {
                self.z = floor;
            }
            return None;
        }
        self.rise -= FALLS * STEP;
        self.z += self.rise * STEP;
        let floor = ground.floor(self.pos.at_height(self.z.max(floor)));
        if self.z > floor {
            return None;
        }
        let deep = self.rise * self.rise / (2.0 * FALLS);
        self.z = floor;
        self.rise = 0.0;
        Some(deep)
    }
}

impl Person {
    pub fn at(&self) -> Vec3 {
        self.pos.at_height(self.z)
    }

    /// So high over the floor they are on.
    pub fn over(&self, up: f32) -> Vec3 {
        self.pos.at_height(self.z + up)
    }

    /// Keeps the feet of one who walks on the floor. They never step off an edge, nor off
    /// the side of a stair into it: along it, or back to where they were `before`.
    pub fn stay_on(&mut self, ground: &Place, before: Vec2) {
        let (z, to) = (self.z, self.pos);
        let on = [to, vec2(to.x, before.y), vec2(before.x, to.y)].into_iter().find_map(|at| {
            let floor = ground.floor(at.at_height(z));
            let steps = z - floor <= 0.3 || z - floor <= 0.6 && ground.fits_as(at.at_height(floor), BODY - 0.08, LOW);
            steps.then_some((at, floor))
        });
        let Some((at, floor)) = on else {
            self.pos = before;
            return;
        };
        self.pos = at;
        self.z = floor + (z - floor) * 0.6;
        if (self.z - floor).abs() < 0.004 {
            self.z = floor;
        }
    }

    /// One who lies there, or is on the way down, comes to a floor. Says how hard, once.
    pub fn sink(&mut self, ground: &Place) -> Option<f32> {
        let floor = ground.floor(self.at());
        if self.z - floor < 0.02 {
            let hard = self.sinks;
            (self.z, self.sinks) = (floor, 0.0);
            return (hard > 0.0).then_some(hard * hard / (2.0 * FALLS));
        }
        self.sinks += FALLS * STEP;
        self.z = (self.z - self.sinks * STEP).max(floor);
        None
    }
}

/// Whether one so tall stands clear at `at`.
pub fn stands_up(ground: &Place, at: Vec3) -> bool {
    ground.fits_as(at, BODY - 0.04, TALL)
}

/// What a line is drawn as and called.
impl Grasp {
    pub fn name(self) -> &'static str {
        match self {
            Grasp::Ladder => "ladder",
            Grasp::Pipe => "drainpipe",
            Grasp::Ledge => "ledge",
            Grasp::Rope => "rope",
        }
    }
}

/// Whether a solid is one that hides who lies on it, for the picture.
pub fn is_floor(stuff: Stuff) -> bool {
    matches!(stuff, Stuff::Slab | Stuff::Roof)
}
