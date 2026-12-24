//! Sculpts the people of the game: `cargo run -q --release --example people`
//! writes each as `assets/people/NAME.puppet`, near and far. With names, those
//! alone.

mod body;
mod cast;
mod head;
mod mesh;
mod props;
mod sdf;
mod wear;

use std::fmt::Write as _;

use assassins::figure::{ARMS, FINGERS, CHEST, CM, HEAD, HIPS, LEGS, NECK, REST, SPINE};
use engine::prelude::*;
use engine::trig;

use body::{ELBOW, KNEE, SHOULDER, WRIST};
use mesh::{Skin, cross, simplify, skin, unit};
use sdf::{even, smooth, v};
use wear::{Follow, Layer, Person, layers};

/// A layer made: its corners with what each follows and how dark it is.
struct Made {
    key: char,
    gloss: u8,
    skin: Skin,
    tied: Vec<(usize, usize, f32)>,
    dark: Vec<f32>,
}

/// The two bones a place of a layer follows, and the second's share.
fn follow(p: Vec3, layer: Follow, who: &Person) -> (usize, usize, f32) {
    let side = usize::from(p.y > 0.0);
    let e = even(p);
    let (arm, leg) = (ARMS[side], LEGS[side]);
    let past = |at: Vec3, from: Vec3, to: Vec3| (e - at).dot(unit(to - from));
    let limb = || {
        let elbow = past(ELBOW, SHOULDER, WRIST);
        let wrist = past(WRIST, ELBOW, WRIST);
        let (down, thumb) = body::on_hand(p);
        let fingers = FINGERS[side];
        // The thumb goes with the palm, the fingers bend at two of their joints.
        if down > 7.8 && !(thumb > 4.0 && down < 11.0) {
            if down < 11.2 {
                (arm + 2, fingers, smooth(7.8, 10.2, down))
            } else {
                (fingers, fingers + 1, smooth(11.4, 13.8, down))
            }
        } else if wrist > -5.0 {
            (arm + 1, arm + 2, smooth(-2.5, 2.5, wrist))
        } else {
            (arm, arm + 1, smooth(-5.0, 5.0, elbow))
        }
    };
    let up = || {
        if p.z < 109.0 {
            (HIPS, SPINE, smooth(98.0, 112.0, p.z) * 0.8)
        } else if p.z < 146.0 {
            (SPINE, CHEST, 0.2 + 0.8 * smooth(109.0, 126.0, p.z))
        } else {
            (CHEST, NECK, smooth(147.0, 154.0, p.z))
        }
    };
    match layer {
        Follow::Head => {
            let z = p.z - wear::HEAD_AT.z;
            // The back of the neck stays, the chin goes with the head.
            let z = z + smooth(0.0, 6.0, p.x) * 6.0;
            if z < -4.0 {
                (CHEST, NECK, smooth(-11.0, -4.0, z))
            } else {
                (NECK, HEAD, smooth(-4.0, 3.5, z))
            }
        }
        Follow::Trunk => {
            let trunk = body::trunk(p, &who.build, 1.2);
            let sleeve = body::sleeve(p, &who.build, 1.2, 0.0, 1.0);
            let share = smooth(-3.0, 4.0, trunk - sleeve);
            if share > 0.995 {
                limb()
            } else if share > 0.0 && p.z > 104.0 {
                (CHEST, arm, share)
            } else if p.z < 98.0 && e.y > 2.0 {
                (HIPS, leg, smooth(97.0, 80.0, p.z) * smooth(2.0, 7.0, e.y) * 0.6)
            } else {
                up()
            }
        }
        Follow::Legs => {
            let (hip, knee) = (p.z, past(KNEE, body::HIP, body::ANKLE));
            if p.z > 68.0 {
                let share = smooth(103.0, 82.0, hip + (3.0 - p.x) * 0.25);
                (HIPS, leg, share * (0.5 + 0.5 * smooth(0.0, 4.0, e.y)))
            } else {
                (leg, leg + 1, smooth(-6.5, 6.5, knee))
            }
        }
        Follow::Hands => limb(),
        Follow::Feet => (leg + 1, leg + 2, smooth(15.0, 9.0, p.z)),
    }
}

/// How much of the sky a place cannot see, 0 to 1, by how much nearer the shapes
/// round it are than open air would be.
fn hidden(p: Vec3, n: Vec3, all: &[Layer]) -> f32 {
    let mut sum = 0.0;
    for (out, weight) in [(0.5, 0.16), (1.3, 0.2), (3.0, 0.24), (6.0, 0.22), (11.0, 0.18)] {
        let q = p + n * out;
        let near = all.iter().filter(|layer| {
            let reach = 11.0;
            q.x > layer.low.x - reach && q.y > layer.low.y - reach && q.z > layer.low.z - reach
                && q.x < layer.high.x + reach && q.y < layer.high.y + reach && q.z < layer.high.z + reach
        });
        let near = near.map(|layer| (layer.shape)(q)).fold(1e3f32, f32::min);
        sum += weight * (1.0 - near / out).clamp(0.0, 1.0);
    }
    sum
}

