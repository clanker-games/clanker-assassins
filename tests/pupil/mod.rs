//! A hand that does what each step of the training rooms asks, and no more than that.

use assassins::bot::{Bot, Style};
use assassins::gear::Gear;
use assassins::people::steps;
use assassins::player::{Player, Task};
use assassins::{AIM, CROUCH, Case, FIRE, GEAR, PLAN, POINT, RELOAD, RUN, SWAP, USE, World};
use engine::prelude::*;

pub struct Pupil {
    pub seat: usize,
    bot: Bot,
    /// The step they were at, and for how many steps they have been.
    step: &'static str,
    since: u32,
}

/// Where a pupil looks, off a point, by heading and tilt.
fn off(world: &World, player: &Player, at: Vec3) -> (f32, f32) {
    let (eye, looks) = player.camera(world.ground(), &world.leaves);
    let to = at - eye;
    let up = |way: Vec3| trig::atan2(way.z, way.ground().length());
    (assassins::people::wrapped(to.ground().angle() - looks.ground().angle()), up(to) - up(looks))
}

impl Pupil {
    pub fn new(seat: usize) -> Pupil {
        Pupil { seat, bot: Bot::new(seat, Style::Asked), step: "", since: 0 }
    }

    fn look(world: &World, player: &Player, at: Vec3) -> Input {
        let (heading, tilt) = off(world, player, at);
        Bot::turn(world, player, player.heading + heading, player.tilt + tilt)
    }

    fn fires_at(&self, world: &World, player: &Player, at: Vec3) -> Input {
        let input = Self::look(world, player, at).holding(AIM);
        let (heading, tilt) = off(world, player, at);
        if heading.abs() + tilt.abs() < 0.012 && player.aim > 0.9 { self.bot.tap(world, input, FIRE) } else { input }
    }

    fn board(&self, world: &World, player: &Player, up: f32) -> Input {
        let run = world.training.as_ref().expect("a room is open");
        let stands = run.course().boards.iter().zip(&run.boards).find(|(_, lies)| **lies == 0);
        stands.map_or(Input::NONE, |((at, _), _)| self.fires_at(world, player, at.at_height(up)))
    }

    /// Walks, crouched or not.
    fn go(&mut self, world: &World, player: &Player, to: Vec2, low: bool) -> Input {
        if player.crouched != low {
            return self.bot.tap(world, Input::NONE, CROUCH);
        }
        self.bot.walk(world, player, to, false)
    }

    /// Goes behind the person `k` and holds `use` for `task`.
    fn behind(&mut self, world: &World, player: &Player, k: usize, task: impl Fn(Task) -> bool) -> Input {
        let Some(person) = world.people.get(k) else {
            return Input::NONE;
        };
        let back = person.at() - (Vec2::from_angle(person.heading) * 0.8).at_height(0.0);
        self.bot.work(world, player, back, person.pos, task)
    }

    fn beside(&mut self, world: &World, player: &Player, at: Vec2, task: impl Fn(Task) -> bool) -> Input {
        let stand = at + (player.pos - at).normalized() * 0.8;
        self.bot.work(world, player, stand, at, task)
    }

    /// Goes round to where a shield does not reach, and shoots.
    fn flanks(&mut self, world: &World, player: &Player, to: Vec2) -> Input {
        let near = player.pos.distance(to) < 0.6;
        let shielded = world.people.iter().any(|person| person.shielded(player.pos));
        if near || !shielded { self.fights(world, player) } else { self.bot.walk(world, player, to, true) }
    }

    /// Shoots whoever is up, or goes to where they see one.
    fn fights(&mut self, world: &World, player: &Player) -> Input {
        let Some(foe) = world.people.iter().find(|person| person.is_up()) else {
            return Input::NONE;
        };
        // Under a shield, where the feet are.
        let at = foe.pos.at_height(if foe.shielded(player.pos) { 0.16 } else { foe.tall() - 0.5 });
        let eye = player.pos.at_height(player.tall() - 0.15);
        if !world.ground().sees(eye, foe.pos.at_height(foe.tall() - 0.45), &world.leaves) {
            return self.bot.walk(world, player, foe.pos, false);
        }
        let input = Self::look(world, player, at).holding(AIM);
        let (heading, tilt) = off(world, player, at);
        let ready = heading.abs() + tilt.abs() < 0.03 && player.aim > 0.8;
        if ready { if player.held().gun().auto { input.holding(FIRE) } else { self.bot.tap(world, input, FIRE) } } else { input }
    }

