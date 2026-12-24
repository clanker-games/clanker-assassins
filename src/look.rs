//! How people look: which skin of `assets/people` each wears, and the dyes over it
//! that make many people of seven.

use engine::prelude::*;

use crate::figure::{CM, Hold, Pose};

// The colors the skins are written in, as in `assets/palette.txt`.
pub const SKIN: Color = Color::hex(0xc0_82_62);
pub const DEEP: Color = Color::hex(0x74_44_2f);
const LIP: Color = Color::hex(0xa8_64_4f);
const HAIR: Color = Color::hex(0x2c_21_1b);
const SUIT: Color = Color::hex(0x23_27_2f);
const SHIRT: Color = Color::hex(0xc9_cb_ce);
const TROUSERS: Color = Color::hex(0x20_24_2b);
const VEST: Color = Color::hex(0x2b_2f_2c);
const LAPEL: Color = Color::hex(0x1c_20_27);

/// One person's clothes and coloring.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// The skin it wears, near, with its middling and far ones.
    pub skins: [&'static str; 3],
    pub dyes: &'static [(Color, Color)],
}

macro_rules! look {
    ($name:literal, $dyes:expr) => {
        Look { skins: [$name, concat!($name, "_mid"), concat!($name, "_far")], dyes: $dyes }
    };
}

const fn hex(rgb: u32) -> Color {
    Color::hex(rgb)
}

const DEEP_LIP: Color = hex(0x6b_38_30);

/// The two players: Wren in a charcoal suit, Sable in a black knit.
pub const PLAYERS: [Look; 2] = [
    look!("wren", &[]),
    look!("sable", &[
        (SHIRT, hex(0x1f_23_2a)),
        (SKIN, DEEP),
        (LIP, DEEP_LIP),
        (HAIR, hex(0x16_11_10)),
        (TROUSERS, hex(0x2a_2f_38)),
    ]),
];

/// Those who watch a place.
pub const GUARDS: [Look; 3] = [
    look!("guard", &[(SHIRT, hex(0x4a_5a_70))]),
    look!("guard", &[(SHIRT, hex(0x4a_5a_70)), (SKIN, DEEP), (LIP, DEEP_LIP)]),
    look!("guard", &[(SHIRT, hex(0x4a_5a_70)), (SKIN, hex(0xb0_74_52)), (HAIR, hex(0x5a_3a_22))]),
];

/// Those who come when it is loud.
pub const HEAVIES: [Look; 2] = [
    look!("heavy", &[(SHIRT, hex(0x33_38_36)), (VEST, hex(0x24_28_26))]),
    look!("heavy", &[(SHIRT, hex(0x33_38_36)), (VEST, hex(0x24_28_26)), (SKIN, DEEP), (LIP, DEEP_LIP)]),
];

/// Those a contract names.
pub const MARKS: [Look; 2] = [
    look!("mark", &[
        (SUIT, hex(0x5b_1f_2a)),
        (LAPEL, hex(0x3d_14_1d)),
        (TROUSERS, hex(0x1c_1c_22)),
        (HAIR, hex(0x77_72_6c)),
    ]),
    look!("mark", &[(SUIT, hex(0xa3_93_78)), (LAPEL, hex(0x8b_7c_63)), (TROUSERS, hex(0x8b_7c_63))]),
];

/// Those who are only there.
pub const PEOPLE: [Look; 6] = [
    look!("guest", &[(SUIT, hex(0x1f_4a_4c)), (LAPEL, hex(0x17_38_3a))]),
    look!("clerk", &[(SHIRT, hex(0xa2_b0_c2))]),
    look!("guest", &[
        (SUIT, hex(0x8a_4a_30)),
        (LAPEL, hex(0x6e_3a_26)),
        (SKIN, DEEP),
        (LIP, DEEP_LIP),
        (HAIR, hex(0x16_11_10)),
    ]),
    look!("clerk", &[(SHIRT, hex(0x9a_ad_bf)), (SKIN, DEEP), (LIP, DEEP_LIP), (TROUSERS, hex(0x4a_42_38))]),
    look!("guest", &[(SUIT, hex(0xb8_b0_a0)), (LAPEL, hex(0x9c_94_84)), (HAIR, hex(0x8a_5f_34))]),
    look!("clerk", &[(SHIRT, hex(0xb8_c4_b4)), (HAIR, hex(0x6a_41_24)), (TROUSERS, hex(0x35_3c_4a))]),
];

/// How near one is: by it the skin it wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    Near,
    Middling,
    Far,
}

impl Detail {
    /// For one who is `far` units from the eye.
    pub fn at(far: f32) -> Detail {
        match far {
            far if far < 36.0 => Detail::Near,
            far if far < 90.0 => Detail::Middling,
            _ => Detail::Far,
        }
    }
}

/// What a hand holds, near and far.
pub fn held(hold: Hold, quiet: bool, detail: Detail) -> Option<&'static str> {
    let far = detail == Detail::Far;
    match (hold, quiet) {
        (Hold::Nothing, _) => None,
        (Hold::Pistol, false) => Some(if far { "pistol_far" } else { "pistol" }),
        (Hold::Pistol, true) => Some(if far { "pistol_quiet_far" } else { "pistol_quiet" }),
        (Hold::Rifle, _) => Some(if far { "rifle_far" } else { "rifle" }),
    }
}

/// Draws a person who stands at `pos` in a scene.
pub fn draw(d: &mut DrawList, look: &Look, pos: Vec3, pose: Pose, held: Option<&'static str>, detail: Detail, tag: u32) {
    if let Some(held) = held {
        d.puppet(held, pos, vec![pose.grip]).tag("held", tag);
    }
    let mut person = d.puppet(look.skins[detail as usize], pos, pose.joints);
    for &(from, to) in look.dyes {
        person = person.dye(from, to);
    }
    person.tag("person", tag);
}

/// How tall a person is, in the scene's units.
pub const TALL: f32 = 181.0 * CM;
