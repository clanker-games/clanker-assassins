//! What stands outside the walls of a place: the city's houses with their lit
//! windows, trees, the sky over it, and the upper floors of the house itself. No
//! one gets there, so nothing here is of the rules. The shapes are solids of
//! `assets/people.mesh`.

use engine::prelude::*;

use crate::place::{Ground, M, Place};

/// A house of the city, in meters: how wide, how deep and how high to its eaves, how
/// high its roof stands over them, and its floors and windows to a floor.
pub struct House {
    pub name: &'static str,
    pub wide: f32,
    pub deep: f32,
    pub tall: f32,
    pub roof: f32,
    pub floors: usize,
    pub across: usize,
}

pub const HOUSES: [House; 5] = [
    House { name: "house_a", wide: 8.0, deep: 8.0, tall: 9.6, roof: 3.0, floors: 3, across: 3 },
    House { name: "house_b", wide: 6.0, deep: 8.0, tall: 12.6, roof: 2.4, floors: 4, across: 2 },
    House { name: "house_c", wide: 11.0, deep: 9.0, tall: 7.2, roof: 3.6, floors: 2, across: 4 },
    House { name: "house_d", wide: 7.0, deep: 8.0, tall: 10.8, roof: 0.0, floors: 3, across: 3 },
    House { name: "house_e", wide: 13.0, deep: 10.0, tall: 6.6, roof: 2.2, floors: 2, across: 5 },
];

/// How large a window of a house is.
pub const PANE: Vec2 = vec2(0.95, 1.5);

impl House {
    /// The middle of a window: how far aside of the house's middle, and how high.
    pub fn window(&self, floor: usize, k: usize) -> Vec2 {
        let step = self.tall / self.floors as f32;
        vec2(((k as f32 + 0.5) / self.across as f32 - 0.5) * self.wide * 0.92, (floor as f32 + 0.56) * step)
    }
}

/// A number that looks like none in particular, for what may differ from house to house.
fn odd(k: usize, salt: usize) -> usize {
    let mixed = (k as u32).wrapping_mul(2_654_435_761) ^ (salt as u32).wrapping_mul(1_597_334_677);
    ((mixed ^ (mixed >> 15)).wrapping_mul(2_246_822_519) >> 12) as usize
}

/// Houses in a row from `from` along `along` for `long` meters, with their fronts
/// toward `out`.
fn row(d: &mut DrawList, from: Vec2, along: Vec2, long: f32, out: Vec2, salt: usize, lit: usize) {
    let mut gone = 0.0;
    let mut k = 0;
    // The front of a solid faces along y.
    let turn = out.angle() - std::f32::consts::FRAC_PI_2;
    while gone < long {
        let pick = odd(k, salt);
        // No two alike side by side.
        let house = &HOUSES[(pick % 4 + k * 2) % HOUSES.len()];
        let back = (pick / 16 % 4) as f32 * 0.5;
        let at = from + along * (gone + house.wide / 2.0) - out * back;
        d.solid(house.name, at.at_height(0.0) * M).turn(turn).no_shadow();
        let flat = if along.x.abs() > 0.5 { vec3(PANE.x, 0.1, PANE.y) } else { vec3(0.1, PANE.x, PANE.y) };
        // The lowest floor is behind the wall round the lot.
        for floor in 1..house.floors {
            for pane in 0..house.across {
                let chance = odd(k * 31 + floor * 7 + pane, salt + 5);
                if chance % 10 < lit {
                    let on = house.window(floor, pane);
                    let color = [0xff_c8_70, 0xff_d8_98, 0xf0_a8_58, 0xc8_d8_e8][chance / 16 % 4];
                    let at = (at + out * 0.06 + along * on.x).at_height(on.y);
                    d.block(at * M, flat * M, Color::hex(color)).no_shadow().shine(0.55);
                }
            }
        }
        // A gap now and then, with a tree in it.
        gone += house.wide;
        if (pick / 64).is_multiple_of(3) {
            let at = from + along * (gone + 1.7) - out * 1.0;
            tree(d, at, 1.5 + (pick / 256 % 4) as f32 * 0.16, k);
            gone += 3.4;
        }
        k += 1;
    }
}

fn tree(d: &mut DrawList, at: Vec2, scale: f32, k: usize) {
    d.solid(if k.is_multiple_of(2) { "tree" } else { "poplar" }, at.at_height(0.0) * M).turn(k as f32 * 1.3).scale(scale).no_shadow();
}

