//! The layers of a person, each a shape with a color of its own: the skin, the
//! hair, and what they wear.

use engine::prelude::*;

use crate::body::{self, Build, ELBOW, SHOULDER, WRIST, sleeve, trousers, trunk};
use crate::head::{self, EYEBALL, Face, Hair};
use crate::sdf::*;

/// Which bones a layer's corners follow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Follow {
    Head,
    Trunk,
    Legs,
    Hands,
    Feet,
}

pub struct Layer {
    pub key: char,
    pub gloss: u8,
    pub shape: Shape,
    pub low: Vec3,
    pub high: Vec3,
    /// The side of the cells it is found by, and the faces it is brought down to.
    pub cell: f32,
    pub faces: usize,
    pub follow: Follow,
}

/// Where the head's own zero is, in the body's centimeters.
pub const HEAD_AT: Vec3 = vec3(0.6, 0.0, 157.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Top {
    /// A jacket open over a shirt and a tie.
    Suit,
    /// A jacket open over a shirt with no tie.
    Blazer,
    /// A shirt with a collar, and a tactical vest over it.
    Guard,
    /// Heavy plates over all of it.
    Heavy,
    /// A shirt with the sleeves rolled up.
    Shirt,
    /// A close knit with a high neck, under a harness.
    Knit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hat {
    None,
    Cap,
    Helmet,
}

pub struct Person {
    pub name: &'static str,
    pub face: Face,
    pub hair: Hair,
    pub beard: bool,
    pub glasses: bool,
    pub build: Build,
    pub top: Top,
    pub hat: Hat,
    pub gloves: bool,
    pub boots: bool,
    /// How thick the brows are.
    pub brows: f32,
}

/// A sheet `half` thick each way, `lift` over a shape, where `region` is under 0.
fn patch(near: f32, lift: f32, half: f32, region: f32) -> f32 {
    both((near - lift).abs() - half, region, 0.45)
}

/// A rectangle on the front: its middle across and up, and half its size.
fn front(p: Vec3, y: f32, z: f32, w: f32, h: f32, r: f32) -> f32 {
    let (dy, dz) = ((p.y - y).abs() - w + r, (p.z - z).abs() - h + r);
    let out = v(dy.max(0.0), dz.max(0.0), 0.0).length() + dy.max(dz).min(0.0) - r;
    out.max(-p.x)
}

/// How far across the opening of a jacket is on each side at a height.
fn opening(z: f32) -> f32 {
    let t = ((z - 113.0) / 36.0).clamp(0.0, 1.0);
    0.25 + 6.9 * t * (0.65 + 0.35 * t)
}

fn jacket_trunk(p: Vec3, b: &Build) -> f32 {
    let e = even(p);
    let mut d = trunk(p, b, 1.9);
    // The skirt hangs from the waist.
    let skirt = tower(p, &[
        [78.0, 0.2, 14.4, 19.8 + b.hips],
        [90.0, 0.2, 14.0, 19.6 + b.hips],
        [106.0, 0.9 + b.belly * 0.35, 12.6 + b.belly * 0.75, 16.9 + b.belly * 0.5],
    ], 2.5);
    d = join(d, skirt, 2.0);
    // Padded shoulders.
    let s = SHOULDER + v(0.0, b.shoulders, 0.0);
    d = join(d, limb(e, v(-1.4, 8.0, 147.5), s + v(-0.4, -1.0, 2.2), 5.2, 5.6), 3.0);
    let waist = smooth(20.0, 0.0, (e.z - 110.0).abs());
    d -= folds(p, v(0.0, -10.0, 100.0), v(0.0, 10.0, 118.0), 5.5, 21.0) * 0.45 * waist * smooth(3.0, 9.0, e.y);
    d - folds(p, v(0.0, 0.0, 80.0), v(0.0, 0.0, 140.0), 9.0, 27.0) * 0.28 * smooth(2.0, 7.0, e.y)
}

pub fn layers(who: &'static Person) -> Vec<Layer> {
    let mut out: Vec<Layer> = Vec::new();
    let b = &who.build;
    let f = &who.face;
    let at_head = |p: Vec3| p - HEAD_AT;
    let mut add = |key: char, gloss: u8, cell: f32, faces: usize, follow: Follow, low: Vec3, high: Vec3, shape: Shape| {
        out.push(Layer { key, gloss, shape, low, high, cell, faces, follow });
    };

    // The head.
    let (low, high) = (HEAD_AT + v(-13.0, -10.5, -10.0), HEAD_AT + v(14.0, 10.5, 26.0));
    add('c', 14, 0.5, 2600, Follow::Head, low, high, Box::new(move |p| {
        let q = at_head(p);
        both(head::skin(q, f), -(q.z + 8.0), 0.3)
    }));
    add('k', 26, 0.2, 320, Follow::Head, HEAD_AT + v(6.0, -3.4, 3.4), HEAD_AT + v(10.8, 3.4, 7.0),
        Box::new(move |p| head::lips(at_head(p), f)));
    if who.brows > 0.0 {
        add('l', 0, 0.2, 220, Follow::Head, HEAD_AT + v(4.5, -7.0, 11.5), HEAD_AT + v(11.0, 7.0, 15.5),
            Box::new(move |p| head::brows(at_head(p), f, who.brows)));
    }
    let lash = if who.build.bust > 0.0 { 1.5 } else { 0.8 };
    add('o', 0, 0.16, 180, Follow::Head, HEAD_AT + v(5.5, -5.6, 10.8), HEAD_AT + v(9.8, 5.6, 13.0),
        Box::new(move |p| head::lashes(at_head(p), f, lash)));
    let hatted = who.hat != Hat::None;
    if who.hair != Hair::None {
        let hair = who.hair;
        add('l', 30, 0.55, if hatted { 500 } else { 1500 }, Follow::Head,
            HEAD_AT + v(-16.0, -12.0, -1.0), HEAD_AT + v(14.0, 12.0, 28.0),
            Box::new(move |p| {
                let q = at_head(p);
                let d = head::hair(q, f, hair);
                // A hat presses it down.
                if hatted { d.max(q.z - 14.5) } else { d }
            }));
    }
    if who.beard {
        add('l', 6, 0.42, 600, Follow::Head, HEAD_AT + v(-3.0, -8.5, -4.0), HEAD_AT + v(12.0, 8.5, 12.0),
            Box::new(move |p| head::beard(at_head(p), f)));
    }
    if who.glasses {
        add('o', 60, 0.24, 420, Follow::Head, HEAD_AT + v(-2.5, -8.8, 8.5), HEAD_AT + v(11.8, 8.8, 14.0),
            Box::new(move |p| glasses(at_head(p))));
    }
    match who.hat {
        Hat::Cap => add('x', 6, 0.5, 700, Follow::Head, HEAD_AT + v(-13.0, -10.5, 11.0), HEAD_AT + v(19.0, 10.5, 27.0),
            Box::new(move |p| cap(at_head(p)))),
        Hat::Helmet => {
            add('x', 30, 0.6, 900, Follow::Head, HEAD_AT + v(-15.0, -13.0, 3.0), HEAD_AT + v(15.0, 13.0, 29.0),
                Box::new(move |p| helmet(at_head(p))));
            add('o', 80, 0.45, 420, Follow::Head, HEAD_AT + v(-1.0, -11.0, 7.0), HEAD_AT + v(14.5, 11.0, 17.0),
                Box::new(move |p| {
                    let q = at_head(p);
                    let shell = egg(q, v(-0.3, 0.0, 12.0), v(12.6, 9.6, 11.0)).abs() - 0.35;
                    let band = (q.z - 11.8).abs() - 3.2 + smooth(2.5, 0.0, q.y.abs()) * smooth(11.0, 8.0, q.z) * 1.2;
                    both(shell, band.max(2.0 - q.x), 0.4)
                }));
        }
        Hat::None => {}
    }

    // The legs.
    let hem = if who.boots { 13.0 } else { 3.4 };
    add('t', 3, 1.3, 2300, Follow::Legs, v(-17.0, -28.0, 0.0), v(17.0, 28.0, 108.0),
        Box::new(move |p| trousers(p, b, if who.boots { 1.4 } else { 0.9 }, if who.boots { 1.15 } else { 0.8 }, hem)));
    let boot = if who.boots { 9.0 } else { 0.0 };
    add('s', if who.boots { 14 } else { 55 }, 0.62, 1000, Follow::Feet, v(-12.0, -22.0, 0.0), v(24.0, 22.0, 24.0),
        Box::new(move |p| body::shoe(p, boot).0));
    add('w', 0, 0.62, 260, Follow::Feet, v(-12.0, -22.0, -0.6), v(24.0, 22.0, 3.0),
        Box::new(move |p| body::shoe(p, boot).1));

    // The hands.
    let glove = if who.gloves { 0.22 } else { 0.0 };
    add(if who.gloves { 's' } else { 'c' }, if who.gloves { 40 } else { 10 }, 0.52, 2000, Follow::Hands,
        v(-8.0, -62.0, 74.0), v(14.0, 62.0, 106.0), Box::new(move |p| body::hand(p, glove)));

    tops(who, &mut add);
    out
}

type Add<'a> = dyn FnMut(char, u8, f32, usize, Follow, Vec3, Vec3, Shape) + 'a;

/// The box a trunk and its sleeves are in.
const LOW: Vec3 = vec3(-24.0, -58.0, 74.0);
const HIGH: Vec3 = vec3(26.0, 58.0, 158.0);

fn collar(p: Vec3, lift: f32, open: f32) -> f32 {
    let e = even(p);
    let ring = tower(p, &[
        [145.0, -2.2, 8.6 + lift, 9.4 + lift], [149.0, -2.3, 7.2 + lift, 7.6 + lift], [152.0, -2.3, 6.6 + lift, 6.9 + lift],
        [157.0, -2.4, 6.5 + lift, 6.8 + lift],
    ], 2.0);
    // It rises to the back and folds over.
    let ahead = smooth(-4.0, 5.5, p.x);
    let top = p.z - 156.0 + ahead * 3.6;
    let stand = both((ring - 0.3).abs() - 0.5, top.max(147.0 - p.z), 0.4);
    let foot = 152.0 - ahead * 5.2 + smooth(3.0, 0.8, e.y) * smooth(2.0, 5.0, p.x) * 1.6;
    let turned = both((ring - 1.25 - (156.0 - p.z) * 0.07).abs() - 0.5, (top + 0.35).max(foot - p.z), 0.4);
    let d = join(stand, turned, 0.6);
    let gap = e.y - open - (p.z - 148.0).max(0.0) * 0.1 - (151.0 - p.z).max(0.0) * 0.5;
    cut(d, gap.max(-p.x), 0.3)
}

fn tops(who: &'static Person, add: &mut Add) {
    let b = &who.build;
    match who.top {
        Top::Suit | Top::Blazer => {
            add('q', 4, 0.95, 900, Follow::Trunk, v(-14.0, -19.0, 104.0), v(20.0, 19.0, 152.0), Box::new(move |p| {
                let d = trunk(p, b, 0.8);
                let throat = if who.top == Top::Blazer {
                    cut(d, egg(p, v(6.0, 0.0, 149.0), v(5.0, 2.6, 7.0)), 0.6)
                } else {
                    d
                };
                both(throat, (105.0 - p.z).max(p.z - 152.0), 0.5) - folds(p, v(0.0, -8.0, 110.0), v(0.0, 8.0, 135.0), 6.0, 31.0) * 0.18
            }));
            add('q', 4, 0.42, 700, Follow::Trunk, v(-13.0, -13.0, 144.0), v(12.0, 13.0, 158.0),
                Box::new(move |p| collar(p, 0.0, if who.top == Top::Suit { 0.1 } else { 1.6 })));
            if who.top == Top::Suit {
                add('r', 18, 0.4, 520, Follow::Trunk, v(0.0, -5.0, 108.0), v(20.0, 5.0, 154.0), Box::new(move |p| {
                    let near = trunk(p, b, 0.8);
                    let half = lerp(4.0, 1.5, smooth(112.0, 148.0, p.z));
                    let sunk = smooth(134.0, 116.0, p.z) * 0.9;
                    let bow = 0.75 - sunk + (1.0 - (p.y / half).clamp(-1.0, 1.0).powi(2)) * 0.45;
                    let strip = patch(near, bow - 0.4, 0.75, (p.y.abs() - half).max(p.z - 150.0).max(110.0 - p.z).max(-p.x));
                    let knot = egg(p, v(5.9, 0.0, 150.0), v(1.9, 1.9 + (p.z - 150.0).clamp(-1.8, 1.8) * 0.3, 2.2));
                    join(strip, knot, 0.4)
                }));
            }
            // The jacket: trunk and sleeves in one, open down the front.
            add('p', 5, 1.0, 5200, Follow::Trunk, LOW, HIGH, Box::new(move |p| {
                let e = even(p);
                let mut d = jacket_trunk(p, b);
                let arm = sleeve(p, b, 1.35, 0.75, 0.97);
                d = join(d, arm, 1.6);
                let open = opening(p.z);
                let front = (e.y - open).max(-p.x);
                d = cut(d, front.max(p.z - 156.0), 0.35);
                // Under the button the two fronts part again, and one lies over the other.
                let under = (101.0 - p.z).max(0.0);
                let part = ((p.y - 0.5).abs() - 0.18 - under * under * 0.009).max(-p.x).max(p.z - 100.5);
                d = cut(d, part, 0.3);
                d = both(d, 78.5 - p.z + smooth(0.0, 12.0, p.x) * smooth(9.0, 1.0, e.y) * 2.0, 0.5);
                // Open at the neck, over the collar of the shirt.
                let neck = tower(p, &[[142.0, -1.8, 8.0, 8.8], [149.5, -2.3, 8.2, 8.6], [160.0, -2.4, 8.2, 8.4]], 2.0);
                cut(d, neck.max(143.0 - p.z), 0.4)
            }));
            // The lapels and the collar, folded back.
            add('y', 8, 0.45, 1300, Follow::Trunk, v(-14.0, -20.0, 110.0), v(20.0, 20.0, 156.0), Box::new(move |p| {
                let e = even(p);
                let near = join(jacket_trunk(p, b), sleeve(p, b, 1.35, 0.0, 0.97), 1.6);
                let open = opening(p.z);
                let t = ((p.z - 113.0) / 25.0).clamp(0.0, 1.0);
                let wide = if p.z < 138.0 { 6.4 * t * (2.0 - t) } else { 6.4 - (p.z - 138.0) * 1.7 };
                let lapel = (open - 0.35 - e.y).max(e.y - open - wide).max(112.6 - p.z).max(p.z - 139.6).max(-p.x);
                // The notch, then the collar round the neck.
                let folded = patch(near, 0.6, 0.42, lapel);
                let ring = tower(p, &[
                    [140.0, -1.8, 10.8, 12.0], [146.0, -2.2, 9.6, 10.6], [150.0, -2.4, 8.6, 9.0], [154.5, -2.5, 8.2, 8.3],
                ], 2.0);
                let top = p.z - 153.6 + smooth(-3.0, 7.0, p.x) * 6.5;
                let foot = 145.8 - p.z - smooth(-2.0, 7.0, p.x) * 4.8;
                let high = both((ring - 0.5).abs() - 0.6, top.max(foot).max((open - 0.35 - e.y).min(p.x)), 0.5);
                folded.min(high)
            }));
            // Buttons, the pocket at the breast and the flaps of the two under it.
            add('s', 30, 0.3, 160, Follow::Trunk, v(8.0, -2.0, 98.0), v(24.0, 3.0, 114.5), Box::new(move |p| {
                let near = jacket_trunk(p, b);
                let button = |z: f32| v(0.0, p.y - 1.5, p.z - z).length() - 0.95;
                patch(near, 0.2, 0.42, button(111.0).min(button(101.5)).max(-p.x))
            }));
            add('y', 5, 0.5, 340, Follow::Trunk, v(2.0, -17.0, 90.0), v(20.0, 17.0, 134.0), Box::new(move |p| {
                let near = jacket_trunk(p, b);
                let flaps = front(even(p), 10.6, 95.5, 4.6, 1.9, 0.5);
                let breast = front(p, -10.2, 130.0 + (p.y + 10.2) * -0.12, 3.6, 0.9, 0.3);
                patch(near, 0.25, 0.4, flaps.min(breast))
            }));
            // The cuffs of the shirt show past the sleeves.
            add('q', 4, 0.5, 300, Follow::Hands, v(-6.0, -52.0, 90.0), v(10.0, 52.0, 106.0),
                Box::new(move |p| {
                    let e = even(p);
                    let to = WRIST + (WRIST - ELBOW) * 0.045;
                    let near = limb(e, body::lerp3(ELBOW, WRIST, 0.8), to, 3.5, 3.45);
                    let way = (WRIST - ELBOW) * (1.0 / (WRIST - ELBOW).length());
                    both(near, (e - to).dot(way).max((body::lerp3(ELBOW, WRIST, 0.84) - e).dot(way)), 0.4)
                }));
        }
        Top::Guard | Top::Heavy | Top::Shirt | Top::Knit => {
            let knit = who.top == Top::Knit;
            let short = who.top == Top::Shirt;
            let (thick, deep) = match who.top {
                Top::Heavy => (2.0, 1.2),
                Top::Knit => (0.55, 0.34),
                _ => (1.2, 0.85),
            };
            add('q', 3, 1.05, 4300, Follow::Trunk, LOW, HIGH, Box::new(move |p| {
                let e = even(p);
                let mut d = trunk(p, b, thick);
                let arm = sleeve(p, b, thick * 0.75, deep, if short { 0.22 } else { 0.96 });
                d = join(d, arm, 2.2);
                let waist = smooth(16.0, 0.0, (e.z - 104.0).abs());
                d -= folds(p, v(0.0, 0.0, 98.0), v(0.0, 0.0, 120.0), 4.2, 41.0) * deep * 0.55 * waist;
                d -= folds(p, v(0.0, -16.0, 120.0), v(0.0, 16.0, 134.0), 6.5, 43.0) * deep * 0.3;
                if short {
                    // The roll of the sleeve.
                    let roll = body::lerp3(ELBOW, WRIST, 0.12);
                    let way = (WRIST - ELBOW) * (1.0 / (WRIST - ELBOW).length());
                    let ring = limb(e, ELBOW, WRIST, 6.6, 5.6).max((e - roll).dot(way).abs() - 2.6);
                    d = join(d, ring, 0.5);
                }
                let neck = if knit { 157.0 } else { 150.0 };
                if knit {
                    let roll = tower(p, &[[146.0, -2.0, 7.4, 8.4], [150.0, -2.1, 6.9, 7.3], [156.5, -2.2, 6.6, 7.0]], 2.0);
                    d = join(d, roll, 1.4);
                    let (ribs, _) = trig::sin_cos(trig::atan2(p.y, p.x + 2.0) * 34.0);
                    d -= ribs * 0.07 * smooth(147.0, 150.0, p.z);
                }
                both(d, (97.0 - p.z).max(p.z - neck), 0.6)
            }));
            if !knit {
                add('q', 4, 0.42, 700, Follow::Trunk, v(-13.0, -13.0, 144.0), v(12.0, 13.0, 158.0),
                    Box::new(move |p| collar(p, 0.0, if short { 1.8 } else { 0.7 })));
            }
            if short {
                // The forearms are bare.
                add('c', 10, 0.7, 700, Follow::Hands, v(-9.0, -50.0, 92.0), v(9.0, 50.0, 124.0), Box::new(move |p| {
                    let e = even(p);
                    let d = limb(e, ELBOW, WRIST, 4.5 + b.arms * 0.6, 2.75);
                    join(d, egg(e, body::lerp3(ELBOW, WRIST, 0.25), v(4.9, 4.4, 8.0)), 2.0)
                }));
            }
            belt(who, add);
            match who.top {
                Top::Guard => vest(who, add, 0.0),
                Top::Heavy => {
                    vest(who, add, 1.3);
                    pads(who, add);
                }
                Top::Knit => harness(who, add),
                _ => {}
            }
        }
    }
}

fn belt(who: &'static Person, add: &mut Add) {
    let b = &who.build;
    let hung = matches!(who.top, Top::Guard | Top::Heavy | Top::Knit);
    add('s', 26, 0.62, 620, Follow::Trunk, v(-19.0, -26.0, 93.0), v(20.0, 26.0, 105.0), Box::new(move |p| {
        let near = trunk(p, b, 1.4).min(trousers(p, b, 0.9, 0.0, 40.0));
        let mut d = patch(near, 0.7, 0.55, (p.z - 99.4).abs() - 2.0);
        if hung {
            // Pouches round it.
            for (y, w) in [(-15.0, 2.6), (-9.5, 2.2), (11.0, 2.4)] {
                let q = v(p.x, p.y - y, p.z - 98.6);
                let pouch = both((near - 1.6).abs() - 1.5, (q.y.abs() - w).max(q.z.abs() - 3.6).max(-p.x - 3.0), 0.8);
                d = join(d, pouch, 0.3);
            }
        }
        d
    }));
    add('v', 70, 0.4, 120, Follow::Trunk, v(6.0, -4.0, 95.0), v(20.0, 4.0, 104.0), Box::new(move |p| {
        let near = trunk(p, b, 1.4).min(trousers(p, b, 0.9, 0.0, 40.0));
        patch(near, 1.35, 0.42, front(p, 0.0, 99.4, 2.5, 1.9, 0.4))
    }));
}

/// A vest of plates over the shirt: its shell, its pouches and its straps.
fn vest(who: &'static Person, add: &mut Add, more: f32) {
    let b = &who.build;
    let shell = move |p: Vec3| trunk(p, b, 2.0 + more);
    let region = move |p: Vec3| {
        let e = even(p);
        let bottom = 103.5 - p.z + smooth(12.0, 0.0, e.y) * -1.5;
        let top = p.z - 143.0 - smooth(6.0, 9.0, e.y) * 8.0 * smooth(16.0, 11.0, e.y);
        let arms = 11.5 - (e - v(-1.0, 25.0 + b.shoulders, 139.0)).length();
        bottom.max(top).max(arms)
    };
    add('u', 5, 0.85, 1500, Follow::Trunk, v(-22.0, -25.0, 100.0), v(24.0, 25.0, 154.0),
        Box::new(move |p| {
            let (wave, _) = trig::sin_cos(p.z * 1.55);
            // Rows of webbing.
            let web = smooth(0.55, 0.9, wave) * 0.22 * smooth(105.0, 107.0, p.z) * smooth(141.0, 139.0, p.z);
            patch(shell(p), 0.9, 1.15 + more * 0.3 + web, region(p))
        }));
    add('u', 5, 0.62, 1100, Follow::Trunk, v(4.0, -18.0, 103.0), v(28.0, 18.0, 142.0), Box::new(move |p| {
        let near = shell(p) - 2.0 - more * 0.3;
        let mut d = 1e3f32;
        for (y, z, w, h, deep) in [
            (-10.4, 111.5, 2.9, 5.2, 1.7), (-3.5, 111.5, 2.9, 5.2, 1.7), (3.5, 111.5, 2.9, 5.2, 1.7),
            (10.4, 111.5, 2.9, 4.6, 1.9), (-8.5, 131.0, 3.4, 3.0, 1.2),
        ] {
            let face = front(p, y, z, w, h, 0.9);
            let pouch = both((near - deep * 0.5).abs() - deep * 0.55, face, 0.9);
            // The flap over it.
            let flap = both((near - deep * 0.6).abs() - deep * 0.6, front(p, y, z + h * 0.62, w + 0.2, h * 0.42, 0.6), 0.6);
            d = d.min(join(pouch, flap, 0.2));
        }
        d
    }));
    // A radio at the shoulder, its aerial and its wire.
    add('o', 24, 0.42, 420, Follow::Trunk, v(2.0, 5.0, 122.0), v(24.0, 17.0, 152.0), Box::new(move |p| {
        let near = shell(p) - 2.0 - more * 0.3;
        let radio = both((near - 1.1).abs() - 1.3, front(p, 9.6, 130.0, 2.3, 4.6, 0.7), 0.6);
        let aerial = both((near - 1.4).abs() - 0.45, front(p, 11.0, 139.0, 0.45, 5.5, 0.4), 0.3);
        radio.min(aerial)
    }));
}

/// Plates at the shoulders, the elbows and the knees.
fn pads(who: &'static Person, add: &mut Add) {
    let b = &who.build;
    add('x', 30, 0.75, 900, Follow::Trunk, v(-14.0, -52.0, 108.0), v(16.0, 52.0, 156.0), Box::new(move |p| {
        let e = even(p);
        let s = SHOULDER + v(0.0, b.shoulders + 1.5, -1.0);
        let near = sleeve(p, b, 2.0, 0.0, 0.96);
        let cap = both((near - 1.4).abs() - 0.8, (e - s - v(0.0, 3.0, 0.0)).length() - 9.5, 0.7);
        let cap = both(cap, 5.5 - (e.y - s.y + 9.0), 0.7);
        let elbow = both((near - 0.9).abs() - 0.7, (e - ELBOW - v(-5.0, 1.0, 0.0)).length() - 6.6, 0.6);
        cap.min(elbow)
    }));
    add('x', 30, 0.75, 700, Follow::Legs, v(-6.0, -24.0, 36.0), v(20.0, 24.0, 64.0), Box::new(move |p| {
        let e = even(p);
        let near = trousers(p, b, 1.4, 0.0, 13.0);
        both((near - 1.3).abs() - 0.9, (e - v(8.0, 10.4, 49.0)).length() - 8.2, 0.7)
    }));
}

/// Straps over the shoulders to a holster under each arm.
fn harness(who: &'static Person, add: &mut Add) {
    let b = &who.build;
    add('s', 34, 0.55, 1300, Follow::Trunk, v(-18.0, -26.0, 108.0), v(22.0, 26.0, 154.0), Box::new(move |p| {
        let e = even(p);
        let near = trunk(p, b, 0.55);
        // From the shoulder down past the breast to the ribs, and across the back.
        let strap = if p.x > 0.0 {
            let t = ((148.0 - p.z) / 32.0).clamp(0.0, 1.0);
            (e.y - lerp(9.0, 15.5, t)).abs() - 1.35
        } else {
            let t = ((148.0 - p.z) / 34.0).clamp(0.0, 1.0);
            (e.y - lerp(9.0, 0.5, t * 1.3)).abs() - 1.35
        };
        let region = strap.max(112.0 - p.z);
        let band = (p.z - 116.0 - e.y * 0.05).abs() - 1.3;
        let band = band.max(8.0 - e.y).max(-p.x - 14.0);
        let straps = patch(near, 0.45, 0.42, region.min(band));
        let holster = brick(turn(e, v(3.0, 19.5, 119.0), Turn3::about(vec3(0.0, 1.0, 0.0), 0.35)),
            v(3.0, 19.0 + b.chest * 0.5, 119.0), v(5.2, 1.6, 3.4), 1.2);
        join(straps, holster, 0.4)
    }));
}

fn glasses(q: Vec3) -> f32 {
    let e = even(q);
    let front = v(9.4 - e.y * e.y * 0.045, 3.45, 11.2);
    let mut lens = egg(e, front, v(0.55, 2.55, 1.85));
    lens = both(lens, (e.x - front.x).abs() - 0.22, 0.1);
    let bridge = limb(e, v(9.7, 0.0, 11.7), v(9.4, 1.4, 11.7), 0.22, 0.22);
    let side = limb(e, v(8.2, 5.9, 11.9), v(-0.5, 7.75, 12.0), 0.26, 0.24);
    let hook = limb(e, v(-0.5, 7.75, 12.0), v(-2.0, 7.6, 10.2), 0.24, 0.2);
    lens.min(bridge).min(side).min(hook)
}

fn cap(q: Vec3) -> f32 {
    let crown = egg(q, v(-0.7, 0.0, 15.0), v(10.6, 8.7, 9.4));
    let crown = both((crown - 0.2).abs() - 0.5, 14.6 - q.z + smooth(2.0, -8.0, q.x) * 1.4, 0.5);
    let bend = q.y * q.y * 0.045;
    let brim = {
        let (x, y) = ((q.x - 7.0) / 9.8, q.y / 7.4);
        let oval = ((x * x + y * y).sqrt() - 1.0) * 7.4;
        both(oval, (q.z - 15.0 + bend + (q.x - 9.0) * 0.12).abs() - 0.34, 0.25).max(6.0 - q.x)
    };
    let band = both((egg(q, v(-0.7, 0.0, 15.0), v(10.6, 8.7, 9.4)) - 0.55).abs() - 0.35, (q.z - 15.6).abs() - 1.0, 0.3);
    let button = ball(q, v(-0.7, 0.0, 24.8), 0.75);
    join(join(crown, brim, 0.7), band, 0.2).min(button)
}

fn helmet(q: Vec3) -> f32 {
    let e = even(q);
    let shell = egg(q, v(-0.8, 0.0, 14.2), v(12.4, 10.4, 11.2));
    // Down over the ears, up over the face.
    let edge = 14.8 - q.z - smooth(6.0, 1.5, q.x) * 7.4;
    let shell = both((shell - 0.2).abs() - 0.75, edge, 0.7);
    let rail = brick(e, v(-0.5, 10.7, 15.5), v(4.5, 0.8, 0.9), 0.4);
    let mount = brick(q, v(11.5, 0.0, 19.5), v(1.0, 2.0, 1.8), 0.6);
    join(join(shell, rail, 0.4), mount, 0.5)
}

/// The eyes: a ball each, its color by how far from the way it looks.
pub fn eyes() -> [(Vec3, f32); 2] {
    [-1.0, 1.0].map(|side| (HEAD_AT + head::eye(side), EYEBALL * 1.0))
}
