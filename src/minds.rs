//! What people see and hear, and what they do of it. Guards see and hear alike on
//! every page; only what they mind differs, where a house is open or shut.

use engine::prelude::*;

use crate::figure::ease;
use crate::pages::{Page, Way};
use crate::people::{Kind, Mind, Person, STEP, shows, steps, wrapped};
use crate::place::{Leaf, Place, Room, room};
use crate::player::{Player, Task};
use crate::gear::{STARES, shown};
use crate::look::Outfit;
use crate::things::{Cloud, clouded};

/// How far a guard sees, how far one who is only there makes anything of what they
/// see, and the half of the cone they see in, in radians.
pub const SIGHT: f32 = 24.0;
pub const HEEDS: f32 = 11.0;
pub const CONE: f32 = 1.05;
/// From how sure of a player one turns to look, goes to see, and knows.
pub const TURNS: f32 = 0.35;
pub const GOES: f32 = 0.7;
/// How long a guard takes to call the alarm.
pub const CALL: u32 = steps(3.2);
/// How long a minder waits outside for one who has gone quiet.
const QUIET_FOR: u32 = steps(25.0);
/// How often a guard goes to see what fell before he stays where he is.
const WISE: u8 = 4;
/// The half of the way round behind someone from which they are taken.
pub const BEHIND: f32 = 1.75;

/// Something that was heard.
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    pub at: Vec2,
    pub reach: f32,
    /// A shot or a scream: no one goes on as before.
    pub alarming: bool,
    /// A small thing that wants looking into: one guard goes, and others only turn.
    pub lure: bool,
}

impl Noise {
    /// Feet, or a scuffle.
    pub fn soft(at: Vec2, reach: f32) -> Noise {
        Noise { at, reach, alarming: false, lure: false }
    }

    pub fn shot(at: Vec2, reach: f32) -> Noise {
        Noise { at, reach, alarming: true, lure: false }
    }
}

/// The one of `people` who goes to see what a noise was: the nearest armed one who
/// hears it and knows nothing yet.
pub fn nearest_to(people: &[Person], at: Vec2, reach: f32) -> Option<usize> {
    (people.iter().enumerate())
        .filter(|(_, person)| person.kind.is_armed() && person.is_unaware() && !matches!(person.mind, Mind::Answer { .. }))
        .map(|(k, person)| (k, person.pos.distance(at)))
        .filter(|(_, far)| *far < reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(k, _)| k)
}

/// A shot someone fires, to be worked out with everyone in it.
#[derive(Clone, Copy, Debug)]
pub struct Fired {
    pub person: usize,
    pub from: Vec3,
    pub toward: Vec3,
    pub damage: f32,
}

/// What everyone thinks about but themselves.
pub struct Around<'a> {
    pub place: &'a Place,
    pub leaves: &'a [Leaf],
    pub players: &'a [Option<Player>],
    pub page: &'a Page,
    pub tick: u32,
    pub alarm: Option<u32>,
    pub noises: &'a [Noise],
    pub clouds: &'a [Cloud],
    /// No call gets out.
    pub jammed: bool,
}

/// What came of a step of thinking.
#[derive(Default)]
pub struct Came {
    pub shots: Vec<Fired>,
    /// Those who have just made sure of a player or a body, and where they are.
    pub alerted: Vec<usize>,
    /// Bodies just found, by whom and which.
    pub found: Vec<(usize, usize)>,
    /// A guard finished calling.
    pub called: Option<usize>,
    /// The mark is out of the place.
    pub escaped: bool,
    /// Those whom a dart has put to sleep.
    pub asleep: Vec<usize>,
}

