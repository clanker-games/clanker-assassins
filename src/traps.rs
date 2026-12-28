//! What a place has in it that kills and looks like bad luck: a glass one can pour
//! into, a tin of rat poison, and a great lamp on one chain. Who finds one dead of it
//! sees an accident: no alarm is raised for it, and the page does not count him found.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::minds::{BEHIND, Noise};
use crate::pages::Way;
use crate::people::{Kind, Mind, STEP, steps, wrapped};
use crate::place::{Spots, Stand};
use crate::{Event, World};

/// From the first swallow to the floor.
pub const SICK: u32 = steps(9.0);
/// How far past its own width it kills.
const KILLS: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Lamp {
    Up,
    Falls { at: f32, speed: f32 },
    Down,
}

/// The state of a place's traps.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Traps {
    pub tin_taken: bool,
    /// The mark's own glass has something in it.
    pub glass: bool,
    pub lamp: Lamp,
}

impl Traps {
    pub const SET: Traps = Traps { tin_taken: false, glass: false, lamp: Lamp::Up };

    /// How far along a line from `from` to `to` meets the lamp or the chain it hangs
    /// on, 0 to 1.
    pub fn meets_lamp(&self, spots: &Spots, from: Vec3, to: Vec3) -> Option<f32> {
        if self.lamp != Lamp::Up {
            return None;
        }
        let reach = |wide: f32, low: f32, high: f32| {
            let (low, high) = ((spots.lamp - vec2(wide, wide)).at_height(low), (spots.lamp + vec2(wide, wide)).at_height(high));
            crate::place::enter(from, to - from, low, high).map(|met| met.share)
        };
        // The lamp, or a load, and the chain above it.
        let (hangs, thick) = (spots.hangs, spots.wide_lamp * 0.62);
        reach(spots.wide_lamp * 0.7, hangs, hangs + thick).or_else(|| reach(0.1, hangs, hangs + 1.05 + 3.0 * (hangs - 2.55).max(0.0)))
    }
}

/// Something of a trap one stands by, for the hand and for the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trap {
    Tin,
    Glass,
    Winch,
    Fuses,
    /// An edge someone looks out from.
    Edge,
}

impl Trap {
    pub const ALL: [Trap; 5] = [Trap::Tin, Trap::Glass, Trap::Winch, Trap::Fuses, Trap::Edge];

    /// Where it is, on its floor.
    pub fn on(self, spots: &Spots) -> Option<Vec3> {
        let high = &spots.high;
        let up = match self {
            Trap::Tin => high.tin,
            Trap::Glass => spots.glass.map_or(0.0, |glass| glass.z - 1.0),
            Trap::Winch => high.winch,
            Trap::Fuses => high.fuses,
            Trap::Edge => 0.0,
        };
        self.at(spots).map(|at| at.at_height(up))
    }

    /// The same, seen from above.
    pub fn at(self, spots: &Spots) -> Option<Vec2> {
        match self {
            Trap::Tin => spots.tin,
            Trap::Glass => spots.glass.map(Vec3::ground),
            Trap::Winch => Some(spots.winch),
            Trap::Fuses => Some(spots.fuses),
            Trap::Edge => spots.edge,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Trap::Tin => "rat poison",
            Trap::Glass => "the name's glass",
            Trap::Winch => "the winch",
            Trap::Fuses => "fuse box",
            Trap::Edge => "the edge",
        }
    }
}

impl World {
    /// Whether a trap is there to be used on this page, by a seat.
    pub fn is_set(&self, seat: usize, trap: Trap) -> bool {
        let quiet = self.page().way == Way::Quiet;
        let spots = &self.ground().spots;
        let has = self.player(seat).is_some_and(|player| player.poison);
        match trap {
            Trap::Tin => quiet && spots.tin.is_some() && !self.traps.tin_taken && !self.tally.mark,
            Trap::Glass => quiet && spots.glass.is_some() && has && !self.traps.glass && !self.tally.mark,
            Trap::Winch => self.traps.lamp == Lamp::Up,
            Trap::Fuses => self.dark == 0,
            Trap::Edge => quiet && !self.tally.mark && !self.page().alive,
        }
    }

    /// Lets the lamp go.
    pub(crate) fn loose_lamp(&mut self, events: &mut Vec<Event>) {
        let lamp = self.ground().spots.lamp;
        if self.traps.lamp == Lamp::Up {
            self.traps.lamp = Lamp::Falls { at: self.ground().spots.hangs, speed: 0.0 };
            events.push(Event::LampLoose { x: lamp.x, y: lamp.y });
        }
    }

    pub(crate) fn step_traps(&mut self, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let spots = &self.ground().spots;
        let (lamp, kills, floor) = (spots.lamp, spots.wide_lamp + KILLS, spots.high.lamp);
        let under = lamp.at_height(floor);
        // The mark comes back to his glass.
        if self.traps.glass
            && let Some(mark) = self.people.first_mut()
            && mark.kind == Kind::Mark && mark.mind == Mind::Calm && mark.sick.is_none()
            && mark.way.is_empty() && spots.glass.is_some_and(|glass| mark.pos.distance(glass.ground()) < 1.5 && (glass.z - mark.z).abs() < 2.0) && mark.wait < steps(6.0)
        {
            mark.sick = Some(SICK);
            self.traps.glass = false;
            events.push(Event::Drank { x: mark.pos.x, y: mark.pos.y });
        }
        for k in 0..self.people.len() {
            let person = &mut self.people[k];
            if !person.is_up() {
                continue;
            }
            if let Some(left) = person.sick {
                person.sick = Some(left.saturating_sub(1));
                if left == 0 {
                    person.sick = None;
                    self.mishap(k, events);
                }
            }
        }
        if let Lamp::Falls { at, speed } = self.traps.lamp {
            let speed = speed + 9.8 * STEP;
            let at = at - speed * STEP;
            self.traps.lamp = Lamp::Falls { at, speed };
            if at <= floor {
                self.traps.lamp = Lamp::Down;
                noises.push(Noise { at: under, reach: 26.0, alarming: false, lure: true });
                events.push(Event::LampFell { x: lamp.x, y: lamp.y });
                for k in 0..self.people.len() {
                    let person = &self.people[k];
                    if person.is_up() && person.at().far(under) < kills {
                        self.mishap(k, events);
                    }
                }
                for seat in 0..self.players.len() {
                    if self.player(seat).is_some_and(|player| player.is_up() && player.at().far(under) < kills) {
                        self.hurt(seat, 90.0, lamp, events);
                    }
                }
            }
        }
    }

