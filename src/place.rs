//! A place: its walls, its doors and what stands in it, all of it boxes, with what
//! stops a step, what stops an eye or a shot, and the ways through it. It never
//! changes in a match but for its doors, whose state is the world's. `gallery` `gallery`, `pier`
//! and `lodge` have each place's own.. Lengths are meters: x to the east, y to the south,
//! z up.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::areas::{WayIn, ways};
use crate::cameras::Mount;
use crate::dress::Dress;
use crate::{gallery, lodge, pier, training};

/// Units of the scene a meter.
pub const M: f32 = 8.0;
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
    /// Walls of a terminal and of its rooms, and of a shed.
    Panel,
    Tile,
    Rust,
    Steel,
    Orange,
    Yellow,
    Boat,
    Curb,
    /// A box as ships carry them, of a color by its number.
    Container(u8),
    /// Wire: it stops a step, and no eye and no shot.
    Fence,
    /// The sea. No one walks on it, and it is drawn lower than it is.
    Water,
    /// Logs, planks and snow, and what is past an edge, where there is nothing.
    Log,
    Pine,
    Snow,
    Drop,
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

    /// How wide a leaf of it is: a wide door has two.
    pub fn leaf(&self) -> f32 {
        let size = self.high - self.low;
        let long = size.x.max(size.y);
        if long > 1.8 { long / 2.0 } else { long }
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
    Road,
    Tickets,
    Waiting,
    Baggage,
    Harbormaster,
    Service,
    Quay,
    Point,
    Berth,
    Boxes,
    Shed,
    Sea,
    Drive,
    Terrace,
    Lookout,
    Pines,
    Pad,
    LiftYard,
    LiftHouse,
    Great,
    Dining,
    Library,
    Reception,
    Kitchen,
    Suite,
    Drop,
    /// Of a training room: where one begins, where no guest may be, and one with no roof.
    Floor,
    Closed,
    Court,
}

impl Room {
    /// Whether a guest may be there while the house is open.
    pub fn is_public(self) -> bool {
        matches!(self, Room::Street | Room::Garden | Room::Foyer | Room::Hall | Room::West | Room::East | Room::Road
            | Room::Tickets | Room::Waiting | Room::Quay | Room::Point | Room::Drive | Room::Terrace | Room::Lookout | Room::Pines
            | Room::Great | Room::Dining | Room::Library | Room::Reception | Room::Floor | Room::Court)
    }

    /// Whether even those who work there keep out of it.
    pub fn is_private(self) -> bool {
        matches!(self, Room::Office | Room::Guards | Room::Harbormaster | Room::Suite)
    }

    /// Open to all, even where the house is shut.
    pub fn is_street(self) -> bool {
        matches!(self, Room::Street | Room::Road | Room::Drive | Room::Floor | Room::Court)
    }

    pub fn is_inside(self) -> bool {
        !matches!(self, Room::Street | Room::Garden | Room::Lane | Room::Yard | Room::Road | Room::Service | Room::Quay
            | Room::Point | Room::Berth | Room::Boxes | Room::Sea | Room::Drive | Room::Terrace | Room::Lookout | Room::Pines
            | Room::Pad | Room::LiftYard | Room::Drop | Room::Court)
    }

    /// Whether one is in it, on it or at it.
    pub fn lies(self) -> &'static str {
        match self {
            Room::Quay | Room::Terrace | Room::Drive | Room::Pad | Room::Road | Room::Street => "on",
            Room::Harbormaster | Room::Berth | Room::Lookout | Room::Reception | Room::Point => "at",
            _ => "in",
        }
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
            Room::Road => "Harbor Road",
            Room::Tickets => "the ticket hall",
            Room::Waiting => "the waiting hall",
            Room::Baggage => "the baggage room",
            Room::Harbormaster => "the harbormaster's",
            Room::Service => "the service way",
            Room::Quay => "the quay",
            Room::Point => "the end of the quay",
            Room::Berth => "the berth",
            Room::Boxes => "the yard",
            Room::Shed => "the customs shed",
            Room::Sea => "the sea",
            Room::Drive => "the drive",
            Room::Terrace => "the terrace",
            Room::Lookout => "the lookout",
            Room::Pines => "the pines",
            Room::Pad => "the landing pad",
            Room::LiftYard => "the lift yard",
            Room::LiftHouse => "the lift house",
            Room::Great => "the great room",
            Room::Dining => "the dining room",
            Room::Library => "the library",
            Room::Reception => "the reception",
            Room::Kitchen => "the kitchen",
            Room::Suite => "the suite",
            Room::Drop => "the drop",
            Room::Floor => "the training floor",
            Room::Closed => "a closed room",
            Room::Court => "the court",
        }
    }
}

