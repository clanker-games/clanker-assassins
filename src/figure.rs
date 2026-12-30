//! People: how the people of this game stand, walk, crouch, aim, work and fall.
//!
//! How a body works is the engine's `people` (its A210): limbs that keep their
//! length, a foot that stays where it came down, the way from one pose to the next,
//! and going limp. What is this game's own is here: the bones as they are sculpted,
//! the numbers of the walk ([`Stance::walk`]), what the arms and the head do over it
//! ([`Stance::hold`]), how one falls ([`Body`]), and how a hand holds a gun.
//!
//! Each bone has a stiff part of `assets/people.mesh`, which `examples/people.rs`
//! writes, so a figure is some sixteen simple shapes that turn at the joints. All of
//! it is only seen: a [`Body`] is in the state, so that both machines of a match see
//! the same, and no rule reads it.

use std::sync::OnceLock;

use engine::people::{Build, Fall, Foot, Frame, Joints, Part, Stand, Step, Walk};
use engine::people::{self, turn_of};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::acts::{Act, From, Legs, Moment, To, tip};
use crate::climbs::Grasp;
use crate::place::M;

/// Units of the scene a centimeter: 8 units a meter.
pub const CM: f32 = 0.08;

/// A bone as it is sculpted: its name, the place it turns about and where it ends,
/// in centimeters from the floor between the feet, x ahead, y right and z up.
#[derive(Clone, Copy, Debug)]
pub struct Bone {
    pub name: &'static str,
    pub at: Vec3,
    pub end: Vec3,
}

const fn bone(name: &'static str, at: Vec3, end: Vec3) -> Bone {
    Bone { name, at, end }
}

pub const HIPS: usize = 0;
pub const SPINE: usize = 1;
pub const CHEST: usize = 2;
pub const NECK: usize = 3;
pub const HEAD: usize = 4;
/// The left arm's three bones, then the right's, then each leg's three.
pub const ARMS: [usize; 2] = [5, 8];
pub const LEGS: [usize; 2] = [11, 14];
pub const BONES: usize = 17;

/// Where a bone is in a pose: its place, and its turn from how it was made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub at: Vec3,
    pub turn: Turn3,
}

impl Joint {
    pub const fn new(at: Vec3, turn: Turn3) -> Joint {
        Joint { at, turn }
    }

    pub const fn rest(at: Vec3) -> Joint {
        Joint { at, turn: Turn3::NONE }
    }
}

/// The bones as the skins have them, the arms a little out from the sides.
pub const REST: [Bone; BONES] = [
    bone("hips", vec3(0.0, 0.0, 96.0), vec3(0.0, 0.0, 108.0)),
    bone("spine", vec3(0.0, 0.0, 108.0), vec3(-0.5, 0.0, 123.0)),
    bone("chest", vec3(-0.5, 0.0, 123.0), vec3(-2.0, 0.0, 149.0)),
    bone("neck", vec3(-2.0, 0.0, 149.0), vec3(-1.0, 0.0, 160.0)),
    bone("head", vec3(-1.0, 0.0, 160.0), vec3(-1.0, 0.0, 181.0)),
    bone("arm_l", vec3(-1.0, -18.0, 143.0), vec3(-1.6, -33.6, 119.0)),
    bone("fore_l", vec3(-1.6, -33.6, 119.0), vec3(1.6, -45.2, 97.0)),
    bone("hand_l", vec3(1.6, -45.2, 97.0), vec3(3.4, -51.5, 83.5)),
    bone("arm_r", vec3(-1.0, 18.0, 143.0), vec3(-1.6, 33.6, 119.0)),
    bone("fore_r", vec3(-1.6, 33.6, 119.0), vec3(1.6, 45.2, 97.0)),
    bone("hand_r", vec3(1.6, 45.2, 97.0), vec3(3.4, 51.5, 83.5)),
    bone("thigh_l", vec3(0.0, -9.0, 92.0), vec3(1.0, -10.4, 50.0)),
    bone("shin_l", vec3(1.0, -10.4, 50.0), vec3(-1.5, -11.4, 9.0)),
    bone("foot_l", vec3(-1.5, -11.4, 9.0), vec3(12.0, -13.0, 3.0)),
    bone("thigh_r", vec3(0.0, 9.0, 92.0), vec3(1.0, 10.4, 50.0)),
    bone("shin_r", vec3(1.0, 10.4, 50.0), vec3(-1.5, 11.4, 9.0)),
    bone("foot_r", vec3(-1.5, 11.4, 9.0), vec3(12.0, 13.0, 3.0)),
];

/// The same bones as the engine measures a body: the hips are where the legs begin,
/// and the back goes from there to the foot of the neck.
pub const BUILD: Build = Build {
    thigh: 42.04 * CM,
    shin: 41.09 * CM,
    ankle: 9.0 * CM,
    toe: 13.0 * CM,
    heel: 6.5 * CM,
    upper_arm: 28.63 * CM,
    forearm: 25.08 * CM,
    spine: 57.04 * CM,
    head: 22.0 * CM,
    hip_out: 9.0 * CM,
    shoulder_out: 18.0 * CM,
    shoulder_down: 6.0 * CM,
};
/// Between the hips and at the foot of the neck, as they are sculpted.
const WAIST: Vec3 = vec3(0.0, 0.0, 92.0);
const NAPE: Vec3 = vec3(-2.0, 0.0, 149.0);

