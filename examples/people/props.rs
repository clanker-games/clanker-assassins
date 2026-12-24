//! Things in people's hands and round them, each of one bone: the palm that holds
//! it is at 0, x runs along its barrel and z up.

use engine::prelude::*;

use crate::sdf::{Shape, brick, cut, join, limb, turn, v};

pub struct Part {
    pub key: char,
    pub gloss: u8,
    pub faces: usize,
    pub cell: f32,
    pub low: Vec3,
    pub high: Vec3,
    pub shape: Shape,
}

pub struct Prop {
    pub name: &'static str,
    pub parts: Vec<Part>,
}

fn part(key: char, gloss: u8, faces: usize, cell: f32, low: Vec3, high: Vec3, shape: Shape) -> Part {
    Part { key, gloss, faces, cell, low, high, shape }
}

/// A round bar along x.
fn bar(p: Vec3, from: f32, to: f32, y: f32, z: f32, r: f32) -> f32 {
    let round = v(0.0, p.y - y, p.z - z).length() - r;
    round.max(from - p.x).max(p.x - to)
}

/// A handle raked back from under a gun.
fn handle(p: Vec3, at: Vec3, half: Vec3, rake: f32, r: f32) -> f32 {
    brick(turn(p, at, Turn3::about(v(0.0, 1.0, 0.0), rake)), at, half, r)
}

fn frame(p: Vec3) -> f32 {
    let body = brick(p, v(4.6, 0.0, 4.3), v(8.4, 1.15, 0.9), 0.3);
    let grip = handle(p, v(-1.4, 0.0, -1.6), v(2.1, 1.35, 5.4), 0.24, 0.7);
    let guard = {
        let q = v((p.x - 4.4) * 0.8, 0.0, p.z - 1.9);
        (q.length() - 2.1).abs().max(p.y.abs() - 0.35) - 0.22
    };
    let trigger = limb(p, v(3.6, 0.0, 3.4), v(4.3, 0.0, 1.0), 0.32, 0.22);
    join(join(body, grip, 0.8), guard.min(trigger), 0.2)
}

fn slide(p: Vec3) -> f32 {
    let bar = brick(p, v(3.9, 0.0, 6.5), v(9.4, 1.3, 1.45), 0.4);
    // The rear's cuts to pull it by, the port where a case leaves and the sights.
    let ribs = (0..5).map(|k| brick(p, v(-4.4 + k as f32 * 0.7, 0.0, 6.6), v(0.16, 2.0, 1.0), 0.05));
    let cuts = ribs.map(|rib| rib.max(1.15 - p.y.abs())).fold(1e3f32, f32::min);
    let port = brick(p, v(4.4, 1.4, 7.4), v(1.8, 1.0, 0.7), 0.1);
    let sights = brick(p, v(-4.7, 0.0, 8.2), v(0.4, 0.8, 0.45), 0.1).min(brick(p, v(12.4, 0.0, 8.2), v(0.35, 0.2, 0.45), 0.1));
    cut(cut(bar, cuts, 0.08), port, 0.08).min(sights)
}

fn quiet(p: Vec3) -> f32 {
    let tube = bar(p, 13.4, 30.0, 0.0, 6.5, 1.65);
    let ring = bar(p, 13.2, 14.6, 0.0, 6.5, 1.8);
    cut(join(tube, ring, 0.2), bar(p, 29.0, 31.0, 0.0, 6.5, 0.6), 0.1)
}

fn pistol(name: &'static str, long: bool) -> Prop {
    let mut parts = vec![
        part('o', 45, 1500, 0.24, v(-9.0, -3.0, -9.0), v(15.0, 3.0, 7.0), Box::new(frame)),
        part('z', 80, 1300, 0.2, v(-7.0, -2.0, 4.0), v(15.0, 2.0, 10.0), Box::new(slide)),
    ];
    if long {
        parts.push(part('o', 60, 500, 0.3, v(12.0, -3.0, 3.0), v(31.0, 3.0, 9.0), Box::new(quiet)));
    } else {
        let muzzle = |p: Vec3| cut(bar(p, 12.0, 14.0, 0.0, 6.5, 0.8), bar(p, 13.0, 15.0, 0.0, 6.5, 0.5), 0.05);
        parts.push(part('o', 80, 120, 0.2, v(11.0, -2.0, 4.0), v(15.0, 2.0, 9.0), Box::new(muzzle)));
    }
    Prop { name, parts }
}

