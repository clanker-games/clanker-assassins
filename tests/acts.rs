//! What people are seen to do: every move is one a body can make, and each thing the
//! rules have someone at has its own.

use assassins::acts::Act;
use assassins::climbs::{Climb, Grasp, Move};
use assassins::figure::{ARMS, Body, CHEST, CM, HEAD, Hold, LEGS, Load, Pose, REST, Stance, pose};
use assassins::pages::PAGES;
use assassins::people::{Kind, Mind, Person};
use assassins::pings::{Ping, STAYS};
use assassins::place::M;
use assassins::player::{Doing, Task};
use assassins::{Case, Tuning, World};
use engine::prelude::*;

fn open(page: u8) -> World {
    let mut world = World::new(3, Tuning { page, begin: true, ..Tuning::at_the_book() });
    for _ in 0..5 {
        world.step_players(&[Input::NONE, Input::NONE], &mut Vec::new());
    }
    world
}

fn floor(_: Vec3, to: Vec3, thick: f32) -> Option<(Vec3, Vec3)> {
    (to.z < thick).then(|| (vec3(to.x, to.y, thick), vec3(0.0, 0.0, 1.0)))
}

/// The act a seat is seen at, by the rules as they stand.
fn act_of(world: &World, seat: usize) -> Act {
    world.stance_of(seat).expect("a player").act
}

fn first(world: &World, is: impl Fn(&Person) -> bool) -> usize {
    world.people.iter().position(is).expect("one of them")
}

/// All of someone near their place, their limbs as long as they are.
fn holds_together(pose: &Pose, of: &str) {
    for joint in &pose.joints {
        assert!(joint.at.is_finite() && joint.turn.fixed_matrix().is_some(), "{of}");
        assert!(joint.at.length() < 22.0, "{of}: {:?}", joint.at);
    }
    for first in ARMS.into_iter().chain(LEGS) {
        for (a, b) in [(first, first + 1), (first + 1, first + 2)] {
            let long = (REST[b].at - REST[a].at).length() * CM;
            let is = (pose.joints[b].at - pose.joints[a].at).length();
            assert!((is - long).abs() < 0.06, "{} is {is}, not {long}: {of}", REST[a].name);
        }
    }
}

#[test]
fn every_act_is_one_a_body_can_do() {
    for act in Act::ALL {
        for load in [Load::Nothing, Load::Bag, Load::Case] {
            for k in 0..=20 {
                let place = vec3(45.0, 0.0, 95.0);
                let s = Stance { heading: 0.3 * k as f32, act, done: k as f32 / 20.0, load, place, ..Stance::STILL };
                let seen = pose(&s, k as f32 * 0.31);
                let of = format!("{act:?} with {load:?} at {}", s.done);
                holds_together(&seen, &of);
                // Nothing goes through the floor.
                assert!(seen.joints.iter().all(|joint| joint.at.z > -0.6), "{of}");
            }
        }
    }
}

#[test]
fn no_two_acts_look_alike() {
    // Where the hands, the head and the feet are, a few times on the way through.
    let marks = |act: Act| -> Vec<Vec3> {
        (0..=4)
            .flat_map(|k| {
                let s = Stance { act, done: k as f32 / 4.0, place: vec3(45.0, 0.0, 95.0), ..Stance::STILL };
                let seen = pose(&s, 0.6 * k as f32);
                [ARMS[0] + 2, ARMS[1] + 2, HEAD, LEGS[0] + 2, LEGS[1] + 2].map(|bone| seen.joints[bone].at)
            })
            .collect()
    };
    let all: Vec<_> = Act::ALL.into_iter().map(|act| (act, marks(act))).collect();
    for (k, (act, one)) in all.iter().enumerate() {
        for (other, two) in &all[..k] {
            let apart = one.iter().zip(two).map(|(a, b)| (*a - *b).length()).fold(0.0, f32::max);
            assert!(apart > 3.0 * CM, "{act:?} is {other:?}: {}", apart / CM);
        }
    }
}

