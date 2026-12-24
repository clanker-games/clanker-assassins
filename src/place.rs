//! The Halden Gallery: its walls, its doors and what stands in it, all of it
//! boxes, with what stops a step, what stops an eye or a shot, and the ways
//! through it. It never changes in a match but for its doors, whose state is the
//! world's. Lengths are meters: x to the east, y to the south, z up.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Units of the scene a meter.
pub const M: f32 = 8.0;
/// The lot, in meters.
pub const WIDE: f32 = 60.0;
pub const DEEP: f32 = 46.0;
/// How high a wall and a door are, and how thick a wall.
pub const WALL: f32 = 3.6;
pub const DOOR: f32 = 2.25;
const THICK: f32 = 0.3;
/// Half the width of a person.
pub const BODY: f32 = 0.3;
/// How far from a door one who may open it opens it.
const DOOR_REACH: f32 = 1.35;

/// What a box is made of, which is how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Plaster,
    Stone,
    Brick,
    Wood,
    DarkWood,
    Metal,
    Hedge,
    Marble,
    Bronze,
    Crate,
    Cloth,
    Car,
    Van,
    Rubber,
    Safe,
    Glass,
}

/// A box that stands in the place.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub low: Vec3,
    pub high: Vec3,
    pub stuff: Stuff,
}

impl Solid {
    /// Whether it stops a step.
    pub fn stops(&self) -> bool {
        self.low.z < 1.7 && self.high.z > 0.25
    }
}

/// A door: where it is, which way its wall runs and how it is kept.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub low: Vec2,
    pub high: Vec2,
    /// Its wall runs along x.
    pub across: bool,
    /// Locked as an evening begins: a player opens it with a pick.
    pub locked: bool,
    pub name: &'static str,
}

impl Door {
    pub fn middle(&self) -> Vec2 {
        (self.low + self.high) * 0.5
    }
}

/// A door as it is now.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leaf {
    /// How far open, 0 to 1.
    pub open: f32,
    pub locked: bool,
    /// Blown off its hinges.
    pub gone: bool,
}

/// Where in the place somewhere is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Room {
    Street,
    Garden,
    Lane,
    Yard,
    Foyer,
    Hall,
    West,
    East,
    Corridor,
    Office,
    Guards,
    Store,
}

impl Room {
    /// Whether a guest may be there while the house is open.
    pub fn is_public(self) -> bool {
        matches!(self, Room::Street | Room::Garden | Room::Foyer | Room::Hall | Room::West | Room::East)
    }

    pub fn is_inside(self) -> bool {
        !matches!(self, Room::Street | Room::Garden | Room::Lane | Room::Yard)
    }

    pub fn name(self) -> &'static str {
        match self {
            Room::Street => "Quay Street",
            Room::Garden => "the garden",
            Room::Lane => "the service lane",
            Room::Yard => "the yard",
            Room::Foyer => "the foyer",
            Room::Hall => "the great hall",
            Room::West => "the west gallery",
            Room::East => "the east gallery",
            Room::Corridor => "the staff corridor",
            Room::Office => "the office",
            Room::Guards => "the guards' room",
            Room::Store => "the store",
        }
    }
}

/// Each room's box on the floor, those inside before those round them.
const ROOMS: [(Room, [f32; 4]); 12] = [
    (Room::Office, [8.0, 8.0, 20.0, 15.0]),
    (Room::Corridor, [20.0, 8.0, 40.0, 12.0]),
    (Room::Guards, [40.0, 8.0, 45.5, 15.0]),
    (Room::Store, [45.5, 8.0, 52.0, 15.0]),
    (Room::Hall, [20.0, 12.0, 40.0, 24.0]),
    (Room::Foyer, [20.0, 24.0, 40.0, 32.0]),
    (Room::West, [8.0, 15.0, 20.0, 32.0]),
    (Room::East, [40.0, 15.0, 52.0, 32.0]),
    (Room::Lane, [0.0, 0.0, 60.0, 8.0]),
    (Room::Street, [0.0, 32.0, 60.0, 46.0]),
    (Room::Garden, [0.0, 8.0, 8.0, 32.0]),
    (Room::Yard, [52.0, 8.0, 60.0, 32.0]),
];

pub fn room(at: Vec2) -> Room {
    (ROOMS.iter())
        .find(|(_, [x0, y0, x1, y1])| at.x >= *x0 && at.x < *x1 && at.y >= *y0 && at.y < *y1)
        .map_or(Room::Street, |(room, _)| *room)
}

pub fn rooms() -> impl Iterator<Item = (Room, Rect)> {
    ROOMS.iter().map(|(room, [x0, y0, x1, y1])| (*room, Rect::new(*x0, *y0, x1 - x0, y1 - y0)))
}

