//! What is thrown, set down or dropped: rocks, phones that ring, smoke, flashes and
//! charges, the guns on the floor, and the glass that breaks. The rules' lengths are
//! meters.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::gear::{Arm, Gear, MOST_ROCKS, PISTOL, REVOLVER, RIFLE, Rounds, thrown};
use crate::minds::{Noise, unit};
use crate::people::{Kind, Mind, STEP, steps, struck, wrapped};
use crate::place::{DOOR, Leaf, Place, Room, Stand};
use crate::windows::Pane;
use crate::{Event, World};

/// How far a rock on the floor is heard, a pane that breaks, a phone, and a charge.
pub const ROCK_HEARD: f32 = 13.0;
pub const GLASS_HEARD: f32 = 18.0;
pub const RING_HEARD: f32 = 15.0;
const BLAST_HEARD: f32 = 80.0;
/// When smoke comes and a flash goes, after the throw, and when a phone begins to
/// ring, after it lands.
const SMOKES: u32 = steps(0.9);
const FLASHES: u32 = steps(1.1);
/// The same for one thrown at the two, who are given the time to turn away.
const WARNS: u32 = steps(1.8);
/// How long one is blind whom a flash met, and how long a guard has a phone at his ear.
pub const BLINDS: u32 = steps(1.4);
pub const ANSWERS: u32 = steps(7.0);
pub const RINGS: u32 = steps(2.0);
/// How long a phone rings, and a cloud hangs.
const RINGS_FOR: u32 = steps(24.0);
pub const CLOUD_FOR: u32 = steps(9.0);
/// How wide a cloud is at its widest.
pub const CLOUD: f32 = 3.0;
/// How far a flash and a charge reach.
const FLASH: f32 = 11.0;
const BLAST: f32 = 6.0;
/// What a charge on the safe's door is worth of drilling.
pub const BLOWS: u32 = steps(15.0);
/// How often a bag of rounds is drawn from.
pub const FILLS: u8 = 4;
/// The most there are of each on the floor.
const MOST_DROPS: usize = 14;
const MOST_THINGS: usize = 20;
/// Who has thrown what those who come throw.
pub const THEIRS: u8 = u8::MAX;

/// Something that flies, or has come to lie somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    pub gear: Gear,
    pub by: u8,
    pub at: Vec3,
    pub vel: Vec3,
    /// Steps since it left the hand, and since it lay still, once it does.
    pub age: u32,
    pub still: Option<u32>,
    /// What is left in it, for a bag.
    pub left: u8,
}

impl Thing {
    /// A flash that is not one of the two's, and is about to go.
    pub fn is_theirs(&self) -> bool {
        self.gear == Gear::Flash && self.by == THEIRS
    }

    pub fn is_ringing(&self) -> bool {
        self.gear == Gear::Ringer && self.still.is_some_and(|since| since >= RINGS)
    }
}

/// Smoke.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cloud {
    pub at: Vec3,
    pub age: u32,
}

impl Cloud {
    pub fn wide(&self) -> f32 {
        let (age, left) = (self.age as f32 / 45.0, CLOUD_FOR.saturating_sub(self.age) as f32 / 60.0);
        CLOUD * age.min(1.0) * left.min(1.0)
    }
}

/// A gun on the floor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drop {
    pub arm: Arm,
    pub at: Vec3,
    pub turn: f32,
}

/// Whether smoke stands between two places. Two who stand face to face in it see
/// each other.
pub fn clouded(clouds: &[Cloud], from: Vec3, to: Vec3) -> bool {
    let (a, b) = (from.ground(), to.ground());
    let way = b - a;
    let long = way.length();
    if long < 1.6 {
        return false;
    }
    clouds.iter().any(|cloud| {
        let along = ((cloud.at.ground() - a).dot(way) / (long * long)).clamp(0.0, 1.0);
        let up = from.z + (to.z - from.z) * along - cloud.at.z;
        (-1.5..2.2).contains(&up) && (a + way * along).distance(cloud.at.ground()) < cloud.wide() * 0.85
    })
}

/// One step of flight, and what came of it.
struct Flown {
    at: Vec3,
    vel: Vec3,
    /// It met the floor or a wall, hard enough to hear.
    knocks: bool,
}