#[test]
fn a_hand_on_anything_is_seen_at_it() {
    let tasks = [
        (Task::Revive { seat: 1 }, Act::Revive),
        (Task::Subdue { person: 1 }, Act::Choke),
        (Task::Shove { person: 1 }, Act::Shove),
        (Task::Pick { door: 0 }, Act::Pick),
        (Task::Drill, Act::Drill),
        (Task::Fix, Act::Fix),
        (Task::Take, Act::Take),
        (Task::Lift, Act::Lift),
        (Task::Light { fire: 0 }, Act::Light),
        (Task::Grab { person: 1 }, Act::Grab),
        (Task::Drop, Act::Drop),
        (Task::Hide { bin: 0 }, Act::Hide),
        (Task::Arm { drop: 0 }, Act::Arm),
        (Task::Fill { thing: 0 }, Act::Fill),
        (Task::Finish { person: 1 }, Act::Finish),
        (Task::Dress { person: 1 }, Act::Dress),
        (Task::Tin, Act::Tin),
        (Task::Pour, Act::Pour),
        (Task::Winch, Act::Winch),
        (Task::Fuses, Act::Fuses),
        (Task::Push { person: 1 }, Act::Push),
        (Task::Force { pane: 0 }, Act::Force),
        (Task::Pull { person: 1 }, Act::Pull),
    ];
    let mut world = open(0);
    for (task, act) in tasks {
        let player = world.players[0].as_mut().expect("a player");
        player.drawn = true;
        player.doing = Some(Doing { task, held: 1 });
        let s = world.stance_of(0).expect("a player");
        assert_eq!(s.act, act, "{task:?}");
        assert!((0.0..=1.0).contains(&s.done), "{task:?}: {}", s.done);
        // The gun is put away for it.
        assert!(s.hold == Hold::Nothing || act.spares_guns(), "{task:?}");
    }
}

#[test]
fn what_a_player_does_beside_that_is_seen_too() {
    let base = open(0);
    let with = |change: &dyn Fn(&mut World)| {
        let mut world = base.clone();
        change(&mut world);
        act_of(&world, 0)
    };
    fn one(world: &mut World) -> &mut assassins::player::Player {
        world.players[0].as_mut().expect("a player")
    }
    assert_eq!(with(&|_| {}), Act::None);
    assert_eq!(with(&|world| one(world).mend = 40), Act::Mend);
    assert_eq!(with(&|world| one(world).stoops = 12), Act::Stoop);
    assert_eq!(with(&|world| one(world).blind = 40), Act::Blind);
    assert_eq!(with(&|world| one(world).health = 20.0), Act::Hurt);
    assert_eq!(with(&|world| one(world).dragging = Some(1)), Act::Drag);
    assert_eq!(with(&|world| one(world).rise = -4.0), Act::Fall);
    assert_eq!(with(&|world| one(world).rise = -12.0), Act::Flail);
    assert_eq!(with(&|world| world.plans[0] = assassins::plan::HELD), Act::Plan);
    let reloads = |world: &mut World| (one(world).drawn, one(world).reload) = (true, 20);
    assert!(matches!(with(&reloads), Act::Reload | Act::ReloadLong | Act::LoadOne));
    for (friend, act) in [(false, Act::Point), (true, Act::Beckon)] {
        assert_eq!(with(&|world| world.pings[0] = Some(Ping { at: vec3(1.0, 1.0, 1.0), person: None, friend, left: STAYS - 10 })), act);
    }
    let over = |way: Move, high: f32, ago: u32| {
        with(&|world| {
            let from = one(world).at();
            let to = from + vec3(1.0, 0.0, if way == Move::Mount { high } else { 0.0 });
            one(world).climb = Some(Climb { from, to, ago, takes: 40, way, peak: from.z + high, grip: None, on: None });
        })
    };
    assert_eq!(over(Move::Sill, 0.9, 10), Act::Sill);
    assert_eq!(over(Move::Vault, 0.9, 10), Act::Vault);
    assert_eq!(over(Move::Vault, 2.2, 10), Act::Scale);
    assert_eq!(over(Move::Mount, 1.0, 10), Act::MountLow);
    assert_eq!(over(Move::Mount, 2.2, 10), Act::MountHigh);
    assert_eq!(over(Move::Lower, 0.0, 4), Act::Over);
    assert_eq!(over(Move::Lower, 0.0, 30), Act::Lower);
    assert_eq!(over(Move::Leap, 0.0, 10), Act::Leap);
}