/// Something in the place that a hand works at.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: Vec2,
    pub name: &'static str,
}

/// The safe in the store, by its front.
pub const SAFE: Vec2 = vec2(50.4, 9.7);
/// Bins and hampers a body goes into.
pub const BINS: [Spot; 4] = [
    Spot { at: vec2(21.7, 9.6), name: "hamper" },
    Spot { at: vec2(25.2, 2.2), name: "dumpster" },
    Spot { at: vec2(1.9, 21.0), name: "compost bin" },
    Spot { at: vec2(47.0, 9.5), name: "packing crate" },
];
/// Heaps of stones, where a pocket is filled with rocks.
pub const STONES: [Vec2; 5] = [vec2(4.4, 11.4), vec2(4.4, 25.2), vec2(21.0, 5.6), vec2(56.0, 9.6), vec2(24.6, 34.4)];
/// What looks like bad luck: a tin in the staff corridor's cupboard, the mark's glass
/// on the bar, the great lamp over the hall's west side, and the winch that holds it,
/// on the other side of the wall.
pub const TIN: Vec2 = vec2(34.0, 9.05);
pub const GLASS_AT: Vec3 = vec3(37.12, 14.6, 1.12);
pub const LAMP_AT: Vec2 = vec2(27.3, 19.8);
pub const WINCH: Vec2 = vec2(24.2, 11.75);
/// Where the two leave: a car in the street, or a van in the yard.
pub const CAR: Rect = Rect { x: 3.0, y: 37.0, w: 10.0, h: 6.5 };
pub const VAN: Rect = Rect { x: 52.6, y: 18.5, w: 7.0, h: 9.0 };

/// A picture on a wall, or another thing with no body.
#[derive(Clone, Copy, Debug)]
pub struct Hung {
    pub at: Vec3,
    pub size: Vec3,
    pub kind: Trim,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trim {
    /// A picture, by its number.
    Picture(u8),
    Frame,
    Lamp,
    Carpet,
    Skirting,
    Line,
}

/// The place, made once.
pub struct Place {
    pub solids: Vec<Solid>,
    pub doors: Vec<Door>,
    pub hung: Vec<Hung>,
    /// The panes of the windows, from corner to corner.
    pub panes: Vec<(Vec3, Vec3)>,
    /// Which cells of the grid a person can stand in.
    open: Vec<bool>,
    /// Where one stands to fight from behind something low.
    pub covers: Vec<Vec2>,
}

/// The cells of the ways' grid, half a meter a side.
const CELL: f32 = 0.5;
const COLUMNS: usize = (WIDE / CELL) as usize;
const ROWS: usize = (DEEP / CELL) as usize;

enum Gap {
    /// Nothing in it, to the height of a door.
    Open,
    Window,
    Leaf(&'static str, bool),
}

struct Building {
    solids: Vec<Solid>,
    doors: Vec<Door>,
    hung: Vec<Hung>,
}

impl Building {
    fn solid(&mut self, low: Vec3, high: Vec3, stuff: Stuff) {
        self.solids.push(Solid { low, high, stuff });
    }

    /// A box on the floor from corner to corner, `tall` high.
    fn stand(&mut self, [x0, y0, x1, y1]: [f32; 4], tall: f32, stuff: Stuff) {
        self.solid(vec3(x0, y0, 0.0), vec3(x1, y1, tall), stuff);
    }

    /// A wall along x or along y at `at`, from `from` to `to`, with gaps in it.
    fn wall(&mut self, across: bool, at: f32, from: f32, to: f32, stuff: Stuff, gaps: &[(f32, f32, Gap)]) {
        let half = THICK / 2.0;
        let piece = |a: f32, b: f32, low: f32, high: f32| {
            if across {
                (vec3(a, at - half, low), vec3(b, at + half, high))
            } else {
                (vec3(at - half, a, low), vec3(at + half, b, high))
            }
        };
        let mut here = from;
        for (a, b, gap) in gaps {
            let (low, high) = piece(here, *a, 0.0, WALL);
            self.solid(low, high, stuff);
            let (low, high) = piece(*a, *b, DOOR, WALL);
            let head = if matches!(gap, Gap::Open) { 2.7 } else { DOOR };
            self.solid(vec3(low.x, low.y, head), high, stuff);
            match gap {
                Gap::Open => {}
                Gap::Window => {
                    let (low, high) = piece(*a, *b, 0.0, 0.8);
                    self.solid(low, high, stuff);
                    let (mut low, mut high) = piece(*a, *b, 0.8, DOOR);
                    if across {
                        (low.y, high.y) = (at - 0.03, at + 0.03);
                    } else {
                        (low.x, high.x) = (at - 0.03, at + 0.03);
                    }
                    self.solid(low, high, Stuff::Glass);
                }
                Gap::Leaf(name, locked) => {
                    let (low, high) = piece(*a, *b, 0.0, DOOR);
                    self.doors.push(Door {
                        low: low.ground(),
                        high: high.ground(),
                        across,
                        locked: *locked,
                        name,
                    });
                }
            }
            here = *b;
        }
        let (low, high) = piece(here, to, 0.0, WALL);
        self.solid(low, high, stuff);
    }