/// Bounces a thing through one step. `whole` are the panes not broken yet.
fn fly(ground: &Place, leaves: &[Leaf], at: Vec3, vel: Vec3) -> Flown {
    let mut vel = vel;
    vel.z -= 11.0 * STEP;
    let to = at + vel * STEP;
    if let Some(met) = ground.ray(at, to, leaves) {
        let into = vel.dot(met.out);
        let at = at + (to - at) * (met.share * 0.9) + met.out * 0.01;
        let bounced = (vel - met.out * (into * 1.4)) * 0.6;
        // Come to rest on top of something.
        let rests = met.out.z > 0.5 && bounced.length() < 1.2;
        return Flown { at, vel: if rests { Vec3::ZERO } else { bounced }, knocks: into < -1.5 };
    }
    if to.z < 0.05 {
        let at = vec3(to.x, to.y, 0.05);
        if vel.z < -1.5 {
            return Flown { at, vel: vec3(vel.x * 0.4, vel.y * 0.4, vel.z * -0.3), knocks: true };
        }
        return Flown { at, vel: Vec3::ZERO, knocks: false };
    }
    Flown { at: to, vel, knocks: false }
}

impl World {
    /// The way a throw of `seat` would go now: its places, a few steps apart, to
    /// where it first comes down.
    pub fn arc(&self, seat: usize) -> Vec<Vec3> {
        let Some(player) = self.player(seat) else {
            return Vec::new();
        };
        let (mut at, mut vel) = (player.throws_from(), thrown(player.looks()));
        let mut places = vec![at];
        for k in 1..150 {
            let flown = fly(self.ground(), &self.leaves, at, vel);
            (at, vel) = (flown.at, flown.vel);
            if flown.knocks || vel == Vec3::ZERO {
                places.push(at);
                break;
            }
            if k % 4 == 0 {
                places.push(at);
            }
        }
        places
    }

    /// Whom a rock thrown now by `seat` would meet on its way, and whether by the head.
    pub fn rock_meets(&self, seat: usize) -> Option<(usize, bool)> {
        let player = self.player(seat)?;
        let (mut at, mut vel) = (player.throws_from(), thrown(player.looks()));
        for _ in 1..150 {
            let flown = fly(self.ground(), &self.leaves, at, vel);
            let up = self.people.iter().enumerate().filter(|(_, person)| person.is_up());
            let met = up.filter_map(|(k, person)| struck(at, flown.at, person.at(), person.tall()).map(|(_, head)| (k, head))).next();
            if met.is_some() || flown.knocks || flown.vel == Vec3::ZERO {
                return met;
            }
            (at, vel) = (flown.at, flown.vel);
        }
        None
    }

    /// The guard who would go to see what made a noise at `at`: the nearest who
    /// hears it and is not taken up with something.
    pub fn drawn_by(&self, at: Vec3, reach: f32) -> Option<usize> {
        crate::minds::nearest_to(&self.people, at, reach)
    }

    /// Adds a thing; the oldest that no one waits for makes room.
    pub fn put_thing(&mut self, thing: Thing) {
        if self.things.len() >= MOST_THINGS
            && let Some(old) = self.things.iter().position(|thing| thing.gear == Gear::Rock && thing.still.is_some())
        {
            self.things.remove(old);
        }
        self.things.push(thing);
    }

    /// The gun of one who goes down falls beside them.
    pub fn drop_gun(&mut self, k: usize) {
        let person = &self.people[k];
        let gun = match person.kind {
            Kind::Guard => PISTOL,
            Kind::Heavy | Kind::Plated => RIFLE,
            Kind::Shield => REVOLVER,
            _ => return,
        };
        let arm = Arm { gun, clip: Arm::new(gun).clip / 2 + self.rng.range_i32(0, 6) as u16, spare: 0 };
        let turn = self.rng.range_f32(-3.0, 3.0);
        let at = person.at() + (Vec2::from_angle(person.heading + 1.1) * 0.75).at_height(0.0);
        self.lay_gun(arm, at, turn);
    }

