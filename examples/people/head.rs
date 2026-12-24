//! A head, in centimeters from the point between the ears at the height of the
//! chin: the face looks along x, the crown is 23 up.

use engine::prelude::*;

use crate::sdf::*;

/// What makes one face not another. Each is 0 for the middling one, and -1 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Face {
    /// How wide the jaw is, and how heavy the chin.
    pub jaw: f32,
    pub chin: f32,
    /// How long the nose is and how wide.
    pub nose: f32,
    pub nostrils: f32,
    /// How far the brow stands out.
    pub brow: f32,
    /// How full the cheeks are: under 0 the bones show.
    pub cheeks: f32,
    pub lips: f32,
    /// How open the eyes are.
    pub eyes: f32,
    /// How old: the folds from the nose to the mouth, the bags under the eyes.
    pub age: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hair {
    None,
    /// Short at the sides, parted, longer on top.
    Parted,
    /// Cropped all round.
    Crop,
    /// Combed back.
    Back,
    /// Drawn back to a knot.
    Knot,
    /// To the jaw, round the face.
    Bob,
}

const EYE: Vec3 = vec3(6.75, 3.15, 11.5);
pub const EYEBALL: f32 = 1.22;

pub fn eye(side: f32) -> Vec3 {
    v(EYE.x, EYE.y * side, EYE.z)
}

/// The skin: the head, its ears and the neck.
pub fn skin(p: Vec3, f: &Face) -> f32 {
    let d = bare(p, f);
    let e = even(p);
    if (e - v(9.0, 1.0, 5.2)).length() > 5.0 {
        return d;
    }
    // The lips swell out of it, and the line between them goes in.
    let line = v(0.0, e.y * 0.8, (p.z - mouth_line(e.y)) * 4.6).length();
    d - lip(e, f) * 0.8 + smooth(1.0, 0.0, line - smooth(1.9, 2.6, e.y)) * 0.32 * smooth(2.9, 2.4, e.y)
}

/// The height of the line between the lips.
fn mouth_line(y: f32) -> f32 {
    5.2 + 0.1 * smooth(0.0, 0.9, y) - 0.16 * smooth(1.2, 2.6, y)
}

/// How far the lips swell from the skin at a place, 0 off them.
fn lip(e: Vec3, f: &Face) -> f32 {
    let full = 1.0 + f.lips * 0.22;
    let across = (1.0 - (e.y / 2.8) * (e.y / 2.8)).max(0.0);
    let up = e.z - mouth_line(e.y);
    // The bow of the upper lip dips in the middle.
    let (high, out) = if up > 0.0 {
        (0.66 * full * across.sqrt() - 0.14 * smooth(0.6, 0.0, e.y), 0.24)
    } else {
        (0.82 * full * across, 0.34)
    };
    let t = (up.abs() / high.max(0.01)).min(1.0);
    out * full * (1.0 - t * t) * across.sqrt()
}

