//! The one who comes along when only one plays: hands made of code for the second
//! seat, who keep beside the player, hold their fire until it is needed, bring the
//! player back, and see to whatever the player points out. They step aside for a
//! friend, who has only to press a button.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::bot::{Bot, Style, WAITS, is_there, post};
use crate::gear::{GUNS, Gear};
use crate::pages::Way;
use crate::people::{Kind, Mind, shows, steps, wrapped};
use crate::pings::STAYS;
use crate::place::Stand;
use crate::player::{Player, Task};
use crate::traps::Trap;
use crate::windows::Pane;
use crate::{AIM, CROUCH, Case, DRAW, Phase, RELOAD, RUN, SEATS, SWAP, USE, World};

/// How near the player they keep, and from how far off they run to.
const NEAR: f32 = 3.0;
const HURRIES: f32 = 7.5;
/// How far they let themselves be drawn off in a fight.
const LEASH: f32 = 17.0;
/// How far they carry a body to be rid of it.
const CARRIES: f32 = 26.0;
/// After so long behind someone they use a dart, if they have one.
const TIRES: u32 = steps(7.0);
/// How long a word of theirs stands.
const SAYS: u8 = 150;
/// Meters of walking that a climb is worth.
const SILL_COSTS: f32 = 5.0;

/// What they were asked to see to.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Order {
    /// Go there and wait.
    Go { at: Vec3 },
    /// See to someone who stands: from behind where it can be, and with a gun in a fight.
    Take { person: u8 },
    /// Put a body where no one looks.
    Hide { person: u8 },
    Pick { door: u8 },
    Use { trap: Trap },
    /// The drill, the safe or what lies on the floor.
    Safe,
    /// A box of papers.
    Light { fire: u8 },
}

/// What they say to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    WithYou,
    OnIt,
    Going,
    Done,
    Watched,
    Waits,
    Signal,
    Clear,
    Nowhere,
}

impl Reply {
    pub fn words(self) -> &'static str {
        match self {
            Reply::WithYou => "With you.",
            Reply::OnIt => "On it.",
            Reply::Going => "Going.",
            Reply::Done => "Done.",
            Reply::Watched => "Someone is watching.",
            Reply::Waits => "I'll wait here.",
            Reply::Signal => "Ready. After you.",
            Reply::Nowhere => "Nowhere to put them.",
            Reply::Clear => "Charge set. Stand clear!",
        }
    }
}

impl World {
    /// Whether someone made of code is to come along: as the first player has it in the
    /// book, or as the training room they are in needs it.
    fn wants_mate(&self) -> bool {
        match &self.training {
            Some(run) if self.phase == Phase::On => run.course().with,
            _ => self.with,
        }
    }

    /// Puts the one who comes along into the second seat for as long as no one else
    /// has it, and takes them out again.
    pub(crate) fn step_mate(&mut self, inputs: &mut [Input; SEATS]) {
        let raw = inputs[1];
        if raw.away {
            // No second seat at all.
            if self.mate.take().is_some() {
                self.woken[1] = false;
            }
            return;
        }
        if raw != Input::NONE || self.woken[1] && self.mate.is_none() {
            if self.mate.take().is_some() {
                self.unready(1);
            }
            return;
        }
        if !self.wants_mate() || self.players[0].is_none() {
            if self.mate.take().is_some() {
                self.woken[1] = false;
                inputs[1] = Input::AWAY;
            }
            return;
        }
        let mut mate = self.mate.take().unwrap_or_else(|| Bot::new(1, Style::Along));
        inputs[1] = mate.input(self);
        self.mate = Some(mate);
    }
}

impl Bot {
    pub(crate) fn says(&mut self, reply: Reply) {
        if self.said.is_none_or(|(said, _)| said != reply) {
            self.said = Some((reply, SAYS));
        }
    }

