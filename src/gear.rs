//! What the two carry: the guns, the gear for a belt, armor, and the kits made of
//! them. What it does to others is `lib.rs`'s and `things.rs`'s.
//!
//! One number sets what a kit costs, its bulk: a guest shows it, so guards look
//! twice, and a runner feels it. So one table serves quiet pages and loud ones.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::Hold;
use crate::pages::Way;
use crate::people::steps;

/// The rounds a gun takes. Rounds picked up go into any gun that takes their kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounds {
    Small,
    Big,
    Darts,
}

/// A gun, and what it does.
#[derive(Clone, Copy, Debug)]
pub struct Gun {
    pub name: &'static str,
    /// The solid of it in `assets/people.mesh`.
    pub solid: &'static str,
    pub hold: Hold,
    pub rounds: Rounds,
    pub clip: u16,
    /// The clips one begins with, the one in the gun with them.
    pub clips: u16,
    /// Steps between shots, and whether it goes on while the trigger is held.
    pub every: u32,
    pub auto: bool,
    /// What a shot does, how many fly at once, and whether one goes through a body
    /// into the next.
    pub damage: f32,
    pub pellets: u8,
    pub pierces: bool,
    /// How far a shot strays, in radians: aimed, and from the hip.
    pub strays: (f32, f32),
    /// How far a shot kicks the view up.
    pub kick: f32,
    /// How long a reload takes, a round at a time where `singly`.
    pub reload: u32,
    pub singly: bool,
    /// How far it is heard, in meters.
    pub heard: f32,
    /// How much nearer it brings what is aimed at, in radians off the view.
    pub zoom: f32,
    pub bulk: u8,
    /// What is good and bad about it, in a line.
    pub says: &'static str,
}

impl Gun {
    pub fn is_long(&self) -> bool {
        self.hold == Hold::Rifle
    }

    /// Whether it puts out and does not kill.
    pub fn is_dart(&self) -> bool {
        self.rounds == Rounds::Darts
    }
}

const QUIET_PISTOL: Gun = Gun {
    name: "quiet pistol",
    solid: "pistol_quiet",
    hold: Hold::Pistol,
    rounds: Rounds::Small,
    clip: 8,
    clips: 3,
    every: 16,
    auto: false,
    damage: 48.0,
    pellets: 1,
    pierces: false,
    strays: (0.004, 0.035),
    kick: 0.014,
    reload: steps(1.6),
    singly: false,
    heard: 6.0,
    zoom: 0.28,
    bulk: 1,
    says: "Heard a room away.",
};

/// Every gun, by its number: a guard's is 1 and a heavy's 2.
pub const GUNS: [Gun; 8] = [
    QUIET_PISTOL,
    Gun { name: "pistol", solid: "pistol", clip: 12, clips: 4, every: 11, damage: 42.0, heard: 45.0, says: "Quick and loud.", ..QUIET_PISTOL },
    Gun {
        name: "rifle",
        solid: "rifle",
        hold: Hold::Rifle,
        rounds: Rounds::Big,
        clip: 30,
        clips: 5,
        every: 6,
        auto: true,
        damage: 34.0,
        strays: (0.009, 0.05),
        kick: 0.007,
        reload: steps(2.1),
        heard: 60.0,
        bulk: 5,
        says: "Good at all it does, and known for a street around.",
        ..QUIET_PISTOL
    },
    Gun {
        name: "shotgun",
        solid: "shotgun",
        hold: Hold::Rifle,
        rounds: Rounds::Big,
        clip: 8,
        clips: 6,
        every: 40,
        damage: 21.0,
        pellets: 8,
        strays: (0.034, 0.055),
        kick: 0.05,
        reload: steps(0.45),
        singly: true,
        heard: 60.0,
        zoom: 0.2,
        bulk: 5,
        says: "Clears a doorway. Little use across a hall.",
        ..QUIET_PISTOL
    },
    Gun {
        name: "quiet carbine",
        solid: "carbine",
        hold: Hold::Rifle,
        clip: 25,
        clips: 5,
        every: 7,
        auto: true,
        damage: 23.0,
        strays: (0.012, 0.05),
        kick: 0.006,
        reload: steps(1.9),
        heard: 9.0,
        bulk: 3,
        says: "Quiet and quick, and light on armor.",
        ..QUIET_PISTOL
    },
    Gun {
        name: "long rifle",
        solid: "long_rifle",
        hold: Hold::Rifle,
        rounds: Rounds::Big,
        clip: 5,
        clips: 5,
        every: 58,
        damage: 190.0,
        pierces: true,
        strays: (0.0008, 0.09),
        kick: 0.06,
        reload: steps(2.7),
        heard: 75.0,
        zoom: 0.62,
        bulk: 6,
        says: "One shot, one body, and the one behind.",
        ..QUIET_PISTOL
    },
    Gun {
        name: "revolver",
        solid: "revolver",
        clip: 6,
        clips: 5,
        every: 24,
        damage: 95.0,
        strays: (0.005, 0.05),
        kick: 0.045,
        reload: steps(2.4),
        heard: 55.0,
        bulk: 2,
        says: "Six hard hits, then a long wait.",
        ..QUIET_PISTOL
    },
    Gun {
        name: "dart pistol",
        solid: "dart_pistol",
        rounds: Rounds::Darts,
        clip: 2,
        clips: 4,
        every: 30,
        damage: 0.0,
        strays: (0.003, 0.03),
        kick: 0.008,
        reload: steps(1.7),
        heard: 2.5,
        says: "Puts them out in three breaths. No one dies. Armor stops it.",
        ..QUIET_PISTOL
    },
];

