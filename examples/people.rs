//! Makes the people and the guns, in simple shapes and flat colors, and writes them
//! as `assets/people.mesh`: `cargo run -q --release --example people`. A part is a
//! `solid` that hangs from the bone of its name in `src/figure.rs`: `wren_head` is a
//! person's own, and `coat_teal_chest` is of an outfit in one of its colors.

use std::fmt::Write as _;

use assassins::figure::{CM, REST};
use assassins::town::{HOUSES, PANE};
use engine::prelude::*;

/// A shape's cut across: how far along it is, from where to where ahead, half its
/// width, and how much its corners are cut off.
type Cut = [f32; 5];

/// A key of the palette, and how much lighter it is, in hundredths: one key serves
/// a coat and its lapels.
type Ink = (char, i32);

const fn ink(key: char) -> Ink {
    (key, 0)
}

/// A part being made, in centimeters from its bone.
#[derive(Default)]
struct Part {
    corners: Vec<Vec3>,
    faces: Vec<([usize; 3], Ink)>,
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

fn unit(a: Vec3) -> Vec3 {
    a * (1.0 / a.length())
}

impl Part {
    /// A shape through `cuts` along `way`, in one color.
    fn loft(&mut self, way: Vec3, cuts: &[Cut], ink: Ink) -> &mut Part {
        let way = unit(way);
        let ahead = vec3(1.0, 0.0, 0.0);
        let ahead = unit(ahead - way * way.dot(ahead));
        let side = cross(way, ahead);
        let first = self.corners.len();
        for &[along, from, to, half, off] in cuts {
            let mut at = |a: f32, s: f32| self.corners.push(way * along + ahead * a + side * s);
            let off = off.max(0.02);
            for (a, s) in [
                (to, off - half), (to, half - off), (to - off, half), (from + off, half),
                (from, half - off), (from, off - half), (from + off, -half), (to - off, -half),
            ] {
                at(a, s);
            }
        }
        for k in 0..cuts.len() - 1 {
            for j in 0..8 {
                let (a, b) = (first + k * 8 + j, first + k * 8 + (j + 1) % 8);
                self.faces.push(([a, b, b + 8], ink));
                self.faces.push(([a, b + 8, a + 8], ink));
            }
        }
        let last = first + (cuts.len() - 1) * 8;
        for j in 1..7 {
            self.faces.push(([first, first + j + 1, first + j], ink));
            self.faces.push(([last, last + j, last + j + 1], ink));
        }
        self
    }

    /// A box from corner to corner.
    fn brick(&mut self, low: Vec3, high: Vec3, ink: Ink) -> &mut Part {
        let first = self.corners.len();
        for z in [low.z, high.z] {
            for (x, y) in [(low.x, low.y), (high.x, low.y), (high.x, high.y), (low.x, high.y)] {
                self.corners.push(vec3(x, y, z));
            }
        }
        for [a, b, c, d] in [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]] {
            self.faces.push(([a, b, c].map(|k| first + k), ink));
            self.faces.push(([a, c, d].map(|k| first + k), ink));
        }
        self
    }

    /// A face of three or four corners, turned so that it is seen from outside `inside`.
    fn side(&mut self, corners: &[Vec3], inside: Vec3, ink: Ink) -> &mut Part {
        let first = self.corners.len();
        let out = cross(corners[1] - corners[0], corners[2] - corners[0]).dot(corners[0] - inside) > 0.0;
        self.corners.extend(corners);
        for k in 1..corners.len() - 1 {
            let [a, b, c] = if out { [0, k, k + 1] } else { [0, k + 1, k] };
            self.faces.push(([first + a, first + b, first + c], ink));
        }
        self
    }

