//! Height in the rules: what one gets up, over and down by, who may follow, what a fall
//! does, and the deaths that come from above and below.

use assassins::climbs::{Grasp, Grip};
use assassins::pages::PAGES;
use assassins::people::{Kind, Mind};
use assassins::place::{BODY, Ground, Place, Room, Stuff, place};
use assassins::player::Task;
use assassins::{CROUCH, Phase, SEATS, Tuning, USE, World};
use engine::prelude::*;

const NORTH: f32 = -std::f32::consts::FRAC_PI_2;
const SOUTH: f32 = std::f32::consts::FRAC_PI_2;
const PLACES: [Ground; 4] = [Ground::Halden, Ground::Pier, Ground::Lodge, Ground::Opera];
const CURTAIN: u8 = 9;

/// A page a moment after it is begun, with everyone but the name sent far off.
fn page(page: u8) -> World {
    let mut world = World::new(1, Tuning { page, begin: true, ..Tuning::at_the_book() });
    steps(&mut world, Input::NONE, 1);
    assert_eq!(world.phase, Phase::On);
    world
}

fn puts(world: &mut World, at: Vec3, heading: f32) {
    let player = world.players[0].as_mut().expect("someone plays");
    (player.pos, player.z, player.heading, player.facing, player.vel, player.rise) = (at.ground(), at.z, heading, heading, Vec2::ZERO, 0.0);
    (player.spent, player.health) = (false, 100.0);
}

fn steps(world: &mut World, input: Input, count: u32) {
    for _ in 0..count {
        let mut inputs = [Input::NONE; SEATS];
        inputs[0] = input;
        world.step_players(&inputs, &mut Vec::new());
        world.check_invariants().expect("all is as it may be");
    }
}

fn me(world: &World) -> &assassins::player::Player {
    world.player(0).expect("someone plays")
}

/// Puts the name where one of their stops is, for as long as the test takes, and says where.
fn stands(world: &mut World, stop: usize) -> Vec3 {
    let at = &world.page().roles[0].round[stop];
    let person = &mut world.people[0];
    (person.pos, person.z, person.heading, person.wait, person.stop) = (at.at, at.z, at.facing, 100_000, stop as u16);
    person.way.clear();
    at.on()
}

/// Everyone but the first so far away that they see nothing of it.
fn clears(world: &mut World, but: usize) {
    for (k, person) in world.people.iter_mut().enumerate().filter(|(k, _)| *k != but) {
        (person.pos, person.z, person.wait) = (vec2(2.0 + k as f32 * 0.8, 1.0), 0.0, 100_000);
        person.way.clear();
        (person.mind, person.hidden) = (Mind::Down { dead: false }, true);
    }
}

#[test]
fn every_line_in_every_place_leads_from_a_floor_to_a_floor() {
    for ground in PLACES {
        let place = place(ground);
        assert!(!place.lines.is_empty(), "{ground:?} has something to climb");
        for line in place.lines.iter().filter(|line| line.kind != Grasp::Ledge) {
            for (end, at) in [("foot", line.foot), ("head", line.head)] {
                let at = at.unwrap_or_else(|| panic!("{ground:?}: no {end} of {line:?}"));
                assert!((place.floor(at) - at.z).abs() < 0.02 && place.fits(at, BODY), "{ground:?}: {end} of {line:?}");
            }
        }
        // And all of a ledge can be gone along but for a corner here and there.
        for line in place.lines.iter().filter(|line| line.kind == Grasp::Ledge) {
            let count = (line.long() * 4.0) as u32;
            let free = (0..=count).filter(|&k| place.fits_as(line.feet(line.long() * k as f32 / count as f32), 0.16, 1.2)).count();
            assert!(free as f32 > count as f32 * 0.8, "{ground:?}: {free} of {count} of {line:?}");
        }
    }
}

