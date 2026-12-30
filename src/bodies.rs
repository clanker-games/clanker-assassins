//! Everyone's body, a step after the rules have moved them: how each of the people,
//! the two who play and the one on a balcony is seen (`figure::Body`), and what is
//! solid to one who falls. No rule reads any of it.

use engine::prelude::*;

use crate::acts::Act;
use crate::climbs::{Climb, Move};
use crate::figure::{Hold, Load, NEARS, Stance, ease};
use crate::gear::{DROWSY, Gear};
use crate::look::Outfit;
use crate::minds::{CALL, unit};
use crate::people::{Kind, Mind, Person, steps};
use crate::place::{DOOR, Leaf, M, Place, Stand};
use crate::player::{BLEED, Player, Task};
use crate::traps::{SICK, Trap};
use crate::words::Line;
use crate::{Case, World, belt, pings, plan, things};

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
        let doors = doors.map(|(door, _)| (door.low.at_height(door.z), door.high.at_height(door.z + DOOR)));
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

/// How far before one who holds them the one is who is held, in meters.
const BEFORE: f32 = 0.3;
/// How wide a body is that goes up to its work, half of it, and what its way is looked over
/// by, in meters.
const SLIM: f32 = 0.2;
const PACE: f32 = 0.1;
/// Steps a hand is out to point, and to set something down.
const POINTS: u32 = 48;
const SETS: u32 = 30;
/// Falling so fast it is seen, and so fast that nothing helps, in meters a second.
const FALLS: f32 = 1.6;
const DROPS: f32 = 9.0;

/// How far through something of `takes` steps one is with `left` to go.
fn through(left: u32, takes: u32) -> f32 {
    1.0 - left as f32 / takes.max(1) as f32
}

/// What a hand on `use` is seen at.
fn work(task: Task) -> Act {
    match task {
        Task::Revive { .. } => Act::Revive,
        Task::Subdue { .. } => Act::Choke,
        Task::Shove { .. } => Act::Shove,
        Task::Pick { .. } => Act::Pick,
        Task::Drill => Act::Drill,
        Task::Fix => Act::Fix,
        Task::Take => Act::Take,
        Task::Lift => Act::Lift,
        Task::Light { .. } => Act::Light,
        Task::Grab { .. } => Act::Grab,
        Task::Drop => Act::Drop,
        Task::Hide { .. } => Act::Hide,
        Task::Arm { .. } => Act::Arm,
        Task::Fill { .. } => Act::Fill,
        Task::Finish { .. } => Act::Finish,
        Task::Dress { .. } => Act::Dress,
        Task::Tin => Act::Tin,
        Task::Pour => Act::Pour,
        Task::Winch => Act::Winch,
        Task::Fuses => Act::Fuses,
        Task::Push { .. } => Act::Push,
        Task::Force { .. } => Act::Force,
        Task::Pull { .. } => Act::Pull,
        // A hand put out, before the climb itself.
        Task::Climb { .. } | Task::Vault | Task::Mount | Task::Lower | Task::Grasp { .. } | Task::Leap { .. } => Act::None,
    }
}

impl World {
    /// How a seat's player is seen now, or None of an empty one.
    pub fn stance_of(&self, seat: usize) -> Option<Stance> {
        let player = self.players[seat].as_ref()?;
        let mut s = player.stance();
        s.load = match self.carries(seat) {
            Some(_) if self.page().loot.count > 1 => Load::Bag,
            Some(_) => Load::Case,
            None => Load::Nothing,
        };
        if s.down {
            return Some(s);
        }
        if let Some(climb) = &player.climb {
            self.climbs_over(player, climb, &mut s);
            return Some(s);
        }
        (s.act, s.done) = self.at_work(seat, player);
        if s.act == Act::None {
            self.minds_to(seat, player, &mut s);
        } else if let Some(at) = self.eyes_on(seat).filter(|_| player.doing.is_some()) {
            s.place = Stance::sees(player.at(), s.heading, at);
            s.clear = self.clear_ahead(player.at(), s.heading);
        }
        if s.load == Load::Case {
            // The left hand is taken.
            s.fidgets = false;
            if matches!(s.act, Act::Point | Act::Beckon) {
                s.act = Act::None;
            }
        }
        if s.act != Act::None {
            s.reach = 0.0;
            if !s.act.spares_guns() {
                (s.hold, s.aim) = (Hold::Nothing, 0.0);
            }
            if matches!(s.act, Act::Reload | Act::ReloadLong | Act::LoadOne) {
                s.aim = 0.0;
            }
        }
        Some(s)
    }