#[test]
fn what_people_are_at_is_seen_on_them() {
    let base = open(0);
    let guard = first(&base, |person| person.kind == Kind::Guard);
    let guest = first(&base, |person| person.kind == Kind::Guest);
    let of = |k: usize, change: &dyn Fn(&mut World)| {
        let mut world = base.clone();
        world.people[k].speed = 0.0;
        change(&mut world);
        world.person_seen(k).0.act
    };
    let at = base.people[guard].at();
    let far = at + vec3(5.0, 0.0, 0.0);
    let mind = |k: usize, mind: Mind| of(k, &|world| world.people[k].mind = mind);
    assert_eq!(mind(guard, Mind::Dazed { from: at, left: 60, fights: false }), Act::Dazed);
    assert_eq!(mind(guard, Mind::Answer { left: 100 }), Act::Phone);
    assert_eq!(mind(guard, Mind::Look { at: far, left: 100 }), Act::Listen);
    assert_eq!(mind(guard, Mind::Check { at, left: 100 }), Act::Search);
    assert_eq!(mind(guard, Mind::Held { by: 0 }), Act::Held);
    assert_eq!(mind(guest, Mind::Flee { to: far }), Act::Panic);
    assert!(matches!(mind(guest, Mind::Cower), Act::CowerHead | Act::CowerEars | Act::CowerBegs));
    assert_eq!(mind(guard, Mind::Down { dead: true }), Act::None);
    assert_ne!(mind(guard, Mind::Calm), Act::None, "a guard who stands about does something");
    assert_ne!(mind(guest, Mind::Calm), Act::None, "a guest who stands about does something");
    let walks = |world: &mut World| (world.people[guard].mind, world.people[guard].speed) = (Mind::Check { at: far, left: 100 }, 1.2);
    assert_eq!(of(guard, &walks), Act::Wary);
    assert_eq!(of(guard, &|world| world.people[guard].drowsy = Some(80)), Act::Drowsy);
    assert_eq!(of(guest, &|world| world.people[guest].sick = Some(80)), Act::Sick);
    let calls = |world: &mut World| {
        world.people[guard].mind = Mind::Fight { seen: far, ago: 5 };
        world.people[guard].calling = Some(30);
    };
    assert_eq!(of(guard, &calls), Act::Radio);
    // One of theirs lies there.
    let finds = |world: &mut World| {
        world.people[guest].mind = Mind::Down { dead: true };
        (world.people[guest].pos, world.people[guest].z) = (at.ground(), at.z);
        world.people[guard].mind = Mind::Check { at, left: 100 };
    };
    assert_eq!(of(guard, &finds), Act::Shock);
    // The lights are out, and they are at the box.
    let spots = base.ground().spots;
    let dark = |world: &mut World| {
        let by = spots.fuses.at_height(spots.high.fuses);
        (world.people[guard].pos, world.people[guard].z) = (by.ground() + vec2(0.8, 0.0), by.z);
        world.people[guard].mind = Mind::Check { at: by, left: 100 };
        world.dark = 600;
    };
    assert_eq!(of(guard, &dark), Act::Switches);
}

#[test]
fn a_heavy_puts_a_fire_out_with_his_feet() {
    let (mut world, k) = (0..PAGES.len() as u8)
        .find_map(|page| {
            let world = open(page);
            let k = world.papers().next().map(|(k, ..)| k)?;
            Some((world, k))
        })
        .expect("a page with papers to burn");
    let foot = world.papers().nth(k).expect("a box").1.foot();
    let heavy = &mut world.people[1];
    (heavy.kind, heavy.mind, heavy.speed) = (Kind::Heavy, Mind::Fight { seen: foot, ago: 100 }, 0.0);
    (heavy.pos, heavy.z, heavy.hidden) = (foot.ground(), foot.z, false);
    assert_ne!(world.person_seen(1).0.act, Act::Stamp);
    world.fires[k].lit = true;
    assert_eq!(world.person_seen(1).0.act, Act::Stamp);
}

