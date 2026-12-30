//! What a seat sees: the gallery by night, everyone in it, and where the view
//! stands. The rules are in meters; everything here is times [`M`].

use engine::prelude::*;

use crate::climbs::Grasp;
use crate::figure::{CHEST, Hold, Load, Stance, pose};
use crate::gear::Gear;
use crate::look::{draw as draw_person, draw_in_hand, draw_props, draw_slung, held};
use crate::minds::unit;
use crate::pages::Sky;
use crate::people::{Kind, Mind, Person, wrapped};
use crate::place::{DOOR, Ground, M, Place, Room, Stuff, Trim, WALL};
use crate::player::Player;
use crate::windows::Pane;
use crate::{CANVAS_SIZE, Case, Phase, World};

/// A seat's camera, in the scene's units.
pub fn camera(world: &World, seat: usize) -> Camera3 {
    let angle = world.tuning.view_angle;
    if let (Phase::On, Some(player)) = (&world.phase, world.player(seat)) {
        // One who is out of it watches the other.
        let player = if player.lost { world.left().next().map_or(player, |(_, other)| other) } else { player };
        let (from, looks) = player.camera(world.ground(), &world.leaves);
        // A charge near by shakes the view.
        let shakes = world.blasts.iter().map(|blast| {
            let near = (1.0 - (blast.at - from).length() / 24.0).max(0.0);
            near * (1.0 - blast.age as f32 / 40.0) * 0.14
        });
        let shake = shakes.fold(0.0, f32::max);
        let (a, b) = trig::sin_cos(world.tick as f32 * 1.9);
        let from = from + vec3(0.0, a * shake * 0.4, b * shake * 0.5);
        let looks = looks + vec3(b * shake * 0.2, a * shake * 0.2, a * shake * 0.25);
        let zoom = player.held().gun().zoom;
        return Camera3::look(from * M, (from + looks * 10.0) * M).angle(angle - zoom * player.aim).near(0.3);
    }
    // The two before the place's door, for the book and for the pay.
    let (sway, _) = trig::sin_cos(world.tick as f32 * 0.004);
    let stage = &world.ground().spots.stage;
    Camera3::look((stage.from + vec3(sway * 0.12, 0.0, 0.0)) * M, stage.to * M).angle(0.62).near(0.3)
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
        Stuff::Panel => 0xc0_b0_90,
        Stuff::Tile => 0x4a_78_70,
        Stuff::Rust => 0x8c_44_34,
        Stuff::Steel => 0x74_80_88,
        Stuff::Orange => 0xc8_6a_30,
        Stuff::Yellow => 0xd0_a0_34,
        Stuff::Boat => 0x34_4c_70,
        Stuff::Curb => 0x9a_90_84,
        Stuff::Container(k) => [0xb0_48_38, 0x34_70_88, 0xc8_88_38, 0x4c_7c_54, 0x8a_90_98][k as usize % 5],
        Stuff::Fence => 0x6a_74_7c,
        Stuff::Water => 0x2c_4c_68,
        Stuff::Log => 0x84_54_34,
        Stuff::Pine => 0xa8_80_54,
        Stuff::Snow | Stuff::Drop => 0xd8_e0_ee,
        Stuff::Slab => 0x6e_6c_66,
        Stuff::Stair => 0x8c_72_54,
        Stuff::Roof => 0x5c_5e_66,
        Stuff::Rail => 0x9a_72_30,
        Stuff::Pole => 0x8a_78_58,
        Stuff::Flat(k) => [0x5c_74_9c, 0x7c_9c_84, 0xc0_9c_70, 0x94_5c_66][k as usize % 4],
        Stuff::Velvet => 0x84_24_30,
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

/// The sea from `shore` on to the south, a little under the quay, with swells that go
/// by, and beyond it the other side of the harbor.
fn sea(d: &mut DrawList, shore: f32, tick: u32, night: bool) {
    let under = |color: u32| Color::hex(if night { moonlit(color) } else { color });
    block(d, vec3(-60.0, shore, -1.6), vec3(126.0, shore + 130.0, -0.95), under(0x2c_4c_68));
    for k in 0..46 {
        let (sin, _) = trig::sin_cos(tick as f32 * 0.012 + k as f32 * 1.7);
        let at = vec3((k * 37 % 97) as f32 * 0.95 - 14.0 + sin * 1.2, shore + 0.9 + (k * 13 % 46) as f32 * 0.75, -0.94 + sin * 0.02);
        let long = 1.2 + (k % 5) as f32 * 0.7;
        d.block(at * M, vec3(long, 0.12, 0.05) * M, under(0x7a_8a_98)).no_shadow();
    }
    for k in 0..16 {
        let x = -40.0 + k as f32 * 9.4;
        let tall = 3.0 + (k * 7 % 5) as f32 * 1.6;
        block(d, vec3(x, shore + 62.0, -1.0), vec3(x + 7.6, shore + 66.0, tall), under(0x50_4c_68));
        // Someone is up over there.
        for lamp in 0..if night { 3 } else { 0 } {
            let at = vec3(x + 1.4 + lamp as f32 * 2.3, shore + 61.9, 0.6 + (k * 5 + lamp * 3) as f32 % 4.0 * 0.8);
            if at.z < tall - 0.6 {
                d.block(at * M, vec3(0.5, 0.1, 0.6) * M, Color::hex(0xff_c8_70)).no_shadow().shine(0.6);
            }
        }
    }
}

/// Everything of the place that stands still.
/// What lies under the night sky: a color of the day, as blue and as dark as the moon has it.
pub fn moonlit(color: u32) -> u32 {
    let part = |by: u32, share: u32| ((color >> by & 0xff) * share / 100) << by;
    part(16, 43) | part(8, 50) | part(0, 68)
}

fn draw_place(d: &mut DrawList, ground: &Place, panes: &[Pane], eye: Vec3, tick: u32, dark: bool, night: bool) {
    let mut pane = 0;
    for (which, on) in ground.rooms() {
        let floor = match which {
            Room::Street => 0x44_4a_54,
            Room::Garden => 0x44_68_40,
            Room::Lane | Room::Yard => 0x50_50_54,
            Room::Foyer | Room::Hall => 0x9a_90_80,
            Room::West | Room::East => 0x84_5c_3a,
            Room::Office => 0x5a_30_38,
            Room::Road => 0x4c_4a_50,
            Room::Tickets | Room::Waiting => 0xa8_9c_84,
            Room::Harbormaster => 0x40_54_6c,
            Room::Baggage | Room::Shed => 0x6c_6a_68,
            Room::Quay | Room::Point => 0x90_84_74,
            Room::Service | Room::Boxes | Room::Berth => 0x5c_60_66,
            Room::Drive | Room::Pines | Room::LiftYard | Room::Pad => 0xc8_d2_e4,
            Room::Terrace | Room::Lookout => 0xbc_c6_d8,
            Room::Great | Room::Dining | Room::Library | Room::Suite => 0x6c_4a_34,
            Room::Reception => 0x8c_7c_6c,
            Room::Kitchen => 0x9c_a0_a0,
            Room::LiftHouse => 0x6a_6c_70,
            Room::Floor => 0x8c_88_80,
            Room::Closed => 0x7c_66_60,
            Room::Court => 0x60_64_66,
            Room::Sea | Room::Drop => continue,
            _ => 0x60_6a_6c,
        };
        let floor = Color::hex(if night && !which.is_inside() { moonlit(floor) } else { floor });
        // A house's floor is a little over the ground it stands on.
        block(d, vec3(on.x, on.y, -0.25), vec3(on.right(), on.bottom(), if which.is_inside() { 0.01 } else { 0.0 }), floor);
        if which.is_inside() && !ground.is_roofed(on.center()) {
            // A ceiling keeps the sky out, and lets the light by.
            let ceiling = (vec3(on.x, on.y, WALL), vec3(on.right(), on.bottom(), WALL + 0.2));
            d.block((ceiling.0 + ceiling.1) * (0.5 * M), (ceiling.1 - ceiling.0) * M, Color::hex(0x6e_6c_66)).no_shadow();
        }
    }
    let dress = ground.dress();
    dress.draw(d, eye, dark, night);
    for (solid, _) in ground.solids.iter().zip(&dress.solids).filter(|(_, worn)| !**worn) {
        let color = if night && solid.stuff == Stuff::Snow { Color::hex(moonlit(0xe0_e8_f4)) } else { color(solid.stuff, solid.high.z) };
        let (at, size) = ((solid.low + solid.high) * (0.5 * M), (solid.high - solid.low) * M);
        match solid.stuff {
            // Glass is a dim pane one sees the dark through.
            Stuff::Glass => {
                let now = panes.get(pane).copied().unwrap_or_default();
                pane += 1;
                if now == Pane::Broken {
                    // What is left stands in the frame's foot, and lies under it.
                    let along = size.x > size.y;
                    for k in 0..5 {
                        let share = (k as f32 + 0.5) / 5.0 - 0.5;
                        let tall = 1.0 + ((k * 7 + pane) % 4) as f32 * 0.7;
                        let aside = if along { vec3(size.x * share, 0.0, 0.0) } else { vec3(0.0, size.y * share, 0.0) };
                        let foot = vec3(at.x, at.y, solid.low.z * M + tall / 2.0) + aside;
                        let chip = if along { vec3(1.1, 0.2, tall) } else { vec3(0.2, 1.1, tall) };
                        d.block(foot, chip, Color::hex(0x9a_c0_c8)).no_shadow();
                        let out = vec3(((k * 5 + pane) % 7) as f32 - 3.0, ((k * 3 + pane) % 7) as f32 - 3.0, 0.0);
                        let lies = vec3(at.x + aside.x + out.x, at.y + aside.y + out.y, 0.15);
                        d.block(lies, vec3(0.9, 0.6, 0.12), Color::hex(0x9a_c0_c8)).turn(k as f32).no_shadow();
                    }
                    continue;
                }
                // Its latch forced, it is swung up under the lintel.
                let (at, size) = if now == Pane::Up {
                    (at.ground().at_height(solid.high.z * M - 1.4), size.ground().at_height(2.4))
                } else {
                    (at, size)
                };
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
            // Posts, a rail and strands of wire.
            Stuff::Fence => {
                let along = size.x > size.y;
                let long = if along { size.x } else { size.y };
                let on = |x: f32, z: f32| at + if along { vec3(x, 0.0, z) } else { vec3(0.0, x, z) };
                let bar = |wide: f32, tall: f32| if along { vec3(wide, 0.35, tall) } else { vec3(0.35, wide, tall) };
                let posts = (long / (2.4 * M)).ceil().max(1.0) as i32;
                for k in 0..=posts {
                    d.block(on(long * (k as f32 / posts as f32 - 0.5), 0.0), vec3(0.6, 0.6, size.z), color);
                }
                for k in 0..=5 {
                    let wide = if k % 5 == 0 { 0.4 } else { 0.14 };
                    d.block(on(0.0, size.z * (k as f32 / 5.0 - 0.49)), bar(long, wide), color).no_shadow();
                }
            }
            // A bar on spindles.
            Stuff::Rail => {
                let along = size.x > size.y;
                let long = if along { size.x } else { size.y };
                let top = vec3(at.x, at.y, solid.high.z * M - 0.3);
                d.block(top, if along { vec3(long, 0.9, 0.6) } else { vec3(0.9, long, 0.6) }, color);
                let count = (long / (0.45 * M)).ceil().max(1.0) as i32;
                for k in 0..=count {
                    let off = long * (k as f32 / count as f32 - 0.5) * 0.99;
                    let foot = at + if along { vec3(off, 0.0, 0.0) } else { vec3(0.0, off, 0.0) };
                    d.block(foot, vec3(0.34, 0.34, size.z), color).no_shadow();
                }
            }
            Stuff::Water => sea(d, solid.low.y, tick, night),
            Stuff::Drop => {}
            // The seams between the logs.
            Stuff::Log if !crate::dress::shell::is_wall(solid) && size.z > 1.0 * M && size.x.max(size.y) > 0.8 * M => {
                d.block(at, size, color);
                let count = (size.z / (0.6 * M)) as i32;
                for k in 1..=count {
                    let up = vec3(at.x, at.y, solid.low.z * M + k as f32 * 0.6 * M);
                    d.block(up, vec3(size.x + if size.x < size.y { 0.12 } else { 0.0 }, size.y + if size.x < size.y { 0.0 } else { 0.12 }, 0.34), Color::hex(0x5c_38_26)).no_shadow();
                }
            }
            // Ribs down its sides, and doors at its end.
            Stuff::Container(paint) => {
                d.block(at, size, color);
                let along = size.x > size.y;
                let long = if along { size.x } else { size.y };
                let count = (long / (1.0 * M)) as i32;
                for k in 0..=count {
                    let x = long * (k as f32 / count as f32 - 0.5) * 0.985;
                    let (off, rib) = if along { (vec3(x, 0.0, 0.0), vec3(1.0, size.y + 0.7, size.z)) } else { (vec3(0.0, x, 0.0), vec3(size.x + 0.7, 1.0, size.z)) };
                    d.block(at + off, rib, Color::hex([0x94_3a_30, 0x2a_5c_72, 0xa8_72_2e, 0x3e_68_46, 0x74_7a_82][paint as usize % 5]));
                }
            }
            _ => {
                d.block(at, size, color);
            }
        }
    }
    for (hung, _) in ground.hung.iter().zip(&dress.hung).filter(|(_, worn)| !**worn) {
        if (hung.at - eye).length() > 34.0 && !matches!(hung.kind, Trim::Lamp | Trim::Line | Trim::Slab(_) | Trim::Paint(_)) {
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
                let out = dark && ground.room(hung.at).is_inside();
                d.block(at, size, Color::hex(if out { 0x4a_4c_54 } else { 0xff_ea_c0 })).no_shadow().shine(if out { 0.0 } else { 1.0 });
            }
            Trim::Fire => {
                let (lick, _) = trig::sin_cos(tick as f32 * 0.21 + hung.at.x * 9.0);
                let size = vec3(size.x, size.y, size.z * (1.0 + lick * 0.22));
                d.block(vec3(at.x, at.y, 0.2 * M + size.z / 2.0), size, Color::hex(if hung.size.z > 0.6 { 0xff_a0_38 } else { 0xff_d0_60 })).no_shadow().shine(1.0);
            }
            Trim::Carpet => {
                d.block(at, size, Color::hex(0x8c_28_34)).no_shadow();
            }
            Trim::Slab(color) => {
                d.block(at, size, Color::hex(if night { moonlit(color) } else { color }));
            }
            Trim::Paint(color) => {
                d.block(at, size, Color::hex(color)).no_shadow();
            }
            Trim::Skirting | Trim::Line => {
                d.block(at, size, Color::hex(0x8a_88_7c)).no_shadow();
            }
        }
    }
    for (k, heap) in ground.spots.stones.iter().enumerate() {
        for j in 0..7 {
            let (sin, cos) = trig::sin_cos(j as f32 * 2.4 + k as f32);
            let out = 0.09 * j as f32;
            let at = vec3(heap.x + cos * out, heap.y + sin * out, 0.0);
            d.solid("rock", at * M).turn(j as f32 * 1.3).scale(1.5 - j as f32 * 0.09);
        }
    }
}

/// The street's lamps, but for a post that would stand between the eye and whom it
/// follows, who `stands` there.
fn street_lamps(d: &mut DrawList, ground: &Place, eye: Vec3, stands: Option<Vec2>) {
    for at in ground.spots.lights {
        let post = vec2(at.x, at.y - 0.34);
        let hides = stands.is_some_and(|stands| {
            let (from, way) = (vec2(eye.x, eye.y), stands - vec2(eye.x, eye.y));
            let share = ((post - from).dot(way) / way.dot(way).max(0.01)).clamp(0.0, 0.9);
            post.distance(from + way * share) < 0.5
        });
        if hides {
            continue;
        }
        d.solid(ground.dress().lamp, post.at_height(0.0) * M);
    }
}

/// Ladders, pipes, ledges and ropes: light where hands go, so that one sees from the ground
/// what can be climbed.
fn draw_lines(d: &mut DrawList, ground: &Place, eye: Vec3) {
    let (hold, iron) = (Color::hex(0xe0_a8_38), Color::hex(0x6c_74_7a));
    for line in &ground.lines {
        let middle = (line.from + line.to) * 0.5;
        if (middle - eye).length() > 46.0 + line.long() {
            continue;
        }
        let (long, aside) = (line.long(), line.out.perpendicular());
        let turn = aside.angle();
        let off = |x: f32, out: f32, z: f32| (line.from + (aside * x + line.out * out).at_height(z)) * M;
        match line.kind {
            Grasp::Ladder => {
                for side in [-0.24, 0.24] {
                    d.block(off(side, 0.1, long / 2.0), vec3(0.06, 0.06, long) * M, iron).turn(turn);
                }
                for k in 1..=(long / 0.36) as i32 {
                    d.block(off(0.0, 0.1, k as f32 * 0.36 - 0.1), vec3(0.46, 0.05, 0.05) * M, hold).turn(turn).no_shadow();
                }
            }
            Grasp::Pipe => {
                d.block(off(0.0, 0.1, long / 2.0), vec3(0.13, 0.13, long) * M, iron).turn(turn);
                for k in 0..=(long / 1.2) as i32 {
                    d.block(off(0.0, 0.08, 0.25 + k as f32 * 1.2), vec3(0.24, 0.17, 0.08) * M, hold).turn(turn).no_shadow();
                }
            }
            Grasp::Ledge => {
                d.block((middle + (line.out * 0.05).at_height(-0.07)) * M, vec3(long, 0.22, 0.14) * M, Color::hex(0xc8_bc_a4)).turn(turn).no_shadow();
                d.block((middle + (line.out * 0.14).at_height(-0.02)) * M, vec3(long, 0.05, 0.05) * M, hold).turn(turn).no_shadow();
            }
            Grasp::Rope => {
                let way = line.to - line.from;
                let turn = Turn3::about_z(way.ground().angle()) * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(way.z, way.ground().length()));
                d.block(middle * M, vec3(long, 0.05, 0.05) * M, hold).orient(turn).no_shadow();
            }
        }
    }
}

