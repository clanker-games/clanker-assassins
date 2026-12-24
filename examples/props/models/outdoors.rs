//! What stands in streets, gardens, yards and snow, and on the outsides of houses.

use engine::prelude::*;

use assassins::town::{UPPER_HALDEN, UPPER_PIER};

use super::furniture::{odd, suitcase};
use super::shape::Shape;

const IRON: u32 = 0x30_34_3c;
const STONE: u32 = 0xa4_98_88;
const LEAF: [u32; 3] = [0x3c_70_3c, 0x4c_88_48, 0x2c_54_34];
const BRASS: u32 = 0xc0_94_40;

/// Snow by day, and under the moon, which is a paint of a hundred and more.
fn snow(paint: usize) -> [u32; 2] {
    if paint < 100 { [0xe4_ea_f4, 0xcc_d6_e6] } else { [0x5c_72_a4, 0x4c_62_92] }
}

/// A round wheel across x, `r` high.
fn tire(s: &mut Shape, x: f32, y: f32, r: f32, wide: f32) {
    s.bar([x, y - wide / 2.0, r], [x, y + wide / 2.0, r], 10, (r, r), 0x1c_1c_20);
    let out = if y > 0.0 { 1.0 } else { -1.0 };
    s.bar([x, y, r], [x, y + out * (wide / 2.0 + 0.8), r], 8, (r * 0.56, r * 0.5), 0xb0_b8_bc);
}

