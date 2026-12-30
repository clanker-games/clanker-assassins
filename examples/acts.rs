//! Draws what people are seen to do, for an eye to check: `cargo run -q --release
//! --example acts -- OUT [NAME...]` writes sheets of a row an act, six moments of it from
//! the first to the last, and says which row is which. A name is an act's, `Pick`.
//! `acts -- OUT played [NAME...]` finds them in the training rooms and on the pages as they
//! are played instead: a row is the first time an act is seen there, as it goes on.

use assassins::acts::{Act, Legs};
use assassins::bot::{Style, play_out};
use assassins::figure::{Hold, Stance, pose};
use assassins::look::{GUARDS, PLAYERS, draw, draw_props, held};
use assassins::pages::PAGES;
use assassins::place::M;
use assassins::training::{COUNT, COURSES};
use assassins::{Phase, Tuning, World};
use engine::assets::Assets;
use engine::Image;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};

#[path = "../tests/pupil/mod.rs"]
mod pupil;

const ROWS: usize = 6;
const MOMENTS: usize = 6;
const SIZE: (u32, u32) = (1500, 1500);

/// The size of a moment of play, the steps into an act each is from, and the rows of a
/// sheet.
const TILE: (u32, u32) = (400, 300);
const MARKS: [u32; 4] = [5, 16, 34, 70];
const SEEN_ROWS: usize = 5;

/// The row that shows someone, and where it is seen from.
type From = Option<(usize, Vec3)>;

/// What has been seen of the acts in play: each with where it was and its pictures.
struct Seen<'a> {
    names: Vec<String>,
    rows: Vec<(Act, u32, Vec<Image>)>,
    /// What everyone was at in the last step, for how many steps, and which row shows it,
    /// from where.
    last: Vec<(Act, u32, From)>,
    picture: &'a mut dyn FnMut(&DrawList) -> Image,
}

/// How far a body has gone from where the rules have it, over the ground.
fn drift(body: &assassins::figure::Body, s: &Stance, at: Vec3) -> Vec3 {
    if s.down || s.act.reach().is_none() {
        return Vec3::ZERO;
    }
    (body.pose(s, at).joints[0].at * (1.0 / M)).ground().at_height(0.0)
}

