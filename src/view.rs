//! What a seat sees: the gallery by night, everyone in it, and where the view
//! stands. The rules are in meters; everything here is times [`M`].

use engine::prelude::*;

use crate::figure::{Hold, Stance, pose};
use crate::look::{draw as draw_person, held};
use crate::minds::unit;
use crate::people::{Mind, wrapped};
use crate::place::{DOOR, M, Place, SAFE, Stuff, Trim, WALL, place, room, rooms};
use crate::player::Player;
use crate::{CANVAS_SIZE, Case, Phase, World};

/// The way toward the light, its length the steps it lifts what faces it: from
/// high in the south west, as if every room had a lamp there.
pub const LIGHT: Vec3 = vec3(-0.46, 0.62, 1.12);
/// The color of the light and of the shade.
pub const TINT: (Color, Color) = (Color::rgba(255, 214, 158, 46), Color::rgba(34, 48, 104, 96));

/// A seat's camera, in the scene's units.
pub fn camera(world: &World, seat: usize) -> Camera3 {
    let angle = world.tuning.view_angle;
    if let (Phase::On, Some(player)) = (&world.phase, world.player(seat)) {
        // One who is out of it watches the other.
        let player = if player.lost { world.left().next().map_or(player, |(_, other)| other) } else { player };
        let (from, looks) = player.camera(place(), &world.leaves);
        return Camera3::look(from * M, (from + looks * 10.0) * M).angle(angle - 0.28 * player.aim).near(0.3);
    }
    // The two before the gallery's door, for the book and for the pay.
    let (sway, _) = trig::sin_cos(world.tick as f32 * 0.004);
    Camera3::look(vec3(29.3 + sway * 0.15, 40.5, 1.4) * M, vec3(29.15, 34.0, 1.06) * M).angle(0.62).near(0.3)
}

fn color(stuff: Stuff, tall: f32) -> Color {
    Color::hex(match stuff {
        Stuff::Plaster => 0x5c_84_80,
        Stuff::Stone => 0x92_78_5a,
        Stuff::Brick => 0x74_40_38,
        Stuff::Wood => 0x94_62_38,
        Stuff::DarkWood => 0x5a_38_28,
        Stuff::Metal => 0x4e_60_70,
        Stuff::Hedge => 0x34_64_38,
        Stuff::Marble => 0xb0_ac_a0,
        Stuff::Bronze => 0x9a_72_30,
        Stuff::Crate => 0xa8_7c_44,
        Stuff::Cloth => 0x7a_34_44,
        Stuff::Car => if tall > 1.2 { 0x24_30_40 } else { 0x3c_64_94 },
        Stuff::Van => if tall > 2.0 { 0xc8_c0_a8 } else { 0xa8_9c_80 },
        Stuff::Rubber => 0x16_16_18,
        Stuff::Safe => 0x2c_38_36,
        Stuff::Glass => 0x3a_50_60,
    })
}

/// The colors of a picture, by its number: its ground and two shapes on it.
const PICTURES: [[u32; 3]; 12] = [
    [0x28_3a_52, 0xc8_7a_3a, 0xd8_c8_a0],
    [0x7a_2a_28, 0x20_22_2a, 0xd0_a0_50],
    [0xb8_a8_84, 0x3a_5a_4a, 0x8a_30_28],
    [0x1e_2a_26, 0x6a_8a_6a, 0xd8_d0_b0],
    [0xc0_9a_50, 0x2a_2a_3a, 0x9a_4a_30],
    [0x32_2a_44, 0xb0_6a_80, 0xe0_c0_90],
    [0x90_a0_a8, 0x30_40_50, 0xc0_50_30],
    [0x3a_24_1c, 0xc0_88_40, 0x6a_30_20],
    [0x24_44_50, 0xc8_c0_a0, 0x20_24_2c],
    [0xa8_50_38, 0xe0_c8_90, 0x3a_30_40],
    [0x40_50_38, 0xa8_a0_60, 0x20_28_20],
    [0xd0_c8_b8, 0x50_60_80, 0xb0_40_38],
];

fn block(d: &mut DrawList, low: Vec3, high: Vec3, color: Color) {
    d.block((low + high) * (0.5 * M), (high - low) * M, color);
}

