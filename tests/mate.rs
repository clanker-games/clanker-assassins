//! The one who comes along with a player who is alone: that they keep up, see to what
//! is pointed out, bring the player back, and make way for a friend.

use assassins::bot::{Bot, Style, play_out};
use assassins::mate::Order;
use assassins::pages::{PAGES, Way};
use assassins::people::{Kind, Mind, steps};
use assassins::pings::{Ping, STAYS};
use assassins::{Phase, Tuning, USE, World};
use engine::prelude::*;

const NORTH: f32 = -std::f32::consts::FRAC_PI_2;

/// A page with the player at `at` and the one who comes along behind, and no one else
/// but the name far off and a guard at each of `guards`.
fn begin(page: u8, at: Vec2, heading: f32, guards: &[(Vec2, f32)]) -> World {
    let mut world = World::new(5, Tuning { page, begin: true, ..Tuning::at_the_book() });
    step(&mut world, Input::NONE, 2);
    let guard = world.people.iter().find(|person| person.kind == Kind::Guard && person.minds.is_none()).expect("a guard").clone();
    world.people.truncate(1);
    world.people[0].pos = vec2(3.0, 30.4);
    world.people[0].wait = u32::MAX;
    world.people[0].way.clear();
    for &(pos, heading) in guards {
        let mut guard = guard.clone();
        (guard.pos, guard.heading, guard.wait) = (pos, heading, u32::MAX);
        guard.way.clear();
        world.people.push(guard);
    }
    for (seat, off) in [(0, Vec2::ZERO), (1, vec2(0.0, 1.4))] {
        let player = world.players[seat].as_mut().expect("both are there");
        (player.pos, player.heading, player.facing) = (at + off, heading, heading);
    }
    world
}

fn step(world: &mut World, input: Input, count: u32) {
    for _ in 0..count {
        world.step_players(&[input, Input::NONE], &mut Vec::new());
        world.check_invariants().expect("all is as it may be");
    }
}

fn point(world: &mut World, person: Option<u8>, at: Vec2, friend: bool) {
    world.pings[0] = Some(Ping { at: at.at_height(1.0), person, friend, left: STAYS - 1 });
}

fn mate(world: &World) -> Vec2 {
    world.player(1).expect("they are there").pos
}

#[test]
fn someone_comes_along_only_where_no_friend_sits_and_goes_when_told() {
    let mut world = World::new(1, Tuning::at_the_book());
    step(&mut world, Input::NONE, 3);
    assert!(world.mate.is_some() && world.player(1).is_some());
    world.with = false;
    step(&mut world, Input::NONE, 2);
    assert!(world.mate.is_none() && world.player(1).is_none());
    world.with = true;
    step(&mut world, Input::NONE, 2);
    assert!(world.mate.is_some());
    // A friend presses a button, and has the seat for good.
    world.step_players(&[Input::NONE, Input { left: true, ..Input::NONE }], &mut Vec::new());
    assert!(world.mate.is_none() && world.player(1).is_some());
    step(&mut world, Input::NONE, 60);
    assert!(world.mate.is_none() && world.player(1).is_some());
    // One machine with no second seat at all has no one.
    let mut world = World::new(1, Tuning::at_the_book());
    world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
    assert!(world.mate.is_none() && world.player(1).is_none());
}

#[test]
fn they_keep_up_and_wait_where_they_would_be_seen_to_have_no_business() {
    let mut world = begin(0, vec2(8.0, 38.0), 0.0, &[]);
    step(&mut world, Input { up: true, ..Input::NONE }, steps(6.0));
    let lead = world.player(0).expect("one plays").pos;
    assert!(lead.x > 14.0 && mate(&world).distance(lead) < 7.0, "{lead:?} {:?}", mate(&world));
    step(&mut world, Input::NONE, steps(4.0));
    assert!(mate(&world).distance(lead) < 3.2);
    // The player goes into the staff's side, and they do not.
    let ground = world.ground();
    world.players[0].as_mut().expect("one plays").pos = vec2(24.0, 11.0);
    step(&mut world, Input::NONE, steps(15.0));
    let own = world.player(1).expect("they are there");
    assert!(!own.trespasses(world.page(), ground.room(own.pos)), "{:?}", own.pos);
}