fn draw_doors(d: &mut DrawList, world: &World) {
    for ((door, leaf), names) in world.ground().doors.iter().zip(&world.leaves).zip(&world.ground().dress().doors) {
        let size = door.high - door.low;
        let long = size.x.max(size.y);
        let along = if door.across { vec2(1.0, 0.0) } else { vec2(0.0, 1.0) };
        let start = door.middle() - along * (long / 2.0);
        // A wide one has two leaves, each on its own side's hinge.
        let leaves: &[(f32, f32)] = if long > 1.8 { &[(0.0, 1.0), (1.0, -1.0)] } else { &[(0.0, 1.0)] };
        let wide = door.leaf();
        for &(hinge, way) in leaves {
            if leaf.gone {
                // Flat on the floor, a little way from where it hung.
                let out = if door.across { vec2(0.15, 1.1) } else { vec2(1.1, 0.15) };
                let lies = start + along * (long * hinge + way * wide / 2.0) + out;
                let size = if door.across { vec3(wide, DOOR, 0.07) } else { vec3(DOOR, wide, 0.07) };
                d.block(lies.at_height(door.z + 0.05 + hinge * 0.05) * M, size * M, Color::hex(0x4a_30_24)).turn(0.2 - hinge * 0.5);
                continue;
            }
            let at = start + along * (long * hinge);
            let turn = along.angle() + if way < 0.0 { std::f32::consts::PI } else { 0.0 } + way * leaf.open * 1.5;
            let to = Vec2::from_angle(turn);
            let middle = at + to * (wide / 2.0);
            d.solid(names[usize::from(leaf.locked)], middle.at_height(door.z + 0.01) * M).turn(turn);
        }
    }
}

