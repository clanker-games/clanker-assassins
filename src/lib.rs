//! The game. It is empty so far: the world clears the canvas.
//!
//! Its tuning is `tuning.toml`, its asset files go in `assets/`, and its tests are
//! in `tests/`. `cargo sim` runs it headless; `cargo play` opens its window.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod figure;
pub mod look;

/// The numbers a person tunes while watching.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub bg_color: Color,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step. None yet.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
}

impl Game for World {
    const NAME: &'static str = "assassins";
    const TITLE: &'static str = "Clanker Assassins";

    /// Every file in `assets/`, by its path from that folder,
    /// embedded with `include_bytes!`. A test fails on a file there that this list
    /// leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile { name: "palette.txt", bytes: include_bytes!("../assets/palette.txt") },
        AssetFile { name: "people/clerk.puppet", bytes: include_bytes!("../assets/people/clerk.puppet") },
        AssetFile { name: "people/clerk_far.puppet", bytes: include_bytes!("../assets/people/clerk_far.puppet") },
        AssetFile { name: "people/clerk_mid.puppet", bytes: include_bytes!("../assets/people/clerk_mid.puppet") },
        AssetFile { name: "people/guard.puppet", bytes: include_bytes!("../assets/people/guard.puppet") },
        AssetFile { name: "people/guard_far.puppet", bytes: include_bytes!("../assets/people/guard_far.puppet") },
        AssetFile { name: "people/guard_mid.puppet", bytes: include_bytes!("../assets/people/guard_mid.puppet") },
        AssetFile { name: "people/guest.puppet", bytes: include_bytes!("../assets/people/guest.puppet") },
        AssetFile { name: "people/guest_far.puppet", bytes: include_bytes!("../assets/people/guest_far.puppet") },
        AssetFile { name: "people/guest_mid.puppet", bytes: include_bytes!("../assets/people/guest_mid.puppet") },
        AssetFile { name: "people/heavy.puppet", bytes: include_bytes!("../assets/people/heavy.puppet") },
        AssetFile { name: "people/heavy_far.puppet", bytes: include_bytes!("../assets/people/heavy_far.puppet") },
        AssetFile { name: "people/heavy_mid.puppet", bytes: include_bytes!("../assets/people/heavy_mid.puppet") },
        AssetFile { name: "people/mark.puppet", bytes: include_bytes!("../assets/people/mark.puppet") },
        AssetFile { name: "people/mark_far.puppet", bytes: include_bytes!("../assets/people/mark_far.puppet") },
        AssetFile { name: "people/mark_mid.puppet", bytes: include_bytes!("../assets/people/mark_mid.puppet") },
        AssetFile { name: "people/pistol.puppet", bytes: include_bytes!("../assets/people/pistol.puppet") },
        AssetFile { name: "people/pistol_far.puppet", bytes: include_bytes!("../assets/people/pistol_far.puppet") },
        AssetFile { name: "people/pistol_quiet.puppet", bytes: include_bytes!("../assets/people/pistol_quiet.puppet") },
        AssetFile { name: "people/pistol_quiet_far.puppet", bytes: include_bytes!("../assets/people/pistol_quiet_far.puppet") },
        AssetFile { name: "people/rifle.puppet", bytes: include_bytes!("../assets/people/rifle.puppet") },
        AssetFile { name: "people/rifle_far.puppet", bytes: include_bytes!("../assets/people/rifle_far.puppet") },
        AssetFile { name: "people/sable.puppet", bytes: include_bytes!("../assets/people/sable.puppet") },
        AssetFile { name: "people/sable_far.puppet", bytes: include_bytes!("../assets/people/sable_far.puppet") },
        AssetFile { name: "people/sable_mid.puppet", bytes: include_bytes!("../assets/people/sable_mid.puppet") },
        AssetFile { name: "people/wren.puppet", bytes: include_bytes!("../assets/people/wren.puppet") },
        AssetFile { name: "people/wren_far.puppet", bytes: include_bytes!("../assets/people/wren_far.puppet") },
        AssetFile { name: "people/wren_mid.puppet", bytes: include_bytes!("../assets/people/wren_mid.puppet") },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        World {
            rng: Rng::new(seed),
            tuning,
        }
    }

    fn step(&mut self, _input: &Input, _events: &mut Vec<Event>) {}

    fn draw(&self, d: &mut DrawList) {
        d.clear(self.tuning.bg_color);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        Ok(())
    }
}
