//! The two of code at the opera house, on its quiet pages: by the smoking room's door to
//! the manager's office, by the winch over the stage, by the rail of the balcony, and by
//! night up the scaffold and in at a window.

use engine::prelude::*;

use super::{Bot, Style, hands, shows};
use crate::opera::{FIRST, RAIL, WEIGHT, WINCH};
use crate::people::{Person, wrapped};
use crate::place::{Room, Stand};
use crate::player::{Player, Task};
use crate::traps::Lamp;
use crate::windows::Pane;
use crate::World;

/// In the smoking room, where any guest may sit, by the door at the manager's back.
const SMOKES: Vec3 = vec3(19.4, 35.4, FIRST);
/// At the bar, for the one who only keeps an eye open.
const BAR: Vec3 = vec3(28.4, 41.4, FIRST);
/// Inside, a step from the doors to the balcony.
const DOORS: Vec3 = vec3(38.4, 46.4, FIRST);
/// On the gallery at the winch.
const CRANKS: Vec3 = vec3(24.6, 11.2, FIRST);
/// On the scaffold's first deck, by the dressing room's window, and out of its light.
const SILL: Vec3 = vec3(70.6, 28.6, FIRST);
const WAITS: Vec3 = vec3(71.2, 31.6, FIRST);

impl Bot {
    pub(super) fn at_the_opera(&mut self, world: &World, player: &Player) -> Input {
        if let Some(input) = self.puts_away(world, player) {
            return input;
        }
        if world.page().shut { self.by_the_window(world, player) } else { self.before_the_curtain(world, player) }
    }

    /// Whoever lies in the room with them goes into what there is to hide one in.
    fn puts_away(&mut self, world: &World, player: &Player) -> Option<Input> {
        let bins = world.ground().spots.bins.iter().map(|bin| bin.on());
        let bin = bins.min_by(|a, b| a.far(player.at()).total_cmp(&b.far(player.at())))?;
        if player.dragging.is_some() {
            return Some(self.work(world, player, bin, bin, |task| matches!(task, Task::Hide { .. })));
        }
        let mark = &world.people[0];
        let lies = mark.is_down() && !mark.hidden && !mark.found && !mark.mishap && mark.dragged.is_none() && world.alarm.is_none();
        (lies && mark.at().far(player.at()) < 6.0 && matches!(world.ground().room(player.at()), Room::Manager | Room::Dressing))
            .then(|| self.work(world, player, mark.at(), mark.at(), |task| matches!(task, Task::Grab { .. })))
    }

    /// Whether a guard near `spot` would see one there.
    fn is_seen_at(world: &World, spot: Vec3, far: f32) -> bool {
        world.people.iter().any(|person| {
            person.is_up() && person.kind.is_armed() && person.at().far(spot) < far
                && wrapped((spot.ground() - person.pos).angle() - person.heading).abs() < 1.3
                && shows(world.ground(), &world.leaves, person.eye(), spot, 1.6)
        })
    }

