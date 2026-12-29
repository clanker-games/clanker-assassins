//! What the two carry does what it says, on the page and in the book: guns, gear, and
//! the belt that sorts itself.

use assassins::letters::PRINTED;
use assassins::panel::LEAF;
use assassins::gear::{Arm, Armor, GEAR as ALL_GEAR, GUNS, Gear, HIDES, KITS, Kit, Pouch, Row, SIDES};
use assassins::look::Outfit;
use assassins::minds::SIGHT;
use assassins::people::{Kind, Mind, steps};
use assassins::gallery::{LAMP_AT, SAFE, WINCH};
use assassins::place::{Ground, Place};
use assassins::player::Task;
use assassins::windows::Pane;
use assassins::things::{CLOUD_FOR, RINGS, Thing};
use assassins::traps::Lamp;
use assassins::{AIM, Case, Event, FIRE, GEAR, POINT, Phase, SLOTS, SWAP, Tuning, USE, World};
use engine::assets::Assets;
use engine::prelude::*;

const QUIET: u8 = 0;
const LOUD: u8 = 1;
const NORTH: f32 = -std::f32::consts::FRAC_PI_2;
const EAST: f32 = 0.0;
const WEST: f32 = std::f32::consts::PI;

fn place() -> &'static Place {
    assassins::place::place(Ground::Halden)
}

/// A page begun with the first of the two alone in it, at `at`, and the mark and
/// `guards` of the page's guards, stood where they are told and calm for good.
struct Scene {
    world: World,
    events: Vec<Event>,
}

impl Scene {
    fn new(page: u8, at: Vec2, heading: f32, guards: &[(Vec2, f32)]) -> Scene {
        let mut world = World::new(5, Tuning { page, begin: true, ..Tuning::at_the_book() });
        let mark = world.people[0].clone();
        let guard = world.people.iter().find(|person| person.kind == Kind::Guard && person.minds.is_none()).expect("a guard").clone();
        world.people = vec![mark];
        world.people[0].pos = vec2(3.0, 30.4);
        world.people[0].wait = u32::MAX;
        for &(pos, heading) in guards {
            let mut guard = guard.clone();
            (guard.pos, guard.heading) = (pos, heading);
            world.people.push(guard);
        }
        let player = world.players[0].as_mut().expect("one plays");
        (player.pos, player.heading, player.facing, player.tilt) = (at, heading, heading, 0.0);
        Scene { world, events: Vec::new() }
    }

    fn has(mut self, gear: Gear) -> Scene {
        let player = self.world.players[0].as_mut().expect("one plays");
        player.belt[1] = Pouch::full(gear);
        player.pick = 1;
        self
    }

    fn arm(mut self, gun: u8) -> Scene {
        let player = self.world.players[0].as_mut().expect("one plays");
        player.arms = vec![Arm::new(gun)];
        player.drawn = true;
        self
    }

    /// Guards stand still but for what they are given cause for.
    fn hold(&mut self, input: Input, count: u32) {
        for _ in 0..count {
            for person in self.world.people.iter_mut().skip(1).filter(|person| person.mind == Mind::Calm) {
                person.stop = 0;
                person.wait = u32::MAX;
                person.way.clear();
            }
            let was: Vec<_> = self.world.people.iter().map(|person| (person.pos, person.heading, person.mind)).collect();
            self.world.step_players(&[input, Input::AWAY], &mut self.events);
            for (person, (pos, heading, mind)) in self.world.people.iter_mut().zip(was) {
                if mind == Mind::Calm && person.mind == Mind::Calm {
                    (person.pos, person.heading) = (pos, heading);
                }
            }
            self.world.check_invariants().expect("all is as it may be");
            let mut drawn = DrawList::new();
            self.world.draw(&mut drawn);
            drawn.check_scenes().expect("every moment can be drawn");
        }
    }

    fn press(&mut self, act: Act) {
        self.hold(Input::NONE.holding(act), 2);
        self.hold(Input::NONE, 1);
    }

    /// Turns the view so that its middle, over the shoulder, is on a person's chest.
    fn aim_at(&mut self, k: usize) {
        self.hold(Input::NONE.holding(AIM), 40);
        let at = self.world.people[k].pos.at_height(1.25);
        for _ in 0..8 {
            let player = self.world.players[0].as_mut().expect("one plays");
            let way = at - player.camera(place(), &self.world.leaves).0;
            player.heading = way.ground().angle();
            player.tilt = trig::atan2(way.z, way.ground().length());
        }
    }

    fn mind(&self, k: usize) -> Mind {
        self.world.people[k].mind
    }

    fn count(&self, test: impl Fn(&Event) -> bool) -> usize {
        self.events.iter().filter(|event| test(event)).count()
    }

    fn player(&self) -> &assassins::player::Player {
        self.world.players[0].as_ref().expect("one plays")
    }
}

#[test]
fn every_gun_and_every_piece_of_gear_has_its_solid_and_its_words() {
    let assets = Assets::of::<World>().expect("the assets load");
    for name in GUNS.iter().map(|gun| gun.solid).chain(ALL_GEAR.iter().map(|facts| facts.gear.solid())) {
        assert!(assets.mesh(name).is_some(), "no solid `{name}`");
    }
    for (k, facts) in ALL_GEAR.iter().enumerate() {
        assert_eq!(facts.gear as usize, k, "the table is in the order of the kinds");
        // It fits on its leaf of the book.
        assert!(PRINTED.wrap(facts.says, LEAF).len() <= 4, "{}", facts.name);
    }
    assert!(GUNS.iter().all(|gun| PRINTED.wrap(gun.says, LEAF).len() <= 4 && PRINTED.wide(gun.name) <= 100.0));
}

#[test]
fn the_rows_of_the_book_turn_a_kit_all_the_way_round() {
    for (name, kit) in KITS {
        assert_eq!(kit.name(), name);
        for row in Row::ALL {
            assert_eq!(kit.turned(row, 1).turned(row, -1), kit, "{name}, {row:?}");
        }
        assert_eq!(kit.arms().len(), 1 + usize::from(kit.long.is_some()));
    }
    // The first of a quiet page pass for guests, and the heaviest is no runner.
    assert!(KITS[..2].iter().all(|(_, kit)| kit.bulk() <= HIDES));
    assert!(KITS[3].1.bulk() > KITS[2].1.bulk());
    // From one's own back to the Ledger's.
    let own = Kit { armor: Armor::Plates, ..KITS[0].1 };
    assert_eq!((own.name(), own.turned(Row::Kit, 1)), ("your own", KITS[0].1));
}

