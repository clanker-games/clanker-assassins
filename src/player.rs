//! One of the two who play: how they move, what they hold and what their hands are
//! at. What a shot or a hold does to others is `lib.rs`'s, which has everyone.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Body, Hold, Stance, stride_length};
use crate::gear::{Arm, Gear, Kit, Pouch, runs};
use crate::look::Outfit;
use crate::pages::Page;
use crate::people::{STEP, steps, wrapped};
use crate::place::{LOW, Leaf, Met, Place, Room, TALL};
use crate::climbs::{Grasp, Climb, Grip, Move};

/// Meters a second: walking, running, crouched, aiming, and with a body.
pub const WALK: f32 = 2.3;
pub const RUN: f32 = 5.2;
pub const CREEP: f32 = 1.5;
pub const AIMING: f32 = 1.5;
pub const DRAG: f32 = 1.2;
/// What a bag over the shoulder leaves of any pace.
pub const LADEN: f32 = 0.72;

/// How long one who is down has before it is over, and how long alone.
pub const BLEED: u32 = steps(40.0);
pub const ALONE: u32 = steps(6.0);
/// How long one who goes down lies flat, and how fast they get along on their knees.
const KNEELS: u32 = steps(1.4);
const CRAWL: f32 = 0.7;
/// Between one shove and the next.
pub const WINDED: u32 = steps(4.0);

/// How a player likes their view to follow the mouse, or the stick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turns {
    /// From 1 to 10, and 5 as the game is made.
    pub speed: u8,
    /// Whether the mouse drawn back looks up.
    pub flipped: bool,
}

impl Default for Turns {
    fn default() -> Turns {
        Turns { speed: 5, flipped: false }
    }
}

impl Turns {
    pub fn faster(self, by: i32) -> Turns {
        Turns { speed: (i32::from(self.speed) + by).clamp(1, 10) as u8, ..self }
    }

    /// What a count of the mouse is worth, as a share of what the game makes it.
    fn share(self) -> f32 {
        const SHARES: [f32; 10] = [0.35, 0.48, 0.62, 0.8, 1.0, 1.25, 1.55, 1.95, 2.4, 3.0];
        SHARES[usize::from(self.speed.clamp(1, 10)) - 1]
    }

    /// Radians a count to the right and down turn the view and tip it.
    pub fn of(self, speed: f32) -> Vec2 {
        let speed = speed * self.share();
        vec2(speed, if self.flipped { -speed } else { speed })
    }
}

/// What a hand held on `use` works at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum Task {
    Revive { seat: u8 },
    Subdue { person: u8 },
    /// One who faces them and knows them: a shove, which puts them off for a moment.
    Shove { person: u8 },
    Pick { door: u8 },
    Drill,
    Fix,
    Take,
    Lift,
    /// A box of papers, by its number.
    Light { fire: u8 },
    Grab { person: u8 },
    Drop,
    Hide { bin: u8 },
    /// A gun on the floor, by its number.
    Arm { drop: u8 },
    /// A bag of rounds, by its number among the things.
    Fill { thing: u8 },
    /// The name on the page, who lies there and only sleeps.
    Finish { person: u8 },
    /// The clothes of one who lies there.
    Dress { person: u8 },
    /// Rat poison out of a cupboard, and into a glass.
    Tin,
    Pour,
    /// The great lamp's winch.
    Winch,
    /// The box that has the house's power.
    Fuses,
    /// One who looks at the sea from the edge of a quay.
    Push { person: u8 },
    /// A window's latch, and the way through one that is open.
    Force { pane: u8 },
    Climb { pane: u8 },
    /// Past what is before them, as `climbs` has it: over it, up on to it, or down where
    /// the floor ends.
    Vault,
    Mount,
    Lower,
    /// A hold: a ladder, a pipe, a ledge or a rope, by its number.
    Grasp { line: u8 },
    /// Down on to someone, and over the edge with one who stands there.
    Leap { person: u8 },
    Pull { person: u8 },
}

