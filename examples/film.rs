//! Moments of a page that the two bots play, as the window draws them: `cargo run -q
//! --release --example film -- PAGE[:lamp|:poison] SEED OUT SECOND[:SEAT[:plan]] ...` writes `OUT_1.png` on.

use assassins::bot::{Style, play_out};
use assassins::hud::name_buttons;
use assassins::{Phase, World};
use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (page, way) = args[0].split_once(':').unwrap_or((&args[0], ""));
    let styles = match way {
        "lamp" => [Style::Lamp; 2],
        "poison" => [Style::Poison; 2],
        _ => [Style::Asked; 2],
    };
    let (page, seed) = (page.parse().expect("a page"), args[1].parse().expect("a seed"));
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    let mut shots: Vec<(u32, u32, bool)> = (args[3..].iter())
        .map(|at| {
            let (second, seat) = at.split_once(':').unwrap_or((at, "0"));
            let (seat, plan) = seat.split_once(':').unwrap_or((seat, ""));
            ((second.parse::<f32>().expect("a second") * 60.0) as u32, seat.parse().expect("a seat"), plan == "plan")
        })
        .collect();
    let mut number = 0;
    play_out(page, seed, styles, 60 * 600, |world, _| {
        let over = matches!(world.phase, Phase::Over { .. });
        while shots.first().is_some_and(|(at, ..)| world.tick == *at || over) {
            let (_, seat, plan) = shots.remove(0);
            let mut world = world.clone();
            if plan {
                world.plans[seat as usize] = assassins::plan::HELD;
            }
            // With all its stamps down.
            if let Phase::Over { since, .. } = &mut world.phase {
                *since = 180;
            }
            number += 1;
            let mut d = DrawList::new();
            world.draw_seat(seat, &mut d);
            name_buttons(&mut d, Device::Keyboard);
            let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
            let mut encoder = device.create_command_encoder(&Default::default());
            gpu.draw(&mut encoder, &parts, assets, World::CANVAS_SIZE, (1280, 720), 4);
            queue.submit([encoder.finish()]);
            let out = format!("{}_{number}.png", args[2]);
            gpu.read_back().expect("a frame was drawn").write_png(&out, 1).expect("the picture is written");
        }
    });
}