/// The great lamp and its winch, the glass and the tin.
fn draw_traps(d: &mut DrawList, world: &World) {
    use crate::traps::Lamp;
    let spots = &world.ground().spots;
    let lamp = spots.lamp;
    if !world.ground().holds(lamp) {
        return draw_glass(d, world);
    }
    let floor = spots.high.lamp;
    let (foot, hangs) = match world.traps.lamp {
        Lamp::Up => (spots.hangs, true),
        Lamp::Falls { at, .. } => (at.max(floor), false),
        Lamp::Down => (floor, false),
    };
    if spots.ground == Ground::Pier {
        draw_load(d, world, foot, hangs);
        draw_winch(d, world, hangs);
        return;
    }
    if spots.ground == Ground::Opera {
        draw_weight(d, world, foot, hangs);
        draw_winch(d, world, hangs);
        draw_glass(d, world);
        return;
    }
    let brass = Color::hex(0xb0_84_34);
    let wide = spots.wide_lamp;
    let at = |x: f32, y: f32, z: f32| vec3(lamp.x + x, lamp.y + y, foot + z) * M;
    if hangs {
        let long = WALL - foot - 0.3;
        d.block(vec3(lamp.x, lamp.y, WALL - long / 2.0) * M, vec3(0.05, 0.05, long) * M, Color::hex(0x3a_36_30)).no_shadow();
    }
    let lies = if world.traps.lamp == Lamp::Down { 0.22 } else { 0.0 };
    let tipped = Turn3::about(vec3(1.0, 0.0, 0.0), lies);
    d.block(at(0.0, 0.0, 0.2), vec3(0.16, 0.16, 0.42) * M, brass).orient(tipped).tag("lamp", 0);
    for k in 0..6 {
        let (sin, cos) = trig::sin_cos(k as f32 * std::f32::consts::TAU / 6.0);
        let (x, y) = (cos * wide * 0.5, sin * wide * 0.5);
        let angle = k as f32 * std::f32::consts::TAU / 6.0;
        d.block(at(x, y, 0.1), vec3(wide, 0.07, 0.07) * M, brass).turn(angle).tag("lamp", 0);
        let tip = at(cos * wide * 0.95, sin * wide * 0.95, 0.24);
        let glass = d.block(tip, vec3(0.13, 0.13, 0.2) * M, Color::hex(if lies == 0.0 { 0xff_ea_c0 } else { 0x9a_94_84 }));
        glass.turn(angle).no_shadow().shine(if lies == 0.0 && !world.is_dark() { 1.0 } else { 0.0 });
    }
    draw_winch(d, world, hangs);
    draw_glass(d, world);
}

