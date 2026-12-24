//! What a model is made of: boxes, prisms, balls and flat faces, each in one color.
//! Lengths are in centimeters: x across the front, y toward the front, z up, from the
//! middle of the foot.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use engine::assets::{Assets, Nudge, nudged};
use engine::prelude::*;

/// The most an engine's solid holds.
const MAX_CORNERS: usize = 256;
const MAX_TRIANGLES: usize = 512;

/// A color of a face, and whether it gives light.
type Ink = (u32, bool);

#[derive(Default)]
pub struct Shape {
    corners: Vec<Vec3>,
    faces: Vec<([usize; 3], Ink)>,
    lit: bool,
}

fn unit(a: Vec3) -> Vec3 {
    a * (1.0 / a.length().max(1e-6))
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

/// Sides of a box, for those that no one sees.
pub const TOP: u8 = 1;
pub const FOOT: u8 = 2;
pub const NORTH: u8 = 4;
pub const EAST: u8 = 8;
pub const SOUTH: u8 = 16;
pub const WEST: u8 = 32;
pub const ALL: u8 = 63;

impl Shape {
    pub fn triangles(&self) -> usize {
        self.faces.len()
    }

    /// A face of three corners or more, in order round it.
    pub fn face(&mut self, corners: &[Vec3], color: u32) {
        let first = self.corners.len();
        self.corners.extend(corners);
        for k in 1..corners.len() - 1 {
            self.faces.push(([first, first + k, first + k + 1], (color, self.lit)));
        }
    }

    /// Some sides of a box from corner to corner.
    pub fn sides(&mut self, low: Vec3, high: Vec3, color: u32, sides: u8) {
        let first = self.corners.len();
        for z in [low.z, high.z] {
            for (x, y) in [(low.x, low.y), (high.x, low.y), (high.x, high.y), (low.x, high.y)] {
                self.corners.push(vec3(x, y, z));
            }
        }
        for (side, [a, b, c, d]) in [
            (FOOT, [0, 3, 2, 1]), (TOP, [4, 5, 6, 7]), (NORTH, [0, 1, 5, 4]), (EAST, [1, 2, 6, 5]), (SOUTH, [2, 3, 7, 6]), (WEST, [3, 0, 4, 7]),
        ] {
            if sides & side != 0 {
                let ink = (color, self.lit);
                self.faces.push(([a, b, c].map(|k| first + k), ink));
                self.faces.push(([a, c, d].map(|k| first + k), ink));
            }
        }
    }

    /// A box from corner to corner.
    pub fn brick(&mut self, [x0, y0, z0]: [f32; 3], [x1, y1, z1]: [f32; 3], color: u32) {
        let (low, high) = (vec3(x0.min(x1), y0.min(y1), z0.min(z1)), vec3(x0.max(x1), y0.max(y1), z0.max(z1)));
        self.sides(low, high, color, ALL);
    }

    /// A box whose back and foot no one sees.
    pub fn open(&mut self, [x0, y0, z0]: [f32; 3], [x1, y1, z1]: [f32; 3], color: u32) {
        self.sides(vec3(x0, y0, z0), vec3(x1, y1, z1), color, TOP | EAST | SOUTH | WEST);
    }

    /// A flat patch that is seen from the south.
    pub fn front(&mut self, [x0, y, z0]: [f32; 3], [x1, z1]: [f32; 2], color: u32) {
        self.face(&[vec3(x0, y, z0), vec3(x1, y, z0), vec3(x1, y, z1), vec3(x0, y, z1)], color);
    }

    /// A box by the middle of its foot and its size.
    pub fn stand(&mut self, x: f32, y: f32, z: f32, [w, d, h]: [f32; 3], color: u32) {
        self.brick([x - w / 2.0, y - d / 2.0, z], [x + w / 2.0, y + d / 2.0, z + h], color);
    }

    /// A box whose upper edges are cut off by `cut`.
    pub fn soft(&mut self, x: f32, y: f32, z: f32, [w, d, h]: [f32; 3], cut: f32, color: u32) {
        let ring = |z: f32, w: f32, d: f32| {
            [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(a, b)| vec3(x + a / 2.0, y + b / 2.0, z))
        };
        self.rings(&[ring(z, w, d).to_vec(), ring(z + h - cut, w, d).to_vec(), ring(z + h, w - cut * 2.0, d - cut * 2.0).to_vec()], color);
    }

    /// A shape through rings of as many corners each, shut at both ends.
    pub fn rings(&mut self, rings: &[Vec<Vec3>], color: u32) {
        let count = rings[0].len();
        for pair in rings.windows(2) {
            for k in 0..count {
                let j = (k + 1) % count;
                self.face(&[pair[0][k], pair[0][j], pair[1][j], pair[1][k]], color);
            }
        }
        self.face(&rings[0], color);
        self.face(&rings[rings.len() - 1], color);
    }

    /// An upright prism of `n` sides, through (height, radius).
    pub fn turned(&mut self, x: f32, y: f32, n: usize, cuts: &[(f32, f32)], color: u32) {
        let ring = |z: f32, r: f32| -> Vec<Vec3> {
            (0..n)
                .map(|k| {
                    let (sin, cos) = trig::sin_cos((k as f32 + 0.5) / n as f32 * std::f32::consts::TAU);
                    vec3(x + cos * r, y + sin * r, z)
                })
                .collect()
        };
        let rings: Vec<Vec<Vec3>> = cuts.iter().map(|&(z, r)| ring(z, r.max(0.05))).collect();
        self.rings(&rings, color);
    }

    pub fn pole(&mut self, x: f32, y: f32, z0: f32, z1: f32, r: f32, color: u32) {
        self.turned(x, y, 6, &[(z0, r), (z1, r)], color);
    }

    /// A bar from `a` to `b` of `n` sides, `r` thick at one end and `s` at the other.
    pub fn bar(&mut self, a: [f32; 3], b: [f32; 3], n: usize, (r, s): (f32, f32), color: u32) {
        let (a, b) = (vec3(a[0], a[1], a[2]), vec3(b[0], b[1], b[2]));
        let way = unit(b - a);
        let side = unit(if way.z.abs() > 0.9 { cross(way, vec3(1.0, 0.0, 0.0)) } else { cross(way, vec3(0.0, 0.0, 1.0)) });
        let up = cross(side, way);
        let ring = |at: Vec3, r: f32| -> Vec<Vec3> {
            (0..n)
                .map(|k| {
                    let (sin, cos) = trig::sin_cos((k as f32 + 0.5) / n as f32 * std::f32::consts::TAU);
                    at + side * (cos * r) + up * (sin * r)
                })
                .collect()
        };
        self.rings(&[ring(a, r), ring(b, s)], color);
    }

    pub fn rod(&mut self, a: [f32; 3], b: [f32; 3], r: f32, color: u32) {
        self.bar(a, b, 4, (r, r), color);
    }

    /// A ball, or an egg, of few faces.
    pub fn ball(&mut self, [x, y, z]: [f32; 3], [a, b, c]: [f32; 3], n: usize, color: u32) {
        let ring = |up: f32, share: f32, off: f32| -> Vec<Vec3> {
            (0..n)
                .map(|k| {
                    let (sin, cos) = trig::sin_cos((k as f32 + off) / n as f32 * std::f32::consts::TAU);
                    vec3(x + cos * a * share, y + sin * b * share, z + up * c)
                })
                .collect()
        };
        self.rings(&[ring(-0.92, 0.36, 0.0), ring(-0.4, 0.9, 0.0), ring(0.4, 0.9, 0.0), ring(0.92, 0.36, 0.0)], color);
    }

    /// A leaf or a frond: a bent strip from `foot` out along `angle`, rising and falling.
    pub fn leaf(&mut self, foot: [f32; 3], angle: f32, long: f32, rise: f32, wide: f32, color: u32) {
        let (sin, cos) = trig::sin_cos(angle);
        let at = |out: f32, side: f32, up: f32| {
            vec3(foot[0] + cos * out - sin * side, foot[1] + sin * out + cos * side, foot[2] + up)
        };
        let (a, b, c) = (at(0.0, 0.0, 0.0), at(long * 0.55, 0.0, rise), at(long, 0.0, rise * 0.55));
        let (left, right) = (at(long * 0.5, wide / 2.0, rise * 0.86), at(long * 0.5, -wide / 2.0, rise * 0.86));
        for [p, q, r] in [[a, left, b], [a, b, right], [left, c, b], [b, c, right]] {
            self.face(&[p, q, r], color);
        }
    }

    /// Everything `make` adds gives light.
    pub fn glow(&mut self, make: impl FnOnce(&mut Shape)) {
        self.lit = true;
        make(self);
        self.lit = false;
    }

    /// What `make` adds, made about the middle, is turned by `angle` and set at `at`.
    pub fn put(&mut self, at: [f32; 3], angle: f32, make: impl FnOnce(&mut Shape)) {
        self.lay(at, Turn3::about_z(angle), make);
    }

    /// The same, turned any way.
    pub fn lay(&mut self, at: [f32; 3], turn: Turn3, make: impl FnOnce(&mut Shape)) {
        let first = self.corners.len();
        make(self);
        for corner in &mut self.corners[first..] {
            *corner = turn.apply(*corner) + vec3(at[0], at[1], at[2]);
        }
    }

    /// Writes it as the solid `name`, in the scene's units, and what is too much for one
    /// solid as `name_1` and on. Says how many there are.
    pub fn write(&self, name: &str, inks: &mut Inks, out: &mut String) -> usize {
        const UNITS: f32 = 0.08;
        let short = |v: f32| {
            let text = format!("{:.2}", v * UNITS);
            let text = text.trim_end_matches('0').trim_end_matches('.');
            if text == "-0" { "0".to_string() } else { text.to_string() }
        };
        let places: Vec<String> = self.corners.iter().map(|p| format!("{} {} {}", short(p.x), short(p.y), short(p.z))).collect();
        // What a face spans once its corners are rounded: one with no area is no face.
        let round = |k: usize| {
            let part = |v: f32| (v * UNITS * 100.0).round() / 100.0;
            let p = self.corners[k];
            vec3(part(p.x), part(p.y), part(p.z))
        };
        let mut parts = 0;
        // Corners at one place are one, and a face with two of one is none.
        let (mut kept, mut lines): (BTreeMap<&str, usize>, Vec<String>) = (BTreeMap::new(), Vec::new());
        let mut shut = |kept: &mut BTreeMap<&str, usize>, lines: &mut Vec<String>| {
            if lines.is_empty() {
                return;
            }
            let _ = if parts == 0 { writeln!(out, "\nsolid {name}") } else { writeln!(out, "\nsolid {name}_{parts}") };
            let mut corners: Vec<(&str, usize)> = std::mem::take(kept).into_iter().collect();
            corners.sort_by_key(|(_, k)| *k);
            for (at, k) in corners {
                let _ = writeln!(out, "corner c{k} {at}");
            }
            for line in lines.drain(..) {
                let _ = writeln!(out, "triangle {line}");
            }
            parts += 1;
        };
        for (face, (color, lit)) in &self.faces {
            let at = face.map(|k| places[k].as_str());
            if at[0] == at[1] || at[1] == at[2] || at[2] == at[0] {
                continue;
            }
            let [p, q, r] = face.map(round);
            if cross(q - p, r - p).length() < 0.001 {
                continue;
            }
            let new = at.iter().filter(|at| !kept.contains_key(*at)).count();
            if kept.len() + new > MAX_CORNERS || lines.len() == MAX_TRIANGLES {
                shut(&mut kept, &mut lines);
            }
            let [a, b, c] = at.map(|at| {
                let next = kept.len();
                *kept.entry(at).or_insert(next)
            });
            lines.push(format!("c{a} c{b} c{c} {}{}", inks.of(*color), if *lit { " shine" } else { "" }));
        }
        shut(&mut kept, &mut lines);
        parts
    }
}

/// The palette's keys, and which with what nudge comes nearest to a color.
pub struct Inks {
    keys: Vec<(char, Color)>,
    known: BTreeMap<u32, String>,
}

impl Inks {
    pub fn new(assets: &Assets) -> Inks {
        let keys = assets.palette().swatches().iter().map(|swatch| (swatch.key, swatch.color)).collect();
        Inks { keys, known: BTreeMap::new() }
    }

    fn of(&mut self, color: u32) -> &str {
        let keys = &self.keys;
        self.known.entry(color).or_insert_with(|| {
            let want = Color::hex(color);
            let light = |c: Color| (i32::from(c.r.max(c.g).max(c.b)) + i32::from(c.r.min(c.g).min(c.b))) * 100 / 510;
            let apart = |a: Color, b: Color| {
                let part = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
                part(a.r, b.r) + part(a.g, b.g) + part(a.b, b.b)
            };
            let mut best = (i32::MAX, 'e', 0, 0);
            for &(key, had) in keys {
                let up = light(want) - light(had);
                for lift in up - 1..=up + 1 {
                    for step in -4..=4 {
                        let nudge = Nudge { hue: step * 3, light: lift.clamp(-100, 100) };
                        // The scene's light and shade work on the key, and the nudge is laid
                        // on what comes of it: a hue that is turned far is another in shade.
                        let cost = apart(nudged(had, nudge), want) * 8 + nudge.light.pow(2) * 2 + nudge.hue.pow(2) * 3;
                        if cost < best.0 {
                            best = (cost, key, nudge.hue, nudge.light);
                        }
                    }
                }
            }
            let (_, key, hue, light) = best;
            if hue == 0 && light == 0 { key.to_string() } else { format!("{key} nudge {hue} {light}") }
        })
    }
}