impl Around<'_> {
    fn player(&self, seat: usize) -> Option<&Player> {
        self.players.get(seat)?.as_ref().filter(|player| !player.lost)
    }

    /// How much what a player does is worth a look, by who looks, a second.
    pub fn worth(&self, player: &Player, by: Kind, far: f32) -> f32 {
        // One of the staff at a glass is about their work.
        let works = player.passes_for(Outfit::Staff) && player.doing.is_some_and(|doing| matches!(doing.task, Task::Pour | Task::Tin));
        let room = room(player.pos);
        let mut worth: f32 = 0.0;
        let mut add = |more: f32| worth = worth.max(more);
        // One who has a guard's clothes on is one more of them, but for those who come
        // close enough to know a face.
        let guard = player.passes_for(Outfit::Guard);
        let dressed = guard || player.passes_for(Outfit::Staff);
        let hunted = self.alarm.is_some() && self.page.shut;
        if player.wanted || hunted && !dressed {
            add(3.0);
        }
        if dressed && !by.is_bystander() && far < if hunted { 8.0 } else { 4.5 } {
            add(if hunted { 0.7 } else { 0.32 });
        }
        if player.fired < 40 {
            add(2.6);
        }
        if player.dragging.is_some() {
            add(4.0);
        }
        if !works && player.doing.is_some_and(|doing| doing.task.is_foul()) {
            // A hand over a glass is soon gone again.
            add(if player.doing.is_some_and(|doing| doing.task == Task::Pour) { 1.3 } else { 2.6 });
        }
        if player.drawn {
            let own = guard && !player.held().gun().is_long();
            add(if own { 0.25 } else { 2.2 });
        }
        if player.down.is_some() {
            add(1.0);
        }
        if player.wind > 0 {
            add(0.9);
        }
        if player.trespasses(self.page, room) && !by.is_bystander() {
            add(1.35);
        }
        if room.is_inside() && player.crouched {
            add(0.5);
        }
        if room.is_inside() && player.speed() > 3.5 {
            add(0.4);
        }
        worth
    }

    /// What a guest has under a coat or over a shoulder is worth to a guard, a second,
    /// and how sure that alone makes him: a little of it, nearly sure enough to look, so
    /// whatever else they do is made out the sooner.
    pub fn bulge(&self, player: &Player, by: Kind) -> (f32, f32) {
        let bulk = player.bulk();
        if self.page.shut || !by.is_armed() || player.passes_for(Outfit::Guard) {
            return (0.0, 0.0);
        }
        (shown(bulk), if bulk > STARES { 1.0 } else { TURNS - 0.02 })
    }

    /// How well `person` sees one who stands at `pos`, 0 to 1 and over close by.
    fn sees(&self, person: &Person, pos: Vec2, tall: f32, cone: f32) -> f32 {
        let way = pos - person.pos;
        let far = way.length();
        if far > if person.kind.is_armed() { SIGHT } else { HEEDS } {
            return 0.0;
        }
        let aside = wrapped(way.angle() - person.heading).abs();
        // Out of the corner of the eye only close by.
        let cone = if far < 3.5 { cone + 0.5 } else { cone };
        if aside > cone || !shows(self.place, self.leaves, person.eye(), pos, tall) || clouded(self.clouds, person.pos, pos) {
            return 0.0;
        }
        (1.65 - far / 15.0).clamp(0.12, 1.5)
    }
}

/// Steps everyone's mind and body.
pub fn step(people: &mut [Person], around: &Around, rng: &mut Rng) -> Came {
    let mut came = Came::default();
    // Where bodies lie, and where each one who is minded is.
    let bodies: Vec<(usize, Vec2, bool, bool)> = (people.iter().enumerate())
        .filter(|(_, person)| person.is_body())
        .map(|(k, person)| (k, person.pos, person.found, person.mishap))
        .collect();
    let where_is: Vec<(Vec2, f32, bool)> = (people.iter())
        .map(|person| (person.pos, person.heading, person.is_up() && person.mind == Mind::Calm))
        .collect();
    // Whom each small noise draws.
    let drawn: Vec<Option<usize>> =
        around.noises.iter().map(|noise| if noise.lure { nearest_to(people, noise.at, noise.reach) } else { None }).collect();
    for (id, person) in people.iter_mut().enumerate() {
        person.marked = person.marked.saturating_sub(1);
        match person.mind {
            Mind::Gone => continue,
            Mind::Down { .. } => {
                person.fall = (person.fall + 0.022).min(1.0);
                person.hands = 0.0;
                continue;
            }
            Mind::Held { .. } => {
                person.speed = 0.0;
                continue;
            }
            _ => {}
        }
        if let Some(left) = person.drowsy {
            person.drowsy = Some(left.saturating_sub(1));
            if left == 0 {
                person.drowsy = None;
                came.asleep.push(id);
                continue;
            }
        }
        if let Mind::Dazed { from, left, fights } = person.mind {
            person.speed = (person.speed - 0.12).max(0.0);
            person.hands = (person.hands + 0.08).min(0.75);
            person.notice = person.notice.map(|sure| (sure - 0.004).max(0.0));
            person.mind = match (left, fights) {
                (0, true) => Mind::Fight { seen: from, ago: 60 },
                (0, false) if person.kind.is_armed() => Mind::Check { at: from, left: steps(5.0) },
                (0, false) => Mind::Look { at: from, left: steps(2.0) },
                _ => Mind::Dazed { from, left: left - 1, fights },
            };
            continue;
        }
        // Each looks round at every fourth step, not all at once.
        if (around.tick as usize + id).is_multiple_of(4) {
            look_round(id, person, around, &bodies, &mut came);
        }
        hear(id, person, around, &drawn, rng);
        act(id, person, around, &where_is, rng, &mut came);
        person.hands = (person.hands + if person.mind == Mind::Cower { 0.05 } else { -0.05 }).clamp(0.0, 1.0);
        person.pos = around.place.pushed(person.pos, 0.24, around.leaves, false);
    }
    came
}

