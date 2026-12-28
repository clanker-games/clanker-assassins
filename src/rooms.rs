//! The twenty training rooms, in the order the book lists them: what is asked in each,
//! who is there and what stands where. `training` has how one goes. Every length is in
//! meters, a room's south wall is where one begins, and what is taught is what the pages
//! do: nothing here is another rule.

use std::f32::consts::{FRAC_PI_2, PI};

use engine::prelude::*;

use crate::cameras::Mount;
use crate::climbs::Grasp;
use crate::fires::Papers;
use crate::gear::{Arm, Armor, Gear, Kit, LONG_RIFLE, PISTOL, Pouch, REVOLVER, RIFLE};
use crate::kept::Feat;
use crate::look::Outfit;
use crate::minds::TURNS;
use crate::pages::{DRILL, JAMS, Loot, Page, Sky, Way};
use crate::people::{Kind, Mind, Person, Role, Stop, steps, stop, stop_up};
use crate::place::{Building, Gap, Ground, High, Mood, Room, Spot, Spots, Stage, Stuff};
use crate::plan;
use crate::player::{BLEED, Player, RUN};
use crate::nests::Marksman;
use crate::things::{Drop, THEIRS, Thing};
use crate::training::{COUNT, Course, Scene, seen, surest, there};
use crate::windows::Pane;
use crate::{Case, World, within};

type Step = LessonStep<World>;

const NORTH: f32 = -FRAC_PI_2;
const SOUTH: f32 = FRAC_PI_2;
const WEST: f32 = PI;
/// Longer than anyone stays.
const ALWAYS: f32 = 36_000.0;
/// Where what a room has not got is.
const NOWHERE: Vec2 = vec2(-60.0, -60.0);

const MOOD: Mood = Mood {
    horizon: Color::hex(0x24_2c_40),
    above: Color::hex(0x0c_12_24),
    light: vec3(-0.46, 0.62, 1.12),
    warm: Color::rgba(255, 220, 170, 50),
    shade: Color::rgba(34, 48, 104, 88),
};

/// A place of `wide` by `deep` with nothing in it.
const fn spots(room: u8, wide: f32, deep: f32, rooms: &'static [(Room, [f32; 4])]) -> Spots {
    let x = wide / 2.0;
    Spots {
        ground: Ground::Room(room),
        wide,
        deep,
        rooms,
        safe: NOWHERE,
        bins: &[],
        stones: &[],
        come_in: [NOWHERE; 4],
        front: vec2(x, deep - 1.0),
        flees: [vec2(x - 2.0, deep - 1.0), vec2(x + 2.0, deep - 1.0)],
        alone: &[],
        lamp: NOWHERE,
        hangs: 2.55,
        wide_lamp: 0.8,
        edge: None,
        winch: NOWHERE,
        fuses: NOWHERE,
        fuses_out: vec2(1.0, 0.0),
        cameras: &[],
        nests: &[],
        over: &[],
        high: High::NONE,
        guns: None,
        tin: None,
        glass: None,
        stage: Stage { from: vec3(x + 0.25, deep - 5.9, 1.4), to: vec3(x + 0.25, deep + 0.6, 1.06), stand: vec3(x - 0.02, deep - 1.7, 0.0) },
        lights: &[],
        mood: MOOD,
    }
}

/// The page of a room: a quiet one with no name on it.
const fn page(room: u8, name: &'static str, deep: f32) -> Page {
    Page {
        name,
        ground: Ground::Room(room),
        way: Way::Quiet,
        mark: "the name",
        hour: "The Ledger's warehouse",
        asks: ["", "", "", ""],
        word: "",
        talk: ["I am only paid to stand here.", "Is it my turn?", "Mind the floor.", "Again? From the top?"],
        roles: &[],
        extra: GUARD_NORTH,
        starts: [(vec2(0.0, deep), NORTH); 2],
        exit: Rect { x: -60.0, y: -60.0, w: 1.0, h: 1.0 },
        exit_up: 0.0,
        exit_name: "the green square",
        refuge: NOWHERE,
        shut: false,
        sails: None,
        ride: None,
        loot: Loot { count: 0, least: 0, name: "" },
        feats: [Feat::Unseen, Feat::Luck, Feat::Own, Feat::Hard],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Own,
    }
}

/// Someone who stays at one place, looking one way.
const fn stays(kind: Kind, look: u8, round: &'static [Stop]) -> Role {
    Role { kind, look, round, from: 0, minds: None }
}

const GUARD_NORTH: Role = stays(Kind::Guard, 0, &[stop(1.0, 1.0, NORTH, ALWAYS)]);

fn nothing(_: &mut World) {}

fn always(_: &World) -> bool {
    true
}

fn no(_: &World) -> Option<&'static str> {
    None
}

/// A scene that goes on where the last one ended.
const fn on(name: &'static str, steps: &'static [Step]) -> Scene {
    Scene { at: None, kit: None, set: nothing, each: nothing, lesson: Lesson::new(name, always, steps), points: &[], fails: no }
}

impl Scene {
    /// Everything new, and the two at `x`, `y`.
    const fn at(mut self, x: f32, y: f32, heading: f32) -> Scene {
        self.at = Some((vec2(x, y), heading));
        self
    }

    const fn with(mut self, kit: Kit) -> Scene {
        self.kit = Some(kit);
        self
    }

    const fn set(mut self, set: fn(&mut World)) -> Scene {
        self.set = set;
        self
    }

    const fn each(mut self, each: fn(&mut World)) -> Scene {
        self.each = each;
        self
    }

    const fn points(mut self, points: &'static [fn(&World) -> Option<Vec3>]) -> Scene {
        self.points = points;
        self
    }

    const fn fails(mut self, fails: fn(&World) -> Option<&'static str>) -> Scene {
        self.fails = fails;
        self
    }
}

/// What one carries where it is of no matter: nothing that shows.
const LIGHT: Kit = Kit { long: None, side: 0, gear: [Gear::Ringer, Gear::Smoke], armor: Armor::None };
const fn carrying(gear: Gear) -> Kit {
    Kit { gear: [gear, Gear::Medkit], ..LIGHT }
}
const FIGHTS: Kit = Kit { long: Some(RIFLE), side: PISTOL, gear: [Gear::Flash, Gear::Medkit], armor: Armor::Plates };

/// Puts the gear a scene is about in hand.
fn in_hand(world: &mut World) {
    for player in world.both() {
        player.pick = 1;
    }
}

/// Whether anyone the page put there is asleep or dead.
fn out(world: &World) -> bool {
    world.people.iter().any(|person| person.is_down())
}

fn asleep(world: &World) -> bool {
    world.people.iter().any(|person| person.sleeps())
}

/// Over the head of the first of the people.
fn first(world: &World) -> Option<Vec3> {
    world.people.first().filter(|person| !person.hidden).map(|person| person.over(if person.is_up() { 2.1 } else { 0.6 }))
}

/// Makes the first of the people know the first player, and be at them.
fn knows(world: &mut World) {
    let at = world.player(0).map_or(Vec3::ZERO, |player| player.at());
    for person in &mut world.people {
        person.mind = Mind::Fight { seen: at, ago: 0 };
        person.notice = [1.0, 0.0];
        person.heading = (at.ground() - person.pos).angle();
        // He never gets to the end of his call.
        person.calling = Some(steps(600.0));
        person.until = steps(1.5);
    }
}

fn up(world: &World) -> usize {
    world.people.iter().filter(|person| person.is_up()).count()
}

/// Any of the two, by a test of one.
fn one(world: &World, test: fn(&Player) -> bool) -> bool {
    world.left().any(|(_, player)| test(player))
}