    fn write(&self, name: &str, out: &mut String) {
        let _ = writeln!(out, "\nsolid {name}");
        let short = |v: f32| {
            let text = format!("{:.3}", v * CM);
            let text = text.trim_end_matches('0').trim_end_matches('.').to_string();
            if text == "-0" { "0".to_string() } else { text }
        };
        // Corners at one place are one, and a face with two of one is none.
        let mut kept: Vec<String> = Vec::new();
        let numbers: Vec<usize> = (self.corners.iter())
            .map(|p| {
                let text = format!("{} {} {}", short(p.x), short(p.y), short(p.z));
                kept.iter().position(|had| *had == text).unwrap_or_else(|| {
                    kept.push(text);
                    kept.len() - 1
                })
            })
            .collect();
        for (k, at) in kept.iter().enumerate() {
            let _ = writeln!(out, "corner c{k} {at}");
        }
        for (face, (key, shade)) in &self.faces {
            let [a, b, c] = face.map(|k| numbers[k]);
            if a != b && b != c && c != a {
                let nudge = if *shade == 0 { String::new() } else { format!(" nudge 0 {shade}") };
                let _ = writeln!(out, "triangle c{a} c{b} c{c} {key}{nudge}");
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Hair {
    Short,
    Swept,
    Knot,
    Bob,
    Bald,
    Cap,
    Helmet,
}

/// A person but for their clothes: the head, the neck and the hands.
struct Body {
    name: &'static str,
    skin: char,
    hair: (Hair, char),
    beard: Option<char>,
    glasses: bool,
    hands: char,
}

const fn body(name: &'static str, skin: char, hair: Hair, color: char, hands: char) -> Body {
    Body { name, skin, hair: (hair, color), beard: None, glasses: false, hands }
}

const BODIES: &[Body] = &[
    body("wren", 'a', Hair::Swept, 'd', 'e'),
    body("sable", 'c', Hair::Knot, 'e', 'e'),
    body("guard_0", 'a', Hair::Cap, 'p', 'a'),
    body("guard_1", 'c', Hair::Cap, 'p', 'c'),
    body("guard_2", 'b', Hair::Cap, 'p', 'b'),
    body("heavy_0", 'a', Hair::Helmet, 's', 'e'),
    body("heavy_1", 'c', Hair::Helmet, 's', 'e'),
    Body { beard: Some('f'), ..body("vale", 'a', Hair::Swept, 'f', 'a') },
    Body { beard: Some('d'), ..body("brandt", 'b', Hair::Bald, 'd', 'b') },
    body("one", 'a', Hair::Bob, 'd', 'a'),
    body("two", 'c', Hair::Bob, 'e', 'c'),
    body("three", 'a', Hair::Knot, 'g', 'a'),
    Body { glasses: true, ..body("four", 'b', Hair::Short, 'e', 'b') },
    body("five", 'a', Hair::Short, '2', 'a'),
    Body { beard: Some('e'), glasses: true, ..body("six", 'c', Hair::Short, 'e', 'c') },
    Body { glasses: true, ..body("roth", 'a', Hair::Bald, 'f', 'e') },
    Body { beard: Some('m'), ..body("hale", 'a', Hair::Short, 'm', 'a') },
    body("dock_0", 'c', Hair::Cap, '1', 'm'),
    Body { beard: Some('d'), ..body("dock_1", 'b', Hair::Cap, '1', 'm') },
    body("ilse", 'a', Hair::Bob, 'f', 'e'),
    Body { glasses: true, ..body("anton", 'a', Hair::Short, 'f', 'e') },
    body("krag", 'a', Hair::Knot, 'h', 'e'),
    Body { beard: Some('x'), ..body("stroud", 'a', Hair::Cap, 's', 'e') },
];

/// The colors an outfit comes in, by their names in `src/look.rs`.
const PAINTS: &[(&str, char)] = &[
    ("charcoal", 'i'), ("wine", 'u'), ("cream", 'v'), ("teal", 'w'), ("orange", 'x'), ("lilac", 'y'), ("olive", '3'),
    ("blue", 'o'),
];

/// What a person wears, each with a shape of its own.
#[derive(Clone, Copy, PartialEq)]
enum Outfit {
    /// A jacket, a white shirt and a tie.
    Suit,
    /// A close knit under straps, with a scarf.
    Knit,
    /// A long coat with its collar up.
    Coat,
    /// A short jacket with a hood down the back.
    Hood,
    /// A dress to the knee.
    Dress,
    Guard,
    Armor,
    Staff,
    /// Work clothes under a bright vest with pale bands.
    Docker,
}

/// The outfits that come in every paint, then those that are always one.
const PAINTED: &[(&str, Outfit)] = &[
    ("suit", Outfit::Suit), ("knit", Outfit::Knit), ("coat", Outfit::Coat), ("hood", Outfit::Hood), ("dress", Outfit::Dress),
];
const PLAIN: &[(&str, Outfit, char)] =
    &[("guard", Outfit::Guard, 'o'), ("armor", Outfit::Armor, 'r'), ("staff", Outfit::Staff, 'h'), ("docker", Outfit::Docker, 'i')];

const UP: Vec3 = vec3(0.0, 0.0, 1.0);

type Parts = Vec<(&'static str, Part)>;

fn add(parts: &mut Parts, bone: &'static str, make: impl Fn(&mut Part)) {
    let mut made = Part::default();
    make(&mut made);
    parts.push((bone, made));
}

/// The way a bone runs and how long it is.
fn bone(name: &str) -> (Vec3, f32) {
    let bone = REST.iter().find(|bone| bone.name == name).expect("a bone");
    (bone.end - bone.at, (bone.end - bone.at).length())
}

/// What one wears in the color `main`.
fn outfit(outfit: Outfit, main: char) -> Parts {
    let up = UP;
    let cloth = ink(main);
    let dark = (main, -7);
    let slim = matches!(outfit, Outfit::Knit | Outfit::Dress);
    let w = match outfit {
        Outfit::Armor => 5.0,
        _ if slim => -3.0,
        Outfit::Coat => 1.5,
        _ => 0.0,
    };
    let legs = match outfit {
        Outfit::Suit => cloth,
        Outfit::Guard => ink('p'),
        Outfit::Armor => ink('r'),
        Outfit::Knit | Outfit::Hood => ink('n'),
        Outfit::Coat | Outfit::Dress | Outfit::Staff => ink('e'),
        Outfit::Docker => ink('n'),
    };
    let mut parts = Parts::new();
    let all = &mut parts;
    // The hips, and what hangs below the waist.
    add(all, "hips", |p| {
        p.loft(up, &[[-12.0, -8.0, 7.5, 14.0, 3.0], [1.0, -10.5, 9.5, 17.0, 4.0], [13.0, -9.5, 9.0, 15.5, 4.0]], legs);
        match outfit {
            Outfit::Suit => p.loft(up, &[[-9.0, -12.0, 11.0, 18.6, 4.0], [14.0, -10.6, 10.2, 16.6, 4.0]], cloth),
            Outfit::Coat => p.loft(up, &[[-34.0, -18.0, 17.0, 22.5, 5.0], [-2.0, -13.0, 13.6, 19.6, 4.0], [14.0, -11.0, 11.2, 17.4, 4.0]], cloth),
            Outfit::Dress => p.loft(up, &[[-38.0, -17.0, 17.0, 20.0, 6.0], [2.0, -11.6, 10.8, 17.4, 4.0], [14.0, -9.8, 9.4, 14.6, 4.0]], cloth),
            _ => p.loft(up, &[[8.5, -10.6, 10.0, 16.6, 4.0], [13.0, -10.6, 10.0, 16.6, 4.0]], ink('e')),
        };
    });
    // The trunk, from the waist to the shoulders.
    add(all, "chest", |p| {
        p.loft(up, &[
            [-15.0, -9.5, 9.6, 15.6 + w * 0.4, 4.0], [4.0, -11.5, 12.4, 18.6 + w * 0.8, 5.0],
            [18.0, -11.0, 11.0, 21.0 + w, 5.0], [26.5, -7.5, 6.5, 10.0, 3.0],
        ], cloth);
        // A wedge down the open front, `half` wide at its top.
        let wedge = |p: &mut Part, half: f32, foot: f32, out: f32, ink: Ink| {
            p.loft(up, &[[foot, 11.0, 12.8 + out, 0.6, 0.0], [4.0f32.max(foot + 1.0), 11.0, 12.9 + out, half * 0.42, 0.0],
                [17.0, 9.5, 11.7 + out, half, 0.0], [26.4, 4.0, 7.2 + out, half * 0.9, 0.0]], ink);
        };
        match outfit {
            Outfit::Suit => {
                wedge(p, 8.8, -4.0, 0.2, dark);
                wedge(p, 5.6, 0.0, 0.8, ink('h'));
                p.loft(up, &[[2.0, 12.0, 14.6, 0.6, 0.0], [5.5, 12.0, 14.5, 2.3, 0.0], [17.0, 9.0, 13.4, 1.8, 0.0], [23.4, 5.0, 10.6, 1.5, 0.0]], ink('k'));
            }
            Outfit::Coat => {
                wedge(p, 9.4, -12.0, 0.2, dark);
                wedge(p, 5.0, 4.0, 0.8, ink('e'));
                // The collar, up round the neck.
                p.loft(up, &[[22.0, -11.0, 6.0, 11.6, 4.0], [33.0, -12.6, 2.0, 10.6, 4.0]], dark);
            }
            Outfit::Hood => {
                p.loft(up, &[[14.0, -18.6, -7.0, 9.6, 4.0], [24.0, -19.0, -4.0, 11.4, 4.0], [31.0, -14.6, -3.0, 9.4, 3.4]], dark);
                p.brick(vec3(11.0, -0.9, -14.0), vec3(13.6, 0.9, 18.0), ink('h'));
                for side in [-1.0f32, 1.0] {
                    let (a, b) = (side * 4.0, side * 13.6);
                    p.brick(vec3(9.0, a.min(b), -12.0), vec3(13.0, a.max(b), -3.0), dark);
                }
            }
            Outfit::Knit => {
                for side in [-1.0f32, 1.0] {
                    let (a, b) = (side * 8.4, side * 11.4);
                    p.brick(vec3(-12.6, a.min(b), -2.0), vec3(-10.4, a.max(b), 22.0), ink('e'));
                    p.brick(vec3(10.6, a.min(b), -2.0), vec3(13.2, a.max(b), 19.0), ink('e'));
                    p.brick(vec3(-10.0, a.min(b), 19.0), vec3(10.8, a.max(b), 24.2), ink('e'));
                }
                p.brick(vec3(-13.0, -17.8, -4.0), vec3(13.6, 17.8, -0.6), ink('e'));
                // A scarf, a shade lighter.
                p.loft(up, &[[21.0, -9.6, 9.4, 10.0, 3.4], [31.0, -8.6, 8.4, 8.6, 3.0]], (main, 12));
            }
            Outfit::Dress => {
                p.loft(up, &[[-15.4, -10.2, 10.2, 15.0, 4.0], [-11.0, -10.4, 10.6, 15.2, 4.0]], dark);
                wedge(p, 4.6, 8.0, 0.2, dark);
            }
            Outfit::Guard => {
                p.loft(up, &[
                    [-14.0, -11.4, 11.6, 17.2, 4.0], [4.0, -13.0, 14.2, 19.6, 5.0], [16.0, -12.6, 13.0, 16.0, 4.0], [24.0, -8.6, 8.0, 12.6, 3.0],
                ], ink('q'));
                for y in [-13.0, -4.0, 5.0] {
                    p.brick(vec3(10.0, y, -11.0), vec3(16.4, y + 7.6, -2.0), ink('p'));
                }
                p.brick(vec3(10.0, 5.0, 7.0), vec3(15.4, 11.0, 11.0), ink('h'));
            }
            Outfit::Armor => {
                p.loft(up, &[
                    [-16.0, -13.0, 13.4, 20.0, 5.0], [4.0, -15.4, 17.0, 24.0, 6.0], [19.0, -14.4, 14.6, 20.0, 5.0], [26.0, -9.6, 9.4, 14.0, 3.0],
                ], ink('s'));
                p.brick(vec3(12.0, -11.0, -13.0), vec3(19.4, 11.0, -3.0), ink('r'));
                p.brick(vec3(-20.0, -13.0, -8.0), vec3(-12.0, 13.0, 16.0), ink('r'));
            }
            Outfit::Docker => {
                p.loft(up, &[
                    [-14.0, -11.4, 11.8, 17.4, 4.0], [4.0, -13.0, 14.0, 20.2, 5.0], [17.0, -12.4, 12.6, 18.4, 4.0], [25.0, -8.6, 8.0, 12.0, 3.0],
                ], ink('x'));
                p.loft(up, &[[-7.0, -12.8, 13.4, 19.0, 4.4], [-3.0, -13.2, 14.0, 19.6, 4.6]], ink('h'));
                p.loft(up, &[[6.0, -13.6, 14.4, 20.8, 5.0], [10.0, -13.4, 14.0, 20.6, 5.0]], ink('h'));
            }
            Outfit::Staff => {
                p.loft(up, &[[-15.4, -10.6, 11.0, 17.0, 4.0], [4.0, -12.4, 13.6, 18.0, 5.0], [15.0, -12.0, 12.4, 13.0, 4.0]], ink('e'));
                p.brick(vec3(8.0, -4.4, 18.4), vec3(12.6, 4.4, 21.6), ink('k'));
            }
        }
    });
    let fat = if outfit == Outfit::Armor { 1.4 } else if slim { -0.7 } else { 0.0 };
    for names in [["arm_l", "fore_l", "thigh_l", "shin_l", "foot_l"], ["arm_r", "fore_r", "thigh_r", "shin_r", "foot_r"]] {
        let (way, long) = bone(names[0]);
        add(all, names[0], |p| {
            p.loft(way, &[
                [-6.0, -5.0 - fat, 5.0 + fat, 4.6 + fat, 2.0], [2.0, -6.8 - fat, 6.8 + fat, 6.6 + fat, 2.4], [long + 1.0, -5.0 - fat, 5.0 + fat, 4.9 + fat, 1.8],
            ], cloth);
            if outfit == Outfit::Armor {
                p.loft(way, &[[-8.0, -7.0, 7.0, 6.6, 2.4], [0.0, -10.0, 10.0, 9.6, 3.0], [9.0, -9.6, 9.6, 9.0, 3.0]], ink('s'));
            }
        });
        let (way, long) = bone(names[1]);
        add(all, names[1], |p| {
            p.loft(way, &[[-1.6, -5.0 - fat, 5.0 + fat, 4.9 + fat, 1.8], [long - 1.0, -4.0 - fat, 4.0 + fat, 3.8 + fat, 1.4]], cloth);
            let cuff = match outfit {
                Outfit::Suit => ink('h'),
                _ => dark,
            };
            p.loft(way, &[[long - 3.4, -4.4 - fat, 4.4 + fat, 4.2 + fat, 1.4], [long + 1.2, -3.9, 3.9, 3.7, 1.2]], cuff);
        });
        let (way, long) = bone(names[2]);
        add(all, names[2], |p| {
            p.loft(way, &[[-6.0, -8.0, 8.0, 7.6, 3.0], [6.0, -9.6 - fat, 9.4 + fat, 8.8 + fat, 3.2], [long + 1.5, -6.4 - fat, 6.6 + fat, 6.4 + fat, 2.2]], legs);
        });
        let (way, long) = bone(names[3]);
        add(all, names[3], |p| {
            p.loft(way, &[[-1.5, -6.4 - fat, 6.4 + fat, 6.3 + fat, 2.2], [12.0, -7.2 - fat, 5.6 + fat, 6.2 + fat, 2.2], [long - 1.0, -5.0, 5.2, 5.2, 1.8]], legs);
            if outfit == Outfit::Armor {
                p.loft(way, &[[-7.0, 2.0, 9.4, 6.4, 2.0], [6.0, 2.0, 10.0, 7.0, 2.0]], ink('s'));
            }
        });
        add(all, names[4], |p| {
            // From the ankle down: a heel, a toe and a sole.
            p.loft(up, &[[-9.0, -7.6, 19.4, 5.0, 2.0], [-6.4, -7.8, 19.8, 5.2, 2.0], [-2.6, -6.6, 11.0, 4.6, 1.8], [2.6, -5.2, 5.8, 4.4, 1.6]], ink('0'));
        });
    }
    parts
}

/// The head, the neck and the hands of one person.
fn head(look: &Body) -> Parts {
    let up = UP;
    let mut parts = Parts::new();
    let skin = ink(look.skin);
    add(&mut parts, "neck", |p| {
        p.loft(up, &[[-3.0, -5.6, 5.4, 6.2, 2.0], [14.0, -5.0, 5.0, 5.6, 2.0]], skin);
    });
    // A jaw, a face and a crown, and what is on it.
    add(&mut parts, "head", |p| {
        p.loft(up, &[
            [-1.0, -7.0, 8.4, 5.6, 2.4], [6.0, -9.4, 10.6, 8.4, 3.2], [17.0, -10.4, 10.2, 9.0, 3.2], [23.0, -8.0, 7.2, 6.6, 2.6],
        ], skin);
        p.loft(up, &[[6.6, 9.4, 13.2, 1.9, 0.0], [13.4, 9.0, 11.2, 1.1, 0.0]], skin);
        for side in [-1.0f32, 1.0] {
            let y = side * 4.2;
            p.brick(vec3(9.6, y - 1.1, 11.6), vec3(10.9, y + 1.1, 13.6), ink('e'));
        }
        let (hair, key) = look.hair;
        let k = ink(key);
        let cap = |p: &mut Part, foot: f32| {
            // The crown, and the back and the sides of it.
            p.loft(up, &[[16.4, -11.6, 11.0, 10.2, 3.4], [22.0, -10.8, 10.6, 9.4, 3.4], [26.6, -7.6, 6.6, 6.4, 3.0]], k);
            p.loft(up, &[[foot, -11.8, -1.0, 9.8, 3.4], [17.0, -11.8, 1.6, 10.0, 3.4]], k);
        };
        match hair {
            Hair::Short => cap(p, 7.0),
            Hair::Swept => {
                cap(p, 7.0);
                // Up and over from the brow.
                p.loft(up, &[[18.0, -4.0, 12.6, 8.6, 3.0], [27.0, -8.0, 11.4, 7.0, 3.0], [29.4, -7.0, 5.0, 4.6, 2.0]], k);
            }
            Hair::Knot => {
                cap(p, 6.0);
                p.loft(up, &[[15.0, -17.6, -10.4, 3.4, 1.6], [19.0, -19.6, -9.8, 4.8, 2.0], [24.0, -17.0, -10.4, 3.2, 1.6]], k);
            }
            Hair::Bob => {
                cap(p, -1.0);
                p.loft(up, &[[-2.0, -12.6, 4.6, 11.4, 3.4], [16.6, -11.8, 5.0, 10.6, 3.4]], k);
            }
            Hair::Bald => {
                p.loft(up, &[[6.0, -11.0, -3.0, 9.6, 3.2], [13.0, -11.0, -2.0, 9.8, 3.2]], k);
            }
            Hair::Cap => {
                p.loft(up, &[[6.6, -10.6, -3.0, 9.4, 3.2], [16.0, -10.8, -1.6, 9.8, 3.2]], ink('d'));
                p.loft(up, &[[15.4, -11.4, 11.6, 10.6, 3.6], [22.0, -11.8, 11.4, 11.0, 3.8], [26.4, -8.8, 7.6, 7.6, 3.4]], k);
                p.brick(vec3(8.0, -8.0, 15.4), vec3(18.6, 8.0, 17.0), (key, -5));
            }
            Hair::Helmet => {
                p.loft(up, &[[4.0, -13.4, -1.0, 12.6, 4.0], [15.0, -13.8, 1.0, 13.0, 4.0]], k);
                p.loft(up, &[[14.6, -13.8, 13.8, 13.0, 4.4], [23.0, -12.8, 12.4, 11.8, 4.4], [29.0, -8.0, 7.0, 7.6, 3.4]], k);
                p.loft(up, &[[9.4, 4.0, 13.8, 10.2, 3.6], [15.2, 4.0, 14.8, 10.8, 3.6]], ink('t'));
            }
        }
        if let Some(key) = look.beard {
            p.loft(up, &[[-3.0, -2.0, 10.4, 5.4, 2.4], [2.4, -4.0, 12.0, 8.6, 3.0], [6.2, -4.0, 11.8, 9.2, 3.2]], ink(key));
        }
        if look.glasses {
            p.brick(vec3(9.8, -7.6, 10.8), vec3(11.9, -1.2, 14.4), ink('e'));
            p.brick(vec3(9.8, 1.2, 10.8), vec3(11.9, 7.6, 14.4), ink('e'));
            p.brick(vec3(9.8, -8.8, 13.0), vec3(11.4, 8.8, 14.2), ink('e'));
        }
    });
    for name in ["hand_l", "hand_r"] {
        let (way, long) = bone(name);
        add(&mut parts, name, |p| {
            // A mitt, with a thumb ahead of it.
            let c = ink(look.hands);
            p.loft(way, &[[-1.0, -3.4, 3.4, 2.7, 1.0], [5.0, -4.8, 4.8, 2.9, 1.0], [long - 2.6, -4.2, 4.0, 2.4, 1.0]], c);
            p.loft(way, &[[2.0, 2.0, 6.0, 1.7, 0.4], [8.4, 4.4, 7.2, 1.5, 0.4]], c);
        });
    }
    parts
}

fn guns(out: &mut String) {
    for (name, quiet) in [("pistol", false), ("pistol_quiet", true)] {
        let mut p = Part::default();
        p.brick(vec3(-5.0, -1.4, 5.0), vec3(13.0, 1.4, 8.4), ink('z'));
        p.brick(vec3(-4.4, -1.3, -6.0), vec3(0.6, 1.3, 5.0), ink('e'));
        p.brick(vec3(-4.0, -1.2, 3.6), vec3(11.0, 1.2, 5.2), ink('e'));
        p.brick(vec3(2.6, -0.4, 1.0), vec3(6.4, 0.4, 1.9), ink('e'));
        if quiet {
            p.brick(vec3(13.0, -1.8, 4.9), vec3(29.0, 1.8, 8.5), ink('e'));
        }
        p.write(name, out);
    }
    let mut p = Part::default();
    p.brick(vec3(-5.0, -2.1, 3.0), vec3(24.0, 2.1, 10.0), ink('e'));
    p.brick(vec3(-4.2, -1.5, -7.0), vec3(0.8, 1.5, 3.4), ink('e'));
    p.brick(vec3(24.0, -2.5, 4.8), vec3(44.0, 2.5, 9.8), ink('s'));
    p.brick(vec3(44.0, -1.0, 6.6), vec3(60.0, 1.0, 8.6), ink('z'));
    p.brick(vec3(-26.0, -1.8, 1.0), vec3(-14.0, 1.8, 9.0), ink('s'));
    p.brick(vec3(-15.0, -1.3, 6.0), vec3(-4.0, 1.3, 8.8), ink('e'));
    p.brick(vec3(10.0, -1.4, -10.0), vec3(15.4, 1.4, 3.4), ink('z'));
    p.brick(vec3(5.0, -1.5, 10.0), vec3(13.0, 1.5, 14.6), ink('z'));
    p.write("rifle", out);

    // Two barrels' worth of steel over a wooden pump, and a wooden stock.
    let mut p = Part::default();
    p.brick(vec3(-5.0, -2.2, 3.0), vec3(17.0, 2.2, 10.4), ink('z'));
    p.brick(vec3(-4.6, -1.5, -7.0), vec3(0.4, 1.5, 3.4), ink('2'));
    p.brick(vec3(17.0, -1.7, 6.8), vec3(63.0, 1.7, 10.2), ink('e'));
    p.brick(vec3(17.0, -1.3, 3.4), vec3(56.0, 1.3, 6.4), ink('z'));
    p.brick(vec3(24.0, -2.7, 2.0), vec3(41.0, 2.7, 7.0), ink('m'));
    p.brick(vec3(-31.0, -1.9, -1.5), vec3(-14.0, 1.9, 7.4), ink('m'));
    p.brick(vec3(-15.0, -1.6, 2.4), vec3(-4.0, 1.6, 7.8), ink('2'));
    p.write("shotgun", out);

    // Short, with a fat muffler as long as itself and a long clip.
    let mut p = Part::default();
    p.brick(vec3(-6.0, -2.0, 3.0), vec3(20.0, 2.0, 9.6), ink('s'));
    p.brick(vec3(-4.2, -1.4, -7.0), vec3(0.6, 1.4, 3.4), ink('e'));
    p.brick(vec3(20.0, -2.4, 4.4), vec3(44.0, 2.4, 9.2), ink('e'));
    p.brick(vec3(8.0, -1.3, -15.0), vec3(12.4, 1.3, 3.4), ink('e'));
    p.brick(vec3(-22.0, -0.7, 7.4), vec3(-6.0, 0.7, 9.0), ink('z'));
    p.brick(vec3(-23.0, -1.4, 0.0), vec3(-21.0, 1.4, 9.4), ink('z'));
    p.brick(vec3(2.0, -1.0, 9.6), vec3(8.0, 1.0, 12.8), ink('t'));
    p.write("carbine", out);

    // As long as an arm and a leg, a thin barrel and a great glass on top.
    let mut p = Part::default();
    p.brick(vec3(-6.0, -1.9, 3.0), vec3(26.0, 1.9, 9.0), ink('3'));
    p.brick(vec3(-4.2, -1.5, -7.0), vec3(0.8, 1.5, 3.4), ink('3'));
    p.brick(vec3(26.0, -1.6, 4.0), vec3(46.0, 1.6, 7.6), ink('3'));
    p.brick(vec3(26.0, -0.9, 7.4), vec3(82.0, 0.9, 9.2), ink('e'));
    p.brick(vec3(82.0, -1.6, 6.8), vec3(88.0, 1.6, 9.9), ink('z'));
    p.brick(vec3(-32.0, -1.8, -1.0), vec3(-6.0, 1.8, 8.6), ink('3'));
    p.brick(vec3(-6.0, -1.7, 10.8), vec3(18.0, 1.7, 14.2), ink('e'));
    p.brick(vec3(18.0, -2.4, 10.0), vec3(24.0, 2.4, 15.0), ink('z'));
    p.brick(vec3(4.0, -0.8, 9.0), vec3(8.0, 0.8, 11.0), ink('z'));
    p.write("long_rifle", out);

    // A drum in the middle, a bright barrel, and a handle of wood.
    let mut p = Part::default();
    p.brick(vec3(-4.4, -1.4, -6.6), vec3(0.8, 1.4, 4.0), ink('2'));
    p.brick(vec3(-3.6, -1.3, 3.6), vec3(4.0, 1.3, 8.8), ink('f'));
    p.brick(vec3(1.4, -2.5, 3.6), vec3(7.4, 2.5, 8.4), ink('z'));
    p.brick(vec3(7.4, -1.2, 5.4), vec3(22.0, 1.2, 9.0), ink('f'));
    p.brick(vec3(7.4, -0.8, 3.8), vec3(17.0, 0.8, 5.4), ink('f'));
    p.brick(vec3(20.0, -0.4, 9.0), vec3(21.8, 0.4, 10.4), ink('t'));
    p.write("revolver", out);

    // A sheet as tall as a chest is from a knee, bent back at its sides, with a slit of
    // glass to look through. About its own middle.
    let mut p = Part::default();
    p.brick(vec3(-1.6, -21.0, -58.0), vec3(1.6, 21.0, 36.0), ink('s'));
    p.brick(vec3(-1.6, -21.0, 48.0), vec3(1.6, 21.0, 60.0), ink('s'));
    p.brick(vec3(-1.2, -21.0, 36.0), vec3(1.0, 21.0, 48.0), ink('t'));
    for side in [-1.0f32, 1.0] {
        let (a, b) = (side * 21.0, side * 31.0);
        p.brick(vec3(-5.6, a.min(b), -56.0), vec3(-2.4, a.max(b), 58.0), ink('r'));
    }
    p.brick(vec3(1.6, -14.0, -34.0), vec3(2.4, 14.0, -22.0), ink('h'));
    p.brick(vec3(1.6, -21.0, 12.0), vec3(2.8, 21.0, 15.0), ink('e'));
    p.brick(vec3(-7.0, -8.0, 0.0), vec3(-1.6, -5.0, 14.0), ink('e'));
    p.write("shield", out);

    // What one in plates has over all else. His back is open, and what is on it is bright.
    let (steel, edge) = (('z', 6), ('z', 22));
    let mut p = Part::default();
    p.loft(UP, &[[-18.0, 2.0, 21.0, 22.0, 8.0], [4.0, 2.0, 25.0, 27.0, 9.0], [22.0, 0.0, 21.0, 24.0, 8.0], [30.0, 0.0, 14.0, 16.0, 6.0]], steel);
    p.loft(UP, &[[25.0, -12.0, 16.0, 17.0, 6.0], [37.0, -12.0, 15.0, 15.0, 6.0]], ('z', -4));
    p.brick(vec3(19.0, -12.0, -10.0), vec3(26.6, 12.0, -6.0), edge);
    p.brick(vec3(20.0, -14.0, 9.0), vec3(26.4, 14.0, 12.0), ink('t'));
    p.brick(vec3(-26.0, -9.0, -10.0), vec3(-14.0, 9.0, 18.0), ink('x'));
    p.brick(vec3(-27.0, -9.6, 2.0), vec3(-13.0, 9.6, 5.0), ink('e'));
    p.write("plates_chest", out);
    let mut p = Part::default();
    p.loft(UP, &[[-4.0, -12.0, 15.0, 13.0, 5.0], [16.0, -14.0, 16.4, 14.4, 5.0], [27.0, -11.0, 13.0, 12.0, 5.0], [31.0, -5.0, 6.0, 6.0, 3.0]], steel);
    p.brick(vec3(12.0, -9.0, 10.4), vec3(17.4, 9.0, 13.8), ink('t'));
    p.write("plates_head", out);
    for side in ["l", "r"] {
        let mut p = Part::default();
        p.loft(bone(&format!("arm_{side}")).0, &[[-10.0, -10.0, 10.0, 9.0, 4.0], [0.0, -13.0, 13.0, 12.0, 4.0], [14.0, -11.0, 11.0, 10.0, 4.0]], edge);
        p.write(&format!("plates_arm_{side}"), out);
    }
    let mut p = Part::default();
    p.loft(vec3(0.0, 0.0, -1.0), &[[2.0, 1.0, 13.0, 9.6, 3.0], [18.0, 1.0, 14.0, 10.4, 3.0], [34.0, 2.0, 11.0, 8.0, 3.0]], steel);
    p.write("plates_leg", out);

    // Two thin tubes one over the other, and a dart's tail behind.
    let mut p = Part::default();
    p.brick(vec3(-4.4, -1.3, -6.0), vec3(0.6, 1.3, 5.0), ink('w'));
    p.brick(vec3(-5.0, -1.6, 4.6), vec3(6.0, 1.6, 10.0), ink('h'));
    p.brick(vec3(6.0, -0.9, 7.6), vec3(24.0, 0.9, 9.4), ink('f'));
    p.brick(vec3(6.0, -0.9, 4.8), vec3(24.0, 0.9, 6.6), ink('f'));
    p.brick(vec3(-8.0, -1.0, 7.4), vec3(-5.0, 1.0, 9.4), ink('x'));
    p.write("dart_pistol", out);
}

/// What the belt holds, each about its own middle at the foot.
fn gear(out: &mut String) {
    let up = vec3(0.0, 0.0, 1.0);
    let mut write = |name: &str, make: &dyn Fn(&mut Part)| {
        let mut p = Part::default();
        make(&mut p);
        p.write(name, out);
    };
    write("rock", &|p| {
        p.loft(up, &[[0.0, -3.6, 4.4, 3.4, 1.4], [3.0, -5.2, 5.0, 4.4, 1.8], [6.4, -2.6, 3.2, 2.6, 1.0]], ink('f'));
    });
    // A ball of smoke, half a meter to each side at a scale of one.
    write("puff", &|p| {
        p.loft(up, &[[-50.0, -20.0, 20.0, 20.0, 9.0], [-26.0, -45.0, 45.0, 45.0, 19.0], [8.0, -50.0, 50.0, 50.0, 21.0],
            [36.0, -34.0, 34.0, 34.0, 14.0], [50.0, -14.0, 14.0, 14.0, 6.0]], ink('f'));
    });
    write("ringer", &|p| {
        p.brick(vec3(-3.8, -7.4, 0.0), vec3(3.8, 7.4, 1.6), ink('e'));
        p.brick(vec3(-3.2, -5.6, 1.6), vec3(3.2, 6.6, 2.0), ink('w'));
    });
    for (name, band) in [("smoke", 'f'), ("flash", 'z')] {
        write(name, &|p| {
            p.loft(up, &[[0.0, -3.2, 3.2, 3.2, 1.2], [11.0, -3.2, 3.2, 3.2, 1.2]], ink(band));
            p.loft(up, &[[3.0, -3.5, 3.5, 3.5, 1.3], [6.0, -3.5, 3.5, 3.5, 1.3]], ink(if name == "smoke" { 'x' } else { 'h' }));
            p.brick(vec3(-1.2, -1.2, 11.0), vec3(1.2, 1.2, 14.0), ink('e'));
        });
    }
    write("charge", &|p| {
        p.brick(vec3(-9.0, -7.0, 0.0), vec3(9.0, 7.0, 5.0), ink('v'));
        p.brick(vec3(-9.4, -1.6, -0.2), vec3(9.4, 1.6, 5.4), ink('e'));
        p.brick(vec3(-4.0, -4.6, 5.0), vec3(4.0, 4.6, 8.0), ink('e'));
        p.brick(vec3(2.0, 1.0, 8.0), vec3(3.6, 2.6, 9.4), ink('k'));
    });
    write("medkit", &|p| {
        p.brick(vec3(-6.0, -12.0, 0.0), vec3(6.0, 12.0, 17.0), ink('k'));
        p.brick(vec3(-6.4, -1.8, 4.0), vec3(6.4, 1.8, 14.0), ink('h'));
        p.brick(vec3(-6.4, -5.0, 7.2), vec3(6.4, 5.0, 10.8), ink('h'));
        p.brick(vec3(-1.2, -4.0, 17.0), vec3(1.2, 4.0, 19.4), ink('e'));
    });
    write("rounds", &|p| {
        p.loft(up, &[[0.0, -15.0, 15.0, 26.0, 5.0], [20.0, -14.0, 14.0, 24.0, 6.0], [25.0, -7.0, 7.0, 19.0, 4.0]], ink('3'));
        p.brick(vec3(-15.6, -13.0, 2.0), vec3(15.6, -9.0, 21.0), ink('n'));
        p.brick(vec3(-15.6, 9.0, 2.0), vec3(15.6, 13.0, 21.0), ink('n'));
        p.brick(vec3(-1.6, -9.0, 24.0), vec3(1.6, 9.0, 30.0), ink('e'));
    });
    write("jammer", &|p| {
        p.brick(vec3(-3.0, -5.0, 0.0), vec3(3.0, 5.0, 14.0), ink('s'));
        for y in [-3.4, 0.0, 3.4] {
            p.brick(vec3(-0.7, y - 0.7, 14.0), vec3(0.7, y + 0.7, 26.0), ink('e'));
        }
        p.brick(vec3(3.0, -2.0, 8.0), vec3(3.5, 2.0, 11.0), ink('t'));
    });
    write("lock_gun", &|p| {
        p.brick(vec3(-3.0, -1.4, -6.0), vec3(1.6, 1.4, 5.0), ink('t'));
        p.brick(vec3(-5.0, -1.8, 4.6), vec3(9.0, 1.8, 9.0), ink('z'));
        p.brick(vec3(9.0, -0.4, 6.4), vec3(18.0, 0.4, 7.4), ink('f'));
    });
}

/// The points a stroke goes through.
type Stroke = [(f32, f32)];

/// The letters of the signs as strokes, in sevenths of their height: across from the
/// middle and up from the foot. They are cut like the game's own, narrow and square.
const LETTERS: [(char, &[&Stroke]); 13] = [
    ('M', &[&[(-1.9, 0.0), (-1.9, 7.0)], &[(1.9, 0.0), (1.9, 7.0)], &[(-1.8, 6.6), (0.0, 2.4), (1.8, 6.6)]]),
    ('K', &[&[(-1.5, 0.0), (-1.5, 7.0)], &[(1.5, 7.0), (-1.0, 3.2)], &[(-0.4, 4.0), (1.6, 0.0)]]),
    ('S', &[&[
        (1.5, 5.1), (1.5, 5.7), (0.8, 6.45), (-0.8, 6.45), (-1.5, 5.7), (-1.5, 4.6), (-0.9, 3.9),
        (0.9, 3.1), (1.5, 2.4), (1.5, 1.3), (0.8, 0.55), (-0.8, 0.55), (-1.5, 1.3), (-1.5, 1.9),
    ]]),
    ('T', &[&[(-1.8, 6.45), (1.8, 6.45)], &[(0.0, 0.0), (0.0, 6.0)]]),
    ('H', &[&[(-1.5, 0.0), (-1.5, 7.0)], &[(1.5, 0.0), (1.5, 7.0)], &[(-1.2, 3.5), (1.2, 3.5)]]),
    ('A', &[&[(-1.8, 0.0), (-0.3, 6.45), (0.3, 6.45), (1.8, 0.0)], &[(-1.1, 1.9), (1.1, 1.9)]]),
    ('L', &[&[(-1.4, 7.0), (-1.4, 0.55), (1.6, 0.55)]]),
    ('D', &[&[(-1.4, 0.0), (-1.4, 7.0)], &[(-1.2, 0.55), (0.7, 0.55), (1.5, 1.4), (1.5, 5.6), (0.7, 6.45), (-1.2, 6.45)]]),
    ('E', &[&[(1.5, 0.55), (-1.4, 0.55), (-1.4, 6.45), (1.5, 6.45)], &[(-1.2, 3.5), (1.2, 3.5)]]),
    ('N', &[&[(-1.5, 0.0), (-1.5, 7.0)], &[(1.5, 0.0), (1.5, 7.0)], &[(-1.45, 6.6), (1.45, 0.4)]]),
    ('P', &[&[(-1.4, 0.0), (-1.4, 7.0)], &[(-1.2, 6.45), (0.8, 6.45), (1.5, 5.7), (1.5, 3.8), (0.8, 3.05), (-1.2, 3.05)]]),
    ('I', &[&[(0.0, 0.0), (0.0, 7.0)]]),
    ('R', &[
        &[(-1.4, 0.0), (-1.4, 7.0)],
        &[(-1.2, 6.45), (0.8, 6.45), (1.5, 5.7), (1.5, 3.9), (0.8, 3.15), (-1.2, 3.15)],
        &[(0.3, 3.15), (1.5, 0.0)],
    ]),
];

/// How thick a stroke of a letter is, in the same parts.
const STROKE: f32 = 1.0;

/// A stroke through `line`, cut square at its ends and mitred at its corners.
fn stroke(p: &mut Part, line: &Stroke, ink: Ink) {
    let unit = 100.0 / 7.0;
    let aside = |a: (f32, f32), b: (f32, f32)| {
        let (x, z) = (b.0 - a.0, b.1 - a.1);
        let long = (x * x + z * z).sqrt();
        (-z / long, x / long)
    };
    let edge: Vec<[(f32, f32); 2]> = (0..line.len())
        .map(|k| {
            let before = aside(line[k.max(1) - 1], line[k.max(1)]);
            let after = aside(line[k.min(line.len() - 2)], line[k.min(line.len() - 2) + 1]);
            let (x, z) = (before.0 + after.0, before.1 + after.1);
            let by = STROKE / (x * x + z * z);
            [1.0, -1.0].map(|side| (line[k].0 + x * by * side, line[k].1 + z * by * side))
        })
        .collect();
    for ends in edge.windows(2) {
        let around = [ends[0][0], ends[1][0], ends[1][1], ends[0][1]];
        let at = |(x, z): (f32, f32), y: f32| vec3(x * unit, y, z * unit);
        let inside = around.iter().fold(vec3(0.0, 0.0, 0.0), |sum, &corner| sum + at(corner, 4.5) * 0.25);
        for y in [0.0, 9.0] {
            p.side(&around.map(|corner| at(corner, y)), inside, ink);
        }
        for k in 0..4 {
            let (a, b) = (around[k], around[(k + 1) % 4]);
            p.side(&[at(a, 0.0), at(b, 0.0), at(b, 9.0), at(a, 9.0)], inside, ink);
        }
    }
}

/// What stands outside the walls: the houses, the trees, the moon and the signs.
fn town(out: &mut String) {
    let up = vec3(0.0, 0.0, 1.0);
    let mut write = |name: &str, make: &dyn Fn(&mut Part)| {
        let mut p = Part::default();
        make(&mut p);
        p.write(name, out);
    };
    for (house, (wall, trim, roof)) in HOUSES.iter().zip([
        (('4', 0), ('v', -10), ('l', 8)),
        (('m', 10), ('v', 4), ('l', 12)),
        (('q', 18), ('h', -14), ('l', 10)),
        (('r', 14), ('v', -6), ('l', 8)),
        (('4', -6), ('v', -4), ('q', 4)),
    ]) {
        write(house.name, &|p| {
            let [half, deep, tall, rise] = [house.wide / 2.0, house.deep, house.tall, house.roof].map(|v| v * 100.0);
            // Its front is at y 0 and the rest behind it.
            p.brick(vec3(-half, -deep, 0.0), vec3(half, 0.0, tall), wall);
            p.brick(vec3(-half - 18.0, -deep - 18.0, tall), vec3(half + 18.0, 30.0, tall + 30.0), trim);
            p.brick(vec3(-half, 0.0, tall / house.floors as f32 - 12.0), vec3(half, 14.0, tall / house.floors as f32 + 12.0), trim);
            let (low, high) = (tall + 30.0, tall + 30.0 + rise);
            if rise > 0.0 {
                let (front, back, middle) = (30.0, -deep - 18.0, (12.0 - deep) / 2.0);
                let inside = vec3(0.0, middle, low);
                let (a, b) = (-half - 18.0, half + 18.0);
                p.side(&[vec3(a, front, low), vec3(b, front, low), vec3(b, middle, high), vec3(a, middle, high)], inside, roof);
                p.side(&[vec3(a, back, low), vec3(b, back, low), vec3(b, middle, high), vec3(a, middle, high)], inside, roof);
                for x in [a, b] {
                    p.side(&[vec3(x, front, low), vec3(x, back, low), vec3(x, middle, high)], inside, wall);
                }
            } else {
                // A flat roof with a rim, and a tank on it.
                p.brick(vec3(-half, -deep, low), vec3(half, 10.0, low + 50.0), wall);
                p.loft(up, &[[low + 90.0, -110.0, 110.0, 110.0, 60.0], [low + 300.0, -110.0, 110.0, 110.0, 60.0], [low + 370.0, -20.0, 20.0, 20.0, 8.0]], ('2', 0));
            }
            // A chimney.
            let x = half * 0.55;
            p.brick(vec3(x - 40.0, -deep * 0.5 - 45.0, low), vec3(x + 40.0, -deep * 0.5 + 45.0, high + 110.0), ('4', -8));
            p.brick(vec3(x - 50.0, -deep * 0.5 - 55.0, high + 110.0), vec3(x + 50.0, -deep * 0.5 + 55.0, high + 130.0), trim);
            // Its windows, all dark: the game lights some.
            for floor in 0..house.floors {
                for k in 0..house.across {
                    let at = house.window(floor, k) * 100.0;
                    let (w, h) = (PANE.x * 50.0, PANE.y * 50.0);
                    p.brick(vec3(at.x - w - 12.0, 0.0, at.y - h - 22.0), vec3(at.x + w + 12.0, 6.0, at.y - h), trim);
                    let corners = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(x, z)| vec3(at.x + x, 3.0, at.y + z));
                    p.side(&corners, vec3(at.x, -100.0, at.y), ('p', -4));
                }
            }
        });
    }
    write("tree", &|p| {
        p.loft(up, &[[0.0, -14.0, 14.0, 14.0, 5.0], [220.0, -9.0, 9.0, 9.0, 3.0]], ink('2'));
        p.loft(up, &[[170.0, -50.0, 60.0, 55.0, 24.0], [250.0, -130.0, 120.0, 125.0, 56.0], [340.0, -105.0, 115.0, 105.0, 46.0], [420.0, -30.0, 40.0, 35.0, 14.0]], ink('5'));
        p.loft(up, &[[260.0, 30.0, 110.0, 40.0, 18.0], [320.0, 20.0, 170.0, 80.0, 34.0], [390.0, 60.0, 120.0, 30.0, 12.0]], ('5', 7));
    });
    write("poplar", &|p| {
        p.loft(up, &[[0.0, -12.0, 12.0, 12.0, 4.0], [120.0, -8.0, 8.0, 8.0, 3.0]], ink('2'));
        p.loft(up, &[[80.0, -30.0, 30.0, 30.0, 12.0], [180.0, -75.0, 75.0, 75.0, 32.0], [340.0, -60.0, 60.0, 60.0, 26.0], [560.0, -4.0, 4.0, 4.0, 1.0]], ('5', -5));
    });
    // Firs under snow, a tall one and a broad one, about a meter and a half wide each way.
    for (name, tall, wide) in [("fir_a", 760.0, 150.0), ("fir_b", 520.0, 170.0)] {
        write(name, &|p| {
            p.loft(up, &[[0.0, -18.0, 18.0, 18.0, 6.0], [180.0, -12.0, 12.0, 12.0, 4.0]], ink('2'));
            for k in 0..4 {
                let t = k as f32 / 4.0;
                let (foot, half) = (tall * (0.2 + 0.76 * t * 0.86), wide * (1.0 - t * 0.78));
                let high = tall * 0.29;
                p.loft(up, &[[foot, -half, half, half, half * 0.42], [foot + high, -half * 0.12, half * 0.12, half * 0.12, half * 0.04]], ('5', -8 + k * 2));
                // What lies on it, a little up and in from its rim.
                p.loft(up, &[[foot + high * 0.34, -half * 0.76, half * 0.72, half * 0.74, half * 0.32], [foot + high * 1.03, -half * 0.1, half * 0.1, half * 0.1, half * 0.04]], ('h', 8));
            }
        });
    }
    // Mountains, sixty meters across: rock, and snow from halfway up.
    for (name, lean, tall) in [("peak_a", 500.0, 4600.0), ("peak_b", -700.0, 3600.0)] {
        write(name, &|p| {
            let cut = |t: f32, wide: f32| [tall * t, -wide + lean * t, wide * 0.92 + lean * t, wide * 0.8, wide * 0.3];
            p.loft(up, &[cut(-0.4, 4400.0), cut(0.18, 2800.0), cut(0.46, 1500.0)], ('q', 10));
            p.loft(up, &[cut(0.44, 1590.0), cut(0.7, 760.0), cut(1.0, 60.0)], ('h', 6));
            p.loft(up, &[cut(0.16, 1500.0), cut(0.52, 1380.0), cut(0.66, 400.0)].map(|[z, a, b, h, o]| [z, a - 900.0, b - 1300.0, h * 0.8, o * 0.8]), ('h', 2));
        });
    }
    // The lodge's roof, over thirty six meters by twenty two, its ridge along x, with snow
    // on it, and boards in its gables.
    write("lodge_roof", &|p| {
        let (half, deep, rise) = (1800.0, 1100.0, 620.0);
        let inside = vec3(0.0, 0.0, 200.0);
        for x in [-half, half] {
            p.side(&[vec3(x, -deep, 0.0), vec3(x, deep, 0.0), vec3(x, 0.0, rise)], inside, ('m', -4));
        }
        let (a, b, low, high) = (-half - 120.0, half + 120.0, -40.0, rise + 40.0);
        for side in [-1.0f32, 1.0] {
            let (eave, ridge) = (side * (deep + 120.0), 0.0);
            let slab = |p: &mut Part, foot: f32, thick: f32, out: f32, ink: Ink| {
                let (e, z) = (eave + side * out, low + foot);
                let corners = [vec3(a - out, e, z), vec3(b + out, e, z), vec3(b + out, ridge, high + foot), vec3(a - out, ridge, high + foot)];
                let over = corners.map(|c| c + vec3(0.0, 0.0, thick));
                let middle = (corners[0] + over[2]) * 0.5;
                p.side(&over, middle, ink);
                p.side(&corners, middle, ink);
                p.side(&[corners[0], corners[1], over[1], over[0]], middle, ink);
                p.side(&[corners[1], corners[2], over[2], over[1]], middle, ink);
                p.side(&[corners[3], corners[0], over[0], over[3]], middle, ink);
            };
            slab(p, 0.0, 26.0, 0.0, ('2', 2));
            slab(p, 26.0, 46.0, -14.0, ('h', 8));
        }
        // Windows in the gables, and a chimney over the fire.
        for x in [-half, half] {
            let out = x.signum();
            for y in [-340.0f32, 0.0, 340.0] {
                let (from, to) = (x + out * 3.0, x + out * 9.0);
                p.brick(vec3(from.min(to), y - 90.0, 70.0), vec3(from.max(to), y + 90.0, 230.0 + if y == 0.0 { 90.0 } else { 0.0 }), ink('d'));
            }
        }
        p.brick(vec3(480.0, -1060.0, 0.0), vec3(700.0, -880.0, 900.0), ('f', -12));
        p.brick(vec3(465.0, -1075.0, 900.0), vec3(715.0, -865.0, 940.0), ('h', 6));
    });
    // A helicopter on its skids, nose along x, and its rotor about its own middle.
    write("helicopter", &|p| {
        let along = vec3(1.0, 0.0, 0.0);
        p.brick(vec3(-150.0, -95.0, 70.0), vec3(130.0, 95.0, 235.0), ink('k'));
        p.side(&[vec3(130.0, -95.0, 70.0), vec3(130.0, 95.0, 70.0), vec3(250.0, 60.0, 95.0), vec3(250.0, -60.0, 95.0)], vec3(150.0, 0.0, 150.0), ink('k'));
        p.side(&[vec3(130.0, -95.0, 235.0), vec3(130.0, 95.0, 235.0), vec3(250.0, 60.0, 95.0), vec3(250.0, -60.0, 95.0)], vec3(100.0, 0.0, 100.0), ('q', 10));
        for side in [-1.0f32, 1.0] {
            let y = side * 95.0;
            p.side(&[vec3(130.0, y, 70.0), vec3(130.0, y, 235.0), vec3(250.0, side * 60.0, 95.0)], vec3(150.0, 0.0, 130.0), ('q', 6));
            p.brick(vec3(-70.0, y.min(y + side * 4.0), 140.0), vec3(110.0, y.max(y + side * 4.0), 215.0), ink('p'));
            p.brick(vec3(-150.0, y.min(y + side * 5.0), 104.0), vec3(125.0, y.max(y + side * 5.0), 120.0), ink('h'));
            let s = side * 110.0;
            p.brick(vec3(-150.0, s - 7.0, 0.0), vec3(170.0, s + 7.0, 14.0), ink('e'));
            for x in [-90.0, 90.0] {
                p.brick(vec3(x - 6.0, s - 6.0, 10.0), vec3(x + 6.0, s + 6.0, 76.0), ink('e'));
            }
        }
        let _ = along;
        p.brick(vec3(-560.0, -22.0, 165.0), vec3(-150.0, 22.0, 215.0), ink('k'));
        p.brick(vec3(-600.0, -8.0, 170.0), vec3(-530.0, 8.0, 330.0), ink('h'));
        p.brick(vec3(-60.0, -40.0, 235.0), vec3(60.0, 40.0, 275.0), ('k', -8));
        p.brick(vec3(-8.0, -8.0, 275.0), vec3(8.0, 8.0, 310.0), ink('e'));
    });
    write("rotor", &|p| {
        p.brick(vec3(-480.0, -14.0, -3.0), vec3(480.0, 14.0, 3.0), ink('e'));
        p.brick(vec3(-14.0, -480.0, -3.0), vec3(14.0, 480.0, 3.0), ink('e'));
        p.brick(vec3(-480.0, -15.0, -4.0), vec3(-420.0, 15.0, 4.0), ink('h'));
        p.brick(vec3(420.0, -15.0, -4.0), vec3(480.0, 15.0, 4.0), ink('h'));
    });
    write("lift_cabin", &|p| {
        p.brick(vec3(-110.0, -90.0, 0.0), vec3(110.0, 90.0, 90.0), ink('k'));
        p.brick(vec3(-106.0, -86.0, 90.0), vec3(106.0, 86.0, 170.0), ink('p'));
        p.brick(vec3(-114.0, -94.0, 170.0), vec3(114.0, 94.0, 200.0), ink('h'));
        p.brick(vec3(-6.0, -6.0, 200.0), vec3(6.0, 6.0, 380.0), ink('e'));
    });
    // A disc with its flat side toward where it hangs from, along x.
    write("moon", &|p| {
        p.loft(vec3(0.0, 0.0, 1.0), &[[-500.0, -40.0, 40.0, 200.0, 1.0], [-200.0, -40.0, 40.0, 500.0, 1.0], [200.0, -40.0, 40.0, 500.0, 1.0], [500.0, -40.0, 40.0, 200.0, 1.0]], ('h', 10));
    });
    // The letters of the signs, one meter high, each read from the south.
    for (letter, strokes) in LETTERS {
        write(&format!("letter_{}", letter.to_ascii_lowercase()), &|p| {
            for line in strokes {
                stroke(p, line, ('h', 6));
            }
        });
    }
}

fn main() {
    let mut out = String::from(
        "# written by `cargo run -q --release --example people`, which makes it\n# A part hangs from the bone of its name in src/figure.rs, in the scene's units.\n",
    );
    let mut write = |name: &str, parts: Parts| {
        let faces: usize = parts.iter().map(|(_, part)| part.faces.len()).sum();
        for (bone, part) in parts {
            part.write(&format!("{name}_{bone}"), &mut out);
        }
        faces
    };
    let heads: Vec<usize> = BODIES.iter().map(|body| write(body.name, head(body))).collect();
    let mut clothes = Vec::new();
    for (name, one) in PAINTED {
        for (paint, key) in PAINTS {
            clothes.push(write(&format!("{name}_{paint}"), outfit(*one, *key)));
        }
    }
    for (name, one, key) in PLAIN {
        clothes.push(write(name, outfit(*one, *key)));
    }
    println!("heads of {:?} triangles, clothes of {:?}", heads.iter().max(), clothes.iter().max());
    guns(&mut out);
    gear(&mut out);
    town(&mut out);
    println!("{} KB", out.len() / 1024);
    std::fs::write("assets/people.mesh", out).expect("the file is written");
}