fn make(whole: &Skin, layer: &Layer, all: &[Layer], who: &Person, share: f32) -> Made {
    let most = (layer.faces as f32 * share) as usize;
    // What faces the front of a head is looked at the most.
    let keep = |p: Vec3| {
        if layer.follow == Follow::Head && p.x > 5.0 { 5.0 } else { 1.0 }
    };
    let mut cut = simplify(whole, most, &keep);
    // What lies well inside another layer never shows.
    let at = all.iter().position(|other| std::ptr::eq(other, layer)).unwrap_or(0);
    let deep: Vec<bool> = (cut.corners.iter())
        .map(|&p| {
            (all.iter().enumerate()).any(|(k, other)| {
                let inside = p.x > other.low.x && p.y > other.low.y && p.z > other.low.z
                    && p.x < other.high.x && p.y < other.high.y && p.z < other.high.z;
                k != at && other.follow == layer.follow && inside && (other.shape)(p) < -1.1
            })
        })
        .collect();
    cut.faces.retain(|face| !face.iter().all(|&k| deep[k as usize]));
    let mut number = vec![u32::MAX; cut.corners.len()];
    let mut corners = Vec::new();
    for face in &mut cut.faces {
        for k in face {
            let slot = &mut number[*k as usize];
            if *slot == u32::MAX {
                *slot = corners.len() as u32;
                corners.push(cut.corners[*k as usize]);
            }
            *k = *slot;
        }
    }
    cut.corners = corners;
    let dark = (cut.corners.iter())
        .map(|&p| hidden(p, mesh::slope(&*layer.shape, p, 0.25), all))
        .collect();
    let tied = cut.corners.iter().map(|&p| follow(p, layer.follow, who)).collect();
    Made { key: layer.key, gloss: layer.gloss, skin: cut, tied, dark }
}

/// An eye: the pupil, the iris and the white, rings round the way it looks.
fn eye(at: Vec3, r: f32, side: f32, all: &[Layer], fine: bool) -> Vec<Made> {
    let ahead = unit(v(1.0, side * 0.045, -0.01));
    let across = unit(cross(v(0.0, 0.0, 1.0), ahead));
    let up = cross(ahead, across);
    let around = if fine { 14 } else { 7 };
    let ring = |angle: f32, k: usize| {
        let (sin, cos) = trig::sin_cos(angle);
        let (s, c) = trig::sin_cos(k as f32 / around as f32 * std::f32::consts::TAU);
        at + (ahead * cos + (across * c + up * s) * sin) * r
    };
    let band = |key: char, gloss: u8, angles: &[f32]| {
        let mut skin = Skin::default();
        for &angle in angles {
            (0..around).for_each(|k| skin.corners.push(ring(angle, k)));
        }
        for row in 0..angles.len() - 1 {
            for k in 0..around {
                let (a, b) = (row * around + k, row * around + (k + 1) % around);
                let quad = [a, b, b + around, a + around].map(|k| k as u32);
                skin.faces.push([quad[0], quad[3], quad[2]]);
                skin.faces.push([quad[0], quad[2], quad[1]]);
            }
        }
        // Whichever way round they came, they face out.
        for face in &mut skin.faces {
            let [a, b, c] = face.map(|k| skin.corners[k as usize]);
            if cross(b - a, c - a).dot(a + b + c - at * 3.0) < 0.0 {
                face.swap(1, 2);
            }
        }
        skin.faces.retain(|f| {
            let [a, b, c] = f.map(|k| skin.corners[k as usize]);
            cross(b - a, c - a).length() > 1e-6
        });
        let dark = (skin.corners.iter()).map(|&p| hidden(p, unit(p - at), all) * 0.75).collect();
        let tied = vec![(HEAD, HEAD, 0.0); skin.corners.len()];
        Made { key, gloss, skin, tied, dark }
    };
    vec![
        band('o', 100, &[0.012, 0.2]),
        band('n', 100, &[0.2, 0.38, 0.56]),
        band('m', 70, &[0.56, 0.8, 1.1, 1.6]),
    ]
}