    /// The one a seat could push off the edge they look out from: anyone who stands
    /// there with their back turned.
    pub(crate) fn to_push(&self, seat: usize) -> Option<u8> {
        let (edge, player) = (self.ground().spots.edge.filter(|_| self.page().way == Way::Quiet), self.player(seat)?);
        let k = self.people.iter().position(|person| {
            let near = person.pos.distance(player.pos) < 1.5 && (person.z - player.z).abs() < 0.8;
            // Not one who is wanted alive.
            if !near || !person.is_unaware() || person.kind == Kind::Mark && self.page().alive {
                return false;
            }
            let looks_out = edge.is_some_and(|edge| person.pos.distance(edge) < 1.3 && person.z < 1.0) && person.speed < 0.2
                && wrapped((player.pos - person.pos).angle() - person.heading).abs() > BEHIND;
            // At the sea or over the valley, or at any rail with a long way down behind it.
            looks_out || self.is_at_brink(person, player.pos)
        })?;
        Some(k as u8)
    }

    /// Over the edge, and the sea has them, or the valley.
    pub(crate) fn push(&mut self, k: usize, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let person = &self.people[k];
        let ahead = Vec2::from_angle(person.heading);
        if let Some((to, _)) = self.ground().brink(person.at(), ahead) {
            return self.topple(k, to, events);
        }
        self.mishap(k, events);
        let person = &mut self.people[k];
        person.hidden = true;
        person.pos += ahead * 1.4;
        let at = person.pos;
        if self.ground().room(at) == crate::place::Room::Drop {
            events.push(Event::Fell { x: at.x, y: at.y });
            return;
        }
        noises.push(Noise { at: at.at_height(0.0), reach: 11.0, alarming: false, lure: true });
        events.push(Event::Splash { x: at.x, y: at.y });
    }

    /// Someone goes over a rail, and lies where they come down: a slip, to whoever finds them.
    fn topple(&mut self, k: usize, to: Vec2, events: &mut Vec<Event>) {
        self.mishap(k, events);
        let person = &mut self.people[k];
        person.pos = to;
        // Gone from under their feet.
        person.z -= 0.35;
        person.onto = 1.0;
        events.push(Event::Fell { x: to.x, y: to.y });
    }

    /// A hand comes up over the edge and takes hold of who stands there.
    pub(crate) fn pull(&mut self, seat: usize, k: usize, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let ground = self.ground();
        let Some(player) = self.player(seat) else {
            return;
        };
        let Some(line) = player.grip.map(|grip| &ground.lines[usize::from(grip.line)]) else {
            return;
        };
        let at = player.at();
        // Beside whoever pulls, not on top of them.
        let to = [0.45f32, -0.45].map(|aside| player.pos + line.out * 0.5 + line.out.perpendicular() * aside);
        let to = to.into_iter().find(|to| ground.fits_as(to.at_height(at.z), 0.12, 1.2)).unwrap_or(player.pos + line.out * 0.5);
        noises.push(Noise::soft(at, 3.0));
        if ground.is_void(to) {
            // No one ever finds them.
            self.mishap(k, events);
            let person = &mut self.people[k];
            (person.hidden, person.pos) = (true, to);
            events.push(Event::Fell { x: to.x, y: to.y });
            return;
        }
        self.topple(k, to, events);
        self.people[k].z = at.z + 1.2;
    }

    /// Someone dies of what looks like bad luck.
    fn mishap(&mut self, k: usize, events: &mut Vec<Event>) {
        let person = &mut self.people[k];
        let at = person.pos;
        let back = at + Vec2::from_angle(person.heading) * -1.0;
        person.put_down(true, back);
        person.mishap = true;
        match person.kind {
            Kind::Mark => {
                self.count_marks();
                self.tally.mishap = true;
            }
            Kind::Guard | Kind::Heavy | Kind::Shield | Kind::Plated => self.tally.guards += 1,
            Kind::Guest | Kind::Clerk => self.tally.bystanders += 1,
        }
        events.push(Event::Mishap { person: k as u8, x: at.x, y: at.y });
        self.drop_gun(k);
    }

    /// Whether what stands where the lamp comes down would be under it.
    pub fn is_under_lamp(&self, at: impl Stand) -> bool {
        let spots = &self.ground().spots;
        at.feet().far(spots.lamp.at_height(spots.high.lamp)) < self.ground().spots.wide_lamp + KILLS - 0.25
    }

    /// Whether a seat sees a trap, near enough to be told of it.
    pub fn knows_of(&self, seat: usize, trap: Trap) -> bool {
        let Some(player) = self.player(seat) else {
            return false;
        };
        self.is_set(seat, trap) && trap.on(&self.ground().spots).is_some_and(|at| {
            at.far(player.at()) < 9.0 && self.ground().sees(player.eye(), at + vec3(0.0, 0.0, 1.5), &self.leaves)
        })
    }
}
