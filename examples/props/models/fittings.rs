//! What lies on tables, hangs on walls and under ceilings, and lies on floors.

use engine::prelude::*;

use super::furniture::{books, chair, odd};
use super::shape::Shape;

const BRASS: u32 = 0xc0_94_40;
const IRON: u32 = 0x34_38_40;
const LIGHT: u32 = 0xff_e4_b0;
const LEAF: [u32; 3] = [0x3c_7c_44, 0x4c_94_50, 0x2e_64_3c];

pub fn make(s: &mut Shape, kind: &str, paint: usize, [w, d, h]: [f32; 3]) -> bool {
    let (x, y) = (w / 2.0, d / 2.0);
    match kind {
        // On tables and shelves.
        "lamp" => {
            let shade = [0x3c_7c_5c, 0xd8_b0_70, 0xb0_50_40][paint % 3];
            s.turned(0.0, 0.0, 7, &[(0.0, w * 0.32), (2.0, w * 0.3), (4.0, 2.0), (h * 0.55, 1.6)], BRASS);
            s.turned(0.0, 0.0, 8, &[(h * 0.5, x), (h, w * 0.26)], shade);
            s.glow(|s| s.turned(0.0, 0.0, 8, &[(h * 0.48, w * 0.44), (h * 0.5, w * 0.46)], LIGHT));
        }
        "books" => books(s, (-x, x), y, 0.0, h, paint * 7 + 1),
        "pile" => {
            for k in 0..(h / 4.0) as usize {
                let pick = odd(k, paint);
                s.put([(pick % 3) as f32 - 1.0, 0.0, k as f32 * 4.0], (pick / 8 % 7) as f32 * 0.08 - 0.24, |s| {
                    s.stand(0.0, 0.0, 0.0, [w - 3.0, d - 3.0, 3.8], [0x8c_34_30, 0x34_50_70, 0x4c_6c_48, 0xc0_90_48, 0xd0_c4_a8][pick / 64 % 5]);
                });
            }
        }
        "papers" => {
            for k in 0..4 {
                let turn = (odd(k, paint) % 9) as f32 * 0.12 - 0.5;
                s.put([(k as f32 - 1.5) * w * 0.16, (k % 2) as f32 * d * 0.2 - d * 0.1, k as f32 * 0.35], turn, |s| {
                    s.stand(0.0, 0.0, 0.0, [w * 0.42, d * 0.7, 0.4], [0xf0_ea_dc, 0xe0_d8_c4, 0xf4_f0_e8, 0xc8_d8_dc][k]);
                });
            }
        }
        "screen" => {
            s.stand(0.0, -2.0, 0.0, [w * 0.4, d * 0.8, 2.0], IRON);
            s.stand(0.0, -3.0, 2.0, [4.0, 3.0, h * 0.3], IRON);
            s.stand(0.0, 0.0, h * 0.25, [w, 4.0, h * 0.75], IRON);
            let glow = [0x5c_9c_b8, 0x88_c0_98, 0xd8_b0_70][paint % 3];
            s.glow(|s| s.brick([-x + 2.5, 2.0, h * 0.25 + 3.0], [x - 2.5, 2.6, h - 3.0], glow));
        }
        "globe" => {
            s.turned(0.0, 0.0, 7, &[(0.0, x * 0.7), (3.0, x * 0.6), (4.0, 2.0), (h * 0.24, 2.0)], 0x5c_3a_28);
            s.ball([0.0, 0.0, h * 0.6], [x * 0.86, x * 0.86, x * 0.86], 8, 0x3c_74_90);
            for (a, z) in [(0.4, 0.66), (2.2, 0.56), (4.1, 0.7)] {
                let (sin, cos) = trig::sin_cos(a);
                s.ball([cos * x * 0.62, sin * x * 0.62, h * z], [x * 0.3, x * 0.3, x * 0.26], 5, 0x6c_90_4c);
            }
            s.bar([-x * 0.5, 0.0, h * 0.2], [-x * 0.98, 0.0, h * 0.6], 4, (1.4, 1.4), BRASS);
            s.bar([-x * 0.98, 0.0, h * 0.6], [-x * 0.4, 0.0, h * 0.98], 4, (1.4, 1.4), BRASS);
        }
        "vase" => {
            let color = [0x34_60_78, 0xd8_cc_b4, 0xb0_54_3c][paint % 3];
            s.turned(0.0, 0.0, 7, &[(0.0, w * 0.16), (h * 0.16, w * 0.26), (h * 0.34, w * 0.2), (h * 0.42, w * 0.13), (h * 0.46, w * 0.17)], color);
            let bloom = [[0xe8_90_70, 0xf0_d0_c0], [0xc8_4c_48, 0xe8_a0_58], [0xe0_d0_f0, 0xa8_80_c0]][paint % 3];
            for k in 0..9 {
                let angle = k as f32 * 2.4;
                let (sin, cos) = trig::sin_cos(angle);
                let out = x * (0.25 + (k % 3) as f32 * 0.24);
                let up = h * (0.94 - (k % 3) as f32 * 0.1);
                s.bar([0.0, 0.0, h * 0.42], [cos * out, sin * out, up], 3, (0.7, 0.7), LEAF[0]);
                s.ball([cos * out, sin * out, up], [w * 0.1, w * 0.1, w * 0.1], 5, bloom[k % 2]);
                if k % 2 == 0 {
                    s.leaf([0.0, 0.0, h * 0.44], angle + 1.0, x * 0.9, h * 0.22, w * 0.14, LEAF[k % 3]);
                }
            }
        }
        // Plates, glasses and a candle: a table laid for as many as it has chairs.
        "places" => {
            for (a, b) in [(-0.3, 0.0), (0.3, 0.0), (0.0, -0.3), (0.0, 0.3)] {
                s.turned(a * w, b * d, 8, &[(0.0, 9.0), (1.4, 12.0), (1.5, 10.0)], 0xf0_ea_dc);
                s.turned(a * w + b * 40.0 + a * 0.0 + 9.0, b * d + a * 40.0 + 9.0, 5, &[(0.0, 3.0), (0.6, 0.6), (7.0, 0.6), (8.0, 3.0), (14.0, 3.4)], 0xb4_cc_d4);
            }
            s.turned(0.0, 0.0, 6, &[(0.0, 5.0), (2.0, 5.0), (3.0, 2.0), (h * 0.8, 2.0)], 0xe8_dc_c0);
            s.glow(|s| s.turned(0.0, 0.0, 4, &[(h * 0.8, 1.6), (h, 0.2)], 0xff_c0_50));
        }
        "glasses" => {
            for k in 0..(w / 12.0) as usize {
                let (a, b) = (-x + 6.0 + k as f32 * 12.0, (k % 2) as f32 * d * 0.4 - d * 0.2);
                if (k + paint).is_multiple_of(3) {
                    s.turned(a, b, 5, &[(0.0, 3.6), (h * 0.6, 3.6), (h * 0.76, 1.3), (h, 1.3)], [0x4c_84_54, 0xb0_70_30, 0x7c_30_30][k % 3]);
                } else {
                    s.turned(a, b, 5, &[(0.0, 3.2), (h * 0.4, 3.8)], 0xb4_cc_d4);
                }
            }
        }
        // Cards, mugs and an ashtray.
        "cards" => {
            for k in 0..9 {
                let pick = odd(k, 6);
                s.put([(pick % 40) as f32 / 40.0 * w * 0.8 - w * 0.4, (pick / 64 % 40) as f32 / 40.0 * d * 0.7 - d * 0.35, 0.2 * k as f32], k as f32, |s| {
                    s.stand(0.0, 0.0, 0.0, [6.0, 9.0, 0.3], [0xf0_ec_e0, 0xc8_40_38][k % 2]);
                });
            }
            for (a, b, color) in [(-0.38, 0.3, 0xd8_d0_bc), (0.36, -0.3, 0x34_60_80), (0.4, 0.28, 0xb0_50_3c)] {
                s.turned(a * w, b * d, 6, &[(0.0, 4.0), (9.0, 4.2)], color);
                s.stand(a * w + 5.0, b * d, 2.0, [3.0, 1.4, 5.0], color);
            }
        }
        "pots" => {
            for k in 0..(w / 30.0) as usize {
                let (a, r) = (-x + 15.0 + k as f32 * 30.0, 9.0 + (k % 3) as f32 * 2.5);
                s.rod([a, 0.0, h - 3.0], [a, 0.0, h * 0.62], 0.8, IRON);
                s.turned(a, 0.0, 8, &[(h * 0.3, r * 0.8), (h * 0.3 + 1.0, r), (h * 0.62, r)], [0xb0_60_3c, 0x9c_a4_a8, 0x34_38_40][k % 3]);
            }
            s.brick([-x, -3.0, h - 4.0], [x, 3.0, h], IRON);
            for side in [-x + 6.0, x - 6.0] {
                s.rod([side, 0.0, h], [side, 0.0, h + 40.0], 0.8, IRON);
            }
        }
        // Chairs drawn up to a table of this size, their backs away from it.
        "chairs" => {
            let (wood, seat) = [(0x7c_50_30, 0x8c_40_38), (0x68_40_2a, 0x54_68_4c), (0xd0_d4_d4, 0xd8_78_38), (0x5c_3a_28, 0xc0_9c_60)][paint % 4];
            // A seat goes under the top, and what is out from under it is less than a step.
            let across = (w / 75.0).floor().max(1.0);
            for k in 0..across as usize {
                let a = -x + w * (k as f32 + 0.5) / across;
                s.put([a, y + 4.0, 0.0], std::f32::consts::PI, |s| chair(s, wood, seat));
                s.put([a, -y - 4.0, 0.0], 0.0, |s| chair(s, wood, seat));
            }
            if w < 130.0 {
                s.put([x + 4.0, 0.0, 0.0], std::f32::consts::FRAC_PI_2, |s| chair(s, wood, seat));
                s.put([-x - 4.0, 0.0, 0.0], -std::f32::consts::FRAC_PI_2, |s| chair(s, wood, seat));
            }
        }

        // A wall that stands by itself, for pictures: a foot, a cap and a line on it.
        "partition" => {
            let (color, trim) = [(0x54_6c_94, 0xe0_d8_c4), (0x9c_54_54, 0xe0_d8_c4)][paint % 2];
            s.brick([-x + 1.0, -y + 1.0, 0.0], [x - 1.0, y - 1.0, h - 4.0], color);
            s.stand(0.0, 0.0, 0.0, [w + 3.0, d + 3.0, 20.0], trim);
            s.stand(0.0, 0.0, h - 8.0, [w + 3.0, d + 3.0, 8.0], trim);
            s.stand(0.0, 0.0, h - 20.0, [w, d, 3.0], trim);
        }

        // A leaf of a door, its handle toward +x. Uneven paints are locked.
        "door" => {
            let locked = paint % 2 == 1;
            let [wood, panel] = [[0x6c_46_30, 0x5c_3a_28], [0x34_5c_68, 0x2a_4c_58], [0x7c_50_34, 0x64_40_2a]][paint / 2 % 3];
            let (wood, panel) = if locked { (0x5c_3a_28, 0x48_2c_20) } else { (wood, panel) };
            s.brick([-x + 1.5, -y, 0.0], [x - 1.5, y, h], wood);
            for face in [-1.0f32, 1.0] {
                for (low, high) in [(0.08, 0.4), (0.48, 0.92)] {
                    let half = x - 14.0;
                    s.brick([-half, face * y, h * low], [half, face * (y + 0.6), h * high], panel);
                    s.brick([-half + 7.0, face * y, h * low + 7.0], [half - 7.0, face * (y + 1.4), h * high - 7.0], wood);
                }
                s.brick([x - 15.0, face * y, 94.0], [x - 7.0, face * (y + 1.0), 116.0], BRASS);
                s.brick([x - 20.0, face * (y + 4.0), 101.0], [x - 9.0, face * (y + 6.0), 104.0], BRASS);
                s.brick([x - 12.0, face * y, 101.0], [x - 9.0, face * (y + 5.0), 104.0], BRASS);
            }
        }

        // On walls. Their backs are at -y.
        "extinguisher" => {
            s.stand(0.0, -y + 1.0, h * 0.6, [w * 0.5, 2.0, h * 0.3], IRON);
            s.turned(0.0, 0.0, 7, &[(0.0, x * 0.8), (h * 0.7, x * 0.8), (h * 0.8, x * 0.4), (h * 0.86, x * 0.4)], 0xc8_38_30);
            s.brick([-x * 0.6, -2.0, h * 0.86], [x * 0.9, 2.0, h], 0x20_24_28);
            s.stand(0.0, x * 0.78, h * 0.3, [x, 0.6, h * 0.22], 0xf0_e8_d8);
            s.rod([x * 0.6, 0.0, h * 0.9], [x * 0.95, 2.0, h * 0.3], 1.2, 0x20_24_28);
        }
        "notices" => {
            s.brick([-x, -y, 0.0], [x, y * 0.4, h], 0x7c_54_34);
            s.brick([-x + 4.0, -y, 4.0], [x - 4.0, y * 0.7, h - 4.0], 0xc0_98_63);
            for k in 0..7 {
                let pick = odd(k, paint + 8);
                let (a, b) = ((pick % 5) as f32 / 5.0 * w * 0.8 - w * 0.36, h * 0.16 + (pick / 8 % 5) as f32 / 5.0 * h * 0.5);
                let size = [10.0 + (pick / 64 % 3) as f32 * 5.0, 0.4, 13.0 + (pick / 256 % 3) as f32 * 4.0];
                s.stand(a, y * 0.7 + 0.2 + k as f32 * 0.15, b, size, [0xf0_ea_dc, 0xe8_d8_80, 0xb8_d8_dc, 0xe8_b0_a0][k % 4]);
                s.stand(a, y * 0.7 + 1.2 + k as f32 * 0.15, b + size[2] - 3.0, [1.6, 1.2, 1.6], 0xc8_38_30);
            }
        }
        "clock" => {
            s.lay([0.0, -y, x], Turn3::about(vec3(1.0, 0.0, 0.0), -std::f32::consts::FRAC_PI_2), |s| {
                s.turned(0.0, 0.0, 12, &[(0.0, x), (d * 0.8, x)], [IRON, BRASS, 0x5c_3a_28][paint % 3]);
                s.turned(0.0, 0.0, 12, &[(d * 0.8, x * 0.84), (d * 0.86, x * 0.84)], 0xf4_f0_e4);
            });
            s.brick([-w * 0.02, y * 0.7, x], [w * 0.02, y * 0.86, w * 0.84], 0x20_24_28);
            s.lay([0.0, y * 0.8, x], Turn3::about(vec3(0.0, 1.0, 0.0), 2.0), |s| s.brick([-w * 0.02, 0.0, 0.0], [w * 0.02, 1.0, w * 0.26], 0x20_24_28));
        }
        "sconce" => {
            s.stand(0.0, -y + 1.5, h * 0.1, [w * 0.5, 3.0, h * 0.7], BRASS);
            s.bar([0.0, -y + 2.0, h * 0.3], [0.0, 0.0, h * 0.3], 4, (1.2, 1.2), BRASS);
            s.glow(|s| s.turned(0.0, 0.0, 6, &[(h * 0.3, w * 0.24), (h, x)], [LIGHT, 0xff_c8_78][paint % 2]));
        }
        // A strip of light in a case, over a picture.
        "picture_lamp" => {
            s.bar([0.0, -y, 0.0], [0.0, y * 0.6, h * 0.8], 4, (1.0, 1.0), BRASS);
            s.brick([-x, y * 0.4, h * 0.5], [x, y, h], BRASS);
            s.glow(|s| s.brick([-x + 2.0, y * 0.45, h * 0.42], [x - 2.0, y * 0.95, h * 0.5], LIGHT));
        }
        "label" => {
            s.brick([-x, -y, 0.0], [x, y, h], 0xf0_ea_dc);
            for k in 0..3 {
                s.brick([-x + 2.0, y, h * (0.72 - k as f32 * 0.2)], [x * [0.7, 0.3, 0.5][(k + paint) % 3], y + 0.3, h * (0.8 - k as f32 * 0.2)], 0x50_50_54);
            }
        }
        // Screens of the cameras.
        "monitors" => {
            s.brick([-x, -y, 0.0], [x, -y + 4.0, h], IRON);
            let (across, down) = ((w / 42.0).round(), (h / 34.0).round());
            for j in 0..down as usize {
                for k in 0..across as usize {
                    let (a, z) = (-x + w * (k as f32 + 0.5) / across, h * j as f32 / down);
                    let (half, tall) = (w / across / 2.0 - 1.5, h / down);
                    s.brick([a - half, -y, z + 1.0], [a + half, y - 1.0, z + tall - 1.0], 0x24_28_30);
                    let glow = [0x6c_98_a0, 0x58_84_88, 0x88_a8_a0, 0x50_70_7c][odd(k, j) % 4];
                    s.glow(|s| {
                        s.brick([a - half + 2.0, y - 1.0, z + 4.0], [a + half - 2.0, y - 0.4, z + tall - 4.0], glow);
                    });
                    // Whatever is to be seen there: a floor, a door, someone.
                    s.brick([a - half + 2.0, y - 0.6, z + 4.0], [a + half - 2.0, y, z + tall * 0.4], 0x34_4c_54);
                    s.brick([a - half * 0.3, y - 0.4, z + tall * 0.3], [a - half * 0.3 + 4.0, y + 0.2, z + tall * 0.66], 0x24_34_3c);
                }
            }
        }
        // When and where the ferries go.
        "departures" => {
            s.brick([-x, -y, 0.0], [x, y, h], 0x24_2c_38);
            for side in [-w * 0.36, w * 0.36] {
                s.pole(side, 0.0, h, h + 34.0, 1.6, IRON);
            }
            for face in [-1.0f32, 1.0] {
                s.brick([-x + 3.0, face * y, h - 13.0], [x - 3.0, face * (y + 0.8), h - 3.0], 0xd8_78_38);
                s.glow(|s| {
                    for row in 0..5 {
                        let z = h - 22.0 - row as f32 * (h - 26.0) / 5.0;
                        let mut a = -x + 8.0;
                        for (k, wide) in [0.12f32, 0.3, 0.08, 0.16].into_iter().enumerate() {
                            let long = w * wide * (0.7 + (odd(k, row) % 4) as f32 * 0.1);
                            s.brick([face * a, face * y, z], [face * (a + long), face * (y + 0.8), z + 5.0], if k == 3 && row == 1 { 0xf0_70_50 } else { 0xf0_c8_60 });
                            a += w * (wide + 0.06);
                        }
                    }
                });
            }
        }
        "sign_board" => {
            let (back, ink) = [(0x2c_5c_60, 0xf0_e8_d4), (0xd8_78_38, 0xf4_ec_d8), (0x5c_3a_28, 0xe0_c8_90), (0xc8_38_30, 0xf0_e8_d8)][paint % 4];
            s.brick([-x, -y, 0.0], [x, y, h], back);
            // An arrow or a figure, and words too far off to read.
            for face in [-1.0f32, 1.0] {
                let at = |a: f32, z: f32| vec3(face * a, face * (y + 0.6), z);
                s.face(&[at(-x + 5.0, h * 0.5), at(-x + 5.0 + h * 0.34, h * 0.8), at(-x + 5.0 + h * 0.34, h * 0.2)], ink);
                s.face(&[at(-x + 5.0 + h * 0.34, h * 0.42), at(-x + 5.0 + h * 0.7, h * 0.42), at(-x + 5.0 + h * 0.7, h * 0.58), at(-x + 5.0 + h * 0.34, h * 0.58)], ink);
                let mut a = -x + 12.0 + h * 0.7;
                let mut k = 0;
                while a < x - 10.0 {
                    let wide = (6.0 + (odd(k, paint) % 4) as f32 * 5.0).min(x - 6.0 - a);
                    s.face(&[at(a, h * 0.3), at(a + wide, h * 0.3), at(a + wide, h * 0.68), at(a, h * 0.68)], ink);
                    a += wide + 4.0;
                    k += 1;
                }
            }
        }
        // Drapes to either side of a window as wide as this, with a rod over it.
        "drapes" => {
            let (color, dark) = [(0x8c_34_38, 0x70_28_2e), (0x34_54_63, 0x28_42_50), (0xb0_84_50, 0x90_6a_40), (0x44_60_48, 0x34_4c_3a)][paint % 4];
            s.rod([-x, 0.0, h - 3.0], [x, 0.0, h - 3.0], 1.8, BRASS);
            for side in [-1.0f32, 1.0] {
                s.ball([side * x, 0.0, h - 3.0], [4.0, 4.0, 4.0], 5, BRASS);
                for k in 0..4 {
                    let a = side * (x - 4.0 - k as f32 * 6.5);
                    let near = if k % 2 == 0 { y } else { y * 0.4 };
                    // Gathered halfway up.
                    let pinch = side * (x - 5.0 - k as f32 * 2.8);
                    let ring = |a: f32, z: f32, half: f32| vec![vec3(a - half, -y, z), vec3(a + half, -y, z), vec3(a + half, near, z), vec3(a - half, near, z)];
                    s.rings(&[ring(a, 0.0, 3.4), ring(pinch, h * 0.4, 1.8), ring(a, h * 0.7, 3.4), ring(a, h - 4.0, 3.4)], if k % 2 == 0 { color } else { dark });
                }
                s.stand(side * (x - 9.0), 0.0, h * 0.385, [16.0, d + 1.0, 4.0], BRASS);
            }
        }
        // Slats let down a little over a window.
        "blind" => {
            let color = [0xe0_d8_c4, 0x8c_9c_9c][paint % 2];
            s.brick([-x, -y, h - 6.0], [x, y, h], color);
            for k in 0..(h / 9.0) as usize {
                let z = h - 10.0 - k as f32 * 9.0;
                s.face(&[vec3(-x + 1.0, -y, z), vec3(x - 1.0, -y, z), vec3(x - 1.0, y, z - 5.0), vec3(-x + 1.0, y, z - 5.0)], color);
            }
        }
        // Hooks with a coat, a cap and a bag.
        "hooks" => {
            s.brick([-x, -y, h - 14.0], [x, -y + 3.0, h], 0x7c_50_30);
            for k in 0..(w / 22.0) as usize {
                let a = -x + 11.0 + k as f32 * 22.0;
                s.stand(a, -y + 5.0, h - 9.0, [2.0, 8.0, 2.5], BRASS);
                match (k + paint) % 3 {
                    0 => s.brick([a - 9.0, -y + 3.0, h - 92.0], [a + 9.0, y, h - 9.0], [0x34_44_60, 0x6c_50_38][paint % 2]),
                    1 => s.ball([a, -y + 7.0, h - 10.0], [8.0, 7.0, 6.0], 6, 0x2c_30_38),
                    _ => {}
                }
            }
        }
        "wall_shelf" => {
            s.brick([-x, -y, h * 0.3], [x, y, h * 0.36], 0x7c_50_30);
            for side in [-x * 0.8, x * 0.8] {
                s.brick([side - 1.5, -y, 0.0], [side + 1.5, -y + 3.0, h * 0.3], IRON);
                s.brick([side - 1.5, -y, h * 0.24], [side + 1.5, y - 2.0, h * 0.3], IRON);
            }
            for k in 0..(w / 16.0) as usize {
                let a = -x + 8.0 + k as f32 * 16.0;
                let color = [0xb8_90_5c, 0x5c_74_84, 0xd0_c8_b4, 0xb0_50_3c, 0x4c_6c_48][odd(k, paint) % 5];
                match odd(k, paint + 2) % 4 {
                    0 => s.turned(a, 0.0, 6, &[(h * 0.36, 5.0), (h * 0.8, 5.0), (h * 0.86, 4.0)], color),
                    1 | 2 => s.stand(a, 0.0, h * 0.36, [13.0, d * 0.7, h * 0.5], color),
                    _ => {}
                }
            }
        }
        // Pipes along a wall under the ceiling.
        "pipes" => {
            for (z, r, color) in [(h * 0.8, 6.0, 0x9c_a4_a8), (h * 0.42, 4.0, 0xb0_60_3c), (h * 0.12, 3.0, 0x5c_7c_54)] {
                s.bar([-x, 0.0, z], [x, 0.0, z], 6, (r, r), color);
                for k in 0..=(w / 180.0) as usize {
                    let a = (-x + 20.0 + k as f32 * 180.0).min(x - 6.0);
                    s.bar([a, 0.0, z], [a + 5.0, 0.0, z], 6, (r + 1.6, r + 1.6), IRON);
                    s.brick([a, -y, z - 2.0], [a + 5.0, 0.0, z + 2.0], IRON);
                }
            }
        }
        "duct" => {
            s.brick([-x, -y, 0.0], [x, y, h], 0xa4_ac_b0);
            for k in 0..=(w / 120.0) as usize {
                let a = -x + k as f32 * 120.0;
                s.brick([a, -y - 1.0, -1.5], [(a + 5.0).min(x + 1.0), y + 1.0, h + 0.5], 0x7c_88_90);
            }
            for k in 0..(w / 240.0) as usize {
                let a = -x + 100.0 + k as f32 * 240.0;
                for j in 0..4 {
                    s.stand(a + j as f32 * 9.0, 0.0, -1.8, [5.0, d * 0.6, 2.0], 0x34_3c_44);
                }
            }
        }
        // A tail and wings of a stag's head on a shield of wood.
        "trophy" => {
            s.brick([-w * 0.16, -y, 0.0], [w * 0.16, -y + 3.0, h * 0.44], 0x5c_3a_28);
            s.bar([0.0, -y + 2.0, h * 0.2], [0.0, -y + d * 0.4, h * 0.34], 6, (w * 0.1, w * 0.08), 0x8c_60_3c);
            s.bar([0.0, -y + d * 0.3, h * 0.38], [0.0, y, h * 0.28], 6, (w * 0.08, w * 0.04), 0x94_68_44);
            s.ball([0.0, y, h * 0.28], [w * 0.035, 3.0, w * 0.03], 5, 0x24_20_20);
            for side in [-1.0f32, 1.0] {
                s.leaf([side * w * 0.06, -y + d * 0.36, h * 0.42], if side > 0.0 { 0.2 } else { std::f32::consts::PI - 0.2 }, w * 0.14, h * 0.05, 7.0, 0x8c_60_3c);
                let at = |a: f32, b: f32, z: f32| [side * a * w, -y + d * b, h * z];
                let bone = 0xe0_d4_b8;
                s.bar(at(0.04, 0.36, 0.44), at(0.22, 0.24, 0.62), 4, (2.6, 2.2), bone);
                s.bar(at(0.22, 0.24, 0.62), at(0.44, 0.4, 0.98), 4, (2.2, 0.8), bone);
                s.bar(at(0.16, 0.28, 0.56), at(0.12, 0.5, 0.8), 4, (1.8, 0.6), bone);
                s.bar(at(0.26, 0.26, 0.68), at(0.24, 0.46, 0.96), 4, (1.8, 0.6), bone);
                s.bar(at(0.34, 0.32, 0.82), at(0.5, 0.5, 0.8), 4, (1.6, 0.5), bone);
            }
        }
        // Two skis crossed, and their sticks.
        "skis" => {
            let color = [0xc8_44_34, 0x34_70_88, 0xd8_a0_38][paint % 3];
            for side in [-1.0f32, 1.0] {
                s.lay([0.0, side * 1.5, h * 0.46], Turn3::about(vec3(0.0, 1.0, 0.0), side * 0.36), |s| {
                    s.stand(0.0, 0.0, -h * 0.48, [9.0, 1.6, h * 0.9], color);
                    s.face(&[vec3(-4.5, 0.0, h * 0.42), vec3(4.5, 0.0, h * 0.42), vec3(0.0, 3.0, h * 0.52)], color);
                    s.stand(0.0, 1.6, -h * 0.08, [8.0, 3.0, 22.0], IRON);
                });
            }
        }
        "snowshoes" => {
            for side in [-1.0f32, 1.0] {
                s.lay([side * w * 0.22, 0.0, 0.0], Turn3::about(vec3(0.0, 1.0, 0.0), side * 0.1), |s| {
                    for k in 0..8 {
                        let at = |k: usize| {
                            let (sin, cos) = trig::sin_cos(k as f32 / 8.0 * std::f32::consts::TAU);
                            [cos * w * 0.18, 0.0, h * 0.5 + sin * h * 0.46]
                        };
                        s.bar(at(k), at(k + 1), 4, (1.6, 1.6), 0x94_64_3c);
                    }
                    for k in 0..4 {
                        s.rod([-w * 0.16, 0.0, h * (0.26 + k as f32 * 0.16)], [w * 0.16, 0.0, h * (0.26 + k as f32 * 0.16)], 0.7, 0xd8_c4_9c);
                    }
                });
            }
        }
        "keys" => {
            s.brick([-x, -y, 0.0], [x, -y + 3.0, h], 0x5c_3a_28);
            for j in 0..4 {
                for k in 0..(w / 16.0) as usize {
                    let (a, z) = (-x + 8.0 + k as f32 * 16.0, h * (0.1 + j as f32 * 0.23));
                    s.stand(a, -y + 3.4, z, [13.0, 1.0, h * 0.19], 0x7c_50_30);
                    if !odd(k, j).is_multiple_of(4) {
                        s.stand(a, -y + 5.0, z + 4.0, [3.0, 1.6, h * 0.1], BRASS);
                    }
                }
            }
        }
        // The sea about the harbor, with pins in it; or a map of the slopes.
        "chart" => {
            let (sea, land) = [(0x84_b0_bc, 0xd8_c8_90), (0xd8_e0_e8, 0x7c_98_7c)][paint % 2];
            s.brick([-x, -y, 0.0], [x, -y + 2.0, h], 0x5c_3a_28);
            s.brick([-x + 3.0, -y, 3.0], [x - 3.0, -y + 2.6, h - 3.0], sea);
            let at = |a: f32, z: f32| vec3(a * w, -y + 3.0, z * h);
            s.face(&[at(-0.46, 0.06), at(-0.1, 0.06), at(-0.18, 0.3), at(-0.3, 0.42), at(-0.24, 0.62), at(-0.46, 0.7)], land);
            s.face(&[at(0.16, 0.94), at(0.24, 0.7), at(0.4, 0.62), at(0.46, 0.94)], land);
            s.face(&[at(0.12, 0.3), at(0.2, 0.22), at(0.26, 0.34), at(0.18, 0.4)], land);
            let line = 0xb0_40_38;
            for (a, b) in [((-0.16, 0.34), (0.1, 0.5)), ((0.1, 0.5), (0.22, 0.68)), ((0.1, 0.5), (0.4, 0.4))] {
                s.bar([a.0 * w, -y + 3.4, a.1 * h], [b.0 * w, -y + 3.4, b.1 * h], 3, (0.7, 0.7), line);
                s.ball([b.0 * w, -y + 4.0, b.1 * h], [2.0, 2.0, 2.0], 4, line);
            }
        }
        "wheel" => {
            s.lay([0.0, 0.0, x], Turn3::about(vec3(1.0, 0.0, 0.0), -std::f32::consts::FRAC_PI_2), |s| {
                for k in 0..8 {
                    let at = |k: usize, r: f32| {
                        let (sin, cos) = trig::sin_cos(k as f32 / 8.0 * std::f32::consts::TAU);
                        [cos * r, sin * r, 0.0]
                    };
                    s.bar(at(k, x * 0.72), at(k + 1, x * 0.72), 4, (2.6, 2.6), 0x94_5c_34);
                    s.bar([0.0, 0.0, 0.0], at(k, x), 4, (1.8, 1.4), 0x7c_4c_2c);
                }
                s.turned(0.0, 0.0, 8, &[(-3.0, x * 0.16), (3.0, x * 0.16)], BRASS);
            });
        }
        "life_ring" => {
            s.lay([0.0, 0.0, x], Turn3::about(vec3(1.0, 0.0, 0.0), -std::f32::consts::FRAC_PI_2), |s| {
                for k in 0..12 {
                    let at = |k: usize| {
                        let (sin, cos) = trig::sin_cos(k as f32 / 12.0 * std::f32::consts::TAU);
                        [cos * x * 0.76, sin * x * 0.76, 0.0]
                    };
                    s.bar(at(k), at(k + 1), 5, (x * 0.2, x * 0.2), if k % 3 == 0 { 0xf0_ea_dc } else { 0xd8_50_30 });
                }
            });
        }
        // A flat screen with a green cross or a running figure: the way out.
        "exit" => {
            s.brick([-x, -y, 0.0], [x, y, h], 0x2c_34_38);
            s.glow(|s| {
                for face in [-1.0f32, 1.0] {
                    s.brick([-x + 2.0, face * y, 2.0], [x - 2.0, face * (y + 0.5), h - 2.0], 0x50_c0_80);
                }
            });
            for face in [-1.0f32, 1.0] {
                s.brick([-x + 6.0, face * (y + 0.4), h * 0.3], [-x + 16.0, face * (y + 0.9), h * 0.7], 0xf0_f4_e8);
                s.brick([x * 0.0, face * (y + 0.4), h * 0.35], [x - 6.0, face * (y + 0.9), h * 0.65], 0xf0_f4_e8);
            }
        }

        // Under ceilings.
        "strip" => {
            s.brick([-x, -y, h - 6.0], [x, y, h], 0x5c_60_63);
            s.brick([-x, -y * 0.8, h - 10.0], [x, y * 0.8, h - 6.0], 0x44_48_4c);
            s.glow(|s| s.brick([-x + 3.0, -y * 0.7, h - 12.0], [x - 3.0, y * 0.7, h - 10.0], 0xff_ea_c0));
        }
        // A rail with small lamps on it that look at the walls.
        "track" => {
            s.brick([-x, -3.0, h - 6.0], [x, 3.0, h], 0x2c_30_34);
            s.glow(|s| s.brick([-x + 4.0, -2.4, h - 7.4], [x - 4.0, 2.4, h - 6.0], 0xff_ea_c0));
            let count = (w / 130.0).round() as usize;
            for k in 0..count {
                let a = -x + w * (k as f32 + 0.5) / count as f32;
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                s.bar([a, 0.0, h - 6.0], [a, side * 3.0, h - 13.0], 4, (1.4, 1.4), 0x2c_30_34);
                s.bar([a, side * 1.0, h - 12.0], [a, side * 13.0, h - 22.0], 6, (4.0, 6.0), 0x2c_30_34);
                s.glow(|s| s.bar([a, side * 13.0, h - 22.0], [a, side * 13.6, h - 22.5], 6, (5.2, 5.2), LIGHT));
            }
        }
        // Lanterns from a beam, as many as fit the length.
        "lanterns" => {
            s.brick([-x, -4.0, h - 8.0], [x, 4.0, h], 0x64_40_2a);
            let count = (w / 150.0).round().max(2.0) as usize;
            for k in 0..count {
                let a = -x + w * (k as f32 + 0.5) / count as f32;
                s.rod([a, 0.0, h - 8.0], [a, 0.0, 34.0], 0.8, IRON);
                s.turned(a, 0.0, 6, &[(28.0, 11.0), (35.0, 3.0)], IRON);
                s.glow(|s| s.turned(a, 0.0, 6, &[(6.0, 7.0), (28.0, 8.5)], 0xff_d0_88));
                s.turned(a, 0.0, 6, &[(2.0, 9.0), (6.0, 9.0)], IRON);
                for j in 0..3 {
                    let (sin, cos) = trig::sin_cos(j as f32 * 2.094);
                    s.rod([a + cos * 9.0, sin * 9.0, 5.0], [a + cos * 10.0, sin * 10.0, 29.0], 0.8, IRON);
                }
            }
        }
        // Shades of enamel on wires: for a kitchen, a shed or a bar.
        "pendants" => {
            let color = [0x3c_74_74, 0x3c_44_4c, 0xd8_78_38][paint % 3];
            s.brick([-x, -3.0, h - 4.0], [x, 3.0, h], IRON);
            let count = (w / 160.0).round().max(2.0) as usize;
            for k in 0..count {
                let a = -x + w * (k as f32 + 0.5) / count as f32;
                s.rod([a, 0.0, h - 4.0], [a, 0.0, 18.0], 0.7, 0x20_20_24);
                s.turned(a, 0.0, 8, &[(4.0, 20.0), (12.0, 11.0), (18.0, 4.0), (22.0, 3.0)], color);
                s.glow(|s| s.turned(a, 0.0, 8, &[(2.0, 12.0), (5.0, 17.0)], LIGHT));
            }
        }

        // On floors.
        "rug" => {
            let [ground, band, mark, line] = [
                [0x8c_30_34, 0x5c_20_28, 0xd0_a0_58, 0xe0_d0_b0], [0x34_4c_63, 0x26_38_4c, 0xc8_a8_70, 0xe0_d8_c4], [0xb0_80_4c, 0x7c_44_34, 0xe0_c8_98, 0x54_34_2c],
                [0x4c_64_54, 0x34_48_3c, 0xd0_b0_70, 0xe0_d4_b8], [0xa0_40_34, 0x34_30_38, 0xe0_c0_80, 0xd8_78_38],
            ][paint % 5];
            let mut flat = |[a, b]: [f32; 2], [p, q]: [f32; 2], up: f32, color: u32| {
                s.face(&[vec3(a, b, up), vec3(p, b, up), vec3(p, q, up), vec3(a, q, up)], color);
            };
            flat([-x, -y], [x, y], h, band);
            flat([-x + 9.0, -y + 9.0], [x - 9.0, y - 9.0], h + 0.25, line);
            flat([-x + 14.0, -y + 14.0], [x - 14.0, y - 14.0], h + 0.5, ground);
            // Diamonds down its length, and small ones at the edges.
            let along = w >= d;
            let (long, wide) = if along { (w, d) } else { (d, w) };
            let count = ((long - 40.0) / (wide * 0.7).min(150.0)).round().max(1.0);
            let mut diamond = |a: f32, b: f32, r: f32, t: f32, up: f32, color: u32| {
                let at = |a: f32, b: f32| if along { vec3(a, b, up) } else { vec3(b, a, up) };
                s.face(&[at(a - r, b), at(a, b - t), at(a + r, b), at(a, b + t)], color);
            };
            for k in 0..count as usize {
                let a = -long / 2.0 + long * (k as f32 + 0.5) / count;
                let (r, t) = ((long / count * 0.42).min(70.0), wide * 0.3);
                diamond(a, 0.0, r, t, h + 0.75, mark);
                diamond(a, 0.0, r * 0.66, t * 0.66, h + 1.0, band);
                diamond(a, 0.0, r * 0.3, t * 0.3, h + 1.25, line);
                for side in [-1.0, 1.0] {
                    diamond(a + long / count / 2.0 * if k + 1 < count as usize { 1.0 } else { 0.0 }, side * wide * 0.36, r * 0.2, t * 0.2, h + 0.8, mark);
                }
            }
            // A fringe at its ends.
            for k in 0..(wide / 12.0) as usize {
                let b = -wide / 2.0 + 6.0 + k as f32 * 12.0;
                for side in [-1.0, 1.0] {
                    let (p, q) = (side * long / 2.0, side * (long / 2.0 + 5.0));
                    let at = |a: f32, b: f32| if along { vec3(a, b, h) } else { vec3(b, a, h) };
                    s.face(&[at(p, b - 3.0), at(q, b - 2.0), at(q, b + 2.0), at(p, b + 3.0)], line);
                }
            }
        }
        // A long carpet with a line down each of its sides.
        "runner" => {
            let (ground, line) = [(0x94_2c_34, 0xd0_a0_58), (0x34_4c_63, 0xc8_a8_70)][paint % 2];
            let mut flat = |[a, b]: [f32; 2], [p, q]: [f32; 2], up: f32, color: u32| {
                s.face(&[vec3(a, b, up), vec3(p, b, up), vec3(p, q, up), vec3(a, q, up)], color);
            };
            flat([-x, -y], [x, y], h, ground);
            for side in [-1.0f32, 1.0] {
                flat([side * (x - 10.0), -y], [side * (x - 16.0), y], h + 0.4, line);
            }
            for side in [-1.0f32, 1.0] {
                flat([-x, side * (y - 4.0)], [x, side * (y - 8.0)], h + 0.5, line);
            }
        }
        "mat" => {
            s.stand(0.0, 0.0, 0.0, [w, d, h], 0x4c_40_38);
            s.stand(0.0, 0.0, h, [w - 14.0, d - 14.0, 0.4], 0x74_60_4c);
        }
        // Green things in pots: a palm, a fig and a fern.
        "plant" => {
            let pot = [0xb8_60_40, 0xd8_d0_bc, 0x3c_4c_54, 0xc0_94_40][paint / 3 % 4];
            let r = (w * 0.3).min(22.0);
            s.turned(0.0, 0.0, 8, &[(0.0, r * 0.72), (r * 1.4, r), (r * 1.6, r * 1.1), (r * 1.7, r * 0.9)], pot);
            s.turned(0.0, 0.0, 8, &[(r * 1.5, r * 0.86), (r * 1.62, r * 0.86)], 0x4c_38_2c);
            let foot = r * 1.6;
            match paint % 3 {
                0 => {
                    let top = h * 0.56;
                    s.bar([0.0, 0.0, foot], [2.0, 1.0, top], 5, (3.4, 2.4), 0x7c_60_40);
                    for k in 0..9 {
                        s.leaf([2.0, 1.0, top], k as f32 * 2.4, x * (0.8 + (k % 3) as f32 * 0.1), (h - top) * (0.96 - (k % 3) as f32 * 0.3), w * 0.13, LEAF[k % 3]);
                    }
                }
                1 => {
                    s.bar([0.0, 0.0, foot], [-1.0, 2.0, h * 0.6], 5, (2.6, 1.8), 0x6c_4c_34);
                    for k in 0..7 {
                        let (sin, cos) = trig::sin_cos(k as f32 * 2.4);
                        let (out, up) = (x * (0.2 + (k % 3) as f32 * 0.16), h * (0.54 + k as f32 * 0.052));
                        s.ball([cos * out, sin * out, up], [w * 0.2, w * 0.2, w * 0.16], 5, LEAF[k % 3]);
                    }
                }
                _ => {
                    for k in 0..14 {
                        s.leaf([0.0, 0.0, foot], k as f32 * 2.4, x * (0.66 + (k % 4) as f32 * 0.1), (h - foot) * (0.98 - (k % 4) as f32 * 0.2), w * 0.12, LEAF[k % 3]);
                    }
                }
            }
        }
        "bin" => {
            s.turned(0.0, 0.0, 8, &[(0.0, x * 0.74), (h * 0.84, x), (h * 0.86, x * 1.04), (h, x * 0.7)], [0x4c_58_60, 0x3c_74_74, 0x8c_64_40][paint % 3]);
            s.turned(0.0, 0.0, 8, &[(h * 0.6, x * 0.98), (h * 0.68, x * 1.0)], [0xb8_c0_c4, 0xd8_78_38, 0x5c_3a_28][paint % 3]);
        }
        _ => return false,
    }
    true
}