#[test]
fn a_guard_one_points_at_is_taken_from_behind_and_put_away() {
    let mut world = begin(0, vec2(6.0, 24.0), NORTH, &[(vec2(6.0, 18.0), NORTH)]);
    point(&mut world, Some(1), vec2(6.0, 18.0), false);
    step(&mut world, Input::NONE, 2);
    assert_eq!(world.mate.as_ref().and_then(|mate| mate.order), Some(Order::Take { person: 1 }));
    assert_eq!(world.mate_says(), Some("On it."));
    step(&mut world, Input::NONE, steps(14.0));
    assert!(matches!(world.people[1].mind, Mind::Down { dead: false }), "{:?}", world.people[1].mind);
    step(&mut world, Input::NONE, steps(30.0));
    assert!(world.people[1].hidden, "{:?}", world.people[1].pos);
}

#[test]
fn they_go_where_one_points_pick_what_is_locked_and_come_back() {
    let mut world = begin(0, vec2(17.2, 20.0), NORTH, &[]);
    let door = world.ground().door("private");
    let at = world.ground().doors[door].middle();
    point(&mut world, None, at, false);
    step(&mut world, Input::NONE, steps(12.0));
    assert!(!world.leaves[door].locked);
    point(&mut world, None, vec2(8.0, 24.0), false);
    step(&mut world, Input::NONE, steps(9.0));
    assert!(mate(&world).distance(vec2(8.0, 24.0)) < 1.2, "{:?}", mate(&world));
    let there = mate(&world);
    point(&mut world, None, there, true);
    step(&mut world, Input::NONE, steps(9.0));
    assert!(mate(&world).distance(vec2(17.2, 20.0)) < 3.3, "{:?}", mate(&world));
}

#[test]
fn they_come_through_a_window_where_the_doors_are_locked() {
    let mut world = begin(1, vec2(7.1, 19.0), 0.0, &[]);
    for leaf in &mut world.leaves {
        leaf.locked = true;
    }
    step(&mut world, Input::NONE.holding(USE), steps(2.6));
    step(&mut world, Input::NONE, 2);
    step(&mut world, Input::NONE.holding(USE), 12);
    step(&mut world, Input::NONE, 60);
    step(&mut world, Input { up: true, ..Input::NONE }, 90);
    step(&mut world, Input::NONE, steps(6.0));
    assert!(world.players[0].as_ref().is_some_and(|player| player.pos.x > 8.3));
    assert!(mate(&world).x > 8.3, "{:?}", mate(&world));
}

#[test]
fn they_bring_the_player_back() {
    let mut world = begin(1, vec2(54.0, 18.0), NORTH, &[]);
    let lead = world.players[0].as_mut().expect("one plays");
    (lead.health, lead.down) = (0.0, Some(steps(30.0)));
    step(&mut world, Input::NONE, steps(9.0));
    assert!(world.player(0).is_some_and(|lead| lead.is_up()));
}

#[test]
fn a_page_ends_with_the_player_and_not_with_who_comes_along() {
    let mut world = begin(1, vec2(54.0, 18.0), NORTH, &[]);
    world.players[0].as_mut().expect("one plays").lost = true;
    step(&mut world, Input::NONE, 2);
    assert!(matches!(world.phase, Phase::Over { why: Some(_), .. }));
}

/// Bots who play as one alone, with them along: each page can be filled so.
#[test]
fn every_page_can_be_filled_with_them_along() {
    std::thread::scope(|scope| {
        for page in (0..PAGES.len() as u8).filter(|&page| PAGES[page as usize].twins.is_none()) {
            scope.spawn(move || {
                let filled = (1..=8).filter(|&seed| {
                    let world = play_out(page, seed, [Style::Asked, Style::Along], 60 * 600, |world, _| world.check_invariants().expect("all is well"));
                    matches!(world.phase, Phase::Over { why: None, .. })
                });
                let filled = filled.count();
                assert!(filled >= 6, "page {page}: {filled} of 8");
            });
        }
    });
}

