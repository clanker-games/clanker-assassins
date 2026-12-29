//! The belt: which place of it is in hand, what using it does, and which piece of
//! gear would help here. The owner asked for "smart inventories", and this plan's
//! reading of it is a belt that sorts itself: it lights what helps, one button takes
//! that out, and rounds and rocks go to their places as one walks over them.

use engine::prelude::*;

use crate::gear::{Arm, Gear, Pouch, thrown};
use crate::minds::Noise;
use crate::pages::Way;
use crate::place::Stand;
use crate::people::{Kind, Mind, steps, wrapped};
use crate::player::Task;
use crate::things::{FILLS, ROCK_HEARD, Thing};
use crate::{Event, GEAR, SLOTS, World};

/// How long a medkit takes, and how much it mends.
pub const MENDS: u32 = steps(1.3);
const MENDED: f32 = 70.0;
/// How long a jammer keeps every call in.
pub const JAMS_FOR: u32 = steps(20.0);
/// How near a friend one mends.
const FRIEND: f32 = 2.4;

impl World {
    /// The place on a seat's belt that would help here and now, if one would.
    pub fn suggests(&self, seat: usize) -> Option<usize> {
        let player = self.player(seat).filter(|player| player.is_up())?;
        let has = |gear: Gear| player.belt.iter().position(|pouch| pouch.gear == gear && pouch.is_ready());
        let at = player.pos;
        let friend = self.left().find(|(other, _)| *other != seat).map(|(_, them)| them);
        // The hurt first.
        let hurt = player.health < 45.0 && player.hurt > 50
            || friend.is_some_and(|them| them.is_up() && them.health < 45.0 && them.at().far(player.at()) < FRIEND);
        if let Some(k) = has(Gear::Medkit).filter(|_| hurt) {
            return Some(k);
        }
        let up = || self.people.iter().filter(|person| person.is_up());
        let fights = |mind: &Mind| matches!(mind, Mind::Fight { .. });
        if self.alarm.is_none()
            && let Some(k) = has(Gear::Jammer).filter(|_| self.jam == 0 && up().any(|person| person.calling.is_some()))
        {
            return Some(k);
        }
        // Those who shoot at them, near enough to see them.
        let ground = self.ground();
        let eye = player.eye();
        let foes = up().filter(|person| {
            fights(&person.mind) && person.at().far(player.at()) < 20.0 && ground.sees(eye, person.chest(), &self.leaves)
        });
        let foes = foes.count();
        let down = friend.is_some_and(|them| them.down.is_some() && them.pos.distance(at) < 14.0);
        if let Some(k) = has(Gear::Smoke).filter(|_| self.clouds.is_empty() && (down && foes > 0 || foes > 1 && player.health < 40.0)) {
            return Some(k);
        }
        if let Some(k) = has(Gear::Flash).filter(|_| foes > 1) {
            return Some(k);
        }
        let low = player.arms.iter().all(|arm| u32::from(arm.spare) * 4 <= u32::from(arm.most()));
        if let Some(k) = has(Gear::Rounds).filter(|_| low) {
            return Some(k);
        }
        if let Some(k) = has(Gear::Charge) {
            let loud = self.page().way == Way::Loud;
            let set = self.things.iter().any(|thing| thing.gear == Gear::Charge);
            let by_safe = player.at().far(self.safe()) < 2.0 && self.drill.on && !self.drill.open && !self.drill.blown;
            let by_door = matches!(self.task(seat), Some(Task::Pick { .. } | Task::Light { .. }));
            if loud && !set && (by_safe || by_door) {
                return Some(k);
            }
        }
        if has(Gear::LockGun).is_some() {
            // It is used by the hand that works at the lock.
            let k = player.belt.iter().position(|pouch| pouch.gear == Gear::LockGun);
            if matches!(self.task(seat), Some(Task::Pick { .. } | Task::Force { .. } | Task::Fix)) {
                return k;
            }
        }
        // A guard in the way who knows nothing yet: something to hear elsewhere.
        let in_way = up().any(|person| {
            person.kind.is_armed() && person.mind == Mind::Calm && person.at().far(player.at()) < ROCK_HEARD
                && wrapped((person.pos - at).angle() - player.heading).abs() < 1.0
                && ground.sees(eye, person.chest(), &self.leaves)
        });
        if in_way && player.drawn_foes == 0 {
            return has(Gear::Ringer).or_else(|| has(Gear::Rock));
        }
        None
    }

