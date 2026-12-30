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
        mark: "the target",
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
    Scene { at: None, back: None, kit: None, set: nothing, each: nothing, lesson: Lesson::new(name, always, steps), points: &[], fails: no }
}

impl Scene {
    /// Everything new, and the two at `x`, `y`.
    const fn at(mut self, x: f32, y: f32, heading: f32) -> Scene {
        self.at = Some((vec2(x, y), heading));
        self
    }

    /// Goes on from where the last one ended, and begins at `x`, `y` once more.
    const fn back(mut self, x: f32, y: f32, heading: f32) -> Scene {
        self.back = Some((vec2(x, y), heading));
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

/// The safe as it is `turned` steps into being drilled, for a scene that begins there.
fn drilled(world: &mut World, turned: u32, jams: u8) {
    if world.cases.is_empty() {
        world.cases = vec![Case::InSafe];
    }
    if !world.drill.on {
        (world.drill.on, world.drill.turned, world.drill.jams) = (true, turned, jams);
    }
}

/// Whether anyone the page put there is asleep or dead.
fn out(world: &World) -> bool {
    world.people.iter().any(|person| person.is_down())
}

/// What is wrong once someone is down who has to stay on their feet.
fn too_soon(world: &World) -> Option<&'static str> {
    if out(world) { Some("He has to stay on his feet for this.") } else { seen(world) }
}

/// Or dead, who only has to sleep.
fn killed(world: &World) -> Option<&'static str> {
    world.people.iter().any(Person::is_dead).then_some("He is dead. Just knock him out.")
}

/// Another of what the scene is about, for one who has wasted all there was.
fn refills(world: &mut World) {
    let things: Vec<Gear> = world.things.iter().map(|thing| thing.gear).collect();
    for player in world.players.iter_mut().flatten() {
        if player.belt[1].left == 0 && !things.contains(&player.belt[1].gear) {
            (player.belt[1].left, player.pick) = (1, 1);
        }
    }
}

/// Rounds enough to go on with, however many were shot.
fn supplies(world: &mut World) {
    for arm in world.both().flat_map(|player| &mut player.arms) {
        arm.spare = arm.spare.max(arm.gun().clip);
    }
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
    teaches: "Walk, run, crouch, open doors, and use the map",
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
        on("first_steps_walk", &[Step::new("first_steps_walked", "Walk to the yellow square: W A S D or the left stick. Look round with the mouse or the right stick. // Does the view turn too fast or too slow? {slower} and {faster} change it.", |w| there(w, vec2(7.0, 16.6), 1.1))])
            .at(7.0, 22.3, NORTH)
            .points(&[|_| Some(vec3(7.0, 16.6, 0.3))]),
        on("first_steps_run", &[Step::new("first_steps_ran", "Hold {run} and run to the next yellow square. // Guards hear you run from 6 meters away, and walk from 1.", |w| {
            w.left().any(|(_, player)| player.pos.distance(vec2(3.0, 11.4)) < 1.6 && player.speed() > RUN * 0.7)
        })])
            .back(7.0, 16.6, NORTH)
            .points(&[|_| Some(vec3(3.0, 11.4, 0.3))]),
        on("first_steps_crouch", &[Step::new("first_steps_crouched", "Press {crouch} to crouch. // You make no sound, and low things hide you. Press it again to stand up.", |w| {
            one(w, |player| player.crouch >= 1.0)
        })])
            .back(3.0, 11.4, NORTH),
        on("first_steps_door", &[Step::new("first_steps_through", "Walk through the door. // It opens by itself as you come close.", |w| w.left().any(|(_, player)| player.pos.y < 7.6))])
            .back(3.0, 11.4, NORTH)
            .points(&[|_| Some(vec3(7.0, 9.0, 1.4))]),
        on("first_steps_plan", &[Step::new("first_steps_read", "Hold {plan|reload} to see the map. // It shows rooms, locked doors, and everyone you or your partner can see. The game goes on while you look.", |w| {
            w.plans.iter().any(|held| *held >= plan::HELD)
        })])
            .back(7.0, 6.6, NORTH),
    ],
};