pub const PISTOL: u8 = 1;
pub const RIFLE: u8 = 2;
pub const LONG_RIFLE: u8 = 5;
pub const REVOLVER: u8 = 6;
/// The guns of each place in a kit, in the order they are offered. No long gun is
/// one of the choices.
pub const LONGS: [Option<u8>; 5] = [None, Some(4), Some(RIFLE), Some(3), Some(5)];
pub const SIDES: [u8; 4] = [0, 7, PISTOL, 6];

/// How long one who took a dart stands yet.
pub const DROWSY: u32 = steps(2.6);

/// A gun someone carries, or that lies on the floor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arm {
    /// Which of [`GUNS`].
    pub gun: u8,
    pub clip: u16,
    pub spare: u16,
}

impl Arm {
    pub fn new(gun: u8) -> Arm {
        let (clip, clips) = (GUNS[gun as usize].clip, GUNS[gun as usize].clips);
        Arm { gun, clip, spare: clip * (clips - 1) }
    }

    pub fn gun(&self) -> &'static Gun {
        &GUNS[self.gun as usize % GUNS.len()]
    }

    /// The most rounds it is carried with, over those in it.
    pub fn most(&self) -> u16 {
        self.gun().clip * self.gun().clips
    }

    /// Takes what it has room for of `rounds`, and says what is left of them.
    pub fn take(&mut self, rounds: u16) -> u16 {
        let more = self.most().saturating_sub(self.spare).min(rounds);
        self.spare += more;
        rounds - more
    }
}

/// What a belt holds beside the guns. Rocks are free: the ground has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gear {
    Rock,
    Ringer,
    Smoke,
    Flash,
    Charge,
    Medkit,
    Rounds,
    Jammer,
    LockGun,
}

/// What a piece of gear is, for the belt and for the book.
#[derive(Clone, Copy, Debug)]
pub struct GearFacts {
    pub gear: Gear,
    pub name: &'static str,
    /// How many a place on the belt holds; 0 for a tool that is never used up.
    pub count: u8,
    pub bulk: u8,
    pub says: &'static str,
}

const fn facts(gear: Gear, name: &'static str, count: u8, bulk: u8, says: &'static str) -> GearFacts {
    GearFacts { gear, name, count, bulk, says }
}

/// All of it, in the order the book offers it; the rock, which it does not, first.
pub const GEAR: [GearFacts; 9] = [
    facts(Gear::Rock, "rock", 3, 0, "The nearest guard goes to see what fell. Breaks glass, and heads."),
    facts(Gear::Ringer, "ringer", 2, 1, "A phone that rings where it lands until a guard comes to answer it."),
    facts(Gear::Smoke, "smoke", 2, 1, "No one sees through it for nine seconds. Nor do you."),
    facts(Gear::Flash, "flash", 3, 1, "Those who face it see nothing for a while, and call no one."),
    facts(Gear::Charge, "charge", 2, 2, "Set it, stand back, press again. Doors, safes and people."),
    facts(Gear::Medkit, "medkit", 2, 1, "Mends the worse off of the two, and brings a friend back quickly."),
    facts(Gear::Rounds, "rounds", 1, 2, "A bag to set down. Each of you fills up from it twice."),
    facts(Gear::Jammer, "jammer", 1, 1, "No call gets out for 20 seconds, and no one more sets out."),
    facts(Gear::LockGun, "lock gun", 0, 1, "Locks in half a second, and jammed drills too."),
];