    /// Hears what the player points out, once.
    fn hear(&mut self, world: &World) {
        self.said = self.said.and_then(|(said, left)| Some((said, left.checked_sub(1)?)));
        self.asked = self.asked.saturating_add(1);
        let Some(ping) = world.pings[1 - self.seat].filter(|ping| ping.left + 1 == STAYS) else {
            return;
        };
        let (ground, at) = (world.ground(), ping.at);
        let order = if ping.friend {
            None
        } else if let Some(person) = ping.person {
            let up = world.people[person as usize].is_up();
            if !up && world.page().way == Way::Loud {
                return;
            }
            Some(if up { Order::Take { person } } else { Order::Hide { person } })
        } else {
            let door = (ground.doors.iter().zip(&world.leaves)).position(|(door, leaf)| leaf.locked && door.foot().far(at) < 2.2 && door.middle().distance(at.ground()) < 1.5);
            let trap = [Trap::Fuses, Trap::Winch, Trap::Tin, Trap::Glass].into_iter().find(|trap| {
                world.is_set(self.seat, *trap) && trap.on(&ground.spots).is_some_and(|spot| spot.ground().distance(at.ground()) < 1.3 && (spot.z + 1.0 - at.z).abs() < 1.5)
            });
            let loud = world.page().way == Way::Loud;
            let lies = world.cases.iter().any(|case| matches!(case, Case::Floor { at: lies } if lies.far(at) < 1.6));
            let box_ = world.papers().find(|(_, papers, fire)| !fire.lit && !fire.is_ash() && papers.at.far(at) < 1.5);
            Some(match (door, trap) {
                _ if box_.is_some() => Order::Light { fire: box_.map_or(0, |(k, ..)| k as u8) },
                (Some(door), _) => Order::Pick { door: door as u8 },
                (_, Some(trap)) => Order::Use { trap },
                _ if loud && world.fires.is_empty() && ((world.safe() + vec3(0.0, 0.0, 0.7)).far(at) < 2.0 || lies) => Order::Safe,
                _ => {
                    // On the floor under it, or on top of what is pointed at.
                    let on = ground.pushed(at, 0.5, &world.leaves, true).at_height(at.z);
                    Order::Go { at: on.ground().at_height(ground.floor(on)) }
                }
            })
        };
        self.said = None;
        self.says(match order {
            None => Reply::WithYou,
            Some(Order::Go { .. }) => Reply::Going,
            Some(_) => Reply::OnIt,
        });
        (self.order, self.asked) = (order, 0);
    }

    /// Whether an order is seen to, or cannot be any more.
    fn is_over(&self, world: &World, order: Order) -> bool {
        match order {
            Order::Go { .. } => false,
            Order::Take { person } => !world.people[person as usize].is_up(),
            Order::Hide { person } => {
                let body = &world.people[person as usize];
                body.hidden || body.is_up() || !body.is_body()
            }
            Order::Pick { door } => !world.leaves[door as usize].locked,
            Order::Use { trap } => !world.is_set(self.seat, trap),
            Order::Light { fire } => world.fires.get(usize::from(fire)).is_none_or(|fire| fire.lit || fire.is_ash()),
            Order::Safe => {
                let lies = world.cases.iter().any(|case| matches!(case, Case::Floor { .. }));
                let drill = &world.drill;
                world.carries(self.seat).is_some()
                    || drill.on && !drill.jammed && !drill.open && !lies
                    || drill.open && !world.cases.contains(&Case::InSafe) && !lies
            }
        }
    }

