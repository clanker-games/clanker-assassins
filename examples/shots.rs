//! Draws the cast as the window does, for pictures of it: `cargo run -q --release
//! --example shots` writes `out/shots/*.png`.

use assassins::figure::{Body as Fallen, Hold, Stance, pose};
use assassins::look::{Body, GUARDS, GUESTS, HEAVIES, Look, MARKS, Outfit, PLAYERS, Paint, STAFF, draw, held};
use assassins::place::M;
use assassins::World;
use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};

/// One of a picture: who, where in meters, and how they stand.
type One<'a> = (&'a Look, f32, f32, Stance);

fn studio(from: Vec3, to: Vec3, angle: f32) -> DrawList {
    let mut d = DrawList::new();
    let back = Color::hex(0x8a_a0_b4);
    d.clear(back);
    d.scene(Camera3::look(from * M, to * M).angle(angle).near(0.25))
        .light(vec3(0.75, 0.75, 0.95))
        .soft()
        .shadows(60.0)
        .tint(Color::rgba(255, 226, 190, 30), Color::rgba(40, 58, 110, 70))
        .haze(back, 60.0, 160.0)
        .sky(back, back);
    d.block(vec3(0.0, 0.0, -2.0), vec3(600.0, 600.0, 4.0), Color::hex(0x6a_78_70));
    d
}

fn people(d: &mut DrawList, all: &[One]) {
    for (k, (look, x, y, stance)) in all.iter().enumerate() {
        let quiet = matches!(look.body, Body::Wren | Body::Sable);
        draw(d, look, vec3(*x, *y, 0.0) * M, &pose(stance, 0.4 + k as f32), held(stance.hold, quiet), k as u32);
    }
}

/// One who lies where they fell, on their face, by the body's own fall.
fn fallen(d: &mut DrawList, look: &Look, x: f32, y: f32, heading: f32) {
    let at = vec3(x, y, 0.0);
    let floor = |_: Vec3, to: Vec3, thick: f32| (to.z < thick).then(|| (vec3(to.x, to.y, thick), vec3(0.0, 0.0, 1.0)));
    let mut body = Fallen::new(at, heading, 0);
    let stance = Stance { heading, down: true, ..Stance::STILL };
    for _ in 0..300 {
        body.step(&stance, at, None, &floor);
    }
    draw(d, look, at * M, &body.pose(&stance, at), None, 99);
}

/// The figure of blocks of the other games: a runner's, standing.
fn blocks(d: &mut DrawList, place: Vec3, turn: f32) {
    let skin = Color::hex(0xd9_a0_78);
    let (shirt, trousers, shoes) = (Color::hex(0xe8_6a_33), Color::hex(0x3a_42_58), Color::hex(0xe8_e4_dc));
    let facing = Turn3::about_z(turn);
    let mut block = |x: f32, y: f32, z: f32, size: Vec3, color: Color| {
        d.block(place * M + facing.apply(vec3(x, y, z)), size, color).orient(facing);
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
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    std::fs::create_dir_all("out/shots").expect("the folder is made");
    let mut save = |name: &str, d: DrawList, size: (u32, u32)| {
        let parts = split(&d).expect("the GPU draws it");
        let mut encoder = device.create_command_encoder(&Default::default());
        gpu.draw(&mut encoder, &parts, assets, size, size, 4);
        queue.submit([encoder.finish()]);
        let image = gpu.read_back().expect("a frame was drawn");
        image.write_png(format!("out/shots/{name}.png"), 1).expect("the picture is written");
    };
    let facing = |heading: f32| Stance { heading, ..Stance::STILL };

    // The two players beside the figure of the other games.
    let mut d = studio(vec3(4.2, 0.4, 1.5), vec3(0.0, 0.0, 0.9), 0.52);
    blocks(&mut d, vec3(0.0, -1.0, 0.0), 0.26);
    people(&mut d, &[
        (&PLAYERS[0], 0.0, 0.1, facing(0.12)),
        (&PLAYERS[1], 0.0, 1.1, Stance { hold: Hold::Pistol, ..facing(-0.05) }),
    ]);
    save("low_1_beside_the_old", d, (1600, 1100));

    // Everyone, by what they are, and under them one outfit after another and one in
    // all its colors.
    let row = |d: &mut DrawList, all: &[(Look, Hold)]| {
        let half = (all.len() as f32 - 1.0) / 2.0;
        let ones: Vec<One> = (all.iter().enumerate())
            .map(|(k, (look, hold))| {
                let y = (k as f32 - half) * -0.86;
                (look, 0.0, y, Stance { hold: *hold, ..facing(-y * 0.08) })
            })
            .collect();
        people(d, &ones);
    };
    let none = Hold::Nothing;
    let mut d = studio(vec3(9.6, 0.2, 1.9), vec3(0.0, 0.0, 0.92), 0.26);
    row(&mut d, &[
        (PLAYERS[0], none), (PLAYERS[1], none), (GUARDS[0], none), (GUARDS[1], Hold::Pistol), (HEAVIES[0], Hold::Rifle),
        (MARKS[0], none), (MARKS[1], none), (GUESTS[0], none), (GUESTS[4], none), (GUESTS[3], none), (STAFF[0], none),
    ]);
    save("low_2_everyone", d, (2200, 560));
    let mut d = studio(vec3(9.6, 0.2, 1.9), vec3(0.0, 0.0, 0.92), 0.26);
    let sable = |outfit, paint| (Look::new(Body::Sable, outfit, paint), none);
    let wren = |outfit, paint| (Look::new(Body::Wren, outfit, paint), none);
    row(&mut d, &[
        wren(Outfit::Suit, Paint::Charcoal), wren(Outfit::Knit, Paint::Charcoal), wren(Outfit::Coat, Paint::Charcoal), wren(Outfit::Hood, Paint::Charcoal),
        sable(Outfit::Knit, Paint::Teal), sable(Outfit::Suit, Paint::Teal), sable(Outfit::Coat, Paint::Teal), sable(Outfit::Hood, Paint::Teal),
        sable(Outfit::Dress, Paint::Teal),
    ]);
    save("low_4_outfits", d, (2200, 560));
    let mut d = studio(vec3(9.6, 0.2, 1.9), vec3(0.0, 0.0, 0.92), 0.26);
    let colors: Vec<(Look, Hold)> = Paint::ALL.iter().map(|(paint, ..)| wren(Outfit::Coat, *paint)).collect();
    row(&mut d, &colors);
    save("low_5_colors", d, (2200, 560));

    // At work.
    let mut d = studio(vec3(5.0, 3.0, 1.8), vec3(0.0, -0.4, 0.8), 0.5);
    people(&mut d, &[
        (&PLAYERS[0], 0.0, 1.6, Stance { crouch: 1.0, speed: 1.2, stride: 0.2, hold: Hold::Pistol, aim: 1.0, ..facing(0.4) }),
        (&PLAYERS[1], -0.4, 0.3, Stance { speed: 5.0, stride: 0.12, ..facing(0.3) }),
        (&HEAVIES[1], -0.4, -1.1, Stance { hold: Hold::Rifle, aim: 1.0, ..facing(0.35) }),
        (&MARKS[1], -0.8, -2.3, Stance { hands_up: 1.0, ..facing(0.5) }),
    ]);
    fallen(&mut d, &GUARDS[2], 1.0, -0.7, 0.6);
    save("low_3_at_work", d, (2000, 1100));
}
