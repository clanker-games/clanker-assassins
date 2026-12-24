//! Bodies and what they wear, in centimeters from the floor between the feet.
//! They stand with the arms a little out, as `assassins::figure::REST` has them.

use engine::prelude::*;

use crate::sdf::*;

/// The places a body bends at, the right side's, as it is sculpted.
pub const SHOULDER: Vec3 = vec3(-1.0, 18.0, 143.0);
pub const ELBOW: Vec3 = vec3(-1.6, 33.6, 119.0);
pub const WRIST: Vec3 = vec3(1.6, 45.2, 97.0);
pub const HIP: Vec3 = vec3(0.0, 9.0, 92.0);
pub const KNEE: Vec3 = vec3(1.0, 10.4, 50.0);
pub const ANKLE: Vec3 = vec3(-1.5, 11.4, 9.0);

/// How a body is built: 0 the middling man, a number of centimeters each.
#[derive(Clone, Copy, Debug, Default)]
pub struct Build {
    pub shoulders: f32,
    pub chest: f32,
    pub belly: f32,
    pub hips: f32,
    pub arms: f32,
    pub bust: f32,
}

/// The trunk under any clothes, `out` centimeters over the skin.
pub fn trunk(p: Vec3, b: &Build, out: f32) -> f32 {
    let sections = [
        [84.0, 0.0, 11.5 + out, 16.8 + b.hips + out],
        [95.0, 0.0, 11.8 + out + b.belly * 0.3, 17.2 + b.hips + out],
        [108.0, 0.8 + b.belly * 0.35, 10.4 + b.belly * 0.75 + out, 14.6 + b.belly * 0.5 + out],
        [122.0, 0.0, 11.6 + b.chest * 0.6 + b.belly * 0.3 + out, 16.6 + b.chest + out],
        [134.0, -0.6, 12.0 + b.chest * 0.6 + out, 18.0 + b.chest + b.shoulders * 0.4 + out],
        [142.0, -1.6, 9.6 + out, 16.2 + b.shoulders * 0.7 + out],
        [148.0, -2.2, 6.9 + out * 0.6, 9.8 + out * 0.6],
        [152.0, -2.4, 6.0 + out * 0.4, 6.8 + out * 0.4],
    ];
    let mut d = tower(p, &sections, 2.5);
    let e = even(p);
    // The slope from the neck to the shoulder.
    d = join(d, limb(e, v(-2.6, 4.0, 148.0), v(-1.6, 17.0 + b.shoulders, 143.5), 4.6 + out, 4.4 + out), 5.0);
    if b.bust > 0.0 {
        d = join(d, egg(e, v(7.0, 6.6, 128.5), v(5.6 + b.bust, 7.0, 7.4) + v(out, out, out)), 7.0);
    } else {
        d = join(d, egg(e, v(6.8, 8.0, 131.5), v(5.8, 7.6, 5.6) + v(out, out, out)), 4.0);
    }
    d
}

/// The arm in a sleeve to the wrist, or to `to` of the way there: `out` over the
/// skin, the folds `deep`.
pub fn sleeve(p: Vec3, b: &Build, out: f32, deep: f32, cuff: f32) -> f32 {
    let e = even(p);
    let s = SHOULDER + v(0.0, b.shoulders, 0.0);
    let seed = if p.y > 0.0 { 1.0 } else { 5.0 };
    let q = v(e.x, e.y, e.z);
    let mut d = ball(q, s + v(0.0, -1.9, -2.0), 6.5 + b.arms * 0.6 + out);
    d = join(d, limb(q, s + v(0.0, -0.6, -1.8), ELBOW, 5.9 + b.arms + out, 4.7 + b.arms * 0.6 + out), 3.0);
    let end = lerp3(ELBOW, WRIST, cuff);
    d = join(d, limb(q, ELBOW, end, 4.8 + b.arms * 0.6 + out, 3.3 + b.arms * 0.2 + out * 1.1), 2.5);
    // It ends square.
    let way = (WRIST - ELBOW) * (1.0 / (WRIST - ELBOW).length());
    d = both(d, (q - end).dot(way) - 0.4, 0.6);
    if deep > 0.0 {
        let near = |c: Vec3, r: f32| smooth(r, 0.0, (q - c).length());
        let inside = near(ELBOW + v(3.0, -1.0, 0.0), 13.0);
        d -= folds(q, s, ELBOW, 4.6, seed) * deep * (0.25 + 0.9 * inside);
        d -= folds(q, ELBOW, WRIST, 4.0, seed + 2.0) * deep * (0.2 + 0.8 * inside.max(near(end, 9.0)));
        let pit = near(s + v(3.0, -5.0, -7.0), 13.0);
        d -= folds(q, s + v(0.0, -14.0, -2.0), s, 3.6, seed + 4.0) * deep * pit;
    }
    d
}

