//! One of the two who play: how they move, what they hold and what their hands are
//! at. What a shot or a hold does to others is `lib.rs`'s, which has everyone.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Hold, Stance, stride_length};
use crate::people::{STEP, steps, wrapped};
use crate::place::{Leaf, Met, Place};

/// Meters a second: walking, running, crouched, aiming, and with a body.
pub const WALK: f32 = 2.3;
pub const RUN: f32 = 5.2;
pub const CREEP: f32 = 1.5;
pub const AIMING: f32 = 1.5;
pub const DRAG: f32 = 1.2;

/// How long one who is down has before it is over, and how long alone.
pub const BLEED: u32 = steps(40.0);
pub const ALONE: u32 = steps(6.0);

/// A gun, and what it does.
#[derive(Clone, Copy, Debug)]
pub struct Gun {
    pub name: &'static str,
    pub hold: Hold,
    pub quiet: bool,
    pub clip: u16,
    /// Steps between shots, and whether it goes on while the trigger is held.
    pub every: u32,
    pub auto: bool,
    pub damage: f32,
    /// How far a shot strays, in radians: aimed, and from the hip.
    pub strays: (f32, f32),
    /// How far a shot kicks the view up.
    pub kick: f32,
    pub reload: u32,
    /// How far it is heard, in meters.
    pub heard: f32,
}

pub const QUIET: Gun = Gun {
    name: "quiet pistol",
    hold: Hold::Pistol,
    quiet: true,
    clip: 8,
    every: 16,
    auto: false,
    damage: 48.0,
    strays: (0.004, 0.035),
    kick: 0.014,
    reload: steps(1.6),
    heard: 6.0,
};
pub const PISTOL: Gun = Gun { name: "pistol", quiet: false, clip: 12, every: 11, damage: 42.0, heard: 45.0, ..QUIET };
pub const RIFLE: Gun = Gun {
    name: "rifle",
    hold: Hold::Rifle,
    quiet: false,
    clip: 30,
    every: 6,
    auto: true,
    damage: 34.0,
    strays: (0.009, 0.05),
    kick: 0.007,
    reload: steps(2.1),
    heard: 60.0,
};

/// A gun a player carries.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arm {
    /// Which of [`GUNS`].
    pub gun: u8,
    pub clip: u16,
    pub spare: u16,
}

pub const GUNS: [Gun; 3] = [QUIET, PISTOL, RIFLE];

impl Arm {
    pub fn new(gun: u8, clips: u16) -> Arm {
        let clip = GUNS[gun as usize].clip;
        Arm { gun, clip, spare: clip * clips.saturating_sub(1) }
    }

    pub fn gun(&self) -> &'static Gun {
        &GUNS[self.gun as usize % GUNS.len()]
    }
}

/// What a hand held on `use` works at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum Task {
    Revive { seat: u8 },
    Subdue { person: u8 },
    Pick { door: u8 },
    Drill,
    Fix,
    Take,
    Lift,
    Grab { person: u8 },
    Drop,
    Hide { bin: u8 },
}

impl Task {
    /// How long it takes.
    pub fn takes(self) -> u32 {
        steps(match self {
            Task::Revive { .. } => 3.0,
            Task::Subdue { .. } => 1.1,
            Task::Pick { .. } => 2.6,
            Task::Drill => 1.2,
            Task::Fix => 1.6,
            Task::Take => 1.0,
            Task::Lift => 0.3,
            Task::Grab { .. } => 0.4,
            Task::Drop => 0.05,
            Task::Hide { .. } => 1.2,
        })
    }

