//! The people: their skins are on the bones that `figure` poses, and every pose is
//! one a body can take.

use assassins::World;
use assassins::figure::{ARMS, BONES, CM, Hold, LEGS, REST, Stance, pose, stride_length};
use assassins::look::{Detail, GUARDS, HEAVIES, Look, MARKS, PEOPLE, PLAYERS, TALL, held};
use engine::assets::Assets;

fn assets() -> &'static Assets {
    Assets::of::<World>().expect("the assets load")
}

fn looks() -> Vec<&'static Look> {
    PLAYERS.iter().chain(&GUARDS).chain(&HEAVIES).chain(&MARKS).chain(&PEOPLE).collect()
}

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
fn every_skin_has_the_bones_the_figure_poses() {
    for look in looks() {
        for (at, name) in look.skins.iter().enumerate() {
            let puppet = assets().puppet(name).unwrap_or_else(|| panic!("no skin `{name}`"));
            assert_eq!(puppet.bones().len(), BONES, "{name}");
            for (bone, rest) in puppet.bones().iter().zip(REST) {
                assert_eq!(bone.name, rest.name, "{name}");
                assert!((bone.at - rest.at * CM).length() < 0.01, "{name}: {}", bone.name);
            }
            let most = [24_000, 11_000, 4_500][at];
            assert!(puppet.faces().len() < most, "{name} has {} faces", puppet.faces().len());
            // As tall as a person, their feet on the floor.
            let heights = puppet.corners().iter().map(|corner| corner.at.z);
            let (low, high) = heights.fold((9.0f32, 0.0f32), |(low, high), z| (low.min(z), high.max(z)));
            assert!(low.abs() < 0.12 && (high - TALL).abs() < 0.6, "{name}: {low} to {high}");
        }
        // A dye is of a color the skin has.
        for (from, _) in look.dyes {
            let puppet = assets().puppet(look.skins[0]).expect("it is there");
            assert!(puppet.faces().iter().any(|face| face.color == *from), "{}: no {from:?}", look.skins[0]);
        }
    }
    for hold in [Hold::Pistol, Hold::Rifle] {
        for quiet in [false, true] {
            for detail in [Detail::Near, Detail::Middling, Detail::Far] {
                let name = held(hold, quiet, detail).expect("a gun");
                assert_eq!(assets().puppet(name).map(|gun| gun.bones().len()), Some(1), "{name}");
            }
        }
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