fn look_round(id: usize, person: &mut Person, around: &Around, bodies: &[(usize, Vec2, bool, bool)], came: &mut Came) {
    let armed = person.kind.is_armed();
    let fights = matches!(person.mind, Mind::Fight { .. });
    for seat in 0..2 {
        let Some(player) = around.player(seat) else {
            person.notice[seat] = 0.0;
            continue;
        };
        let cone = if fights { 2.2 } else { CONE };
        let seen = around.sees(person, player.pos, player.tall(), cone);
        let worth = if seen > 0.0 { around.worth(player, person.kind, player.pos.distance(person.pos)) } else { 0.0 };
        let mut notice = person.notice[seat];
        let low = if player.crouched && player.pos.distance(person.pos) > 4.0 { 0.55 } else { 1.0 };
        let more = seen * worth * low;
        let (bulge, most) = around.bulge(player, person.kind);
        if more > 0.0 && worth >= bulge {
            notice += more * STEP * 4.0 * 0.85;
        } else if seen * bulge > 0.0 {
            notice = notice.max((notice + seen * bulge * STEP * 4.0 * 0.85).min(most));
        } else {
            notice -= 0.10 * STEP * 4.0;
        }
        notice = notice.clamp(0.0, 1.0);
        person.notice[seat] = notice;
        let at = player.pos;
        if notice >= 1.0 {
            if armed {
                if !fights {
                    came.alerted.push(id);
                }
                if seen > 0.0 {
                    person.mind = Mind::Fight { seen: at, ago: 0 };
                }
            } else if person.is_unaware() {
                came.alerted.push(id);
                person.way.clear();
                person.mind = if person.kind == Kind::Mark { run_off(around.page) } else { scared(person, around) };
            }
        } else if notice >= GOES && person.is_unaware() && armed {
            person.way.clear();
            person.mind = Mind::Check { at, left: steps(5.0) };
        } else if notice >= TURNS && person.mind == Mind::Calm {
            person.mind = Mind::Look { at, left: steps(1.6) };
        }
    }
    if !person.is_unaware() {
        return;
    }
    for &(body, at, found, mishap) in bodies {
        if found && (!armed || mishap) {
            continue;
        }
        let far = person.pos.distance(at);
        let ahead = wrapped((at - person.pos).angle() - person.heading).abs() < CONE;
        if far < 15.0 && ahead && !clouded(around.clouds, person.pos, at) && around.place.sees(person.eye(), at.at_height(0.35), around.leaves) {
            if mishap {
                // Bad luck: they come and stand about it, and no one reaches for a gun.
                came.found.push((id, body));
                person.way.clear();
                person.mind = Mind::Check { at, left: steps(7.0) };
                return;
            }
            if !found {
                came.found.push((id, body));
                came.alerted.push(id);
            }
            if armed {
                if !found {
                    person.way.clear();
                    person.mind = Mind::Fight { seen: at, ago: 200 };
                }
            } else {
                person.way.clear();
                person.mind = if person.kind == Kind::Mark { run_off(around.page) } else { scared(person, around) };
            }
            return;
        }
    }
}

/// A mark who is afraid runs for the page's refuge: a car in the street, and away, or
/// a room to hide in.
pub fn run_off(page: &Page) -> Mind {
    Mind::Flee { to: page.refuge }
}

/// One who is only there runs for the street, or cowers when that is far.
fn scared(person: &Person, around: &Around) -> Mind {
    if around.page.way == Way::Loud || person.pos.distance(vec2(30.0, 32.0)) > 26.0 {
        Mind::Cower
    } else {
        Mind::Flee { to: vec2(if person.pos.x < 30.0 { 24.0 } else { 36.6 }, 44.6) }
    }
}