pub fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t
}

/// Trousers: `out` over the skin, the folds `deep`, the hem gathered on the shoe.
pub fn trousers(p: Vec3, b: &Build, out: f32, deep: f32, hem: f32) -> f32 {
    let e = even(p);
    let seat = tower(p, &[
        [80.0, -0.8, 10.6 + out, 15.8 + b.hips + out],
        [90.0, -0.6, 11.6 + out, 17.2 + b.hips + out],
        [99.0, 0.2, 10.9 + out + b.belly * 0.4, 16.0 + b.hips * 0.7 + out],
        [103.0, 0.6, 10.5 + out + b.belly * 0.6, 15.0 + out + b.belly * 0.5],
    ], 2.4);
    let seed = if p.y > 0.0 { 11.0 } else { 17.0 };
    let hip = HIP + v(-0.3, b.hips * 0.4 - 0.4, -6.0);
    let mut leg = limb(e, hip, KNEE, 9.1 + b.hips * 0.4 + out, 5.9 + out);
    // The thigh is fuller ahead, the calf behind.
    leg = join(leg, egg(e, lerp3(hip, KNEE, 0.35) + v(1.8, 0.4, 0.0), v(7.6 + out, 7.4 + out, 17.0)), 4.0);
    let foot = ANKLE + v(0.0, 0.0, hem - 9.0);
    leg = join(leg, limb(e, KNEE, foot, 5.8 + out, 4.6 + out * 1.3), 3.0);
    leg = join(leg, egg(e, v(-2.6, 11.2, 36.0), v(5.0 + out, 5.0 + out, 11.0)), 4.0);
    leg = both(leg, hem - e.z, 0.8);
    let mut d = join(seat, leg, 3.4);
    // The two legs part.
    d = cut(d, brick(p, v(0.0, 0.0, 40.0), v(30.0, 0.35, 42.0), 0.3), 1.6);
    if deep > 0.0 {
        let at = |z: f32, r: f32| smooth(r, 0.0, (e.z - z).abs());
        let knee = at(50.0, 15.0) * lerp(1.0, 0.55, smooth(-3.0, 5.0, e.x));
        d -= folds(e, hip, KNEE, 6.0, seed) * deep * (0.2 + 0.2 * knee);
        d -= folds(e, KNEE, foot, 5.0, seed + 3.0) * deep * (0.18 + 0.2 * knee).max(0.7 * at(hem + 3.0, 14.0));
        // Drawn from the crotch to the hip.
        let crotch = smooth(17.0, 0.0, (e - v(6.0, 3.0, 84.0)).length());
        d -= folds(e, v(6.0, 0.0, 80.0), v(4.0, 16.0, 98.0), 4.2, seed + 6.0) * deep * crotch * 0.9;
    }
    d
}