#[test]
fn a_player_picks_a_kit_in_the_book_and_has_it_on_the_page() {
    let script = "wait:5 down:2 wait:2 down:2 wait:2 down:2 wait:2 right:2 wait:2 down:2 wait:2 down:2 wait:2 right:2 wait:2 a:2 wait:5";
    let run = Run::<World>::new(1, Tuning::at_the_book(), Script::parse_for::<World>(script).expect("a script"));
    let mut runner = run.runner();
    runner.run_to(run.end());
    let world = runner.into_state();
    assert_eq!(world.phase, Phase::On);
    // The next kit, and then the next side arm.
    let kit = KITS[1].1.turned(Row::Side, 1);
    assert_eq!(world.players[0].as_ref().expect("one plays").kit, kit);
    assert_eq!(kit.side, SIDES[2]);
}

#[test]
fn a_rock_draws_the_nearest_guard_and_only_turns_the_others() {
    // Two guards in the garden who look north, and a rock thrown over the hedge.
    let mut scene = Scene::new(QUIET, vec2(4.2, 29.5), NORTH, &[(vec2(4.2, 14.0), NORTH), (vec2(4.2, 9.0), NORTH)]);
    scene.hold(Input::NONE.holding(GEAR), 20);
    assert!(scene.player().wind > 10 && scene.world.arc(0).len() > 4);
    let end = scene.world.arc(0).last().copied().expect("an arc").ground();
    scene.hold(Input::NONE, 90);
    let landed = scene.events.iter().find_map(|event| match event {
        Event::Landed { x, y, .. } => Some(vec2(*x, *y)),
        _ => None,
    });
    let landed = landed.expect("it came down");
    assert!(landed.distance(end) < 0.3, "it lands where the arc said: {landed:?} and {end:?}");
    assert!(matches!(scene.mind(1), Mind::Check { .. }), "{:?}", scene.mind(1));
    assert!(!matches!(scene.mind(2), Mind::Check { .. }), "{:?}", scene.mind(2));
    assert_eq!(scene.player().belt[0].left, 2);
    // Walked over, it goes back in the pocket.
    let lies = scene.world.things[0].at.ground();
    scene.world.players[0].as_mut().expect("one plays").pos = lies;
    scene.world.people.truncate(1);
    scene.hold(Input::NONE, 60);
    assert_eq!(scene.player().belt[0].left, 3);
}

#[test]
fn a_rock_breaks_a_window_and_that_is_heard_farther() {
    let mut scene = Scene::new(QUIET, vec2(6.9, 19.0), EAST, &[]);
    scene.hold(Input::NONE.holding(GEAR), 12);
    scene.hold(Input::NONE, 60);
    assert_eq!(scene.count(|event| matches!(event, Event::Glass { .. })), 1);
    assert_eq!(scene.world.panes.iter().filter(|pane| **pane == Pane::Broken).count(), 1);
}

#[test]
fn a_guard_who_knows_one_is_shoved_and_then_taken_from_the_front() {
    let mut scene = Scene::new(QUIET, vec2(4.2, 22.0), NORTH, &[(vec2(4.2, 20.8), -NORTH)]);
    scene.world.people[1].mind = Mind::Fight { seen: vec2(4.2, 22.0).at_height(0.0), ago: 0 };
    assert_eq!(scene.world.task(0), Some(Task::Shove { person: 1 }));
    scene.hold(Input::NONE.holding(USE), 10);
    assert!(scene.world.people[1].is_dazed());
    assert_eq!(scene.count(|event| matches!(event, Event::Shoved { .. })), 1);
    scene.hold(Input::NONE, 2);
    assert_eq!(scene.world.task(0), Some(Task::Subdue { person: 1 }));
    scene.hold(Input::NONE.holding(USE), steps(1.3));
    assert!(scene.world.people[1].is_down());
}

#[test]
fn one_in_armor_is_only_put_off_and_not_twice_in_a_row() {
    let mut scene = Scene::new(LOUD, vec2(4.2, 22.0), NORTH, &[(vec2(4.2, 20.8), -NORTH)]);
    scene.world.people[1].kind = Kind::Shield;
    scene.world.people[1].shield = 100.0;
    scene.world.people[1].mind = Mind::Fight { seen: vec2(4.2, 22.0).at_height(0.0), ago: 0 };
    assert!(scene.world.people[1].shielded(vec2(4.2, 22.0)));
    scene.hold(Input::NONE.holding(USE), 10);
    assert!(!scene.world.people[1].shielded(vec2(4.2, 22.0)));
    scene.hold(Input::NONE, steps(1.2));
    assert!(!matches!(scene.world.task(0), Some(Task::Shove { .. })));
}

#[test]
fn the_wheel_goes_round_what_there_is_on_the_belt() {
    let mut scene = Scene::new(QUIET, vec2(4.2, 22.0), NORTH, &[]);
    let player = scene.world.players[0].as_mut().expect("one plays");
    player.belt = [Pouch::full(Gear::Rock), Pouch::full(Gear::Smoke), Pouch::full(Gear::Medkit)];
    player.belt[1].left = 0;
    let down = Input { wheel: 1, ..Input::NONE };
    scene.hold(down, 1);
    assert_eq!(scene.player().pick, 2, "past what is empty");
    scene.hold(Input { wheel: -1, ..Input::NONE }, 1);
    assert_eq!(scene.player().pick, 0);
}

#[test]
fn a_window_is_forced_without_a_sound_and_climbed_through() {
    let mut scene = Scene::new(QUIET, vec2(7.1, 19.0), EAST, &[]);
    assert!(matches!(scene.world.task(0), Some(Task::Force { .. })));
    scene.hold(Input::NONE.holding(USE), Task::Force { pane: 0 }.takes() + 2);
    assert_eq!(scene.count(|event| matches!(event, Event::Forced { .. })), 1);
    assert_eq!(scene.count(|event| matches!(event, Event::Glass { .. })), 0);
    scene.hold(Input::NONE, 2);
    assert!(matches!(scene.world.task(0), Some(Task::Climb { .. })));
    scene.hold(Input::NONE.holding(USE), 12);
    assert!(scene.player().climb.is_some());
    // Hands on the sill hold no gun.
    scene.hold(Input::NONE.holding(FIRE), 20);
    assert_eq!(scene.count(|event| matches!(event, Event::Shot { .. })), 0);
    scene.hold(Input::NONE, 40);
    assert!(scene.player().climb.is_none());
    assert!(scene.player().pos.x > 8.3, "{:?}", scene.player().pos);
}

