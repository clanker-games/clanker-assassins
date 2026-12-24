//! What a harbor has: boxes, a crane, a ferry and a boat.

use engine::prelude::*;

use super::furniture::odd;
use super::shape::Shape;

const IRON: u32 = 0x34_3a_42;
const YELLOW: u32 = 0xd8_a4_34;
const WHITE: u32 = 0xe8_e0_d0;
const PAINTS: [(u32, u32, u32); 5] = [
    (0xb0_48_38, 0x90_38_2e, 0xf0_e4_d0), (0x34_70_88, 0x28_58_6e, 0xf0_e4_d0), (0xc8_88_38, 0xa4_6c_2c, 0x34_30_38), (0x4c_7c_54, 0x3a_64_42, 0xf0_e4_d0),
    (0x9c_a0_a4, 0x80_86_8c, 0xb0_48_38),
];

pub fn make(s: &mut Shape, kind: &str, paint: usize, [w, d, h]: [f32; 3]) -> bool {
    let (x, y) = (w / 2.0, d / 2.0);
    match kind {
        // A box as ships carry them: ribs, corner posts, doors at one end, and a mark on its side.
        "container" => {
            let (color, dark, ink) = PAINTS[paint % 5];
            s.brick([-x + 4.0, -y + 4.0, 6.0], [x - 4.0, y - 4.0, h - 4.0], dark);
            for a in [-x, x - 12.0] {
                for b in [-y, y - 12.0] {
                    s.brick([a, b, 0.0], [a + 12.0, b + 12.0, h], color);
                }
            }
            for z in [0.0, h - 12.0] {
                for b in [-y, y - 9.0] {
                    s.brick([-x + 12.0, b, z], [x - 12.0, b + 9.0, z + 12.0], color);
                }
                for a in [-x, x - 9.0] {
                    s.brick([a, -y + 12.0, z], [a + 9.0, y - 12.0, z + 12.0], color);
                }
            }
            let count = (w / 34.0).round();
            for k in 0..count as usize {
                let a = -x + 14.0 + (w - 28.0) * (k as f32 + 0.5) / count;
                for side in [-1.0f32, 1.0] {
                    let (p, q) = (side * (y - 4.0), side * (y - 0.5));
                    let half = 7.0;
                    s.face(&[vec3(a - half - 5.0, p, 12.0), vec3(a - half, q, 12.0), vec3(a - half, q, h - 12.0), vec3(a - half - 5.0, p, h - 12.0)], color);
                    s.face(&[vec3(a - half, q, 12.0), vec3(a + half, q, 12.0), vec3(a + half, q, h - 12.0), vec3(a - half, q, h - 12.0)], color);
                    s.face(&[vec3(a + half, q, 12.0), vec3(a + half + 5.0, p, 12.0), vec3(a + half + 5.0, p, h - 12.0), vec3(a + half, q, h - 12.0)], color);
                }
            }
            for side in [-1.0f32, 1.0] {
                // A line's mark: a band and a shape, off the middle.
                let b = side * (y + 0.2);
                let c = side * w * 0.2;
                s.face(&[vec3(c - 90.0, b, h * 0.62), vec3(c + 90.0, b, h * 0.62), vec3(c + 90.0, b, h * 0.78), vec3(c - 90.0, b, h * 0.78)], ink);
                let at = |a: f32, z: f32| vec3(c + a, side * (y + 0.4), h * z);
                for k in 0..5 {
                    let a = -76.0 + k as f32 * 32.0;
                    let wide = 14.0 + (odd(k, paint) % 3) as f32 * 5.0;
                    s.face(&[at(a, 0.655), at(a + wide, 0.655), at(a + wide, 0.745), at(a, 0.745)], color);
                }
            }
            // Its doors, each with two bars and handles.
            for side in [-1.0f32, 1.0] {
                s.brick([x - 4.5, side * 2.0, 13.0], [x - 1.0, side * (y - 13.0), h - 13.0], color);
                for b in [0.28, 0.72] {
                    let b = side * (y - 14.0) * b;
                    s.pole(x, b, 14.0, h - 14.0, 1.8, 0xb8_bc_bc);
                    s.brick([x, b - 2.0, h * 0.42], [x + 2.4, b + side * 16.0, h * 0.42 + 4.0], 0xb8_bc_bc);
                }
                s.brick([-x + 1.0, side * 2.0, 13.0], [-x + 4.5, side * (y - 13.0), h - 13.0], color);
            }
        }
        // A lorry for one, forks to the west, mast and cage over the rules' boxes.
        "forklift" => {
            let nose = -x;
            s.brick([nose + 34.0, -y + 10.0, 18.0], [x - 34.0, y - 10.0, 62.0], YELLOW);
            s.soft(x - 34.0, 0.0, 18.0, [68.0, d - 14.0, 76.0], 9.0, YELLOW);
            s.brick([x - 6.0, -y + 20.0, 28.0], [x + 0.6, y - 20.0, 52.0], IRON);
            s.stand(6.0, 0.0, 62.0, [38.0, 42.0, 12.0], 0x24_28_2c);
            s.stand(26.0, 0.0, 70.0, [9.0, 42.0, 38.0], 0x24_28_2c);
            s.bar([-26.0, 0.0, 60.0], [-14.0, 0.0, 96.0], 5, (2.0, 2.0), IRON);
            s.lay([-13.0, 0.0, 97.0], Turn3::about(vec3(0.0, 1.0, 0.0), 0.5), |s| s.turned(0.0, 0.0, 8, &[(0.0, 13.0), (2.4, 13.0)], 0x24_28_2c));
            for (a, b) in [(-34.0, -1.0), (-34.0, 1.0), (34.0, -1.0), (34.0, 1.0)] {
                s.bar([a, b * (y - 14.0), 62.0], [a * 0.86, b * (y - 18.0), h - 6.0], 4, (3.4, 3.4), IRON);
            }
            s.stand(0.0, 0.0, h - 7.0, [78.0, d - 26.0, 7.0], IRON);
            for k in 0..4 {
                s.stand(-24.0 + k as f32 * 16.0, 0.0, h - 1.0, [6.0, d - 30.0, 3.0], IRON);
            }
            s.glow(|s| s.turned(28.0, 0.0, 6, &[(h + 1.0, 6.0), (h + 11.0, 4.0)], 0xff_90_30));
            for side in [-1.0f32, 1.0] {
                s.brick([nose + 26.0, side * 24.0 - 4.0, 4.0], [nose + 34.0, side * 24.0 + 4.0, h + 24.0], 0x5c_64_6a);
                s.brick([nose - 26.0, side * 20.0 - 6.0, 5.0], [nose + 26.0, side * 20.0 + 6.0, 9.0], 0x8c_94_98);
                s.brick([nose + 20.0, side * 20.0 - 6.0, 5.0], [nose + 26.0, side * 20.0 + 6.0, 60.0], 0x8c_94_98);
                for (a, r) in [(nose + 52.0, 24.0), (x - 34.0, 19.0)] {
                    s.bar([a, side * (y - 18.0), r], [a, side * (y - 1.0), r], 9, (r, r), 0x1c_1c_20);
                    s.bar([a, side * (y - 1.0), r], [a, side * (y - 0.2), r], 7, (r * 0.5, r * 0.5), 0xc8_c8_c0);
                }
            }
            for z in [20.0, 74.0, 132.0, h + 18.0] {
                s.stand(nose + 30.0, 0.0, z, [6.0, 52.0, 6.0], 0x5c_64_6a);
            }
            for k in 0..3 {
                s.lay([x + 0.8, -26.0 + k as f32 * 26.0, 60.0], Turn3::about(vec3(1.0, 0.0, 0.0), 0.6), |s| s.stand(0.0, 0.0, 0.0, [1.0, 8.0, 22.0], 0x24_24_28));
            }
        }
        // Wire round bags that wait.
        "cage" => {
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                s.stand(a * (x - 3.0), b * (y - 3.0), 0.0, [6.0, 6.0, h], 0x5c_68_70);
                s.ball([a * (x - 9.0), b * (y - 9.0), 6.0], [6.0, 4.0, 6.0], 6, 0x20_22_26);
            }
            s.stand(0.0, 0.0, 10.0, [w - 4.0, d - 4.0, 5.0], 0x5c_68_70);
            for z in [h * 0.36, h * 0.66, h - 4.0] {
                for side in [-1.0f32, 1.0] {
                    s.stand(0.0, side * (y - 2.0), z, [w, 2.4, 3.0], 0x7c_88_90);
                    s.stand(side * (x - 2.0), 0.0, z, [2.4, d, 3.0], 0x7c_88_90);
                }
            }
            for side in [-1.0f32, 1.0] {
                for k in 1..(w / 18.0) as usize {
                    s.stand(-x + k as f32 * 18.0, side * (y - 2.0), 12.0, [1.4, 1.4, h - 14.0], 0x7c_88_90);
                }
                for k in 1..(d / 18.0) as usize {
                    s.stand(side * (x - 2.0), -y + k as f32 * 18.0, 12.0, [1.4, 1.4, h - 14.0], 0x7c_88_90);
                }
            }
            for (k, (a, b, z, size)) in [
                (-0.24, -0.16, 15.0, [0.42, 0.44, 0.3]), (0.22, -0.18, 15.0, [0.44, 0.4, 0.36]), (-0.2, 0.22, 15.0, [0.46, 0.36, 0.42]), (0.24, 0.2, 15.0, [0.4, 0.4, 0.3]),
                (-0.1, -0.06, 60.0, [0.4, 0.42, 0.28]), (0.24, 0.1, 58.0, [0.34, 0.4, 0.3]),
            ].into_iter().enumerate() {
                let color = [0x8c_40_34, 0x34_5c_70, 0x6c_4c_34, 0xb8_8c_50, 0x50_6c_50, 0x44_40_50][k];
                super::furniture::suitcase(s, [a * w, b * d, z], 0.06 * k as f32 - 0.15, [size[0] * w, size[1] * d, size[2] * h], color);
            }
        }
        // Where a rope goes round.
        "bollard" => {
            s.turned(0.0, 0.0, 8, &[(0.0, x * 1.3), (5.0, x * 1.3), (6.0, x * 0.7), (h * 0.66, x * 0.62), (h * 0.76, x * 1.15), (h * 0.92, x * 1.1), (h, x * 0.6)], IRON);
            s.turned(0.0, 0.0, 8, &[(h * 0.4, x * 0.68), (h * 0.52, x * 0.66)], YELLOW);
        }
        "rope" => {
            for k in 0..3 {
                let r = x * (1.0 - k as f32 * 0.24);
                for j in 0..10 {
                    let at = |j: usize| {
                        let (sin, cos) = trig::sin_cos(j as f32 / 10.0 * std::f32::consts::TAU);
                        [cos * r, sin * r, 3.0 + k as f32 * 3.0]
                    };
                    s.bar(at(j), at(j + 1), 4, (3.4, 3.4), [0xc0_a0_6c, 0xa8_88_58][j % 2]);
                }
            }
        }
        "drum" => {
            let color = [0x34_60_84, 0xb0_48_38, 0x4c_74_54][paint % 3];
            s.turned(0.0, 0.0, 10, &[(0.0, x), (h, x)], color);
            for z in [0.0, h * 0.32, h * 0.64, h - 4.0] {
                s.turned(0.0, 0.0, 10, &[(z, x * 1.05), (z + 4.0, x * 1.05)], IRON);
            }
            s.turned(x * 0.4, 0.0, 5, &[(h, 4.0), (h + 3.0, 4.0)], 0xb8_bc_bc);
            s.brick([-x * 0.5, x * 0.9, h * 0.4], [x * 0.5, x * 0.99, h * 0.58], 0xf0_e4_d0);
        }
        // Where one buys coffee on the quay: a hatch to the east, a roof with stripes.
        "kiosk" => {
            let body = 0xc8_60_38;
            let wall = 250.0;
            let (a, b) = (x - 20.0, y - 20.0);
            s.brick([-a, -b, 0.0], [a, b, wall], body);
            s.brick([-a - 1.0, -b - 1.0, 0.0], [a + 1.0, b + 1.0, 30.0], 0x34_54_5c);
            for (p, q) in [(-a, -b), (a, -b), (a, b), (-a, b)] {
                s.stand(p, q, 0.0, [12.0, 12.0, wall], WHITE);
            }
            for k in 0..9 {
                let p = -b + (k as f32 + 0.5) * b * 2.0 / 9.0;
                for side in [-1.0, 1.0] {
                    s.brick([side * a, p - 1.0, 30.0], [side * (a + 1.0), p + 1.0, wall], 0xa8_4c_2c);
                }
            }
            // The front, to the south, and the hatch on it with cups and a machine.
            s.glow(|s| s.brick([-a * 0.7, b, 104.0], [a * 0.7, b + 0.8, 200.0], 0xff_d8_98));
            s.brick([-a * 0.78, b - 2.0, 96.0], [a * 0.78, b + 20.0, 102.0], WHITE);
            for side in [-1.0, 1.0] {
                s.brick([side * a * 0.7, b, 100.0], [side * a * 0.78, b + 3.0, 206.0], WHITE);
            }
            s.brick([-a * 0.78, b, 200.0], [a * 0.78, b + 3.0, 208.0], WHITE);
            s.stand(-a * 0.4, b + 3.0, 104.0, [44.0, 6.0, 40.0], 0x9c_a4_a8);
            s.stand(a * 0.16, b + 4.0, 104.0, [30.0, 6.0, 26.0], 0x5c_3a_28);
            for k in 0..4 {
                s.turned(a * 0.4 + k as f32 * 11.0, b + 10.0, 5, &[(102.0, 3.4), (112.0, 4.4)], 0xf0_ea_dc);
            }
            let count = 10;
            for k in 0..count {
                let (p, q) = (-a + a * 2.0 * k as f32 / count as f32, -a + a * 2.0 * (k as f32 + 1.0) / count as f32);
                let color = [0xd8_78_38, WHITE][k % 2];
                s.face(&[vec3(p, b, 246.0), vec3(q, b, 246.0), vec3(q, b + 56.0, 222.0), vec3(p, b + 56.0, 222.0)], color);
                s.face(&[vec3(p, b + 56.0, 222.0), vec3(q, b + 56.0, 222.0), vec3((p + q) / 2.0, b + 56.0, 212.0)], color);
            }
            s.stand(0.0, 0.0, wall, [w, d, 16.0], 0x34_54_5c);
            let ring = |z: f32, r: f32| [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(p, q)| vec3(p * r * x, q * r * y, z)).to_vec();
            s.rings(&[ring(266.0, 0.94), ring(300.0, 0.3)], 0xd8_78_38);
            // A cup over the roof, for those who come from afar.
            s.turned(0.0, 0.0, 8, &[(300.0, 16.0), (352.0, 26.0), (354.0, 22.0)], WHITE);
            s.turned(0.0, 0.0, 8, &[(314.0, 20.0), (336.0, 24.0)], 0x34_54_5c);
        }
        // A leg of the crane: four posts and what braces them, on a wheel.
        "crane_leg" => {
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                s.stand(a * (x - 5.0), b * (y - 5.0), 26.0, [10.0, 10.0, h - 26.0], YELLOW);
            }
            let count = (h / 84.0) as usize;
            for k in 0..count {
                let (low, high) = (40.0 + k as f32 * (h - 40.0) / count as f32, 40.0 + (k as f32 + 1.0) * (h - 40.0) / count as f32);
                let (p, q) = if k % 2 == 0 { (-1.0, 1.0) } else { (1.0, -1.0) };
                for side in [-1.0f32, 1.0] {
                    s.rod([p * (x - 5.0), side * (y - 3.0), low], [q * (x - 5.0), side * (y - 3.0), high], 2.6, 0xc0_90_2c);
                    s.rod([side * (x - 3.0), p * (y - 5.0), low], [side * (x - 3.0), q * (y - 5.0), high], 2.6, 0xc0_90_2c);
                }
                s.stand(0.0, 0.0, high - 4.0, [w - 2.0, d - 2.0, 6.0], YELLOW);
            }
            s.stand(0.0, 0.0, 8.0, [w + 6.0, d + 6.0, 24.0], IRON);
            for a in [-14.0, 14.0] {
                s.bar([a, -y - 2.0, 11.0], [a, y + 2.0, 11.0], 8, (11.0, 11.0), 0x20_22_26);
            }
            // Stripes where one could walk into it.
            for k in 0..4 {
                s.stand(0.0, 0.0, 60.0 + k as f32 * 24.0, [w + 0.8, d + 0.8, 10.0], if k % 2 == 0 { 0x24_24_28 } else { YELLOW });
            }
        }
        // A beam along its length with a truss in it.
        "crane_beam" => {
            let along = w >= d;
            let (long, deep) = if along { (w, d) } else { (d, w) };
            let at = |a: f32, b: f32, z: f32| if along { [a, b, z] } else { [b, a, z] };
            let (p, q) = (long / 2.0, deep / 2.0);
            for b in [-q + 5.0, q - 5.0] {
                for z in [5.0, h - 5.0] {
                    s.bar(at(-p, b, z), at(p, b, z), 4, (7.0, 7.0), YELLOW);
                }
                let count = (long / (h * 1.1)).round().max(2.0) as usize;
                for k in 0..count {
                    let (from, to) = (-p + long * k as f32 / count as f32, -p + long * (k as f32 + 1.0) / count as f32);
                    let (low, high) = if k % 2 == 0 { (6.0, h - 6.0) } else { (h - 6.0, 6.0) };
                    s.rod(at(from, b, low), at(to, b, high), 3.0, 0xc0_90_2c);
                }
            }
            let steps = (long / 120.0) as usize;
            for k in 0..=steps {
                let a = -p + long * k as f32 / steps as f32;
                s.rod(at(a, -q + 5.0, h - 5.0), at(a, q - 5.0, h - 5.0), 3.0, YELLOW);
                s.rod(at(a, -q + 5.0, 5.0), at(a, q - 5.0, 5.0), 3.0, YELLOW);
            }
        }
        // Where whoever drives the crane sits.
        "crane_cab" => {
            s.stand(0.0, 0.0, 0.0, [w, d, h * 0.34], YELLOW);
            s.stand(0.0, 0.0, h * 0.34, [w - 8.0, d - 8.0, h * 0.5], 0x34_4c_60);
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                s.stand(a * (x - 5.0), b * (y - 5.0), h * 0.34, [9.0, 9.0, h * 0.5], YELLOW);
            }
            s.stand(0.0, 0.0, h * 0.84, [w + 6.0, d + 6.0, h * 0.16], IRON);
        }
        // The box that works it: a lid, a lever and lamps.
        "control" => {
            s.stand(0.0, 0.0, 0.0, [w * 0.5, d * 0.6, h * 0.62], IRON);
            s.soft(0.0, 0.0, h * 0.6, [w, d, h * 0.4], 3.0, YELLOW);
            s.brick([-x + 5.0, y - 1.0, h * 0.66], [x - 5.0, y + 0.8, h - 6.0], 0x24_28_2c);
            s.glow(|s| {
                for (k, color) in [0xf0_50_38, 0xf0_b0_40, 0x60_d8_70].into_iter().enumerate() {
                    s.stand((k as f32 - 1.0) * w * 0.24, y + 1.0, h * 0.86, [5.0, 2.0, 5.0], color);
                }
            });
            s.stand(0.0, y + 1.6, h * 0.7, [8.0, 3.0, 8.0], 0xc8_38_30);
        }
        // The ferry lies with her side to the quay, which is north of her: her bow is west.
        "ferry" => {
            // The foot of it is 0.4 m under the quay. Heights are as the rules' boxes have them.
            let hull = |z: f32, bow: f32, stern: f32, half: f32| -> Vec<Vec3> {
                vec![vec3(-x + bow, 0.0, z), vec3(-x + bow + 330.0, -half, z), vec3(x - stern, -half, z), vec3(x - stern, half, z), vec3(-x + bow + 330.0, half, z)]
            };
            s.rings(&[hull(0.0, 150.0, 60.0, y - 60.0), hull(130.0, 60.0, 20.0, y - 14.0)], 0x9c_38_30);
            s.rings(&[hull(130.0, 60.0, 20.0, y - 14.0), hull(146.0, 52.0, 18.0, y - 12.0)], WHITE);
            s.rings(&[hull(146.0, 52.0, 18.0, y - 12.0), hull(360.0, 0.0, 0.0, y)], 0x2c_4c_68);
            s.rings(&[hull(360.0, 0.0, 0.0, y), hull(372.0, -4.0, -4.0, y + 4.0)], 0xd8_78_38);
            // Two decks of rooms, set in, and the bridge.
            let deck = |s: &mut Shape, x0: f32, x1: f32, half: f32, z0: f32, z1: f32, color: u32| {
                let ring = |z: f32, lean: f32| vec![vec3(x0 + lean, -half + 40.0, z), vec3(x0 + 40.0 + lean, -half, z), vec3(x1, -half, z), vec3(x1, half, z), vec3(x0 + 40.0 + lean, half, z), vec3(x0 + lean, half - 40.0, z)];
                s.rings(&[ring(z0, 0.0), ring(z1, 20.0)], color);
            };
            deck(s, -x + 330.0, x - 150.0, y - 70.0, 372.0, 610.0, WHITE);
            s.brick([-x + 320.0, -y + 50.0, 610.0], [x - 130.0, y - 50.0, 624.0], 0xd8_78_38);
            deck(s, -x + 560.0, x - 420.0, y - 150.0, 624.0, 800.0, WHITE);
            s.brick([-x + 550.0, -y + 134.0, 800.0], [x - 400.0, y - 134.0, 812.0], 0xd8_78_38);
            deck(s, -x + 640.0, -x + 1080.0, y - 170.0, 812.0, 960.0, 0xf0_ea_dc);
            s.glow(|s| {
                s.brick([-x + 652.0, -y + 240.0, 880.0], [-x + 656.0, y - 240.0, 930.0], 0xff_e4_a8);
                for side in [-1.0f32, 1.0] {
                    s.brick([-x + 710.0, side * (y - 170.0), 880.0], [-x + 1040.0, side * (y - 168.6), 930.0], 0xff_e4_a8);
                }
            });
            // Windows along every deck, some of them dark.
            for side in [-1.0f32, 1.0] {
                for (from, to, half, z, tall, step) in [(-x + 420.0, x - 90.0, y + 0.4, 236.0, 62.0, 104.0), (-x + 420.0, x - 190.0, y - 69.0, 450.0, 88.0, 112.0), (-x + 650.0, x - 460.0, y - 149.0, 690.0, 64.0, 96.0)] {
                    for k in 0..((to - from) / step) as usize {
                        let a = from + k as f32 * step;
                        let lit = !odd(k, z as usize).is_multiple_of(4);
                        let corner = ([a, side * half, z], [a + step * 0.62, side * (half + 1.4), z + tall]);
                        s.brick([a - 5.0, side * half, z - 5.0], [a + step * 0.62 + 5.0, side * (half + 0.8), z + tall + 5.0], 0xb0_a8_98);
                        if lit { s.glow(|s| s.brick(corner.0, corner.1, 0xff_d8_90)) } else { s.brick(corner.0, corner.1, 0x34_48_5c) }
                    }
                }
                // Rails along the open decks, and boats in their davits.
                for (from, to, half, z) in [(-x + 330.0, x - 20.0, y - 6.0, 372.0), (-x + 560.0, x - 140.0, y - 56.0, 624.0)] {
                    for k in 0..=((to - from) / 130.0) as usize {
                        let a = from + k as f32 * 130.0;
                        s.stand(a, side * half, z, [4.0, 4.0, 72.0], WHITE);
                    }
                    for up in [36.0, 70.0] {
                        s.brick([from, side * half - 1.6, z + up], [to, side * half + 1.6, z + up + 4.0], WHITE);
                    }
                }
                for k in 0..3 {
                    let a = x - 1240.0 + k as f32 * 330.0;
                    let b = side * (y - 104.0);
                    s.bar([a - 84.0, b, 700.0], [a + 84.0, b, 700.0], 6, (34.0, 34.0), 0xd8_60_30);
                    s.brick([a - 80.0, b - 30.0, 704.0], [a + 80.0, b + 30.0, 728.0], WHITE);
                    for p in [-64.0, 64.0] {
                        s.bar([a + p, side * (y - 146.0), 640.0], [a + p, side * (y - 146.0), 770.0], 4, (5.0, 5.0), WHITE);
                        s.bar([a + p, side * (y - 146.0), 770.0], [a + p, b, 780.0], 4, (5.0, 4.0), WHITE);
                    }
                }
            }
            // Her funnel, with a band, and a mast.
            let ring = |z: f32, a: f32, b: f32, lean: f32| -> Vec<Vec3> {
                (0..8).map(|k| { let (sin, cos) = trig::sin_cos((k as f32 + 0.5) * 0.785); vec3(x - 900.0 + cos * a + lean, sin * b, z) }).collect()
            };
            s.rings(&[ring(812.0, 150.0, 96.0, 0.0), ring(960.0, 136.0, 88.0, 24.0)], 0xd8_78_38);
            s.rings(&[ring(960.0, 138.0, 90.0, 24.0), ring(1020.0, 134.0, 86.0, 34.0)], WHITE);
            s.rings(&[ring(1020.0, 134.0, 86.0, 34.0), ring(1080.0, 128.0, 82.0, 44.0)], 0x2c_4c_68);
            s.bar([-x + 880.0, 0.0, 960.0], [-x + 920.0, 0.0, 1230.0], 6, (9.0, 4.0), WHITE);
            s.bar([-x + 900.0, -90.0, 1110.0], [-x + 900.0, 90.0, 1110.0], 4, (3.0, 3.0), WHITE);
            s.glow(|s| s.ball([-x + 920.0, 0.0, 1236.0], [8.0, 8.0, 8.0], 5, 0xff_50_40));
            // An anchor at her bow.
            s.brick([-x + 190.0, -y + 60.0, 250.0], [-x + 214.0, -y + 74.0, 300.0], IRON);
        }
        // A fast boat, her bow to the east.
        "boat" => {
            let hull = |z: f32, bow: f32, half: f32| vec![vec3(x - bow, 0.0, z), vec3(x * 0.4 - bow * 0.5, half, z), vec3(-x + 8.0, half, z), vec3(-x + 8.0, -half, z), vec3(x * 0.4 - bow * 0.5, -half, z)];
            let deck = 95.0;
            s.rings(&[hull(0.0, 90.0, y * 0.6), hull(deck * 0.62, 24.0, y * 0.94)], 0x9c_38_30);
            s.rings(&[hull(deck * 0.62, 24.0, y * 0.94), hull(deck, 0.0, y)], 0x2c_48_6c);
            s.rings(&[hull(deck, 0.0, y), hull(deck + 5.0, -3.0, y + 2.0)], WHITE);
            s.rings(&[hull(deck + 5.0, 60.0, y - 24.0), hull(deck + 5.6, 60.0, y - 24.0)], 0xb0_80_50);
            // Her cabin.
            let (from, to) = (-x * 0.5, x * 0.24);
            let ring = |z: f32, lean: f32| vec![vec3(from, -y + 38.0, z), vec3(to - lean, -y + 38.0, z), vec3(to - lean, y - 38.0, z), vec3(from, y - 38.0, z)];
            s.rings(&[ring(deck + 5.0, 0.0), ring(deck + 48.0, 10.0)], WHITE);
            s.rings(&[ring(deck + 48.0, 10.0), ring(h - 12.0, 44.0)], 0x34_4c_60);
            let over = |z: f32| vec![vec3(from - 10.0, -y + 32.0, z), vec3(to - 28.0, -y + 32.0, z), vec3(to - 28.0, y - 32.0, z), vec3(from - 10.0, y - 32.0, z)];
            s.rings(&[over(h - 12.0), over(h)], WHITE);
            s.bar([from + 20.0, 0.0, h], [from + 6.0, 0.0, h + 90.0], 4, (3.0, 1.0), WHITE);
            s.glow(|s| {
                s.stand(x * 0.72, -7.0, deck + 6.0, [8.0, 7.0, 7.0], 0x50_e0_80);
                s.stand(x * 0.72, 7.0, deck + 6.0, [8.0, 7.0, 7.0], 0xf0_50_40);
            });
            for k in 0..3 {
                let a = -x * 0.7 + k as f32 * x * 0.5;
                s.bar([a, -y - 4.0, deck - 40.0], [a, -y - 4.0, deck - 4.0], 6, (9.0, 9.0), 0xf0_ea_dc);
            }
            for b in [-26.0, 26.0] {
                s.soft(-x + 4.0, b, deck * 0.5, [34.0, 30.0, 74.0], 7.0, 0x24_28_30);
            }
        }
        // Boards with rails from the quay to the ferry's door.
        "gangway" => {
            s.stand(0.0, 0.0, 0.0, [w - 10.0, d, h], 0x8c_94_98);
            for k in 0..(d / 30.0) as usize {
                s.stand(0.0, -y + 15.0 + k as f32 * 30.0, h, [w - 24.0, 5.0, 2.0], 0x5c_64_6a);
            }
            for side in [-1.0f32, 1.0] {
                for k in 0..4 {
                    s.stand(side * (x - 7.0), -y + 6.0 + k as f32 * (d - 12.0) / 3.0, h, [5.0, 5.0, 96.0], WHITE);
                }
                for z in [48.0, 94.0] {
                    s.brick([side * (x - 9.0), -y, h + z], [side * (x - 5.0), y, h + z + 5.0], WHITE);
                }
                s.brick([side * (x - 7.6), -y + 10.0, h + 10.0], [side * (x - 6.4), y - 10.0, h + 44.0], 0xd8_78_38);
            }
        }
        // The great wheel of a cable car at the ceiling, and what holds it.
        "bullwheel" => {
            s.pole(0.0, 0.0, 20.0, h + 30.0, 9.0, 0x5c_64_6c);
            for k in 0..14 {
                let at = |k: usize, r: f32, z: f32| {
                    let (sin, cos) = trig::sin_cos(k as f32 / 14.0 * std::f32::consts::TAU);
                    [cos * r, sin * r, z]
                };
                s.bar(at(k, x, 26.0), at(k + 1, x, 26.0), 4, (9.0, 9.0), 0xb0_44_38);
                if k % 2 == 0 {
                    s.bar([0.0, 0.0, 26.0], at(k, x, 26.0), 4, (5.0, 4.0), 0x8c_38_30);
                }
            }
        }
        _ => return false,
    }
    true
}
