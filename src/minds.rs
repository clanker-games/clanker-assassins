//! What people see and hear, and what they do of it. Guards see and hear alike on
//! every page; only what they mind differs, where a house is open or shut.

use engine::prelude::*;

use crate::dark::{BLIND_AIM, DIM_SIGHT};
use crate::figure::ease;
use crate::pages::{Page, Way};
use crate::people::{Kind, Mind, Person, STEP, shows, steps, wrapped};
use crate::place::{Leaf, Place, Stand};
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
    pub at: Vec3,
    pub reach: f32,
    /// A shot or a scream: no one goes on as before.
    pub alarming: bool,
    /// A small thing that wants looking into: one guard goes, and others only turn.
    pub lure: bool,
}

impl Noise {
    /// Feet, or a scuffle.
    pub fn soft(at: impl Stand, reach: f32) -> Noise {
        Noise { at: at.feet(), reach, alarming: false, lure: false }
    }

    pub fn shot(at: impl Stand, reach: f32) -> Noise {
        Noise { at: at.feet(), reach, alarming: true, lure: false }
    }
}

/// How far off a noise at `at` is to an ear at `ear`: a floor between them takes more of it
/// than as many steps.
pub fn heard_from(ear: Vec3, at: Vec3) -> f32 {
    let way = at - ear;
    vec3(way.x, way.y, way.z * 1.7).length()
}

/// The one of `people` who goes to see what a noise was: the nearest armed one who
/// hears it and knows nothing yet.
pub fn nearest_to(people: &[Person], at: Vec3, reach: f32) -> Option<usize> {
    (people.iter().enumerate())
        .filter(|(_, person)| person.kind.is_armed() && person.is_unaware() && !matches!(person.mind, Mind::Answer { .. }))
        // Not one who has gone for nothing too often: the next does.
        .filter(|(_, person)| person.lured < WISE)
        .map(|(k, person)| (k, heard_from(person.at(), at)))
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
    /// Steps since the page began.
    pub since: u32,
    pub alarm: Option<u32>,
    pub noises: &'a [Noise],
    pub clouds: &'a [Cloud],
    /// No call gets out.
    pub jammed: bool,
    /// How fast those who watch grow sure, by the odds.
    pub wary: f32,
    /// The lamps indoors are out.
    pub dark: bool,
    /// Where one stands to stop the drill while it turns, or to put out a fire.
    pub tend: &'a [Vec3],
}