    /// A picture on the wall at `at`, facing the way `out` along x or y.
    fn picture(&mut self, at: Vec2, out: Vec2, wide: f32, tall: f32, number: u8) {
        let flat = |deep: f32, more: f32| {
            let along = vec2(out.y.abs(), out.x.abs());
            let size = along * (wide + more) + vec2(out.x.abs(), out.y.abs()) * deep;
            size.at_height(tall + more)
        };
        let on = at + out * (THICK / 2.0);
        self.hung.push(Hung { at: (on + out * 0.02).at_height(1.65), size: flat(0.05, 0.16), kind: Trim::Frame });
        self.hung.push(Hung { at: (on + out * 0.045).at_height(1.65), size: flat(0.04, 0.0), kind: Trim::Picture(number) });
    }

    /// A plinth with a thing on it.
    fn plinth(&mut self, at: Vec2, tall: f32, stuff: Stuff) {
        self.stand([at.x - 0.35, at.y - 0.35, at.x + 0.35, at.y + 0.35], 1.0, Stuff::Marble);
        self.solid(vec3(at.x - 0.16, at.y - 0.16, 1.0), vec3(at.x + 0.16, at.y + 0.16, 1.0 + tall * 0.55), stuff);
        self.solid(vec3(at.x - 0.1, at.y - 0.22, 1.0 + tall * 0.55), vec3(at.x + 0.12, at.y + 0.1, 1.0 + tall), stuff);
    }
}

fn build() -> Building {
    use Gap::{Leaf, Open, Window};
    use Stuff::{Brick, Bronze, Car, Cloth, Crate, DarkWood, Hedge, Marble, Metal, Plaster, Rubber, Safe, Stone, Van, Wood};
    let mut b = Building { solids: Vec::new(), doors: Vec::new(), hung: Vec::new() };

    // The house's outside.
    b.wall(true, 32.0, 8.0, 52.0, Stone, &[
        (11.0, 13.0, Window), (15.0, 17.0, Window), (22.0, 25.0, Window),
        (28.8, 31.2, Leaf("front", false)),
        (35.0, 38.0, Window), (43.0, 45.0, Window), (47.0, 49.0, Window),
    ]);
    b.wall(true, 8.0, 8.0, 52.0, Stone, &[(11.0, 13.5, Window), (37.0, 38.2, Leaf("service", true))]);
    b.wall(false, 8.0, 8.15, 31.85, Stone, &[
        (18.0, 20.0, Window), (23.0, 24.2, Leaf("garden", false)), (27.0, 29.0, Window),
    ]);
    b.wall(false, 52.0, 8.15, 31.85, Stone, &[
        (10.4, 13.4, Leaf("dock", true)), (19.0, 21.0, Window), (26.0, 28.0, Window),
    ]);

    // Its rooms.
    b.wall(true, 24.0, 20.15, 39.85, Plaster, &[(26.0, 34.0, Open)]);
    b.wall(false, 20.0, 8.15, 31.85, Plaster, &[
        (9.6, 10.8, Leaf("office", false)), (17.0, 20.0, Open), (27.0, 30.0, Open),
    ]);
    b.wall(true, 15.0, 8.15, 19.85, Plaster, &[(16.6, 17.8, Leaf("private", true))]);
    b.wall(false, 40.0, 8.15, 31.85, Plaster, &[
        (9.4, 10.6, Leaf("guards", false)), (17.0, 20.0, Open), (27.0, 30.0, Open),
    ]);
    b.wall(true, 12.0, 20.15, 39.85, Plaster, &[(29.4, 30.6, Leaf("staff", false))]);
    b.wall(true, 15.0, 40.15, 51.85, Plaster, &[(43.0, 44.2, Leaf("guards' stair", false))]);
    b.wall(false, 45.5, 8.15, 14.85, Plaster, &[(12.4, 13.6, Leaf("store", false))]);

    // Round the lot.
    b.wall(true, 0.0, 0.0, 60.0, Brick, &[]);
    b.wall(true, 46.0, 0.0, 60.0, Brick, &[]);
    b.wall(false, 0.0, 0.15, 45.85, Brick, &[]);
    b.wall(false, 60.0, 0.15, 45.85, Brick, &[]);
    b.wall(true, 8.0, 0.15, 7.85, Brick, &[(3.0, 5.0, Open)]);
    b.wall(true, 32.0, 0.15, 7.85, Brick, &[(3.0, 5.0, Open)]);
    b.wall(true, 32.0, 52.15, 59.85, Brick, &[(54.5, 57.5, Open)]);

    // The great hall: four columns, a bronze in the middle and a bar.
    for (x, y) in [(24.0, 15.4), (36.0, 15.4), (24.0, 20.8), (36.0, 20.8)] {
        b.stand([x - 0.34, y - 0.34, x + 0.34, y + 0.34], WALL, Marble);
        b.solid(vec3(x - 0.48, y - 0.48, 0.0), vec3(x + 0.48, y + 0.48, 0.24), Marble);
    }
    b.stand([28.7, 16.8, 31.3, 19.4], 0.55, Marble);
    b.solid(vec3(29.5, 17.5, 0.55), vec3(30.5, 18.7, 1.5), Bronze);
    b.solid(vec3(29.7, 17.8, 1.5), vec3(30.3, 18.4, 2.7), Bronze);
    b.solid(vec3(29.2, 17.95, 1.9), vec3(30.8, 18.25, 2.2), Bronze);
    b.stand([36.9, 13.0, 37.6, 16.4], 1.12, DarkWood);
    b.stand([39.3, 12.8, 39.8, 16.6], 2.1, DarkWood);
    b.stand([20.4, 21.2, 20.9, 23.0], 0.46, Wood);

    // The foyer.
    b.stand([33.6, 26.4, 36.8, 27.2], 1.1, DarkWood);
    b.stand([22.0, 25.4, 24.4, 26.1], 0.46, Wood);
    b.stand([20.4, 30.9, 21.3, 31.7], 0.7, Hedge);
    b.stand([38.7, 30.9, 39.6, 31.7], 0.7, Hedge);
    b.stand([38.2, 24.4, 39.6, 25.2], 1.5, DarkWood);

    // The west gallery: two walls that stand alone, plinths and a bench.
    b.stand([13.6, 18.4, 13.9, 21.6], 2.9, Plaster);
    b.stand([13.6, 25.0, 13.9, 28.4], 2.9, Plaster);
    b.plinth(vec2(10.4, 20.0), 0.7, Bronze);
    b.plinth(vec2(17.0, 25.5), 0.8, Marble);
    b.plinth(vec2(10.2, 30.4), 0.6, Bronze);
    b.stand([15.6, 19.0, 16.1, 21.0], 0.46, Wood);
    b.stand([10.6, 25.6, 11.1, 27.6], 0.46, Wood);

    // The east gallery.
    b.stand([43.8, 20.4, 48.4, 20.7], 2.9, Plaster);
    b.stand([43.8, 25.6, 48.4, 25.9], 2.9, Plaster);
    b.plinth(vec2(42.0, 23.2), 0.8, Bronze);
    b.plinth(vec2(50.0, 23.2), 0.7, Marble);
    b.plinth(vec2(46.0, 17.2), 0.6, Bronze);
    b.stand([45.0, 23.0, 47.2, 23.5], 0.46, Wood);
    b.stand([45.0, 28.6, 47.2, 29.1], 0.46, Wood);

    // The office.
    b.stand([10.4, 10.6, 12.8, 11.5], 0.78, DarkWood);
    b.stand([11.2, 9.4, 11.9, 10.0], 1.05, Rubber);
    b.stand([8.2, 12.6, 8.7, 14.6], 2.3, DarkWood);
    b.stand([14.4, 8.2, 18.0, 8.7], 2.3, DarkWood);
    b.stand([15.0, 11.4, 15.9, 13.4], 0.8, Cloth);
    b.stand([12.6, 14.1, 14.6, 14.8], 0.8, Cloth);

    // The staff corridor.
    b.stand([21.2, 8.25, 22.3, 9.1], 1.0, Cloth);
    b.stand([25.4, 11.2, 27.4, 11.8], 1.0, Metal);
    b.stand([33.2, 8.25, 34.8, 8.9], 2.0, Metal);

    // The guards' room and the store.
    b.stand([41.6, 11.6, 43.2, 12.6], 0.75, Wood);
    b.stand([44.7, 8.3, 45.3, 11.2], 2.0, Metal);
    b.stand([49.8, 8.2, 51.2, 9.2], 1.5, Safe);
    b.stand([46.3, 8.3, 47.7, 9.0], 1.0, Crate);
    b.stand([48.3, 13.2, 50.0, 14.7], 1.6, Crate);
    b.stand([50.4, 13.7, 51.5, 14.7], 1.0, Crate);
    b.stand([46.0, 10.2, 46.9, 11.4], 1.2, Crate);

    // The garden: hedges and a compost bin.
    b.stand([2.6, 10.6, 3.4, 16.0], 1.15, Hedge);
    b.stand([5.2, 13.0, 6.0, 20.6], 1.15, Hedge);
    b.stand([2.6, 23.4, 3.4, 29.0], 1.15, Hedge);
    b.stand([5.2, 26.4, 6.0, 30.0], 1.15, Hedge);
    b.stand([0.4, 20.2, 1.4, 21.8], 1.1, Wood);

    // The lane.
    b.stand([24.0, 0.4, 26.4, 1.6], 1.4, Metal);
    b.stand([14.0, 5.6, 15.6, 7.0], 1.2, Crate);
    b.stand([31.0, 2.6, 33.0, 4.0], 1.3, Crate);
    b.stand([42.0, 4.8, 44.2, 6.2], 1.3, Crate);
    b.stand([17.0, 0.4, 18.6, 1.4], 1.2, Crate);

    // The yard, with the van.
    b.stand([55.4, 20.0, 57.5, 25.2], 2.3, Van);
    b.stand([55.4, 25.2, 57.5, 26.5], 1.35, Van);
    b.stand([53.0, 14.6, 54.6, 16.4], 1.3, Crate);
    b.stand([58.0, 11.0, 59.6, 13.0], 1.3, Crate);
    b.stand([57.6, 28.2, 59.4, 30.0], 1.3, Crate);
    b.stand([53.0, 28.6, 54.0, 30.0], 1.2, Metal);

    // The street: cars, planters by the door, and stone blocks.
    for (x, long) in [(5.4, 4.6), (16.0, 4.4), (40.0, 4.6), (50.0, 4.4)] {
        b.solid(vec3(x, 40.6, 0.28), vec3(x + long, 42.5, 0.95), Car);
        b.solid(vec3(x + 1.0, 40.75, 0.95), vec3(x + long - 0.7, 42.35, 1.45), Car);
        for (w, side) in [(0.8, 40.55), (0.8, 42.3), (long - 0.9, 40.55), (long - 0.9, 42.3)] {
            b.solid(vec3(x + w - 0.33, side, 0.0), vec3(x + w + 0.33, side + 0.24, 0.66), Rubber);
        }
    }
    for x in [26.6, 32.4] {
        b.stand([x, 32.9, x + 1.0, 33.9], 0.9, Stone);
        b.solid(vec3(x + 0.1, 33.0, 0.9), vec3(x + 0.9, 33.8, 1.6), Hedge);
    }
    for x in [22.0, 28.0, 34.0, 38.0] {
        b.stand([x, 37.4, x + 0.6, 38.0], 0.8, Stone);
    }

    // Pictures: on the walls of the galleries, the hall and the foyer.
    let (north, south, east, west) = (vec2(0.0, -1.0), vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0));
    let mut number = 0;
    let mut hang = |b: &mut Building, at: Vec2, out: Vec2, wide: f32, tall: f32| {
        b.picture(at, out, wide, tall, number);
        number = (number + 1) % 12;
    };
    for (x, wide) in [(9.8, 1.4), (12.6, 1.8), (15.2, 1.1)] {
        hang(&mut b, vec2(x, 15.0), south, wide, 1.2);
    }
    for (y, wide) in [(21.6, 1.6), (25.6, 1.6), (30.8, 1.2)] {
        hang(&mut b, vec2(8.0, y), east, wide, 1.3);
    }
    for (y, wide) in [(22.2, 1.9), (25.0, 1.5)] {
        hang(&mut b, vec2(20.0, y), west, wide, 1.3);
        hang(&mut b, vec2(40.0, y), east, wide, 1.4);
    }
    for y in [20.0, 26.7] {
        hang(&mut b, vec2(13.75, y), east, 1.9, 1.4);
        hang(&mut b, vec2(13.75, y), west, 1.9, 1.4);
    }
    for y in [20.55, 25.75] {
        hang(&mut b, vec2(46.1, y), south, 2.6, 1.5);
        hang(&mut b, vec2(46.1, y), north, 2.6, 1.5);
    }
    for (y, wide) in [(17.0, 1.4), (23.4, 1.8), (30.0, 1.4)] {
        hang(&mut b, vec2(52.0, y), west, wide, 1.3);
    }
    for x in [22.2, 25.8, 33.6] {
        hang(&mut b, vec2(x, 12.0), south, 2.2, 1.5);
    }
    for x in [22.4, 37.2] {
        hang(&mut b, vec2(x, 24.0), north, 2.0, 1.4);
        hang(&mut b, vec2(x, 24.0), south, 1.6, 1.2);
    }
    hang(&mut b, vec2(20.0, 13.2), east, 1.2, 1.4);

