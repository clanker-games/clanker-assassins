//! Draws a page from anywhere at a moment of it, with no hud: `cargo run -q --release
//! --example scene -- PAGE[:lamp|:poison] SEED SECOND OUT X,Y,Z X,Y,Z [ANGLE]`, from
//! the first place toward the second, in meters.

use assassins::World;
use assassins::bot::{Style, play_out};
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
    let place = |text: &str| {
        let v: Vec<f32> = text.split(',').map(|n| n.parse().expect("a number")).collect();
        vec3(v[0], v[1], v[2])
    };
    let steps = (args[2].parse::<f32>().expect("a second") * 60.0) as u32;
    let world = play_out(page.parse().expect("a page"), args[1].parse().expect("a seed"), styles, steps, |_, _| {});
    let (from, to) = (place(&args[4]), place(&args[5]));
    let angle = args.get(6).and_then(|v| v.parse().ok()).unwrap_or(0.9);
    let mut d = DrawList::new();
    assassins::view::draw_from(&world, from, to, angle, &mut d);
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
    let mut encoder = device.create_command_encoder(&Default::default());
    gpu.draw(&mut encoder, &parts, assets, World::CANVAS_SIZE, (1280, 720), 4);
    queue.submit([encoder.finish()]);
    gpu.read_back().expect("a frame was drawn").write_png(&args[3], 1).expect("the picture is written");
}