/// What came of a step of thinking.
#[derive(Default)]
pub struct Came {
    pub shots: Vec<Fired>,
    /// Flashes thrown, by whom and to where.
    pub tosses: Vec<(usize, Vec3)>,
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
        let works = player.passes_as_staff() && player.doing.is_some_and(|doing| matches!(doing.task, Task::Pour | Task::Tin | Task::Winch | Task::Fuses));
        let room = self.place.room(player.at());
        let mut worth: f32 = 0.0;
        let mut add = |more: f32| worth = worth.max(more);
        // One who has a guard's clothes on is one more of them, but for those who come
        // close enough to know a face.
        let guard = player.passes_for(Outfit::Guard);
        let dressed = guard || player.passes_as_staff();
        let hunted = self.alarm.is_some() && self.page.shut;
        if player.wanted || hunted && !dressed {
            add(3.0);
        }
        if dressed && !by.is_bystander() && far < if hunted { 8.0 } else { 2.2 } {
            add(if hunted { 0.7 } else { 0.3 });
        }
        if player.fired < 40 {
            add(2.6);
        }
        if player.dragging.is_some() {
            add(4.0);
        }
        if player.is_climbing() || !player.is_standing() {
            add(2.6);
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
    /// One in other clothes is looked at the same way from a few steps off.
    pub fn bulge(&self, player: &Player, by: Kind, far: f32) -> (f32, f32) {
        let bulk = player.bulk();
        let dressed = player.passes_for(Outfit::Guard) || player.passes_as_staff();
        if dressed && !by.is_bystander() && far < 4.5 {
            return (0.16, GOES - 0.1);
        }
        if self.page.shut || !by.is_armed() || player.passes_for(Outfit::Guard) {
            return (0.0, 0.0);
        }
        (shown(bulk), if bulk > STARES { 1.0 } else { TURNS - 0.02 })
    }

    /// How well `person` sees one who stands at `pos`, 0 to 1 and over close by.
    fn sees(&self, person: &Person, at: Vec3, tall: f32, cone: f32) -> f32 {
        let way = (at - person.at()).ground();
        let far = way.length();
        let dark = self.dark && self.place.room(at).is_inside() && self.place.room(person.at()).is_inside();
        if far > if person.kind.is_armed() { SIGHT } else { HEEDS } * if dark { DIM_SIGHT } else { 1.0 } {
            return 0.0;
        }
        let aside = wrapped(way.angle() - person.heading).abs();
        // Out of the corner of the eye only close by.
        let cone = if far < 3.5 { cone + 0.5 } else { cone };
        if aside > cone || !shows(self.place, self.leaves, person.eye(), at, tall) || clouded(self.clouds, person.at(), at) {
            return 0.0;
        }
        (1.65 - far / 15.0).clamp(0.12, 1.5) * if dark { 0.6 } else { 1.0 } * heeds(person.at(), at)
    }
}

/// How much there is to see of one who hangs at an edge, for who stands over it.
const HANDS: f32 = 0.1;

/// How much of what is up over them, or down under them, people make anything of. No one
/// looks up: over their heads one is hardly there, unless they are near.
fn heeds(from: Vec3, at: Vec3) -> f32 {
    let (rise, far) = (at.z - from.z, (at - from).ground().length().max(0.5));
    let steep = rise / far;
    match () {
        _ if rise.abs() < 1.6 => 1.0,
        _ if steep > 1.1 => 0.06,
        _ if steep > 0.5 => 0.3,
        _ if steep > 0.0 => 0.5,
        _ if steep < -1.1 => 0.3,
        _ => 0.75,
    }
}

/// Steps everyone's mind and body.
pub fn step(people: &mut [Person], around: &Around, rng: &mut Rng) -> Came {
    let mut came = Came::default();
    // Where bodies lie, and where each one who is minded is.
    let bodies: Vec<(usize, Vec3, bool, bool)> = (people.iter().enumerate())
        .filter(|(_, person)| person.is_body())
        .map(|(k, person)| (k, person.at(), person.found, person.mishap))
        .collect();
    let where_is: Vec<(Vec3, f32, bool)> = (people.iter())
        .map(|person| (person.at(), person.heading, person.is_up() && person.mind == Mind::Calm))
        .collect();
    // Whom each small noise draws.
    let drawn: Vec<Option<usize>> =
        around.noises.iter().map(|noise| if noise.lure { nearest_to(people, noise.at, noise.reach) } else { None }).collect();
    for (id, person) in people.iter_mut().enumerate() {
        person.marked = person.marked.saturating_sub(1);
        if person.marked > 0 {
            person.last = person.at();
        }
        match person.mind {
            Mind::Gone => continue,
            Mind::Down { .. } => {
                person.fall = (person.fall + 0.022).min(1.0);
                person.hands = 0.0;
                person.low = 0.0;
                continue;
            }
            Mind::Held { .. } => {
                person.speed = 0.0;
                continue;
            }
            _ => {}
        }
        person.jolt = person.jolt.saturating_sub(1);
        person.kicks = person.kicks.saturating_sub(1);
        person.flings = person.flings.saturating_sub(1);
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
            person.low = (person.low - 0.06).max(0.0);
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
        let before = person.pos;
        act(id, person, around, &where_is, rng, &mut came);
        person.hands = (person.hands + if person.mind == Mind::Cower { 0.05 } else { -0.05 }).clamp(0.0, 1.0);
        person.pos = around.place.pushed(person.at(), 0.24, around.leaves, false);
        person.stay_on(around.place, before);
    }
    came
}

fn look_round(id: usize, person: &mut Person, around: &Around, bodies: &[(usize, Vec3, bool, bool)], came: &mut Came) {
    let armed = person.kind.is_armed();
    let fights = matches!(person.mind, Mind::Fight { .. });
    for seat in 0..2 {
        let Some(player) = around.player(seat) else {
            person.notice[seat] = 0.0;
            continue;
        };
        let cone = if fights { 2.2 } else { CONE };
        let far = player.at().far(person.at());
        // Of one who hangs at an edge there are only the hands, from up there.
        let hands = player.grip.is_some() && person.z > player.z + 1.0;
        let seen = around.sees(person, player.at(), player.tall(), cone) * if hands { HANDS } else { 1.0 };
        let worth = if seen > 0.0 { around.worth(player, person.kind, far) } else { 0.0 };
        let mut notice = person.notice[seat];
        let low = if player.crouched && far > 4.0 { 0.55 } else { 1.0 };
        let more = seen * worth * low;
        let (bulge, most) = around.bulge(player, person.kind, far);
        if more > 0.0 && worth >= bulge {
            notice += more * STEP * 4.0 * 0.85 * if armed { around.wary } else { 1.0 };
        } else if seen * bulge > 0.0 {
            notice = notice.max((notice + seen * bulge * STEP * 4.0 * 0.85).min(most));
        } else {
            notice -= 0.10 * STEP * 4.0;
        }
        notice = notice.clamp(0.0, 1.0);
        person.notice[seat] = notice;
        let at = player.at();
        if notice >= 1.0 {
            if armed {
                if !fights {
                    came.alerted.push(id);
                }
                // One who is down is no reason to stand still once they have been seen.
                if seen > 0.0 && (player.is_up() || !fights) {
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
        } else if notice >= TURNS && matches!(person.mind, Mind::Calm | Mind::Board { .. }) {
            person.mind = Mind::Look { at, left: steps(1.6) };
        }
    }
    if !person.is_unaware() {
        return;
    }
    for &(body, at, found, mishap) in bodies {
        // One who has seen a body has nothing new to learn from another's word of it. But
        // one guard's find is news to the next until the bell has gone.
        if found && (!armed || mishap || person.grim || around.alarm.is_some()) {
            continue;
        }
        let far = person.at().far(at);
        let ahead = wrapped((at.ground() - person.pos).angle() - person.heading).abs() < CONE;
        if far < 15.0 && ahead && !clouded(around.clouds, person.at(), at) && around.place.sees(person.eye(), at + vec3(0.0, 0.0, 0.35), around.leaves) {
            if mishap {
                // Bad luck: they come and stand about it, and no one reaches for a gun.
                came.found.push((id, body));
                person.way.clear();
                person.mind = Mind::Check { at, left: steps(7.0) };
                return;
            }
            if !found {
                came.found.push((id, body));
            }
            came.alerted.push(id);
            person.grim = true;
            if armed {
                person.way.clear();
                person.mind = Mind::Fight { seen: at, ago: 200 };
            } else {
                person.way.clear();
                person.mind = if person.kind == Kind::Mark { run_off(around.page) } else { scared(person, around) };
            }
            return;
        }
    }
}

/// Where a mark who is afraid runs to.
pub fn refuge(page: &Page) -> Vec3 {
    page.refuge.at_height(crate::place::place(page.ground).spots.high.refuge)
}

/// A mark who is afraid runs for the page's refuge: a car in the street, and away, or
/// a room to hide in.
pub fn run_off(page: &Page) -> Mind {
    Mind::Flee { to: refuge(page) }
}

/// One who is only there runs for the street, or cowers when that is far.
fn scared(person: &Person, around: &Around) -> Mind {
    let spots = &around.place.spots;
    // Nor down a stair to it.
    if around.page.way == Way::Loud || person.z > 1.0 || person.pos.distance(spots.front) > 26.0 {
        Mind::Cower
    } else {
        Mind::Flee { to: spots.flees[usize::from(person.pos.x >= spots.front.x)].at_height(0.0) }
    }
}

fn hear(id: usize, person: &mut Person, around: &Around, drawn: &[Option<usize>], rng: &mut Rng) {
    for (noise, drawn) in around.noises.iter().zip(drawn) {
        let far = heard_from(person.at(), noise.at);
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
        if !noise.alarming && !noise.lure && noise.reach < 2.0 {
            // Feet right behind him: he looks who it is. Before him, he has seen.
            if person.mind == Mind::Calm && wrapped((noise.at.ground() - person.pos).angle() - person.heading).abs() > CONE {
                person.mind = Mind::Look { at: noise.at, left: steps(1.2) };
            }
            continue;
        }
        if noise.alarming {
            person.way.clear();
            person.mind = match person.kind {
                Kind::Guard | Kind::Heavy | Kind::Shield | Kind::Plated => Mind::Check { at: noise.at, left: steps(6.0) },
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
            let near = noise.at + vec3(rng.range_f32(-0.6, 0.6), rng.range_f32(-0.6, 0.6), 0.0);
            person.way.clear();
            person.mind = Mind::Check { at: near, left: steps(4.0) };
        } else {
            person.mind = Mind::Look { at: noise.at, left: steps(1.5) };
        }
    }
}

/// Looks for a way to `to` when they have none.
fn find_way(person: &mut Person, around: &Around, to: Vec3) {
    // Where one can only climb to they go as near as they can, and `goes` has what for.
    let there = person.way.last().is_some_and(|last| last.distance(to.ground()) < 1.2) || !person.way.is_empty() && person.goes.far(to) < 1.2;
    if !there {
        person.way = around.place.way(person.at(), to, None);
        person.goes = to;
    }
}

fn act(id: usize, person: &mut Person, around: &Around, others: &[(Vec3, f32, bool)], rng: &mut Rng, came: &mut Came) {
    if !matches!(person.mind, Mind::Fight { .. }) {
        person.cover = None;
        person.low = (person.low - 0.08).max(0.0);
        person.aim = (person.aim - 0.05).max(0.0);
        person.pitch *= 0.9;
        person.calling = None;
    }
    match person.mind {
        Mind::Calm => calm(person, around, others),
        Mind::Look { at, left } => {
            person.speed = (person.speed - 0.12).max(0.0);
            person.turn_to((at.ground() - person.pos).angle(), 0.07);
            person.mind = if left == 0 { Mind::Calm } else { Mind::Look { at, left: left - 1 } };
        }
        Mind::Check { at, left } => {
            // They stop a little short of it, and look round.
            let sees_it = person.at().far(at) < 1.6;
            // Up where no one walks to is seen from below, once they are there.
            let under = (at.z - person.z).abs() > 1.5 && person.way.is_empty() && person.goes == at;
            if !sees_it && !under {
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
        Mind::Fight { seen, ago } => fight(id, person, around, (seen, ago), others, rng, came),
        Mind::Flee { to } => {
            find_way(person, around, to);
            if person.go(if person.kind == Kind::Mark { 3.5 } else { 4.2 }) && person.at().far(to) < 2.5 {
                // Inside, there is nowhere further to go.
                person.mind = if around.place.room(to).is_inside() { Mind::Cower } else { Mind::Gone };
                came.escaped |= person.kind == Kind::Mark && person.mind == Mind::Gone;
            }
        }
        Mind::Board { to } => {
            find_way(person, around, to);
            if person.go(1.5) && person.at().far(to) < 1.5 {
                person.mind = Mind::Gone;
                came.escaped |= person.kind == Kind::Mark;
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
fn calm(person: &mut Person, around: &Around, others: &[(Vec3, f32, bool)]) {
    if person.kind == Kind::Mark && around.page.sails.is_some_and(|sails| around.since >= sails) {
        // His hour has come, whoever he was to meet.
        person.way.clear();
        person.mind = Mind::Board { to: refuge(around.page) };
        return;
    }
    let round = round_of(person, around);
    let Some(round) = round else {
        return;
    };
    let stop = &round[person.stop as usize % round.len()];
    let mut to = stop.on();
    let mut facing = stop.facing;
    if let Some((at, heading, calm)) = person.minds.and_then(|minds| others.get(usize::from(minds)).copied()) {
        if !calm && person.kind.is_armed() {
            // Something is up with the one they mind: they go to see at once when it
            // is before their eyes, and else once he has been quiet for too long.
            person.wait += 1;
            if person.wait > QUIET_FOR || around.place.sees(person.eye(), at + vec3(0.0, 0.0, 0.6), around.leaves) {
                person.wait = 0;
                person.mind = Mind::Check { at, left: steps(5.0) };
                person.way.clear();
                return;
            }
        } else {
            person.wait = 0;
        }
        // Not into the office, nor to the rail: they wait near by.
        let alone = around.place.spots.alone.iter().find(|alone| alone.room == around.place.room(at));
        let behind = at + (Vec2::from_angle(heading).perpendicular() * 0.7 - Vec2::from_angle(heading) * 1.9).at_height(0.0);
        to = alone.map_or(behind, |alone| alone.post.at_height(around.place.spots.high.post));
        facing = alone.map_or(heading, |alone| alone.facing);
        let far = person.at().far(to);
        if person.way.is_empty() && far > if alone.is_some() { 0.5 } else { 1.7 }
            || person.way.last().is_some_and(|last| last.distance(to.ground()) > 1.6)
        {
            person.way = around.place.way(person.at(), to, None);
        }
        let pace = if far > 5.0 { 2.0 } else { 1.35 };
        if person.go(pace) {
            person.turn_to(facing, 0.05);
        }
        return;
    }
    if person.at().far(to) > 0.5 {
        if person.way.is_empty() {
            person.way = around.place.way(person.at(), to, None);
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
    around.page.role(person.role).map(|role| role.round)
}

/// The nearest place within a few steps of `person` where something low is between
/// them and an eye at `eye`, that they can fire over at one who stands at `foe`.
fn cover_from(id: usize, person: &Person, around: &Around, eye: Vec3, foe: Vec3, others: &[(Vec3, f32, bool)]) -> Option<Vec3> {
    let near = around.place.covers.iter().copied().filter(|spot| {
        let (far, off) = (spot.far(person.at()), spot.ground().distance(foe.ground()));
        far < 7.0 && (4.5..24.0).contains(&off) && off > person.pos.distance(foe.ground()) - 5.0
    });
    let mut near: Vec<(f32, Vec3)> = near.map(|spot| (spot.far(person.at()), spot)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Few are looked at closely: it is a step of a fight, not a plan.
    near.into_iter().take(10).map(|(_, spot)| spot).find(|&spot| {
        hides(around, spot, eye, foe)
            && !others.iter().enumerate().any(|(k, (at, ..))| k != id && at.far(spot) < 0.9)
            && around.place.walks(person.at(), spot)
    })
}

fn hides(around: &Around, spot: Vec3, eye: Vec3, foe: Vec3) -> bool {
    let over = |up: f32| spot + vec3(0.0, 0.0, up);
    !around.place.sees(eye, over(1.02), around.leaves) && around.place.sees(over(1.5), foe, around.leaves)
}

fn fight(
    id: usize, person: &mut Person, around: &Around, (mut seen, mut ago): (Vec3, u32), others: &[(Vec3, f32, bool)], rng: &mut Rng,
    came: &mut Came,
) {
    let (heavy, shield, plated) = (person.kind.is_heavy(), person.shield > 0.0, person.kind == Kind::Plated);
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
    let known = |player: &&Player| player.is_up() && !player.passes_for(Outfit::Guard) && !player.passes_as_staff();
    for player in around.players.iter().flatten().filter(known) {
        let far = player.at().far(person.at());
        let aside = wrapped((player.pos - person.pos).angle() - person.heading).abs();
        if far < 34.0 && (aside < 1.9 || far < 4.0)
            && target.is_none_or(|(best, _)| far < best)
            && shows(around.place, around.leaves, person.eye(), player.at(), player.tall())
            && !clouded(around.clouds, person.at(), player.at())
        {
            target = Some((far, player));
        }
    }
    ago = ago.saturating_add(1);
    person.seek = person.seek.saturating_sub(1);
    // Those who came for them are told where they are now and then, and one in two
    // of those goes for the drill or a fire instead.
    if around.page.way == Way::Loud && around.alarm.is_some() && ago > steps(5.0) && (around.tick + id as u32 * 37).is_multiple_of(150) {
        let up = around.players.iter().flatten().filter(known);
        if let Some(player) = up.min_by(|a, b| a.at().far(person.at()).total_cmp(&b.at().far(person.at()))) {
            seen = player.at();
        }
        let nearest = around.tend.iter().min_by(|a, b| a.far(person.at()).total_cmp(&b.far(person.at())));
        if let Some(&work) = nearest.filter(|_| heavy && id.is_multiple_of(2)) {
            seen = work;
        }
    }
    let Some((far, player)) = target else {
        person.cover = None;
        person.low = (person.low - 0.06).max(0.0);
        person.aim = (person.aim - 0.03).max(if ago < 180 { 0.6 } else { 0.0 });
        person.burst = 0;
        if ago > steps(if around.alarm.is_some() { 25.0 } else { 9.0 }) && around.page.way == Way::Quiet && !heavy {
            person.mind = Mind::Check { at: seen, left: steps(6.0) };
            person.notice = [0.0; 2];
            return;
        }
        // Whoever has gone to ground is made to look away.
        let off = person.at().far(seen);
        if person.flashes > 0 && ago == 80 && (5.0..15.0).contains(&off)
            && around.place.sees(person.over(1.9), person.at() + (seen - person.at()) * 0.5 + vec3(0.0, 0.0, 2.1), around.leaves)
        {
            person.flashes -= 1;
            came.tosses.push((id, seen));
        }
        if off > if around.tend.contains(&seen) { 0.5 } else { 1.4 } {
            // They wait a moment, then go to where they last saw them.
            if ago > 45 {
                find_way(person, around, seen);
                person.go(if plated { 1.7 } else if shield { 1.9 } else if heavy { 2.5 } else { 2.9 });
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
    seen = player.at();
    ago = 0;
    person.mind = Mind::Fight { seen, ago };
    let way = player.pos - person.pos;
    let toward = way.angle();
    let ahead = way.normalized();
    let chest = player.over(player.tall() * 0.68);
    // Behind something low, if there is any near and they are not at arm's length.
    if (around.tick as usize + id).is_multiple_of(8)
        && person.cover.is_some_and(|cover| far < 3.5 || !hides(around, cover, player.eye(), chest))
    {
        person.cover = None;
        person.seek = 40;
    }
    if person.cover.is_none() && person.seek == 0 && !shield && !plated && far > 5.0 {
        person.seek = 70 + (id as u32 * 13) % 40;
        person.cover = cover_from(id, person, around, player.eye(), chest, others);
        person.bursts = 3;
    }
    person.way.clear();
    let mut ducks = false;
    if let Some(cover) = person.cover.filter(|cover| cover.ground().distance(person.pos) > 0.2) {
        // They run to it, and do not fire on the way.
        let way = cover.ground() - person.pos;
        person.speed += (3.6 - person.speed).clamp(-0.1, 0.14);
        person.pos += way.normalized() * (person.speed * STEP).min(way.length());
        person.stride = (person.stride + person.speed * STEP / 1.5).rem_euclid(1.0);
        person.turn_to(way.angle(), 0.16);
        person.aim = (person.aim - 0.04).max(0.2);
        person.until = person.until.max(10);
        return;
    } else if person.cover.is_some() {
        person.speed = (person.speed - 0.3).max(0.0);
        ducks = person.burst == 0 && person.until > 26;
    } else {
        // In the open they close in from far off, give ground close by, and step
        // aside between; one with a shield only comes on.
        let phase = (around.tick / 100 + id as u32 * 7) % 4;
        let go = if far > if plated { 5.5 } else if shield { 4.5 } else if heavy { 9.0 } else { 13.0 } {
            ahead
        } else if shield || plated {
            Vec2::ZERO
        } else if far < 3.5 {
            ahead * -1.0
        } else {
            match phase {
                0 => ahead.perpendicular(),
                2 => ahead.perpendicular() * -1.0,
                _ => Vec2::ZERO,
            }
        };
        let pace = if go == Vec2::ZERO { 0.0 } else if plated { 1.0 } else { 1.5 };
        person.speed += (pace - person.speed).clamp(-0.1, 0.1);
        person.pos += go * (person.speed * STEP);
        person.stride = (person.stride + person.speed * STEP / 1.2).rem_euclid(1.0);
    }
    person.low = (person.low + if ducks { 0.09 } else { -0.09 }).clamp(0.0, 1.0);
    // A shield is heavy to turn: who goes round it is behind it for a while.
    person.turn_to(toward, if plated { 0.02 } else if shield { 0.028 } else { 0.11 });
    person.aim = (person.aim + 0.035).min(1.0);
    let from = person.over(1.48);
    let line = chest - from;
    person.pitch += (trig::atan2(line.z, way.length()) - person.pitch) * 0.2;
    let faces = wrapped(toward - person.heading).abs() < 0.2;
    person.until = person.until.saturating_sub(1);
    if ease(person.aim) < 0.95 || !faces || person.until > 0 || person.low > 0.1 {
        return;
    }
    if person.burst == 0 {
        person.burst = if plated { rng.range_i32(12, 18) as u8 } else if shield { 1 } else if heavy { rng.range_i32(3, 5) as u8 } else { rng.range_i32(1, 3) as u8 };
    }
    person.burst -= 1;
    if person.burst == 0 && person.cover.is_some() {
        // Not for ever in one place.
        person.bursts = person.bursts.saturating_sub(1);
        if person.bursts == 0 {
            person.cover = None;
            person.seek = steps(4.0);
        }
    }
    person.until = match (heavy, person.burst) {
        (true, 0) if plated => rng.range_i32(95, 140) as u32,
        (true, _) if plated => 5,
        (true, 0) => rng.range_i32(50, 95) as u32,
        (true, _) => 7,
        (false, 0) => rng.range_i32(45, 80) as u32,
        (false, _) => 17,
    };
    // Wide of one who moves, and wider the farther off.
    let strays = 0.028 + 0.012 * player.speed() + if player.crouched { 0.008 } else { 0.0 };
    let dark = around.dark && around.place.room(player.at()).is_inside();
    let strays = if plated { strays * 1.5 } else { strays };
    let strays = if dark { strays * BLIND_AIM } else { strays };
    let aside = rng.range_f32(-strays, strays) + rng.range_f32(-strays, strays);
    let up = (rng.range_f32(-strays, strays) + rng.range_f32(-strays, strays)) * 0.7;
    let toward = unit(line);
    let right = ahead.perpendicular();
    let toward = unit(toward + (right * aside).at_height(up));
    let damage = if plated { 6.5 } else if shield { 14.0 } else if heavy { 10.0 } else { 12.0 };
    came.shots.push(Fired { person: id, from: from + toward * 0.7, toward, damage });
}

pub fn unit(a: Vec3) -> Vec3 {
    let long = a.length();
    if long > 1e-6 { a * (1.0 / long) } else { vec3(1.0, 0.0, 0.0) }
}
