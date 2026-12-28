//! The second place, and what every place has to be: rooms one can stand and walk in,
//! and at the pier the rail, the load on the crane, the ferry and the bags.

use assassins::gear::{Arm, Gear, Pouch};
use assassins::look::Outfit;
use assassins::pages::{PAGES, Way};
use assassins::people::{Kind, Mind, steps};
use assassins::pier::{BOAT, CRANE, GANGWAY, LOAD_AT, RAIL, SAFE};
use assassins::place::{Ground, Room, Stand, place};
use assassins::player::Task;
use assassins::traps::Lamp;
use assassins::{AIM, CROUCH, Case, DRAW, Event, FIRE, GEAR, Phase, RELOAD, RUN, SLOTS, SWAP, Tuning, USE, World};
use engine::prelude::*;

const FERRY: u8 = 2;
const FREIGHT: u8 = 3;
const SOUTH: f32 = std::f32::consts::FRAC_PI_2;
const NORTH: f32 = -SOUTH;

/// A page begun with the first of the two at `at` and the other where they came
/// in, and no one there but the mark.
fn alone(page: u8, at: Vec2, heading: f32) -> World {
    let mut world = World::new(3, Tuning { page, begin: true, ..Tuning::at_the_book() });
    // The second is there once a hand is on their side of it.
    world.step_players(&[Input::NONE, Input { look: (1, 0), ..Input::NONE }], &mut Vec::new());
    world.people.truncate(1);
    world.people[0].wait = u32::MAX;
    let player = world.players[0].as_mut().expect("one plays");
    (player.pos, player.heading, player.facing, player.tilt) = (at, heading, heading, 0.0);
    world
}

fn run(world: &mut World, inputs: [Input; 2], count: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..count {
        world.step_players(&inputs, &mut events);
        world.check_invariants().expect("all is as it may be");
    }
    events
}

#[test]
fn everyone_on_every_page_has_room_to_stand_and_ways_to_go() {
    for page in &PAGES {
        let ground = place(page.ground);
        let start = page.starts[0].0;
        let reach_up = |to: Vec3, who: &str| {
            assert!(ground.fits(to, 0.12), "{}: {who} stands in something at {to:?}", page.name);
            assert!((ground.floor(to) - to.z).abs() < 0.3, "{}: {who} stands on nothing at {to:?}", page.name);
            let way = ground.way_up(start.at_height(0.0), to, None, &[]);
            assert!(way.last().is_some_and(|end| end.far(to) < 0.6), "{}: no way to {who} at {to:?}", page.name);
        };
        let reach = |to: Vec2, who: &str| reach_up(to.at_height(0.0), who);
        for role in page.roles.iter().chain([&page.extra]) {
            for stop in role.round {
                reach_up(stop.on(), &format!("{:?} {}", role.kind, role.look));
            }
        }
        let exit = page.exit;
        let stands = |at: &Vec2| ground.fits(*at, 0.3) && ground.way(start, *at, None).last().is_some_and(|end| end.distance(*at) < 0.6);
        let spots = (0..64).map(|k| vec2(exit.x + exit.w * ((k % 8) as f32 + 0.5) / 8.0, exit.y + exit.h * ((k / 8) as f32 + 0.5) / 8.0));
        assert!(spots.filter(stands).count() >= 8, "{}: no room for two at the way out", page.name);
        reach(page.refuge, "where the mark runs");
        for stone in ground.spots.stones {
            reach(*stone, "stones");
        }
        reach(ground.spots.fuses + ground.spots.fuses_out * 0.65, "the fuse box");
        for come in ground.spots.come_in {
            reach(come, "those who come");
        }
        assert!(ground.holds(start));
    }
}

#[test]
fn a_fence_stops_who_walks_and_not_who_looks() {
    let ground = place(Ground::Pier);
    let (this, that) = (vec2(34.0, 34.8), vec2(38.0, 34.8));
    assert!(!ground.walks(this, that));
    assert!(ground.sees(this.at_height(1.6), that.at_height(1.6), &ground.leaves()));
}