    /// How far a body can go from there before anything solid is in its way, in meters.
    fn clear_ahead(&self, at: Vec3, heading: f32) -> f32 {
        let (ground, way) = (self.ground(), Vec2::from_angle(heading));
        let blocked = |far: f32| {
            let there = at + (way * far).at_height(0.0);
            ground.pushed(there, SLIM, &self.leaves, false).distance(there.ground()) > 1e-3
        };
        (1..=(NEARS / PACE) as u32).map(|k| k as f32 * PACE).take_while(|far| !blocked(*far)).last().unwrap_or(0.0)
    }

    /// The case on the floor that a seat's player would lift: the nearest by them.
    pub(crate) fn case_by(&self, at: Vec3) -> Option<(usize, Vec3)> {
        let lies = self.cases.iter().enumerate().filter_map(|(k, case)| if let Case::Floor { at } = case { Some((k, *at)) } else { None });
        lies.filter(|(_, lies)| lies.far(at) < 1.7).min_by(|a, b| a.1.far(at).total_cmp(&b.1.far(at)))
    }

    /// What a seat's player turns to and goes up to: what their hands are at, or what they
    /// point out.
    pub(crate) fn eyes_on(&self, seat: usize) -> Option<Vec3> {
        let player = self.players[seat].as_ref()?;
        let ground = self.ground();
        let person = |id: u8| self.people.get(usize::from(id)).map(Person::at);
        let Some(doing) = player.doing else {
            let ping = self.pings[seat].filter(|ping| player.dragging.is_none() && pings::STAYS - ping.left.min(pings::STAYS) < POINTS);
            return ping.map(|ping| ping.at);
        };
        match doing.task {
            Task::Revive { seat } => {
                let them = self.players.get(usize::from(seat))?.as_ref()?;
                // Where the middle of them is, on their knees or flat.
                Some(them.at() + vec3(0.0, 0.0, if them.stance().down { 0.2 } else { 0.95 }))
            }
            Task::Subdue { person: id } | Task::Shove { person: id } | Task::Grab { person: id } | Task::Finish { person: id } => person(id),
            Task::Dress { person: id } | Task::Push { person: id } => person(id),
            Task::Pick { door } => ground.doors.get(usize::from(door)).map(|door| door.foot()),
            Task::Drill | Task::Fix => Some(self.drill_at()),
            Task::Take => Some(self.safe() + vec3(0.0, -0.5, 0.9)),
            Task::Lift => self.case_by(player.at()).map(|(_, lies)| lies),
            Task::Light { fire } => self.page().papers.get(usize::from(fire)).map(|papers| papers.at),
            Task::Hide { bin } => ground.spots.bins.get(usize::from(bin)).map(|bin| bin.on()),
            Task::Arm { drop } => self.drops.get(usize::from(drop)).map(|lies| lies.at),
            Task::Fill { thing } => self.things.get(usize::from(thing)).map(|thing| thing.at),
            Task::Tin => Trap::Tin.on(&ground.spots),
            Task::Pour => Trap::Glass.on(&ground.spots),
            Task::Winch => Trap::Winch.on(&ground.spots),
            Task::Fuses => Trap::Fuses.on(&ground.spots),
            Task::Force { pane } => {
                let (low, high) = ground.panes.get(usize::from(pane))?;
                Some(vec3(player.pos.x.clamp(low.x, high.x), player.pos.y.clamp(low.y, high.y), low.z))
            }
            Task::Drop | Task::Pull { .. } | Task::Climb { .. } | Task::Vault | Task::Mount | Task::Lower | Task::Grasp { .. } | Task::Leap { .. } => None,
        }
    }

