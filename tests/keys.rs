//! The buttons on the screen of a page: each beside what it works, for a keyboard and
//! for a gamepad, none over anything written there, and the bar only for a moment.

use assassins::gear::{Gear, Pouch};
use assassins::plan::HELD;
use assassins::{Phase, Tuning, World};
use engine::buttons::{Device, Names};
use engine::prelude::*;

/// A loud page, whose kit has two guns.
const LOUD: u8 = 1;

/// A page a moment after it is begun.
fn on(page: u8) -> World {
    let tuning = Tuning { page, begin: true, ..Tuning::at_the_book() };
    let mut runner = Run::<World>::new(1, tuning, Script::parse_for::<World>("up:1 wait:30").expect("a script")).runner();
    runner.run_to(31);
    let world = runner.state().clone();
    assert_eq!(world.phase, Phase::On);
    world
}

/// The first player, for a test to put where it wants them.
fn first(world: &mut World) -> &mut assassins::player::Player {
    world.players[0].as_mut().expect("someone plays")
}

fn drawn(world: &World) -> DrawList {
    let mut d = DrawList::new();
    world.draw_seat(0, &mut d);
    d
}

/// The marks of the buttons drawn by themselves, from the left.
fn marks(world: &World) -> Vec<String> {
    let mut marks: Vec<(f32, String)> = (drawn(world).tagged("key"))
        .filter_map(|command| match &command.op {
            Op::Button { pos, text, .. } => Some((pos.x, text.clone())),
            _ => None,
        })
        .collect();
    marks.sort_by(|a, b| a.0.total_cmp(&b.0));
    marks.into_iter().map(|(_, text)| text).collect()
}

/// What the buttons show on a device, from the left, a mouse as its button's name.
fn shown(world: &World, device: Device) -> Vec<String> {
    let names = Names::begin(World::ACTIONS, device);
    let marks = marks(world).into_iter().map(|mark| names.named(&mark).trim().to_string());
    marks.filter(|shown| shown != "--").collect()
}

/// The words of the bar at the foot, if it is there.
fn bar(world: &World) -> String {
    let words = drawn(world).commands().iter().filter_map(|command| match &command.op {
        Op::Text { pos, text, .. } if pos.y == 351.0 => Some(text.clone()),
        _ => None,
    }).collect::<Vec<_>>();
    words.join(" ")
}

/// Where each button stands, and each line of text at the foot of the picture.
fn boxes(world: &World, device: Device) -> (Vec<Rect>, Vec<Rect>) {
    let names = Names::begin(World::ACTIONS, device);
    let of_text = |pos: Vec2, text: &str| Rect::new(pos.x, pos.y, names.shown_len(text) as f32 * 8.0, 8.0);
    let list = drawn(world);
    let mut keys = Vec::new();
    for command in list.tagged("key") {
        let mut one = DrawList::new();
        if let Op::Button { pos, text, look } = &command.op {
            one.button(*pos, text.as_str(), look);
        }
        one.name_marks(&names);
        let of = one.commands().iter().map(|command| match &command.op {
            Op::Rect { rect, .. } => *rect,
            Op::Text { pos, text, .. } => of_text(*pos, text),
            op => panic!("a button is no {}", op.name()),
        });
        keys.extend(of.reduce(|a, b| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            Rect::new(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
        }));
    }
    let mut others: Vec<Rect> = (list.tagged("hud"))
        .filter_map(|command| match &command.op {
            Op::Text { pos, text, .. } if pos.y > 280.0 => Some(of_text(*pos, text)),
            _ => None,
        })
        .collect();
    // The squares of the belt and the bar.
    others.extend((0..5).map(|k| Rect::new(488.0 + k as f32 * 29.0, 328.0, 26.0, 17.0)));
    if !bar(world).is_empty() {
        others.push(Rect::new(0.0, 349.0, 640.0, 11.0));
    }
    (keys, others)
}

