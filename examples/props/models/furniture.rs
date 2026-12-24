//! What stands in rooms.

use super::shape::Shape;

const OAK: u32 = 0xa0_6c_40;
const WALNUT: u32 = 0x68_40_2a;
const DARK: u32 = 0x48_2c_20;
const BRASS: u32 = 0xc0_94_40;
const STEEL: u32 = 0x8c_98_a0;
const IRON: u32 = 0x3c_44_4c;
const CREAM: u32 = 0xe0_d8_c4;

const BOOKS: [u32; 8] = [0x8c_34_30, 0x34_50_70, 0x4c_6c_48, 0xc0_90_48, 0x5c_3c_5c, 0xd0_c4_a8, 0x2c_5c_5c, 0x74_48_30];

/// A number that looks like none in particular.
pub fn odd(k: usize, salt: usize) -> usize {
    let mixed = (k as u32).wrapping_mul(2_654_435_761) ^ (salt as u32).wrapping_mul(1_597_334_677);
    ((mixed ^ (mixed >> 15)).wrapping_mul(2_246_822_519) >> 12) as usize
}

/// Books side by side from `x0` to `x1` on a shelf at `z`, their backs at `y`.
pub fn books(s: &mut Shape, (x0, x1): (f32, f32), y: f32, z: f32, tall: f32, salt: usize) {
    let mut x = x0;
    let mut k = 0;
    while x < x1 - 3.0 {
        let pick = odd(k, salt);
        // Three or four of one set, and here and there none.
        let wide = (9.0 + (pick % 5) as f32 * 4.0).min(x1 - x);
        if !pick.is_multiple_of(7) {
            let high = tall * (0.68 + (pick / 8 % 4) as f32 * 0.09);
            s.open([x, y - 17.0, z], [x + wide - 0.8, y, z + high], BOOKS[pick / 64 % 8]);
            if (pick / 512).is_multiple_of(2) {
                s.front([x, y + 0.4, z + high * 0.7], [x + wide - 0.8, z + high * 0.8], BRASS);
            }
        }
        x += wide;
        k += 1;
    }
}

/// Four legs under a top.
fn legs(s: &mut Shape, w: f32, d: f32, h: f32, thick: f32, color: u32) {
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        s.stand(x * (w - thick) / 2.0, y * (d - thick) / 2.0, 0.0, [thick, thick, h], color);
    }
}

pub fn chair(s: &mut Shape, wood: u32, seat: u32) {
    legs(s, 40.0, 40.0, 43.0, 4.0, wood);
    s.stand(0.0, 0.0, 43.0, [42.0, 42.0, 5.0], seat);
    for x in [-18.0, 18.0] {
        s.brick([x - 2.0, -20.0, 43.0], [x + 2.0, -16.0, 88.0], wood);
    }
    s.brick([-20.0, -20.0, 68.0], [20.0, -17.0, 90.0], wood);
}

fn bottle(s: &mut Shape, x: f32, y: f32, z: f32, tall: f32, color: u32) {
    s.turned(x, y, 4, &[(z, 4.0), (z + tall * 0.6, 4.0), (z + tall * 0.76, 1.5), (z + tall, 1.4)], color);
}

const GLASS: [u32; 6] = [0x4c_84_54, 0xb0_70_30, 0x84_a8_b0, 0x7c_30_30, 0xc8_a8_50, 0x34_50_60];

