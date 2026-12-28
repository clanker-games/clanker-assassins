//! What the places are dressed in: only drawn, so it is held to what the rules know. It
//! stands in for their boxes, and where it doesn't, no one walks or works there.

use assassins::World;
use assassins::dress::{Dress, Model, Prop, plan, shell::is_wall};
use assassins::place::{Ground, M, Place, Stuff, place};
use engine::assets::Assets;
use engine::prelude::*;

#[path = "../examples/props/models/mod.rs"]
mod models;

const PLACES: [Ground; 4] = [Ground::Halden, Ground::Pier, Ground::Lodge, Ground::Opera];

fn assets() -> &'static Assets {
    Assets::of::<World>().expect("the assets load")
}

/// The corners of the box round what a model has between two heights, in meters, before
/// it is turned.
fn round(model: Model, from: f32, to: f32) -> (Vec3, Vec3) {
    let name = model.name();
    let (mut low, mut high) = (vec3(99.0, 99.0, 99.0), vec3(-99.0, -99.0, -99.0));
    for part in 0.. {
        let Some(mesh) = assets().mesh(&if part == 0 { name.clone() } else { format!("{name}_{part}") }) else { break };
        for corner in mesh.corners() {
            let at = vec2(corner.x, corner.y) * (1.0 / M);
            let up = corner.height / M;
            if up >= from && up <= to {
                low = vec3(low.x.min(at.x), low.y.min(at.y), low.z.min(up));
                high = vec3(high.x.max(at.x), high.y.max(at.y), high.z.max(up));
            }
        }
    }
    assert!(from > 0.0 || low.x < high.x, "{name} is in props.mesh");
    (low, high)
}

/// Whether `at` is on the ground that the prop is over, or as `near` as that.
fn is_in(prop: &Prop, (low, high): (Vec3, Vec3), at: Vec2, near: f32) -> bool {
    let (way, across) = (at - prop.at.ground(), Vec2::from_angle(prop.turn));
    let at = vec2(way.x * across.x + way.y * across.y, way.y * across.x - way.x * across.y);
    at.x > low.x - near && at.x < high.x + near && at.y > low.y - near && at.y < high.y + near
}

/// Whether a box of the rules is where the prop stands, and about as high.
fn is_box(place: &Place, prop: &Prop) -> bool {
    let tall = prop.at.z + f32::from(prop.model.size[2]) / 100.0;
    let at = prop.at.ground();
    place.solids.iter().any(|solid| {
        !is_wall(solid) && at.x > solid.low.x && at.x < solid.high.x && at.y > solid.low.y && at.y < solid.high.y && solid.high.z > tall - 0.1 && solid.high.z > prop.at.z + 0.05 && (solid.low.z < prop.at.z + 0.3 || place.spots.over.is_empty())
    })
}

#[test]
fn the_models_are_the_ones_that_the_places_ask_for() {
    let (text, count, triangles) = models::written();
    let held = include_str!("../assets/props.mesh");
    assert!(text == held, "assets/props.mesh is old: run `cargo run -q --release --example props`");
    // Low poly, and few enough for a page that opens in a browser.
    assert!(count < 720 && triangles < 320_000 && text.len() < 17 << 20, "{count} models of {triangles} triangles in {} bytes", text.len());
}

#[test]
fn every_box_of_a_place_has_a_model_or_a_skin() {
    for ground in PLACES {
        let place = place(ground);
        let bare: Vec<_> = place.solids.iter().zip(&plan(place).solids).filter(|(solid, worn)| !**worn && !is_wall(solid)).map(|(solid, _)| *solid).collect();
        let bare: Vec<_> = bare.into_iter().filter(|solid| !matches!(solid.stuff, Stuff::Glass | Stuff::Fence | Stuff::Water | Stuff::Drop | Stuff::Curb)).collect();
        // Floors, roofs, stairs and the poles of a scaffold are as plain as they look, and so
        // is the wall along the lodge's drive.
        let bare: Vec<_> = bare.into_iter().filter(|solid| !matches!(solid.stuff, Stuff::Slab | Stuff::Roof | Stuff::Pole | Stuff::Wood | Stuff::Stair | Stuff::Rail)).collect();
        let bare: Vec<_> = bare.into_iter().filter(|solid| solid.high.x - solid.low.x < 50.0).collect();
        assert!(bare.is_empty(), "{ground:?}: {bare:#?}");
    }
}

#[test]
fn a_model_fills_the_box_it_stands_in_for() {
    for ground in PLACES {
        let place = place(ground);
        let mut wrong = Vec::new();
        for prop in plan(place).props.iter().filter(|prop| is_box(place, prop)) {
            let (low, high) = round(prop.model, -1.0, 99.0);
            let [wide, deep, tall] = prop.model.size.map(|side| f32::from(side) / 100.0);
            let what = format!("{} is {low:?} to {high:?}", prop.model.name());
            // Not so much larger that one is seen to walk into it, but for chairs, which are
            // pushed in, and boughs; nor so much smaller that a shot stops at nothing.
            let (left, right) = round(prop.model, 0.3, 1.9);
            let thin = matches!(prop.model.kind, "chairs" | "trunk");
            if !thin && (right.x - left.x > wide + 0.36 || right.y - left.y > deep + 0.36) {
                wrong.push(format!("{what}: too large"));
            }
            // Nor much higher, for who looks over it, but for a pipe, a rail and a bed's head.
            let slim = matches!(prop.model.kind, "generator" | "gangway" | "bed");
            if !thin && !slim && tall < 1.9 && high.z > tall + 0.33 {
                wrong.push(format!("{what}: too high"));
            }
            if high.x - low.x < wide * 0.7 || high.y - low.y < deep * 0.7 || high.z < tall * 0.85 {
                wrong.push(format!("{what}: too small"));
            }
        }
        assert!(wrong.is_empty(), "{ground:?}:\n{}", wrong.join("\n"));
    }
}