    /// Whether one who sees it knows it for what it is.
    pub fn is_foul(self) -> bool {
        !matches!(self, Task::Revive { .. } | Task::Lift)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doing {
    pub task: Task,
    pub held: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub pos: Vec2,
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
    /// Steps since they were last hurt, and where from.
    pub hurt: u32,
    pub hurt_from: Vec2,
    /// Steps they have been down, and whether they are past help.
    pub down: Option<u32>,
    pub lost: bool,
    /// Whether they have got up alone once.
    pub second: bool,
    pub doing: Option<Doing>,
    /// `use` has done something and is not let go of yet.
    pub spent: bool,
    pub dragging: Option<u8>,
    pub coins: u8,
    pub case: bool,
    /// Whether a guard knows their face.
    pub wanted: bool,
    pub fall: f32,
}

impl Player {
    pub fn new(pos: Vec2, heading: f32, arms: Vec<Arm>, armor: f32) -> Player {
        Player {
            pos,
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
            arms,
            until: 0,
            reload: 0,
            fired: 9999,
            health: 100.0,
            armor,
            hurt: 9999,
            hurt_from: pos,
            down: None,
            lost: false,
            second: false,
            doing: None,
            spent: false,
            dragging: None,
            coins: 4,
            case: false,
            wanted: false,
            fall: 0.0,
        }
    }

    pub fn is_up(&self) -> bool {
        self.down.is_none() && !self.lost
    }

    pub fn held(&self) -> &Arm {
        &self.arms[self.arm as usize % self.arms.len()]
    }

    pub fn speed(&self) -> f32 {
        self.vel.length()
    }

    /// The top of their head.
    pub fn tall(&self) -> f32 {
        if self.down.is_some() { 0.45 } else { 1.8 - 0.62 * self.crouch }
    }

    pub fn eye(&self) -> Vec3 {
        self.pos.at_height(self.tall() - 0.13)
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
        let head = self.pos.at_height(1.62 - 0.5 * self.crouch - 0.9 * self.fall);
        let aside = 0.44 + 0.14 * self.aim;
        let shoulder = head + (right * aside).at_height(0.06);
        let clear = |a: Vec3, b: Vec3| place.ray(a, b, leaves).map_or(1.0, |met: Met| (met.share - 0.12).max(0.0));
        let shoulder = head + (shoulder - head) * clear(head, head + (shoulder - head) * 1.5).min(1.0);
        let back = 2.35 - 0.8 * self.aim;
        let wanted = shoulder - looks * back + vec3(0.0, 0.0, 0.12);
        let share = clear(shoulder, shoulder + (wanted - shoulder) * 1.1);
        let mut from = shoulder + (wanted - shoulder) * share.min(1.0);
        from.z = from.z.max(0.12);
        (from, looks)
    }

    /// The muzzle of what they hold.
    pub fn muzzle(&self) -> Vec3 {
        let right = Vec2::from_angle(self.heading).perpendicular();
        self.pos.at_height(1.5 - 0.5 * self.crouch) + (right * 0.12).at_height(0.0) + self.looks() * 0.35
    }

    /// Moves them as `input` says; the walls are the caller's.
    pub fn step_moves(&mut self, input: &Input, run: bool, aim: bool, look_speed: f32) {
        let slow = 1.0 - 0.45 * self.aim;
        self.heading = wrapped(self.heading + f32::from(input.look.0) * look_speed * slow);
        self.tilt = (self.tilt - f32::from(input.look.1) * look_speed * slow).clamp(-1.1, 0.9);
        let ahead = Vec2::from_angle(self.heading);
        let go = (ahead * -input.axis_y() + ahead.perpendicular() * input.axis_x()).normalized();
        let busy = self.doing.is_some();
        let aiming = aim && self.drawn && self.dragging.is_none() && !busy;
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
            RUN
        } else {
            WALK
        };
        let change = go * pace - self.vel;
        let most = 0.42;
        self.vel += if change.length() > most { change.normalized() * most } else { change };
        self.stride += self.speed() * STEP / stride_length(self.speed());
        if self.stride > 1.0 {
            self.stride -= 1.0;
        }
        // The body turns to where they aim, or to where they go.
        let ready = self.aim > 0.0 || self.fired < 40;
        let toward = if ready || self.dragging.is_some() {
            Some(self.heading)
        } else if self.speed() > 0.3 {
            Some(self.vel.angle())
        } else {
            None
        };
        if let Some(toward) = toward {
            let most = if ready { 0.4 } else { 0.16 };
            self.facing = wrapped(self.facing + wrapped(toward - self.facing).clamp(-most, most));
        }
    }

    pub fn stance(&self, clock: f32) -> Stance {
        let gun = self.held().gun();
        let ready = self.drawn && self.dragging.is_none() && self.fall == 0.0;
        let along = if self.speed() > 0.1 { wrapped(self.vel.angle() - self.facing) } else { 0.0 };
        let raised = if self.fired < 30 { self.aim.max(1.0 - self.fired as f32 / 30.0) } else { self.aim };
        Stance {
            heading: self.facing,
            stride: self.stride,
            speed: self.speed(),
            along: if self.dragging.is_some() { std::f32::consts::PI } else { along },
            crouch: if self.dragging.is_some() { 0.55 } else { self.crouch },
            aim: if ready { raised } else { 0.0 },
            pitch: self.tilt,
            hold: if ready { gun.hold } else { Hold::Nothing },
            fall: self.fall,
            onto: 1.0,
            reach: if self.doing.is_some() || self.dragging.is_some() { 1.0 } else { 0.0 },
            look: wrapped(self.heading - self.facing).clamp(-1.0, 1.0) * (1.0 - self.aim),
            clock,
            ..Stance::STILL
        }
    }
}