/// Something in the place that a hand works at.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: Vec2,
    pub name: &'static str,
}

/// Which place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    Halden,
    Pier,
    Lodge,
    /// A training room, by its number.
    Room(u8),
}

/// The room where a mark is alone, and where whoever minds him waits meanwhile.
#[derive(Clone, Copy, Debug)]
pub struct Alone {
    pub room: Room,
    pub post: Vec2,
    pub facing: f32,
}

/// The light of a place: its sky at the horizon and above, the way toward the light,
/// and the colors of the light and of the shade.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    pub horizon: Color,
    pub above: Color,
    pub light: Vec3,
    pub warm: Color,
    pub shade: Color,
}

/// Where the two stand while the book is open, the middle between them, and where
/// they are seen from.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub from: Vec3,
    pub to: Vec3,
    pub stand: Vec3,
}

/// What is where in a place, for the rules and for the picture.
#[derive(Clone, Copy, Debug)]
pub struct Spots {
    pub ground: Ground,
    pub wide: f32,
    pub deep: f32,
    /// Each room's box on the floor, those inside before those round them.
    pub rooms: &'static [(Room, [f32; 4])],
    /// Where the safe of a loud page is, by its front.
    pub safe: Vec2,
    /// Bins and hampers a body goes into.
    pub bins: &'static [Spot],
    /// Heaps of stones, where a pocket is filled with rocks.
    pub stones: &'static [Vec2],
    /// Where those who come on a loud page come in.
    pub come_in: [Vec2; 4],
    /// The way out for whoever is only there, and where they are gone: to the west of
    /// it and to the east.
    pub front: Vec2,
    pub flees: [Vec2; 2],
    pub alone: &'static [Alone],
    /// What looks like bad luck: what hangs and what holds it, a tin of poison and
    /// the mark's own glass, and an edge he looks at the sea from. The foot of what
    /// hangs is `hangs` up, and it is `wide_lamp` each way.
    pub lamp: Vec2,
    pub hangs: f32,
    pub wide_lamp: f32,
    pub edge: Option<Vec2>,
    pub winch: Vec2,
    /// The box of the house's power on an outside wall, and the way out from the wall.
    pub fuses: Vec2,
    pub fuses_out: Vec2,
    pub cameras: &'static [Mount],
    /// Balconies over the lot, by the middle of their floors.
    pub nests: &'static [Vec3],
    /// How often the guns on the ridge bring the snow down, over which no one hears a
    /// thing, where there are any.
    pub guns: Option<u32>,
    pub tin: Option<Vec2>,
    pub glass: Option<Vec3>,
    pub stage: Stage,
    /// Street lamps.
    pub lights: &'static [Vec2],
    pub mood: Mood,
}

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
    /// A tongue of a fire.
    Fire,
    Carpet,
    Skirting,
    Line,
    /// A flat stretch of ground of a color of its own.
    Slab(u32),
    /// A thin mark of one.
    Paint(u32),
}

/// The place, made once.
pub struct Place {
    pub spots: Spots,
    pub solids: Vec<Solid>,
    pub doors: Vec<Door>,
    pub hung: Vec<Hung>,
    /// The panes of the windows, from corner to corner.
    pub panes: Vec<(Vec3, Vec3)>,
    /// Which cells of the grid a person can stand in.
    open: Vec<bool>,
    columns: usize,
    rows: usize,
    /// Where one stands to fight from behind something low.
    pub covers: Vec<Vec2>,
    /// What it is drawn as, made when it is first drawn.
    dress: OnceLock<Dress>,
    /// The ways between its rooms, found when they are first asked for.
    ways: OnceLock<Vec<WayIn>>,
}