    /// What the rules have a player's hands at, and how far through it.
    fn at_work(&self, seat: usize, player: &Player) -> (Act, f32) {
        let doing = player.doing.map(|doing| (work(doing.task), doing.held as f32 / self.takes(seat, doing.task).max(1) as f32));
        if player.grip.is_some() {
            return match doing {
                Some((Act::Force, done)) => (Act::ForceHung, done),
                Some((Act::Pull, done)) => (Act::Pull, done),
                _ => (Act::None, 0.0),
            };
        }
        if player.rise < -DROPS {
            return (Act::Flail, 0.0);
        }
        if player.rise < -FALLS {
            return (Act::Fall, (-player.rise / DROPS).min(1.0));
        }
        if let Some(does) = doing.filter(|(act, _)| *act != Act::None) {
            return does;
        }
        if player.wind > 0 || player.threw < 22 {
            return (Act::None, 0.0);
        }
        if player.dragging.is_some() {
            return (Act::Drag, 0.0);
        }
        if player.mend > 0 {
            let own = self.worse(seat).is_none_or(|who| who == seat);
            return (if own { Act::Mend } else { Act::MendFriend }, through(player.mend, belt::MENDS));
        }
        let gun = player.held().gun();
        if player.reload > 0 && player.drawn {
            let act = if gun.singly { Act::LoadOne } else if gun.is_long() { Act::ReloadLong } else { Act::Reload };
            return (act, through(player.reload, gun.reload));
        }
        if let Some(left) = player.down {
            return (Act::Kneeling, through(left, BLEED));
        }
        (Act::None, 0.0)
    }

    /// What a player does whose hands are free: sets something down, stoops, points, reads
    /// the plan, or feels how little is left of them.
    fn minds_to(&self, seat: usize, player: &Player, s: &mut Stance) {
        let sets = self.things.iter().find(|thing| {
            usize::from(thing.by) == seat && matches!(thing.gear, Gear::Charge | Gear::Rounds) && thing.age < SETS && thing.at.far(player.at()) < 2.4
        });
        let pinged = self.pings[seat].filter(|ping| pings::STAYS - ping.left.min(pings::STAYS) < POINTS);
        (s.act, s.done) = if player.blind > 0 {
            (Act::Blind, through(player.blind, things::BLINDS))
        } else if player.aim > 0.1 || player.fired < 40 || player.is_climbing() {
            (Act::None, 0.0)
        } else if let Some(thing) = sets {
            s.place = Stance::sees(player.at(), s.heading, thing.at);
            (Act::SetDown, thing.age as f32 / SETS as f32)
        } else if player.stoops > 0 {
            (Act::Stoop, through(player.stoops, steps(0.5)))
        } else if self.plans[seat] >= plan::HELD {
            (Act::Plan, 0.0)
        } else if let Some(ping) = pinged {
            s.place = Stance::sees(player.at(), s.heading, ping.at);
            (if ping.friend { Act::Beckon } else { Act::Point }, (pings::STAYS - ping.left) as f32 / POINTS as f32)
        } else if player.health < 35.0 && s.hold != Hold::Rifle && player.crouch < 0.5 {
            (Act::Hurt, 0.0)
        } else {
            (Act::None, 0.0)
        };
    }

    /// One on the way over something, by where they are and what their hands are on.
    fn climbs_over(&self, player: &Player, climb: &Climb, s: &mut Stance) {
        let (share, high) = (climb.share(), climb.peak - climb.from.z);
        let way = (climb.to - climb.from).ground();
        let ahead = if way.length() > 0.12 { way.angle() } else { player.facing };
        (s.act, s.done) = match climb.way {
            Move::Sill => (Act::Sill, share),
            Move::Vault => (if high > crate::climbs::VAULT { Act::Scale } else { Act::Vault }, share),
            Move::Mount => (if high > 1.25 { Act::MountHigh } else { Act::MountLow }, share),
            Move::Leap => (Act::Leap, share),
            Move::Lower if share < 0.26 => (Act::Over, share / 0.26),
            Move::Lower => (Act::Lower, (share - 0.26) / 0.74),
            Move::Shift => (Act::None, 0.0),
        };
        if s.act == Act::None {
            return;
        }
        s.heading = ahead;
        if climb.way == Move::Lower {
            // Round to face the edge as they go down over it.
            s.heading += std::f32::consts::PI * ease((share - 0.08) / 0.34);
        }
        (s.reach, s.grips) = (0.0, None);
        (s.hold, s.aim) = (Hold::Nothing, 0.0);
        s.place = Stance::sees(player.at(), s.heading, self.ground().edge(climb));
    }

