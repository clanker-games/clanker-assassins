//! Draws the cast as the window does, for pictures of it: `cargo run -q --release
//! --example shots` writes `out/shots/*.png`.

use assassins::figure::{CM, Hold, Stance, pose};
use assassins::look::{Detail, GUARDS, HEAVIES, Look, MARKS, PEOPLE, PLAYERS, draw, held};
use engine::assets::{AssetFile, Assets};
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(x, y, z) * CM
}

/// One of a picture: who, where, and how it stands.
type One<'a> = (&'a Look, f32, f32, Stance);

fn studio(from: Vec3, to: Vec3, angle: f32) -> DrawList {
    let mut d = DrawList::new();
    d.clear(Color::hex(0x8d9299));
    d.scene(Camera3::look(from, to).angle(angle).near(0.25))
        .light(vec3(0.75, 0.75, 0.95))
        .soft()
        .shadows(40.0)
        .tint(Color::rgba(255, 226, 190, 40), Color::rgba(40, 58, 110, 80))
        .haze(Color::hex(0x737a84), 60.0, 160.0)
        .sky(Color::hex(0x737a84), Color::hex(0x737a84));
    d.block(vec3(0.0, 0.0, -2.0), vec3(400.0, 400.0, 4.0), Color::hex(0x666b73));
    d
}

fn people(d: &mut DrawList, all: &[One]) {
    for (k, (look, x, y, stance)) in all.iter().enumerate() {
        let quiet = std::ptr::eq(*look, &PLAYERS[0]) || std::ptr::eq(*look, &PLAYERS[1]);
        let thing = held(stance.hold, quiet, Detail::Near);
        draw(d, look, at(*x, *y, 0.0), pose(stance), thing, Detail::Near, k as u32);
    }
}

/// The figure of blocks this engine's games have had: a runner's, standing.
fn blocks(d: &mut DrawList, place: Vec3, turn: f32) {
    let skin = Color::hex(0xd9_a0_78);
    let (shirt, trousers, shoes) = (Color::hex(0xe8_6a_33), Color::hex(0x3a_42_58), Color::hex(0xe8_e4_dc));
    let facing = Turn3::about_z(turn);
    let mut block = |x: f32, y: f32, z: f32, size: Vec3, color: Color| {
        d.block(place + facing.apply(vec3(x, y, z)), size, color).orient(facing);
    };
    for side in [-1.0, 1.0] {
        block(0.0, 2.75 * side, 10.0, vec3(1.4, 1.4, 3.4), shirt);
        block(0.4, 2.65 * side, 7.4, vec3(1.1, 1.1, 3.2), skin);
        block(0.0, 1.1 * side, 5.2, vec3(1.7, 1.7, 3.9), trousers);
        block(0.0, 1.1 * side, 2.4, vec3(1.4, 1.4, 3.9), trousers);
        block(0.6, 1.1 * side, 0.6, vec3(2.8, 1.5, 1.1), shoes);
    }
    block(0.0, 0.0, 9.4, vec3(2.8, 4.6, 6.0), shirt);
    block(0.2, 0.0, 13.7, vec3(2.4, 2.4, 2.6), skin);
}

