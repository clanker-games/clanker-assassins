//! The training rooms: each can be gone through as its card says, alone and by two, each
//! has room for what it says, and the book opens them and keeps what was done.

mod pupil;

use assassins::training::{COUNT, COURSES};
use assassins::{Event, Phase, Tuning, World};
use engine::prelude::*;
use pupil::Pupil;

/// Longer than a room should take one who knows what to do.
const LONG: u32 = 60 * 150;

/// Goes through room `k`: what it came to, and what it wrote down on the way.
fn goes(k: usize, seats: &[usize], idle: Input) -> (World, Vec<String>) {
    let mut world = World::new(7, Tuning { room: k as u8 + 1, begin: true, ..Tuning::default() });
    let mut pupils: Vec<Pupil> = seats.iter().map(|seat| Pupil::new(*seat)).collect();
    let mut events = Vec::new();
    let mut log = Vec::new();
    let mut step = "";
    for tick in 0..LONG {
        let mut inputs = [Input::NONE, idle];
        for pupil in &mut pupils {
            inputs[pupil.seat] = pupil.input(&world);
        }
        events.clear();
        world.step_players(&inputs, &mut events);
        world.check_invariants().unwrap_or_else(|why| panic!("room {}: {why}", k + 1));
        if tick % 20 == 0 {
            let mut drawn = DrawList::new();
            world.draw(&mut drawn);
            drawn.check_scenes().expect("every moment can be drawn");
        }
        let run = world.training.as_ref().expect("the room is open");
        if run.told().0.name != step {
            step = run.told().0.name;
            log.push(format!("{tick}: {step}"));
        }
        if std::env::var("TRACE").is_ok() && tick % 60 == 0 {
            log.push(format!("{tick} {:?} {:?}", world.player(0).map(|p| p.pos), world.people.iter().map(|p| (p.pos, p.mind, p.wait, p.way.clone())).collect::<Vec<_>>()));
            log.push(format!("   {:?}", world.things));
        }
        if events.contains(&Event::Again) {
            let at = world.player(0).map(|player| player.pos);
            log.push(format!("{tick}: once more, {}, {at:?}", run.again.as_ref().map_or("", |again| &again.why)));
        }
        let often = log.iter().filter(|line| line.contains("once more")).count() > 2;
        if often || matches!(world.phase, Phase::Over { .. }) {
            break;
        }
    }
    let at = world.player(0).map(|player| (player.pos, player.heading, player.doing));
    log.push(format!("ends at {step}, {at:?}"));
    if std::env::var("ROOM").is_ok() {
        for person in &world.people {
            log.push(format!("{:?} {:?} {:?} wait {} way {} lured {} stoned {} sick {:?}", person.kind, person.pos, person.mind, person.wait, person.way.len(), person.lured, person.stoned, person.sick));
        }
        log.push(format!("{:?} {:?} {:?}", world.pings, world.things, world.traps));
    }
    (world, log)
}

fn all(seats: &[usize], idle: Input) {
    let only: Option<usize> = std::env::var("ROOM").ok().and_then(|room| room.parse().ok());
    let rooms: Vec<usize> = (0..COUNT).filter(|k| only.is_none_or(|only| only == k + 1)).collect();
    // Each room by itself, side by side.
    let failed: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = rooms.iter().map(|&k| scope.spawn(move || {
            let (world, log) = goes(k, seats, idle);
            let whole = world.learnt == 1 << k && matches!(world.phase, Phase::Over { why: None, .. });
            let clean = !log.iter().any(|line| line.contains("once more"));
            (!whole || !clean).then(|| format!("room {} {}:\n  {}", k + 1, COURSES[k].page.name, log.join("\n  ")))
        })).collect();
        runs.into_iter().filter_map(|run| run.join().expect("no room panics")).collect()
    });
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn one_alone_can_go_through_every_room() {
    all(&[0], Input::NONE);
}

#[test]
fn two_can_go_through_every_room() {
    all(&[0, 1], Input::NONE);
}