/// Two names: the player takes one, and says who is to take the other.
#[test]
fn of_two_names_they_take_the_one_they_are_told() {
    let page = PAGES.iter().position(|page| page.twins.is_some()).expect("there is one") as u8;
    let mut filled = 0;
    for seed in 1..=8 {
        let mut world = World::new(seed, Tuning { page, ..Tuning::at_the_book() });
        let mut lead = Bot::new(0, Style::Asked);
        for _ in 0..60 * 400 {
            if world.phase == Phase::On && world.people[1].is_up() && world.mate.as_ref().is_some_and(|mate| mate.order.is_none()) && world.tally.steps % 60 == 30 {
                let at = world.people[1].pos;
                point(&mut world, Some(1), at, false);
            }
            let input = lead.input(&world);
            world.step_players(&[input, Input::NONE], &mut Vec::new());
            if matches!(world.phase, Phase::Over { .. }) {
                break;
            }
        }
        println!("seed {seed}: {:?} {:?}", world.phase, world.tally);
        filled += usize::from(matches!(world.phase, Phase::Over { why: None, .. }));
    }
    assert!(filled >= 5, "{filled} of 8");
    assert!(PAGES[page as usize].way == Way::Quiet && !Input::NONE.held(USE));
}

#[test]
fn an_order_does_not_outlive_its_page() {
    let mut world = begin(1, vec2(54.0, 18.0), NORTH, &[(vec2(54.0, 8.0), NORTH); 9]);
    point(&mut world, Some(9), vec2(54.0, 8.0), false);
    step(&mut world, Input::NONE, 2);
    assert!(world.mate.as_ref().is_some_and(|mate| mate.order.is_some()));
    step(&mut world, Input { start: true, ..Input::NONE }, 80);
    step(&mut world, Input::NONE, 120);
    world.step_players(&[Input::NONE.holding(assassins::RELOAD), Input::NONE], &mut Vec::new());
    assert_eq!(world.phase, Phase::On);
    assert!(world.mate.as_ref().is_some_and(|mate| mate.order.is_none()));
    step(&mut world, Input::NONE, 60);
}

/// After a fight they load, put the gun away and come, whatever they carry.
#[test]
fn an_empty_gun_does_not_hold_them_up() {
    for kit in 0..3 {
        let mut world = World::new(5, Tuning { page: 0, begin: true, ..Tuning::at_the_book() });
        world.kits[1][0] = assassins::gear::KITS[kit].1;
        step(&mut world, Input::NONE, 5);
        world.people.truncate(1);
        (world.people[0].pos, world.people[0].wait) = (vec2(3.0, 30.4), u32::MAX);
        let own = world.players[1].as_mut().expect("they are there");
        own.arms[0].clip = 0;
        own.drawn = true;
        step(&mut world, Input { up: true, ..Input::NONE }, steps(9.0));
        let (lead, own) = (world.player(0).expect("one plays").pos, world.player(1).expect("they are there"));
        assert!(!own.drawn && own.held().clip > 0 && own.pos.distance(lead) < 7.0, "kit {kit}: {:?}", own.held());
    }
}

/// A body goes to where they can get with it, and is let go of for the player.
#[test]
fn whom_they_drag_does_not_come_before_the_player() {
    let mut world = begin(0, vec2(6.0, 24.0), NORTH, &[(vec2(6.0, 21.0), NORTH)]);
    let at = world.player(1).expect("they are there").pos;
    world.people[1].put_down(false, at);
    step(&mut world, Input::NONE, 60);
    point(&mut world, Some(1), vec2(6.0, 21.0), false);
    for _ in 0..steps(9.0) {
        step(&mut world, Input::NONE, 1);
        if world.player(1).is_some_and(|own| own.dragging.is_some()) {
            break;
        }
    }
    assert!(world.player(1).is_some_and(|own| own.dragging.is_some()));
    let lead = world.players[0].as_mut().expect("one plays");
    (lead.health, lead.down) = (0.0, Some(steps(30.0)));
    step(&mut world, Input::NONE, steps(9.0));
    assert!(world.player(0).is_some_and(|lead| lead.is_up()));
}