    /// One of those who come throws a flash to where they last saw one of the two.
    pub fn toss(&mut self, k: usize, to: Vec3, events: &mut Vec<Event>) {
        let from = self.people[k].over(1.8);
        let way = (to - from).ground();
        // So long in the air that it comes down there.
        let time = 1.15;
        let vel = (way * (1.0 / time)).at_height(5.5 * time + (to.z + 0.2 - from.z) / time);
        let at = from.ground();
        self.put_thing(Thing { gear: Gear::Flash, by: THEIRS, at: from, vel, age: 0, still: None, left: 1 });
        events.push(Event::Tossed { x: at.x, y: at.y });
    }

    pub fn lay_gun(&mut self, arm: Arm, at: Vec3, turn: f32) {
        if self.drops.len() >= MOST_DROPS {
            self.drops.remove(0);
        }
        let ground = self.ground();
        let at = ground.pushed(at, 0.15, &self.leaves, true).at_height(at.z);
        let at = at.ground().at_height(ground.floor(at));
        self.drops.push(Drop { arm, at, turn });
    }

    /// Breaks the panes a line goes through, up to `most` of them, and says where
    /// the first was.
    pub fn break_panes(&mut self, from: Vec3, to: Vec3, noises: &mut Vec<Noise>, events: &mut Vec<Event>) -> Option<Vec3> {
        let mut first: Option<(f32, Vec3)> = None;
        for (k, (low, high)) in self.ground().panes.iter().enumerate() {
            if self.panes[k] != Pane::Shut {
                continue;
            }
            if let Some(met) = crate::place::enter(from, to - from, *low, *high) {
                self.panes[k] = Pane::Broken;
                let at = from + (to - from) * met.share;
                noises.push(Noise { at, reach: GLASS_HEARD, alarming: false, lure: true });
                events.push(Event::Glass { x: at.x, y: at.y });
                if first.is_none_or(|(share, _)| met.share < share) {
                    first = Some((met.share, at));
                }
            }
        }
        first.map(|(_, at)| at)
    }

    /// Steps everything that flies, rings, hangs or lies about.
    pub fn step_things(&mut self, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        for cloud in &mut self.clouds {
            cloud.age += 1;
        }
        self.clouds.retain(|cloud| cloud.age < CLOUD_FOR);
        let mut k = 0;
        while k < self.things.len() {
            if self.step_thing(k, noises, events) {
                k += 1;
            } else {
                self.things.remove(k);
            }
        }
        self.pick_up(events);
    }

    /// Steps one thing; false once it is no more.
    fn step_thing(&mut self, k: usize, noises: &mut Vec<Noise>, events: &mut Vec<Event>) -> bool {
        let ground = self.ground();
        let mut thing = self.things[k];
        thing.age += 1;
        thing.still = thing.still.map(|since| since + 1);
        if thing.still.is_none() {
            let from = thing.at;
            let flown = fly(ground, &self.leaves, thing.at, thing.vel);
            let hard = thing.vel.length() > 4.0;
            if hard && self.break_panes(from, flown.at, noises, events).is_some() {
                // It goes on, slower.
                thing.vel = thing.vel * 0.7;
            }
            if hard {
                self.break_cameras(from, flown.at, events);
            }
            if hard && self.traps.meets_lamp(&ground.spots, from, flown.at).is_some() {
                self.loose_lamp(events);
            }
            if hard && thing.gear == Gear::Rock && self.strike(&thing, flown.at, events) {
                thing.vel = vec3(thing.vel.x * -0.2, thing.vel.y * -0.2, 0.5);
                thing.at = from;
                self.things[k] = thing;
                return true;
            }
            (thing.at, thing.vel) = (flown.at, flown.vel);
            let at = thing.at.ground();
            if thing.at.z < 0.6 && matches!(ground.room(at), Room::Sea | Room::Drop) {
                // Gone, with a splash that is heard, or down where no one hears.
                if ground.room(at) == Room::Sea {
                    noises.push(Noise { at: thing.at, reach: ROCK_HEARD, alarming: false, lure: true });
                    events.push(Event::Splash { x: at.x, y: at.y });
                }
                return false;
            }
            if flown.knocks && thing.left > 0 {
                // It is heard once: where it first comes down.
                thing.left -= 1;
                let reach = if thing.gear == Gear::Rock { ROCK_HEARD } else { 7.0 };
                noises.push(Noise { at: thing.at, reach, alarming: false, lure: true });
                events.push(Event::Landed { gear: thing.gear, x: at.x, y: at.y });
            }
            if thing.vel == Vec3::ZERO {
                thing.still = Some(0);
            }
        }
        let at = thing.at.ground();
        self.things[k] = thing;
        match thing.gear {
            Gear::Smoke if thing.age >= SMOKES => {
                self.clouds.push(Cloud { at: thing.at, age: 0 });
                events.push(Event::Smoked { x: at.x, y: at.y });
                false
            }
            Gear::Flash if thing.age >= if thing.is_theirs() { WARNS } else { FLASHES } => {
                self.flash(thing.at + vec3(0.0, 0.0, 0.3), thing.by == THEIRS, noises, events);
                false
            }
            Gear::Ringer => {
                let since = thing.still.unwrap_or(0);
                if since >= RINGS && (since - RINGS).is_multiple_of(100) {
                    noises.push(Noise { at: thing.at, reach: RING_HEARD, alarming: false, lure: true });
                    events.push(Event::Rang { x: at.x, y: at.y });
                }
                // Whoever came to see answers it, and listens to no one there.
                let answers = self.people.iter_mut().find(|person| {
                    person.kind.is_armed() && matches!(person.mind, Mind::Check { .. }) && person.at().far(thing.at) < 1.7
                });
                if since >= RINGS
                    && let Some(person) = answers
                {
                    person.way.clear();
                    person.mind = Mind::Answer { left: ANSWERS };
                    events.push(Event::Answered { x: at.x, y: at.y });
                    return false;
                }
                since < RINGS + RINGS_FOR
            }
            Gear::Rounds => thing.left > 0,
            _ => true,
        }
    }

