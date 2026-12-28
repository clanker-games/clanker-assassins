//! What an opera house has and no other place.

use engine::prelude::*;

use super::furniture::odd;
use super::shape::Shape;

const GOLD: u32 = 0xc8_98_40;
const RED: u32 = 0x8c_2c_38;
const DEEP: u32 = 0x6c_20_2c;
const WALNUT: u32 = 0x68_40_2a;
const DARK: u32 = 0x40_28_1e;
const PINE: u32 = 0xb8_8c_58;

pub fn make(s: &mut Shape, kind: &str, paint: usize, [w, d, h]: [f32; 3]) -> bool {
    let (x, y) = (w / 2.0, d / 2.0);
    match kind {
        // Seats in a row that is screwed to the floor: they look to the south.
        "stalls" => {
            let count = (w / 58.0).round().max(1.0);
            let step = w / count;
            for k in 0..count as usize {
                let a = -x + step * (k as f32 + 0.5);
                s.stand(a, y * 0.3, 34.0, [step - 9.0, d * 0.62, 9.0], RED);
                s.sides(vec3(a - step / 2.0 + 4.0, -y, 30.0), vec3(a + step / 2.0 - 4.0, -y + 9.0, h - 4.0), RED, 63);
                s.stand(a, -y + 4.5, h - 4.0, [step - 6.0, 10.0, 4.0], GOLD);
            }
            for k in 0..=count as usize {
                let a = (-x + step * k as f32).clamp(-x + 2.0, x - 2.0);
                s.stand(a, 0.0, 0.0, [4.0, d * 0.8, 58.0], WALNUT);
            }
        }
        // A painted flat, a frame of laths behind it.
        "flat" => {
            let t = 4.0;
            let (sky, far, near) = [
                (0x6c_94_b4, 0x8c_a4_90, 0x4c_74_54), (0xd8_a0_68, 0xa8_64_54, 0x74_44_4c), (0x34_44_74, 0x4c_5c_84, 0x28_34_50),
                (0xc8_b4_90, 0xa4_8c_70, 0x7c_64_50), (0x5c_7c_88, 0x48_68_58, 0x34_4c_40), (0x94_70_94, 0x70_50_78, 0x4c_38_5c),
            ][paint % 6];
            s.brick([-x, y - t, 0.0], [x, y - 1.0, h], sky);
            // Hills or roofs from one side to the other, and what stands before them.
            let count = (w / 60.0).ceil() as usize;
            for k in 0..count {
                let (a, b) = (-x + w * k as f32 / count as f32, -x + w * (k + 1) as f32 / count as f32);
                let tall = h * (0.42 + (odd(k, paint) % 5) as f32 * 0.06);
                s.face(&[vec3(a, y - 0.6, 0.0), vec3(b, y - 0.6, 0.0), vec3(b, y - 0.6, tall * 0.8), vec3((a + b) / 2.0, y - 0.6, tall), vec3(a, y - 0.6, tall * 0.7)], far);
                let low = h * (0.14 + (odd(k, paint + 9) % 5) as f32 * 0.05);
                s.face(&[vec3(a, y - 0.2, 0.0), vec3(b, y - 0.2, 0.0), vec3(b, y - 0.2, low), vec3(a * 0.4 + b * 0.6, y - 0.2, low * 1.5), vec3(a, y - 0.2, low * 0.9)], near);
            }
            for z in [4.0, h * 0.5, h - 10.0] {
                s.brick([-x, -y + 3.0, z], [x, y - t, z + 6.0], PINE);
            }
            for a in [-x + 4.0, 0.0, x - 4.0] {
                s.brick([a - 3.0, -y, 0.0], [a + 3.0, y - t, h], PINE);
            }
        }
        // Dresses and coats on a rail with wheels.
        "costumes" => {
            for a in [-x + 3.0, x - 3.0] {
                s.stand(a, 0.0, 0.0, [4.0, d * 0.9, 5.0], 0x3c_44_4c);
                s.stand(a, 0.0, 5.0, [3.0, 3.0, h - 7.0], 0x8c_98_a0);
            }
            s.rod([-x + 3.0, 0.0, h - 3.0], [x - 3.0, 0.0, h - 3.0], 1.6, 0x8c_98_a0);
            let count = (w / 15.0) as usize;
            for k in 0..count {
                let a = -x + 12.0 + k as f32 * (w - 24.0) / (count - 1).max(1) as f32;
                let pick = odd(k, paint + 3);
                let color = [0xa4_34_44, 0x34_4c_80, 0xd0_b0_60, 0x5c_84_64, 0xd8_d0_c0, 0x70_44_78, 0x2c_2c_38, 0xc8_74_44][pick % 8];
                let foot = h * (0.1 + (pick / 8 % 4) as f32 * 0.08);
                // Wider at the hem than at the shoulders.
                let ring = |z: f32, deep: f32, wide: f32| vec![vec3(a - wide, -deep, z), vec3(a + wide, -deep, z), vec3(a + wide, deep, z), vec3(a - wide, deep, z)];
                s.rings(&[ring(foot, d * 0.48, 5.5), ring(h * 0.62, d * 0.28, 4.0), ring(h - 7.0, d * 0.34, 3.0)], color);
            }
        }
        "throne" => {
            s.stand(0.0, 0.0, 0.0, [w, d, 8.0], GOLD);
            s.stand(0.0, y * 0.1, 8.0, [w * 0.86, d * 0.8, 36.0], WALNUT);
            s.soft(0.0, y * 0.1, 44.0, [w * 0.74, d * 0.76, 9.0], 3.0, RED);
            s.brick([-x * 0.86, -y, 8.0], [x * 0.86, -y + 10.0, h - 8.0], GOLD);
            s.brick([-x * 0.62, -y + 9.0, 54.0], [x * 0.62, -y + 12.0, h - 18.0], RED);
            for side in [-1.0, 1.0] {
                s.stand(side * x * 0.82, y * 0.1, 44.0, [9.0, d * 0.7, 24.0], GOLD);
                s.ball([side * x * 0.8, -y + 5.0, h - 4.0], [6.0, 6.0, 6.0], 5, GOLD);
            }
            s.ball([0.0, -y + 5.0, h - 2.0], [9.0, 5.0, 8.0], 5, GOLD);
        }
        // A grand piano, its keys to the south.
        "piano" => {
            for (a, b) in [(-x + 14.0, y - 20.0), (x - 14.0, y - 20.0), (0.0, -y + 16.0)] {
                s.stand(a, b, 0.0, [10.0, 10.0, 66.0], DARK);
            }
            let ring = |z: f32| vec![vec3(-x, y - 26.0, z), vec3(x, y - 26.0, z), vec3(x, -y + d * 0.4, z), vec3(x * 0.3, -y + 4.0, z), vec3(-x * 0.7, -y, z), vec3(-x, -y + 8.0, z)];
            s.rings(&[ring(64.0), ring(h - 8.0)], 0x24_1c_20);
            s.rings(&[ring(h - 8.0), ring(h - 4.0)], 0x34_2a_2e);
            s.brick([-x, y - 26.0, 64.0], [x, y, 74.0], 0x24_1c_20);
            s.brick([-x + 6.0, y - 18.0, 74.0], [x - 6.0, y - 2.0, 77.0], 0xec_e4_d4);
            for k in 0..14 {
                if k % 7 != 2 && k % 7 != 6 {
                    s.stand(-x + 18.0 + k as f32 * (w - 36.0) / 13.0, y - 13.0, 77.0, [5.0, 9.0, 2.0], 0x18_14_18);
                }
            }
            s.brick([-x * 0.4, y - 30.0, h - 4.0], [x * 0.4, y - 28.0, h + 22.0], WALNUT);
            s.front([-x * 0.3, y - 27.6, h], [x * 0.3, h + 18.0], 0xec_e4_d4);
        }
        // A mirror with bulbs round it.
        "mirror" => {
            s.open([-x, -y, 0.0], [x, y, h], 0xe8_dc_c4);
            s.front([-x + 14.0, y + 0.4, 12.0], [x - 14.0, h - 12.0], 0x9c_c0_cc);
            s.front([-x + 24.0, y + 0.8, 20.0], [-x + 44.0, h - 20.0], 0xb8_d4_dc);
            let count = (w / 26.0) as usize;
            s.glow(|s| {
                for k in 0..=count {
                    let a = -x + 7.0 + k as f32 * (w - 14.0) / count as f32;
                    for z in [6.0, h - 6.0] {
                        s.ball([a, y + 2.0, z], [4.5, 4.0, 4.5], 5, 0xff_ec_b8);
                    }
                }
            });
        }
        // Folds of velvet from a rod to the floor, a fringe at the foot; or a builder's sheet.
        "velvet" => {
            let [one, two, hem] = [[RED, DEEP, GOLD], [0x4c_78_94, 0x3c_64_80, 0x8c_98_a0]][paint % 2];
            let count = (w / 16.0).round().max(2.0) as usize;
            let step = w / count as f32;
            for k in 0..count {
                let a = -x + step * k as f32;
                let near = if k % 2 == 0 { y } else { y * 0.4 };
                s.sides(vec3(a, -near, 9.0), vec3(a + step, near, h), if k % 2 == 0 { one } else { two }, 63);
                s.sides(vec3(a, -near, 0.0), vec3(a + step, near, 9.0), hem, 63);
            }
        }
        // Swags from one side of the stage's opening to the other.
        "pelmet" => {
            s.brick([-x, -y, h - 10.0], [x, y, h], GOLD);
            let count = (w / 180.0).round() as usize;
            let step = w / count as f32;
            for k in 0..count {
                let a = -x + step * k as f32;
                for (one, two, color) in [(1.0, 0.86, RED), (0.62, 0.8, DEEP)] {
                    let low = h * (1.0 - one);
                    let out = y * two;
                    let points: Vec<Vec3> = [(0.0, h - 10.0), (0.06, h * 0.5), (0.28, low + h * 0.1), (0.5, low), (0.72, low + h * 0.1), (0.94, h * 0.5), (1.0, h - 10.0)]
                        .iter()
                        .map(|&(along, z)| vec3(a + step * along, out, z))
                        .collect();
                    s.face(&points, color);
                    let back: Vec<Vec3> = points.iter().rev().map(|at| vec3(at.x, -out, at.z)).collect();
                    s.face(&back, color);
                }
            }
        }
        // The great lamp over the house: rings of bulbs on brass.
        "chandelier" => {
            s.pole(0.0, 0.0, h * 0.3, h, 2.5, GOLD);
            s.ball([0.0, 0.0, h * 0.24], [w * 0.09, w * 0.09, h * 0.12], 6, GOLD);
            for (z, r, count) in [(h * 0.34, x, 12), (h * 0.54, x * 0.66, 8)] {
                s.turned(0.0, 0.0, count, &[(z - 5.0, r * 0.94), (z, r)], GOLD);
                s.rod([-r * 0.94, 0.0, z - 2.0], [0.0, 0.0, h * 0.8], 1.2, GOLD);
                s.rod([r * 0.94, 0.0, z - 2.0], [0.0, 0.0, h * 0.8], 1.2, GOLD);
                s.glow(|s| {
                    for k in 0..count {
                        let (sin, cos) = engine::trig::sin_cos(k as f32 / count as f32 * std::f32::consts::TAU);
                        s.turned(cos * r * 0.92, sin * r * 0.92, 5, &[(z, 5.0), (z + 10.0, 6.5), (z + 20.0, 1.0)], 0xff_e4_a8);
                    }
                });
            }
        }
        // A tall table to put a glass on.
        "bistro" => {
            s.turned(0.0, 0.0, 8, &[(0.0, x * 0.7), (4.0, x * 0.6)], 0x3c_34_38);
            s.pole(0.0, 0.0, 4.0, h - 5.0, 4.0, GOLD);
            s.turned(0.0, 0.0, 12, &[(h - 5.0, x * 0.94), (h, x)], 0xd8_d0_c4);
        }
        // Boards with a frame round each: the front of the stage.
        "apron" => {
            s.brick([-x, -y, 0.0], [x, y - 3.0, h], 0x50_30_28);
            s.brick([-x, -y, h - 10.0], [x, y, h], GOLD);
            s.brick([-x, y - 3.0, 0.0], [x, y - 1.0, 12.0], DARK);
            let count = (w / 150.0).round().max(1.0) as usize;
            for k in 0..count {
                let a = -x + w * k as f32 / count as f32;
                s.brick([a + 10.0, y - 3.0, 24.0], [a + w / count as f32 - 10.0, y - 1.0, h - 22.0], RED);
            }
        }
        // Bricks over a roof, with pots on them.
        "chimney" => {
            s.stand(0.0, 0.0, 0.0, [w - 6.0, d - 6.0, h - 14.0], 0x84_54_48);
            for k in 0..4 {
                let z = 12.0 + k as f32 * (h - 34.0) / 4.0;
                s.stand(if k % 2 == 0 { -x * 0.4 } else { x * 0.36 }, 0.0, z, [w * 0.5, d - 3.0, 9.0], 0x98_64_54);
            }
            s.stand(0.0, 0.0, h - 14.0, [w, d, 14.0], 0xa8_98_88);
            for a in [-x * 0.5, x * 0.5] {
                s.turned(a, 0.0, 6, &[(h, 13.0), (h + 26.0, 10.0)], 0xb4_6c_4c);
            }
        }
        // A green bush in a stone trough.
        "trough" => {
            s.stand(0.0, 0.0, 0.0, [w - 8.0, d - 8.0, h * 0.5], 0xa8_98_84);
            s.stand(0.0, 0.0, h * 0.5, [w, d, h * 0.08], 0xc4_b4_9c);
            for (k, a) in [-0.56f32, 0.0, 0.56].into_iter().enumerate() {
                s.ball([a * x, 0.0, h * 0.76], [x * 0.42, y * 0.72, h * (0.2 + (k % 2) as f32 * 0.03)], 7, [0x4c_70_44, 0x5c_80_4c][k % 2]);
            }
        }
        // Dials and sliders for the lamps over the stage.
        "dimmer" => {
            s.stand(0.0, 0.0, 0.0, [w, d - 10.0, h - 16.0], 0x3c_44_4c);
            s.stand(0.0, 0.0, h - 16.0, [w, d, 16.0], 0x54_5c_64);
            for k in 0..10 {
                let a = -x + 16.0 + k as f32 * (w - 32.0) / 9.0;
                s.stand(a, (odd(k, 3) % 5) as f32 * 6.0 - 12.0, h, [6.0, 5.0, 5.0], [0xd8_60_40, 0xe0_b0_48, 0x5c_a4_8c][k % 3]);
            }
        }
        // A square post under a floor.
        "prop" => s.stand(0.0, 0.0, 0.0, [w, d, h], PINE),
        // Sheets of iron on a frame, with a lid that slopes a little and a door.
        "shed" => {
            s.stand(0.0, 0.0, 0.0, [w - 8.0, d - 8.0, h - 8.0], 0x5c_74_74);
            for k in 0..(w / 30.0) as usize {
                let a = -x + 15.0 + k as f32 * 30.0;
                s.brick([a, -y + 1.0, 0.0], [a + 6.0, y - 1.0, h - 8.0], 0x6c_88_88);
            }
            s.brick([-x, -y, h - 8.0], [x, y, h], 0x84_54_40);
            s.brick([-46.0, y - 4.0, 0.0], [46.0, y, 205.0], 0x44_54_58);
            s.brick([30.0, y - 1.0, 98.0], [38.0, y + 2.0, 104.0], GOLD);
        }
        _ => return false,
    }
    true
}
