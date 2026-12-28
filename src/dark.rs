//! The power of the house: a box on an outside wall that puts out every lamp indoors,
//! until a guard has walked to it or it comes back by itself.

use crate::minds::Noise;
use crate::people::{Kind, Mind, steps};
use crate::place::Stand;
use crate::{Event, World};

/// How long the lamps stay out if no one sees to it, and how long a hand at the box
/// takes to bring them back.
pub const LASTS: u32 = steps(60.0);
const MENDS: u32 = steps(2.5);
/// What a guard sees in the dark of what he would, and how much wider his shots go.
pub const DIM_SIGHT: f32 = 0.42;
pub const BLIND_AIM: f32 = 1.9;
/// How far off one is sent to see to it from.
const SENT: f32 = 70.0;

impl World {
    pub fn is_dark(&self) -> bool {
        self.dark > 0
    }

    /// Puts the lamps out, and sends the nearest guard who has nothing on his hands.
    pub(crate) fn cut_power(&mut self, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let spots = &self.ground().spots;
        let at = spots.fuses.at_height(spots.high.fuses);
        self.dark = LASTS;
        noises.push(Noise { at, reach: 6.0, alarming: false, lure: false });
        events.push(Event::PowerCut { x: at.x, y: at.y });
        // Where he would stand before it. He is sent, so it is not for him to weigh.
        let before = at + (spots.fuses_out * 0.7).at_height(0.0);
        let free = |person: &&mut crate::people::Person| {
            person.kind == Kind::Guard && person.is_up() && person.mind == Mind::Calm && person.at().far(at) < SENT && person.minds.is_none()
        };
        let sent = self.people.iter_mut().filter(free).min_by(|a, b| a.at().far(at).total_cmp(&b.at().far(at)));
        if let Some(guard) = sent {
            guard.way.clear();
            guard.mind = Mind::Check { at: before, left: steps(6.0) };
        }
    }

    pub(crate) fn step_dark(&mut self, events: &mut Vec<Event>) {
        if self.dark == 0 {
            return;
        }
        let spots = &self.ground().spots;
        let at = spots.fuses.at_height(spots.high.fuses);
        let mends = self.people.iter().any(|person| {
            person.kind == Kind::Guard && person.is_unaware() && person.at().far(at) < 2.4 && person.speed < 0.3
        });
        self.dark -= 1;
        if mends {
            self.dark = self.dark.min(MENDS);
        }
        if self.dark == 0 {
            events.push(Event::PowerBack { x: at.x, y: at.y });
        }
    }
}