/// Everything of the place that stands still.
fn draw_place(d: &mut DrawList, ground: &Place, eye: Vec3) {
    for (which, on) in rooms() {
        let floor = Color::hex(match which {
            crate::place::Room::Street => 0x44_4a_54,
            crate::place::Room::Garden => 0x44_68_40,
            crate::place::Room::Lane | crate::place::Room::Yard => 0x50_50_54,
            crate::place::Room::Foyer | crate::place::Room::Hall => 0x9a_90_80,
            crate::place::Room::West | crate::place::Room::East => 0x84_5c_3a,
            crate::place::Room::Office => 0x5a_30_38,
            _ => 0x60_6a_6c,
        });
        block(d, vec3(on.x, on.y, -0.25), vec3(on.right(), on.bottom(), 0.0), floor);
        if which.is_inside() {
            // A ceiling keeps the sky out, and lets the light by.
            let ceiling = (vec3(on.x, on.y, WALL), vec3(on.right(), on.bottom(), WALL + 0.2));
            d.block((ceiling.0 + ceiling.1) * (0.5 * M), (ceiling.1 - ceiling.0) * M, Color::hex(0x6e_6c_66)).no_shadow();
        }
    }
    // The pavement before the house, a little up.
    block(d, vec3(0.2, 32.2, 0.0), vec3(59.8, 38.4, 0.03), Color::hex(0x74_70_6c));
    for solid in &ground.solids {
        let color = color(solid.stuff, solid.high.z);
        let (at, size) = ((solid.low + solid.high) * (0.5 * M), (solid.high - solid.low) * M);
        match solid.stuff {
            // Glass is a dim pane one sees the dark through.
            Stuff::Glass => {
                let along = size.x > size.y;
                let bar = |x: f32| if along { vec3(x, 0.0, 0.0) } else { vec3(0.0, x, 0.0) };
                let long = if along { size.x } else { size.y };
                for k in 0..=2 {
                    let at = at + bar(long * (k as f32 / 2.0 - 0.5));
                    d.block(at, vec3(0.5, 0.5, size.z), Color::hex(0x2a_24_20)).no_shadow();
                }
                let wide = if along { vec3(size.x, 0.5, 0.5) } else { vec3(0.5, size.y, 0.5) };
                d.block(at, wide, Color::hex(0x2a_24_20)).no_shadow();
            }
            Stuff::Hedge => {
                d.block(at, size, color);
                // Tufts, so it is no box.
                let count = ((size.x.max(size.y)) / 6.0) as i32;
                for k in 0..count {
                    let share = (k as f32 + 0.5) / count as f32 - 0.5;
                    let along = if size.x > size.y { vec3(size.x * share, 0.0, 0.0) } else { vec3(0.0, size.y * share, 0.0) };
                    let up = vec3(0.0, 0.0, size.z * 0.5);
                    let round = size.x.min(size.y) * 0.86;
                    d.block(at + along + up, vec3(round, round, 2.4 + (k % 3) as f32 * 0.5), Color::hex(0x44_7c_44))
                        .turn(k as f32 * 0.9);
                }
            }
            Stuff::Bronze => {
                d.block(at, size, color).turn(0.6 + solid.low.z);
            }
            _ => {
                d.block(at, size, color);
            }
        }
    }
    for hung in &ground.hung {
        if (hung.at - eye).length() > 34.0 && !matches!(hung.kind, Trim::Lamp | Trim::Line) {
            continue;
        }
        let (at, size) = (hung.at * M, hung.size * M);
        match hung.kind {
            Trim::Frame => {
                d.block(at, size, Color::hex(0x6a_50_24)).no_shadow();
            }
            Trim::Picture(number) => {
                let [back, one, two] = PICTURES[number as usize % PICTURES.len()].map(Color::hex);
                d.block(at, size, back).no_shadow();
                // Two shapes on it, each a hair before the last.
                let along = size.x > size.y;
                let wide = if along { size.x } else { size.y };
                let mut shape = |x: f32, z: f32, w: f32, h: f32, deep: f32, color: Color| {
                    let (off, size) = if along {
                        (vec3(x * wide, 0.0, z * size.z), vec3(w * wide, size.y + deep, h * size.z))
                    } else {
                        (vec3(0.0, x * wide, z * size.z), vec3(size.x + deep, w * wide, h * size.z))
                    };
                    d.block(at + off, size, color).no_shadow();
                };
                let part = |k: u32| ((u32::from(number) * 37 + k * 53) % 17) as f32 / 17.0;
                shape(part(1) * 0.4 - 0.2, part(2) * 0.3 - 0.25, 0.3 + part(3) * 0.35, 0.25 + part(4) * 0.4, 0.06, one);
                shape(part(5) * 0.6 - 0.3, part(6) * 0.5 - 0.1, 0.12 + part(7) * 0.2, 0.12 + part(8) * 0.24, 0.12, two);
            }
            Trim::Lamp => {
                d.block(at, size, Color::hex(0xff_ea_c0)).no_shadow().shine(1.0);
            }
            Trim::Carpet => {
                d.block(at, size, Color::hex(0x8c_28_34)).no_shadow();
            }
            Trim::Skirting | Trim::Line => {
                d.block(at, size, Color::hex(0x8a_88_7c)).no_shadow();
            }
        }
    }
    // Street lamps.
    for x in [4.0, 20.0, 40.0, 56.0] {
        block(d, vec3(x - 0.06, 38.1, 0.0), vec3(x + 0.06, 38.22, 4.4), Color::hex(0x20_24_28));
        d.block(vec3(x, 38.5, 4.4) * M, vec3(0.3, 0.9, 0.14) * M, Color::hex(0xff_d8_90)).no_shadow().shine(1.0);
    }
}

