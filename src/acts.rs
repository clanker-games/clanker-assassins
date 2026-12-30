//! What a body is seen to do beside standing, walking and aiming: a lock picked on one
//! knee, an arm about a neck, a wall gone over, a guard who smokes at his post. Each is an
//! [`Act`], and each act a few poses along the time it takes, written as numbers in
//! [`Act::play`]. The rules say which it is and how far along; nothing here tells them
//! anything. `figure` holds a body so, and `World::seen_as` is who does what when.

use std::f32::consts::TAU;

use engine::people::Pose;
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{BUILD, CM};

/// What someone is at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum Act {
    #[default]
    None,
    // The two who play, with their hands.
    Revive,
    Choke,
    Shove,
    Shoved,
    Push,
    Pushed,
    Pull,
    Pulled,
    Pick,
    Force,
    ForceHung,
    Drill,
    Fix,
    Take,
    Lift,
    Light,
    Grab,
    Drag,
    Drop,
    Hide,
    Arm,
    Fill,
    Finish,
    Dress,
    Tin,
    Pour,
    Winch,
    Fuses,
    Mend,
    MendFriend,
    Stoop,
    SetDown,
    Point,
    Beckon,
    Plan,
    Blind,
    Hurt,
    Kneeling,
    Reload,
    ReloadLong,
    LoadOne,
    // And with all of them.
    Vault,
    Scale,
    MountLow,
    MountHigh,
    Over,
    Lower,
    Sill,
    Leap,
    Pinned,
    Fall,
    Flail,
    Land,
    // What one does who has nothing to do.
    Checks,
    Cuffs,
    Neck,
    // Everyone else.
    Behind,
    Crossed,
    Belt,
    Smoke,
    Watch,
    Drink,
    Chin,
    Hip,
    Minder,
    Wipe,
    Board,
    Talk,
    Listen,
    Wary,
    Search,
    Radio,
    Phone,
    Shock,
    Held,
    Dazed,
    Drowsy,
    Sick,
    CowerHead,
    CowerEars,
    CowerBegs,
    Panic,
    Shields,
    Stamp,
    Switches,
    Bolt,
}

/// What a hand is put to, in centimeters: `x` ahead, `y` to the right and `z` up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum From {
    /// Nothing: it does what it would without the act.
    Own,
    /// The ribs, 26 under the foot of the neck, however they lean.
    Chest,
    /// The top of the neck, as the head turns.
    Head,
    /// Between the feet.
    Floor,
    /// The place the act is about, [`crate::figure::Stance::place`].
    Place,
    /// So far from the shoulder toward that place.
    Toward,
}

/// Where a hand goes and how it is held. What is left at nothing is as a hand comes
/// there by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct To {
    pub from: From,
    pub at: Vec3,
    pub way: Vec3,
    pub thumb: Vec3,
    pub elbow: Vec3,
}

const NO: Vec3 = Vec3::ZERO;
const OWN: To = To { from: From::Own, at: NO, way: NO, thumb: NO, elbow: NO };

const fn to(from: From, x: f32, y: f32, z: f32) -> To {
    To { from, at: vec3(x, y, z), way: NO, thumb: NO, elbow: NO }
}

const fn chest(x: f32, y: f32, z: f32) -> To {
    to(From::Chest, x, y, z)
}

const fn head(x: f32, y: f32, z: f32) -> To {
    to(From::Head, x, y, z)
}

const fn floor(x: f32, y: f32, z: f32) -> To {
    to(From::Floor, x, y, z)
}

const fn place(x: f32, y: f32, z: f32) -> To {
    to(From::Place, x, y, z)
}

impl To {
    const fn way(mut self, x: f32, y: f32, z: f32) -> To {
        self.way = vec3(x, y, z);
        self
    }

    const fn thumb(mut self, x: f32, y: f32, z: f32) -> To {
        self.thumb = vec3(x, y, z);
        self
    }

    const fn elbow(mut self, x: f32, y: f32, z: f32) -> To {
        self.elbow = vec3(x, y, z);
        self
    }

    /// The way it points, its thumb and its elbow, of the hand at `side`, -1 the left.
    pub fn ways(&self, side: f32) -> [Vec3; 3] {
        let or = |given: Vec3, own: Vec3| if given == NO { own } else { given };
        [or(self.way, vec3(1.0, side * -0.25, 0.1)), or(self.thumb, vec3(0.0, side * -0.4, 1.0)), or(self.elbow, vec3(-0.3, side * 0.7, -1.0))]
    }
}

const fn over(v: Vec3) -> Vec3 {
    vec3(v.x, -v.y, v.z)
}

/// Both hands, the left as the right one is.
const fn both(right: To) -> [To; 2] {
    [To { from: right.from, at: over(right.at), way: over(right.way), thumb: over(right.thumb), elbow: over(right.elbow) }, right]
}

/// A body at a moment of an act.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    /// When, of the whole act.
    pub at: f32,
    /// The hips: how far from where they are as one goes or stands, or, where the act has
    /// the legs, from the floor between the feet.
    pub hips: Vec3,
    /// How far the trunk leans ahead and to the right and turns its left side ahead, and
    /// how far the head nods and turns to the right, in radians.
    pub lean: f32,
    pub aside: f32,
    pub twist: f32,
    pub nod: f32,
    pub turn: f32,
    pub hands: [To; 2],
    /// Where the feet are, where the act has them, and how far their toes are down.
    pub feet: [Vec3; 2],
    pub toes: [f32; 2],
}

/// Who has the legs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Legs {
    /// The walk: the act goes on over it.
    Walk,
    /// The act, with both feet on the ground.
    Stand,
    /// The act, and nothing bears them.
    Air,
}

/// How an act goes.
#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub keys: &'static [Key],
    pub legs: Legs,
    /// Seconds after which it begins again, or 0 for one the rules have the time of.
    pub round: f32,
    /// How far the hands shake, in centimeters, how far the trunk sways, in radians, and
    /// how often a second.
    pub shakes: Vec3,
    pub sways: f32,
    pub beats: f32,
    /// Steps it takes to come to it from anything else.
    pub over: u8,
}

const K: Key = Key { at: 0.0, hips: NO, lean: 0.0, aside: 0.0, twist: 0.0, nod: 0.0, turn: 0.0, hands: [OWN; 2], feet: [NO; 2], toes: [0.0; 2] };
/// On the left foot and the right knee, on both feet low down, and upright.
const KNEEL: Key = Key { hips: vec3(-6.0, 0.0, 52.0), lean: 0.2, feet: [vec3(32.0, -13.0, 0.0), vec3(-46.0, 12.0, 0.0)], toes: [0.0, 1.15], ..K };
const SQUAT: Key = Key { hips: vec3(-12.0, 0.0, 58.0), lean: 0.8, feet: [vec3(10.0, -15.0, 0.0), vec3(-10.0, 15.0, 0.0)], ..K };
const STAND: Key = Key { hips: vec3(0.0, 0.0, 89.0), feet: SQUAT.feet, ..K };
/// In the air, the legs a little drawn up.
const AIR: Key = Key { hips: vec3(0.0, 0.0, 88.0), feet: [vec3(12.0, -11.0, 18.0), vec3(-8.0, 11.0, 14.0)], toes: [0.5, 0.6], ..K };

const PLAY: Play = Play { keys: &[K], legs: Legs::Walk, round: 0.0, shakes: NO, sways: 0.0, beats: 1.0, over: 9 };
const ON_FEET: Play = Play { legs: Legs::Stand, over: 12, ..PLAY };
const IN_AIR: Play = Play { legs: Legs::Air, over: 6, ..PLAY };
/// What one does while nothing is up is come to slowly.
const IDLE: Play = Play { over: 22, ..PLAY };

impl Act {
    pub const ALL: [Act; 87] = [
        Act::None, Act::Revive, Act::Choke, Act::Shove, Act::Shoved, Act::Push, Act::Pushed, Act::Pull, Act::Pulled, Act::Pick, Act::Force, Act::ForceHung,
        Act::Drill, Act::Fix, Act::Take, Act::Lift, Act::Light, Act::Grab, Act::Drag, Act::Drop, Act::Hide, Act::Arm, Act::Fill, Act::Finish, Act::Dress,
        Act::Tin, Act::Pour, Act::Winch, Act::Fuses, Act::Mend, Act::MendFriend, Act::Stoop, Act::SetDown, Act::Point, Act::Beckon, Act::Plan, Act::Blind,
        Act::Hurt, Act::Kneeling, Act::Reload, Act::ReloadLong, Act::LoadOne, Act::Vault, Act::Scale, Act::MountLow, Act::MountHigh, Act::Over, Act::Lower, Act::Sill, Act::Leap, Act::Pinned, Act::Fall,
        Act::Flail, Act::Land, Act::Checks, Act::Cuffs, Act::Neck, Act::Behind, Act::Crossed, Act::Belt, Act::Smoke, Act::Watch, Act::Drink, Act::Chin,
        Act::Hip, Act::Minder, Act::Wipe, Act::Board, Act::Talk, Act::Listen, Act::Wary, Act::Search, Act::Radio, Act::Phone, Act::Shock, Act::Held,
        Act::Dazed, Act::Drowsy, Act::Sick, Act::CowerHead, Act::CowerEars, Act::CowerBegs, Act::Panic, Act::Shields, Act::Stamp, Act::Switches, Act::Bolt,
    ];