const FIRST: Course = Course {
    page: page(0, "FIRST STEPS", 24.0),
    teaches: "Walk, run, crouch, doors, and the plan you can hold up",
    with: false,
    kit: LIGHT,
    spots: spots(0, 14.0, 24.0, &[(Room::Floor, [0.0, 0.0, 14.0, 24.0])]),
    build: |b| {
        b.wall(true, 9.0, 0.3, 13.7, Stuff::Panel, &[(6.2, 7.8, Gap::Leaf("way on", false))]);
        b.stand([1.6, 15.0, 3.4, 16.2], 1.2, Stuff::Crate);
        b.stand([1.9, 15.2, 2.9, 16.0], 2.1, Stuff::Crate);
        b.stand([10.8, 12.0, 12.6, 13.2], 1.2, Stuff::Crate);
        square(b, vec2(7.0, 16.6), YELLOW);
        square(b, vec2(3.0, 11.4), YELLOW);
    },
    boards: &[],
    scenes: &[
        on("first_steps_walk", &[Step::new("first_steps_walked", "Walk to the yellow square, and turn your view with the mouse or the right stick. {slower} and {faster} set how fast it turns.", |w| there(w, vec2(7.0, 16.6), 1.1))])
            .at(7.0, 22.3, NORTH)
            .points(&[|_| Some(vec3(7.0, 16.6, 0.3))]),
        on("first_steps_run", &[Step::new("first_steps_ran", "Hold {run} to run to the next one. Running feet are heard six meters off, walking ones a step away.", |w| {
            w.left().any(|(_, player)| player.pos.distance(vec2(3.0, 11.4)) < 1.6 && player.speed() > RUN * 0.7)
        })])
            .points(&[|_| Some(vec3(3.0, 11.4, 0.3))]),
        on("first_steps_crouch", &[Step::new("first_steps_crouched", "{crouch} to crouch: no one hears you, and what is chest high hides you. The same button gets you up.", |w| {
            one(w, |player| player.crouch >= 1.0)
        })]),
        on("first_steps_door", &[Step::new("first_steps_through", "A door opens as you come near. Go through.", |w| w.left().any(|(_, player)| player.pos.y < 7.6))])
            .points(&[|_| Some(vec3(7.0, 9.0, 1.4))]),
        on("first_steps_plan", &[Step::new("first_steps_read", "Hold {plan} for the plan of the place: rooms, locked doors, and whoever either of you sees. No one waits while you read.", |w| {
            w.plans.iter().any(|held| *held >= plan::HELD)
        })]),
    ],
};

const RANGE: Course = Course {
    page: page(1, "THE RANGE", 28.0),
    teaches: "Aim, fire, reload, change guns, and take one from the floor",
    with: false,
    kit: Kit { side: PISTOL, ..LIGHT },
    spots: spots(1, 18.0, 28.0, &[(Room::Floor, [0.0, 0.0, 18.0, 28.0])]),
    build: |b| {
        b.stand([1.4, 17.6, 14.2, 18.0], 0.9, Stuff::Wood);
        for x in [4.0, 9.0, 14.0] {
            b.stand([x - 1.0, 0.9, x + 1.0, 1.7], 2.2, Stuff::Crate);
        }
        for x in [5.8, 11.8] {
            b.stand([x - 0.1, 2.4, x + 0.1, 15.0], 0.5, Stuff::Wood);
        }
    },
    boards: &[
        (vec2(4.0, 11.0), SOUTH), (vec2(9.0, 11.0), SOUTH), (vec2(14.0, 11.0), SOUTH), (vec2(4.0, 4.0), SOUTH), (vec2(9.0, 4.0), SOUTH),
        (vec2(14.0, 4.0), SOUTH),
    ],
    scenes: &[
        on("range_fire", &[Step::new("range_fired", "Hold {aim} to raise your gun and {fire} to shoot. Knock three boards over.", |w| felled(w) >= 3)])
            .at(9.0, 26.3, NORTH)
            .points(&[|_| Some(vec3(9.0, 11.0, 2.1))]),
        on("range_heads", &[Step::new("range_heads_hit", "One shot to the head puts down anyone but those in armor. Aimed shots go straight, those from the hip go wide. Hit two heads.", |w| {
            w.training.as_ref().is_some_and(|run| run.heads >= 2)
        })]),
        on("range_reload", &[Step::new("range_reloaded", "Two rounds left. {reload} to reload. An empty gun does it by itself when you pull the trigger.", |w| {
            one(w, |player| player.held().clip == player.held().gun().clip)
        })])
            .set(|w| {
                for player in w.both() {
                    let k = usize::from(player.arm);
                    player.arms[k].clip = 2;
                    player.reload = 0;
                }
            }),
        on("range_swap", &[Step::new("range_swapped", "Now you have a rifle as well. {swap} changes to it, or {slot_1} for the long gun and {slot_2} for the short. Knock two boards over with it.", |w| {
            felled(w) >= 2 && one(w, |player| player.held().gun().is_long())
        })])
            .set(|w| {
                for player in w.both() {
                    if player.arms.len() == 1 {
                        player.arms.insert(0, Arm::new(RIFLE));
                        player.arm = 1;
                    }
                }
            }),
        on("range_take", &[
            Step::new("range_took", "Those who fall drop their guns. Hold {use} at one by the wall to take it in place of yours.", |w| one(w, took)),
            Step::new("range_tried", "Try it on the boards, and any other you like. Rounds that fit go in your pocket as you walk over them.", |w| {
                felled(w) >= 1 && one(w, took)
            }),
        ])
            .set(|w| {
                for (k, gun) in [3, 4, LONG_RIFLE, REVOLVER, 7, 0].into_iter().enumerate() {
                    w.lay_gun(Arm { spare: 0, ..Arm::new(gun) }, vec3(16.7, 17.4 + k as f32 * 1.5, 0.0), 0.4);
                }
            })
            .points(&[|w| w.drops.first().map(|lies: &Drop| lies.at + vec3(0.0, 0.0, 0.4))]),
    ],
};

fn felled(world: &World) -> u16 {
    world.training.as_ref().map_or(0, |run| run.felled)
}

/// Whether one has a gun that they did not come with.
fn took(player: &Player) -> bool {
    player.arms.iter().any(|arm| !matches!(arm.gun, RIFLE | PISTOL))
}

const LOCKS: Course = Course {
    page: page(2, "LOCKS AND GLASS", 32.0),
    teaches: "Pick a lock, force a window, climb through, or break it",
    with: false,
    kit: LIGHT,
    spots: spots(2, 12.0, 32.0, &[(Room::Floor, [0.0, 0.0, 12.0, 32.0])]),
    build: |b| {
        b.wall(true, 25.0, 0.3, 11.7, Stuff::Panel, &[(5.4, 6.6, Gap::Leaf("first", true))]);
        b.wall(true, 19.0, 0.3, 11.7, Stuff::Panel, &[(5.4, 6.6, Gap::Leaf("second", true))]);
        b.wall(true, 13.0, 0.3, 11.7, Stuff::Panel, &[(4.4, 7.6, Gap::Window)]);
        b.wall(true, 6.0, 0.3, 11.7, Stuff::Panel, &[(4.4, 7.6, Gap::Window)]);
        b.stand([9.4, 14.2, 11.0, 15.8], 1.2, Stuff::Crate);
        b.stand([0.8, 20.4, 2.2, 21.8], 1.2, Stuff::Crate);
    },
    boards: &[],
    scenes: &[
        on("locks_pick", &[Step::new("locks_picked", "Locked. Stand before the door and hold {use} to pick it.", |w| !w.leaves[0].locked)])
            .at(6.0, 30.3, NORTH)
            .points(&[|_| Some(vec3(6.0, 25.0, 1.4))]),
        on("locks_gun", &[Step::new("locks_quick", "You have a lock gun on your belt now. It works by itself: the next door takes half a second. It frees a drill as fast.", |w| !w.leaves[1].locked)])
            .set(|w| {
                for player in w.both() {
                    player.belt[1] = Pouch::full(Gear::LockGun);
                }
            })
            .points(&[|_| Some(vec3(6.0, 19.0, 1.4))]),
        on("locks_latch", &[
            Step::new("locks_forced", "A window has a latch. Hold {use} at it to force it, and no one hears.", |w| w.panes[0] != Pane::Shut),
            Step::new("locks_climbed", "Hold {use} again to climb through. Guards keep to the doors.", |w| w.left().any(|(_, player)| player.pos.y < 12.6)),
        ])
            .points(&[|_| Some(vec3(6.0, 13.0, 1.6)), |_| Some(vec3(6.0, 13.0, 1.6))]),
        on("locks_break", &[Step::new("locks_broken", "Or break it: hold {gear} and let go to throw a rock at it, or shoot. Broken glass is heard eighteen meters off.", |w| w.panes[1] == Pane::Broken)])
            .at(6.0, 11.4, NORTH)
            .points(&[|_| Some(vec3(6.0, 6.0, 1.6))])
            .fails(|w| (w.panes[1] == Pane::Up).then_some("That was the quiet way. Break this one.")),
        on("locks_through", &[Step::new("locks_out", "Climb through what is left of it.", |w| w.left().any(|(_, player)| player.pos.y < 5.6))])
            .points(&[|_| Some(vec3(6.0, 6.0, 1.6))]),
    ],
};

const WATCHER: &[Role] = &[
    stays(Kind::Guard, 1, &[stop(7.0, 5.0, SOUTH, ALWAYS)]),
    stays(Kind::Guard, 0, &[stop(12.6, 15.0, SOUTH, 5.0), stop(12.6, 14.4, NORTH, 7.0)]),
    stays(Kind::Guard, 2, &[stop(7.0, 23.0, SOUTH, ALWAYS)]),
];