#[test]
fn every_window_has_somewhere_to_stand_or_is_no_way_through() {
    for ground in [Ground::Halden, Ground::Pier, Ground::Lodge, Ground::Opera] {
        let place = assassins::place::place(ground);
        let ways = (0..place.panes.len()).filter(|&k| {
            let middle = (place.panes[k].0 + place.panes[k].1).ground() * 0.5;
            let ledge = [vec2(0.7, 0.0), vec2(-0.7, 0.0), vec2(0.0, 0.7), vec2(0.0, -0.7)].iter().any(|&aside| place.perch(middle + aside, place.panes[k].0.z).is_some());
            place.sides(k, middle + vec2(0.3, 0.3)).is_some() || ledge
        });
        let ways = ways.count();
        assert!(ways * 2 > place.panes.len(), "{ways} of {}", place.panes.len());
    }
}

#[test]
fn a_rock_to_the_head_leaves_a_guard_open_from_any_side() {
    let mut scene = Scene::new(QUIET, vec2(4.2, 22.0), NORTH, &[(vec2(4.2, 18.0), -NORTH)]);
    // Flat, from four meters.
    scene.world.players[0].as_mut().expect("one plays").tilt = -0.2;
    scene.hold(Input::NONE.holding(GEAR), 6);
    scene.hold(Input::NONE, 40);
    assert_eq!(scene.count(|event| matches!(event, Event::Bonked { .. })), 1);
    assert!(scene.world.people[1].is_dazed(), "{:?}", scene.mind(1));
    let player = scene.world.players[0].as_mut().expect("one plays");
    player.pos = vec2(4.2, 19.0);
    assert_eq!(scene.world.task(0), Some(Task::Subdue { person: 1 }));
    scene.hold(Input::NONE.holding(USE), 90);
    assert!(scene.world.people[1].sleeps());
    assert_eq!(scene.world.tally.guards, 0, "no one died of it");
}

#[test]
fn a_ringer_brings_a_guard_who_answers_it() {
    let mut scene = Scene::new(QUIET, vec2(4.2, 28.0), NORTH, &[(vec2(4.2, 12.0), NORTH)]).has(Gear::Ringer);
    scene.hold(Input::NONE.holding(GEAR), 6);
    scene.hold(Input::NONE, 20);
    let player = scene.world.players[0].as_mut().expect("one plays");
    player.pos = vec2(4.0, 40.0);
    let mut answered = false;
    for _ in 0..60 * 12 {
        scene.hold(Input::NONE, 1);
        answered |= matches!(scene.mind(1), Mind::Answer { .. });
    }
    assert!(answered && scene.count(|event| matches!(event, Event::Rang { .. })) >= 1);
    assert!(scene.world.things.is_empty(), "he has the phone");
    const { assert!(RINGS > 60) };
}

/// A guard who sees one with a gun out makes sure of them, but not through smoke.
#[test]
fn no_one_sees_through_smoke() {
    let sure = |smoke: bool| {
        let mut scene = Scene::new(QUIET, vec2(4.2, 29.0), NORTH, &[(vec2(4.2, 13.0), -NORTH)]).arm(0);
        if smoke {
            scene.world.clouds.push(assassins::things::Cloud { at: vec3(4.2, 21.0, 0.0), age: 60 });
        }
        scene.hold(Input::NONE, 150);
        scene.world.people[1].notice[0]
    };
    assert!(sure(false) >= 1.0 && sure(true) == 0.0);
    // Thrown, it comes, hangs and goes.
    let mut scene = Scene::new(QUIET, vec2(4.2, 29.0), NORTH, &[]).has(Gear::Smoke);
    scene.press(GEAR);
    scene.hold(Input::NONE, 90);
    assert_eq!(scene.world.clouds.len(), 1);
    scene.hold(Input::NONE, CLOUD_FOR);
    assert!(scene.world.clouds.is_empty() && scene.world.things.is_empty());
}

#[test]
fn a_flash_stops_a_guard_who_is_calling_and_a_jammer_holds_his_call() {
    for gear in [None, Some(Gear::Flash), Some(Gear::Jammer)] {
        let mut scene = Scene::new(QUIET, vec2(4.2, 26.0), NORTH, &[(vec2(4.2, 14.0), -NORTH)]);
        if let Some(gear) = gear {
            scene = scene.has(gear);
        }
        // He has seen enough.
        scene.world.people[1].mind = Mind::Fight { seen: vec2(4.2, 26.0).at_height(0.0), ago: 0 };
        scene.world.people[1].until = u32::MAX;
        scene.hold(Input::NONE, 20);
        assert!(scene.world.people[1].calling.is_some());
        if gear.is_some() {
            scene.press(GEAR);
        }
        scene.hold(Input::NONE, 230);
        assert_eq!(scene.world.alarm.is_some(), gear.is_none(), "{gear:?}: {:?}", scene.mind(1));
        if gear == Some(Gear::Flash) {
            assert!(scene.world.people[1].is_dazed());
        }
    }
}

#[test]
fn a_charge_opens_a_door_and_spares_no_one_behind_it() {
    let dock = place().door("dock");
    let mut scene = Scene::new(LOUD, vec2(53.0, 11.9), WEST, &[(vec2(50.6, 12.2), EAST)]).has(Gear::Charge);
    assert!(scene.world.leaves[dock].locked);
    scene.press(GEAR);
    assert_eq!(scene.world.things.len(), 1);
    scene.world.players[0].as_mut().expect("one plays").pos = vec2(56.0, 6.0);
    scene.press(GEAR);
    let leaf = scene.world.leaves[dock];
    assert!(leaf.gone && !leaf.locked && leaf.open == 1.0);
    assert!(scene.world.people[1].is_dead());
    assert!(scene.player().health == 100.0, "one who stood back is well");
    assert_eq!(scene.player().belt[1].left, 1);
    // A blown door stays open with no one by it.
    scene.world.people.truncate(1);
    scene.hold(Input::NONE, 120);
    assert_eq!(scene.world.leaves[dock].open, 1.0);
}

#[test]
fn a_charge_saves_the_drill_some_of_its_work_but_only_once() {
    let mut scene = Scene::new(LOUD, SAFE + vec2(0.0, 0.8), NORTH, &[]).has(Gear::Charge);
    scene.hold(Input::NONE.holding(USE), 90);
    assert!(scene.world.drill.on);
    for _ in 0..2 {
        let before = scene.world.drill.turned;
        let first = !scene.world.drill.blown;
        scene.world.players[0].as_mut().expect("one plays").pos = SAFE + vec2(0.0, 0.8);
        scene.press(GEAR);
        scene.world.players[0].as_mut().expect("one plays").pos = vec2(56.0, 4.0);
        scene.press(GEAR);
        let more = scene.world.drill.turned - before;
        assert_eq!(more > steps(10.0), first, "{more}");
    }
    assert_eq!(scene.world.cases, [Case::InSafe]);
}

