//! The third place: the wall over the valley, the guns on the ridge over which no one
//! hears a thing, and a helicopter that has to come.

use assassins::letters::read;
use assassins::fires::BURNS;
use assassins::gear::{Arm, PISTOL, RIFLE};
use assassins::lodge::{CAR, LEDGE, PAD, PAPERS};
use assassins::pages::{Odds, PAGES, ROLLS, Way};
use assassins::people::{Kind, Mind, Person, Role, steps};
use assassins::pings::{Ping, STAYS};
use assassins::player::{BLEED, Task};
use assassins::{AIM, Case, DRAW, Event, FIRE, POINT, Phase, SWAP, Tuning, USE, World};
use engine::prelude::*;

const PARTY: u8 = 5;
const STORM: u8 = 6;
const NORTH: f32 = -std::f32::consts::FRAC_PI_2;

fn begin(page: u8, at: Vec2, heading: f32) -> World {
    let mut world = World::new(3, Tuning { page, begin: true, ..Tuning::at_the_book() });
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    let player = world.players[0].as_mut().expect("one plays");
    (player.pos, player.heading, player.facing, player.tilt) = (at, heading, heading, 0.0);
    world
}

fn run(world: &mut World, input: Input, count: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..count {
        world.step_players(&[input, Input::AWAY], &mut events);
        world.check_invariants().expect("all is as it may be");
    }
    events
}

#[test]
fn over_the_wall_there_is_no_splash_and_no_body() {
    let mut world = begin(PARTY, LEDGE + vec2(0.0, 0.9), NORTH);
    world.people.truncate(1);
    let mark = &mut world.people[0];
    (mark.pos, mark.heading, mark.wait, mark.stop) = (LEDGE, NORTH, u32::MAX, 2);
    mark.way.clear();
    assert_eq!(world.task(0), Some(Task::Push { person: 0 }));
    let events = run(&mut world, Input::NONE.holding(USE), 90);
    assert!(events.iter().any(|event| matches!(event, Event::Fell { .. })));
    assert!(!events.iter().any(|event| matches!(event, Event::Splash { .. })));
    assert!(world.tally.mark && world.tally.mishap && world.people[0].hidden);
}

#[test]
fn while_the_snow_rolls_no_one_hears_a_shot() {
    // A guard in the pines with his back to a player who fires a loud gun at a tree.
    let hears = |since: u32| {
        let mut world = begin(PARTY, vec2(5.0, 27.0), NORTH);
        let guard = world.people.iter().find(|person| person.kind == Kind::Guard && person.minds.is_none()).expect("a guard").clone();
        world.people = vec![world.people[0].clone(), guard];
        world.people[0].pos = vec2(28.0, 40.0);
        world.people[0].wait = u32::MAX;
        let guard = &mut world.people[1];
        (guard.pos, guard.heading, guard.wait) = (vec2(5.4, 11.0), NORTH, u32::MAX);
        guard.way.clear();
        let player = world.players[0].as_mut().expect("one plays");
        player.arms = vec![assassins::gear::Arm::new(assassins::gear::RIFLE)];
        player.drawn = true;
        // The other way, so that he is not hit.
        player.heading = -NORTH;
        world.tally.steps = since;
        run(&mut world, Input::NONE.holding(AIM).holding(FIRE), 3);
        assert!(world.players[0].as_ref().is_some_and(|player| player.arms[0].clip < 30));
        world.people[1].mind != Mind::Calm
    };
    let every = assassins::lodge::SPOTS.guns.expect("they go");
    assert!(hears(steps(20.0)), "a shot is heard");
    assert!(!hears(every + 4), "and not under the roll of it");
    assert!(hears(every + ROLLS + 1), "which soon is past");
}