const SIGHT: Course = Course {
    page: Page { roles: WATCHER, ..page(3, "OUT OF SIGHT", 36.0) },
    teaches: "How a guard grows sure of you, how to get by one, and what your kit shows",
    with: false,
    kit: LIGHT,
    spots: spots(3, 14.0, 36.0, &[(Room::Closed, [0.0, 0.0, 14.0, 26.0]), (Room::Floor, [0.0, 26.0, 14.0, 36.0])]),
    build: |b| {
        for (y0, y1) in [(9.0, 12.6), (14.2, 17.8), (19.4, 23.6)] {
            b.stand([4.4, y0, 5.4, y1], 1.25, Stuff::Crate);
        }
        b.stand([10.6, 19.0, 12.0, 20.4], 2.2, Stuff::Crate);
        tape(b, 0.3, 13.7, 26.0);
        square(b, vec2(2.4, 4.0), GREEN);
    },
    boards: &[],
    scenes: &[
        on("sight_noticed", &[Step::new("sight_seen", "Past the yellow line no guest belongs. Step over it where the guard sees you, and watch the mark round the middle fill.", |w| surest(w) > TURNS)])
            .at(7.0, 34.3, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[|_| Some(vec3(7.0, 25.0, 0.3))])
            .fails(seen),
        on("sight_lost", &[Step::new("sight_hid", "He wonders about you. Get out of his sight: back over the line, or behind the crates. Full, he knows, and calls it in.", |w| surest(w) < 0.12)])
            .fails(seen),
        on("sight_pass", &[Step::new("sight_past", "Now get by. {crouch} behind the crates, go while he looks away, and wait while he looks your way.", |w| w.left().any(|(_, player)| player.pos.y < 5.6))])
            .at(2.4, 28.0, NORTH)
            .set(|w| {
                w.puts(1);
            })
            .points(&[|_| Some(vec3(2.4, 4.0, 0.3))])
            .fails(seen),
        on("sight_kit", &[Step::new("sight_showed", "What you carry shows. With a rifle on your back he is a third sure before you have done a thing. In the book, the last row of your kit says how much yours shows.", |w| {
            w.training.as_ref().is_some_and(|run| run.since > steps(9.0)) && surest(w) > 0.25
        })])
            .at(7.0, 34.3, NORTH)
            .with(Kit { long: Some(RIFLE), side: 0, gear: [Gear::Ringer, Gear::Smoke], armor: Armor::None })
            .set(|w| {
                w.puts(2);
            })
            .points(&[first])
            .fails(seen),
    ],
};

const HANDS: Course = Course {
    page: Page { roles: &[stays(Kind::Guard, 0, &[stop(7.0, 12.0, NORTH, ALWAYS)]), stays(Kind::Guard, 1, &[stop(7.0, 13.0, SOUTH, ALWAYS)])], ..page(4, "HANDS", 26.0) },
    teaches: "Put a guard to sleep from behind, hide him, and shove one who knows you",
    with: false,
    kit: LIGHT,
    spots: Spots { bins: &[Spot { at: vec2(12.4, 14.0), z: 0.0, name: "crate" }], ..spots(4, 14.0, 26.0, &[(Room::Floor, [0.0, 0.0, 14.0, 26.0])]) },
    build: |b| {
        b.stand([11.8, 13.3, 13.2, 14.7], 1.1, Stuff::Crate);
        b.stand([1.0, 8.0, 2.6, 9.6], 1.2, Stuff::Crate);
    },
    boards: &[],
    scenes: &[
        on("hands_sleep", &[Step::new("hands_slept", "Walk up behind him and hold {use} until he sleeps. Do not run: he hears it. No one is dead, so no page minds.", asleep)])
            .at(7.0, 24.3, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[first])
            .fails(seen),
        on("hands_hide", &[
            Step::new("hands_dragged", "Whoever finds him rings the bell. Hold {use} at him to take him by the arms.", |w| w.people.iter().any(|person| person.dragged.is_some())),
            Step::new("hands_hidden", "Drag him to the crate by the wall and hold {use} there to put him in.", |w| w.people.iter().any(|person| person.hidden)),
        ])
            .points(&[first, |_| Some(vec3(12.4, 14.0, 1.4))]),
        on("hands_shove", &[Step::new("hands_shoved", "This one knows you, and on a page he would shoot. Run up to him and press {use} to shove him. He staggers for two seconds: hold {use} again and he sleeps.", asleep)])
            .at(7.0, 16.6, NORTH)
            .set(|w| {
                w.puts(1);
                knows(w);
            })
            // He never gets his shot off.
            .each(|w| {
                for person in &mut w.people {
                    person.until = person.until.max(steps(1.0));
                }
            })
            .points(&[first]),
    ],
};

const ROCKS: Course = Course {
    page: Page {
        roles: &[stays(Kind::Guard, 2, &[stop(7.0, 12.0, SOUTH, ALWAYS)]), stays(Kind::Guard, 0, &[stop(7.0, 17.6, SOUTH, ALWAYS)])],
        ..page(5, "A ROCK", 30.0)
    },
    teaches: "Send a guard to look, fill your pocket, and hit a head",
    with: false,
    kit: LIGHT,
    spots: Spots {
        stones: &[vec2(3.0, 23.0)],
        ..spots(5, 14.0, 30.0, &[(Room::Closed, [0.0, 0.0, 14.0, 14.0]), (Room::Floor, [0.0, 14.0, 14.0, 30.0])])
    },
    build: |b| {
        b.wall(true, 14.0, 0.3, 13.7, Stuff::Panel, &[(5.4, 8.6, Gap::Open)]);
        b.stand([11.6, 17.0, 13.2, 18.6], 1.2, Stuff::Crate);
        square(b, vec2(7.0, 5.0), GREEN);
    },
    boards: &[],
    scenes: &[
        on("rock_lure", &[
            Step::new("rock_thrown", "He stands in your way. Hold {gear} and a line shows where the rock comes down, and a mark who goes to look. Let go to throw it into a corner.", |w| {
                w.people.iter().any(|person| person.lured > 0)
            }),
            Step::new("rock_past", "He goes to see what fell. Get by him while he looks. If he comes back, throw another.", |w| w.left().any(|(_, player)| player.pos.y < 7.5)),
        ])
            .at(7.0, 24.0, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[|_| Some(vec3(1.6, 17.4, 0.3)), |_| Some(vec3(7.0, 5.0, 0.3))])
            .fails(seen),
        on("rock_fill", &[Step::new("rock_filled", "Your pocket is empty. Stand on a heap of stones to fill it: five at the most.", |w| one(w, |player| player.belt[0].left >= 3))])
            .at(8.0, 25.0, NORTH)
            .set(|w| {
                for player in w.both() {
                    player.belt[0].left = 0;
                }
            })
            .points(&[|_| Some(vec3(3.0, 23.0, 0.5))]),
        on("rock_head", &[Step::new("rock_hit", "He looks right at you. Hold {gear} and look up or down until the line meets his head, then let go. For four seconds he sees nothing, and {use} takes him from any side.", |w| {
            w.people.iter().any(|person| person.sleeps() && person.stoned > 0)
        })])
            .at(7.0, 22.0, NORTH)
            .set(|w| {
                w.puts(1);
            })
            // He leaves them the time to find the line.
            .each(|w| {
                for person in &mut w.people {
                    person.notice = person.notice.map(|sure| sure.min(0.6));
                }
            })
            .points(&[first])
            .fails(|w| if w.people.iter().any(|person| person.sleeps() && person.stoned == 0) { Some("That works too. Now with a rock.") } else { seen(w) }),
    ],
};

