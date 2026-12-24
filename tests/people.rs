//! The people: every look has its solids, each kind is known by what it wears, and
//! every pose is one a body can take.

use assassins::World;
use assassins::figure::{ARMS, BONES, CM, Hold, LEGS, REST, Stance, pose, stride_length};
use assassins::look::{Body, GUESTS, Look, MARKS, Outfit, PLAYERS, Paint, held, parts};
use engine::assets::Assets;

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
            along: part(9) * 6.0 - 3.0,
            crouch: part(5),
            aim: part(4),
            pitch: part(11) * 1.6 - 0.8,
            hold: [Hold::Nothing, Hold::Pistol, Hold::Rifle][k % 3],
            look: part(13) * 1.6 - 0.8,
            clock: k as f32 * 0.1,
            ..Stance::STILL
        });
        all.push(Stance { fall: part(17), onto: [1.0, -1.0][k % 2], reach: part(3), hands_up: part(2), ..all[all.len() - 1] });
    }
    all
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

#[test]
fn no_pose_stretches_a_limb_or_leaves_the_floor() {
    for stance in stances() {
        let pose = pose(&stance);
        assert_eq!(pose.joints.len(), BONES);
        for joint in pose.joints.iter().chain([&pose.grip]) {
            assert!(joint.at.is_finite() && joint.turn.fixed_matrix().is_some(), "{stance:?}");
            assert!(joint.at.z > -0.6 && joint.at.length() < 20.0, "{stance:?}: {:?}", joint.at);
        }
        if stance.fall > 0.0 {
            continue;
        }
        for first in ARMS.into_iter().chain(LEGS) {
            for (a, b) in [(first, first + 1), (first + 1, first + 2)] {
                let long = (REST[b].at - REST[a].at).length() * CM;
                let is = (pose.joints[b].at - pose.joints[a].at).length();
                assert!((is - long).abs() < 0.05, "{} is {is}, not {long}: {stance:?}", REST[a].name);
            }
        }
    }
}

#[test]
fn a_foot_on_the_ground_stays_where_it_is_as_one_walks() {
    // The way a foot slides over the floor while it is down, over how far one goes.
    for speed in [1.4f32, 2.2, 5.0] {
        let step = 0.01;
        let (mut stride, mut slid, mut gone) = (0.0f32, 0.0f32, 0.0f32);
        let foot = |stride: f32| pose(&Stance { stride, speed, ..Stance::STILL }).joints[LEGS[0] + 2].at;
        while stride < 1.0 {
            let (a, b) = (foot(stride), foot(stride + step));
            let way = step * stride_length(speed) * 8.0;
            let low = (9.0 + 1.5) * CM;
            if a.z < low && b.z < low {
                slid += (b.x - a.x + way).abs();
                gone += way;
            }
            stride += step;
        }
        assert!(gone > 0.0 && slid < gone * 0.12, "at {speed} m/s a foot slides {slid} of {gone}");
    }
}
