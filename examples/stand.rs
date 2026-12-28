//! Draws a page as one sees it who stands somewhere in it: `cargo run -q --release
//! --example stand -- PAGE X,Y DEGREES OUT [guard|staff] [plan] [known] [settled]`, DEGREES
//! the way they look, 0 to the east and 90 to the south, `known` one whom they know,
//! `settled` some time after they have come there. PAGE may be `room4`.

use assassins::look::Outfit;
use assassins::plan::HELD;
use assassins::{Tuning, World};
use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let room = args[0].strip_prefix("room").map_or(0, |room| room.parse().expect("a room's number, from 1"));
    let mut world = World::new(1, Tuning { begin: true, page: args[0].parse().unwrap_or(0), room, ..Tuning::at_the_book() });
    let at: Vec<f32> = args[1].split(',').map(|n| n.parse().expect("a number")).collect();
    let is = |word: &str| args[4..].iter().any(|arg| arg == word);
    let heading = args[2].parse::<f32>().expect("degrees").to_radians();
    let still = [Input::NONE; 2];
    for step in 0..if is("settled") { 400 } else { 90 } {
        // A moment outside first, and then the sign is new.
        if step >= 50 || is("settled") {
            let player = world.players[0].as_mut().expect("someone plays");
            (player.pos, player.heading, player.facing, player.wanted) = (vec2(at[0], at[1]), heading, heading, is("known"));
            player.wears = if is("guard") { Some(Outfit::Guard) } else if is("staff") { Some(Outfit::Staff) } else { None };
        }
        world.step_players(&still, &mut Vec::new());
    }
    if is("plan") {
        world.plans[0] = HELD;
    }
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    assassins::hud::name_buttons(&mut d, Device::Keyboard);
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
    let mut encoder = device.create_command_encoder(&Default::default());
    gpu.draw(&mut encoder, &parts, assets, World::CANVAS_SIZE, (1280, 720), 4);
    queue.submit([encoder.finish()]);
    gpu.read_back().expect("a frame was drawn").write_png(&args[3], 1).expect("the picture is written");
}