    pub fn play(self) -> &'static Play {
        match self {
            Act::None => &PLAY,
            // On a knee before them, a hand on the shoulder and one on where it bleeds, which
            // are as high as they are: on their knees, or flat on the ground.
            Act::Revive => const { &Play {
                keys: &[
                    Key { lean: 0.5, nod: 0.25, hands: [place(-14.0, -12.0, 12.0), place(-16.0, 9.0, -14.0).way(0.7, -0.7, 0.0)], ..KNEEL },
                    Key { at: 0.4, lean: 0.55, nod: 0.3, twist: 0.12, hands: [place(-14.0, -12.0, 12.0), place(-14.0, 5.0, -10.0).way(0.7, -0.7, 0.0)], ..KNEEL },
                    Key { at: 0.86, lean: 0.5, nod: 0.25, hands: [place(-14.0, -12.0, 12.0), place(-16.0, 9.0, -14.0).way(0.7, -0.7, 0.0)], ..KNEEL },
                    Key { at: 1.0, lean: 0.35, nod: 0.1, hands: [place(-16.0, -13.0, 16.0), place(-18.0, 13.0, 10.0)], ..KNEEL },
                ],
                shakes: vec3(0.6, 1.4, 1.4),
                sways: 0.03,
                beats: 1.7,
                ..ON_FEET
            } },
            // The right arm about the neck, the left hand on it, and down with them.
            Act::Choke => const { &Play {
                keys: &[
                    Key { hips: vec3(-4.0, 0.0, 84.0), lean: -0.04, nod: 0.1, turn: -0.2, hands: GRIPS, feet: [vec3(16.0, -17.0, 0.0), vec3(-24.0, 17.0, 0.0)], toes: [0.0, 0.3], ..K },
                    Key { at: 0.55, hips: vec3(-10.0, 0.0, 82.0), lean: -0.16, nod: 0.15, turn: -0.3, hands: GRIPS, feet: [vec3(16.0, -17.0, 0.0), vec3(-24.0, 17.0, 0.0)], toes: [0.0, 0.3], ..K },
                    Key { at: 1.0, hips: vec3(-10.0, 0.0, 66.0), lean: 0.12, nod: 0.3, turn: -0.2, hands: GRIPS, feet: [vec3(16.0, -17.0, 0.0), vec3(-24.0, 17.0, 0.0)], toes: [0.0, 0.5], ..K },
                ],
                shakes: vec3(1.2, 1.6, 0.6),
                sways: 0.03,
                beats: 2.6,
                over: 8,
                ..ON_FEET
            } },
            Act::Shove => const { &Play { keys: &[Key { lean: -0.06, hands: both(chest(12.0, 15.0, 6.0).way(0.5, 0.0, 0.9)), ..K }], over: 4, ..PLAY } },
            Act::Shoved => const { &Play {
                keys: &[
                    Key { lean: -0.06, hands: both(chest(14.0, 14.0, 6.0).way(0.5, 0.0, 0.9)), ..K },
                    Key { at: 0.22, hips: vec3(12.0, 0.0, -7.0), lean: 0.4, hands: both(chest(53.0, 9.0, 8.0).way(0.5, 0.0, 0.9)), ..K },
                    Key { at: 0.55, hips: vec3(12.0, 0.0, -7.0), lean: 0.36, hands: both(chest(52.0, 9.0, 6.0).way(0.5, 0.0, 0.9)), ..K },
                    Key { at: 1.0, ..K },
                ],
                over: 3,
                ..PLAY
            } },
            Act::Push => const { &Play {
                keys: &[
                    Key { hips: vec3(0.0, 0.0, -5.0), lean: 0.08, hands: both(chest(18.0, 13.0, 6.0).way(0.5, 0.0, 0.9)), ..K },
                    Key { at: 0.7, hips: vec3(-3.0, 0.0, -7.0), lean: 0.02, hands: both(chest(15.0, 14.0, 6.0).way(0.5, 0.0, 0.9)), ..K },
                    Key { at: 0.95, hips: vec3(14.0, 0.0, -9.0), lean: 0.42, hands: both(chest(53.0, 10.0, 6.0).way(0.5, 0.0, 0.9)), ..K },
                ],
                ..PLAY
            } },
            // The arms out yet, and then a look at how deep it was.
            Act::Pushed => const { &Play {
                keys: &[
                    Key { hips: vec3(14.0, 0.0, -9.0), lean: 0.42, hands: both(chest(53.0, 10.0, 6.0).way(0.5, 0.0, 0.9)), ..K },
                    Key { at: 0.2, hips: vec3(12.0, 0.0, -7.0), lean: 0.4, nod: 0.3, hands: both(chest(48.0, 11.0, 0.0).way(0.5, 0.0, 0.9)), ..K },
                    Key { at: 0.45, hips: vec3(4.0, 0.0, -2.0), lean: 0.42, nod: 0.65, ..K },
                    Key { at: 0.8, hips: vec3(4.0, 0.0, -2.0), lean: 0.38, nod: 0.6, ..K },
                    Key { at: 1.0, ..K },
                ],
                over: 3,
                ..PLAY
            } },
            // One hand up over the edge, and out and down with it.
            Act::Pull => const { &Play {
                keys: &[
                    K,
                    Key { at: 0.45, lean: 0.05, twist: -0.3, nod: -0.4, hands: [OWN, floor(34.0, 18.0, 204.0).way(0.6, 0.0, 0.8).elbow(-0.6, 0.8, 0.1)], ..K },
                    Key { at: 0.65, lean: 0.05, twist: -0.3, nod: -0.4, hands: [OWN, floor(36.0, 18.0, 206.0).way(0.8, 0.0, 0.5).elbow(-0.6, 0.8, 0.1)], ..K },
                    Key { at: 1.0, lean: -0.1, twist: -0.7, hands: [OWN, floor(-22.0, 46.0, 168.0).way(-0.6, 0.6, -0.2).elbow(-0.6, 0.6, -0.6)], ..K },
                ],
                over: 5,
                ..PLAY
            } },
            Act::Pulled => const { &Play {
                keys: &[
                    Key { lean: -0.1, twist: -0.7, hands: [OWN, floor(-22.0, 46.0, 168.0).way(-0.6, 0.6, -0.2).elbow(-0.6, 0.6, -0.6)], ..K },
                    Key { at: 0.4, lean: -0.12, twist: -0.8, nod: 0.5, turn: 0.8, hands: [OWN, floor(-30.0, 44.0, 120.0).way(-0.4, 0.4, -0.9)], ..K },
                    Key { at: 1.0, ..K },
                ],
                over: 3,
                ..PLAY
            } },
            // Down at the lock, two thin tools in it, and the last turn.
            Act::Pick => const { &Play {
                keys: &[
                    Key { lean: 0.16, nod: 0.12, turn: -0.15, hands: [floor(42.0, -6.0, 100.0).way(0.9, 0.5, 0.1), floor(40.0, 7.0, 98.0).way(0.9, -0.5, 0.15)], ..KNEEL },
                    Key { at: 0.45, lean: 0.2, nod: 0.18, turn: 0.2, hands: [floor(42.0, -6.0, 99.0).way(0.9, 0.5, 0.1), floor(42.0, 6.0, 101.0).way(0.9, -0.4, 0.3)], ..KNEEL },
                    Key { at: 0.9, lean: 0.16, nod: 0.12, turn: -0.1, hands: [floor(42.0, -6.0, 100.0).way(0.9, 0.5, 0.1), floor(40.0, 7.0, 99.0).way(0.9, -0.5, 0.1)], ..KNEEL },
                    Key { at: 1.0, lean: 0.12, hands: [floor(42.0, -6.0, 100.0).way(0.9, 0.5, 0.1), floor(42.0, 7.0, 99.0).way(0.8, -0.6, -0.2).thumb(0.2, -1.0, 0.2)], ..KNEEL },
                ],
                shakes: vec3(0.5, 0.4, 1.1),
                beats: 3.1,
                over: 14,
                ..ON_FEET
            } },
            // Both hands under the sash, and up by jerks.
            Act::Force => const { &Play {
                keys: &[
                    Key { hips: vec3(0.0, 0.0, 84.0), lean: 0.22, hands: both(chest(46.0, 13.0, -8.0).way(0.7, 0.0, 0.7).thumb(0.0, 1.0, 0.2)), ..STAND },
                    Key { at: 0.93, hips: vec3(2.0, 0.0, 86.0), lean: 0.2, hands: both(chest(46.0, 13.0, -4.0).way(0.7, 0.0, 0.7).thumb(0.0, 1.0, 0.2)), ..STAND },
                    Key { at: 1.0, hips: vec3(4.0, 0.0, 89.0), lean: 0.1, hands: both(chest(44.0, 13.0, 24.0).way(0.4, 0.0, 0.9).thumb(0.0, 1.0, 0.2)), ..STAND },
                ],
                shakes: vec3(0.0, 0.0, 3.0),
                sways: 0.05,
                beats: 1.6,
                ..ON_FEET
            } },
            Act::ForceHung => const { &Play {
                keys: &[Key { nod: -0.2, hands: [OWN, floor(30.0, 12.0, 160.0).way(0.8, 0.0, 0.6)], ..K }],
                shakes: vec3(0.0, 0.0, 2.5),
                beats: 1.8,
                ..PLAY
            } },
            // Up from the hip on to the safe's door, and a shoulder behind it.
            Act::Drill => const { &Play {
                keys: &[
                    Key { hips: vec3(-8.0, 0.0, 66.0), lean: 0.55, nod: 0.2, hands: both(floor(34.0, 15.0, 56.0)), ..SQUAT },
                    Key { at: 0.45, hips: vec3(2.0, 0.0, 84.0), lean: 0.3, hands: both(floor(48.0, 14.0, 104.0)), ..STAND },
                    Key { at: 0.65, hips: vec3(8.0, 0.0, 80.0), lean: 0.42, hands: both(floor(52.0, 14.0, 104.0)), ..STAND },
                    Key { at: 1.0, hips: vec3(8.0, 0.0, 80.0), lean: 0.42, hands: both(floor(52.0, 14.0, 104.0)), ..STAND },
                ],
                shakes: vec3(0.4, 0.4, 0.4),
                beats: 7.0,
                ..ON_FEET
            } },
            // A hand on it, and three hard blows.
            Act::Fix => const { &Play {
                keys: &[
                    FIX_UP,
                    Key { at: 0.2, ..FIX_UP },
                    Key { at: 0.28, ..FIX_DOWN },
                    Key { at: 0.42, ..FIX_UP },
                    Key { at: 0.5, ..FIX_UP },
                    Key { at: 0.57, ..FIX_DOWN },
                    Key { at: 0.72, ..FIX_UP },
                    Key { at: 0.79, ..FIX_UP },
                    Key { at: 0.86, ..FIX_DOWN },
                    Key { at: 1.0, ..FIX_DOWN },
                ],
                ..ON_FEET
            } },
            Act::Take => const { &Play {
                keys: &[
                    Key { lean: 0.25, hands: both(chest(40.0, 17.0, -8.0)), ..STAND },
                    Key { at: 0.45, hips: vec3(6.0, 0.0, 80.0), lean: 0.62, nod: 0.2, hands: both(chest(54.0, 14.0, -6.0)), ..STAND },
                    Key { at: 0.85, hips: vec3(-8.0, 0.0, 86.0), lean: -0.02, hands: both(chest(32.0, 15.0, -16.0)), ..STAND },
                    Key { at: 1.0, lean: 0.05, hands: both(chest(26.0, 15.0, -12.0)), ..STAND },
                ],
                ..ON_FEET
            } },
            // Down to it on bent knees and up on to the shoulder in one heave.
            Act::Lift => const { &Play {
                keys: &[
                    Key { lean: 0.95, nod: 0.3, hands: both(floor(36.0, 15.0, 36.0).way(0.4, 0.0, -0.9)), ..SQUAT },
                    Key { at: 0.45, lean: 0.95, nod: 0.3, hands: both(floor(38.0, 15.0, 30.0).way(0.4, 0.0, -0.9)), ..SQUAT },
                    Key { at: 1.0, lean: 0.1, twist: 0.3, hands: [chest(22.0, -4.0, 4.0), chest(8.0, 18.0, 22.0).way(-0.4, 0.0, 0.9)], ..STAND },
                ],
                over: 7,
                ..ON_FEET
            } },
            // A match struck at the chest, held down to the sheets, and back from it.
            Act::Light => const { &Play {
                keys: &[
                    Key { lean: 0.35, nod: 0.3, hands: [chest(28.0, -4.0, -6.0).way(0.8, 0.6, 0.0), chest(26.0, 8.0, -4.0).way(0.6, -0.7, 0.2)], ..KNEEL },
                    Key { at: 0.2, lean: 0.35, nod: 0.3, hands: [chest(28.0, -4.0, -6.0).way(0.8, 0.6, 0.0), chest(26.0, 1.0, -4.0).way(0.6, -0.7, 0.2)], ..KNEEL },
                    Key { at: 0.3, lean: 0.35, nod: 0.3, hands: [chest(28.0, -5.0, -6.0).way(0.8, 0.6, 0.0), chest(32.0, 14.0, 2.0)], ..KNEEL },
                    Key { at: 0.6, lean: 0.7, nod: 0.3, hands: [chest(16.0, -14.0, -14.0), place(-22.0, 8.0, 14.0).way(0.9, 0.0, -0.3)], ..KNEEL },
                    Key { at: 0.88, lean: 0.7, nod: 0.3, hands: [chest(16.0, -14.0, -14.0), place(-20.0, 3.0, 13.0).way(0.9, 0.0, -0.3)], ..KNEEL },
                    Key { at: 1.0, lean: -0.05, turn: 0.35, hands: [head(20.0, 2.0, 6.0).way(0.0, 1.0, 0.3).elbow(0.5, -1.0, -0.3), chest(20.0, 18.0, -14.0)], ..KNEEL },
                ],
                ..ON_FEET
            } },
            // Both wrists off the floor, and halfway up with them.
            Act::Grab => const { &Play {
                keys: &[
                    Key { hips: vec3(-14.0, 0.0, 64.0), lean: 1.0, nod: 0.25, hands: both(floor(44.0, 10.0, 34.0).way(0.4, 0.0, -0.9)), ..SQUAT },
                    Key { at: 0.55, hips: vec3(-16.0, 0.0, 60.0), lean: 1.1, nod: 0.25, hands: both(floor(48.0, 10.0, 26.0).way(0.4, 0.0, -0.9)), ..SQUAT },
                    Key { at: 1.0, hips: vec3(-12.0, 0.0, 76.0), lean: 0.6, nod: 0.2, hands: both(floor(38.0, 10.0, 56.0).way(0.4, 0.0, -0.9)), ..SQUAT },
                ],
                over: 10,
                ..ON_FEET
            } },
            // Bent back from the weight, the arms long, a tug with every stride.
            Act::Drag => const { &Play {
                keys: &[Key { hips: vec3(-8.0, 0.0, -11.0), lean: 0.24, nod: 0.2, hands: both(floor(33.0, 10.0, 66.0).way(0.5, 0.0, -0.9).elbow(-0.6, 0.6, -0.3)), ..K }],
                ..PLAY
            } },
            Act::Drop => const { &Play { keys: &[Key { hips: vec3(-8.0, 0.0, -16.0), lean: 0.5, nod: 0.3, hands: both(floor(38.0, 12.0, 46.0).way(0.4, 0.0, -0.9)), ..K }], over: 5, ..PLAY } },
            // Up by the arms, over the edge, and the lid down on it.
            Act::Hide => const { &Play {
                keys: &[
                    Key { hips: vec3(-10.0, 0.0, 64.0), lean: 0.9, nod: 0.2, hands: both(floor(38.0, 12.0, 46.0).way(0.4, 0.0, -0.9)), ..SQUAT },
                    Key { at: 0.4, hips: vec3(-8.0, 0.0, 82.0), lean: 0.3, hands: both(floor(38.0, 15.0, 88.0)), ..STAND },
                    Key { at: 0.62, hips: vec3(4.0, 0.0, 84.0), lean: 0.6, twist: 0.25, nod: 0.2, hands: both(floor(56.0, 15.0, 92.0).way(0.8, 0.0, -0.5)), ..STAND },
                    Key { at: 0.76, hips: vec3(0.0, 0.0, 88.0), lean: 0.2, hands: both(floor(50.0, 16.0, 124.0).way(0.8, 0.0, 0.5)), ..STAND },
                    Key { at: 0.88, hips: vec3(4.0, 0.0, 80.0), lean: 0.6, nod: 0.1, hands: both(floor(52.0, 16.0, 98.0).way(1.0, 0.0, 0.2).thumb(0.0, -1.0, 0.0)), ..STAND },
                    Key { at: 1.0, hips: vec3(4.0, 0.0, 80.0), lean: 0.6, turn: 0.7, hands: both(floor(52.0, 16.0, 98.0).way(1.0, 0.0, 0.2).thumb(0.0, -1.0, 0.0)), ..STAND },
                ],
                ..ON_FEET
            } },
            Act::Arm => const { &Play {
                keys: &[
                    Key { lean: 0.7, nod: 0.3, hands: [chest(18.0, -18.0, -12.0), floor(30.0, 18.0, 34.0).way(0.4, 0.0, -0.9)], ..SQUAT },
                    Key { at: 0.6, lean: 0.95, nod: 0.3, hands: [chest(18.0, -18.0, -12.0), floor(36.0, 16.0, 22.0).way(0.4, 0.0, -0.9)], ..SQUAT },
                    Key { at: 1.0, hips: vec3(-4.0, 0.0, 82.0), lean: 0.2, hands: [chest(26.0, -8.0, -10.0), chest(26.0, 10.0, -10.0)], ..SQUAT },
                ],
                over: 6,
                ..ON_FEET
            } },
            // Out of the bag and to the belt, three times.
            Act::Fill => const { &Play {
                keys: &[
                    FILL_BAG,
                    Key { at: 0.16, ..FILL_BELT },
                    Key { at: 0.36, ..FILL_BAG },
                    Key { at: 0.52, ..FILL_BELT },
                    Key { at: 0.72, ..FILL_BAG },
                    Key { at: 0.9, ..FILL_BELT },
                ],
                over: 8,
                ..ON_FEET
            } },
            // Bent over the arms, and nothing to be seen of it but that.
            Act::Finish => const { &Play {
                keys: &[
                    Key { lean: 0.8, nod: 0.3, hands: both(floor(48.0, 8.0, 34.0).way(0.5, -0.2, -0.8).thumb(0.0, -1.0, 0.0)), ..KNEEL },
                    Key { at: 0.25, lean: 0.98, nod: 0.2, hands: both(floor(50.0, 6.0, 26.0).way(0.5, -0.2, -0.8).thumb(0.0, -1.0, 0.0)), ..KNEEL },
                    Key { at: 0.85, lean: 1.0, nod: 0.1, hands: both(floor(50.0, 6.0, 25.0).way(0.5, -0.2, -0.8).thumb(0.0, -1.0, 0.0)), ..KNEEL },
                    Key { at: 1.0, lean: 0.4, turn: 0.6, hands: both(floor(40.0, 12.0, 48.0)), ..KNEEL },
                ],
                shakes: vec3(0.6, 0.0, 0.8),
                beats: 5.0,
                ..ON_FEET
            } },
            // Off them on one knee, up, one sleeve and the other, and pulled straight.
            Act::Dress => const { &Play {
                keys: &[
                    Key { lean: 0.75, nod: 0.3, hands: both(floor(46.0, 11.0, 32.0).way(0.4, 0.0, -0.9)), ..KNEEL },
                    Key { at: 0.16, lean: 0.45, nod: 0.3, hands: both(floor(32.0, 14.0, 56.0)), ..KNEEL },
                    Key { at: 0.24, lean: 0.75, nod: 0.3, hands: both(floor(46.0, 9.0, 32.0).way(0.4, 0.0, -0.9)), ..KNEEL },
                    Key { at: 0.4, lean: 0.1, hands: both(chest(34.0, 10.0, 4.0)), ..STAND },
                    Key { at: 0.55, lean: 0.05, twist: 0.35, turn: 0.4, hands: [chest(22.0, 12.0, 14.0).way(0.2, 1.0, 0.2), chest(24.0, 46.0, 10.0).way(0.5, 0.9, 0.2)], ..STAND },
                    Key { at: 0.7, lean: 0.05, twist: -0.35, turn: -0.4, hands: [chest(24.0, -46.0, 10.0).way(0.5, -0.9, 0.2), chest(22.0, -12.0, 14.0).way(0.2, -1.0, 0.2)], ..STAND },
                    Key { at: 0.84, nod: 0.35, hands: both(chest(19.0, 8.0, 12.0).way(0.1, -0.5, 0.8)), ..STAND },
                    Key { at: 1.0, nod: 0.3, lean: -0.04, hands: both(chest(18.0, 9.0, -22.0).way(0.2, -0.3, -0.9)), ..STAND },
                ],
                ..ON_FEET
            } },
            // Up into a cupboard, a look at it, and into a pocket.
            Act::Tin => const { &Play {
                keys: &[
                    Key { lean: 0.05, nod: -0.25, hands: [chest(38.0, -20.0, 22.0), chest(38.0, 12.0, 28.0).way(0.8, 0.0, 0.6)], ..K },
                    Key { at: 0.4, lean: 0.12, nod: -0.25, hands: [chest(40.0, -20.0, 22.0), chest(46.0, 8.0, 32.0).way(0.8, 0.0, 0.5)], ..K },
                    Key { at: 0.62, nod: 0.35, hands: [OWN, chest(28.0, 4.0, 6.0).way(0.3, -0.5, 0.8)], ..K },
                    Key { at: 0.75, nod: 0.35, hands: [OWN, chest(28.0, 4.0, 6.0).way(0.3, -0.5, 0.8)], ..K },
                    Key { at: 1.0, hands: [OWN, chest(5.0, 18.0, -30.0).way(0.2, -0.3, -0.9)], ..K },
                ],
                ..PLAY
            } },
            // Tipped over the glass behind the other hand, with an eye to the room.
            Act::Pour => const { &Play {
                keys: &[
                    Key { lean: 0.15, turn: 0.7, hands: [chest(30.0, -8.0, -6.0), chest(26.0, 12.0, -8.0)], ..K },
                    Key { at: 0.3, lean: 0.25, nod: 0.3, hands: [chest(42.0, -8.0, 2.0).way(0.6, 0.8, 0.3), chest(42.0, 6.0, 12.0).way(0.8, -0.4, 0.1)], ..K },
                    Key { at: 0.45, lean: 0.25, nod: 0.3, hands: [chest(42.0, -8.0, 2.0).way(0.6, 0.8, 0.3), chest(42.0, 6.0, 14.0).way(0.6, -0.4, -0.6).thumb(-0.2, -1.0, 0.0)], ..K },
                    Key { at: 0.85, lean: 0.25, turn: -0.7, hands: [chest(42.0, -8.0, 2.0).way(0.6, 0.8, 0.3), chest(42.0, 6.0, 14.0).way(0.6, -0.4, -0.6).thumb(-0.2, -1.0, 0.0)], ..K },
                    Key { at: 1.0, ..K },
                ],
                ..PLAY
            } },
            // Round and round on a crank.
            Act::Winch => const { &Play {
                keys: &[
                    Key { hips: vec3(0.0, 0.0, 86.0), lean: 0.1, hands: both(chest(36.0, 5.0, 18.0)), ..STAND },
                    Key { at: 0.25, hips: vec3(4.0, 0.0, 84.0), lean: 0.3, hands: both(chest(50.0, 5.0, 2.0)), ..STAND },
                    Key { at: 0.5, hips: vec3(0.0, 0.0, 78.0), lean: 0.4, hands: both(chest(36.0, 5.0, -16.0)), ..STAND },
                    Key { at: 0.75, hips: vec3(-4.0, 0.0, 84.0), lean: 0.1, hands: both(chest(24.0, 5.0, 2.0)), ..STAND },
                    Key { at: 1.0, hips: vec3(0.0, 0.0, 86.0), lean: 0.1, hands: both(chest(36.0, 5.0, 18.0)), ..STAND },
                ],
                round: 0.62,
                ..ON_FEET
            } },
            // The box held open, and the big lever down.
            Act::Fuses => const { &Play {
                keys: &[
                    Key { lean: 0.1, hands: [chest(42.0, -18.0, 12.0), chest(34.0, 12.0, 6.0)], ..K },
                    Key { at: 0.35, lean: 0.08, nod: -0.15, hands: [chest(42.0, -18.0, 12.0), chest(40.0, 9.0, 34.0).way(0.7, 0.0, 0.7)], ..K },
                    Key { at: 0.7, lean: 0.08, nod: -0.15, hands: [chest(42.0, -18.0, 12.0), chest(40.0, 9.0, 36.0).way(0.7, 0.0, 0.7)], ..K },
                    Key { at: 0.84, hips: vec3(0.0, 0.0, -9.0), lean: 0.36, hands: [chest(38.0, -18.0, 14.0), chest(42.0, 9.0, -8.0).way(0.9, 0.0, -0.4)], ..K },
                    Key { at: 1.0, lean: 0.1, hands: [chest(38.0, -18.0, 8.0), chest(30.0, 14.0, -16.0)], ..K },
                ],
                ..PLAY
            } },
            // A dressing round one's own middle.
            Act::Mend => const { &Play {
                keys: &[
                    Key { lean: 0.2, nod: 0.45, hands: [chest(21.0, 4.0, -18.0).way(0.1, 1.0, 0.0), chest(20.0, 20.0, -14.0).way(0.4, -0.8, 0.0)], ..K },
                    Key { at: 0.35, lean: 0.24, nod: 0.45, twist: 0.15, hands: [chest(21.0, 4.0, -18.0).way(0.1, 1.0, 0.0), chest(27.0, -4.0, -8.0).way(0.1, -1.0, 0.0)], ..K },
                    Key { at: 0.65, lean: 0.24, nod: 0.45, twist: -0.1, hands: [chest(21.0, 4.0, -18.0).way(0.1, 1.0, 0.0), chest(18.0, 22.0, -22.0).way(0.3, -0.8, 0.0)], ..K },
                    Key { at: 1.0, lean: 0.2, nod: 0.45, hands: [chest(21.0, 4.0, -18.0).way(0.1, 1.0, 0.0), chest(20.0, 20.0, -14.0).way(0.4, -0.8, 0.0)], ..K },
                ],
                round: 0.7,
                ..PLAY
            } },
            Act::MendFriend => const { &Play {
                keys: &[
                    Key { lean: 0.2, nod: 0.1, hands: [chest(44.0, -9.0, 8.0), chest(46.0, 9.0, 2.0)], ..K },
                    Key { at: 0.5, lean: 0.22, nod: 0.1, hands: [chest(44.0, -9.0, 8.0), chest(50.0, 0.0, 10.0).way(0.6, -0.8, 0.0)], ..K },
                    Key { at: 1.0, lean: 0.2, nod: 0.1, hands: [chest(44.0, -9.0, 8.0), chest(46.0, 9.0, 2.0)], ..K },
                ],
                round: 0.6,
                ..PLAY
            } },
            // A dip for a stone on the way by, and into the pocket.
            Act::Stoop => const { &Play {
                keys: &[
                    Key { ..K },
                    Key { at: 0.35, hips: vec3(-8.0, 0.0, -30.0), lean: 0.85, nod: 0.3, hands: [OWN, floor(28.0, 20.0, 20.0).way(0.4, 0.0, -0.9)], ..K },
                    Key { at: 0.5, hips: vec3(-8.0, 0.0, -30.0), lean: 0.85, nod: 0.3, hands: [OWN, floor(30.0, 20.0, 19.0).way(0.4, 0.0, -0.9)], ..K },
                    Key { at: 0.85, hands: [OWN, chest(5.0, 19.0, -30.0).way(0.2, -0.3, -0.9)], ..K },
                    Key { at: 1.0, ..K },
                ],
                over: 4,
                ..PLAY
            } },
            // Put to the wall or the floor with both hands.
            Act::SetDown => const { &Play {
                keys: &[
                    Key { lean: 0.2, hands: [chest(30.0, -12.0, -4.0), chest(34.0, 10.0, 0.0)], ..K },
                    Key { at: 0.4, hips: vec3(4.0, 0.0, -6.0), lean: 0.3, hands: both(place(-8.0, 7.0, 0.0)), ..K },
                    Key { at: 0.7, hips: vec3(4.0, 0.0, -6.0), lean: 0.3, hands: both(place(-8.0, 7.0, 0.0)), ..K },
                    Key { at: 1.0, ..K },
                ],
                over: 5,
                ..PLAY
            } },
            Act::Point => const { &Play {
                keys: &[
                    K,
                    Key { at: 0.16, twist: 0.25, hands: [to(From::Toward, 53.0, 0.0, 0.0), OWN], ..K },
                    Key { at: 0.75, twist: 0.25, hands: [to(From::Toward, 53.0, 0.0, 0.0), OWN], ..K },
                    Key { at: 1.0, ..K },
                ],
                over: 4,
                ..PLAY
            } },
            // Come with me: the hand in to the chest, twice.
            Act::Beckon => const { &Play {
                keys: &[
                    K,
                    Key { at: 0.18, hands: [chest(38.0, -26.0, 26.0).way(0.4, -0.1, 0.9).thumb(-0.2, -1.0, 0.0), OWN], ..K },
                    Key { at: 0.36, hands: [chest(17.0, -17.0, 22.0).way(-0.6, 0.1, 0.8).thumb(-0.2, -1.0, 0.0), OWN], ..K },
                    Key { at: 0.52, hands: [chest(38.0, -26.0, 26.0).way(0.4, -0.1, 0.9).thumb(-0.2, -1.0, 0.0), OWN], ..K },
                    Key { at: 0.72, hands: [chest(17.0, -17.0, 22.0).way(-0.6, 0.1, 0.8).thumb(-0.2, -1.0, 0.0), OWN], ..K },
                    Key { at: 1.0, ..K },
                ],
                over: 4,
                ..PLAY
            } },
            Act::Plan => const { &Play { keys: &[Key { lean: 0.05, nod: 0.5, hands: both(chest(31.0, 17.0, -4.0).way(0.6, -0.1, 0.7)), ..K }], ..PLAY } },
            // A forearm over the eyes, and no longer sure of the floor.
            Act::Blind => const { &Play {
                keys: &[BLIND, Key { at: 0.62, ..BLIND }, Key { at: 1.0, ..K }],
                shakes: vec3(3.0, 3.0, 2.0),
                sways: 0.05,
                beats: 0.9,
                over: 4,
                ..PLAY
            } },
            // Little left: a hand on the ribs.
            Act::Hurt => const { &Play {
                keys: &[Key { hips: vec3(0.0, 0.0, -3.0), lean: 0.16, aside: -0.07, nod: 0.12, hands: [chest(15.0, 3.0, -16.0).way(0.1, 1.0, -0.1), OWN], ..K }],
                sways: 0.02,
                beats: 0.7,
                over: 16,
                ..PLAY
            } },
            // Down, but not done: over to one side, and a hand on where it hurts.
            Act::Kneeling => const { &Play {
                keys: &[
                    Key { hips: vec3(0.0, 0.0, -4.0), lean: 0.1, aside: -0.2, nod: 0.05, hands: [chest(14.0, -8.0, -24.0).way(0.2, 0.9, -0.3), OWN], ..K },
                    Key { at: 1.0, hips: vec3(0.0, 0.0, -8.0), lean: 0.34, aside: -0.3, nod: 0.3, hands: [chest(14.0, -8.0, -24.0).way(0.2, 0.9, -0.3), OWN], ..K },
                ],
                sways: 0.04,
                beats: 0.5,
                over: 14,
                ..PLAY
            } },
            // The gun up to the chest and tipped, the empty one out, a full one off the belt
            // and home with the heel of the hand.
            Act::Reload => const { &Play {
                keys: &[
                    Key { nod: 0.2, hands: [chest(26.0, 0.0, -10.0).way(0.5, 0.6, 0.6), TIPPED], ..K },
                    Key { at: 0.16, nod: 0.3, hands: [chest(27.0, 2.0, -14.0).way(0.4, 0.5, 0.7), TIPPED], ..K },
                    Key { at: 0.38, nod: 0.15, hands: [BELT, TIPPED], ..K },
                    Key { at: 0.48, nod: 0.15, hands: [BELT, TIPPED], ..K },
                    Key { at: 0.7, nod: 0.3, hands: [chest(27.0, 3.0, -15.0).way(0.2, 0.5, 0.9), TIPPED], ..K },
                    Key { at: 0.78, nod: 0.3, hands: [chest(28.0, 4.0, -5.0).way(0.2, 0.5, 0.9), TIPPED], ..K },
                    Key { at: 0.88, nod: 0.1, hands: [chest(34.0, 3.0, 9.0).way(0.4, 0.9, 0.0), TIPPED], ..K },
                    Key { at: 1.0, hands: [chest(25.0, 3.0, 8.0).way(0.4, 0.9, 0.0), TIPPED], ..K },
                ],
                ..PLAY
            } },
            // The same under a long one, which the right hand has.
            Act::ReloadLong => const { &Play {
                keys: &[
                    K,
                    Key { at: 0.14, nod: 0.3, hands: [chest(29.0, 5.0, -24.0).way(0.4, 0.6, 0.6), OWN], ..K },
                    Key { at: 0.24, nod: 0.3, hands: [chest(26.0, -4.0, -34.0).way(0.4, 0.4, 0.4), OWN], ..K },
                    Key { at: 0.42, nod: 0.1, hands: [BELT, OWN], ..K },
                    Key { at: 0.5, nod: 0.1, hands: [BELT, OWN], ..K },
                    Key { at: 0.7, nod: 0.3, hands: [chest(28.0, 2.0, -33.0).way(0.3, 0.5, 0.8), OWN], ..K },
                    Key { at: 0.77, nod: 0.3, hands: [chest(29.0, 5.0, -24.0).way(0.3, 0.5, 0.8), OWN], ..K },
                    Key { at: 0.88, nod: 0.1, hands: [chest(29.0, 14.0, -8.0).way(0.4, 0.8, 0.2), OWN], ..K },
                    Key { at: 0.94, nod: 0.1, hands: [chest(20.0, 17.0, -5.0).way(0.4, 0.8, 0.2), OWN], ..K },
                    Key { at: 1.0, ..K },
                ],
                ..PLAY
            } },
            // One round off the belt and in from under, and the next.
            Act::LoadOne => const { &Play {
                keys: &[
                    Key { nod: 0.15, hands: [BELT, OWN], ..K },
                    Key { at: 0.5, nod: 0.3, hands: [chest(28.0, 3.0, -24.0).way(0.3, 0.7, 0.6), OWN], ..K },
                    Key { at: 0.68, nod: 0.3, hands: [chest(31.0, 2.0, -20.0).way(0.3, 0.7, 0.6), OWN], ..K },
                    Key { at: 1.0, nod: 0.15, hands: [BELT, OWN], ..K },
                ],
                ..PLAY
            } },
            // A hand on the top and both legs past it.
            Act::Vault => const { &Play {
                keys: &[
                    Key { hips: vec3(0.0, 0.0, 84.0), lean: 0.35, hands: [place(2.0, -14.0, 4.0).way(0.8, 0.0, -0.5).thumb(0.0, 1.0, 0.0), chest(20.0, 24.0, 0.0)], feet: [vec3(6.0, -10.0, 9.0), vec3(-26.0, 12.0, 18.0)], toes: [0.2, 0.8], ..AIR },
                    Key { at: 0.38, hips: vec3(-2.0, 12.0, 66.0), lean: 0.4, aside: -0.45, twist: 0.2, hands: [place(4.0, -14.0, 4.0).way(0.6, 0.0, -0.8).thumb(0.0, 1.0, 0.0), chest(14.0, 46.0, 10.0)], feet: [vec3(20.0, 44.0, 50.0), vec3(-4.0, 58.0, 50.0)], toes: [0.3, 0.4], ..AIR },
                    Key { at: 0.62, hips: vec3(0.0, 8.0, 72.0), lean: 0.25, aside: -0.3, hands: [place(4.0, -14.0, 4.0).way(0.3, 0.0, -0.9).thumb(0.0, 1.0, 0.0), chest(20.0, 40.0, 6.0)], feet: [vec3(34.0, 20.0, 34.0), vec3(18.0, 30.0, 40.0)], toes: [0.0, 0.3], ..AIR },
                    Key { at: 1.0, hips: vec3(0.0, 0.0, 82.0), lean: 0.22, hands: [chest(4.0, -34.0, -14.0), chest(20.0, 26.0, -8.0)], feet: [vec3(18.0, -9.0, 9.0), vec3(-22.0, 10.0, 14.0)], toes: [0.0, 0.6], ..AIR },
                ],
                over: 5,
                ..IN_AIR
            } },
            // Up by the arms, across it on the belly, one leg and the other.
            Act::Scale => const { &Play {
                keys: &[
                    Key { hips: vec3(-2.0, 0.0, 88.0), nod: -0.4, hands: HANGS, feet: [vec3(18.0, -9.0, 26.0), vec3(4.0, 9.0, 10.0)], ..AIR },
                    Key { at: 0.2, hips: vec3(-6.0, 0.0, 80.0), lean: 0.1, nod: -0.3, hands: HANGS, feet: [vec3(16.0, -9.0, 14.0), vec3(16.0, 10.0, 34.0)], ..AIR },
                    Key { at: 0.42, hips: vec3(0.0, 0.0, 66.0), lean: 0.95, hands: HANGS, feet: [vec3(-26.0, -10.0, 16.0), vec3(-22.0, 26.0, 50.0)], toes: [0.8, 0.4], ..AIR },
                    Key { at: 0.56, hips: vec3(0.0, 0.0, 64.0), lean: 0.8, twist: -0.3, hands: HANGS, feet: [vec3(-30.0, -4.0, 46.0), vec3(26.0, 28.0, 38.0)], toes: [0.7, 0.2], ..AIR },
                    Key { at: 0.74, hips: vec3(0.0, 0.0, 80.0), lean: 0.3, hands: [chest(26.0, -30.0, 6.0), place(-4.0, 20.0, 2.0)], feet: [vec3(14.0, -10.0, 26.0), vec3(10.0, 14.0, 10.0)], toes: [0.4, 0.4], ..AIR },
                    Key { at: 1.0, hips: vec3(0.0, 0.0, 80.0), lean: 0.25, hands: both(chest(16.0, 30.0, -8.0)), feet: [vec3(14.0, -10.0, 9.0), vec3(-10.0, 11.0, 11.0)], toes: [0.1, 0.4], ..AIR },
                ],
                ..IN_AIR
            } },
            // A foot up on it, both hands on the top, and push.
            Act::MountLow => const { &Play {
                keys: &[
                    Key { hips: vec3(0.0, 0.0, 82.0), lean: 0.45, hands: both(place(8.0, 16.0, 5.0).way(0.9, 0.0, -0.3).thumb(0.0, -1.0, 0.0)), feet: [vec3(20.0, -11.0, 34.0), vec3(-14.0, 11.0, 9.0)], toes: [0.0, 0.5], ..AIR },
                    Key { at: 0.45, hips: vec3(2.0, 0.0, 74.0), lean: 0.65, hands: both(place(12.0, 16.0, 5.0).way(0.9, 0.0, -0.3).thumb(0.0, -1.0, 0.0)), feet: [vec3(30.0, -11.0, 28.0), vec3(-18.0, 11.0, 10.0)], toes: [0.0, 0.8], ..AIR },
                    Key { at: 0.75, hips: vec3(6.0, 0.0, 76.0), lean: 0.5, hands: [chest(30.0, -14.0, -28.0), chest(10.0, 30.0, -10.0)], feet: [vec3(16.0, -11.0, 9.0), vec3(-16.0, 11.0, 26.0)], toes: [0.0, 0.8], ..AIR },
                    Key { at: 1.0, lean: 0.12, feet: [vec3(8.0, -11.0, 9.0), vec3(-4.0, 11.0, 9.0)], toes: [0.0, 0.0], ..AIR },
                ],
                ..IN_AIR
            } },
            // Hung from it, pulled up, the arms made straight, a knee on it.
            Act::MountHigh => const { &Play {
                keys: &[
                    Key { hips: vec3(-4.0, 0.0, 88.0), nod: -0.45, hands: HANGS, feet: [vec3(16.0, -9.0, 26.0), vec3(8.0, 9.0, 10.0)], ..AIR },
                    Key { at: 0.25, hips: vec3(-8.0, 0.0, 82.0), lean: 0.12, nod: -0.35, hands: HANGS, feet: [vec3(16.0, -9.0, 12.0), vec3(17.0, 9.0, 36.0)], ..AIR },
                    Key { at: 0.45, hips: vec3(-4.0, 0.0, 78.0), lean: 0.4, nod: -0.1, hands: HANGS, feet: [vec3(12.0, -9.0, 30.0), vec3(2.0, 9.0, 12.0)], ..AIR },
                    Key { at: 0.62, hips: vec3(-2.0, 0.0, 70.0), lean: 0.8, hands: both(place(8.0, 19.0, 5.0).way(0.8, -0.2, -0.4).thumb(0.0, -1.0, 0.0).elbow(-0.8, 0.8, 0.3)), feet: [vec3(-14.0, -9.0, 10.0), vec3(18.0, 18.0, 36.0)], toes: [0.9, 0.2], ..AIR },
                    Key { at: 0.8, hips: vec3(2.0, 0.0, 66.0), lean: 0.8, hands: both(floor(34.0, 17.0, 20.0).way(0.7, 0.0, -0.6).thumb(0.0, -1.0, 0.0)), feet: [vec3(-30.0, -10.0, 13.0), vec3(18.0, 14.0, 9.0)], toes: [1.0, 0.0], ..AIR },
                    Key { at: 1.0, hips: vec3(0.0, 0.0, 84.0), lean: 0.25, feet: [vec3(-8.0, -11.0, 9.0), vec3(12.0, 11.0, 9.0)], toes: [0.2, 0.0], ..AIR },
                ],
                ..IN_AIR
            } },
            // Out to the edge and down on the hands there, then the face to the wall.
            Act::Over => const { &Play {
                keys: &[
                    Key { hips: vec3(-4.0, 0.0, 80.0), lean: 0.4, nod: 0.3, feet: [vec3(12.0, -11.0, 9.0), vec3(-12.0, 11.0, 9.0)], toes: [0.0, 0.2], ..AIR },
                    Key { at: 1.0, hips: vec3(-8.0, 0.0, 62.0), lean: 0.9, nod: 0.2, hands: both(floor(26.0, 18.0, 22.0).way(0.7, 0.0, -0.6).thumb(0.0, -1.0, 0.0)), feet: [vec3(8.0, -12.0, 9.0), vec3(-16.0, 12.0, 11.0)], toes: [0.0, 0.7], ..AIR },
                ],
                over: 7,
                ..IN_AIR
            } },
            Act::Lower => const { &Play {
                keys: &[
                    Key { hips: vec3(-8.0, 0.0, 80.0), lean: 0.6, nod: 0.1, hands: both(place(8.0, 18.0, 4.0).way(0.9, 0.0, -0.2).thumb(0.0, -1.0, 0.0)), feet: [vec3(10.0, -9.0, 34.0), vec3(-8.0, 9.0, 12.0)], toes: [0.6, 0.8], ..AIR },
                    Key { at: 0.45, hips: vec3(-8.0, 0.0, 86.0), lean: 0.25, turn: 0.7, nod: 0.3, hands: HANGS, feet: [vec3(14.0, -9.0, 14.0), vec3(14.0, 9.0, 32.0)], ..AIR },
                    Key { at: 1.0, hips: vec3(-4.0, 0.0, 88.0), lean: 0.02, hands: HANGS, feet: [vec3(12.0, -9.0, 16.0), vec3(10.0, 9.0, 12.0)], ..AIR },
                ],
                over: 10,
                ..IN_AIR
            } },
            // A leg over the sill, down on it, the other leg after.
            Act::Sill => const { &Play {
                keys: &[
                    Key { hips: vec3(-2.0, 0.0, 84.0), lean: 0.3, hands: both(floor(40.0, 28.0, 112.0).way(0.6, 0.0, 0.7)), feet: [vec3(20.0, -9.0, 34.0), vec3(-10.0, 10.0, 9.0)], toes: [0.0, 0.3], ..AIR },
                    Key { at: 0.28, hips: vec3(-4.0, 0.0, 58.0), lean: 0.62, nod: 0.2, hands: both(floor(28.0, 30.0, 70.0).way(0.7, 0.0, 0.5)), feet: [vec3(44.0, -9.0, 26.0), vec3(-26.0, 12.0, 10.0)], toes: [-0.2, 0.7], ..AIR },
                    Key { at: 0.52, hips: vec3(0.0, 0.0, 48.0), lean: 0.8, nod: 0.25, hands: [floor(24.0, -28.0, 46.0), floor(-4.0, 30.0, 52.0)], feet: [vec3(42.0, -10.0, 10.0), vec3(-24.0, 14.0, 28.0)], toes: [0.2, 0.6], ..AIR },
                    Key { at: 0.78, hips: vec3(4.0, 0.0, 66.0), lean: 0.5, hands: [chest(30.0, -26.0, -6.0), floor(-14.0, 30.0, 62.0)], feet: [vec3(18.0, -10.0, 9.0), vec3(18.0, 14.0, 40.0)], toes: [0.0, 0.2], ..AIR },
                    Key { at: 1.0, hips: vec3(0.0, 0.0, 84.0), lean: 0.18, feet: [vec3(-6.0, -10.0, 9.0), vec3(16.0, 11.0, 9.0)], toes: [0.2, 0.0], ..AIR },
                ],
                ..IN_AIR
            } },
            // Wide in the air, then the knees and the hands ahead.
            Act::Leap => const { &Play {
                keys: &[
                    Key { hips: vec3(0.0, 0.0, 86.0), lean: 0.2, hands: both(chest(12.0, 40.0, 30.0).way(0.4, 0.7, 0.6)), feet: [vec3(20.0, -11.0, 36.0), vec3(-26.0, 11.0, 26.0)], toes: [0.3, 0.9], ..AIR },
                    Key { at: 0.5, hips: vec3(0.0, 0.0, 84.0), lean: 0.4, nod: 0.3, hands: both(chest(18.0, 42.0, 34.0).way(0.5, 0.6, 0.6)), feet: [vec3(16.0, -14.0, 48.0), vec3(6.0, 14.0, 44.0)], toes: [0.5, 0.6], ..AIR },
                    Key { at: 1.0, hips: vec3(-4.0, 0.0, 70.0), lean: 0.7, nod: 0.3, hands: both(chest(46.0, 12.0, -14.0).way(0.7, 0.0, -0.6)), feet: [vec3(24.0, -13.0, 18.0), vec3(14.0, 13.0, 14.0)], toes: [0.2, 0.3], ..AIR },
                ],
                over: 5,
                ..IN_AIR
            } },
            // On top of them for a moment, and up.
            Act::Pinned => const { &Play {
                keys: &[
                    Key { lean: 0.85, nod: 0.3, hands: both(floor(38.0, 12.0, 30.0).way(0.5, -0.2, -0.8)), ..KNEEL },
                    Key { at: 0.6, lean: 0.8, nod: 0.3, hands: both(floor(38.0, 12.0, 30.0).way(0.5, -0.2, -0.8)), ..KNEEL },
                    Key { at: 1.0, lean: 0.4, hands: both(chest(20.0, 20.0, -20.0)), ..KNEEL },
                ],
                over: 5,
                ..ON_FEET
            } },
            // Off the edge with a knee up, and then the legs apart and the arms out.
            Act::Fall => const { &Play {
                keys: &[
                    Key { lean: 0.18, hands: both(chest(26.0, 28.0, 30.0).way(0.6, 0.3, 0.7)), feet: [vec3(26.0, -10.0, 40.0), vec3(-34.0, 10.0, 20.0)], toes: [0.2, 0.9], ..AIR },
                    Key { at: 0.22, lean: 0.14, hands: both(chest(16.0, 42.0, 18.0).way(0.4, 0.8, 0.3)), feet: [vec3(20.0, -11.0, 28.0), vec3(-18.0, 12.0, 18.0)], ..AIR },
                    Key { at: 0.7, lean: 0.2, nod: 0.3, hands: both(chest(12.0, 42.0, 34.0).way(0.3, 0.6, 0.7)), feet: [vec3(18.0, -14.0, 24.0), vec3(2.0, 15.0, 18.0)], ..AIR },
                    Key { at: 1.0, lean: 0.24, nod: 0.35, hands: both(chest(12.0, 40.0, 40.0).way(0.2, 0.4, 0.9)), feet: [vec3(16.0, -14.0, 16.0), vec3(6.0, 15.0, 12.0)], ..AIR },
                ],
                ..IN_AIR
            } },
            Act::Flail => const { &Play {
                keys: &[
                    Key { lean: 0.1, nod: 0.3, hands: [chest(28.0, -34.0, 42.0), chest(-14.0, 40.0, 26.0)], feet: [vec3(28.0, -14.0, 30.0), vec3(-18.0, 15.0, 18.0)], ..AIR },
                    Key { at: 0.25, lean: 0.05, nod: 0.3, hands: [chest(30.0, -40.0, 4.0), chest(-6.0, 34.0, 46.0)], feet: [vec3(6.0, -14.0, 22.0), vec3(8.0, 15.0, 26.0)], ..AIR },
                    Key { at: 0.5, lean: 0.1, nod: 0.3, hands: [chest(-14.0, -40.0, 26.0), chest(28.0, 34.0, 42.0)], feet: [vec3(-18.0, -14.0, 18.0), vec3(28.0, 15.0, 30.0)], ..AIR },
                    Key { at: 0.75, lean: 0.05, nod: 0.3, hands: [chest(-6.0, -34.0, 46.0), chest(30.0, 40.0, 4.0)], feet: [vec3(8.0, -14.0, 26.0), vec3(6.0, 15.0, 22.0)], ..AIR },
                    Key { at: 1.0, lean: 0.1, nod: 0.3, hands: [chest(28.0, -34.0, 42.0), chest(-14.0, 40.0, 26.0)], feet: [vec3(28.0, -14.0, 30.0), vec3(-18.0, 15.0, 18.0)], ..AIR },
                ],
                round: 0.5,
                over: 10,
                ..IN_AIR
            } },
            // Down into the knees with a hand to the floor, and up again.
            Act::Land => const { &Play {
                keys: &[
                    Key { hips: vec3(-14.0, 0.0, -36.0), lean: 0.5, nod: 0.1, hands: [chest(20.0, -20.0, -38.0).way(0.5, 0.0, -0.8), chest(-2.0, 42.0, -2.0)], ..K },
                    Key { at: 0.3, hips: vec3(-14.0, 0.0, -39.0), lean: 0.52, nod: 0.1, hands: [chest(20.0, -20.0, -40.0).way(0.5, 0.0, -0.8), chest(-2.0, 42.0, -2.0)], ..K },
                    Key { at: 1.0, ..K },
                ],
                over: 4,
                ..PLAY
            } },
            Act::Checks => const { &Play {
                keys: &[
                    K,
                    Key { at: 0.2, nod: 0.4, turn: -0.2, hands: [chest(27.0, 4.0, 2.0).way(0.1, 1.0, 0.0).thumb(-0.8, 0.0, 0.6), OWN], ..K },
                    Key { at: 0.75, nod: 0.4, turn: -0.2, hands: [chest(27.0, 4.0, 2.0).way(0.1, 1.0, 0.0).thumb(-0.8, 0.0, 0.6), OWN], ..K },
                    Key { at: 1.0, ..K },
                ],
                ..IDLE
            } },
            // One cuff pulled straight, and the other.
            Act::Cuffs => const { &Play {
                keys: &[
                    K,
                    Key { at: 0.18, nod: 0.3, hands: [chest(30.0, -4.0, -8.0).way(0.7, 0.7, 0.0), chest(25.0, -2.0, -8.0).way(0.3, -0.9, 0.0)], ..K },
                    Key { at: 0.42, nod: 0.3, hands: [chest(34.0, -10.0, -6.0).way(0.9, 0.3, 0.0), chest(22.0, 0.0, -8.0).way(0.3, -0.9, 0.0)], ..K },
                    Key { at: 0.58, nod: 0.3, hands: [chest(25.0, 2.0, -8.0).way(0.3, 0.9, 0.0), chest(30.0, 4.0, -8.0).way(0.7, -0.7, 0.0)], ..K },
                    Key { at: 0.82, nod: 0.3, hands: [chest(22.0, 0.0, -8.0).way(0.3, 0.9, 0.0), chest(34.0, 10.0, -6.0).way(0.9, -0.3, 0.0)], ..K },
                    Key { at: 1.0, ..K },
                ],
                ..IDLE
            } },
            // The weight on one leg, a hand to the back of the neck.
            Act::Neck => const { &Play {
                keys: &[
                    K,
                    Key { at: 0.25, aside: 0.05, nod: 0.35, turn: 0.25, hands: [OWN, head(-9.0, 9.0, 2.0).way(-0.5, -0.8, 0.2).elbow(0.3, 1.0, 0.4)], ..K },
                    Key { at: 0.5, aside: 0.05, nod: 0.25, turn: -0.35, hands: [OWN, head(-9.0, 9.0, 0.0).way(-0.5, -0.8, 0.2).elbow(0.3, 1.0, 0.4)], ..K },
                    Key { at: 0.75, aside: 0.05, nod: -0.1, hands: [OWN, head(-9.0, 9.0, 2.0).way(-0.5, -0.8, 0.2).elbow(0.3, 1.0, 0.4)], ..K },
                    Key { at: 1.0, ..K },
                ],
                ..IDLE
            } },
            Act::Behind => const { &Play { keys: &[Key { lean: -0.05, hands: both(chest(-19.0, 3.0, -29.0).way(-0.1, -0.7, -0.5).elbow(-0.7, 1.0, 0.0)), ..K }], ..IDLE } },
            Act::Crossed => const { &Play {
                keys: &[Key {
                    lean: -0.04,
                    hands: [chest(20.0, 9.0, -3.0).way(0.0, 1.0, 0.25).elbow(0.2, -1.0, -0.9), chest(25.0, -8.0, 1.0).way(-0.1, -1.0, 0.2).elbow(0.2, 1.0, -0.9)],
                    ..K
                }],
                ..IDLE
            } },
            Act::Belt => const { &Play { keys: &[Key { aside: 0.05, lean: -0.03, hands: both(chest(10.0, 18.0, -28.0).way(0.3, -0.4, -0.8).elbow(-0.2, 1.0, 0.1)), ..K }], ..IDLE } },
            Act::Smoke => const { &Play {
                keys: &[
                    SMOKE_DOWN,
                    Key { at: 0.42, ..SMOKE_DOWN },
                    Key { at: 0.54, nod: 0.05, hands: [SMOKE_DOWN.hands[0], head(17.0, 6.0, -4.0).way(-0.6, -0.3, 0.7).elbow(0.3, 0.7, -1.0)], ..K },
                    Key { at: 0.68, nod: 0.05, hands: [SMOKE_DOWN.hands[0], head(17.0, 6.0, -4.0).way(-0.6, -0.3, 0.7).elbow(0.3, 0.7, -1.0)], ..K },
                    Key { at: 0.8, nod: -0.2, ..SMOKE_DOWN },
                    Key { at: 1.0, ..SMOKE_DOWN },
                ],
                round: 7.0,
                ..IDLE
            } },
            Act::Watch => const { &Play {
                keys: &[
                    Key { hands: HIPS, ..K },
                    Key { at: 0.66, hands: HIPS, ..K },
                    Key { at: 0.74, nod: 0.4, turn: -0.2, hands: [chest(27.0, 4.0, 2.0).way(0.1, 1.0, 0.0).thumb(-0.8, 0.0, 0.6), HIPS[1]], ..K },
                    Key { at: 0.9, nod: 0.4, turn: -0.2, hands: [chest(27.0, 4.0, 2.0).way(0.1, 1.0, 0.0).thumb(-0.8, 0.0, 0.6), HIPS[1]], ..K },
                    Key { at: 1.0, hands: HIPS, ..K },
                ],
                round: 9.0,
                ..IDLE
            } },
            Act::Drink => const { &Play {
                keys: &[
                    GLASS,
                    Key { at: 0.62, ..GLASS },
                    Key { at: 0.72, nod: -0.25, hands: [OWN, head(18.0, 4.0, -5.0).way(-0.3, -0.6, 0.5).elbow(0.4, 0.8, -0.8)], ..K },
                    Key { at: 0.82, nod: -0.32, hands: [OWN, head(17.0, 4.0, -2.0).way(-0.4, -0.6, 0.5).elbow(0.4, 0.8, -0.6)], ..K },
                    Key { at: 0.93, ..GLASS },
                    Key { at: 1.0, ..GLASS },
                ],
                round: 7.5,
                ..IDLE
            } },
            // One arm across, and the chin on the other hand.
            Act::Chin => const { &Play {
                keys: &[Key { aside: 0.04, nod: 0.08, hands: [chest(21.0, 8.0, -8.0).way(0.0, 1.0, 0.0).elbow(0.1, -1.0, -0.9), head(16.0, 3.0, -15.0).way(-0.4, -0.2, 0.9).elbow(0.3, 0.3, -1.0)], ..K }],
                ..IDLE
            } },
            Act::Hip => const { &Play { keys: &[Key { aside: -0.06, turn: 0.15, hands: [HIPS[0], OWN], ..K }], ..IDLE } },
            // Broad before the door, one hand over the other.
            Act::Minder => const { &Play {
                keys: &[
                    Key { lean: -0.04, turn: -0.35, hands: LOW, ..K },
                    Key { at: 0.4, lean: -0.04, turn: -0.35, hands: LOW, ..K },
                    Key { at: 0.5, lean: -0.04, turn: 0.35, hands: LOW, ..K },
                    Key { at: 0.9, lean: -0.04, turn: 0.35, hands: LOW, ..K },
                    Key { at: 1.0, lean: -0.04, turn: -0.35, hands: LOW, ..K },
                ],
                round: 8.0,
                ..IDLE
            } },
            // A cloth round the inside of a glass.
            Act::Wipe => const { &Play {
                keys: &[
                    Key { nod: 0.3, hands: [WIPED, chest(33.0, 8.0, -4.0).way(0.4, -0.7, -0.5)], ..K },
                    Key { at: 0.25, nod: 0.3, hands: [WIPED, chest(37.0, 5.0, -6.0).way(0.4, -0.7, -0.5)], ..K },
                    Key { at: 0.5, nod: 0.3, hands: [WIPED, chest(33.0, 1.0, -4.0).way(0.4, -0.7, -0.5)], ..K },
                    Key { at: 0.75, nod: 0.3, hands: [WIPED, chest(29.0, 5.0, -2.0).way(0.4, -0.7, -0.5)], ..K },
                    Key { at: 1.0, nod: 0.3, hands: [WIPED, chest(33.0, 8.0, -4.0).way(0.4, -0.7, -0.5)], ..K },
                ],
                round: 1.1,
                ..IDLE
            } },
            // What came and what did not, down a list.
            Act::Board => const { &Play {
                keys: &[
                    Key { nod: 0.42, hands: [HOLDS_BOARD, chest(31.0, 7.0, 0.0).way(0.5, -0.8, -0.1)], ..K },
                    Key { at: 0.3, nod: 0.42, hands: [HOLDS_BOARD, chest(31.0, 3.0, 0.0).way(0.5, -0.8, -0.1)], ..K },
                    Key { at: 0.55, nod: 0.42, hands: [HOLDS_BOARD, chest(29.0, 7.0, -4.0).way(0.5, -0.8, -0.1)], ..K },
                    Key { at: 0.68, nod: -0.05, turn: 0.5, hands: [HOLDS_BOARD, chest(29.0, 9.0, -5.0).way(0.5, -0.8, -0.1)], ..K },
                    Key { at: 0.9, nod: -0.05, turn: 0.5, hands: [HOLDS_BOARD, chest(29.0, 9.0, -5.0).way(0.5, -0.8, -0.1)], ..K },
                    Key { at: 1.0, nod: 0.42, hands: [HOLDS_BOARD, chest(31.0, 7.0, 0.0).way(0.5, -0.8, -0.1)], ..K },
                ],
                round: 5.0,
                ..IDLE
            } },
            // An open hand that goes with the words.
            Act::Talk => const { &Play {
                keys: &[
                    Key { hands: [OWN, chest(27.0, 19.0, -10.0).way(0.8, 0.2, 0.3).thumb(0.0, 1.0, 0.2)], ..K },
                    Key { at: 0.3, nod: 0.1, hands: [OWN, chest(36.0, 25.0, -2.0).way(0.8, 0.4, 0.4).thumb(0.0, 1.0, 0.2)], ..K },
                    Key { at: 0.5, hands: [OWN, chest(30.0, 21.0, -8.0).way(0.8, 0.2, 0.3).thumb(0.0, 1.0, 0.2)], ..K },
                    Key { at: 0.75, nod: 0.12, hands: [OWN, chest(34.0, 16.0, 0.0).way(0.9, -0.1, 0.4).thumb(0.0, 1.0, 0.2)], ..K },
                    Key { at: 1.0, hands: [OWN, chest(27.0, 19.0, -10.0).way(0.8, 0.2, 0.3).thumb(0.0, 1.0, 0.2)], ..K },
                ],
                round: 1.5,
                over: 12,
                ..PLAY
            } },
            // A hand at the holster, up on his toes to hear it again.
            Act::Listen => const { &Play { keys: &[Key { hips: vec3(2.0, 0.0, 1.0), lean: 0.1, hands: [OWN, HOLSTER], ..K }], ..PLAY } },
            Act::Wary => const { &Play { keys: &[Key { hips: vec3(0.0, 0.0, -4.0), lean: 0.14, hands: [chest(26.0, -22.0, -14.0), HOLSTER], ..K }], ..PLAY } },
            // A lamp at the shoulder, low on one side and then the other.
            Act::Search => const { &Play {
                keys: &[
                    Key { hips: vec3(0.0, 0.0, -5.0), lean: 0.22, aside: -0.12, nod: 0.2, turn: -0.45, hands: [LAMP, HOLSTER], ..K },
                    Key { at: 0.35, hips: vec3(0.0, 0.0, -7.0), lean: 0.3, aside: -0.16, nod: 0.3, turn: -0.5, hands: [LAMP, HOLSTER], ..K },
                    Key { at: 0.5, hips: vec3(0.0, 0.0, -5.0), lean: 0.22, aside: 0.12, nod: 0.2, turn: 0.45, hands: [LAMP, HOLSTER], ..K },
                    Key { at: 0.85, hips: vec3(0.0, 0.0, -7.0), lean: 0.3, aside: 0.16, nod: 0.3, turn: 0.5, hands: [LAMP, HOLSTER], ..K },
                    Key { at: 1.0, hips: vec3(0.0, 0.0, -5.0), lean: 0.22, aside: -0.12, nod: 0.2, turn: -0.45, hands: [LAMP, HOLSTER], ..K },
                ],
                round: 3.2,
                over: 14,
                ..PLAY
            } },
            // The radio at the mouth, and his head down to it.
            Act::Radio => const { &Play {
                keys: &[
                    Key { lean: 0.06, nod: 0.12, turn: -0.3, hands: [RADIO, OWN], ..K },
                    Key { at: 0.5, lean: 0.1, nod: 0.2, turn: -0.35, hands: [RADIO, OWN], ..K },
                    Key { at: 1.0, lean: 0.02, nod: 0.0, turn: -0.2, hands: [RADIO, OWN], ..K },
                ],
                shakes: vec3(0.6, 0.4, 0.8),
                sways: 0.02,
                beats: 2.2,
                over: 7,
                ..PLAY
            } },
            // Picked up, at the ear for as long as he wonders, and put away.
            Act::Phone => const { &Play {
                keys: &[
                    Key { hips: vec3(-6.0, 0.0, -22.0), lean: 0.75, nod: 0.3, hands: [OWN, floor(32.0, 20.0, 24.0).way(0.4, 0.0, -0.9)], ..K },
                    Key { at: 0.05, hips: vec3(-6.0, 0.0, -22.0), lean: 0.75, nod: 0.3, hands: [OWN, floor(32.0, 20.0, 24.0).way(0.4, 0.0, -0.9)], ..K },
                    Key { at: 0.13, ..CALLS },
                    Key { at: 0.45, turn: -0.4, ..CALLS },
                    Key { at: 0.75, turn: 0.35, ..CALLS },
                    Key { at: 0.88, ..CALLS },
                    Key { at: 0.92, nod: 0.45, hands: [HIPS[0], chest(29.0, 7.0, 6.0).way(0.4, -0.4, 0.8)], ..K },
                    Key { at: 0.97, nod: 0.45, hands: [HIPS[0], chest(29.0, 7.0, 6.0).way(0.4, -0.4, 0.8)], ..K },
                    Key { at: 1.0, hands: [OWN, chest(6.0, 19.0, -28.0).way(0.2, -0.3, -0.9)], ..K },
                ],
                ..PLAY
            } },
            // Over one who lies there: a hand to the head.
            Act::Shock => const { &Play {
                keys: &[Key { lean: 0.16, nod: 0.55, hands: [chest(28.0, -24.0, -14.0).way(0.8, -0.2, -0.3), head(2.0, 12.0, 20.0).way(-0.3, -0.8, 0.3).elbow(0.4, 1.0, 0.2)], ..K }],
                sways: 0.03,
                beats: 0.6,
                ..PLAY
            } },
            // Back off the heels, both hands at the arm, until the knees go.
            Act::Held => const { &Play {
                keys: &[
                    Key { hips: vec3(2.0, 0.0, -3.0), lean: -0.2, nod: -0.35, hands: CLAWS, ..K },
                    Key { at: 0.6, hips: vec3(4.0, 0.0, -6.0), lean: -0.3, nod: -0.4, hands: CLAWS, ..K },
                    Key { at: 1.0, hips: vec3(4.0, 0.0, -26.0), lean: -0.1, nod: 0.45, hands: [chest(14.0, -22.0, -20.0), chest(18.0, 18.0, -6.0)], ..K },
                ],
                shakes: vec3(1.5, 3.0, 2.5),
                sways: 0.06,
                beats: 3.4,
                over: 6,
                ..PLAY
            } },
            // Both forearms over the eyes, and one down again as they clear.
            Act::Dazed => const { &Play {
                keys: &[
                    Key { hips: vec3(-4.0, 0.0, -9.0), lean: 0.34, nod: 0.45, hands: EYES, ..K },
                    Key { at: 0.4, hips: vec3(-4.0, 0.0, -7.0), lean: 0.28, nod: 0.35, hands: EYES, ..K },
                    Key { at: 1.0, lean: 0.12, nod: 0.05, hands: [chest(30.0, -26.0, -6.0), head(14.0, 12.0, 8.0).way(-0.2, -0.9, 0.4).elbow(0.4, 1.0, -0.3)], ..K },
                ],
                shakes: vec3(0.8, 0.8, 1.0),
                sways: 0.1,
                beats: 0.55,
                over: 6,
                ..PLAY
            } },
            // A hand to the neck, a look at it, and slowly down on the feet.
            Act::Drowsy => const { &Play {
                keys: &[
                    Key { nod: 0.1, turn: -0.3, hands: [OWN, head(-1.0, 11.0, -2.0).way(-0.4, -0.8, 0.4).elbow(0.4, 1.0, 0.0)], ..K },
                    Key { at: 0.12, nod: 0.1, turn: -0.3, hands: [OWN, head(-1.0, 11.0, -2.0).way(-0.4, -0.8, 0.4).elbow(0.4, 1.0, 0.0)], ..K },
                    Key { at: 0.24, nod: 0.45, hands: [OWN, chest(28.0, 8.0, 6.0).way(0.5, -0.4, 0.8)], ..K },
                    Key { at: 0.4, nod: 0.3, lean: 0.06, ..K },
                    Key { at: 0.7, hips: vec3(0.0, 0.0, -7.0), nod: 0.5, lean: 0.14, aside: 0.08, ..K },
                    Key { at: 1.0, hips: vec3(0.0, 0.0, -18.0), nod: 0.8, lean: 0.3, aside: -0.12, hands: [chest(34.0, -32.0, -4.0), OWN], ..K },
                ],
                sways: 0.09,
                beats: 0.45,
                over: 5,
                ..PLAY
            } },
            // A hand on the stomach, then both, then one at the throat.
            Act::Sick => const { &Play {
                keys: &[
                    Key { ..K },
                    Key { at: 0.08, lean: 0.08, nod: 0.15, hands: [OWN, BELLY[1]], ..K },
                    Key { at: 0.35, lean: 0.14, nod: 0.2, hands: [OWN, BELLY[1]], ..K },
                    Key { at: 0.45, hips: vec3(-3.0, 0.0, -5.0), lean: 0.4, nod: 0.3, hands: BELLY, ..K },
                    Key { at: 0.72, hips: vec3(-3.0, 0.0, -6.0), lean: 0.44, nod: 0.3, hands: BELLY, ..K },
                    Key { at: 0.8, hips: vec3(-4.0, 0.0, -12.0), lean: 0.6, nod: 0.1, hands: [head(12.0, -4.0, -12.0).way(-0.4, 0.4, 0.8), BELLY[1]], ..K },
                    Key { at: 1.0, hips: vec3(-4.0, 0.0, -20.0), lean: 0.78, nod: 0.3, hands: [head(12.0, -4.0, -12.0).way(-0.4, 0.4, 0.8), BELLY[1]], ..K },
                ],
                sways: 0.05,
                beats: 0.9,
                over: 16,
                ..PLAY
            } },
            // Small, with the arms over the head.
            Act::CowerHead => const { &Play {
                keys: &[Key { ..K }, Key { at: 1.0, lean: 0.2, nod: 0.75, hands: both(head(5.0, 10.0, 21.0).way(-0.6, -0.8, 0.1).elbow(0.8, 0.8, -0.2)), ..K }],
                shakes: vec3(0.5, 0.5, 0.7),
                beats: 6.0,
                ..PLAY
            } },
            Act::CowerEars => const { &Play {
                keys: &[Key { ..K }, Key { at: 1.0, lean: 0.12, nod: 0.55, hands: both(head(3.0, 13.0, 7.0).way(-0.4, -0.3, 0.9).elbow(0.6, 0.9, -0.7)), ..K }],
                shakes: vec3(0.5, 0.5, 0.7),
                beats: 6.5,
                ..PLAY
            } },
            // Do not shoot: both palms out ahead.
            Act::CowerBegs => const { &Play {
                keys: &[Key { ..K }, Key { at: 1.0, lean: -0.12, nod: 0.05, hands: both(chest(40.0, 17.0, 18.0).way(0.35, 0.05, 0.95).thumb(0.0, -1.0, 0.0)), ..K }],
                shakes: vec3(0.6, 0.6, 0.8),
                beats: 5.0,
                ..PLAY
            } },
            // Away, with the hands up about the ears.
            Act::Panic => const { &Play {
                keys: &[Key { lean: 0.1, hands: both(head(12.0, 24.0, 10.0).way(-0.1, -0.1, 1.0).elbow(0.2, 1.0, -0.7)), ..K }],
                shakes: vec3(4.0, 5.0, 6.0),
                beats: 2.8,
                ..PLAY
            } },
            // The left arm in the shield's grip, wherever that is.
            Act::Shields => const { &Play { keys: &[Key { hips: vec3(0.0, 0.0, -9.0), lean: 0.12, hands: [place(-9.0, 0.0, 4.0).way(0.3, 0.6, 0.6).elbow(-0.3, -0.9, -0.5), OWN], ..K }], ..PLAY } },
            // A boot in the fire, again and again.
            Act::Stamp => const { &Play {
                keys: &[
                    Key { hips: vec3(-2.0, -5.0, 88.0), lean: 0.12, nod: 0.4, feet: [vec3(-6.0, -9.0, 9.0), vec3(26.0, 8.0, 46.0)], toes: [0.0, 0.1], ..AIR },
                    Key { at: 0.35, hips: vec3(-2.0, -5.0, 88.0), lean: 0.12, nod: 0.4, feet: [vec3(-6.0, -9.0, 9.0), vec3(26.0, 8.0, 46.0)], toes: [0.0, 0.1], ..AIR },
                    Key { at: 0.55, hips: vec3(0.0, -4.0, 84.0), lean: 0.24, nod: 0.45, feet: [vec3(-6.0, -9.0, 9.0), vec3(32.0, 8.0, 11.0)], toes: [0.0, 0.0], ..AIR },
                    Key { at: 0.7, hips: vec3(0.0, -4.0, 84.0), lean: 0.24, nod: 0.45, feet: [vec3(-6.0, -9.0, 9.0), vec3(32.0, 8.0, 11.0)], toes: [0.0, 0.0], ..AIR },
                    Key { at: 1.0, hips: vec3(-2.0, -5.0, 88.0), lean: 0.12, nod: 0.4, feet: [vec3(-6.0, -9.0, 9.0), vec3(26.0, 8.0, 46.0)], toes: [0.0, 0.1], ..AIR },
                ],
                round: 0.55,
                over: 10,
                ..IN_AIR
            } },
            // From one switch to the next in the box.
            Act::Switches => const { &Play {
                keys: &[
                    Key { lean: 0.1, hands: [chest(42.0, -20.0, 12.0), chest(43.0, 4.0, 24.0)], ..K },
                    Key { at: 0.33, lean: 0.1, hands: [chest(42.0, -20.0, 12.0), chest(43.0, 12.0, 16.0)], ..K },
                    Key { at: 0.66, lean: 0.1, hands: [chest(42.0, -20.0, 12.0), chest(43.0, 9.0, 28.0)], ..K },
                    Key { at: 1.0, lean: 0.1, hands: [chest(42.0, -20.0, 12.0), chest(43.0, 4.0, 24.0)], ..K },
                ],
                round: 1.3,
                ..PLAY
            } },
            // The bolt back and home, the barrel still over the rail.
            // The left hand goes over to it: the right one has the gun.
            Act::Bolt => const { &Play {
                keys: &[
                    K,
                    Key { at: 0.2, hands: [chest(36.0, 12.0, 25.0).way(0.3, 0.9, 0.2), OWN], ..K },
                    Key { at: 0.42, hands: [chest(23.0, 12.0, 26.0).way(0.3, 0.9, 0.2), OWN], ..K },
                    Key { at: 0.62, hands: [chest(36.0, 12.0, 25.0).way(0.3, 0.9, 0.2), OWN], ..K },
                    Key { at: 0.85, ..K },
                ],
                over: 4,
                ..PLAY
            } },
        }
    }

    /// What is in the hands for it, `share` of the way through.
    pub fn props(self, share: f32) -> &'static [Prop] {
        const STEEL: u32 = 0x9a_a4_ac;
        const DARK: u32 = 0x2a_2e_36;
        const TIN: Prop = Prop::new(1, vec3(8.0, 6.0, 6.0), vec3(1.0, 4.0, 10.0), 0xc8_40_38);
        match self {
            Act::Pick => const { &[Prop::new(1, vec3(1.0, 1.0, 11.0), vec3(0.0, 1.0, 15.0), STEEL), Prop::new(0, vec3(1.0, 1.0, 9.0), vec3(0.0, 1.0, 15.0), STEEL)] },
            Act::Drill => const { &[Prop::new(1, vec3(26.0, 22.0, 42.0), vec3(0.0, 14.0, 22.0), 0xb8_8a_20)] },
            Act::Fix => const { &[Prop::new(1, vec3(3.0, 3.0, 26.0), vec3(0.0, 1.0, 20.0), STEEL), Prop::new(1, vec3(8.0, 3.4, 6.0), vec3(0.0, 1.0, 33.0), STEEL)] },
            Act::Light if (0.24..0.9).contains(&share) => {
                const { &[Prop::new(1, vec3(1.0, 1.0, 7.0), vec3(0.0, 1.0, 15.0), 0xd8_c0_90), Prop::new(1, vec3(3.0, 3.0, 5.0), vec3(0.0, 1.0, 20.0), 0xff_c0_50).lit()] }
            }
            Act::Tin if share > 0.38 => const { &[TIN] },
            Act::Pour => const { &[TIN] },
            Act::Plan => const { &[Prop::new(1, vec3(1.0, 34.0, 26.0), vec3(1.0, 17.0, 14.0), 0xe8_e0_c8)] },
            Act::Reload if share < 0.3 || (0.44..0.8).contains(&share) => const { &[Prop::new(0, vec3(3.6, 2.4, 10.0), vec3(0.0, 2.0, 14.0), DARK)] },
            Act::ReloadLong if (0.12..0.36).contains(&share) || (0.46..0.8).contains(&share) => {
                const { &[Prop::new(0, vec3(6.0, 3.0, 16.0), vec3(0.0, 2.0, 16.0), DARK)] }
            }
            Act::LoadOne if share < 0.66 => const { &[Prop::new(0, vec3(2.6, 2.6, 7.0), vec3(0.0, 1.0, 13.0), 0xc8_40_38)] },
            Act::Smoke => const { &[Prop::new(1, vec3(1.4, 1.4, 7.0), vec3(0.0, 1.0, 17.0), 0xf0_ec_e0), Prop::new(1, vec3(1.8, 1.8, 2.0), vec3(0.0, 1.0, 21.0), 0xff_70_30).lit()] },
            Act::Drink => const { &[Prop::new(1, vec3(10.0, 5.0, 5.0), vec3(1.0, 4.0, 10.0), 0xc8_a0_48)] },
            Act::Wipe => const { &[Prop::new(0, vec3(11.0, 7.0, 7.0), vec3(1.0, 5.0, 10.0), 0xb8_d0_d8), Prop::new(1, vec3(10.0, 4.0, 9.0), vec3(0.0, 3.0, 11.0), 0xf0_f0_ec)] },
            Act::Board => const { &[Prop::new(0, vec3(1.6, 30.0, 21.0), vec3(3.4, 0.0, 14.0), 0xa8_78_48), Prop::new(0, vec3(0.8, 25.0, 17.0), vec3(4.8, 0.0, 14.0), 0xf0_ec_dc)] },
            Act::Radio => {
                const { &[Prop::new(0, vec3(6.0, 4.5, 15.0), vec3(0.0, 3.0, 11.0), DARK), Prop::new(0, vec3(1.4, 1.4, 11.0), vec3(-2.0, 3.0, 23.0), DARK), Prop::new(0, vec3(2.4, 2.4, 2.4), vec3(1.6, 3.0, 19.0), 0xff_40_30).lit()] }
            }
            Act::Phone if share > 0.04 => const { &[Prop::new(1, vec3(7.0, 3.0, 15.0), vec3(0.0, 3.0, 10.0), DARK), Prop::new(1, vec3(5.0, 0.8, 9.0), vec3(0.0, 4.8, 11.0), 0x60_ff_a0).lit()] },
            Act::Search => const { &[Prop::new(0, vec3(5.0, 5.0, 17.0), vec3(0.0, 1.0, 13.0), DARK), Prop::new(0, vec3(6.5, 6.5, 3.0), vec3(0.0, 1.0, 23.0), 0xff_f4_c8).lit()] },
            _ => &[],
        }
    }

    /// Whether they go close up to the edge it is about, from wherever they are.
    pub fn hugs(self) -> bool {
        matches!(self, Act::Scale | Act::MountHigh | Act::Lower)
    }

    /// How far ahead of the feet, in centimeters, the middle of what the hands are at is
    /// for the act to look right, or None where that is of no matter: a body goes up to it.
    pub fn reach(self) -> Option<f32> {
        Some(match self {
            Act::Revive => 62.0,
            Act::Pick | Act::Force => 60.0,
            Act::Drill => 74.0,
            Act::Fix => 72.0,
            Act::Take => 80.0,
            Act::Light => 92.0,
            Act::Lift | Act::Arm => 38.0,
            Act::Fill => 44.0,
            Act::Grab | Act::Dress => 48.0,
            Act::Finish => 50.0,
            Act::Hide => 95.0,
            Act::Push => 72.0,
            Act::Tin | Act::Pour | Act::Winch | Act::Fuses => 62.0,
            _ => return None,
        })
    }

    /// Whether a gun can stay in the hands through it.
    pub fn spares_guns(self) -> bool {
        matches!(
            self,
            Act::None | Act::Hurt | Act::Kneeling | Act::Land | Act::Fall | Act::Radio | Act::Shields | Act::Stamp | Act::Bolt | Act::Point | Act::Beckon | Act::Blind | Act::Stoop | Act::Drowsy | Act::Reload | Act::ReloadLong
                | Act::LoadOne
        )
    }
}