#[test]
fn each_gun_and_piece_of_gear_has_its_button_and_the_bar_is_gone() {
    let mut world = on(LOUD);
    first(&mut world).pick = 0;
    assert_eq!(first(&mut world).arms.len(), 2);
    assert_eq!(world.suggests(0).filter(|&k| k != 0), None);
    assert_eq!(bar(&world), "");
    let mut keys = shown(&world, Device::Keyboard);
    keys.sort();
    assert_eq!(keys, ["1", "2", "3", "4", "5", "G", "LMB"]);
    // A pad has none for a place: the other gun has the one that changes to it, and
    // the next place on the belt the one that goes on to it.
    let mut keys = shown(&world, Device::Pad);
    keys.sort();
    assert_eq!(keys, ["A", "LB", "RS", "RT"]);
}

#[test]
fn what_would_help_has_the_button_that_takes_it_out() {
    let mut world = on(LOUD);
    let player = first(&mut world);
    // The medkit, in the last place whatever the kit has.
    player.belt[1] = Pouch { gear: Gear::Smoke, ..player.belt[1] };
    player.belt[2] = Pouch { gear: Gear::Medkit, left: 1 };
    (player.pick, player.health, player.hurt) = (0, 20.0, 200);
    assert_eq!((world.suggests(0), world.next_pick(0)), (Some(2), Some(2)));
    let marks = marks(&world);
    assert_eq!(marks.last().map(String::as_str), Some("{a}"), "{marks:?}");
    // Once it is in hand its place has its own again.
    first(&mut world).pick = 2;
    assert_eq!(self::marks(&world).last().map(String::as_str), Some("{slot_5}"));
}

#[test]
fn the_place_shown_for_a_is_the_one_it_takes_out() {
    for pick in 0..3 {
        let mut world = on(LOUD);
        first(&mut world).pick = pick;
        let next = world.next_pick(0);
        let mut events = Vec::new();
        world.step(&Input { a: true, ..Input::NONE }, &mut events);
        let now = usize::from(first(&mut world).pick);
        assert_eq!(now, next.unwrap_or(usize::from(pick)), "from {pick}");
    }
}

#[test]
fn the_bar_is_there_for_what_holds_a_moment_and_under_the_plan() {
    let mut world = on(0);
    assert_eq!(bar(&world), "");
    first(&mut world).wind = 10;
    assert!(bar(&world).contains("let go to throw"), "{}", bar(&world));
    first(&mut world).wind = 0;
    first(&mut world).dragging = Some(0);
    assert_eq!(bar(&world), "{use} let go");
    assert!(!marks(&world).iter().any(|mark| mark == "{fire}" || mark == "{gear}"));
    first(&mut world).dragging = None;
    // Every button with no place of its own is under the plan, none left out.
    world.plans[0] = HELD;
    let bar = bar(&world);
    for mark in ["{aim}", "{reload}", "{crouch}", "{run}", "{a}", "{draw}"] {
        assert!(bar.contains(mark), "{mark} in {bar}");
    }
    let names = Names::begin(World::ACTIONS, Device::Pad);
    assert!(names.shown_len(&bar) < 79 && !names.named(&bar).contains("--"), "{bar}");
    // The line that tells of it names a button on a pad too, which has none for it.
    assert_eq!(names.named("hold {plan|reload}"), "hold RB ");
}

#[test]
fn no_button_stands_on_anything_written_or_off_the_picture() {
    for page in 0..assassins::pages::PAGES.len() as u8 {
        for pick in 0..3 {
            for (wind, dragging) in [(0, None), (10, None), (0, Some(0))] {
                let mut world = on(page);
                let player = first(&mut world);
                (player.pick, player.wind, player.dragging) = (pick, wind, dragging);
                for arm in 0..first(&mut world).arms.len() {
                    first(&mut world).arm = arm as u8;
                    for device in [Device::Keyboard, Device::Pad] {
                        let (keys, others) = boxes(&world, device);
                        assert!(!keys.is_empty(), "page {page}: {}", keys.len());
                        for (k, key) in keys.iter().enumerate() {
                            let in_it = key.x >= 0.0 && key.right() <= 640.0 && key.bottom() <= 360.0;
                            assert!(in_it, "page {page}, {device:?}: {key:?}");
                            let over = others.iter().chain(&keys[k + 1..]).find(|other| other.overlaps(*key));
                            assert_eq!(over, None, "page {page}, place {pick}, {device:?}: {key:?}");
                        }
                    }
                }
            }
        }
    }
}