#[test]
fn the_pad_is_held_until_the_helicopter_is_down() {
    let mut world = begin(STORM, PAD.center(), NORTH);
    world.people.clear();
    let mut mark = World::new(3, Tuning { page: STORM, begin: true, ..Tuning::at_the_book() }).people[0].clone();
    mark.mind = Mind::Down { dead: true };
    world.people.push(mark);
    (world.tally.mark, world.drill.on, world.drill.open) = (true, true, true);
    world.cases = vec![Case::With { seat: 0 }];
    let ride = PAGES[STORM as usize].ride.expect("it has to come");
    let events = run(&mut world, Input::NONE, ride - 10);
    assert_eq!(world.phase, Phase::On, "not before it is there");
    assert_eq!(events.iter().filter(|event| matches!(event, Event::Rotor)).count(), 1);
    run(&mut world, Input::NONE, steps(4.0));
    assert!(matches!(world.phase, Phase::Over { why: None, .. }), "{:?}", world.phase);
}

const FIRE_PAGE: u8 = 8;

/// The page of the boxes with one who plays by the box `k`, and the name dead already.
fn by_box(k: usize) -> World {
    let papers = &PAPERS[k];
    let mut world = begin(FIRE_PAGE, papers.by, (papers.at.ground() - papers.by).angle());
    let mut mark = world.people[0].clone();
    mark.mind = Mind::Down { dead: true };
    world.people = vec![mark];
    world.tally.mark = true;
    world
}

/// One of those who come, who stands at `at`.
fn heavy(at: Vec2) -> Person {
    let role = Role { kind: Kind::Heavy, look: 0, round: PAGES[FIRE_PAGE as usize].roles[0].round, from: 0, minds: None };
    let mut heavy = Person::new(&role, u8::MAX);
    heavy.pos = at;
    heavy.mind = Mind::Fight { seen: at.at_height(0.0), ago: 400 };
    heavy
}

#[test]
fn a_box_burns_to_ash_and_three_of_the_four_will_do() {
    for (k, papers) in PAPERS.iter().enumerate() {
        let mut world = by_box(k);
        assert_eq!(world.task(0), Some(Task::Light { fire: k as u8 }), "{}", papers.name);
        run(&mut world, Input::NONE.holding(USE), Task::Light { fire: 0 }.takes() + 2);
        assert!(world.fires[k].lit && world.task(0) != Some(Task::Light { fire: k as u8 }));
        // Its smoke rings the bell.
        world.jam = u32::MAX;
        let events = run(&mut world, Input::NONE, BURNS);
        assert!(events.contains(&Event::Alarm));
        assert_eq!(events.iter().filter(|event| matches!(event, Event::Ash { .. })).count(), 1);
        assert!(world.fires[k].is_ash() && world.tally.loot == 1 && !world.done());
        for other in (0..PAPERS.len()).filter(|&other| other != k).take(2) {
            (world.fires[other].lit, world.fires[other].burnt) = (true, BURNS - 1);
        }
        run(&mut world, Input::NONE, 1);
        assert!(world.done() && world.tally.loot == 3);
        world.players[0].as_mut().expect("one plays").pos = CAR.center() + vec2(3.6, 0.0);
        run(&mut world, Input::NONE, steps(3.0));
        assert!(matches!(world.phase, Phase::Over { why: None, .. }), "{:?}", world.phase);
    }
}

#[test]
fn who_comes_stamps_a_fire_out_and_what_has_burnt_stays_burnt() {
    let mut world = by_box(1);
    world.players[0].as_mut().expect("one plays").pos = vec2(5.0, 40.0);
    (world.fires[1].lit, world.fires[1].burnt, world.jam, world.alarm) = (true, 500, u32::MAX, Some(0));
    world.people.push(heavy(PAPERS[1].by));
    let events = run(&mut world, Input::NONE, 120);
    assert!(events.iter().any(|event| matches!(event, Event::FireOut { .. })), "{:?}", world.fires);
    assert!(!world.fires[1].lit && world.fires[1].burnt > 500 && !world.fires[1].is_ash());
}