#[test]
fn a_medkit_mends_the_worse_off_and_a_bag_fills_both_guns() {
    let mut scene = Scene::new(LOUD, vec2(54.0, 12.0), NORTH, &[]).has(Gear::Medkit);
    // Nothing is spent on one who is well.
    scene.press(GEAR);
    scene.hold(Input::NONE, 100);
    assert_eq!(scene.player().belt[1].left, 2);
    scene.world.players[0].as_mut().expect("one plays").health = 20.0;
    scene.world.players[0].as_mut().expect("one plays").hurt = 0;
    scene.press(GEAR);
    scene.hold(Input::NONE, 100);
    assert!(scene.player().health > 85.0);
    assert_eq!(scene.player().belt[1].left, 1);

    let mut scene = scene.has(Gear::Rounds);
    for arm in &mut scene.world.players[0].as_mut().expect("one plays").arms {
        (arm.clip, arm.spare) = (1, 0);
    }
    assert_eq!(scene.world.suggests(0), Some(1), "the belt says what helps");
    scene.press(GEAR);
    assert_eq!(scene.world.task(0), Some(Task::Fill { thing: 0 }));
    scene.hold(Input::NONE.holding(USE), 60);
    assert!(scene.player().arms.iter().all(|arm| arm.spare > 0 && arm.spare <= arm.most()));
    assert_eq!(scene.world.things[0].left, 3);
}

#[test]
fn a_dart_puts_out_and_kills_no_one_and_the_name_is_finished_by_hand() {
    let mut scene = Scene::new(QUIET, vec2(4.2, 24.0), NORTH, &[(vec2(4.2, 18.0), NORTH)]).arm(7);
    scene.aim_at(1);
    scene.hold(Input::NONE.holding(AIM).holding(FIRE), 2);
    assert_eq!(scene.count(|event| matches!(event, Event::Darted { .. })), 1);
    assert!(scene.world.people[1].is_up(), "he stands a moment yet");
    scene.hold(Input::NONE, 200);
    assert!(scene.world.people[1].sleeps());
    assert_eq!((scene.world.tally.guards, scene.world.tally.alarm), (0, false));
    // The mark, put out, is not yet filled.
    let mark = &mut scene.world.people[0];
    (mark.pos, mark.drowsy) = (vec2(4.2, 22.8), Some(1));
    scene.hold(Input::NONE, 80);
    assert!(scene.world.people[0].sleeps() && !scene.world.tally.mark);
    assert_eq!(scene.world.task(0), Some(Task::Finish { person: 0 }));
    scene.hold(Input::NONE.holding(USE), 100);
    assert!(scene.world.tally.mark);
}

#[test]
fn a_shotgun_loads_round_by_round_and_a_long_rifle_goes_through_two() {
    let mut scene = Scene::new(LOUD, vec2(4.2, 24.0), NORTH, &[]).arm(3);
    scene.world.players[0].as_mut().expect("one plays").arms[0].clip = 3;
    scene.press(assassins::RELOAD);
    scene.hold(Input::NONE, 40);
    assert_eq!(scene.player().held().clip, 4);
    // It fires what is in it, half way through.
    scene.hold(Input::NONE.holding(FIRE), 2);
    assert_eq!(scene.player().held().clip, 3);

    let line = [(vec2(4.2, 18.0), NORTH), (vec2(4.2, 16.6), NORTH)];
    let mut scene = Scene::new(LOUD, vec2(4.2, 26.0), NORTH, &line).arm(5);
    scene.aim_at(2);
    scene.hold(Input::NONE.holding(AIM).holding(FIRE), 2);
    assert!(scene.world.people[1].is_dead() && scene.world.people[2].is_dead());
}

#[test]
fn guns_fall_and_their_rounds_go_where_they_fit() {
    let mut scene = Scene::new(QUIET, vec2(4.2, 24.0), NORTH, &[(vec2(4.2, 23.0), NORTH)]).arm(0);
    scene.world.players[0].as_mut().expect("one plays").arms[0].spare = 0;
    scene.hold(Input::NONE.holding(USE), 80);
    assert!(scene.world.people[1].sleeps());
    let lies = scene.world.drops[0];
    assert_eq!(lies.arm.gun().name, "pistol");
    scene.world.players[0].as_mut().expect("one plays").pos = lies.at.ground();
    scene.hold(Input::NONE, 2);
    assert!(scene.player().arms[0].spare > 0);
    // The gun itself is taken by hand, for the one of its size.
    assert_eq!(scene.world.task(0), Some(Task::Arm { drop: 0 }));
    scene.hold(Input::NONE.holding(USE), 40);
    assert_eq!(scene.player().held().gun().name, "pistol");
    assert_eq!(scene.world.drops[0].arm.gun().name, "quiet pistol");
}

#[test]
fn a_guest_is_known_by_what_they_carry() {
    let sure = |kit: Kit| {
        let mut scene = Scene::new(QUIET, vec2(30.0, 23.0), NORTH, &[(vec2(26.6, 15.0), -NORTH)]);
        let page = assassins::player::Player::new(vec2(27.0, 21.6), NORTH, kit);
        scene.world.players[0] = Some(page);
        scene.hold(Input::NONE, 60 * 4);
        scene.world.people[1].notice[0]
    };
    assert_eq!(sure(KITS[0].1), 0.0, "a light kit is no one's business");
    assert!(sure(KITS[3].1) >= 0.7, "a rifle and plates are");
    const { assert!(SIGHT > 10.0) };
}

#[test]
fn the_belt_lights_what_helps_and_a_takes_it_out() {
    let a = Input { a: true, ..Input::NONE };
    // Hurt, with no one near: the medkit.
    let mut scene = Scene::new(LOUD, vec2(54.0, 12.0), NORTH, &[]).has(Gear::Medkit);
    let player = scene.world.players[0].as_mut().expect("one plays");
    (player.health, player.hurt, player.pick) = (30.0, 60, 0);
    assert_eq!(scene.world.suggests(0), Some(1));
    scene.hold(a, 1);
    assert_eq!(scene.player().pick, 1);
    // By a lock: the lock gun, and it is quick.
    let mut scene = Scene::new(QUIET, vec2(17.2, 16.1), NORTH, &[]).has(Gear::LockGun);
    assert_eq!(scene.world.suggests(0), Some(1));
    let slow = Task::Pick { door: 0 }.takes();
    assert!(scene.world.takes(0, Task::Pick { door: 0 }) * 4 < slow);
    scene.hold(Input::NONE.holding(USE), 40);
    assert_eq!(scene.count(|event| matches!(event, Event::Picked { .. })), 1);
    // A guard ahead who knows nothing: a rock. Nothing at all: the next place.
    let mut scene = Scene::new(QUIET, vec2(4.2, 26.0), NORTH, &[(vec2(4.2, 17.0), NORTH)]);
    assert_eq!(scene.world.suggests(0), Some(1), "a ringer, which a guest has");
    scene.world.people.truncate(1);
    assert_eq!(scene.world.suggests(0), None);
    scene.hold(a, 1);
    assert_eq!(scene.player().pick, 1);
    scene.press(SLOTS[2]);
    assert_eq!(scene.player().pick, 0);
}