/// A small thing in a hand, the left 0 or the right.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub hand: usize,
    /// Its size along the thumb, through the palm and along the fingers, and where its
    /// middle is from the wrist: toward the thumb, off the palm and along the fingers.
    pub size: Vec3,
    pub at: Vec3,
    pub color: u32,
    pub lit: bool,
}

impl Prop {
    const fn new(hand: usize, size: Vec3, at: Vec3, color: u32) -> Prop {
        Prop { hand, size, at, color, lit: false }
    }

    const fn lit(self) -> Prop {
        Prop { lit: true, ..self }
    }
}

const GRIPS: [To; 2] = [
    chest(33.0, -9.0, 22.0).way(0.5, 0.8, 0.2).thumb(-0.3, 0.2, 1.0).elbow(-0.1, -1.0, -0.6),
    chest(40.0, -4.0, 19.0).way(0.1, -1.0, 0.2).thumb(-0.8, 0.0, 0.6).elbow(0.5, 1.0, -0.5),
];
const CLAWS: [To; 2] = [
    chest(19.0, -5.0, 22.0).way(-0.2, 0.5, 0.8).thumb(0.5, 0.8, 0.0).elbow(0.5, -0.9, -0.6),
    chest(20.0, 9.0, 21.0).way(-0.2, -0.5, 0.8).thumb(0.5, -0.8, 0.0).elbow(0.5, 0.9, -0.6),
];
const EYES: [To; 2] = [
    head(17.0, -3.0, 12.0).way(-0.1, 1.0, 0.2).thumb(-0.3, 0.0, 1.0).elbow(0.6, -1.0, -0.5),
    head(20.0, 5.0, 7.0).way(-0.1, -1.0, 0.2).thumb(-0.3, 0.0, 1.0).elbow(0.6, 1.0, -0.5),
];
const BELLY: [To; 2] = [chest(20.0, 6.0, -20.0).way(0.0, 1.0, 0.0).elbow(0.0, -1.0, -0.4), chest(17.0, -3.0, -23.0).way(0.0, -1.0, 0.0).elbow(0.0, 1.0, -0.4)];
const HIPS: [To; 2] = both(chest(3.0, 21.0, -28.0).way(0.6, -0.5, -0.6).elbow(-0.6, 1.0, 0.2));
const LOW: [To; 2] = [chest(17.0, 0.0, -34.0).way(0.2, 0.7, -0.7).elbow(-0.2, -1.0, 0.0), chest(20.0, 2.0, -31.0).way(0.2, -0.7, -0.7).elbow(-0.2, 1.0, 0.0)];
const HANGS: [To; 2] = both(place(0.0, 17.0, -1.0).way(0.35, -0.1, 1.0).thumb(0.2, -1.0, 0.0).elbow(-0.5, 0.8, -0.6));
const TIPPED: To = chest(27.0, 8.0, -3.0).way(0.75, -0.35, 0.55).thumb(-0.5, -0.2, 0.8).elbow(-0.3, 0.8, -1.0);
const BELT: To = chest(8.0, -18.0, -29.0).way(0.3, 0.3, -0.9).elbow(-0.8, -0.8, 0.0);
const HOLSTER: To = chest(3.0, 21.0, -28.0).way(0.3, -0.2, -0.9).elbow(-0.8, 0.8, 0.0);
const LAMP: To = chest(24.0, -20.0, 26.0).way(1.0, 0.1, -0.2).elbow(0.0, -0.8, -0.8);
const RADIO: To = head(14.0, -10.0, -6.0).way(-0.2, 0.3, 0.9).thumb(-0.6, 0.6, 0.0).elbow(0.4, -0.9, -0.7);
const WIPED: To = chest(32.0, -8.0, -8.0).way(0.5, 0.8, 0.2);
const HOLDS_BOARD: To = chest(26.0, -11.0, -6.0).way(0.6, 0.8, 0.25).thumb(-0.8, 0.3, 0.6);
const SMOKE_DOWN: Key = Key { aside: 0.04, hands: [chest(12.0, 8.0, -14.0).way(0.0, 1.0, 0.0).elbow(-0.1, -1.0, -0.7), chest(24.0, 22.0, -18.0).way(0.7, -0.1, 0.4)], ..K };
const GLASS: Key = Key { hands: [OWN, chest(27.0, 11.0, -4.0).way(0.6, -0.7, 0.2)], ..K };
const CALLS: Key = Key { nod: 0.05, aside: 0.03, hands: [HIPS[0], head(3.0, 13.0, 1.0).way(0.0, -0.3, 1.0).thumb(-1.0, 0.0, 0.0).elbow(0.4, 0.9, -0.7)], ..K };
const BLIND: Key = Key { hips: vec3(-4.0, 0.0, -10.0), lean: -0.04, nod: 0.3, turn: -0.35, hands: [EYES[0], OWN], ..K };
const FIX_UP: Key = Key { hips: vec3(0.0, 0.0, 80.0), lean: 0.36, twist: -0.2, nod: 0.2, hands: [chest(46.0, -13.0, -14.0), chest(22.0, 20.0, 28.0).way(0.1, 0.0, 1.0)], ..STAND };
const FIX_DOWN: Key = Key { hips: vec3(2.0, 0.0, 78.0), lean: 0.46, twist: 0.2, nod: 0.2, hands: [chest(46.0, -13.0, -14.0), chest(42.0, 9.0, -8.0).way(0.9, 0.0, -0.2)], ..STAND };
const FILL_BAG: Key = Key { lean: 0.6, nod: 0.35, hands: [floor(36.0, -13.0, 38.0), floor(44.0, 12.0, 34.0).way(0.5, 0.0, -0.8)], ..KNEEL };
const FILL_BELT: Key = Key { lean: 0.4, nod: 0.4, hands: [floor(36.0, -13.0, 38.0), chest(9.0, 19.0, -26.0).way(0.3, -0.6, -0.6)], ..KNEEL };