/// A shoe: its upper, and its sole under it.
pub fn shoe(p: Vec3, boot: f32) -> (f32, f32) {
    let e = even(p);
    // It points a little out, as the foot does.
    let q = turn(e, v(ANKLE.x, ANKLE.y, 0.0), Turn3::about_z(0.1));
    let (x, y, z) = (q.x, q.y - ANKLE.y, q.z);
    let place = v(x, y, z);
    // The width of the sole along it: the heel, the waist and the ball.
    let half = lerp(3.3, 2.9, smooth(-6.0, 0.0, x)) + smooth(1.0, 11.0, x) * 1.7;
    let inner = 0.35 * smooth(4.0, 16.0, x);
    let mut upper = limb(place, v(-4.0, 0.0, 5.0), v(-1.5, 0.0, 9.0 + boot), 3.7, 4.0 + boot * 0.03);
    upper = join(upper, egg(place, v(5.0, 0.0, 4.4), v(9.5, 3.9, 4.6)), 2.6);
    upper = join(upper, egg(place, v(12.0, inner, 3.1), v(7.2, half, 2.9)), 2.2);
    upper = join(upper, egg(place, v(-4.6, 0.0, 4.0), v(3.6, 3.4, 4.2)), 2.0);
    upper = both(upper, 1.4 - z, 0.4);
    if boot > 0.0 {
        upper -= folds(place, v(0.0, 0.0, 6.0), v(0.0, 0.0, 20.0), 3.0, 2.0) * 0.35;
        // Laces, as ridges over the tongue.
        let laces = smooth(1.6, 0.8, y.abs()) * smooth(1.5, 3.0, x + (z - 9.0) * 0.6);
        let (wave, _) = trig::sin_cos(z * 2.6);
        upper -= laces * wave.max(0.0) * 0.28;
    }
    let edge = {
        let dx = (x - 6.3) / 13.0;
        let dy = (y - inner) / (half + 0.45);
        ((dx * dx * dx * dx + dy * dy * dy * dy).sqrt().sqrt() - 1.0) * half
    };
    let sole = both(edge, (z - 0.95).abs() - 0.9, 0.35);
    (upper, sole)
}

/// How far a place is along a hand from the wrist, and toward its thumb.
pub fn on_hand(p: Vec3) -> (f32, f32) {
    let r = even(p) - WRIST;
    (r.dot(unit3(v(0.12, 0.42, -0.9))), r.dot(unit3(v(1.0, 0.0, 0.133))))
}

/// A hand hanging loose, its fingers a little bent, `out` over the skin for a
/// glove.
pub fn hand(p: Vec3, out: f32) -> f32 {
    let e = even(p);
    // Its own axes: down along the fingers, across the palm, out of its back.
    let down = unit3(v(0.12, 0.42, -0.9));
    let across = unit3(v(1.0, 0.0, 0.133));
    let back = v(
        across.y * down.z - across.z * down.y,
        across.z * down.x - across.x * down.z,
        across.x * down.y - across.y * down.x,
    );
    let r = e - WRIST;
    // u along the hand, w toward the thumb, n out of the back of it.
    let q = v(r.dot(down), r.dot(across), r.dot(back));
    let at = |u: f32, w: f32, n: f32| v(u, w, n);
    let mut d = limb(q, at(-4.5, 0.0, 0.0), at(1.5, 0.0, 0.0), 2.75 + out, 2.5 + out);
    d = join(d, brick(q, at(5.2, 0.1, 0.0), at(4.4 + out, 3.7 + out, 1.25 + out), 1.2), 1.6);
    // The ball of the thumb.
    d = join(d, egg(q, at(4.0, 2.7, -1.0), at(3.4, 1.7, 1.5) + at(out, out, out)), 1.2);
    for (k, (w, long)) in [(2.95, 3.1), (1.0, 3.5), (-0.95, 3.2), (-2.75, 2.6)].into_iter().enumerate() {
        let curl = 0.35 + k as f32 * 0.08;
        let mut from = at(9.0 - (k as f32 - 1.0).abs() * 0.35, w, 0.0);
        let mut bent = curl * 0.6;
        let mut finger = 1e3f32;
        for (part, share) in [1.15, 0.8, 0.62].into_iter().enumerate() {
            let (sin, cos) = trig::sin_cos(bent);
            let to = from + at(cos * long * share, w * 0.02, -sin * long * share);
            let thick = 0.92 - part as f32 * 0.1;
            finger = join(finger, limb(q, from, to, thick + out, thick - 0.08 + out), 0.3);
            from = to;
            bent += curl;
        }
        d = join(d, finger, 0.45);
    }
    let thumb = limb(q, at(3.0, 3.2, -1.0), at(6.4, 5.2, -1.6), 1.2 + out, 1.02 + out);
    let thumb = join(thumb, limb(q, at(6.4, 5.2, -1.6), at(9.2, 5.3, -2.2), 1.0 + out, 0.8 + out), 0.4);
    join(d, thumb, 0.9)
}

fn unit3(a: Vec3) -> Vec3 {
    a * (1.0 / a.length())
}
