//! What a place has in it that kills and looks like bad luck: a glass one can pour
//! into, a tin of rat poison, and a great lamp on one chain. Who finds one dead of it
//! sees an accident: no alarm is raised for it, and the page does not count him found.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::minds::Noise;
use crate::pages::Way;
use crate::people::{Kind, Mind, STEP, steps};
use crate::place::{GLASS_AT, LAMP_AT, TIN, WINCH, place};
use crate::{Event, World};

/// From the first swallow to the floor.
pub const SICK: u32 = steps(9.0);
/// How high the lamp hangs, its foot, and how wide it is each way.
pub const LAMP_HANGS: f32 = 2.55;
pub const LAMP_WIDE: f32 = 0.8;
/// How far round it kills.
const LAMP_KILLS: f32 = 1.15;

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
    pub fn meets_lamp(&self, from: Vec3, to: Vec3) -> Option<f32> {
        if self.lamp != Lamp::Up {
            return None;
        }
        let reach = |wide: f32, low: f32, high: f32| {
            let (low, high) = ((LAMP_AT - vec2(wide, wide)).at_height(low), (LAMP_AT + vec2(wide, wide)).at_height(high));
            crate::place::enter(from, to - from, low, high).map(|met| met.share)
        };
        reach(LAMP_WIDE * 0.7, LAMP_HANGS, LAMP_HANGS + 0.5).or_else(|| reach(0.1, LAMP_HANGS, 3.6))
    }
}

/// Something of a trap one stands by, for the hand and for the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trap {
    Tin,
    Glass,
    Winch,
}

impl Trap {
    pub const ALL: [Trap; 3] = [Trap::Tin, Trap::Glass, Trap::Winch];

    pub fn at(self) -> Vec2 {
        match self {
            Trap::Tin => TIN,
            Trap::Glass => GLASS_AT.ground(),
            Trap::Winch => WINCH,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Trap::Tin => "rat poison",
            Trap::Glass => "his glass",
            Trap::Winch => "the lamp's winch",
        }
    }
}

impl World {
    /// Whether a trap is there to be used on this page, by a seat.
    pub fn is_set(&self, seat: usize, trap: Trap) -> bool {
        let quiet = self.page().way == Way::Quiet;
        let has = self.player(seat).is_some_and(|player| player.poison);
        match trap {
            Trap::Tin => quiet && !self.traps.tin_taken && !self.tally.mark,
            Trap::Glass => quiet && has && !self.traps.glass && !self.tally.mark,
            Trap::Winch => self.traps.lamp == Lamp::Up,
        }
    }

    /// Lets the lamp go.
    pub(crate) fn loose_lamp(&mut self, events: &mut Vec<Event>) {
        if self.traps.lamp == Lamp::Up {
            self.traps.lamp = Lamp::Falls { at: LAMP_HANGS, speed: 0.0 };
            events.push(Event::LampLoose { x: LAMP_AT.x, y: LAMP_AT.y });
        }
    }

    pub(crate) fn step_traps(&mut self, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        // The mark comes back to his glass.
        if self.traps.glass
            && let Some(mark) = self.people.first_mut()
            && mark.kind == Kind::Mark && mark.mind == Mind::Calm && mark.sick.is_none()
            && mark.way.is_empty() && mark.pos.distance(GLASS_AT.ground()) < 1.5 && mark.wait < steps(6.0)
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
            if at <= 0.0 {
                self.traps.lamp = Lamp::Down;
                noises.push(Noise { at: LAMP_AT, reach: 26.0, alarming: false, lure: true });
                events.push(Event::LampFell { x: LAMP_AT.x, y: LAMP_AT.y });
                for k in 0..self.people.len() {
                    let person = &self.people[k];
                    if person.is_up() && person.pos.distance(LAMP_AT) < LAMP_KILLS {
                        self.mishap(k, events);
                    }
                }
                for seat in 0..self.players.len() {
                    if self.player(seat).is_some_and(|player| player.is_up() && player.pos.distance(LAMP_AT) < LAMP_KILLS) {
                        self.hurt(seat, 90.0, LAMP_AT, events);
                    }
                }
            }
        }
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
                self.tally.mark = true;
                self.tally.mishap = true;
            }
            Kind::Guard | Kind::Heavy | Kind::Shield => self.tally.guards += 1,
            Kind::Guest | Kind::Clerk => self.tally.bystanders += 1,
        }
        events.push(Event::Mishap { person: k as u8, x: at.x, y: at.y });
        self.drop_gun(k);
    }

    /// Whether what stands where the lamp comes down would be under it.
    pub fn is_under_lamp(&self, at: Vec2) -> bool {
        at.distance(LAMP_AT) < LAMP_KILLS - 0.25
    }

    /// Whether a seat sees a trap, near enough to be told of it.
    pub fn knows_of(&self, seat: usize, trap: Trap) -> bool {
        let Some(player) = self.player(seat) else {
            return false;
        };
        self.is_set(seat, trap) && trap.at().distance(player.pos) < 9.0
            && place().sees(player.eye(), trap.at().at_height(1.5), &self.leaves)
    }
}
