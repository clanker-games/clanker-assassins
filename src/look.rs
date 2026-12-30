//! Who wears what. A person is a [`Body`], their own head and hands, in an
//! [`Outfit`] of a [`Paint`], and any body wears any outfit in any paint. The parts
//! are solids of `assets/people.mesh`, which `examples/people.rs` makes.

use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::acts::Act;
use crate::figure::{ARMS, CHEST, CM, HEAD, Hold, LEGS, Load, Pose, REST};

/// The heads and the hands, by who they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    Wren,
    Sable,
    Guard0,
    Guard1,
    Guard2,
    Heavy0,
    Heavy1,
    Vale,
    Brandt,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Roth,
    Hale,
    Dock0,
    Dock1,
    Ilse,
    Anton,
    Krag,
    Stroud,
}

impl Body {
    pub const ALL: [(Body, &'static str); 23] = [
        (Body::Wren, "wren"),
        (Body::Sable, "sable"),
        (Body::Guard0, "guard_0"),
        (Body::Guard1, "guard_1"),
        (Body::Guard2, "guard_2"),
        (Body::Heavy0, "heavy_0"),
        (Body::Heavy1, "heavy_1"),
        (Body::Vale, "vale"),
        (Body::Brandt, "brandt"),
        (Body::One, "one"),
        (Body::Two, "two"),
        (Body::Three, "three"),
        (Body::Four, "four"),
        (Body::Five, "five"),
        (Body::Six, "six"),
        (Body::Roth, "roth"),
        (Body::Hale, "hale"),
        (Body::Dock0, "dock_0"),
        (Body::Dock1, "dock_1"),
        (Body::Ilse, "ilse"),
        (Body::Anton, "anton"),
        (Body::Krag, "krag"),
        (Body::Stroud, "stroud"),
    ];
}

/// What one wears, each of its own shape. The first five come in every paint; a
/// guard's, a heavy's and the staff's are always one, so they are known by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outfit {
    Suit,
    Knit,
    Coat,
    Hood,
    Dress,
    Guard,
    Armor,
    Staff,
    /// One who loads ships: a bright vest and a helmet's color.
    Docker,
}

impl Outfit {
    pub const ALL: [(Outfit, &'static str); 9] = [
        (Outfit::Suit, "suit"),
        (Outfit::Knit, "knit"),
        (Outfit::Coat, "coat"),
        (Outfit::Hood, "hood"),
        (Outfit::Dress, "dress"),
        (Outfit::Guard, "guard"),
        (Outfit::Armor, "armor"),
        (Outfit::Staff, "staff"),
        (Outfit::Docker, "docker"),
    ];
    /// How many of them come in every paint, and are a player's to wear.
    pub const PAINTED: usize = 5;

    pub fn name(self) -> &'static str {
        Outfit::ALL[self as usize].1
    }
}

/// The colors an outfit comes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Paint {
    Charcoal,
    Wine,
    Cream,
    Teal,
    Orange,
    Lilac,
    Olive,
    Blue,
}

impl Paint {
    /// Each with its name and its color on the canvas, as a mark or a name has it.
    pub const ALL: [(Paint, &'static str, Color); 8] = [
        (Paint::Charcoal, "charcoal", Color::hex(0x8c_94_a4)),
        (Paint::Wine, "wine", Color::hex(0xc8_54_68)),
        (Paint::Cream, "cream", Color::hex(0xe8_d8_b0)),
        (Paint::Teal, "teal", Color::hex(0x4c_c0_b8)),
        (Paint::Orange, "orange", Color::hex(0xf0_8c_50)),
        (Paint::Lilac, "lilac", Color::hex(0xc0_9c_e0)),
        (Paint::Olive, "olive", Color::hex(0xa8_b4_70)),
        (Paint::Blue, "blue", Color::hex(0x88_b4_e4)),
    ];

    pub fn name(self) -> &'static str {
        Paint::ALL[self as usize].1
    }

    pub fn color(self) -> Color {
        Paint::ALL[self as usize].2
    }
}

/// Who someone is and what they have on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub body: Body,
    pub outfit: Outfit,
    pub paint: Paint,
}

impl Look {
    pub const fn new(body: Body, outfit: Outfit, paint: Paint) -> Look {
        Look { body, outfit, paint }
    }

