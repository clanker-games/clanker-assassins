//! Draws people as the window does, on the GPU: `cargo run -q --release --example
//! portrait -- NAMES VIEW [WIDTH HEIGHT]` writes `out/portrait.png`, NAMES
//! divided by commas and read from `assets/people` as they are on disk, VIEW one
//! of `front`, `side`, `back`, `three`, `face`, `profile`, `hand` or `feet`.
//! `cpu` at the end draws it as `sim` does.

use assassins::figure::{CM, Hold, Stance, pose, rest};
use engine::assets::{AssetFile, Assets};
use engine::parts::split;
use engine::prelude::*;
use engine::{Image, rasterize_at};
use gpu::{Renderer, headless};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let names: Vec<&'static str> = args[0].split(',').map(|name| &*name.to_string().leak()).collect();
    let view = args.get(1).map_or("three", String::as_str);
    let number = |at: usize, or: u32| args.get(at).and_then(|v| v.parse().ok()).unwrap_or(or);
    let size = (number(2, 1280), number(3, 960));
    let mut files = vec![AssetFile { name: "palette.txt", bytes: read("assets/palette.txt") }];
    let mut each = names.clone();
    each.extend(["pistol", "pistol_quiet", "rifle"]);
    each.sort_unstable();
    each.dedup();
    for name in each {
        files.push(AssetFile {
            name: format!("{name}.puppet").leak(),
            bytes: read(&format!("assets/people/{name}.puppet")),
        });
    }
    let assets = Assets::load(&files).unwrap_or_else(|errors| panic!("{errors}"));

    let apart = 95.0;
    let wide = apart * (names.len() as f32 - 1.0);
    let at = |x: f32, y: f32, z: f32| vec3(x, y, z) * CM;
    let (from, to, angle) = match view {
        "front" => (at(420.0 + wide * 0.8, 0.0, 120.0), at(0.0, 0.0, 91.0), 0.5),
        "side" => (at(0.0, 430.0, 110.0), at(0.0, 0.0, 91.0), 0.5),
        "back" => (at(-420.0 - wide * 0.8, -60.0, 130.0), at(0.0, 0.0, 91.0), 0.5),
        "face" => (at(95.0, 32.0, 171.0), at(1.0, 0.0, 168.0), 0.42),
        "profile" => (at(10.0, 100.0, 170.0), at(0.0, 0.0, 167.0), 0.42),
        "chest" => (at(150.0, 45.0, 150.0), at(0.0, 0.0, 135.0), 0.52),
        "hand" => (at(80.0, 95.0, 95.0), at(3.0, 49.0, 90.0), 0.35),
        "feet" => (at(100.0, 80.0, 45.0), at(4.0, 0.0, 12.0), 0.5),
        // One alone, at the hands.
        "grip" => (at(130.0, 95.0, 150.0), at(25.0, 0.0, 138.0), 0.5),
        _ => (at(360.0 + wide * 0.75, 190.0, 150.0), at(0.0, 0.0, 90.0), 0.5),
    };
    let on = args.iter().skip(2).any(|arg| arg.starts_with("poses"));
    let turned = if args.iter().any(|arg| arg == "poses90") { -1.4 } else { 0.0 };
    let run = |speed: f32, stride: f32| Stance { speed, stride, ..Stance::STILL };
    let only = args.iter().find_map(|arg| arg.strip_prefix("poses:")).map(|which| match which {
        "pistol" => Stance { aim: 1.0, hold: Hold::Pistol, ..Stance::STILL },
        "rifle" => Stance { aim: 1.0, hold: Hold::Rifle, ..Stance::STILL },
        _ => Stance { hold: Hold::Rifle, ..Stance::STILL },
    });
    let stances = if on {
        vec![
            only.unwrap_or(Stance::STILL),
            run(1.4, 0.05),
            run(1.4, 0.3),
            run(5.0, 0.1),
            run(5.0, 0.45),
            Stance { crouch: 1.0, ..Stance::STILL },
            Stance { crouch: 1.0, speed: 1.2, stride: 0.2, hold: Hold::Pistol, aim: 1.0, ..Stance::STILL },
            Stance { aim: 1.0, hold: Hold::Pistol, ..Stance::STILL },
            Stance { hold: Hold::Rifle, ..Stance::STILL },
            Stance { aim: 1.0, hold: Hold::Rifle, ..Stance::STILL },
            Stance { hands_up: 1.0, ..Stance::STILL },
            Stance { fall: 0.6, ..Stance::STILL },
            Stance { fall: 1.0, ..Stance::STILL },
            Stance { fall: 1.0, onto: -1.0, ..Stance::STILL },
        ]
    } else {
        Vec::new()
    };
    let mut d = DrawList::new();
    d.clear(Color::hex(0x8d9299));
    d.scene(Camera3::look(from, to).angle(angle).near(0.25))
        .light(vec3(0.75, 0.62, 1.05))
        .soft()
        .shadows(30.0)
        .tint(Color::rgba(255, 226, 190, 34), Color::rgba(40, 58, 110, 92))
        .sky(Color::hex(0x9aa4b0), Color::hex(0x7d848d));
    d.block(vec3(0.0, 0.0, -2.0), vec3(400.0, 400.0, 4.0), Color::hex(0x7b7f85));
    for (k, name) in names.iter().enumerate() {
        let y = (k as f32 * apart - wide / 2.0) * CM;
        let joints = match stances.get(k % stances.len().max(1)) {
            Some(stance) => {
                let pose = pose(&Stance { heading: turned, ..*stance });
                let held = match stance.hold {
                    Hold::Nothing => None,
                    Hold::Pistol if k == 6 => Some("pistol_quiet"),
                    Hold::Pistol => Some("pistol"),
                    Hold::Rifle => Some("rifle"),
                };
                if let Some(held) = held {
                    d.puppet(held, vec3(0.0, y, 0.0), vec![pose.grip]);
                }
                pose.joints
            }
            None => rest(),
        };
        d.puppet(name, vec3(0.0, y, 0.0), joints).tag("person", k as u32);
    }
    d.end_scene();
    std::fs::create_dir_all("out").expect("out is a folder");
    if args.last().is_some_and(|last| last == "cpu") {
        let frame = rasterize_at(&d, &assets, size, Overlay::Off);
        frame.write_png("out/portrait.png", 1).expect("the picture is written");
        return;
    }
    let image: Image = {
        let (device, queue) = headless().expect("a GPU, or one made of software");
        let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, &assets);
        let parts = split(&d).expect("the GPU draws it");
        let mut encoder = device.create_command_encoder(&Default::default());
        gpu.draw(&mut encoder, &parts, &assets, size, size, 4);
        queue.submit([encoder.finish()]);
        gpu.read_back().expect("a frame was drawn")
    };
    image.write_png("out/portrait.png", 1).expect("the picture is written");
}

fn read(path: &str) -> &'static [u8] {
    std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}")).leak()
}