#[test]
fn he_who_leans_on_the_rail_can_go_over_it_and_no_one_knows() {
    let mut world = alone(FERRY, RAIL - vec2(0.0, 0.9), SOUTH);
    let mark = &mut world.people[0];
    (mark.pos, mark.heading) = (RAIL, SOUTH);
    mark.stop = 0;
    mark.way.clear();
    assert_eq!(world.task(0), Some(Task::Push { person: 0 }));
    let events = run(&mut world, [Input::NONE.holding(USE), Input::NONE], 90);
    assert!(events.iter().any(|event| matches!(event, Event::Splash { .. })));
    assert!(world.people[0].is_dead() && world.people[0].hidden);
    assert!(world.tally.mark && world.tally.mishap && world.tally.found == 0);
}

#[test]
fn the_ferry_does_not_wait() {
    let mut world = alone(FERRY, vec2(9.0, 5.0), NORTH);
    world.people[0].pos = GANGWAY - vec2(0.0, 3.0);
    let sails = PAGES[FERRY as usize].sails.expect("it sails");
    run(&mut world, [Input::NONE; 2], 60);
    assert_eq!(world.phase, Phase::On);
    world.tally.steps = sails;
    run(&mut world, [Input::NONE; 2], 60 * 12);
    assert!(matches!(world.phase, Phase::Over { why: Some(_), .. }), "{:?}", world.phase);
}

#[test]
fn a_load_comes_down_on_a_loud_page_too_and_one_in_a_dockers_clothes_may_let_it() {
    let mut world = alone(FREIGHT, CRANE + vec2(0.0, -0.8), SOUTH);
    assert_eq!(world.task(0), Some(Task::Winch));
    run(&mut world, [Input::NONE.holding(USE), Input::NONE], 60);
    world.people[0].pos = LOAD_AT;
    run(&mut world, [Input::NONE; 2], 90);
    assert_eq!(world.traps.lamp, Lamp::Down);
    assert!(world.people[0].is_dead());

    // At the quiet page a suit has no business by the crane, and a docker has.
    let notice = |wears: Option<Outfit>| {
        let mut world = World::new(3, Tuning { page: FERRY, begin: true, ..Tuning::at_the_book() });
        world.people.retain(|person| person.kind == Kind::Guard && person.minds.is_none() || person.kind == Kind::Mark);
        world.people.truncate(2);
        world.people[0].pos = vec2(10.0, 32.0);
        let at = vec2(52.0, 31.0);
        for player in world.players.iter_mut().flatten() {
            (player.pos, player.wears) = (at, wears);
        }
        for _ in 0..90 {
            let guard = &mut world.people[1];
            (guard.pos, guard.heading, guard.wait) = (at + vec2(8.0, 0.0), std::f32::consts::PI, u32::MAX);
            guard.way.clear();
            world.step_players(&[Input::NONE; 2], &mut Vec::new());
        }
        world.people[1].notice[0]
    };
    assert!(notice(None) > 0.5, "{}", notice(None));
    assert_eq!(notice(Some(Outfit::Docker)), 0.0);
}

