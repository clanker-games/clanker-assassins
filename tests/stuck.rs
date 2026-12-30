//! No training room is one to be stuck in: a button sets the step out again, and what can
//! no longer be done sets itself out again. The owner, on 2026-12-30: "i jumped down
//! before i was supposed to and am now stuck in a tutorial level".

use assassins::gear::Gear;
use assassins::letters::read;
use assassins::people::Mind;
use assassins::training::{COURSES, Run};
use assassins::{Event, FIRE, Phase, RELOAD, SEATS, Tuning, USE, World};
use engine::prelude::*;

const START: Input = Input { start: true, ..Input::NONE };

/// The room and the scene of it with a lesson of this name.
fn find(name: &str) -> (usize, usize) {
    let all = COURSES.iter().enumerate().flat_map(|(k, course)| course.scenes.iter().enumerate().map(move |(s, scene)| (k, s, scene.lesson.name)));
    all.into_iter().find(|(.., of)| *of == name).map(|(k, s, _)| (k, s)).unwrap_or_else(|| panic!("no scene {name}"))
}

/// A room as it is a moment after its scene `s` was set out.
fn at(k: usize, s: usize) -> World {
    let mut world = World::new(3, Tuning { room: k as u8 + 1, begin: true, ..Tuning::at_the_book() });
    let run = world.training.as_mut().expect("the room is open");
    (run.scene, run.laid) = (s as u8, false);
    steps(&mut world, Input::NONE, 60);
    assert_eq!(world.phase, Phase::On);
    world
}

fn scene(name: &str) -> World {
    let (k, s) = find(name);
    at(k, s)
}

fn steps(world: &mut World, input: Input, count: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..count {
        let mut inputs = [Input::NONE; SEATS];
        inputs[0] = input;
        world.step_players(&inputs, &mut events);
        world.check_invariants().expect("all is as it may be");
    }
    events
}

fn run(world: &World) -> &Run {
    world.training.as_ref().expect("a room is open")
}

/// Whether the scene says that something went wrong, within a second.
fn says_so(world: &mut World) -> bool {
    steps(world, Input::NONE, 60).contains(&Event::Again)
}

#[test]
fn one_who_drops_off_the_block_too_soon_is_put_back_on_it() {
    for name in ["climb_along", "climb_edge"] {
        let mut world = scene(name);
        let was = run(&world).scene;
        let player = world.players[0].as_mut().expect("someone plays");
        (player.pos, player.z, player.rise) = (vec2(8.0, 12.0), 0.0, 0.0);
        assert!(says_so(&mut world), "{name}");
        steps(&mut world, Input::NONE, 60 * 3);
        let player = world.player(0).expect("someone plays");
        assert!(player.z > 3.9 && player.is_standing() && (14.0..24.0).contains(&player.pos.y), "{name}: at {:?}, {}", player.pos, player.z);
        assert_eq!(run(&world).scene, was, "{name}: not a step further back");
    }
}

#[test]
fn a_press_of_start_sets_any_step_out_again() {
    let mut done = 0;
    for (k, course) in COURSES.iter().enumerate() {
        for s in 0..course.scenes.len() {
            let mut world = at(k, s);
            // A step aside, and without what they need.
            let player = world.players[0].as_mut().expect("someone plays");
            player.pos.x += 0.9;
            player.belt.iter_mut().for_each(|pouch| pouch.left = 0);
            let events = [steps(&mut world, START, 6), steps(&mut world, Input::NONE, 1)].concat();
            if run(&world).passed.is_some() || usize::from(run(&world).scene) > s {
                // An empty pouch, or no one who looks, is all that some ask for.
                done += 1;
                continue;
            }
            let run = run(&world);
            let name = course.scenes[s].lesson.name;
            assert!(events.contains(&Event::Restarted), "{name}");
            assert!(world.phase == Phase::On && run.laid && run.since < 3 && run.again.is_none(), "{name}: {run:?}");
            // Not a step further back, but for one that is no more than the end of the last.
            let from = if name == "sight_lost" { s - 1 } else { s };
            assert!(usize::from(run.scene) == from && world.learnt == 0, "{name}: {}", run.scene);
            let player = world.player(0).expect("someone plays");
            assert!(player.pos.distance(run.start(0).0) < 0.5, "{name}: at {:?}", player.pos);
            assert!(player.belt[1].is_ready(), "{name}");
        }
    }
    assert!(done < 6, "{done}");
}