    /// What they hold in the step after `world`.
    pub fn input(&mut self, world: &World) -> Input {
        let Some(player) = world.player(self.seat) else {
            return Input { a: !world.prev_inputs[self.seat].a, ..Input::NONE };
        };
        let Some(run) = world.training.as_ref().filter(|run| run.laid && run.passed.is_none() && run.again.is_none()) else {
            return Input::NONE;
        };
        let step = run.told().0.name;
        if step != self.step {
            (self.step, self.since) = (step, 0);
        }
        self.since += 1;
        if !player.is_up() {
            return if player.fights_on() { self.board(world, player, 1.0) } else { Input::NONE };
        }
        self.acts(world, player)
    }

    fn acts(&mut self, world: &World, player: &Player) -> Input {
        let first = world.people.first();
        let slot = |gear: Gear| player.belt.iter().position(|pouch| pouch.gear == gear);
        let carries = world.carries(self.seat).is_some();
        match self.step {
            "first_steps_walked" => self.go(world, player, vec2(7.0, 16.6), false),
            "first_steps_ran" => self.bot.walk(world, player, vec2(3.0, 11.4), true).holding(RUN),
            "first_steps_crouched" if player.crouched => Input::NONE,
            "first_steps_crouched" => self.bot.tap(world, Input::NONE, CROUCH),
            "first_steps_through" => self.go(world, player, vec2(7.0, 6.6), false),
            "first_steps_read" => Input::NONE.holding(PLAN),
            "range_fired" | "range_tried" => self.board(world, player, 1.05),
            "range_heads_hit" => self.board(world, player, 1.62),
            "range_reloaded" => self.bot.tap(world, Input::NONE, RELOAD),
            "range_swapped" if !player.held().gun().is_long() => self.bot.tap(world, Input::NONE, SWAP),
            "range_swapped" => self.board(world, player, 1.05),
            "range_took" => {
                let at = world.drops[0].at.ground();
                self.beside(world, player, at, |task| matches!(task, Task::Arm { .. }))
            }
            "locks_picked" => self.bot.work(world, player, vec2(6.0, 25.9), vec2(6.0, 25.0), |task| matches!(task, Task::Pick { .. })),
            "locks_quick" => self.bot.work(world, player, vec2(6.0, 19.9), vec2(6.0, 19.0), |task| matches!(task, Task::Pick { .. })),
            "locks_forced" => self.bot.work(world, player, vec2(6.0, 13.6), vec2(6.0, 13.0), |task| matches!(task, Task::Force { .. })),
            "locks_climbed" => self.bot.work(world, player, vec2(6.0, 13.6), vec2(6.0, 13.0), |task| matches!(task, Task::Climb { .. })),
            "locks_broken" => self.bot.use_gear(world, player, 0, Some(vec3(6.0, 4.0, 0.0))),
            "locks_out" => self.bot.work(world, player, vec2(6.0, 6.6), vec2(6.0, 6.0), |task| matches!(task, Task::Climb { .. })),
            "sight_seen" => self.go(world, player, vec2(7.0, 25.4), false),
            "sight_hid" => self.go(world, player, vec2(7.0, 33.0), false),
            "sight_past" => {
                // From one heap of crates to the next while he looks north.
                let guard = first.expect("he is there");
                let away = trig::sin_cos(guard.heading).0 < -0.5;
                let holds = [21.4, 15.8, 10.6];
                let near = holds.iter().any(|y| (player.pos.y - y).abs() < 0.6);
                let next = holds.into_iter().find(|y| player.pos.y - y > 0.6).unwrap_or(4.0);
                if near && !away { Input::NONE } else { self.go(world, player, vec2(2.9, next), true) }
            }
            "sight_showed" => Input::NONE,
            "hands_slept" => self.behind(world, player, 0, |task| matches!(task, Task::Subdue { .. })),
            "hands_dragged" | "alive_held" => {
                let at = first.expect("one lies there").pos;
                self.beside(world, player, at, |task| matches!(task, Task::Grab { .. }))
            }
            "hands_hidden" => self.bot.work(world, player, vec2(11.3, 14.0), vec2(12.4, 14.0), |task| matches!(task, Task::Hide { .. })),
            "rock_thrown" => self.bot.use_gear(world, player, 0, Some(vec3(1.6, 17.4, 0.0))),
            "rock_past" => {
                let gone = first.is_some_and(|guard| guard.pos.distance(vec2(7.0, 12.0)) > 3.5);
                if gone || player.pos.y < 18.0 { self.go(world, player, vec2(7.0, 5.0), false) } else { Input::NONE }
            }
            "rock_filled" => self.go(world, player, vec2(3.0, 23.0), false),
            "rock_hit" => {
                let guard = first.expect("he is there");
                if guard.stoned > 0 {
                    self.beside(world, player, guard.pos, |task| matches!(task, Task::Subdue { .. }))
                } else {
                    // From low upwards until the line meets his head.
                    let input = Bot::turn(world, player, (guard.pos - player.throws_from().ground()).angle(), -0.4 + (self.since % 240) as f32 * 0.003);
                    let meets = player.wind > 8 && world.rock_meets(self.seat).is_some_and(|(_, head)| head);
                    if meets || player.belt[0].left == 0 { Input::NONE } else { input.holding(GEAR) }
                }
            }
            "gear_picked" => Input { a: !world.prev_inputs[self.seat].a, ..Input::NONE },
            "gear_answered" => self.throws_once(world, player, 1, vec2(14.0, 20.0)),
            "gear_smoked" => {
                if world.clouds.is_empty() && player.belt[1].left == 2 {
                    self.throws_once(world, player, 1, vec2(5.4, 14.0))
                } else if world.clouds.is_empty() {
                    Input::NONE
                } else {
                    self.go(world, player, vec2(2.7, 5.0), false)
                }
            }
            "gear_flashed" => {
                if player.belt[1].left == Gear::Flash.facts().count {
                    self.throws_once(world, player, 1, vec2(8.0, 17.0))
                } else {
                    Bot::turn(world, player, std::f32::consts::FRAC_PI_2, 0.0)
                }
            }
            "gear_jammed" => self.bot.use_gear(world, player, 1, None),
            "gear_darted" => {
                let guard = first.expect("he is there");
                if guard.drowsy.is_some() { Input::NONE } else { self.fires_at(world, player, guard.pos.at_height(1.2)) }
            }
            // There is one suit of clothes, and it is the first one's.
            "clothes_worn" | "clothes_staff_worn" | "clothes_past" | "clothes_staff_past" if self.seat == 1 => Input::NONE,
            "clothes_worn" | "clothes_staff_worn" => {
                let at = first.expect("one lies there").pos;
                let input = self.beside(world, player, at, |task| matches!(task, Task::Grab { .. }));
                if input.held(USE) { Input::NONE.holding(SWAP) } else { input }
            }
            "clothes_past" | "clothes_staff_past" => self.go(world, player, vec2(3.4, 4.0), false),
            "eyes_broken" => {
                let at = world.ground().spots.cameras[0].at;
                self.fires_at(world, player, at)
            }
            "eyes_out" => self.bot.work(world, player, vec2(16.8, 24.0), vec2(17.6, 24.0), |task| matches!(task, Task::Fuses)),
            "eyes_past" => self.go(world, player, vec2(3.0, 9.0), false),
            "luck_tin" => self.bot.work(world, player, vec2(13.2, 22.7), vec2(13.2, 22.0), |task| matches!(task, Task::Tin)),
            "luck_poured" => self.bot.work(world, player, vec2(3.7, 15.4), vec2(2.7, 15.4), |task| matches!(task, Task::Pour)),
            "luck_drunk" => self.go(world, player, vec2(8.0, 26.0), false),
            "luck_fell" => self.bot.work(world, player, vec2(3.0, 24.2), vec2(3.0, 23.2), |task| matches!(task, Task::Winch)),
            "luck_pushed" => self.behind(world, player, 0, |task| matches!(task, Task::Push { .. })),
            "guns_covered" => {
                let input = Self::look(world, player, vec3(7.0, 8.4, 1.05));
                if world.is_drowned() { self.fires_at(world, player, vec3(7.0, 8.4, 1.05)) } else { input }
            }
            "twins_done" => {
                let (k, _) = if self.seat == 0 { world.marks_left().next() } else { world.marks_left().last() }.expect("one is left");
                self.behind(world, player, k, |task| matches!(task, Task::Subdue { .. }))
            }
            "alive_slept" => self.behind(world, player, 0, |task| matches!(task, Task::Subdue { .. })),
            "alive_brought" => self.bot.walk(world, player, vec2(4.0, 21.5), false),
            "hands_shoved" | "alive_caught" => {
                let at = first.expect("there is someone").pos;
                let near = world.task(self.seat).is_some_and(|task| matches!(task, Task::Subdue { .. } | Task::Shove { .. })) || player.doing.is_some();
                if near && player.spent { Input::NONE } else if near { Input::NONE.holding(USE) } else { self.bot.walk(world, player, at, true) }
            }
            "loud_set" => {
                if player.pos.distance(vec2(8.0, 18.8)) > 0.4 { self.go(world, player, vec2(8.0, 18.8), false) } else if self.faces(player, vec2(8.0, 18.0)) { self.bot.tap(world, Input::NONE, GEAR) } else { Bot::turn(world, player, -std::f32::consts::FRAC_PI_2, 0.0) }
            }
            "loud_blown" => {
                if player.pos.y < 25.0 { self.go(world, player, vec2(8.0, 26.0), false) } else { self.bot.tap(world, Input::NONE, GEAR) }
            }
            "loud_mended" => self.bot.use_gear(world, player, slot(Gear::Medkit).expect("they have one"), None),
            "loud_bag" => self.bot.use_gear(world, player, slot(Gear::Rounds).expect("they have one"), None),
            "loud_filled" => {
                let at = world.things[0].at.ground();
                self.beside(world, player, at, |task| matches!(task, Task::Fill { .. }))
            }
            "drill_on" | "drill_freed" => self.bot.work(world, player, vec2(9.0, 7.6), vec2(9.0, 6.6), |task| matches!(task, Task::Drill | Task::Fix)),
            "drill_jams" => Input::NONE,
            "drill_blown" => {
                let set = world.things.iter().any(|thing| thing.gear == Gear::Charge);
                match (set, player.pos.y) {
                    (false, y) if y > 7.9 => self.go(world, player, vec2(9.0, 7.6), false),
                    (false, _) if !self.faces(player, vec2(9.0, 6.0)) => Bot::turn(world, player, -std::f32::consts::FRAC_PI_2, 0.0),
                    (true, y) if y < 14.0 => self.go(world, player, vec2(9.0, 15.0), false),
                    _ => self.bot.tap(world, Input::NONE, GEAR),
                }
            }
            "drill_kept" | "fire_ash" if world.people.iter().any(|person| person.is_up()) => self.fights(world, player),
            "drill_kept" | "fire_ash" | "drill_through" => Input::NONE,
            "drill_took" => self.bot.work(world, player, vec2(9.0, 7.6), vec2(9.0, 6.6), |task| matches!(task, Task::Take)),
            "drill_away" => self.go(world, player, vec2(9.0, 24.5), false),
            "fire_lit" => self.bot.work(world, player, vec2(9.0, 9.1), vec2(9.0, 8.0), |task| matches!(task, Task::Light { .. })),
            "fire_bags_out" if carries => self.go(world, player, vec2(9.0, 24.5), false),
            "fire_bag" | "fire_bags_out" => {
                let lies = world.cases.iter().find_map(|case| if let Case::Floor { at } = case { Some(at.ground()) } else { None });
                lies.map_or(Input::NONE, |at| self.beside(world, player, at, |task| matches!(task, Task::Lift)))
            }
            "comers_shield_down" => self.flanks(world, player, if self.seat == 0 { vec2(5.0, 13.0) } else { vec2(19.0, 13.0) }),
            "comers_plates_down" => self.fights(world, player),
            "comers_looked_away" => {
                let flash = world.things.iter().find(|thing| thing.is_theirs());
                flash.map_or(Input::NONE, |flash| Bot::turn(world, player, (player.pos - flash.at.ground()).angle(), 0.0))
            }
            "comers_line_lost" => self.bot.walk(world, player, vec2(21.0, 11.4), true),
            "down_friend_up" | "down_medkit_up" => {
                let friend = world.player(1 - self.seat).expect("a friend").pos;
                self.beside(world, player, friend, |task| matches!(task, Task::Revive { .. }))
            }
            "down_you_up" => {
                let friend = world.player(1 - self.seat).expect("a friend");
                if friend.down.is_none() { Input::NONE } else { self.beside(world, player, friend.pos, |task| matches!(task, Task::Revive { .. })) }
            }
            "point_shown" => {
                let at = first.expect("he is there").pos.at_height(1.2);
                self.points_at(world, player, at)
            }
            "point_seen_to" => {
                // With a friend it is theirs to do, and with Sable hers.
                if self.seat == 1 { self.behind(world, player, 0, |task| matches!(task, Task::Subdue { .. })) } else { Input::NONE }
            }
            "point_went" => self.points_at(world, player, vec3(4.0, 20.0, 0.0)),
            "point_called" => {
                let friend = world.player(1 - self.seat).expect("a friend");
                self.points_at(world, player, friend.pos.at_height(1.1))
            }
            "climb_vaulted" => self.bot.work(world, player, vec2(10.0, 36.7), vec2(10.0, 30.0), |task| task == Task::Vault),
            "climb_mounted" => self.bot.work(world, player, vec2(10.0, 32.5), vec2(10.0, 30.0), |task| task == Task::Mount),
            "climb_laddered" => self.bot.walk(world, player, vec3(4.0, 20.0, 4.0), false),
            "climb_past" if player.grip.is_some() => {
                // Along the edge until the wire is behind, looking at the wall.
                let input = Bot::turn(world, player, std::f32::consts::FRAC_PI_2, 0.0);
                if player.pos.x < 11.0 { Input { left: true, ..input } } else { self.bot.tap(world, input, USE).holding(USE) }
            }
            "climb_past" => self.bot.work(world, player, vec3(9.0, 14.4, 4.0), vec2(9.0, 10.0), |task| matches!(task, Task::Grasp { .. })),
            "climb_dropped" if player.grip.is_some() => self.bot.tap(world, Input::NONE, CROUCH),
            "climb_dropped" => self.bot.work(world, player, vec3(13.0, 14.4, 4.0), vec2(13.0, 10.0), |task| matches!(task, Task::Grasp { .. })),
            "climb_slid" if player.grip.is_some() => Input::NONE,
            "climb_slid" => self.bot.work(world, player, vec3(17.5, 14.9, 4.0), vec2(17.5, 10.0), |task| matches!(task, Task::Grasp { .. })),
            "climb_landed" => self.bot.work(world, player, vec3(4.6, 14.2, 4.0), vec2(4.6, 12.0), |task| matches!(task, Task::Leap { .. })),
            "climb_pulled" => self.behind(world, player, 0, |task| matches!(task, Task::Push { .. })),
            step => panic!("no one knows how to do {step}"),
        }
    }

    fn faces(&self, player: &Player, at: Vec2) -> bool {
        assassins::people::wrapped((at - player.pos).angle() - player.heading).abs() < 0.1
    }

    fn points_at(&self, world: &World, player: &Player, at: Vec3) -> Input {
        let (heading, tilt) = off(world, player, at);
        let input = Self::look(world, player, at);
        if heading.abs() + tilt.abs() < 0.015 { self.bot.tap(world, input, POINT) } else { input }
    }

    /// Throws what is at `k`, and waits to see what comes of it.
    fn throws_once(&mut self, world: &World, player: &Player, k: usize, at: Vec2) -> Input {
        let gear = player.belt[k].gear;
        if player.belt[k].left < gear.facts().count && self.since % steps(15.0) > steps(2.0) {
            return Input::NONE;
        }
        self.bot.use_gear(world, player, k, Some(at.at_height(0.0)))
    }
}
