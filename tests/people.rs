//! The people: every look has its solids, each kind is known by what it wears, and
//! every pose is one a body can take.

use assassins::bot::{Bot, Style};
use assassins::figure::{ARMS, BONES, Body as Seen, CHEST, CM, HEAD, HIPS, Hold, LEGS, Pose, REST, Stance, pose, stride_length};
use assassins::look::{Body, GUESTS, Look, MARKS, Outfit, PLAYERS, Paint, held, parts};
use assassins::place::M;
use assassins::{Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;

fn assets() -> &'static Assets {
    Assets::of::<World>().expect("the assets load")
}

/// How tall a person is, in the scene's units.
const TALL: f32 = 14.4;

/// Stances of every kind, and those between them.
fn stances() -> Vec<Stance> {
    let mut all = Vec::new();
    for k in 0..600 {
        let part = |n: usize| (k % n) as f32 / (n - 1) as f32;
        all.push(Stance {
            heading: k as f32 * 0.37,
            stride: k as f32 * 0.071,
            speed: part(7) * 6.0,
            crouch: part(5),
            aim: part(4),
            pitch: part(11) * 1.6 - 0.8,
            hold: [Hold::Nothing, Hold::Pistol, Hold::Rifle][k % 3],
            look: part(13) * 1.6 - 0.8,
            ..Stance::STILL
        });
        all.push(Stance { jolt: part(17), onto: [1.0, -1.0][k % 2], reach: part(3), hands_up: part(2), ..all[all.len() - 1] });
    }
    all
}

/// Nothing but the floor.
fn floor(_: Vec3, to: Vec3, thick: f32) -> Option<(Vec3, Vec3)> {
    (to.z < thick).then(|| (vec3(to.x, to.y, thick), vec3(0.0, 0.0, 1.0)))
}

#[test]
fn every_look_has_its_solids_and_is_as_tall_as_a_person() {
    let mut most = 0;
    for look in looks() {
        let (mut low, mut high, mut faces) = (9.0f32, 0.0f32, 0);
        for (bone, part) in parts(&look) {
            let solid = assets().mesh(part).unwrap_or_else(|| panic!("no solid `{part}` for {look:?}"));
            let at = REST[*bone].at.z * CM;
            for corner in solid.corners() {
                (low, high) = (low.min(at + corner.height), high.max(at + corner.height));
            }
            faces += solid.triangles().len();
        }
        assert!(low.abs() < 0.15 && (high - TALL).abs() < 1.1, "{look:?}: {low} to {high}");
        most = most.max(faces);
    }
    // Low poly, and few enough for a house full of them.
    assert!(most < 1_350, "{most} triangles");
    for hold in [Hold::Pistol, Hold::Rifle] {
        for quiet in [false, true] {
            assert!(assets().mesh(held(hold, quiet).expect("a gun")).is_some());
        }
    }
}

/// Every body in every outfit in every paint.
fn looks() -> Vec<Look> {
    let mut all = Vec::new();
    for (body, _) in Body::ALL {
        for (outfit, _) in Outfit::ALL {
            all.extend(Paint::ALL.iter().map(|(paint, ..)| Look::new(body, outfit, *paint)));
        }
    }
    all
}

#[test]
fn what_each_kind_wears_is_worn_by_no_other() {
    // A guard, a heavy and the staff are known by an outfit no one else may wear,
    // and the names on the pages by one that no guest has.
    for guest in GUESTS.iter().chain(&PLAYERS).chain(&MARKS) {
        assert!((guest.outfit as usize) < Outfit::PAINTED, "{guest:?}");
    }
    for mark in MARKS {
        assert!(GUESTS.iter().all(|guest| (guest.outfit, guest.paint) != (mark.outfit, mark.paint)), "{mark:?}");
    }
    let all: Vec<Look> = GUESTS.to_vec();
    for (k, one) in all.iter().enumerate() {
        assert!(all[..k].iter().all(|other| (other.outfit, other.paint) != (one.outfit, one.paint)), "{one:?}");
    }
}

#[test]
fn a_player_comes_round_to_every_outfit_and_color() {
    let mut look = PLAYERS[0];
    let mut seen = Vec::new();
    for _ in 0..Outfit::PAINTED {
        for _ in 0..Paint::ALL.len() {
            seen.push((look.outfit, look.paint));
            look = look.next_paint(1);
        }
        look = look.next_outfit(1);
    }
    assert_eq!(look, PLAYERS[0]);
    for (k, one) in seen.iter().enumerate() {
        assert!(!seen[..k].contains(one), "{one:?} twice");
    }
}

