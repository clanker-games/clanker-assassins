//! Shapes as distances: how far a place is from a shape, less than 0 inside it.
//! Everything of a person is made of these, in centimeters: x is ahead, y is to
//! the right and z is up from the floor.

use engine::prelude::*;

pub type Shape = Box<dyn Fn(Vec3) -> f32 + Sync>;

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(x, y, z)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 0 at `a` and under it, 1 at `b` and over it, smooth between.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The nearer of two shapes, run together over `k`.
pub fn join(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// `a` with `b` cut out of it, the edge rounded over `k`.
pub fn cut(a: f32, b: f32, k: f32) -> f32 {
    -join(-a, b, k)
}

/// What is in both.
pub fn both(a: f32, b: f32, k: f32) -> f32 {
    -join(-a, -b, k)
}

pub fn ball(p: Vec3, c: Vec3, r: f32) -> f32 {
    (p - c).length() - r
}

/// An egg with half its size along each axis in `r`.
pub fn egg(p: Vec3, c: Vec3, r: Vec3) -> f32 {
    let q = p - c;
    let near = v(q.x / r.x, q.y / r.y, q.z / r.z).length();
    let slope = v(q.x / (r.x * r.x), q.y / (r.y * r.y), q.z / (r.z * r.z)).length();
    if slope < 1e-6 { -r.x.min(r.y).min(r.z) } else { near * (near - 1.0) / slope }
}

/// How far along the line from `a` to `b` a place is, 0 to 1, and how far from it.
pub fn along(p: Vec3, a: Vec3, b: Vec3) -> (f32, f32) {
    let way = b - a;
    let t = ((p - a).dot(way) / way.dot(way)).clamp(0.0, 1.0);
    (t, (p - (a + way * t)).length())
}

/// A limb from `a`, `ra` thick, to `b`, `rb` thick.
pub fn limb(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let (t, d) = along(p, a, b);
    d - lerp(ra, rb, t)
}

/// A box with half its size in `half` and its edges rounded by `r`.
pub fn brick(p: Vec3, c: Vec3, half: Vec3, r: f32) -> f32 {
    let q = p - c;
    let q = v(q.x.abs() - half.x + r, q.y.abs() - half.y + r, q.z.abs() - half.z + r);
    let out = v(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).length();
    out + q.x.max(q.y).max(q.z).min(0.0) - r
}

/// A section of a [`tower`]: its height, where its middle is ahead, and half its
/// depth and its width.
pub type Section = [f32; 4];

/// A trunk through `sections`, the lowest first, each a rounded box more than an
/// oval as `square` grows from 2.
pub fn tower(p: Vec3, sections: &[Section], square: f32) -> f32 {
    let last = sections.len() - 1;
    let z = p.z.clamp(sections[0][0], sections[last][0]);
    let mut at = 0;
    while at + 2 < sections.len() && z > sections[at + 1][0] {
        at += 1;
    }
    // Through four sections, so the sides have no corner where they meet.
    let of = |k: isize| sections[(at as isize + k).clamp(0, last as isize) as usize];
    let (p0, p1, p2, p3) = (of(-1), of(0), of(1), of(2));
    let t = (z - p1[0]) / (p2[0] - p1[0]);
    let value = |k: usize| {
        let (m1, m2) = ((p2[k] - p0[k]) * 0.5, (p3[k] - p1[k]) * 0.5);
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * p1[k]
            + (t3 - 2.0 * t2 + t) * m1
            + (3.0 * t2 - 2.0 * t3) * p2[k]
            + (t3 - t2) * m2
    };
    let (mid, deep, wide) = (value(1), value(2).max(0.1), value(3).max(0.1));
    let (x, y) = (((p.x - mid) / deep).abs(), (p.y / wide).abs());
    // Between an oval and a rounded box.
    let oval = (x * x + y * y).sqrt();
    let boxy = (x * x * x * x + y * y * y * y).sqrt().sqrt();
    let near = lerp(oval, boxy, ((square - 2.0) / 2.0).clamp(0.0, 1.0));
    let side = (near - 1.0) * deep.min(wide);
    let over = (p.z - sections[last][0]).max(sections[0][0] - p.z);
    if over > 0.0 {
        let side = side.max(0.0);
        (side * side + over * over).sqrt()
    } else {
        side.max(over)
    }
}

/// A number from 0 to 1 for a corner of the noise's grid.
fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1)
        ^ (y as u32).wrapping_mul(0x85eb_ca77)
        ^ (z as u32).wrapping_mul(0xc2b2_ae3d);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// Smooth noise from -1 to 1, a hill about every unit.
pub fn noise(p: Vec3) -> f32 {
    let (x, y, z) = (p.x.floor(), p.y.floor(), p.z.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, w, s) = (ease(p.x - x), ease(p.y - y), ease(p.z - z));
    let (x, y, z) = (x as i32, y as i32, z as i32);
    let edge = |j: i32, k: i32| lerp(hash(x, y + j, z + k), hash(x + 1, y + j, z + k), u);
    lerp(lerp(edge(0, 0), edge(1, 0), w), lerp(edge(0, 1), edge(1, 1), w), s) * 2.0 - 1.0
}

/// The folds of cloth round a limb: ridges across the way it runs, `apart`
/// centimeters from one to the next, broken and slanted by a noise.
pub fn folds(p: Vec3, a: Vec3, b: Vec3, apart: f32, seed: f32) -> f32 {
    let way = (b - a) * (1.0 / (b - a).length());
    let run = (p - a).dot(way);
    let warp = noise(p * 0.13 + v(seed, 3.1, 7.7)) * 1.5 + noise(p * 0.3 + v(1.7, seed, 0.3)) * 0.35;
    let (wave, _) = trig::sin_cos((run / apart + warp) * std::f32::consts::TAU);
    // Sharp on top and wide below, as cloth folds.
    let ridge = (wave * 0.5 + 0.5) * (wave * 0.5 + 0.5);
    let broken = smooth(-0.35, 0.35, noise(p * 0.16 + v(9.2, 4.4, seed)));
    ridge * broken
}

/// `p` with its y turned to the right side, for a shape that has two alike.
pub fn even(p: Vec3) -> Vec3 {
    v(p.x, p.y.abs(), p.z)
}

pub fn turn(p: Vec3, about: Vec3, turn: Turn3) -> Vec3 {
    about + turn.inverse().apply(p - about)
}
