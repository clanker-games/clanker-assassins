//! Everyone in the place but the two who play: what each does when all is calm,
//! what they see and hear, and what they do of it. `minds` has the thinking.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Body, Hold, Stance, stride_length};
use crate::look::{GUARDS, GUESTS, HEAVIES, Look, MARKS, Outfit, Paint, STAFF};
use crate::place::{Leaf, Place, Stand, enter};
use crate::words::Said;

/// Seconds a step.
pub const STEP: f32 = 1.0 / 60.0;

/// `seconds` in steps.
pub const fn steps(seconds: f32) -> u32 {
    (seconds * 60.0) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Guard,
    /// One who comes when it is loud, in armor, with a rifle.
    Heavy,
    /// The name on the page.
    Mark,
    Guest,
    Clerk,
    /// A heavy behind a shield no shot from ahead goes through but a long rifle's.
    Shield,
    /// One in plates from head to foot, with a gun that does not stop: little gets
    /// through from ahead, and his back is open.
    Plated,
}

impl Kind {
    pub fn is_armed(self) -> bool {
        matches!(self, Kind::Guard | Kind::Heavy | Kind::Shield | Kind::Plated)
    }

    /// One of those who come, in armor.
    pub fn is_heavy(self) -> bool {
        matches!(self, Kind::Heavy | Kind::Shield | Kind::Plated)
    }

    /// Someone whose death no page asks for.
    pub fn is_bystander(self) -> bool {
        matches!(self, Kind::Guest | Kind::Clerk)
    }

    pub fn health(self) -> f32 {
        match self {
            Kind::Guard => 100.0,
            Kind::Heavy => 170.0,
            Kind::Shield => 150.0,
            Kind::Plated => 340.0,
            Kind::Mark => 80.0,
            Kind::Guest | Kind::Clerk => 50.0,
        }
    }

    pub fn hold(self) -> Hold {
        match self {
            Kind::Guard | Kind::Shield => Hold::Pistol,
            Kind::Heavy | Kind::Plated => Hold::Rifle,
            _ => Hold::Nothing,
        }
    }
}

/// What a person is about.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Mind {
    /// On their round.
    Calm,
    /// Something caught their eye or ear: they turn to it, for `left` steps.
    Look { at: Vec3, left: u32 },
    /// They go to see, and look round there for `left` steps.
    Check { at: Vec3, left: u32 },
    /// They fight, and know one of the two was at `seen`, `ago` steps ago.
    Fight { seen: Vec3, ago: u32 },
    /// They run for a way out, `to`.
    Flee { to: Vec3 },
    /// Their hour has come: they walk to what takes them away.
    Board { to: Vec3 },
    /// They cower where they are.
    Cower,
    /// They see and hear nothing for `left` steps, for what came from `from`. One
    /// who fought goes on with it then.
    Dazed { from: Vec3, left: u32, fights: bool },
    /// At a phone that rang, for `left` steps.
    Answer { left: u32 },
    /// Held from behind by the player `by`.
    Held { by: u8 },
    /// On the ground: `dead`, or only out.
    Down { dead: bool },
    /// Out of the place, or never to be seen again.
    Gone,
}

/// A place on a round: where, the way they face there, and for how many seconds.
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    pub at: Vec2,
    /// How high the floor is there.
    pub z: f32,
    pub facing: f32,
    pub seconds: f32,
}

pub const fn stop(x: f32, y: f32, facing: f32, seconds: f32) -> Stop {
    Stop { at: vec2(x, y), z: 0.0, facing, seconds }
}

/// The same on a floor `z` up.
pub const fn stop_up(x: f32, y: f32, z: f32, facing: f32, seconds: f32) -> Stop {
    Stop { at: vec2(x, y), z, facing, seconds }
}

impl Stop {
    pub fn on(&self) -> Vec3 {
        self.at.at_height(self.z)
    }
}

