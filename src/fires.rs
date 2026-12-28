//! A loud page with no safe: boxes of papers that lie about a house, to be burnt. A
//! fire is lit by a hand or a charge and takes a while, and whoever comes for the two
//! stamps it out if no one keeps them off it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::minds::Noise;
use crate::people::steps;
use crate::place::{FLOOR, Stand};
use crate::{Event, World};

/// A box of papers: the middle of what it stands on, where one stands to light it, and
/// what one calls it.
#[derive(Clone, Copy, Debug)]
pub struct Papers {
    pub at: Vec3,
    pub by: Vec2,
    pub name: &'static str,
}

impl Papers {
    /// Where one stands by it, on the floor it is on.
    pub fn foot(&self) -> Vec3 {
        self.by.at_height((self.at.z / FLOOR).floor() * FLOOR)
    }
}

/// How long a box burns until there is nothing left to read.
pub const BURNS: u32 = steps(26.0);
/// What a charge beside it is worth of that.
const BLOWN: u32 = steps(12.0);
/// How long until the smoke is noticed: a bell goes, whoever is left to hear it.
const SMELT: u32 = steps(6.0);
/// How long one who comes has a foot in it before it is out.
const STAMPS: u32 = steps(1.4);

/// How a box fares. What has burnt stays burnt when the fire is put out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fire {
    pub lit: bool,
    pub burnt: u32,
    pub stamped: u32,
}

impl Fire {
    pub fn is_ash(&self) -> bool {
        self.burnt >= BURNS
    }

    /// How much of it is gone, to 1.
    pub fn share(&self) -> f32 {
        (self.burnt as f32 / BURNS as f32).min(1.0)
    }
}

impl World {
    /// The boxes of the page with how each fares.
    pub fn papers(&self) -> impl Iterator<Item = (usize, &'static Papers, &Fire)> {
        self.page().papers.iter().zip(&self.fires).enumerate().map(|(k, (papers, fire))| (k, papers, fire))
    }

    /// Which box one who stands at `at` could set alight.
    pub(crate) fn unlit(&self, near: impl Fn(Vec3) -> bool) -> Option<u8> {
        self.papers().find(|(_, papers, fire)| !fire.lit && !fire.is_ash() && near(papers.at.ground().at_height(papers.foot().z))).map(|(k, ..)| k as u8)
    }

    pub(crate) fn light(&mut self, k: usize, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let at = self.page().papers[k].at;
        self.fires[k].lit = true;
        self.fires[k].stamped = 0;
        events.push(Event::Lit { x: at.x, y: at.y });
        noises.push(Noise::soft(at, 6.0));
    }

    /// A charge that goes off beside a box lights it, and leaves less to burn.
    pub(crate) fn blow_papers(&mut self, at: Vec3, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let blown = at;
        for k in 0..self.fires.len() {
            let at = self.page().papers[k].at;
            // Not through a wall.
            let from = blown + ((at - blown).ground().normalized() * 0.3).at_height(0.0);
            if (at - blown).ground().length() < 2.2 && !self.fires[k].is_ash() && self.ground().reaches(from.ground().at_height(self.page().papers[k].foot().z), at.ground().at_height(self.page().papers[k].foot().z), &self.leaves)
                && (at.z - blown.z).abs() < 2.0 {
                if !self.fires[k].lit {
                    self.light(k, noises, events);
                }
                self.fires[k].burnt += BLOWN;
            }
        }
    }

    /// Where a fire burns that those who come could put out.
    pub(crate) fn fires_by(&self) -> Vec<Vec3> {
        self.papers().filter(|(_, _, fire)| fire.lit).map(|(_, papers, _)| papers.foot()).collect()
    }

    pub(crate) fn step_fires(&mut self, events: &mut Vec<Event>) {
        if self.fires.iter().any(|fire| fire.lit && fire.burnt >= SMELT) {
            self.raise_alarm(events);
        }
        for k in 0..self.fires.len() {
            let papers = &self.page().papers[k];
            let foot = self.people.iter().any(|person| {
                person.kind.is_heavy() && person.is_up() && !person.is_dazed() && person.at().far(papers.foot()) < 1.0
            });
            let fire = &mut self.fires[k];
            if !fire.lit {
                continue;
            }
            fire.burnt += 1;
            fire.stamped = if foot { fire.stamped + 1 } else { 0 };
            let (x, y) = (papers.at.x, papers.at.y);
            if fire.is_ash() {
                fire.lit = false;
                self.tally.loot += 1;
                events.push(Event::Ash { x, y });
            } else if fire.stamped > STAMPS {
                (fire.lit, fire.stamped) = (false, 0);
                events.push(Event::FireOut { x, y });
            }
        }
    }
}