fn draw_doors(d: &mut DrawList, world: &World) {
    for (door, leaf) in place().doors.iter().zip(&world.leaves) {
        let size = door.high - door.low;
        let long = size.x.max(size.y);
        let along = if door.across { vec2(1.0, 0.0) } else { vec2(0.0, 1.0) };
        let start = door.middle() - along * (long / 2.0);
        // A wide one has two leaves, each on its own side's hinge.
        let leaves: &[(f32, f32)] = if long > 1.8 { &[(0.0, 1.0), (1.0, -1.0)] } else { &[(0.0, 1.0)] };
        let wide = if leaves.len() == 2 { long / 2.0 } else { long };
        for &(hinge, way) in leaves {
            let at = start + along * (long * hinge);
            let turn = along.angle() + if way < 0.0 { std::f32::consts::PI } else { 0.0 } + way * leaf.open * 1.5;
            let to = Vec2::from_angle(turn);
            let middle = at + to * (wide / 2.0);
            let color = Color::hex(if leaf.locked { 0x4a_2e_22 } else { 0x56_3a_28 });
            d.block(middle.at_height(DOOR / 2.0) * M, vec3(wide - 0.03, 0.07, DOOR - 0.02) * M, color).turn(turn);
            let handle = at + to * (wide - 0.12);
            d.block(handle.at_height(1.02) * M, vec3(0.13, 0.17, 0.05) * M, Color::hex(0x8a_74_40)).turn(turn).no_shadow();
        }
    }
}

/// A thing in a player's or a scene's hands.
fn draw_case(d: &mut DrawList, at: Vec3, turn: f32) {
    d.block(at * M, vec3(0.46, 0.12, 0.32) * M, Color::hex(0x7a_7c_80)).turn(turn).tag("case", 0);
}

/// Where the two wait before the door while the book is open.
pub fn waiting(seat: usize) -> Vec3 {
    vec3(if seat == 0 { 29.58 } else { 30.66 }, 36.3, 0.03)
}

/// The scene of a seat, opened and closed.
pub fn draw(world: &World, seat: usize, d: &mut DrawList) {
    let ground = place();
    let camera = camera(world, seat);
    let horizon = world.tuning.bg_color;
    let eye = camera.from * (1.0 / M);
    d.clear(horizon);
    d.scene(camera)
        .light(LIGHT)
        .soft()
        .tint(TINT.0, TINT.1)
        .haze(horizon, 26.0 * M, 70.0 * M)
        .sky(Color::hex(0x0a_10_20), horizon)
        .shadows(13.0 * M);
    draw_place(d, ground, eye);
    draw_doors(d, world);

    if world.phase == Phase::On {
        draw_all(world, seat, d, eye);
    } else {
        // The two, before the door.
        for (k, look) in world.looks.iter().enumerate().filter(|(k, _)| world.players[*k].is_some()) {
            let side = if k == 0 { -1.0 } else { 1.0 };
            let ready = matches!(world.phase, Phase::Book { ready } if ready[k]);
            let stance = Stance {
                heading: std::f32::consts::FRAC_PI_2 + side * 0.22,
                look: side * -0.12,
                hold: if ready { Hold::Pistol } else { Hold::Nothing },
                clock: world.tick as f32 / 60.0 + k as f32,
                ..Stance::STILL
            };
            let at = waiting(k) * M;
            draw_person(d, look, at, &pose(&stance), held(stance.hold, true), k as u32);
        }
    }
    d.end_scene();
    d.finish().tone(1.08, 1.12).glow(3, 0.7);
}