impl Task {
    /// How long it takes.
    pub fn takes(self) -> u32 {
        steps(match self {
            Task::Revive { .. } => 3.0,
            Task::Subdue { .. } => 1.1,
            Task::Shove { .. } => 0.1,
            Task::Pick { .. } => 2.6,
            Task::Drill => 1.2,
            Task::Fix => 1.6,
            Task::Take => 1.0,
            Task::Lift => 0.3,
            Task::Light { .. } => 1.3,
            Task::Grab { .. } => 0.4,
            Task::Drop => 0.05,
            Task::Hide { .. } => 1.2,
            Task::Arm { .. } => 0.35,
            Task::Fill { .. } => 0.7,
            Task::Finish { .. } => 1.4,
            Task::Dress { .. } => 1.8,
            Task::Tin => 0.8,
            Task::Pour => 0.7,
            Task::Winch => 0.7,
            Task::Fuses => 0.8,
            Task::Push { .. } => 0.4,
            Task::Force { .. } => 2.4,
            Task::Climb { .. } | Task::Vault | Task::Mount | Task::Lower | Task::Grasp { .. } => 0.12,
            Task::Leap { .. } => 0.15,
            Task::Pull { .. } => 0.35,
        })
    }

    /// Whether one who sees it knows it for what it is.
    pub fn is_foul(self) -> bool {
        !matches!(self, Task::Revive { .. } | Task::Lift | Task::Fill { .. })
    }

    /// Whether it gets one from here to there and no more: up, down or over.
    pub fn is_climb(self) -> bool {
        matches!(self, Task::Climb { .. } | Task::Vault | Task::Mount | Task::Lower | Task::Grasp { .. } | Task::Leap { .. })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doing {
    pub task: Task,
    pub held: u32,
}

/// What a shot of one's own did, for the cross in the middle of the picture to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Felt {
    /// A shield or plates took most of it.
    Stopped,
    Hit,
    Head,
    Killed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub pos: Vec2,
    /// How high their feet are, and how fast they go up while nothing bears them.
    pub z: f32,
    pub rise: f32,
    pub vel: Vec2,
    /// The way the view faces and tilts, up over 0, and the way the body faces.
    pub heading: f32,
    pub tilt: f32,
    pub facing: f32,
    pub stride: f32,
    pub crouched: bool,
    pub crouch: f32,
    pub aim: f32,
    /// Whether the gun in hand is out, and which it is.
    pub drawn: bool,
    pub arm: u8,
    pub arms: Vec<Arm>,
    /// Steps to the next shot, to a gun reloaded, and since the last shot.
    pub until: u32,
    pub reload: u32,
    pub fired: u32,
    pub health: f32,
    pub armor: f32,
    /// What their last shot that met anyone did, and steps since.
    pub felt: Option<(Felt, u8)>,
    /// Steps since they were last hurt, and where from.
    pub hurt: u32,
    pub hurt_from: Vec2,
    /// Steps they have been down, and whether they are past help.
    pub down: Option<u32>,
    pub lost: bool,
    /// Whether they have got up alone once.
    pub second: bool,
    pub doing: Option<Doing>,
    /// What they are on their way over or through, and what they hold on to.
    pub climb: Option<Climb>,
    pub grip: Option<Grip>,
    /// `use` has done something and is not let go of yet.
    pub spent: bool,
    pub dragging: Option<u8>,
    /// What they came with, the belt beside the guns, and the place of it in hand.
    pub kit: Kit,
    pub belt: [Pouch; 3],
    pub pick: u8,
    /// Steps they have wound up to throw, and since they threw.
    pub wind: u32,
    pub threw: u32,
    /// Steps until a medkit has done its work, until they may stoop for another
    /// rock, and until they see again after a flash.
    pub mend: u32,
    pub stoops: u32,
    /// Steps until they have the breath for another shove.
    pub winded: u32,
    pub blind: u32,
    /// How many shoot at them now.
    pub drawn_foes: u8,
    /// Whether a guard knows them, in what they have on now.
    pub wanted: bool,
    /// The clothes they took from someone, and pass in.
    pub wears: Option<Outfit>,
    /// A tin of rat poison in a pocket.
    pub poison: bool,
    pub fall: f32,
    /// How they are seen, which no rule reads.
    pub body: Body,
}

impl Player {
    /// Tells them what a shot of theirs did: the most of what one shot of many did.
    pub fn feels(&mut self, felt: Felt) {
        self.felt = match self.felt {
            Some((had, ago)) if ago < 2 && had > felt => Some((had, ago)),
            _ => Some((felt, 0)),
        };
    }

