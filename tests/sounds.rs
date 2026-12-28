//! How loud a page is, by the numbers the window mixes by: footsteps are not to drown the
//! music, and a guard's boots are heard over one's own shoes.

#![allow(clippy::disallowed_methods)] // Decibels, that no state has.

use std::collections::BTreeMap;

use assassins::bot::{Style, play_out};
use assassins::{Event, Tuning, World};
use engine::assets::Assets;
use engine::prelude::*;
use engine::sound::heard_by;

/// The feet there are: one's own, the other's and the guards'.
const FEET: [&str; 5] = ["step", "step_run", "step_other", "tread", "tread_far"];

/// How loud a sound is heard, in decibels: its loudest fifth of a second, weighed by
/// pitch as an ear weighs it.
fn loud(name: &str) -> f32 {
    let assets = Assets::of::<World>().expect("the assets load");
    assets.sound(name).and_then(|sound| sound.sound().loud_db()).expect("it is no silence")
}

fn power(db: f32) -> f32 {
    10f32.powf(db / 10.0)
}

/// How loud the feet are together to the first player, over a page the two bots play: a
/// fifth of a second of the mean of the seconds in which any is heard, in decibels.
fn feet(page: u8) -> f32 {
    let louds: BTreeMap<&str, f32> = FEET.into_iter().map(|name| (name, power(loud(name)))).collect();
    let mut seconds: BTreeMap<u32, f32> = BTreeMap::new();
    play_out(page, 3, [Style::Asked; 2], 60 * 120, |world, events| {
        for event in events {
            if let Some(much) = World::sound_seat(event, 0).and_then(|name| louds.get(name)) {
                *seconds.entry(world.tick / 60).or_default() += much * heard_by(world, event, 0).level.powi(2);
            }
        }
    });
    assert!(seconds.len() > 20, "someone walks about");
    10.0 * (seconds.values().sum::<f32>() / seconds.len() as f32 / 5.0).log10()
}

/// The music of a page, as loud as it is played while all is well.
fn music(page: u8) -> f32 {
    let mut world = World::new(3, Tuning { page, begin: true, ..Tuning::at_the_book() });
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    let mut voices = Voices::new();
    world.voices(0, &mut voices);
    let voice = (voices.list().iter()).find(|voice| ["evening", "prowl"].contains(&voice.sound)).expect("there is music");
    loud(voice.sound) + 20.0 * voice.level.log10()
}

#[test]
fn all_the_feet_together_are_no_louder_than_the_music() {
    for page in [0, 1, 2] {
        let (feet, music) = (feet(page), music(page));
        println!("page {page}: feet {feet:.1} dB, music {music:.1} dB");
        assert!(feet < music + 1.0, "page {page}: feet {feet:.1} dB, music {music:.1}");
        assert!(feet > music - 14.0, "page {page}: feet {feet:.1} dB, music {music:.1}: they tell where a guard is");
    }
}

#[test]
fn one_s_own_shoes_a_run_and_the_boots_near_by_are_told_apart() {
    assert!(loud("step_other") < loud("step") - 3.0, "the other is always about");
    assert!(loud("step") < loud("step_run") - 3.0, "a run is heard by others too");
    assert!(loud("tread_far") < loud("tread") - 5.0, "a guard who comes nearer is heard to");
    assert!(loud("tread") > loud("step") + 4.0, "and over one's own shoes");
    let step = |by: u8, runs: bool| Event::Step { by, runs, x: 0.0, y: 0.0 };
    assert_eq!(World::sound_seat(&step(1, true), 0), Some("step_other"));
    assert_eq!(World::sound_seat(&step(1, true), 1), Some("step_run"));
    assert_eq!(World::sound_seat(&step(0, false), 0), Some("step"));
}