/// The mark's own glass, and the tin.
fn draw_glass(d: &mut DrawList, world: &World) {
    let spots = &world.ground().spots;
    if world.page().way == crate::pages::Way::Quiet
        && let (Some(tin), Some(glass)) = (spots.tin, spots.glass)
    {
        d.block((glass + vec3(0.0, 0.0, 0.11)) * M, vec3(0.07, 0.07, 0.2) * M, Color::hex(if world.traps.glass { 0x9a_b0_40 } else { 0xc8_a0_50 }))
            .no_shadow().shine(0.35).tag("glass", 0);
        if !world.traps.tin_taken {
            d.block(vec3(tin.x, tin.y + 0.02, spots.high.tin + 1.35) * M, vec3(0.2, 0.16, 0.26) * M, Color::hex(0xc8_b0_30)).tag("tin", 0);
            d.block(vec3(tin.x, tin.y + 0.11, spots.high.tin + 1.35) * M, vec3(0.12, 0.02, 0.12) * M, Color::hex(0x20_20_20)).no_shadow();
        }
    }
}

/// The counterweight over the stage: a frame of iron with bars in it, on a line to a block
/// under the great roof and from there to the winch.
fn draw_weight(d: &mut DrawList, world: &World, foot: f32, hangs: bool) {
    let spots = &world.ground().spots;
    let lamp = spots.lamp;
    let (iron, dark, rope) = (Color::hex(0x5c_64_6c), Color::hex(0x34_38_40), Color::hex(0xb8_9c_68));
    let at = |x: f32, y: f32, z: f32| vec3(lamp.x + x, lamp.y + y, foot + z) * M;
    let wide = spots.wide_lamp;
    for k in 0..4 {
        d.block(at(0.0, 0.0, 0.12 + k as f32 * 0.2), vec3(wide * 1.5 - (k % 2) as f32 * 0.06, 0.5, 0.17) * M, if k == 1 { Color::hex(0xc8_98_30) } else { iron }).tag("lamp", 0);
    }
    for x in [-0.4f32, 0.4] {
        d.block(at(x * wide * 1.6, 0.0, 0.5), vec3(0.07, 0.56, 1.0) * M, dark).tag("lamp", 0);
    }
    d.block(at(0.0, 0.0, 1.0), vec3(wide * 1.5, 0.12, 0.1) * M, dark).tag("lamp", 0);
    let block = spots.lamp.at_height(crate::opera::TOP - 0.6);
    if hangs {
        let long = block.z - foot - 1.0;
        d.block(lamp.at_height(block.z - long / 2.0) * M, vec3(0.05, 0.05, long) * M, rope).no_shadow();
    }
    // Along under the roof to the wall, and down to the winch.
    let down = spots.winch.at_height(block.z);
    let way = down - block;
    d.block((block + down) * 0.5 * M, vec3(way.length(), 0.05, 0.05) * M, rope).turn(way.ground().angle()).no_shadow();
    let foot = spots.high.winch + 1.5;
    d.block(spots.winch.at_height((block.z + foot) / 2.0) * M, vec3(0.05, 0.05, block.z - foot) * M, rope).no_shadow();
}

/// The load that hangs from the crane: a pallet of crates in slings, or what is left
/// of it on the ground.
fn draw_load(d: &mut DrawList, world: &World, foot: f32, hangs: bool) {
    let at = world.ground().spots.lamp;
    if world.traps.lamp == crate::traps::Lamp::Down {
        for k in 0..13 {
            let (sin, cos) = trig::sin_cos(k as f32 * 2.4);
            let out = 0.25 + (k % 5) as f32 * 0.32;
            let on = vec3(at.x + cos * out, at.y + sin * out, 0.08 + (k % 3) as f32 * 0.09);
            let size = if k % 3 == 0 { vec3(0.5, 0.42, 0.34) } else { vec3(1.1, 0.16, 0.05) };
            d.block(on * M, size * M, Color::hex(if k % 2 == 0 { 0xa8_7c_44 } else { 0x86_5e_34 })).turn(k as f32 * 1.3).tag("lamp", 0);
        }
        return;
    }
    let wide = world.ground().spots.wide_lamp;
    let block = |d: &mut DrawList, x: f32, y: f32, z: f32, size: Vec3, color: u32| {
        d.block(vec3(at.x + x, at.y + y, foot + z) * M, size * M, Color::hex(color)).tag("lamp", 0);
    };
    block(d, 0.0, 0.0, 0.06, vec3(wide * 2.0, wide * 2.0, 0.12), 0x86_5e_34);
    for (x, y, z, size, color) in [
        (-0.5, -0.45, 0.56, vec3(0.95, 1.0, 0.88), 0xb0_48_38), (0.52, -0.4, 0.5, vec3(0.9, 0.9, 0.76), 0xa8_7c_44),
        (0.1, 0.56, 0.44, vec3(1.7, 0.8, 0.64), 0x34_70_88),
    ] {
        block(d, x, y, z, size, color);
    }
    if hangs {
        // Four slings to a hook, and the cable up to the beam.
        for k in 0..4 {
            let (x, y) = (if k % 2 == 0 { -wide } else { wide }, if k < 2 { -wide } else { wide });
            let (from, to) = (vec3(at.x + x * 0.95, at.y + y * 0.95, foot + 0.1), vec3(at.x, at.y, foot + 2.0));
            let way = to - from;
            let turn = Turn3::about_z(way.ground().angle()) * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(way.z, way.ground().length()));
            d.block((from + to) * (0.5 * M), vec3(way.length(), 0.05, 0.05) * M, Color::hex(0x30_34_3a)).orient(turn).no_shadow();
        }
        d.block(vec3(at.x, at.y, (foot + 2.0 + 8.7) / 2.0) * M, vec3(0.08, 0.08, 6.7 - foot) * M, Color::hex(0x30_34_3a)).no_shadow();
        d.block(vec3(at.x, at.y, foot + 2.05) * M, vec3(0.26, 0.26, 0.3) * M, Color::hex(0xd0_a0_34)).no_shadow();
    }
}