    /// How the person numbered `k` is seen now, and where between their feet that is: who
    /// is held is seen in the arms that hold them.
    pub fn person_seen(&self, k: usize) -> (Stance, Vec3) {
        let person = &self.people[k];
        let (mut s, mut at) = (person.stance(), person.at());
        if s.down {
            return (s, at);
        }
        if let Mind::Held { by } = person.mind
            && let Some(player) = self.player(usize::from(by))
        {
            s.heading = player.facing;
            at = (player.pos + Vec2::from_angle(player.facing) * BEFORE).at_height(person.z);
            let held = player.doing.map_or(0.0, |doing| doing.held as f32 / self.takes(usize::from(by), doing.task) as f32);
            (s.act, s.done) = (Act::Held, held);
        } else {
            (s.act, s.done) = self.is_about(person, &mut s);
        }
        if s.act != Act::None {
            // The act has the hands, and those that give up are its own.
            s.hands_up = 0.0;
            if !s.act.spares_guns() {
                (s.hold, s.aim) = (Hold::Nothing, 0.0);
            }
        }
        (s, at)
    }

    /// What one of the people is seen at.
    fn is_about(&self, person: &Person, s: &mut Stance) -> (Act, f32) {
        let number = usize::from(person.role);
        let near = |at: Vec3, far: f32| person.at().far(at) < far;
        match person.mind {
            Mind::Dazed { left, .. } => {
                let done = through(left.min(90), 90);
                // One with a long gun keeps a hand on it.
                return if s.hold == Hold::Rifle { (Act::Blind, done) } else { (Act::Dazed, done) };
            }
            Mind::Down { .. } | Mind::Gone | Mind::Held { .. } => return (Act::None, 0.0),
            _ => {}
        }
        if let Some(left) = person.drowsy {
            return (Act::Drowsy, through(left, DROWSY));
        }
        if let Some(left) = person.sick {
            return (Act::Sick, through(left, SICK));
        }
        if person.flings > 0 {
            return (Act::None, 0.0);
        }
        if person.shield > 0.0 {
            s.place = vec3(44.0, -10.0, 98.0);
            return (Act::Shields, 0.0);
        }
        let stands = person.speed < 0.15;
        match person.mind {
            Mind::Cower => ([Act::CowerHead, Act::CowerEars, Act::CowerBegs][number % 3], person.hands),
            Mind::Flee { .. } if person.kind != Kind::Mark => (Act::Panic, 0.0),
            Mind::Answer { left } => (Act::Phone, through(left, things::ANSWERS)),
            Mind::Fight { ago, .. } => {
                if person.low > 0.4 && person.until > 26 {
                    // Down behind something, a full one goes in.
                    let act = if s.hold == Hold::Rifle { Act::ReloadLong } else { Act::Reload };
                    return (act, through((person.until - 26).min(44), 44));
                }
                if person.calling.is_some() && s.hold != Hold::Rifle {
                    return (Act::Radio, through(person.calling.unwrap_or(0), CALL));
                }
                if ago == 0 || !stands || !person.kind.is_heavy() {
                    return (Act::None, 0.0);
                }
                // No one to shoot at, and something to put a stop to.
                if let Some((_, papers, _)) = self.papers().find(|(_, papers, fire)| fire.lit && near(papers.foot(), 1.0)) {
                    s.heading = (papers.at - person.at()).ground().angle();
                    return (Act::Stamp, 0.0);
                }
                if self.drill.meddled > 0 && !self.drill.jammed && !self.drill.open && near(self.safe(), 1.5) {
                    s.heading = (self.drill_at() - person.at()).ground().angle();
                    s.place = Stance::sees(person.at(), s.heading, self.drill_at());
                    // Shots meet them where the rules have them, so they are seen there.
                    s.clear = 0.15;
                    return (Act::Fix, (self.drill.meddled % 110) as f32 / 110.0);
                }
                (Act::None, 0.0)
            }
            _ if s.hold != Hold::Nothing || person.kind.is_heavy() => (Act::None, 0.0),
            Mind::Look { .. } if person.kind.is_armed() => (Act::Listen, 0.0),
            Mind::Check { at, .. } => {
                let fuses = self.ground().spots.fuses.at_height(self.ground().spots.high.fuses);
                if !stands {
                    return (if person.kind.is_armed() { Act::Wary } else { Act::None }, 0.0);
                }
                if self.people.iter().any(|other| other.is_body() && other.at().far(at) < 1.0 && near(other.at(), 3.5)) {
                    (Act::Shock, 0.0)
                } else if self.dark > 0 && person.kind == Kind::Guard && near(fuses, 2.4) {
                    s.heading = (fuses - person.at()).ground().angle();
                    (Act::Switches, 0.0)
                } else if person.kind.is_armed() {
                    (Act::Search, 0.0)
                } else {
                    (Act::None, 0.0)
                }
            }
            Mind::Calm if stands => (self.waits_as(person), 0.0),
            _ => (Act::None, 0.0),
        }
    }