/// One of the people as a page sets them out.
#[derive(Clone, Copy, Debug)]
pub struct Role {
    pub kind: Kind,
    pub look: u8,
    pub round: &'static [Stop],
    /// Where on the round they begin.
    pub from: usize,
    /// The number of the one they keep near, while that one is where they may be.
    pub minds: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub kind: Kind,
    pub look: u8,
    /// Which of the page's roles they are.
    pub role: u8,
    pub pos: Vec2,
    /// How high their feet are, and how fast they fall.
    pub z: f32,
    pub sinks: f32,
    pub heading: f32,
    /// How far through a stride, and how fast they go, in meters a second.
    pub stride: f32,
    pub speed: f32,
    pub health: f32,
    pub mind: Mind,
    /// How sure they are of each player, 0 to 1.
    pub notice: [f32; 2],
    /// The way they still have to go.
    pub way: Vec<Vec2>,
    /// Where that is to.
    pub goes: Vec3,
    /// The stop of their round they are at or go to, and how long they stay.
    pub stop: u16,
    pub wait: u32,
    pub minds: Option<u8>,
    /// How far their gun is raised, and the way up it points.
    pub aim: f32,
    pub pitch: f32,
    /// Steps to the next shot, and shots left of a burst.
    pub until: u32,
    pub burst: u8,
    /// Steps until they have called for help, while they do.
    pub calling: Option<u32>,
    /// How far they have fallen and which way, and how far their hands are up.
    pub fall: f32,
    pub onto: f32,
    pub hands: f32,
    /// A body: whether someone found it, whether it is hidden, who drags it.
    pub found: bool,
    pub hidden: bool,
    /// Someone has their clothes.
    pub stripped: bool,
    pub dragged: Option<u8>,
    /// Steps for which both players know where they are.
    pub marked: u32,
    /// Where they were last known to be: where the page has them at first.
    pub last: Vec3,
    /// Whether a camera has shown them lying there.
    pub taped: bool,
    /// Steps they stand yet, who took a dart.
    pub drowsy: Option<u32>,
    /// Steps left of a hit that rocked them.
    pub jolt: u8,
    /// Steps their gun still kicks, and their arm is still out after a throw.
    #[serde(default)]
    pub kicks: u8,
    #[serde(default)]
    pub flings: u8,
    /// What they say just now, and what sort of mind they were of the step before.
    pub says: Option<Said>,
    pub sort: u8,
    /// Which foot is down.
    pub foot: bool,
    /// Steps they stand yet, who drank what they should not.
    pub sick: Option<u32>,
    /// How often a small noise has sent them to look, and a rock has met them.
    pub lured: u8,
    /// They have seen a body, and need no second one.
    pub grim: bool,
    pub stoned: u8,
    /// Dead of what looks like bad luck.
    pub mishap: bool,
    /// Where they fight from, behind something low, how far down they duck there, how
    /// many bursts they still fire from it, and steps until they look for another.
    pub cover: Option<Vec3>,
    pub low: f32,
    pub bursts: u8,
    pub seek: u32,
    /// Flashes they still have to throw, and what their shield still takes.
    pub flashes: u8,
    pub shield: f32,
    /// How they are seen, which no rule reads.
    pub body: Body,
}

/// What a shield takes before it goes to pieces.
/// How far round from straight ahead the plates of one in plates go.
pub const OPEN: f32 = 1.75;
pub const SHIELD: f32 = 300.0;

/// For how many steps a hit shows on one who stays up.
const JOLT: u8 = 11;
/// For how many a shot shows on who fired it, and a throw on who threw.
pub const KICKS: u8 = 9;
pub const FLINGS: u8 = 24;

impl Person {
    pub fn new(role: &Role, number: u8) -> Person {
        let at = &role.round[role.from % role.round.len()];
        Person {
            kind: role.kind,
            look: role.look,
            role: number,
            pos: at.at,
            z: at.z,
            sinks: 0.0,
            heading: at.facing,
            stride: 0.0,
            speed: 0.0,
            health: role.kind.health(),
            mind: Mind::Calm,
            notice: [0.0; 2],
            way: Vec::new(),
            goes: at.on(),
            stop: (role.from % role.round.len()) as u16,
            wait: steps(at.seconds),
            minds: role.minds,
            aim: 0.0,
            pitch: 0.0,
            until: 0,
            burst: 0,
            calling: None,
            fall: 0.0,
            onto: 1.0,
            hands: 0.0,
            found: false,
            hidden: false,
            stripped: false,
            dragged: None,
            marked: 0,
            last: role.round[role.from].on(),
            taped: false,
            drowsy: None,
            jolt: 0,
            kicks: 0,
            flings: 0,
            says: None,
            sort: 0,
            foot: false,
            sick: None,
            lured: 0,
            grim: false,
            stoned: 0,
            mishap: false,
            cover: None,
            low: 0.0,
            bursts: 0,
            seek: 0,
            flashes: 0,
            shield: if role.kind == Kind::Shield { SHIELD } else { 0.0 },
            body: Body::new(at.on(), at.facing, number),
        }
    }