/// How a figure stands: everything its pose is made from. The rules have these
/// numbers for reasons of their own, and a body is held by them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    /// The way it faces, as a 2D angle seen from above.
    pub heading: f32,
    /// How far through a stride it is, in strides, the left foot coming down at 0 and
    /// the right at a half, and how fast it goes over the ground, in meters a second.
    pub stride: f32,
    pub speed: f32,
    /// 0 upright, 1 crouched.
    pub crouch: f32,
    /// How far its arms are raised to aim, 0 to 1, and how far up it aims.
    pub aim: f32,
    pub pitch: f32,
    /// What it holds.
    pub hold: Hold,
    /// Whether it lies there or is on its way down, and the way it was sent, 1 onto
    /// its face and -1 onto its back.
    pub down: bool,
    pub onto: f32,
    /// How much of a hit that did not put it down still shows, 0 to 1.
    pub jolt: f32,
    /// How far an arm is out to work at something ahead: a lock, a body, a neck.
    pub reach: f32,
    /// Whether it is on its way through a window, with no foot on the ground.
    pub climbs: bool,
    /// What it holds on to with both hands, and how far it has come by them.
    pub grips: Option<(Grasp, f32)>,
    /// How far its right arm is up to throw, and how far through the throw it is, 0
    /// wound up and 1 let go.
    pub toss: f32,
    pub flung: f32,
    /// How far up its hands are, for one who gives up.
    pub hands_up: f32,
    /// How far the head turns from the heading, for one who looks round.
    pub look: f32,
    /// What else it is at, how far through that it is, 0 to 1, and the place that is
    /// about, in centimeters as the body sees it: ahead, to the right and over its feet.
    pub act: Act,
    pub done: f32,
    pub place: Vec3,
    /// How far its body may go up to that, in meters.
    pub clear: f32,
    /// How much of a shot of its own its arms still have in them, 0 to 1.
    pub kick: f32,
    /// What it carries.
    pub load: Load,
    /// Whether it may look at a watch or pull a cuff straight, left to itself.
    pub fidgets: bool,
}

/// What hangs from someone beside a gun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Nothing,
    /// A heavy bag across the back, its strap over a shoulder.
    Bag,
    /// A case in the left hand.
    Case,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Nothing,
    Pistol,
    Rifle,
}

/// How far a stride of both feet takes one who goes `speed` meters a second, in
/// meters: add the way gone over this to [`Stance::stride`].
pub fn stride_length(speed: f32) -> f32 {
    0.75 + speed.clamp(0.0, 6.5) * 0.36
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

const AHEAD: Vec3 = vec3(1.0, 0.0, 0.0);
const UP: Vec3 = vec3(0.0, 0.0, 1.0);
const RIGHT: Vec3 = vec3(0.0, 1.0, 0.0);
const SIDES: [f32; 2] = [-1.0, 1.0];

/// The turn of a hand that points `way`, its thumb as near to `thumb` as it goes.
fn hand_turn(way: Vec3, thumb: Vec3) -> Turn3 {
    turn_of(way * -1.0, cross(thumb, way))
}

/// `share` of the way from one turn to another, by the shorter way round.
fn between(a: Turn3, b: Turn3, share: f32) -> Turn3 {
    let t = f64::from(share);
    let same = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;
    let k = if same < 0.0 { -t } else { t };
    let q = |a: f64, b: f64| a * (1.0 - t) + b * k;
    Turn3::new(q(a.x, b.x), q(a.y, b.y), q(a.z, b.z), q(a.w, b.w)).unit().unwrap_or(b)
}

/// For each bone what takes the engine's turn of its part, which is of one that hangs
/// straight down from its joint or stands straight up on it, to the turn of ours from
/// how it was sculpted.
fn made() -> &'static [Turn3; BONES] {
    static MADE: OnceLock<[Turn3; BONES]> = OnceLock::new();
    MADE.get_or_init(|| {
        let mut made = [Turn3::NONE; BONES];
        for bone in [HIPS, SPINE, CHEST] {
            made[bone] = turn_of(NAPE - WAIST, RIGHT).inverse();
        }
        for first in ARMS.into_iter().chain(LEGS) {
            for bone in [first, first + 1] {
                made[bone] = turn_of(REST[bone].at - REST[bone].end, RIGHT).inverse();
            }
        }
        for hand in ARMS.map(|first| first + 2) {
            made[hand] = hand_turn(REST[hand].end - REST[hand].at, vec3(1.0, 0.0, 0.13)).inverse();
        }
        made
    })
}

/// How the hands are turned over what the arms do, each as seen from the body, and
/// how much of that there is: 0 for one that only hangs from its arm.
#[derive(Clone, Copy, Debug)]
struct Hands {
    way: [Vec3; 2],
    thumb: [Vec3; 2],
    sure: [f32; 2],
}

impl Hands {
    const LOOSE: Hands = Hands { way: [AHEAD; 2], thumb: [UP; 2], sure: [0.0; 2] };

    /// `share` of the way to a hand that points `way`.
    fn turn(&mut self, side: usize, way: Vec3, thumb: Vec3, share: f32) {
        let share_of = if self.sure[side] > 0.0 { share } else { 1.0 };
        self.way[side] = mix(self.way[side], way, share_of);
        self.thumb[side] = mix(self.thumb[side], thumb, share_of);
        self.sure[side] += (1.0 - self.sure[side]) * share;
    }
}

/// How the right hand is on the handle of a gun, as the gun has it: its wrist, the way
/// it points and the way its thumb is.
const PALM: [Vec3; 3] = [vec3(-7.6, 1.9, 0.6), vec3(0.93, -0.05, -0.36), vec3(0.36, 0.1, 0.93)];
/// The left hand's, under a rifle ahead of the handle, and round the right hand.
const UNDER: [Vec3; 3] = [vec3(26.0, -6.0, 2.6), vec3(0.62, 0.78, -0.05), vec3(0.78, -0.62, 0.1)];
const ROUND: [Vec3; 3] = [vec3(-5.5, -5.6, -1.2), vec3(0.86, 0.42, -0.28), vec3(0.3, 0.05, 0.95)];

impl Stance {
    pub const STILL: Stance = Stance {
        heading: 0.0,
        stride: 0.0,
        speed: 0.0,
        crouch: 0.0,
        aim: 0.0,
        pitch: 0.0,
        hold: Hold::Nothing,
        down: false,
        onto: 1.0,
        jolt: 0.0,
        reach: 0.0,
        climbs: false,
        grips: None,
        toss: 0.0,
        flung: 0.0,
        hands_up: 0.0,
        look: 0.0,
        act: Act::None,
        done: 0.0,
        place: Vec3::ZERO,
        clear: NEARS,
        kick: 0.0,
        load: Load::Nothing,
        fidgets: false,
    };

    /// A place as one sees it who stands at `at` and faces `heading`, all in meters: for
    /// [`Stance::place`].
    pub fn sees(at: Vec3, heading: f32, to: Vec3) -> Vec3 {
        Turn3::about_z(-heading).apply(to - at) * 100.0
    }