fn bare(p: Vec3, f: &Face) -> f32 {
    let e = even(p);
    let jaw = 4.55 + f.jaw * 0.7;
    let mut d = egg(p, v(-0.7, 0.0, 14.5), v(9.5, 7.55, 8.5));
    d = join(d, egg(p, v(2.3, 0.0, 10.0), v(6.6, 6.05 + f.jaw * 0.12, 8.6)), 2.5);
    // The jaw, from under the ear to the chin, and what it holds up.
    let chin = 1.9 - f.chin * 0.25;
    let bone = limb(e, v(-0.6, jaw + 0.5, 6.1), v(3.6, jaw - 0.7, 3.2), 1.5, 1.35);
    let bone = join(bone, limb(e, v(3.6, jaw - 0.7, 3.2), v(7.0, 1.3, chin), 1.35, 1.45), 1.2);
    d = join(d, bone, 2.4);
    d = join(d, egg(p, v(3.2, 0.0, 4.9), v(5.4, 4.5, 3.4)), 1.8);
    d = join(d, egg(p, v(7.35 + f.chin * 0.35, 0.0, chin + 0.1), v(1.6, 2.0, 1.55)), 1.6);
    // The cheeks: their bones, and the hollow or the fat under them.
    d = join(d, egg(e, v(5.2, 4.2, 9.1), v(2.4, 1.75, 1.3)), 2.2);
    if f.cheeks > 0.0 {
        d = join(d, egg(e, v(5.2, 3.9, 6.2), v(2.5, 2.0 + f.cheeks * 0.7, 2.3)), 2.0);
    } else {
        d = cut(d, egg(e, v(5.6, 7.3 + f.cheeks * 0.35, 6.4), v(3.4, 1.7, 2.6)), 3.2);
    }
    // The temples go in, the brow comes out.
    d = cut(d, egg(e, v(5.8, 8.3, 14.0), v(3.0, 1.6, 2.4)), 2.0);
    let brow = 0.75 + f.brow * 0.22;
    d = join(d, limb(e, v(8.15 + f.brow * 0.25, 0.7, 13.0), v(7.4, 3.6, 13.55), brow, brow), 1.5);
    d = join(d, limb(e, v(7.4, 3.6, 13.55), v(5.6, 5.5, 12.7), brow, 0.6), 1.5);
    // The hollows the eyes lie in, and the lids round them.
    d = cut(d, egg(e, v(9.0, 3.2, 11.45), v(1.75, 2.15, 1.25)), 1.3);
    d = cut(d, egg(e, v(9.1, 1.7, 11.6), v(1.2, 0.8, 0.9)), 0.8);
    let ball_at = eye(1.0);
    d = join(d, ball(e, ball_at, EYEBALL + 0.2), 0.5);
    let lid = egg(e, v(7.85, 3.15, 12.12), v(0.95, 1.75, 0.34));
    d = join(d, lid, 0.35);
    if f.age > 0.0 {
        d = join(d, egg(e, v(7.35, 3.2, 10.2), v(0.7, 1.4, 0.35 + f.age * 0.12)), 0.4);
    }
    let q = e - v(ball_at.x + 1.3, ball_at.y, ball_at.z - 0.02);
    // Almond: the outer corner a little higher.
    let q = v(q.x, q.y, q.z - q.y * 0.08);
    let open = 0.46 + f.eyes * 0.1;
    d = cut(d, egg(q, Vec3::ZERO, v(1.6, 1.42, open)), 0.1);
    // The nose.
    let long = f.nose * 0.5;
    let tip = v(10.6 + long, 0.0, 8.15 - long * 0.3);
    let wide = 1.0 + f.nostrils * 0.22;
    let mut nose = limb(p, v(8.0, 0.0, 12.5), tip, 0.62, 0.86);
    nose = join(nose, limb(p, v(8.6, 0.0, 10.8), v(9.0, 0.0, 8.4), 0.8, 1.5 * wide), 0.8);
    nose = join(nose, egg(p, tip + v(-0.1, 0.0, -0.05), v(0.92, 0.95, 0.82)), 0.5);
    nose = join(nose, egg(e, v(9.05 + long * 0.4, 1.28 * wide, 7.75), v(0.95, 0.62, 0.68)), 0.45);
    nose = cut(nose, egg(e, v(9.7 + long * 0.6, 0.58 * wide, 7.05), v(0.62, 0.3, 0.42)), 0.2);
    d = join(d, nose, 1.0);
    // The mouth stands out a little, and is a line.
    d = join(d, egg(p, v(6.7, 0.0, 5.2), v(2.1, 3.3, 2.4)), 2.0);
    d = cut(d, egg(p, v(9.95, 0.0, 6.7), v(0.6, 0.32, 0.75)), 0.5);
    d = cut(d, egg(p, v(9.75, 0.0, 3.55), v(0.8, 1.9, 0.5)), 1.0);
    if f.age > 0.0 {
        let fold = limb(e, v(8.6, 2.0, 7.7), v(7.9, 3.35, 4.9), 0.1, 0.1);
        d = cut(d, fold - f.age * 0.12, 0.6);
    }
    d = join(d, ear(e), 0.35);
    // The neck, with the cords from behind the ears to the breastbone.
    let neck = limb(p, v(-1.6, 0.0, 5.0), v(-3.0, 0.0, -9.0), 5.1 + f.jaw * 0.35, 5.7 + f.jaw * 0.4);
    let cords = limb(e, v(-2.0, 5.0, 3.5), v(2.0, 1.5, -9.0), 0.9, 0.8);
    let neck = join(neck, cords, 1.2);
    let apple = 0.75 + f.jaw.min(0.5) * 0.45;
    let neck = join(neck, egg(p, v(2.6, 0.0, -2.2), v(1.1, 0.9, 1.3) * apple), 1.4);
    join(d, neck, 1.6)
}

