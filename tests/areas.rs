//! Who may be where, and how it is told: the sign goes by the rules, the ways in are all
//! found, each kind is told by its shape and its words and not by its color alone.

use assassins::areas::{Area, Stood};
use assassins::look::Outfit;
use assassins::pages::PAGES;
use assassins::place::{Ground, Room, place};
use assassins::plan::HELD;
use assassins::{Tuning, World};
use engine::prelude::*;

const PLACES: [Ground; 4] = [Ground::Halden, Ground::Pier, Ground::Lodge, Ground::Opera];

/// A page a moment after it is begun, the first player at `at`, headed so, in `wears`.
fn stands(page: u8, at: Vec2, heading: f32, wears: Option<Outfit>) -> World {
    let mut world = World::new(1, Tuning { page, begin: true, ..Tuning::at_the_book() });
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    let player = world.players[0].as_mut().expect("someone plays");
    (player.pos, player.heading, player.wears) = (at, heading, wears);
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    world
}

/// What is written on the sign and beside it.
fn written(world: &World) -> Vec<String> {
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.tagged("area").filter_map(|command| if let Op::Text { text, .. } = &command.op { Some(text.clone()) } else { None }).collect()
}

const HALL: Vec2 = vec2(30.0, 14.0);
const CORRIDOR: Vec2 = vec2(30.0, 10.2);
const OFFICE: Vec2 = vec2(16.0, 10.4);
const NORTH: f32 = -std::f32::consts::FRAC_PI_2;
const WEST: f32 = std::f32::consts::PI;

#[test]
fn it_is_what_the_rules_say_in_every_room_and_all_clothes() {
    let mut world = stands(0, HALL, NORTH, None);
    for page in &PAGES {
        for (room, _) in PLACES.iter().flat_map(|ground| place(*ground).rooms()) {
            for wears in [None, Some(Outfit::Staff), Some(Outfit::Docker), Some(Outfit::Guard)] {
                let player = world.players[0].as_mut().expect("someone plays");
                player.wears = wears;
                let area = Area::of(player, page, room);
                assert_eq!(area == Area::Open, !player.trespasses(page, room), "{room:?} in {wears:?}");
                // The words on the sign are true: whose clothes pass there.
                let passes = |player: &mut assassins::player::Player, outfit| {
                    player.wears = Some(outfit);
                    !player.trespasses(page, room)
                };
                if wears.is_none() && area != Area::Open {
                    assert!(passes(player, Outfit::Guard), "{room:?}");
                    assert_eq!(passes(player, Outfit::Staff), area == Area::Staff, "{room:?}");
                }
            }
        }
    }
}

#[test]
fn the_sign_goes_by_the_room_and_the_clothes() {
    let says = |at, wears| written(&stands(0, at, 0.0, wears))[0].clone();
    assert_eq!(says(HALL, None), "PUBLIC");
    assert_eq!(says(CORRIDOR, None), "STAFF ONLY");
    assert_eq!(says(OFFICE, None), "PRIVATE");
    assert_eq!(says(CORRIDOR, Some(Outfit::Staff)), "YOU PASS: STAFF");
    assert_eq!(says(OFFICE, Some(Outfit::Staff)), "PRIVATE");
    assert_eq!(says(OFFICE, Some(Outfit::Guard)), "YOU PASS: GUARD");
}

#[test]
fn it_says_more_for_a_while_and_counts_from_when_one_came_in() {
    let mut world = stands(0, CORRIDOR, 0.0, Some(Outfit::Guard));
    assert_eq!(world.areas[0].area, Area::Open);
    world.players[0].as_mut().expect("someone plays").wears = None;
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    assert_eq!(world.areas[0], Stood { area: Area::Staff, since: 0 });
    assert!(written(&world).iter().any(|line| line.contains("staff and guard clothes")), "{:?}", written(&world));
    world.areas[0].since = 600;
    assert!(!written(&world).iter().any(|line| line.contains("clothes")), "{:?}", written(&world));
}