    /// What its arms are at, as a number: a change of it is one the body takes some
    /// steps over, however sudden the rules are.
    fn arms(&self) -> u16 {
        let load = self.load as u16 * 100;
        load + match () {
            _ if self.act != Act::None => 8 + self.act as u16,
            _ if self.grips.is_some() => 7,
            _ if self.climbs => 6,
            _ if self.toss > 0.0 => 4 + u16::from(self.flung > 0.0),
            _ if self.reach > 0.0 => 3,
            _ => self.hold as u16,
        }
    }

    /// How many steps that is: a throw is a jerk.
    fn takes(&self) -> u8 {
        match () {
            _ if self.act != Act::None => self.act.play().over,
            _ if self.toss > 0.0 => 4,
            _ => 9,
        }
    }

    /// Where it is in what it is at, `clock` seconds into its breath.
    fn moment(&self, clock: f32) -> Moment {
        self.act.at(self.done, clock)
    }

    /// How they go and stand: a quiet, level walk with the weight a little ahead, a
    /// long run, and both low down on bent knees. `long` is how far a stride takes
    /// them, in meters.
    fn walk(&self, long: f32) -> Walk {
        let leg = BUILD.leg();
        let cm = CM / leg;
        let run = ((self.speed - 2.2) / 2.6).clamp(0.0, 1.0);
        let crouch = ease(self.crouch);
        let aim = self.aim;
        let step = Step {
            stride: long * 100.0 * cm,
            down: 0.62 - 0.24 * run,
            ahead: 0.5 - 0.07 * run,
            wide: (7.2 + 1.5 * crouch) * cm,
            turnout: 0.05 + 0.18 * crouch + 0.1 * aim,
            lift: (7.0 + 19.0 * run) * cm,
            lift_at: 0.42,
            round: 0.0,
            kick: 0.6 + 0.75 * run - 0.25 * crouch,
            heel: -0.3 + 0.2 * run + 0.1 * crouch,
            push: 0.6 + 0.3 * run - 0.15 * crouch,
            knees_out: 0.12 + 0.35 * crouch,
            low: (3.0 + 4.0 * run + 32.0 * crouch) * cm,
            bounce: (-1.0 + 3.6 * run) * cm * (1.0 - 0.6 * crouch),
            sway: 1.8 * cm,
            drop: 0.03,
            hips_turn: 0.1 * (1.0 - 0.7 * aim),
            chest_turn: 0.13 * (1.0 - 0.7 * aim),
            lean: 0.07 + 0.19 * run + 0.3 * crouch,
            nod: 0.0,
            arms: 0.1 - 0.12 * run + 0.2 * crouch,
            arm_swing: 0.34 + 0.56 * run,
            arm_out: 0.13 + 0.04 * run,
            elbow: 0.4 + 0.95 * run + 0.6 * crouch,
            elbow_swing: 0.12 + 0.06 * run,
            hands_in: 0.08 + 0.2 * run,
        };
        let stand = Stand {
            wide: (10.2 + 4.0 * crouch + 2.5 * aim) * cm,
            apart: (5.0 + 26.0 * crouch + 10.0 * aim) * cm,
            turnout: step.turnout,
            low: (0.5 + 32.0 * crouch) * cm,
            lean: 0.03 + 0.32 * crouch,
            nod: 0.0,
            arms: 0.08 + 0.25 * crouch,
            arm_out: 0.13,
            elbow: 0.24 + 0.6 * crouch,
            breath: 0.8,
            breaths: 16.0,
            shift: 0.02,
            // Where a head looks is told by the game: it is what one hides from.
            looks: 0.0,
        };
        // One step for the speed they go at, so it is all of the walk there is.
        Walk { slow: step, fast: step, walks: 0.01, runs: 1000.0, stand, still: 0.25, turns: 10.0, gives: 0.006 }
    }

    /// One who holds on to something: hand over hand up a ladder or a pipe, along a ledge
    /// with the feet on the wall, or under a rope.
    fn hang(&self, person: &people::Person, long: f32, on: Grasp, gone: f32) -> (people::Hold, Hands) {
        let mut pose = self.walk(long).stand.pose(&BUILD, person.time);
        // In centimeters: the wall, how high the hips are, and how far the back is off it.
        let stands = matches!(on, Grasp::Ladder | Grasp::Pipe);
        let (wall, hips, back) = match on {
            Grasp::Ladder => (34.0, 88.0, 2.0),
            Grasp::Pipe => (34.0, 80.0, -6.0),
            Grasp::Ledge => (32.0, 84.0, 4.0),
            Grasp::Rope => (0.0, 96.0, -4.0),
        };
        pose.hips = vec3(back - 6.0, 0.0, hips) * CM;
        pose.neck = vec3(back + 1.0, 0.0, hips + 56.0) * CM;
        (pose.hip_right, pose.chest_right) = (RIGHT, RIGHT);
        let moment = self.moment(person.time);
        if self.act != Act::None {
            moment.bend(&mut pose);
        }
        // They look where they go, and one on a rope down it.
        let look = Turn3::about_z(self.look) * Turn3::about(RIGHT, if on == Grasp::Rope { 0.3 } else { -0.35 } + moment.key.nod);
        (pose.face, pose.crown) = (look.apply(AHEAD), look.apply(UP));
        let mut hands = Hands::LOOSE;
        for (side, sign) in SIDES.into_iter().enumerate() {
            // Each hand is still on the wall for most of its turn while the body goes by it,
            // and then goes on to the next hold.
            let turn = |half: f32| {
                let t = (gone / 1.1 + half + side as f32 * 0.5).rem_euclid(1.0);
                if t < 0.7 { 1.0 - t / 0.7 } else { ease((t - 0.7) / 0.3) }
            };
            let narrow = if on == Grasp::Pipe { 5.0 } else { 17.0 };
            let (hand, foot) = match on {
                Grasp::Ladder | Grasp::Pipe => (
                    vec3(wall - 3.0, sign * narrow, 142.0 + turn(0.0) * 46.0),
                    vec3(wall - 17.0, sign * (narrow * 0.6 + 5.0), 9.0 + turn(0.5) * 34.0),
                ),
                Grasp::Ledge => (
                    vec3(wall - 4.0, sign * (15.0 + turn(0.0) * 15.0), 170.0),
                    vec3(wall - 20.0, sign * (9.0 + turn(0.5) * 9.0), 20.0),
                ),
                Grasp::Rope => (vec3(sign * 6.0, sign * 5.0, 189.0), vec3(18.0 + sign * 5.0, sign * 9.0, 40.0)),
            };
            pose.ankles[side] = foot * CM;
            pose.feet[side] = if on == Grasp::Rope { vec3(0.7, 0.0, -0.7) } else { vec3(0.8, sign * 0.3, if stands { 0.0 } else { 0.5 }) };
            pose.knees[side] = vec3(1.0, sign * if stands { 0.9 } else { 0.5 }, 0.1);
            pose.reach(side, hand * CM, vec3(-0.5, sign * 0.8, -0.6));
            hands.turn(side, vec3(0.35, sign * -0.1, 1.0), vec3(0.2, -sign, 0.0), 1.0);
        }
        if self.act != Act::None {
            let ribs = turn_of(pose.neck - pose.hips, pose.chest_right) * made()[CHEST];
            let head_at = pose.neck + neck_turn(ribs, look).apply(REST[HEAD].at - REST[NECK].at) * CM;
            self.does(&moment, &mut pose, &mut hands, Joint::new(head_at, look));
        }
        let mut hold = people::Hold::new(u32::from(self.arms()) * 2, pose);
        hold.over = hold.over.min(9);
        (hold, hands)
    }