    fn before_the_curtain(&mut self, world: &World, player: &Player) -> Input {
        let ground = world.ground();
        let here = ground.room(player.at());
        let exit = world.page().exit.center();
        let Some(mark) = Self::mark(world) else {
            // Back as they came, not past whoever minds him.
            let by = match here {
                Room::Manager => SMOKES,
                Room::Gallery | Room::WestStair => return self.walk(world, player, vec3(20.2, 32.0, FIRST), false),
                _ => return self.walk(world, player, exit, world.alarm.is_some()),
            };
            return self.walk(world, player, by, false);
        };
        if self.seat == 0 && hands(world) == 2 {
            return if player.at().far(BAR) > 0.5 { self.walk(world, player, BAR, false) } else { Self::turn(world, player, 0.4, 0.0) };
        }
        let still = mark.way.is_empty() && mark.wait > 60;
        match self.style {
            Style::Poison => {
                if mark.at().far(RAIL.at_height(FIRST)) < 0.8 && mark.way.is_empty() || player.doing.is_some() {
                    return self.gets(world, player, mark, |task| matches!(task, Task::Push { .. }));
                }
                self.keeps(world, player, DOORS, RAIL)
            }
            Style::Lamp => {
                if world.traps.lamp != Lamp::Up {
                    return self.walk(world, player, exit, false);
                }
                let there = matches!(here, Room::Manager | Room::WestStair | Room::Gallery);
                // Once he is up from his chair he has the box and then the stage before him.
                let goes = matches!(mark.stop, 0 | 4) && ground.room(mark.at()) != Room::Manager;
                let clear = goes && ![vec3(23.4, 24.4, FIRST), vec3(24.6, 16.0, FIRST)].iter().any(|&at| Self::is_seen_at(world, at, 20.0));
                if !there && !clear {
                    return self.keeps(world, player, SMOKES, vec2(20.2, 31.0));
                }
                if player.at().far(CRANKS) > 0.45 {
                    return self.walk(world, player, CRANKS, false);
                }
                if world.is_under_lamp(mark.at()) && still || player.doing.is_some() {
                    return self.work(world, player, CRANKS, WINCH, |task| task == Task::Winch);
                }
                Self::turn(world, player, (WEIGHT - player.pos).angle(), -0.2)
            }
            _ => {
                let alone = ground.room(mark.at()) == Room::Manager && mark.way.is_empty();
                if alone && still || here == Room::Manager {
                    return self.gets(world, player, mark, |task| matches!(task, Task::Subdue { .. }));
                }
                self.keeps(world, player, SMOKES, vec2(20.2, 31.0))
            }
        }
    }

    /// Stands at `at` and looks to `face`.
    fn keeps(&mut self, world: &World, player: &Player, at: Vec3, face: Vec2) -> Input {
        if player.at().far(at) > 0.5 { self.walk(world, player, at, false) } else { Self::turn(world, player, (face - player.pos).angle(), 0.0) }
    }

    /// Goes behind the name, for `task`.
    fn gets(&mut self, world: &World, player: &Player, mark: &Person, task: impl Fn(Task) -> bool) -> Input {
        let behind = mark.at() - (Vec2::from_angle(mark.heading) * 0.9).at_height(0.0);
        self.work(world, player, behind, mark.at(), task)
    }

    /// Up the scaffold in the court, in at the dressing room's window once she sits there,
    /// and down again. The other keeps an eye on the gate.
    fn by_the_window(&mut self, world: &World, player: &Player) -> Input {
        let ground = world.ground();
        let inside = ground.room(player.at()) == Room::Dressing;
        let pane = ground.panes.iter().position(|(low, _)| low.x > 69.5 && low.y > 27.0 && low.y < 28.0 && low.z > FIRST).unwrap_or(0);
        let done = Self::mark(world).is_none();
        if self.seat == 0 && hands(world) == 2 {
            let gate = vec2(66.0, 58.0);
            return self.walk(world, player, if done { world.page().exit.center() } else { gate }, false);
        }
        if done && !inside {
            return self.walk(world, player, world.page().exit.center(), world.alarm.is_some());
        }
        let through = |task: Task| matches!(task, Task::Climb { .. } | Task::Force { .. });
        if done {
            return self.work(world, player, vec3(69.4, 28.6, FIRST), vec2(70.0, 28.6), through);
        }
        let mark = &world.people[0];
        let sits = ground.room(mark.at()) == Room::Dressing && mark.way.is_empty() && mark.wait > 60;
        if inside {
            return self.gets(world, player, mark, |task| matches!(task, Task::Subdue { .. }));
        }
        let forced = world.panes[pane] != Pane::Shut;
        if player.z < 1.0 && player.pos.x < 70.0 || player.at().far(SILL) > 6.0 || (forced && !sits) {
            return self.keeps(world, player, if player.z > 2.0 { WAITS } else { SILL }, vec2(70.0, 31.0));
        }
        if !forced && ground.room(mark.at()) == Room::Dressing {
            return self.keeps(world, player, WAITS, vec2(70.0, 31.0));
        }
        self.work(world, player, SILL, vec2(70.0, 28.6), through)
    }
}