pub fn make(s: &mut Shape, kind: &str, paint: usize, [w, d, h]: [f32; 3]) -> bool {
    let (x, y) = (w / 2.0, d / 2.0);
    match kind {
        // A car whose nose points to +x: 146 up, on wheels 66 high. Paint 5 is a taxi.
        "car" | "snowy_car" => {
            let day = paint % 100;
            let (color, dark) = [(0x3c_64_94, 0x2c_4c_74), (0x9c_38_34, 0x74_28_28), (0x50_74_60, 0x3a_58_48), (0xc8_bc_a0, 0xa0_94_7c), (0x34_38_44, 0x24_28_31), (0xd8_a4_34, 0xa8_7c_28)][day % 6];
            let side = y - 5.0;
            // Its body from the side: hood, screen, roof and boot.
            let low = [(-x, 34.0), (-x + 6.0, 30.0), (x - 6.0, 30.0), (x, 38.0), (x - 3.0, 66.0), (x - 14.0, 76.0), (x * 0.42, 88.0), (-x * 0.62, 90.0), (-x + 4.0, 86.0), (-x, 70.0)];
            let ring = |y: f32, off: f32| -> Vec<Vec3> { low.iter().map(|&(a, z)| vec3(a * (1.0 - off * 0.01), y, z)).collect() };
            s.rings(&[ring(-side, 1.0), ring(-side + 6.0, 0.0), ring(side - 6.0, 0.0), ring(side, 1.0)], color);
            let cabin = |y: f32, up: f32| -> Vec<Vec3> {
                [(-x * 0.7, 88.0), (x * 0.44, 86.0), (x * 0.16, h - up), (-x * 0.5, h - up)].map(|(a, z)| vec3(a, y, z)).to_vec()
            };
            s.rings(&[cabin(-side + 5.0, 4.0), cabin(-side + 14.0, 0.0), cabin(side - 14.0, 0.0), cabin(side - 5.0, 4.0)], color);
            // Glass, a little out of it.
            let glass = 0x24_34_44;
            for face in [-1.0f32, 1.0] {
                let at = |a: f32, z: f32| vec3(a, face * (side - 4.4 - (z - 88.0) * 0.02), z);
                s.face(&[at(x * 0.34, 92.0), at(x * 0.13, h - 9.0), at(-x * 0.1, h - 9.0), at(-x * 0.1, 92.0)], glass);
                s.face(&[at(-x * 0.14, 92.0), at(-x * 0.14, h - 9.0), at(-x * 0.46, h - 9.0), at(-x * 0.6, 92.0)], glass);
                s.brick([-x * 0.13, face * side, 46.0], [-x * 0.12, face * (side + 0.6), 88.0], dark);
                s.brick([-x * 0.3, face * side, 74.0], [-x * 0.2, face * (side + 1.6), 77.0], 0xc4_c8_c8);
                s.brick([x * 0.08, face * side, 74.0], [x * 0.18, face * (side + 1.6), 77.0], 0xc4_c8_c8);
                s.brick([x * 0.36, face * (side + 0.0), 90.0], [x * 0.42, face * (side + 13.0), 100.0], dark);
                s.brick([-x * 0.5, face * (side - 1.0), 30.0], [x * 0.5, face * (side + 1.0), 40.0], dark);
            }
            let screen = |from: (f32, f32), to: (f32, f32), out: f32| {
                [(-side + 12.0, from), (side - 12.0, from), (side - 18.0, to), (-side + 18.0, to)].map(|(y, (a, z))| vec3(a + out, y, z + 0.4))
            };
            s.face(&screen((x * 0.41, 90.0), (x * 0.18, h - 6.0), 1.6), glass);
            s.face(&screen((-x * 0.68, 92.0), (-x * 0.52, h - 6.0), -1.6), glass);
            // Bumpers, lamps, plates and a grille.
            for (end, lamp) in [(1.0f32, 0xff_f0_c8), (-1.0, 0xd8_38_30)] {
                s.brick([end * (x - 4.0), -side + 2.0, 34.0], [end * (x + 3.0), side - 2.0, 46.0], 0xb0_b8_bc);
                s.brick([end * (x + 2.0), -24.0, 36.0], [end * (x + 4.0), 24.0, 46.0], 0xf0_ea_d8);
                for face in [-1.0f32, 1.0] {
                    let (a, b) = (face * (side - 8.0), face * (side - 34.0));
                    s.glow(|s| s.brick([end * (x - 6.0), a, 56.0], [end * (x + 0.6), b, 68.0], lamp));
                }
            }
            s.brick([x - 4.0, -side + 40.0, 54.0], [x + 0.4, side - 40.0, 66.0], IRON);
            for a in [80.0 - x, x - 90.0] {
                for face in [-1.0f32, 1.0] {
                    tire(s, a, face * (y - 14.0), 33.0, 22.0);
                    s.bar([a, face * (side - 6.0), 34.0], [a, face * (side + 0.5), 34.0], 8, (42.0, 42.0), dark);
                    tire(s, a, face * (y - 12.0), 33.0, 24.0);
                }
            }
            if day % 6 == 5 {
                s.glow(|s| s.stand(-x * 0.16, 0.0, h, [18.0, 40.0, 12.0], 0xff_e8_a0));
            }
            if kind == "snowy_car" {
                let [white, _] = snow(paint);
                s.soft(-x * 0.17, 0.0, h - 1.0, [w * 0.34, d - 40.0, 12.0], 5.0, white);
                s.soft(x * 0.68, 0.0, 78.0, [w * 0.24, d - 26.0, 11.0], 4.0, white);
                s.soft(-x * 0.84, 0.0, 88.0, [w * 0.13, d - 26.0, 9.0], 4.0, white);
            }
        }
        // A van by itself, its nose to the south, over both of the boxes the rules have.
        "van" => {
            let (color, dark) = (0xe0_d8_c4, 0x9c_40_38);
            let (back, front) = (-y, y);
            // The load's box, and the cab before it.
            s.brick([-x + 4.0, back, 40.0], [x - 4.0, front - 134.0, h], color);
            s.brick([-x + 5.0, back + 2.0, h], [x - 5.0, front - 138.0, h + 3.0], 0xb8_b0_9c);
            let ring = |a: f32| -> Vec<Vec3> {
                [(front - 134.0, 40.0), (front - 4.0, 40.0), (front, 60.0), (front - 6.0, 102.0), (front - 62.0, 122.0), (front - 100.0, 196.0), (front - 134.0, 200.0)]
                    .map(|(b, z)| vec3(a, b, z)).to_vec()
            };
            s.rings(&[ring(-x + 8.0), ring(x - 8.0)], color);
            s.brick([-x + 3.4, back + 10.0, 96.0], [x - 3.4, front - 140.0, 120.0], dark);
            s.brick([-x + 6.0, back - 1.0, 44.0], [-1.0, back + 1.0, h - 8.0], 0xcc_c4_b0);
            s.brick([1.0, back - 1.0, 44.0], [x - 6.0, back + 1.0, h - 8.0], 0xcc_c4_b0);
            for side in [-1.0f32, 1.0] {
                s.stand(side * 8.0, back - 2.0, 116.0, [3.0, 3.0, 22.0], IRON);
                s.glow(|s| s.stand(side * (x - 14.0), back - 0.6, 56.0, [10.0, 2.0, 24.0], 0xd8_38_30));
                s.glow(|s| s.stand(side * (x - 26.0), front - 2.0, 68.0, [28.0, 5.0, 16.0], 0xff_f0_c8));
                let at = |b: f32, z: f32| vec3(side * (x - 7.4), b, z);
                s.face(&[at(front - 72.0, 122.0), at(front - 102.0, 184.0), at(front - 128.0, 186.0), at(front - 128.0, 122.0)], 0x24_34_44);
                s.brick([side * (x - 7.0), front - 72.0, 126.0], [side * (x + 6.0), front - 66.0, 146.0], IRON);
                for b in [back + 62.0, front - 48.0] {
                    s.put([side * (x - 14.0), b, 0.0], std::f32::consts::FRAC_PI_2, |s| tire(s, 0.0, -side * 3.0, 36.0, 24.0));
                }
            }
            s.face(&[vec3(-x + 14.0, front - 64.0, 125.0), vec3(x - 14.0, front - 64.0, 125.0), vec3(x - 18.0, front - 97.0, 190.0), vec3(-x + 18.0, front - 97.0, 190.0)], 0x24_34_44);
            s.brick([-x + 6.0, front - 6.0, 34.0], [x - 6.0, front + 5.0, 52.0], 0x5c_60_63);
            s.brick([-40.0, front - 6.0, 66.0], [40.0, front + 0.6, 84.0], IRON);
        }
        "dumpster" => {
            let (color, dark) = [(0x3c_64_50, 0x2c_4c_3c), (0x3c_5c_7c, 0x2c_44_60)][paint % 2];
            let ring = |z: f32, a: f32, b: f32| [(-a, -b), (a, -b), (a, b), (-a, b)].map(|(p, q)| vec3(p, q, z)).to_vec();
            s.rings(&[ring(14.0, x - 8.0, y - 10.0), ring(h - 26.0, x - 2.0, y - 2.0)], color);
            for k in 0..5 {
                let a = -x + w * (k as f32 + 0.5) / 5.0;
                s.bar([a * 0.95, y - 9.0, 18.0], [a, y - 1.0, h - 28.0], 4, (3.4, 3.4), dark);
            }
            s.stand(0.0, 0.0, h - 28.0, [w, d, 6.0], dark);
            // Two lids, one of them not quite shut.
            for (side, lift) in [(-1.0f32, 0.03f32), (1.0, 0.16)] {
                s.lay([side * x * 0.5, -y + 2.0, h - 22.0], Turn3::about(vec3(1.0, 0.0, 0.0), lift), |s| {
                    s.brick([-x * 0.48, 0.0, 0.0], [x * 0.48, d - 2.0, 5.0], 0x28_2c_30);
                });
            }
            for a in [-x + 16.0, x - 16.0] {
                for b in [-y + 16.0, y - 16.0] {
                    s.ball([a, b, 7.0], [7.0, 4.0, 7.0], 6, 0x1c_1c_20);
                }
            }
            s.stand(-x * 0.3, y - 3.0, h * 0.46, [30.0, 3.0, 20.0], 0xe0_dc_cc);
            s.stand(x * 0.56, y * 0.4, h - 18.0, [30.0, 26.0, 14.0], 0x2c_2c_34);
        }
        // A skip of rubble and old frames.
        "skip" => {
            let color = [0xc8_94_34, 0x9c_4c_38][paint % 2];
            let ring = |z: f32, a: f32, b: f32| [(-a, -b), (a, -b), (a, b), (-a, b)].map(|(p, q)| vec3(p, q, z)).to_vec();
            s.rings(&[ring(4.0, x * 0.72, y - 8.0), ring(h * 0.45, x - 4.0, y - 4.0), ring(h - 14.0, x - 2.0, y - 2.0)], color);
            s.stand(0.0, 0.0, h - 16.0, [w, d, 7.0], 0x5c_4c_3c);
            for side in [-1.0f32, 1.0] {
                s.stand(side * x * 0.62, y - 2.0, 24.0, [7.0, 5.0, h - 44.0], 0x5c_4c_3c);
                s.stand(side * x * 0.62, 2.0 - y, 24.0, [7.0, 5.0, h - 44.0], 0x5c_4c_3c);
            }
            for k in 0..9 {
                let pick = odd(k, paint + 4);
                let (a, b) = ((pick % 20) as f32 / 20.0 * w * 0.7 - w * 0.33, (pick / 32 % 20) as f32 / 20.0 * d * 0.6 - d * 0.28);
                let r = 14.0 + (pick / 1024 % 5) as f32 * 3.0;
                s.ball([a, b, h - 14.0], [r, r * 0.9, r * 0.6], 5, [0x8c_80_74, 0xa8_9c_8c, 0x9c_60_4c][k % 3]);
            }
            s.lay([-w * 0.1, 0.0, h - 16.0], Turn3::about(vec3(0.3, 1.0, 0.2), 0.5), |s| s.stand(0.0, 0.0, 0.0, [8.0, 60.0, 5.0], 0xb0_80_4c));
            s.lay([w * 0.2, 6.0, h - 14.0], Turn3::about(vec3(1.0, 0.2, 0.1), 0.4), |s| s.stand(0.0, 0.0, 0.0, [5.0, 74.0, 9.0], 0x8c_5c_38));
        }
        // Cut to a wall of leaves, not quite straight.
        "hedge" => {
            let count = (w / 44.0).round().max(1.0) as usize;
            s.brick([-x + 4.0, -y + 5.0, 0.0], [x - 4.0, y - 5.0, h * 0.2], 0x4c_3a_2c);
            for k in 0..count {
                let a = -x + w * (k as f32 + 0.5) / count as f32;
                let pick = odd(k, paint + w as usize);
                let half = w / count as f32 / 2.0;
                let top = h - (pick % 4) as f32 * 2.0;
                let ring = |z: f32, a0: f32, b: f32| [(-a0, -b * 0.7), (-a0 * 0.7, -b), (a0 * 0.7, -b), (a0, -b * 0.7), (a0, b * 0.7), (a0 * 0.7, b), (-a0 * 0.7, b), (-a0, b * 0.7)].map(|(p, q)| vec3(a + p, q, z)).to_vec();
                let bulge = 1.0 + (pick / 8 % 3) as f32 * 0.02;
                s.rings(&[ring(h * 0.08, half * 0.98, y * 0.84), ring(h * 0.4, half * 1.06, y * bulge), ring(top - 14.0, half * 1.04, y * 0.98), ring(top, half * 0.8, y * 0.7)], LEAF[pick / 32 % 2]);
                // Tufts, and here and there a flower.
                for j in 0..8 {
                    let more = odd(k * 9 + j, paint + 3);
                    let (p, q) = ((more % 20) as f32 / 10.0 - 1.0, if j % 2 == 0 { 1.0 } else { -1.0 });
                    let (c, z) = (a + p * half * 0.8, h * (0.2 + (more / 32 % 6) as f32 * 0.11));
                    let (out, r) = (q * y, 7.0 + (more / 256 % 3) as f32 * 2.0);
                    s.face(&[vec3(c - r, out * 0.97, z), vec3(c, out * 1.1, z - r * 0.5), vec3(c + r, out * 0.97, z), vec3(c, out * 1.0, z + r)], LEAF[more / 1024 % 3]);
                }
                s.ball([a, (pick / 64 % 9) as f32 - 4.0, top - 3.0], [half * 0.6, y * 0.6, 7.0], 6, LEAF[1]);
            }
        }
        // Snow shovelled into a heap.
        "drift" => {
            let [white, shade] = snow(paint);
            let k = paint % 3;
            let ring = |z: f32, a: f32, b: f32, off: f32| -> Vec<Vec3> {
                (0..8)
                    .map(|j| {
                        let (sin, cos) = trig::sin_cos((j as f32 + 0.5) / 8.0 * std::f32::consts::TAU);
                        let more = 1.0 + (odd(j, k + 1) % 5) as f32 * 0.03;
                        // Fuller than round, so that it fills its box.
                        let full = |v: f32| v.signum() * v.abs().min(0.80) * 1.25;
                        vec3(full(cos) * a * more.min(1.06) + off, full(sin) * b * more.min(1.06), z)
                    })
                    .collect()
            };
            s.rings(&[ring(0.0, x, y, 0.0), ring(h * 0.34, x * 0.97, y * 0.97, 0.0)], shade);
            s.rings(&[ring(h * 0.34, x * 0.97, y * 0.97, 0.0), ring(h * 0.72, x * 0.84, y * 0.84, w * 0.03), ring(h, x * 0.44, y * 0.44, w * 0.05)], white);
        }
        // Boards and wire round what rots.
        "compost" => {
            for a in [-x + 4.0, x - 4.0] {
                for b in [-y + 4.0, y - 4.0] {
                    s.stand(a, b, 0.0, [8.0, 8.0, h], 0x6c_4a_30);
                }
            }
            for k in 0..6 {
                let z = 6.0 + k as f32 * (h - 14.0) / 6.0;
                let color = [0x8c_64_40, 0x7c_58_38][k % 2];
                for side in [-1.0, 1.0] {
                    s.stand(0.0, side * (y - 2.0), z, [w, 3.0, (h - 14.0) / 6.0 - 4.0], color);
                    s.stand(side * (x - 2.0), 0.0, z, [3.0, d, (h - 14.0) / 6.0 - 4.0], color);
                }
            }
            s.brick([-x + 6.0, -y + 6.0, 0.0], [x - 6.0, y - 6.0, h * 0.74], 0x4c_3a_2c);
            for k in 0..8 {
                let pick = odd(k, 12);
                s.ball([(pick % 9) as f32 / 9.0 * w * 0.6 - w * 0.27, (pick / 16 % 9) as f32 / 9.0 * d * 0.6 - d * 0.27, h * 0.76], [11.0, 11.0, 7.0], 5, [0x5c_74_3c, 0x7c_5c_34, 0x4c_60_34, 0xa0_70_38][k % 4]);
            }
        }
        // Stone blocks before a house, against cars: with a ball on each, or flowers in it.
        "block" => {
            s.stand(0.0, 0.0, 0.0, [w, d, h * 0.2], 0x8c_80_70);
            s.stand(0.0, 0.0, h * 0.2, [w - 10.0, d - 10.0, h * 0.56], STONE);
            s.stand(0.0, 0.0, h * 0.76, [w - 3.0, d - 3.0, h * 0.12], 0xb8_ac_98);
            s.ball([0.0, 0.0, h * 1.06], [x * 0.62, y * 0.62, x * 0.62], 8, 0xb8_ac_98);
        }
        // A tub of stone by a door, with a cone of green over what the rules have.
        "urn" => {
            let foot = h * 0.55;
            s.stand(0.0, 0.0, 0.0, [w, d, 10.0], 0x8c_80_70);
            let ring = |z: f32, a: f32| [(-a, -a), (a, -a), (a, a), (-a, a)].map(|(p, q)| vec3(p, q, z)).to_vec();
            s.rings(&[ring(10.0, x * 0.72), ring(foot - 12.0, x * 0.94), ring(foot, x)], 0xc0_b0_94);
            s.stand(0.0, 0.0, foot, [w * 0.84, d * 0.84, 3.0], 0x4c_3a_2c);
            s.stand(0.0, y * 0.9, foot * 0.4, [w * 0.44, 4.0, foot * 0.3], 0xd0_c4_a8);
            for k in 0..8 {
                let (sin, cos) = trig::sin_cos(k as f32 * 0.785);
                s.ball([cos * x * 0.7, sin * y * 0.7, foot + 7.0], [10.0, 10.0, 8.0], 5, [0xd8_60_50, 0xf0_d0_90, LEAF[1]][k % 3]);
            }
            s.turned(0.0, 0.0, 5, &[(foot, 4.0), (h - 20.0, 3.4)], 0x5c_40_2c);
            for (k, (z, r)) in [(h - 48.0, x * 0.88), (h - 8.0, x * 0.44)].into_iter().enumerate() {
                s.ball([0.0, 0.0, z + 16.0], [r, r, r * 0.86], 8, LEAF[k % 2]);
            }
        }
        "generator" => {
            s.stand(0.0, 0.0, 0.0, [w - 10.0, d - 10.0, 10.0], IRON);
            s.soft(0.0, 0.0, 10.0, [w, d, h - 10.0], 5.0, 0x4c_74_6c);
            for k in 0..6 {
                s.stand(-w * 0.16, y - 1.0, 34.0 + k as f32 * 9.0, [w * 0.5, 3.0, 5.0], 0x2c_44_44);
            }
            s.stand(w * 0.3, y, h * 0.5, [w * 0.24, 3.0, h * 0.3], 0xc8_c4_b0);
            s.glow(|s| s.stand(w * 0.26, y + 1.6, h * 0.72, [4.0, 1.4, 4.0], 0x60_e0_80));
            s.pole(-w * 0.3, -d * 0.2, h, h + 24.0, 5.0, 0x5c_60_63);
        }
        "pallets" => {
            let count = (h / 14.0).round().max(1.0) as usize;
            for k in 0..count {
                let z = k as f32 * 14.0;
                s.put([0.0, 0.0, z], (odd(k, paint) % 5) as f32 * 0.03 - 0.06, |s| {
                    for b in [-y + 6.0, 0.0, y - 6.0] {
                        s.stand(0.0, b, 0.0, [w - 4.0, 9.0, 9.0], 0x8c_64_3c);
                    }
                    for j in 0..5 {
                        s.stand(-x + w * (j as f32 + 0.5) / 5.0, 0.0, 9.0, [w / 5.0 - 5.0, d - 2.0, 3.0], [0xb0_84_50, 0xa0_76_48][j % 2]);
                    }
                });
            }
        }
        // A pallet stood on its end against a wall.
        "pallet_up" => {
            s.lay([0.0, y - 2.0, 0.0], Turn3::about(vec3(1.0, 0.0, 0.0), 0.12), |s| {
                for a in [-x + 6.0, 0.0, x - 6.0] {
                    s.brick([a - 5.0, -10.0, 0.0], [a + 5.0, -3.0, h], 0x8c_64_3c);
                }
                for k in 0..6 {
                    let z = h * k as f32 / 6.0;
                    s.brick([-x, -3.0, z + 2.0], [x, 0.0, z + h / 6.0 - 4.0], [0xb0_84_50, 0xa0_76_48][k % 2]);
                }
            });
        }
        // Bags of what is thrown out.
        "sacks" => {
            for (k, (a, b, r)) in [(-0.26, 0.0, 0.3), (0.22, 0.1, 0.32), (0.0, -0.18, 0.28)].into_iter().enumerate() {
                let r = r * w.min(d * 1.6);
                s.ball([a * w, b * d, r * 0.7], [r, r * 0.8, r * 0.78], 7, [0x24_28_30, 0x34_3a_44, 0x2c_2c_38][k]);
                s.turned(a * w, b * d, 5, &[(r * 1.3, 3.0), (r * 1.5, 6.0)], 0x34_3a_44);
            }
        }
        // On outer walls.
        "downpipe" => {
            s.pole(0.0, 0.0, 6.0, h, x, 0x4c_54_58);
            for k in 0..4 {
                let z = 20.0 + k as f32 * (h - 40.0) / 3.0;
                s.brick([-x - 2.0, -y, z], [x + 2.0, y * 0.4, z + 5.0], IRON);
            }
            s.bar([0.0, 0.0, 10.0], [0.0, y + 8.0, 2.0], 6, (x, x), 0x4c_54_58);
        }
        "vent_box" => {
            s.stand(0.0, 0.0, 0.0, [w, d, h], 0xb0_b4_b0);
            s.lay([0.0, y, h / 2.0], Turn3::about(vec3(1.0, 0.0, 0.0), -std::f32::consts::FRAC_PI_2), |s| {
                s.turned(0.0, 0.0, 10, &[(0.0, h * 0.4), (1.0, h * 0.4)], 0x34_3c_44);
                for k in 0..4 {
                    s.put([0.0, 0.0, 1.0], k as f32 * 0.785, |s| s.stand(0.0, 0.0, 0.0, [h * 0.76, 2.4, 1.2], 0x80_88_88));
                }
            });
            for side in [-x + 8.0, x - 8.0] {
                s.stand(side, 0.0, -6.0, [4.0, d + 4.0, 6.0], IRON);
            }
        }
        "wall_lamp" => {
            s.stand(0.0, -y + 2.0, 0.0, [w * 0.6, 4.0, h * 0.8], IRON);
            s.bar([0.0, -y + 2.0, h * 0.8], [0.0, 0.0, h * 0.9], 4, (1.8, 1.8), IRON);
            s.turned(0.0, 0.0, 6, &[(h * 0.8, x), (h, x * 0.2)], IRON);
            s.glow(|s| s.turned(0.0, 0.0, 6, &[(h * 0.3, x * 0.5), (h * 0.8, x * 0.8)], 0xff_d8_90));
            s.turned(0.0, 0.0, 6, &[(h * 0.24, x * 0.3), (h * 0.3, x * 0.6)], IRON);
        }
        // A long cloth down a front, for what is shown inside.
        "banner" => {
            let (cloth, ink) = [(0x9c_30_34, 0xf0_d8_a8), (0x24_4c_60, 0xf0_e4_cc), (0xd8_a0_40, 0x34_28_30)][paint % 3];
            s.rod([-x - 4.0, 0.0, h - 2.0], [x + 4.0, 0.0, h - 2.0], 1.8, BRASS);
            s.brick([-x, -1.0, 10.0], [x, 1.0, h - 2.0], cloth);
            s.face(&[vec3(-x, 0.0, 10.0), vec3(0.0, 0.0, 10.0), vec3(-x, 0.0, 0.0)], cloth);
            s.face(&[vec3(x, 0.0, 10.0), vec3(0.0, 0.0, 10.0), vec3(x, 0.0, 0.0)], cloth);
            let at = |a: f32, z: f32| vec3(a * w, 1.4, z * h);
            let round = |a: f32, z: f32, r: f32| -> Vec<Vec3> {
                (0..8).map(|k| { let (sin, cos) = trig::sin_cos(k as f32 * 0.785); vec3(a * w + cos * r, 1.5, z * h + sin * r) }).collect()
            };
            match paint % 3 {
                0 => s.face(&round(0.0, 0.66, w * 0.32), ink),
                1 => s.face(&[at(-0.34, 0.5), at(0.34, 0.5), at(0.0, 0.84)], ink),
                _ => s.face(&[at(-0.3, 0.52), at(0.3, 0.52), at(0.3, 0.8), at(-0.3, 0.8)], ink),
            }
            for k in 0..3 {
                s.face(&[at(-0.34, 0.34 - k as f32 * 0.07), at(0.34 - k as f32 * 0.16, 0.34 - k as f32 * 0.07), at(0.34 - k as f32 * 0.16, 0.37 - k as f32 * 0.07), at(-0.34, 0.37 - k as f32 * 0.07)], ink);
            }
        }
        // Over a door, higher than any head.
        "awning" => {
            let (one, two) = [(0x8c_2c_34, 0xe8_dc_c4), (0xd8_78_38, 0xf0_e8_d4), (0x34_60_63, 0xe8_dc_c4)][paint % 3];
            let count = (w / 34.0).round();
            for k in 0..count as usize {
                let (a, b) = (-x + w * k as f32 / count, -x + w * (k as f32 + 1.0) / count);
                let color = if k % 2 == 0 { one } else { two };
                s.face(&[vec3(a, -y, h), vec3(b, -y, h), vec3(b, y, 16.0), vec3(a, y, 16.0)], color);
                s.face(&[vec3(a, y, 16.0), vec3(b, y, 16.0), vec3(b, y, 5.0), vec3((a + b) / 2.0, y, 0.0), vec3(a, y, 5.0)], color);
            }
            for side in [-x, x] {
                s.face(&[vec3(side, -y, h), vec3(side, -y, 16.0), vec3(side, y, 16.0)], one);
            }
        }
        // Stone over a door: two brackets, a shelf and a gable.
        "pediment" => {
            let stone = [0xd4_c4_a0, 0xf0_e8_d4][paint % 2];
            s.stand(0.0, 0.0, 0.0, [w, d, h * 0.2], stone);
            s.stand(0.0, 0.0, h * 0.2, [w + 12.0, d + 8.0, h * 0.1], stone);
            let ring = |y: f32| vec![vec3(-x - 6.0, y, h * 0.3), vec3(x + 6.0, y, h * 0.3), vec3(0.0, y, h)];
            s.rings(&[ring(-y), ring(y)], stone);
            let inner = |a: f32, z: f32| vec3(a, y + 0.5, z);
            s.face(&[inner(-x * 0.7, h * 0.38), inner(x * 0.7, h * 0.38), inner(0.0, h * 0.86)], 0xa8_94_74);
            for side in [-1.0f32, 1.0] {
                s.bar([side * (x - 10.0), -y * 0.4, -24.0], [side * (x - 10.0), y * 0.6, 0.0], 4, (5.0, 9.0), stone);
            }
        }
        // Corner stones, long and short by turns.
        "quoins" => {
            for k in 0..(h / 30.0) as usize {
                let half = if k % 2 == 0 { x } else { x * 0.72 };
                s.stand(0.0, 0.0, k as f32 * 30.0, [half * 2.0, if k % 2 == 0 { d * 0.72 } else { d }, 28.0], [0xcc_bc_98, 0xc0_ae_8a][k % 3 / 2]);
            }
        }
        // The ends of logs where two walls cross.
        "log_ends" => {
            for k in 0..((h - 30.0) / 30.0) as usize {
                let z = 45.0 + k as f32 * 30.0;
                let (a, b) = if k % 2 == 0 { ([-x, 0.0, z], [x, 0.0, z]) } else { ([0.0, -y, z], [0.0, y, z]) };
                s.bar(a, b, 6, (13.0, 13.0), 0x8c_58_36);
                s.bar(a, [a[0] * 1.01, a[1] * 1.01, z], 6, (10.0, 10.0), 0xc8_9c_68);
                s.bar(b, [b[0] * 1.01, b[1] * 1.01, z], 6, (10.0, 10.0), 0xc8_9c_68);
            }
            s.stand(0.0, 0.0, 0.0, [w * 0.8, d * 0.8, 30.0], 0x7c_7c_80);
        }
        "shutters" => {
            let color = [0x3c_64_54, 0x8c_38_34][paint % 2];
            // To either side of a window as wide as this.
            for side in [-1.0f32, 1.0] {
                let a = side * (x + 26.0);
                s.stand(a, 0.0, 0.0, [38.0, d, h], color);
                for k in 0..(h / 14.0) as usize {
                    s.stand(a, y, 6.0 + k as f32 * 14.0, [28.0, 2.0, 8.0], if paint.is_multiple_of(2) { 0x2c_4c_40 } else { 0x6c_28_28 });
                }
            }
        }
        // A box of green under a window.
        "window_box" => {
            s.stand(0.0, 0.0, 0.0, [w, d, h * 0.45], [0x8c_60_3c, 0x5c_60_63][paint % 2]);
            for k in 0..(w / 13.0) as usize {
                let pick = odd(k, paint + 5);
                let a = -x + 8.0 + k as f32 * 13.0;
                s.ball([a, (pick % 5) as f32 - 2.0, h * 0.62], [9.0, 8.0, h * 0.3], 5, if pick.is_multiple_of(3) { [0xd8_54_4c, 0xf0_c8_70][pick / 8 % 2] } else { LEAF[pick / 16 % 3] });
            }
        }
        // Leaves up a wall.
        "ivy" => {
            for k in 0..(w * h / 210.0) as usize {
                let pick = odd(k, paint + 31);
                let up = (pick % 100) as f32 / 100.0;
                // Fewer toward the top.
                let reach = x * (1.0 - up * 0.6);
                let a = ((pick / 128 % 100) as f32 / 50.0 - 1.0) * reach;
                let r = 8.0 + (pick / 16384 % 4) as f32 * 2.5;
                let near = -y + 3.0 + (k % 5) as f32 * y * 0.34;
                let (z, lean) = (up * h, (k % 3) as f32 * 3.0 - 3.0);
                // Bent down its middle, and hanging out a little at its tip.
                let (top, tip) = (vec3(a, near, z + r), vec3(a + lean, near + 5.0, z - r));
                let sides = [vec3(a - r, near + 1.0, z + 1.0), vec3(a + r, near + 1.0, z - 1.0)];
                for side in sides {
                    s.face(&[top, side, tip], LEAF[k % 3]);
                }
            }
        }
        // The floors over a house that no one goes to, by what `town` says of them.
        "upper" => {
            let upper = [&UPPER_HALDEN, &UPPER_PIER][paint % 2];
            let [wall, trim, roof] = upper.colors;
            let grand = paint.is_multiple_of(2);
            let cap = 6.0;
            s.stand(0.0, 0.0, 0.0, [w + 70.0, d + 70.0, 16.0], trim);
            s.stand(0.0, 0.0, 16.0, [w + 40.0, d + 40.0, 12.0], trim);
            s.stand(0.0, 0.0, 28.0, [w, d, h - 28.0], wall);
            s.stand(0.0, 0.0, h - 34.0, [w + 14.0, d + 14.0, 10.0], trim);
            s.stand(0.0, 0.0, h, [w + 60.0, d + 60.0, 16.0], trim);
            s.stand(0.0, 0.0, h + 16.0, [w + 90.0, d + 90.0, 18.0], trim);
            // Brackets under the eave, all round.
            for (long, deep, across) in [(w, y, true), (d, x, false)] {
                let count = (long / 120.0) as usize;
                for k in 0..count {
                    let a = -long / 2.0 + long * (k as f32 + 0.5) / count as f32;
                    for side in [-1.0f32, 1.0] {
                        let b = side * (deep + 12.0);
                        let (p, q, size) = if across { (a, b, [12.0, 24.0, 24.0]) } else { (b, a, [24.0, 12.0, 24.0]) };
                        s.stand(p, q, h - 24.0, size, trim);
                    }
                }
            }
            // Its roof: a slope, a flat top with a rail, and chimneys.
            let ring = |z: f32, off: f32| [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| vec3(a * (x - off), b * (y - off), z)).to_vec();
            let top = h + if grand { 230.0 } else { 90.0 };
            s.rings(&[ring(h + 34.0, 10.0), ring(top, if grand { 260.0 } else { 160.0 })], roof);
            for (a, b) in [(-0.6f32, 0.2f32), (0.1, -0.3), (0.62, 0.1)] {
                s.stand(a * x, b * y, top - 10.0, [90.0, 60.0, 130.0], 0x8a_50_46);
                s.stand(a * x, b * y, top + 120.0, [106.0, 76.0, 14.0], trim);
                for side in [-22.0, 22.0] {
                    s.turned(a * x + side, b * y, 6, &[(top + 134.0, 12.0), (top + 166.0, 10.0)], 0xb0_60_3c);
                }
            }
            let pane = upper.pane() * 100.0;
            let foot = pane.z - upper.from * 100.0;
            let middle = vec2((upper.on[0] + upper.on[2]) / 2.0, (upper.on[1] + upper.on[3]) / 2.0);
            for (at, out, lit) in upper.windows() {
                let at = (at - middle) * 100.0;
                // Its front to the south, then turned the way it looks.
                s.put([at.x, at.y, 0.0], out.angle() - std::f32::consts::FRAC_PI_2, |s| {
                    let half = pane.x / 2.0;
                    for side in [-1.0f32, 1.0] {
                        s.brick([side * half, 0.0, foot - cap], [side * (half + 14.0), 9.0, foot + pane.y + cap], trim);
                    }
                    s.brick([-half - 22.0, 0.0, foot - 16.0], [half + 22.0, 18.0, foot - cap], trim);
                    s.brick([-half - 18.0, 0.0, foot + pane.y + cap], [half + 18.0, 14.0, foot + pane.y + 18.0], trim);
                    if grand {
                        let gable = |b: f32| vec![vec3(-half - 24.0, b, foot + pane.y + 18.0), vec3(half + 24.0, b, foot + pane.y + 18.0), vec3(0.0, b, foot + pane.y + 48.0)];
                        s.rings(&[gable(0.0), gable(14.0)], trim);
                    }
                    if !lit {
                        s.brick([-half, 0.0, foot], [half, 3.0, foot + pane.y], 0x24_30_44);
                    }
                    s.brick([-2.4, 0.0, foot], [2.4, 13.4, foot + pane.y], trim);
                    s.brick([-half, 0.0, foot + pane.y * 0.6], [half, 13.4, foot + pane.y * 0.6 + 4.0], trim);
                });
            }
        }
        // A post with a lantern at the end of its arm, its foot in the middle.
        "street_lamp" => {
            let top = h - 7.0;
            s.turned(0.0, 0.0, 8, &[(0.0, 17.0), (12.0, 16.0), (16.0, 10.0), (70.0, 8.0), (76.0, 11.0), (80.0, 6.0)], IRON);
            s.turned(0.0, 0.0, 6, &[(80.0, 5.6), (top, 4.6)], IRON);
            s.turned(0.0, 0.0, 6, &[(top * 0.62, 7.6), (top * 0.64, 7.6)], IRON);
            s.turned(0.0, 0.0, 6, &[(top, 7.0), (top + 6.0, 4.0), (top + 18.0, 0.6)], IRON);
            s.bar([0.0, 0.0, top - 40.0], [0.0, 34.0, top + 4.0], 4, (2.4, 2.4), IRON);
            s.bar([0.0, 0.0, top + 2.0], [0.0, 40.0, top + 6.0], 4, (3.0, 3.0), IRON);
            s.turned(0.0, 34.0, 6, &[(top - 2.0, 21.0), (top + 12.0, 9.0), (top + 20.0, 3.0)], IRON);
            s.glow(|s| s.turned(0.0, 34.0, 6, &[(top - 36.0, 9.0), (top - 2.0, 17.0)], 0xff_d8_90));
            s.turned(0.0, 34.0, 6, &[(top - 42.0, 4.0), (top - 36.0, 11.0)], IRON);
        }
        // Flat on the ground.
        "manhole" => {
            s.turned(0.0, 0.0, 10, &[(0.0, x), (h, x)], 0x2c_30_38);
            for k in 0..3 {
                s.stand(0.0, (k as f32 - 1.0) * w * 0.2, h, [w * 0.6, 3.0, 0.3], 0x50_56_60);
            }
        }
        "drain" => {
            s.stand(0.0, 0.0, 0.0, [w, d, h], 0x2c_30_38);
            for k in 0..(w / 9.0) as usize {
                s.stand(-x + 5.0 + k as f32 * 9.0, 0.0, h, [4.0, d - 8.0, 0.4], 0x5c_64_6c);
            }
        }
        "zebra" => {
            let along = w >= d;
            let (long, wide) = if along { (w, d) } else { (d, w) };
            for k in 0..(long / 90.0) as usize {
                let a = -long / 2.0 + 45.0 + k as f32 * 90.0;
                s.stand(if along { a } else { 0.0 }, if along { 0.0 } else { a }, 0.0, if along { [46.0, wide, h] } else { [wide, 46.0, h] }, 0xb8_b4_a8);
            }
        }
        "stepping" => {
            for k in 0..(d / 78.0) as usize {
                let pick = odd(k, paint + 14);
                let b = -y + 39.0 + k as f32 * 78.0;
                s.turned((pick % 7) as f32 * 2.0 - 6.0, b, 7, &[(0.0, 31.0 + (pick / 8 % 4) as f32 * 2.0), (h, 29.0)], [0x9c_98_90, 0x8c_88_80, 0xa8_a4_9c][pick / 64 % 3]);
            }
        }
        "flowerbed" => {
            s.stand(0.0, 0.0, 0.0, [w, d, h * 0.2], 0x4c_3a_2c);
            for k in 0..(w * d / 420.0) as usize {
                let pick = odd(k, paint + 40);
                let (a, b) = ((pick % 50) as f32 / 50.0 * (w - 14.0) - x + 7.0, (pick / 64 % 50) as f32 / 50.0 * (d - 10.0) - y + 5.0);
                let up = h * (0.6 + (pick / 4096 % 4) as f32 * 0.12);
                s.turned(a, b, 3, &[(h * 0.1, 2.0), (up * 0.6, 7.0), (up, 1.0)], LEAF[k % 3]);
                s.turned(a, b, 4, &[(up, 1.5), (up + 4.0, 5.0)], [0xe0_60_58, 0xf0_d0_70, 0xc0_80_c8, 0xf0_ea_dc][(k + paint) % 4]);
            }
        }
        "statue" => {
            // A nymph on a block of stone, gone green.
            s.stand(0.0, 0.0, 0.0, [w, d, h * 0.3], STONE);
            s.stand(0.0, 0.0, h * 0.3, [w * 1.06, d * 1.06, 6.0], 0xb8_ac_98);
            let z = |a: f32| h * (0.32 + a * 0.68);
            s.turned(0.0, 0.0, 8, &[(z(0.0), w * 0.34), (z(0.2), w * 0.24), (z(0.44), w * 0.2), (z(0.5), w * 0.14), (z(0.66), w * 0.2), (z(0.72), w * 0.08), (z(0.78), w * 0.07)], 0xa8_b0_a4);
            s.ball([0.0, 1.0, z(0.86)], [w * 0.11, w * 0.12, h * 0.05], 7, 0xa8_b0_a4);
            s.bar([w * 0.16, 0.0, z(0.68)], [w * 0.3, 6.0, z(0.52)], 5, (4.0, 3.0), 0x98_a4_98);
            s.bar([w * 0.3, 6.0, z(0.52)], [w * 0.1, 14.0, z(0.58)], 5, (3.0, 2.6), 0x98_a4_98);
            s.bar([-w * 0.16, 0.0, z(0.68)], [-w * 0.24, 10.0, z(0.96)], 5, (4.0, 2.6), 0x98_a4_98);
        }
        // Wood that is split and stacked, bark and pale ends.
        "woodpile" => {
            let r = 9.0;
            let along = w >= d;
            let (long, deep) = if along { (w, d) } else { (d, w) };
            let rows = ((h - 6.0) / (r * 1.8)) as usize;
            for row in 0..rows {
                let count = (long / (r * 2.0)) as usize - row % 2;
                for k in 0..count {
                    let a = -long / 2.0 + r + k as f32 * r * 2.0 + if row % 2 == 1 { r } else { 0.0 };
                    let z = r + row as f32 * r * 1.8;
                    let pick = odd(k, row + 50);
                    let near = deep / 2.0 - (pick % 4) as f32 * 2.0;
                    let ink = [0xc8_9c_63, 0xb8_88_54, 0xd4_ac_78][pick / 8 % 3];
                    // Only its two ends show: a face each, over a dark heart.
                    for side in [-1.0f32, 1.0] {
                        let ends: Vec<Vec3> = (0..6)
                            .map(|j| {
                                let (sin, cos) = trig::sin_cos((j as f32 + (pick % 5) as f32 * 0.2) / 6.0 * std::f32::consts::TAU);
                                let (p, q) = (a + cos * r * 0.92, side * near);
                                if along { vec3(p, q, z + sin * r * 0.92) } else { vec3(q, p, z + sin * r * 0.92) }
                            })
                            .collect();
                        s.face(&ends, ink);
                    }
                }
            }
            let (a, b) = (long / 2.0 - 1.0, deep / 2.0 - 8.0);
            if along { s.brick([-a, -b, 0.0], [a, b, h - 3.0], 0x4c_32_24) } else { s.brick([-b, -a, 0.0], [b, a, h - 3.0], 0x4c_32_24) }
            let (p, q) = (w + 8.0, d + 8.0);
            s.stand(0.0, 0.0, h - 4.0, [p, q, 4.0], 0x5c_40_2c);
        }
        "woodshed" => {
            let [white, _] = snow(paint);
            s.brick([-x, -y, 0.0], [x, -y + 6.0, h - 10.0], 0x7c_50_34);
            for side in [-x, x - 6.0] {
                s.brick([side, -y, 0.0], [side + 6.0, y, h - 14.0], 0x8c_5c_3c);
            }
            // Logs within, and a chest with a lid across the lower half.
            s.brick([-x + 6.0, -y + 6.0, 0.0], [x - 6.0, y - 22.0, h - 30.0], 0x4c_32_24);
            for j in 0..6 {
                for k in 0..((w - 20.0) / 20.0) as usize {
                    let (a, z) = (-x + 20.0 + k as f32 * 20.0, 62.0 + j as f32 * 16.0);
                    if z < h - 40.0 {
                        s.bar([a, y - 24.0, z], [a, y - 20.0, z], 6, (8.6, 8.6), [0xc8_9c_63, 0xb8_88_54][(j + k) % 2]);
                    }
                }
            }
            s.brick([-x + 6.0, y - 26.0, 0.0], [x - 6.0, y - 2.0, 50.0], 0x94_64_40);
            s.brick([-x + 4.0, y - 28.0, 50.0], [x - 4.0, y, 55.0], 0x6c_46_2e);
            let slab = |foot: f32, out: f32| [vec3(-x - out, -y - out, h - 12.0 + foot), vec3(x + out, -y - out, h - 12.0 + foot), vec3(x + out, y + out, h - 26.0 + foot), vec3(-x - out, y + out, h - 26.0 + foot)].to_vec();
            s.rings(&[slab(6.0, 8.0), slab(12.0, 8.0)], 0x5c_3c_2a);
            s.rings(&[slab(12.0, 5.0), slab(26.0, 0.0)], white);
        }
        // A pine's foot where the rules have a post: bark, roots and snow round it.
        "trunk" => {
            let [white, shade] = snow(paint);
            s.turned(0.0, 0.0, 7, &[(0.0, x * 1.5), (24.0, x * 1.06), (h * 0.6, x * 0.9), (h, x * 0.7)], 0x6c_46_30);
            for k in 0..5 {
                let (sin, cos) = trig::sin_cos(k as f32 * 1.2566 + 0.3);
                s.bar([cos * x * 0.9, sin * x * 0.9, 22.0], [cos * x * 2.1, sin * x * 2.1, 0.0], 4, (6.0, 3.0), 0x5c_3a_28);
            }
            for k in 0..4 {
                let (sin, cos) = trig::sin_cos(k as f32 * 1.9);
                s.bar([cos * x * 0.8, sin * x * 0.8, 74.0 + k as f32 * 30.0], [cos * x * 1.7, sin * x * 1.7, 84.0 + k as f32 * 30.0], 4, (3.0, 1.0), 0x5c_3a_28);
            }
            s.turned(0.0, 0.0, 8, &[(0.0, x * 3.0), (5.0, x * 2.4), (9.0, x * 1.4)], if (paint % 100).is_multiple_of(2) { white } else { shade });
        }
        // A tub of planks with hoops, water to its brim, and a step.
        "tub" => {
            let count = 26;
            let edge = |k: usize, out: f32| {
                // Round the box's edge, its corners cut.
                let (sin, cos) = trig::sin_cos(k as f32 / count as f32 * std::f32::consts::TAU);
                let full = |v: f32| v.signum() * v.abs().min(0.76) / 0.76;
                (full(cos) * (x - out), full(sin) * (y - out))
            };
            let ring = |z: f32, out: f32| -> Vec<Vec3> { (0..count).map(|k| { let (a, b) = edge(k, out); vec3(a, b, z) }).collect() };
            for k in 0..count {
                let ((a, b), (p, q)) = (edge(k, 0.0), edge(k + 1, 0.0));
                s.face(&[vec3(a, b, 0.0), vec3(p, q, 0.0), vec3(p, q, h), vec3(a, b, h)], [0x9c_6c_44, 0x8c_60_3c][k % 2]);
                let ((c, e), (g, i)) = (edge(k, 16.0), edge(k + 1, 16.0));
                s.face(&[vec3(a, b, h), vec3(p, q, h), vec3(g, i, h), vec3(c, e, h)], 0xb0_80_50);
                s.face(&[vec3(c, e, h), vec3(g, i, h), vec3(g, i, h - 12.0), vec3(c, e, h - 12.0)], 0x7c_54_36);
            }
            for z in [14.0, h - 20.0] {
                let hoop = ring(z, -1.0);
                let over = ring(z + 6.0, -1.0);
                for k in 0..count {
                    s.face(&[hoop[k], hoop[(k + 1) % count], over[(k + 1) % count], over[k]], IRON);
                }
            }
            s.face(&ring(h - 8.0, 15.0), 0x5c_b0_c0);
            for k in 0..7 {
                let pick = odd(k, 9);
                s.stand((pick % 30) as f32 * w * 0.024 - w * 0.36, (pick / 32 % 30) as f32 * d * 0.024 - d * 0.36, h - 8.0, [18.0, 11.0, 0.8], 0x9c_d8_dc);
            }
        }
        // A bed for lying out, with a rug on it.
        "lounger" => {
            // Its head is at the back.
            for a in [-x + 6.0, x - 6.0] {
                for b in [-y + 14.0, y - 14.0] {
                    s.stand(a, b, 0.0, [7.0, 7.0, h - 10.0], 0x7c_50_34);
                }
                s.stand(a, 0.0, h - 14.0, [6.0, d - 4.0, 8.0], 0x8c_5c_3c);
            }
            for k in 0..9 {
                s.stand(0.0, -y + 60.0 + k as f32 * (d - 66.0) / 9.0, h - 7.0, [w - 8.0, (d - 66.0) / 9.0 - 3.0, 4.0], 0xa0_70_48);
            }
            s.lay([0.0, -y + 58.0, h - 6.0], Turn3::about(vec3(1.0, 0.0, 0.0), -0.5), |s| s.brick([-x + 5.0, -56.0, 0.0], [x - 5.0, 0.0, 4.0], 0xa0_70_48));
            let color = [0x9c_3c_38, 0x3c_5c_74, 0xc8_a0_5c][paint % 3];
            s.brick([-x + 7.0, -y + 60.0, h - 3.0], [x - 7.0, y - 26.0, h + 4.0], color);
            s.brick([-x + 6.4, y - 60.0, h - 3.4], [x - 6.4, y - 40.0, h + 4.6], 0xe8_dc_c4);
            s.lay([0.0, -y + 56.0, h - 1.0], Turn3::about(vec3(1.0, 0.0, 0.0), -0.5), |s| s.soft(0.0, -30.0, 0.0, [w - 18.0, 40.0, 12.0], 4.0, 0xe8_dc_c4));
        }
        "chest" => {
            s.stand(0.0, 0.0, 0.0, [w - 4.0, d - 4.0, h - 14.0], 0x94_64_40);
            for k in 0..3 {
                for side in [-1.0, 1.0] {
                    s.stand(0.0, side * (y - 1.6), 6.0 + k as f32 * (h - 22.0) / 3.0, [w - 10.0, 2.0, (h - 22.0) / 3.0 - 3.0], [0xa8_78_4c, 0x9c_6c_44][k % 2]);
                }
            }
            s.soft(0.0, 0.0, h - 14.0, [w, d, 14.0], 4.0, 0x7c_50_34);
            for side in [-1.0, 1.0] {
                s.stand(side * w * 0.3, 0.0, h - 15.0, [6.0, d + 1.0, 16.0], IRON);
            }
            s.stand(-w * 0.12, 0.0, h, [34.0, 26.0, 7.0], 0xf0_ea_dc);
            s.stand(-w * 0.1, 0.0, h + 7.0, [32.0, 24.0, 6.0], 0x7c_a8_b4);
        }
        // A tub of earth under snow with a small fir in it.
        "planter_snow" => {
            let [white, _] = snow(paint);
            let ring = |z: f32, a: f32, b: f32| [(-a, -b), (a, -b), (a, b), (-a, b)].map(|(p, q)| vec3(p, q, z)).to_vec();
            s.rings(&[ring(0.0, x * 0.8, y * 0.8), ring(h * 0.62, x, y)], 0x8c_5c_3c);
            for z in [h * 0.1, h * 0.44] {
                s.rings(&[ring(z, x * (0.83 + z / h * 0.32), y * (0.83 + z / h * 0.32)), ring(z + 5.0, x * (0.85 + z / h * 0.32), y * (0.85 + z / h * 0.32))], IRON);
            }
            s.soft(0.0, 0.0, h * 0.62, [w * 0.96, d * 0.96, 9.0], 4.0, white);
            for k in 0..3 {
                let z = h * 0.7 + k as f32 * 14.0;
                let r = x * (0.94 - k as f32 * 0.24);
                s.turned(0.0, 0.0, 7, &[(z, r), (z + 20.0, r * 0.16)], LEAF[k % 2 * 2]);
                s.turned(0.0, 0.0, 7, &[(z + 7.0, r * 0.74), (z + 22.0, r * 0.1)], white);
            }
        }
        // A plow for snow, on tracks: its nose to the west, over all of the rules' boxes.
        "snowcat" => {
            let color = 0xd8_a0_30;
            // Tracks to either side, the blade before them.
            for side in [-1.0f32, 1.0] {
                let b = side * (y - 26.0);
                let ring = |b: f32| [(-x + 62.0, 6.0), (-x + 52.0, 22.0), (-x + 62.0, 50.0), (x - 14.0, 50.0), (x, 34.0), (x - 12.0, 4.0)].map(|(a, z)| vec3(a, b, z)).to_vec();
                s.rings(&[ring(b - 22.0), ring(b + 22.0)], 0x24_28_2c);
                for k in 0..6 {
                    let a = -x + 80.0 + k as f32 * (w - 110.0) / 5.0;
                    s.bar([a, b + side * 22.0, 26.0], [a, b + side * 23.6, 26.0], 8, (15.0, 15.0), 0x6c_70_74);
                }
            }
            s.brick([-x + 66.0, -y + 30.0, 34.0], [x - 6.0, y - 30.0, 96.0], color);
            s.soft(x - 104.0, 0.0, 96.0, [180.0, d - 66.0, h * 0.62 - 96.0], 8.0, color);
            s.brick([x - 20.0, -y + 44.0, 60.0], [x - 4.0, y - 44.0, 90.0], IRON);
            // The cab, all glass.
            let (a, b) = (-x + 72.0, -x + 206.0);
            s.brick([a, -y + 28.0, 96.0], [b, y - 28.0, 122.0], color);
            s.brick([a + 6.0, -y + 32.0, 122.0], [b - 4.0, y - 32.0, h - 12.0], 0x34_4c_60);
            for p in [a + 2.0, (a + b) / 2.0, b - 6.0] {
                for q in [-y + 30.0, y - 36.0] {
                    s.brick([p, q, 120.0], [p + 6.0, q + 6.0, h - 10.0], color);
                }
            }
            s.soft((a + b) / 2.0, 0.0, h - 12.0, [b - a + 8.0, d - 50.0, 12.0], 4.0, color);
            s.glow(|s| {
                s.turned((a + b) / 2.0, 0.0, 6, &[(h, 8.0), (h + 12.0, 6.0)], 0xff_a0_30);
                for q in [-y + 46.0, y - 46.0] {
                    s.stand(a + 1.0, q, h - 22.0, [6.0, 20.0, 10.0], 0xff_f0_c0);
                }
            });
            // The blade, bent, and the arms that hold it.
            for (p, q, z0, z1) in [(-x + 14.0, -x + 4.0, 0.0, 30.0), (-x + 4.0, -x + 2.0, 30.0, 66.0), (-x + 2.0, -x + 12.0, 66.0, 100.0)] {
                s.face(&[vec3(p, -y + 1.0, z0), vec3(p, y - 1.0, z0), vec3(q, y - 1.0, z1), vec3(q, -y + 1.0, z1)], 0xb8_c0_c4);
                s.face(&[vec3(p + 4.0, -y + 1.0, z0), vec3(p + 4.0, y - 1.0, z0), vec3(q + 4.0, y - 1.0, z1), vec3(q + 4.0, -y + 1.0, z1)], 0x74_80_88);
            }
            for side in [-1.0, 1.0] {
                s.bar([-x + 8.0, side * 40.0, 46.0], [-x + 76.0, side * 40.0, 52.0], 4, (7.0, 7.0), IRON);
            }
        }
        // A sledge for one who is hurt, or for wood.
        "sledge" => {
            let [white, _] = snow(paint);
            for side in [-1.0f32, 1.0] {
                let b = side * (y - 12.0);
                s.bar([-x + 6.0, b, 5.0], [x - 34.0, b, 5.0], 4, (4.0, 4.0), 0xb0_40_38);
                s.bar([x - 34.0, b, 5.0], [x - 4.0, b, 30.0], 4, (4.0, 3.0), 0xb0_40_38);
                for a in [-x + 34.0, 0.0, x - 60.0] {
                    s.stand(a, b, 6.0, [6.0, 6.0, 24.0], 0x8c_5c_3c);
                }
            }
            for k in 0..5 {
                s.stand(-12.0, -y + d * (k as f32 + 0.5) / 5.0, 30.0, [w - 40.0, d / 5.0 - 3.0, 5.0], 0xa8_78_4c);
            }
            suitcase(s, [-w * 0.24, 0.0, 35.0], 0.1, [72.0, 56.0, h - 40.0], 0xc8_38_30);
            s.ball([w * 0.1, 8.0, 42.0], [34.0, 24.0, 12.0], 7, 0x4c_60_54);
            s.soft(w * 0.06, 0.0, 34.0, [80.0, d - 20.0, 5.0], 2.0, white);
            s.stand(-w * 0.24, 0.0, h - 5.0, [20.0, 6.0, 1.0], 0xf0_ea_dc);
            s.stand(-w * 0.24, 0.0, h - 5.0, [6.0, 20.0, 1.2], 0xf0_ea_dc);
        }
        // Snow along a low wall, in lumps.
        "snowcap" => {
            let [white, shade] = snow(paint);
            let count = (w / 82.0).round() as usize;
            for k in 0..count {
                let pick = odd(k, 71);
                let wide = w / count as f32;
                let tall = h * (0.7 + (pick % 4) as f32 * 0.14);
                s.soft(-x + wide * (k as f32 + 0.5), 0.0, 0.0, [wide + 0.6, d * (0.9 + (pick / 8 % 3) as f32 * 0.05), tall], tall * 0.6, if (pick / 64).is_multiple_of(4) { shade } else { white });
            }
        }
        // Snow and ice along an eave.
        "eaves" => {
            let [white, shade] = snow(paint);
            for k in 0..(w / 16.0) as usize {
                let pick = odd(k, 61);
                if !pick.is_multiple_of(3) {
                    let long = 9.0 + (pick / 4 % 6) as f32 * 6.0;
                    s.turned(-x + 8.0 + k as f32 * 16.0, 0.0, 4, &[(h - long, 0.2), (h, 2.6)], if (pick / 64).is_multiple_of(2) { 0xc0_dc_ec } else { shade });
                }
            }
            s.soft(0.0, 0.0, h, [w, d, 9.0], 3.0, white);
        }
        // Small lamps on a wire that hangs between its ends.
        "garland" => {
            let count = (w / 45.0).round().max(4.0) as usize;
            let at = |k: usize| {
                let t = k as f32 / count as f32 * 2.0 - 1.0;
                [t * x, 0.0, h * t * t + 6.0]
            };
            for k in 0..count {
                s.rod(at(k), at(k + 1), 0.7, 0x24_24_28);
                if k > 0 {
                    let [a, b, z] = at(k);
                    s.glow(|s| s.ball([a, b, z - 4.0], [3.4, 3.4, 4.4], 5, [0xff_dc_98, 0xff_c0_70][k % 2]));
                }
            }
        }
        // A lamp post's lantern, foot and arm, over what is drawn at each lamp.
        "umbrella_stand" => {
            s.turned(0.0, 0.0, 7, &[(0.0, x * 0.8), (h * 0.6, x), (h * 0.62, x * 0.8)], BRASS);
            for (k, color) in [0x24_28_34, 0x8c_30_34, 0x34_54_44].into_iter().enumerate() {
                let (a, b) = ((k as f32 - 1.0) * x * 0.5, (k % 2) as f32 * 4.0);
                s.bar([a, b, h * 0.3], [a * 1.4, b, h * 0.92], 5, (3.4, 1.2), color);
                s.rod([a * 1.4, b, h * 0.92], [a * 1.5, b, h], 0.9, 0x6c_4a_30);
            }
        }
        _ => return false,
    }
    true
}
