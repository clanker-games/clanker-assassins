//! Draws the guns and the gear, side on and in rows: `cargo run -q --release
//! --example guns -- OUT`.

use assassins::World;
use assassins::gear::{GEAR, GUNS};
use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};

fn main() {
    let out = std::env::args().nth(1).expect("where to");
    let mut d = DrawList::new();
    d.clear(Color::hex(0x8a_90_98));
    let camera = Camera3::look(vec3(2.0, 60.0, 14.0), vec3(2.0, 0.0, 0.0)).angle(0.5).near(0.3);
    let mood = &assassins::gallery::SPOTS.mood;
    d.scene(camera).light(mood.light).soft().tint(mood.warm, mood.shade);
    for (k, gun) in GUNS.iter().enumerate() {
        let at = vec3((k % 3) as f32 * 15.0 - 15.0, 0.0, 9.0 - (k / 3) as f32 * 5.0);
        d.solid(gun.solid, at).scale(1.4);
    }
    for (k, facts) in GEAR.iter().enumerate() {
        d.solid(facts.gear.solid(), vec3(k as f32 * 5.0 - 19.0, 0.0, -9.0)).turn(1.2).scale(1.7);
    }
    d.end_scene();
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
    let mut encoder = device.create_command_encoder(&Default::default());
    gpu.draw(&mut encoder, &parts, assets, World::CANVAS_SIZE, (1280, 720), 4);
    queue.submit([encoder.finish()]);
    gpu.read_back().expect("a frame was drawn").write_png(&out, 1).expect("the picture is written");
}