#[test]
fn an_empty_gun_gives_way_to_the_other() {
    let mut scene = Scene::new(LOUD, vec2(54.0, 12.0), NORTH, &[]);
    let player = scene.world.players[0].as_mut().expect("one plays");
    (player.arms[0].clip, player.arms[0].spare, player.drawn) = (0, 0, true);
    scene.press(FIRE);
    scene.hold(Input::NONE, 20);
    assert_eq!(scene.player().arm, 1);
    scene.press(SLOTS[0]);
    assert_eq!(scene.player().arm, 0);
    scene.press(SWAP);
    assert_eq!(scene.player().arm, 1);
}

#[test]
fn in_a_guards_clothes_one_goes_where_guards_go_until_one_looks_close() {
    // Two in the staff corridor, and one of the two in a suit there.
    let sure = |dressed: bool, far: f32| {
        let at = vec2(30.0, 10.0);
        let mut scene = Scene::new(QUIET, at, WEST, &[(at - vec2(far, 0.0), EAST)]);
        if dressed {
            scene.world.players[0].as_mut().expect("one plays").wears = Some(Outfit::Guard);
        }
        scene.hold(Input::NONE, 60 * 3);
        scene.world.people[1].notice[0]
    };
    assert!(sure(false, 8.0) >= 1.0);
    assert_eq!(sure(true, 8.0), 0.0);
    assert!(sure(true, 2.5) > 0.5, "one who stands by him he knows is new");
}

#[test]
fn clothes_are_taken_from_one_who_lies_there_and_make_a_known_face_new() {
    let mut scene = Scene::new(QUIET, vec2(4.2, 24.0), NORTH, &[(vec2(4.2, 23.0), NORTH)]);
    scene.world.people[1].health = 0.0;
    scene.world.people[1].mind = Mind::Down { dead: false };
    scene.world.people[1].fall = 1.0;
    let player = scene.world.players[0].as_mut().expect("one plays");
    player.wanted = true;
    let gun = player.arm;
    assert_eq!(scene.world.clothes(0), Some(Task::Dress { person: 1 }));
    scene.hold(Input::NONE.holding(SWAP), 120);
    assert!(scene.player().passes_for(Outfit::Guard) && !scene.player().wanted);
    assert_eq!(scene.player().arm, gun, "the same button changes no gun there");
    assert!(scene.world.people[1].clothes().is_none() && scene.world.clothes(0).is_none());
}

#[test]
fn the_lamp_kills_who_stands_under_it_and_no_one_calls_it_murder() {
    for way in ["winch", "shot"] {
        // The mark under the lamp, a guard who looks at him, and one of the two.
        let mut scene = Scene::new(QUIET, WINCH + vec2(0.0, -0.8), -NORTH, &[(vec2(31.8, 21.6), WEST)]);
        scene.world.people[0].pos = LAMP_AT;
        scene.world.people[0].stop = 1;
        assert_eq!(scene.world.task(0), Some(Task::Winch));
        if way == "winch" {
            scene.hold(Input::NONE.holding(USE), 60);
        } else {
            // A quiet shot at the chain, from farther than it is heard.
            let player = scene.world.players[0].as_mut().expect("one plays");
            (player.pos, player.arms[0], player.drawn) = (vec2(27.3, 27.6), Arm::new(0), true);
            player.heading = NORTH;
            scene.world.people.truncate(1);
            scene.hold(Input::NONE.holding(AIM), 40);
            let player = scene.world.players[0].as_mut().expect("one plays");
            let way = LAMP_AT.at_height(2.75) - player.camera(place(), &scene.world.leaves).0;
            (player.heading, player.tilt) = (way.ground().angle(), trig::atan2(way.z, way.ground().length()));
            scene.world.people[0].mind = Mind::Calm;
            scene.hold(Input::NONE.holding(AIM).holding(FIRE), 2);
        }
        scene.hold(Input::NONE, 60);
        assert_eq!(scene.world.traps.lamp, Lamp::Down, "{way}");
        assert!(scene.world.people[0].is_dead() && scene.world.tally.mishap, "{way}");
        scene.hold(Input::NONE, 60 * 6);
        assert!(scene.world.alarm.is_none() && scene.world.tally.found == 0, "{way}");
        assert!(scene.world.people.iter().skip(1).all(|person| !matches!(person.mind, Mind::Fight { .. })));
    }
}

#[test]
fn a_guard_grows_wise_to_rocks() {
    let mut scene = Scene::new(QUIET, vec2(4.0, 40.0), NORTH, &[(vec2(4.2, 14.0), NORTH)]);
    let mut goes = 0;
    for k in 0..7 {
        let at = vec2(4.2, 22.0 - (k % 2) as f32 * 9.0).at_height(0.6);
        scene.world.put_thing(Thing { gear: Gear::Rock, by: 0, at, vel: vec3(0.0, 0.0, -4.0), age: 0, still: None, left: 1 });
        scene.hold(Input::NONE, 20);
        goes += u32::from(matches!(scene.mind(1), Mind::Check { .. }));
        scene.hold(Input::NONE, 60 * 12);
    }
    assert_eq!(goes, 4, "after that it is only the wind");
}

/// One of those who come, at `at`, who knows of the player and fights.
fn comes(scene: &mut Scene, kind: Kind, at: Vec2) -> usize {
    use assassins::people::{Person, Role, stop};
    const ROUND: &[assassins::people::Stop] = &[stop(0.0, 0.0, 0.0, 1.0)];
    let mut heavy = Person::new(&Role { kind, look: 0, round: ROUND, from: 0, minds: None }, u8::MAX);
    let seen = scene.player().pos;
    (heavy.pos, heavy.heading, heavy.mind) = (at, (seen - at).angle(), Mind::Fight { seen: seen.at_height(0.0), ago: 0 });
    scene.world.people.push(heavy);
    scene.world.alarm = Some(1);
    scene.world.people.len() - 1
}