/// Who sits down at the book has not said that they are ready, whoever sat there before.
#[test]
fn a_friend_who_takes_over_is_not_ready_for_them() {
    let mut world = World::new(1, Tuning::at_the_book());
    step(&mut world, Input::NONE, 10);
    assert!(matches!(world.phase, Phase::Book { ready: [false, true] }));
    world.step_players(&[Input::NONE, Input { down: true, ..Input::NONE }], &mut Vec::new());
    assert!(matches!(world.phase, Phase::Book { ready: [false, false] }), "{:?}", world.phase);
}

/// On their knees they shoot no one a player would not have them shoot.
#[test]
fn one_who_is_down_leaves_the_name_wanted_alive_alone() {
    let mut world = begin(7, vec2(8.0, 30.6), 0.0, &[]);
    world.people[0].pos = vec2(28.0, 34.4);
    world.people[0].mind = Mind::Answer { left: 100_000 };
    let mate = world.players[1].as_mut().expect("they are there");
    mate.arms = vec![assassins::gear::Arm::new(assassins::gear::PISTOL)];
    (mate.pos, mate.heading, mate.arm, mate.health, mate.down, mate.hurt) = (vec2(20.0, 34.4), 0.0, 0, 0.0, Some(steps(38.0)), 0);
    step(&mut world, Input::NONE, 60 * 12);
    assert!(world.player(1).is_some_and(|mate| mate.fights_on()) || world.player(1).is_some_and(|mate| mate.is_up()));
    assert!(world.people[0].is_up() && world.tally.shots == 0, "{:?}", world.tally);
}

/// With a wall behind the player they stand beside them, and not in the room behind it.
#[test]
fn they_keep_to_the_players_side_of_a_wall() {
    for turn in 0..8 {
        // By the wall of the office, where no guest may be.
        let mut world = begin(0, vec2(16.0, 16.2), turn as f32 * std::f32::consts::FRAC_PI_4, &[]);
        world.players[1].as_mut().expect("they are there").pos = vec2(15.0, 22.0);
        world.people[0].pos = vec2(48.0, 27.0);
        world.people[0].wait = u32::MAX;
        for _ in 0..60 * 12 {
            step(&mut world, Input::NONE, 1);
            let room = world.ground().room(mate(&world));
            assert!(room.is_public(), "turned {turn}: in {}", room.name());
        }
        assert!(mate(&world).distance(vec2(16.0, 16.2)) < 4.5, "turned {turn}: at {:?}", mate(&world));
    }
}

/// Where there are two names, one who plays alone is told that Sable can take one.
#[test]
fn with_two_names_one_is_told_to_share_them() {
    let page = PAGES.iter().position(|page| page.twins.is_some()).expect("there is one") as u8;
    let mut world = World::new(5, Tuning { page, begin: true, ..Tuning::at_the_book() });
    step(&mut world, Input::NONE, 60 * 21);
    world.people.truncate(2);
    let line = |world: &World| assassins::lessons::line(world, 0).unwrap_or_default();
    let shown = (0..60 * 40).any(|_| {
        world.people[1].marked = 600;
        step(&mut world, Input::NONE, 1);
        line(&world).contains("Sable waits where that one is alone")
    });
    assert!(shown, "{}", line(&world));
    let at = world.people[1].pos;
    point(&mut world, Some(1), at, false);
    step(&mut world, Input::NONE, 3);
    assert!(!line(&world).contains("Sable waits where"));
}