/// The cameras, each with a lamp on it that says whether it is on.
fn draw_cameras(d: &mut DrawList, world: &World) {
    let on = world.is_watched() && !world.is_dark() && world.jam == 0;
    for (k, (lens, mount)) in world.lenses.iter().zip(world.ground().spots.cameras).enumerate() {
        let toward = crate::cameras::looks(mount, k, world.tick);
        let tilt = if lens.broken { 1.1 } else { 0.32 };
        let turn = Turn3::about_z(if lens.broken { mount.facing + 0.5 } else { toward }) * Turn3::about(vec3(0.0, 1.0, 0.0), tilt);
        d.block((mount.at + vec3(0.0, 0.0, 0.2)) * M, vec3(0.08, 0.08, 0.3) * M, Color::hex(0x3a_3e_44)).no_shadow();
        d.block(mount.at * M, vec3(0.42, 0.18, 0.18) * M, Color::hex(0xd8_d8_d0)).orient(turn).tag("camera", k as u32);
        let front = Vec2::from_angle(toward) * 0.22;
        if !lens.broken {
            d.block((mount.at + front.at_height(-0.07)) * M, vec3(0.06, 0.13, 0.13) * M, Color::hex(0x14_18_20)).orient(turn).no_shadow();
            let lamp = if on { 0xff_40_30 } else { 0x30_34_38 };
            d.block((mount.at + (front * 0.6 + front.perpendicular() * 0.55).at_height(-0.02)) * M, vec3(0.07, 0.07, 0.07) * M, Color::hex(lamp)).no_shadow().shine(if on { 1.0 } else { 0.0 });
        }
    }
}

/// The box of the house's power, its lever and the lamp on it.
fn draw_fuses(d: &mut DrawList, world: &World) {
    let spots = &world.ground().spots;
    let (at, out) = (spots.fuses, spots.fuses_out);
    if !world.ground().holds(at) {
        return;
    }
    let turn = out.angle();
    let up = spots.high.fuses;
    d.block(at.at_height(up + 1.4) * M, vec3(0.2, 0.56, 0.78) * M, Color::hex(0x6a_72_70)).turn(turn).tag("fuses", 0);
    let front = at + out * 0.13;
    d.block((front + out.perpendicular() * 0.12).at_height(up + if world.is_dark() { 1.26 } else { 1.52 }) * M, vec3(0.12, 0.08, 0.2) * M, Color::hex(0xc0_40_30))
        .turn(turn).no_shadow();
    let lamp = Color::hex(if world.is_dark() { 0xff_40_30 } else { 0x60_ff_80 });
    d.block((front - out.perpendicular() * 0.12).at_height(up + 1.62) * M, vec3(0.08, 0.08, 0.08) * M, lamp).turn(turn).no_shadow().shine(1.0);
    // The bolt that says what it is.
    for (side, z, tilt) in [(-0.1f32, 1.42, 0.5f32), (-0.13, 1.3, 0.5)] {
        d.block((front + out.perpendicular() * side).at_height(up + z) * M, vec3(0.03, 0.05, 0.15) * M, Color::hex(0xf0_c0_30))
            .orient(Turn3::about_z(turn) * Turn3::about(vec3(1.0, 0.0, 0.0), tilt)).no_shadow();
    }
}

/// The box that holds what hangs, with a crank on it.
fn draw_winch(d: &mut DrawList, world: &World, hangs: bool) {
    use crate::traps::Lamp;
    let winch = world.ground().spots.winch;
    let up = world.ground().spots.high.winch + 1.25;
    let front = if world.ground().spots.ground == Ground::Halden { -0.16 } else { 0.16 };
    d.block(winch.at_height(up) * M, vec3(0.42, 0.22, 0.5) * M, Color::hex(0x5a_60_66)).tag("winch", 0);
    let spin = if hangs { 0.4 } else { world.tick as f32 * if matches!(world.traps.lamp, Lamp::Falls { .. }) { 0.6 } else { 0.0 } };
    let crank = Turn3::about(vec3(0.0, 1.0, 0.0), spin);
    d.block((winch + vec2(0.0, front)).at_height(up) * M, vec3(0.42, 0.05, 0.07) * M, Color::hex(0xc0_40_30)).orient(crank);
}

/// What was in the safe: the case, or a bag stuffed full.
fn draw_case(d: &mut DrawList, world: &World, at: Vec3, turn: Turn3) {
    if world.page().loot.count == 1 {
        d.block(at * M, vec3(0.46, 0.12, 0.32) * M, Color::hex(0x7a_7c_80)).orient(turn).tag("case", 0);
        return;
    }
    d.block(at * M, vec3(0.62, 0.3, 0.28) * M, Color::hex(0x3c_4a_34)).orient(turn).tag("case", 0);
    for side in [-0.18f32, 0.18] {
        let off = turn.apply(vec3(side, 0.0, 0.0));
        d.block((at + off) * M, vec3(0.06, 0.32, 0.3) * M, Color::hex(0xc8_b0_50)).orient(turn).no_shadow();
    }
}

/// Where the two wait before the door while the book is open.
pub fn waiting(world: &World, seat: usize) -> Vec3 {
    let stage = &world.ground().spots.stage;
    let right = (stage.to - stage.from).ground().normalized().perpendicular();
    stage.stand + (right * if seat == 0 { -0.395 } else { 0.395 }).at_height(0.0)
}

/// The scene of a seat, opened and closed.
pub fn draw(world: &World, seat: usize, d: &mut DrawList) {
    draw_by(world, seat, camera(world, seat), d);
}

/// The scene from a place no one stands at, for a picture of it. In meters.
pub fn draw_from(world: &World, from: Vec3, to: Vec3, angle: f32, d: &mut DrawList) {
    draw_by(world, crate::SEATS, Camera3::look(from * M, to * M).angle(angle).near(0.3), d);
}