    /// The next outfit a player may wear.
    pub fn next_outfit(self, by: i32) -> Look {
        let next = (self.outfit as i32 + by).rem_euclid(Outfit::PAINTED as i32) as usize;
        Look { outfit: Outfit::ALL[next].0, ..self }
    }

    /// The paint `by` on from this one, round and round.
    pub fn next_paint(self, by: i32) -> Look {
        let count = Paint::ALL.len() as i32;
        let next = (self.paint as i32 + by).rem_euclid(count);
        Look { paint: Paint::ALL[next as usize].0, ..self }
    }
}

const fn look(body: Body, outfit: Outfit, paint: Paint) -> Look {
    Look::new(body, outfit, paint)
}

/// What the two who play begin in.
pub const PLAYERS: [Look; 2] =
    [look(Body::Wren, Outfit::Suit, Paint::Charcoal), look(Body::Sable, Outfit::Knit, Paint::Teal)];
pub const GUARDS: [Look; 3] = [
    look(Body::Guard0, Outfit::Guard, Paint::Blue),
    look(Body::Guard1, Outfit::Guard, Paint::Blue),
    look(Body::Guard2, Outfit::Guard, Paint::Blue),
];
pub const HEAVIES: [Look; 2] =
    [look(Body::Heavy0, Outfit::Armor, Paint::Olive), look(Body::Heavy1, Outfit::Armor, Paint::Olive)];
/// The names on the pages: Vale in a wine suit, Brandt in a long cream coat, Roth in a
/// teal one, Hale in orange, and the Marrs in wine, both of them. Krag is in lilac, and Stroud in olive.
/// Sorn has a cream coat, and Tallow an orange suit. At the opera Quade wears lilac, Kessel
/// teal and Marchetti a cream dress.
pub const MARKS: [Look; 13] = [
    look(Body::Vale, Outfit::Suit, Paint::Wine),
    look(Body::Brandt, Outfit::Coat, Paint::Cream),
    look(Body::Roth, Outfit::Coat, Paint::Teal),
    look(Body::Hale, Outfit::Hood, Paint::Orange),
    look(Body::Ilse, Outfit::Dress, Paint::Wine),
    look(Body::Anton, Outfit::Coat, Paint::Wine),
    look(Body::Krag, Outfit::Coat, Paint::Lilac),
    look(Body::Stroud, Outfit::Hood, Paint::Olive),
    look(Body::Two, Outfit::Coat, Paint::Cream),
    look(Body::Three, Outfit::Suit, Paint::Orange),
    look(Body::Four, Outfit::Suit, Paint::Lilac),
    look(Body::Brandt, Outfit::Suit, Paint::Teal),
    look(Body::One, Outfit::Dress, Paint::Cream),
];
/// Those who are only there.
pub const GUESTS: [Look; 6] = [
    look(Body::One, Outfit::Dress, Paint::Orange),
    look(Body::Two, Outfit::Dress, Paint::Lilac),
    look(Body::Three, Outfit::Coat, Paint::Olive),
    look(Body::Four, Outfit::Suit, Paint::Cream),
    look(Body::Five, Outfit::Hood, Paint::Wine),
    look(Body::Six, Outfit::Suit, Paint::Blue),
];
pub const STAFF: [Look; 4] = [
    look(Body::Five, Outfit::Staff, Paint::Charcoal),
    look(Body::Six, Outfit::Staff, Paint::Charcoal),
    look(Body::Dock0, Outfit::Docker, Paint::Orange),
    look(Body::Dock1, Outfit::Docker, Paint::Orange),
];

/// The bones whose parts are a body's own; the others' are the outfit's. The spine
/// has none: the trunk hangs from the chest.
const OWN: [&str; 4] = ["neck", "head", "hand_l", "hand_r"];