    pub fn new(pos: Vec2, heading: f32, kit: Kit) -> Player {
        Player {
            pos,
            z: 0.0,
            rise: 0.0,
            vel: Vec2::ZERO,
            heading,
            tilt: -0.05,
            facing: heading,
            stride: 0.0,
            crouched: false,
            crouch: 0.0,
            aim: 0.0,
            drawn: false,
            arm: 0,
            arms: kit.arms(),
            until: 0,
            reload: 0,
            fired: 9999,
            felt: None,
            health: 100.0,
            armor: kit.armor.holds(),
            hurt: 9999,
            hurt_from: pos,
            down: None,
            lost: false,
            second: false,
            doing: None,
            climb: None,
            grip: None,
            spent: false,
            dragging: None,
            kit,
            belt: kit.belt(),
            pick: 0,
            wind: 0,
            threw: 9999,
            mend: 0,
            stoops: 0,
            winded: 0,
            blind: 0,
            drawn_foes: 0,
            wanted: false,
            wears: None,
            poison: false,
            fall: 0.0,
            body: Body::new(pos.at_height(0.0), heading, 0),
        }
    }

    pub fn is_up(&self) -> bool {
        self.down.is_none() && !self.lost
    }

    /// Whether they are down, and up on their knees with a sidearm in hand.
    pub fn fights_on(&self) -> bool {
        self.down.is_some() && !self.lost && self.fall == 0.0 && self.drawn && !self.held().gun().is_long()
    }

    /// Someone who went down: flat for a moment, and then on their knees if they have
    /// a sidearm with a round in it. `still` while they are being seen to.
    pub(crate) fn step_down(&mut self, input: &Input, turns: Vec2, still: bool) {
        let Some(short) = self.kneels_with() else {
            self.fall = (self.fall + 0.03).min(1.0);
            self.crouch = 1.0;
            self.vel = Vec2::ZERO;
            self.aim = 0.0;
            self.look(input, turns);
            return;
        };
        if usize::from(self.arm) != short || !self.drawn {
            self.change_to(short);
        }
        self.fall = (self.fall - 0.04).max(0.0);
        self.crouched = true;
        self.step_moves(input, false, input.held(crate::AIM), turns, false, None);
        let most = if still || self.fall > 0.0 { 0.0 } else { CRAWL };
        self.vel = self.vel.normalized() * self.speed().min(most);
    }

    /// The sidearm one who is down gets up on their knees with, once they do.
    fn kneels_with(&self) -> Option<usize> {
        let short = self.arms.iter().position(|arm| !arm.gun().is_long() && arm.clip + arm.spare > 0);
        short.filter(|_| self.hurt > KNEELS)
    }

    pub fn held(&self) -> &Arm {
        &self.arms[self.arm as usize % self.arms.len()]
    }

    /// Takes the gun numbered `k` in hand.
    pub fn change_to(&mut self, k: usize) {
        self.arm = k as u8;
        self.drawn = true;
        self.reload = 0;
        self.until = 14;
    }

    /// What they carry now weighs, guns taken from the floor with it.
    pub fn bulk(&self) -> u8 {
        let guns: u8 = self.arms.iter().map(|arm| arm.gun().bulk).sum();
        let gear: u8 = self.belt.iter().filter(|pouch| pouch.is_ready()).map(|pouch| pouch.gear.facts().bulk).sum();
        guns + gear + if self.armor > 0.0 { self.kit.armor.bulk() } else { 0 }
    }

    pub fn has(&self, gear: Gear) -> bool {
        self.belt.iter().any(|pouch| pouch.gear == gear && (pouch.left > 0 || gear == Gear::LockGun))
    }

    /// Whether they pass for a guard, or for one of the staff, to those who do not
    /// know them.
    pub fn passes_for(&self, outfit: Outfit) -> bool {
        self.wears == Some(outfit) && !self.wanted
    }

    /// Whether they pass for one of those who work there.
    pub fn passes_as_staff(&self) -> bool {
        self.passes_for(Outfit::Staff) || self.passes_for(Outfit::Docker)
    }

    /// Whether they are where they may not be, on `page`.
    pub fn trespasses(&self, page: &Page, room: Room) -> bool {
        let shut = if page.shut { !room.is_street() } else { !room.is_public() };
        shut && !match self.wears {
            Some(Outfit::Guard) => true,
            Some(Outfit::Staff | Outfit::Docker) => !room.is_private(),
            _ => false,
        }
    }