pub fn make(s: &mut Shape, kind: &str, paint: usize, [w, d, h]: [f32; 3]) -> bool {
    let (x, y) = (w / 2.0, d / 2.0);
    match kind {
        // Boards on a frame, and what is written on it.
        "crate" => {
            let [plank, frame, dark] = [[0xb8_8c_54, 0x90_66_3a, 0x74_50_2c], [0xa8_80_50, 0x80_5c_38, 0x68_48_2c], [0xc0_9c_68, 0x9c_74_44, 0x7c_58_34]][paint % 3];
            let t = 5.0;
            s.brick([-x + t, -y + t, 0.0], [x - t, y - t, h - 2.0], plank);
            for (a, b) in [(-x, -y), (x - 9.0, -y), (x - 9.0, y - 9.0), (-x, y - 9.0)] {
                s.brick([a, b, 0.0], [a + 9.0, b + 9.0, h], frame);
            }
            for z in [0.0, h - 11.0] {
                s.brick([-x + 9.0, -y + 1.0, z], [x - 9.0, y - 1.0, z + 11.0], frame);
                s.brick([-x + 1.0, -y + 9.0, z], [x - 1.0, y - 9.0, z + 11.0], frame);
            }
            // A brace over the front and the back, and seams.
            let (a, b) = (-x + 11.0, x - 11.0);
            for y in [-y + 3.5, y - 3.5] {
                s.bar([a, y, 13.0], [b, y, h - 13.0], 4, (6.0, 6.0), frame);
            }
            for k in 1..4 {
                let z = 11.0 + (h - 22.0) * k as f32 / 4.0;
                s.brick([-x + 4.4, -y + 4.4, z - 0.8], [x - 4.4, y - 4.4, z + 0.8], dark);
            }
            // What came with it lies on it.
            if paint % 3 == 1 {
                s.put([-w * 0.12, 0.0, h], 0.3, |s| s.stand(0.0, 0.0, 0.0, [w * 0.42, d * 0.4, 0.8], 0xe0_d8_c0));
            }
        }
        // A desk one gives orders over: paint 1 is plain, for an office with less money.
        "desk" => {
            let (wood, dark, top) = if paint == 0 { (WALNUT, DARK, 0x3c_5c_4c) } else { (OAK, 0x7c_50_30, 0xb4_80_50) };
            for side in [-1.0, 1.0] {
                let a = side * (x - 24.0);
                s.stand(a, 0.0, 5.0, [42.0, d - 8.0, h - 12.0], wood);
                s.stand(a, 0.0, 0.0, [36.0, d - 14.0, 5.0], dark);
                for k in 0..3 {
                    let z = 10.0 + k as f32 * (h - 20.0) / 3.0;
                    s.brick([a - 18.0, -y + 2.0, z], [a + 18.0, -y + 4.5, z + (h - 26.0) / 3.0], dark);
                    s.stand(a, -y + 1.6, z + 6.0, [9.0, 1.6, 2.0], BRASS);
                }
            }
            s.brick([-x + 40.0, y - 10.0, 18.0], [x - 40.0, y - 6.0, h - 6.0], wood);
            for k in 0..3 {
                let a = -x + 30.0 + (k as f32 + 0.5) * (w - 60.0) / 3.0;
                s.stand(a, y - 5.0, 22.0, [(w - 90.0) / 3.0, 2.0, h - 34.0], dark);
            }
            s.soft(0.0, 0.0, h - 7.0, [w, d, 7.0], 2.0, wood);
            s.stand(0.0, 0.0, h, [w * 0.62, d * 0.62, 0.5], top);
        }
        "office_chair" => {
            let color = [0x2c_2c_34, 0x6c_30_2c][paint % 2];
            for k in 0..5 {
                let angle = k as f32 * 1.2566;
                s.put([0.0, 0.0, 0.0], angle, |s| {
                    s.bar([0.0, 0.0, 9.0], [27.0, 0.0, 6.0], 4, (3.0, 2.0), IRON);
                    s.ball([27.0, 0.0, 3.5], [3.5, 3.5, 3.5], 6, 0x18_18_1c);
                });
            }
            s.pole(0.0, 0.0, 8.0, 44.0, 3.0, IRON);
            s.soft(0.0, 0.0, 44.0, [w * 0.8, d * 0.84, 10.0], 3.0, color);
            s.brick([-w * 0.36, -y, 58.0], [w * 0.36, -y + 9.0, h], color);
            s.stand(0.0, -y + 5.0, 48.0, [8.0, 4.0, 14.0], IRON);
            for side in [-1.0, 1.0] {
                s.stand(side * x * 0.86, 2.0, 66.0, [5.0, d * 0.6, 4.0], IRON);
                s.stand(side * x * 0.86, 2.0, 48.0, [3.0, 4.0, 18.0], IRON);
            }
        }
        // Cushions between arms: longer ones have more.
        "sofa" => {
            let (cloth, light, foot) = [
                (0x6c_30_30, 0x80_3c_38, DARK), (0x3c_54_68, 0x4a_66_7c, DARK), (0x8c_64_40, 0xa0_76_4c, DARK), (0x9c_44_38, 0xb4_54_44, WALNUT), (0x54_68_4c, 0x66_7c_5a, DARK),
            ][paint % 5];
            for a in [-x + 6.0, x - 6.0] {
                for b in [-y + 6.0, y - 6.0] {
                    s.turned(a, b, 5, &[(0.0, 2.0), (9.0, 3.5)], foot);
                }
            }
            s.brick([-x + 2.0, -y + 2.0, 9.0], [x - 2.0, y - 3.0, 26.0], cloth);
            s.soft(0.0, -y + 9.0, 9.0, [w - 4.0, 18.0, h - 9.0], 6.0, cloth);
            for side in [-1.0, 1.0] {
                s.soft(side * (x - 8.0), 1.0, 9.0, [16.0, d - 2.0, h * 0.74 - 9.0], 5.0, cloth);
            }
            let seats = ((w - 32.0) / 62.0).round().max(1.0);
            let wide = (w - 34.0) / seats;
            for k in 0..seats as usize {
                let a = -x + 17.0 + wide * (k as f32 + 0.5);
                s.soft(a, 5.0, 26.0, [wide - 2.0, d - 20.0, 15.0], 4.0, light);
                s.lay([a, -y + 22.0, 41.0], engine::Turn3::about(engine::vec3(1.0, 0.0, 0.0), 0.16), |s| {
                    s.soft(0.0, 0.0, 0.0, [wide - 3.0, 12.0, h - 40.0], 4.0, light);
                });
            }
            // A cushion of another color thrown in a corner.
            let color = [0xd0_a0_50, 0xd8_cc_b0, 0x5c_30_34, 0xe0_d0_a8, 0xc0_80_40][paint % 5];
            s.lay([x - 26.0, -y + 30.0, 42.0], engine::Turn3::about(engine::vec3(1.0, 0.3, 0.3), 0.4), |s| {
                s.soft(0.0, 0.0, 0.0, [30.0, 9.0, 28.0], 4.0, color);
            });
        }
        // Long, padded, on a frame.
        "bench" => {
            let (pad, frame) = [(0x54_30_30, DARK), (0x2c_38_4c, WALNUT), (OAK, 0x7c_50_30)][paint % 3];
            for side in [-1.0, 1.0] {
                let a = side * (x - 14.0);
                s.stand(a, 0.0, 0.0, [6.0, d - 8.0, h - 12.0], frame);
                s.stand(a, 0.0, 0.0, [10.0, d - 2.0, 4.0], frame);
            }
            s.stand(0.0, 0.0, h - 16.0, [w - 10.0, d - 14.0, 6.0], frame);
            if paint % 3 == 2 {
                for k in 0..4 {
                    let b = -y + d * (k as f32 + 0.5) / 4.0;
                    s.stand(0.0, b, h - 6.0, [w, d / 4.0 - 2.0, 6.0], pad);
                }
            } else {
                let parts = (w / 60.0).round().max(2.0);
                for k in 0..parts as usize {
                    let a = -x + w * (k as f32 + 0.5) / parts;
                    s.soft(a, 0.0, h - 10.0, [w / parts - 1.0, d, 10.0], 3.0, pad);
                }
            }
        }
        // Shelves of books, with a thing among them here and there.
        "bookcase" => {
            let (wood, back) = [(WALNUT, DARK), (OAK, 0x74_4c_30)][paint % 2];
            s.brick([-x, -y, 0.0], [x, -y + 3.0, h], back);
            let bays = (w / 95.0).round().max(1.0);
            for k in 0..=bays as usize {
                let a = -x + (w - 4.0) * k as f32 / bays;
                s.brick([a, -y, 0.0], [a + 4.0, y - 2.0, h - 6.0], wood);
            }
            s.brick([-x, -y, 0.0], [x, y, 10.0], wood);
            s.brick([-x - 1.5, -y, h - 7.0], [x + 1.5, y + 1.5, h], wood);
            let rows = ((h - 20.0) / 36.0).floor();
            let step = (h - 18.0) / rows;
            for row in 0..rows as usize {
                let z = 10.0 + row as f32 * step;
                if row > 0 {
                    s.brick([-x + 3.0, -y, z - 3.0], [x - 3.0, y - 2.0, z], wood);
                }
                for bay in 0..bays as usize {
                    let a = -x + (w - 4.0) * bay as f32 / bays + 4.0;
                    let b = a + (w - 4.0) / bays - 4.0;
                    let salt = row * 13 + bay * 5 + paint * 31 + w as usize;
                    let at = y - 7.0;
                    match odd(salt, 3) % 5 {
                        0 => {
                            books(s, (a + 1.0, a + (b - a) * 0.5), at, z, step - 6.0, salt);
                            let c = a + (b - a) * 0.76;
                            s.turned(c, 0.0, 6, &[(z, 4.0), (z + 7.0, 8.0), (z + 14.0, 7.0), (z + 19.0, 3.0), (z + 22.0, 4.5)], [0x3c_6c_80, 0xc8_a0_50, 0xb0_50_3c][salt % 3]);
                        }
                        1 => {
                            // Some lie on their sides.
                            books(s, (a + (b - a) * 0.4, b - 1.0), at, z, step - 6.0, salt);
                            for k in 0..3 {
                                s.brick([a + 3.0, -y + 5.0, z + k as f32 * 4.5], [a + 28.0 - k as f32 * 2.0, at, z + 4.0 + k as f32 * 4.5], BOOKS[(salt + k * 3) % 8]);
                            }
                        }
                        _ => books(s, (a + 1.0, b - 1.0), at, z, step - 6.0, salt),
                    }
                }
            }
        }
        // Two doors of wood over a plinth: a wardrobe, or a cupboard.
        "wardrobe" => {
            let (wood, dark) = [(WALNUT, DARK), (0x9c_68_3c, 0x74_48_2c)][paint % 2];
            s.stand(0.0, 0.0, 0.0, [w - 4.0, d - 4.0, 8.0], dark);
            s.stand(0.0, 0.0, 8.0, [w, d - 2.0, h - 16.0], wood);
            s.stand(0.0, 0.0, h - 8.0, [w + 4.0, d + 2.0, 8.0], dark);
            let doors = (w / 55.0).round().max(2.0);
            for k in 0..doors as usize {
                let a = -x + w * (k as f32 + 0.5) / doors;
                let half = w / doors / 2.0 - 3.0;
                s.brick([a - half, y - 1.0, 13.0], [a + half, y + 0.6, h * 0.42], dark);
                s.brick([a - half, y - 1.0, h * 0.42 + 5.0], [a + half, y + 0.6, h - 14.0], dark);
                s.stand(a + if k % 2 == 0 { half - 2.0 } else { 2.0 - half }, y + 1.5, h * 0.44, [2.0, 3.0, 12.0], BRASS);
            }
        }
        // Metal lockers or a cabinet, side by side.
        "lockers" => {
            let (color, dark) = [(0x5c_74_84, 0x44_58_66), (0x84_90_90, 0x68_74_76), (0x4c_64_58, 0x38_4c_44)][paint % 3];
            s.stand(0.0, 0.0, 0.0, [w - 3.0, d - 4.0, 8.0], IRON);
            s.stand(0.0, 0.0, 8.0, [w, d - 1.0, h - 8.0], color);
            let doors = (w / 42.0).round().max(2.0);
            for k in 0..doors as usize {
                let a = -x + w * (k as f32 + 0.5) / doors;
                let half = w / doors / 2.0 - 2.0;
                s.brick([a - half, y - 1.0, 12.0], [a + half, y + 0.6, h - 5.0], [color, dark][k % 2]);
                for j in 0..3 {
                    s.stand(a, y + 0.8, h - 20.0 - j as f32 * 5.0, [half, 0.6, 1.8], IRON);
                }
                s.stand(a + half - 5.0, y + 1.4, h * 0.5, [2.4, 2.4, 9.0], 0xc0_c4_c4);
            }
        }
        // Where one is served: panels, a foot rail and a top.
        "counter" => {
            let (body, panel, top, rail) = [
                (WALNUT, DARK, 0x34_24_20, BRASS), (OAK, 0x84_56_34, 0xd8_d0_bc, STEEL), (0x3c_74_74, 0x2c_5c_60, 0xe4_dc_c4, 0xd8_78_38), (0xb0_70_44, 0x8c_54_34, 0xe4_dc_c4, 0x3c_74_74),
            ][paint % 4];
            s.brick([-x + 3.0, -y + 6.0, 0.0], [x - 3.0, y - 8.0, h - 6.0], body);
            s.brick([-x + 5.0, -y + 8.0, 0.0], [x - 5.0, y - 5.0, 10.0], DARK);
            let panels = (w / 70.0).round().max(1.0);
            for k in 0..panels as usize {
                let a = -x + 4.0 + (w - 8.0) * (k as f32 + 0.5) / panels;
                s.stand(a, y - 7.0, 18.0, [(w - 8.0) / panels - 10.0, 3.0, h - 36.0], panel);
            }
            s.soft(0.0, 0.0, h - 6.0, [w, d, 6.0], 1.5, top);
            s.rod([-x + 6.0, y - 2.5, 16.0], [x - 6.0, y - 2.5, 16.0], 1.6, rail);
        }
        // What stands behind a bar: bottles on lit shelves.
        "bar_shelf" => {
            let wood = [WALNUT, 0x74_48_2c][paint % 2];
            s.brick([-x, -y, 0.0], [x, y - 6.0, 88.0], wood);
            s.brick([-x - 1.0, -y, 88.0], [x + 1.0, y, 93.0], DARK);
            s.brick([-x, -y, 93.0], [x, -y + 3.0, h], 0x84_9c_a0);
            for side in [-x + 3.0, x - 3.0] {
                s.stand(side, -y + 14.0, 93.0, [6.0, 28.0, h - 93.0], wood);
            }
            s.brick([-x - 2.0, -y, h - 8.0], [x + 2.0, y - 8.0, h], wood);
            let doors = (w / 60.0).round();
            for k in 0..doors as usize {
                let a = -x + w * (k as f32 + 0.5) / doors;
                s.stand(a, y - 5.5, 10.0, [w / doors - 8.0, 2.0, 70.0], DARK);
                s.stand(a + 12.0, y - 4.0, 50.0, [3.0, 2.0, 3.0], BRASS);
            }
            for row in 0..3 {
                let z = 93.0 + row as f32 * (h - 101.0) / 3.0;
                if row > 0 {
                    s.brick([-x + 6.0, -y, z - 2.0], [x - 6.0, -y + 20.0, z], wood);
                    s.glow(|s| s.brick([-x + 8.0, -y + 18.0, z - 3.4], [x - 8.0, -y + 20.0, z - 2.0], 0xff_dc_98));
                }
                let count = ((w - 24.0) / 13.0) as usize;
                for k in 0..count {
                    let pick = odd(k, row * 7 + paint + 2);
                    if !pick.is_multiple_of(6) {
                        bottle(s, -x + 14.0 + k as f32 * 13.0, -y + 11.0, z, 21.0 + (pick / 8 % 4) as f32 * 2.5, GLASS[pick / 64 % 6]);
                    }
                }
            }
        }
        // A table with a cloth or without, laid or not, and its chairs pushed in.
        "table" => {
            let wood = [OAK, WALNUT, 0xb0_7c_4c][paint % 3];
            s.soft(0.0, 0.0, h - 5.0, [w, d, 5.0], 1.5, wood);
            if w < 120.0 {
                s.turned(0.0, 0.0, 6, &[(0.0, 24.0), (4.0, 20.0), (8.0, 5.0), (h - 5.0, 5.0)], DARK);
            } else {
                legs(s, w - 10.0, d - 10.0, h - 5.0, 7.0, wood);
                s.stand(0.0, 0.0, h - 14.0, [w - 16.0, d - 16.0, 9.0], wood);
            }
        }
        // A chair by itself, or one drawn up to a table.
        "chair" => chair(s, [OAK, WALNUT, IRON][paint % 3], [0x8c_40_38, 0x54_68_4c, 0xd8_78_38][paint % 3]),
        "stool" => {
            s.turned(0.0, 0.0, 6, &[(0.0, 17.0), (3.0, 15.0), (4.0, 3.0), (h - 8.0, 3.0)], STEEL);
            s.turned(0.0, 0.0, 8, &[(h - 8.0, 15.0), (h - 2.0, 17.0), (h, 14.0)], [0x7c_30_30, 0x2c_30_38][paint % 2]);
            s.turned(0.0, 0.0, 8, &[(24.0, 12.0), (26.0, 12.0)], STEEL);
        }
        "coffee_table" => {
            legs(s, w - 6.0, d - 6.0, h - 5.0, 6.0, WALNUT);
            s.soft(0.0, 0.0, h - 6.0, [w, d, 6.0], 1.5, OAK);
            s.stand(0.0, 0.0, 12.0, [w - 12.0, d - 12.0, 2.5], WALNUT);
            // Books, a bowl and a cup.
            s.put([-w * 0.24, 2.0, h], 0.3, |s| {
                s.stand(0.0, 0.0, 0.0, [28.0, 20.0, 3.5], 0x34_50_70);
                s.stand(1.0, 0.0, 3.5, [24.0, 17.0, 3.0], 0xc0_90_48);
            });
            s.turned(w * 0.2, 0.0, 7, &[(h, 5.0), (h + 6.0, 13.0), (h + 6.5, 11.0)], 0xc8_c0_b0);
            for (a, b) in [(-3.0, 2.0), (3.0, -3.0), (4.0, 4.0)] {
                s.ball([w * 0.2 + a, b, h + 7.0], [4.0, 4.0, 4.0], 5, 0xc0_50_30);
            }
        }
        // A low cupboard for a room one sits in.
        "sideboard" => {
            s.stand(0.0, 0.0, 0.0, [w - 6.0, d - 6.0, 10.0], DARK);
            s.stand(0.0, 0.0, 10.0, [w, d - 2.0, h - 14.0], WALNUT);
            s.soft(0.0, 0.0, h - 5.0, [w + 2.0, d, 5.0], 1.5, OAK);
            for face in [-1.0f32, 1.0] {
                let doors = (w / 55.0).round();
                for k in 0..doors as usize {
                    let a = -x + w * (k as f32 + 0.5) / doors;
                    s.stand(a, face * (y - 0.6), 16.0, [w / doors - 8.0, 2.0, h - 28.0], DARK);
                    s.stand(a, face * (y + 0.6), h * 0.6, [8.0, 2.0, 2.0], BRASS);
                }
            }
        }
        "bed" => {
            let cover = [0x8c_3c_38, 0x44_5c_70][paint % 2];
            // Its head is at the back.
            s.stand(0.0, 0.0, 6.0, [w - 4.0, d - 6.0, 20.0], WALNUT);
            legs(s, w - 6.0, d - 6.0, 8.0, 8.0, DARK);
            s.brick([-x, -y, 0.0], [x, -y + 7.0, 112.0], WALNUT);
            s.soft(0.0, -y + 3.5, 108.0, [w + 4.0, 11.0, 8.0], 2.0, DARK);
            for k in 0..3 {
                let a = -x + w * (k as f32 + 0.5) / 3.0;
                s.stand(a, -y + 7.5, 60.0, [w / 3.0 - 8.0, 2.0, 42.0], DARK);
            }
            s.soft(0.0, 3.0, 26.0, [w - 6.0, d - 12.0, h - 26.0], 4.0, CREAM);
            // The cover, turned down, and a throw over its foot.
            s.brick([-x + 1.0, -y + 62.0, 18.0], [x - 1.0, y - 1.0, h + 3.0], cover);
            s.brick([-x + 0.6, -y + 50.0, 24.0], [x - 0.6, -y + 64.0, h + 4.5], CREAM);
            s.brick([-x + 0.4, y - 62.0, 16.0], [x - 0.4, y - 26.0, h + 4.5], 0xc8_a4_60);
            for side in [-1.0, 1.0] {
                s.lay([side * w * 0.24, -y + 28.0, h - 1.0], engine::Turn3::about(engine::vec3(1.0, 0.0, 0.0), -0.24), |s| {
                    s.soft(0.0, 0.0, 0.0, [w * 0.4, 36.0, 13.0], 5.0, 0xf0_ea_dc);
                });
            }
        }
        "safe" => {
            let (body, dark) = (0x3c_4c_48, 0x2c_38_36);
            s.stand(0.0, 0.0, 0.0, [w - 6.0, d - 6.0, 6.0], 0x1c_20_22);
            s.stand(0.0, 0.0, 6.0, [w, d - 2.0, h - 6.0], body);
            s.brick([-x + 8.0, y - 1.5, 14.0], [x - 8.0, y + 1.0, h - 10.0], dark);
            for z in [h * 0.28, h * 0.72] {
                s.stand(-x + 6.0, y + 0.5, z - 9.0, [5.0, 5.0, 18.0], 0x8c_90_90);
            }
            s.stand(0.0, y + 0.6, h - 26.0, [w * 0.34, 1.6, 8.0], BRASS);
        }
        // Steel shelves with what is kept on them.
        "rack" => {
            let color = [0x6c_7c_88, 0x54_64_74, 0xa8_5c_30][paint % 3];
            for a in [-x + 2.0, x - 2.0] {
                for b in [-y + 2.0, y - 2.0] {
                    s.stand(a, b, 0.0, [4.0, 4.0, h], color);
                }
            }
            let rows = (h / 52.0).round().max(2.0);
            for row in 0..=rows as usize {
                let z = 8.0 + (h - 14.0) * row as f32 / rows;
                s.stand(0.0, 0.0, z, [w - 1.0, d - 1.0, 3.0], color);
                if row as f32 == rows {
                    break;
                }
                let room = (h - 14.0) / rows - 8.0;
                let mut a = -x + 6.0;
                let mut k = 0;
                while a < x - 14.0 {
                    let pick = odd(k, row * 11 + paint * 3 + w as usize);
                    let wide = (18.0 + (pick % 4) as f32 * 9.0).min(x - 5.0 - a);
                    let tall = room * (0.45 + (pick / 8 % 4) as f32 * 0.15);
                    let colors: [u32; 6] = if paint % 3 == 2 {
                        [0x8c_40_34, 0x34_5c_70, 0x6c_5c_40, 0x3c_3c_44, 0xb0_84_44, 0x54_70_50]
                    } else {
                        [0xb8_90_5c, 0xc8_a4_70, 0x5c_74_84, 0xb0_84_50, 0xd0_c8_b4, 0x8c_44_34]
                    };
                    if !pick.is_multiple_of(9) {
                        s.brick([a, -y + 4.0, z + 3.0], [a + wide - 2.0, y - 4.0, z + 3.0 + tall], colors[pick / 64 % 6]);
                        // Tape over a box, or the handle of a bag.
                        s.brick([a + wide * 0.4, -y + 3.6, z + 3.0 + tall - 6.0], [a + wide * 0.56, y - 3.6, z + 3.6 + tall], if paint % 3 == 2 { 0x2c_24_20 } else { 0xe0_d8_c0 });
                    }
                    a += wide;
                    k += 1;
                }
            }
        }
        // A trolley with two decks.
        "cart" => {
            for a in [-x + 4.0, x - 4.0] {
                for b in [-y + 4.0, y - 4.0] {
                    s.pole(a, b, 6.0, h, 2.0, STEEL);
                    s.ball([a, b, 4.5], [4.5, 3.0, 4.5], 6, 0x20_20_24);
                }
            }
            for z in [18.0, 52.0, h - 14.0] {
                s.stand(0.0, 0.0, z, [w - 4.0, d - 4.0, 4.0], 0xa8_b0_b4);
            }
            for k in 0..4 {
                let a = -x + 26.0 + k as f32 * (w - 52.0) / 3.0;
                if k % 2 == 0 {
                    s.turned(a, 0.0, 8, &[(56.0, 17.0), (58.0, 17.0), (66.0, 12.0), (70.0, 3.0), (73.0, 3.0)], 0xc8_cc_cc);
                } else {
                    s.stand(a, 0.0, 56.0, [26.0, 30.0, 12.0], CREAM);
                }
                bottle(s, a + 8.0, 6.0, h - 10.0, 20.0, GLASS[k % 6]);
                s.turned(a - 10.0, -4.0, 6, &[(h - 10.0, 3.0), (h, 4.0)], 0xb8_d0_d4);
                s.stand(a - 4.0, 0.0, 22.0, [30.0, 34.0, 16.0], [0xd8_d0_bc, 0xb8_90_5c][k % 2]);
            }
        }
        // A hamper on wheels with linen over its rim.
        "hamper" => {
            for a in [-x + 8.0, x - 8.0] {
                for b in [-y + 8.0, y - 8.0] {
                    s.ball([a, b, 5.0], [5.0, 3.0, 5.0], 6, 0x20_20_24);
                }
            }
            let ring = |z: f32, out: f32| [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| engine::vec3(a * (x - out), b * (y - out), z)).to_vec();
            s.rings(&[ring(10.0, 7.0), ring(h - 10.0, 1.0)], [0x7c_84_74, 0x8c_70_4c][paint % 2]);
            s.stand(0.0, 0.0, h - 16.0, [w, d, 6.0], STEEL);
            for (k, (a, b)) in [(-0.3, -0.1), (0.25, 0.15), (0.0, -0.2)].into_iter().enumerate() {
                s.ball([a * w, b * d, h - 9.0], [w * 0.24, d * 0.3, 11.0], 6, [0xe4_dc_cc, 0xd0_c8_b8, 0xc4_ce_d4][k]);
            }
            s.brick([-w * 0.1, y - 1.0, h - 46.0], [w * 0.22, y + 1.6, h - 4.0], 0xe4_dc_cc);
        }
        // Where one signs in: a counter with a raised front, and things on it.
        "reception" => {
            let (body, panel, top) = [(WALNUT, 0xb0_84_50, 0x30_24_20), (0x8c_5c_38, 0x6c_44_2a, OAK)][paint % 2];
            s.brick([-x, y - 12.0, 0.0], [x, y - 4.0, h - 5.0], body);
            for side in [-1.0, 1.0] {
                s.brick([side * x, -y, 0.0], [side * (x - 8.0), y - 4.0, h - 5.0], body);
            }
            s.brick([-x + 8.0, -y + 4.0, 70.0], [x - 8.0, y - 12.0, 74.0], OAK);
            s.brick([-x + 8.0, -y + 8.0, 0.0], [x - 8.0, y - 12.0, 70.0], DARK);
            let panels = (w / 64.0).round();
            for k in 0..panels as usize {
                let a = -x + w * (k as f32 + 0.5) / panels;
                s.stand(a, y - 3.0, 14.0, [w / panels - 9.0, 3.0, h - 34.0], panel);
            }
            s.brick([-x, y - 5.0, 0.0], [x, y - 1.0, 9.0], DARK);
            s.brick([-x - 2.0, y - 24.0, h - 5.0], [x + 2.0, y, h], top);
            // A screen, papers and a bell.
            s.stand(-w * 0.2, -4.0, 74.0, [18.0, 12.0, 2.0], IRON);
            s.stand(-w * 0.2, -2.0, 76.0, [3.0, 3.0, 8.0], IRON);
            s.stand(-w * 0.2, 0.0, 82.0, [44.0, 3.0, 26.0], 0x20_24_2c);
            s.stand(w * 0.12, -4.0, 74.0, [22.0, 30.0, 1.5], 0xf0_ea_dc);
            s.turned(w * 0.3, y - 12.0, 7, &[(h, 5.5), (h + 3.0, 5.0), (h + 6.0, 2.0), (h + 8.0, 1.0)], BRASS);
        }
        // Coats on a rail behind a low counter.
        "coats" => {
            s.stand(0.0, 0.0, 0.0, [w, d, 8.0], DARK);
            s.brick([-x, -y, 8.0], [x, -y + 4.0, h], WALNUT);
            for side in [-x + 2.0, x - 2.0] {
                s.stand(side, 0.0, 8.0, [4.0, d, h - 8.0], WALNUT);
            }
            s.stand(0.0, 0.0, h - 5.0, [w, d, 5.0], WALNUT);
            s.rod([-x + 4.0, 0.0, h - 16.0], [x - 4.0, 0.0, h - 16.0], 1.6, BRASS);
            let count = (w / 13.0) as usize;
            for k in 0..count {
                let a = -x + 12.0 + k as f32 * (w - 24.0) / (count - 1) as f32;
                let color = [0x34_3c_50, 0x8c_74_54, 0x5c_30_34, 0x44_4c_44, 0xb0_a0_84, 0x28_28_30][odd(k, 4) % 6];
                let long = h - 60.0 - (odd(k, 5) % 4) as f32 * 9.0;
                s.brick([a - 4.0, -d * 0.32, h - 24.0 - long], [a + 4.0, d * 0.32, h - 24.0], color);
                s.brick([a - 3.0, -d * 0.2, h - 24.0], [a + 3.0, d * 0.2, h - 19.0], color);
            }
        }
        // Ranges back to back: hobs, ovens, pots and a board to cut on.
        "range" => {
            s.stand(0.0, 0.0, 0.0, [w - 6.0, d - 10.0, 10.0], IRON);
            s.stand(0.0, 0.0, 10.0, [w, d, h - 14.0], 0xa4_ac_b0);
            s.stand(0.0, 0.0, h - 4.0, [w + 2.0, d + 2.0, 4.0], 0xc4_cc_cc);
            let parts = (w / 90.0).round();
            for face in [-1.0f32, 1.0] {
                for k in 0..parts as usize {
                    let a = -x + w * (k as f32 + 0.5) / parts;
                    s.stand(a, face * y, 18.0, [w / parts - 10.0, 2.4, h - 42.0], 0x7c_88_8c);
                    s.stand(a, face * (y + 0.8), 26.0, [w / parts - 28.0, 2.6, h - 62.0], 0x24_28_30);
                    s.stand(a, face * (y + 2.4), h - 22.0, [w / parts - 22.0, 2.4, 2.4], 0xd0_d4_d4);
                    for j in 0..4 {
                        s.stand(a + (j as f32 - 1.5) * 12.0, face * (y + 0.6), h - 14.0, [5.0, 3.0, 5.0], if j == 1 { 0xc0_40_30 } else { 0x24_28_30 });
                    }
                }
            }
            for k in 0..3 {
                for b in [-0.24, 0.24] {
                    s.turned(-x + 40.0 + k as f32 * 56.0, b * d, 8, &[(h, 17.0), (h + 1.2, 17.0)], 0x2c_30_38);
                }
            }
            s.turned(-x + 40.0, -0.24 * d, 8, &[(h + 1.2, 15.0), (h + 24.0, 15.0), (h + 26.0, 4.0), (h + 29.0, 4.0)], 0xb4_bc_c0);
            s.turned(-x + 96.0, 0.24 * d, 8, &[(h + 1.2, 12.0), (h + 8.0, 16.0), (h + 8.4, 14.0)], 0x34_38_40);
            s.rod([-x + 96.0, 0.24 * d + 14.0, h + 6.0], [-x + 96.0, 0.24 * d + 40.0, h + 8.0], 1.4, 0x34_38_40);
            s.turned(-x + 152.0, -0.24 * d, 8, &[(h + 1.2, 13.0), (h + 14.0, 13.0), (h + 14.4, 11.0)], 0xb0_60_3c);
            let a = x - 130.0;
            s.stand(a, -14.0, h, [58.0, 34.0, 3.0], OAK);
            for k in 0..5 {
                s.ball([a - 16.0 + k as f32 * 8.0, -14.0 + (k % 2) as f32 * 7.0, h + 6.0], [4.0, 4.0, 3.6], 5, [0xc8_40_30, 0x5c_94_44, 0xd8_90_38][k % 3]);
            }
        }
        "fridge" => {
            s.stand(0.0, 0.0, 0.0, [w - 4.0, d - 6.0, 8.0], IRON);
            s.stand(0.0, 0.0, 8.0, [w, d - 2.0, h - 8.0], 0xb8_c0_c4);
            let doors = (w / 80.0).round().max(1.0);
            for k in 0..doors as usize {
                let a = -x + w * (k as f32 + 0.5) / doors;
                let half = w / doors / 2.0 - 2.0;
                s.brick([a - half, y - 1.0, 12.0], [a + half, y + 1.0, h * 0.36], 0xa0_ac_b0);
                s.brick([a - half, y - 1.0, h * 0.36 + 3.0], [a + half, y + 1.0, h - 4.0], 0xcc_d2_d4);
                let handle = a + if k % 2 == 0 { half - 6.0 } else { 6.0 - half };
                s.stand(handle, y + 3.0, h * 0.42, [2.4, 3.0, 46.0], 0x6c_78_7e);
            }
            s.stand(-w * 0.1, y + 1.2, h * 0.7, [14.0, 0.6, 18.0], 0xe8_dc_a0);
        }
        "freezer" => {
            s.stand(0.0, 0.0, 0.0, [w - 5.0, d - 5.0, 7.0], IRON);
            s.stand(0.0, 0.0, 7.0, [w, d, h - 20.0], 0xc8_d0_d2);
            s.soft(0.0, 0.0, h - 12.0, [w + 2.0, d + 2.0, 12.0], 4.0, 0xe0_e4_e4);
            s.stand(0.0, y + 2.0, h - 9.0, [28.0, 3.0, 4.0], 0x7c_88_8c);
            s.brick([-x + 8.0, y - 0.5, 12.0], [x - 8.0, y + 0.8, h - 30.0], 0xb0_bc_c0);
            s.stand(x - 20.0, y + 1.0, 18.0, [12.0, 1.0, 5.0], 0x40_90_60);
        }
        // A fire of stones from the floor to the ceiling, its hole where the rules' light burns.
        "fireplace" => {
            let stone = [0x8c_80_74, 0x9c_90_82, 0x78_6e_66, 0xa8_9a_88];
            let hole = 85.0;
            for side in [-1.0f32, 1.0] {
                s.brick([side * hole, -y, 0.0], [side * x, y - 2.0, 118.0], stone[0]);
            }
            s.brick([-x, -y, 118.0], [x, y - 2.0, 134.0], stone[0]);
            s.brick([-hole, -y, 0.0], [hole, -y + 20.0, 118.0], 0x20_18_18);
            s.brick([-x + 26.0, -y, 134.0], [x - 26.0, y - 18.0, h], stone[0]);
            let mut stones = |x0: f32, x1: f32, z0: f32, z1: f32, y: f32, salt: usize| {
                let mut z = z0;
                let mut row = 0;
                while z < z1 - 6.0 {
                    let tall = 17.0 + (odd(row, salt) % 3) as f32 * 4.0;
                    let mut a = x0 - (odd(row, salt + 1) % 3) as f32 * 8.0;
                    let mut k = 0;
                    while a < x1 {
                        let wide = 22.0 + (odd(k, row + salt) % 4) as f32 * 7.0;
                        let (p, q) = (a.max(x0), (a + wide - 2.5).min(x1));
                        if q - p > 5.0 {
                            let pick = odd(k + 3, row * 5 + salt);
                            s.brick([p, y - 3.0, z], [q, y + 1.0 + (pick % 3) as f32 * 1.2, (z + tall - 2.5).min(z1)], stone[pick / 8 % 4]);
                        }
                        a += wide;
                        k += 1;
                    }
                    z += tall;
                    row += 1;
                }
            };
            stones(-x, -hole, 0.0, 116.0, y - 2.0, 1);
            stones(hole, x, 0.0, 116.0, y - 2.0, 2);
            stones(-x + 26.0, x - 26.0, 142.0, h, y - 18.0, 3);
            s.soft(0.0, 0.0, 128.0, [w + 14.0, d + 16.0, 12.0], 3.0, WALNUT);
            s.stand(0.0, y + 6.0, 0.0, [w - 30.0, 26.0, 7.0], stone[2]);
            // Logs in it, and an iron basket.
            for (a, z, turn) in [(-22.0, 14.0, 0.1f32), (18.0, 14.0, -0.14), (0.0, 26.0, 0.06)] {
                s.put([a, y - 22.0, z], turn, |s| s.bar([-32.0, 0.0, 0.0], [32.0, 0.0, 0.0], 6, (7.0, 7.0), 0x5c_3c_28));
            }
            for k in 0..6 {
                s.stand(-50.0 + k as f32 * 20.0, y - 6.0, 0.0, [2.0, 2.0, 24.0], 0x20_20_24);
            }
        }
        // A column with flutes, a foot and a head.
        "column" => {
            let stone = [0xd8_d2_c4, 0xc4_bc_ac];
            s.stand(0.0, 0.0, 0.0, [w, d, 14.0], stone[1]);
            s.turned(0.0, 0.0, 12, &[(14.0, x * 0.94), (20.0, x * 0.98), (26.0, x * 0.8)], stone[0]);
            // Every other face lies in, so that light finds edges.
            let r = x * 0.72;
            let count = 20;
            let ring = |z: f32, share: f32| -> Vec<engine::Vec3> {
                (0..count)
                    .map(|k| {
                        let (sin, cos) = engine::trig::sin_cos(k as f32 / count as f32 * std::f32::consts::TAU);
                        let r = r * share * if k % 2 == 0 { 1.0 } else { 0.9 };
                        engine::vec3(cos * r, sin * r, z)
                    })
                    .collect()
            };
            s.rings(&[ring(26.0, 1.0), ring(h * 0.4, 1.0), ring(h - 40.0, 0.88)], stone[0]);
            s.turned(0.0, 0.0, 12, &[(h - 42.0, x * 0.66), (h - 38.0, x * 0.7), (h - 34.0, x * 0.66)], stone[1]);
            s.turned(0.0, 0.0, 12, &[(h - 34.0, x * 0.64), (h - 18.0, x * 0.92)], stone[0]);
            for k in 0..8 {
                let (sin, cos) = engine::trig::sin_cos((k as f32 + 0.5) * 0.785);
                s.ball([cos * x * 0.78, sin * x * 0.78, h - 24.0], [7.0, 7.0, 8.0], 5, 0xc8_a0_58);
            }
            s.stand(0.0, 0.0, h - 18.0, [w, d, 18.0], stone[1]);
        }
        // A log that holds the roof, with its bark off, and braces.
        "post" => {
            s.turned(0.0, 0.0, 8, &[(0.0, x + 3.0), (26.0, x + 3.0), (30.0, x - 2.0), (h * 0.5, x - 3.0), (h, x - 1.0)], 0x9c_68_40);
            s.turned(0.0, 0.0, 8, &[(0.0, x + 6.0), (18.0, x + 5.0)], 0x7c_7c_80);
            for (a, b) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                s.bar([a * 14.0, b * 14.0, h - 62.0], [a * 58.0, b * 58.0, h - 8.0], 4, (7.0, 7.0), 0x7c_50_31);
            }
            s.turned(0.0, 0.0, 8, &[(h - 74.0, x + 1.0), (h - 66.0, x + 1.0)], 0x3c_3c_40);
        }
        // Two shelves of metal with a glass in front: cakes and rolls.
        "belt" => {
            s.stand(0.0, 0.0, h - 14.0, [w, d, 8.0], 0x50_5c_66);
            s.stand(0.0, 0.0, h - 6.0, [w - 4.0, d - 14.0, 6.0], 0x26_28_2e);
            for k in 0..(w / 24.0) as usize {
                s.stand(-x + 14.0 + k as f32 * 24.0, 0.0, h - 0.6, [1.4, d - 16.0, 1.2], 0x40_44_4c);
            }
            for side in [-1.0, 1.0] {
                s.stand(0.0, side * (y - 4.0), h - 6.0, [w, 6.0, 9.0], 0xd0_a0_34);
                for a in [-x + 14.0, 0.0, x - 14.0] {
                    s.stand(a, side * (y - 12.0), 0.0, [8.0, 8.0, h - 14.0], 0x50_5c_66);
                }
            }
            suitcase(s, [-w * 0.27, 0.0, h], 0.2, [62.0, 40.0, 24.0], 0x8c_40_34);
            suitcase(s, [w * 0.24, 2.0, h], -0.3, [54.0, 38.0, 20.0], 0x34_5c_70);
        }
        // Bags heaped up, as large as the box they stand for.
        "luggage" => {
            let mut z = 0.0;
            let mut row = 0;
            while z < h - 12.0 {
                let tall = (h / (h / 32.0).round()).min(h - z);
                let across = (w / 62.0).round().max(1.0) as usize;
                let down = (d / 44.0).round().max(1.0) as usize;
                for j in 0..down {
                    for k in 0..across {
                        let pick = odd(k + j * 7, row * 5 + paint);
                        let color = [0x8c_40_34, 0x34_5c_70, 0x6c_4c_34, 0x50_6c_50, 0xb8_8c_50, 0x44_40_50][pick % 6];
                        let size = [w / across as f32 - 2.0, d / down as f32 - 2.0, tall - 1.0];
                        suitcase(s, [-x + w * (k as f32 + 0.5) / across as f32, -y + d * (j as f32 + 0.5) / down as f32, z], 0.0, size, color);
                    }
                }
                z += tall;
                row += 1;
            }
        }
        // Seats in a row, each its own shell, on one beam.
        "seats" => {
            let count = (w / 56.0).round();
            let color = [0xd8_78_38, 0x3c_74_7c][paint % 2];
            s.stand(0.0, 2.0, 30.0, [w - 6.0, 7.0, 6.0], IRON);
            for a in [-x + 30.0, x - 30.0] {
                s.stand(a, 2.0, 0.0, [5.0, d - 12.0, 4.0], IRON);
                s.stand(a, 2.0, 4.0, [5.0, 8.0, 27.0], IRON);
            }
            for k in 0..count as usize {
                let a = -x + w * (k as f32 + 0.5) / count;
                let wide = w / count - 5.0;
                s.soft(a, 5.0, 37.0, [wide, d - 20.0, 8.0], 2.0, color);
                s.lay([a, -y + 13.0, 42.0], engine::Turn3::about(engine::vec3(1.0, 0.0, 0.0), 0.14), |s| {
                    s.soft(0.0, 0.0, 0.0, [wide, 6.0, h - 43.0], 2.0, color);
                });
            }
            for k in 0..=count as usize {
                let a = (-x + w * k as f32 / count).clamp(-x + 2.0, x - 2.0);
                s.stand(a, 6.0, 58.0, [3.4, d - 26.0, 3.0], IRON);
                s.stand(a, 6.0, 36.0, [2.6, 4.0, 22.0], IRON);
            }
        }
        "vending" => {
            let color = [0xc0_44_34, 0x34_70_88][paint % 2];
            s.stand(0.0, 0.0, 0.0, [w - 4.0, d - 4.0, 8.0], 0x24_28_30);
            s.stand(0.0, 0.0, 8.0, [w, d - 2.0, h - 8.0], color);
            s.glow(|s| s.brick([-x + 6.0, y - 1.0, 62.0], [x - 26.0, y + 0.4, h - 26.0], 0xe8_ec_e0));
            for row in 0..4 {
                let z = 66.0 + row as f32 * (h - 96.0) / 4.0;
                s.brick([-x + 6.0, y - 0.6, z - 3.0], [x - 26.0, y + 1.2, z - 1.0], 0x50_5c_66);
                for k in 0..4 {
                    let a = -x + 11.0 + k as f32 * (w - 40.0) / 4.0;
                    s.brick([a, y - 0.4, z - 1.0], [a + 7.0, y + 1.2, z + 13.0], [0xc8_40_30, 0x3c_84_54, 0xd8_a0_38, 0x34_60_90, 0xa8_50_80][odd(k, row) % 5]);
                }
            }
            s.glow(|s| s.brick([-x + 4.0, y - 1.0, h - 21.0], [x - 4.0, y + 0.6, h - 5.0], 0xff_e0_98));
            s.brick([x - 20.0, y - 1.0, 74.0], [x - 7.0, y + 1.0, 112.0], 0x24_28_30);
            s.brick([-x + 8.0, y - 1.0, 18.0], [x - 26.0, y + 0.8, 38.0], 0x24_28_30);
        }
        "ticket_machine" => {
            s.stand(0.0, 0.0, 0.0, [w - 6.0, d - 8.0, h * 0.6], 0x34_4c_5c);
            s.stand(0.0, -4.0, h * 0.6, [w - 6.0, d - 16.0, h * 0.4], 0xd8_78_38);
            for k in 0..2 {
                let a = (k as f32 - 0.5) * w * 0.46;
                s.stand(a, y - 5.0, 20.0, [w * 0.36, 3.0, h * 0.34], 0x28_3a_48);
                s.lay([a, y - 10.0, h * 0.6], engine::Turn3::about(engine::vec3(1.0, 0.0, 0.0), 0.4), |s| {
                    s.stand(0.0, 0.0, 0.0, [w * 0.38, 3.0, h * 0.3], 0x24_28_30);
                    s.glow(|s| s.stand(0.0, 1.0, 4.0, [w * 0.3, 2.4, h * 0.2], 0x90_d8_e0));
                });
                s.stand(a, y - 3.0, h * 0.5, [w * 0.2, 3.0, 4.0], 0xe0_dc_cc);
            }
        }
        // Radios one over another, with dials that glow.
        "radio" => {
            s.stand(0.0, 0.0, 0.0, [w, d - 2.0, h], 0x4c_58_60);
            let rows = (h / 36.0).round();
            for row in 0..rows as usize {
                let z = 6.0 + row as f32 * (h - 8.0) / rows;
                let tall = (h - 8.0) / rows - 4.0;
                s.brick([-x + 5.0, y - 2.0, z], [x - 5.0, y + 0.4, z + tall], 0x2c_34_3c);
                s.glow(|s| s.brick([-x + 10.0, y, z + tall * 0.5], [-x + w * 0.45, y + 1.0, z + tall * 0.85], [0xf0_c0_58, 0x80_e0_90, 0x90_d0_f0][row % 3]));
                for k in 0..3 {
                    s.stand(w * (0.06 + 0.12 * k as f32), y + 1.0, z + tall * 0.2, [6.0, 3.0, 6.0], 0xb0_b8_b8);
                }
                for k in 0..5 {
                    s.stand(w * (0.04 + 0.08 * k as f32), y + 0.6, z + tall * 0.66, [2.4, 1.6, 2.4], [0xc8_40_30, 0x50_c0_60][k % 2]);
                }
            }
        }
        _ => return false,
    }
    true
}

pub fn suitcase(s: &mut Shape, at: [f32; 3], turn: f32, [w, d, h]: [f32; 3], color: u32) {
    s.put(at, turn, |s| {
        s.soft(0.0, 0.0, 0.0, [w, d, h], 2.5, color);
        for side in [-1.0, 1.0] {
            s.brick([side * w * 0.3 - 2.0, -d / 2.0 - 0.5, 0.0], [side * w * 0.3 + 2.0, d / 2.0 + 0.5, h + 0.4], 0x3c_28_20);
        }
        s.stand(0.0, d / 2.0 + 1.4, h * 0.44, [14.0, 2.8, 3.0], 0x3c_28_20);
    });
}