#[test]
fn a_shield_stops_what_comes_from_ahead_until_it_goes_to_pieces() {
    // In the street, face to face. A pistol does nothing to whoever is behind it.
    let mut scene = Scene::new(LOUD, vec2(20.0, 44.0), EAST, &[]).arm(1);
    let k = comes(&mut scene, Kind::Shield, vec2(29.0, 44.0));
    let shoot = |scene: &mut Scene, k: usize, shots: u32| {
        for _ in 0..shots {
            scene.aim_at(k);
            let player = scene.world.players[0].as_mut().expect("one plays");
            (player.health, player.arms[0].clip) = (100.0, 10);
            scene.hold(Input::NONE.holding(AIM).holding(FIRE), 1);
        }
    };
    let whole = scene.world.people[k].health;
    shoot(&mut scene, k, 3);
    assert!(scene.count(|event| matches!(event, Event::Blocked { .. })) >= 2);
    assert_eq!(scene.world.people[k].health, whole);
    // Enough of it, and the shield is gone and he is open for a moment.
    scene.world.people[k].shield = 1.0;
    shoot(&mut scene, k, 1);
    assert_eq!(scene.count(|event| matches!(event, Event::ShieldBroke { .. })), 1);
    assert!(scene.world.people[k].is_dazed() && !scene.world.people[k].shielded(vec2(20.0, 44.0)));
    shoot(&mut scene, k, 1);
    assert!(scene.world.people[k].health < whole);

    // A long rifle goes through it, and one behind him takes him by the neck.
    let mut scene = Scene::new(LOUD, vec2(20.0, 44.0), EAST, &[]).arm(5);
    let k = comes(&mut scene, Kind::Shield, vec2(29.0, 44.0));
    shoot(&mut scene, k, 1);
    assert!(scene.world.people[k].health < whole, "{}", scene.world.people[k].health);
    let mut scene = Scene::new(LOUD, vec2(20.0, 44.0), EAST, &[]);
    let k = comes(&mut scene, Kind::Shield, vec2(21.1, 44.0));
    assert_eq!(scene.world.task(0), Some(Task::Shove { person: k as u8 }));
    scene.world.people[k].heading = EAST;
    assert_eq!(scene.world.task(0), Some(Task::Subdue { person: k as u8 }));
}

#[test]
fn a_guard_takes_cover_ducks_and_comes_up_to_fire() {
    // Crates stand in the yard, a few steps from him.
    let mut scene = Scene::new(LOUD, vec2(53.8, 22.6), NORTH, &[(vec2(56.4, 13.0), -NORTH)]);
    scene.world.people[1].mind = Mind::Fight { seen: vec2(53.8, 22.6).at_height(0.0), ago: 0 };
    let (mut ducked, mut fired) = (0, 0);
    for _ in 0..900 {
        scene.world.players[0].as_mut().expect("one plays").health = 100.0;
        let before = scene.events.len();
        scene.hold(Input::NONE, 1);
        let guard = &scene.world.people[1];
        let at_cover = guard.cover.is_some_and(|cover| cover.ground().distance(guard.pos) < 0.3);
        if at_cover && guard.low > 0.8 {
            ducked += 1;
            let eye = scene.player().eye();
            assert!(!place().sees(eye, guard.pos.at_height(guard.tall() - 0.15), &scene.world.leaves), "he hides at {:?}", guard.pos);
        }
        fired += scene.events[before..].iter().filter(|event| at_cover && matches!(event, Event::Shot { by: None, .. })).count();
    }
    assert!(ducked > 60 && fired >= 3, "{ducked} steps down, {fired} shots");
}

#[test]
fn a_heavy_at_the_drill_stops_it_and_a_hand_starts_it_again() {
    let mut scene = Scene::new(LOUD, vec2(3.0, 44.0), EAST, &[]);
    scene.world.drill.on = true;
    let k = comes(&mut scene, Kind::Heavy, vec2(48.0, 11.6));
    scene.world.people[k].mind = Mind::Fight { seen: (SAFE + vec2(0.0, 0.7)).at_height(0.0), ago: 100 };
    scene.hold(Input::NONE, 400);
    assert_eq!(scene.count(|event| matches!(event, Event::DrillStopped)), 1);
    assert!(scene.world.drill.jammed);
    scene.world.people.truncate(1);
    let player = scene.world.players[0].as_mut().expect("one plays");
    (player.pos, player.heading) = (SAFE + vec2(0.0, 0.8), NORTH);
    assert_eq!(scene.world.task(0), Some(Task::Fix));
    scene.hold(Input::NONE.holding(USE), Task::Fix.takes() + 3);
    assert!(!scene.world.drill.jammed);
}

#[test]
fn those_who_come_throw_a_flash_at_one_who_hides_and_say_so() {
    // They saw the player go behind a car a moment ago.
    let hides = |heading: f32| {
        let mut scene = Scene::new(LOUD, vec2(18.0, 43.1), heading, &[]);
        scene.world.players[0].as_mut().expect("one plays").crouched = true;
        let k = comes(&mut scene, Kind::Heavy, vec2(18.0, 34.4));
        scene.world.people[k].flashes = 1;
        let mut blind = 0;
        for _ in 0..300 {
            scene.hold(Input::NONE, 1);
            blind = blind.max(scene.player().blind);
        }
        assert_eq!(scene.count(|event| matches!(event, Event::Tossed { .. })), 1);
        assert_eq!(scene.count(|event| matches!(event, Event::Flashed { .. })), 1);
        assert!(!scene.world.people[k].is_dazed(), "he knew to look away");
        blind
    };
    assert!(hides(NORTH) > 0 || hides(-NORTH) > 0, "one way or the other it is before their eyes");
    assert!(hides(NORTH) == 0 || hides(-NORTH) == 0, "and who turns from it sees on");
}

#[test]
fn with_the_lamps_out_a_guard_sees_half_as_far_and_one_goes_to_mend_it() {
    let spots = &place().spots;
    let before = spots.fuses + spots.fuses_out * 0.65;
    // One stands in the east gallery and looks at a player who runs there, eleven meters off.
    let sure = |dark: bool| {
        let mut scene = Scene::new(QUIET, vec2(42.4, 17.0), NORTH, &[(vec2(42.4, 28.0), NORTH)]).arm(1);
        if dark {
            scene.world.dark = assassins::dark::LASTS;
        }
        scene.hold(Input::NONE, 30);
        scene.world.people[1].notice[0]
    };
    assert!(sure(false) > 0.4 && sure(true) == 0.0, "{} and {}", sure(false), sure(true));

    let mut scene = Scene::new(QUIET, before, WEST, &[(vec2(56.0, 28.0), NORTH), (vec2(42.4, 28.0), NORTH)]);
    scene.world.people[1].heading = std::f32::consts::FRAC_PI_2;
    assert_eq!(scene.world.task(0), Some(Task::Fuses));
    scene.press(USE);
    scene.hold(Input::NONE.holding(USE), 60);
    assert!(scene.world.is_dark() && scene.count(|event| matches!(event, Event::PowerCut { .. })) == 1);
    assert!(matches!(scene.mind(1), Mind::Check { .. }) && scene.mind(2) == Mind::Calm, "the nearest goes, and he alone");
    // Out of his way, the lamps come on again once he is there.
    scene.world.players[0].as_mut().expect("one plays").pos = vec2(4.0, 40.0);
    scene.hold(Input::NONE, steps(25.0));
    assert!(!scene.world.is_dark() && scene.world.alarm.is_none(), "{} {:?} {:?}", scene.world.dark, scene.world.people[1].pos, scene.world.people[1].mind);
    assert_eq!(scene.count(|event| matches!(event, Event::PowerBack { .. })), 1);
}