const GEAR_ROOM: Course = Course {
    page: Page {
        roles: &[
            stays(Kind::Guard, 0, &[stop(8.0, 12.0, SOUTH, ALWAYS)]),
            stays(Kind::Guard, 1, &[stop(14.2, 14.0, WEST, ALWAYS)]),
            stays(Kind::Guard, 1, &[stop(6.6, 16.0, SOUTH, ALWAYS)]),
            stays(Kind::Guard, 2, &[stop(9.4, 16.0, SOUTH, ALWAYS)]),
            stays(Kind::Guard, 0, &[stop(13.0, 6.0, SOUTH, ALWAYS)]),
            stays(Kind::Guard, 2, &[stop(8.0, 17.0, NORTH, ALWAYS)]),
        ],
        ..page(6, "QUIET GEAR", 32.0)
    },
    teaches: "The belt, and the ringer, smoke, flash, jammer and dart pistol",
    with: false,
    kit: LIGHT,
    spots: spots(6, 16.0, 32.0, &[(Room::Closed, [0.0, 0.0, 5.0, 21.0]), (Room::Floor, [0.0, 0.0, 16.0, 32.0])]),
    build: |b| {
        // A guard looks out on the way to the north through one gap.
        b.wall(false, 5.0, 0.3, 21.0, Stuff::Panel, &[(12.4, 15.6, Gap::Open)]);
        tape(b, 0.3, 4.85, 21.0);
        b.stand([11.0, 7.0, 15.7, 7.4], 2.4, Stuff::Crate);
        square(b, vec2(2.7, 5.0), GREEN);
    },
    boards: &[],
    scenes: &[
        on("gear_belt", &[Step::new("gear_picked", "The belt is at the foot of the picture. {a} takes out what would help here: the place that beats. The wheel goes round it, and {slot_3} to {slot_5} pick a place.", |w| {
            one(w, |player| player.pick == 1)
        })])
            .at(8.0, 23.0, NORTH)
            .set(|w| {
                w.puts(0);
            }),
        on("gear_ringer", &[Step::new("gear_answered", "A ringer. Hold {gear} and let go to throw it to a corner. It rings until a guard comes to answer, and he stays there a while.", |w| {
            // One who stops a step short of it and looks about is as well out of the way.
            let comes = |person: &Person| {
                let near = w.things.iter().any(|thing| thing.is_ringing() && thing.at.ground().distance(person.pos) < 2.6);
                matches!(person.mind, Mind::Answer { .. }) || matches!(person.mind, Mind::Check { .. }) && near
            };
            w.people.iter().any(comes)
        })])
            .points(&[|_| Some(vec3(14.0, 20.0, 0.3))])
            .fails(seen),
        on("gear_smoke", &[Step::new("gear_smoked", "He watches the way to the green square. Throw smoke into the gap, wait for it to spread, and go by behind it.", |w| {
            w.left().any(|(_, player)| player.pos.y < 6.6 && player.pos.x < 5.0) && one(w, |player| player.belt[1].left < 2)
        })])
            .at(2.7, 23.4, NORTH)
            .with(carrying(Gear::Smoke))
            .set(|w| {
                in_hand(w);
                w.puts(1);
            })
            .points(&[|w| Some(if w.clouds.is_empty() { vec3(5.0, 14.0, 0.6) } else { vec3(2.7, 5.0, 0.3) })])
            .fails(|w| {
                let by = w.left().any(|(_, player)| player.pos.y < 6.6) && !one(w, |player| player.belt[1].left < 2);
                if by { Some("Quick. Now with the smoke.") } else { seen(w) }
            }),
        on("gear_flash", &[Step::new("gear_flashed", "Two of them. Throw a flash between them and turn away before it goes: who faces it sees nothing for five seconds, and calls no one.", |w| {
            w.people.iter().filter(|person| person.is_dazed()).count() > 1
        })])
            .at(8.0, 24.0, NORTH)
            .with(carrying(Gear::Flash))
            .set(|w| {
                in_hand(w);
                w.puts(2);
                w.puts(3);
            })
            .points(&[|_| Some(vec3(8.0, 16.4, 0.3))]),
        on("gear_jammer", &[Step::new("gear_jammed", "A guard has seen you and calls it in. Press {gear} for the jammer in your hand. No call gets out for twenty seconds.", |w| w.jam > 0)])
            .at(2.7, 23.4, NORTH)
            .with(carrying(Gear::Jammer))
            .set(|w| {
                in_hand(w);
                let guard = w.puts(4);
                guard.mind = Mind::Fight { seen: guard.at(), ago: 0 };
                guard.calling = Some(steps(8.6));
            }),
        on("gear_dart", &[Step::new("gear_darted", "A dart puts one to sleep in three breaths, without a sound. No one dies of it. It does not go through armor. Aim, and shoot him.", |w| {
            w.people.iter().any(|person| person.sleeps())
        })])
            .at(8.0, 27.0, NORTH)
            .with(Kit { side: 7, ..LIGHT })
            .set(|w| {
                w.puts(5);
            })
            .points(&[first]),
    ],
};

const CLOTHES: Course = Course {
    page: Page {
        roles: &[
            stays(Kind::Guard, 1, &[stop(4.4, 22.0, NORTH, ALWAYS)]),
            stays(Kind::Guard, 0, &[stop(10.8, 9.0, WEST, ALWAYS)]),
            stays(Kind::Clerk, 1, &[stop(4.4, 22.0, NORTH, ALWAYS)]),
        ],
        ..page(7, "BORROWED CLOTHES", 30.0)
    },
    teaches: "Take the clothes of one who lies there, and go where they go",
    with: false,
    kit: LIGHT,
    spots: spots(7, 14.0, 30.0, &[(Room::Closed, [0.0, 0.0, 14.0, 16.0]), (Room::Floor, [0.0, 16.0, 14.0, 30.0])]),
    build: |b| {
        b.wall(true, 16.0, 0.3, 13.7, Stuff::Panel, &[(2.4, 5.6, Gap::Open)]);
        b.stand([12.0, 12.0, 13.4, 14.6], 1.2, Stuff::Crate);
        square(b, vec2(4.0, 4.0), GREEN);
    },
    boards: &[],
    scenes: &[
        on("clothes_guard", &[
            Step::new("clothes_worn", "He sleeps. Stand by him and hold {swap} to put on his clothes.", |w| one(w, |player| player.wears == Some(Outfit::Guard))),
            Step::new("clothes_past", "A guard goes everywhere, a pistol in the hand and all. Walk past this one, but not beside him: from two steps off he knows a stranger's face.", |w| {
                w.left().any(|(_, player)| player.pos.y < 4.8)
            }),
        ])
            .at(7.0, 28.3, NORTH)
            .set(|w| {
                w.puts(0).put_down(false, vec2(4.4, 24.0));
                w.puts(1);
            })
            .points(&[first, |_| Some(vec3(4.0, 4.0, 0.3))])
            .fails(seen),
        on("clothes_staff", &[
            Step::new("clothes_staff_worn", "The staff's clothes pass where they work, but not in an office or a guards' room. Put them on.", |w| one(w, |player| player.wears == Some(Outfit::Staff))),
            Step::new("clothes_staff_past", "Go by him once more. Keep your gun put away: no one of the staff has one.", |w| w.left().any(|(_, player)| player.pos.y < 4.8)),
        ])
            .at(7.0, 28.3, NORTH)
            .set(|w| {
                w.puts(2).put_down(false, vec2(4.4, 24.0));
                w.puts(1);
            })
            .points(&[first, |_| Some(vec3(4.0, 4.0, 0.3))])
            .fails(seen),
    ],
};

const EYES: Course = Course {
    page: Page { roles: &[stays(Kind::Guard, 0, &[stop(15.6, 5.0, WEST, ALWAYS)])], ..page(8, "CAMERAS AND LAMPS", 32.0) },
    teaches: "Break a camera, or put out every lamp in the house",
    with: false,
    kit: LIGHT,
    spots: Spots {
        cameras: &[Mount { at: vec3(9.0, 14.5, 2.9), facing: SOUTH }],
        fuses: vec2(17.6, 24.0),
        fuses_out: vec2(-1.0, 0.0),
        stones: &[vec2(1.6, 27.0)],
        ..spots(8, 18.0, 32.0, &[(Room::Closed, [0.0, 0.0, 18.0, 22.0]), (Room::Floor, [0.0, 22.0, 18.0, 32.0])])
    },
    build: |b| {
        b.wall(true, 14.2, 0.3, 17.7, Stuff::Panel, &[(1.6, 4.4, Gap::Open), (13.6, 16.4, Gap::Open)]);
        tape(b, 0.3, 17.7, 22.0);
        square(b, vec2(3.0, 9.0), GREEN);
    },
    boards: &[],
    scenes: &[
        on("eyes_break", &[Step::new("eyes_broken", "A camera turns from side to side, and sends a guard once it has made you out. End it with a shot, or a rock.", |w| w.lenses.iter().any(|lens| lens.broken))])
            .at(9.0, 30.3, NORTH)
            .points(&[|_| Some(vec3(9.0, 14.5, 3.2))]),
        on("eyes_dark", &[
            Step::new("eyes_out", "This one stays whole. The box on the wall has the power of the house: hold {use} at it to put out the lamps.", |w| w.dark > 0),
            Step::new("eyes_past", "In the dark a camera is blind, and a guard sees less than half as far. One comes to mend it, so go by the other gap.", |w| {
                w.left().any(|(_, player)| player.pos.y < 10.6)
            }),
        ])
            .at(9.0, 30.3, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[|_| Some(vec3(17.6, 24.0, 1.6)), |_| Some(vec3(3.0, 9.0, 0.3))])
            .fails(|w| if w.lenses.iter().any(|lens| lens.broken) { Some("That works too. Now by the box.") } else { seen(w) }),
    ],
};