#[test]
fn a_body_goes_on_after_a_shove_and_a_fall_and_grows_restless() {
    let mut body = Body::new(Vec3::ZERO, 0.0, 0);
    let mut step = |s: Stance, times: u32| {
        for _ in 0..times {
            body.step(&s, Vec3::ZERO, None, &floor);
        }
        body.act(&s).0
    };
    let still = Stance { fidgets: true, ..Stance::STILL };
    step(Stance { act: Act::Shove, done: 0.9, ..still }, 6);
    assert_eq!(step(still, 4), Act::Shoved);
    assert_eq!(step(still, 60), Act::None);
    step(Stance { act: Act::Fall, done: 0.5, ..still }, 10);
    assert_eq!(step(still, 4), Act::Land);
    assert_eq!(step(still, 60), Act::None);
    assert!(matches!(step(still, 440), Act::Neck | Act::Checks | Act::Cuffs));
    // And whoever has something to do has no time for it.
    assert_eq!(step(Stance { speed: 1.4, ..still }, 2), Act::None);
}

#[test]
fn a_bag_is_on_the_back_of_who_carries_it_on_any_floor() {
    let page = (0..PAGES.len() as u8).find(|page| open(*page).cases.len() > 1).expect("a page with bags");
    for high in [0.0, 4.0] {
        let mut world = open(page);
        world.cases[0] = Case::With { seat: 0 };
        let player = world.players[0].as_mut().expect("a player");
        player.z += high;
        assert_eq!(world.stance_of(0).expect("a player").load, Load::Bag);
        let player = world.players[0].as_ref().expect("a player");
        let s = world.stance_of(0).expect("a player");
        let chest = player.body.pose(&s, player.at()).joints[CHEST].at + player.at() * M;
        let mut d = DrawList::new();
        assassins::view::draw_from(&world, player.at() + vec3(3.0, 0.0, 2.0), player.at(), 0.9, &mut d);
        let bags: Vec<Vec3> = (d.tagged("case"))
            .filter_map(|command| match command.op {
                Op::Block { center, .. } => Some(center),
                _ => None,
            })
            .collect();
        assert!(bags.iter().any(|bag| (*bag - chest).length() < 0.5 * M), "{high}: {bags:?}, not at {chest:?}");
    }
}

#[test]
fn a_gun_that_is_wanted_is_in_the_hands_at_once() {
    let still = Stance { fidgets: true, ..Stance::STILL };
    for act in [Act::Shove, Act::Push, Act::Leap] {
        let mut body = Body::new(Vec3::ZERO, 0.0, 0);
        body.step(&Stance { act, done: 0.95, ..still }, Vec3::ZERO, None, &floor);
        body.step(&still, Vec3::ZERO, None, &floor);
        assert_ne!(body.act(&still).0, Act::None, "{act:?}: nothing comes after it");
        let aims = Stance { hold: Hold::Pistol, aim: 1.0, ..still };
        body.step(&aims, Vec3::ZERO, None, &floor);
        assert_eq!(body.seen(&aims).hold, Hold::Pistol, "{act:?}");
    }
}

#[test]
fn one_who_hangs_there_looks_after_whom_they_pulled_over() {
    let hangs = Stance { grips: Some((Grasp::Ledge, 0.0)), climbs: true, ..Stance::STILL };
    let mut body = Body::new(Vec3::ZERO, 0.0, 0);
    let mut step = |s: Stance, times: u32| {
        for _ in 0..times {
            body.step(&s, Vec3::ZERO, None, &floor);
        }
        body.act(&s).0
    };
    step(Stance { act: Act::Pull, done: 0.95, ..hangs }, 5);
    assert_eq!(step(hangs, 10), Act::Pulled);
    assert_eq!(step(hangs, 60), Act::None);
    // And not for long, once they go on.
    step(Stance { act: Act::Pull, done: 0.95, ..hangs }, 5);
    assert_eq!(step(Stance { speed: 0.8, ..hangs }, 2), Act::None);
}