/// The cells of the ways' grid, half a meter a side.
const CELL: f32 = 0.5;

/// A gate in a fence: from, to, and the name of its leaf and whether that is locked.
pub type Gate = (f32, f32, Option<(&'static str, bool)>);

pub enum Gap {
    /// Nothing in it, to the height of a door.
    Open,
    Window,
    Leaf(&'static str, bool),
}

pub struct Building {
    pub solids: Vec<Solid>,
    pub doors: Vec<Door>,
    pub hung: Vec<Hung>,
}

impl Building {
    pub fn solid(&mut self, low: Vec3, high: Vec3, stuff: Stuff) {
        self.solids.push(Solid { low, high, stuff });
    }

    /// A box on the floor from corner to corner, `tall` high.
    pub fn stand(&mut self, [x0, y0, x1, y1]: [f32; 4], tall: f32, stuff: Stuff) {
        self.solid(vec3(x0, y0, 0.0), vec3(x1, y1, tall), stuff);
    }

    /// A wall along x or along y at `at`, from `from` to `to`, with gaps in it.
    pub fn wall(&mut self, across: bool, at: f32, from: f32, to: f32, stuff: Stuff, gaps: &[(f32, f32, Gap)]) {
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

    /// Wire on posts, along x or y at `at`, with gates in it: open, or with a leaf.
    pub fn fence(&mut self, across: bool, at: f32, from: f32, to: f32, gates: &[Gate]) {
        let piece = |a: f32, b: f32| if across { [a, at - 0.05, b, at + 0.05] } else { [at - 0.05, a, at + 0.05, b] };
        let mut here = from;
        for (a, b, leaf) in gates {
            self.stand(piece(here, *a), DOOR, Stuff::Fence);
            if let Some((name, locked)) = leaf {
                let [x0, y0, x1, y1] = piece(*a, *b);
                self.doors.push(Door { low: vec2(x0, y0), high: vec2(x1, y1), across, locked: *locked, name });
            }
            here = *b;
        }
        self.stand(piece(here, to), DOOR, Stuff::Fence);
    }

    /// A car along x, from its corner to the north west.
    pub fn car(&mut self, x: f32, y: f32, long: f32) {
        use Stuff::{Car, Rubber};
        self.solid(vec3(x, y, 0.28), vec3(x + long, y + 1.9, 0.95), Car);
        self.solid(vec3(x + 1.0, y + 0.15, 0.95), vec3(x + long - 0.7, y + 1.75, 1.45), Car);
        for (w, side) in [(0.8, y - 0.05), (0.8, y + 1.7), (long - 0.9, y - 0.05), (long - 0.9, y + 1.7)] {
            self.solid(vec3(x + w - 0.33, side, 0.0), vec3(x + w + 0.33, side + 0.24, 0.66), Rubber);
        }
    }

    /// A picture on the wall at `at`, facing the way `out` along x or y.
    pub fn picture(&mut self, at: Vec2, out: Vec2, wide: f32, tall: f32, number: u8) {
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
    pub fn plinth(&mut self, at: Vec2, tall: f32, stuff: Stuff) {
        self.stand([at.x - 0.35, at.y - 0.35, at.x + 0.35, at.y + 0.35], 1.0, Stuff::Marble);
        self.solid(vec3(at.x - 0.16, at.y - 0.16, 1.0), vec3(at.x + 0.16, at.y + 0.16, 1.0 + tall * 0.55), stuff);
        self.solid(vec3(at.x - 0.1, at.y - 0.22, 1.0 + tall * 0.55), vec3(at.x + 0.12, at.y + 0.1, 1.0 + tall), stuff);
    }
}

/// The place `ground`, made once and the same for everyone.
pub fn place(ground: Ground) -> &'static Place {
    static PLACES: [OnceLock<Place>; 3 + training::COUNT] = [const { OnceLock::new() }; 3 + training::COUNT];
    let at = match ground {
        Ground::Halden => 0,
        Ground::Pier => 1,
        Ground::Lodge => 2,
        Ground::Room(room) => 3 + usize::from(room) % training::COUNT,
    };
    PLACES[at].get_or_init(|| match ground {
        Ground::Halden => Place::new(gallery::SPOTS, gallery::build()),
        Ground::Pier => Place::new(pier::SPOTS, pier::build()),
        Ground::Lodge => Place::new(lodge::SPOTS, lodge::build()),
        Ground::Room(_) => {
            let course = &training::COURSES[at - 3];
            Place::new(course.spots, course.raise())
        }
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
    fn new(spots: Spots, Building { solids, doors, hung }: Building) -> Place {
        let panes = solids.iter().filter(|solid| solid.stuff == Stuff::Glass).map(|solid| (solid.low, solid.high)).collect();
        let (columns, rows) = ((spots.wide / CELL) as usize, (spots.deep / CELL) as usize);
        let mut place = Place { spots, solids, doors, hung, panes, open: Vec::new(), columns, rows, covers: Vec::new(), dress: OnceLock::new(), ways: OnceLock::new() };
        place.open = (0..rows * columns).map(|k| place.fits(place.cell_middle(k), BODY + 0.05)).collect();
        place.covers = covers(&place);
        place
    }

    /// What the picture has in place of its boxes, and all it has besides them.
    pub fn dress(&self) -> &Dress {
        self.dress.get_or_init(|| Dress::of(self))
    }

    /// Where one walks from one room into another.
    pub fn ways(&self) -> &[WayIn] {
        self.ways.get_or_init(|| ways(self))
    }

    fn cell_middle(&self, k: usize) -> Vec2 {
        vec2((k % self.columns) as f32 + 0.5, (k / self.columns) as f32 + 0.5) * CELL
    }

    fn cell_of(&self, at: Vec2) -> usize {
        let column = ((at.x / CELL) as usize).min(self.columns - 1);
        let row = ((at.y / CELL) as usize).min(self.rows - 1);
        row * self.columns + column
    }

    /// The room somewhere is in.
    pub fn room(&self, at: Vec2) -> Room {
        (self.spots.rooms.iter())
            .find(|(_, [x0, y0, x1, y1])| at.x >= *x0 && at.x < *x1 && at.y >= *y0 && at.y < *y1)
            .map_or(Room::Street, |(room, _)| *room)
    }

    pub fn rooms(&self) -> impl Iterator<Item = (Room, Rect)> {
        self.spots.rooms.iter().map(|(room, [x0, y0, x1, y1])| (*room, Rect::new(*x0, *y0, x1 - x0, y1 - y0)))
    }

    /// Whether somewhere is within the lot.
    pub fn holds(&self, at: Vec2) -> bool {
        at.x > 0.0 && at.y > 0.0 && at.x < self.spots.wide && at.y < self.spots.deep
    }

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
            if !apart && !matches!(solid.stuff, Stuff::Glass | Stuff::Fence) {
                meet(solid.low, solid.high);
            }
        }
        for (door, _) in self.doors.iter().zip(leaves).filter(|(_, leaf)| leaf.open < 0.5) {
            meet(door.low.at_height(0.0), door.high.at_height(DOOR));
        }
        best
    }

    /// Whether a hand at `a` gets to `b`: over a counter, but through no wall, no window
    /// and no shut door.
    pub fn reaches(&self, a: Vec2, b: Vec2, leaves: &[Leaf]) -> bool {
        let (from, way) = (a.at_height(1.3), (b - a).at_height(0.0));
        let clear = self.solids.iter().all(|solid| solid.low.z > 1.3 || solid.high.z < 1.3 || enter(from, way, solid.low, solid.high).is_none());
        clear && self.doors.iter().zip(leaves).all(|(door, leaf)| {
            leaf.open >= 0.4 || enter(from, way, door.low.at_height(0.0), door.high.at_height(DOOR)).is_none()
        })
    }

    pub fn sees(&self, a: Vec3, b: Vec3, leaves: &[Leaf]) -> bool {
        self.ray(a, b, leaves).is_none()
    }

    /// Whether one walks straight from `a` to `b`, doors being no matter.
    pub fn walks(&self, a: Vec2, b: Vec2) -> bool {
        let steps = ((b - a).length() / (CELL * 0.5)).ceil().max(1.0);
        (0..=steps as u32).all(|k| {
            let at = a + (b - a) * (k as f32 / steps);
            self.open[self.cell_of(at)] || self.fits(at, BODY)
        })
    }

    /// Steps every door: open while anyone in `near` who may stands by it. Of those who
    /// have a key, and where they walk to next, only one who means to go through it.
    pub fn step_doors(&self, leaves: &mut [Leaf], near: &[(Vec2, Option<Vec2>)]) {
        for (door, leaf) in self.doors.iter().zip(leaves).filter(|(_, leaf)| !leaf.gone) {
            let at = |p: Vec2| vec2(p.x.clamp(door.low.x, door.high.x), p.y.clamp(door.low.y, door.high.y));
            let through = |p: Vec2, next: Vec2| {
                let (a, b) = ((door.low - vec2(0.2, 0.2)).at_height(0.0), (door.high + vec2(0.2, 0.2)).at_height(2.0));
                enter(p.at_height(1.0), (next - p).at_height(0.0), a, b).is_some()
            };
            let by = near.iter().any(|&(p, next)| {
                let far = (p - at(p)).length();
                far < DOOR_REACH && next.map_or(!leaf.locked, |next| far < 0.45 || through(p, next))
            });
            leaf.open = (leaf.open + if by { 0.09 } else { -0.05 }).clamp(0.0, 1.0);
        }
    }

    /// The nearest place to `at` where one stands clear.
    fn nearest_open(&self, at: Vec2) -> Option<usize> {
        let (columns, rows) = (self.columns, self.rows);
        let k = self.cell_of(at);
        if self.open[k] {
            return Some(k);
        }
        let (column, row) = ((k % columns) as i32, (k / columns) as i32);
        for ring in 1..6i32 {
            let mut best: Option<(f32, usize)> = None;
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    let (x, y) = (column + dx, row + dy);
                    let round = dx.abs().max(dy.abs()) == ring;
                    if !round || x < 0 || y < 0 || x >= columns as i32 || y >= rows as i32 {
                        continue;
                    }
                    let cell = y as usize * columns + x as usize;
                    let far = (self.cell_middle(cell) - at).length();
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
        self.way_round(from, to, leaves, &[])
    }

    /// The same, going a long way round rather than through any of the rooms `shuns`.
    pub fn way_round(&self, from: Vec2, to: Vec2, leaves: Option<&[Leaf]>, shuns: &[Room]) -> Vec<Vec2> {
        let (columns, rows) = (self.columns, self.rows);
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
            let at = self.cell_middle(k);
            shut.iter().any(|(low, high)| at.x > low.x && at.x < high.x && at.y > low.y && at.y < high.y)
        };
        // A star over the cells, 10 a side and 14 a corner.
        const FAR: u32 = u32::MAX;
        let mut cost = vec![FAR; columns * rows];
        let mut came = vec![0u32; columns * rows];
        let guess = |k: usize| {
            let (dx, dy) = ((k % columns).abs_diff(goal % columns), (k / columns).abs_diff(goal / columns));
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
            let (column, row) = ((k % columns) as i32, (k / columns) as i32);
            let free = |x: i32, y: i32| {
                x >= 0 && y >= 0 && x < columns as i32 && y < rows as i32
                    && self.open[y as usize * columns + x as usize]
            };
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (x, y) = (column + dx, row + dy);
                if !free(x, y) || dx != 0 && dy != 0 && !(free(x, row) && free(column, y)) {
                    continue;
                }
                let next = y as usize * columns + x as usize;
                if blocked(next) {
                    continue;
                }
                let shun = if !shuns.is_empty() && shuns.contains(&self.room(self.cell_middle(next))) { 90 } else { 0 };
                let new = cost[k] + shun + if dx != 0 && dy != 0 { 14 } else { 10 };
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
        let mut points: Vec<Vec2> = cells.into_iter().map(|k| self.cell_middle(k)).collect();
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