#[test]
fn a_charge_beside_a_box_lights_it() {
    let mut world = by_box(2);
    let at = PAPERS[2].at;
    let (mut noises, mut events) = (Vec::new(), Vec::new());
    world.players[0].as_mut().expect("one plays").pos = vec2(5.0, 40.0);
    world.blast(at + vec3(0.8, 0.0, 0.0), 0, &mut noises, &mut events);
    assert!(world.fires[2].lit && world.fires[2].burnt > steps(5.0));
    assert_eq!(world.fires.iter().filter(|fire| fire.lit).count(), 1);
    // More of it is gone than takes to ring the bell, and it rings all the same.
    world.jam = u32::MAX;
    assert!(run(&mut world, Input::NONE, 2).contains(&Event::Alarm));
}

#[test]
fn who_comes_along_lights_the_box_they_are_shown() {
    let mut world = World::new(3, Tuning { page: FIRE_PAGE, begin: true, ..Tuning::at_the_book() });
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    world.people.truncate(1);
    world.people[0].mind = Mind::Down { dead: true };
    world.tally.mark = true;
    let at = PAPERS[3].at;
    world.pings[0] = Some(Ping { at, person: None, friend: false, left: STAYS - 1 });
    for _ in 0..60 * 40 {
        world.step_players(&[Input::NONE; 2], &mut Vec::new());
        if world.fires[3].lit {
            return;
        }
    }
    panic!("{:?} {:?}", world.fires, world.mate);
}

/// Down is not out: after a moment one is on one's knees with the sidearm.
#[test]
fn who_is_down_still_crawls_and_shoots() {
    let begin_down = |arms: Vec<Arm>| {
        let mut world = by_box(0);
        world.fires.clear();
        world.step_players(&[Input::NONE, Input { look: (1, 0), ..Input::NONE }], &mut Vec::new());
        // The other is far off, and stays.
        world.players[1].as_mut().expect("two play").pos = vec2(28.0, 40.0);
        let player = world.players[0].as_mut().expect("one plays");
        (player.pos, player.heading, player.facing) = (vec2(16.0, 36.0), 0.0, 0.0);
        (player.arms, player.arm, player.drawn) = (arms, 0, true);
        (player.health, player.down, player.hurt) = (0.0, Some(BLEED), 0);
        world.people.push(heavy(vec2(24.0, 36.0)));
        world.people[1].wait = u32::MAX;
        world
    };
    let step = |world: &mut World, input: Input, count: u32| {
        let mut events = Vec::new();
        for _ in 0..count {
            world.step_players(&[input, Input::NONE], &mut events);
            world.check_invariants().expect("all is as it may be");
        }
        events
    };
    let shots = |events: &[Event]| events.iter().filter(|event| matches!(event, Event::Shot { by: Some(0), .. })).count();
    let mut world = begin_down(vec![Arm::new(RIFLE), Arm::new(PISTOL)]);
    assert_eq!(shots(&step(&mut world, Input::NONE.holding(FIRE), 40)), 0, "flat at first");
    step(&mut world, Input::NONE, 100);
    let player = world.player(0).expect("one plays");
    assert!(player.fights_on() && !player.is_up() && usize::from(player.arm) == 1);
    // The rifle stays where it is.
    step(&mut world, Input::NONE.holding(SWAP), 2);
    step(&mut world, Input::NONE.holding(DRAW), 2);
    assert!(world.player(0).is_some_and(|player| player.fights_on() && player.arm == 1));
    assert_eq!(world.task(0), None, "no hand free for anything else");
    let from = world.player(0).expect("one plays").pos;
    step(&mut world, Input { up: true, ..Input::NONE }, 60);
    let far = world.player(0).expect("one plays").pos.distance(from);
    assert!((0.4..0.9).contains(&far), "{far}");
    assert_eq!(shots(&step(&mut world, Input::NONE.holding(FIRE), 2)), 1);
    // Back on their feet, and then out of it for good.
    let at = world.player(0).expect("one plays").pos;
    let friend = world.players[1].as_mut().expect("two play");
    (friend.pos, friend.heading) = (at - vec2(1.0, 0.0), 0.0);
    for _ in 0..(Task::Revive { seat: 0 }).takes() + 40 {
        // Seen to, one keeps still.
        world.step_players(&[Input { up: true, ..Input::NONE }, Input::NONE.holding(USE)], &mut Vec::new());
    }
    step(&mut world, Input::NONE, 30);
    assert!(world.player(0).is_some_and(|player| player.is_up() && player.fall == 0.0 && !player.crouched));
    world.players[0].as_mut().expect("one plays").down = Some(1);
    step(&mut world, Input::NONE, 4);
    assert!(world.player(0).is_some_and(|player| player.lost && player.fall == 1.0 && !player.fights_on()));

    // With a long gun alone there is nothing to do but wait.
    let mut world = begin_down(vec![Arm::new(RIFLE)]);
    step(&mut world, Input::NONE, 150);
    assert_eq!(shots(&step(&mut world, Input::NONE.holding(FIRE), 10)), 0);
    assert_eq!(world.player(0).map(|player| player.fall), Some(1.0));
}

