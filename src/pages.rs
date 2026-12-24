//! The pages of the Ledger: who is in the place, what is asked, what is carried and
//! what is paid. `docs/plan.md` has the reasons, `tests/balance.rs` holds the two
//! kinds level.

use std::f32::consts::{FRAC_PI_2, PI};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::people::{Kind, Role, Stop, steps, stop};
use crate::place::{CAR, VAN};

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
    pub way: Way,
    pub mark: &'static str,
    pub hour: &'static str,
    /// What it asks, in a few lines of the board's width.
    pub asks: [&'static str; 4],
    /// What is said of him: ways in, for those who read.
    pub word: &'static str,
    pub roles: &'static [Role],
    pub starts: [(Vec2, f32); 2],
    pub exit: Rect,
    pub exit_name: &'static str,
    /// Where the mark runs when afraid: out in the street they are away, and inside
    /// they hide there.
    pub refuge: Vec2,
    /// Every room but the street is shut to anyone who does not belong.
    pub shut: bool,
}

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

/// An evening showing: Vale, his minder, five guards and seven who are only there.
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
    role(Kind::Clerk, 3, &[stop(35.2, 25.6, SOUTH, ALWAYS)], 0),
    role(Kind::Guest, 0, &[stop(26.0, 14.0, NORTH, 16.0), stop(33.6, 13.8, NORTH, 14.0), stop(35.9, 15.9, EAST, 18.0)], 0),
    role(Kind::Guest, 2, &[stop(46.0, 24.6, SOUTH, 18.0), stop(50.4, 17.4, EAST, 14.0), stop(41.6, 22.0, WEST, 12.0)], 0),
    role(Kind::Clerk, 5, &[stop(15.3, 26.8, WEST, 17.0), stop(12.2, 26.8, EAST, 15.0), stop(9.6, 30.6, WEST, 12.0)], 0),
    role(Kind::Guest, 4, &[stop(33.0, 21.0, WEST, 22.0), stop(27.2, 21.4, EAST, 16.0), stop(25.2, 28.6, SOUTH, 12.0)], 0),
    role(Kind::Clerk, 5, &[stop(9.4, 18.0, NORTH, 14.0), stop(3.9, 21.6, EAST, 20.0), stop(18.2, 22.0, EAST, 15.0)], 0),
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
    role(Kind::Clerk, 3, &[stop(23.2, 27.4, EAST, 20.0), stop(35.2, 25.6, SOUTH, 30.0)], 0),
    role(Kind::Clerk, 5, &[stop(41.0, 14.0, NORTH, ALWAYS)], 0),
];

pub const PAGES: [Page; 2] = [
    Page {
        name: "PRIVATE VIEW",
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
        roles: VIEW,
        starts: [(vec2(14.0, 38.8), EAST), (vec2(13.0, 36.8), EAST)],
        exit: CAR,
        exit_name: "the car",
        refuge: vec2(46.0, 39.4),
        shut: false,
    },
    Page {
        name: "CLOSING TIME",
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
        roles: CLOSING,
        starts: [(vec2(54.3, 21.6), WEST), (vec2(54.3, 23.6), WEST)],
        exit: VAN,
        exit_name: "the van",
        refuge: vec2(9.6, 13.8),
        shut: true,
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
/// Where they come in: the ends of the street and of the lane.
pub const COME_IN: [Vec2; 4] = [vec2(1.4, 35.0), vec2(58.4, 44.4), vec2(1.4, 2.0), vec2(58.4, 2.0)];
/// A loud page pays for haste up to here.
pub const HASTE: u32 = steps(360.0);

/// What has been done, to pay by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub mark: bool,
    pub guards: u16,
    pub bystanders: u16,
    pub alarm: bool,
    pub found: u16,
    pub case: bool,
    /// The name died of what looks like bad luck.
    pub mishap: bool,
    /// How often one of the two went down.
    pub downs: u16,
    pub steps: u32,
}

impl Tally {
    /// The best there is of a page.
    pub fn best(way: Way) -> Tally {
        Tally { mark: true, case: way == Way::Loud, mishap: way == Way::Quiet, ..Tally::default() }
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
pub fn pay(way: Way, tally: &Tally) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut add = |what: &'static str, much: i32| lines.push((what, much));
    let (guards, bystanders) = (i32::from(tally.guards), i32::from(tally.bystanders));
    match way {
        Way::Quiet => {
            add("The name on the page", if tally.mark { 60_000 } else { 0 });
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
            add("The case", if tally.case { 40_000 } else { 0 });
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

pub fn total(lines: &[Line]) -> i32 {
    lines.iter().map(|(_, much)| much).sum::<i32>().max(0)
}