#[test]
fn what_one_points_out_both_see_for_a_while() {
    let mut scene = Scene::new(QUIET, vec2(42.4, 28.0), NORTH, &[(vec2(42.4, 18.0), NORTH)]);
    scene.press(POINT);
    let ping = scene.world.pings[0].expect("something is pointed out");
    assert_eq!((ping.person, scene.world.pointed_at(&ping)), (Some(1), "guard"));
    assert!(scene.world.people[1].marked > 0);
    // Else the wall one looks at.
    scene.world.players[0].as_mut().expect("one plays").heading = WEST;
    scene.press(POINT);
    let ping = scene.world.pings[0].expect("something is pointed out");
    assert!(ping.person.is_none() && ping.at.x < 42.0, "{ping:?}");
    scene.hold(Input::NONE, steps(9.0));
    assert!(scene.world.pings[0].is_none());
}

#[test]
fn a_camera_sends_a_guard_until_it_is_dark_or_broken() {
    // In the staff corridor under the camera at its end, a guard two rooms away.
    let scene = || Scene::new(QUIET, vec2(33.0, 10.0), EAST, &[(vec2(46.0, 28.0), NORTH), (vec2(10.0, 28.0), NORTH)]);
    let mut seen = scene();
    seen.hold(Input::NONE, steps(12.0));
    let saw = seen.count(|event| matches!(event, Event::CameraSaw { .. }));
    assert!((1..=2).contains(&saw), "{saw}, {:?}", seen.world.lenses);
    assert_eq!(seen.count(|event| matches!(event, Event::Alarm)), 0, "it rings no bell");
    let mut dark = scene();
    dark.world.dark = assassins::dark::LASTS;
    dark.hold(Input::NONE, steps(12.0));
    assert_eq!(dark.count(|event| matches!(event, Event::CameraSaw { .. })), 0);
    // In the staff's clothes one belongs there.
    let mut staff = scene();
    staff.world.players[0].as_mut().expect("one plays").wears = Some(Outfit::Staff);
    staff.hold(Input::NONE, steps(12.0));
    assert_eq!(staff.count(|event| matches!(event, Event::CameraSaw { .. })), 0);
    // And a quiet shot is the end of it.
    let mut shot = scene().arm(0);
    shot.hold(Input::NONE.holding(AIM), 40);
    let lens = place().spots.cameras[0].at;
    for _ in 0..6 {
        let player = shot.world.players[0].as_mut().expect("one plays");
        let way = lens - player.camera(place(), &shot.world.leaves).0;
        (player.heading, player.tilt) = (way.ground().angle(), trig::atan2(way.z, way.ground().length()));
    }
    shot.hold(Input::NONE.holding(AIM).holding(FIRE), 2);
    assert!(shot.world.lenses[0].broken, "{:?}", shot.world.lenses);
}

#[test]
fn the_plan_is_up_while_it_is_held() {
    let mut world = World::new(5, Tuning { begin: true, ..Tuning::at_the_book() });
    let rows = |world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        d.commands().iter().filter(|command| command.tag.as_ref().is_some_and(|tag| tag.kind == "plan")).count()
    };
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    assert_eq!(rows(&world), 0);
    world.step_players(&[Input::NONE.holding(assassins::PLAN), Input::NONE], &mut Vec::new());
    assert!(rows(&world) > 100);
    // A pad has no button for it: there `reload` brings it up once held for a while.
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    assert_eq!(rows(&world), 0);
    for step in 1..=30u8 {
        world.step_players(&[Input::NONE.holding(assassins::RELOAD), Input::NONE], &mut Vec::new());
        assert_eq!(rows(&world) > 0, step >= assassins::plan::HELD, "{step}");
    }
}

#[test]
fn plates_stop_most_from_ahead_and_nothing_from_behind() {
    // The same shot, at one who faces it and at one who has turned from it.
    let harm = |away: bool| {
        let mut scene = Scene::new(LOUD, vec2(20.0, 44.0), EAST, &[]).arm(2);
        let k = comes(&mut scene, Kind::Plated, vec2(29.0, 44.0));
        scene.aim_at(k);
        let player = scene.world.players[0].as_mut().expect("one plays");
        (player.health, player.arms[0].clip) = (100.0, 10);
        if away {
            scene.world.people[k].heading = EAST;
        }
        let whole = scene.world.people[k].health;
        scene.hold(Input::NONE.holding(AIM).holding(FIRE), 1);
        whole - scene.world.people[k].health
    };
    let (ahead, behind) = (harm(false), harm(true));
    assert!(ahead > 0.0 && behind > ahead * 4.0, "{ahead} from ahead, {behind} from behind");
    // No one takes him by the neck, whichever way he looks.
    let mut scene = Scene::new(LOUD, vec2(20.0, 44.0), EAST, &[]);
    let k = comes(&mut scene, Kind::Plated, vec2(21.1, 44.0));
    scene.world.people[k].heading = EAST;
    assert_eq!(scene.world.task(0), Some(Task::Shove { person: k as u8 }));
}

#[test]
fn a_marksman_hits_who_stands_and_not_who_runs_or_hides() {
    // Under the balcony over the street, some way off.
    let begin = |at: Vec2| {
        let mut scene = Scene::new(LOUD, at, EAST, &[]);
        scene.world.alarm = Some(1);
        scene.world.waves = 3;
        scene
    };
    let shot = |event: &Event| matches!(event, Event::Shot { by: None, .. });
    let hurt = |event: &Event| matches!(event, Event::Hurt { .. });
    let mut stands = begin(vec2(22.0, 35.6));
    stands.hold(Input::NONE, steps(8.0));
    assert_eq!(stands.count(|event| matches!(event, Event::Marksman { .. })), 1);
    assert!(stands.count(|event| matches!(event, Event::Lined { seat: 0 })) >= 1);
    assert!(stands.count(shot) >= 1 && stands.count(hurt) >= 1, "{} {}", stands.count(shot), stands.count(hurt));

    // Along the street and back, and none finds its way.
    let mut runs = begin(vec2(10.0, 35.6));
    for leg in 0..6 {
        let player = runs.world.players[0].as_mut().expect("one plays");
        player.heading = if leg % 2 == 0 { EAST } else { WEST };
        runs.hold(Input { up: true, ..Input::NONE }.holding(assassins::RUN), 200);
    }
    assert_eq!(runs.count(|event| matches!(event, Event::Marksman { .. })), 1);
    assert_eq!(runs.count(hurt), 0);

    // Indoors there is no line, and no shot.
    let mut inside = begin(vec2(14.0, 30.0));
    inside.hold(Input::NONE, steps(12.0));
    assert_eq!(inside.count(shot), 0);
}