const RANGE: Course = Course {
    page: page(1, "THE RANGE", 28.0),
    teaches: "Aim, shoot, reload, switch guns, and pick one up",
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
        on("range_fire", &[Step::new("range_fired", "Hold {aim} to aim, then press {fire} to shoot. Knock down 3 boards.", |w| felled(w) >= 3)])
            .at(9.0, 26.3, NORTH)
            .each(supplies)
            .points(&[|_| Some(vec3(9.0, 11.0, 2.1))]),
        on("range_heads", &[Step::new("range_heads_hit", "Shoot 2 boards in the head. // One shot to the head stops anyone without armor. Aim first: shots from the hip go wide.", |w| {
            w.training.as_ref().is_some_and(|run| run.heads >= 2)
        })])
            .back(9.0, 26.3, NORTH)
            .each(supplies),
        on("range_reload", &[Step::new("range_reloaded", "Press {reload} to reload. // You have 2 rounds left. An empty gun also reloads when you pull the trigger.", |w| {
            one(w, |player| player.held().clip == player.held().gun().clip)
        })])
            .back(9.0, 26.3, NORTH)
            .each(supplies)
            .set(|w| {
                for player in w.both() {
                    let k = usize::from(player.arm);
                    player.arms[k].clip = 2;
                    player.reload = 0;
                }
            }),
        on("range_swap", &[Step::new("range_swapped", "Press {swap} to switch to your rifle, then knock down 2 boards with it. // {slot_1} takes out the long gun, {slot_2} the short one.", |w| {
            felled(w) >= 2 && one(w, |player| player.held().gun().is_long())
        })])
            .back(9.0, 26.3, NORTH)
            .each(supplies)
            .set(rifles),
        on("range_take", &[
            Step::new("range_took", "Go to a gun by the wall and hold {use} to take it. // It replaces one of yours. Guards who go down drop theirs too.", |w| one(w, took)),
            Step::new("range_tried", "Knock down a board with your new gun. // Walk over rounds to pick them up. Try the other guns too, if you like.", |w| {
                felled(w) >= 1 && one(w, took)
            }),
        ])
            .back(9.0, 26.3, NORTH)
            .each(supplies)
            .set(|w| {
                rifles(w);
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
/// A rifle for whoever has none, the short gun still in hand.
fn rifles(world: &mut World) {
    for player in world.both().filter(|player| player.arms.len() == 1) {
        player.arms.insert(0, Arm::new(RIFLE));
        player.arm = 1;
    }
}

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
        on("locks_pick", &[Step::new("locks_picked", "Stand at the door and hold {use} to pick the lock.", |w| !w.leaves[0].locked)])
            .at(6.0, 30.3, NORTH)
            .points(&[|_| Some(vec3(6.0, 25.0, 1.4))]),
        on("locks_gun", &[Step::new("locks_quick", "Hold {use} at the next locked door. // You carry a lock gun now. It works by itself, and opens a lock in half a second.", |w| !w.leaves[1].locked)])
            .back(6.0, 23.4, NORTH)
            .set(|w| {
                for player in w.both() {
                    player.belt[1] = Pouch::full(Gear::LockGun);
                }
            })
            .points(&[|_| Some(vec3(6.0, 19.0, 1.4))]),
        on("locks_latch", &[
            Step::new("locks_forced", "Stand at the window and hold {use} to unlatch it. // No one hears that.", |w| w.panes[0] != Pane::Shut),
            Step::new("locks_climbed", "Hold {use} again to climb through. // Guards only use doors, so a window is a quiet way in.", |w| w.left().any(|(_, player)| player.pos.y < 12.6)),
        ])
            .back(6.0, 17.4, NORTH)
            .points(&[|_| Some(vec3(6.0, 13.0, 1.6)), |_| Some(vec3(6.0, 13.0, 1.6))]),
        on("locks_break", &[Step::new("locks_broken", "Break this window: hold {gear}, look at the glass, and let go to throw a rock. // Shooting it works too. Guards hear glass break from 18 meters away.", |w| w.panes[1] == Pane::Broken)])
            .at(6.0, 11.4, NORTH)
            .points(&[|_| Some(vec3(6.0, 6.0, 1.6))])
            .fails(|w| (w.panes[1] == Pane::Up).then_some("You opened it quietly. Break this one.")),
        on("locks_through", &[Step::new("locks_out", "Hold {use} to climb through the broken window.", |w| w.left().any(|(_, player)| player.pos.y < 5.6))])
            .back(6.0, 11.4, NORTH)
            .set(|w| w.panes[1] = Pane::Broken)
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
    teaches: "What makes guards suspicious, and how to sneak past them",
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
        on("sight_noticed", &[Step::new("sight_seen", "Step over the yellow line and let the guard see you. // The sign at the bottom changes to STAFF ONLY. The arrow near the middle fills as he gets suspicious.", |w| surest(w) > TURNS)])
            .at(7.0, 34.3, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[|_| Some(vec3(7.0, 25.0, 0.3))])
            .fails(too_soon),
        on("sight_lost", &[Step::new("sight_hid", "Get out of his sight: back over the line, or behind the crates. // When the arrow is full he knows you, and calls for help.", |w| surest(w) < 0.12)])
            .fails(seen),
        on("sight_pass", &[Step::new("sight_past", "Get to the green square without being caught. Press {crouch} to hide behind the crates. // Move while he looks away, and wait while he looks your way.", |w| w.left().any(|(_, player)| player.pos.y < 5.6))])
            .at(2.4, 28.0, NORTH)
            .set(|w| {
                w.puts(1);
            })
            .points(&[|_| Some(vec3(2.4, 4.0, 0.3))])
            .fails(seen),
        on("sight_kit", &[Step::new("sight_showed", "Wait here and watch the arrow. // You carry a rifle now, and guards notice big weapons. In the contract book, SHOWS tells how much yours stand out.", |w| {
            w.training.as_ref().is_some_and(|run| run.since > steps(9.0)) && surest(w) > 0.25
        })])
            .at(7.0, 34.3, NORTH)
            .with(Kit { long: Some(RIFLE), side: 0, gear: [Gear::Ringer, Gear::Smoke], armor: Armor::None })
            .set(|w| {
                w.puts(2);
            })
            .points(&[first])
            .fails(too_soon),
    ],
};

const HANDS: Course = Course {
    page: Page { roles: &[stays(Kind::Guard, 0, &[stop(7.0, 12.0, NORTH, ALWAYS)]), stays(Kind::Guard, 1, &[stop(7.0, 13.0, SOUTH, ALWAYS)])], ..page(4, "TAKING OUT GUARDS", 26.0) },
    teaches: "Knock a guard out from behind, hide him, and shove one who has seen you",
    with: false,
    kit: LIGHT,
    spots: Spots { bins: &[Spot { at: vec2(12.4, 14.0), z: 0.0, name: "crate" }], ..spots(4, 14.0, 26.0, &[(Room::Floor, [0.0, 0.0, 14.0, 26.0])]) },
    build: |b| {
        b.stand([11.8, 13.3, 13.2, 14.7], 1.1, Stuff::Crate);
        b.stand([1.0, 8.0, 2.6, 9.6], 1.2, Stuff::Crate);
    },
    boards: &[],
    scenes: &[
        on("hands_sleep", &[Step::new("hands_slept", "Walk up behind the guard and hold {use} until he is out. // Do not run, or he hears you. Knocking a guard out costs you no pay.", asleep)])
            .at(7.0, 24.3, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[first])
            .fails(|w| killed(w).or_else(|| seen(w))),
        on("hands_hide", &[
            Step::new("hands_dragged", "Hold {use} beside him to grab him. // Whoever finds a body raises the alarm, so hide it.", |w| w.people.iter().any(|person| person.dragged.is_some())),
            Step::new("hands_hidden", "Drag him to the crate by the wall and hold {use} to hide him in it.", |w| w.people.iter().any(|person| person.hidden)),
        ])
            .back(7.0, 15.6, NORTH)
            .set(|w| {
                if w.people.is_empty() {
                    w.puts(0).put_down(false, vec2(7.0, 15.6));
                }
            })
            .points(&[first, |_| Some(vec3(12.4, 14.0, 1.4))]),
        on("hands_shove", &[Step::new("hands_shoved", "Run up to this guard and press {use} to shove him. Then hold {use} to knock him out. // He knows who you are. A shove stuns him for 2 seconds.", asleep)])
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
            .points(&[first])
            .fails(killed),
    ],
};

const ROCKS: Course = Course {
    page: Page {
        roles: &[stays(Kind::Guard, 2, &[stop(7.0, 12.0, SOUTH, ALWAYS)]), stays(Kind::Guard, 0, &[stop(7.0, 17.6, SOUTH, ALWAYS)])],
        ..page(5, "DISTRACTIONS", 30.0)
    },
    teaches: "Throw rocks to draw guards away or to stun them",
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
            Step::new("rock_thrown", "Hold {gear} to aim a rock into the corner, then let go to throw it. // A guard goes to see what made the noise. A marker shows which one.", |w| {
                w.people.iter().any(|person| person.lured > 0)
            }),
            Step::new("rock_past", "Go past him to the green square while he looks. // If he comes back, throw another rock.", |w| w.left().any(|(_, player)| player.pos.y < 7.5)),
        ])
            .at(7.0, 24.0, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[|_| Some(vec3(1.6, 17.4, 0.3)), |_| Some(vec3(7.0, 5.0, 0.3))])
            .fails(seen),
        on("rock_fill", &[Step::new("rock_filled", "Stand on the pile of stones to pick up rocks. // You can carry 5.", |w| one(w, |player| player.belt[0].left >= 3))])
            .at(8.0, 25.0, NORTH)
            .set(|w| {
                for player in w.both() {
                    player.belt[0].left = 0;
                }
            })
            .points(&[|_| Some(vec3(3.0, 23.0, 0.5))]),
        on("rock_head", &[Step::new("rock_hit", "Hold {gear}, aim at his head and let go. Then run up and hold {use}. // A rock to the head stuns him for 4 seconds, so you can knock him out from any side.", |w| {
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
            .fails(|w| if w.people.iter().any(|person| person.is_dead() || person.sleeps() && person.stoned == 0) { Some("That works too. Now do it with a rock.") } else { seen(w) }),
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
        ..page(7, "QUIET GEAR", 32.0)
    },
    teaches: "Ringer, smoke, flash, jammer and dart pistol",
    with: false,
    kit: LIGHT,
    spots: spots(7, 16.0, 32.0, &[(Room::Closed, [0.0, 0.0, 5.0, 21.0]), (Room::Floor, [0.0, 0.0, 16.0, 32.0])]),
    build: |b| {
        // A guard looks out on the way to the north through one gap.
        b.wall(false, 5.0, 0.3, 21.0, Stuff::Panel, &[(12.4, 15.6, Gap::Open)]);
        tape(b, 0.3, 4.85, 21.0);
        b.stand([11.0, 7.0, 15.7, 7.4], 2.4, Stuff::Crate);
        square(b, vec2(2.7, 5.0), GREEN);
    },
    boards: &[],
    scenes: &[
        on("gear_belt", &[Step::new("gear_picked", "Press {a} to take out the gear that helps most here. // It flashes at the bottom right. {slot_3} {slot_4} {slot_5} or the mouse wheel let you pick one yourself.", |w| {
            one(w, |player| player.pick == 1)
        })])
            .at(8.0, 23.0, NORTH)
            .set(|w| {
                w.puts(0);
            }),
        on("gear_ringer", &[Step::new("gear_answered", "Hold {gear} and let go to throw the ringer into a corner. // It is a phone. It rings until a guard comes to pick it up, and he stays there a while.", |w| {
            // One who stops a step short of it and looks about is as well out of the way.
            let comes = |person: &Person| {
                let near = w.things.iter().any(|thing| thing.is_ringing() && thing.at.ground().distance(person.pos) < 2.6);
                matches!(person.mind, Mind::Answer { .. }) || matches!(person.mind, Mind::Check { .. }) && near
            };
            w.people.iter().any(comes)
        })])
            .back(8.0, 23.0, NORTH)
            .set(|w| {
                in_hand(w);
                if w.people.is_empty() {
                    w.puts(0);
                }
            })
            .each(|w| {
                refills(w);
                // He never has enough of phones.
                w.people.iter_mut().for_each(|person| person.lured = 0);
            })
            .points(&[|_| Some(vec3(14.0, 20.0, 0.3))])
            .fails(too_soon),
        on("gear_smoke", &[Step::new("gear_smoked", "Throw smoke into the gap with {gear}. Then walk to the green square behind it. // A guard watches the gap. Give the smoke a moment to spread.", |w| {
            w.left().any(|(_, player)| player.pos.y < 6.6 && player.pos.x < 5.0) && one(w, |player| player.belt[1].left < 2)
        })])
            .at(2.7, 23.4, NORTH)
            .with(carrying(Gear::Smoke))
            .set(|w| {
                in_hand(w);
                w.puts(1);
            })
            .each(refills)
            .points(&[|w| Some(if w.clouds.is_empty() { vec3(5.0, 14.0, 0.6) } else { vec3(2.7, 5.0, 0.3) })])
            .fails(|w| {
                let by = w.left().any(|(_, player)| player.pos.y < 6.6) && !one(w, |player| player.belt[1].left < 2);
                if by { Some("That was quick. Now do it with the smoke.") } else { seen(w) }
            }),
        on("gear_flash", &[Step::new("gear_flashed", "Throw a flash between the two guards with {gear}, then look away. // Whoever looks at it is blind for 5 seconds, and cannot call for help.", |w| {
            w.people.iter().filter(|person| person.is_dazed()).count() > 1
        })])
            .at(8.0, 24.0, NORTH)
            .with(carrying(Gear::Flash))
            .set(|w| {
                in_hand(w);
                w.puts(2);
                w.puts(3);
            })
            .each(refills)
            .points(&[|_| Some(vec3(8.0, 16.4, 0.3))])
            .fails(|w| if out(w) { too_soon(w) } else { None }),
        on("gear_jammer", &[Step::new("gear_jammed", "Press {gear} to turn on the jammer. // A guard is calling for help. The jammer blocks every call for 20 seconds.", |w| w.jam > 0)])
            .at(2.7, 23.4, NORTH)
            .with(carrying(Gear::Jammer))
            .set(|w| {
                in_hand(w);
                let guard = w.puts(4);
                guard.mind = Mind::Fight { seen: guard.at(), ago: 0 };
                guard.calling = Some(steps(8.6));
            }),
        on("gear_dart", &[Step::new("gear_darted", "Hold {aim} and press {fire} to shoot him with a dart. // He is asleep after 3 breaths, without a sound. Darts do not go through armor.", |w| {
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
        ..page(8, "DISGUISES", 30.0)
    },
    teaches: "Take a guard's or a worker's clothes, and go where they may go",
    with: false,
    kit: LIGHT,
    spots: spots(8, 14.0, 30.0, &[(Room::Closed, [0.0, 0.0, 14.0, 16.0]), (Room::Floor, [0.0, 16.0, 14.0, 30.0])]),
    build: |b| {
        b.wall(true, 16.0, 0.3, 13.7, Stuff::Panel, &[(2.4, 5.6, Gap::Open)]);
        b.stand([12.0, 12.0, 13.4, 14.6], 1.2, Stuff::Crate);
        square(b, vec2(4.0, 4.0), GREEN);
    },
    boards: &[],
    scenes: &[
        on("clothes_guard", &[
            Step::new("clothes_worn", "Stand beside the guard on the floor and hold {swap} to put on his clothes.", |w| one(w, |player| player.wears == Some(Outfit::Guard))),
            Step::new("clothes_past", "Walk to the green square, but keep away from the other guard. // The sign says YOU PASS: GUARD. Guards may go anywhere, but from 2 steps away he sees that you are not one.", |w| {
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
            Step::new("clothes_staff_worn", "Put on the clothes of the man on the floor: hold {swap}. // Staff clothes work where the sign says STAFF ONLY, but not where it says PRIVATE.", |w| one(w, |player| player.wears == Some(Outfit::Staff))),
            Step::new("clothes_staff_past", "Walk past the guard to the green square again. // Keep your gun put away: no one of the staff carries one.", |w| w.left().any(|(_, player)| player.pos.y < 4.8)),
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
    page: Page { roles: &[stays(Kind::Guard, 0, &[stop(15.6, 5.0, WEST, ALWAYS)])], ..page(9, "CAMERAS AND LIGHTS", 32.0) },
    teaches: "Break a camera, or switch off all the lights",
    with: false,
    kit: LIGHT,
    spots: Spots {
        cameras: &[Mount { at: vec3(9.0, 14.5, 2.9), facing: SOUTH }],
        fuses: vec2(17.6, 24.0),
        fuses_out: vec2(-1.0, 0.0),
        stones: &[vec2(1.6, 27.0)],
        ..spots(9, 18.0, 32.0, &[(Room::Closed, [0.0, 0.0, 18.0, 22.0]), (Room::Floor, [0.0, 22.0, 18.0, 32.0])])
    },
    build: |b| {
        b.wall(true, 14.2, 0.3, 17.7, Stuff::Panel, &[(1.6, 4.4, Gap::Open), (13.6, 16.4, Gap::Open)]);
        tape(b, 0.3, 17.7, 22.0);
        square(b, vec2(3.0, 9.0), GREEN);
    },
    boards: &[],
    scenes: &[
        on("eyes_break", &[Step::new("eyes_broken", "Shoot the camera, or hit it with a rock. // A camera that sees you sends a guard to look.", |w| w.lenses.iter().any(|lens| lens.broken))])
            .at(9.0, 30.3, NORTH)
            .points(&[|_| Some(vec3(9.0, 14.5, 3.2))]),
        on("eyes_dark", &[
            Step::new("eyes_out", "Go to the box on the wall and hold {use} to switch off the lights.", |w| w.dark > 0),
            Step::new("eyes_past", "Get to the green square in the dark. // Cameras are blind now, and guards see less than half as far. One is on his way to the box, so use the other gap.", |w| {
                w.left().any(|(_, player)| player.pos.y < 10.6)
            }),
        ])
            .at(9.0, 30.3, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[|_| Some(vec3(17.6, 24.0, 1.6)), |_| Some(vec3(3.0, 9.0, 0.3))])
            .fails(|w| if w.lenses.iter().any(|lens| lens.broken) { Some("That works too. Now use the box on the wall.") } else { seen(w) }),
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
        ..page(10, "ACCIDENTS", 32.0)
    },
    teaches: "Poison, a falling lamp and a push: accidents pay more",
    with: false,
    kit: LIGHT,
    spots: Spots {
        edge: Some(vec2(12.0, 3.9)),
        lamp: vec2(8.0, 14.0),
        winch: vec2(3.0, 23.3),
        tin: Some(vec2(13.2, 22.0)),
        glass: Some(vec3(2.7, 15.4, 1.12)),
        ..spots(10, 16.0, 32.0, &[(Room::Court, [0.0, 3.3, 16.0, 9.0]), (Room::Floor, [0.0, 9.0, 16.0, 32.0]), (Room::Drop, [-90.0, -120.0, 160.0, 3.3])])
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
            Step::new("luck_tin", "Take the rat poison from the shelf: hold {use}. // A death that looks like an accident pays more.", |w| one(w, |player| player.poison) || w.traps.glass),
            Step::new("luck_poured", "Pour it into the glass on the bar: hold {use}. Do it while his back is turned.", |w| w.traps.glass || w.people.iter().any(|person| person.sick.is_some())),
            Step::new("luck_drunk", "Wait close by until he drinks it.", |w| w.people.iter().any(|person| person.is_dead())),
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
        on("luck_lamp", &[Step::new("luck_fell", "Hold {use} at the winch to drop the lamp on him. // He stands under it, on the other side of the wall. Shooting its chain works too.", |w| {
            w.people.iter().any(|person| person.is_dead() && person.mishap)
        })])
            .at(8.0, 30.3, NORTH)
            .set(|w| {
                w.puts(1);
            })
            .points(&[|_| Some(vec3(3.0, 23.3, 1.6))])
            .fails(plainly),
        on("luck_edge", &[Step::new("luck_pushed", "Walk up behind him and hold {use} to push him over the edge.", |w| {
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
    if world.people.iter().any(|person| person.is_dead() && !person.mishap) { Some("That looks like murder. Make it an accident.") } else { seen(world) }
}

const GUNS_ROOM: Course = Course {
    page: Page {
        roles: &[stays(Kind::Guard, 0, &[stop(3.4, 11.0, NORTH, ALWAYS)]), stays(Kind::Guard, 2, &[stop(10.6, 11.0, NORTH, ALWAYS)])],
        ..page(11, "COVERING NOISE", 28.0)
    },
    teaches: "Shoot while a loud noise covers it",
    with: false,
    kit: Kit { side: PISTOL, ..LIGHT },
    spots: Spots { guns: Some(steps(12.0)), ..spots(11, 14.0, 28.0, &[(Room::Court, [0.0, 0.0, 14.0, 28.0])]) },
    build: |b| {
        b.stand([5.6, 5.4, 8.4, 6.2], 2.2, Stuff::Crate);
    },
    boards: &[(vec2(7.0, 8.4), SOUTH)],
    scenes: &[
        on("guns_wait", &[Step::new("guns_covered", "Wait for the avalanche, then shoot the board while it rumbles. // No one hears a shot over that noise. The countdown is on the screen.", |w| felled(w) > 0)])
            .at(7.0, 20.0, NORTH)
            .set(|w| {
                w.puts(0);
                w.puts(1);
            })
            .each(supplies)
            .points(&[|_| Some(vec3(7.0, 8.4, 2.1))])
            .fails(|w| {
                let heard = w.people.iter().any(|person| matches!(person.mind, Mind::Check { .. } | Mind::Fight { .. }));
                heard.then_some("They heard that. Wait for the noise.")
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
        ..page(12, "TWO TARGETS", 26.0)
    },
    teaches: "Kill two targets before the second one can run",
    with: false,
    kit: LIGHT,
    spots: spots(12, 20.0, 26.0, &[(Room::Floor, [0.0, 0.0, 20.0, 26.0])]),
    build: |b| {
        b.wall(false, 10.0, 0.3, 14.0, Stuff::Panel, &[]);
        b.stand([1.0, 12.6, 2.4, 14.0], 1.2, Stuff::Crate);
        b.stand([17.6, 12.6, 19.0, 14.0], 1.2, Stuff::Crate);
    },
    boards: &[],
    scenes: &[
        on("twins_both", &[Step::new("twins_done", "Kill both targets, the second within 20 seconds of the first. // Then the other one hears of it and runs. With a friend, take one each. Alone, be quick: hold {use} from behind.", |w| {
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
                runs.then_some("The other one heard of it and ran. Be quicker.")
            }),
    ],
};

const ALIVE: Course = Course {
    page: Page {
        roles: &[stays(Kind::Mark, 8, &[stop(8.0, 13.0, NORTH, ALWAYS)])],
        alive: true,
        exit: Rect { x: 2.0, y: 20.0, w: 4.0, h: 3.0 },
        refuge: vec2(13.6, 2.4),
        ..page(13, "TAKEN ALIVE", 32.0)
    },
    teaches: "Knock out a target and bring them back alive",
    with: false,
    kit: LIGHT,
    spots: spots(13, 16.0, 32.0, &[(Room::Floor, [0.0, 0.0, 16.0, 32.0])]),
    build: |b| {
        b.stand([11.0, 16.0, 12.6, 17.4], 1.2, Stuff::Crate);
        area(b, [2.0, 20.0, 6.0, 23.0]);
    },
    boards: &[],
    scenes: &[
        on("alive_sleep", &[
            Step::new("alive_slept", "Walk up behind her and hold {use} to knock her out. // She is wanted alive. A dart works too, but any other gun ruins it.", |w| w.people[0].sleeps()),
            Step::new("alive_held", "Hold {use} beside her to grab her.", |w| w.people[0].dragged.is_some() || w.tally.mark),
            Step::new("alive_brought", "Drag her to the green square. // You cannot shoot while you drag. With a friend, the other one keeps watch.", |w| w.tally.mark),
        ])
            .at(8.0, 26.0, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[first, first, |_| Some(vec3(4.0, 21.5, 0.4))])
            .fails(seen),
        on("alive_run", &[Step::new("alive_caught", "Run after her: hold {run}, and hold {use} once you reach her. // She has seen you, but you are faster.", |w| w.people[0].sleeps())])
            .at(8.0, 24.0, NORTH)
            .set(|w| {
                let to = crate::minds::refuge(w.page());
                w.puts(0).mind = Mind::Flee { to };
            })
            .points(&[first]),
    ],
};

const LOUD_GEAR: Course = Course {
    page: Page { way: Way::Loud, shut: true, ..page(14, "LOUD GEAR", 30.0) },
    teaches: "Explosives, medkits and extra rounds",
    with: false,
    kit: FIGHTS,
    spots: spots(14, 16.0, 30.0, &[(Room::Floor, [0.0, 0.0, 16.0, 30.0])]),
    build: |b| {
        b.wall(true, 18.0, 0.3, 15.7, Stuff::Panel, &[(7.4, 8.6, Gap::Leaf("way on", true))]);
        b.stand([2.0, 21.6, 4.0, 22.6], 1.2, Stuff::Crate);
        b.stand([12.0, 21.6, 14.0, 22.6], 1.2, Stuff::Crate);
    },
    boards: &[],
    scenes: &[
        on("loud_charge", &[
            Step::new("loud_set", "Stand at the door and press {gear} to put a charge on it.", |w| {
                // Where it can do the door something.
                w.leaves[0].gone || w.things.iter().any(|thing| thing.gear == Gear::Charge && thing.at.ground().distance(vec2(8.0, 18.0)) < 1.9)
            }),
            Step::new("loud_blown", "Step back 5 meters, then press {gear} again to blow it up.", |w| w.leaves[0].gone),
        ])
            .at(8.0, 28.3, NORTH)
            .with(Kit { gear: [Gear::Charge, Gear::Medkit], ..FIGHTS })
            .set(in_hand)
            .each(refills)
            .points(&[|_| Some(vec3(8.0, 18.0, 1.4)), |_| Some(vec3(8.0, 25.0, 0.3))]),
        on("loud_medkit", &[Step::new("loud_mended", "Press {gear} to use the medkit. // It heals whichever of you is hurt worse. You also heal by yourself after 5 seconds without a hit.", |w| {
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
            Step::new("loud_bag", "Press {gear} to put down the bag of rounds. // You are almost out.", |w| w.things.iter().any(|thing| thing.gear == Gear::Rounds) || one(w, full)),
            Step::new("loud_filled", "Hold {use} at the bag to fill up. // It is good for 4 refills, for the two of you together.", |w| one(w, full)),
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
        ..page(15, "THE DRILL", 32.0)
    },
    teaches: "Drill a safe, keep the drill going, and get the case out",
    with: false,
    kit: Kit { gear: [Gear::Charge, Gear::Medkit], ..FIGHTS },
    spots: Spots { safe: SAFE, ..spots(15, 18.0, 32.0, &[(Room::Floor, [0.0, 0.0, 18.0, 32.0])]) },
    build: |b| {
        b.stand([8.4, 5.5, 9.6, 6.5], 1.5, Stuff::Safe);
        b.stand([4.4, 11.0, 6.4, 12.0], 1.2, Stuff::Crate);
        b.stand([11.8, 11.0, 13.8, 12.0], 1.2, Stuff::Crate);
        area(b, [7.0, 23.0, 11.0, 26.0]);
    },
    boards: &[],
    scenes: &[
        on("drill_set", &[Step::new("drill_on", "Hold {use} at the safe to start the drill. // It runs by itself for almost a minute, and guards hear it.", |w| w.drill.on)])
            .at(9.0, 18.0, NORTH)
            .set(|w| w.cases = vec![Case::InSafe])
            .points(&[|_| Some(SAFE.at_height(1.7))]),
        on("drill_jam", &[
            Step::new("drill_jams", "Wait for the drill to jam. // It jams twice on the way, and stands still until you fix it.", |w| w.drill.jams > 0),
            Step::new("drill_freed", "Hold {use} at the drill to fix it.", |w| w.drill.jams > 0 && !w.drill.jammed),
        ])
            .back(9.0, 18.0, NORTH)
            .set(|w| {
                drilled(w, 0, 0);
                w.drill.turned = JAMS[0] - steps(4.0);
            })
            .points(&[|_| Some(SAFE.at_height(1.7)), |_| Some(SAFE.at_height(1.7))]),
        on("drill_charge", &[Step::new("drill_blown", "Press {gear} to put a charge on the safe, step back, and press {gear} again. // That saves 15 seconds of drilling.", |w| w.drill.blown)])
            .back(9.0, 18.0, NORTH)
            .set(|w| {
                drilled(w, JAMS[0], 1);
                in_hand(w);
            })
            // The drill leaves something for the charge to do.
            .each(|w| {
                refills(w);
                if !w.drill.blown {
                    w.drill.turned = w.drill.turned.min(JAMS[1] - 2);
                }
            })
            .points(&[|_| Some(SAFE.at_height(1.7))]),
        on("drill_guard", &[
            Step::new("drill_kept", "Shoot the guard before he reaches the drill. // They always go for it, to stop it.", |w| up(w) == 0),
            Step::new("drill_through", "Keep the drill going until the safe opens. // If it jams, hold {use} to fix it.", |w| w.drill.open),
        ])
            .back(9.0, 18.0, NORTH)
            .set(|w| {
                drilled(w, 0, 0);
                w.drill.turned = DRILL - steps(16.0);
                w.drill.jams = JAMS.len() as u8;
                w.drill.jammed = false;
                w.alarm = Some(steps(20.0));
                let foot = w.drill_foot();
                let heavy = w.puts(0);
                heavy.mind = Mind::Fight { seen: foot, ago: 46 };
            })
            .points(&[first, |_| Some(SAFE.at_height(1.7))]),
        on("drill_case", &[
            Step::new("drill_took", "Hold {use} at the safe to take the case.", |w| (0..2).any(|seat| w.carries(seat).is_some())),
            Step::new("drill_away", "Carry the case to the green square. // In a contract that is the way out, and you both have to be there.", |w| {
                w.left().any(|(seat, player)| w.carries(seat).is_some() && within(w.page().exit, player.pos))
            }),
        ])
            .back(9.0, 18.0, NORTH)
            .set(|w| {
                drilled(w, DRILL, JAMS.len() as u8);
                w.drill.open = true;
            })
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
        ..page(16, "FIRE AND BAGS", 32.0)
    },
    teaches: "Burn papers, and carry bags to the exit",
    with: false,
    kit: FIGHTS,
    spots: spots(16, 18.0, 32.0, &[(Room::Floor, [0.0, 0.0, 18.0, 32.0])]),
    build: |b| {
        b.stand([8.0, 7.4, 10.0, 8.6], 0.78, Stuff::Wood);
        b.stand([4.0, 12.0, 6.0, 13.0], 1.2, Stuff::Crate);
        b.stand([12.0, 12.0, 14.0, 13.0], 1.2, Stuff::Crate);
        area(b, [7.0, 23.0, 11.0, 26.0]);
    },
    boards: &[],
    scenes: &[
        on("fire_light", &[Step::new("fire_lit", "Hold {use} at the box to set it on fire. // A charge beside it works too, and burns half of it at once.", |w| w.fires[0].lit)])
            .at(9.0, 18.0, NORTH),
        on("fire_keep", &[Step::new("fire_ash", "Keep the guard away from the fire until it has burnt down. // If he puts it out, light it again. What has burnt stays burnt.", |w| w.fires[0].is_ash())])
            .back(9.0, 18.0, NORTH)
            .set(|w| {
                w.fires[0].lit = true;
                w.fires[0].burnt = crate::fires::BURNS - steps(14.0);
                w.alarm = Some(steps(20.0));
                w.puts(0).mind = Mind::Fight { seen: PAPERS[0].foot(), ago: 46 };
            })
            .points(&[|w| if up(w) > 0 { first(w) } else { None }]),
        on("fire_bags", &[
            Step::new("fire_bag", "Hold {use} at the safe to take a bag. // You can carry one at a time, and it slows you down.", |w| (0..2).any(|seat| w.carries(seat).is_some()) || away(w) > 0),
            Step::new("fire_bags_out", "Carry both bags to the green square, one after the other.", |w| away(w) >= 2),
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
        ..page(17, "TOUGH GUARDS", 36.0)
    },
    teaches: "Shields, heavy armor, flashes and snipers",
    with: true,
    kit: FIGHTS,
    spots: Spots { nests: &[NEST], ..spots(17, 24.0, 36.0, &[(Room::Court, [0.0, 0.0, 24.0, 36.0])]) },
    build: |b| {
        for [x, y] in [[5.0, 21.0], [12.0, 24.0], [19.0, 21.0], [8.0, 16.0], [16.0, 16.0]] {
            b.stand([x - 1.0, y - 0.5, x + 1.0, y + 0.5], 1.2, Stuff::Crate);
        }
        b.stand([19.0, 9.0, 23.0, 9.6], 3.4, Stuff::Container(1));
    },
    boards: &[],
    scenes: &[
        on("comers_shield", &[Step::new("comers_shield_down", "Take down the guard with the shield. // It stops shots from the front. Hit his head over it or his feet under it, get behind him, or throw a flash.", |w| up(w) == 0)])
            .at(12.0, 34.3, NORTH)
            .set(|w| {
                w.alarm = Some(steps(20.0));
                w.puts(0);
                knows(w);
            })
            .points(&[first]),
        on("comers_plates", &[Step::new("comers_plates_down", "Take down the guard in heavy armor. // His weak spot is the bright pack on his back. One of you keeps him busy, and the other goes behind him.", |w| up(w) == 0)])
            .at(12.0, 34.3, NORTH)
            .set(|w| {
                w.alarm = Some(steps(20.0));
                w.puts(1);
                knows(w);
            })
            .points(&[first]),
        on("comers_flash", &[Step::new("comers_looked_away", "When LOOK AWAY comes up, turn your back to it. // Guards throw flashes too. Here one comes every few seconds.", |w| {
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
        on("comers_marksman", &[Step::new("comers_line_lost", "Lose the red line: keep running, or hide behind the blue steel box. // A sniper on the balcony has you in his sights. You can shoot back too.", |w| {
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
    page: Page { way: Way::Loud, shut: true, ..page(18, "BACK ON YOUR FEET", 28.0) },
    teaches: "Get a friend back up, and what to do when you are down",
    with: true,
    kit: Kit { gear: [Gear::Smoke, Gear::Flash], ..FIGHTS },
    spots: spots(18, 16.0, 28.0, &[(Room::Floor, [0.0, 0.0, 16.0, 28.0])]),
    build: |b| {
        b.stand([3.0, 13.0, 5.0, 14.0], 1.2, Stuff::Crate);
        b.stand([11.0, 13.0, 13.0, 14.0], 1.2, Stuff::Crate);
    },
    boards: &[(vec2(5.0, 18.0), SOUTH), (vec2(11.0, 18.0), SOUTH)],
    scenes: &[
        on("down_friend", &[Step::new("down_friend_up", "Hold {use} beside your friend to get them back up. // That takes 3 seconds. After 40 seconds on the floor they are out.", all_up)])
            .at(8.0, 26.0, NORTH)
            .set(|w| falls(w, 1, vec2(8.0, 14.0)))
            .points(&[fallen])
            .fails(late),
        on("down_medkit", &[Step::new("down_medkit_up", "Hold {use} beside your friend again. // You have a medkit now, so it takes 1 second, and one medkit.", all_up)])
            .at(8.0, 26.0, NORTH)
            .with(Kit { gear: [Gear::Medkit, Gear::Smoke], ..FIGHTS })
            .set(|w| falls(w, 1, vec2(8.0, 14.0)))
            .points(&[fallen])
            .fails(late),
        on("down_you", &[Step::new("down_you_up", "You are down. Shoot the boards until your friend gets you up. // You can crawl and use your sidearm. When you play alone, you get up by yourself once.", all_up)])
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
    page: Page { roles: &[stays(Kind::Guard, 0, &[stop(9.0, 11.0, NORTH, ALWAYS)])], ..page(19, "MARKING TARGETS", 30.0) },
    teaches: "Mark things for your partner, or tell Sable what to do",
    with: true,
    kit: LIGHT,
    spots: Spots { bins: &[Spot { at: vec2(15.6, 12.0), z: 0.0, name: "crate" }], ..spots(19, 18.0, 30.0, &[(Room::Floor, [0.0, 0.0, 18.0, 30.0])]) },
    build: |b| {
        b.stand([15.0, 11.4, 16.2, 12.6], 1.1, Stuff::Crate);
        square(b, vec2(4.0, 20.0), YELLOW);
    },
    boards: &[],
    scenes: &[
        on("point_guard", &[
            Step::new("point_shown", "Look at the guard and press {point|use} to mark him. // You both see him through walls for a while. While you aim, {use} does the same.", |w| w.pings.iter().flatten().any(|ping| ping.person.is_some()) || out(w)),
            Step::new("point_seen_to", "Wait and keep still: your partner takes care of him. // When you play alone that is Sable, who does what you point at.", out),
        ])
            .at(9.0, 24.0, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[first, first])
            .fails(seen),
        on("point_place", &[Step::new("point_went", "Look at the yellow square and press {point|use}. // Sable goes there and waits. That works on locked doors, fuse boxes, safes and bodies too.", |w| {
            w.pings.iter().flatten().any(|ping| ping.person.is_none() && !ping.friend && ping.at.ground().distance(vec2(4.0, 20.0)) < 2.2)
        })])
            .at(9.0, 26.0, NORTH)
            .points(&[|_| Some(vec3(4.0, 20.0, 0.3))]),
        on("point_friend", &[Step::new("point_called", "Look at your partner and press {point|use} to call them over.", |w| {
            // One who is all alone has no one to call.
            w.player(1).is_none() || w.pings.iter().flatten().any(|ping| ping.friend)
        })])
            .back(9.0, 26.0, NORTH)
            .points(&[|w| w.player(1).map(|friend| friend.pos.at_height(2.2))]),
    ],
};

const CLIMBING: Course = Course {
    page: Page {
        roles: &[stays(Kind::Guard, 0, &[stop_up(4.6, 12.4, 0.0, NORTH, ALWAYS)]), stays(Kind::Guard, 1, &[stop_up(14.0, 14.5, 4.0, NORTH, ALWAYS)])],
        ..page(6, "UP AND OVER", 44.0)
    },
    teaches: "Climb walls, ladders, pipes and ledges, and surprise a guard from above",
    with: false,
    kit: LIGHT,
    spots: spots(6, 20.0, 44.0, &[(Room::Court, [0.0, 0.0, 20.0, 44.0])]),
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
        on("climb_wall", &[Step::new("climb_vaulted", "Hold {use} at the low wall to go over it. // This works on fences, crates and cars too, up to a little over your head.", |w| w.left().any(|(_, player)| player.pos.y < 35.6))])
            .at(10.0, 42.3, NORTH)
            .points(&[|_| Some(vec3(10.0, 36.0, 1.2))]),
        on("climb_box", &[Step::new("climb_mounted", "Hold {use} at the big blue box to climb on top of it.", |w| one(w, |player| player.z > 2.3 && !player.is_climbing()))])
            .back(10.0, 34.0, NORTH)
            .points(&[|_| Some(vec3(10.0, 31.0, 2.6))]),
        on("climb_up", &[Step::new("climb_laddered", "Hold {use} at the ladder or the pipe, then walk forward to climb. // Yellow parts are for climbing. Walk back to go down. A pipe is quieter than a ladder.", |w| one(w, |player| player.z > 3.9 && player.is_standing() && !player.is_climbing()))])
            .back(5.0, 27.4, NORTH)
            .points(&[|_| Some(vec3(3.0, 24.0, 4.4))]),
        on("climb_along", &[Step::new("climb_past", "Hold {use} at the far edge to hang from it. Move sideways past the wire, then hold {use} to get up.", |w| {
            one(w, |player| player.z > 3.9 && player.pos.x > 10.3 && player.is_standing() && !player.is_climbing())
        })])
            .back(6.0, 21.0, NORTH)
            .fails(dropped)
            .points(&[|w| Some(vec3(if w.left().any(|(_, player)| player.pos.x > 10.3) { 12.0 } else { 8.6 }, 14.0, 4.2))]),
        on("climb_down", &[Step::new("climb_dropped", "Hang from the edge again and press {crouch} to let go. // A fall of 3 meters does not hurt you. A longer one does, and guards hear it.", |w| one(w, |player| player.z < 0.2 && player.pos.y < 14.0))])
            .back(13.0, 21.0, NORTH)
            .points(&[|_| Some(vec3(13.0, 14.0, 4.2))]),
        on("climb_rope", &[Step::new("climb_slid", "Hold {use} at the rope to slide down it. // It is fast, but everyone near hears it.", |w| one(w, |player| player.z < 0.3 && player.pos.y < 6.0))])
            .at(14.6, 20.0, NORTH)
            .points(&[|_| Some(vec3(17.5, 14.4, 5.4))]),
        on("climb_leap", &[Step::new("climb_landed", "Go to the edge above the guard, look down at him and hold {use} to drop on him. // Guards rarely look up.", out)])
            .at(4.6, 20.0, NORTH)
            .set(|w| {
                w.puts(0);
            })
            .points(&[first])
            .fails(seen),
        on("climb_edge", &[Step::new("climb_pulled", "Walk up behind the guard at the edge and hold {use} to push him off. // You can also hang from the edge beside him and pull him over.", out)])
            .at(13.0, 21.6, NORTH)
            .set(|w| {
                w.puts(1);
            })
            .points(&[first])
            .fails(|w| if out(w) { None } else { dropped(w).or_else(|| seen(w)) }),
    ],
};

/// Down in the yard behind the block, where no way leads up again.
fn dropped(world: &World) -> Option<&'static str> {
    one(world, |player| player.z < 0.2 && player.pos.y < 14.0 && player.is_standing()).then_some("You dropped down too soon.")
}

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
    FIRST, RANGE, LOCKS, SIGHT, HANDS, ROCKS, CLIMBING, GEAR_ROOM, CLOTHES, EYES, LUCK, GUNS_ROOM, TWINS, ALIVE, LOUD_GEAR, DRILL_ROOM, FIRES, COMERS, DOWN,
    POINTING,
];