/// The floors over a building's rooms, which no one goes to: from corner to corner on
/// the ground, how high they are, and how far either way of the middle of the south side
/// no window is, for a sign.
fn upper(d: &mut DrawList, on: [f32; 4], from: f32, high: f32, colors: [u32; 3], lit: usize, clear: f32) {
    let [x0, y0, x1, y1] = on;
    let mut block = |low: Vec3, high: Vec3, color: u32| {
        d.block((low + high) * (0.5 * M), (high - low) * M, Color::hex(color)).no_shadow();
    };
    let [wall, trim, roof] = colors;
    block(vec3(x0 - 0.35, y0 - 0.35, from), vec3(x1 + 0.35, y1 + 0.35, from + 0.28), trim);
    block(vec3(x0, y0, from + 0.28), vec3(x1, y1, high), wall);
    block(vec3(x0 - 0.45, y0 - 0.45, high), vec3(x1 + 0.45, y1 + 0.45, high + 0.35), trim);
    block(vec3(x0 + 0.8, y0 + 0.8, high + 0.35), vec3(x1 - 0.8, y1 - 0.8, high + 1.5), roof);
    block(vec3(x0 + 2.0, y0 + 2.0, high + 1.5), vec3(x1 - 2.0, y1 - 2.0, high + 2.4), roof);
    let (wide, tall, foot) = (1.1, (high - from) * 0.5, from + (high - from) * 0.32);
    for (side, (long, along)) in [(x1 - x0, true), (x1 - x0, true), (y1 - y0, false), (y1 - y0, false)].into_iter().enumerate() {
        let count = (long / 3.6) as usize;
        for k in 0..count {
            let share = (k as f32 + 0.5) / count as f32;
            if side == 1 && (share - 0.5).abs() * long < clear {
                continue;
            }
            let middle = match side {
                0 => vec2(x0 + long * share, y0),
                1 => vec2(x0 + long * share, y1),
                2 => vec2(x0, y0 + long * share),
                _ => vec2(x1, y0 + long * share),
            };
            let flat = |wide: f32, tall: f32, deep: f32| if along { vec3(wide, deep, tall) } else { vec3(deep, wide, tall) };
            let at = middle.at_height(foot + tall / 2.0);
            let bright = odd(k + side * 40, 77) % 10 < lit;
            d.block(at * M, flat(wide + 0.3, tall + 0.3, 0.16) * M, Color::hex(trim)).no_shadow();
            let pane = d.block(at * M, flat(wide, tall, 0.24) * M, Color::hex(if bright { 0xff_cc_78 } else { 0x24_30_44 })).no_shadow();
            if bright {
                pane.shine(0.5);
            }
        }
    }
}

/// Words in lit letters `tall` meters high with their foot at `at`, to be read from
/// the south, or from the north when `back`.
fn sign(d: &mut DrawList, words: &str, at: Vec3, tall: f32, back: bool) {
    let step = tall * 6.0 / 7.0;
    for (k, letter) in words.chars().enumerate() {
        let name = match letter {
            'H' => "letter_h",
            'A' => "letter_a",
            'L' => "letter_l",
            'D' => "letter_d",
            'E' => "letter_e",
            'N' => "letter_n",
            'P' => "letter_p",
            'I' => "letter_i",
            'R' => "letter_r",
            _ => continue,
        };
        let aside = (k as f32 - (words.len() as f32 - 1.0) / 2.0) * step;
        let (aside, turn) = if back { (-aside, std::f32::consts::PI) } else { (aside, 0.0) };
        d.solid(name, (at + vec3(aside, 0.0, 0.0)) * M).scale(tall).turn(turn).no_shadow().shine(0.85);
    }
}

/// Stars and a moon, or clouds at dawn: as far off as anything is seen, wherever one stands.
fn sky(d: &mut DrawList, eye: Vec3, dawn: bool) {
    let far = |angle: f32, up: f32, off: f32| {
        let (sin, cos) = trig::sin_cos(angle);
        let (rise, flat) = trig::sin_cos(up);
        (eye + vec3(cos * flat, sin * flat, rise) * off) * M
    };
    if dawn {
        for k in 0..16 {
            let pick = odd(k, 9);
            let angle = k as f32 * 0.41 + (pick % 10) as f32 * 0.02;
            let at = far(angle, 0.2 + (pick / 16 % 8) as f32 * 0.045, 150.0);
            let color = [0xf0_a8_88, 0xe0_90_80, 0xf8_c8_a0][pick / 128 % 3];
            let long = 16.0 + (pick / 512 % 5) as f32 * 7.0;
            for (rise, share) in [(0.0, 1.0), (2.4, 0.62)] {
                let turn = angle + std::f32::consts::FRAC_PI_2;
                d.block(at + vec3(0.0, 0.0, rise * M), vec3(long * share, 5.0, 2.4) * M, Color::hex(color)).turn(turn).no_shadow().shine(0.3);
            }
        }
        return;
    }
    for k in 0..90 {
        let pick = odd(k, 3);
        let at = far((pick % 628) as f32 * 0.01, 0.16 + (pick / 1024 % 100) as f32 * 0.011, 150.0);
        let size = 0.3 + (pick / 64 % 4) as f32 * 0.1;
        d.block(at, vec3(size, size, size) * M, Color::hex(0xe8_ec_ff)).no_shadow().shine(0.6);
    }
    d.solid("moon", far(-2.0, 0.5, 140.0)).turn(-2.0).no_shadow().shine(0.6);
}