#[test]
fn it_is_one_press_and_a_long_one_leaves() {
    // The press that opened the room is none.
    let mut world = World::new(3, Tuning::at_the_book());
    steps(&mut world, Input::NONE, 1);
    steps(&mut world, Input::NONE.holding(USE), 1);
    steps(&mut world, Input::NONE, 1);
    let mut events = steps(&mut world, START, 5);
    events.extend(steps(&mut world, Input::NONE, 30));
    assert!(world.phase == Phase::On && !events.contains(&Event::Restarted));
    // Held on for a while and let go of, it does nothing; to the end, it leaves.
    let mut events = steps(&mut world, START, 50);
    events.extend(steps(&mut world, Input::NONE, 2));
    assert!(world.phase == Phase::On && !events.contains(&Event::Restarted));
    let events = steps(&mut world, START, 90);
    assert!(matches!(world.phase, Phase::Book { .. }) && !events.contains(&Event::Restarted));
    // On a contract it is not there at all.
    let mut world = World::new(3, Tuning { begin: true, ..Tuning::at_the_book() });
    let mut events = steps(&mut world, START, 5);
    events.extend(steps(&mut world, Input::NONE, 5));
    assert!(world.phase == Phase::On && !events.contains(&Event::Restarted));
}

#[test]
fn the_second_of_two_may_press_it_as_well() {
    let mut world = at(0, 0);
    let mut events = Vec::new();
    for (input, count) in [(Input { look: (3, 0), ..Input::NONE }, 3), (START, 5), (Input::NONE, 2)] {
        for _ in 0..count {
            world.step_players(&[Input::NONE, input], &mut events);
        }
    }
    assert!(world.mate.is_none() && events.contains(&Event::Restarted));
}

#[test]
fn the_screen_says_so_and_louder_to_one_who_is_long_at_it() {
    let says = |world: &World, words: &str| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        read(&d, "hud").iter().any(|line| line.text.contains(words))
    };
    let mut world = scene("climb_along");
    assert!(says(&world, "restart this step") && !says(&world, "Stuck?"));
    world.training.as_mut().expect("a room is open").since = 60 * 60;
    steps(&mut world, Input::NONE, 1);
    assert!(says(&world, "Stuck?"));
}

#[test]
fn the_range_never_runs_out_of_rounds() {
    for name in ["range_fire", "range_heads", "range_swap", "range_take"] {
        let mut world = scene(name);
        // Into the floor.
        world.players[0].as_mut().expect("someone plays").tilt = -1.0;
        let mut shots = 0;
        for tick in 0..60 * 60 {
            let input = if tick % 20 < 10 { Input::NONE.holding(FIRE) } else { Input::NONE };
            shots += steps(&mut world, input, 1).iter().filter(|event| matches!(event, Event::Shot { .. })).count();
        }
        let player = world.player(0).expect("someone plays");
        assert!(player.arms.iter().all(|arm| arm.clip + arm.spare >= arm.gun().clip), "{name}: {:?} after {shots}", player.arms);
        assert!(shots > 60, "{name}: {shots}");
    }
    let mut world = scene("range_reload");
    world.players[0].as_mut().expect("someone plays").arms[0].spare = 0;
    steps(&mut world, Input::NONE, 1);
    let events = steps(&mut world, Input::NONE.holding(RELOAD), 200);
    assert!(events.contains(&Event::Passed));
}

/// Where someone has to stay on their feet, or only sleep, a death is not the end of it.
#[test]
fn one_who_is_out_of_it_too_soon_comes_back() {
    let whole = ["sight_noticed", "sight_kit", "gear_ringer", "gear_flash"];
    let alive = ["hands_sleep", "hands_shove", "rock_head"];
    for (name, dead) in whole.iter().flat_map(|name| [(name, true), (name, false)]).chain(alive.iter().map(|name| (name, true))) {
        let mut world = if *name == "gear_ringer" { scene("gear_belt") } else { scene(name) };
        if *name == "gear_ringer" {
            steps(&mut world, Input { a: true, ..Input::NONE }, 1);
            steps(&mut world, Input::NONE, 90);
            assert_eq!(run(&world).told().0.name, "gear_answered");
        }
        for person in &mut world.people {
            person.put_down(dead, vec2(8.0, 30.0));
        }
        assert!(says_so(&mut world), "{name}, dead {dead}");
        steps(&mut world, Input::NONE, 60 * 3);
        assert!(world.people.iter().any(|person| person.is_up()), "{name}");
    }
}

