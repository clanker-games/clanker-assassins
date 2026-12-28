//! The training rooms: each can be gone through as its card says, alone and by two, each
//! has room for what it says, and the book opens them and keeps what was done.

mod pupil;

use assassins::hud::{wrap, wrap_marks};
use assassins::place::{Ground, place};
use assassins::pages::PAGES;
use assassins::school::{LINES, NARROW, WIDE};
use assassins::training::{COUNT, COURSES};
use assassins::{Event, Phase, RELOAD, Tuning, USE, World};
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
    log.extend(world.people.iter().map(|person| format!("{:?} at {:?}, {:?}", person.kind, person.pos, person.mind)));
    (world, log)
}

fn all(seats: &[usize], idle: Input) {
    // Each room by itself, side by side.
    let failed: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..COUNT).map(|k| scope.spawn(move || {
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

/// A window with no second seat at all, as a match by oneself on the net has: a room for
/// two is not one to be stuck in.
#[test]
fn no_room_holds_one_who_is_all_alone() {
    for (k, course) in COURSES.iter().enumerate() {
        let mut world = begun(k);
        let mut pupil = Pupil::new(0);
        for _ in 0..60 * 20 {
            let input = if course.with { Input::NONE } else { pupil.input(&world) };
            world.step_players(&[input, Input::AWAY], &mut Vec::new());
            world.check_invariants().unwrap_or_else(|why| panic!("room {}: {why}", k + 1));
            if world.phase != Phase::On {
                break;
            }
        }
        if world.phase != Phase::On {
            continue;
        }
        for _ in 0..200 {
            world.step_players(&[Input { start: true, ..Input::NONE }, Input::AWAY], &mut Vec::new());
        }
        // Back at the list, or the room was done just then.
        assert!(world.phase != Phase::On, "room {}", k + 1);
    }
}

fn begun(k: usize) -> World {
    World::new(3, Tuning { room: k as u8 + 1, begin: true, ..Tuning::default() })
}

/// Holds `input` for a step, and lets go for one.
fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step_players(&[input, Input::AWAY], &mut events);
    world.step_players(&[Input::NONE, Input::AWAY], &mut events);
    events
}

const A: Input = Input { a: true, ..Input::NONE };
const DOWN: Input = Input { down: true, ..Input::NONE };
const UP: Input = Input { up: true, ..Input::NONE };

fn room(world: &World) -> Option<u8> {
    world.training.as_ref().map(|run| run.room)
}

#[test]
fn the_book_opens_the_list_and_closes_it() {
    let mut world = World::new(3, Tuning::default());
    press(&mut world, Input::NONE);
    assert_eq!((room(&world), world.page), (None, 0));
    press(&mut world, Input::NONE.holding(USE));
    assert_eq!(room(&world), Some(0));
    press(&mut world, DOWN);
    press(&mut world, DOWN);
    assert_eq!((room(&world), world.page().ground), (Some(2), Ground::Room(2)));
    press(&mut world, UP);
    press(&mut world, UP);
    press(&mut world, UP);
    assert_eq!(room(&world), Some(COUNT as u8 - 1), "the list goes round");
    press(&mut world, Input::NONE.holding(USE));
    assert_eq!((room(&world), world.page), (None, 0));
    assert_eq!(world.page().name, PAGES[0].name);
    press(&mut world, A);
    assert!(world.phase == Phase::On && world.training.is_none(), "and the contracts are as they were");
}

#[test]
fn the_list_opens_at_the_first_room_not_gone_through() {
    let mut world = World::new(3, Tuning::default());
    world.learnt = 0b1011;
    press(&mut world, Input::NONE.holding(USE));
    assert_eq!(room(&world), Some(2));
    world.learnt = (1 << COUNT) - 1;
    press(&mut world, Input::NONE.holding(USE));
    press(&mut world, Input::NONE.holding(USE));
    assert_eq!(room(&world), Some(0));
}

#[test]
fn a_room_leads_to_the_next_again_or_back() {
    let (done, _) = goes(0, &[0], Input::AWAY);
    assert!(matches!(done.phase, Phase::Over { why: None, pay: 0, .. }));
    let after = |input: Input| {
        let mut world = done.clone();
        for _ in 0..60 {
            world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
        }
        press(&mut world, input);
        (room(&world), world.phase == Phase::On, world.learnt)
    };
    assert_eq!(after(A), (Some(1), true, 1));
    assert_eq!(after(Input::NONE.holding(RELOAD)), (Some(0), true, 1));
    assert_eq!(after(Input::NONE.holding(USE)), (Some(0), false, 1));
    assert_eq!(done.best, World::new(1, Tuning::default()).best, "it is worth nothing");
    assert_eq!(done.stamps, World::new(1, Tuning::default()).stamps);
}

#[test]
fn what_was_gone_through_is_kept() {
    let (done, _) = goes(1, &[0], Input::AWAY);
    let save = done.save().expect("it can be saved at any time");
    let again = World::load(9, Tuning::default(), &save).expect("it loads");
    assert_eq!((again.learnt, again.training.is_none()), (0b10, true));
    assert!(World::saves(&Event::Learnt { room: 1 }));
}

#[test]
fn one_who_is_seen_begins_the_scene_once_more() {
    // Out of sight: they walk right up to him.
    let mut world = begun(3);
    let mut events = Vec::new();
    for _ in 0..60 * 12 {
        world.step_players(&[UP, Input::AWAY], &mut events);
    }
    assert!(events.contains(&Event::Again));
    let run = world.training.as_ref().expect("the room is open");
    assert!(world.phase == Phase::On && run.scene == 0, "no one is thrown out of a room");
    assert_eq!(world.learnt, 0);
}

#[test]
fn the_card_and_the_list_have_room_for_what_they_say() {
    let mut names = Vec::new();
    for course in &COURSES {
        let name = course.page.name;
        assert!(name.len() <= 18, "{name}");
        for text in wrap(course.teaches, NARROW) {
            assert!(text.len() <= NARROW, "{name}: {text}");
        }
        assert!(wrap(course.teaches, NARROW).len() <= 7, "{name}: {}", course.teaches);
        names.push(name);
        for scene in course.scenes {
            names.push(scene.lesson.name);
            assert!(scene.points.len() <= scene.lesson.steps.len(), "{name}");
            for step in scene.lesson.steps {
                names.push(step.name);
                let lines = wrap_marks(step.text, WIDE);
                assert!(lines.len() <= LINES, "{}: {} lines", step.name, lines.len());
            }
        }
    }
    let all = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), all, "no name twice");
}

#[test]
fn everyone_and_everything_in_a_room_stands_where_it_can() {
    for (k, course) in COURSES.iter().enumerate() {
        let place = place(Ground::Room(k as u8));
        let fits = |at: Vec2, what: &str| assert!(place.holds(at) && place.fits(at.at_height(place.floor(at.at_height(20.0))), 0.3), "{}: {what} at {at:?}", course.page.name);
        for role in course.page.roles {
            for stop in role.round {
                assert!(place.fits(stop.on(), 0.3) && (place.floor(stop.on()) - stop.z).abs() < 0.01, "{}: someone at {:?}", course.page.name, stop.on());
            }
        }
        for (scene, heading) in course.scenes.iter().filter_map(|scene| scene.at) {
            fits(scene, "the first");
            fits(scene + Vec2::from_angle(heading).perpendicular() * 1.1, "the second");
        }
        assert!(course.scenes[0].at.is_some(), "a room begins at a place of its own");
    }
}