    // Lamps under the ceilings, a carpet from the door to the hall, and lines on
    // the street.
    for (x0, x1, y) in [
        (10.0, 18.0, 18.6), (10.0, 18.0, 23.4), (10.0, 18.0, 28.8), (42.0, 50.0, 18.2), (42.0, 50.0, 23.2),
        (42.0, 50.0, 28.4), (23.0, 37.0, 14.2), (23.0, 37.0, 22.2), (23.0, 37.0, 28.4), (11.0, 17.0, 11.6),
        (22.0, 38.0, 10.0), (41.6, 44.4, 10.6), (47.0, 50.6, 11.6),
    ] {
        b.hung.push(Hung {
            at: vec3((x0 + x1) / 2.0, y, WALL - 0.06),
            size: vec3(x1 - x0, 0.22, 0.08),
            kind: Trim::Lamp,
        });
    }
    b.hung.push(Hung { at: vec3(30.0, 28.6, 0.012), size: vec3(2.2, 6.4, 0.024), kind: Trim::Carpet });
    b.hung.push(Hung { at: vec3(30.0, 22.0, 0.012), size: vec3(2.2, 4.6, 0.024), kind: Trim::Carpet });
    for k in 0..12 {
        b.hung.push(Hung { at: vec3(2.6 + k as f32 * 5.0, 39.3, 0.008), size: vec3(2.4, 0.14, 0.016), kind: Trim::Line });
    }
    b
}

/// The place, the same for everyone.
pub fn place() -> &'static Place {
    static PLACE: OnceLock<Place> = OnceLock::new();
    PLACE.get_or_init(|| {
        let Building { solids, doors, hung } = build();
        let panes = solids.iter().filter(|solid| solid.stuff == Stuff::Glass).map(|solid| (solid.low, solid.high)).collect();
        let mut place = Place { solids, doors, hung, panes, open: Vec::new(), covers: Vec::new() };
        place.open = (0..ROWS * COLUMNS)
            .map(|k| place.fits(cell_middle(k), BODY + 0.05))
            .collect();
        place.covers = covers(&place);
        place
    })
}

