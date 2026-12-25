//! Everyone's body, a step after the rules have moved them: how each of the people,
//! the two who play and the one on a balcony is seen (`figure::Body`), and what is
//! solid to one who falls. No rule reads any of it.

use engine::prelude::*;

use crate::World;
use crate::minds::unit;
use crate::people::Mind;
use crate::place::{DOOR, Leaf, M, Place};

/// How far about a body it is looked for what is solid, in meters.
const ABOUT: f32 = 2.2;

/// The boxes near a body, in the scene's units, over a floor.
struct Around {
    floor: f32,
    boxes: Vec<(Vec3, Vec3)>,
}

impl Around {
    fn of(place: &Place, leaves: &[Leaf], at: Vec3) -> Around {
        let near = |low: Vec2, high: Vec2| vec2(at.x.clamp(low.x, high.x), at.y.clamp(low.y, high.y)).distance(at.ground()) < ABOUT;
        let solids = place.solids.iter().map(|solid| (solid.low, solid.high)).filter(|(low, high)| {
            near(low.ground(), high.ground()) && low.z < at.z + 1.9 && high.z > at.z + 0.02
        });
        let doors = place.doors.iter().zip(leaves).filter(|(door, leaf)| leaf.open < 0.5 && !leaf.gone && near(door.low, door.high));
        let doors = doors.map(|(door, _)| (door.low.at_height(0.0), door.high.at_height(DOOR)));
        Around { floor: at.z * M, boxes: solids.chain(doors).map(|(low, high)| (low * M, high * M)).collect() }
    }

    /// Where a round thing that goes from one place to another is stopped, and the way
    /// out.
    fn meets(&self, from: Vec3, to: Vec3, thick: f32) -> Option<(Vec3, Vec3)> {
        let (mut at, mut out) = (to, None);
        for &(low, high) in &self.boxes {
            let (low, high) = (low - vec3(thick, thick, thick), high + vec3(thick, thick, thick));
            let inside = at.x > low.x && at.x < high.x && at.y > low.y && at.y < high.y && at.z > low.z && at.z < high.z;
            if !inside {
                continue;
            }
            // Back out by the side it came in by, or else by the nearest.
            let sides = [
                (from.x - low.x, at.x - low.x, vec3(-1.0, 0.0, 0.0)),
                (high.x - from.x, high.x - at.x, vec3(1.0, 0.0, 0.0)),
                (from.y - low.y, at.y - low.y, vec3(0.0, -1.0, 0.0)),
                (high.y - from.y, high.y - at.y, vec3(0.0, 1.0, 0.0)),
                (high.z - from.z, high.z - at.z, vec3(0.0, 0.0, 1.0)),
            ];
            let came = sides.iter().filter(|side| side.0 <= 0.01).min_by(|a, b| a.1.total_cmp(&b.1));
            let best = came.or_else(|| sides.iter().min_by(|a, b| a.1.total_cmp(&b.1)));
            if let Some(&(_, deep, way)) = best {
                (at, out) = (at + way * deep, Some(way));
            }
        }
        if at.z < self.floor + thick {
            (at, out) = (at.ground().at_height(self.floor + thick), Some(vec3(0.0, 0.0, 1.0)));
        }
        out.map(|out| (at, unit(out)))
    }
}

impl World {
    /// Goes on by a step with every body that is to be seen.
    pub(crate) fn step_bodies(&mut self) {
        let ground = self.ground();
        let leaves = &self.leaves;
        for player in self.players.iter_mut().flatten().filter(|player| !player.lost) {
            let (s, at) = (player.stance(), player.pos.at_height(player.lift()));
            let around = s.down.then(|| Around::of(ground, leaves, at));
            player.body.step(&s, at, None, &|from, to, thick| around.as_ref()?.meets(from, to, thick));
        }
        for person in &mut self.people {
            if person.hidden || person.mind == Mind::Gone {
                continue;
            }
            let by = person.dragged.and_then(|seat| self.players.get(usize::from(seat))?.as_ref());
            let held = by.map(|player| player.body.wrists());
            if person.body.is_at_rest() && held.is_none() {
                continue;
            }
            let (s, at) = (person.stance(), person.pos.at_height(0.0));
            let around = s.down.then(|| Around::of(ground, leaves, at));
            person.body.step(&s, at, held, &|from, to, thick| around.as_ref()?.meets(from, to, thick));
        }
        if let Some(man) = &mut self.marksman {
            let nest = ground.spots.nests[usize::from(man.nest) % ground.spots.nests.len()];
            let s = man.stance(nest);
            // The floor of a balcony, and no fall from it.
            let floor = Around { floor: nest.z * M, boxes: Vec::new() };
            man.body.step(&s, nest, None, &|from, to, thick| floor.meets(from, to, thick));
        }
    }
}