    /// Whether they pass for one of the other side, or of the staff.
    pub fn wears_theirs(&self) -> bool {
        self.passes_for(Outfit::Guard) || self.passes_as_staff()
    }

    /// Where a thing leaves the hand.
    pub fn throws_from(&self) -> Vec3 {
        let right = Vec2::from_angle(self.heading).perpendicular();
        self.over(1.62 - 0.55 * self.crouch) + (right * 0.2).at_height(0.0) + self.looks() * 0.3
    }

    /// How far their feet are off a sill's floor while they are on it, for the picture.
    pub fn lift(&self) -> f32 {
        self.climb.map_or(0.0, |climb| climb.lift())
    }

    /// Where their feet are.
    pub fn at(&self) -> Vec3 {
        self.pos.at_height(self.z)
    }

    /// So high over the floor they are on.
    pub fn over(&self, up: f32) -> Vec3 {
        self.pos.at_height(self.z + up)
    }

    /// Whether both hands are taken by a wall, a rope or a sill.
    pub fn is_climbing(&self) -> bool {
        self.climb.is_some() || self.grip.is_some()
    }

    /// The room they need over their feet.
    pub fn needs(&self) -> f32 {
        if self.crouched && self.dragging.is_none() && self.down.is_none() { LOW } else { TALL }
    }

    pub fn speed(&self) -> f32 {
        self.vel.length()
    }

    /// The top of their head.
    pub fn tall(&self) -> f32 {
        if self.down.is_some() { 0.45 + 0.73 * (1.0 - self.fall) } else { 1.8 - 0.62 * self.crouch }
    }

    pub fn eye(&self) -> Vec3 {
        self.over(self.tall() - 0.13)
    }

    /// The way the view looks, of length 1.
    pub fn looks(&self) -> Vec3 {
        let (sin, cos) = trig::sin_cos(self.tilt);
        (Vec2::from_angle(self.heading) * cos).at_height(sin)
    }

    /// Where the view stands and the way it looks: behind the right shoulder, nearer
    /// when they aim, and nearer yet where something is in the way.
    pub fn camera(&self, place: &Place, leaves: &[Leaf]) -> (Vec3, Vec3) {
        let looks = self.looks();
        let right = Vec2::from_angle(self.heading).perpendicular();
        let head = self.over(1.62 - 0.5 * self.crouch - 0.9 * self.fall);
        let aside = 0.44 + 0.14 * self.aim;
        let shoulder = head + (right * aside).at_height(0.06);
        let clear = |a: Vec3, b: Vec3| place.ray(a, b, leaves).map_or(1.0, |met: Met| (met.share - 0.12).max(0.0));
        let shoulder = head + (shoulder - head) * clear(head, head + (shoulder - head) * 1.5).min(1.0);
        // Farther off from one on a wall, to see where it goes.
        let back = 2.35 - 0.8 * self.aim + if self.grip.is_some() { 0.9 } else { 0.0 };
        let wanted = shoulder - looks * back + vec3(0.0, 0.0, 0.12);
        let share = clear(shoulder, shoulder + (wanted - shoulder) * 1.1);
        let mut from = shoulder + (wanted - shoulder) * share.min(1.0);
        from.z = from.z.max(0.12);
        (from, looks)
    }

    /// The muzzle of what they hold.
    pub fn muzzle(&self) -> Vec3 {
        let right = Vec2::from_angle(self.heading).perpendicular();
        self.over(1.5 - 0.5 * self.crouch) + (right * 0.12).at_height(0.0) + self.looks() * 0.35
    }