/// Places a step off whatever is as high as a chest, all round it.
fn covers(place: &Place) -> Vec<Vec2> {
    let mut covers: Vec<Vec2> = Vec::new();
    for low in place.solids.iter().filter(|solid| solid.low.z < 0.4 && (0.95..1.6).contains(&solid.high.z)) {
        let (a, b, off) = (low.low, low.high, BODY + 0.22);
        let along = |from: f32, to: f32| {
            let count = ((to - from) / 1.1).ceil().max(1.0) as u32;
            (0..count).map(move |k| from + (to - from) * (k as f32 + 0.5) / count as f32)
        };
        let round = along(a.x, b.x).flat_map(|x| [vec2(x, a.y - off), vec2(x, b.y + off)])
            .chain(along(a.y, b.y).flat_map(|y| [vec2(a.x - off, y), vec2(b.x + off, y)]));
        for at in round {
            if place.fits(at, BODY) && covers.iter().all(|other| other.distance(at) > 0.6) {
                covers.push(at);
            }
        }
    }
    covers
}

fn cell_middle(k: usize) -> Vec2 {
    vec2((k % COLUMNS) as f32 + 0.5, (k / COLUMNS) as f32 + 0.5) * CELL
}

fn cell_of(at: Vec2) -> usize {
    let column = ((at.x / CELL) as usize).min(COLUMNS - 1);
    let row = ((at.y / CELL) as usize).min(ROWS - 1);
    row * COLUMNS + column
}