    /// Keeps beside the player and sees to what has to be seen to.
    pub(crate) fn along(&mut self, world: &World, player: &Player) -> Input {
        self.hear(world);
        if player.climb.is_some() || !player.is_standing() {
            self.sill = None;
            return Input::NONE;
        }
        let (ground, page) = (world.ground(), world.page());
        let lead = world.player(1 - self.seat).filter(|lead| !lead.lost);
        if let Some(order) = self.order.filter(|order| self.is_over(world, *order)) {
            // Who lies about after a quiet page is put away unasked.
            let next = match order {
                Order::Take { person } if page.way == Way::Quiet && world.alarm.is_none() && !world.people[person as usize].mishap => {
                    Some(Order::Hide { person }).filter(|order| !self.is_over(world, *order))
                }
                _ => None,
            };
            if next.is_none() {
                self.says(Reply::Done);
            }
            (self.order, self.asked) = (next, 0);
        }
        if self.order.is_some_and(|order| matches!(order, Order::Go { .. }))
            && lead.is_none_or(|lead| lead.at().far(player.at()) > 34.0)
        {
            self.order = None;
        }

        // Whom to shoot. Nobody, until someone has made sure of either of them, or the
        // player has begun it.
        let fights = |mind: &Mind| matches!(mind, Mind::Fight { .. });
        let begun = page.way == Way::Loud && lead.is_some_and(|lead| lead.fired < 200);
        let now = world.alarm.is_some() || begun
            || world.people.iter().any(|person| person.is_up() && (person.calling.is_some() || fights(&person.mind)) && person.at().far(player.at()) < 24.0);
        self.calm = if now { 0 } else { self.calm.saturating_add(1) };
        let hot = self.calm < 75;
        let ordered = match self.order {
            // Not whoever is wanted alive, nor one who only works there.
            Some(Order::Take { person }) if !(page.alive && person == 0) && !world.people[person as usize].kind.is_bystander() => {
                Some(person as usize)
            }
            _ => None,
        };
        let sees = |k: usize| {
            let person = &world.people[k];
            person.is_up() && person.at().far(player.at()) < 38.0 && ground.sees(player.eye(), person.chest(), &world.leaves)
        };
        let foe = if hot {
            let aimed = ordered.filter(|&k| sees(k));
            aimed.or_else(|| self.foe(world, player)).filter(|&k| {
                // The name of a quiet page is the player's, unless they say so.
                Some(k) == ordered || Self::is_fair(world, k)
            })
        } else {
            None
        };
        self.seen = if foe.is_some() && foe == self.target { self.seen + 1 } else { 0 };
        self.target = foe;
        let laden = page.loot.count > 1 && world.carries(self.seat).is_some();
        let apart = lead.map_or(0.0, |lead| lead.at().far(player.at()));
        let foe = foe.filter(|&k| {
            let far = world.people[k].at().far(player.at());
            // Nor by anyone far off once it is time to go.
            let leaves = world.done() && apart > 5.0;
            (!laden && !leaves || far < 9.0) && (apart < LEASH || far < 10.0)
        });

        let low = lead.is_some_and(|lead| lead.crouched && lead.is_up()) && !hot && apart < 8.0 && self.order.is_none();
        if player.crouched != low && player.doing.is_none() {
            return self.tap(world, Input::NONE, CROUCH);
        }
        if player.dragging.is_none() && player.doing.is_none() {
            if foe.is_none_or(|k| world.people[k].at().far(player.at()) > 12.0) && !laden
                && let Some(input) = self.answer(world, player)
            {
                return input;
            }
            if let Some(input) = self.in_need(world, player, foe) {
                return input;
            }
            if let Some(foe) = foe {
                return self.shoot(world, player, foe);
            }
        }
        if player.arms.len() > 1 && player.arm == 1 && player.arms[0].spare > 0 && hot {
            return self.tap(world, Input::NONE, SWAP);
        }
        let arm = player.held();
        if arm.clip * 2 < arm.gun().clip && arm.spare > 0 && player.reload == 0 && player.dragging.is_none() {
            return self.tap(world, Input::NONE, RELOAD);
        }
        if let Some(lead) = lead.filter(|lead| lead.down.is_some()) {
            if player.dragging.is_some() {
                // Whoever they drag is let go of first.
                return self.lets_go(player);
            }
            if let Some(input) = self.through_window(world, player, lead.at()) {
                return input;
            }
            let up = self.work(world, player, lead.at(), lead.at(), |task| matches!(task, Task::Revive { .. }));
            return if apart > 3.0 && up.up { up.holding(RUN) } else { up };
        }
        if page.way == Way::Quiet && !hot && player.drawn && player.reload == 0 && ordered.is_none() {
            return self.tap(world, Input::NONE, DRAW);
        }
        if player.dragging == Some(0) && page.alive {
            // Whoever is wanted alive goes to the car, and is seen to have got there.
            let called = self.order.is_none();
            return if called { self.lets_go(player) } else { self.walk(world, player, page.exit.center(), false) };
        }
        if player.dragging.is_some() {
            // Where they can get to with it, and by the way there is.
            if self.bin.is_none() {
                let long = |to: Vec3| {
                    let way = ground.way_up(player.at(), to, Some(&world.leaves), &[]);
                    let from = std::iter::once(player.at()).chain(way.iter().copied());
                    let there = way.last().is_some_and(|last| last.far(to) < 1.5) || player.at().far(to) < 1.0;
                    if there { from.zip(&way).map(|(a, b)| a.far(*b)).sum::<f32>() } else { 999.0 }
                };
                let near = ground.spots.bins.iter().map(|bin| (long(bin.on()), bin.on())).filter(|(long, _)| *long < CARRIES);
                self.bin = Some(near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at)| at));
                self.asked = 0;
            }
            let called = self.order.is_none();
            if self.bin == Some(None) && matches!(self.order, Some(Order::Hide { .. })) {
                // They lie where they lie.
                self.order = None;
                self.says(Reply::Nowhere);
            }
            return match self.bin.flatten().filter(|_| !called && self.asked < steps(45.0)) {
                Some(bin) => self.work(world, player, bin, bin, |task| matches!(task, Task::Hide { .. })),
                None => self.lets_go(player),
            };
        }
        self.bin = None;
        if let Some(order) = self.order {
            return self.see_to(world, player, order);
        }
        if page.way == Way::Loud
            && let Some(input) = self.chores(world, player, lead)
        {
            return input;
        }
        self.follow(world, player, lead, hot)
    }

    /// Puts down whom they drag.
    fn lets_go(&self, player: &Player) -> Input {
        if player.spent { Input::NONE } else { Input::NONE.holding(USE) }
    }

    fn see_to(&mut self, world: &World, player: &Player, order: Order) -> Input {
        let ground = world.ground();
        match order {
            Order::Go { at } => {
                if player.at().far(at) > 0.6 {
                    return self.walk(world, player, at, world.alarm.is_some());
                }
                // There they look about.
                let (swing, _) = trig::sin_cos(world.tick as f32 * 0.02);
                Self::turn(world, player, player.heading + swing * 0.02, -0.05)
            }
            Order::Take { person } => self.take(world, player, person as usize),
            Order::Hide { person } => {
                let at = world.people[person as usize].at();
                self.work(world, player, at, at, |task| task == Task::Grab { person })
            }
            Order::Pick { door } => {
                if world.page().way == Way::Loud && ground.doors[door as usize].name == post(world).dock
                    && let Some(input) = self.blow(world, player)
                {
                    return input;
                }
                let leaf = &ground.doors[door as usize];
                let middle = leaf.middle();
                // From the side they are on.
                let across = if leaf.high.x - leaf.low.x > leaf.high.y - leaf.low.y { vec2(0.0, 1.0) } else { vec2(1.0, 0.0) };
                let side = if (player.pos - middle).dot(across) < 0.0 { -1.0 } else { 1.0 };
                self.work(world, player, (middle + across * (side * 0.95)).at_height(leaf.z), middle, |task| task == Task::Pick { door })
            }
            Order::Use { trap } => {
                let at = trap.on(&ground.spots).unwrap_or(player.at());
                let stand = if trap == Trap::Fuses { at.ground() + ground.spots.fuses_out * 0.65 } else { ground.pushed(at, 0.42, &world.leaves, true) };
                let stand = stand.at_height(at.z);
                self.work(world, player, stand, at, |task| matches!(task, Task::Fuses | Task::Winch | Task::Tin | Task::Pour))
            }
            Order::Light { fire } => {
                let papers = &world.page().papers[usize::from(fire)];
                self.work(world, player, papers.foot(), papers.at, |task| task == Task::Light { fire })
            }
            Order::Safe => {
                let lies = world.cases.iter().find_map(|case| if let Case::Floor { at } = case { Some(*at) } else { None });
                if let Some(at) = lies.filter(|_| world.drill.open) {
                    return self.work(world, player, at, at, |task| task == Task::Lift);
                }
                let safe = world.safe();
                self.work(world, player, safe + vec3(0.0, 0.5, 0.0), safe, |task| matches!(task, Task::Drill | Task::Fix | Task::Take))
            }
        }
    }

    /// Whether one who comes along shoots at someone unasked: at whoever there is on a
    /// loud page, and on a quiet one at who is armed and at them already.
    pub(crate) fn is_fair(world: &World, k: usize) -> bool {
        let (page, person) = (world.page(), &world.people[k]);
        page.way == Way::Loud || person.kind.is_armed() && (matches!(person.mind, Mind::Fight { .. }) || person.calling.is_some())
    }

    /// Someone who stands and knows nothing, from behind, while no one looks.
    fn take(&mut self, world: &World, player: &Player, k: usize) -> Input {
        let ground = world.ground();
        let person = &world.people[k];
        let far = person.at().far(player.at());
        if player.doing.is_some() {
            return Input::NONE.holding(USE);
        }
        // One of two names: from where they are out of the way, once the name is alone, and
        // with the player or after them.
        if world.page().twins.is_some() && person.kind == Kind::Mark {
            let lead = world.player(1 - self.seat);
            let other = world.marks_left().find(|(other, _)| *other != k).map(|(_, other)| other);
            let begins = other.is_none_or(|_| lead.is_some_and(|lead| {
                lead.doing.is_some_and(|doing| matches!(doing.task, Task::Subdue { .. })) || lead.fired < 60
            }));
            let nears = other.is_none_or(|other| lead.is_some_and(|lead| lead.at().far(other.at()) < 4.5));
            if !is_there(world, person) || !nears {
                if player.pos.distance(WAITS[k % 2]) > 0.6 {
                    return self.walk(world, player, WAITS[k % 2], false);
                }
                self.says(Reply::Signal);
                return Input::NONE;
            }
            let behind = person.at() - (Vec2::from_angle(person.heading) * 0.95).at_height(0.0);
            if player.at().far(behind) > 0.5 {
                return self.walk(world, player, behind, false);
            }
            if !begins {
                return Self::turn(world, player, person.heading, 0.0);
            }
        }
        let watched = world.people.iter().enumerate().any(|(other, one)| {
            other != k && one.is_up() && !one.is_dazed() && one.at().far(person.at()) < if one.kind.is_armed() { 20.0 } else { 7.0 }
                && wrapped((person.pos - one.pos).angle() - one.heading).abs() < 1.3
                && shows(ground, &world.leaves, one.eye(), person.at(), 1.7)
        });
        if watched && far < 4.5 {
            self.says(Reply::Watched);
            return Self::turn(world, player, (person.pos - player.pos).angle(), -0.05);
        }
        let dart = GUNS[player.held().gun as usize].is_dart() && player.held().clip > 0 && !person.kind.is_heavy();
        if dart && !watched && person.drowsy.is_none() && self.asked > TIRES && (2.5..13.0).contains(&far) && person.kind != Kind::Mark && ground.sees(player.eye(), person.chest(), &world.leaves) {
            self.seen += 1;
            let input = self.shoot(world, player, k);
            // No step aside: they stand still for it.
            let still = Input { left: false, right: false, down: false, ..input };
            return if player.drawn { still } else { still.holding(AIM) };
        }
        if person.drowsy.is_some() {
            return Self::turn(world, player, (person.pos - player.pos).angle(), -0.05);
        }
        let behind = person.at() - (Vec2::from_angle(person.heading) * 0.9).at_height(0.0);
        let behind = ground.pushed(behind, 0.32, &world.leaves, true).at_height(person.z);
        self.work(world, player, behind, person.at(), |task| {
            matches!(task, Task::Subdue { person } | Task::Push { person } | Task::Finish { person } if person as usize == k)
        })
    }

    /// What a loud page asks and the player is not at: a jammed drill, and bags.
    fn chores(&mut self, world: &World, player: &Player, lead: Option<&Player>) -> Option<Input> {
        let page = world.page();
        let safe = world.safe();
        let out = post(world).out;
        let near = lead.is_none_or(|lead| lead.at().far(safe) < 16.0) && player.at().far(safe) < 20.0;
        // A charge on the safe's door saves the drill some of its work.
        let set = world.things.iter().any(|thing| thing.gear == Gear::Charge && usize::from(thing.by) == self.seat);
        if (set || world.drill.on && near)
            && let Some(input) = self.blow(world, player)
        {
            if set {
                self.says(Reply::Clear);
            }
            return Some(input);
        }
        if world.drill.jammed && !lead.is_some_and(|lead| lead.doing.is_some()) && near {
            return Some(self.work(world, player, safe + vec3(0.0, 0.5, 0.0), safe, |task| task == Task::Fix));
        }
        // A box of papers near them, unless the player has a hand on it.
        let theirs = lead.and_then(|lead| lead.doing).map(|doing| doing.task);
        let unlit = world.papers().filter(|(k, papers, fire)| {
            !fire.lit && !fire.is_ash() && theirs != Some(Task::Light { fire: *k as u8 }) && papers.foot().far(player.at()) < 11.0
                && lead.is_none_or(|lead| lead.at().far(papers.foot()) < 14.0)
        });
        // Nor the first of them while no one knows: its smoke would tell them.
        let known = world.alarm.is_some() || world.fires.iter().any(|fire| fire.lit || fire.burnt > 0);
        let near_box = unlit.min_by(|a, b| a.1.by.distance(player.pos).total_cmp(&b.1.by.distance(player.pos)));
        if let Some((k, papers, _)) = near_box.filter(|_| known && !world.done()) {
            return Some(self.work(world, player, papers.foot(), papers.at, |task| task == Task::Light { fire: k as u8 }));
        }
        if world.done() && lead.is_none_or(|lead| world.is_out(lead)) {
            let out = out.at_height(page.exit_up);
            if world.is_out(player) && player.at().far(out) < 1.5 {
                return None;
            }
            return Some(self.walk(world, player, out, true));
        }
        if page.loot.count > 1 && world.drill.open {
            if world.carries(self.seat).is_some() {
                return Some(self.walk(world, player, out, true));
            }
            let lies = world.cases.iter().find_map(|case| if let Case::Floor { at } = case { Some(*at) } else { None });
            if let Some(at) = lies {
                return Some(self.work(world, player, at, at, |task| task == Task::Lift));
            }
            if world.cases.contains(&Case::InSafe) {
                return Some(self.work(world, player, safe + vec3(0.5, 0.55, 0.0), safe, |task| task == Task::Take));
            }
        }
        // The only case there is, where the player has gone without it.
        if world.drill.open && world.carries(1 - self.seat).is_none() && world.carries(self.seat).is_none()
            && lead.is_none_or(|lead| lead.at().far(safe) > 9.0)
        {
            return Some(self.see_to(world, player, Order::Safe));
        }
        None
    }

    /// Through a window that is open, where that saves a long way round to `to` or is
    /// the only way there.
    fn through_window(&mut self, world: &World, player: &Player, to: impl Stand) -> Option<Input> {
        let to = to.feet();
        let ground = world.ground();
        let quiet = world.page().way == Way::Quiet && world.alarm.is_none() && self.calm >= 75 && !player.wanted;
        if world.tick.is_multiple_of(40) {
            let long = |from: Vec3, to: Vec3| {
                let way = ground.way_up(from, to, Some(&world.leaves), &[]);
                // Only as near as stairs go is not there.
                if way.last().map_or(from.far(to) > 1.0, |last| last.far(to) > 1.5) {
                    return 999.0;
                }
                std::iter::once(from).chain(way.iter().copied()).zip(&way).map(|(a, b)| a.far(*b)).sum::<f32>()
            };
            let open = (0..ground.panes.len()).filter(|&k| world.panes[k] != Pane::Shut);
            let ways = open.filter_map(|k| {
                let (from, out) = ground.sides(k, player.at())?;
                Some((long(player.at(), from) + SILL_COSTS + long(out, to), k as u8))
            });
            let best = ways.min_by(|a, b| a.0.total_cmp(&b.0));
            let round = long(player.at(), to);
            // Where no one is to know, only if there is no door to go by.
            self.sill = best.filter(|(costs, _)| *costs < round && (!quiet || round > 900.0)).map(|(_, k)| k);
        }
        let pane = self.sill?;
        let (from, out) = ground.sides(usize::from(pane), player.at())?;
        let watched = quiet && player.at().far(from) < 1.5 && world.people.iter().any(|person| {
            person.is_up() && person.at().far(from) < if person.kind.is_armed() { 22.0 } else { 9.0 }
                && wrapped((from.ground() - person.pos).angle() - person.heading).abs() < 1.4
                && [from, out].iter().any(|&at| shows(ground, &world.leaves, person.eye(), at, 1.7))
        });
        if watched {
            self.says(Reply::Watched);
            return Some(Self::turn(world, player, (out - from).ground().angle(), -0.05));
        }
        Some(self.work(world, player, from, out, |task| task == Task::Climb { pane }))
    }

    /// Whether someone would see them on what they have to climb to get to `to`, once they
    /// stand before it.
    fn is_seen_climbing(&self, world: &World, player: &Player, to: Vec3) -> bool {
        let ground = world.ground();
        let Some((line, up)) = ground.next_line(player.at(), to, !world.is_laden(self.seat)) else {
            return false;
        };
        let line = &ground.lines[usize::from(line)];
        let Some(by) = (if up { line.foot } else { line.head }) else {
            return false;
        };
        let middle = (line.from + line.to) * 0.5 + line.out.at_height(0.0) * 0.4;
        player.at().far(by) < 1.5 && world.people.iter().any(|person| {
            person.is_up() && person.kind.is_armed() && person.at().far(by) < 20.0
                && wrapped((by.ground() - person.pos).angle() - person.heading).abs() < 1.2
                && [by + vec3(0.0, 0.0, 1.2), middle].iter().any(|&at| ground.sees(person.eye(), at, &world.leaves))
        })
    }

    /// Beside the player and a little behind, but not where that alone would give them
    /// away.
    fn follow(&mut self, world: &World, player: &Player, lead: Option<&Player>, hot: bool) -> Input {
        let ground = world.ground();
        let page = world.page();
        let Some(lead) = lead else {
            // Alone after all: out, if it is done, and else to wait for the end.
            return self.walk(world, player, page.exit.center(), true);
        };
        let far = lead.at().far(player.at());
        let quiet = page.way == Way::Quiet && !hot && !player.wanted;
        if quiet && player.trespasses(page, ground.room(lead.at())) && !player.trespasses(page, ground.room(player.at())) {
            if far < 14.0 {
                self.says(Reply::Waits);
            }
            return Input::NONE;
        }
        let there = world.is_out(lead) && world.done();
        let to = if there {
            page.exit.center().at_height(page.exit_up)
        } else {
            // Behind the player's shoulder, and where a wall is there, round them from it:
            // on their side of every wall, and nowhere a guest may not be if they are not.
            let shut = |at: Vec3| player.trespasses(page, ground.room(at));
            let round = [0.0f32, 1.1, 0.5, 1.7, -0.6, 2.4, -1.4, 3.2].map(|by| lead.at() + (Vec2::from_angle(lead.heading + 2.57 + by) * 2.0).at_height(0.0));
            let round = round.into_iter().filter(|&at| ground.fits(at, 0.4) && (ground.floor(at) - at.z).abs() < 0.3);
            let mut round = round.filter(|&at| ground.walks(lead.at(), at) && ground.reaches(lead.at(), at, &world.leaves) && (!shut(at) || shut(lead.at())));
            round.next().unwrap_or(lead.at())
        };
        let settled = if there { world.is_out(player) } else { far < NEAR && ground.sees(player.eye(), lead.eye(), &world.leaves) };
        if settled {
            // They look the player's way, and in a fight the other way.
            let faces = if hot { lead.heading + 2.4 } else { lead.heading };
            let off = wrapped(faces - player.heading);
            return if off.abs() > 0.5 { Self::turn(world, player, player.heading + off * 0.08, -0.05) } else { Input::NONE };
        }
        // Where the place beside the player cannot be stood on, to the player.
        let to = if to.far(lead.at()) > 3.0 && !there { lead.at() } else { to };
        if lead.is_climbing() || !lead.is_standing() {
            // Where the player goes on the wall is seen once they are there.
            return Self::turn(world, player, (lead.pos - player.pos).angle(), 0.3);
        }
        if quiet && self.is_seen_climbing(world, player, to) {
            self.says(Reply::Watched);
            return Input::NONE;
        }
        if let Some(input) = self.through_window(world, player, to) {
            return input;
        }
        self.walk(world, player, to, hot || far > HURRIES || lead.vel.length() > 3.0)
    }
}

impl World {
    /// What the one who comes along says just now.
    pub fn mate_says(&self) -> Option<&'static str> {
        if self.phase != Phase::On {
            return None;
        }
        self.mate.as_ref()?.said.filter(|(_, left)| *left > 20).map(|(said, _)| said.words())
    }
}