fn hear(id: usize, person: &mut Person, around: &Around, drawn: &[Option<usize>], rng: &mut Rng) {
    for (noise, drawn) in around.noises.iter().zip(drawn) {
        let far = person.pos.distance(noise.at);
        // One who hunts for them and sees no one takes any noise for theirs.
        if let Mind::Fight { ago, .. } = person.mind
            && noise.lure && ago > 90 && far < noise.reach
        {
            person.way.clear();
            person.mind = Mind::Fight { seen: noise.at, ago: 91 };
        }
        if far > noise.reach || !person.is_unaware() {
            continue;
        }
        if noise.alarming {
            person.way.clear();
            person.mind = match person.kind {
                Kind::Guard | Kind::Heavy => Mind::Check { at: noise.at, left: steps(6.0) },
                Kind::Mark => run_off(around.page),
                _ => scared(person, around),
            };
            if person.kind.is_armed() && far < 14.0 {
                // So near a shot there is no doubt.
                person.mind = Mind::Fight { seen: noise.at, ago: 100 };
            }
        } else if noise.lure && (*drawn != Some(id) || person.lured >= WISE) {
            // Someone nearer goes, or he has gone for nothing too often. The others turn a moment, if they are not off already.
            if person.mind == Mind::Calm {
                person.mind = Mind::Look { at: noise.at, left: steps(1.8) };
            }
        } else if person.kind.is_armed() {
            person.lured += u8::from(noise.lure);
            let near = noise.at + vec2(rng.range_f32(-0.6, 0.6), rng.range_f32(-0.6, 0.6));
            person.way.clear();
            person.mind = Mind::Check { at: near, left: steps(4.0) };
        } else {
            person.mind = Mind::Look { at: noise.at, left: steps(1.5) };
        }
    }
}

/// Looks for a way to `to` when they have none.
fn find_way(person: &mut Person, around: &Around, to: Vec2) {
    let there = person.way.last().is_some_and(|last| last.distance(to) < 1.2);
    if !there {
        person.way = around.place.way(person.pos, to, None);
    }
}

fn act(id: usize, person: &mut Person, around: &Around, others: &[(Vec2, f32, bool)], rng: &mut Rng, came: &mut Came) {
    if !matches!(person.mind, Mind::Fight { .. }) {
        person.aim = (person.aim - 0.05).max(0.0);
        person.pitch *= 0.9;
        person.calling = None;
    }
    match person.mind {
        Mind::Calm => calm(person, around, others),
        Mind::Look { at, left } => {
            person.speed = (person.speed - 0.12).max(0.0);
            person.turn_to((at - person.pos).angle(), 0.07);
            person.mind = if left == 0 { Mind::Calm } else { Mind::Look { at, left: left - 1 } };
        }
        Mind::Check { at, left } => {
            // They stop a little short of it, and look round.
            let sees_it = person.pos.distance(at) < 1.6;
            if !sees_it && (!person.way.is_empty() || person.pos.distance(at) > 1.6) {
                if person.way.is_empty() {
                    find_way(person, around, at);
                    if person.way.is_empty() {
                        person.mind = Mind::Look { at, left: steps(2.0) };
                        return;
                    }
                }
                let pace = if around.alarm.is_some() { 3.4 } else { 1.9 };
                if !person.go(pace) {
                    return;
                }
            }
            person.way.clear();
            person.speed = (person.speed - 0.12).max(0.0);
            // Left, then right, then all round.
            let (swing, _) = trig::sin_cos(left as f32 * 0.035);
            person.heading = wrapped(person.heading + swing * 0.028);
            if left == 0 {
                person.mind = Mind::Calm;
            } else {
                person.mind = Mind::Check { at, left: left - 1 };
            }
        }
        Mind::Fight { seen, ago } => fight(id, person, around, seen, ago, rng, came),
        Mind::Flee { to } => {
            find_way(person, around, to);
            if person.go(if person.kind == Kind::Mark { 3.5 } else { 4.2 }) && person.pos.distance(to) < 2.5 {
                // Inside, there is nowhere further to go.
                person.mind = if room(to).is_inside() { Mind::Cower } else { Mind::Gone };
                came.escaped |= person.kind == Kind::Mark && person.mind == Mind::Gone;
            }
        }
        Mind::Cower => {
            person.speed = 0.0;
            person.way.clear();
        }
        Mind::Answer { left } => {
            person.speed = 0.0;
            person.mind = if left == 0 { Mind::Calm } else { Mind::Answer { left: left - 1 } };
        }
        Mind::Dazed { .. } | Mind::Held { .. } | Mind::Down { .. } | Mind::Gone => {}
    }
}

