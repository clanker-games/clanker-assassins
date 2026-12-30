//! One with a long rifle on a balcony over a loud page. A red line shows where it
//! looks, and it drags a little behind whoever moves: who stands is hit, and who runs,
//! goes in or gets something between is not. A shot from below ends it for a while.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::acts::Act;
use crate::figure::{Body, Hold, Stance};
use crate::minds::unit;
use crate::pages::Way;
use crate::people::{steps, struck};
use crate::player::{Felt, Player};
use crate::things::clouded;
use crate::{Event, SEATS, Shot, World, gear};

/// How tall one is who kneels at the rail.
const TALL: f32 = 1.55;
const HEALTH: f32 = 70.0;
const DAMAGE: f32 = 58.0;
/// How long the line has to stay on someone before a shot, and between two shots.
const SURE: u32 = steps(2.0);
const RESTS: u32 = steps(2.6);
/// How much of the way to whom it follows the line goes in a step.
const DRAGS: f32 = 0.055;
/// How far it sees, and how close is too close to look down on.
const FAR: f32 = 62.0;
const NEAR: f32 = 7.0;
/// Until the first is there once the waves are so far on, and until the next.
const FIRST: u32 = steps(4.0);
const NEXT: u32 = steps(38.0);
/// How long one stays who sees no one.
const BORED: u32 = steps(14.0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Marksman {
    /// Which balcony.
    pub nest: u8,
    pub health: f32,
    /// Whom the line follows, and where it ends.
    pub seat: Option<u8>,
    pub at: Vec3,
    /// Steps it has been on them, until the next shot, and since anyone was seen.
    pub sure: u32,
    pub rests: u32,
    pub idle: u32,
    /// How far down they have gone, 0 to 1.
    pub fall: f32,
    /// How they are seen, which no rule reads.
    pub body: Body,
}

impl Marksman {
    /// One who has just come out on balcony `k` of those at `nests`, and looks at `at`.
    pub fn new(k: usize, nests: &[Vec3], at: Vec3, rests: u32) -> Marksman {
        let nest = nests[k];
        let body = Body::new(nest, (at - nest).ground().angle(), 9);
        Marksman { nest: k as u8, health: HEALTH, seat: None, at, sure: 0, rests, idle: 0, fall: 0.0, body }
    }

    /// How they stand on the balcony at `nest`.
    pub fn stance(&self, nest: Vec3) -> Stance {
        let way = self.at - self.from(nest);
        let up = self.is_up();
        // Since the last shot: the kick of it, and then the bolt.
        let ago = RESTS.saturating_sub(self.rests);
        let bolts = up && (14..74).contains(&ago);
        Stance {
            heading: way.ground().angle(),
            pitch: trig::atan2(way.z, way.ground().length()),
            aim: if up { 1.0 } else { 0.0 },
            crouch: 0.35,
            hold: if up { Hold::Rifle } else { Hold::Nothing },
            down: !up,
            onto: -1.0,
            kick: if up && (1..12).contains(&ago) { (1.0 - ago as f32 / 12.0).powi(2) * 1.3 } else { 0.0 },
            act: if bolts { Act::Bolt } else { Act::None },
            done: if bolts { (ago - 14) as f32 / 60.0 } else { 0.0 },
            ..Stance::STILL
        }
    }

    pub fn is_up(&self) -> bool {
        self.fall == 0.0
    }

    /// The end of the rifle.
    pub fn from(&self, nest: Vec3) -> Vec3 {
        let eye = nest + vec3(0.0, 0.0, TALL - 0.2);
        eye + unit(self.at - eye) * 0.6
    }
}

impl World {
    /// Whether one at `nest` could see a player: outdoors, not too near, and with
    /// nothing between.
    fn overlooks(&self, nest: Vec3, player: &Player) -> bool {
        let ground = self.ground();
        let (eye, chest) = (nest + vec3(0.0, 0.0, TALL - 0.2), player.over(player.tall() * 0.7));
        let far = nest.ground().distance(player.pos);
        player.is_up() && !player.wears_theirs() && (NEAR..FAR).contains(&far) && !ground.room(player.at()).is_inside()
            && !clouded(&self.clouds, nest, player.at()) && ground.sees(eye, chest, &self.leaves)
    }

    pub(crate) fn step_nests(&mut self, events: &mut Vec<Event>) {
        let nests = self.ground().spots.nests;
        if self.page().way != Way::Loud || self.waves < self.hard().marksmen() || nests.is_empty() {
            self.nest_due = FIRST;
            return;
        }
        let Some(mut man) = self.marksman.take() else {
            self.nest_due = self.nest_due.saturating_sub(1);
            if self.nest_due == 0 && self.tick.is_multiple_of(20) {
                // From wherever one of the two is in sight, the nearest there is.
                let far = |nest: Vec3| {
                    self.left().filter(|(_, player)| self.overlooks(nest, player)).map(|(_, player)| nest.ground().distance(player.pos)).fold(999.0, f32::min)
                };
                let best = (0..nests.len()).map(|k| (far(nests[k]), k)).filter(|(far, _)| *far < FAR);
                if let Some((_, k)) = best.min_by(|a, b| a.0.total_cmp(&b.0)) {
                    let at = self.left().next().map_or(Vec3::ZERO, |(_, player)| player.at());
                    self.marksman = Some(Marksman::new(k, nests, at, steps(1.0)));
                    events.push(Event::Marksman { x: nests[k].x, y: nests[k].y });
                }
            }
            return;
        };
        let nest = nests[usize::from(man.nest) % nests.len()];
        if !man.is_up() {
            man.fall = (man.fall + 0.022).min(1.0);
            self.nest_due = self.nest_due.saturating_sub(1);
            self.marksman = (self.nest_due > 0).then_some(man);
            // The next one comes when there is someone to see.
            self.nest_due = self.nest_due.max(1);
            return;
        }
        man.rests = man.rests.saturating_sub(1);
        // They stay with whom they follow while they see them.
        let sees = |seat: usize| self.player(seat).is_some_and(|player| self.overlooks(nest, player));
        let seat = man.seat.map(usize::from).filter(|&seat| sees(seat)).or_else(|| (0..SEATS).find(|&seat| sees(seat)));
        if seat.map(|seat| seat as u8) != man.seat {
            man.sure = 0;
        }
        man.seat = seat.map(|seat| seat as u8);
        let Some(player) = seat.and_then(|seat| self.player(seat)) else {
            man.idle += 1;
            if man.idle > BORED {
                self.nest_due = FIRST;
            } else {
                self.marksman = Some(man);
            }
            return;
        };
        man.idle = 0;
        let chest = player.over(player.tall() * 0.68);
        man.at = man.at + (chest - man.at) * DRAGS;
        let on = (man.at - chest).length() < 0.45;
        man.sure = if on { man.sure + 1 } else { man.sure.saturating_sub(2) };
        if man.sure == SURE / 3 {
            events.push(Event::Lined { seat: seat.unwrap_or(0) as u8 });
        }
        if man.sure >= SURE && man.rests == 0 {
            (man.sure, man.rests) = (0, RESTS);
            let from = man.from(nest);
            events.push(Event::Shot { by: None, gun: gear::LONG_RIFLE, x: from.x, y: from.y });
            let shot = Shot { person: None, from, toward: unit(man.at - from), damage: DAMAGE, gun: gear::LONG_RIFLE };
            self.marksman = Some(man);
            self.shoot(None, shot, &mut Vec::new(), events);
            return;
        }
        self.marksman = Some(man);
    }

    /// Where along a shot from `from` to `to` the one on the balcony is met, 0 to 1,
    /// and whether it is the head.
    pub(crate) fn meets_marksman(&self, from: Vec3, to: Vec3) -> Option<(f32, bool)> {
        let man = self.marksman.as_ref().filter(|man| man.is_up())?;
        let nest = self.ground().spots.nests[usize::from(man.nest)];
        struck(from, to, nest, TALL)
    }

    pub(crate) fn hit_marksman(&mut self, by: u8, head: bool, damage: f32, events: &mut Vec<Event>) {
        let Some(man) = &mut self.marksman else {
            return;
        };
        man.health -= if head { 999.0 } else { damage };
        // It puts them off.
        man.sure = 0;
        man.rests = man.rests.max(steps(1.0));
        let left = man.health > 0.0;
        if let Some(player) = self.players.get_mut(usize::from(by)).and_then(Option::as_mut) {
            player.feels(if !left { Felt::Killed } else { Felt::Hit });
        }
        if !left {
            man.fall = 0.01;
            self.nest_due = NEXT;
            self.tally.guards += 1;
            events.push(Event::MarksmanDown { by });
        }
    }

    /// Whether the red line is on `seat`, and how sure it is, 0 to 1.
    pub fn lined(&self, seat: usize) -> Option<f32> {
        let man = self.marksman.as_ref().filter(|man| man.is_up() && man.seat == Some(seat as u8))?;
        Some((man.sure as f32 / SURE as f32).min(1.0))
    }
}