const LUCK: Course = Course {
    page: Page {
        roles: &[
            stays(Kind::Mark, 8, &[stop(12.0, 12.4, NORTH, 14.0), stop(3.5, 15.4, WEST, 8.0)]),
            stays(Kind::Mark, 9, &[stop(8.0, 14.0, NORTH, ALWAYS)]),
            stays(Kind::Mark, 3, &[stop(12.0, 3.9, NORTH, ALWAYS)]),
        ],
        refuge: vec2(14.0, 28.0),
        ..page(9, "BAD LUCK", 32.0)
    },
    teaches: "A glass, a lamp and an edge: a death no one calls murder, which pays more",
    with: false,
    kit: LIGHT,
    spots: Spots {
        edge: Some(vec2(12.0, 3.9)),
        lamp: vec2(8.0, 14.0),
        winch: vec2(3.0, 23.3),
        tin: Some(vec2(13.2, 22.0)),
        glass: Some(vec3(2.7, 15.4, 1.12)),
        ..spots(9, 16.0, 32.0, &[(Room::Court, [0.0, 3.3, 16.0, 9.0]), (Room::Floor, [0.0, 9.0, 16.0, 32.0]), (Room::Drop, [-90.0, -120.0, 160.0, 3.3])])
    },
    build: |b| {
        b.stand([0.0, 2.95, 16.0, 3.3], 0.62, Stuff::Stone);
        b.stand([0.0, -9.0, 16.0, 2.95], 0.6, Stuff::Drop);
        b.wall(true, 9.0, 0.3, 15.7, Stuff::Panel, &[(9.6, 13.4, Gap::Open)]);
        b.stand([2.4, 13.4, 3.0, 17.4], 1.12, Stuff::DarkWood);
        b.stand([12.4, 21.2, 14.0, 21.85], 2.0, Stuff::Metal);
        b.wall(true, 23.0, 0.3, 5.6, Stuff::Panel, &[]);
    },
    boards: &[],
    scenes: &[
        on("luck_glass", &[
            Step::new("luck_tin", "Rat poison stands on the shelf. Hold {use} to take it.", |w| one(w, |player| player.poison) || w.traps.glass),
            Step::new("luck_poured", "The glass on the bar is his. Hold {use} to pour it in while his back is turned.", |w| w.traps.glass || w.people.iter().any(|person| person.sick.is_some())),
            Step::new("luck_drunk", "He comes back to it before long. Stand by and wait.", |w| w.people.iter().any(|person| person.is_dead())),
        ])
            .at(8.0, 30.3, NORTH)
            .set(|w| {
                w.puts(0).wait = steps(60.0);
            })
            // Once it is poured he does not let them wait.
            .each(|w| {
                if w.traps.glass && let Some(name) = w.people.first_mut() {
                    name.wait = name.wait.min(steps(5.0));
                }
            })
            .points(&[|_| Some(vec3(13.2, 22.0, 1.7)), |_| Some(vec3(2.7, 15.4, 1.6)), first])
            .fails(seen),
        on("luck_lamp", &[Step::new("luck_fell", "He stands under the great lamp. The winch that holds it is on this side of the wall: hold {use}. A shot at the chain does it too.", |w| {
            w.people.iter().any(|person| person.is_dead() && person.mishap)
        })])
            .at(8.0, 30.3, NORTH)
            .set(|w| {
                w.puts(1);
            })
            .points(&[|_| Some(vec3(3.0, 23.3, 1.6))])
            .fails(plainly),
        on("luck_edge", &[Step::new("luck_pushed", "This one looks out over the edge. Walk up behind him, and hold {use} for a hand between his shoulders.", |w| {
            w.people.iter().any(|person| person.is_dead() && person.mishap)
        })])
            .at(11.5, 13.0, NORTH)
            .set(|w| {
                w.puts(2);
            })
            .points(&[first])
            .fails(plainly),
    ],
};

/// A death that looks like what it is.
fn plainly(world: &World) -> Option<&'static str> {
    if world.people.iter().any(|person| person.is_dead() && !person.mishap) { Some("Dead, but it looks like murder.") } else { seen(world) }
}

const GUNS_ROOM: Course = Course {
    page: Page {
        roles: &[stays(Kind::Guard, 0, &[stop(3.4, 11.0, NORTH, ALWAYS)]), stays(Kind::Guard, 2, &[stop(10.6, 11.0, NORTH, ALWAYS)])],
        ..page(10, "UNDER THE GUNS", 28.0)
    },
    teaches: "A noise that covers yours: a loud shot no one hears",
    with: false,
    kit: Kit { side: PISTOL, ..LIGHT },
    spots: Spots { guns: Some(steps(12.0)), ..spots(10, 14.0, 28.0, &[(Room::Court, [0.0, 0.0, 14.0, 28.0])]) },
    build: |b| {
        b.stand([5.6, 5.4, 8.4, 6.2], 2.2, Stuff::Crate);
    },
    boards: &[(vec2(7.0, 8.4), SOUTH)],
    scenes: &[
        on("guns_wait", &[Step::new("guns_covered", "The guns on the ridge bring the snow down, and while it rolls no one hears a thing. Watch the count, and shoot the board over under the noise.", |w| felled(w) > 0)])
            .at(7.0, 20.0, NORTH)
            .set(|w| {
                w.puts(0);
                w.puts(1);
            })
            .points(&[|_| Some(vec3(7.0, 8.4, 2.1))])
            .fails(|w| {
                let heard = w.people.iter().any(|person| matches!(person.mind, Mind::Check { .. } | Mind::Fight { .. }));
                heard.then_some("They heard that. Wait for the snow to roll.")
            }),
    ],
};

const TWINS: Course = Course {
    page: Page {
        roles: &[
            stays(Kind::Mark, 8, &[stop(4.4, 8.0, NORTH, ALWAYS); 3]),
            stays(Kind::Mark, 9, &[stop(15.6, 8.0, NORTH, ALWAYS); 3]),
        ],
        twins: Some(["the first", "the second"]),
        refuge: vec2(17.6, 24.0),
        ..page(11, "TWO NAMES", 26.0)
    },
    teaches: "Take two at one time: whoever is left hears of the other, and runs",
    with: false,
    kit: LIGHT,
    spots: spots(11, 20.0, 26.0, &[(Room::Floor, [0.0, 0.0, 20.0, 26.0])]),
    build: |b| {
        b.wall(false, 10.0, 0.3, 14.0, Stuff::Panel, &[]);
        b.stand([1.0, 12.6, 2.4, 14.0], 1.2, Stuff::Crate);
        b.stand([17.6, 12.6, 19.0, 14.0], 1.2, Stuff::Crate);
    },
    boards: &[],
    scenes: &[
        on("twins_both", &[Step::new("twins_done", "Two names. Once one is dead the other hears of it in twenty seconds, and runs. With a friend take one each. Alone, be quick: from behind, with {use}.", |w| {
            w.marks_left().count() == 0
        })])
            .at(10.0, 24.3, NORTH)
            .set(|w| {
                w.puts(0);
                w.puts(1);
            })
            // As it is for two, for one as well.
            .each(|w| w.hears = w.hears.map(|left| left.min(crate::pages::HEARS)))
            .points(&[|w| w.marks_left().next().map(|(_, person)| person.over(2.1))])
            .fails(|w| {
                let runs = w.people.iter().any(|person| matches!(person.mind, Mind::Flee { .. } | Mind::Cower));
                runs.then_some("The other heard of it.")
            }),
    ],
};

const ALIVE: Course = Course {
    page: Page {
        roles: &[stays(Kind::Mark, 8, &[stop(8.0, 13.0, NORTH, ALWAYS)])],
        alive: true,
        exit: Rect { x: 2.0, y: 20.0, w: 4.0, h: 3.0 },
        refuge: vec2(13.6, 2.4),
        ..page(12, "ALIVE", 32.0)
    },
    teaches: "Bring one back breathing, and catch one who runs",
    with: false,
    kit: LIGHT,
    spots: spots(12, 16.0, 32.0, &[(Room::Floor, [0.0, 0.0, 16.0, 32.0])]),
    build: |b| {
        b.stand([11.0, 16.0, 12.6, 17.4], 1.2, Stuff::Crate);
        area(b, [2.0, 20.0, 6.0, 23.0]);
    },
    boards: &[],
    scenes: &[
        on("alive_sleep", &[
            Step::new("alive_slept", "She is wanted alive. From behind, hold {use} and she sleeps. A dart does it too, and any other gun ends the page.", |w| w.people[0].sleeps()),
            Step::new("alive_held", "Hold {use} at her to take her by the arms.", |w| w.people[0].dragged.is_some() || w.tally.mark),
            Step::new("alive_brought", "Drag her to the green square. Whoever drags has no hand for a gun: with two, the other keeps watch.", |w| w.tally.mark),
        ])
            .at(8.0, 26.0, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[first, first, |_| Some(vec3(4.0, 21.5, 0.4))])
            .fails(seen),
        on("alive_run", &[Step::new("alive_caught", "She has seen you, and runs. You are faster: hold {run}, and {use} as you reach her.", |w| w.people[0].sleeps())])
            .at(8.0, 24.0, NORTH)
            .set(|w| {
                let to = crate::minds::refuge(w.page());
                w.puts(0).mind = Mind::Flee { to };
            })
            .points(&[first]),
    ],
};

