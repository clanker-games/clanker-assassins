//! The skin of a place: what lines its walls, floors and ceilings, room by room. It
//! follows the walls the rules have, so a wall that is moved takes its skin with it once
//! `examples/props` is run again. In meters, as the place is.

use engine::prelude::*;

use crate::place::{DOOR, FLOOR, Ground, Place, Room, Solid, Stuff, WALL};

/// Which sides of a slab are to be seen, as `examples/props/shape.rs` numbers them.
const TOP: u8 = 1;
const FOOT: u8 = 2;
const ALL: u8 = 63;

/// A box of the skin.
#[derive(Clone, Copy, Debug)]
pub struct Slab {
    pub low: Vec3,
    pub high: Vec3,
    pub color: u32,
    pub sides: u8,
    /// Half a log along its length, by the way it bulges.
    pub log: Option<Vec2>,
}

/// The skin of a room, from the corner `at` on its floor. Its number is its room's in the place, and
/// the frames of the doors and windows come after them all.
#[derive(Clone, Debug)]
pub struct Shell {
    pub number: usize,
    pub at: Vec3,
    pub slabs: Vec<Slab>,
}

impl Shell {
    pub fn name(&self, ground: Ground) -> String {
        let place = match ground {
            Ground::Halden => "halden",
            Ground::Pier => "pier",
            Ground::Lodge => "lodge",
            Ground::Opera => "opera",
            Ground::Room(_) => "room",
        };
        format!("shell_{place}_r{}", self.number)
    }

    fn slab(&mut self, low: Vec3, high: Vec3, color: u32, sides: u8) {
        if high.x - low.x > 0.001 && high.y - low.y > 0.001 && high.z - low.z > 0.0005 {
            self.slabs.push(Slab { low, high, color, sides, log: None });
        }
    }

    /// A flat stretch of floor.
    fn flat(&mut self, [x0, y0, x1, y1]: [f32; 4], up: f32, color: u32) {
        self.slab(vec3(x0, y0, up - 0.001), vec3(x1, y1, up), color, TOP);
    }
}

/// Whether a solid is part of a wall: as thick as one, to the ceiling or under a window.
pub fn is_wall(solid: &Solid) -> bool {
    let (size, base) = (solid.high - solid.low, base_of(solid));
    let thin = (size.x.min(size.y) - 0.3).abs() < 0.01;
    thin && ((solid.high.z - base - WALL).abs() < 0.01 || solid.low.z == base && (solid.high.z - base - 0.8).abs() < 0.01)
}

/// How high the floor is of the storey a solid is on.
fn base_of(solid: &Solid) -> f32 {
    ((solid.low.z + 0.01) / FLOOR).floor() * FLOOR
}

/// The parts of `on` that a floor or a roof of the place covers whose top, or whose
/// underside, is `up`.
fn under(place: &Place, [x0, y0, x1, y1]: [f32; 4], up: impl Fn(&Solid) -> bool) -> Vec<[f32; 4]> {
    let slabs = place.solids.iter().filter(|solid| matches!(solid.stuff, Stuff::Slab | Stuff::Roof | Stuff::Wood) && solid.high.x - solid.low.x > 0.9 && up(solid));
    let cut = slabs.map(|solid| [solid.low.x.max(x0), solid.low.y.max(y0), solid.high.x.min(x1), solid.high.y.min(y1)]);
    cut.filter(|[x0, y0, x1, y1]| x1 - x0 > 0.05 && y1 - y0 > 0.05).collect()
}

/// A number that looks like none in particular.
fn odd(a: i32, b: i32, salt: u32) -> u32 {
    let mixed = (a as u32).wrapping_mul(2_654_435_761) ^ (b as u32).wrapping_mul(1_597_334_677) ^ salt.wrapping_mul(3_266_489_917);
    (mixed ^ (mixed >> 15)).wrapping_mul(2_246_822_519) >> 11
}

/// What is on a wall between its foot and its crown.
#[derive(Clone, Copy)]
enum Field {
    Plain,
    /// Stripes of paper.
    Stripes(u32),
    /// Boards side by side, in two more colors.
    Boards(u32, u32),
    /// Rows of tiles up to a height, and over them the wall's own color.
    Tiles(f32, u32, u32),
    /// Large stones, some of another color.
    Stones(u32, u32),
    /// Bricks that stand out here and there.
    Bricks(u32, u32),
    Logs(u32),
    /// Sheet metal.
    Ribs(u32),
}

/// What a wall wears on one of its sides.
#[derive(Clone, Copy)]
struct Wear {
    color: u32,
    field: Field,
    /// How high its foot is, and of what color.
    foot: (f32, u32),
    /// Panels up to a rail: how high, the panels' color and the rail's.
    rail: Option<(f32, u32, u32)>,
    /// How deep its crown is, and of what color.
    crown: (f32, u32),
}

#[derive(Clone, Copy)]
enum Floor {
    None,
    /// Boards along x or along y, in three colors.
    Boards(bool, [u32; 3]),
    /// Squares of two colors, so wide, with a border of a third.
    Squares(f32, [u32; 3]),
    /// A carpet from wall to wall with a border.
    Carpet(u32, u32),
    /// Poured, with seams and worn places.
    Poured(u32, u32),
    /// Stones, some of another color, over a height.
    Paved(f32, u32, u32),
    /// Patches of two colors, from a tenth of the ground to all of it.
    Patches(u32, u32, u32),
}