fn ear(e: Vec3) -> f32 {
    let q = turn(e, v(-0.8, 7.1, 9.8), Turn3::about(vec3(0.0, 1.0, 0.0), -0.22));
    let q = turn(q, v(-0.8, 7.1, 9.8), Turn3::about_z(-0.32));
    let mut d = egg(q, v(-0.9, 7.3, 10.5), v(1.65, 0.5, 2.3));
    d = join(d, egg(q, v(-0.4, 7.2, 8.1), v(0.95, 0.42, 1.15)), 0.6);
    d = cut(d, egg(q, v(-0.75, 7.95, 10.7), v(1.1, 0.5, 1.6)), 0.25);
    let ridge = egg(q, v(-1.15, 7.45, 10.4), v(0.35, 0.35, 1.3));
    join(d, ridge, 0.3)
}

/// The lips as a skin of their own color, a hair over the head's.
pub fn lips(p: Vec3, f: &Face) -> f32 {
    let e = even(p);
    let on = lip(e, f);
    let near = skin(p, f);
    ((near - 0.03).abs() - 0.16).max((0.06 - on) * 1.6).max(4.0 - p.x)
}

/// A line through three places as seen from ahead, `thick` at each.
fn arc(e: Vec3, at: [(f32, f32, f32); 3]) -> f32 {
    let q = v(0.0, e.y, e.z);
    let on = |k: usize| {
        let ((y0, z0, r0), (y1, z1, r1)) = (at[k], at[k + 1]);
        limb(q, v(0.0, y0, z0), v(0.0, y1, z1), r0, r1)
    };
    on(0).min(on(1))
}

pub fn brows(p: Vec3, f: &Face, thick: f32) -> f32 {
    let e = even(p);
    let near = skin(p, f);
    // A lower inner end is a harder look.
    let z = 13.35 - f.brow * 0.12;
    let line = arc(e, [(1.15, z, 0.4 * thick), (3.4, z + 0.75, 0.42 * thick), (5.5, z + 0.05, 0.12)]);
    let body = 0.3 * smooth(0.1, -0.3, line) + 0.06;
    ((near - 0.02).abs() - body + noise(p * 2.6) * 0.04).max(line).max(3.0 - p.x)
}

/// The lashes: a dark line where the upper lid ends.
pub fn lashes(p: Vec3, f: &Face, thick: f32) -> f32 {
    let e = even(p);
    let near = skin(p, f).min(ball(e, eye(1.0), EYEBALL));
    let open = 0.46 + f.eyes * 0.1;
    let (z, y) = (EYE.z, EYE.y);
    let line = arc(e, [
        (y - 1.35, z - 0.08, 0.07), (y - 0.1, z + open + 0.03, 0.13 * thick), (y + 1.5, z + 0.2, 0.12 * thick),
    ]);
    ((near - 0.02).abs() - 0.13).max(line).max(5.0 - p.x)
}

/// How far a place is within where hair grows, in centimeters: under 0 outside.
fn grown(p: Vec3, back: f32) -> f32 {
    let y = p.y.abs();
    // Over the brow and round the temples, down before the ear, round behind it and
    // to the nape.
    let brow = 17.6 + back - (y - 3.0).max(0.0) * 0.25;
    let temple = smooth(5.2, 2.2, p.x);
    let burn = 9.2;
    let nape = 3.4;
    let ear = smooth(-1.0, -4.0, p.x);
    let line = lerp(brow, lerp(burn, nape, ear), temple);
    // Round the ear itself.
    let round = (v(p.x + 1.1, (y - 7.2) * 0.4, p.z - 10.4).length() - 3.1).min(2.0);
    let near = if y > 5.5 { round } else { 9.0 };
    (p.z - line).min(near)
}