const LOUD_GEAR: Course = Course {
    page: Page { way: Way::Loud, shut: true, ..page(13, "LOUD GEAR", 30.0) },
    teaches: "The charge, the medkit and the bag of rounds",
    with: false,
    kit: FIGHTS,
    spots: spots(13, 16.0, 30.0, &[(Room::Floor, [0.0, 0.0, 16.0, 30.0])]),
    build: |b| {
        b.wall(true, 18.0, 0.3, 15.7, Stuff::Panel, &[(7.4, 8.6, Gap::Leaf("way on", true))]);
        b.stand([2.0, 21.6, 4.0, 22.6], 1.2, Stuff::Crate);
        b.stand([12.0, 21.6, 14.0, 22.6], 1.2, Stuff::Crate);
    },
    boards: &[],
    scenes: &[
        on("loud_charge", &[
            Step::new("loud_set", "Stand before the door and press {gear} to set a charge on it.", |w| w.leaves[0].gone || w.things.iter().any(|thing| thing.gear == Gear::Charge)),
            Step::new("loud_blown", "Step back five meters or more, and press {gear} again.", |w| w.leaves[0].gone),
        ])
            .at(8.0, 28.3, NORTH)
            .with(Kit { gear: [Gear::Charge, Gear::Medkit], ..FIGHTS })
            .set(in_hand)
            .points(&[|_| Some(vec3(8.0, 18.0, 1.4)), |_| Some(vec3(8.0, 25.0, 0.3))]),
        on("loud_medkit", &[Step::new("loud_mended", "You are hurt. Press {gear} for the medkit in your hand: it mends whichever of you two is worse off. Let be for five seconds, you mend by yourself.", |w| {
            one(w, |player| player.belt.iter().any(|pouch| pouch.gear == Gear::Medkit && pouch.left < Gear::Medkit.facts().count))
        })])
            .at(8.0, 28.3, NORTH)
            .with(Kit { gear: [Gear::Medkit, Gear::Flash], ..FIGHTS })
            .set(|w| {
                in_hand(w);
                for player in w.both() {
                    player.health = 30.0;
                }
            })
            // Without it they would be well again before they had read this.
            .each(|w| {
                for player in w.both().filter(|player| player.mend == 0) {
                    player.health = player.health.min(40.0);
                }
            }),
        on("loud_rounds", &[
            Step::new("loud_bag", "Hardly a round left. Press {gear} to set down the bag of rounds in your hand.", |w| w.things.iter().any(|thing| thing.gear == Gear::Rounds) || one(w, full)),
            Step::new("loud_filled", "Hold {use} at the bag to fill up. It holds enough for four times, for the two of you together.", |w| one(w, full)),
        ])
            .at(8.0, 28.3, NORTH)
            .with(Kit { gear: [Gear::Rounds, Gear::Medkit], ..FIGHTS })
            .set(|w| {
                in_hand(w);
                for player in w.both() {
                    for arm in &mut player.arms {
                        (arm.clip, arm.spare) = (2, 0);
                    }
                }
            })
            .points(&[|_| None, |w| w.things.first().map(|thing| thing.at + vec3(0.0, 0.0, 0.5))]),
    ],
};

fn full(player: &Player) -> bool {
    player.arms.iter().all(|arm| arm.spare >= arm.gun().clip)
}

const SAFE: Vec2 = vec2(9.0, 7.0);

const DRILL_ROOM: Course = Course {
    page: Page {
        way: Way::Loud,
        shut: true,
        roles: &[stays(Kind::Heavy, 0, &[stop(15.6, 17.0, WEST, ALWAYS)])],
        loot: Loot { count: 1, least: 1, name: "case" },
        exit: Rect { x: 7.0, y: 23.0, w: 4.0, h: 3.0 },
        ..page(14, "THE DRILL", 32.0)
    },
    teaches: "Set it, free it, blow it, guard it, and get the case out",
    with: false,
    kit: Kit { gear: [Gear::Charge, Gear::Medkit], ..FIGHTS },
    spots: Spots { safe: SAFE, ..spots(14, 18.0, 32.0, &[(Room::Floor, [0.0, 0.0, 18.0, 32.0])]) },
    build: |b| {
        b.stand([8.4, 5.5, 9.6, 6.5], 1.5, Stuff::Safe);
        b.stand([4.4, 11.0, 6.4, 12.0], 1.2, Stuff::Crate);
        b.stand([11.8, 11.0, 13.8, 12.0], 1.2, Stuff::Crate);
        area(b, [7.0, 23.0, 11.0, 26.0]);
    },
    boards: &[],
    scenes: &[
        on("drill_set", &[Step::new("drill_on", "Hold {use} at the safe to set the drill. It turns by itself for the best part of a minute, and it is heard.", |w| w.drill.on)])
            .at(9.0, 18.0, NORTH)
            .set(|w| w.cases = vec![Case::InSafe])
            .points(&[|_| Some(SAFE.at_height(1.7))]),
        on("drill_jam", &[
            Step::new("drill_jams", "Twice on the way it jams, and stands still until someone sees to it. Wait for it.", |w| w.drill.jams > 0),
            Step::new("drill_freed", "It has jammed. Hold {use} at it to set it going again.", |w| w.drill.jams > 0 && !w.drill.jammed),
        ])
            .set(|w| w.drill.turned = JAMS[0] - steps(4.0))
            .points(&[|_| Some(SAFE.at_height(1.7)), |_| Some(SAFE.at_height(1.7))]),
        on("drill_charge", &[Step::new("drill_blown", "A charge on the safe does fifteen seconds of its work. {gear} sets it, and {gear} again blows it, once you have stepped back.", |w| w.drill.blown)])
            .set(in_hand)
            .points(&[|_| Some(SAFE.at_height(1.7))]),
        on("drill_guard", &[
            Step::new("drill_kept", "Those who come go for the drill, and a hand on it stops it. Shoot him before he gets there.", |w| up(w) == 0),
            Step::new("drill_through", "Hold out until it is through. If it stands still, free it.", |w| w.drill.open),
        ])
            .set(|w| {
                w.drill.turned = DRILL - steps(16.0);
                w.drill.jams = JAMS.len() as u8;
                w.drill.jammed = false;
                w.alarm = Some(steps(20.0));
                let heavy = w.puts(0);
                heavy.mind = Mind::Fight { seen: (SAFE + vec2(0.0, 0.7)).at_height(0.0), ago: 46 };
            })
            .points(&[first, |_| Some(SAFE.at_height(1.7))]),
        on("drill_case", &[
            Step::new("drill_took", "It is open. Hold {use} to take the case.", |w| (0..2).any(|seat| w.carries(seat).is_some())),
            Step::new("drill_away", "Bring it to the green square. On a page that is the way out, and both of you have to be there.", |w| {
                w.left().any(|(seat, player)| w.carries(seat).is_some() && within(w.page().exit, player.pos))
            }),
        ])
            .points(&[|_| Some(SAFE.at_height(1.7)), |_| Some(vec3(9.0, 24.5, 0.4))]),
    ],
};

const PAPERS: [Papers; 1] = [Papers { at: vec3(9.0, 8.0, 0.78), by: vec2(9.0, 9.1), name: "papers" }];