    pub fn is_up(&self) -> bool {
        !matches!(self.mind, Mind::Down { .. } | Mind::Gone)
    }

    pub fn is_down(&self) -> bool {
        matches!(self.mind, Mind::Down { .. })
    }

    pub fn is_dead(&self) -> bool {
        matches!(self.mind, Mind::Down { dead: true })
    }

    /// Whether they know nothing yet of what is going on.
    pub fn is_unaware(&self) -> bool {
        matches!(self.mind, Mind::Calm | Mind::Look { .. } | Mind::Check { .. } | Mind::Answer { .. } | Mind::Board { .. })
    }

    pub fn is_dazed(&self) -> bool {
        matches!(self.mind, Mind::Dazed { .. })
    }

    /// Whether they lie there and only sleep.
    pub fn sleeps(&self) -> bool {
        matches!(self.mind, Mind::Down { dead: false })
    }

    /// Puts them off for `left` steps, for what came from `from`. One who is held
    /// stays held.
    pub fn daze(&mut self, left: u32, from: impl Stand) {
        let from = from.feet();
        let (left, fights) = match self.mind {
            Mind::Held { .. } | Mind::Down { .. } | Mind::Gone => return,
            Mind::Dazed { left: had, fights, .. } => (left.max(had), fights),
            Mind::Fight { .. } => (left, true),
            _ => (left, false),
        };
        self.mind = Mind::Dazed { from, left, fights };
        self.way.clear();
        self.calling = None;
        self.aim = 0.0;
        self.burst = 0;
    }

    /// The top of their head, while they stand.
    pub fn tall(&self) -> f32 {
        if self.mind == Mind::Cower { 1.2 } else { 1.8 - 0.62 * self.low }
    }

    /// Whether a shield is between them and what comes from `from`: not from the side
    /// or behind, nor once something has put them off.
    pub fn shielded(&self, from: impl Stand) -> bool {
        let from = from.feet().ground();
        self.shield > 0.0 && self.is_up() && !self.is_dazed() && !matches!(self.mind, Mind::Held { .. })
            && wrapped((from - self.pos).angle() - self.heading).abs() < 0.95
    }

    /// How much of a shot from `from` the plates let through.
    pub fn plates(&self, from: impl Stand, head: bool) -> f32 {
        let from = from.feet().ground();
        if self.kind != Kind::Plated {
            return 1.0;
        }
        let ahead = wrapped((from - self.pos).angle() - self.heading).abs() < OPEN;
        match (ahead, head) {
            (true, false) => 0.4,
            (true, true) => 0.6,
            (false, _) => 1.7,
        }
    }

    /// A body someone may still find.
    pub fn is_body(&self) -> bool {
        self.is_down() && !self.hidden
    }

    pub fn eye(&self) -> Vec3 {
        self.over(1.66)
    }

    pub fn chest(&self) -> Vec3 {
        self.over(1.25)
    }

    /// What they have on that lets another pass, if any.
    pub fn clothes(&self) -> Option<Outfit> {
        let outfit = self.dressed().outfit;
        (matches!(outfit, Outfit::Guard | Outfit::Staff | Outfit::Docker) && !self.stripped).then_some(outfit)
    }

    pub fn dressed(&self) -> Look {
        let look = self.known_by();
        if self.stripped { Look { outfit: Outfit::Knit, paint: Paint::Cream, ..look } } else { look }
    }

    /// The look they came in.
    pub fn known_by(&self) -> Look {
        let of = |looks: &[Look]| looks[self.look as usize % looks.len()];
        match self.kind {
            Kind::Guard => of(&GUARDS),
            Kind::Heavy | Kind::Shield | Kind::Plated => of(&HEAVIES),
            Kind::Mark => of(&MARKS),
            Kind::Guest => of(&GUESTS),
            Kind::Clerk => of(&STAFF),
        }
    }