#[derive(Clone, Copy)]
enum Over {
    None,
    /// Beams both ways, so far apart.
    Coffers(f32, u32, u32),
    /// Beams one way.
    Beams(f32, u32, u32),
    Plain(u32),
}

const HALDEN_STONE: Wear = Wear {
    color: 0xb0_96_74, field: Field::Stones(0xc0_a8_86, 0x9c_82_62), foot: (0.55, 0x7c_6c_5c), rail: None, crown: (0.26, 0xcc_b8_94),
};
const BRICK: Wear = Wear {
    color: 0x7c_46_3c, field: Field::Bricks(0x92_58_48, 0x64_38_31), foot: (0.4, 0x5c_4c_48), rail: None, crown: (0.2, 0xa0_90_7c),
};

/// The stone the opera house is built of.
const HOUSE: u32 = 0xc0_a8_88;

/// What the walls of a room wear, which are of `stuff`.
fn wear(ground: Ground, room: Room, stuff: Stuff) -> Wear {
    let teal = Wear {
        color: 0x4c_80_7c, field: Field::Plain, foot: (0.2, 0xd4_c8_b0), rail: Some((0.95, 0x3c_68_68, 0xd4_c8_b0)), crown: (0.24, 0xe0_d6_c0),
    };
    let staff = Wear {
        color: 0xa8_a4_9e, field: Field::Plain, foot: (0.14, 0x4c_54_58), rail: Some((1.1, 0x6c_84_84, 0x4c_54_58)), crown: (0.08, 0xd0_c8_b4),
    };
    match (ground, room) {
        // Behind the stage the bricks show, and nowhere else in the opera house.
        _ if stuff == Stuff::Brick && !(ground == Ground::Opera && room.is_inside() && !matches!(room, Room::Backstage | Room::Gallery | Room::Catwalk | Room::Workshop)) => BRICK,
        (Ground::Halden, Room::Hall) => teal,
        (Ground::Halden, Room::Foyer) => Wear { color: 0xa8_54_44, field: Field::Stripes(0xb4_60_4c), rail: Some((0.95, 0xd8_cc_b0, 0xb8_90_48)), foot: (0.2, 0x6c_40_30), ..teal },
        (Ground::Halden, Room::West) => Wear { color: 0x54_6c_94, rail: Some((0.6, 0xc8_c0_b0, 0xe0_d8_c4)), ..teal },
        (Ground::Halden, Room::East) => Wear { color: 0x9c_54_54, rail: Some((0.6, 0xc8_c0_b0, 0xe0_d8_c4)), ..teal },
        (Ground::Halden, Room::Office) => Wear {
            color: 0x3c_5c_4c, field: Field::Stripes(0x44_68_56), foot: (0.2, 0x4c_30_20), rail: Some((1.15, 0x70_48_30, 0x4c_30_20)), crown: (0.24, 0x70_48_30),
        },
        (Ground::Halden, room) if room.is_inside() => staff,
        (Ground::Halden, _) => HALDEN_STONE,

        (Ground::Pier, Room::Tickets | Room::Waiting) => Wear {
            color: 0xd8_c8_a4, field: Field::Tiles(1.35, 0x3c_84_80, 0x4c_98_90), foot: (0.16, 0x34_44_4c), rail: Some((1.35, 0, 0xd8_78_38)), crown: (0.18, 0xd8_78_38),
        },
        (Ground::Pier, Room::Harbormaster) => Wear {
            color: 0x3c_60_7c, field: Field::Plain, foot: (0.18, 0x60_40_28), rail: Some((1.05, 0x94_64_40, 0x60_40_28)), crown: (0.16, 0x94_64_40),
        },
        (Ground::Pier, Room::Baggage) => Wear { color: 0xa8_a4_9e, rail: Some((1.0, 0xd0_a0_34, 0x34_38_3c)), foot: (0.16, 0x34_38_3c), ..staff },
        _ if stuff == Stuff::Rust => {
            let (color, rib) = if room.is_inside() { (0x74_80_80, 0x88_94_92) } else { (0x9c_4c_38, 0xb4_60_44) };
            Wear { color, field: Field::Ribs(rib), foot: (0.35, 0x5c_54_50), rail: None, crown: (0.16, 0x4c_44_44) }
        }
        (Ground::Pier, _) => Wear {
            color: 0xd4_c4_a0, field: Field::Boards(0xdc_ce_ac, 0xc8_b6_92), foot: (0.7, 0x3c_74_7c), rail: Some((0.7, 0, 0xf0_e8_d4)), crown: (0.3, 0xd8_78_38),
        },

        // Red and gold where guests are, green where the manager is, and bare walls behind.
        (Ground::Opera, Room::Lobby | Room::CrushBar) => Wear {
            color: 0x9c_3c_40, field: Field::Stripes(0xa8_48_48), foot: (0.2, 0xd8_c4_90), rail: Some((0.95, 0xe0_d4_b8, 0xc8_98_40)), crown: (0.3, 0xc8_98_40),
        },
        (Ground::Opera, Room::Stalls | Room::Circle | Room::RoyalBox) => Wear {
            color: 0x7c_2c_38, field: Field::Plain, foot: (0.2, 0xc8_98_40), rail: Some((1.1, 0xd8_c4_90, 0xc8_98_40)), crown: (0.34, 0xc8_98_40),
        },
        (Ground::Opera, Room::Manager | Room::Smoking) => Wear {
            color: 0x34_58_4c, field: Field::Stripes(0x3c_64_54), foot: (0.2, 0x4c_30_20), rail: Some((1.15, 0x74_4a_30, 0x4c_30_20)), crown: (0.24, 0x74_4a_30),
        },
        (Ground::Opera, Room::Dressing | Room::GreenRoom) => Wear {
            color: 0xc8_90_90, field: Field::Stripes(0xd0_9c_98), foot: (0.18, 0xe8_dc_c4), rail: Some((0.8, 0xe8_dc_c4, 0xd0_b0_80)), crown: (0.18, 0xe8_dc_c4),
        },
        (Ground::Opera, room) if room.is_inside() => Wear {
            color: 0x98_9c_94, field: Field::Plain, foot: (0.14, 0x40_4c_50), rail: Some((1.2, 0x58_74_70, 0x40_4c_50)), crown: (0.08, 0xc4_c0_b0),
        },
        (Ground::Opera, _) => Wear {
            color: HOUSE, field: Field::Stones(0xcc_b8_98, 0xb0_98_78), foot: (0.55, 0x84_74_68), rail: None, crown: (0.3, 0xdc_cc_ac),
        },

        (Ground::Lodge, Room::Kitchen) => Wear {
            color: 0xdc_d4_bc, field: Field::Tiles(1.6, 0xb8_cc_c4, 0xc8_d8_d0), foot: (0.14, 0x54_4c_48), rail: Some((1.6, 0, 0x5c_8c_88)), crown: (0.16, 0x8c_60_3c),
        },
        (Ground::Lodge, room) if stuff == Stuff::Log || !room.is_inside() => Wear {
            color: 0x74_46_2c, field: Field::Logs(0x9c_66_40), foot: (0.3, if room.is_inside() { 0x54_38_28 } else { 0x7c_7c_80 }), rail: None, crown: (0.2, 0x5c_3a_28),
        },
        (Ground::Lodge, Room::Library | Room::Suite) => Wear {
            color: if room == Room::Suite { 0x7c_40_44 } else { 0x40_60_50 }, field: Field::Plain, foot: (0.2, 0x5c_3a_28),
            rail: Some((1.2, 0xa8_78_4c, 0x5c_3a_28)), crown: (0.2, 0x8c_60_3c),
        },
        _ => Wear {
            color: 0xb0_84_58, field: Field::Boards(0xbc_92_63, 0xa4_76_4c), foot: (0.2, 0x5c_3a_28), rail: None, crown: (0.2, 0x6c_44_2c),
        },
    }
}