/// Someone down near a fire is no reason to leave it alone.
#[test]
fn who_comes_is_not_held_up_by_one_who_is_down() {
    let mut world = by_box(0);
    (world.fires[0].lit, world.fires[0].burnt, world.jam, world.alarm) = (true, 1, u32::MAX, Some(0));
    let player = world.players[0].as_mut().expect("one plays");
    player.arms = vec![Arm::new(RIFLE)];
    (player.pos, player.down, player.health, player.hurt) = (vec2(17.4, 28.4), Some(BLEED), 0.0, 0);
    for (x, y) in [(26.0, 28.0), (25.0, 27.0)] {
        let mut heavy = heavy(vec2(x, y));
        heavy.mind = Mind::Fight { seen: vec2(17.4, 28.4).at_height(0.0), ago: 400 };
        world.people.push(heavy);
    }
    world.step_players(&[Input::NONE, Input { look: (1, 0), ..Input::NONE }], &mut Vec::new());
    world.players[1].as_mut().expect("two play").pos = vec2(5.0, 6.0);
    let mut events = Vec::new();
    for _ in 0..steps(15.0) {
        world.step_players(&[Input::NONE; 2], &mut events);
    }
    assert!(events.iter().any(|event| matches!(event, Event::FireOut { .. })), "{:?}", world.fires);
}

/// Wherever a charge is set at a box, no one of the house is near enough to be hurt.
#[test]
fn a_charge_at_a_box_harms_no_one_who_works_there() {
    let page = &PAGES[FIRE_PAGE as usize];
    for clerk in page.roles.iter().filter(|role| role.kind == Kind::Clerk) {
        for papers in &PAPERS {
            let far = clerk.round[0].at.distance(papers.at.ground());
            assert!(far > 7.0, "{} is {far} from one", papers.name);
        }
    }
    // And one that goes off outside the house burns nothing inside.
    let mut world = by_box(3);
    world.blast(vec3(40.9, 32.3, 0.6), 0, &mut Vec::new(), &mut Vec::new());
    assert!(!world.fires[3].lit);
}