fn draw_by(world: &World, seat: usize, camera: Camera3, d: &mut DrawList) {
    let ground = world.ground();
    let mood = &ground.spots.mood;
    let storm = world.page().sky == Sky::Storm;
    let night = world.page().sky == Sky::Night;
    let (horizon, above) = match ground.spots.ground {
        Ground::Halden => (world.tuning.bg_color, mood.above),
        _ if storm => (Color::hex(0xb8_c0_ce), Color::hex(0x8c_98_ac)),
        Ground::Pier if night => (Color::hex(0x1e_28_4a), Color::hex(0x08_0c_22)),
        _ if night => (Color::hex(0x2c_3a_66), Color::hex(0x0c_12_30)),
        _ if world.page().sky == Sky::Dusk => (Color::hex(0xa0_50_58), Color::hex(0x2c_26_54)),
        _ => (mood.horizon, mood.above),
    };
    let eye = camera.from * (1.0 / M);
    // Far over the valley on a clear day, and not across the yard in a storm.
    let (near, far) = match ground.spots.ground {
        _ if storm => (8.0, 46.0),
        Ground::Lodge if night => (24.0, 130.0),
        Ground::Lodge => (40.0, 190.0),
        _ => (26.0, 70.0),
    };
    // With the lamps out a room is as blue as the night, but no blacker than one can play in.
    let gloom = world.is_dark() && ground.room(eye - vec3(0.0, 0.0, 1.2)).is_inside();
    let (warm, shade) = if gloom { (Color::rgba(22, 40, 92, 168), Color::rgba(8, 12, 38, 205)) } else if night {
        // The moon out there, and the lamps within.
        if ground.room(eye - vec3(0.0, 0.0, 1.2)).is_inside() { (Color::rgba(255, 190, 120, 60), Color::rgba(40, 34, 74, 120)) } else { (Color::rgba(80, 104, 190, 78), Color::rgba(12, 18, 56, 140)) }
    } else if world.page().sky == Sky::Dusk {
        (Color::rgba(255, 138, 96, 74), Color::rgba(44, 34, 96, 118))
    } else {
        (mood.warm, mood.shade)
    };
    // Behind the book the two are lit from where one looks, so that no nose or brim lies
    // across a face.
    let light = if matches!(world.phase, Phase::Book { .. }) {
        let out = (ground.spots.stage.from - ground.spots.stage.to).ground().normalized();
        (out + out.perpendicular() * 0.38).at_height(0.52)
    } else {
        mood.light
    };
    d.clear(horizon);
    d.scene(camera)
        .light(light)
        .soft()
        .tint(warm, shade)
        .haze(horizon, near * M, far * M)
        .sky(above, horizon)
        .shadows(13.0 * M);
    let stands = world.player(seat).filter(|_| world.phase == Phase::On).map(|player| player.pos);
    draw_place(d, ground, &world.panes, eye, world.tick, world.is_dark(), night);
    street_lamps(d, ground, eye, stands);
    crate::town::draw(d, ground, eye, world.tick, world.page().sky);
    if ground.spots.ground == Ground::Lodge {
        let (thick, wind) = if storm { (300, 7.0) } else { (90, 0.7) };
        // Behind the book none falls before a face.
        let clear = if world.phase == Phase::On { 1.6 } else { (ground.spots.stage.from - ground.spots.stage.to).length() + 0.8 };
        crate::town::snowfall(d, ground, eye, world.tick, (thick, wind), clear);
        draw_ride(d, world);
    }
    draw_lines(d, ground, eye);
    draw_doors(d, world);
    draw_traps(d, world);
    draw_fuses(d, world);
    draw_cameras(d, world);

    if world.phase == Phase::On {
        draw_all(world, seat, d, eye);
    } else {
        // The two, before the door.
        let stage = &ground.spots.stage;
        for (k, look) in world.looks.iter().enumerate().filter(|(k, _)| world.players[*k].is_some()) {
            let side = if k == 0 { -1.0 } else { 1.0 };
            let ready = matches!(world.phase, Phase::Book { ready } if ready[k]);
            let stance = Stance {
                heading: (stage.from - stage.to).ground().angle() + side * 0.22,
                look: side * -0.12,
                hold: if ready { Hold::Pistol } else { Hold::Nothing },
                ..Stance::STILL
            };
            let at = waiting(world, k) * M;
            // As they would go: the short gun in hand once ready, the long one slung.
            let (kit, pose) = (world.kit(k), pose(&stance, world.tick as f32 / 60.0 + k as f32));
            let gun = if ready { Some(crate::gear::GUNS[kit.side as usize].solid) } else { None };
            draw_person(d, look, at, &pose, gun, k as u32);
            if let Some(long) = kit.long {
                draw_slung(d, crate::gear::GUNS[long as usize].solid, at, &pose, k as u32);
            }
        }
    }
    d.end_scene();
    d.finish().tone(1.08, 1.12).glow(3, 0.7);
}