/// That a pose is one a body can take: its limbs as long as they are, and all of it
/// near its place and over the floor.
fn holds_together(pose: &Pose, of: &str) {
    assert_eq!(pose.joints.len(), BONES);
    for joint in pose.joints.iter().chain([&pose.grip]) {
        assert!(joint.at.is_finite() && joint.turn.fixed_matrix().is_some(), "{of}");
        assert!(joint.at.z > -0.6 && joint.at.length() < 20.0, "{of}: {:?}", joint.at);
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
fn no_pose_stretches_a_limb_or_leaves_the_floor() {
    for (k, stance) in stances().into_iter().enumerate() {
        holds_together(&pose(&stance, k as f32 * 0.1), &format!("{stance:?}"));
    }
}

#[test]
fn one_who_stands_as_sculpted_has_no_bone_turned() {
    // The engine's bones are ours: a chest and a leg that hang as they were made are
    // drawn as they were made.
    let pose = pose(&Stance::STILL, 0.0);
    for bone in [HIPS, CHEST, HEAD, LEGS[0], LEGS[0] + 1, LEGS[1], LEGS[1] + 1] {
        // The knees of one who stands are not quite straight.
        let most = if bone < LEGS[0] { 0.13 } else { 0.24 };
        assert!(pose.joints[bone].turn.tilt() < most, "{} tips {}", REST[bone].name, pose.joints[bone].turn.tilt());
        let off = pose.joints[bone].at - REST[bone].at * CM;
        assert!(off.length() < 0.8, "{} is {off:?} off", REST[bone].name);
    }
}

/// One who is walked by hand: `speed` in meters a second and `along`, the way they go
/// as seen from their heading, both by the step.
fn walked(steps: u32, crouch: f32, goes: impl Fn(u32) -> (f32, f32)) {
    let mut at = vec2(3.0, 3.0);
    let mut stride = 0.0f32;
    let mut body = Seen::new(at.at_height(0.0), 0.4, 0);
    let mut fell = [0; 2];
    let mut was = [0, 1].map(|side| body.sole(side));
    let mut ankles = [Vec2::ZERO; 2];
    for step in 0..steps {
        let (speed, along) = goes(step);
        let way = Vec2::from_angle(0.4 + along);
        at += way * (speed / 60.0);
        let before = stride;
        stride = (stride + speed / 60.0 / stride_length(speed)).fract();
        let stance = Stance { heading: 0.4, stride, speed, crouch, ..Stance::STILL };
        body.step(&stance, at.at_height(0.0), None, &floor);
        let pose = body.pose(&stance, at.at_height(0.0));
        holds_together(&pose, &format!("step {step}"));
        let seen = LEGS.map(|leg| at * M + pose.joints[leg + 2].at.ground());
        let is = [0, 1].map(|side| body.sole(side));
        for side in 0..2 {
            let gone = (is[side].1 - was[side].1).ground();
            if was[side].0 && is[side].0 {
                assert_eq!(gone, Vec2::ZERO, "a foot that is down slides, step {step}");
            } else if !is[side].0 && step > 0 {
                let gone = (seen[side] - ankles[side]).dot(way);
                // As one sets off, a foot may first be put right by a few centimeters.
                let most = if step < 30 { 0.4 } else { 0.03 };
                assert!(gone > -most, "at {speed} m/s, {along} round, a foot that is up goes back by {gone}, step {step}");
            }
            if is[side].0 && !was[side].0 && step > 90 {
                fell[side] += 1;
                // It comes down as the rules have it heard, within a step or two.
                let when = (stride - 0.5 * side as f32).rem_euclid(1.0).min((before - 0.5 * side as f32).rem_euclid(1.0));
                assert!(when < 0.09, "foot {side} comes down {when} of a stride late, step {step}");
            }
        }
        (was, ankles) = (is, seen);
    }
    assert!(fell[0] > 1 && fell[1] > 1, "{fell:?}");
}

#[test]
fn a_foot_on_the_ground_stays_where_it_is_and_one_off_it_never_goes_back() {
    for speed in [1.35f32, 2.3, 3.4, 5.2] {
        walked(400, 0.0, |_| (speed, 0.0));
    }
    // Crouched, aside and backward, as one goes who aims.
    walked(400, 1.0, |_| (1.5, 0.0));
    for along in [1.5, -1.5, 3.1, 0.8] {
        walked(400, 0.0, |_| (1.5, along));
    }
}

#[test]
fn one_who_goes_down_lies_near_where_they_stood_and_comes_to_rest() {
    for (onto, speed) in [(1.0, 0.0), (-1.0, 0.0), (1.0, 5.0), (-1.0, 2.3)] {
        let at = vec3(4.0, 4.0, 0.0);
        let mut body = Seen::new(at, 1.1, 0);
        let mut stance = Stance { heading: 1.1, onto, speed, ..Stance::STILL };
        for _ in 0..20 {
            body.step(&stance, at, None, &floor);
        }
        stance = Stance { down: true, speed: 0.0, ..stance };
        for step in 0..400 {
            body.step(&stance, at, None, &floor);
            holds_together(&body.pose(&stance, at), &format!("onto {onto}, step {step}"));
        }
        assert!(body.is_at_rest());
        let pose = body.pose(&stance, at);
        for bone in [HIPS, CHEST, HEAD] {
            assert!(pose.joints[bone].at.z < 45.0 * CM, "{} is {} up", REST[bone].name, pose.joints[bone].at.z);
        }
        let hips = pose.joints[HIPS].at.ground().length() / M;
        println!("onto {onto} at {speed}: hips {hips}");
        assert!(hips < 0.5, "they lie {hips} m from where they stood");
        // And up again, on their own feet.
        stance.down = false;
        for step in 0..60 {
            body.step(&stance, at, None, &floor);
            holds_together(&body.pose(&stance, at), &format!("up, step {step}"));
        }
        assert!(body.pose(&stance, at).joints[HEAD].at.z > 150.0 * CM);
    }
}

#[test]
fn one_who_is_dragged_comes_along_by_the_hands() {
    let at = vec3(4.0, 4.0, 0.0);
    let mut body = Seen::new(at, 0.0, 3);
    let stance = Stance { down: true, onto: -1.0, ..Stance::STILL };
    for _ in 0..200 {
        body.step(&stance, at, None, &floor);
    }
    assert!(body.is_at_rest());
    // Four meters away, at a pace one has with a body.
    let mut grip = at + vec3(0.0, 0.5, 0.8);
    for step in 0..200 {
        grip = grip + vec3(0.0, 1.2 / 60.0, 0.0);
        // The rules have them a little ahead of the one who drags, who goes backward, and
        // their head toward that one.
        let stance = Stance { heading: 1.5, ..stance };
        let at = grip.ground().at_height(0.0) - vec3(0.0, 0.7, 0.0);
        body.step(&stance, at, Some([-0.1, 0.1].map(|x| (grip + vec3(x, 0.0, 0.0)) * M)), &floor);
        holds_together(&body.pose(&stance, grip.ground().at_height(0.0)), &format!("step {step}"));
        if step > 60 {
            assert!(body.wrists().iter().all(|wrist| (*wrist - grip * M).length() < 0.25 * M), "step {step}");
        }
    }
    let far = body.pose(&stance, grip.ground().at_height(0.0)).joints[HIPS].at.ground().length() / M;
    assert!((0.4..1.4).contains(&far), "{far} m behind");
}

#[test]
fn no_rule_reads_a_body() {
    // The same page twice by the same hands, the second time with every body put back
    // to how it began now and then: nothing but the bodies differs.
    let bare = |world: &World| {
        let mut world = world.clone();
        for player in world.players.iter_mut().flatten() {
            player.body = Seen::new(Vec3::ZERO, 0.0, 0);
        }
        for person in &mut world.people {
            person.body = Seen::new(Vec3::ZERO, 0.0, 0);
        }
        if let Some(man) = &mut world.marksman {
            man.body = Seen::new(Vec3::ZERO, 0.0, 0);
        }
        world
    };
    for page in [0, 1] {
        let start = World::new(3, Tuning { page, begin: true, ..Tuning::at_the_book() });
        let (mut one, mut other) = (start.clone(), start);
        let mut bots = [Bot::new(0, Style::Asked), Bot::new(1, Style::Asked)];
        for step in 0..60 * 40 {
            let inputs = [0, 1].map(|seat| bots[seat].input(&one));
            let (mut said, mut told) = (Vec::new(), Vec::new());
            one.step_players(&inputs, &mut said);
            if step % 7 == 0 {
                other = bare(&other);
            }
            other.step_players(&inputs, &mut told);
            assert_eq!(said, told, "page {page}, step {step}");
            if step % 60 == 0 {
                assert!(bare(&one) == bare(&other), "page {page}, step {step}");
            }
        }
    }
}

#[test]
fn one_who_goes_down_away_from_there_lies_where_the_rules_have_them() {
    use assassins::acts::Act;
    let at = vec3(4.0, 4.0, 0.0);
    for onto in [1.0, -1.0] {
        for number in 0..6 {
            // Up at what they work on, over a meter from where they stand.
            let mut body = Seen::new(at, 0.0, number);
            let works = Stance { act: Act::Fix, done: 0.5, onto, place: vec3(200.0, 0.0, 100.0), ..Stance::STILL };
            for _ in 0..60 {
                body.step(&works, at, None, &floor);
            }
            let hips = |body: &Seen, s: &Stance| body.pose(s, at).joints[HIPS].at.ground().length() / M;
            assert!(hips(&body, &works) > 1.0);
            let down = Stance { down: true, onto, ..Stance::STILL };
            for step in 0..400 {
                body.step(&down, at, None, &floor);
                holds_together(&body.pose(&down, at), &format!("onto {onto}, step {step}"));
            }
            let hips = hips(&body, &down);
            assert!(body.is_at_rest() && hips < 0.5, "onto {onto}, {number}: they lie {hips} m from where the rules have them");
        }
    }
}