impl Seen<'_> {
    fn look(&mut self, world: &World, by: u32) {
        let two = (0..2).filter_map(|seat| {
            let player = world.players[seat].as_ref().filter(|player| !player.lost)?;
            let s = world.stance_of(seat)?;
            Some((seat, s, player.at() + drift(&player.body, &s, player.at()), player.body.act(&s).0))
        });
        let all: Vec<_> = two.chain((0..world.people.len()).filter(|&k| !world.people[k].hidden).map(|k| {
            let (s, at) = world.person_seen(k);
            (k + 2, s, at + drift(&world.people[k].body, &s, at), world.people[k].body.act(&s).0)
        })).collect();
        for (k, s, at, act) in all {
            self.last.resize(self.last.len().max(k + 1), (Act::None, 0, None));
            let (was, since, row) = self.last[k];
            let (since, mut row) = if was == act { (since + 1, row) } else { (0, None) };
            let wanted = act != Act::None && (self.names.is_empty() || self.names.contains(&format!("{act:?}")));
            // One that was cut short is looked for again.
            let had = self.rows.iter().position(|row| row.0 == act);
            if wanted && since == 0 && had.is_none_or(|had| self.rows[had].2.len() < 2) {
                // From ahead and a side, wherever nothing is in between.
                let ground = world.ground();
                let sides = if act.reach().is_some() { [1.4f32, -1.4, 1.9, -1.9, 0.8, -0.8, 2.5, 3.1] } else { [0.8, -0.8, 1.4, -1.4, 0.2, 2.2, -2.2, 3.1] };
                let middle = at + vec3(0.0, 0.0, 1.1);
                let from = sides.into_iter().flat_map(|side| [3.0, 2.0].map(|far| (side, far))).find_map(|(side, far)| {
                    let from = middle + (Vec2::from_angle(s.heading + side) * far).at_height(0.7);
                    let clear = middle + (from - middle) * 1.15;
                    ground.sees(middle, clear, &world.leaves).then_some(from)
                });
                let number = had.unwrap_or(self.rows.len());
                row = Some((number, from.unwrap_or(middle + vec3(0.0, 0.0, 2.0) + (Vec2::from_angle(s.heading) * 0.8).at_height(0.0)) - at));
                match had {
                    Some(had) => {
                        self.rows[had] = (act, by, Vec::new());
                        for other in &mut self.last {
                            other.2 = other.2.filter(|(row, _)| *row != had);
                        }
                    }
                    None => self.rows.push((act, by, Vec::new())),
                }
            }
            if let Some((number, from)) = row.filter(|_| MARKS.contains(&since)) {
                let mut d = DrawList::new();
                assassins::view::draw_from(world, at + from, at + vec3(0.0, 0.0, 0.95), 0.75, &mut d);
                let image = (self.picture)(&d);
                self.rows[number].2.push(image);
            }
            self.last[k] = (act, since, row);
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("OUT, a folder");
    let mut names: Vec<String> = args.collect();
    std::fs::create_dir_all(&out).expect("the folder is made");
    let assets = Assets::of::<World>().expect("the assets load");
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    if names.first().is_some_and(|name| name == "played") {
        names.remove(0);
        let mut picture = |d: &DrawList| {
            let parts = split(d).expect("the GPU draws it");
            let mut encoder = device.create_command_encoder(&Default::default());
            gpu.draw(&mut encoder, &parts, assets, World::CANVAS_SIZE, TILE, 4);
            queue.submit([encoder.finish()]);
            gpu.read_back().expect("a frame was drawn")
        };
        let mut seen = Seen { names, rows: Vec::new(), last: Vec::new(), picture: &mut picture };
        for room in 1..=COUNT as u8 {
            let mut world = World::new(7, Tuning { room, ..Tuning::at_the_book() });
            world.open_page();
            let (mut pupil, mut events) = (pupil::Pupil::new(0), Vec::new());
            while !matches!(world.phase, Phase::Over { .. }) && world.tally.steps < 60 * 150 {
                let input = pupil.input(&world);
                world.step_players(&[input, Input::NONE], &mut events);
                seen.look(&world, 100 + u32::from(room));
            }
        }
        // And every scene of a room with no one to do anything about it.
        for (room, course) in COURSES.iter().enumerate() {
            for scene in 0..course.scenes.len() as u8 {
                let mut world = World::new(7, Tuning { room: room as u8 + 1, ..Tuning::at_the_book() });
                world.open_page();
                let run = world.training.as_mut().expect("the room is open");
                (run.scene, run.laid) = (scene, false);
                for _ in 0..60 * 12 {
                    world.step_players(&[Input::NONE, Input::NONE], &mut Vec::new());
                    seen.look(&world, 100 + room as u32 + 1);
                }
            }
        }
        for page in 0..PAGES.len() as u8 {
            for style in [Style::Asked, Style::Poison, Style::Lamp] {
                play_out(page, 1, [style; 2], 60 * 240, |world, _| seen.look(world, u32::from(page)));
            }
        }
        for (sheet, rows) in seen.rows.chunks(SEEN_ROWS).enumerate() {
            let (wide, high) = (TILE.0 as usize, TILE.1 as usize);
            let mut whole = Image::new((wide * MARKS.len()) as u32, (high * SEEN_ROWS) as u32, Color::hex(0));
            for (row, (act, by, tiles)) in rows.iter().enumerate() {
                println!("{sheet:02}.{row}: {act:?} ({by})");
                for (k, tile) in tiles.iter().enumerate() {
                    for (n, rgb) in tile.rgb().as_chunks::<3>().0.iter().enumerate() {
                        let (x, y) = (k * wide + n % wide, row * high + n / wide);
                        whole.set_pixel(x as u32, y as u32, Color::rgba(rgb[0], rgb[1], rgb[2], 255));
                    }
                }
            }
            whole.write_png(format!("{out}/played_{sheet:02}.png"), 1).expect("the picture is written");
        }
        let never: Vec<Act> = Act::ALL.into_iter().filter(|act| !seen.rows.iter().any(|row| row.0 == *act)).collect();
        println!("never seen: {never:?}");
        return;
    }
    let acts: Vec<Act> = Act::ALL.into_iter().filter(|act| names.is_empty() || names.contains(&format!("{act:?}"))).collect();
    for (sheet, acts) in acts.chunks(ROWS).enumerate() {
        let mut d = DrawList::new();
        let back = Color::hex(0x8a_a0_b4);
        d.clear(back);
        // Each row on a shelf of its own, seen from ahead and their right.
        let middle = (ROWS as f32 - 1.0) * -1.2;
        d.scene(Camera3::look(vec3(60.0, 0.0, middle + 7.0) * M, vec3(0.0, 0.0, middle + 0.95) * M).angle(0.24).near(8.0))
            .light(vec3(0.75, 0.55, 0.95))
            .tint(Color::rgba(255, 226, 190, 30), Color::rgba(40, 58, 110, 70));
        for (row, act) in acts.iter().enumerate() {
            let z = row as f32 * -2.4;
            d.block(vec3(0.0, 0.0, z - 0.02) * M, vec3(1.6, 14.4, 0.04) * M, Color::hex(0x6a_78_70));
            for k in 0..MOMENTS {
                let done = k as f32 / (MOMENTS - 1) as f32;
                let round = act.play().round;
                let heading = 0.85;
                let place = match act {
                    Act::Point => vec3(300.0, 60.0, 140.0),
                    Act::Shields => vec3(44.0, -10.0, 98.0),
                    Act::Vault => vec3(20.0 - 40.0 * done, 0.0, 55.0),
                    _ => vec3(28.0, 0.0, 180.0 - 170.0 * if matches!(act, Act::Lower) { 1.0 - done } else { done }),
                };
                let long = matches!(act, Act::ReloadLong | Act::LoadOne | Act::Bolt);
                let hold = if long { Hold::Rifle } else if matches!(act, Act::Reload | Act::Kneeling) { Hold::Pistol } else { Hold::Nothing };
                let aim = if matches!(act, Act::Kneeling | Act::Bolt) { 1.0 } else { 0.0 };
                let crouch = if matches!(act, Act::Kneeling | Act::CowerHead | Act::CowerEars | Act::CowerBegs) { 1.0 } else { 0.0 };
                let s = Stance { heading, act: *act, done, place, hold, aim, crouch, ..Stance::STILL };
                let clock = if round > 0.0 { done * round } else { 0.3 + k as f32 * 0.21 };
                let lift = if act.play().legs == Legs::Air { 0.1 } else { 0.0 };
                let at = vec3(0.0, 5.0 - k as f32 * 2.0, z + lift) * M;
                let pose = pose(&s, clock);
                let look = if (*act as u8) < Act::Behind as u8 { &PLAYERS[row % 2] } else { &GUARDS[row % 2] };
                draw(&mut d, look, at, &pose, held(hold, false), k as u32);
                let share = act.at(done, clock).key.at;
                draw_props(&mut d, *act, share, at, &pose, s.load, k as u32);
            }
        }
        let parts = split(&d).expect("the GPU draws it");
        let mut encoder = device.create_command_encoder(&Default::default());
        gpu.draw(&mut encoder, &parts, assets, SIZE, SIZE, 4);
        queue.submit([encoder.finish()]);
        gpu.read_back().expect("a frame was drawn").write_png(format!("{out}/{sheet:02}.png"), 1).expect("the picture is written");
        println!("{sheet:02}: {acts:?}");
    }
}