    /// How one stands about who has nothing to do: by what they are, and no two alike.
    fn waits_as(&self, person: &Person) -> Act {
        if person.says.is_some_and(|said| said.left > 24 && matches!(said.line, Line::Talks | Line::Idles)) {
            return Act::Talk;
        }
        let which = usize::from(person.role) * 3 + usize::from(person.stop);
        let of = |all: &[Act]| all[which % all.len()];
        match person.kind {
            Kind::Guard if person.minds.is_some() => Act::Minder,
            Kind::Guard if self.ground().room(person.at()).is_inside() => of(&[Act::Behind, Act::Crossed, Act::Belt, Act::Watch]),
            Kind::Guard => of(&[Act::Smoke, Act::Behind, Act::Watch, Act::Crossed, Act::Belt]),
            Kind::Guest | Kind::Mark => of(&[Act::Drink, Act::Hip, Act::Chin, Act::Drink, Act::Crossed, Act::Behind]),
            Kind::Clerk if person.dressed().outfit == Outfit::Docker => of(&[Act::Board, Act::Hip, Act::Belt]),
            Kind::Clerk => of(&[Act::Wipe, Act::Behind, Act::Wipe, Act::Board]),
            Kind::Heavy | Kind::Shield | Kind::Plated => Act::None,
        }
    }

    /// Goes on by a step with every body that is to be seen.
    pub(crate) fn step_bodies(&mut self) {
        let ground = self.ground();
        let seen: Vec<Option<Stance>> = (0..self.players.len()).map(|seat| self.stance_of(seat)).collect();
        let leaves = &self.leaves;
        for (player, s) in self.players.iter_mut().zip(seen) {
            let (Some(player), Some(s)) = (player.as_mut().filter(|player| !player.lost), s) else {
                continue;
            };
            let at = player.at();
            let around = s.down.then(|| Around::of(ground, leaves, at));
            player.body.step(&s, at, None, &|from, to, thick| around.as_ref()?.meets(from, to, thick));
        }
        for k in 0..self.people.len() {
            let person = &self.people[k];
            if person.hidden || person.mind == Mind::Gone {
                continue;
            }
            let by = person.dragged.and_then(|seat| self.players.get(usize::from(seat))?.as_ref());
            let held = by.map(|player| player.body.wrists());
            if person.body.is_at_rest() && held.is_none() && person.sinks == 0.0 {
                continue;
            }
            let (s, at) = self.person_seen(k);
            let around = s.down.then(|| Around::of(ground, &self.leaves, at));
            self.people[k].body.step(&s, at, held, &|from, to, thick| around.as_ref()?.meets(from, to, thick));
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