fn floor(ground: Ground, room: Room) -> Floor {
    match (ground, room) {
        (Ground::Halden, Room::Hall) => Floor::Squares(1.0, [0xc8_bc_a4, 0x8c_80_70, 0x5c_54_50]),
        (Ground::Halden, Room::Foyer) => Floor::Squares(0.8, [0xd4_cc_bc, 0x54_54_5c, 0x8c_80_70]),
        (Ground::Halden, Room::West) => Floor::Boards(false, [0x98_68_40, 0xa4_74_48, 0x8c_5e_3a]),
        (Ground::Halden, Room::East) => Floor::Boards(true, [0x98_68_40, 0xa4_74_48, 0x8c_5e_3a]),
        (Ground::Halden, Room::Office) => Floor::Boards(true, [0x6c_44_2c, 0x78_4e_31, 0x60_3c_28]),
        (Ground::Halden, Room::Corridor | Room::Guards) => Floor::Squares(0.7, [0x8c_94_90, 0x78_80_7e, 0x5c_64_63]),
        (Ground::Halden, Room::Store) => Floor::Poured(0x6c_70_70, 0x5c_60_62),
        (Ground::Halden, Room::Street) => Floor::Patches(0x4c_52_5c, 0x3c_42_4c, 12),
        (Ground::Halden, Room::Lane | Room::Yard) => Floor::Paved(0.0, 0x5c_5c_5e, 0x46_46_4c),
        (Ground::Halden, Room::Garden) => Floor::Patches(0x4c_74_44, 0x3c_5c_3a, 26),

        (Ground::Pier, Room::Tickets | Room::Waiting) => Floor::Squares(0.9, [0xb8_ac_94, 0xa0_94_7e, 0x3c_74_74]),
        (Ground::Pier, Room::Harbormaster) => Floor::Boards(true, [0x7c_54_38, 0x88_5e_40, 0x70_4a_31]),
        (Ground::Pier, Room::Baggage | Room::Shed) => Floor::Poured(0x74_72_70, 0x62_60_60),
        (Ground::Pier, Room::Quay | Room::Point | Room::Berth) => Floor::Paved(0.0, 0x9c_90_80, 0x7c_72_66),
        (Ground::Pier, Room::Road) => Floor::Patches(0x56_54_5a, 0x42_40_48, 12),
        (Ground::Pier, Room::Boxes | Room::Service) => Floor::Patches(0x66_6a_70, 0x50_54_5c, 14),

        (Ground::Opera, Room::Lobby) => Floor::Squares(1.6, [0xd0_c4_b0, 0x6c_38_3c, 0xa8_88_50]),
        (Ground::Opera, Room::CrushBar | Room::Circle | Room::RoyalBox) => Floor::Carpet(0x78_2c_34, 0x78_2c_34),
        (Ground::Opera, Room::Stalls) => Floor::Carpet(0x70_28_32, 0xa8_80_3c),
        (Ground::Opera, Room::Manager | Room::Smoking) => Floor::Boards(true, [0x6c_44_2c, 0x78_4e_31, 0x60_3c_28]),
        (Ground::Opera, Room::Dressing | Room::GreenRoom) => Floor::Boards(false, [0x90_68_48, 0x9c_74_50, 0x84_5e_40]),
        (Ground::Opera, Room::Boards) => Floor::Boards(false, [0x84_5c_3c, 0x90_66_44, 0x78_52_34]),
        (Ground::Opera, Room::Wardrobe | Room::Rehearsal | Room::Costumes | Room::BoxOffice) => Floor::Boards(true, [0x88_64_48, 0x94_6e_50, 0x7c_5a_40]),
        (Ground::Opera, Room::Under) => Floor::None,
        (Ground::Opera, Room::Square) => Floor::Paved(0.03, 0x90_88_84, 0x6c_64_66),
        (Ground::Opera, Room::Alley | Room::Dock) => Floor::Patches(0x5c_58_5c, 0x44_42_4a, 14),
        (Ground::Opera, Room::StageCourt) => Floor::Paved(0.0, 0x68_64_66, 0x50_4e_54),
        (Ground::Opera, Room::Balcony) => Floor::Poured(0xb0_a4_90, 0x9c_90_80),
        (Ground::Opera, room) if room.is_inside() => Floor::Poured(0x70_6e_6c, 0x60_5e_60),

        (Ground::Lodge, Room::Kitchen) => Floor::Squares(0.6, [0xc8_c4_b8, 0x6c_78_7c, 0x4c_54_58]),
        (Ground::Lodge, Room::Reception) => Floor::Squares(1.0, [0x94_84_74, 0x84_74_66, 0x60_54_4c]),
        (Ground::Lodge, Room::LiftHouse) => Floor::Poured(0x70_72_76, 0x60_62_68),
        (Ground::Lodge, Room::Suite) => Floor::Carpet(0x8c_74_60, 0x6c_40_3c),
        (Ground::Lodge, Room::Library) => Floor::Boards(false, [0x74_4c_34, 0x80_56_3c, 0x68_42_2e]),
        (Ground::Lodge, room) if room.is_inside() => Floor::Boards(true, [0x7c_52_36, 0x88_5c_3e, 0x70_48_30]),
        _ => Floor::None,
    }
}