/// Up by hand and down again, at each ladder and pipe there is.
#[test]
fn each_ladder_and_pipe_is_climbed_up_and_down() {
    for (number, ground) in [(0, Ground::Halden), (2, Ground::Pier), (5, Ground::Lodge), (CURTAIN, Ground::Opera)] {
        for (k, line) in place(ground).lines.iter().enumerate().filter(|(_, line)| line.stands()) {
            let mut world = page(number);
            clears(&mut world, usize::MAX);
            world.alarm = None;
            let (foot, head) = (line.foot.expect("a foot"), line.head.expect("a head"));
            puts(&mut world, foot, (line.out * -1.0).angle());
            let mut held = 0;
            while me(&world).z < head.z - 0.01 || me(&world).climb.is_some() || me(&world).grip.is_some() {
                let grips = me(&world).grip.is_some();
                steps(&mut world, if grips { Input { up: true, ..Input::NONE } } else { Input::NONE.holding(USE) }, 1);
                held += 1;
                assert!(held < 60 * 20, "{ground:?}: up {k} {line:?}, at {:?}", me(&world).at());
            }
            assert!(me(&world).pos.distance(head.ground()) < 0.8, "{ground:?}: {k}");
            // Down the same way, with a hand off the button in between.
            steps(&mut world, Input::NONE, 20);
            puts(&mut world, head, line.out.angle());
            held = 0;
            while me(&world).z > foot.z + 0.01 || me(&world).climb.is_some() || me(&world).grip.is_some() {
                let grips = me(&world).grip.is_some();
                steps(&mut world, if grips { Input { down: true, ..Input::NONE } } else { Input::NONE.holding(USE) }, 1);
                held += 1;
                assert!(held < 60 * 20, "{ground:?}: down {k} {line:?}, at {:?}", me(&world).at());
            }
            assert_eq!(me(&world).health, 100.0, "{ground:?}: {k}");
        }
    }
}

#[test]
fn whoever_guards_a_place_keeps_to_floors_and_stairs() {
    // The great roof, the scaffold and what stands in the yards are no one's round.
    let opera = place(Ground::Opera);
    let street = opera.part(vec3(42.0, 54.4, 0.0)).expect("the square");
    for page in &PAGES[usize::from(CURTAIN)..] {
        for role in page.roles.iter().chain([&page.extra]) {
            for stop in role.round {
                assert_eq!(opera.part(stop.on()), Some(street), "{}: {stop:?}", page.name);
            }
        }
    }
    assert_ne!(opera.part(vec3(36.0, 26.0, 12.0)), Some(street));
    assert_ne!(opera.part(vec3(71.0, 30.0, 4.0)), Some(street));
    // One who hunts a player on the great roof stays on his side of the ladder.
    let mut world = page(CURTAIN);
    puts(&mut world, vec3(42.0, 32.0, 12.0), SOUTH);
    let guard = world.people.iter().position(|person| person.kind == Kind::Guard).expect("a guard");
    world.people[guard].mind = Mind::Fight { seen: vec3(42.0, 32.0, 12.0), ago: 0 };
    for _ in 0..60 * 20 {
        steps(&mut world, Input::NONE, 1);
        assert!(world.people.iter().all(|person| person.z < 8.5), "no one gets up there");
    }
}

#[test]
fn feet_stop_at_an_edge_and_a_fall_hurts_by_how_deep_it_is() {
    // Walking off the great roof one stands at the edge of it.
    let mut world = page(CURTAIN);
    clears(&mut world, usize::MAX);
    puts(&mut world, vec3(30.0, 36.5, 12.0), SOUTH);
    steps(&mut world, Input { up: true, ..Input::NONE }, 240);
    assert_eq!(me(&world).z, 12.0);
    assert!(me(&world).pos.y > 37.6, "{:?}", me(&world).pos);
    let fall = |deep: f32| {
        let mut world = page(CURTAIN);
        clears(&mut world, usize::MAX);
        puts(&mut world, vec3(42.0, 56.0, deep), SOUTH);
        world.players[0].as_mut().expect("someone plays").rise = -0.01;
        steps(&mut world, Input::NONE, 150);
        (me(&world).z, me(&world).health)
    };
    assert_eq!(fall(3.0), (0.0, 100.0));
    let (four, six) = (fall(4.0).1, fall(6.0).1);
    assert!(four < 100.0 && four > 70.0 && six < four, "{four} and {six}");
}