/// What a line met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Met {
    /// How far along the line, 0 to 1.
    pub share: f32,
    /// The way out of what it met.
    pub out: Vec3,
}

/// Where a line from `a` by `way` goes into a box, 0 to 1.
pub fn enter(a: Vec3, way: Vec3, low: Vec3, high: Vec3) -> Option<Met> {
    let (mut from, mut to) = (0.0f32, 1.0f32);
    let mut out = Vec3::ZERO;
    let axes = [
        (a.x, way.x, low.x, high.x, vec3(1.0, 0.0, 0.0)),
        (a.y, way.y, low.y, high.y, vec3(0.0, 1.0, 0.0)),
        (a.z, way.z, low.z, high.z, vec3(0.0, 0.0, 1.0)),
    ];
    for (a, way, low, high, axis) in axes {
        if way.abs() < 1e-7 {
            if a <= low || a >= high {
                return None;
            }
            continue;
        }
        let (s, t) = ((low - a) / way, (high - a) / way);
        let near = s.min(t);
        if near > from {
            from = near;
            out = axis * if way > 0.0 { -1.0 } else { 1.0 };
        }
        to = to.min(s.max(t));
        if from >= to {
            return None;
        }
    }
    Some(Met { share: from, out })
}

impl Place {
    pub fn leaves(&self) -> Vec<Leaf> {
        self.doors.iter().map(|door| Leaf { open: 0.0, locked: door.locked, gone: false }).collect()
    }

