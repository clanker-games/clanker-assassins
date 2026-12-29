//! What stands outside the walls of a place: the city's houses with their lit
//! windows, trees, the sky over it, and the upper floors of the house itself. No
//! one gets there, so nothing here is of the rules. The shapes are solids of
//! `assets/people.mesh`.

use engine::prelude::*;

use crate::pages::Sky;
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
/// no window is, for a sign. It is drawn as a model, but for the panes, some of them lit.
pub struct Upper {
    pub paint: u8,
    pub on: [f32; 4],
    pub from: f32,
    pub high: f32,
    /// Its walls, its trim and its roof.
    pub colors: [u32; 3],
    pub lit: usize,
    pub clear: f32,
}

pub const UPPER_HALDEN: Upper = Upper {
    paint: 0, on: [7.85, 15.15, 52.15, 32.15], from: 3.6, high: 7.6, colors: [0xb0_96_74, 0xcc_b8_94, 0x3c_40_4c], lit: 5, clear: 5.0,
};
pub const UPPER_PIER: Upper = Upper {
    paint: 1, on: [3.85, 12.85, 32.15, 29.15], from: 3.6, high: 5.4, colors: [0xd4_c4_a0, 0xd8_78_38, 0x58_5c_68], lit: 2, clear: 0.0,
};

impl Upper {
    /// How wide and how high a window is, and how high its foot.
    pub fn pane(&self) -> Vec3 {
        let tall = self.high - self.from;
        vec3(1.1, tall * 0.5, self.from + tall * 0.32)
    }

    /// The middle of each window's foot, the way out of it, and whether someone is up.
    pub fn windows(&self) -> Vec<(Vec2, Vec2, bool)> {
        let [x0, y0, x1, y1] = self.on;
        let mut windows = Vec::new();
        for (side, long) in [x1 - x0, x1 - x0, y1 - y0, y1 - y0].into_iter().enumerate() {
            let count = (long / 3.6) as usize;
            for k in 0..count {
                let share = (k as f32 + 0.5) / count as f32;
                if side == 1 && (share - 0.5).abs() * long < self.clear {
                    continue;
                }
                let (at, out) = match side {
                    0 => (vec2(x0 + long * share, y0), vec2(0.0, -1.0)),
                    1 => (vec2(x0 + long * share, y1), vec2(0.0, 1.0)),
                    2 => (vec2(x0, y0 + long * share), vec2(-1.0, 0.0)),
                    _ => (vec2(x1, y0 + long * share), vec2(1.0, 0.0)),
                };
                windows.push((at, out, odd(k + side * 40, 77) % 10 < self.lit));
            }
        }
        windows
    }

    fn draw(&self, d: &mut DrawList) {
        let pane = self.pane();
        for (at, out, _) in self.windows().into_iter().filter(|(.., lit)| *lit) {
            let flat = if out.x == 0.0 { vec3(pane.x, 0.24, pane.y) } else { vec3(0.24, pane.x, pane.y) };
            d.block(at.at_height(pane.z + pane.y / 2.0) * M, flat * M, Color::hex(0xff_cc_78)).no_shadow().shine(0.5);
        }
    }
}

