//! Pictures, posters and what stands on plinths.

use engine::prelude::*;

use super::furniture::odd;
use super::shape::Shape;

const GOLD: u32 = 0xb0_84_3c;
const BRONZE: u32 = 0x8c_68_34;
const PATINA: u32 = 0x5c_84_74;
const MARBLE: u32 = 0xd8_d4_c8;

/// Draws in a picture: across and up are 0 to 1.
struct Canvas<'a> {
    s: &'a mut Shape,
    wide: f32,
    tall: f32,
    /// How far out the next thing lies, so that it is over the last.
    out: f32,
}

impl Canvas<'_> {
    fn shape(&mut self, points: &[(f32, f32)], color: u32) {
        self.out += 0.05;
        let corners: Vec<Vec3> = (points.iter()).map(|&(a, b)| vec3((a.clamp(0.0, 1.0) - 0.5) * self.wide, self.out, b.clamp(0.0, 1.0) * self.tall)).collect();
        self.s.face(&corners, color);
    }

    fn block(&mut self, (a, b): (f32, f32), (p, q): (f32, f32), color: u32) {
        self.shape(&[(a, b), (p, b), (p, q), (a, q)], color);
    }

    fn round(&mut self, (a, b): (f32, f32), r: f32, color: u32) {
        let across = r * self.tall / self.wide;
        let points: Vec<(f32, f32)> = (0..9)
            .map(|k| {
                let (sin, cos) = trig::sin_cos(k as f32 / 9.0 * std::f32::consts::TAU);
                (a + cos * across, b + sin * r)
            })
            .collect();
        self.shape(&points, color);
    }

    fn paint(&mut self, number: usize) {
        match number % 16 {
            // Mountains over a lake, at evening.
            0 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0xe8_b0_7c);
                self.round((0.7, 0.68), 0.12, 0xf8_e4_b0);
                self.shape(&[(0.0, 0.34), (0.22, 0.78), (0.4, 0.5), (0.58, 0.7), (1.0, 0.34)], 0x6c_5c_7c);
                self.shape(&[(0.3, 0.34), (0.66, 0.6), (1.0, 0.34)], 0x4c_44_63);
                self.block((0.0, 0.0), (1.0, 0.34), 0x8c_70_80);
                self.block((0.56, 0.12), (0.84, 0.16), 0xf0_cc_98);
                self.block((0.1, 0.2), (0.4, 0.23), 0xc0_94_8c);
            }
            // A lady in a hat.
            1 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0x3c_4c_44);
                self.shape(&[(0.16, 0.0), (0.3, 0.36), (0.7, 0.36), (0.86, 0.0)], 0x7c_28_34);
                self.block((0.44, 0.32), (0.56, 0.46), 0xc8_98_78);
                self.round((0.5, 0.56), 0.15, 0xd8_a8_84);
                self.shape(&[(0.3, 0.4), (0.33, 0.7), (0.42, 0.66), (0.38, 0.44)], 0x34_20_1c);
                self.shape(&[(0.7, 0.4), (0.67, 0.7), (0.58, 0.66), (0.62, 0.44)], 0x34_20_1c);
                self.shape(&[(0.14, 0.66), (0.34, 0.72), (0.66, 0.72), (0.88, 0.62), (0.5, 0.64)], 0x20_24_30);
                self.shape(&[(0.34, 0.7), (0.4, 0.9), (0.62, 0.9), (0.67, 0.7)], 0x20_24_30);
                self.block((0.36, 0.7), (0.65, 0.75), 0xc8_a0_48);
                self.block((0.46, 0.49), (0.55, 0.505), 0xa0_40_3c);
            }
            // A ship on a rough sea.
            2 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0x9c_b4_bc);
                self.shape(&[(0.0, 0.7), (0.4, 0.86), (1.0, 0.74), (1.0, 1.0), (0.0, 1.0)], 0x74_88_94);
                self.shape(&[(0.3, 0.34), (0.36, 0.2), (0.66, 0.2), (0.76, 0.38)], 0x5c_38_28);
                self.block((0.5, 0.34), (0.515, 0.86), 0x3c_28_20);
                self.shape(&[(0.49, 0.4), (0.49, 0.82), (0.3, 0.44)], 0xf0_e4_cc);
                self.shape(&[(0.53, 0.38), (0.53, 0.84), (0.74, 0.44)], 0xe0_d0_b0);
                self.shape(&[(0.0, 0.0), (0.0, 0.3), (0.2, 0.22), (0.42, 0.28), (0.62, 0.2), (0.84, 0.3), (1.0, 0.22), (1.0, 0.0)], 0x34_5c_6c);
                self.shape(&[(0.0, 0.0), (0.0, 0.14), (0.3, 0.1), (0.6, 0.15), (1.0, 0.08), (1.0, 0.0)], 0x24_48_58);
            }
            // Fruit on a table.
            3 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0x4c_38_30);
                self.block((0.0, 0.0), (1.0, 0.32), 0x94_64_40);
                self.shape(&[(0.08, 0.0), (0.2, 0.36), (0.62, 0.3), (0.66, 0.0)], 0xe0_d8_c4);
                self.block((0.68, 0.24), (0.8, 0.6), 0x34_60_4c);
                self.block((0.72, 0.6), (0.76, 0.78), 0x34_60_4c);
                self.round((0.32, 0.4), 0.11, 0xc8_50_34);
                self.round((0.46, 0.42), 0.12, 0xd8_a0_40);
                self.round((0.4, 0.54), 0.1, 0x8c_9c_44);
                self.round((0.56, 0.36), 0.07, 0x6c_34_54);
            }
            // Circles.
            4 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0xe4_d8_c0);
                self.round((0.36, 0.56), 0.34, 0xc8_4c_38);
                self.round((0.36, 0.56), 0.22, 0xe4_d8_c0);
                self.round((0.36, 0.56), 0.13, 0x24_38_58);
                self.round((0.72, 0.3), 0.18, 0xd8_a0_40);
                self.block((0.62, 0.62), (0.92, 0.67), 0x24_2c_38);
                self.block((0.74, 0.5), (0.78, 0.9), 0x24_2c_38);
            }
            // Fields of color.
            5 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0xa8_3c_34);
                self.block((0.08, 0.56), (0.92, 0.92), 0xd8_7c_40);
                self.block((0.08, 0.32), (0.92, 0.5), 0x5c_24_30);
                self.block((0.08, 0.07), (0.92, 0.27), 0xe0_a8_58);
            }
            // The harbor by night.
            6 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0x24_30_54);
                self.round((0.24, 0.78), 0.09, 0xf4_ec_c8);
                for (a, b, h) in [(0.04, 0.2, 0.6), (0.22, 0.34, 0.5), (0.36, 0.52, 0.68), (0.54, 0.7, 0.54), (0.72, 0.94, 0.62)] {
                    self.block((a, 0.3), (b, h), 0x18_1e_34);
                    self.block((a + 0.04, h - 0.12), (a + 0.07, h - 0.06), 0xf0_c0_60);
                    self.block((b - 0.06, h - 0.22), (b - 0.03, h - 0.16), 0xf0_c0_60);
                }
                self.block((0.0, 0.0), (1.0, 0.3), 0x2c_44_68);
                self.block((0.18, 0.12), (0.3, 0.15), 0xf0_e0_a8);
                self.block((0.5, 0.2), (0.62, 0.22), 0xd8_a8_58);
            }
            // A horse.
            7 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0xb8_9c_63);
                self.block((0.0, 0.0), (1.0, 0.24), 0x6c_74_44);
                self.shape(&[(0.24, 0.4), (0.26, 0.6), (0.62, 0.62), (0.68, 0.42)], 0x6c_3c_28);
                for a in [0.26, 0.34, 0.57, 0.63] {
                    self.block((a, 0.12), (a + 0.04, 0.42), 0x5c_32_22);
                }
                self.shape(&[(0.56, 0.56), (0.7, 0.86), (0.8, 0.82), (0.68, 0.5)], 0x6c_3c_28);
                self.shape(&[(0.7, 0.88), (0.9, 0.68), (0.86, 0.62), (0.7, 0.72)], 0x6c_3c_28);
                self.shape(&[(0.56, 0.62), (0.68, 0.9), (0.64, 0.6)], 0x2c_1c_18);
                self.shape(&[(0.25, 0.58), (0.12, 0.3), (0.2, 0.32)], 0x2c_1c_18);
            }
            // Lines and squares.
            8 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0xf0_ea_dc);
                self.block((0.0, 0.62), (0.34, 1.0), 0xc8_40_34);
                self.block((0.78, 0.0), (1.0, 0.24), 0x2c_50_84);
                self.block((0.38, 0.0), (0.74, 0.16), 0xe0_b0_40);
                for a in [0.34, 0.74] {
                    self.block((a, 0.0), (a + 0.04, 1.0), 0x24_24_28);
                }
                for (b, from) in [(0.58, 0.0), (0.24, 0.74), (0.16, 0.34)] {
                    self.block((from, b), (1.0, b + 0.045), 0x24_24_28);
                }
            }
            // A vase of flowers.
            9 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0x5c_7c_84);
                self.block((0.0, 0.0), (1.0, 0.2), 0xb0_90_63);
                self.shape(&[(0.38, 0.14), (0.32, 0.36), (0.44, 0.46), (0.58, 0.46), (0.68, 0.36), (0.62, 0.14)], 0xe0_d8_c4);
                for (a, b, color) in [(0.36, 0.62, 0xd8_60_44), (0.52, 0.76, 0xf0_d8_90), (0.66, 0.62, 0xd8_80_90), (0.48, 0.58, 0xf0_ea_dc), (0.26, 0.76, 0xe0_a8_48), (0.74, 0.8, 0xc8_50_40)] {
                    self.shape(&[(0.49, 0.44), (a, b), (0.52, 0.44)], 0x3c_64_44);
                    self.round((a, b), 0.085, color);
                    self.round((a, b), 0.03, 0x5c_3c_28);
                }
            }
            // A gentleman of the house.
            10 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0x54_34_2c);
                self.shape(&[(0.12, 0.0), (0.24, 0.34), (0.76, 0.34), (0.88, 0.0)], 0x24_28_34);
                self.shape(&[(0.42, 0.34), (0.5, 0.06), (0.58, 0.34)], 0xe8_e0_d0);
                self.shape(&[(0.48, 0.3), (0.5, 0.1), (0.53, 0.3)], 0x8c_2c_34);
                self.block((0.42, 0.42), (0.58, 0.72), 0xc8_98_78);
                self.block((0.39, 0.66), (0.61, 0.78), 0x9c_94_8c);
                self.shape(&[(0.42, 0.5), (0.45, 0.38), (0.55, 0.38), (0.58, 0.5)], 0x9c_94_8c);
                self.block((0.45, 0.6), (0.48, 0.62), 0x20_1c_1c);
                self.block((0.53, 0.6), (0.56, 0.62), 0x20_1c_1c);
            }
            // Birches in snow.
            11 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0xa8_b8_c8);
                self.shape(&[(0.0, 0.0), (0.0, 0.34), (0.5, 0.42), (1.0, 0.3), (1.0, 0.0)], 0xe8_ec_f0);
                for (k, a) in [0.12f32, 0.3, 0.44, 0.66, 0.84].into_iter().enumerate() {
                    self.block((a, 0.2 + (k % 2) as f32 * 0.08), (a + 0.05, 1.0), 0xf0_ec_e4);
                    for j in 0..4 {
                        self.block((a, 0.4 + j as f32 * 0.15 + k as f32 * 0.02), (a + 0.03, 0.42 + j as f32 * 0.15 + k as f32 * 0.02), 0x34_30_34);
                    }
                }
                self.round((0.56, 0.38), 0.05, 0xc8_48_38);
            }
            // Triangles.
            12 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0x24_44_50);
                for (k, (a, b)) in [(0.1, 0.1), (0.4, 0.1), (0.7, 0.1), (0.25, 0.5), (0.55, 0.5)].into_iter().enumerate() {
                    self.shape(&[(a, b), (a + 0.28, b), (a + 0.14, b + 0.36)], [0xe0_a8_48, 0xd8_60_40, 0xe4_d8_c0, 0x5c_94_8c, 0xd8_80_70][k]);
                }
            }
            // A street in the rain.
            13 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0xb0_a4_9c);
                self.shape(&[(0.0, 0.2), (0.0, 1.0), (0.3, 0.74), (0.42, 0.34)], 0x6c_60_6c);
                self.shape(&[(1.0, 0.2), (1.0, 0.94), (0.72, 0.7), (0.58, 0.34)], 0x7c_58_54);
                self.shape(&[(0.0, 0.0), (0.0, 0.2), (0.42, 0.36), (0.58, 0.36), (1.0, 0.2), (1.0, 0.0)], 0x54_58_63);
                self.block((0.44, 0.14), (0.5, 0.36), 0x24_24_2c);
                self.shape(&[(0.36, 0.38), (0.47, 0.52), (0.58, 0.38)], 0xc8_3c_34);
                self.block((0.12, 0.5), (0.18, 0.62), 0xf0_c8_70);
                self.block((0.82, 0.46), (0.88, 0.58), 0xf0_c8_70);
            }
            // A bird, a kestrel, on the wind.
            14 => {
                self.block((0.0, 0.0), (1.0, 1.0), 0x7c_a4_b8);
                self.shape(&[(0.0, 0.0), (0.0, 0.2), (0.3, 0.34), (0.6, 0.16), (1.0, 0.3), (1.0, 0.0)], 0xe0_e4_e8);
                self.shape(&[(0.5, 0.5), (0.1, 0.8), (0.3, 0.5)], 0xa0_5c_34);
                self.shape(&[(0.5, 0.5), (0.9, 0.86), (0.72, 0.52)], 0xb8_70_40);
                self.shape(&[(0.42, 0.5), (0.54, 0.64), (0.6, 0.52), (0.46, 0.28)], 0x8c_4c_2c);
                self.round((0.57, 0.63), 0.05, 0xc8_a0_78);
            }
            // Waves of color.
            _ => {
                self.block((0.0, 0.0), (1.0, 1.0), 0xf0_d8_a8);
                for (k, color) in [0xe0_90_50, 0xc8_54_48, 0x7c_38_54, 0x34_30_54].into_iter().enumerate() {
                    let up = 0.8 - k as f32 * 0.2;
                    self.shape(&[(0.0, 0.0), (0.0, up), (0.25, up + 0.1), (0.5, up), (0.75, up - 0.1), (1.0, up), (1.0, 0.0)], color);
                }
            }
        }
    }
}