#[test]
fn a_way_in_is_told_of_before_one_is_through_it() {
    // At the staff's door, headed for it and away from it, and in clothes that pass.
    let at = vec2(30.0, 13.6);
    assert_eq!(stands(0, at, NORTH, None).ahead(0), Some((Area::Staff, Room::Corridor)));
    assert_eq!(stands(0, at, -NORTH, None).ahead(0), None);
    assert_eq!(stands(0, at, NORTH, Some(Outfit::Guard)).ahead(0), None);
    // Among the staff the office is still ahead, and what is public is not told of.
    let door = vec2(21.6, 10.3);
    assert_eq!(stands(0, door, WEST, Some(Outfit::Staff)).ahead(0), Some((Area::Private, Room::Office)));
    assert_eq!(stands(0, vec2(30.0, 10.6), -NORTH, None).ahead(0), None);
}

#[test]
fn once_the_bell_goes_it_is_no_matter() {
    let mut world = stands(0, CORRIDOR, 0.0, None);
    world.alarm = Some(10);
    assert_eq!(world.area(0), None);
    assert!(written(&world).is_empty());
}

#[test]
fn every_door_between_two_rooms_is_a_way_and_each_way_can_be_walked() {
    for ground in PLACES.into_iter().chain((0..assassins::training::COUNT as u8).map(Ground::Room)) {
        let place = place(ground);
        for door in &place.doors {
            let off = if door.across { vec2(0.0, 0.6) } else { vec2(0.6, 0.0) };
            let on = |off: Vec2| (door.middle() + off).at_height(door.z);
            let sides = [place.room(on(off * -1.0)), place.room(on(off))];
            let found = place.ways().iter().any(|way| way.z == door.z && way.middle().distance(door.middle()) < 0.5 && way.rooms == sides);
            assert!(sides[0] == sides[1] || found, "{ground:?}: {} between {sides:?}", door.name);
        }
        for way in place.ways() {
            let off = if way.across { vec2(0.0, 0.5) } else { vec2(0.5, 0.0) };
            let on = |off: Vec2| (way.middle() + off).at_height(way.z);
            assert!(place.walks(on(off * -1.0), on(off)), "{ground:?}: {way:?}");
            assert_eq!([place.room(on(off * -0.3)), place.room(on(off * 0.3))], way.rooms, "{ground:?}");
        }
    }
}

#[test]
fn the_ways_in_have_their_signs_until_the_clothes_pass() {
    let signs = |wears| {
        let mut d = DrawList::new();
        stands(0, HALL, NORTH, wears).draw(&mut d);
        d.check_scenes().expect("they can be drawn");
        d.tagged("way").count()
    };
    assert!(signs(None) > signs(Some(Outfit::Staff)), "the staff's clothes open some of them");
    assert!(signs(Some(Outfit::Staff)) > 0, "but not the office");
    assert_eq!(signs(Some(Outfit::Guard)), 0);
}

/// How bright a color is seen, 0 to 1.
fn bright(color: Color) -> f32 {
    (0.2126 * f32::from(color.r) + 0.7152 * f32::from(color.g) + 0.0722 * f32::from(color.b)) / 255.0
}

/// One who sees no red or no green still has the name, the shape and the line round the
/// picture, and the two that are shut are far apart in brightness as well.
#[test]
fn no_kind_is_told_by_its_color_alone() {
    let kinds = [Area::Open, Area::Staff, Area::Private];
    let shape = |area: Area| {
        let mut d = DrawList::new();
        area.mark(&mut d, vec2(50.0, 50.0), 6.0);
        d.commands().iter().map(|command| command.op.name()).collect::<Vec<_>>()
    };
    for (k, a) in kinds.into_iter().enumerate() {
        for b in kinds.into_iter().skip(k + 1) {
            assert_ne!(a.name(), b.name());
            assert_ne!(shape(a), shape(b));
        }
    }
    assert!(bright(Area::Staff.color()) > bright(Area::Private.color()) + 0.3);
}

#[test]
fn the_plan_has_all_three_and_says_which_is_which() {
    let mut world = stands(0, HALL, NORTH, None);
    world.plans[0] = HELD;
    let mut d = DrawList::new();
    world.draw(&mut d);
    let has = |words: &str| d.tagged("plan").any(|command| matches!(&command.op, Op::Text { text, .. } if text == words));
    assert!(has("public") && has("staff only") && has("private"));
}