/// Words in lit letters `tall` meters high with their foot at `at`, to be read from
/// the south, or from the north when `back`.
fn sign(d: &mut DrawList, words: &str, at: Vec3, tall: f32, back: bool) {
    // Each as wide as it is, in shares of its height.
    let wide = |letter: char| if matches!(letter, 'I' | ' ') { 0.4 } else { 0.76 };
    let long: f32 = words.chars().map(wide).sum();
    let mut from = -long / 2.0;
    for letter in words.chars() {
        let aside = (from + wide(letter) / 2.0) * tall;
        from += wide(letter);
        let name = match letter {
            'H' => "letter_h",
            'A' => "letter_a",
            'L' => "letter_l",
            'D' => "letter_d",
            'E' => "letter_e",
            'N' => "letter_n",
            'M' => "letter_m",
            'P' => "letter_p",
            'I' => "letter_i",
            'R' => "letter_r",
            'K' => "letter_k",
            'S' => "letter_s",
            'T' => "letter_t",
            _ => continue,
        };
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

/// The mountains, the woods and the valley round the lodge, and the lodge's own roof.
fn heights(d: &mut DrawList, eye: Vec3, tick: u32, over: Sky) {
    let (storm, night) = (over == Sky::Storm, over == Sky::Night);
    let under = |color: u32| if night { crate::view::moonlit(color) } else { color };
    if night {
        sky(d, eye, false);
    }
    let snow = Color::hex(under(0xd4_dc_ea));
    let mut block = |low: Vec3, high: Vec3, color: Color| {
        d.block((low + high) * (0.5 * M), (high - low) * M, color).no_shadow();
    };
    // The ledge it stands on, and the valley floor a long way down.
    block(vec3(-70.0, 2.9, -4.0), vec3(130.0, 130.0, -0.26), snow);
    block(vec3(-70.0, 2.4, -26.0), vec3(130.0, 3.0, -0.3), Color::hex(under(0x5c_64_78)));
    block(vec3(-160.0, -190.0, -28.0), vec3(220.0, 2.0, -26.0), snow);
    block(vec3(-160.0, -64.0, -26.0), vec3(220.0, -54.0, -25.8), Color::hex(under(0x7c_a4_c4)));
    // Woods beyond the wire, and in the valley.
    for k in 0..86usize {
        let (pick, more) = (odd(k, 21), odd(k, 22));
        let far = 2.4 + (pick % 100) as f32 * 0.17;
        let share = (more % 1000) as f32 / 1000.0;
        let at = match k % 3 {
            0 => vec2(-far, 5.0 + share * 56.0),
            1 => vec2(62.0 + far + if (12.0..30.0).contains(&(5.0 + share * 56.0)) { 5.0 } else { 0.0 }, 5.0 + share * 56.0),
            _ => vec2(-14.0 + share * 90.0, 47.4 + far + if (36.0..46.0).contains(&(-14.0 + share * 90.0)) { 6.0 } else { 0.0 }),
        };
        let name = if pick % 5 < 3 { "fir_a" } else { "fir_b" };
        d.solid(name, at.at_height(-0.3) * M).turn(k as f32).scale(0.85 + (pick / 128 % 10) as f32 * 0.06).no_shadow();
    }
    for k in 0..40usize {
        let (pick, more) = (odd(k, 23), odd(k, 24));
        let at = vec3((pick % 1500) as f32 * 0.1 - 45.0, -10.0 - (more % 400) as f32 * 0.1, -26.0);
        d.solid(if k.is_multiple_of(2) { "fir_a" } else { "fir_b" }, at * M).turn(k as f32).no_shadow();
    }
    // Mountains: as far off as is seen, and they do not come nearer.
    for (k, (angle, scale)) in [
        (-1.95f32, 1.5f32), (-1.35, 1.15), (-0.85, 1.4), (-2.55, 1.2), (-0.2, 1.0), (3.05, 1.05), (0.7, 0.8), (2.3, 0.85), (1.5, 0.7),
    ].into_iter().enumerate().filter(|_| !storm) {
        let (sin, cos) = trig::sin_cos(angle);
        let at = vec3(31.0 + eye.x * 0.5 - 15.0 + cos * 118.0, 23.0 + eye.y * 0.5 - 12.0 + sin * 118.0, if sin < -0.3 { -26.0 } else { -10.0 });
        d.solid(if k.is_multiple_of(2) { "peak_a" } else { "peak_b" }, at * M).turn(angle + k as f32).scale(scale).no_shadow().shine(0.16);
    }
    for (k, at) in crate::lodge::TREES.into_iter().enumerate() {
        d.solid(if k.is_multiple_of(3) { "fir_b" } else { "fir_a" }, at.at_height(0.9) * M).turn(k as f32 * 1.7).scale(0.86);
    }
    // The roofs, the chimney's smoke, and the name.
    d.solid("lodge_roof", vec3(28.0, 21.0, 3.6) * M).no_shadow();
    for k in 0..6 {
        let gone = ((tick as f32 / 220.0) + k as f32 / 6.0).fract();
        let at = vec3(33.9 + gone * gone * 6.0, 11.3 + gone * 1.2, 13.4 + gone * 7.0);
        d.solid("puff", at * M).turn(k as f32).scale(0.7 + gone * 2.2).no_shadow();
    }
    let mut block = |low: Vec3, high: Vec3, color: u32| {
        d.block((low + high) * (0.5 * M), (high - low) * M, Color::hex(color)).no_shadow();
    };
    // The lift house: its eaves, open where the ladder comes up, and snow on the flat roof
    // that no one has cleared but round the window.
    let eaves = [[49.4, 11.4, 60.6, 11.85], [49.4, 22.15, 60.6, 22.6], [60.15, 11.85, 60.6, 22.15], [49.4, 11.85, 49.85, 18.8], [49.4, 20.0, 49.85, 22.15]];
    for [x0, y0, x1, y1] in eaves {
        block(vec3(x0, y0, 3.78), vec3(x1, y1, 4.04), 0x5a_44_3a);
        block(vec3(x0 + 0.06, y0 + 0.06, 4.04), vec3(x1 - 0.06, y1 - 0.06, 4.18), under(0xe0_e8_f4));
    }
    for [x0, y0, x1, y1] in [[49.85, 11.85, 60.15, 15.7], [49.85, 17.7, 60.15, 22.15], [49.85, 15.7, 56.7, 17.7], [58.9, 15.7, 60.15, 17.7]] {
        block(vec3(x0, y0, 4.0), vec3(x1, y1, 4.03), under(0xe0_e8_f4));
    }
    // The cable: its tower over the drop, two ropes, and a cabin on its way.
    for (x, y) in [(52.6, 1.4), (55.2, 1.4)] {
        block(vec3(x - 0.15, y - 0.15, -26.0), vec3(x + 0.15, y + 0.15, 9.0), 0x50_58_66);
    }
    block(vec3(51.6, 1.1, 8.8), vec3(56.2, 1.7, 9.2), 0x50_58_66);
    block(vec3(23.6, 33.34, 3.34), vec3(32.4, 33.46, 4.96), 0x3a_28_20);
    let (from, to) = (vec3(53.9, 12.0, 5.0), vec3(60.0, -110.0, 40.0));
    let way = to - from;
    let turn = Turn3::about_z(way.ground().angle()) * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(way.z, way.ground().length()));
    for side in [-1.5f32, 1.5] {
        let off = vec3(side, 0.0, 4.0);
        d.block((from + way * 0.5 + off) * M, vec3(way.length(), 0.05, 0.05) * M, Color::hex(0x30_36_40)).orient(turn).no_shadow();
    }
    let gone = (tick % 3000) as f32 / 3000.0;
    for (side, share) in [(-1.5f32, 0.1 + gone * 0.8), (1.5, 0.9 - gone * 0.8)] {
        d.solid("lift_cabin", (from + way * share + vec3(side, 0.0, 0.2)) * M).turn(1.57).no_shadow();
    }
    sign(d, "KESTREL", vec3(28.0, 33.5, 3.58), 1.15, false);
}

/// Snow in the air round `eye`, outdoors: `thick` flakes that the wind drives,
/// and none nearer than `clear`.
pub fn snowfall(d: &mut DrawList, ground: &Place, eye: Vec3, tick: u32, (thick, wind): (usize, f32), clear: f32) {
    let time = tick as f32 / 60.0;
    let round = |v: f32, wide: f32| v - (v / wide).floor() * wide;
    for k in 0..thick {
        let pick = |salt: usize| (odd(k, salt) % 1000) as f32 / 1000.0;
        let fast = 0.8 + pick(33) * 0.5;
        let (sway, _) = trig::sin_cos(time * 1.3 + k as f32);
        let wide = 18.0;
        let x = eye.x + round(pick(30) * wide + time * wind * fast + sway * 0.2 - eye.x, wide) - wide / 2.0;
        let y = eye.y + round(pick(31) * wide + time * wind * 0.35 * fast - eye.y, wide) - wide / 2.0;
        let z = round(pick(32) * 8.0 - time * (1.0 + wind * 0.25) * fast, 8.0);
        let at = vec3(x, y, z);
        // None under a roof, nor right before the eye.
        if ground.room(at.ground()).is_inside() || (at - eye).length() < clear {
            continue;
        }
        let size = 0.035 + pick(34) * 0.03;
        d.block(at * M, vec3(size * (1.0 + wind * 0.22), size, size) * M, Color::hex(0xf4_f8_ff)).no_shadow().shine(0.25);
    }
}

/// All that is beyond the walls of `ground`, seen from `eye`.
pub fn draw(d: &mut DrawList, ground: &Place, eye: Vec3, tick: u32, over: Sky) {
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
            UPPER_HALDEN.draw(d);
            sign(d, "HALDEN", vec3(30.0, 32.2, 5.0), 1.4, false);
        }
        // Nothing is to be seen from a training room but the night.
        Ground::Room(_) => {}
        Ground::Lodge => heights(d, eye, tick, over),
        Ground::Opera => {
            sky(d, eye, false);
            row(d, vec2(-6.0, -1.2), east, 96.0, south, 9, 5);
            row(d, vec2(-6.0, 63.2), east, 96.0, -south, 10, 6);
            row(d, vec2(-1.2, -4.0), south, 68.0, east, 11, 5);
            row(d, vec2(85.2, -4.0), south, 68.0, -east, 12, 5);
            sign(d, "MERIDIAN", vec3(42.0, 48.3, 8.9), 1.6, false);
        }
        Ground::Pier => {
            sky(d, eye, over != Sky::Night);
            let lit = if over == Sky::Own { 2 } else { 5 };
            row(d, vec2(-6.0, -1.2), east, 78.0, south, 6, lit);
            row(d, vec2(-1.2, -4.0), south, 38.0, east, 7, lit);
            row(d, vec2(67.2, -4.0), south, 38.0, -east, 8, lit);
            UPPER_PIER.draw(d);
            sign(d, "PIER NINE", vec3(18.0, 29.4, 5.8), 1.3, false);
            sign(d, "PIER NINE", vec3(18.0, 12.6, 5.8), 1.3, true);
        }
    }
}