#[test]
fn gear_that_was_wasted_is_there_again() {
    for (name, gear) in [("gear_flash", Gear::Flash), ("gear_smoke", Gear::Smoke), ("loud_charge", Gear::Charge), ("drill_charge", Gear::Charge)] {
        let mut world = scene(name);
        let player = world.players[0].as_mut().expect("someone plays");
        assert_eq!(player.belt[1].gear, gear);
        (player.belt[1].left, player.pick) = (0, 0);
        steps(&mut world, Input::NONE, 2);
        let player = world.player(0).expect("someone plays");
        assert_eq!((player.belt[1].left, player.pick), (1, 1), "{name}");
    }
}

#[test]
fn a_charge_somewhere_else_is_not_one_at_the_door() {
    let mut world = scene("loud_charge");
    let press = |world: &mut World| {
        let events = [steps(world, Input::NONE.holding(assassins::GEAR), 2), steps(world, Input::NONE, 30)].concat();
        (run(world).told().0.name, events)
    };
    let (step, _) = press(&mut world);
    assert!(world.things.iter().any(|thing| thing.gear == Gear::Charge));
    assert_eq!(step, "loud_set");
}

#[test]
fn the_safe_waits_for_its_charge() {
    let mut world = scene("drill_charge");
    (world.drill.on, world.drill.jams, world.drill.turned) = (true, 1, 60 * 30);
    steps(&mut world, Input::NONE, 60 * 40);
    assert!(!world.drill.open && !world.drill.jammed && !world.drill.blown);
    // And no clock says that it will open.
    let mut d = DrawList::new();
    world.draw(&mut d);
    assert!(!read(&d, "hud").iter().any(|line| format!("{line:?}").contains("The safe opens")));
}

#[test]
fn a_bag_left_by_one_who_goes_home_can_be_picked_up() {
    let (k, _) = find("fire_bags");
    let mut world = at(k, find("fire_bags").1);
    // A friend, who has a bag and goes.
    for _ in 0..3 {
        world.step_players(&[Input::NONE, Input { look: (3, 0), ..Input::NONE }], &mut Vec::new());
    }
    assert!(world.mate.is_none());
    let bag = world.cases.iter().position(|case| matches!(case, assassins::Case::Floor { .. })).expect("a bag lies there");
    world.cases[bag] = assassins::Case::With { seat: 1 };
    let stood = world.player(1).expect("the friend").pos;
    world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
    let assassins::Case::Floor { at } = world.cases[bag] else { panic!("{:?}", world.cases) };
    assert!(at.ground().distance(stood) < 0.1, "{at:?}, not {stood:?}");
}

#[test]
fn who_has_no_friend_to_call_need_not() {
    let (k, s) = find("point_friend");
    let mut world = World::new(3, Tuning { room: k as u8 + 1, begin: true, ..Tuning::at_the_book() });
    let run = world.training.as_mut().expect("the room is open");
    (run.scene, run.laid) = (s as u8, false);
    let mut events = Vec::new();
    for _ in 0..120 {
        world.step_players(&[Input::NONE, Input::AWAY], &mut events);
    }
    assert!(world.player(1).is_none() && events.contains(&Event::Passed));
    assert!(!world.people.iter().any(|person| person.mind == Mind::Cower));
}

#[test]
fn a_friend_who_never_climbed_has_not_dropped_down() {
    let mut world = scene("climb_down");
    // A friend, in the place of the one made of code.
    for _ in 0..3 {
        world.step_players(&[Input::NONE, Input { look: (3, 0), ..Input::NONE }], &mut Vec::new());
    }
    let now = run(&world).scene;
    let friend = world.players[1].as_mut().expect("the friend");
    (friend.pos, friend.z) = (vec2(10.0, 42.0), 0.0);
    let player = world.players[0].as_mut().expect("someone plays");
    (player.pos, player.z) = (vec2(13.0, 21.0), 4.0);
    steps(&mut world, Input::NONE, 60);
    assert_eq!(run(&world).scene, now);
    let player = world.players[0].as_mut().expect("someone plays");
    (player.pos, player.z) = (vec2(13.0, 12.0), 0.0);
    steps(&mut world, Input::NONE, 120);
    assert!(run(&world).scene > now);
}

#[test]
fn the_guard_of_the_drill_goes_for_it() {
    // Where he halts is known by the very place he is sent to: `tests/gear.rs` has him there.
    let (k, s) = find("drill_guard");
    let mut world = World::new(3, Tuning { room: k as u8 + 1, begin: true, ..Tuning::at_the_book() });
    let run = world.training.as_mut().expect("the room is open");
    (run.scene, run.laid) = (s as u8, false);
    let mut sent = false;
    for _ in 0..60 {
        steps(&mut world, Input::NONE, 1);
        sent |= world.people.iter().any(|person| matches!(person.mind, Mind::Fight { seen, .. } if seen == world.drill_foot()));
    }
    assert!(sent);
}