fn text(name: &str, bones: &[(&str, Vec3)], made: &[Made]) -> String {
    let mut out = String::from(
        "# written by `cargo run -q --release --example people`, which sculpts it\n",
    );
    let _ = writeln!(out, "puppet {name}");
    let short = |v: f32| {
        let text = format!("{:.3}", v * CM);
        let text = text.trim_end_matches('0').trim_end_matches('.');
        if text == "-0" { "0".to_string() } else { text.to_string() }
    };
    for (bone, at) in bones {
        let _ = writeln!(out, "bone {} {} {} {}", bone, short(at.x), short(at.y), short(at.z));
    }
    let mut first = 0;
    for layer in made {
        let gloss = if layer.gloss > 0 { format!(" gloss {}", layer.gloss) } else { String::new() };
        let _ = writeln!(out, "key {}{gloss}", layer.key);
        for ((p, &(one, two, share)), dark) in layer.skin.corners.iter().zip(&layer.tied).zip(&layer.dark) {
            let _ = write!(out, "at {} {} {} ", short(p.x), short(p.y), short(p.z));
            let share = (share * 256.0).round() as u32;
            let _ = match share {
                0 => write!(out, "{one}"),
                256 => write!(out, "{two}"),
                _ => write!(out, "{one} {two} {share}"),
            };
            let dark = (dark * 3.0 * 256.0).round().min(1024.0) as u32;
            let _ = if dark > 12 { writeln!(out, " dark {dark}") } else { writeln!(out) };
        }
        for face in &layer.skin.faces {
            let [a, b, c] = face.map(|k| k as usize + first);
            let _ = writeln!(out, "face {a} {b} {c}");
        }
        first += layer.skin.corners.len();
    }
    out
}

/// `work` done to each of `items`, all at once.
fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    std::thread::scope(|scope| {
        let work = &work;
        let made: Vec<_> = items.iter().map(|item| scope.spawn(move || work(item))).collect();
        made.into_iter().map(|one| one.join().expect("it is made")).collect()
    })
}

/// `quick` makes the head alone, near alone: for looking at a face.
fn sculpt(who: &'static Person, quick: bool) {
    let mut all = layers(who);
    if quick {
        all.retain(|layer| layer.follow == Follow::Head);
    }
    let kinds = [("", 1.0), ("_mid", 0.42), ("_far", 0.11)];
    let wholes: Vec<Skin> = each(&all, |layer| skin(&*layer.shape, layer.low, layer.high, layer.cell));
    for &(kind, share) in &kinds[..if quick { 1 } else { 3 }] {
        // A far one goes without its smallest things.
        let kept: Vec<(&Layer, &Skin)> = (all.iter().zip(&wholes))
            .filter(|(layer, _)| layer.faces as f32 * share >= 60.0)
            .collect();
        let mut made = each(&kept, |(layer, whole)| make(whole, layer, &all, who, share));
        if share > 0.3 {
            for ((at, r), side) in wear::eyes().into_iter().zip([-1.0, 1.0]) {
                made.extend(eye(at, r, side, &all, share == 1.0));
            }
        }
        let name = format!("{}{kind}", who.name);
        let faces: usize = made.iter().map(|layer| layer.skin.faces.len()).sum();
        let bones = REST.map(|bone| (bone.name, bone.at));
        let text = text(&name, &bones, &made);
        println!("{name}: {faces} faces, {} KB", text.len() / 1024);
        std::fs::write(format!("assets/people/{name}.puppet"), text).expect("the file is written");
    }
}

/// A prop, near and far.
fn cast_prop(prop: &props::Prop) {
    let wholes = each(&prop.parts, |part| skin(&*part.shape, part.low, part.high, part.cell));
    for (kind, share) in [("", 1.0), ("_far", 0.16)] {
        let made: Vec<Made> = (prop.parts.iter().zip(&wholes))
            .map(|(part, whole)| {
                let cut = simplify(whole, (part.faces as f32 * share) as usize, &|_| 1.0);
                let near = |p: Vec3| (prop.parts.iter()).map(|part| (part.shape)(p)).fold(1e3f32, f32::min);
                let dark = (cut.corners.iter())
                    .map(|&p| {
                        let n = mesh::slope(&*part.shape, p, 0.1);
                        ([0.4f32, 1.0, 2.2].iter())
                            .map(|&out| 0.3 * (1.0 - near(p + n * out) / out).clamp(0.0, 1.0))
                            .sum()
                    })
                    .collect();
                let tied = vec![(0, 0, 0.0); cut.corners.len()];
                Made { key: part.key, gloss: part.gloss, skin: cut, tied, dark }
            })
            .collect();
        let name = format!("{}{kind}", prop.name);
        let faces: usize = made.iter().map(|layer| layer.skin.faces.len()).sum();
        println!("{name}: {faces} faces");
        let text = text(&name, &[("palm", Vec3::ZERO)], &made);
        std::fs::write(format!("assets/people/{name}.puppet"), text).expect("the file is written");
    }
}

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    let quick = names.iter().any(|name| name == "--head");
    names.retain(|name| name != "--head");
    std::fs::create_dir_all("assets/people").expect("the folder is made");
    for who in cast::CAST {
        if names.is_empty() || names.iter().any(|name| name == who.name) {
            sculpt(who, quick);
        }
    }
    for prop in props::all() {
        if names.is_empty() || names.iter().any(|name| name == prop.name) {
            cast_prop(&prop);
        }
    }
}