    /// The number of the door named `name`.
    pub fn door(&self, name: &str) -> usize {
        self.doors.iter().position(|door| door.name == name).unwrap_or_else(|| panic!("no door `{name}`"))
    }

    /// Whether a person `wide` to each side stands clear of everything but doors.
    pub fn fits(&self, at: Vec2, wide: f32) -> bool {
        (self.solids.iter().filter(|solid| solid.stops())).all(|solid| {
            let near = vec2(at.x.clamp(solid.low.x, solid.high.x), at.y.clamp(solid.low.y, solid.high.y));
            (at - near).dot(at - near) >= wide * wide
        })
    }

    /// `at` pushed out of what it is in, and of the doors in `leaves` that are
    /// locked when `locks` holds one who has no key.
    pub fn pushed(&self, mut at: Vec2, wide: f32, leaves: &[Leaf], locks: bool) -> Vec2 {
        for _ in 0..3 {
            let mut moved = false;
            let mut clear = |low: Vec2, high: Vec2, at: &mut Vec2| {
                let near = vec2(at.x.clamp(low.x, high.x), at.y.clamp(low.y, high.y));
                let away = *at - near;
                let far = away.length();
                if far >= wide {
                    return;
                }
                moved = true;
                if far > 1e-4 {
                    *at = near + away * (wide / far);
                } else {
                    // Inside it: out by the nearest side.
                    let sides = [
                        (at.x - low.x, vec2(low.x - wide, at.y)),
                        (high.x - at.x, vec2(high.x + wide, at.y)),
                        (at.y - low.y, vec2(at.x, low.y - wide)),
                        (high.y - at.y, vec2(at.x, high.y + wide)),
                    ];
                    let best = sides.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
                    *at = best.map_or(*at, |(_, to)| to);
                }
            };
            for solid in self.solids.iter().filter(|solid| solid.stops()) {
                clear(solid.low.ground(), solid.high.ground(), &mut at);
            }
            if locks {
                for (door, _) in self.doors.iter().zip(leaves).filter(|(_, leaf)| leaf.locked) {
                    clear(door.low, door.high, &mut at);
                }
            }
            if !moved {
                break;
            }
        }
        at
    }