fn over(ground: Ground, room: Room) -> Over {
    match (ground, room) {
        (Ground::Halden, Room::Hall | Room::Foyer) => Over::Coffers(2.0, 0xc8_bc_a4, 0xe0_d6_c0),
        (Ground::Halden, Room::West | Room::East) => Over::Coffers(3.0, 0xbc_b8_ac, 0xd4_ce_c0),
        (Ground::Halden, Room::Office) => Over::Coffers(1.5, 0x7c_54_38, 0x5c_3a_28),
        (Ground::Opera, Room::Lobby | Room::CrushBar) => Over::Coffers(4.67, 0xe0_d4_b8, 0xc8_98_40),
        (Ground::Opera, Room::Stalls | Room::Circle | Room::RoyalBox) => Over::Plain(0xc8_b0_80),
        (Ground::Opera, Room::Manager | Room::Smoking) => Over::Beams(1.6, 0x9c_70_4c, 0x5c_3a_28),
        (Ground::Opera, Room::Backstage | Room::Gallery | Room::Catwalk | Room::Under) => Over::Plain(0x4c_46_44),
        (Ground::Pier, Room::Tickets | Room::Waiting) => Over::Beams(2.2, 0xd8_d0_bc, 0xd8_78_38),
        (Ground::Pier, Room::Shed) | (Ground::Lodge, Room::LiftHouse) => Over::Beams(2.4, 0x64_6c_70, 0x44_4c_54),
        (Ground::Pier, Room::Harbormaster) => Over::Beams(1.4, 0x9c_70_4c, 0x68_44_2e),
        (Ground::Lodge, Room::Kitchen) => Over::Beams(2.0, 0xd0_c8_b4, 0x7c_54_38),
        (Ground::Lodge, room) if room.is_inside() => Over::Beams(1.6, 0xa0_74_4c, 0x64_40_2a),
        (_, room) if room.is_inside() => Over::Plain(0x9c_9c_94),
        _ => Over::None,
    }
}

/// A side of a piece of a wall: along x or y from `from` to `to`, its face at `face`
/// with `out` away from it, from `foot` to `head`.
#[derive(Clone, Copy)]
struct Side {
    across: bool,
    from: f32,
    to: f32,
    face: f32,
    out: f32,
    foot: f32,
    head: f32,
}

impl Side {
    /// The box over the part of it from `a` to `b` and from `low` to `high`, `deep` thick.
    fn on(&self, a: f32, b: f32, low: f32, high: f32, deep: f32) -> Option<(Vec3, Vec3)> {
        let (a, b, low, high) = (a.max(self.from), b.min(self.to), low.max(self.foot), high.min(self.head));
        if b - a < 0.004 || high - low < 0.004 {
            return None;
        }
        let (p, q) = (self.face.min(self.face + self.out * deep), self.face.max(self.face + self.out * deep));
        Some(if self.across { (vec3(a, p, low), vec3(b, q, high)) } else { (vec3(p, a, low), vec3(q, b, high)) })
    }