/// The solids of `look`, each with the number of the bone it hangs from.
pub fn parts(look: &Look) -> &'static [(usize, &'static str)] {
    // Every look there can be, its names made once.
    static ALL: OnceLock<Vec<Vec<(usize, &'static str)>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut all = Vec::new();
        for (_, body) in Body::ALL {
            for (outfit, name) in Outfit::ALL {
                for (_, paint, _) in Paint::ALL {
                    let worn = if (outfit as usize) < Outfit::PAINTED { format!("{name}_{paint}") } else { name.to_string() };
                    let part = |bone: &str| -> &'static str {
                        let of = if OWN.contains(&bone) { body } else { &worn };
                        format!("{of}_{bone}").leak()
                    };
                    let bones = REST.iter().enumerate().filter(|(_, bone)| bone.name != "spine");
                    all.push(bones.map(|(k, bone)| (k, part(bone.name))).collect());
                }
            }
        }
        all
    });
    let at = (look.body as usize * Outfit::ALL.len() + look.outfit as usize) * Paint::ALL.len() + look.paint as usize;
    &all[at]
}

/// The solid of what a hand holds.
pub fn held(hold: Hold, quiet: bool) -> Option<&'static str> {
    match (hold, quiet) {
        (Hold::Nothing, _) => None,
        (Hold::Pistol, false) => Some("pistol"),
        (Hold::Pistol, true) => Some("pistol_quiet"),
        (Hold::Rifle, _) => Some("rifle"),
    }
}

/// Draws a long gun across someone's back.
pub fn draw_slung(d: &mut DrawList, solid: &'static str, pos: Vec3, pose: &Pose, tag: u32) {
    let chest = &pose.joints[CHEST];
    let across = Turn3::about(vec3(1.0, 0.0, 0.0), 0.62) * Turn3::about(vec3(0.0, 1.0, 0.0), 1.45);
    let at = chest.at + chest.turn.apply(vec3(-17.0, 9.0, 18.0) * CM);
    d.solid(solid, pos + at).orient(chest.turn * across).tag("held", tag);
}

/// Draws the plates of one who has them over what they wear.
pub fn draw_plates(d: &mut DrawList, pos: Vec3, pose: &Pose, tag: u32) {
    let [left, right] = ARMS;
    for (solid, bone) in [
        ("plates_chest", CHEST), ("plates_head", HEAD), ("plates_arm_l", left), ("plates_arm_r", right), ("plates_leg", LEGS[0]), ("plates_leg", LEGS[1]),
        ("plates_leg", LEGS[0] + 1), ("plates_leg", LEGS[1] + 1),
    ] {
        let joint = &pose.joints[bone];
        d.solid(solid, pos + joint.at).orient(joint.turn).tag("plates", tag);
    }
}

/// Draws a piece of gear in someone's right hand.
pub fn draw_in_hand(d: &mut DrawList, solid: &'static str, pos: Vec3, pose: &Pose, tag: u32) {
    let hand = &pose.joints[ARMS[1] + 2];
    let palm = (REST[ARMS[1] + 2].end - REST[ARMS[1] + 2].at) * (0.75 * CM);
    d.solid(solid, pos + hand.at + hand.turn.apply(palm)).orient(hand.turn).tag("held", tag);
}

/// Draws what is in the hands of one who is so far through an act.
pub fn draw_props(d: &mut DrawList, act: Act, share: f32, pos: Vec3, pose: &Pose, load: Load, tag: u32) {
    // One who has a case in the left hand has nothing else in it.
    for prop in act.props(share).iter().filter(|prop| prop.hand == 1 || load != Load::Case) {
        let palm = pose.palm(prop.hand);
        let out = if prop.hand == 1 { -1.0 } else { 1.0 };
        let at = palm.at + palm.turn.apply(vec3(prop.at.x, prop.at.y * out, -prop.at.z) * CM);
        let block = d.block(pos + at, prop.size * CM, Color::hex(prop.color)).orient(palm.turn);
        if prop.lit {
            block.no_shadow().shine(1.0).tag("held", tag);
        } else {
            block.tag("held", tag);
        }
    }
}

/// Draws a person who stands at `pos` in a scene.
pub fn draw(d: &mut DrawList, look: &Look, pos: Vec3, pose: &Pose, held: Option<&'static str>, tag: u32) {
    for &(bone, part) in parts(look) {
        let joint = &pose.joints[bone];
        d.solid(part, pos + joint.at).orient(joint.turn).tag("person", tag);
    }
    if let Some(held) = held {
        d.solid(held, pos + pose.grip.at).orient(pose.grip.turn).tag("held", tag);
    }
}