/// All that is beyond the walls of `ground`, seen from `eye`.
pub fn draw(d: &mut DrawList, ground: &Place, eye: Vec3) {
    // The balconies, each before a dark door of the house it is on.
    for &nest in ground.spots.nests.iter().filter(|nest| !ground.holds(nest.ground())) {
        let out = if nest.y < 0.0 { vec2(0.0, 1.0) } else if nest.x > ground.spots.wide { vec2(-1.0, 0.0) } else if nest.x < 0.0 { vec2(1.0, 0.0) } else { vec2(0.0, -1.0) };
        let flat = |wide: f32, deep: f32, tall: f32| if out.x == 0.0 { vec3(wide, deep, tall) } else { vec3(deep, wide, tall) };
        let mut block = |at: Vec3, size: Vec3, color: u32| {
            d.block(at * M, size * M, Color::hex(color)).no_shadow();
        };
        block(nest - vec3(0.0, 0.0, 0.1), flat(3.0, 1.5, 0.2), 0x9a_8c_74);
        block(nest + (out * 0.68).at_height(0.75), flat(3.0, 0.08, 0.08), 0x2a_2c_34);
        for k in 0..7 {
            let along = out.perpendicular() * (k as f32 * 0.48 - 1.44);
            block(nest + (out * 0.68 + along).at_height(0.36), vec3(0.06, 0.06, 0.74), 0x2a_2c_34);
        }
        // A stair goes up behind it.
        let high = nest.z + 3.4;
        block((nest.ground() - out * 2.5).at_height(high / 2.0), flat(3.4, 3.6, high), 0x86_70_5c);
        block((nest.ground() - out * 2.5).at_height(high + 0.15), flat(3.8, 4.0, 0.3), 0x9a_8c_74);
        block((nest.ground() - out * 0.72).at_height(nest.z + 1.1), flat(1.3, 0.14, 2.2), 0x18_1c_28);
    }
    let (east, south) = (vec2(1.0, 0.0), vec2(0.0, 1.0));
    match ground.spots.ground {
        Ground::Halden => {
            sky(d, eye, false);
            row(d, vec2(-6.0, -1.2), east, 72.0, south, 1, 4);
            row(d, vec2(-6.0, 47.2), east, 72.0, -south, 2, 5);
            row(d, vec2(-1.2, -4.0), south, 52.0, east, 3, 4);
            row(d, vec2(61.2, -4.0), south, 52.0, -east, 4, 4);
            upper(d, [7.85, 7.85, 52.15, 32.15], 3.6, 7.6, [0xa0_86_66, 0xc0_ac_88, 0x3c_40_4c], 5, 5.0);
            sign(d, "HALDEN", vec3(30.0, 32.2, 5.0), 1.4, false);
            // Over the planters by the door.
            for x in [27.1, 32.9] {
                d.solid("poplar", vec3(x, 33.4, 1.3) * M).scale(0.42).turn(x);
            }
        }
        Ground::Pier => {
            sky(d, eye, true);
            row(d, vec2(-6.0, -1.2), east, 78.0, south, 6, 2);
            row(d, vec2(-1.2, -4.0), south, 38.0, east, 7, 2);
            row(d, vec2(67.2, -4.0), south, 38.0, -east, 8, 2);
            upper(d, [3.85, 12.85, 32.15, 29.15], 3.6, 5.4, [0xb0_a0_84, 0xc8_70_3c, 0x58_5c_68], 2, 0.0);
            sign(d, "PIER NINE", vec3(18.0, 29.4, 5.8), 1.3, false);
            sign(d, "PIER NINE", vec3(18.0, 12.6, 5.8), 1.3, true);
        }
    }
}
