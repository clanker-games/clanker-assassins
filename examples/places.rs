//! Draws the four places from the same viewpoints each time, with no hud, and says what
//! a frame there costs: `cargo run -q --release --example places -- OUT [NAME...]` writes
//! `OUT/NAME.png` for each view, or for those named. To be run before and after a change
//! to how a place looks.

#![allow(clippy::disallowed_types, reason = "it measures how long a picture takes")]

use std::time::Instant;

use assassins::World;
use assassins::bot::{Style, play_out};
use engine::assets::Assets;
use engine::Op;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};

/// A view: its name, the page, the second of it, and from where to where one looks.
type View = (&'static str, u8, f32, [f32; 3], [f32; 3]);

const VIEWS: &[View] = &[
    ("gallery_street", 0, 4.0, [16.0, 44.6, 2.2], [31.0, 31.0, 3.2]),
    ("gallery_foyer", 0, 8.0, [22.2, 31.2, 2.1], [36.0, 24.6, 1.0]),
    ("gallery_hall", 0, 8.0, [21.0, 23.2, 2.1], [35.0, 14.4, 1.2]),
    ("gallery_west", 0, 8.0, [19.2, 31.2, 2.1], [10.6, 18.0, 1.0]),
    ("gallery_east", 0, 8.0, [40.8, 31.3, 2.1], [48.6, 19.0, 1.0]),
    ("gallery_office", 0, 8.0, [19.2, 14.2, 2.2], [10.4, 9.6, 0.7]),
    ("gallery_corridor", 0, 8.0, [38.8, 11.2, 2.1], [24.0, 9.4, 1.0]),
    ("gallery_guards", 0, 8.0, [40.8, 14.2, 2.2], [45.0, 9.4, 0.8]),
    ("gallery_store", 0, 8.0, [46.2, 14.3, 2.2], [50.6, 9.0, 0.7]),
    ("gallery_garden", 0, 8.0, [4.0, 31.0, 2.2], [4.6, 14.0, 0.6]),
    ("gallery_yard", 0, 8.0, [53.4, 31.0, 2.4], [57.2, 16.0, 0.8]),
    ("gallery_lane", 0, 8.0, [48.0, 6.9, 2.3], [24.0, 1.6, 0.8]),
    ("gallery_roof", 0, 8.0, [4.0, 2.4, 11.0], [24.0, 13.0, 4.4]),
    ("gallery_pipe", 0, 8.0, [18.0, 3.2, 2.2], [23.0, 8.0, 2.6]),
    ("pier_road", 2, 4.0, [2.0, 9.6, 2.2], [22.0, 10.8, 1.4]),
    ("pier_tickets", 2, 8.0, [15.0, 19.2, 2.2], [5.6, 14.6, 0.9]),
    ("pier_waiting", 2, 8.0, [5.0, 28.2, 2.2], [27.0, 22.0, 0.8]),
    ("pier_office", 2, 8.0, [30.8, 19.2, 2.2], [25.4, 13.8, 0.7]),
    ("pier_baggage", 2, 8.0, [16.8, 19.4, 2.2], [22.8, 13.8, 0.7]),
    ("pier_quay", 2, 8.0, [34.6, 30.2, 2.3], [8.0, 34.0, 1.2]),
    ("pier_berth", 2, 8.0, [37.2, 30.0, 2.3], [56.0, 34.4, 1.2]),
    ("pier_yard", 2, 8.0, [37.4, 20.2, 2.4], [58.0, 15.6, 1.4]),
    ("pier_shed", 2, 8.0, [62.8, 13.2, 2.4], [52.0, 5.0, 0.8]),
    ("pier_roof", 2, 8.0, [44.6, 14.0, 7.0], [58.0, 6.0, 3.6]),
    ("lodge_drive", 5, 4.0, [15.0, 43.8, 2.2], [31.0, 31.0, 2.6]),
    ("lodge_great", 5, 8.0, [19.0, 21.2, 2.2], [34.0, 12.2, 1.0]),
    ("lodge_dining", 5, 8.0, [17.2, 10.9, 2.2], [11.4, 18.6, 0.8]),
    ("lodge_library", 5, 8.0, [38.8, 10.9, 2.2], [44.4, 19.6, 0.8]),
    ("lodge_reception", 5, 8.0, [22.9, 31.2, 2.2], [32.0, 23.2, 1.0]),
    ("lodge_kitchen", 5, 8.0, [21.2, 23.0, 2.3], [12.4, 30.2, 0.7]),
    ("lodge_suite", 5, 8.0, [45.2, 31.2, 2.2], [36.6, 23.6, 0.7]),
    ("lodge_terrace", 5, 8.0, [36.0, 9.2, 2.3], [14.0, 5.0, 0.8]),
    ("lodge_yard", 5, 8.0, [47.2, 31.0, 2.4], [58.0, 21.0, 1.0]),
    ("lodge_lift", 5, 8.0, [50.8, 21.2, 2.3], [57.6, 13.4, 0.9]),
    ("lodge_pines", 5, 8.0, [8.6, 31.0, 2.3], [3.4, 18.0, 1.4]),
    ("lodge_ledge", 5, 8.0, [8.0, -4.0, 2.4], [22.0, 3.0, 0.2]),
    ("lodge_roof", 5, 8.0, [46.6, 25.6, 6.6], [56.0, 16.4, 3.2]),
    ("opera_square", 9, 4.0, [20.0, 60.6, 2.2], [46.0, 47.0, 4.5]),
    ("opera_lobby", 9, 8.0, [17.0, 46.6, 2.2], [46.0, 40.0, 1.2]),
    ("opera_house", 9, 8.0, [42.0, 36.8, 2.2], [42.0, 14.0, 3.4]),
    ("opera_circle", 9, 8.0, [33.0, 37.2, 6.2], [46.0, 16.0, 3.0]),
    ("opera_stage", 9, 8.0, [33.0, 15.0, 3.6], [46.0, 34.0, 4.4]),
    ("opera_bar", 9, 8.0, [16.0, 40.0, 6.2], [46.0, 43.0, 5.0]),
    ("opera_office", 9, 8.0, [21.4, 30.2, 6.2], [15.4, 24.4, 4.8]),
    ("opera_dressing", 9, 8.0, [63.0, 25.0, 6.2], [69.0, 35.0, 4.8]),
    ("opera_wardrobe", 9, 8.0, [21.4, 20.8, 2.2], [16.0, 12.0, 0.8]),
    ("opera_strongroom", 9, 8.0, [21.2, 29.2, 2.2], [16.0, 23.0, 0.8]),
    ("opera_backstage", 9, 8.0, [60.6, 21.4, 2.2], [40.0, 11.0, 1.2]),
    ("opera_gallery_stage", 9, 8.0, [24.6, 21.4, 6.2], [44.0, 14.0, 2.0]),
    ("opera_catwalk", 9, 8.0, [28.0, 19.3, 10.2], [52.0, 16.0, 3.0]),
    ("opera_roof", 9, 8.0, [64.0, 11.0, 14.6], [30.0, 40.0, 8.0]),
    ("opera_great_roof", 9, 8.0, [24.0, 12.0, 14.4], [52.0, 38.0, 11.4]),
    ("opera_alley", 9, 8.0, [7.0, 46.0, 2.2], [12.8, 22.0, 3.0]),
    ("opera_dock", 9, 8.0, [8.0, 8.4, 2.2], [40.0, 5.0, 1.5]),
    ("opera_court", 9, 8.0, [80.0, 46.0, 2.2], [71.0, 28.0, 4.0]),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, named) = (&args[0], &args[1..]);
    std::fs::create_dir_all(out).expect("the folder is made");
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    let (mut worlds, mut sums): (Vec<((u8, u32), World)>, _) = (Vec::new(), [(0usize, 0usize, 0usize, 0.0f64, 0.0f64); 4]);
    println!("{:18} {:>8} {:>10} {:>9} {:>9}", "view", "commands", "triangles", "cpu ms", "drawn ms");
    for &(name, page, second, from, to) in VIEWS {
        if !named.is_empty() && !named.iter().any(|one| name.starts_with(one.as_str())) {
            continue;
        }
        let key = (page, (second * 60.0) as u32);
        if !worlds.iter().any(|(had, _)| *had == key) {
            worlds.push((key, play_out(page, 1, [Style::Asked; 2], key.1, |_, _| {})));
        }
        let world = &worlds.iter().find(|(had, _)| *had == key).expect("it was played").1;
        let [from, to] = [from, to].map(|[x, y, z]| vec3(x, y, z));
        let mut d = DrawList::new();
        let mut frame = |d: &mut DrawList| {
            let start = Instant::now();
            *d = DrawList::new();
            assassins::view::draw_from(world, from, to, 1.0, d);
            let parts = split(d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
            let mut encoder = device.create_command_encoder(&Default::default());
            gpu.draw(&mut encoder, &parts, assets, World::CANVAS_SIZE, (1280, 720), 4);
            let list = encoder.finish();
            let made = start.elapsed().as_secs_f64() * 1e3;
            queue.submit([list]);
            let image = gpu.read_back().expect("a frame was drawn");
            (made, start.elapsed().as_secs_f64() * 1e3, image)
        };
        frame(&mut d);
        let mut best = (f64::MAX, f64::MAX);
        for _ in 0..5 {
            let (made, drawn, _) = frame(&mut d);
            best = (best.0.min(made), best.1.min(drawn));
        }
        frame(&mut d).2.write_png(format!("{out}/{name}.png"), 1).expect("the picture is written");
        let triangles: usize = (d.commands().iter())
            .map(|command| match command.op {
                Op::Block { .. } => 12,
                Op::Solid { name, .. } => assets.mesh(name).map_or(0, |mesh| mesh.triangles().len()),
                _ => 0,
            })
            .sum();
        println!("{name:18} {:>8} {triangles:>10} {:>9.2} {:>9.1}", d.len(), best.0, best.1);
        let sum = &mut sums[if name.starts_with("gallery") { 0 } else if name.starts_with("pier") { 1 } else if name.starts_with("lodge") { 2 } else { 3 }];
        *sum = (sum.0 + 1, sum.1 + d.len(), sum.2 + triangles, sum.3 + best.0, sum.4 + best.1);
    }
    for (place, (count, commands, triangles, made, drawn)) in ["gallery", "pier", "lodge", "opera"].into_iter().zip(sums).filter(|(_, sum)| sum.0 > 0) {
        let n = count as f64;
        println!("{place:18} {:>8} {:>10} {:>9.2} {:>9.1}   the mean of {count}", commands / count, triangles / count, made / n, drawn / n);
    }
}