#[test]
fn a_bag_is_heavy_and_the_boat_takes_what_is_brought() {
    let mut world = alone(FREIGHT, SAFE + vec2(0.0, 0.8), NORTH);
    world.people[0].put_down(true, SAFE);
    world.tally.mark = true;
    world.drill.open = true;
    let walks = |world: &mut World| {
        let from = world.player(0).expect("one plays").pos;
        run(world, [Input { down: true, ..Input::NONE }, Input::NONE], 40);
        world.player(0).expect("one plays").pos.distance(from)
    };
    let light = walks(&mut world);
    for (player, side) in world.players.iter_mut().flatten().zip([-0.4, 0.4]) {
        (player.pos, player.heading) = (SAFE + vec2(side, 0.8), NORTH);
    }
    assert_eq!(world.task(0), Some(Task::Take));
    // Each takes one: a second does not go with the first.
    run(&mut world, [Input::NONE.holding(USE); 2], 200);
    assert!(world.carries(0).is_some() && world.carries(1).is_some(), "{:?} {:?}", world.cases, world.players);
    assert_eq!(world.cases.iter().filter(|case| **case == Case::InSafe).count(), 2);
    assert_ne!(world.task(0), Some(Task::Take));
    let laden = walks(&mut world);
    assert!(laden < light * 0.85, "{laden} of {light}");
    // In the boat, one is not enough; with two they may go.
    world.players[0].as_mut().expect("one plays").pos = BOAT.center();
    run(&mut world, [Input::NONE; 2], 30);
    assert!(world.carries(0).is_none() && world.cases.contains(&Case::Away) && !world.done());
    world.players[1].as_mut().expect("two play").pos = BOAT.center();
    run(&mut world, [Input::NONE; 2], 30);
    assert!(world.done() && world.phase == Phase::On, "two are left in the safe, so they are given time to think");
    run(&mut world, [Input::NONE; 2], steps(6.0));
    assert!(matches!(world.phase, Phase::Over { why: None, .. }), "{:?}", world.phase);
}

#[test]
fn a_rock_that_falls_in_the_sea_is_gone_and_is_heard() {
    let mut world = alone(FERRY, vec2(44.0, 35.0), SOUTH);
    let player = world.players[0].as_mut().expect("one plays");
    player.belt[0] = Pouch::full(Gear::Rock);
    (player.pick, player.tilt) = (0, 0.3);
    let mut events = run(&mut world, [Input::NONE.holding(GEAR), Input::NONE], 3);
    events.extend(run(&mut world, [Input::NONE; 2], 180));
    assert!(events.iter().any(|event| matches!(event, Event::Threw { .. })));
    assert!(events.iter().any(|event| matches!(event, Event::Splash { .. })) && world.things.is_empty(), "{events:?}");
}

/// The book turns through pages at two places, and what stands behind it turns too.
#[test]
fn the_book_shows_the_place_of_the_page_it_is_open_at() {
    let mut world = World::new(1, Tuning::at_the_book());
    for _ in 0..PAGES.len() + 1 {
        let ground = world.ground();
        assert_eq!((world.leaves.len(), world.panes.len()), (ground.leaves().len(), ground.panes.len()));
        world.check_invariants().expect("the book is well");
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.check_scenes().expect("it can be drawn");
        run(&mut world, [Input { right: true, ..Input::NONE }, Input::AWAY], 1);
        run(&mut world, [Input::NONE, Input::AWAY], 1);
    }
    assert_eq!(usize::from(world.page), 1);
}

/// He and all of them stay where they may: no guest strays behind a private door, and
/// no one walks into the sea.
#[test]
fn an_undisturbed_morning_goes_by_and_the_ferry_sails() {
    for seed in 1..=4 {
        let mut world = World::new(seed, Tuning { page: FERRY, begin: true, ..Tuning::at_the_book() });
        for player in world.players.iter_mut().flatten() {
            player.pos = vec2(3.0, 1.6);
            player.arms = vec![Arm::new(0)];
        }
        for _ in 0..60 * 460 {
            world.step_players(&[Input::NONE; 2], &mut Vec::new());
            for person in world.people.iter().filter(|person| person.is_up()) {
                let room = world.ground().room(person.pos);
                assert_ne!(room, Room::Sea, "seed {seed}: {:?} at {:?}", person.kind, person.pos);
                assert!(person.kind != Kind::Guest || room.is_public(), "seed {seed}: a guest at {:?}", person.pos);
                assert!(!matches!(person.mind, Mind::Fight { .. }), "seed {seed}");
            }
            if world.phase != Phase::On {
                break;
            }
        }
        assert!(matches!(world.phase, Phase::Over { why: Some(_), .. }) && world.tally.steps > steps(420.0));
        assert_eq!(world.page().way, Way::Quiet);
    }
}

