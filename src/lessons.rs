//! What a first player is told, once and when it matters: a line over the belt for each
//! of the two, gone as soon as the world shows it done or the moment is past.

use engine::prelude::*;

use crate::areas::Area;
use crate::place::Stand;
use crate::gear::Gear;
use crate::pages::Way;
use crate::people::{Kind, Mind, Person, steps, wrapped};
use crate::player::{Player, Task};
use crate::things::ROCK_HEARD;
use crate::{Phase, World};

type Step = LessonStep<World>;

/// A line is shown for so long at the most.
const SHOWN: u32 = steps(12.0);
/// How sure of them someone has to be for the first word on it, and when it is past.
const WONDERS: f32 = 0.35;
const SETTLED: f32 = 0.15;

/// The lessons of the seat `S`. The ones that cannot wait come first; those that may
/// stay undone come last, or they would keep the rest from being shown.
struct Of<const S: usize>;

impl<const S: usize> Of<S> {
    const ALL: &'static [Lesson<World>] = &[
        Lesson::new("friend_down", friend_down::<S>, &[
            Step::new("friend_down_up", "beside them to bring them back, before their time runs out", |w| !friend_down::<S>(w)).key("hold {use}"),
        ]),
        Lesson::new("shield", |w| near::<S>(w, 24.0, |person| person.kind == Kind::Shield && person.shield > 0.0), &[
            Step::new("shield_down", "A shield: shoot over it or at the feet, or go round. A flash drops it", |w| {
                !w.people.iter().any(|person| person.is_up() && person.shield > 0.0)
            }),
        ]),
        Lesson::new("plated", |w| near::<S>(w, 24.0, |person| person.kind == Kind::Plated && person.is_up()), &[
            Step::new("plated_down", "Plates in front: one draws him, the other shoots him in the back", |w| {
                !w.people.iter().any(|person| person.is_up() && person.kind == Kind::Plated)
            }),
        ]),
        Lesson::new("marksman", |w| w.lined(S).is_some(), &[
            Step::new("marksman_lost", "The red line drags behind who runs. Go in, get behind something, or shoot back", |w| w.lined(S).is_none()),
        ]),
        Lesson::new("noticed", |w| quiet(w) && sure_of::<S>(w) > WONDERS, &[
            Step::new("noticed_lost", "Someone wonders about you. Walk out of sight before the mark fills", |w| {
                !quiet(w) || sure_of::<S>(w) < SETTLED
            }),
        ]),
        Lesson::new("camera", |w| quiet(w) && filmed::<S>(w) > WONDERS, &[
            Step::new("camera_lost", "A camera sees you, and will send a guard. A shot, the dark or a jammer ends that", |w| {
                !quiet(w) || filmed::<S>(w) < SETTLED
            }),
        ]),
        Lesson::new("trespass", |w| quiet(w) && trespasses::<S>(w), &[
            Step::new("trespass_over", "Guards who see you in here get suspicious. Leave, or take the right clothes", |w| {
                !quiet(w) || !trespasses::<S>(w)
            }),
        ]),
        Lesson::new("body", |w| quiet(w) && near::<S>(w, 3.0, lies_open) && !(w.page().alive && w.people[0].sleeps() && !w.people[0].hidden), &[
            Step::new("body_grabbed", "to drag them, and hide them in what stands about", |w| {
                !quiet(w) || !w.people.iter().any(lies_open)
            }).key("hold {use}"),
        ]),
        Lesson::new("alive", |w| quiet(w) && w.page().alive && w.people[0].sleeps() && !w.tally.mark && me::<S>(w).is_some(), &[
            Step::new("alive_there", "One drags her, and has no hand free. The other sees that no one looks", |w| !quiet(w) || w.tally.mark || w.people[0].dragged.is_some()),
        ]),
        Lesson::new("jam", |w| w.phase == Phase::On && w.drill.jammed, &[
            Step::new("jam_free", "The drill has stopped. A hand on it sets it going again", |w| !w.drill.jammed),
        ]),
        Lesson::new("fires", |w| w.phase == Phase::On && w.fires.iter().any(|fire| fire.lit), &[
            Step::new("fires_kept", "It burns until one of those who come stamps it out. Keep them off", |w| !w.fires.iter().any(|fire| fire.lit)),
        ]),
        Lesson::new("belt", |w| loud(w) && lit::<S>(w), &[
            Step::new("belt_used", "takes out what would help here: the place on your belt that is lit", |w| !loud(w) || !lit::<S>(w)).key("{a}"),
        ]),
        Lesson::new("start_quiet", |w| quiet(w) && me::<S>(w).is_some(), &[
            Step::new("start_quiet_seen", "Stay where the sign says PUBLIC, and wait until the target is alone", |w| !quiet(w) || w.tally.steps > steps(9.0)),
        ]),
        Lesson::new("start_loud", |w| loud(w) && me::<S>(w).is_some(), &[
            Step::new("start_loud_seen", "Once the bell goes more come, and keep coming. Stay by each other", |w| !loud(w) || w.tally.steps > steps(9.0)),
        ]),
        Lesson::new("mate", |w| S == 0 && w.phase == Phase::On && w.mate.is_some() && w.tally.steps > steps(9.5) && me::<S>(w).is_some(), &[
            Step::new("mate_asked", "at someone, a door or a place, and Sable sees to it", |w| w.pings[S].is_some() || w.phase != Phase::On || w.tally.steps > steps(20.0)).key("{point}"),
        ]),
        Lesson::new("two_names", |w| S == 0 && quiet(w) && to_share(w) && w.people.iter().take(2).any(|name| name.marked > 0), &[
            Step::new("two_names_asked", "at one of the two: Sable waits where that one is alone, and goes with you", |w| !quiet(w) || !to_share(w)).key("{point}"),
        ]),
        Lesson::new("plan", |w| w.phase == Phase::On && w.tally.steps > steps(10.0) && me::<S>(w).is_some(), &[
            Step::new("plan_held", "for the plan of the place, and more buttons", |w| w.plans[S] >= crate::plan::HELD || w.phase != Phase::On || w.tally.steps > steps(18.0)).key("hold {plan|reload}"),
        ]),
        Lesson::new("point", |w| w.phase == Phase::On && w.mate.is_none() && w.left().count() == 2 && w.tally.steps > steps(18.0) && me::<S>(w).is_some(), &[
            Step::new("point_out", "shows the other what you look at", |w| w.pings[S].is_some() || w.phase != Phase::On || w.tally.steps > steps(28.0)).key("{point}"),
        ]),
        Lesson::new("ridge", |w| quiet(w) && w.is_drowned() && me::<S>(w).is_some(), &[
            Step::new("ridge_past", "While the snow rolls no one hears a shot or a fall. It comes each minute", |w| {
                !quiet(w) || w.guns_in().is_some_and(|left| (steps(40.0)..steps(52.0)).contains(&left))
            }),
        ]),
        Lesson::new("window", |w| quiet(w) && by_window::<S>(w), &[
            Step::new("window_past", "A window is a way in too: its latch gives without a sound, a broken pane does not", |w| !quiet(w) || !by_window::<S>(w)),
        ]),
        Lesson::new("rock", |w| quiet(w) && guard_ahead::<S>(w), &[
            Step::new("rock_thrown", "to aim a rock and let go: the nearest guard goes to see what fell", |w| {
                !quiet(w) || w.tally.mark || me::<S>(w).is_none_or(|player| player.threw < 30)
            }).key("hold {gear}"),
        ]),
    ];
}