    /// The place `a` takes out now: what helps here, and else the next there is
    /// anything in. None when that is the one in hand already.
    pub fn next_pick(&self, seat: usize) -> Option<usize> {
        let player = self.player(seat).filter(|player| player.is_up())?;
        let pick = usize::from(player.pick);
        let next = (1..=3).map(|k| (pick + k) % 3).find(|&k| player.belt[k].left > 0);
        self.suggests(seat).filter(|&k| k != pick).or(next).filter(|&k| k != pick)
    }

    /// Which place is in hand, and what a hand does with it.
    pub(crate) fn step_belt(&mut self, seat: usize, input: &Input, pressed: &Input, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let by = seat as u8;
        let suggests = if pressed.a { self.suggests(seat) } else { None };
        let Some(player) = self.players[seat].as_mut().filter(|player| player.is_up()) else {
            return;
        };
        let was = player.pick;
        let held = &player.belt[usize::from(player.pick) % 3];
        let set = held.gear == Gear::Charge && self.things.iter().any(|thing| thing.gear == Gear::Charge && thing.by == by);
        if !held.is_ready() && !set && player.threw > 30 && player.mend == 0
            && let Some(next) = player.belt.iter().position(Pouch::is_ready)
        {
            // The last of it is gone, and the hand goes to what there still is.
            player.pick = next as u8;
        }
        if pressed.a {
            // What helps here, and else the next there is anything in.
            let next = (1..=3).map(|k| (usize::from(player.pick) + k) % 3).find(|&k| player.belt[k].left > 0);
            player.pick = suggests.filter(|&k| k != usize::from(player.pick)).or(next).unwrap_or(0) as u8;
        }
        if input.wheel != 0 {
            // The next place there is anything in, the way the wheel went.
            let by = if input.wheel > 0 { 1 } else { 2 };
            let next = (1..=2).map(|k| (usize::from(player.pick) + k * by) % 3).find(|&k| player.belt[k].is_ready());
            player.pick = next.map_or(player.pick, |k| k as u8);
        }
        for (k, slot) in SLOTS[2..].iter().enumerate() {
            if pressed.held(*slot) {
                player.pick = k as u8;
            }
        }
        if player.pick != was {
            player.wind = 0;
            events.push(Event::Picks { by });
        }
        if player.mend > 0 {
            player.mend -= 1;
            if player.mend == 0 {
                self.mend(seat, events);
            }
            return;
        }
        if player.dragging.is_some() || player.doing.is_some() {
            player.wind = 0;
            return;
        }
        let k = usize::from(player.pick);
        let pouch = player.belt[k];
        let gear = pouch.gear;
        // One that is set already answers to the button whatever is left.
        let set = self.things.iter().position(|thing| thing.gear == Gear::Charge && thing.by == by);
        if gear == Gear::Charge
            && pressed.held(GEAR)
            && let Some(set) = set
        {
            let charge = self.things.remove(set);
            self.blast(charge.at, by, noises, events);
            return;
        }
        let ground = self.ground();
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        if pouch.left == 0 {
            if pressed.held(GEAR) && gear != Gear::LockGun {
                events.push(Event::Dry { by });
            }
            return;
        }
        if gear.is_thrown() {
            if pressed.held(GEAR) {
                player.wind = 1;
            } else if input.held(GEAR) && player.wind > 0 {
                player.wind = player.wind.saturating_add(1);
            } else if player.wind > 0 {
                // Let go: it flies.
                player.wind = 0;
                player.belt[k].left -= 1;
                player.threw = 0;
                let looks = player.looks();
                let thing = Thing { gear, by, at: player.throws_from(), vel: thrown(looks), age: 0, still: None, left: 1 };
                events.push(Event::Threw { by, x: player.pos.x, y: player.pos.y });
                self.put_thing(thing);
            }
            // Raising a gun, or thinking better of it, puts it back.
            if (pressed.held(crate::AIM) || pressed.held(crate::DRAW))
                && let Some(player) = self.players[seat].as_mut()
            {
                player.wind = 0;
            }
            return;
        }
        if !pressed.held(GEAR) {
            return;
        }
        match gear {
            Gear::Charge => {
                // On what is before the hand, or on the floor there.
                let (eye, ahead) = (player.eye() - vec3(0.0, 0.0, 0.35), Vec2::from_angle(player.heading));
                let to = eye + ahead.at_height(0.0) * 1.5;
                let at = match ground.ray(eye, to, &self.leaves) {
                    Some(met) => eye + (to - eye) * met.share + met.out * 0.05,
                    None => (player.pos + ahead * 0.8).at_height(player.z + 0.06),
                };
                player.belt[k].left -= 1;
                events.push(Event::SetDown { by, x: at.x, y: at.y });
                self.put_thing(Thing { gear, by, at, vel: Vec3::ZERO, age: 0, still: Some(0), left: 1 });
            }
            Gear::Rounds => {
                let at = player.at() + (Vec2::from_angle(player.heading) * 0.7).at_height(0.0);
                let at = ground.pushed(at, 0.3, &self.leaves, true).at_height(at.z);
                let at = at.ground().at_height(ground.floor(at));
                player.belt[k].left -= 1;
                events.push(Event::SetDown { by, x: at.x, y: at.y });
                self.put_thing(Thing { gear, by, at, vel: Vec3::ZERO, age: 0, still: Some(0), left: FILLS });
            }
            Gear::Medkit => {
                if self.worse(seat).is_some() {
                    let player = self.players[seat].as_mut().expect("they stand here");
                    player.mend = MENDS;
                    player.reload = 0;
                } else {
                    events.push(Event::Dry { by });
                }
            }
            Gear::Jammer => {
                player.belt[k].left -= 1;
                self.jam = JAMS_FOR;
                events.push(Event::Jammed { by });
            }
            _ => {}
        }
    }