fn main() {
    let mut files = Vec::new();
    let mut add = |path: std::path::PathBuf| {
        let name = path.file_name().expect("a file").to_string_lossy().into_owned();
        files.push(AssetFile { name: name.leak(), bytes: std::fs::read(&path).expect("it is read").leak() });
    };
    add("assets/palette.txt".into());
    let mut paths: Vec<_> = std::fs::read_dir("assets/people").expect("the people are sculpted").flatten().map(|f| f.path()).collect();
    paths.sort();
    paths.into_iter().for_each(&mut add);
    let assets = Assets::load(&files).unwrap_or_else(|errors| panic!("{errors}"));
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, &assets);
    std::fs::create_dir_all("out/shots").expect("the folder is made");
    let only: Vec<String> = std::env::args().skip(1).collect();
    let mut save = |name: &str, d: DrawList, size: (u32, u32)| {
        if !only.is_empty() && !only.iter().any(|one| one == name) {
            return;
        }
        let parts = split(&d).expect("the GPU draws it");
        let mut encoder = device.create_command_encoder(&Default::default());
        gpu.draw(&mut encoder, &parts, &assets, size, size, 4);
        queue.submit([encoder.finish()]);
        let image = gpu.read_back().expect("a frame was drawn");
        image.write_png(format!("out/shots/{name}.png"), 1).expect("the picture is written");
    };
    let still = Stance { clock: 0.4, ..Stance::STILL };
    let facing = |heading: f32| Stance { heading, ..still };

    // The two players.
    let mut d = studio(at(330.0, 40.0, 135.0), at(0.0, 0.0, 90.0), 0.66);
    people(&mut d, &[
        (&PLAYERS[0], 0.0, -45.0, Stance { heading: 0.15, look: 0.1, ..still }),
        (&PLAYERS[1], 10.0, 45.0, Stance { heading: -0.1, hold: Hold::Pistol, aim: 0.0, ..still }),
    ]);
    save("1_players", d, (1400, 1400));

    // Beside the figure of blocks.
    let mut d = studio(at(330.0, 60.0, 130.0), at(0.0, 0.0, 88.0), 0.62);
    blocks(&mut d, at(0.0, -62.0, 0.0), 0.25);
    people(&mut d, &[(&PLAYERS[0], 0.0, 40.0, facing(0.1))]);
    save("2_before_and_after", d, (1400, 1200));

    // Everyone.
    let mut d = studio(at(660.0, 40.0, 150.0), at(0.0, 0.0, 90.0), 0.42);
    let cast = [&HEAVIES[0], &GUARDS[1], &GUARDS[0], &PLAYERS[0], &PLAYERS[1], &MARKS[0], &PEOPLE[0], &PEOPLE[1], &PEOPLE[2]];
    let all: Vec<One> = (cast.iter().enumerate())
        .map(|(k, look)| {
            let y = (k as f32 - 4.0) * 74.0;
            let hold = if k == 0 { Hold::Rifle } else { Hold::Nothing };
            (*look, 0.0, y, Stance { heading: -y * 0.0012, hold, clock: k as f32, ..still })
        })
        .collect();
    people(&mut d, &all);
    save("3_everyone", d, (2200, 850));

    // At work.
    let mut d = studio(at(420.0, 250.0, 150.0), at(0.0, -20.0, 80.0), 0.52);
    people(&mut d, &[
        (&PLAYERS[0], 0.0, 150.0, Stance { heading: 0.4, crouch: 1.0, speed: 1.2, stride: 0.2, hold: Hold::Pistol, aim: 1.0, ..still }),
        (&PLAYERS[1], -40.0, 20.0, Stance { heading: 0.3, speed: 5.0, stride: 0.12, ..still }),
        (&HEAVIES[1], -40.0, -120.0, Stance { heading: 0.35, hold: Hold::Rifle, aim: 1.0, ..still }),
        (&GUARDS[2], 90.0, -60.0, Stance { heading: 0.6, fall: 1.0, ..still }),
        (&MARKS[1], -80.0, -230.0, Stance { heading: 0.5, hands_up: 1.0, ..still }),
    ]);
    save("4_at_work", d, (2000, 1100));

    // Faces.
    let mut d = studio(at(150.0, 22.0, 168.0), at(0.0, 0.0, 162.0), 0.36);
    people(&mut d, &[
        (&PLAYERS[0], 0.0, -44.0, facing(0.3)),
        (&PLAYERS[1], 0.0, 0.0, facing(0.15)),
        (&MARKS[0], 0.0, 44.0, facing(-0.1)),
    ]);
    save("5_faces", d, (1800, 900));
}