/// On their round, or near the one they mind.
fn calm(person: &mut Person, around: &Around, others: &[(Vec2, f32, bool)]) {
    let round = round_of(person, around);
    let Some(round) = round else {
        return;
    };
    let stop = &round[person.stop as usize % round.len()];
    let mut to = stop.at;
    let mut facing = stop.facing;
    if let Some((at, heading, calm)) = person.minds.and_then(|minds| others.get(usize::from(minds)).copied()) {
        if !calm && person.kind.is_armed() {
            // Something is up with the one they mind: they go to see at once when it
            // is before their eyes, and else once he has been quiet for too long.
            person.wait += 1;
            if person.wait > QUIET_FOR || around.place.sees(person.eye(), at.at_height(0.6), around.leaves) {
                person.wait = 0;
                person.mind = Mind::Check { at, left: steps(5.0) };
                person.way.clear();
                return;
            }
        } else {
            person.wait = 0;
        }
        // Not into the office: they wait in the corridor by its door.
        let kept = room(at) == Room::Office;
        let behind = at - Vec2::from_angle(heading) * 1.9 + Vec2::from_angle(heading).perpendicular() * 0.7;
        to = if kept { vec2(22.0, 10.9) } else { behind };
        facing = if kept { 0.0 } else { heading };
        let far = person.pos.distance(to);
        if person.way.is_empty() && far > if kept { 0.5 } else { 1.7 }
            || person.way.last().is_some_and(|last| last.distance(to) > 1.6)
        {
            person.way = around.place.way(person.pos, to, None);
        }
        let pace = if far > 5.0 { 2.0 } else { 1.35 };
        if person.go(pace) {
            person.turn_to(facing, 0.05);
        }
        return;
    }
    if person.pos.distance(to) > 0.5 {
        if person.way.is_empty() {
            person.way = around.place.way(person.pos, to, None);
            if person.way.is_empty() {
                // No way to it: they go on to the next.
                person.stop = (person.stop + 1) % round.len() as u16;
                return;
            }
        }
        person.go(1.25);
        return;
    }
    person.way.clear();
    person.speed = (person.speed - 0.08).max(0.0);
    // Guards look about them while they stand.
    let about = if person.kind.is_armed() {
        let (swing, _) = trig::sin_cos(person.wait as f32 * 0.012);
        swing * 0.75
    } else {
        0.0
    };
    person.turn_to(wrapped(facing + about), 0.05);
    if person.wait > 0 {
        person.wait -= 1;
    } else {
        person.stop = (person.stop + 1) % round.len() as u16;
        person.wait = steps(round[person.stop as usize].seconds);
    }
}

fn round_of(person: &Person, around: &Around) -> Option<&'static [crate::people::Stop]> {
    // A person's round is told by where the page put them, which never changes.
    let roles = around.page.roles;
    roles.get(usize::from(person.role)).map(|role| role.round)
}