    /// All its sides but the one on the wall, or its front alone.
    fn seen(&self, alone: bool) -> u8 {
        // North, east, south and west are 4, 8, 16 and 32.
        let front = match (self.across, self.out > 0.0) {
            (true, true) => 16,
            (true, false) => 4,
            (false, true) => 8,
            (false, false) => 32,
        };
        let back = match front { 16 => 4, 4 => 16, 8 => 32, _ => 8 };
        if alone { front } else { ALL & !back }
    }
}

fn dress(shell: &mut Shell, side: Side, wear: Wear) {
    let all = side.seen(false);
    let front = side.seen(true);
    let mut put = |a: f32, b: f32, low: f32, high: f32, deep: f32, color: u32, sides: u8| {
        if let Some((low, high)) = side.on(a, b, low, high, deep) {
            shell.slab(low, high, color, sides);
        }
    };
    let (from, to) = (side.from, side.to);
    let steps = |wide: f32| ((from / wide).floor() as i32..=(to / wide).floor() as i32).map(move |k| (k, k as f32 * wide));
    let salt = (side.face * 10.0) as i32;
    let crown = WALL - wear.crown.0;
    if !matches!(wear.field, Field::Logs(_)) {
        put(from, to, 0.0, WALL, 0.012, wear.color, front);
    }
    match wear.field {
        Field::Plain => {}
        Field::Stripes(other) => {
            for (_, x) in steps(0.6) {
                put(x, x + 0.3, 0.0, crown, 0.015, other, front);
            }
        }
        Field::Boards(one, two) => {
            for (k, x) in steps(0.4) {
                match odd(k, salt, 1) % 3 {
                    0 => put(x, x + 0.4, 0.0, crown, 0.02, one, all & !(TOP | FOOT)),
                    1 => put(x, x + 0.4, 0.0, crown, 0.016, two, all & !(TOP | FOOT)),
                    _ => {}
                }
            }
        }
        Field::Tiles(high, one, two) => {
            put(from, to, 0.0, high, 0.016, one, front);
            for row in 0..(high / 0.27) as i32 {
                for (k, x) in steps(0.54) {
                    let x = x + if row % 2 == 0 { 0.0 } else { 0.27 };
                    if odd(k, row, salt as u32) % 5 < 2 {
                        put(x, x + 0.52, row as f32 * 0.27, (row as f32 + 0.94) * 0.27, 0.02, two, front);
                    }
                }
            }
        }
        Field::Stones(one, two) => {
            // A larger house shows fewer of them.
            let rare = if wear.color == HOUSE { 11 } else { 6 };
            for row in 0..8 {
                for (k, x) in steps(0.95) {
                    let x = x + if row % 2 == 0 { 0.0 } else { 0.475 };
                    let color = match odd(k, row, salt as u32) % rare {
                        0 | 1 => one,
                        2 => two,
                        _ => continue,
                    };
                    put(x, x + 0.92, 0.55 + row as f32 * 0.42, 0.94 + row as f32 * 0.42, 0.02, color, front);
                }
            }
        }
        Field::Bricks(one, two) => {
            for (k, x) in steps(0.6) {
                for j in 0..2 {
                    let pick = odd(k, j, salt as u32);
                    if pick % 5 < 3 {
                        let z = 0.45 + (pick / 8 % 24) as f32 * 0.12;
                        let color = if (pick / 256).is_multiple_of(3) { two } else { one };
                        put(x, x + 0.27, z, z + 0.1, 0.02, color, front);
                        if (pick / 1024).is_multiple_of(2) {
                            put(x + 0.15, x + 0.42, z + 0.12, z + 0.22, 0.02, color, front);
                        }
                    }
                }
            }
            // Piers that hold it up.
            for (k, x) in steps(5.0) {
                if k > 0 {
                    put(x - 0.25, x + 0.25, 0.0, WALL, 0.1, wear.color, all);
                    put(x - 0.32, x + 0.32, 0.0, 0.6, 0.15, wear.foot.1, all);
                }
            }
        }
        Field::Logs(color) => {
            put(from, to, 0.0, WALL, 0.01, wear.color, front);
            for row in 0..11 {
                let low = 0.3 + row as f32 * 0.3;
                if let Some((low, high)) = side.on(from, to, low + 0.01, low + 0.29, 0.07) {
                    let out = if side.across { vec2(0.0, side.out) } else { vec2(side.out, 0.0) };
                    let light = odd(row, salt, 3).is_multiple_of(3);
                    shell.slabs.push(Slab { low, high, color: if light { 0x8c_58_36 } else { color }, sides: ALL, log: Some(out) });
                }
            }
            let mut put = |low: f32, high: f32, deep: f32, color: u32| {
                if let Some((low, high)) = side.on(from, to, low, high, deep) {
                    shell.slab(low, high, color, all);
                }
            };
            put(0.0, wear.foot.0, 0.09, wear.foot.1);
            put(crown, WALL, 0.09, wear.crown.1);
            return;
        }
        Field::Ribs(color) => {
            for (_, x) in steps(0.32) {
                put(x, x + 0.14, wear.foot.0, crown, 0.035, color, all & !(TOP | FOOT));
            }
        }
    }
    if let Some((high, panel, rail)) = wear.rail {
        // The panels, unless what is under the rail is the field's own.
        if panel != 0 {
            put(from, to, 0.0, high, 0.016, panel, front);
            for (_, x) in steps(0.9) {
                put(x + 0.1, x + 0.8, wear.foot.0 + 0.08, high - 0.12, 0.03, panel, all);
            }
        }
        put(from, to, high - 0.05, high + 0.02, 0.045, rail, all);
    }
    put(from, to, 0.0, wear.foot.0, 0.035, wear.foot.1, all);
    put(from, to, crown, WALL, 0.045, wear.crown.1, all);
    if wear.crown.0 > 0.15 {
        put(from, to, WALL - wear.crown.0 * 0.45, WALL, 0.09, wear.crown.1, all);
    }
}