    /// Puts the hands to what it is at, from wherever they are without it.
    fn does(&self, moment: &Moment, pose: &mut people::Pose, hands: &mut Hands, head: Joint) {
        let ribs = turn_of(pose.neck - pose.hips, pose.chest_right) * made()[CHEST];
        for (side, sign) in SIDES.into_iter().enumerate() {
            // The hand that has a case keeps it.
            if side == 0 && self.load == Load::Case && self.grips.is_none() {
                continue;
            }
            let shoulder = pose.shoulder(&BUILD, side);
            let put = |to: &To| {
                let [way, thumb, elbow] = to.ways(sign);
                let (at, way) = match to.from {
                    From::Own => return (pose.hands[side], pose.elbows[side], hands.way[side], hands.thumb[side], hands.sure[side]),
                    From::Chest => (pose.neck + ribs.apply(REST[CHEST].at - NAPE + to.at) * CM, way),
                    From::Head => (head.at + head.turn.apply(to.at) * CM, way),
                    From::Floor => (to.at * CM, way),
                    From::Place => ((self.place + to.at) * CM, way),
                    From::Toward => {
                        let toward = self.place * CM - shoulder;
                        let toward = toward * (1.0 / toward.length().max(0.01));
                        (shoulder + toward * (to.at.x * CM), toward)
                    }
                };
                (at + moment.shakes * CM, elbow, way, thumb, 1.0)
            };
            let (a, b, share) = (put(&moment.key.hands[side]), put(&moment.then[side]), moment.share);
            // A hand that only hangs has no way of its own to come from.
            let turns = |a: Vec3, b: Vec3, sure: [f32; 2]| if sure[0] == 0.0 { b } else if sure[1] == 0.0 { a } else { mix(a, b, share) };
            hands.way[side] = turns(a.2, b.2, [a.4, b.4]);
            hands.thumb[side] = turns(a.3, b.3, [a.4, b.4]);
            hands.sure[side] = a.4 + (b.4 - a.4) * share;
            pose.reach(side, mix(a.0, b.0, share), mix(a.1, b.1, share));
        }
    }