    /// The first thing a line from `a` to `b` meets. Glass stops no eye, and with
    /// `shot` no shot either.
    pub fn ray(&self, a: Vec3, b: Vec3, leaves: &[Leaf]) -> Option<Met> {
        let way = b - a;
        let mut best: Option<Met> = None;
        let mut meet = |low: Vec3, high: Vec3| {
            if let Some(met) = enter(a, way, low, high)
                && best.is_none_or(|best| met.share < best.share)
            {
                best = Some(met);
            }
        };
        let (low, high) = (vec3(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)), vec3(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)));
        for solid in &self.solids {
            let apart = solid.low.x > high.x || solid.high.x < low.x || solid.low.y > high.y || solid.high.y < low.y
                || solid.low.z > high.z || solid.high.z < low.z;
            if !apart && solid.stuff != Stuff::Glass {
                meet(solid.low, solid.high);
            }
        }
        for (door, _) in self.doors.iter().zip(leaves).filter(|(_, leaf)| leaf.open < 0.5) {
            meet(door.low.at_height(0.0), door.high.at_height(DOOR));
        }
        best
    }

    pub fn sees(&self, a: Vec3, b: Vec3, leaves: &[Leaf]) -> bool {
        self.ray(a, b, leaves).is_none()
    }

    /// Whether one walks straight from `a` to `b`, doors being no matter.
    pub fn walks(&self, a: Vec2, b: Vec2) -> bool {
        let steps = ((b - a).length() / (CELL * 0.5)).ceil().max(1.0);
        (0..=steps as u32).all(|k| {
            let at = a + (b - a) * (k as f32 / steps);
            self.open[cell_of(at)] || self.fits(at, BODY)
        })
    }

    /// Steps every door: open while anyone in `near`, with whether they have a
    /// key, stands by it.
    pub fn step_doors(&self, leaves: &mut [Leaf], near: &[(Vec2, bool)]) {
        for (door, leaf) in self.doors.iter().zip(leaves).filter(|(_, leaf)| !leaf.gone) {
            let at = |p: Vec2| vec2(p.x.clamp(door.low.x, door.high.x), p.y.clamp(door.low.y, door.high.y));
            let by = near.iter().any(|&(p, key)| (key || !leaf.locked) && (p - at(p)).length() < DOOR_REACH);
            leaf.open = (leaf.open + if by { 0.09 } else { -0.05 }).clamp(0.0, 1.0);
        }
    }

    /// The nearest place to `at` where one stands clear.
    fn nearest_open(&self, at: Vec2) -> Option<usize> {
        let k = cell_of(at);
        if self.open[k] {
            return Some(k);
        }
        let (column, row) = ((k % COLUMNS) as i32, (k / COLUMNS) as i32);
        for ring in 1..6i32 {
            let mut best: Option<(f32, usize)> = None;
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    let (x, y) = (column + dx, row + dy);
                    let round = dx.abs().max(dy.abs()) == ring;
                    if !round || x < 0 || y < 0 || x >= COLUMNS as i32 || y >= ROWS as i32 {
                        continue;
                    }
                    let cell = y as usize * COLUMNS + x as usize;
                    let far = (cell_middle(cell) - at).length();
                    if self.open[cell] && best.is_none_or(|(best, _)| far < best) {
                        best = Some((far, cell));
                    }
                }
            }
            if let Some((_, cell)) = best {
                return Some(cell);
            }
        }
        None
    }

    /// The way from `from` to `to` in straight lines, the first place to walk to
    /// first, or nothing where there is none. With `leaves` it goes through no
    /// door that is locked in it.
    pub fn way(&self, from: Vec2, to: Vec2, leaves: Option<&[Leaf]>) -> Vec<Vec2> {
        if leaves.is_none() && self.walks(from, to) {
            return vec![to];
        }
        let (Some(start), Some(goal)) = (self.nearest_open(from), self.nearest_open(to)) else {
            return Vec::new();
        };
        let shut: Vec<(Vec2, Vec2)> = leaves.map_or_else(Vec::new, |leaves| {
            (self.doors.iter().zip(leaves).filter(|(_, leaf)| leaf.locked))
                .map(|(door, _)| (door.low - vec2(0.3, 0.3), door.high + vec2(0.3, 0.3)))
                .collect()
        });
        let blocked = |k: usize| {
            let at = cell_middle(k);
            shut.iter().any(|(low, high)| at.x > low.x && at.x < high.x && at.y > low.y && at.y < high.y)
        };
        // A star over the cells, 10 a side and 14 a corner.
        const FAR: u32 = u32::MAX;
        let mut cost = vec![FAR; COLUMNS * ROWS];
        let mut came = vec![0u32; COLUMNS * ROWS];
        let guess = |k: usize| {
            let (dx, dy) = ((k % COLUMNS).abs_diff(goal % COLUMNS), (k / COLUMNS).abs_diff(goal / COLUMNS));
            (10 * dx.max(dy) + 4 * dx.min(dy)) as u32
        };
        let mut heap = BinaryHeap::new();
        cost[start] = 0;
        heap.push(Reverse((guess(start), start as u32)));
        while let Some(Reverse((_, k))) = heap.pop() {
            let k = k as usize;
            if k == goal {
                break;
            }
            let (column, row) = ((k % COLUMNS) as i32, (k / COLUMNS) as i32);
            let free = |x: i32, y: i32| {
                x >= 0 && y >= 0 && x < COLUMNS as i32 && y < ROWS as i32
                    && self.open[y as usize * COLUMNS + x as usize]
            };
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (x, y) = (column + dx, row + dy);
                if !free(x, y) || dx != 0 && dy != 0 && !(free(x, row) && free(column, y)) {
                    continue;
                }
                let next = y as usize * COLUMNS + x as usize;
                if blocked(next) {
                    continue;
                }
                let new = cost[k] + if dx != 0 && dy != 0 { 14 } else { 10 };
                if new < cost[next] {
                    cost[next] = new;
                    came[next] = k as u32;
                    heap.push(Reverse((new + guess(next), next as u32)));
                }
            }
        }
        if cost[goal] == FAR {
            return Vec::new();
        }
        let mut cells = vec![goal];
        while let Some(&k) = cells.last()
            && k != start
        {
            cells.push(came[k] as usize);
        }
        cells.reverse();
        let mut points: Vec<Vec2> = cells.into_iter().map(cell_middle).collect();
        if let Some(last) = points.last_mut()
            && self.fits(to, BODY)
        {
            *last = to;
        }
        // Pulled straight.
        let mut way = Vec::new();
        let mut at = from;
        let mut k = 0;
        while k < points.len() {
            let mut next = k;
            while next + 1 < points.len() && next < k + 40 && self.walks(at, points[next + 1]) {
                next += 1;
            }
            at = points[next];
            way.push(at);
            k = next + 1;
        }
        way
    }
}
