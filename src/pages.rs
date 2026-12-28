//! The pages of the Ledger: who is in the place, what is asked, what is carried and
//! what is paid. `docs/plan.md` has the reasons, `tests/balance.rs` holds the two
//! kinds level.

use std::f32::consts::{FRAC_PI_2, PI};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::people::{Kind, Role, Stop, steps, stop, stop_up};
use crate::gallery::{CAR, VAN};
use crate::fires::Papers;
use crate::kept::{Feat, STAMPS};
use crate::{lodge, opera, pier};
use crate::place::Ground;

const NORTH: f32 = -FRAC_PI_2;
const SOUTH: f32 = FRAC_PI_2;
const EAST: f32 = 0.0;
const WEST: f32 = PI;
/// Longer than any page takes.
const ALWAYS: f32 = 36_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// One name and no one else.
    Quiet,
    /// A name, a thing to take and a way out through whoever comes.
    Loud,
}

/// A page: a contract.
pub struct Page {
    pub name: &'static str,
    pub ground: Ground,
    pub way: Way,
    pub mark: &'static str,
    pub hour: &'static str,
    /// What it asks, in a few lines of the board's width.
    pub asks: [&'static str; 4],
    /// What is said of him: ways in, for those who read.
    pub word: &'static str,
    /// What the name says while nothing is wrong.
    pub talk: [&'static str; 4],
    pub roles: &'static [Role],
    /// One more, on hard odds.
    pub extra: Role,
    pub starts: [(Vec2, f32); 2],
    pub exit: Rect,
    /// How high the floor is there.
    pub exit_up: f32,
    pub exit_name: &'static str,
    /// Where the mark runs when afraid: out in the street they are away, and inside
    /// they hide there.
    pub refuge: Vec2,
    /// Every room but the street is shut to anyone who does not belong.
    pub shut: bool,
    /// When the mark leaves for the refuge of his own accord, if he does: a page with
    /// an hour to be done by.
    pub sails: Option<u32>,
    /// How long after the safe is open what takes the two away comes, if it has to come.
    pub ride: Option<u32>,
    pub loot: Loot,
    /// The stamps there are to earn on it.
    pub feats: [Feat; STAMPS],
    /// Two names in place of one, who are the first two of the roles: once one is dead
    /// the other hears of it before long, and runs.
    pub twins: Option<[&'static str; 2]>,
    /// The name is wanted alive: put out, and brought to where the two leave.
    pub alive: bool,
    /// Boxes of papers to burn, in place of a safe.
    pub papers: &'static [Papers],
    pub sky: Sky,
}

/// What hangs over a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    /// The place's own.
    Own,
    Storm,
    Night,
    Dusk,
}

/// How long that takes, and how long where one plays alone.
pub const HEARS: u32 = steps(20.0);
pub const HEARS_ALONE: u32 = steps(150.0);
/// And with one beside them who has to be told.
pub const HEARS_WITH: u32 = steps(100.0);

impl Page {
    /// The role of a number: the page's own, and after them the one of hard odds. Those
    /// who come later have none.
    pub fn role(&self, number: u8) -> Option<&Role> {
        self.roles.iter().chain([&self.extra]).nth(number.into())
    }
}

/// What there is to take from the safe of a loud page, or to burn.
#[derive(Clone, Copy, Debug)]
pub struct Loot {
    /// How many there are, and how many the page is content with.
    pub count: u8,
    pub least: u8,
    pub name: &'static str,
}

const NOTHING: Loot = Loot { count: 0, least: 0, name: "" };

const fn role(kind: Kind, look: u8, round: &'static [Stop], from: usize) -> Role {
    Role { kind, look, round, from, minds: None }
}

const VALE: &[Stop] = &[
    stop(36.1, 14.6, EAST, 14.0),
    stop(27.3, 19.8, EAST, 8.0),
    stop(9.5, 21.8, WEST, 12.0),
    stop(12.4, 9.1, NORTH, 30.0),
    stop(46.0, 22.2, NORTH, 14.0),
    stop(31.8, 28.6, SOUTH, 9.0),
];

/// An evening showing: Vale, his minder, five guards and ten who are only there.
const VIEW: &[Role] = &[
    role(Kind::Mark, 0, VALE, 0),
    Role { kind: Kind::Guard, look: 0, round: VALE, from: 0, minds: Some(0) },
    role(Kind::Guard, 1, &[stop(27.6, 30.6, SOUTH, 40.0), stop(23.6, 28.2, EAST, 12.0)], 0),
    role(Kind::Guard, 2, &[
        stop(21.6, 18.6, EAST, 7.0), stop(16.4, 23.4, WEST, 9.0), stop(11.6, 29.6, NORTH, 8.0), stop(22.4, 29.0, EAST, 6.0),
    ], 1),
    role(Kind::Guard, 0, &[
        stop(38.4, 21.8, WEST, 8.0), stop(42.2, 18.6, EAST, 8.0), stop(50.4, 24.6, WEST, 9.0), stop(42.6, 30.0, NORTH, 8.0),
    ], 0),
    role(Kind::Guard, 1, &[
        stop(38.6, 10.4, WEST, 9.0), stop(24.4, 10.0, WEST, 8.0), stop(43.2, 10.4, SOUTH, 14.0), stop(48.8, 11.8, EAST, 8.0),
    ], 0),
    role(Kind::Guard, 2, &[
        stop(38.4, 5.4, WEST, 8.0), stop(20.6, 4.2, WEST, 8.0), stop(54.4, 6.0, SOUTH, 6.0), stop(54.0, 17.6, SOUTH, 9.0),
    ], 0),
    role(Kind::Clerk, 1, &[stop(38.5, 14.7, WEST, ALWAYS)], 0),
    role(Kind::Clerk, 0, &[stop(35.2, 25.6, SOUTH, ALWAYS)], 0),
    role(Kind::Guest, 0, &[stop(26.0, 14.0, NORTH, 16.0), stop(33.6, 13.8, NORTH, 14.0), stop(35.9, 15.9, EAST, 18.0)], 0),
    role(Kind::Guest, 2, &[stop(46.0, 24.6, SOUTH, 18.0), stop(50.4, 17.4, EAST, 14.0), stop(41.6, 22.0, WEST, 12.0)], 0),
    role(Kind::Clerk, 5, &[stop(15.3, 26.8, WEST, 17.0), stop(12.2, 26.8, EAST, 15.0), stop(9.6, 30.6, WEST, 12.0)], 0),
    role(Kind::Guest, 4, &[stop(33.0, 21.0, WEST, 22.0), stop(27.2, 21.4, EAST, 16.0), stop(25.2, 28.6, SOUTH, 12.0)], 0),
    role(Kind::Clerk, 5, &[stop(9.4, 18.0, NORTH, 14.0), stop(3.9, 21.6, EAST, 20.0), stop(18.2, 22.0, EAST, 15.0)], 0),
    // Two who talk in the foyer, and one who came for the bronzes.
    role(Kind::Guest, 1, &[stop(30.6, 27.4, WEST, 40.0), stop(31.9, 22.4, NORTH, 16.0)], 0),
    role(Kind::Guest, 3, &[stop(29.4, 27.4, EAST, 40.0), stop(43.6, 28.6, SOUTH, 18.0)], 0),
    role(Kind::Guest, 5, &[stop(48.4, 28.6, EAST, 26.0), stop(30.4, 14.2, NORTH, 12.0)], 0),
];

const ILSE: &[Stop] = &[stop(36.1, 14.6, EAST, 14.0), stop(11.4, 21.6, WEST, 10.0), stop(1.4, 13.2, NORTH, 36.0), stop(23.2, 27.4, EAST, 8.0)];
const ANTON: &[Stop] = &[stop(27.3, 19.8, EAST, 12.0), stop(42.2, 27.6, NORTH, 10.0), stop(58.8, 23.2, NORTH, 36.0), stop(33.0, 21.0, WEST, 8.0)];

/// The same showing a week on: the Marrs, five guards and nine who are only there.
const MARRS: &[Role] = &[
    role(Kind::Mark, 4, ILSE, 0),
    role(Kind::Mark, 5, ANTON, 0),
    role(Kind::Guard, 1, &[stop(27.6, 30.6, SOUTH, 40.0), stop(23.6, 28.2, EAST, 12.0)], 0),
    role(Kind::Guard, 2, &[
        stop(21.6, 18.6, EAST, 7.0), stop(16.4, 23.4, WEST, 9.0), stop(11.6, 29.6, NORTH, 8.0), stop(22.4, 29.0, EAST, 6.0),
    ], 1),
    role(Kind::Guard, 0, &[
        stop(38.4, 21.8, WEST, 8.0), stop(42.2, 18.6, EAST, 8.0), stop(50.4, 24.6, WEST, 9.0), stop(42.6, 30.0, NORTH, 8.0),
    ], 0),
    role(Kind::Guard, 1, &[
        stop(38.6, 10.4, WEST, 9.0), stop(24.4, 10.0, WEST, 8.0), stop(43.2, 10.4, SOUTH, 14.0), stop(48.8, 11.8, EAST, 8.0),
    ], 0),
    role(Kind::Guard, 2, &[stop(54.0, 11.6, SOUTH, 9.0), stop(38.4, 5.4, WEST, 12.0), stop(20.6, 4.2, WEST, 10.0)], 0),
    role(Kind::Clerk, 1, &[stop(38.5, 14.7, WEST, ALWAYS)], 0),
    role(Kind::Clerk, 0, &[stop(35.2, 25.6, SOUTH, ALWAYS)], 0),
    role(Kind::Guest, 1, &[stop(26.0, 14.0, NORTH, 16.0), stop(33.6, 13.8, NORTH, 14.0)], 0),
    role(Kind::Guest, 2, &[stop(46.0, 24.6, SOUTH, 18.0), stop(50.4, 17.4, EAST, 14.0), stop(41.6, 22.0, WEST, 12.0)], 0),
    role(Kind::Guest, 3, &[stop(15.3, 26.8, WEST, 17.0), stop(12.2, 26.8, EAST, 15.0)], 0),
    role(Kind::Guest, 5, &[stop(33.0, 23.0, WEST, 22.0), stop(27.2, 21.4, EAST, 16.0), stop(25.2, 28.6, SOUTH, 12.0)], 0),
    // Two who talk in the foyer, and one who came for the bronzes.
    role(Kind::Guest, 0, &[stop(30.6, 27.4, WEST, 40.0), stop(31.9, 22.4, NORTH, 16.0)], 0),
    role(Kind::Guest, 4, &[stop(29.4, 27.4, EAST, 40.0), stop(43.6, 28.6, SOUTH, 18.0)], 0),
    role(Kind::Guest, 2, &[stop(48.4, 28.6, EAST, 26.0), stop(30.4, 14.2, NORTH, 12.0)], 0),
];

const BRANDT: &[Stop] = &[stop(12.4, 9.1, NORTH, 24.0), stop(48.9, 11.0, NORTH, 16.0), stop(30.4, 10.2, WEST, 6.0)];

/// The house shut: Brandt, nine of his own, and two of the staff who stayed.
const CLOSING: &[Role] = &[
    role(Kind::Mark, 1, BRANDT, 0),
    Role { kind: Kind::Guard, look: 1, round: BRANDT, from: 0, minds: Some(0) },
    role(Kind::Guard, 0, &[stop(38.6, 10.4, WEST, 12.0), stop(24.0, 10.0, EAST, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(43.4, 9.6, SOUTH, 20.0), stop(48.8, 11.8, EAST, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(27.0, 15.0, SOUTH, 14.0), stop(33.6, 21.8, WEST, 14.0)], 0),
    role(Kind::Guard, 0, &[stop(34.4, 14.2, SOUTH, 13.0), stop(26.0, 21.8, EAST, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(11.4, 19.0, EAST, 12.0), stop(16.6, 29.0, NORTH, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(49.6, 18.8, WEST, 12.0), stop(42.6, 27.6, EAST, 12.0)], 0),
    role(Kind::Guard, 0, &[stop(28.0, 29.4, SOUTH, 16.0), stop(37.0, 29.4, WEST, 14.0)], 0),
    role(Kind::Guard, 2, &[stop(30.6, 5.6, EAST, 14.0), stop(12.0, 4.0, EAST, 12.0)], 0),
    role(Kind::Clerk, 0, &[stop(23.2, 27.4, EAST, 20.0), stop(35.2, 25.6, SOUTH, 30.0)], 0),
    role(Kind::Clerk, 5, &[stop(41.0, 8.8, SOUTH, ALWAYS)], 0),
];

const ROTH: &[Stop] = &[
    stop(28.4, 15.4, NORTH, 26.0),
    stop(23.5, 23.6, EAST, 10.0),
    stop(2.2, 35.3, SOUTH, 20.0),
    stop(8.2, 17.0, WEST, 9.0),
    stop(48.0, 32.0, NORTH, 11.0),
];

/// Before the first boat: Roth, his minder, five guards, five who work there and five
/// who wait.
const FERRY: &[Role] = &[
    role(Kind::Mark, 2, ROTH, 3),
    Role { kind: Kind::Guard, look: 1, round: ROTH, from: 3, minds: Some(0) },
    role(Kind::Guard, 2, &[stop(14.6, 15.4, SOUTH, 14.0), stop(10.6, 11.6, NORTH, 16.0)], 0),
    role(Kind::Guard, 0, &[stop(14.6, 24.2, WEST, 11.0), stop(28.0, 28.1, SOUTH, 9.0), stop(6.0, 24.4, EAST, 10.0)], 0),
    role(Kind::Guard, 1, &[stop(35.1, 30.2, WEST, 22.0), stop(29.6, 31.2, WEST, 14.0)], 0),
    role(Kind::Guard, 2, &[stop(41.6, 20.8, EAST, 8.0), stop(63.2, 26.8, WEST, 8.0), stop(54.6, 15.6, WEST, 9.0), stop(42.6, 5.6, SOUTH, 8.0)], 0),
    role(Kind::Guard, 0, &[stop(44.8, 33.2, EAST, 10.0), stop(61.4, 33.4, WEST, 9.0), stop(63.8, 28.0, NORTH, 8.0), stop(61.4, 33.4, SOUTH, 6.0)], 0),
    role(Kind::Clerk, 0, &[stop(5.3, 16.6, EAST, ALWAYS)], 0),
    role(Kind::Clerk, 1, &[stop(26.0, 25.2, WEST, ALWAYS)], 0),
    role(Kind::Clerk, 2, &[stop(20.2, 15.4, NORTH, 26.0), stop(22.4, 17.4, SOUTH, 14.0)], 0),
    role(Kind::Clerk, 3, &[stop(50.0, 30.6, SOUTH, 20.0), stop(45.6, 26.4, WEST, 15.0)], 0),
    role(Kind::Clerk, 2, &[stop(60.0, 21.0, WEST, 18.0), stop(53.2, 12.2, NORTH, 20.0)], 0),
    role(Kind::Guest, 0, &[stop(9.4, 24.6, SOUTH, 30.0), stop(9.8, 31.4, SOUTH, 22.0)], 0),
    role(Kind::Guest, 1, &[stop(18.0, 34.4, SOUTH, 30.0), stop(18.4, 27.6, SOUTH, 20.0)], 0),
    role(Kind::Guest, 3, &[stop(18.0, 24.4, WEST, 26.0), stop(14.0, 15.6, NORTH, 14.0)], 0),
    role(Kind::Guest, 4, &[stop(24.2, 33.6, SOUTH, 26.0), stop(23.0, 28.2, WEST, 14.0)], 0),
    role(Kind::Guest, 5, &[stop(9.0, 18.8, WEST, 12.0), stop(12.2, 33.6, SOUTH, 30.0)], 0),
];

const SORN: &[Stop] = &[
    stop(28.4, 15.4, NORTH, 24.0),
    stop(23.5, 23.6, EAST, 10.0),
    stop(2.2, 35.3, SOUTH, 34.0),
    stop(8.2, 17.0, WEST, 9.0),
    stop(20.0, 32.2, SOUTH, 12.0),
];

/// A month on: Sorn, who waits for the boat, six guards, four who work there and four
/// who wait. The first of the guards walks the road and the west side.
const MORNING: &[Role] = &[
    role(Kind::Mark, 8, SORN, 4),
    role(Kind::Guard, 1, &[stop(24.0, 10.6, WEST, 9.0), stop(8.4, 10.4, WEST, 10.0), stop(2.6, 12.0, SOUTH, 9.0), stop(2.6, 21.0, NORTH, 6.0)], 0),
    role(Kind::Guard, 2, &[stop(12.8, 18.4, EAST, 14.0), stop(11.6, 14.4, EAST, 14.0)], 0),
    role(Kind::Guard, 0, &[stop(20.6, 24.4, EAST, 11.0), stop(28.0, 28.1, SOUTH, 9.0), stop(22.4, 21.8, EAST, 10.0)], 0),
    role(Kind::Guard, 1, &[stop(35.1, 30.2, WEST, 22.0), stop(29.6, 31.2, EAST, 14.0)], 0),
    role(Kind::Guard, 2, &[stop(41.6, 20.8, EAST, 8.0), stop(63.2, 26.8, WEST, 8.0), stop(54.6, 15.6, WEST, 9.0), stop(42.6, 5.6, SOUTH, 8.0)], 0),
    role(Kind::Clerk, 0, &[stop(5.3, 16.6, EAST, ALWAYS)], 0),
    role(Kind::Clerk, 1, &[stop(26.0, 25.2, WEST, ALWAYS)], 0),
    role(Kind::Clerk, 2, &[stop(20.2, 15.4, NORTH, 26.0), stop(22.4, 17.4, SOUTH, 14.0)], 0),
    role(Kind::Clerk, 3, &[stop(50.0, 30.6, SOUTH, 20.0), stop(45.6, 26.4, WEST, 15.0)], 0),
    role(Kind::Guard, 0, &[stop(44.8, 33.2, EAST, 10.0), stop(61.4, 33.4, WEST, 9.0), stop(63.8, 28.0, NORTH, 8.0)], 0),
    role(Kind::Guest, 0, &[stop(9.4, 24.6, EAST, 30.0), stop(13.4, 27.4, EAST, 16.0)], 0),
    role(Kind::Guest, 2, &[stop(18.0, 34.4, SOUTH, 30.0), stop(18.4, 27.6, SOUTH, 20.0)], 0),
    role(Kind::Guest, 3, &[stop(18.0, 24.4, EAST, 26.0), stop(14.0, 15.6, NORTH, 14.0)], 0),
    role(Kind::Guest, 5, &[stop(24.2, 33.6, SOUTH, 26.0), stop(23.0, 28.2, WEST, 14.0)], 0),
];

const HALE: &[Stop] = &[stop(58.4, 7.4, NORTH, 24.0), stop(54.0, 10.6, EAST, 14.0), stop(57.6, 15.8, SOUTH, 12.0)];

/// With the gates shut: Hale, nine of his own, and two who load his boat.
const FREIGHT: &[Role] = &[
    role(Kind::Mark, 3, HALE, 0),
    Role { kind: Kind::Guard, look: 1, round: HALE, from: 0, minds: Some(0) },
    role(Kind::Guard, 0, &[stop(42.6, 10.2, WEST, 14.0), stop(42.4, 15.2, SOUTH, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(48.0, 5.0, WEST, 14.0), stop(48.4, 12.6, SOUTH, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(46.4, 20.8, WEST, 14.0), stop(54.6, 23.8, NORTH, 14.0)], 0),
    role(Kind::Guard, 0, &[stop(62.8, 15.6, SOUTH, 13.0), stop(62.8, 24.8, NORTH, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(40.8, 20.8, EAST, 12.0), stop(37.4, 26.4, SOUTH, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(50.4, 33.4, WEST, 12.0), stop(60.6, 31.6, WEST, 12.0)], 0),
    role(Kind::Guard, 0, &[stop(45.4, 30.8, WEST, 16.0), stop(38.4, 32.6, WEST, 14.0)], 0),
    role(Kind::Guard, 2, &[stop(62.0, 13.2, WEST, 14.0), stop(56.6, 6.2, SOUTH, 12.0)], 0),
    role(Kind::Clerk, 2, &[stop(63.6, 30.2, WEST, ALWAYS)], 0),
    role(Kind::Clerk, 3, &[stop(39.0, 26.0, NORTH, ALWAYS)], 0),
];

const KRAG: &[Stop] = &[
    stop(15.1, 15.0, WEST, 14.0),
    stop(28.0, 16.4, NORTH, 9.0),
    stop(43.0, 3.9, NORTH, 20.0),
    stop(41.0, 29.6, SOUTH, 30.0),
    stop(33.9, 12.8, NORTH, 10.0),
];

/// A party in the snow: Krag, her minder, five guards, four who work there and six who
/// were asked.
const PARTY: &[Role] = &[
    role(Kind::Mark, 6, KRAG, 0),
    Role { kind: Kind::Guard, look: 1, round: KRAG, from: 0, minds: Some(0) },
    role(Kind::Guard, 0, &[stop(26.0, 34.2, SOUTH, 34.0), stop(30.4, 30.4, NORTH, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(16.6, 20.8, NORTH, 9.0), stop(20.4, 14.4, EAST, 8.0), stop(19.6, 8.4, NORTH, 9.0)], 1),
    role(Kind::Guard, 1, &[stop(39.6, 20.4, NORTH, 8.0), stop(36.8, 13.2, WEST, 8.0), stop(24.4, 24.0, SOUTH, 9.0), stop(43.8, 11.4, SOUTH, 9.0)], 0),
    role(Kind::Guard, 0, &[stop(12.2, 30.6, NORTH, 9.0), stop(20.6, 24.4, WEST, 9.0), stop(4.4, 26.4, NORTH, 9.0), stop(6.0, 11.4, SOUTH, 9.0)], 0),
    role(Kind::Guard, 2, &[stop(48.4, 17.0, NORTH, 9.0), stop(55.0, 23.6, SOUTH, 9.0), stop(48.6, 30.4, NORTH, 9.0), stop(55.2, 16.6, NORTH, 8.0)], 0),
    role(Kind::Clerk, 1, &[stop(12.2, 15.0, EAST, ALWAYS)], 0),
    role(Kind::Clerk, 0, &[stop(31.8, 25.0, NORTH, ALWAYS)], 0),
    role(Kind::Clerk, 0, &[stop(15.6, 28.4, NORTH, 22.0), stop(12.4, 24.6, EAST, 16.0), stop(18.8, 25.2, SOUTH, 14.0)], 0),
    role(Kind::Clerk, 2, &[stop(52.8, 19.6, NORTH, 24.0), stop(53.4, 24.4, WEST, 16.0)], 0),
    role(Kind::Guest, 0, &[stop(32.6, 16.8, NORTH, 26.0), stop(22.0, 6.8, NORTH, 16.0)], 0),
    role(Kind::Guest, 1, &[stop(15.0, 8.4, NORTH, 30.0), stop(15.2, 13.2, WEST, 14.0)], 0),
    role(Kind::Guest, 2, &[stop(42.8, 12.0, NORTH, 24.0), stop(44.4, 15.6, NORTH, 14.0)], 0),
    role(Kind::Guest, 3, &[stop(31.6, 7.2, NORTH, 24.0), stop(25.2, 14.6, EAST, 15.0)], 0),
    role(Kind::Guest, 4, &[stop(25.4, 29.4, EAST, 18.0), stop(22.4, 34.6, SOUTH, 20.0)], 0),
    role(Kind::Guest, 5, &[stop(16.2, 17.0, NORTH, 20.0), stop(30.6, 20.6, WEST, 16.0)], 0),
];

const TALLOW: &[Stop] = &[stop(33.4, 12.6, NORTH, 16.0), stop(29.4, 13.4, WEST, 10.0), stop(25.0, 17.4, WEST, 12.0)];

/// A clear night: Tallow, nine of his own, and two of the house.
const PAPER: &[Role] = &[
    role(Kind::Mark, 9, TALLOW, 0),
    Role { kind: Kind::Guard, look: 1, round: TALLOW, from: 0, minds: Some(0) },
    role(Kind::Guard, 0, &[stop(27.4, 36.4, SOUTH, 14.0), stop(19.0, 36.0, SOUTH, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(37.4, 38.8, WEST, 12.0), stop(32.0, 35.4, SOUTH, 13.0)], 0),
    role(Kind::Guard, 1, &[stop(26.6, 26.6, SOUTH, 14.0), stop(31.4, 27.6, WEST, 12.0)], 0),
    role(Kind::Guard, 0, &[stop(20.0, 28.4, WEST, 12.0), stop(12.6, 28.4, EAST, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(37.0, 28.4, WEST, 13.0), stop(43.4, 27.6, WEST, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(17.0, 16.2, EAST, 12.0), stop(12.0, 18.4, EAST, 12.0)], 0),
    role(Kind::Guard, 0, &[stop(40.0, 12.0, SOUTH, 12.0), stop(43.8, 19.4, WEST, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(27.8, 20.8, SOUTH, 14.0), stop(35.6, 18.8, WEST, 12.0)], 0),
    role(Kind::Clerk, 0, &[stop(11.6, 11.2, EAST, ALWAYS)], 0),
    role(Kind::Clerk, 1, &[stop(44.8, 24.4, WEST, ALWAYS)], 0),
];

const STROUD: &[Stop] = &[stop(55.6, 19.6, NORTH, 20.0), stop(57.2, 14.6, NORTH, 16.0), stop(52.6, 17.0, EAST, 10.0)];

/// The storm after: Stroud, nine of his own, and two who could not leave.
const STORM: &[Role] = &[
    role(Kind::Mark, 7, STROUD, 0),
    Role { kind: Kind::Guard, look: 1, round: STROUD, from: 0, minds: Some(0) },
    role(Kind::Guard, 0, &[stop(49.2, 24.4, SOUTH, 12.0), stop(48.8, 16.6, SOUTH, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(54.4, 25.2, SOUTH, 14.0), stop(58.8, 23.2, WEST, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(55.4, 16.6, SOUTH, 14.0), stop(56.4, 20.6, WEST, 14.0)], 0),
    role(Kind::Guard, 0, &[stop(50.4, 8.2, SOUTH, 13.0), stop(53.8, 5.0, WEST, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(44.4, 24.4, SOUTH, 12.0), stop(39.4, 28.2, EAST, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(28.0, 19.2, EAST, 12.0), stop(36.6, 17.0, EAST, 12.0)], 0),
    role(Kind::Guard, 0, &[stop(42.0, 38.0, EAST, 16.0), stop(28.0, 35.0, EAST, 14.0)], 0),
    role(Kind::Guard, 2, &[stop(38.6, 8.4, EAST, 14.0), stop(30.0, 6.0, EAST, 12.0)], 0),
    role(Kind::Clerk, 0, &[stop(15.6, 28.4, NORTH, ALWAYS)], 0),
    role(Kind::Clerk, 1, &[stop(12.2, 15.0, EAST, ALWAYS)], 0),
];

const QUADE: &[Stop] = &[
    stop_up(42.0, 18.2, 1.4, SOUTH, 15.0),
    stop_up(37.0, 41.9, 4.0, NORTH, 13.0),
    stop_up(42.0, 50.3, 4.0, SOUTH, 16.0),
    stop_up(17.5, 26.8, 4.0, WEST, 30.0),
    stop_up(29.3, 28.0, 4.0, EAST, 14.0),
];

/// Before the curtain: Quade, his minder, six guards, four who work there and seven who
/// came early.
const CURTAIN: &[Role] = &[
    role(Kind::Mark, 10, QUADE, 1),
    Role { kind: Kind::Guard, look: 0, round: QUADE, from: 1, minds: Some(0) },
    role(Kind::Guard, 1, &[stop(39.0, 45.0, SOUTH, 22.0), stop(50.0, 41.6, WEST, 12.0), stop(26.6, 42.2, EAST, 12.0)], 0),
    role(Kind::Guard, 2, &[stop_up(31.0, 44.4, 4.0, EAST, 14.0), stop_up(54.0, 41.4, 4.0, WEST, 14.0)], 0),
    role(Kind::Guard, 0, &[stop(42.0, 36.6, NORTH, 14.0), stop(27.2, 30.6, NORTH, 11.0), stop(56.8, 30.6, NORTH, 11.0)], 0),
    role(Kind::Guard, 1, &[stop(24.8, 19.2, EAST, 12.0), stop(42.0, 11.7, EAST, 9.0), stop(59.0, 17.8, WEST, 12.0), stop(60.6, 24.4, SOUTH, 9.0)], 0),
    role(Kind::Guard, 2, &[stop_up(59.6, 12.4, 4.0, WEST, 12.0), stop_up(59.2, 24.2, 4.0, SOUTH, 10.0), stop_up(64.0, 27.0, 4.0, EAST, 9.0)], 1),
    role(Kind::Guard, 0, &[stop(24.4, 7.4, WEST, 9.0), stop(48.0, 7.8, EAST, 9.0), stop(76.8, 11.2, SOUTH, 9.0), stop(77.4, 37.0, SOUTH, 9.0)], 0),
    role(Kind::Clerk, 0, &[stop(42.0, 39.0, SOUTH, ALWAYS)], 0),
    role(Kind::Clerk, 1, &[stop_up(43.4, 39.6, 4.0, SOUTH, ALWAYS)], 0),
    role(Kind::Clerk, 0, &[stop(17.4, 16.6, EAST, 24.0), stop(19.6, 12.6, NORTH, 14.0)], 0),
    role(Kind::Clerk, 1, &[stop(65.8, 15.6, NORTH, 26.0), stop(65.0, 20.4, WEST, 14.0)], 0),
    role(Kind::Guest, 0, &[stop(30.4, 45.0, EAST, 40.0), stop(33.4, 40.0, SOUTH, 16.0)], 0),
    role(Kind::Guest, 1, &[stop(31.8, 45.0, WEST, 40.0), stop(24.8, 40.2, SOUTH, 18.0)], 0),
    role(Kind::Guest, 3, &[stop(54.0, 44.8, WEST, 26.0), stop(42.0, 33.9, NORTH, 26.0)], 0),
    role(Kind::Guest, 4, &[stop_up(52.4, 44.3, 4.0, SOUTH, 26.0), stop_up(46.4, 42.2, 4.0, NORTH, 16.0)], 0),
    role(Kind::Guest, 5, &[stop_up(56.0, 42.1, 4.0, SOUTH, 24.0), stop_up(53.4, 45.6, 4.0, WEST, 18.0)], 0),
    role(Kind::Guest, 2, &[stop_up(46.0, 31.8, 4.0, NORTH, 30.0), stop_up(50.0, 40.4, 4.0, WEST, 18.0)], 0),
    role(Kind::Guest, 0, &[stop(36.0, 52.4, SOUTH, 20.0), stop(48.4, 52.4, WEST, 20.0)], 0),
];

const KESSEL: &[Stop] = &[stop(19.4, 25.6, WEST, 24.0), stop(17.4, 33.8, NORTH, 16.0), stop(24.9, 36.8, NORTH, 9.0)];

/// After the last night of the season: Kessel, nine of his own, and two of the house.
const TAKINGS: &[Role] = &[
    role(Kind::Mark, 11, KESSEL, 0),
    Role { kind: Kind::Guard, look: 1, round: KESSEL, from: 0, minds: Some(0) },
    role(Kind::Guard, 0, &[stop(34.0, 12.0, NORTH, 16.0), stop(26.8, 19.0, EAST, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(58.6, 13.4, WEST, 14.0), stop(48.6, 11.8, WEST, 12.0)], 0),
    role(Kind::Guard, 1, &[stop_up(42.0, 20.4, 1.4, NORTH, 14.0), stop_up(33.6, 18.4, 1.4, NORTH, 12.0)], 0),
    role(Kind::Guard, 0, &[stop_up(24.6, 16.0, 4.0, EAST, 14.0), stop_up(23.4, 24.4, 4.0, SOUTH, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(25.0, 24.6, NORTH, 14.0), stop(25.0, 34.0, NORTH, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(36.6, 30.6, NORTH, 13.0), stop(42.0, 36.8, NORTH, 12.0)], 0),
    role(Kind::Guard, 0, &[stop(30.0, 42.0, EAST, 14.0), stop(42.0, 45.6, NORTH, 14.0)], 0),
    role(Kind::Guard, 2, &[stop_up(38.0, 31.8, 4.0, NORTH, 14.0), stop_up(48.0, 31.8, 4.0, NORTH, 12.0)], 0),
    role(Kind::Clerk, 0, &[stop(65.6, 33.4, NORTH, ALWAYS)], 0),
    role(Kind::Clerk, 1, &[stop(17.4, 17.0, EAST, ALWAYS)], 0),
];

const MARCHETTI: &[Stop] = &[
    stop_up(42.0, 18.2, 1.4, SOUTH, 26.0),
    stop_up(67.6, 32.8, 4.0, EAST, 34.0),
    stop_up(36.6, 31.75, 4.0, NORTH, 16.0),
    stop_up(37.0, 41.9, 4.0, NORTH, 12.0),
];

/// The house shut for the night: Marchetti, who will not go home, six guards and a porter.
const GHOST: &[Role] = &[
    role(Kind::Mark, 12, MARCHETTI, 3),
    role(Kind::Guard, 0, &[stop(31.4, 42.2, EAST, 12.0), stop(53.4, 42.2, WEST, 12.0)], 0),
    role(Kind::Guard, 1, &[stop(42.0, 36.6, NORTH, 14.0), stop(27.2, 30.6, NORTH, 12.0), stop(56.8, 30.6, NORTH, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(24.8, 19.2, EAST, 12.0), stop(42.0, 11.7, EAST, 10.0), stop(59.0, 17.8, WEST, 12.0)], 0),
    role(Kind::Guard, 0, &[stop_up(31.0, 44.4, 4.0, EAST, 14.0), stop_up(54.0, 41.4, 4.0, WEST, 14.0)], 0),
    role(Kind::Guard, 1, &[stop_up(23.4, 24.4, 4.0, SOUTH, 12.0), stop_up(24.6, 16.0, 4.0, EAST, 12.0)], 0),
    role(Kind::Guard, 2, &[stop(8.0, 28.4, NORTH, 10.0), stop(24.4, 7.4, EAST, 9.0), stop(76.8, 11.2, SOUTH, 9.0), stop(77.4, 37.0, SOUTH, 9.0)], 0),
    role(Kind::Clerk, 0, &[stop(63.8, 28.0, SOUTH, ALWAYS)], 0),
];

/// How long the roll of the snow on the ridge is over all else, and how long before it
/// lands a helicopter is heard.
pub const ROLLS: u32 = steps(2.5);
pub const NEARS: u32 = steps(9.0);

pub const PAGES: [Page; 12] = [
    Page {
        name: "PRIVATE VIEW",
        ground: Ground::Halden,
        way: Way::Quiet,
        mark: "Augustin Vale",
        hour: "The Halden Gallery, an evening showing",
        asks: [
            "He sells what was taken from people who",
            "can no longer ask for it. Him, and no one",
            "else. Walk in as guests, leave as guests.",
            "Three more dead and the page is void.",
        ],
        word: "He is alone in his office for a while. He comes back to one glass at the bar, and the man behind it turns for any noise. The great lamp hangs on one chain, over where he stops.",
        talk: ["It was theirs. Now it hangs.", "My glass. Where is my glass?", "I will be in my office.", "That lamp cost a village."],
        roles: VIEW,
        extra: role(Kind::Guard, 0, &[stop(17.4, 18.2, NORTH, 13.0), stop(11.0, 22.0, EAST, 16.0)], 0),
        starts: [(vec2(14.0, 38.8), -0.24), (vec2(13.0, 36.8), -0.24)],
        exit: CAR,
        exit_up: 0.0,
        exit_name: "the car",
        refuge: vec2(46.0, 39.4),
        shut: false,
        sails: None,
        ride: None,
        loot: NOTHING,
        feats: [Feat::Unseen, Feat::Luck, Feat::Own, Feat::Quick(2)],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Own,
    },
    Page {
        name: "CLOSING TIME",
        ground: Ground::Halden,
        way: Way::Loud,
        mark: "Dario Brandt",
        hour: "The Halden Gallery, after the doors shut",
        asks: [
            "He has bought the back rooms, and brought",
            "his own men. Kill him, drill his safe, take",
            "the case and get to the van. More will",
            "come, and keep coming. Leave the staff be.",
        ],
        word: "Until the bell goes, a man in a guard's clothes is a guard. The drill jams twice. A charge does some of its work.",
        talk: ["Count it again.", "Nobody leaves until I say.", "The safe stays shut.", "Who left that door open?"],
        roles: CLOSING,
        extra: role(Kind::Guard, 0, &[stop(30.4, 21.6, NORTH, 12.0), stop(22.6, 13.8, EAST, 12.0)], 0),
        starts: [(vec2(54.3, 21.6), WEST), (vec2(54.3, 23.6), WEST)],
        exit: VAN,
        exit_up: 0.0,
        exit_name: "the van",
        refuge: vec2(9.6, 13.8),
        shut: true,
        sails: None,
        ride: None,
        loot: Loot { count: 1, least: 1, name: "case" },
        feats: [Feat::Stood, Feat::Sidearms, Feat::Quick(5), Feat::Hard],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Own,
    },
    Page {
        name: "NIGHT FERRY",
        ground: Ground::Pier,
        way: Way::Quiet,
        mark: "Casimir Roth",
        hour: "Pier Nine, before the first boat",
        asks: [
            "He ships people in steel boxes, and is",
            "paid whether they arrive or not. He",
            "sails in seven minutes. Him, no one",
            "else, and before he is aboard.",
        ],
        word: "He goes to the harbormaster's to be alone, and to the end of the quay to look at the sea. He will want a last look at his cargo, under the crane.",
        talk: ["Is my cargo aboard?", "I like the sea. It forgets.", "We sail on the minute.", "Keep them quiet in there."],
        roles: FERRY,
        extra: role(Kind::Guard, 0, &[stop(20.4, 22.4, EAST, 10.0), stop(12.4, 21.6, SOUTH, 14.0), stop(6.6, 21.4, EAST, 12.0)], 0),
        starts: [(vec2(9.4, 5.2), 1.2), (vec2(11.0, 4.4), 1.4)],
        exit: pier::CAR,
        exit_up: 0.0,
        exit_name: "the car",
        refuge: pier::GANGWAY,
        shut: false,
        sails: Some(steps(420.0)),
        ride: None,
        loot: NOTHING,
        feats: [Feat::Unseen, Feat::Luck, Feat::NoShot, Feat::Quick(3)],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Own,
    },
    Page {
        name: "DEAD FREIGHT",
        ground: Ground::Pier,
        way: Way::Loud,
        mark: "Viktor Hale",
        hour: "Pier Nine at night, with the gates shut",
        asks: [
            "A year of his takings goes out tonight.",
            "Kill him, drill the safe in the customs",
            "shed, and carry four bags to the boat.",
            "Two will do. One to each, one at a time.",
        ],
        word: "A bag slows whoever carries it: one runs, the other shoots. Leave the dockers be. What hangs from the crane would stop anyone.",
        talk: ["Four bags. I counted.", "Load it before it is light.", "Mind that crane.", "No one goes near the shed."],
        roles: FREIGHT,
        extra: role(Kind::Guard, 0, &[stop(60.4, 16.4, NORTH, 12.0), stop(54.6, 15.6, WEST, 12.0)], 0),
        starts: [(vec2(33.6, 3.6), EAST), (vec2(33.6, 5.6), EAST)],
        exit: pier::BOAT,
        exit_up: 0.0,
        exit_name: "the boat",
        refuge: vec2(62.4, 7.4),
        shut: true,
        sails: None,
        ride: None,
        loot: Loot { count: 4, least: 2, name: "bag" },
        feats: [Feat::All, Feat::Stood, Feat::Quick(5), Feat::Hard],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Night,
    },
    Page {
        name: "DOUBLE ENTRY",
        ground: Ground::Halden,
        way: Way::Quiet,
        mark: "Ilse and Anton Marr",
        hour: "The Halden Gallery, a week after",
        asks: [
            "They keep two sets of books, and one of",
            "the two knows where the other set is. Both",
            "of them, at one time: who is left hears of",
            "it in twenty seconds, and is gone.",
        ],
        word: "She goes to the garden for air, and he behind the van in the yard to smoke, at about the same time. No guest has any business in the yard.",
        talk: ["Have you moved the book?", "I need some air.", "Smile. They are watching.", "Not here. Later."],
        roles: MARRS,
        extra: role(Kind::Guard, 0, &[stop(17.4, 18.2, NORTH, 13.0), stop(4.4, 24.2, NORTH, 9.0), stop(11.0, 22.0, EAST, 16.0)], 0),
        starts: [(vec2(14.0, 38.8), -0.24), (vec2(13.0, 36.8), -0.24)],
        exit: CAR,
        exit_up: 0.0,
        exit_name: "the car",
        refuge: vec2(46.0, 39.4),
        shut: false,
        sails: None,
        ride: None,
        loot: NOTHING,
        feats: [Feat::Unseen, Feat::NoShot, Feat::Own, Feat::Quick(2)],
        twins: Some(["Ilse Marr", "Anton Marr"]),
        alive: false,
        papers: &[],
        sky: Sky::Own,
    },
    Page {
        name: "COLD CALL",
        ground: Ground::Lodge,
        way: Way::Quiet,
        mark: "Ottoline Krag",
        hour: "Kestrel Lodge, the last week of the year",
        asks: [
            "She sold a village walls against the snow",
            "and never built them. Nine died. Now she",
            "gives a party over the same valley. Her,",
            "no one else, and out by the front door.",
        ],
        word: "Each minute the guns on the ridge bring the snow down, and while it rolls no one hears a thing, not even a shot. She likes the view from the wall at the end of the terrace.",
        talk: ["What a view. Cheap, too.", "The guns? One gets used to it.", "Walls? In this weather?", "My glass, please."],
        roles: PARTY,
        extra: role(Kind::Guard, 0, &[stop(36.4, 18.2, WEST, 11.0), stop(24.6, 23.6, SOUTH, 12.0)], 0),
        starts: [(vec2(14.0, 38.8), -0.24), (vec2(13.0, 36.8), -0.24)],
        exit: lodge::CAR,
        exit_up: 0.0,
        exit_name: "the car",
        refuge: vec2(44.2, 39.4),
        shut: false,
        sails: None,
        ride: None,
        loot: NOTHING,
        feats: [Feat::Unseen, Feat::Luck, Feat::Own, Feat::Hard],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Own,
    },
    Page {
        name: "WHITEOUT",
        ground: Ground::Lodge,
        way: Way::Loud,
        mark: "Emil Stroud",
        hour: "Kestrel Lodge, in the storm after",
        asks: [
            "He keeps order for those who pay, and",
            "keeps their names in a safe by the cable.",
            "Kill him, drill it, and hold the pad: the",
            "helicopter comes when the safe is open.",
        ],
        word: "No one sees far in this. Whoever is on a tower sees farther than you. The cable house has two ways in, and the pad has crates enough for two.",
        talk: ["Nothing flies in this.", "Names. It is all names.", "Keep the cable house shut.", "Where is that pilot?"],
        roles: STORM,
        extra: role(Kind::Guard, 0, &[stop(54.6, 23.4, SOUTH, 12.0), stop(48.6, 20.4, SOUTH, 12.0)], 0),
        starts: [(vec2(54.0, 30.4), NORTH), (vec2(55.8, 30.4), NORTH)],
        exit: lodge::PAD,
        exit_up: 0.0,
        exit_name: "the pad",
        refuge: vec2(43.6, 26.8),
        shut: true,
        sails: None,
        ride: Some(steps(32.0)),
        loot: Loot { count: 1, least: 1, name: "case" },
        feats: [Feat::Stood, Feat::Sidearms, Feat::Quick(5), Feat::Hard],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Storm,
    },
    Page {
        name: "SAFE PASSAGE",
        ground: Ground::Pier,
        way: Way::Quiet,
        mark: "Livia Sorn",
        hour: "Pier Nine at dusk, a month after the ferry",
        asks: [
            "She kept the books of the man who shipped",
            "the boxes, and can say who paid. Put her",
            "out, bring her to the car, and leave her",
            "breathing. Dead she is worth nothing.",
        ],
        word: "She goes to the end of the quay to be let alone. From there the west side of the house leads to the road, and one guard walks it. Whoever drags has no hand free.",
        talk: ["Is that boat never ready?", "I only wrote it down.", "They said I would be safe.", "It is cold out here."],
        roles: MORNING,
        extra: role(Kind::Guard, 0, &[stop(22.0, 31.0, WEST, 12.0), stop(14.4, 30.6, EAST, 14.0)], 0),
        starts: [(vec2(9.4, 5.2), 1.2), (vec2(11.0, 4.4), 1.4)],
        exit: pier::CAR,
        exit_up: 0.0,
        exit_name: "the car",
        refuge: pier::GANGWAY,
        shut: false,
        sails: None,
        ride: None,
        loot: NOTHING,
        feats: [Feat::Unseen, Feat::NoShot, Feat::Own, Feat::Quick(4)],
        twins: None,
        alive: true,
        papers: &[],
        sky: Sky::Dusk,
    },
    Page {
        name: "OPEN FIRE",
        ground: Ground::Lodge,
        way: Way::Loud,
        mark: "Aurel Tallow",
        hour: "Kestrel Lodge, a clear night in January",
        asks: [
            "He writes down what he hears, and sells",
            "it by the page. Kill him and burn the",
            "boxes he keeps in the house. There are",
            "four, two in each wing. Three will do.",
        ],
        word: "Paper takes a while to burn, and those who come stamp it out. One wing each is quicker. A charge beside a box starts it well.",
        talk: ["I never forget a word.", "Paper keeps. People do not.", "Is that box locked?", "Put another log on."],
        roles: PAPER,
        extra: role(Kind::Guard, 0, &[stop(30.6, 20.6, SOUTH, 12.0), stop(22.0, 17.0, WEST, 12.0)], 0),
        starts: [(vec2(26.6, 42.0), NORTH), (vec2(28.8, 42.0), NORTH)],
        exit: lodge::CAR,
        exit_up: 0.0,
        exit_name: "the car",
        refuge: vec2(43.6, 26.8),
        shut: true,
        sails: None,
        ride: None,
        loot: Loot { count: 4, least: 3, name: "box" },
        feats: [Feat::Ash, Feat::Stood, Feat::Quick(4), Feat::Hard],
        twins: None,
        alive: false,
        papers: &lodge::PAPERS,
        sky: Sky::Night,
    },
    Page {
        name: "CURTAIN CALL",
        ground: Ground::Opera,
        way: Way::Quiet,
        mark: "Lucan Quade",
        hour: "The Meridian Opera, an hour before the curtain",
        asks: [
            "He books young singers for halls that do",
            "not exist, and is paid by the head. Him,",
            "no one else. The house has three floors",
            "and a roof, and he goes all over it.",
        ],
        word: "He tries the stage, under a weight that hangs from one winch. Then his glass in the bar, the balcony over the square, an hour's peace in the manager's office, and the royal box. A drainpipe in the alley leads past every window upstairs.",
        talk: ["Is my box ready?", "She will sing where I send her.", "Look at them. Sheep in pearls.", "That weight is not over me, is it?"],
        roles: CURTAIN,
        extra: role(Kind::Guard, 0, &[stop_up(20.0, 34.0, 8.0, WEST, 14.0), stop_up(24.0, 45.0, 8.0, SOUTH, 14.0)], 0),
        starts: [(vec2(16.4, 56.0), -0.5), (vec2(15.0, 57.4), -0.5)],
        exit: opera::CAR,
        exit_up: 0.0,
        exit_name: "the car",
        refuge: vec2(50.0, 60.4),
        shut: false,
        sails: None,
        ride: None,
        loot: NOTHING,
        feats: [Feat::Unseen, Feat::Luck, Feat::Own, Feat::Quick(3)],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Own,
    },
    Page {
        name: "FULL HOUSE",
        ground: Ground::Opera,
        way: Way::Loud,
        mark: "Rupert Kessel",
        hour: "The Meridian Opera, the season's last night",
        asks: [
            "Every seat was sold twice this year, and",
            "one half of the money is not from here.",
            "Kill him, drill the safe behind the box",
            "office, and get the case to the van.",
        ],
        word: "The van stands on the square, a long way round by the doors. The rope from the great roof ends beside it. Those who come do not climb, but the ones across the street see the roofs.",
        talk: ["Count the cash, not the seats.", "Nobody leaves by the front.", "Who is up on the gallery?", "Opera. It pays for itself twice."],
        roles: TAKINGS,
        extra: role(Kind::Guard, 0, &[stop_up(20.0, 34.0, 8.0, WEST, 14.0), stop_up(24.0, 45.0, 8.0, SOUTH, 14.0)], 0),
        starts: [(vec2(46.0, 4.0), PI), (vec2(46.0, 5.8), PI)],
        exit: opera::VAN,
        exit_up: 0.0,
        exit_name: "the van",
        refuge: vec2(65.6, 20.6),
        shut: true,
        sails: None,
        ride: None,
        loot: Loot { count: 1, least: 1, name: "case" },
        feats: [Feat::Stood, Feat::Sidearms, Feat::Quick(5), Feat::Hard],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Night,
    },
    Page {
        name: "GHOST LIGHT",
        ground: Ground::Opera,
        way: Way::Quiet,
        mark: "Irma Marchetti",
        hour: "The Meridian Opera, long after the last bow",
        asks: [
            "She sang for a man who paid in other",
            "people's names, and wrote each one down",
            "for him. Now she walks the empty house at",
            "night. All of it is shut. Only her.",
        ],
        word: "Every door has someone behind it, and no one watches the roofs. The scaffold in the court goes up to her dressing room's window. There is a window in the great roof as well.",
        talk: ["From the top. Once more.", "They all came for me.", "Who left that light on?", "I only gave him names."],
        roles: GHOST,
        extra: role(Kind::Guard, 0, &[stop_up(64.4, 34.0, 8.0, EAST, 14.0), stop_up(60.0, 45.0, 8.0, SOUTH, 14.0)], 0),
        starts: [(vec2(66.0, 56.4), -0.6), (vec2(64.6, 57.6), -0.6)],
        exit: opera::CAR,
        exit_up: 0.0,
        exit_name: "the car",
        refuge: vec2(50.0, 60.4),
        shut: true,
        sails: None,
        ride: None,
        loot: NOTHING,
        feats: [Feat::Unseen, Feat::Luck, Feat::NoShot, Feat::Quick(4)],
        twins: None,
        alive: false,
        papers: &[],
        sky: Sky::Night,
    },
];

/// How long the drill takes, and how often it jams.
pub const DRILL: u32 = steps(55.0);
pub const JAMS: [u32; 2] = [steps(20.0), steps(40.0)];
/// How long a heavy has a hand on the drill before it stops.
pub const STOPS: u32 = steps(1.5);
/// Steps from one wave to the next, how many come in each, two for each player
/// there, and the most there may be at once.
pub const WAVE_EVERY: u32 = steps(24.0);
pub const WAVES: [u8; 6] = [2, 2, 3, 3, 4, 4];
pub const MOST_HEAVIES: usize = 9;
/// A loud page pays for haste up to here.
pub const HASTE: u32 = steps(360.0);

/// How hard a page is made: how soon they make one out, how much a hit takes, how many
/// come, and what the page is worth for it. The two choose it in the book.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Odds {
    Easy,
    #[default]
    Fair,
    Hard,
}

impl Odds {
    pub const ALL: [Odds; 3] = [Odds::Easy, Odds::Fair, Odds::Hard];

    pub fn name(self) -> &'static str {
        ["EASY", "FAIR", "HARD"][self as usize]
    }

    pub fn next(self, by: i32) -> Odds {
        Odds::ALL[(self as i32 + by).rem_euclid(3) as usize]
    }

    /// How fast those who watch grow sure, and how much of a hit is felt.
    pub fn wary(self) -> f32 {
        [0.65, 1.0, 1.4][self as usize]
    }

    pub fn hits(self) -> f32 {
        [0.6, 1.0, 1.15][self as usize]
    }

    /// How many more come with each wave than on fair odds.
    pub fn more(self) -> i32 {
        [-1, 0, 1][self as usize]
    }

    /// After how many waves one with a long rifle is about, and with which wave the first
    /// in plates comes.
    pub fn marksmen(self) -> u8 {
        [4, 3, 2][self as usize]
    }

    pub fn plated(self) -> u8 {
        [5, 4, 3][self as usize]
    }

    /// What it adds to a page that is worth `much`.
    fn adds(self, much: i32) -> i32 {
        let adds = [-(much * 3 / 10), 0, much / 2][self as usize];
        adds / 1000 * 1000
    }
}

/// What has been done, to pay by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub mark: bool,
    pub guards: u16,
    pub bystanders: u16,
    pub alarm: bool,
    pub found: u16,
    /// How many of what the page wants taken are in a hand or away.
    pub loot: u8,
    /// The name died of what looks like bad luck.
    pub mishap: bool,
    /// How often one of the two went down.
    pub downs: u16,
    /// Someone was sure of one of the two, and one of them put on another's clothes.
    pub seen: bool,
    pub dressed: bool,
    /// Shots of the two, and how many of those of a long gun.
    pub shots: u16,
    pub long: u16,
    pub steps: u32,
}

impl Tally {
    /// The best there is of a page.
    pub fn best(page: &Page) -> Tally {
        Tally { mark: true, loot: page.loot.count, mishap: page.way == Way::Quiet && !page.alive, ..Tally::default() }
    }
}

/// A line of the pay: what for, and how much, in dollars.
pub type Line = (&'static str, i32);

/// Why a page is void, if it is.
pub fn void(way: Way, tally: &Tally) -> Option<&'static str> {
    match way {
        Way::Quiet if tally.guards + tally.bystanders >= 3 => Some("THREE DEAD WHO WERE NOT ON THE PAGE"),
        Way::Loud if tally.bystanders >= 2 => Some("TWO OF THE STAFF ARE DEAD"),
        _ => None,
    }
}

/// What a page pays for a tally, line by line.
pub fn pay(page: &Page, tally: &Tally) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut add = |what: &'static str, much: i32| lines.push((what, much));
    let (guards, bystanders) = (i32::from(tally.guards), i32::from(tally.bystanders));
    match page.way {
        Way::Quiet => {
            let what = match (page.alive, page.twins) {
                (true, _) => "The name, breathing",
                (_, Some(_)) => "Both names on the page",
                _ => "The name on the page",
            };
            // No bad luck pays more where she has to live.
            add(what, if !tally.mark { 0 } else if page.alive { 70_000 } else { 60_000 });
            add("No alarm", if tally.alarm { 0 } else { 20_000 });
            add("Nobody found", if tally.found == 0 { 10_000 } else { 0 });
            add("No one else dead", if guards + bystanders == 0 { 10_000 } else { 0 });
            if tally.mishap {
                add("Bad luck, they will say", 10_000);
            }
            if guards > 0 {
                add("Guards dead", guards * -15_000);
            }
            if bystanders > 0 {
                add("Bystanders dead", bystanders * -40_000);
            }
        }
        Way::Loud => {
            add("The name on the page", if tally.mark { 40_000 } else { 0 });
            let what = if !page.papers.is_empty() { "Boxes burnt" } else if page.loot.count == 1 { "The case" } else { "Bags of his money" };
            add(what, 40_000 / i32::from(page.loot.count.max(1)) * i32::from(tally.loot));
            add("Out inside six minutes", if tally.steps <= HASTE { 20_000 } else { 0 });
            if tally.mark && tally.downs == 0 {
                add("Neither of you fell", 10_000);
            }
            if bystanders > 0 {
                add("Staff dead", bystanders * -25_000);
            }
        }
    }
    lines
}

/// The same on `odds`, with a line for what they add.
pub fn pay_on(page: &Page, tally: &Tally, odds: Odds) -> Vec<Line> {
    let mut lines = pay(page, tally);
    let adds = odds.adds(total(&lines));
    if adds != 0 {
        lines.push((if adds > 0 { "Hard odds" } else { "Easy odds" }, adds));
    }
    lines
}

pub fn total(lines: &[Line]) -> i32 {
    lines.iter().map(|(_, much)| much).sum::<i32>().max(0)
}