#[test]
fn a_body_goes_up_to_what_it_works_on_and_back_again() {
    for act in Act::ALL {
        let Some(reach) = act.reach() else { continue };
        let mut body = Body::new(Vec3::ZERO, 0.0, 0);
        // As far off as the rules let anyone be.
        let s = Stance { act, done: 0.5, place: vec3(150.0, 0.0, 60.0), ..Stance::STILL };
        let ahead = |body: &Body, s: &Stance| body.pose(s, Vec3::ZERO).joints[0].at.x / CM;
        let mut was = ahead(&body, &s);
        for _ in 0..40 {
            body.step(&s, Vec3::ZERO, None, &floor);
            let now = ahead(&body, &s);
            assert!((now - was).abs() < 16.0, "{act:?} jumps by {}", now - was);
            was = now;
        }
        assert!((body.seen(&s).place.x - reach).abs() < 1.0, "{act:?}: {}", body.seen(&s).place.x);
        // And no further than that from where the rules have it, however far off the thing is.
        let far = Stance { place: vec3(400.0, 0.0, 60.0), ..s };
        for _ in 0..40 {
            body.step(&far, Vec3::ZERO, None, &floor);
        }
        assert!((400.0 - body.seen(&far).place.x - 140.0).abs() < 1.0, "{act:?}: {}", body.seen(&far).place.x);
        let free = Stance::STILL;
        for _ in 0..60 {
            body.step(&free, Vec3::ZERO, None, &floor);
        }
        assert!(ahead(&body, &free).abs() < 12.0, "{act:?} stays there: {}", ahead(&body, &free));
    }
}

#[test]
fn one_who_bleeds_only_sinks() {
    let mut world = open(3);
    let mut was = -1.0;
    for left in (0..assassins::player::BLEED).rev().step_by(20) {
        let player = world.players[0].as_mut().expect("a player");
        player.hurt = 600;
        player.down = Some(left);
        let s = world.stance_of(0).expect("a player");
        if s.act == Act::Kneeling {
            assert!(s.done >= was, "{left}: {} after {was}", s.done);
            was = s.done;
        }
    }
    assert!(was > 0.95, "{was}");
}

#[test]
fn a_player_turns_to_what_they_point_out() {
    let mut world = open(0);
    let at = world.player(0).expect("a player").at();
    let heading = world.player(0).expect("a player").heading;
    // Behind them.
    let to = (at.ground() - Vec2::from_angle(heading) * 5.0).at_height(1.0);
    for _ in 0..20 {
        world.pings[0] = Some(Ping { at: to, person: None, friend: false, left: STAYS - 10 });
        world.step_players(&[Input::NONE, Input::NONE], &mut Vec::new());
    }
    let s = world.stance_of(0).expect("a player");
    assert_eq!(s.act, Act::Point);
    assert!(s.place.x > 400.0 && s.place.y.abs() < 60.0, "{:?}", s.place);
}

#[test]
fn the_hand_that_has_a_case_keeps_it() {
    let hand = |act: Act| {
        let s = Stance { act, done: 0.5, load: Load::Case, place: vec3(60.0, 0.0, 90.0), ..Stance::STILL };
        let seen = pose(&s, 0.3);
        (seen.joints[ARMS[0] + 2].at - seen.joints[ARMS[0]].at).length() / CM
    };
    for act in [Act::Hurt, Act::Mend, Act::Checks, Act::Fuses, Act::Reload] {
        assert!(hand(act) > 48.0, "{act:?}: {}", hand(act));
    }
}

/// A page with a safe, and what is about it.
fn loud() -> World {
    open((0..PAGES.len() as u8).find(|page| open(*page).cases.contains(&Case::InSafe)).expect("a page with a safe"))
}