const FIRES: Course = Course {
    page: Page {
        way: Way::Loud,
        shut: true,
        roles: &[stays(Kind::Heavy, 1, &[stop(15.6, 15.0, WEST, ALWAYS)])],
        papers: &PAPERS,
        loot: Loot { count: 4, least: 2, name: "bag" },
        exit: Rect { x: 7.0, y: 23.0, w: 4.0, h: 3.0 },
        ..page(15, "FIRE AND BAGS", 32.0)
    },
    teaches: "Burn a box of papers and keep it alight, and carry bags out",
    with: false,
    kit: FIGHTS,
    spots: spots(15, 18.0, 32.0, &[(Room::Floor, [0.0, 0.0, 18.0, 32.0])]),
    build: |b| {
        b.stand([8.0, 7.4, 10.0, 8.6], 0.78, Stuff::Wood);
        b.stand([4.0, 12.0, 6.0, 13.0], 1.2, Stuff::Crate);
        b.stand([12.0, 12.0, 14.0, 13.0], 1.2, Stuff::Crate);
        area(b, [7.0, 23.0, 11.0, 26.0]);
    },
    boards: &[],
    scenes: &[
        on("fire_light", &[Step::new("fire_lit", "Papers to burn. Hold {use} at the box to set it alight. A charge beside it lights it as well, and does half the work.", |w| w.fires[0].lit)])
            .at(9.0, 18.0, NORTH),
        on("fire_keep", &[Step::new("fire_ash", "It burns by itself, but those who come stamp it out. Keep him off it. If it goes out, light it again: what has burnt stays burnt.", |w| w.fires[0].is_ash())])
            .set(|w| {
                w.fires[0].burnt = crate::fires::BURNS - steps(14.0);
                w.alarm = Some(steps(20.0));
                w.puts(0).mind = Mind::Fight { seen: PAPERS[0].foot(), ago: 46 };
            })
            .points(&[|w| if up(w) > 0 { first(w) } else { None }]),
        on("fire_bags", &[
            Step::new("fire_bag", "Some safes hold bags. Hold {use} at one to take it: one each at a time, and it slows you.", |w| (0..2).any(|seat| w.carries(seat).is_some()) || away(w) > 0),
            Step::new("fire_bags_out", "Bring it to the green square, and then the other one.", |w| away(w) >= 2),
        ])
            .at(9.0, 18.0, NORTH)
            .set(|w| {
                w.fires[0].burnt = crate::fires::BURNS;
                w.cases = vec![Case::Floor { at: vec3(5.0, 10.4, 0.0) }, Case::Floor { at: vec3(13.0, 10.4, 0.0) }];
            })
            .points(&[
                |w| lying(w).map(|at| at + vec3(0.0, 0.0, 0.6)),
                |w| if (0..2).any(|seat| w.carries(seat).is_some()) { Some(vec3(9.0, 24.5, 0.4)) } else { lying(w).map(|at| at + vec3(0.0, 0.0, 0.6)) },
            ]),
    ],
};

fn away(world: &World) -> usize {
    world.cases.iter().filter(|case| **case == Case::Away).count()
}

fn lying(world: &World) -> Option<Vec3> {
    world.cases.iter().find_map(|case| if let Case::Floor { at } = case { Some(*at) } else { None })
}

const NEST: Vec3 = vec3(12.0, -0.7, 5.6);

const COMERS: Course = Course {
    page: Page {
        way: Way::Loud,
        shut: true,
        roles: &[
            stays(Kind::Shield, 0, &[stop(12.0, 14.0, SOUTH, ALWAYS)]),
            stays(Kind::Plated, 1, &[stop(12.0, 12.0, SOUTH, ALWAYS)]),
        ],
        ..page(16, "THOSE WHO COME", 36.0)
    },
    teaches: "A shield, one in plates, a flash thrown at you, and a marksman",
    with: true,
    kit: FIGHTS,
    spots: Spots { nests: &[NEST], ..spots(16, 24.0, 36.0, &[(Room::Court, [0.0, 0.0, 24.0, 36.0])]) },
    build: |b| {
        for [x, y] in [[5.0, 21.0], [12.0, 24.0], [19.0, 21.0], [8.0, 16.0], [16.0, 16.0]] {
            b.stand([x - 1.0, y - 0.5, x + 1.0, y + 0.5], 1.2, Stuff::Crate);
        }
        b.stand([19.0, 9.0, 23.0, 9.6], 3.4, Stuff::Container(1));
    },
    boards: &[],
    scenes: &[
        on("comers_shield", &[Step::new("comers_shield_down", "A shield stops what comes from ahead. Shoot his head over it or his feet under it, go round, or throw a flash: then he drops it to the side.", |w| up(w) == 0)])
            .at(12.0, 34.3, NORTH)
            .set(|w| {
                w.alarm = Some(steps(20.0));
                w.puts(0);
                knows(w);
            })
            .points(&[first]),
        on("comers_plates", &[Step::new("comers_plates_down", "One in plates. From ahead little gets through. One of you draws him, and the other shoots the bright pack on his back.", |w| up(w) == 0)])
            .at(12.0, 34.3, NORTH)
            .set(|w| {
                w.alarm = Some(steps(20.0));
                w.puts(1);
                knows(w);
            })
            .points(&[first]),
        on("comers_flash", &[Step::new("comers_looked_away", "They throw flashes too. LOOK AWAY stands over one: turn your back on it before it goes, and you see on. One comes every few seconds.", |w| {
            // One has gone off, and whoever is looked at now sees.
            w.training.as_ref().is_some_and(|run| run.since > TOSSED + steps(2.0)) && !w.things.iter().any(Thing::is_theirs) && w.player(0).is_some_and(|player| player.blind == 0)
        })])
            .at(12.0, 30.0, NORTH)
            .each(|w| {
                let since = w.training.as_ref().map_or(0, |run| run.since);
                if since >= TOSSED && (since - TOSSED).is_multiple_of(steps(5.0)) {
                    let at = w.player(0).map_or(vec2(12.0, 30.0), |player| player.pos + Vec2::from_angle(player.heading) * 5.0);
                    let at = w.ground().pushed(at, 0.3, &w.leaves, true);
                    w.put_thing(Thing { gear: Gear::Flash, by: THEIRS, at: at.at_height(1.6), vel: vec3(0.0, 0.0, 2.0), age: 0, still: None, left: 1 });
                }
            }),
        on("comers_marksman", &[Step::new("comers_line_lost", "A marksman on the balcony. The red line drags behind who runs. Keep moving, shoot back, or get behind the blue steel box.", |w| {
            w.marksman.as_ref().is_none_or(|man| !man.is_up()) || w.left().any(|(_, player)| player.is_up() && player.pos.x > 18.6 && player.pos.y < 13.0 && player.pos.y > 9.6)
        })])
            .at(4.0, 26.0, NORTH)
            .set(|w| {
                w.waves = 9;
                w.marksman = Some(Marksman::new(0, w.ground().spots.nests, vec3(12.0, 20.0, 0.0), steps(3.0)));
            })
            .points(&[|w| Some(if w.tick / 90 % 2 == 0 { NEST + vec3(0.0, 0.0, 2.1) } else { vec3(21.0, 11.0, 0.6) })]),
    ],
};

/// Until the first flash comes, for the line about it to be read.
const TOSSED: u32 = steps(7.0);

const DOWN: Course = Course {
    page: Page { way: Way::Loud, shut: true, ..page(17, "BACK ON YOUR FEET", 28.0) },
    teaches: "Bring a friend back, and what is left to do when you are down",
    with: true,
    kit: Kit { gear: [Gear::Smoke, Gear::Flash], ..FIGHTS },
    spots: spots(17, 16.0, 28.0, &[(Room::Floor, [0.0, 0.0, 16.0, 28.0])]),
    build: |b| {
        b.stand([3.0, 13.0, 5.0, 14.0], 1.2, Stuff::Crate);
        b.stand([11.0, 13.0, 13.0, 14.0], 1.2, Stuff::Crate);
    },
    boards: &[(vec2(5.0, 18.0), SOUTH), (vec2(11.0, 18.0), SOUTH)],
    scenes: &[
        on("down_friend", &[Step::new("down_friend_up", "Your friend is down, and has forty seconds. Hold {use} beside them for three to bring them back.", all_up)])
            .at(8.0, 26.0, NORTH)
            .set(|w| falls(w, 1, vec2(8.0, 14.0)))
            .points(&[fallen])
            .fails(late),
        on("down_medkit", &[Step::new("down_medkit_up", "With a medkit on your belt it takes one second, and one medkit.", all_up)])
            .at(8.0, 26.0, NORTH)
            .with(Kit { gear: [Gear::Medkit, Gear::Smoke], ..FIGHTS })
            .set(|w| falls(w, 1, vec2(8.0, 14.0)))
            .points(&[fallen])
            .fails(late),
        on("down_you", &[Step::new("down_you_up", "Now it is you. In a moment you are on your knees: crawl, and shoot the boards with your sidearm until your friend is there. Alone, you get up once by yourself.", all_up)])
            .at(8.0, 24.0, NORTH)
            .set(|w| {
                falls(w, 0, vec2(8.0, 24.0));
                if let Some(friend) = w.players[1].as_mut() {
                    friend.pos = vec2(14.0, 4.0);
                }
            })
            .fails(late),
    ],
};

/// Puts a seat down at `at`, as a shot would have.
fn falls(world: &mut World, seat: usize, at: Vec2) {
    // One who has no friend here has no one to bring back.
    if seat == 1 && world.players[0].is_none() {
        return;
    }
    if let Some(player) = world.players[seat].as_mut() {
        player.pos = at;
        player.hurt_from = at;
        (player.health, player.down, player.hurt, player.fall) = (0.0, Some(BLEED), 0, 0.02);
    }
}

fn all_up(world: &World) -> bool {
    world.players.iter().flatten().all(Player::is_up)
}

fn late(world: &World) -> Option<&'static str> {
    world.players.iter().flatten().any(|player| player.lost).then_some("Too late.")
}