fn works(p: Vec3) -> f32 {
    let upper = brick(p, v(9.0, 0.0, 7.6), v(13.0, 2.0, 2.4), 0.7);
    let lower = brick(p, v(5.0, 0.0, 4.3), v(9.5, 1.7, 1.8), 0.6);
    let grip = handle(p, v(-1.6, 0.0, -2.6), v(2.0, 1.4, 5.0), 0.34, 0.8);
    let well = brick(p, v(12.2, 0.0, 2.4), v(3.3, 1.6, 2.2), 0.5);
    let guard = {
        let q = v((p.x - 4.6) * 0.8, 0.0, p.z - 1.2);
        (q.length() - 2.3).abs().max(p.y.abs() - 0.4) - 0.25
    };
    let port = brick(p, v(11.0, 2.1, 8.2), v(2.8, 0.5, 0.9), 0.1);
    let body = join(join(upper, lower, 0.3), join(grip, well, 0.3), 0.6);
    cut(body.min(guard), port, 0.1)
}

fn fore(p: Vec3) -> f32 {
    let hand = brick(p, v(33.0, 0.0, 7.6), v(11.2, 2.3, 2.5), 1.0);
    let holes = (0..4).map(|k| {
        let at = v(26.0 + k as f32 * 4.8, 0.0, 7.6);
        brick(p, at, v(1.5, 3.0, 0.55), 0.4)
    });
    let vents = holes.fold(1e3f32, f32::min).max(1.7 - p.y.abs());
    // The rail along its top, a tooth every two.
    let tooth = ((p.x / 2.0).fract().abs() - 0.5).abs() - 0.28;
    let rail = brick(p, v(20.0, 0.0, 10.4), v(23.5, 0.95, 0.45), 0.1).max(-(tooth * 2.0).max(10.35 - p.z));
    cut(hand, vents, 0.1).min(rail)
}

fn barrel(p: Vec3) -> f32 {
    let tube = bar(p, 40.0, 55.0, 0.0, 7.7, 0.85);
    let brake = bar(p, 53.0, 59.0, 0.0, 7.7, 1.3);
    let slot = brick(p, v(56.0, 0.0, 7.7), v(0.5, 2.0, 0.6), 0.1).min(brick(p, v(57.7, 0.0, 7.7), v(0.4, 2.0, 0.6), 0.1));
    let post = brick(p, v(42.0, 0.0, 11.7), v(0.6, 0.35, 1.6), 0.2);
    cut(tube.min(brake), slot, 0.08).min(post)
}

fn stock(p: Vec3) -> f32 {
    let tube = bar(p, -20.0, -3.0, 0.0, 7.4, 1.5);
    let butt = brick(p, v(-20.0, 0.0, 5.4), v(5.0, 1.6, 4.0), 0.9);
    let under = limb(p, v(-24.0, 0.0, 0.2), v(-15.0, 0.0, 5.2), 1.7, 1.4);
    let gap = brick(p, v(-19.0, 0.0, 3.4), v(2.2, 3.0, 0.7), 0.5);
    let pad = brick(p, v(-25.2, 0.0, 4.3), v(0.9, 1.7, 5.4), 0.6);
    cut(join(join(tube, butt, 0.8), under, 1.0), gap, 0.2).min(pad)
}

fn magazine(p: Vec3) -> f32 {
    // Bent a little ahead as it goes down.
    let bow = (2.0 - p.z).max(0.0);
    let q = v(p.x - bow * bow * 0.012, p.y, p.z);
    let body = brick(q, v(12.2, 0.0, -5.4), v(2.7, 1.15, 7.6), 0.4);
    let rib = (0..3).map(|k| brick(q, v(12.2, 0.0, -9.0 + k as f32 * 3.0), v(2.9, 1.3, 0.3), 0.2));
    rib.fold(body, f32::min)
}

fn sight(p: Vec3) -> f32 {
    let base = brick(p, v(9.0, 0.0, 11.4), v(3.2, 1.2, 0.8), 0.3);
    let hood = brick(p, v(9.0, 0.0, 14.0), v(3.0, 1.9, 2.1), 0.7);
    let through = brick(p, v(9.0, 0.0, 14.1), v(9.0, 1.45, 1.55), 0.5);
    cut(hood, through, 0.1).min(base)
}

/// Everything there is.
pub fn all() -> Vec<Prop> {
    let rifle = Prop {
        name: "rifle",
        parts: vec![
            part('o', 45, 1700, 0.3, v(-9.0, -4.0, -11.0), v(24.0, 4.0, 12.0), Box::new(works)),
            part('u', 25, 1700, 0.32, v(-5.0, -4.0, 4.0), v(46.0, 4.0, 13.0), Box::new(fore)),
            part('z', 80, 600, 0.26, v(38.0, -3.0, 5.0), v(61.0, 3.0, 15.0), Box::new(barrel)),
            part('u', 20, 800, 0.32, v(-28.0, -4.0, -4.0), v(-1.0, 4.0, 11.0), Box::new(stock)),
            part('s', 50, 400, 0.3, v(7.0, -3.0, -15.0), v(20.0, 3.0, 4.0), Box::new(magazine)),
            part('o', 60, 500, 0.26, v(4.0, -3.0, 9.0), v(14.0, 3.0, 18.0), Box::new(sight)),
        ],
    };
    vec![pistol("pistol", false), pistol("pistol_quiet", true), rifle]
}