fn picture(s: &mut Shape, number: usize, w: f32, y: f32, h: f32, edge: f32) {
    s.put([0.0, 0.0, edge], 0.0, |s| {
        Canvas { s, wide: w - edge * 2.0, tall: h - edge * 2.0, out: y }.paint(number);
    });
}

pub fn make(s: &mut Shape, kind: &str, paint: usize, [w, d, h]: [f32; 3]) -> bool {
    let (x, y) = (w / 2.0, d / 2.0);
    match kind {
        // In a frame of gold, of black or of dark wood, each with a mount or none.
        "picture" => {
            let (frame, inner) = [(GOLD, 0x8c_64_2c), (0x24_24_28, 0xe8_e0_d0), (0x5c_38_24, GOLD), (GOLD, 0xe8_e0_d0)][paint / 2 % 4];
            // The frame is a hand wider than what it holds.
            let (a, b) = (x + 9.0, h + 9.0);
            s.brick([-a, -y, -9.0], [a, -y + 2.0, b], inner);
            for (low, high) in [([-a, -9.0], [a, 0.0]), ([-a, h], [a, b]), ([-a, 0.0], [-x, h]), ([x, 0.0], [a, h])] {
                s.brick([low[0], -y, low[1]], [high[0], y + 1.0, high[1]], frame);
            }
            if frame == GOLD {
                for (a, z) in [(-a, -9.0), (a - 11.0, -9.0), (-a, b - 11.0), (a - 11.0, b - 11.0)] {
                    s.brick([a - 1.0, -y, z - 1.0], [a + 12.0, y + 2.0, z + 12.0], 0xc4_98_4c);
                }
            }
            let mount = if inner == 0xe8_e0_d0 { 7.0 } else { 2.5 };
            picture(s, paint, w, -y + 2.2, h, mount);
        }
        // Printed, for the ferries and what is on in town.
        "poster" => {
            s.brick([-x, -y, 0.0], [x, y * 0.4, h], 0x34_44_4c);
            s.brick([-x + 3.0, -y, 3.0], [x - 3.0, y * 0.6, h - 3.0], 0xf0_e8_d4);
            s.put([0.0, 0.0, h * 0.24], 0.0, |s| Canvas { s, wide: w - 12.0, tall: h * 0.7, out: y * 0.62 }.paint([0, 2, 6, 14, 15, 5, 4][paint % 7]));
            s.brick([-x + 8.0, y * 0.5, h * 0.13], [x - 8.0, y * 0.7, h * 0.2], [0xc8_48_34, 0x2c_5c_6c, 0x24_30_54][paint % 3]);
            s.brick([-x + 8.0, y * 0.5, h * 0.06], [x * 0.3, y * 0.7, h * 0.1], 0x50_58_60);
        }
        // Something on a plinth: a head, a ring, a horse, a bird, a pot, a knot.
        "sculpture" => {
            let tall = h - 100.0;
            // The plinth of the rules: 1 m high.
            s.stand(0.0, 0.0, 0.0, [w, d, 12.0], 0xa8_a4_9c);
            s.stand(0.0, 0.0, 12.0, [w - 8.0, d - 8.0, 80.0], MARBLE);
            s.stand(0.0, 0.0, 92.0, [w, d, 8.0], 0xc4_c0_b4);
            s.stand(0.0, y - 3.0, 62.0, [20.0, 1.0, 9.0], GOLD);
            let r = 20.0;
            let f = tall / 70.0;
            match paint % 7 {
                0 => {
                    s.turned(0.0, 0.0, 8, &[(100.0, 14.0), (106.0, 12.0), (110.0, 7.0)], BRONZE);
                    s.turned(0.0, 0.0, 8, &[(110.0, 17.0), (110.0 + 20.0 * f, 22.0), (110.0 + 26.0 * f, 8.0), (110.0 + 34.0 * f, 7.0)], BRONZE);
                    s.ball([0.0, 1.0, 100.0 + tall * 0.76], [10.5, 12.5, 15.0], 8, 0x9c_78_40);
                    s.ball([0.0, -3.0, 100.0 + tall * 0.86], [11.5, 11.5, 10.0], 7, BRONZE);
                    s.stand(0.0, 13.0, 100.0 + tall * 0.7, [3.0, 4.0, 7.0], 0x9c_78_40);
                }
                1 => {
                    s.stand(0.0, 0.0, 100.0, [22.0, 14.0, 6.0], 0x34_34_38);
                    for k in 0..12 {
                        let at = |k: usize| {
                            let (sin, cos) = trig::sin_cos(k as f32 / 12.0 * std::f32::consts::TAU);
                            [cos * tall * 0.36, sin * 5.0, 106.0 + tall * 0.42 + sin * tall * 0.36]
                        };
                        s.bar(at(k), at(k + 1), 5, (6.0, 6.0), if k % 2 == 0 { PATINA } else { 0x6c_94_84 });
                    }
                }
                2 => {
                    // A horse's head.
                    s.stand(0.0, 0.0, 100.0, [r * 1.3, r * 1.1, 7.0], 0x34_34_38);
                    let z = 107.0;
                    s.bar([-6.0, 0.0, z], [2.0, 0.0, z + tall * 0.52], 6, (13.0, 8.0), MARBLE);
                    s.bar([0.0, 0.0, z + tall * 0.56], [19.0, 0.0, z + tall * 0.32], 6, (8.5, 5.0), MARBLE);
                    for side in [-1.0, 1.0] {
                        s.bar([-1.0, side * 4.0, z + tall * 0.6], [-2.0, side * 5.0, z + tall * 0.78], 3, (3.0, 0.4), MARBLE);
                    }
                    for k in 0..5 {
                        s.stand(-10.0 + k as f32 * 1.4, 0.0, z + 8.0 + k as f32 * tall * 0.11, [7.0, 4.0, tall * 0.1], 0xb8_b4_a8);
                    }
                }
                3 => {
                    // A bird with its wings up.
                    s.turned(0.0, 0.0, 6, &[(100.0, 13.0), (108.0, 9.0)], 0x5c_54_4c);
                    let z = 108.0;
                    s.bar([0.0, -8.0, z + tall * 0.12], [0.0, 8.0, z + tall * 0.46], 6, (4.0, 9.0), BRONZE);
                    s.ball([0.0, 12.0, z + tall * 0.56], [6.0, 7.0, 6.0], 6, 0x9c_78_40);
                    s.bar([0.0, 17.0, z + tall * 0.56], [0.0, 23.0, z + tall * 0.5], 4, (2.4, 0.4), GOLD);
                    for side in [-1.0f32, 1.0] {
                        let at = |a: f32, b: f32, up: f32| vec3(side * a, b, z + tall * up);
                        s.face(&[at(5.0, 4.0, 0.42), at(26.0, 0.0, 0.8), at(20.0, -8.0, 0.5)], BRONZE);
                        s.face(&[at(5.0, 4.0, 0.42), at(20.0, -8.0, 0.5), at(5.0, -7.0, 0.26)], 0x9c_78_40);
                        s.face(&[at(26.0, 0.0, 0.8), at(31.0, -6.0, 0.9), at(20.0, -8.0, 0.5)], 0x7c_5a_2c);
                    }
                    s.face(&[vec3(-5.0, -8.0, z + tall * 0.12), vec3(5.0, -8.0, z + tall * 0.12), vec3(7.0, -22.0, z), vec3(-7.0, -22.0, z)], 0x7c_5a_2c);
                }
                4 => {
                    // An old pot with bands.
                    let cut = |a: f32, r: f32| (100.0 + tall * a, r);
                    s.turned(0.0, 0.0, 10, &[cut(0.0, 8.0), cut(0.1, 9.0), cut(0.42, 20.0), cut(0.66, 18.0), cut(0.82, 8.0), cut(0.94, 8.0), cut(1.0, 11.0)], 0xb0_60_3c);
                    s.turned(0.0, 0.0, 10, &[cut(0.44, 20.6), cut(0.54, 20.2)], 0x28_20_20);
                    s.turned(0.0, 0.0, 10, &[cut(0.6, 19.6), cut(0.63, 19.0)], 0xe0_c0_88);
                    for side in [-1.0, 1.0] {
                        s.bar([side * 8.0, 0.0, 100.0 + tall * 0.9], [side * 21.0, 0.0, 100.0 + tall * 0.8], 4, (2.0, 2.0), 0x28_20_20);
                        s.bar([side * 21.0, 0.0, 100.0 + tall * 0.8], [side * 18.0, 0.0, 100.0 + tall * 0.6], 4, (2.0, 2.0), 0x28_20_20);
                    }
                }
                5 => {
                    // Three blocks that lean on each other.
                    for (z, turn, lean, color) in [(0.0, 0.3f32, 0.12f32, 0x34_54_78), (0.3, -0.5, -0.2, 0xd8_a0_40), (0.62, 0.8, 0.3, 0xc8_4c_38)] {
                        s.lay([0.0, 0.0, 100.0 + tall * z], Turn3::about_z(turn) * Turn3::about(vec3(1.0, 0.0, 0.0), lean), |s| {
                            s.stand(0.0, 0.0, 0.0, [24.0, 18.0, tall * 0.34], color);
                        });
                    }
                }
                _ => {
                    // A figure that dances.
                    s.turned(0.0, 0.0, 7, &[(100.0, 12.0), (105.0, 11.0)], 0x5c_54_4c);
                    let z = |a: f32| 105.0 + tall * a;
                    s.bar([0.0, 0.0, z(0.0)], [2.0, 0.0, z(0.42)], 5, (2.4, 4.4), PATINA);
                    s.bar([2.0, 0.0, z(0.42)], [-18.0, 4.0, z(0.3)], 5, (4.4, 2.0), PATINA);
                    s.bar([2.0, 0.0, z(0.42)], [5.0, 0.0, z(0.7)], 5, (5.0, 6.0), 0x6c_94_84);
                    s.ball([7.0, 0.0, z(0.82)], [5.0, 5.0, 6.0], 6, 0x6c_94_84);
                    s.bar([5.0, -4.0, z(0.68)], [22.0, -10.0, z(0.9)], 4, (2.4, 1.4), PATINA);
                    s.bar([5.0, 4.0, z(0.68)], [-10.0, 12.0, z(0.84)], 4, (2.4, 1.4), PATINA);
                }
            }
        }
        // What stands in the middle of the great hall: a rider on a round of steps.
        "monument" => {
            s.turned(0.0, 0.0, 12, &[(0.0, x), (18.0, x), (18.1, x - 14.0), (36.0, x - 14.0)], 0xb8_b4_a8);
            s.stand(0.0, 0.0, 36.0, [106.0, 134.0, 34.0], MARBLE);
            s.stand(0.0, 0.0, 70.0, [96.0, 124.0, 8.0], 0xa8_a4_9c);
            s.stand(0.0, 66.0, 44.0, [44.0, 3.0, 16.0], GOLD);
            let z = 78.0;
            // The horse rears toward the south.
            s.bar([0.0, -34.0, z + 58.0], [0.0, 26.0, z + 96.0], 8, (19.0, 17.0), BRONZE);
            for side in [-1.0f32, 1.0] {
                s.bar([side * 9.0, -36.0, z + 52.0], [side * 11.0, -44.0, z + 26.0], 5, (8.0, 5.0), BRONZE);
                s.bar([side * 11.0, -44.0, z + 26.0], [side * 12.0, -30.0, z], 5, (5.0, 4.0), BRONZE);
                s.bar([side * 8.0, 26.0, z + 86.0], [side * 11.0, 50.0, z + 80.0 + side * 8.0], 5, (6.0, 4.0), BRONZE);
                s.bar([side * 11.0, 50.0, z + 80.0 + side * 8.0], [side * 11.0, 46.0, z + 58.0 + side * 8.0], 5, (4.0, 3.0), BRONZE);
            }
            s.bar([0.0, 22.0, z + 98.0], [0.0, 42.0, z + 132.0], 6, (13.0, 8.0), BRONZE);
            s.bar([0.0, 38.0, z + 134.0], [0.0, 62.0, z + 122.0], 6, (8.0, 5.0), 0x9c_78_40);
            s.bar([0.0, -50.0, z + 62.0], [0.0, -64.0, z + 24.0], 4, (6.0, 2.0), 0x6c_50_28);
            for k in 0..4 {
                s.stand(0.0, 18.0 + k as f32 * 6.0, z + 108.0 + k as f32 * 8.0, [5.0, 9.0, 13.0], 0x6c_50_28);
            }
            // Whoever rides it.
            s.bar([0.0, -8.0, z + 88.0], [0.0, -4.0, z + 134.0], 6, (13.0, 15.0), 0x9c_78_40);
            s.ball([0.0, -2.0, z + 150.0], [9.0, 10.0, 11.0], 7, 0x9c_78_40);
            for side in [-1.0f32, 1.0] {
                s.bar([side * 14.0, -6.0, z + 94.0], [side * 22.0, 14.0, z + 66.0], 5, (7.0, 4.0), 0x9c_78_40);
            }
            s.bar([14.0, -4.0, z + 130.0], [24.0, 12.0, z + 160.0], 5, (5.0, 3.5), 0x9c_78_40);
            s.bar([24.0, 12.0, z + 160.0], [26.0, 30.0, z + 190.0], 4, (2.0, 0.6), 0xc0_9c_5c);
            s.bar([-14.0, -4.0, z + 128.0], [-10.0, 22.0, z + 112.0], 5, (5.0, 3.5), 0x9c_78_40);
            let cape = [vec3(-13.0, -12.0, z + 134.0), vec3(13.0, -12.0, z + 134.0), vec3(20.0, -46.0, z + 96.0), vec3(-16.0, -52.0, z + 100.0)];
            s.face(&cape, 0x6c_50_28);
        }
        // A picture not yet hung, against a wall, in its paper.
        "leaning" => {
            s.lay([0.0, y - 4.0, 0.0], Turn3::about(vec3(1.0, 0.0, 0.0), 0.16), |s| {
                s.brick([-x, -4.0, 0.0], [x, 0.0, h], [0xb8_90_5c, 0xd0_c8_b4][paint % 2]);
                if paint.is_multiple_of(2) {
                    s.brick([-x * 0.1, 0.0, 0.0], [x * 0.1, 0.8, h], 0x8c_64_3c);
                    s.brick([-x, 0.0, h * 0.44], [x, 0.8, h * 0.54], 0x8c_64_3c);
                } else {
                    s.put([0.0, 0.0, 5.0], 0.0, |s| Canvas { s, wide: w - 10.0, tall: h - 10.0, out: 0.6 }.paint(paint / 2 + odd(paint, 1) % 5));
                }
            });
        }
        _ => return false,
    }
    true
}