    /// Whether a rock that flies on to `to` meets someone; they are put off for it.
    fn strike(&mut self, rock: &Thing, to: Vec3, events: &mut Vec<Event>) -> bool {
        let hit = (self.people.iter().enumerate())
            .filter(|(_, person)| person.is_up())
            .find_map(|(k, person)| struck(rock.at, to, person.at(), person.tall()).map(|(_, head)| (k, head)));
        let Some((k, head)) = hit else {
            return false;
        };
        let from = (rock.at.ground() - rock.vel.ground().normalized() * 4.0).at_height(self.people[k].z);
        let person = &mut self.people[k];
        if person.shielded(from) {
            events.push(Event::Blocked { x: person.pos.x, y: person.pos.y });
            return true;
        }
        let helmet = person.kind.is_heavy();
        person.daze(steps(if head && !helmet { 4.5 } else { 1.2 }), from);
        person.stoned = person.stoned.saturating_add(1);
        if person.stoned > 1
            && person.kind.is_armed()
            && let Mind::Dazed { fights, .. } = &mut person.mind
        {
            // Once may be anything. Twice is someone.
            *fights = true;
        }
        events.push(Event::Bonked { person: k as u8, by: rock.by, x: person.pos.x, y: person.pos.y });
        true
    }

    /// A flash goes off at `at`. Those who threw it know to look away.
    fn flash(&mut self, at: Vec3, theirs: bool, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let ground = self.ground();
        let here = at.ground();
        for person in self.people.iter_mut().filter(|person| person.is_up() && !theirs) {
            let far = person.at().far(at);
            let aside = wrapped((here - person.pos).angle() - person.heading).abs();
            if far < FLASH && (aside < 1.9 || far < 3.0) && ground.sees(person.eye(), at, &self.leaves) {
                person.daze(steps(if person.kind == Kind::Plated { 2.4 } else if person.kind.is_heavy() { 3.5 } else { 5.0 }), at.ground().at_height(person.z));
            }
        }
        for player in self.players.iter_mut().flatten().filter(|player| player.is_up()) {
            let far = player.at().far(at);
            let aside = wrapped((here - player.pos).angle() - player.heading).abs();
            if far < FLASH && aside < 0.9 && ground.sees(player.eye(), at, &self.leaves) {
                player.blind = BLINDS;
            }
        }
        noises.push(Noise { at, reach: 26.0, alarming: true, lure: false });
        events.push(Event::Flashed { x: here.x, y: here.y });
    }