/// Sable lights no box while the house is calm, and the one that is pointed at from
/// across the room.
#[test]
fn a_box_is_pointed_at_from_afar_and_not_lit_unasked() {
    let mut world = World::new(3, Tuning { page: FIRE_PAGE, begin: true, ..Tuning::at_the_book() });
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    world.people.truncate(1);
    world.people[0].mind = Mind::Down { dead: true };
    world.tally.mark = true;
    let from = vec2(20.6, 28.4);
    for player in world.players.iter_mut().flatten() {
        player.pos = from;
    }
    for _ in 0..steps(12.0) {
        world.step_players(&[Input::NONE; 2], &mut Vec::new());
    }
    assert!(world.fires.iter().all(|fire| !fire.lit && fire.burnt == 0));
    // From behind the shoulder, the middle of the view on the box: by trying ways to look.
    let at = PAPERS[0].at;
    let player = world.players[0].as_mut().expect("one plays");
    player.pos = from;
    let (ground, leaves) = (assassins::place::place(assassins::place::Ground::Lodge), world.leaves.clone());
    let off = |player: &assassins::player::Player| {
        let (eye, looks) = player.camera(ground, &leaves);
        let along = (at - eye).dot(looks);
        (eye + looks * along - at).length()
    };
    let best = (0..6000).map(|k| (std::f32::consts::PI - 0.6 + 0.012 * (k % 100) as f32, -0.5 + 0.012 * (k / 100) as f32));
    let best = best.min_by(|a, b| {
        let mut far = |way: &(f32, f32)| {
            (player.heading, player.tilt) = *way;
            off(player)
        };
        far(a).total_cmp(&far(b))
    });
    (player.heading, player.tilt) = best.expect("there is one");
    world.step_players(&[Input::NONE.holding(POINT), Input::NONE], &mut Vec::new());
    assert!(world.pings[0].is_some_and(|ping| ping.at.ground().distance(at.ground()) < 0.1), "{:?}", world.pings[0]);
    for _ in 0..steps(10.0) {
        world.step_players(&[Input::NONE; 2], &mut Vec::new());
    }
    assert!(world.fires[0].lit || world.fires[0].burnt > 0);
}

/// Those who come have room where they arrive, however many there are.
#[test]
fn a_wave_stands_clear_of_what_is_there() {
    for page in (0..PAGES.len() as u8).filter(|&page| PAGES[page as usize].way == Way::Loud) {
        for number in 0..6 {
            for seat in [vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 1.0)] {
                let mut world = begin(page, PAGES[page as usize].starts[0].0, 0.0);
                world.odds = Odds::Hard;
                let spots = &world.ground().spots;
                // Each corner in turn is the farthest from them.
                let from = vec2(2.0, 5.0) + vec2(seat.x * (spots.wide - 4.0), seat.y * (spots.deep - 8.0));
                world.players[0].as_mut().expect("one plays").pos = world.ground().pushed(from, 0.4, &world.leaves, true);
                (world.alarm, world.waves) = (Some(assassins::pages::WAVE_EVERY / 2 - 2), number);
                let before = world.people.len();
                world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
                world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
                world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
                assert!(world.people.len() > before, "page {page}");
                for person in &world.people[before..] {
                    assert!(world.ground().fits(person.pos, 0.28), "page {page}, wave {number}: {:?}", person.pos);
                }
            }
        }
    }
}

/// What to look for stands under the name, and where: from the book at first, and then
/// from what the two saw last.
#[test]
fn one_is_told_what_the_name_wears_and_where_they_were_last() {
    let mut world = begin(PARTY, vec2(14.0, 38.8), 0.0);
    world.people.truncate(1);
    world.people[0].wait = u32::MAX;
    let texts = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.check_scenes().expect("it can be drawn");
        read(&list, "hud").into_iter().map(|line| line.text).collect::<Vec<_>>().join("\n")
    };
    assert!(texts(&world).contains("lilac coat, in the dining room?"));
    let mark = &mut world.people[0];
    (mark.pos, mark.marked) = (LEDGE, 3);
    run(&mut world, Input::NONE, 1);
    assert!(texts(&world).contains("lilac coat") && !texts(&world).contains("lilac coat, in"));
    run(&mut world, Input::NONE, 5);
    world.people[0].pos = vec2(28.0, 28.0);
    assert!(texts(&world).contains("lilac coat, at the lookout?"));
    world.people[0].put_down(true, LEDGE);
    world.tally.mark = true;
    assert!(!texts(&world).contains("lilac coat"));
}