    /// How a body that stands so is held: the engine's walk under this game's trunk,
    /// head and arms.
    fn hold(&self, person: &people::Person, long: f32) -> (people::Hold, Hands) {
        let walk = self.walk(long);
        if let Some((on, gone)) = self.grips {
            return self.hang(person, long, on, gone);
        }
        let moment = self.moment(person.time);
        let mut hold = if moment.legs != Legs::Walk {
            let stands = Stance { crouch: 0.0, aim: 0.0, ..*self }.walk(long).stand.pose(&BUILD, person.time);
            let hold = people::Hold::new(0, stands);
            if moment.legs == Legs::Stand { hold.on_feet() } else { hold }
        } else if self.climbs {
            // Over the sill, the feet drawn up under it.
            let mut pose = walk.stand.pose(&BUILD, person.time);
            for foot in &mut pose.feet {
                *foot = vec3(foot.x, foot.y, -0.5);
            }
            people::Hold::new(0, pose)
        } else {
            walk.hold(&BUILD, person)
        };
        let pose = &mut hold.pose;
        if self.jolt > 0.0 {
            // Back on their heels, or ahead, for a moment, a shoulder first.
            let by = vec3(self.onto * 10.0, 0.0, -1.0) * (self.jolt * CM);
            pose.neck = pose.neck + by;
            pose.twist(0.0, -0.3 * self.onto * self.jolt);
            pose.shift(vec3(0.0, 0.0, -4.0 * self.jolt * CM));
        }
        if self.act != Act::None {
            moment.bend(pose);
            if self.act.hugs() {
                let by = vec3((self.place.x - 32.0).clamp(0.0, 45.0), 0.0, 0.0) * CM;
                pose.shift(by);
                pose.ankles = pose.ankles.map(|ankle| ankle + by);
            }
        }
        match self.load {
            Load::Nothing => {}
            Load::Bag => tip(pose, 0.13, 0.03),
            Load::Case => tip(pose, 0.02, 0.07),
        }
        if self.kick > 0.0 {
            tip(pose, -0.05 * self.kick, 0.0);
        }

        // The head stays level and looks where it aims, down to the sights of a rifle.
        let aim = ease(self.aim);
        let lean = (pose.neck - pose.hips).x / BUILD.spine;
        let cheek = if self.hold == Hold::Rifle { aim } else { 0.0 };
        let nod = lean * 0.25 - self.pitch * (0.35 + 0.65 * self.aim) + moment.key.nod - 0.3 * self.jolt * self.onto;
        let head = Turn3::about_z(self.look + moment.key.turn) * Turn3::about(RIGHT, nod) * Turn3::about(AHEAD, -0.24 * cheek);
        (pose.face, pose.crown) = (head.apply(AHEAD), head.apply(UP));
        let ribs = turn_of(pose.neck - pose.hips, pose.chest_right) * made()[CHEST];
        let head_at = pose.neck + neck_turn(ribs, head).apply(REST[HEAD].at - REST[NECK].at) * CM;
        let nape = pose.neck;
        let on_chest = |v: Vec3| nape + ribs.apply(REST[CHEST].at - NAPE + v) * CM;

        // The gun: where its handle is and the way it points, raised to the eye.
        let (up_sin, up_cos) = trig::sin_cos(self.pitch);
        let sight = vec3(up_cos, 0.0, up_sin);
        let over = vec3(-up_sin, 0.0, up_cos);
        // A shot of its own throws it back and up.
        let kick = self.kick * aim;
        let (kick_sin, kick_cos) = trig::sin_cos(kick * if self.hold == Hold::Rifle { 0.12 } else { 0.34 });
        let (barrel, top) = (sight * kick_cos + over * kick_sin, over * kick_cos - sight * kick_sin);
        let thrown = over * (2.5 * kick) - sight * (if self.hold == Hold::Rifle { 4.5 } else { 6.0 } * kick);
        let eye = head_at + vec3(6.0, 0.0, 9.0) * CM;
        let gun = if self.hold == Hold::Rifle {
            let raised = eye + (sight * 25.0 - over * 17.5 + RIGHT * 7.0 + thrown) * CM;
            let low = on_chest(vec3(20.0, 12.0, -12.0));
            let way = mix(ribs.apply(vec3(0.72, -0.5, -0.38)), barrel, aim);
            Joint::new(mix(low, raised, aim), gun_turn(way, mix(vec3(0.3, 0.0, 1.0), top, aim)))
        } else {
            Joint::new(eye + (sight * 46.0 - over * 9.0 + RIGHT * 3.0 + thrown) * CM, gun_turn(barrel, top))
        };
        let on_gun = |[at, way, thumb]: [Vec3; 3]| (gun.at + gun.turn.apply(at) * CM, gun.turn.apply(way), gun.turn.apply(thumb));

        let mut hands = Hands::LOOSE;
        for (side, sign) in SIDES.into_iter().enumerate() {
            let shoulder = pose.shoulder(&BUILD, side);
            let (mut to, mut pole) = (pose.hands[side], pose.elbows[side]);
            let mut go = |at: Vec3, elbow: Vec3, way: Vec3, thumb: Vec3, share: f32| {
                to = mix(to, at, share);
                pole = mix(pole, elbow, share);
                hands.turn(side, way, thumb, share);
            };
            if self.hold == Hold::Rifle {
                let (at, way, thumb) = on_gun(if side == 1 { PALM } else { UNDER });
                let elbow = mix(vec3(-0.6, sign * 0.8, -0.7), vec3(-0.2, sign * 0.6, -1.0), aim);
                go(at, elbow, way, thumb, 1.0);
            } else if self.hold != Hold::Nothing || self.aim > 0.0 {
                let (at, way, thumb) = on_gun(if side == 1 { PALM } else { ROUND });
                go(at, vec3(-0.25, sign * 0.75, -1.0), way, thumb, if side == 1 { aim } else { ease(aim * 1.6 - 0.6) });
            }
            if self.reach > 0.0 {
                let at = on_chest(vec3(48.0, sign * 8.0, 2.0));
                go(at, vec3(-0.3, sign * 0.7, -1.0), vec3(1.0, sign * -0.25, 0.1), vec3(0.0, sign * -0.4, 1.0), ease(self.reach));
            }
            if self.toss > 0.0 {
                // The right hand back behind the ear, then out ahead; the left points.
                let flung = ease(self.flung);
                let back = if side == 1 { vec3(-20.0, 17.0, 26.0) } else { vec3(34.0, 2.0, 6.0) };
                let ahead = if side == 1 { vec3(46.0, -6.0, 2.0) } else { vec3(4.0, -12.0, -40.0) };
                let way = mix(vec3(-0.3, sign * -0.2, 1.0), vec3(1.0, 0.0, -0.2), flung);
                let share = ease(self.toss) * if side == 1 { 1.0 } else { 0.7 };
                go(shoulder + mix(back, ahead, flung) * CM, vec3(0.1, sign, -0.6), way, vec3(-0.2, -sign, 0.3), share);
            }
            if self.hands_up > 0.0 {
                let at = head_at + vec3(7.0, sign * 25.0, 14.0) * CM;
                go(at, vec3(0.1, sign, -0.8), vec3(0.1, sign * 0.05, 1.0), vec3(0.1, -sign, 0.0), ease(self.hands_up));
            }
            if side == 0 && self.load != Load::Nothing && self.hold != Hold::Rifle {
                if self.load == Load::Bag {
                    // On the strap, but for a gun that wants both hands.
                    go(on_chest(vec3(15.0, -11.0, 9.0)), vec3(0.0, -0.5, -1.0), vec3(-0.2, 0.3, 1.0), vec3(-0.6, 0.8, 0.0), 1.0 - aim);
                } else {
                    go(shoulder + vec3(2.0, -9.0, -51.0) * CM, vec3(-1.0, -0.3, 0.0), vec3(0.1, 0.0, -1.0), AHEAD, 1.0);
                }
            }
            pose.reach(side, to, pole);
        }
        if self.act != Act::None {
            self.does(&moment, pose, &mut hands, Joint::new(head_at, head));
        }
        // Each thing the arms do is a move of its own to the engine, standing and going.
        let walks = u32::from(hold.key == people::Hold::WALKS);
        hold.key = u32::from(self.arms()) * 2 + walks;
        hold.over = if self.act == Act::None { hold.over.min(u16::from(self.takes())) } else { u16::from(self.takes()) };
        (hold, hands)
    }
}

/// The turn of a gun that points `way`, its top as near to `top` as it goes.
fn gun_turn(way: Vec3, top: Vec3) -> Turn3 {
    turn_of(cross(way, cross(top, way)), cross(top, way))
}

/// The neck, which goes some of the way with the head and some with the chest.
fn neck_turn(ribs: Turn3, head: Turn3) -> Turn3 {
    between(ribs, head, 0.5)
}

/// A pose to draw: a joint a bone, from the figure's own place, and where what the
/// right hand holds is held.
#[derive(Clone, Debug)]
pub struct Pose {
    pub joints: Vec<Joint>,
    pub grip: Joint,
}

