//! Goes through the training rooms as the tests do, and draws every step of them as
//! the window does: `cargo run -q --release --example rooms -- OUT [ROOM]`, OUT a folder,
//! ROOM one room's number and all of them without it.

#[path = "../tests/pupil/mod.rs"]
mod pupil;

use assassins::training::COUNT;
use assassins::{Phase, Tuning, World};
use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};
use pupil::Pupil;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let only: Option<u8> = args.get(1).and_then(|room| room.parse().ok());
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    let mut picture = |world: &World, name: &str| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        assassins::hud::name_buttons(&mut d, Device::Keyboard);
        let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
        let mut encoder = device.create_command_encoder(&Default::default());
        gpu.draw(&mut encoder, &parts, assets, World::CANVAS_SIZE, (1280, 720), 4);
        queue.submit([encoder.finish()]);
        gpu.read_back().expect("a frame was drawn").write_png(format!("{}/{name}.png", args[0]), 1).expect("the picture is written");
    };
    for room in (1..=COUNT as u8).filter(|room| only.is_none_or(|only| only == *room)) {
        let mut world = World::new(7, Tuning { room, ..Tuning::at_the_book() });
        let mut events = Vec::new();
        for _ in 0..30 {
            world.step_players(&[Input::NONE, Input::NONE], &mut events);
        }
        picture(&world, &format!("{room:02}_0_list"));
        world.open_page();
        let mut pupil = Pupil::new(0);
        let (mut step, mut since, mut count) = ("", 0, 0);
        while !matches!(world.phase, Phase::Over { .. }) && world.tally.steps < 60 * 150 {
            let input = pupil.input(&world);
            world.step_players(&[input, Input::NONE], &mut events);
            let run = world.training.as_ref().expect("the room is open");
            let (told, ..) = run.told();
            if told.name != step {
                (step, since) = (told.name, 0);
                count += 1;
            }
            since += 1;
            // A moment into each step, and again once it is well on its way.
            if since == 45 || since == 150 {
                picture(&world, &format!("{room:02}_{count}_{step}_{since}"));
            }
        }
        for _ in 0..30 {
            world.step_players(&[Input::NONE, Input::NONE], &mut events);
        }
        picture(&world, &format!("{room:02}_9_done"));
    }
}