/// The lessons of a seat.
pub fn of(seat: usize) -> &'static [Lesson<World>] {
    if seat == 0 { Of::<0>::ALL } else { Of::<1>::ALL }
}

/// Two names, both alive, and one who comes along and has not been told whom to take.
fn to_share(world: &World) -> bool {
    world.page().twins.is_some() && world.marks_left().count() == 2
        && world.mate.as_ref().is_some_and(|mate| !matches!(mate.order, Some(crate::mate::Order::Take { .. })))
}

fn me<const S: usize>(world: &World) -> Option<&Player> {
    world.player(S).filter(|player| player.is_up())
}

fn quiet(world: &World) -> bool {
    world.phase == Phase::On && world.page().way == Way::Quiet && world.alarm.is_none()
}

fn loud(world: &World) -> bool {
    world.phase == Phase::On && world.page().way == Way::Loud
}

fn by_window<const S: usize>(world: &World) -> bool {
    me::<S>(world).is_some_and(|player| matches!(world.at_window(player), Some(Task::Force { .. })))
}

fn friend_down<const S: usize>(world: &World) -> bool {
    world.phase == Phase::On && me::<S>(world).is_some() && world.left().any(|(seat, them)| seat != S && them.down.is_some())
}

fn near<const S: usize>(world: &World, reach: f32, test: fn(&Person) -> bool) -> bool {
    me::<S>(world).is_some_and(|player| world.people.iter().any(|person| test(person) && person.at().far(player.at()) < reach))
}

/// How sure of a seat the surest of those is who are not after them yet.
fn sure_of<const S: usize>(world: &World) -> f32 {
    let wonder = |person: &&Person| person.is_unaware() && person.kind.is_armed();
    world.people.iter().filter(wonder).map(|person| person.notice[S]).fold(0.0, f32::max)
}

fn filmed<const S: usize>(world: &World) -> f32 {
    world.lenses.iter().map(|lens| lens.sure[S]).fold(0.0, f32::max)
}

fn trespasses<const S: usize>(world: &World) -> bool {
    me::<S>(world).is_some() && world.area(S).is_some_and(|area| area != Area::Open)
}

fn lies_open(person: &Person) -> bool {
    person.is_body() && !person.hidden && !person.mishap && person.dragged.is_none()
}

/// Something on the belt would help that is not in hand yet.
fn lit<const S: usize>(world: &World) -> bool {
    world.suggests(S).is_some_and(|k| me::<S>(world).is_some_and(|player| usize::from(player.pick) != k))
}

/// A guard stands in the way who has seen nothing, and there is a rock for him.
fn guard_ahead<const S: usize>(world: &World) -> bool {
    me::<S>(world).is_some_and(|player| {
        player.belt.iter().any(|pouch| pouch.gear == Gear::Rock && pouch.left > 0)
            && world.people.iter().any(|person| {
                person.kind == Kind::Guard && person.mind == Mind::Calm && person.at().far(player.at()) < ROCK_HEARD
                    && wrapped((person.pos - player.pos).angle() - player.heading).abs() < 0.8
            })
    })
}

/// The line a seat is shown now.
pub fn line(world: &World, seat: usize) -> Option<String> {
    let now = world.lessons[seat].now(of(seat)).filter(|now| now.age < SHOWN)?;
    Some(match now.step.key {
        Some(key) => format!("{key} {}", now.step.text),
        None => now.step.text.to_string(),
    })
}