fn lay(shell: &mut Shell, on: [f32; 4], floor: Floor, salt: u32) {
    let [x0, y0, x1, y1] = on;
    let up = 0.014;
    // A strip all round, `off` from the walls.
    let round = |shell: &mut Shell, off: f32, wide: f32, up: f32, color: u32| {
        let (a, b, c, d) = (x0 + off, y0 + off, x1 - off, y1 - off);
        shell.flat([a, b, c, b + wide], up, color);
        shell.flat([a, d - wide, c, d], up, color);
        shell.flat([a, b + wide, a + wide, d - wide], up, color);
        shell.flat([c - wide, b + wide, c, d - wide], up, color);
    };
    match floor {
        Floor::None => {}
        Floor::Boards(across, [base, one, two]) => {
            shell.flat(on, up, base);
            let (long, wide) = if across { (x1 - x0, y1 - y0) } else { (y1 - y0, x1 - x0) };
            for row in 0..(wide / 0.34).ceil() as i32 {
                let mut from = -((odd(row, 0, salt) % 20) as f32) * 0.12;
                let mut k = 0;
                while from < long {
                    let to = from + 2.0 + (odd(row, k, salt) % 8) as f32 * 0.2;
                    let (a, b) = (from.max(0.0), to.min(long));
                    let (p, q) = (row as f32 * 0.34, (row as f32 * 0.34 + 0.32).min(wide));
                    let color = match odd(row, k, salt + 9) % 3 {
                        0 => Some(one),
                        1 => Some(two),
                        _ => None,
                    };
                    if let Some(color) = color && q > p {
                        shell.flat(if across { [x0 + a, y0 + p, x0 + b, y0 + q] } else { [x0 + p, y0 + a, x0 + q, y0 + b] }, up + 0.003, color);
                    }
                    from = to;
                    k += 1;
                }
            }
        }
        Floor::Squares(wide, [base, other, border]) => {
            shell.flat(on, up, base);
            let off = 0.55;
            round(shell, 0.0, off - 0.12, up + 0.003, border);
            let (across, down) = (((x1 - x0 - off * 2.0) / wide).round().max(1.0), ((y1 - y0 - off * 2.0) / wide).round().max(1.0));
            let (w, h) = ((x1 - x0 - off * 2.0) / across, (y1 - y0 - off * 2.0) / down);
            for j in 0..down as i32 {
                for i in (j % 2..across as i32).step_by(2) {
                    let (x, y) = (x0 + off + i as f32 * w, y0 + off + j as f32 * h);
                    shell.flat([x, y, x + w, y + h], up + 0.003, other);
                }
            }
        }
        Floor::Carpet(base, border) => {
            shell.flat(on, up, base);
            round(shell, 0.3, 0.22, up + 0.003, border);
        }
        Floor::Poured(base, worn) => {
            shell.flat(on, up, base);
            for k in 0..((x1 - x0) * (y1 - y0) / 9.0) as i32 {
                let pick = odd(k, 5, salt);
                let (w, h) = (0.6 + (pick % 7) as f32 * 0.25, 0.5 + (pick / 8 % 7) as f32 * 0.2);
                let x = x0 + (pick / 64 % 100) as f32 * 0.01 * (x1 - x0 - w);
                let y = y0 + (odd(k, 6, salt) % 100) as f32 * 0.01 * (y1 - y0 - h);
                shell.flat([x, y, x + w, y + h], up + 0.002 + 0.0006 * (k % 3) as f32, worn);
            }
            for k in 1..((x1 - x0) / 3.0) as i32 {
                let x = x0 + k as f32 * 3.0;
                shell.flat([x - 0.02, y0, x + 0.02, y1], up + 0.005, 0x44_48_4c);
            }
        }
        Floor::Paved(over, one, two) => {
            for j in 0..((y1 - y0) / 0.7) as i32 {
                for i in 0..((x1 - x0) / 1.05) as i32 {
                    let pick = odd(i, j, salt);
                    if pick % 9 < 2 {
                        let x = x0 + i as f32 * 1.05 + if j % 2 == 0 { 0.0 } else { 0.5 };
                        let y = y0 + j as f32 * 0.7;
                        shell.flat([x, y, (x + 1.01).min(x1), y + 0.66], over + 0.006, if (pick / 16).is_multiple_of(2) { one } else { two });
                    }
                }
            }
        }
        Floor::Patches(one, two, many) => {
            for k in 0..((x1 - x0) * (y1 - y0) * many as f32 / 100.0) as i32 {
                let pick = odd(k, 1, salt);
                let (w, h) = (0.5 + (pick % 9) as f32 * 0.2, 0.4 + (pick / 16 % 9) as f32 * 0.14);
                let x = x0 + (odd(k, 2, salt) % 1000) as f32 * 0.001 * (x1 - x0 - w);
                let y = y0 + (odd(k, 3, salt) % 1000) as f32 * 0.001 * (y1 - y0 - h);
                shell.flat([x, y, x + w, y + h], 0.004 + 0.0008 * (k % 4) as f32, if (pick / 256).is_multiple_of(2) { one } else { two });
            }
        }
    }
}