    /// A charge goes off at `at`.
    pub fn blast(&mut self, at: Vec3, by: u8, noises: &mut Vec<Noise>, events: &mut Vec<Event>) {
        let ground = self.ground();
        let here = at.ground();
        // First the doors, so what is behind one is not spared by it.
        for (door, leaf) in ground.doors.iter().zip(&mut self.leaves) {
            let near = vec2(here.x.clamp(door.low.x, door.high.x), here.y.clamp(door.low.y, door.high.y));
            if near.distance(here) < 1.9 && (door.z - 0.5..door.z + DOOR + 0.5).contains(&at.z) {
                *leaf = Leaf { open: 1.0, locked: false, gone: true };
            }
        }
        self.blow_papers(at, noises, events);
        if (at.z - ground.spots.high.safe).abs() < 2.5 && here.distance(ground.spots.safe) < 1.9 && !self.drill.blown && !self.drill.open {
            self.drill.blown = true;
            self.drill.turned += BLOWS;
        }
        for (k, (low, high)) in ground.panes.iter().enumerate() {
            if ((*low + *high) * 0.5 - at).length() < BLAST + 1.0 {
                self.panes[k] = Pane::Broken;
            }
        }
        let open = |to: Vec3, leaves: &[Leaf]| {
            let way = unit(to - at);
            (to - at).length() < 1.6 || ground.sees(at + way * 0.3, to, leaves)
        };
        for k in 0..self.people.len() {
            let person = &self.people[k];
            let far = (person.chest() - at).length();
            if !person.is_up() || far > BLAST + 3.0 || !open(person.chest(), &self.leaves) {
                continue;
            }
            if far < BLAST {
                self.hit(k, by, false, 330.0 * (1.0 - far / (BLAST + 0.5)), at, events);
            }
            if self.people[k].is_up() {
                let up = self.people[k].z;
                self.people[k].daze(steps(2.5), here.at_height(up));
            }
        }
        for seat in 0..self.players.len() {
            let hurt = self.player(seat).filter(|player| player.is_up()).map(|player| {
                let far = (player.over(1.0) - at).length();
                if far < 4.5 && open(player.over(1.0), &self.leaves) { 105.0 * (1.0 - far / 5.0) } else { 0.0 }
            });
            if let Some(hurt) = hurt.filter(|hurt| *hurt > 0.0) {
                self.hurt(seat, hurt, here, events);
            }
        }
        self.blasts.push(Blast { at, age: 0 });
        noises.push(Noise { at, reach: BLAST_HEARD, alarming: true, lure: false });
        events.push(Event::Blasted { x: here.x, y: here.y });
    }

    /// Rocks and rounds go into pockets as one walks over them.
    fn pick_up(&mut self, events: &mut Vec<Event>) {
        let ground = self.ground();
        for seat in 0..self.players.len() {
            let Some(player) = self.players[seat].as_mut().filter(|player| player.is_up()) else {
                continue;
            };
            let (at, feet) = (player.pos, player.at());
            player.stoops = player.stoops.saturating_sub(1);
            if player.belt[0].left < MOST_ROCKS && player.stoops == 0 {
                let lies = self.things.iter().position(|thing| {
                    thing.gear == Gear::Rock && thing.still.is_some_and(|since| since > 40) && thing.at.far(feet) < 0.9
                });
                if let Some(k) = lies {
                    self.things.remove(k);
                }
                if lies.is_some() || ground.spots.stones.iter().any(|heap| heap.far(feet) < 1.2) {
                    player.belt[0].left += 1;
                    player.stoops = steps(0.5);
                    events.push(Event::Took { by: seat as u8, x: at.x, y: at.y });
                }
            }
            for lies in self.drops.iter_mut().filter(|lies| lies.arm.clip > 0 && lies.at.far(feet) < 1.0) {
                let kind = lies.arm.gun().rounds;
                let before = lies.arm.clip;
                for arm in player.arms.iter_mut().filter(|arm| arm.gun().rounds == kind && kind != Rounds::Darts) {
                    lies.arm.clip = arm.take(lies.arm.clip);
                }
                if lies.arm.clip < before {
                    events.push(Event::Took { by: seat as u8, x: at.x, y: at.y });
                }
            }
        }
    }
}

/// A charge that has just gone off, for the picture.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blast {
    pub at: Vec3,
    pub age: u32,
}
