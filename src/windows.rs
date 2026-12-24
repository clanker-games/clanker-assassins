//! The windows, and the way through them: a latch is forced without a sound worth the
//! name, or the pane is shot or thrown out, which is heard, and one who holds `use`
//! climbs through. Those who work there keep to the doors.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::place::{BODY, Place, Room};
use crate::player::{Player, Task};
use crate::World;

/// A window: shut, its latch forced and swung up, or nothing left of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pane {
    #[default]
    Shut,
    Up,
    Broken,
}

/// One who is on their way through a window, and steps since they put a hand on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Climb {
    pub from: Vec2,
    pub to: Vec2,
    pub ago: u32,
}

/// Steps it takes to get through, and how high the feet go.
pub const CLIMBS: u32 = 42;
const SILL: f32 = 0.62;
/// How far from the wall's middle they start and come down.
const OFF: f32 = 0.52;

impl Climb {
    fn share(&self) -> f32 {
        (self.ago as f32 / CLIMBS as f32).min(1.0)
    }

    /// How high the feet are.
    pub fn lift(&self) -> f32 {
        let (up, _) = trig::sin_cos(self.share() * std::f32::consts::PI);
        (up * 1.35).min(1.0) * SILL
    }
}

impl Place {
    /// Where one who is at `at` climbs through a window from and to, if they can stand
    /// on both sides.
    pub fn sides(&self, pane: usize, at: Vec2) -> Option<(Vec2, Vec2)> {
        let (low, high) = self.panes.get(pane).map(|(low, high)| (low.ground(), high.ground()))?;
        let middle = (low + high) * 0.5;
        let across = high.x - low.x > high.y - low.y;
        let (from, to) = if across {
            let x = at.x.clamp(low.x + 0.42, high.x - 0.42);
            let side = if at.y < middle.y { -OFF } else { OFF };
            (vec2(x, middle.y + side), vec2(x, middle.y - side))
        } else {
            let y = at.y.clamp(low.y + 0.42, high.y - 0.42);
            let side = if at.x < middle.x { -OFF } else { OFF };
            (vec2(middle.x + side, y), vec2(middle.x - side, y))
        };
        let stands = |at: Vec2| self.holds(at) && self.fits(at, BODY) && !matches!(self.room(at), Room::Sea | Room::Drop);
        (stands(from) && stands(to)).then_some((from, to))
    }
}

impl World {
    /// What a hand would do at the window a player stands at and faces.
    pub fn at_window(&self, player: &Player) -> Option<Task> {
        let ground = self.ground();
        let ahead = Vec2::from_angle(player.heading);
        (0..ground.panes.len()).find_map(|k| {
            let (low, high) = ground.panes[k];
            let near = vec2(player.pos.x.clamp(low.x, high.x), player.pos.y.clamp(low.y, high.y));
            if near.distance(player.pos) > 0.95 {
                return None;
            }
            let (from, to) = ground.sides(k, player.pos)?;
            if (to - from).normalized().dot(ahead) < 0.6 {
                return None;
            }
            let pane = k as u8;
            Some(if self.panes[k] == Pane::Shut { Task::Force { pane } } else { Task::Climb { pane } })
        })
    }
}

impl Player {
    /// Steps one who is on their way through a window; false if they are on none.
    pub fn step_climb(&mut self) -> bool {
        let Some(climb) = &mut self.climb else {
            return false;
        };
        climb.ago += 1;
        let share = climb.share();
        // Up to the sill, over it, and down.
        self.pos = climb.from + (climb.to - climb.from) * (share * share * (3.0 - 2.0 * share));
        self.vel = Vec2::ZERO;
        self.facing = (climb.to - climb.from).angle();
        if climb.ago >= CLIMBS {
            self.pos = climb.to;
            self.climb = None;
        }
        true
    }
}