fn cover(shell: &mut Shell, [x0, y0, x1, y1]: [f32; 4], over: Over) {
    let mut under = |a: [f32; 4], deep: f32, color: u32, sides: u8| {
        shell.slab(vec3(a[0], a[1], WALL - deep), vec3(a[2], a[3], WALL), color, sides);
    };
    let steps = |from: f32, to: f32, far: f32| {
        let count = ((to - from) / far).round().max(1.0);
        (1..count as i32).map(move |k| from + (to - from) * k as f32 / count)
    };
    match over {
        Over::None => {}
        Over::Plain(color) => under([x0, y0, x1, y1], 0.006, color, FOOT),
        Over::Coffers(far, field, beam) => {
            under([x0, y0, x1, y1], 0.006, field, FOOT);
            for x in steps(x0, x1, far) {
                under([x - 0.09, y0, x + 0.09, y1], 0.1, beam, ALL & !TOP);
            }
            for y in steps(y0, y1, far) {
                under([x0, y - 0.09, x1, y + 0.09], 0.1, beam, ALL & !TOP);
            }
        }
        Over::Beams(far, field, beam) => {
            under([x0, y0, x1, y1], 0.006, field, FOOT);
            for x in steps(x0, x1, far) {
                under([x - 0.1, y0, x + 0.1, y1], 0.2, beam, ALL & !TOP);
            }
        }
    }
}

/// The frame round a way through a wall, which shows on both of its sides.
fn frame(shell: &mut Shell, place: &Place, lintel: &Solid, base: f32) {
    let across = lintel.high.x - lintel.low.x > lintel.high.y - lintel.low.y;
    let (from, to, at) = if across {
        (lintel.low.x, lintel.high.x, (lintel.low.y + lintel.high.y) / 2.0)
    } else {
        (lintel.low.y, lintel.high.y, (lintel.low.x + lintel.high.x) / 2.0)
    };
    let mut put = |a: f32, b: f32, half: f32, low: f32, high: f32, color: u32| {
        let (p, q) = if across { (vec3(a, at - half, low), vec3(b, at + half, high)) } else { (vec3(at - half, a, low), vec3(at + half, b, high)) };
        shell.slab(p, q, color, ALL);
    };
    let ground = place.spots.ground;
    let middle = (lintel.low + lintel.high) * 0.5;
    let window = place.panes.iter().any(|(low, high)| low.x < middle.x && high.x > middle.x && low.y < middle.y && high.y > middle.y && low.z > base && low.z < base + DOOR);
    let color = match (ground, lintel.stuff) {
        (Ground::Halden, Stuff::Brick) => 0x5c_4c_48,
        (Ground::Halden, Stuff::Stone) => 0xdc_cc_a8,
        (Ground::Halden, _) => 0xd4_c8_b0,
        (Ground::Opera, Stuff::Brick) => 0x5c_4c_48,
        (Ground::Opera, Stuff::Stone) => 0xe0_d0_b0,
        (Ground::Opera, _) => 0xc8_98_40,
        (_, Stuff::Rust) => 0x44_4c_54,
        (Ground::Pier, Stuff::Panel) => 0xf0_e8_d4,
        (Ground::Pier, _) => 0xd8_78_38,
        _ => 0x5c_3a_28,
    };
    let (foot, head) = (if window { 0.78 } else { 0.0 }, lintel.low.z);
    let half = if lintel.stuff == Stuff::Log { 0.25 } else { 0.2 };
    put(from - 0.13, from + 0.03, half, foot, head + 0.02, color);
    put(to - 0.03, to + 0.13, half, foot, head + 0.02, color);
    put(from - 0.17, to + 0.17, half + 0.02, head - 0.03, head + 0.15, color);
    if window {
        put(from - 0.19, to + 0.19, half + 0.06, 0.72, 0.82, color);
    } else if matches!(lintel.stuff, Stuff::Brick) {
        put(from - 0.2, to + 0.2, half + 0.04, head + 0.15, head + 0.3, 0xa0_90_7c);
    } else {
        // What one steps over, and a cap on the frame.
        put(from, to, 0.17, 0.0, 0.022, 0x5c_4c_40);
        put(from - 0.21, to + 0.21, half + 0.05, head + 0.15, head + 0.2, color);
    }
}