impl Pose {
    /// A hand, the left 0 or the right, as its thumb, its palm and its fingers have it: x
    /// is the way of the thumb, y the way out of the palm, less than 0 for the right one,
    /// and z back from the fingers.
    pub fn palm(&self, side: usize) -> Joint {
        let hand = self.joints[ARMS[side] + 2];
        Joint::new(hand.at, hand.turn * made()[ARMS[side] + 2].inverse())
    }

    /// Our bones on the engine's joints, seen from `at`. The hands are as `hands` has
    /// them in `frame`.
    fn of(body: &Joints, hands: &Hands, frame: &Frame, at: Vec3) -> Pose {
        let bones = body.bones(&BUILD);
        let turn = |part: Part, bone: usize| bones[part as usize].turn * made()[bone];
        let ribs = turn(Part::Chest, CHEST);
        // The hips go with the back, and a little with the legs.
        let thighs = [0, 1].map(|side| body.hip_joints[side] - body.knees[side]);
        let legs = (thighs[0] + thighs[1]) * (0.5 / BUILD.thigh);
        let back = (body.neck - body.hips) * (1.0 / BUILD.spine);
        let hips = turn_of(back + legs * 0.25, body.hip_right);
        let head = turn_of(body.crown, cross(body.crown, body.face));
        let neck = neck_turn(ribs, head);

        let mut joints = vec![Joint::rest(Vec3::ZERO); BONES];
        joints[HIPS] = Joint::new(body.hips + hips.apply(REST[HIPS].at - WAIST) * CM, hips);
        for bone in [SPINE, CHEST] {
            joints[bone] = Joint::new(body.neck + ribs.apply(REST[bone].at - NAPE) * CM, ribs);
        }
        joints[NECK] = Joint::new(body.neck, neck);
        joints[HEAD] = Joint::new(body.neck + neck.apply(REST[HEAD].at - REST[NECK].at) * CM, head);
        for side in 0..2 {
            let arm = ARMS[side];
            joints[arm] = Joint::new(body.shoulders[side], turn([Part::UpperArmLeft, Part::UpperArmRight][side], arm));
            joints[arm + 1] = Joint::new(body.elbows[side], turn([Part::ForearmLeft, Part::ForearmRight][side], arm + 1));
            let hangs = joints[arm + 1].turn;
            let sure = hands.sure[side];
            let set = hand_turn(frame.way(hands.way[side]), frame.way(hands.thumb[side])) * made()[arm + 2];
            let hand = if sure > 0.0 { between(hangs, set, sure) } else { hangs };
            joints[arm + 2] = Joint::new(body.wrists[side], hand);
            let leg = LEGS[side];
            joints[leg] = Joint::new(body.hip_joints[side], turn([Part::ThighLeft, Part::ThighRight][side], leg));
            joints[leg + 1] = Joint::new(body.knees[side], turn([Part::ShinLeft, Part::ShinRight][side], leg + 1));
            joints[leg + 2] = Joint::new(body.ankles[side], turn([Part::FootLeft, Part::FootRight][side], leg + 2));
        }
        // What the right hand holds goes where that hand does.
        let hand = joints[ARMS[1] + 2];
        let gun = (hand_turn(PALM[1], PALM[2]) * made()[ARMS[1] + 2]).inverse();
        let grip = Joint::new(hand.at - (hand.turn * gun).apply(PALM[0]) * CM, hand.turn * gun);
        let mut pose = Pose { joints, grip };
        for joint in pose.joints.iter_mut().chain([&mut pose.grip]) {
            joint.at = joint.at - at;
        }
        pose
    }
}

/// The bones of a figure that stands as `s` says, `clock` seconds into its breath, for
/// a picture with no one behind it: before the book, or on a balcony.
pub fn pose(s: &Stance, clock: f32) -> Pose {
    let long = stride_length(s.speed);
    let mut person = people::Person::new(&BUILD, &s.walk(long), Vec3::ZERO, s.heading);
    (person.time, person.phase) = (clock, s.stride.rem_euclid(1.0));
    person.go = vec2(s.speed * M, 0.0);
    let (hold, hands) = s.hold(&person, long);
    let frame = Frame::level(Vec3::ZERO, s.heading);
    Pose::of(&Joints::of(&BUILD, &hold.pose, &frame), &hands, &frame, Vec3::ZERO)
}

/// How fast one who is put down goes the way they fall, in meters a second, onto their
/// face and onto their back, and how fast they tip, in radians a second.
const THROWN: [f32; 2] = [0.0, -0.5];
const TIPS: f32 = 2.6;
/// What falls, in the scene's units a second each second.
const GRAVITY: f32 = 9.8 * M;
/// The most of a crouch that is gone down or up in a step, and of the way a gun is
/// raised.
const DUCKS: f32 = 0.1;
const RAISES: f32 = 0.12;
/// The most the hips go down in a step.
const SINKS: f32 = 0.045 * M;
/// How far a foot on the ground is let be from where it should be, in legs.
const LEFT: f32 = 0.3;
/// Steps it takes to get up.
const RISES: u16 = 26;
/// Steps a body lies still before it is left as it is.
const RESTS: u8 = 20;

/// What a body goes on to by itself after an act that got so far, and for how many steps.
const AFTER: [(Act, Act, f32); 6] = [
    (Act::Shove, Act::Shoved, 0.6),
    (Act::Push, Act::Pushed, 0.8),
    (Act::Pull, Act::Pulled, 0.8),
    (Act::Leap, Act::Pinned, 0.7),
    (Act::Fall, Act::Land, 0.12),
    (Act::Flail, Act::Land, 0.0),
];

fn lasts(after: Act) -> u8 {
    match after {
        Act::Shoved => 18,
        Act::Pushed => 70,
        Act::Pulled => 44,
        Act::Pinned => 34,
        _ => 22,
    }
}

/// How far a body goes up to what it works on, at the most, and in a step, in meters.
pub const NEARS: f32 = 1.4;
const GOES: f32 = 0.045;

/// How much of the way back to where the rules have them one who goes down is thrown in a
/// second, who is on the ground in half of one.
const BACK: f32 = 2.0;

/// Steps one stands about before a hand finds something to do, and how long that takes.
const WAITS: u16 = 420;
const FIDGETS: u16 = 170;