impl Gear {
    pub fn facts(self) -> &'static GearFacts {
        &GEAR[self as usize]
    }

    pub fn name(self) -> &'static str {
        self.facts().name
    }

    /// The solid of it in `assets/people.mesh`.
    pub fn solid(self) -> &'static str {
        match self {
            Gear::Rock => "rock",
            Gear::Ringer => "ringer",
            Gear::Smoke => "smoke",
            Gear::Flash => "flash",
            Gear::Charge => "charge",
            Gear::Medkit => "medkit",
            Gear::Rounds => "rounds",
            Gear::Jammer => "jammer",
            Gear::LockGun => "lock_gun",
        }
    }

    /// Whether it is thrown, along an arc the player sees as they wind up.
    pub fn is_thrown(self) -> bool {
        matches!(self, Gear::Rock | Gear::Ringer | Gear::Smoke | Gear::Flash)
    }

    /// The one `by` on from this in the book, the rock left out.
    fn next(self, by: i32) -> Gear {
        let count = GEAR.len() as i32 - 1;
        GEAR[1 + (self as i32 - 1 + by).rem_euclid(count) as usize].gear
    }
}

/// The most rocks a pocket holds.
pub const MOST_ROCKS: u8 = 5;

/// A place on the belt, and how many are left in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pouch {
    pub gear: Gear,
    pub left: u8,
}

impl Pouch {
    pub fn full(gear: Gear) -> Pouch {
        Pouch { gear, left: gear.facts().count }
    }

    /// Whether there is anything in it to use.
    pub fn is_ready(&self) -> bool {
        self.left > 0 || self.gear == Gear::LockGun
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Armor {
    None,
    Vest,
    Plates,
}

impl Armor {
    pub const ALL: [Armor; 3] = [Armor::None, Armor::Vest, Armor::Plates];

    pub fn name(self) -> &'static str {
        ["none", "vest", "plates"][self as usize]
    }

    /// How much it takes before it is gone.
    pub fn holds(self) -> f32 {
        [0.0, 50.0, 100.0][self as usize]
    }

    pub fn bulk(self) -> u8 {
        [0, 1, 4][self as usize]
    }

    pub fn says(self) -> &'static str {
        ["Nothing between you and a bullet.", "Under a shirt no one sees it.", "Stops a lot, and everyone sees it."][self as usize]
    }
}

/// What one takes to a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kit {
    pub long: Option<u8>,
    pub side: u8,
    pub gear: [Gear; 2],
    pub armor: Armor,
}

/// What a kit may weigh before a guest shows it.
pub const HIDES: u8 = 4;

/// Past this a guard who looks long enough is sure: no guest carries so much.
pub const STARES: u8 = 9;

/// The kits the Ledger offers by name: three for a quiet page and three for a loud
/// one, though any goes to any page.
pub const KITS: [(&str, Kit); 6] = [
    ("Guest", Kit { long: None, side: 0, gear: [Gear::Ringer, Gear::LockGun], armor: Armor::None }),
    ("Sandman", Kit { long: None, side: 7, gear: [Gear::Jammer, Gear::Smoke], armor: Armor::Vest }),
    ("Ghost", Kit { long: Some(4), side: 0, gear: [Gear::Flash, Gear::LockGun], armor: Armor::None }),
    ("Soldier", Kit { long: Some(RIFLE), side: PISTOL, gear: [Gear::Medkit, Gear::Rounds], armor: Armor::Plates }),
    ("Breaker", Kit { long: Some(3), side: 6, gear: [Gear::Charge, Gear::Flash], armor: Armor::Plates }),
    ("Watcher", Kit { long: Some(5), side: PISTOL, gear: [Gear::Smoke, Gear::Medkit], armor: Armor::Vest }),
];

impl Kit {
    /// What a player begins with on a page of `way`: the two differ.
    pub fn first(way: Way, seat: usize) -> Kit {
        KITS[match (way, seat) {
            (Way::Quiet, 0) => 0,
            (Way::Quiet, _) => 1,
            (Way::Loud, 0) => 3,
            (Way::Loud, _) => 4,
        }]
        .1
    }

    pub fn arms(&self) -> Vec<Arm> {
        self.long.into_iter().chain([self.side]).map(Arm::new).collect()
    }

    /// The belt: rocks, then the two pieces of gear.
    pub fn belt(&self) -> [Pouch; 3] {
        [Pouch::full(Gear::Rock), Pouch::full(self.gear[0]), Pouch::full(self.gear[1])]
    }