    /// Who a medkit of `seat` would mend: the worse off of the two, if either needs it.
    pub fn worse(&self, seat: usize) -> Option<usize> {
        let own = self.player(seat)?;
        let near = self.left().filter(|(other, them)| {
            *other == seat || them.is_up() && them.at().far(own.at()) < FRIEND
        });
        near.filter(|(_, them)| them.health < 96.0)
            .min_by(|a, b| a.1.health.total_cmp(&b.1.health))
            .map(|(who, _)| who)
    }

    fn mend(&mut self, seat: usize, events: &mut Vec<Event>) {
        let Some(who) = self.worse(seat) else {
            return;
        };
        let used = self.players[seat].as_mut().and_then(|player| {
            player.belt.iter_mut().find(|pouch| pouch.gear == Gear::Medkit && pouch.left > 0)
        });
        let Some(used) = used else {
            return;
        };
        used.left -= 1;
        if let Some(them) = self.players[who].as_mut() {
            them.health = (them.health + MENDED).min(100.0);
            events.push(Event::Mended { seat: who as u8 });
        }
    }

    /// Fills a player's guns from a bag of rounds.
    pub(crate) fn fill_from(&mut self, seat: usize, bag: usize, events: &mut Vec<Event>) {
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        for arm in &mut player.arms {
            arm.spare = arm.spare.max(arm.most() - arm.gun().clip.min(arm.most()));
        }
        let at = player.pos;
        if let Some(bag) = self.things.get_mut(bag) {
            bag.left -= 1;
        }
        events.push(Event::Took { by: seat as u8, x: at.x, y: at.y });
    }

    /// Takes a gun off the floor, in place of the one of its size; what one had
    /// lies there then.
    pub(crate) fn take_gun(&mut self, seat: usize, lies: usize, events: &mut Vec<Event>) {
        if lies >= self.drops.len() {
            return;
        }
        let lying = self.drops.remove(lies);
        let Some(player) = self.players[seat].as_mut() else {
            return;
        };
        let long = lying.arm.gun().is_long();
        let old = match player.arms.iter().position(|arm| arm.gun().is_long() == long) {
            Some(k) => {
                let old = std::mem::replace(&mut player.arms[k], lying.arm);
                player.arm = k as u8;
                Some(old)
            }
            None => {
                player.arms.insert(0, lying.arm);
                player.arm = 0;
                None
            }
        };
        player.drawn = true;
        player.reload = 0;
        player.until = 14;
        events.push(Event::Drew { by: seat as u8 });
        if let Some(old) = old {
            self.lay_gun(old, lying.at, lying.turn);
        }
    }

    /// Those on `kind`'s side of a noise, for the sights: how many would come.
    pub fn hears_rock(&self, at: Vec3) -> usize {
        (self.people.iter())
            .filter(|person| person.kind.is_armed() && person.kind != Kind::Mark && person.is_unaware() && !matches!(person.mind, Mind::Answer { .. }))
            .filter(|person| crate::minds::heard_from(person.at(), at) < ROCK_HEARD)
            .count()
    }
}

/// Whether a gun has nothing left at all.
pub fn is_spent(arm: &Arm) -> bool {
    arm.clip == 0 && arm.spare == 0
}