    pub fn stance(&self) -> Stance {
        let drawn = (self.kind.is_heavy() || self.aim > 0.02 || matches!(self.mind, Mind::Fight { .. })) && self.flings == 0;
        Stance {
            heading: self.heading,
            stride: self.stride,
            speed: self.speed,
            crouch: if self.mind == Mind::Cower { 1.0 } else { self.low },
            aim: self.aim,
            pitch: self.pitch,
            hold: if drawn && self.fall == 0.0 { self.kind.hold() } else { Hold::Nothing },
            down: self.fall > 0.0,
            onto: self.onto,
            jolt: f32::from(self.jolt) / f32::from(JOLT),
            hands_up: self.hands,
            toss: f32::from(self.flings) / f32::from(FLINGS),
            flung: (f32::from(FLINGS - self.flings) / 7.0).min(1.0),
            kick: (f32::from(self.kicks) / f32::from(KICKS)).powi(2),
            ..Stance::STILL
        }
    }

    /// Walks along their way at `pace`; true once there is none left.
    pub fn go(&mut self, pace: f32) -> bool {
        while let Some(&next) = self.way.first()
            && self.pos.distance(next) < 0.22
        {
            self.way.remove(0);
        }
        let Some(&next) = self.way.first() else {
            self.speed = (self.speed - 0.12).max(0.0);
            return true;
        };
        let way = next - self.pos;
        self.speed += (pace - self.speed).clamp(-0.12, 0.09);
        self.turn_to(way.angle(), 0.13);
        // Slower while they turn round.
        let turned = wrapped(way.angle() - self.heading).abs();
        let pace = self.speed * (1.0 - (turned / 2.2).min(0.9));
        self.pos += way.normalized() * (pace * STEP).min(way.length());
        self.stride += pace * STEP / stride_length(self.speed);
        if self.stride > 1.0 {
            self.stride -= 1.0;
        }
        false
    }

    pub fn turn_to(&mut self, angle: f32, most: f32) {
        self.heading = wrapped(self.heading + wrapped(angle - self.heading).clamp(-most, most));
    }

    /// A hit that does not put them down.
    pub fn jolted(&mut self, from: impl Stand) {
        let from = from.feet().ground();
        self.jolt = JOLT;
        self.onto = if Vec2::from_angle(self.heading).dot(self.pos - from) < 0.0 { -1.0 } else { 1.0 };
    }

    /// Puts them on the ground, `from` the way they were struck.
    pub fn put_down(&mut self, dead: bool, from: impl Stand) {
        let from = from.feet().ground();
        self.mind = Mind::Down { dead };
        self.way.clear();
        self.calling = None;
        self.aim = 0.0;
        self.speed = 0.0;
        self.fall = self.fall.max(0.01);
        // Struck from ahead they go over on their back.
        self.onto = if Vec2::from_angle(self.heading).dot(self.pos - from) < 0.0 { -1.0 } else { 1.0 };
    }
}

/// An angle kept from -π to π.
pub fn wrapped(mut angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    while angle > PI {
        angle -= TAU;
    }
    while angle < -PI {
        angle += TAU;
    }
    angle
}

/// Where a shot along a line strikes one who stands at `pos`, `tall` to the top of
/// their head: how far along, 0 to 1, and whether it is the head.
pub fn struck(a: Vec3, b: Vec3, at: impl Stand, tall: f32) -> Option<(f32, bool)> {
    let (pos, z) = (at.feet().ground(), at.feet().z);
    let way = b - a;
    let head = pos.at_height(z + tall - 0.13);
    let ball = |c: Vec3, r: f32| {
        let from = a - c;
        let (aa, bb, cc) = (way.dot(way), from.dot(way), from.dot(from) - r * r);
        let inside = bb * bb - aa * cc;
        (inside >= 0.0 && aa > 1e-9).then(|| (-bb - inside.sqrt()) / aa).filter(|t| (0.0..=1.0).contains(t))
    };
    let body = enter(a, way, vec3(pos.x - 0.24, pos.y - 0.24, z + 0.1), vec3(pos.x + 0.24, pos.y + 0.24, z + tall - 0.3));
    match (ball(head, 0.15), body.map(|met| met.share)) {
        (Some(h), Some(b)) if b < h => Some((b, false)),
        (Some(h), _) => Some((h, true)),
        (None, Some(b)) => Some((b, false)),
        _ => None,
    }
}

/// Whether an eye at `eye` sees any part of one who stands at `pos`.
pub fn shows(place: &Place, leaves: &[Leaf], eye: Vec3, at: impl Stand, tall: f32) -> bool {
    [tall - 0.12, tall * 0.62].into_iter().any(|up| place.sees(eye, at.feet() + vec3(0.0, 0.0, up), leaves))
}
