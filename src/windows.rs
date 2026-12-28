//! The windows, and the way through them: a latch is forced without a sound worth the
//! name, or the pane is shot or thrown out, which is heard, and one who holds `use`
//! climbs through: a window on an upper floor from the ledge under it, and one in a roof
//! straight down. Those who work there keep to the doors.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::climbs::{Climb, Grip, Move};
use crate::place::{BODY, Place, Room, Stand};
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

/// How far from the wall's middle they start and come down, and how high a window is over
/// the floor.
const OFF: f32 = 0.52;
const FOOT: f32 = 0.8;

/// Whether a pane lies flat: it lets the light in through a roof.
pub fn is_skylight((low, high): &(Vec3, Vec3)) -> bool {
    high.z - low.z < 0.3
}

impl Place {
    /// Where one who is at `at` climbs through a window from and to, if they can stand
    /// on both sides.
    pub fn sides(&self, pane: usize, at: impl Stand) -> Option<(Vec3, Vec3)> {
        let (from, to) = self.across(pane, at.feet().ground())?;
        (self.stands_by(from) && self.stands_by(to)).then_some((from, to))
    }

    /// Both sides of a window by one who is at `at`, on its floor, whatever is there.
    fn across(&self, pane: usize, at: Vec2) -> Option<(Vec3, Vec3)> {
        let pane = self.panes.get(pane).filter(|pane| !is_skylight(pane))?;
        let (low, high, z) = (pane.0.ground(), pane.1.ground(), pane.0.z - FOOT);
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
        Some((from.at_height(z), to.at_height(z)))
    }

    fn stands_by(&self, at: Vec3) -> bool {
        self.holds(at.ground()) && self.fits(at, BODY) && !matches!(self.room(at), Room::Sea | Room::Drop) && (self.floor(at) - at.z).abs() < 0.3
    }

    /// Where one gets to through a window that has no floor on both its sides: in from the
    /// ledge they hang at, or out to it.
    fn by_ledge(&self, pane: usize, player: &Player) -> Option<(Vec3, Option<Grip>)> {
        let sill = self.panes.get(pane)?.0.z;
        let (from, to) = self.across(pane, player.pos)?;
        if player.grip.is_some() {
            return self.stands_by(to).then_some((to, None));
        }
        let grip = self.perch(to.ground(), sill).filter(|_| self.stands_by(from))?;
        Some((self.lines[usize::from(grip.line)].feet(grip.along), Some(grip)))
    }

    /// Down through a skylight: over the middle of it, by the arms.
    fn through_roof(&self, pane: usize) -> Option<Vec3> {
        let (low, high) = self.panes.get(pane).filter(|pane| is_skylight(pane))?;
        let middle = ((*low + *high) * 0.5).ground();
        let floor = self.floor(middle.at_height(low.z - 0.6));
        (low.z - floor < 6.0).then(|| middle.at_height(floor.max(low.z - 2.1)))
    }
}

impl World {
    /// What a hand would do at the window a player stands at and faces.
    pub fn at_window(&self, player: &Player) -> Option<Task> {
        let ground = self.ground();
        let ahead = Vec2::from_angle(player.heading);
        if !player.is_standing() || player.grip.is_some_and(|grip| !ground.lines[usize::from(grip.line)].is_ledge()) {
            return None;
        }
        (0..ground.panes.len()).find_map(|k| {
            let (low, high) = ground.panes[k];
            let near = vec2(player.pos.x.clamp(low.x, high.x), player.pos.y.clamp(low.y, high.y));
            if near.distance(player.pos) > 0.95 {
                return None;
            }
            if is_skylight(&ground.panes[k]) {
                let by = player.grip.is_none() && (-0.8..0.5).contains(&(player.z - high.z)) && (near - player.pos).dot(ahead) >= 0.0;
                by.then(|| ground.through_roof(k)).flatten()?;
            } else {
                if !(-1.4..0.5).contains(&(player.z + FOOT - low.z)) || (player.z + FOOT - low.z).abs() > 0.4 && player.grip.is_none() {
                    return None;
                }
                let (from, to) = match ground.sides(k, player.at()) {
                    Some(sides) if player.grip.is_none() => sides,
                    _ => (player.at(), ground.by_ledge(k, player)?.0),
                };
                if (to - from).ground().normalized().dot(ahead) < 0.6 {
                    return None;
                }
            }
            let pane = k as u8;
            Some(if self.panes[k] == Pane::Shut { Task::Force { pane } } else { Task::Climb { pane } })
        })
    }

    /// The way of a player through the window `pane`, once it is open.
    pub(crate) fn through(&self, player: &Player, pane: usize) -> Option<Climb> {
        let (ground, at) = (self.ground(), player.at());
        if let Some(to) = ground.through_roof(pane) {
            return Some(Climb::new(at, to, Move::Lower, ground.panes[pane].1.z + 0.1));
        }
        if player.grip.is_none()
            && let Some((_, to)) = ground.sides(pane, at)
        {
            return Some(Climb::new(at, to, Move::Sill, at.z));
        }
        let (to, grip) = ground.by_ledge(pane, player)?;
        Some(Climb { grip, ..Climb::new(at, to, if grip.is_some() { Move::Lower } else { Move::Mount }, at.z + 0.9) })
    }
}