/// Leans a trunk ahead and to the right about its hips.
pub fn tip(pose: &mut Pose, lean: f32, aside: f32) {
    let tips = Turn3::about(vec3(0.0, 1.0, 0.0), lean) * Turn3::about(vec3(1.0, 0.0, 0.0), -aside);
    pose.neck = pose.hips + tips.apply(pose.neck - pose.hips);
    (pose.hip_right, pose.chest_right) = (tips.apply(pose.hip_right), tips.apply(pose.chest_right));
}

/// A body part of the way from one moment of an act to the next.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub key: Key,
    pub then: [To; 2],
    pub share: f32,
    pub legs: Legs,
    /// What the hands shake by just now.
    pub shakes: Vec3,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Act {
    /// How a body is at `share` of it, `clock` seconds into its breath.
    pub fn at(self, share: f32, clock: f32) -> Moment {
        let play = self.play();
        let share = if play.round > 0.0 { (clock / play.round).fract() } else { share.clamp(0.0, 1.0) };
        let next = play.keys.iter().position(|key| share < key.at).unwrap_or(play.keys.len());
        let (a, b) = (&play.keys[next.saturating_sub(1)], &play.keys[next.min(play.keys.len() - 1)]);
        let t = if b.at > a.at { (share - a.at) / (b.at - a.at) } else { 0.0 };
        let t = t * t * (3.0 - 2.0 * t);
        let (sin, cos) = trig::sin_cos((clock * play.beats).fract() * TAU);
        let two = |a: [Vec3; 2], b: [Vec3; 2]| [0, 1].map(|side| a[side] + (b[side] - a[side]) * t);
        let key = Key {
            at: share,
            hips: a.hips + (b.hips - a.hips) * t,
            lean: mix(a.lean, b.lean, t) + cos * play.sways * 0.4,
            aside: mix(a.aside, b.aside, t) + sin * play.sways,
            twist: mix(a.twist, b.twist, t),
            nod: mix(a.nod, b.nod, t),
            turn: mix(a.turn, b.turn, t),
            hands: a.hands,
            feet: two(a.feet, b.feet),
            toes: [0, 1].map(|side| mix(a.toes[side], b.toes[side], t)),
        };
        let shakes = vec3(play.shakes.x * cos, play.shakes.y * sin, play.shakes.z * sin);
        Moment { key, then: b.hands, share: t, legs: play.legs, shakes }
    }
}