fn fallen(world: &World) -> Option<Vec3> {
    world.left().find(|(_, player)| player.down.is_some()).map(|(_, player)| player.over(0.8))
}

const POINTING: Course = Course {
    page: Page { roles: &[stays(Kind::Guard, 0, &[stop(9.0, 11.0, NORTH, ALWAYS)])], ..page(18, "POINT IT OUT", 30.0) },
    teaches: "Show the other what you see, and what Sable does with it when you are alone",
    with: true,
    kit: LIGHT,
    spots: Spots { bins: &[Spot { at: vec2(15.6, 12.0), z: 0.0, name: "crate" }], ..spots(18, 18.0, 30.0, &[(Room::Floor, [0.0, 0.0, 18.0, 30.0])]) },
    build: |b| {
        b.stand([15.0, 11.4, 16.2, 12.6], 1.1, Stuff::Crate);
        square(b, vec2(4.0, 20.0), YELLOW);
    },
    boards: &[],
    scenes: &[
        on("point_guard", &[
            Step::new("point_shown", "Look at the guard and press {point} to show him. While you aim {use} does the same. You both see him through walls for a while.", |w| w.pings.iter().flatten().any(|ping| ping.person.is_some()) || out(w)),
            Step::new("point_seen_to", "The other sees to him. Alone, that is Sable, who comes along and does what you point at. Wait, and keep still.", out),
        ])
            .at(9.0, 24.0, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[first, first])
            .fails(seen),
        on("point_place", &[Step::new("point_went", "Point at the yellow square. Sable goes there and waits, and does the same for a locked door, a fuse box, a safe or a body.", |w| {
            w.pings.iter().flatten().any(|ping| ping.person.is_none() && !ping.friend && ping.at.ground().distance(vec2(4.0, 20.0)) < 2.2)
        })])
            .at(9.0, 26.0, NORTH)
            .points(&[|_| Some(vec3(4.0, 20.0, 0.3))]),
        on("point_friend", &[Step::new("point_called", "Now point at your friend: come with me.", |w| w.pings.iter().flatten().any(|ping| ping.friend))])
            .points(&[|w| w.player(1).map(|friend| friend.pos.at_height(2.2))]),
    ],
};

const CLIMBING: Course = Course {
    page: Page {
        roles: &[stays(Kind::Guard, 0, &[stop_up(4.6, 12.4, 0.0, NORTH, ALWAYS)]), stays(Kind::Guard, 1, &[stop_up(14.0, 14.5, 4.0, NORTH, ALWAYS)])],
        ..page(19, "UP AND OVER", 44.0)
    },
    teaches: "Walls, ladders, ledges and ropes, how far one may fall, and who stands at an edge",
    with: false,
    kit: LIGHT,
    spots: spots(19, 20.0, 44.0, &[(Room::Court, [0.0, 0.0, 20.0, 44.0])]),
    build: |b| {
        b.stand([0.3, 35.85, 19.7, 36.15], 1.0, Stuff::Panel);
        b.stand([6.0, 29.4, 14.0, 31.9], 2.4, Stuff::Container(1));
        b.stand([0.3, 14.0, 19.7, 24.0], 4.0, Stuff::Panel);
        // What bars the way up there, but for the edge.
        b.base = 4.0;
        b.stand([9.8, 14.0, 10.1, 24.0], 3.0, Stuff::Fence);
        for x in [17.0, 18.0] {
            b.stand([x - 0.06, 14.4, x + 0.06, 14.52], 2.2, Stuff::Pole);
        }
        b.solid(vec3(16.94, 14.4, 2.1), vec3(18.06, 14.52, 2.22), Stuff::Pole);
        b.base = 0.0;
        b.upright(Grasp::Ladder, vec2(3.0, 24.0), vec2(0.0, 1.0), 0.0, 4.0);
        b.upright(Grasp::Pipe, vec2(7.0, 24.0), vec2(0.0, 1.0), 0.0, 4.0);
        b.ledge(vec2(0.8, 14.0), vec2(19.2, 14.0), vec2(0.0, -1.0), 4.0);
        b.rope(vec3(17.5, 14.4, 6.1), vec3(17.5, 3.4, 2.3));
        square(b, vec2(17.5, 2.0), YELLOW);
    },
    boards: &[],
    scenes: &[
        on("climb_wall", &[Step::new("climb_vaulted", "Before a low wall hold {use} to go over it. It works for any fence, crate or car no more than an arm over your head.", |w| w.left().any(|(_, player)| player.pos.y < 35.6))])
            .at(10.0, 42.3, NORTH)
            .points(&[|_| Some(vec3(10.0, 36.0, 1.2))]),
        on("climb_box", &[Step::new("climb_mounted", "Hold {use} at the blue box to get up on it.", |w| one(w, |player| player.z > 2.3 && !player.is_climbing()))])
            .points(&[|_| Some(vec3(10.0, 31.0, 2.6))]),
        on("climb_up", &[Step::new("climb_laddered", "Yellow rungs and brackets are for hands. Hold {use} at the ladder or the pipe, then walk forward to go up and back to go down. A pipe makes less noise, and no one takes a heavy bag up it.", |w| one(w, |player| player.z > 3.9 && player.is_standing() && !player.is_climbing()))])
            .points(&[|_| Some(vec3(3.0, 24.0, 4.4))]),
        on("climb_along", &[Step::new("climb_past", "The wire bars the way. Go to the far edge and hold {use} to hang from it. Go sideways by your hands until you are past, then {use} to get up.", |w| {
            one(w, |player| player.z > 3.9 && player.pos.x > 10.3 && player.is_standing() && !player.is_climbing())
        })])
            .points(&[|w| Some(vec3(if w.left().any(|(_, player)| player.pos.x > 10.3) { 12.0 } else { 8.6 }, 14.0, 4.2))]),
        on("climb_down", &[Step::new("climb_dropped", "Hang from the edge once more, and let go with {crouch}. A fall of three meters hurts no one. A longer one does, and is heard.", |w| one(w, |player| player.z < 0.2))])
            .points(&[|_| Some(vec3(13.0, 14.0, 4.2))]),
        on("climb_rope", &[Step::new("climb_slid", "The fast way out: hold {use} at the rope. Everyone near hears it.", |w| one(w, |player| player.z < 0.3 && player.pos.y < 6.0))])
            .at(14.6, 20.0, NORTH)
            .points(&[|_| Some(vec3(17.5, 14.4, 5.4))]),
        on("climb_leap", &[Step::new("climb_landed", "No one looks up much. Stand at the edge over the guard, look down at him, and hold {use} to drop on him.", out)])
            .at(4.6, 20.0, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[first])
            .fails(seen),
        on("climb_edge", &[Step::new("climb_pulled", "Whoever stands at an edge can go over it. From behind {use} pushes him. Or hang from the edge, come along it, and pull.", out)])
            .at(13.0, 21.6, NORTH)
            .set(|w| {
                w.puts(1);
            })
            .points(&[first])
            .fails(seen),
    ],
};

const YELLOW: u32 = 0xe0_b0_30;
const GREEN: u32 = 0x50_a0_60;

/// A square painted on the floor.
fn square(b: &mut Building, at: Vec2, color: u32) {
    let paint = |b: &mut Building, x: f32, y: f32, wide: f32, deep: f32| {
        let on = crate::place::Hung { at: vec3(at.x + x, at.y + y, 0.02), size: vec3(wide, deep, 0.02), kind: crate::place::Trim::Paint(color) };
        b.hung.push(on);
    };
    for side in [-0.85, 0.85] {
        paint(b, side, 0.0, 0.18, 1.88);
        paint(b, 0.0, side, 1.52, 0.18);
    }
}

/// The way out of a room, painted all over.
fn area(b: &mut Building, [x0, y0, x1, y1]: [f32; 4]) {
    b.hung.push(crate::place::Hung {
        at: vec3((x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.02),
        size: vec3(x1 - x0, y1 - y0, 0.02),
        kind: crate::place::Trim::Paint(GREEN),
    });
}

/// Tape across the floor.
fn tape(b: &mut Building, from: f32, to: f32, y: f32) {
    b.hung.push(crate::place::Hung { at: vec3((from + to) / 2.0, y, 0.02), size: vec3(to - from, 0.14, 0.02), kind: crate::place::Trim::Paint(YELLOW) });
}

/// Every room, in the order of the list.
pub static COURSES: [Course; COUNT] = [
    FIRST, RANGE, LOCKS, SIGHT, HANDS, ROCKS, GEAR_ROOM, CLOTHES, EYES, LUCK, GUNS_ROOM, TWINS, ALIVE, LOUD_GEAR, DRILL_ROOM, FIRES, COMERS, DOWN,
    POINTING, CLIMBING,
];
