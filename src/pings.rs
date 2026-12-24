//! A word to the other without a word: one looks at something and points it out, and
//! both see it for a while.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::people::{Kind, steps};
use crate::{Event, SEATS, World};

/// How long it stays, and how far one can point.
pub const STAYS: u32 = steps(8.0);
const FAR: f32 = 60.0;
/// How near the middle of the view someone has to be to be the one who is meant, as a
/// share of how far off they are.
const WIDE: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ping {
    pub at: Vec3,
    /// Whom it goes along with.
    pub person: Option<u8>,
    /// The other of the two is meant: come with me.
    #[serde(default)]
    pub friend: bool,
    pub left: u32,
}

impl World {
    /// What `seat` looks at is pointed out to both.
    pub(crate) fn point_out(&mut self, seat: usize, events: &mut Vec<Event>) {
        let ground = self.ground();
        let Some(player) = self.player(seat).filter(|player| player.is_up()) else {
            return;
        };
        let (eye, looks) = player.camera(ground, &self.leaves);
        // Nothing between the view and the one who looks is meant.
        let eye = eye + looks * (player.eye() - eye).dot(looks).max(0.0);
        let to = eye + looks * FAR;
        let met = ground.ray(eye, to, &self.leaves).map_or(1.0, |met| met.share);
        // The floor stops it as a wall does.
        let met = if to.z < 0.0 { met.min(eye.z / (eye.z - to.z)) } else { met };
        let mut at = eye + looks * (FAR * met - 0.05);
        let near = self.people.iter().enumerate().filter(|(_, person)| !person.hidden).filter_map(|(k, person)| {
            let middle = person.pos.at_height(if person.is_up() { person.tall() * 0.6 } else { 0.3 });
            let along = (middle - eye).dot(looks);
            let off = (eye + looks * along - middle).length();
            let sees = along > 0.5 && off < 0.5 + along * WIDE && ground.sees(eye, middle, &self.leaves);
            sees.then_some((k, off / along))
        });
        let person = near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(k, _)| k);
        if let Some(k) = person {
            let person = &mut self.people[k];
            at = person.pos.at_height(1.2);
            person.marked = person.marked.max(STAYS * 2);
        }
        // A box of papers, which no line of sight is stopped by.
        let lies = self.papers().filter(|(_, _, fire)| !fire.is_ash()).map(|(_, papers, _)| papers.at + vec3(0.0, 0.0, 0.2)).find(|&middle| {
            let along = (middle - eye).dot(looks);
            along > 0.3 && along < FAR && (eye + looks * along - middle).length() < 0.35 + along * 0.01 && ground.sees(eye, middle, &self.leaves)
        });
        if let Some(lies) = lies.filter(|_| person.is_none()) {
            at = lies;
        }
        let friend = person.is_none() && self.player(1 - seat).is_some_and(|other| {
            let middle = other.pos.at_height(other.tall() * 0.6);
            let along = (middle - eye).dot(looks);
            along > 0.5 && (eye + looks * along - middle).length() < 0.5 + along * WIDE && ground.sees(eye, middle, &self.leaves)
        });
        self.pings[seat] = Some(Ping { at, person: person.map(|k| k as u8), friend, left: STAYS });
        events.push(Event::Pointed { by: seat as u8, x: at.x, y: at.y });
    }

    pub(crate) fn step_pings(&mut self) {
        for seat in 0..SEATS {
            let Some(ping) = &mut self.pings[seat] else {
                continue;
            };
            ping.left = ping.left.saturating_sub(1);
            if let Some(person) = ping.person.and_then(|k| self.people.get(k as usize)) {
                ping.at = person.pos.at_height(if person.is_up() { 2.35 } else { 0.7 });
            }
            if ping.left == 0 {
                self.pings[seat] = None;
            }
        }
    }

    /// What a mark is called where it is written.
    pub fn pointed_at(&self, ping: &Ping) -> &'static str {
        let Some(person) = ping.person.and_then(|k| self.people.get(k as usize)) else {
            return if ping.friend { "with me" } else { "here" };
        };
        match person.kind {
            Kind::Mark => "the name",
            _ if person.is_down() => "this one",
            Kind::Guard => "guard",
            Kind::Heavy => "rifle",
            Kind::Shield => "shield",
            Kind::Plated => "plates",
            Kind::Guest | Kind::Clerk => "someone",
        }
    }
}
