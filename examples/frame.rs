//! Draws a moment of the game as the window does: `cargo run -q --release --example
//! frame -- PAGE SCRIPT OUT [SEAT] [WIDTH HEIGHT] [pad]`, PAGE a page's number, `book`, `first`
//! for the first screen, or `room3` for a training room, `pad` for a gamepad's names, SCRIPT as `cargo sim run --input` takes it.

use assassins::{Tuning, World};
use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let room = args[0].strip_prefix("room").map_or(0, |room| room.parse().expect("a room's number, from 1"));
    let tuning = Tuning { begin: !["book", "first"].contains(&args[0].as_str()), welcome: args[0] == "first", page: args[0].parse().unwrap_or(0), room, ..Tuning::default() };
    let script = Script::parse_for::<World>(&args[1]).unwrap_or_else(|error| panic!("{error:?}"));
    let run = Run::<World>::new(1, tuning, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let seat = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
    let number = |at: usize, or: u32| args.get(at).and_then(|v| v.parse().ok()).unwrap_or(or);
    let size = (number(4, 1280), number(5, 720));
    let mut d = DrawList::new();
    runner.state().draw_seat(seat, &mut d);
    let device = if args.iter().any(|arg| arg == "pad") { Device::Pad } else { Device::Keyboard };
    assassins::hud::name_buttons(&mut d, device);
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    // What is flat is drawn at the window's own size there (`WINDOW_DRAW_MAX`).
    let quarters = (size.0 * 4 / World::CANVAS_SIZE.0).max(4);
    let d = d.scaled(quarters).unwrap_or_else(|| panic!("no window can enlarge {:?}", d.first_unscaled().map(|command| &command.op)));
    let canvas = (World::CANVAS_SIZE.0 * quarters / 4, World::CANVAS_SIZE.1 * quarters / 4);
    let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
    let mut encoder = device.create_command_encoder(&Default::default());
    gpu.draw(&mut encoder, &parts, assets, canvas, size, 4);
    queue.submit([encoder.finish()]);
    gpu.read_back().expect("a frame was drawn").write_png(&args[2], 1).expect("the picture is written");
}