    pub fn bulk(&self) -> u8 {
        let guns: u8 = self.long.into_iter().chain([self.side]).map(|gun| GUNS[gun as usize].bulk).sum();
        guns + self.gear.iter().map(|gear| gear.facts().bulk).sum::<u8>() + self.armor.bulk()
    }

    /// The name the Ledger has for it, if it is one of its own.
    pub fn name(&self) -> &'static str {
        KITS.iter().find(|(_, kit)| kit == self).map_or("your own", |(name, _)| name)
    }

    /// One read from a save, with what this build does not have put right.
    pub fn mended(mut self) -> Kit {
        if !LONGS.contains(&self.long) {
            self.long = None;
        }
        if !SIDES.contains(&self.side) {
            self.side = SIDES[0];
        }
        self
    }

    /// The kit with the choice of `row` moved `by`.
    pub fn turned(mut self, row: Row, by: i32) -> Kit {
        fn on<T: PartialEq + Copy>(all: &[T], now: T, by: i32) -> T {
            let at = all.iter().position(|one| *one == now).unwrap_or(0) as i32;
            all[(at + by).rem_euclid(all.len() as i32) as usize]
        }
        match row {
            Row::Kit => {
                let at = KITS.iter().position(|(_, kit)| *kit == self);
                let next = match at {
                    Some(at) => (at as i32 + by).rem_euclid(KITS.len() as i32) as usize,
                    None => 0,
                };
                return KITS[next].1;
            }
            Row::Long => self.long = on(&LONGS, self.long, by),
            Row::Side => self.side = on(&SIDES, self.side, by),
            Row::First => self.gear[0] = self.gear[0].next(by),
            Row::Second => self.gear[1] = self.gear[1].next(by),
            Row::Armor => self.armor = on(&Armor::ALL, self.armor, by),
            Row::Page | Row::Odds | Row::Mate | Row::Outfit | Row::Color | Row::Mouse => {}
        }
        self
    }

    /// What there is to say of the choice of `row`.
    pub fn says(&self, row: Row) -> &'static str {
        match row {
            Row::Kit => match KITS.iter().position(|(_, kit)| kit == self) {
                Some(0) => "Nothing that shows. Lures and locks.",
                Some(1) => "No one has to die. No one gets to call.",
                Some(2) => "For when quiet may have to be quick.",
                Some(3) => "For two who mean to stay a while.",
                Some(4) => "In by the wall, and out by the next.",
                Some(_) => "Far off, and no second shot needed.",
                None => "As you like it.",
            },
            Row::Long => self.long.map_or("Both hands free.", |gun| GUNS[gun as usize].says),
            Row::Side => GUNS[self.side as usize].says,
            Row::First => self.gear[0].facts().says,
            Row::Second => self.gear[1].facts().says,
            Row::Armor => self.armor.says(),
            Row::Page => "The contract the two of you take.",
            Row::Odds => "How well they see and shoot, how many come, and what it pays.",
            Row::Mate => "Alone, Sable can come along. Point at a thing on the page, and Sable sees to it. A friend who joins takes over.",
            Row::Outfit | Row::Color => "What your friend knows you by.",
            Row::Mouse => "How fast your view turns. On a page the menu changes it too.",
        }
    }
}

/// The rows of the book a player goes up and down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Row {
    Page,
    Odds,
    /// Whether someone comes along with one who plays alone.
    Mate,
    Kit,
    Long,
    Side,
    First,
    Second,
    Armor,
    Outfit,
    Color,
    /// How fast the view turns, and whether up is down.
    Mouse,
}

impl Row {
    pub const ALL: [Row; 12] =
        [Row::Page, Row::Odds, Row::Mate, Row::Kit, Row::Long, Row::Side, Row::First, Row::Second, Row::Armor, Row::Outfit, Row::Color, Row::Mouse];

    pub fn next(self, by: i32) -> Row {
        Row::ALL[(self as i32 + by).rem_euclid(Row::ALL.len() as i32) as usize]
    }
}

/// How one who carries `bulk` runs, as a share of one who carries nothing much.
pub fn runs(bulk: u8) -> f32 {
    1.0 - 0.016 * f32::from(bulk.saturating_sub(HIDES))
}

/// How much what a guest carries is worth a look, a second.
pub fn shown(bulk: u8) -> f32 {
    (0.09 * f32::from(bulk.saturating_sub(HIDES))).min(1.3)
}

/// How far a thing thrown along `looks` goes: its speed at the start.
pub fn thrown(looks: Vec3) -> Vec3 {
    looks * 11.5 + vec3(0.0, 0.0, 2.8)
}