/// A body as it is seen, step by step: where each foot is, what is left of how it was
/// held before, and how it lies. It follows what the rules say and tells them nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Body {
    person: people::Person,
    /// How far through a stride it was in the last step, and how far one takes it, in
    /// meters.
    stride: f32,
    long: f32,
    /// How far down it is in a crouch and how far its gun is up, which it takes some
    /// steps to however sudden the rules are, and the same of its arms: what they are at,
    /// and steps since that began.
    crouch: f32,
    aim: f32,
    arms: u16,
    since: u8,
    /// What the rules had it at in the last step and how far through, and what comes
    /// after that by itself: the arms still out after a push, the knees that take a fall.
    last: (Act, f32),
    after: (Act, u8),
    /// How far it has gone up to what it works on from where the rules have it, in meters.
    near: Vec2,
    /// Steps it has had nothing to do, and how often it has found something.
    idle: u16,
    fidgets: u8,
    /// Steps it has lain still, and those until it is up again.
    still: u8,
    rises: u16,
}

/// What is solid to one who falls: for a round thing of a radius that goes from one
/// place to another, where it is stopped and the way out, all in the scene's units.
pub type Meets<'a> = &'a dyn Fn(Vec3, Vec3, f32) -> Option<(Vec3, Vec3)>;

impl Body {
    /// One who stands at `at`, in meters, breathing out of step with the rest.
    pub fn new(at: Vec3, heading: f32, number: u8) -> Body {
        let s = Stance { heading, ..Stance::STILL };
        let long = stride_length(0.0);
        let mut person = people::Person::new(&BUILD, &s.walk(long), at * M, heading);
        person.time = f32::from(number) * 1.7;
        Body { person, stride: 0.0, long, crouch: 0.0, aim: 0.0, arms: 0, since: u8::MAX, last: (Act::None, 0.0), after: (Act::None, 0), near: Vec2::ZERO, idle: u16::from(number) * 37, fidgets: number, still: 0, rises: 0 }
    }

    /// Where its wrists are, in the scene's units.
    pub fn wrists(&self) -> [Vec3; 2] {
        self.person.joints(&BUILD).wrists
    }

    /// Whether it has fallen and lies as it will.
    pub fn is_at_rest(&self) -> bool {
        self.person.key == people::Hold::LIES && self.person.limp.is_none()
    }

    /// Whether a foot, the left one 0, is on the ground, and where its sole is.
    pub fn sole(&self, side: usize) -> (bool, Vec3) {
        (self.person.stands_on(side), self.person.sole(side))
    }

    /// Goes on by a step: `s` is how the rules have it now and `at`, in meters, where
    /// between its feet. One who is down and dragged is held by the wrists at `held`.
    pub fn step(&mut self, s: &Stance, at: Vec3, held: Option<[Vec3; 2]>, meets: Meets) {
        if s.down {
            self.near = Vec2::ZERO;
            self.lie(s, at * M, held, meets);
            return;
        }
        // Up to what their hands are to be at, which the rules let them do from further off.
        let short = s.act.reach().map_or(0.0, |reach| ((s.place.x - reach) / 100.0).clamp(0.0, s.clear));
        let off = Vec2::from_angle(s.heading) * short - self.near;
        self.near += off * (GOES / off.length().max(GOES));
        let feet = (at + self.near.at_height(0.0)) * M;
        if self.person.key == people::Hold::LIES {
            self.person.gets_up(&BUILD);
            self.rises = RISES;
        }
        self.rises = self.rises.saturating_sub(1);
        let moved = (feet - self.person.feet).length() / M;
        if moved > 1.5 {
            self.person.put(feet, s.heading);
        }
        self.crouch += (s.crouch - self.crouch).clamp(-DUCKS, DUCKS);
        self.aim += (s.aim - self.aim).clamp(-RAISES, RAISES);
        self.goes_on(s);
        let s = &self.seen(s);
        self.since = if s.arms() == self.arms { self.since.saturating_add(1) } else { 0 };
        self.arms = s.arms();
        // As far as a stride of the rules takes them, whatever that is worked by.
        let plain = stride_length(s.speed);
        let gone = (s.stride - self.stride).rem_euclid(1.0);
        let long = if gone > 1e-3 && gone < 0.2 { (moved / gone).clamp(0.55 * plain, 1.3 * plain) } else { plain };
        self.long += (long - self.long) * 0.2;
        self.stride = s.stride;
        self.person.goes(&BUILD, &s.walk(self.long), feet, s.heading);
        // A foot comes down as the rules have it heard.
        self.person.phase = s.stride.rem_euclid(1.0);
        let (mut hold, _) = s.hold(&self.person, self.long);
        hold.over = hold.over.max(self.rises);
        // One who turns aside at once does not wait for the foot they left behind: it is
        // let go of the ground, and takes a quick step to where it should be.
        let frame = Frame::level(feet, s.heading);
        let goes = frame.way(self.person.go.at_height(0.0)).ground().normalized();
        for side in 0..2 {
            let off = (frame.place(hold.pose.ankles[side]) - self.person.sole(side)).ground();
            let left = off.length() > LEFT * BUILD.leg() && off.dot(goes) > -0.05 * BUILD.leg();
            if left && hold.feet[side] == Foot::Down && self.person.stands_on(side) {
                hold.feet[side] = Foot::Free;
            }
        }
        let was = self.person.clone();
        self.person.hold(&BUILD, &hold, |_| Some(feet.z));
        let (high, now) = (was.shown().0.hips.z, self.person.shown().0.hips.z);
        if high - now > SINKS {
            // Nor is one pulled down at once by a leg that is too short for where its foot
            // came down: that foot is let go as well.
            let far = |side: usize| if self.person.stands_on(side) { (self.person.sole(side) - feet).ground().length() } else { -1.0 };
            let side = usize::from(far(1) > far(0));
            hold.feet[side] = Foot::Free;
            self.person = was;
            self.person.hold(&BUILD, &hold, |_| Some(feet.z));
        }
    }