#[test]
fn a_shot_from_below_ends_the_marksman_for_a_while() {
    let mut scene = Scene::new(LOUD, vec2(22.0, 35.6), EAST, &[]).arm(2);
    scene.world.alarm = Some(1);
    scene.world.waves = 3;
    scene.hold(Input::NONE.holding(AIM), steps(5.5));
    let nest = place().spots.nests[usize::from(scene.world.marksman.as_ref().expect("one is there").nest)];
    for _ in 0..12 {
        for _ in 0..8 {
            let player = scene.world.players[0].as_mut().expect("one plays");
            let way = nest + vec3(0.0, 0.0, 0.9) - player.camera(place(), &scene.world.leaves).0;
            (player.heading, player.tilt) = (way.ground().angle(), trig::atan2(way.z, way.ground().length()));
            player.health = 100.0;
        }
        scene.hold(Input::NONE.holding(AIM).holding(FIRE), 1);
        scene.hold(Input::NONE.holding(AIM), 8);
    }
    assert_eq!(scene.count(|event| matches!(event, Event::MarksmanDown { by: 0 })), 1);
    assert!(scene.world.lined(0).is_none());
    scene.hold(Input::NONE, steps(20.0));
    assert_eq!(scene.count(|event| matches!(event, Event::Marksman { .. })), 1);
}

#[test]
fn a_guard_gets_free_when_the_one_who_holds_him_is_shot_down() {
    let mut scene = Scene::new(QUIET, vec2(10.0, 40.0), NORTH, &[(vec2(10.0, 39.1), NORTH), (vec2(16.0, 40.0), WEST)]);
    scene.hold(Input::NONE.holding(USE), 10);
    assert_eq!(scene.mind(1), Mind::Held { by: 0 });
    scene.world.players[0].as_mut().expect("one plays").health = 1.0;
    scene.world.people[2].mind = Mind::Fight { seen: vec2(10.0, 40.0).at_height(0.0), ago: 0 };
    for _ in 0..90 {
        scene.hold(Input::NONE.holding(USE), 1);
        if !scene.player().is_up() {
            assert!(!matches!(scene.mind(1), Mind::Held { .. }), "he is held by one who lies there");
            return;
        }
    }
    panic!("no one shot");
}

#[test]
fn when_the_last_of_a_thing_is_gone_the_hand_goes_to_what_there_is() {
    let mut scene = Scene::new(LOUD, vec2(54.0, 12.0), NORTH, &[]).has(Gear::Flash);
    scene.world.players[0].as_mut().expect("one plays").belt[1].left = 1;
    scene.hold(Input::NONE.holding(GEAR), 6);
    scene.hold(Input::NONE, 10);
    assert_eq!((scene.player().belt[1].left, scene.player().pick), (0, 1), "it is still in the air");
    scene.hold(Input::NONE, 40);
    assert_eq!(scene.player().pick, 0);
}

#[test]
fn the_button_for_the_other_gun_stays_that_beside_a_body_in_a_fight() {
    let mut scene = Scene::new(LOUD, vec2(54.0, 12.0), NORTH, &[(vec2(54.0, 11.2), NORTH)]);
    scene.world.people[1].put_down(true, vec2(54.0, 12.0));
    scene.hold(Input::NONE, 80);
    assert!(scene.world.clothes(0).is_some(), "before the bell they are worth having");
    scene.world.alarm = Some(0);
    assert_eq!(scene.world.clothes(0), None);
}

#[test]
fn a_player_is_told_what_a_shot_of_theirs_did() {
    use assassins::player::Felt;
    let shoot = |gun: u8, health: f32, head: bool| {
        let mut scene = Scene::new(LOUD, vec2(54.0, 12.0), NORTH, &[(vec2(54.0, 7.0), NORTH)]).arm(gun);
        scene.world.people[1].health = health;
        scene.hold(Input::NONE.holding(AIM), 30);
        scene.aim_at(1);
        if head {
            let player = scene.world.players[0].as_mut().expect("one plays");
            player.tilt += 0.09;
        }
        scene.hold(Input::NONE.holding(AIM).holding(FIRE), 1);
        (scene.player().felt.map(|(felt, _)| felt), scene.world.people[1].jolt > 0)
    };
    assert_eq!(shoot(2, 900.0, false), (Some(Felt::Hit), true));
    assert_eq!(shoot(2, 1.0, false), (Some(Felt::Killed), false));
}

#[test]
fn a_jammer_does_not_call_the_same_wave_again() {
    let mut scene = Scene::new(LOUD, vec2(54.0, 12.0), NORTH, &[]);
    scene.world.alarm = Some(assassins::pages::WAVE_EVERY / 2);
    scene.world.jam = 90;
    scene.hold(Input::NONE, 100);
    assert!(scene.world.waves <= 1, "{} waves", scene.world.waves);
}

/// What one guard has found is no news to the next until it is told.
#[test]
fn a_body_that_was_found_still_wakes_the_next_guard() {
    let mut scene = Scene::new(QUIET, vec2(6.0, 38.0), NORTH, &[(vec2(6.0, 26.0), NORTH), (vec2(6.0, 21.0), NORTH)]);
    scene.world.people[2].put_down(false, vec2(6.0, 26.0));
    scene.world.people[2].found = true;
    scene.hold(Input::NONE, 20);
    assert!(matches!(scene.mind(1), Mind::Fight { .. }), "{:?}", scene.mind(1));
}

#[test]
fn a_bag_of_rounds_takes_none_away() {
    let mut scene = Scene::new(LOUD, vec2(54.3, 21.6), std::f32::consts::PI, &[]);
    let player = scene.world.players[0].as_mut().expect("one plays");
    player.arms = vec![Arm { gun: 2, clip: 30, spare: 150 }, Arm { gun: 1, clip: 2, spare: 0 }];
    let bag = Pouch::full(Gear::Rounds).gear;
    scene.world.things.push(Thing { gear: bag, by: 0, at: vec3(53.6, 21.6, 0.0), vel: Vec3::ZERO, age: 0, still: Some(0), left: 4 });
    scene.hold(Input::NONE.holding(USE), 120);
    assert_eq!(scene.player().arms[0].spare, 150);
    assert!(scene.player().arms[1].spare > 0);
}