fn fight(id: usize, person: &mut Person, around: &Around, mut seen: Vec2, mut ago: u32, rng: &mut Rng, came: &mut Came) {
    let heavy = person.kind == Kind::Heavy;
    if around.alarm.is_none() {
        let left = person.calling.unwrap_or(CALL);
        person.calling = Some(if around.jammed { left.max(1) } else { left.saturating_sub(1) });
        if left == 0 {
            came.called = Some(id);
        }
    } else {
        person.calling = None;
    }
    // The nearest of the two who can be seen; one on the ground is left be.
    let mut target: Option<(f32, &Player)> = None;
    let known = |player: &&Player| player.is_up() && !player.passes_for(Outfit::Guard) && !player.passes_for(Outfit::Staff);
    for player in around.players.iter().flatten().filter(known) {
        let far = player.pos.distance(person.pos);
        let aside = wrapped((player.pos - person.pos).angle() - person.heading).abs();
        if far < 34.0 && (aside < 1.9 || far < 4.0)
            && target.is_none_or(|(best, _)| far < best)
            && shows(around.place, around.leaves, person.eye(), player.pos, player.tall())
            && !clouded(around.clouds, person.pos, player.pos)
        {
            target = Some((far, player));
        }
    }
    ago = ago.saturating_add(1);
    // Those who came for them are told where they are now and then.
    if around.page.way == Way::Loud && around.alarm.is_some() && ago > steps(5.0) && (around.tick + id as u32 * 37).is_multiple_of(150) {
        let up = around.players.iter().flatten().filter(known);
        if let Some(player) = up.min_by(|a, b| a.pos.distance(person.pos).total_cmp(&b.pos.distance(person.pos))) {
            seen = player.pos;
        }
    }
    let Some((far, player)) = target else {
        person.aim = (person.aim - 0.03).max(if ago < 180 { 0.6 } else { 0.0 });
        person.burst = 0;
        if ago > steps(if around.alarm.is_some() { 25.0 } else { 9.0 }) && around.page.way == Way::Quiet && !heavy {
            person.mind = Mind::Check { at: seen, left: steps(6.0) };
            person.notice = [0.0; 2];
            return;
        }
        if person.pos.distance(seen) > 1.4 {
            // They wait a moment, then go to where they last saw them.
            if ago > 45 {
                find_way(person, around, seen);
                person.go(if heavy { 2.5 } else { 2.9 });
            } else {
                person.speed = (person.speed - 0.12).max(0.0);
            }
        } else {
            person.way.clear();
            person.speed = (person.speed - 0.12).max(0.0);
            person.heading = wrapped(person.heading + 0.025);
        }
        person.mind = Mind::Fight { seen, ago };
        return;
    };
    seen = player.pos;
    ago = 0;
    person.mind = Mind::Fight { seen, ago };
    let way = player.pos - person.pos;
    let toward = way.angle();
    // They close in from far off, give ground close by, and step aside between.
    let phase = (around.tick / 100 + id as u32 * 7) % 4;
    let ahead = way.normalized();
    let go = if far > if heavy { 9.0 } else { 13.0 } {
        ahead
    } else if far < 3.5 {
        ahead * -1.0
    } else {
        match phase {
            0 => ahead.perpendicular(),
            2 => ahead.perpendicular() * -1.0,
            _ => Vec2::ZERO,
        }
    };
    let pace = if go == Vec2::ZERO { 0.0 } else { 1.5 };
    person.way.clear();
    person.speed += (pace - person.speed).clamp(-0.1, 0.1);
    person.pos += go * (person.speed * STEP);
    person.stride = (person.stride + person.speed * STEP / 1.2).rem_euclid(1.0);
    person.turn_to(toward, 0.11);
    person.aim = (person.aim + 0.035).min(1.0);
    let chest = player.pos.at_height(player.tall() * 0.68);
    let from = person.pos.at_height(1.48);
    let line = chest - from;
    person.pitch += (trig::atan2(line.z, way.length()) - person.pitch) * 0.2;
    let faces = wrapped(toward - person.heading).abs() < 0.2;
    person.until = person.until.saturating_sub(1);
    if ease(person.aim) < 0.95 || !faces || person.until > 0 {
        return;
    }
    if person.burst == 0 {
        person.burst = if heavy { rng.range_i32(3, 5) as u8 } else { rng.range_i32(1, 3) as u8 };
    }
    person.burst -= 1;
    person.until = match (heavy, person.burst) {
        (true, 0) => rng.range_i32(50, 95) as u32,
        (true, _) => 7,
        (false, 0) => rng.range_i32(45, 80) as u32,
        (false, _) => 17,
    };
    // Wide of one who moves, and wider the farther off.
    let strays = 0.028 + 0.012 * player.speed() + if player.crouched { 0.008 } else { 0.0 };
    let aside = rng.range_f32(-strays, strays) + rng.range_f32(-strays, strays);
    let up = (rng.range_f32(-strays, strays) + rng.range_f32(-strays, strays)) * 0.7;
    let toward = unit(line);
    let right = ahead.perpendicular();
    let toward = unit(toward + (right * aside).at_height(up));
    came.shots.push(Fired { person: id, from: from + toward * 0.7, toward, damage: if heavy { 9.0 } else { 12.0 } });
}

pub fn unit(a: Vec3) -> Vec3 {
    let long = a.length();
    if long > 1e-6 { a * (1.0 / long) } else { vec3(1.0, 0.0, 0.0) }
}