fn draw_all(world: &World, seat: usize, d: &mut DrawList, eye: Vec3) {
    let ground = place();
    let clock = world.tick as f32 / 60.0;
    // Who cannot be seen from here at all is left out.
    let seen = |at: Vec2, tall: f32| {
        let far = (at.at_height(1.0) - eye).length();
        far < 4.0
            || [0.15, tall * 0.55, tall - 0.1].into_iter().any(|z| {
                let to = at.at_height(z);
                let right = unit(to - eye).ground().perpendicular() * 0.45;
                [Vec2::ZERO, right, right * -1.0]
                    .into_iter()
                    .any(|aside| ground.sees(eye, to + aside.at_height(0.0), &world.leaves))
            })
    };
    for (other, player) in world.players.iter().enumerate() {
        let Some(player) = player else {
            continue;
        };
        let far = (player.pos.at_height(player.tall() * 0.8) - eye).length();
        // One's own back is not drawn when the view is pushed into it.
        if other == seat && far < 0.75 || player.lost {
            continue;
        }
        draw_player(d, world, other, player, clock);
    }
    for (k, person) in world.people.iter().enumerate() {
        if person.hidden || person.mind == Mind::Gone {
            continue;
        }
        let far = (person.pos.at_height(1.0) - eye).length();
        if far > 60.0 || !seen(person.pos, if person.is_down() { 0.4 } else { 1.8 }) {
            continue;
        }
        let stance = person.stance(clock + k as f32 * 1.7);
        let at = person.pos.at_height(0.0) * M;
        draw_person(d, &person.dressed(), at, &pose(&stance), held(stance.hold, false), 10 + k as u32);
    }

    for trace in &world.traces {
        let way = trace.to - trace.from;
        let long = way.length().max(0.01);
        let turn = Turn3::about_z(way.ground().angle())
            * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(way.z, way.ground().length()));
        // A streak goes along the line, and the muzzle lights.
        let gone = 1.0 - f32::from(trace.left) / 7.0;
        let streak = (long * 0.35).min(5.0);
        let at = trace.from + way * ((gone * (long - streak) + streak / 2.0) / long).clamp(0.0, 1.0);
        d.block(at * M, vec3(streak, 0.015, 0.015) * M, Color::hex(0xff_e0_90)).orient(turn).no_shadow().shine(1.0);
        if trace.left > 5 {
            let flash = vec3(0.22, 0.12, 0.12) * M;
            d.block(trace.from * M, flash, Color::hex(0xff_d8_70)).orient(turn).no_shadow().shine(1.0);
        }
        if trace.left > 2 && !trace.red {
            d.block(trace.to * M, vec3(0.08, 0.08, 0.08) * M, Color::hex(0xc8_b8_a0)).no_shadow();
        }
    }
    for coin in &world.coins {
        d.block(coin.at * M, vec3(0.09, 0.09, 0.03) * M, Color::hex(0xe8_c8_60)).no_shadow().shine(0.6);
    }
    if world.drill.on && !world.drill.open {
        let shake = if world.drill.jammed { 0.0 } else { (world.tick % 3) as f32 * 0.006 };
        let at = vec3(SAFE.x, SAFE.y - 0.32 + shake, 1.02);
        d.block(at * M, vec3(0.22, 0.42, 0.26) * M, Color::hex(0xb8_8a_20)).tag("drill", 0);
        let lamp = Color::hex(if world.drill.jammed { 0xff_40_30 } else { 0x60_ff_80 });
        d.block((at + vec3(0.0, 0.1, 0.17)) * M, vec3(0.07, 0.07, 0.07) * M, lamp).no_shadow().shine(1.0);
    }
    if world.drill.open {
        // The safe's door, swung aside, and what is in it.
        d.block(vec3(51.35, 9.75, 0.78) * M, vec3(0.1, 1.1, 1.3) * M, Color::hex(0x3c_4a_48)).turn(0.35);
        if world.case == Case::InSafe {
            draw_case(d, vec3(SAFE.x, SAFE.y - 0.3, 0.9), 0.0);
        }
    }
    if let Case::Floor { at } = world.case {
        draw_case(d, at.at_height(0.17), 0.7);
    }
}

fn draw_player(d: &mut DrawList, world: &World, seat: usize, player: &Player, clock: f32) {
    let stance = player.stance(clock + seat as f32 * 2.3);
    let pose = pose(&stance);
    let at = player.pos.at_height(0.0) * M;
    if (world.case == Case::With { seat: seat as u8 }) {
        // The case hangs at the left hand's side.
        let left = Vec2::from_angle(player.facing).perpendicular() * -0.42;
        draw_case(d, (player.pos + left).at_height(0.66 - 0.3 * player.crouch), player.facing);
    }
    let quiet = player.held().gun().quiet;
    draw_person(d, &world.looks[seat], at, &pose, held(stance.hold, quiet), seat as u32);
}

/// Where a place of the world is on the canvas, or None behind the view.
pub fn on_canvas(camera: &Camera3, at: Vec3) -> Option<Vec2> {
    camera.project(at * M, CANVAS_SIZE)
}

/// How far round to the right of a player's view a place is, in radians.
pub fn bearing(player: &Player, at: Vec2) -> f32 {
    wrapped((at - player.pos).angle() - player.heading)
}

/// Whether a player is where they may not be.
pub fn trespasses(world: &World, player: &Player) -> bool {
    let room = room(player.pos);
    if world.page().shut { room != crate::place::Room::Street } else { !room.is_public() }
}