/// The skin of every room of `place`.
pub fn shells(place: &Place) -> Vec<Shell> {
    let ground = place.spots.ground;
    if matches!(ground, Ground::Room(_)) {
        return Vec::new();
    }
    let mut shells = storey(place, 0.0, place.spots.rooms.to_vec(), 0);
    let mut base = FLOOR;
    while !place.spots.over.is_empty() && place.solids.iter().any(|solid| is_wall(solid) && base_of(solid) == base) {
        // The rooms up there, and what is outside and on the roofs by them.
        let up = place.spots.over.iter().filter(|(_, _, [from, to])| *from < base + 0.1 && *to > base + 0.1).map(|(room, on, _)| (*room, *on));
        let out = place.spots.rooms.iter().filter(|(room, _)| !room.is_inside()).copied();
        let rooms = up.chain(out).chain([(Room::Roof, [0.0, 0.0, place.spots.wide, place.spots.deep])]).collect();
        let number = shells.len();
        shells.extend(storey(place, base, rooms, number));
        base += FLOOR;
    }
    for (room, [x0, y0, x1, y1], [from, _]) in place.spots.over.iter().filter(|(_, _, [from, _])| *from < FLOOR) {
        // A floor between floors: the boards of a stage.
        let mut shell = Shell { number: shells.len(), at: vec3(*x0, *y0, *from), slabs: Vec::new() };
        for on in under(place, [*x0, *y0, *x1, *y1], |solid| (solid.high.z - from).abs() < 0.01) {
            lay(&mut shell, on, floor(ground, *room), 77);
        }
        put_off(&mut shell);
        shells.push(shell);
    }
    shells.retain(|shell| !shell.slabs.is_empty());
    shells
}

/// Counts what is in a skin from its own corner.
fn put_off(shell: &mut Shell) {
    let at = shell.at.ground().at_height(0.0);
    for slab in &mut shell.slabs {
        (slab.low, slab.high) = (slab.low - at, slab.high - at);
    }
}

/// The skins of the rooms of one storey, and of the frames in its walls, all as if its
/// floor were the ground's.
fn storey(place: &Place, base: f32, rooms: Vec<(Room, [f32; 4])>, first: usize) -> Vec<Shell> {
    let ground = place.spots.ground;
    let mut shells: Vec<Shell> = (rooms.iter().enumerate())
        .map(|(number, (_, [x0, y0, ..]))| Shell { number: first + number, at: vec3(*x0, *y0, base), slabs: Vec::new() })
        .collect();
    let down = vec3(0.0, 0.0, base);
    let walls: Vec<Solid> = (place.solids.iter())
        .filter(|solid| is_wall(solid) && base_of(solid) == base)
        .map(|solid| Solid { low: solid.low - down, high: solid.high - down, stuff: solid.stuff })
        .collect();
    for solid in &walls {
        let across = solid.high.x - solid.low.x > solid.high.y - solid.low.y;
        let (from, to) = if across { (solid.low.x, solid.high.x) } else { (solid.low.y, solid.high.y) };
        for out in [-1.0f32, 1.0] {
            let face = match (across, out > 0.0) {
                (true, true) => solid.high.y,
                (true, false) => solid.low.y,
                (false, true) => solid.high.x,
                (false, false) => solid.low.x,
            };
            // Cut where a room ends.
            let mut cuts = vec![from, to];
            cuts.extend(rooms.iter().flat_map(|(_, on)| if across { [on[0], on[2]] } else { [on[1], on[3]] }).filter(|cut| *cut > from && *cut < to));
            cuts.sort_by(f32::total_cmp);
            for pair in cuts.windows(2).filter(|pair| pair[1] - pair[0] > 0.01) {
                let middle = (pair[0] + pair[1]) / 2.0;
                let by = if across { vec2(middle, face + out * 0.1) } else { vec2(face + out * 0.1, middle) };
                let found = rooms.iter().position(|(_, [x0, y0, x1, y1])| by.x >= *x0 && by.x < *x1 && by.y >= *y0 && by.y < *y1);
                let Some(number) = found.filter(|_| place.holds(by)) else {
                    continue;
                };
                let room = rooms[number].0;
                let side = Side { across, from: pair[0], to: pair[1], face, out, foot: solid.low.z, head: solid.high.z };
                dress(&mut shells[number], side, wear(ground, room, solid.stuff));
            }
        }
    }
    for (shell, (room, [x0, y0, x1, y1])) in shells.iter_mut().zip(&rooms) {
        let within = if room.is_inside() { [x0 + 0.15, y0 + 0.15, x1 - 0.15, y1 - 0.15] } else { [*x0, *y0, *x1, *y1] };
        let salt = (shell.number - first) as u32 + base as u32 * 7;
        if base == 0.0 {
            lay(shell, within, floor(ground, *room), salt);
        } else if room.is_inside() || matches!(room, Room::Balcony) {
            for on in under(place, within, |solid| (solid.high.z - base).abs() < 0.01) {
                lay(shell, on, floor(ground, *room), salt);
            }
        }
        if place.is_roofed(vec2((x0 + x1) / 2.0, (y0 + y1) / 2.0)) {
            for on in under(place, within, |solid| (0.0..0.3).contains(&(solid.low.z - base - WALL))) {
                cover(shell, on, over(ground, *room));
            }
        } else {
            cover(shell, within, over(ground, *room));
        }
    }
    let mut frames = Shell { number: first + rooms.len(), at: vec3(place.spots.wide / 2.0, place.spots.deep / 2.0, base), slabs: Vec::new() };
    for solid in walls.iter().filter(|solid| solid.low.z >= DOOR) {
        frame(&mut frames, place, solid, base);
    }
    shells.push(frames);
    shells.iter_mut().for_each(put_off);
    shells
}