#[test]
fn no_two_stand_in_one_another() {
    let mut world = alone(FERRY, vec2(12.0, 32.0), SOUTH);
    world.players[1].as_mut().expect("two play").pos = vec2(12.0, 32.0);
    run(&mut world, [Input::NONE; 2], 60);
    let [one, two] = [0, 1].map(|seat| world.player(seat).expect("two play").pos);
    assert!(one.distance(two) > 0.5, "{one:?} and {two:?}");
}

/// Hands that press anything, on every page and through the book between them.
#[test]
fn nothing_that_two_can_press_breaks_a_page() {
    let acts = [USE, FIRE, AIM, RUN, CROUCH, RELOAD, DRAW, SWAP, GEAR, SLOTS[2], SLOTS[3], SLOTS[4]];
    std::thread::scope(|scope| {
        for page in 0..PAGES.len() as u8 {
            scope.spawn(move || {
                for seed in 1..=24u64 {
                    let mut rng = Rng::new(seed * 77);
                    let mut world = World::new(seed, Tuning { page, begin: true, ..Tuning::at_the_book() });
                    let mut held = [Input::NONE; 2];
                    for step in 0..1500 {
                        for input in &mut held {
                            if rng.range_i32(0, 20) > 0 {
                                continue;
                            }
                            let mut one_in = |many: i32| rng.range_i32(0, many) == 0;
                            *input = Input { up: one_in(2), down: one_in(5), left: one_in(4), right: one_in(4), a: one_in(5), ..Input::NONE };
                            for act in acts {
                                if one_in(5) {
                                    *input = input.holding(act);
                                }
                            }
                            input.look = (rng.range_i32(-30, 31) as i16, rng.range_i32(-8, 9) as i16);
                        }
                        world.step_players(&held, &mut Vec::new());
                        if let Err(why) = world.check_invariants() {
                            panic!("page {page}, seed {seed}, step {step}: {why}");
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn who_is_left_of_two_hears_of_it_and_runs() {
    let begin = || {
        let mut world = World::new(3, Tuning { page: 4, begin: true, ..Tuning::at_the_book() });
        world.step_players(&[Input::NONE, Input { look: (1, 0), ..Input::NONE }], &mut Vec::new());
        world.people.truncate(2);
        for person in &mut world.people {
            person.wait = u32::MAX;
            person.way.clear();
        }
        // One stands behind her, and the other behind him.
        for (seat, at) in [(0, vec2(11.4, 21.6)), (1, vec2(46.0, 27.4))] {
            let mark = &mut world.people[seat];
            (mark.pos, mark.heading, mark.stop) = (at, NORTH, 1);
            let player = world.players[seat].as_mut().expect("two play");
            (player.pos, player.heading) = (at + vec2(0.0, 0.95), NORTH);
        }
        assert_eq!((world.mark_name(0), world.mark_name(1)), ("Ilse Marr", "Anton Marr"));
        world
    };
    // Both at once, and no one hears of anything.
    let mut world = begin();
    run(&mut world, [Input::NONE.holding(USE); 2], 90);
    assert!(world.done() && world.marks_left().count() == 0, "{:?}", world.people);
    // Only her: he does not know at once, and then he does.
    let mut world = begin();
    run(&mut world, [Input::NONE.holding(USE), Input::NONE], 90);
    assert!(!world.done() && world.hears.is_some_and(|left| left > steps(17.0)));
    let runs = |world: &World| matches!(world.people[1].mind, Mind::Flee { .. });
    assert!(!runs(&world));
    world.players[1].as_mut().expect("two play").pos = vec2(20.0, 40.0);
    run(&mut world, [Input::NONE; 2], steps(20.0));
    assert!(runs(&world) || world.people[1].mind == Mind::Gone);
    run(&mut world, [Input::NONE; 2], steps(30.0));
    assert!(matches!(world.phase, Phase::Over { why: Some(_), .. }));
}

/// The one page whose name has to live.
#[test]
fn who_is_wanted_alive_is_put_out_and_brought_to_the_car() {
    const PASSAGE: u8 = 7;
    let mut world = alone(PASSAGE, RAIL - vec2(0.0, 1.0), SOUTH);
    (world.people[0].pos, world.people[0].heading) = (RAIL, SOUTH);
    // Not over the edge, which would be the end of her.
    assert_eq!(world.task(0), Some(Task::Subdue { person: 0 }));
    let hold = [Input::NONE.holding(USE), Input::NONE];
    run(&mut world, hold, Task::Subdue { person: 0 }.takes() + 4);
    assert!(world.people[0].sleeps() && !world.tally.mark);
    run(&mut world, [Input::NONE; 2], 60);
    assert_eq!(world.task(0), Some(Task::Grab { person: 0 }), "and no one is asked to finish it");
    run(&mut world, hold, Task::Grab { person: 0 }.takes() + 4);
    run(&mut world, [Input::NONE; 2], 2);
    assert_eq!(world.players[0].as_ref().and_then(|player| player.dragging), Some(0));
    // No bin takes her.
    world.players[0].as_mut().expect("one plays").pos = world.ground().spots.bins[1].at + vec2(0.9, 0.0);
    assert_eq!(world.task(0), Some(Task::Drop));
    let car = world.page().exit.center();
    for player in world.players.iter_mut().flatten() {
        player.pos = car;
    }
    world.people[0].pos = car + vec2(1.0, 0.0);
    let events = run(&mut world, [Input::NONE; 2], 2);
    assert!(events.iter().any(|event| matches!(event, Event::BagAway { .. })));
    assert!(world.tally.mark && world.people[0].hidden);
    run(&mut world, [Input::NONE; 2], steps(2.0));
    assert!(matches!(world.phase, Phase::Over { why: None, .. }), "{:?}", world.phase);

    let mut world = alone(PASSAGE, vec2(9.0, 5.0), SOUTH);
    world.people[0].put_down(true, vec2(9.0, 5.0));
    run(&mut world, [Input::NONE; 2], 1);
    assert!(matches!(world.phase, Phase::Over { why: Some(_), .. }), "{:?}", world.phase);
}

/// Hands go through no wall, and what is dragged neither.
#[test]
fn nothing_is_done_or_dragged_through_a_wall() {
    const PASSAGE: u8 = 7;
    // Across the west wall of the terminal, where there is no window.
    let (out, within) = (vec2(3.4, 20.8), vec2(4.6, 20.8));
    let mut world = alone(PASSAGE, out, 0.0);
    (world.people[0].pos, world.people[0].heading) = (within, 0.0);
    assert_ne!(world.task(0), Some(Task::Subdue { person: 0 }));
    world.people[0].put_down(false, within);
    run(&mut world, [Input::NONE; 2], 60);
    assert_ne!(world.task(0), Some(Task::Grab { person: 0 }));
    // Dragged from within, and the one who drags is suddenly out.
    let player = world.players[0].as_mut().expect("one plays");
    (player.pos, player.heading) = (vec2(5.6, 20.8), std::f32::consts::PI);
    run(&mut world, [Input::NONE.holding(USE), Input::NONE], Task::Grab { person: 0 }.takes() + 4);
    run(&mut world, [Input::NONE; 2], 2);
    let player = world.players[0].as_mut().expect("one plays");
    assert_eq!(player.dragging, Some(0));
    player.pos = vec2(2.6, 20.8);
    player.heading = 0.0;
    run(&mut world, [Input { down: true, ..Input::NONE }, Input::NONE], 90);
    assert!(world.people[0].pos.x > 4.0, "{:?}", world.people[0].pos);
    assert_eq!(world.players[0].as_ref().and_then(|player| player.dragging), None);
}

/// Whoever is wanted alive and has seen what they are there for runs, and is caught.
#[test]
fn who_is_wanted_alive_is_caught_as_they_run() {
    let mut world = alone(7, vec2(9.0, 31.0), 0.0);
    world.people[0].pos = vec2(10.0, 31.0);
    world.people[0].mind = Mind::Flee { to: GANGWAY.at_height(0.0) };
    run(&mut world, [Input::NONE.holding(USE), Input::NONE], 3);
    assert_eq!(world.people[0].mind, Mind::Held { by: 0 });
}