    /// Moves them as `input` says; the walls are the caller's.
    pub fn step_moves(&mut self, input: &Input, run: bool, aim: bool, turns: Vec2, laden: bool, eyes: Option<Vec3>) {
        let slow = 1.0 - 0.45 * self.aim;
        self.look(input, turns * slow);
        let ahead = Vec2::from_angle(self.heading);
        let go = (ahead * -input.axis_y() + ahead.perpendicular() * input.axis_x()).normalized();
        let busy = self.doing.is_some();
        let aiming = aim && self.drawn && self.dragging.is_none() && !busy && self.wind == 0 && self.mend == 0;
        self.aim = (self.aim + if aiming { 0.11 } else { -0.09 }).clamp(0.0, 1.0);
        self.crouch = (self.crouch + if self.crouched { 0.09 } else { -0.09 }).clamp(0.0, 1.0);
        let pace = if busy {
            0.0
        } else if self.dragging.is_some() {
            DRAG
        } else if aiming {
            AIMING - 0.4 * self.crouch
        } else if self.crouched {
            CREEP
        } else if run {
            RUN * runs(self.bulk())
        } else {
            WALK
        };
        let pace = if laden { pace * LADEN } else { pace };
        let change = go * pace - self.vel;
        let most = 0.42;
        self.vel += if change.length() > most { change.normalized() * most } else { change };
        self.stride += self.speed() * STEP / stride_length(self.speed());
        if self.stride > 1.0 {
            self.stride -= 1.0;
        }
        // The body turns to where they aim, or to where they go.
        let ready = self.aim > 0.0 || self.fired < 40 || self.wind > 0 || self.threw < 20;
        let works = self.doing.is_some() || self.mend > 0;
        // What they work on or point out, if it is not as good as under them.
        let eyes = eyes.map(|at| at.ground() - self.pos).filter(|way| (works || !ready) && way.length() > 0.25);
        let toward = if let Some(way) = eyes {
            Some(way.angle())
        } else if ready || works || self.dragging.is_some() {
            Some(self.heading)
        } else if self.speed() > 0.3 {
            Some(self.vel.angle())
        } else {
            None
        };
        if let Some(toward) = toward {
            let most = if ready { 0.4 } else if eyes.is_some() { 0.26 } else { 0.16 };
            self.facing = wrapped(self.facing + wrapped(toward - self.facing).clamp(-most, most));
        }
    }

    /// Turns and tips the view.
    pub fn look(&mut self, input: &Input, turns: Vec2) {
        self.heading = wrapped(self.heading + f32::from(input.look.0) * turns.x);
        self.tilt = (self.tilt - f32::from(input.look.1) * turns.y).clamp(-1.1, 0.9);
    }

    pub fn stance(&self) -> Stance {
        let gun = self.held().gun();
        let throws = self.wind > 0 || self.threw < 22;
        let down = self.lost || self.down.is_some() && self.kneels_with().is_none();
        let ready = self.drawn && self.dragging.is_none() && !self.is_climbing() && self.fall == 0.0 && !down && !throws;
        let raised = if self.fired < 30 { self.aim.max(1.0 - self.fired as f32 / 30.0) } else { self.aim };
        Stance {
            heading: self.facing,
            stride: self.stride,
            speed: self.speed(),
            crouch: if self.dragging.is_some() { 0.3 } else { self.crouch.max(self.lift() * 1.5) },
            aim: if ready { raised } else { 0.0 },
            pitch: self.tilt,
            hold: if ready { gun.hold } else { Hold::Nothing },
            down,
            reach: if self.doing.is_some() || self.climb.is_some_and(|climb| climb.way != Move::Mount) { 1.0 } else { 0.0 },
            toss: if self.wind > 0 { (self.wind as f32 / 10.0).min(1.0) } else { 1.0 - (self.threw as f32 / 22.0).min(1.0) },
            flung: if self.wind > 0 { 0.0 } else { (self.threw as f32 / 6.0).min(1.0) },
            look: wrapped(self.heading - self.facing).clamp(-1.0, 1.0) * (1.0 - self.aim),
            climbs: self.is_climbing(),
            grips: self.grip.map(|grip| (grip.kind, grip.gone)).or_else(|| self.climb.filter(|climb| climb.by_hands(self.z)).map(|_| (Grasp::Ledge, 0.0))),
            jolt: if self.is_up() { 1.0 - (self.hurt as f32 / 11.0).min(1.0) } else { 0.0 },
            onto: if Vec2::from_angle(self.facing).dot(self.pos - self.hurt_from) < 0.0 { -1.0 } else { 1.0 },
            kick: (1.0 - (self.fired as f32 / 11.0).min(1.0)).powi(2) * (gun.kick * 40.0).clamp(0.4, 1.3),
            fidgets: !self.drawn,
            ..Stance::STILL
        }
    }
}