/// What dies by height: pushed over a rail, pulled over it, and leapt on from a catwalk.
#[test]
fn the_name_dies_by_an_edge_from_behind_from_under_and_from_over_it() {
    let dies = |world: &mut World, wanted: fn(Task) -> bool, clue: &str| {
        steps(world, Input::NONE, 1);
        let task = world.task(0);
        assert!(task.is_some_and(wanted), "{clue}: {task:?}");
        let mut held = 0;
        while world.people[0].is_up() {
            steps(world, Input::NONE.holding(USE), 1);
            held += 1;
            assert!(held < 240, "{clue}");
        }
        steps(world, Input::NONE, 120);
        assert!(!world.people[0].is_up() && me(world).health > 0.0, "{clue}");
    };
    let mut world = page(CURTAIN);
    clears(&mut world, 0);
    let rail = stands(&mut world, 2);
    puts(&mut world, rail - vec3(0.0, 0.95, 0.0), SOUTH);
    dies(&mut world, |task| matches!(task, Task::Push { person: 0 }), "from behind");
    assert!(world.people[0].z < 0.5 && world.people[0].mishap, "{:?}", world.people[0].at());

    let mut world = page(CURTAIN);
    clears(&mut world, 0);
    puts(&mut world, vec3(rail.x - 1.6, 50.45, 4.0), SOUTH);
    // Over the rail before he comes, and along to under his feet.
    let mut held = 0;
    while me(&world).grip.is_none() {
        steps(&mut world, Input::NONE.holding(USE), 1);
        held += 1;
        assert!(held < 240, "{:?}", world.task(0));
    }
    steps(&mut world, Input::NONE, 2);
    stands(&mut world, 2);
    while !matches!(world.task(0), Some(Task::Pull { person: 0 })) {
        let right = me(&world).pos.x < rail.x;
        let faces_south = Vec2::from_angle(me(&world).heading).y > 0.0;
        steps(&mut world, Input { left: right == faces_south, right: right != faces_south, ..Input::NONE }, 1);
        held += 1;
        assert!(held < 900, "at {:?}: {:?} {:?}", me(&world).at(), world.people[0].at(), world.people[0].mind);
    }
    dies(&mut world, |task| matches!(task, Task::Pull { person: 0 }), "from under");
    assert!(world.people[0].z < 0.5 && world.people[0].mishap);

    let mut world = page(CURTAIN);
    clears(&mut world, 0);
    let stage = stands(&mut world, 0);
    puts(&mut world, vec3(stage.x, 18.9, 8.0), NORTH);
    dies(&mut world, |task| matches!(task, Task::Leap { person: 0 }), "from over");
    assert!(me(&world).z < 1.5);
}

/// At the lodge one hangs over the valley: no letting go there, and whoever leans on the
/// wall is gone.
#[test]
fn over_the_valley_one_holds_on_and_pulls_her_down() {
    let mut world = page(5);
    clears(&mut world, 0);
    let ledge = place(Ground::Lodge).lines.iter().position(|line| line.kind == Grasp::Ledge).expect("a ledge") as u8;
    let wall = PAGES[5].roles[0].round.iter().position(|stop| stop.at.y < 4.2).expect("she looks at the view");
    let she = PAGES[5].roles[0].round[wall].at;
    puts(&mut world, vec3(she.x + 0.5, 3.62, 0.0), NORTH);
    let mut held = 0;
    while me(&world).grip.is_none() {
        steps(&mut world, Input::NONE.holding(USE), 1);
        held += 1;
        assert!(held < 240, "{:?}", world.task(0));
    }
    assert_eq!(me(&world).grip.map(|grip| grip.line), Some(ledge));
    steps(&mut world, Input::NONE, 2);
    steps(&mut world, Input::NONE.holding(CROUCH), 1);
    steps(&mut world, Input::NONE, 30);
    assert!(me(&world).grip.is_some() && me(&world).z > -3.0, "they hold on");
    stands(&mut world, wall);
    steps(&mut world, Input::NONE, 1);
    assert!(matches!(world.task(0), Some(Task::Pull { person: 0 })), "{:?}: {:?} and {:?}", world.task(0), me(&world).at(), world.people[0].at());
    steps(&mut world, Input::NONE.holding(USE), 60);
    assert!(!world.people[0].is_up() && world.people[0].hidden && world.people[0].mishap);
    // And up again.
    steps(&mut world, Input::NONE, 5);
    steps(&mut world, Input::NONE.holding(USE), 60);
    steps(&mut world, Input::NONE, 60);
    assert!(me(&world).grip.is_none() && me(&world).z == 0.0 && me(&world).pos.y > 3.3, "{:?}", me(&world).at());
}

