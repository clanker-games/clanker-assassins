//! Every model by its kind.

mod art;
mod fittings;
mod furniture;
mod harbor;
mod outdoors;
mod shape;
mod theatre;

use std::collections::BTreeSet;

use assassins::dress::{self, Model, SNOWY, shell::Slab};
use assassins::place::{Ground, place};
use engine::assets::{Assets, AssetFile};
use engine::prelude::*;
use shape::{Inks, Shape};

/// The palette alone: the other assets may be older than what is made here.
struct Palette;

impl Palette {
    const FILES: &'static [AssetFile<'static>] = &[AssetFile { name: "palette.txt", bytes: include_bytes!("../../../assets/palette.txt") }];
}

fn make(model: &Model) -> Shape {
    let mut shape = Shape::default();
    let s = &mut shape;
    // The paint of the night is that of the day and a hundred.
    let paint = usize::from(model.paint);
    let size = model.size.map(f32::from);
    let made = furniture::make(s, model.kind, paint, size) || fittings::make(s, model.kind, paint, size) || art::make(s, model.kind, paint, size)
        || outdoors::make(s, model.kind, paint, size) || harbor::make(s, model.kind, paint, size) || theatre::make(s, model.kind, paint, size);
    assert!(made, "no one makes a {}", model.kind);
    shape
}

fn skin(slabs: &[Slab]) -> Shape {
    let mut s = Shape::default();
    for slab in slabs {
        let (low, high) = (slab.low * 100.0, slab.high * 100.0);
        let Some(out) = slab.log else {
            s.sides(low, high, slab.color, slab.sides);
            continue;
        };
        // Half a log: flat at the wall, then a slope, its belly and a slope.
        let at = |deep: f32, z: f32, end: bool| {
            if out.x == 0.0 {
                let y = if out.y > 0.0 { low.y + deep } else { high.y - deep };
                vec3(if end { high.x } else { low.x }, y, z)
            } else {
                let x = if out.x > 0.0 { low.x + deep } else { high.x - deep };
                vec3(x, if end { high.y } else { low.y }, z)
            }
        };
        let tall = high.z - low.z;
        let deep = if out.x == 0.0 { high.y - low.y } else { high.x - low.x };
        let cut = [(0.0, low.z), (deep, low.z + tall * 0.28), (deep, low.z + tall * 0.72), (0.0, high.z)];
        for pair in cut.windows(2) {
            let [(a, z0), (b, z1)] = [pair[0], pair[1]];
            s.face(&[at(a, z0, false), at(a, z0, true), at(b, z1, true), at(b, z1, false)], slab.color);
        }
        for end in [false, true] {
            s.face(&cut.map(|(deep, z)| at(deep, z, end)), 0xc0_90_60);
        }
    }
    s
}

/// All of `assets/props.mesh`, how many models it has and of how many triangles.
pub fn written() -> (String, usize, usize) {
    let mut out = String::from(
        "# written by `cargo run -q --release --example props`, which makes it from what\n# src/dress says stands where. In the scene's units, each front to the south.\n",
    );
    let assets = Assets::load(Palette::FILES).expect("the palette loads");
    let mut inks = Inks::new(&assets);
    let (mut models, mut count, mut triangles) = (BTreeSet::from([dress::LAMP]), 0, 0);
    let rooms = (0..assassins::training::COUNT as u8).map(Ground::Room);
    for ground in [Ground::Halden, Ground::Pier, Ground::Lodge, Ground::Opera].into_iter().chain(rooms) {
        let plan = dress::plan(place(ground));
        for prop in &plan.props {
            models.insert(prop.model);
            if SNOWY.contains(&prop.model.kind) {
                models.insert(Model { paint: prop.model.paint + 100, ..prop.model });
            }
        }
        for door in &place(ground).doors {
            models.extend([false, true].map(|locked| dress::leaf(ground, door.leaf(), locked)));
        }
        for shell in &plan.shells {
            let shape = skin(&shell.slabs);
            triangles += shape.triangles();
            count += 1;
            shape.write(&shell.name(ground), &mut inks, &mut out);
        }
    }
    for model in &models {
        let shape = make(model);
        triangles += shape.triangles();
        count += 1;
        shape.write(&model.name(), &mut inks, &mut out);
    }
    (out, count, triangles)
}