#[test]
fn a_heavy_at_the_drill_is_seen_where_shots_meet_him() {
    let mut world = loud();
    let safe = world.safe();
    (world.drill.on, world.drill.meddled) = (true, 30);
    let heavy = &mut world.people[1];
    (heavy.kind, heavy.speed, heavy.heading) = (Kind::Heavy, 0.0, -std::f32::consts::FRAC_PI_2);
    heavy.mind = Mind::Fight { seen: safe, ago: 100 };
    (heavy.pos, heavy.z, heavy.hidden) = (safe.ground() + vec2(0.0, 0.6), safe.z, false);
    let (s, at) = world.person_seen(1);
    assert_eq!(s.act, Act::Fix);
    let mut body = Body::new(at, s.heading, 1);
    for _ in 0..60 {
        body.step(&s, at, None, &floor);
    }
    let gone = body.seen(&s).place.x - s.place.x;
    assert!(gone.abs() <= 16.0, "{gone} cm from where he is hit");
    assert!((body.seen(&s).place.x - Act::Fix.reach().expect("it has one")).abs() < 20.0, "and the drill is at his hands");
    // A drill that has stopped, or is through, is nothing to be at.
    world.drill.jammed = true;
    assert_eq!(world.person_seen(1).0.act, Act::None);
    (world.drill.jammed, world.drill.open) = (false, true);
    assert_eq!(world.person_seen(1).0.act, Act::None);
}

#[test]
fn the_bag_one_bends_to_is_the_one_they_get() {
    let page = (0..PAGES.len() as u8).find(|page| open(*page).cases.len() > 1).expect("a page with bags");
    let mut world = open(page);
    let player = world.players[0].as_ref().expect("a player");
    let (at, way) = (player.at(), Vec2::from_angle(player.heading));
    // The first of them is the further one.
    world.cases[0] = Case::Floor { at: at + (way * 1.5).at_height(0.0) };
    world.cases[1] = Case::Floor { at: at + (way * 0.7).at_height(0.0) };
    let mut bends = false;
    for _ in 0..200 {
        world.step_players(&[Input::NONE.holding(assassins::USE), Input::NONE], &mut Vec::new());
        let s = world.stance_of(0).expect("a player");
        if s.act == Act::Lift {
            bends = true;
            assert!((s.place.x - 70.0).abs() < 12.0, "{:?}", s.place);
        }
        if world.cases.iter().any(|case| matches!(case, Case::With { .. })) {
            break;
        }
    }
    assert!(bends);
    assert!(matches!(world.cases[..2], [Case::Floor { .. }, Case::With { seat: 0 }]), "{:?}", world.cases);
}

#[test]
fn no_body_goes_into_what_is_solid_to_get_to_its_work() {
    let mut met = 0;
    for page in 0..PAGES.len() as u8 {
        let base = open(page);
        let spots = &base.ground().spots;
        for (task, on, up) in [(Task::Tin, spots.tin, spots.high.tin), (Task::Fuses, Some(spots.fuses), spots.high.fuses), (Task::Drill, Some(spots.safe), spots.high.safe)] {
            let Some(on) = on else { continue };
            for k in 0..16 {
                let mut world = base.clone();
                let at = on + Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_8) * 1.3;
                if !world.ground().fits(at.at_height(up), 0.3) {
                    continue;
                }
                let player = world.players[0].as_mut().expect("a player");
                (player.pos, player.z, player.facing) = (at, up, (on - at).angle());
                player.doing = Some(Doing { task, held: 20 });
                let Some(s) = world.stance_of(0) else { continue };
                let short = ((s.place.x - s.act.reach().unwrap_or(999.0)) / 100.0).clamp(0.0, s.clear);
                let to = at + Vec2::from_angle(s.heading) * short;
                met += u32::from(s.clear < short + 0.2 && short > 0.0);
                assert!(world.ground().fits(to.at_height(up), 0.19), "page {page}, {task:?} from {at:?}: into something at {to:?}");
            }
        }
    }
    assert!(met > 0, "nothing was ever in the way");
}