#[test]
fn nothing_that_is_only_drawn_is_where_one_walks() {
    for ground in PLACES {
        let place = place(ground);
        let spots = &place.spots;
        let mut wrong = Vec::new();
        for prop in &plan(place).props {
            let (low, high) = round(prop.model, -1.0, 99.0);
            let (from, to) = (prop.at.z + low.z, prop.at.z + high.z);
            if is_box(place, prop) || from > 1.95 || to < 0.13 {
                continue;
            }
            // A foot may brush what stands by a wall, no more.
            let reach = low.x.abs().max(high.x).max(low.y.abs()).max(high.y) + 0.2;
            let steps = (reach / 0.05) as i32;
            for (x, y) in (-steps..=steps).flat_map(|x| (-steps..=steps).map(move |y| (x, y))) {
                let at = prop.at.ground() + vec2(x as f32, y as f32) * 0.05;
                let inside = at.x > 0.0 && at.y > 0.0 && at.x < spots.wide && at.y < spots.deep;
                if inside && is_in(prop, (low, high), at, -0.05) && place.fits(at, 0.3) {
                    wrong.push(format!("{} at {:?}, {from:.2} to {to:.2} up, is where one walks at {at:?}", prop.model.name(), prop.at));
                    break;
                }
            }
        }
        assert!(wrong.is_empty(), "{ground:?}:\n{}", wrong.join("\n"));
    }
}

#[test]
fn nothing_that_is_only_drawn_hides_what_a_hand_or_an_eye_looks_for() {
    for ground in PLACES {
        let place = place(ground);
        let spots = &place.spots;
        let mut kept: Vec<(&str, Vec3, f32)> = vec![
            ("the fuses", (spots.fuses + spots.fuses_out * 0.1).at_height(1.3), 0.3),
            ("the winch", spots.winch.at_height(1.1), 0.25),
        ];
        kept.extend(spots.tin.map(|tin| ("the tin", tin.at_height(1.0), 0.12)));
        kept.extend(spots.glass.map(|glass| ("the glass", glass, 0.1)));
        kept.extend(spots.cameras.iter().map(|mount| ("a camera", mount.at, 0.15)));
        kept.extend(spots.nests.iter().map(|nest| ("a nest", *nest + vec3(0.0, 0.0, 1.0), 0.9)));
        let mut wrong = Vec::new();
        for prop in &plan(place).props {
            if is_box(place, prop) {
                continue;
            }
            let (low, high) = round(prop.model, -1.0, 99.0);
            for (what, at, near) in &kept {
                if is_in(prop, (low, high), at.ground(), *near) && prop.at.z + low.z < at.z + near && prop.at.z + high.z > at.z - near {
                    wrong.push(format!("{} at {:?} is over {what} at {at:?}", prop.model.name(), prop.at));
                }
            }
        }
        assert!(wrong.is_empty(), "{ground:?}:\n{}", wrong.join("\n"));
    }
}

#[test]
fn nothing_that_is_only_drawn_hides_who_is_past_a_window() {
    for ground in PLACES {
        let place = place(ground);
        let plan = plan(place);
        let mut wrong = Vec::new();
        for glass in place.solids.iter().filter(|solid| solid.stuff == Stuff::Glass) {
            // The opening as one looks through it, but for its edges, and a step either way.
            let across = glass.high.x - glass.low.x > glass.high.y - glass.low.y;
            let (along, out) = if across { (-0.2, 0.6) } else { (0.6, -0.2) };
            let (from, to) = (vec3(glass.low.x - along, glass.low.y - out, glass.low.z + 0.1), vec3(glass.high.x + along, glass.high.y + out, 1.9));
            for prop in &plan.props {
                if (prop.at - from).length() > 14.0 || is_box(place, prop) {
                    continue;
                }
                let name = prop.model.name();
                let hides = (0..).map_while(|part| assets().mesh(&if part == 0 { name.clone() } else { format!("{name}_{part}") })).any(|mesh| {
                    let corners: Vec<Vec3> = (mesh.corners().iter())
                        .map(|corner| Turn3::about_z(prop.turn).apply(vec3(corner.x, corner.y, corner.height) * (1.0 / M)) + prop.at)
                        .collect();
                    mesh.triangles().iter().any(|facet| {
                        let [a, b, c] = facet.corners.map(|k| corners[k]);
                        let apart = |a: f32, b: f32, c: f32, from: f32, to: f32| a.min(b).min(c) > to || a.max(b).max(c) < from;
                        !(apart(a.x, b.x, c.x, from.x, to.x) || apart(a.y, b.y, c.y, from.y, to.y) || apart(a.z, b.z, c.z, from.z, to.z))
                    })
                });
                if hides {
                    wrong.push(format!("{name} at {:?} is before the window at {:?}", prop.at, glass.low));
                }
            }
        }
        assert!(wrong.is_empty(), "{ground:?}:\n{}", wrong.join("\n"));
    }
}

#[test]
fn a_training_room_stays_bare() {
    for room in 0..assassins::training::COUNT as u8 {
        let place = place(Ground::Room(room));
        let plan = plan(place);
        assert!(plan.props.is_empty() && plan.shells.is_empty() && !plan.solids.contains(&true) && !plan.hung.contains(&true));
        // Its doors and lamps are models all the same.
        assert_eq!(Dress::of(place).doors.len(), place.doors.len());
    }
}
