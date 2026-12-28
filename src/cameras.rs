//! The cameras of a house: each looks slowly from side to side, and sends a guard to
//! see once it has made something out. A shot, a rock, a jammer or the fuse box is
//! the end of one, or gives a while without it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::minds::Around;
use crate::people::{Kind, Mind, Person, STEP, shows, steps, wrapped};
use crate::pages::Way;
use crate::place::{Stand, enter};
use crate::{Event, World};

/// How far one sees, how wide, and how far to either side it turns.
pub const REACH: f32 = 13.0;
pub const CONE: f32 = 0.42;
const SWEEPS: f32 = 0.85;
/// Steps from one side to the other and back.
const PERIOD: f32 = 60.0 * 14.0;
/// How long it takes one to see again after it has sent someone.
const RESTS: u32 = steps(12.0);

/// Where one hangs, and the way it looks when it looks straight.
#[derive(Clone, Copy, Debug)]
pub struct Mount {
    pub at: Vec3,
    pub facing: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lens {
    pub broken: bool,
    /// How sure it is of each of the two, 0 to 1.
    pub sure: [f32; 2],
    pub rests: u32,
}

/// The way one looks at a tick.
pub fn looks(mount: &Mount, number: usize, tick: u32) -> f32 {
    let (swing, _) = trig::sin_cos(tick as f32 * std::f32::consts::TAU / PERIOD + number as f32 * 2.1);
    mount.facing + (swing * 1.35).clamp(-1.0, 1.0) * SWEEPS
}

/// Steps the cameras of a quiet page: where each that has made something out would have
/// a guard go.
pub fn step(lenses: &mut [Lens], people: &mut [Person], around: &Around) -> Vec<(usize, Vec3)> {
    let mut sent = Vec::new();
    for (number, (lens, mount)) in lenses.iter_mut().zip(around.place.spots.cameras).enumerate() {
        lens.rests = lens.rests.saturating_sub(1);
        let blind = lens.broken || around.dark || around.jammed;
        let toward = looks(mount, number, around.tick);
        // It hangs with its face down: what is over it is not in its picture.
        let sees = |at: Vec3, tall: f32| {
            let way = (at - mount.at).ground();
            way.length() < REACH && at.z < mount.at.z - 0.5 && wrapped(way.angle() - toward).abs() < CONE
                && shows(around.place, around.leaves, mount.at, at, tall)
        };
        for seat in 0..2 {
            let player = around.players.get(seat).and_then(Option::as_ref).filter(|player| !player.lost && !blind);
            let worth = player.map_or(0.0, |player| {
                // It knows no face, so clothes are as good as a pass.
                if sees(player.at(), player.tall()) { around.worth(player, Kind::Guard, REACH) } else { 0.0 }
            });
            let sure = &mut lens.sure[seat];
            *sure = (*sure + if worth > 0.0 { worth.min(2.0) * 0.8 * STEP * around.wary } else { -0.25 * STEP }).clamp(0.0, 1.0);
            if *sure >= 1.0 && lens.rests == 0 {
                lens.rests = RESTS;
                *sure = 0.4;
                if let Some(player) = player {
                    sent.push((number, player.at()));
                }
            }
        }
        // Someone who lies there is as good a reason.
        if !blind && lens.rests == 0
            && let Some(body) = people.iter_mut().find(|person| person.is_body() && !person.found && !person.taped && sees(person.at(), 0.4))
        {
            body.taped = true;
            lens.rests = RESTS;
            sent.push((number, body.at()));
        }
    }
    sent
}

impl World {
    /// Whether the cameras are on at this page at all: where the doors are shut no one
    /// sits before their pictures.
    pub fn is_watched(&self) -> bool {
        self.page().way == Way::Quiet
    }

    /// Whether a camera will look at `at` in `after` steps.
    pub fn is_filmed(&self, at: impl Stand, after: u32) -> bool {
        let at = at.feet();
        let ground = self.ground();
        self.is_watched() && !self.is_dark() && self.lenses.iter().zip(ground.spots.cameras).enumerate().any(|(k, (lens, mount))| {
            let way = (at - mount.at).ground();
            !lens.broken && at.z < mount.at.z - 0.5 && way.length() < REACH
                && wrapped(way.angle() - looks(mount, k, self.tick + after)).abs() < CONE + 0.04
                && shows(ground, &self.leaves, mount.at, at, 1.7)
        })
    }

    pub(crate) fn send_by_camera(&mut self, sent: &[(usize, Vec3)], events: &mut Vec<Event>) {
        for &(number, to) in sent {
            let at = self.ground().spots.cameras[number].at.ground();
            events.push(Event::CameraSaw { x: at.x, y: at.y });
            let free = |person: &&mut Person| {
                person.kind == Kind::Guard && person.is_up() && person.minds.is_none() && matches!(person.mind, Mind::Calm | Mind::Look { .. })
            };
            let nearest = self.people.iter_mut().filter(free).min_by(|a, b| a.at().far(to).total_cmp(&b.at().far(to)));
            if let Some(guard) = nearest {
                guard.way.clear();
                guard.mind = Mind::Check { at: to, left: steps(6.0) };
            }
        }
    }

    /// What flies from `from` to `to` breaks a camera it meets.
    pub(crate) fn break_cameras(&mut self, from: Vec3, to: Vec3, events: &mut Vec<Event>) {
        let mounts = self.ground().spots.cameras;
        for (lens, mount) in self.lenses.iter_mut().zip(mounts).filter(|(lens, _)| !lens.broken) {
            let half = vec3(0.24, 0.24, 0.24);
            if enter(from, to - from, mount.at - half, mount.at + half).is_some() {
                lens.broken = true;
                lens.sure = [0.0; 2];
                events.push(Event::CameraBroke { x: mount.at.x, y: mount.at.y });
            }
        }
    }
}