pub fn hair(p: Vec3, f: &Face, style: Hair) -> f32 {
    let bare = skin(p, f);
    let skull = join(
        egg(p, v(-0.7, 0.0, 14.5), v(9.5, 7.55, 8.5)),
        egg(p, v(2.3, 0.0, 10.0), v(6.6, 6.3, 8.6)),
        2.5,
    );
    // Locks: ridges along the way the hair is combed.
    let locks = |across: f32, run: f32, fine: f32| {
        let bend = noise(v(across * 0.25, run * 0.12, 4.0)) * 1.6;
        let (wave, _) = trig::sin_cos((across * fine + bend) * 2.4);
        let ridge = 1.0 - (wave * 0.5 + 0.5).powi(2);
        -(ridge * 0.6 + noise(v(across * fine * 1.9, run * 0.22, 9.0)) * 0.5)
    };
    // `most` thick where it is well grown, nothing at its edge.
    let shell = |most: f32, back: f32, soft: f32| {
        let in_by = grown(p, back);
        let thick = most * smooth(-0.2, soft, in_by) - 0.12;
        (bare - thick).max(-in_by - 0.3)
    };
    match style {
        Hair::None => 1e3,
        Hair::Crop => {
            let most = lerp(0.3, 0.95, smooth(11.0, 19.0, p.z));
            shell(most + noise(p * 1.7) * 0.12, 0.0, 2.2)
        }
        Hair::Parted => {
            // Parted on the left: short sides, the top swept over and up.
            let top = smooth(14.8, 19.0, p.z);
            let over = smooth(-4.6, -3.2, p.y + (p.x - 4.0) * 0.06);
            let front = smooth(-2.0, 7.0, p.x);
            let most = 0.5 + top * (0.5 + over * (1.0 + front * 1.0));
            let grain = locks(p.x + p.y * 0.35, p.y, 0.62) * (0.12 + top * over * 0.5);
            shell(most + grain, 0.0, 1.6 + top * 1.6)
        }
        Hair::Back => {
            let top = smooth(13.5, 18.5, p.z);
            let grain = locks(p.y, p.x, 0.8) * (0.12 + top * 0.3);
            shell(0.5 + top * 0.75 + grain, 1.7 - (p.y.abs() - 2.5).abs() * 0.35, 1.4)
        }
        Hair::Knot => {
            let grain = locks(p.y + p.z * 0.4, p.x, 0.95) * 0.3;
            let cap = shell(0.95 + grain, 0.0, 1.5);
            let knot = egg(p, v(-11.6, 0.0, 16.0), v(3.2, 3.6, 3.4));
            let coil = locks(p.z + p.y * 0.8, p.x, 0.9) * 0.4;
            join(cap, knot - coil * 1.0, 1.2)
        }
        Hair::Bob => {
            let y = p.y.abs();
            let grain = locks(p.x + p.y * 0.2, p.z, 0.75) * 0.42;
            let cap = shell(1.5 + grain, 0.0, 1.6);
            let cap = cap.min((skull - 1.3 - grain).max(12.0 - p.z).max(-grown(p, 0.0).max(-p.x)));
            // The sides hang from the crown to the jaw and leave the face free.
            let hang = tower(p, &[
                [2.6, -2.8, 7.0, 8.5], [6.0, -2.4, 8.2, 9.2], [12.0, -1.6, 9.4, 9.0], [17.0, -0.9, 9.9, 8.7], [20.0, -0.7, 9.0, 7.4],
            ], 2.2) - grain;
            let edge = 5.2 - smooth(15.0, 6.0, p.z) * 1.6 + smooth(4.0, 8.0, y) * 0.8;
            let hang = both(hang, p.x - edge, 1.0);
            let inside = egg(p, v(0.4, 0.0, 5.0), v(6.4, 6.4, 8.6));
            let hang = cut(hang, inside, 0.8);
            join(cap, hang, 1.2)
        }
    }
}

/// A short beard, close to the skin.
pub fn beard(p: Vec3, f: &Face) -> f32 {
    let e = even(p);
    // Thin before the ear, where it meets the hair.
    let thick = 0.12 + 0.5 * smooth(-1.0, 4.5, p.x);
    let near = skin(p, f) - thick + noise(p * 1.9) * 0.14;
    // Under a line from the ear to the mouth, and round the lips.
    let line = p.z - lerp(5.9, 10.2, smooth(6.5, 0.0, p.x)) + smooth(2.6, 4.6, e.y) * 0.9;
    let under = 0.9 - p.z - smooth(3.0, 7.0, p.x) * 0.9;
    let region = line.max(under).max(-0.2 - p.x + (p.z - 7.0) * 0.25);
    let mustache = egg(e, v(8.9, 1.1, 6.55), v(1.2, 2.4, 0.65));
    let mouth = egg(p, v(9.4, 0.0, 5.25), v(1.4, 2.6, 0.95));
    let d = cut(both(near, region, 0.5), mouth, 0.4);
    join(d, both(near, mustache, 0.3), 0.3)
}