fn draw_all(world: &World, seat: usize, d: &mut DrawList, eye: Vec3) {
    let ground = world.ground();
    // Who cannot be seen from here at all is left out.
    let seen = |at: Vec3, tall: f32| {
        let far = (at + vec3(0.0, 0.0, 1.0) - eye).length();
        far < 4.0
            || [0.15, tall * 0.55, tall - 0.1].into_iter().any(|z| {
                let to = at + vec3(0.0, 0.0, z);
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
        let far = (player.over(player.tall() * 0.8) - eye).length();
        // One's own back, and the other's, is not drawn when the view is pushed into it.
        if far < if other == seat { 0.75 } else { 1.0 } || player.lost {
            continue;
        }
        draw_player(d, world, other, player);
    }
    for (k, person) in world.people.iter().enumerate() {
        if person.hidden || person.mind == Mind::Gone {
            continue;
        }
        let far = (person.over(1.0) - eye).length();
        // Nor is a face that would fill the picture.
        let face = (person.over((eye.z - person.z).clamp(0.0, 1.7)) - eye).length();
        if far > 60.0 || face < 0.95 || !seen(person.at(), if person.is_down() { 0.4 } else { 1.8 }) {
            continue;
        }
        let (stance, at) = world.person_seen(k);
        let pose = person.body.pose(&stance, at);
        let (at, (act, share)) = (at * M, person.body.act(&stance));
        let solid = if person.kind == Kind::Shield && stance.hold != Hold::Nothing { Some("revolver") } else { held(stance.hold, false) };
        draw_person(d, &person.dressed(), at, &pose, solid, 10 + k as u32);
        draw_props(d, act, share, at, &pose, stance.load, 10 + k as u32);
        if person.shield > 0.0 {
            draw_shield(d, person, 10 + k as u32);
        }
        if person.kind == Kind::Plated {
            crate::look::draw_plates(d, at, &pose, 10 + k as u32);
        }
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
    crate::areas::draw_ways(d, world, seat, eye);
    draw_marksman(d, world);
    draw_things(d, world, seat, eye);
    let safe = world.safe();
    if world.drill.on && !world.drill.open {
        let shake = if world.drill.jammed { 0.0 } else { (world.tick % 3) as f32 * 0.006 };
        let at = world.drill_at() + vec3(0.0, shake, 0.0);
        d.block(at * M, vec3(0.22, 0.42, 0.26) * M, Color::hex(0xb8_8a_20)).tag("drill", 0);
        let lamp = Color::hex(if world.drill.jammed { 0xff_40_30 } else { 0x60_ff_80 });
        d.block((at + vec3(0.0, 0.1, 0.17)) * M, vec3(0.07, 0.07, 0.07) * M, lamp).no_shadow().shine(1.0);
    }
    if world.drill.open {
        // The safe's door, swung aside, and what is in it.
        d.block(vec3(safe.x + 0.95, safe.y + 0.05, safe.z + 0.78) * M, vec3(0.1, 1.1, 1.3) * M, Color::hex(0x3c_4a_48)).turn(0.35);
        let inside = world.cases.iter().filter(|case| **case == Case::InSafe).count();
        for k in 0..inside {
            draw_case(d, world, vec3(safe.x + 0.3 * (k % 2) as f32 - 0.12, safe.y - 0.3, safe.z + 0.62 + 0.5 * (k / 2) as f32), Turn3::NONE);
        }
    }
    draw_papers(d, world);
    crate::training::draw_boards(d, world);
    for (k, case) in world.cases.iter().enumerate() {
        if let Case::Floor { at } = case {
            draw_case(d, world, *at + vec3(0.0, 0.0, 0.17), Turn3::about_z(0.7 + k as f32));
        }
    }
    // Those that are away lie in the boat.
    let boat = world.training.is_none();
    for k in 0..world.cases.iter().filter(|case| boat && **case == Case::Away).count() {
        let out = world.page().exit.center();
        draw_case(d, world, vec3(out.x + 2.0 - 0.5 * k as f32, out.y + 3.6, 0.9), Turn3::about_z(0.3 * k as f32));
    }
}

/// The boxes to burn: full of papers, alight, or ash.
fn draw_papers(d: &mut DrawList, world: &World) {
    for (k, papers, fire) in world.papers() {
        let (at, gone) = (papers.at, fire.share());
        let black = |color: u32| {
            let [r, g, b] = [16, 8, 0].map(|by| (color >> by & 0xff) as f32 * (1.0 - gone) + 30.0 * gone);
            Color::rgba(r as u8, g as u8, b as u8, 255)
        };
        let tall = 0.34 * (1.0 - gone * 0.75);
        d.block((at + vec3(0.0, 0.0, tall / 2.0)) * M, vec3(0.62, 0.44, tall) * M, black(0xb0_84_4c)).tag("papers", k as u32);
        if !fire.is_ash() {
            // Sheets that stand out of it, no two alike.
            for sheet in 0..4 {
                let across = sheet as f32 * 0.13 - 0.2;
                let up = tall + 0.05 - 0.02 * (sheet % 3) as f32;
                d.block((at + vec3(across, 0.02, up)) * M, vec3(0.09, 0.36, 0.12) * M, black(if sheet % 2 == 0 { 0xf0_ec_dc } else { 0xd8_d0_b8 })).no_shadow();
            }
        }
        if !fire.lit {
            continue;
        }
        for tongue in 0..7u32 {
            let (lick, sway) = trig::sin_cos(world.tick as f32 * (0.16 + 0.02 * tongue as f32) + tongue as f32 * 2.1 + k as f32);
            let (x, y) = ((tongue % 4) as f32 * 0.16 - 0.24, (tongue / 4) as f32 * 0.2 - 0.1);
            let high = (0.42 + 0.3 * (tongue % 3) as f32 * 0.5) * (1.0 + lick * 0.3);
            let color = [0xff_78_28, 0xff_a0_38, 0xff_d0_60][tongue as usize % 3];
            d.block((at + vec3(x + sway * 0.03, y, tall + high / 2.0 - 0.06)) * M, vec3(0.15, 0.14, high) * M, Color::hex(color)).turn(0.4).no_shadow().shine(1.0);
        }
        // Its smoke, up to the ceiling.
        for puff in 0..3u32 {
            let up = ((world.tick + puff * 40) % 120) as f32 / 120.0;
            let wide = 0.16 + up * 0.3;
            let at = at + vec3((puff as f32 - 1.0) * 0.12, up * 0.1, 0.8 + up * 1.1);
            d.block(at * M, vec3(wide, wide, wide) * M, Color::hex(0x4c_48_4c)).turn(up * 2.0 + puff as f32).no_shadow();
        }
    }
}

/// The one on the balcony, and the red line to whom they follow.
fn draw_marksman(d: &mut DrawList, world: &World) {
    let ground = world.ground();
    let Some(man) = &world.marksman else {
        return;
    };
    let nest = ground.spots.nests[usize::from(man.nest)];
    let from = man.from(nest);
    let way = man.at - from;
    let pose = man.body.pose(&man.stance(nest), nest);
    let gun = man.is_up().then_some("long_rifle");
    draw_person(d, &crate::look::HEAVIES[1], nest * M, &pose, gun, 9);
    if man.is_up() && man.seat.is_some() {
        // It ends on whom it is on, and else on what is behind them.
        let far = from + way * if man.sure > 0 { 1.0 } else { 1.4 };
        let to = from + (far - from) * ground.ray(from, far, &world.leaves).map_or(1.0, |met| met.share);
        let way = to - from;
        let turn = Turn3::about_z(way.ground().angle()) * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(way.z, way.ground().length()));
        let wide = if man.sure > 40 && (world.tick / 4).is_multiple_of(2) { 0.035 } else { 0.018 };
        d.block((from + to) * (0.5 * M), vec3(way.length(), wide, wide) * M, Color::hex(0xff_30_28)).orient(turn).no_shadow().shine(1.0);
        d.block(to * M, vec3(0.09, 0.09, 0.09) * M, Color::hex(0xff_50_40)).no_shadow().shine(1.0);
    }
}

/// The helicopter: in over the valley, and down beside where the two wait.
fn draw_ride(d: &mut DrawList, world: &World) {
    let Some(left) = world.rides_in().filter(|left| *left < crate::pages::NEARS) else {
        return;
    };
    // Fast at first and then slowly down.
    let away = left as f32 / crate::pages::NEARS as f32;
    let at = crate::lodge::LANDS.at_height(0.02) + vec3(8.0 * away * away, -70.0 * away * away, 26.0 * away.sqrt().min(1.0) * away);
    let turn = Turn3::about_z(-2.2 + 0.9 * away) * Turn3::about(vec3(0.0, 1.0, 0.0), 0.22 * (away * (1.0 - away) * 4.0));
    d.solid("helicopter", at * M).orient(turn).tag("helicopter", 0);
    let mast = at * M + turn.apply(vec3(0.0, 0.0, 3.1 * M));
    d.solid("rotor", mast).orient(turn * Turn3::about_z(world.tick as f32 * 0.7)).no_shadow();
}

/// The shield of one who has one: upright before them, let down to a side while
/// something has put them off, and flat beside them once they lie there.
fn draw_shield(d: &mut DrawList, person: &Person, tag: u32) {
    let ahead = Vec2::from_angle(person.heading);
    let left = ahead.perpendicular() * -1.0;
    let gone = person.fall.min(1.0);
    let aside = if person.is_dazed() { person.hands / 0.75 } else { 0.0 };
    let (bob, _) = trig::sin_cos(person.stride * std::f32::consts::TAU * 2.0);
    let out = ahead * (0.44 - 0.2 * aside + 0.5 * gone) + left * (0.1 + 0.42 * aside + 0.2 * gone);
    let up = (0.98 - 0.3 * aside + bob * 0.012 * person.speed.min(1.5)) * (1.0 - gone) + 0.05 * gone;
    let turn = Turn3::about_z(person.heading - 0.9 * aside) * Turn3::about(vec3(0.0, 1.0, 0.0), 0.06 + 1.5 * gone);
    d.solid("shield", (person.pos + out).at_height(up) * M).orient(turn).tag("shield", tag);
}

fn draw_player(d: &mut DrawList, world: &World, seat: usize, player: &Player) {
    let Some(stance) = world.stance_of(seat) else {
        return;
    };
    let pose = player.body.pose(&stance, player.over(player.lift()));
    let at = player.over(player.lift()) * M;
    let (act, share) = player.body.act(&stance);
    let stance = player.body.seen(&stance);
    match stance.load {
        Load::Case => {
            // It hangs from the left hand, and stands on the floor when they are low.
            let palm = pose.palm(0).at;
            let hand = vec3(palm.x, palm.y, (palm.z - 0.27 * M).max(0.17 * M));
            draw_case(d, world, (at + hand) * (1.0 / M), Turn3::about_z(stance.heading));
        }
        Load::Bag => {
            // Across the back, and with it wherever that goes.
            let back = pose.joints[CHEST];
            let to = back.at + back.turn.apply(vec3(-0.27, 0.0, 0.06) * M);
            draw_case(d, world, (at + to) * (1.0 / M), back.turn * Turn3::about_z(std::f32::consts::FRAC_PI_2));
        }
        Load::Nothing => {}
    }
    let gun = player.held().gun();
    let in_hand = stance.hold != Hold::Nothing;
    let own = world.looks[seat];
    let look = player.wears.map_or(own, |outfit| crate::look::Look { outfit, ..own });
    draw_person(d, &look, at, &pose, in_hand.then_some(gun.solid), seat as u32);
    draw_props(d, act, share, at, &pose, stance.load, seat as u32);
    if let Some(long) = player.arms.iter().map(|arm| arm.gun()).find(|other| other.is_long())
        && !(in_hand && long.solid == gun.solid)
        && !(world.page().loot.count > 1 && world.carries(seat).is_some())
    {
        draw_slung(d, long.solid, at, &pose, seat as u32);
    }
    if player.wind > 0 || player.mend > 0 {
        let gear = player.belt[usize::from(player.pick) % 3].gear;
        draw_in_hand(d, gear.solid(), at, &pose, seat as u32);
    }
}

/// What lies about, flies, hangs or goes off.
fn draw_things(d: &mut DrawList, world: &World, seat: usize, eye: Vec3) {
    for (k, thing) in world.things.iter().enumerate() {
        if (thing.at - eye).length() > 45.0 {
            continue;
        }
        let spin = if thing.still.is_some() { k as f32 * 1.1 } else { thing.age as f32 * 0.35 };
        let mut turn = Turn3::about_z(spin);
        if thing.still.is_none() {
            turn = turn * Turn3::about(vec3(0.0, 1.0, 0.0), spin);
        }
        // Small things are drawn larger than they are, to be seen at all.
        let scale = match thing.gear {
            Gear::Rock | Gear::Ringer | Gear::Smoke | Gear::Flash => 1.4,
            _ => 1.0,
        };
        if thing.gear == Gear::Charge && thing.at.z > 0.3 {
            // On a wall or a door: its face out to who set it.
            turn = Turn3::about(vec3(0.0, 1.0, 0.0), 1.57);
        }
        let hop = if thing.is_ringing() { (world.tick % 100 / 4 % 2) as f32 * 0.03 } else { 0.0 };
        d.solid(thing.gear.solid(), (thing.at + vec3(0.0, 0.0, hop)) * M).orient(turn).scale(scale).tag("thing", k as u32);
        let lit = match thing.gear {
            Gear::Ringer if thing.is_ringing() => Some((0x60_ff_a0, (world.tick / 8).is_multiple_of(2))),
            Gear::Charge => Some((0xff_40_30, (world.tick / 20).is_multiple_of(2))),
            _ => None,
        };
        if let Some((color, true)) = lit {
            d.block((thing.at + vec3(0.0, 0.0, 0.14)) * M, vec3(0.07, 0.07, 0.05) * M, Color::hex(color)).no_shadow().shine(1.0);
        }
    }
    for lies in &world.drops {
        // On its side.
        let turn = Turn3::about_z(lies.turn) * Turn3::about(vec3(1.0, 0.0, 0.0), 1.5);
        d.solid(lies.arm.gun().solid, (lies.at + vec3(0.0, 0.0, 0.04)) * M).orient(turn).tag("drop", 0);
    }
    for cloud in &world.clouds {
        let wide = cloud.wide();
        if wide < 0.15 {
            continue;
        }
        for k in 0..22 {
            let (sin, cos) = trig::sin_cos(k as f32 * 2.39);
            let out = ((k as f32 + 0.5) / 22.0).sqrt() * wide * 0.92;
            let rise = 0.4 + (k * 7 % 11) as f32 / 11.0 * 1.7;
            let (bob, _) = trig::sin_cos(cloud.age as f32 * 0.02 + k as f32);
            let at = cloud.at + vec3(cos * out, sin * out, rise + bob * 0.12);
            let size = wide * (0.34 + (k % 4) as f32 * 0.05);
            // Not in the eye of one who stands in it.
            if (at - eye).length() < size * 0.9 + 0.35 {
                continue;
            }
            d.solid("puff", at * M).turn(k as f32 + cloud.age as f32 * 0.004).scale(size).tag("cloud", 0);
        }
    }
    for blast in &world.blasts {
        let t = blast.age as f32 / 40.0;
        if blast.age < 14 {
            let size = 0.6 + blast.age as f32 * 0.22;
            for (k, color) in [0xff_f0_b0, 0xff_a0_40, 0xe0_50_20].into_iter().enumerate() {
                let turn = Turn3::about(vec3(1.0, 1.0, 0.3), k as f32 + t * 3.0);
                let size = size * (1.0 - k as f32 * 0.2);
                d.block(blast.at * M, vec3(size, size, size) * M, Color::hex(color)).orient(turn).no_shadow().shine(1.0);
            }
        }
        for k in 0..12 {
            // Bits that fly out and fall.
            let (sin, cos) = trig::sin_cos(k as f32 * 2.4);
            let out = 0.4 + t * (2.0 + (k % 4) as f32);
            let up = t * (3.0 + (k % 3) as f32 * 1.4) - t * t * 5.0;
            let at = blast.at + vec3(cos * out, sin * out, up);
            if at.z > 0.0 {
                let size = 0.16 * (1.0 - t * 0.6);
                d.block(at * M, vec3(size, size, size) * M, Color::hex(0x4a_40_38)).turn(k as f32 + t * 9.0).no_shadow();
            }
        }
    }
    // The arc of a throw being wound up.
    if world.player(seat).is_some_and(|player| player.wind > 0) {
        let arc = world.arc(seat);
        for (k, at) in arc.iter().enumerate().skip(1) {
            let last = k + 1 == arc.len();
            let size = if last { vec3(0.34, 0.34, 0.03) } else { vec3(0.05, 0.05, 0.05) };
            d.block(*at * M, size * M, Color::hex(0xff_d0_60)).turn(if last { world.tick as f32 * 0.05 } else { 0.0 }).no_shadow().shine(1.0);
        }
    }
}

/// Where a place of the world is on the canvas, or None behind the view.
pub fn on_canvas(camera: &Camera3, at: Vec3) -> Option<Vec2> {
    camera.project(at * M, CANVAS_SIZE)
}

/// How far round to the right of a player's view a place is, in radians.
pub fn bearing(player: &Player, at: Vec2) -> f32 {
    wrapped((at - player.pos).angle() - player.heading)
}