    /// What it does of itself, once the rules have nothing for it.
    fn goes_on(&mut self, s: &Stance) {
        let (was, done) = std::mem::replace(&mut self.last, (s.act, s.done));
        // One who hangs there looks after whom they pulled over, until they go on.
        let hung = s.grips.is_some() && s.speed < 0.05 && (was == Act::Pull && done >= 0.8 || self.after.0 == Act::Pulled);
        let free = s.act == Act::None && (hung || s.grips.is_none() && !s.climbs) && s.toss == 0.0 && s.hands_up == 0.0;
        if !free {
            (self.after, self.idle) = ((Act::None, 0), 0);
            return;
        }
        let next = AFTER.iter().find(|(before, _, from)| was == *before && done >= *from);
        self.after = match next {
            Some((_, then, _)) => (*then, 1),
            None if self.after.0 != Act::None && self.after.1 < lasts(self.after.0) => (self.after.0, self.after.1 + 1),
            None => (Act::None, 0),
        };
        // No one stays on a knee who wants to be off.
        if s.speed > 0.6 && self.after.0 == Act::Pinned {
            self.after = (Act::None, 0);
        }
        // Nor does anything keep the hands from a gun that is wanted.
        if (s.aim > 0.0 || s.kick > 0.0) && !self.after.0.spares_guns() {
            self.after = (Act::None, 0);
        }
        let waits = s.fidgets && s.speed < 0.05 && s.crouch < 0.05 && s.hold == Hold::Nothing && s.jolt == 0.0 && self.after.0 == Act::None;
        self.idle = if waits { self.idle + 1 } else { 0 };
        if self.idle >= WAITS + FIDGETS {
            (self.idle, self.fidgets) = (0, self.fidgets.wrapping_add(1));
        }
    }

    /// How it is seen that stands as `s` in the last step: the rules' numbers as the body
    /// has got to them, and what it does beside them.
    pub fn seen(&self, s: &Stance) -> Stance {
        let (act, done) = match () {
            _ if s.act != Act::None => (s.act, s.done),
            _ if self.after.0 != Act::None => (self.after.0, f32::from(self.after.1) / f32::from(lasts(self.after.0))),
            _ if self.idle >= WAITS => {
                let act = [Act::Neck, Act::Checks, Act::Cuffs][usize::from(self.fidgets) % 3];
                (act, f32::from(self.idle - WAITS) / f32::from(FIDGETS))
            }
            _ => (Act::None, 0.0),
        };
        // A gun is out of hands that have something else in them.
        let hold = if s.act == act || act.spares_guns() { s.hold } else { Hold::Nothing };
        let place = s.place - Turn3::about_z(-s.heading).apply(self.near.at_height(0.0)) * 100.0;
        Stance { crouch: self.crouch, aim: self.aim, act, done, hold, place, ..*s }
    }

    /// What it is seen at, and how far through that it is.
    pub fn act(&self, s: &Stance) -> (Act, f32) {
        let s = self.seen(s);
        if s.down {
            return (Act::None, 0.0);
        }
        (s.act, s.act.at(s.done, self.person.time).key.at)
    }

    /// How one goes down: over, and a little aside and round, no two alike. They
    /// lie about where they stood, which is where the rules have them.
    /// One who had gone up to something falls back to there.
    fn thrown(&self, s: &Stance, feet: Vec3) -> Fall {
        let own = trig::sin((self.person.time * 0.37).fract() * std::f32::consts::TAU);
        let way = Vec2::from_angle(s.heading + own * 0.35) * s.onto;
        let back = if s.onto > 0.0 { THROWN[0] } else { THROWN[1] };
        let over = vec3(-way.y, way.x, 0.0) * TIPS;
        Fall { vel: (way * (back * M) + (feet - self.person.feet).ground() * BACK).at_height(0.0), spin: over + vec3(0.0, 0.0, own * 1.5), stiff: 0.0 }
    }

    /// A step of one who falls or lies there.
    fn lie(&mut self, s: &Stance, feet: Vec3, held: Option<[Vec3; 2]>, meets: Meets) {
        if self.is_at_rest() && held.is_none() {
            return;
        }
        if self.person.limp.is_none() {
            let first = self.person.key != people::Hold::LIES;
            let fall = if first { self.thrown(s, feet) } else { Fall::over(Vec3::ZERO, 0.0) };
            self.person.falls(&BUILD, &fall);
            self.still = 0;
        }
        // The points of a limp body are a head, then its shoulders, hips, elbows, hands,
        // knees and feet. One who is held is led by them: a hand is wherever that takes
        // it, and the rest keeps to how the rules have it lie, each a little at a time.
        let points = self.person.limp.as_ref().map(|limp| *limp.points());
        let led = |from: Vec3, to: Vec3| {
            let (held, points) = held.zip(points)?;
            let toward = |way: Vec3, most: f32| way * (most / way.length().max(most));
            if let Some(side) = points[7..9].iter().position(|hand| *hand == from) {
                return Some((from + toward(held[side] - from, 0.45), true));
            }
            // The hips are where it is, and the feet out behind.
            let behind = if points[3..5].contains(&from) { 0.0 } else if points[11..13].contains(&from) { 0.85 * M } else { return None };
            let at = feet.ground() - Vec2::from_angle(s.heading) * behind;
            Some((to + toward((at - from.ground()).at_height(0.0) * 0.12, 0.22), false))
        };
        let gone = |from: Vec3, to: Vec3, thick: f32| match led(from, to) {
            Some((at, true)) => Some((at, UP)),
            Some((at, false)) => meets(from, at, thick).or(Some((at, UP))),
            None => meets(from, to, thick),
        };
        self.person.lies(&BUILD, GRAVITY, gone);
        let still = self.person.limp.as_ref().is_some_and(|limp| limp.is_still(&BUILD));
        self.still = if still && held.is_none() { self.still + 1 } else { 0 };
        if self.still >= RESTS {
            self.person.limp = None;
        }
    }

    /// Its bones to draw, from `at`, in meters: `s` as in the last step.
    pub fn pose(&self, s: &Stance, at: Vec3) -> Pose {
        let (_, frame) = self.person.shown();
        let mut hands = Hands::LOOSE;
        if !s.down {
            hands = self.seen(s).hold(&self.person, self.long).1;
            // They turn as the arms get there.
            let there = ease(f32::from(self.since) / f32::from(s.takes()));
            hands.sure = hands.sure.map(|sure| sure * there);
        }
        Pose::of(&self.person.joints(&BUILD), &hands, frame, at * M)
    }
}