impl Moment {
    /// Bends a trunk to it, and sets the feet where it has them. Whatever hung from the
    /// shoulders goes with them.
    pub fn bend(&self, pose: &mut Pose) {
        let key = &self.key;
        let spine = pose.neck - pose.hips;
        let nape = pose.neck;
        if self.legs == Legs::Walk {
            pose.hips = pose.hips + key.hips * CM;
        } else {
            pose.hips = key.hips * CM;
            for side in 0..2 {
                let (foot, toes) = (key.feet[side] * CM, key.toes[side]);
                let sign = [-1.0, 1.0][side];
                if self.legs == Legs::Stand {
                    pose.step(&BUILD, side, foot, toes, 0.12);
                } else {
                    let (sin, cos) = trig::sin_cos(toes);
                    (pose.ankles[side], pose.feet[side]) = (foot, vec3(cos, sign * 0.1, -sin));
                }
                // A knee on the floor points at it.
                pose.knees[side] = if self.legs == Legs::Stand && toes > 0.8 { vec3(1.0, sign * 0.15, -0.4) } else { vec3(1.0, sign * 0.3, 0.3) };
            }
        }
        pose.neck = pose.hips + spine;
        tip(pose, key.lean, key.aside);
        pose.twist(key.twist * 0.3, key.twist);
        let by = pose.neck - nape;
        pose.hands = pose.hands.map(|hand| hand + by);
    }
}