/// A window in a roof is a way in: forced without a sound, and then one is through it.
#[test]
fn through_the_window_in_the_roof() {
    for (number, ground, inside) in [(0, Ground::Halden, Room::Office), (3, Ground::Pier, Room::Shed), (6, Ground::Lodge, Room::LiftHouse)] {
        let place = place(ground);
        let flat = |place: &Place, k: usize| place.panes[k].1.z - place.panes[k].0.z < 0.2;
        let k = (0..place.panes.len()).find(|&k| flat(place, k)).expect("a window in the roof");
        let (low, high) = place.panes[k];
        assert!(place.solids.iter().any(|solid| solid.stuff == Stuff::Glass && solid.low == low));
        let mut world = page(number);
        clears(&mut world, usize::MAX);
        world.alarm = None;
        let middle = (low.ground() + high.ground()) * 0.5;
        puts(&mut world, vec3(low.x - 0.5, middle.y, high.z), 0.0);
        let mut held = 0;
        while me(&world).z > 0.05 {
            let rests = me(&world).climb.is_some() || me(&world).spent || !me(&world).is_standing();
            steps(&mut world, if rests { Input::NONE } else { Input::NONE.holding(USE) }, 1);
            held += 1;
            assert!(held < 900, "{ground:?}: {:?} at {:?}", world.task(0), me(&world).at());
        }
        assert_eq!(place.room(me(&world).at()), inside, "{ground:?}");
        assert!(me(&world).health > 60.0, "{ground:?}: {}", me(&world).health);
    }
}

#[test]
fn a_floor_between_them_hides_one_from_a_guard_and_dulls_a_noise() {
    let opera = place(Ground::Opera);
    let leaves = opera.leaves();
    // Under the bar in the lobby, and in the bar right over that.
    let (low, high) = (vec3(30.0, 45.0, 0.0), vec3(30.0, 45.0, 4.0));
    assert!(!opera.sees(low + vec3(0.0, 0.0, 1.6), high + vec3(0.0, 0.0, 1.0), &leaves));
    // And from the circle down on to the stage nothing is in the way.
    assert!(opera.sees(vec3(42.0, 31.8, 5.6), vec3(42.0, 18.0, 2.6), &leaves));
}

/// In at the opera's upper windows from the ledge that runs under them, and out again.
#[test]
fn along_a_ledge_and_in_at_a_window() {
    let opera = place(Ground::Opera);
    let mut ways = 0;
    for (k, pane) in opera.panes.iter().enumerate() {
        let middle = (pane.0 + pane.1).ground() * 0.5;
        let out = [vec2(0.7, 0.0), vec2(-0.7, 0.0), vec2(0.0, 0.7), vec2(0.0, -0.7)];
        let by = |grip: &Grip| opera.lines[usize::from(grip.line)].feet(grip.along).ground().distance(middle);
        let Some(grip) = out.iter().filter_map(|&aside| opera.perch(middle + aside, pane.0.z)).min_by(|a, b| by(a).total_cmp(&by(b))) else {
            continue;
        };
        let feet = opera.lines[usize::from(grip.line)].feet(grip.along);
        let into = middle + (middle - feet.ground()).normalized() * 0.7;
        if !opera.fits(vec3(into.x, into.y, 4.0), BODY) {
            println!("something stands at the window by {into:?} {k}");
            continue;
        }
        let mut world = page(11);
        clears(&mut world, usize::MAX);
        world.alarm = None;
        puts(&mut world, feet, (middle - feet.ground()).angle());
        world.players[0].as_mut().expect("someone plays").grip = Some(grip);
        let mut held = 0;
        while me(&world).grip.is_some() || me(&world).climb.is_some() {
            let rests = me(&world).climb.is_some() || me(&world).spent;
            steps(&mut world, if rests { Input::NONE } else { Input::NONE.holding(USE) }, 1);
            held += 1;
            assert!(held < 900, "window {k}: {:?} at {:?}", world.task(0), me(&world).at());
        }
        let on = me(&world).at();
        assert!((opera.floor(on) - on.z).abs() < 0.3 && opera.room(on).is_inside(), "window {k}: {on:?}");
        ways += 1;
    }
    println!("ways {ways}");
    assert!(ways >= 8, "{ways}");
}
