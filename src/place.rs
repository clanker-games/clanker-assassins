//! A place: its walls, its doors and what stands in it, all of it boxes, with what
//! stops a step, what stops an eye or a shot, and the ways through it. It never
//! changes in a match but for its doors, whose state is the world's. `gallery`, `pier` and
//! `lodge` have each place's own. Lengths are meters: x to the east, y to the south, z up.
//!
//! Whatever bears a foot is a floor: the ground, a slab, a stair, the top of a crate. So a
//! place has as many floors over one another as it is built with. Who stands somewhere is
//! given as a [`Stand`]: a place on the ground, or one with a height.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::areas::{WayIn, ways};
use crate::cameras::Mount;
use crate::climbs::{Grasp, Line};
use crate::dress::Dress;
use crate::{gallery, lodge, opera, pier, training};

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
/// The room over their feet that one who stands needs, and one who crouches.
pub const TALL: f32 = 1.7;
pub const LOW: f32 = 1.12;
/// From one floor of a house to the next, and how thick what is between them is.
pub const FLOOR: f32 = 4.0;
pub const SLAB: f32 = FLOOR - WALL;
/// What a foot goes up without a thought, and on a stair.
pub const STEP_UP: f32 = 0.25;
const STAIR_UP: f32 = 0.55;

/// Where one stands: on the ground, or somewhere with a height of its own.
pub trait Stand: Copy {
    fn feet(self) -> Vec3;

    /// How far it is to somewhere else, up and down as well.
    fn far(self, other: impl Stand) -> f32 {
        (other.feet() - self.feet()).length()
    }
}

impl Stand for Vec2 {
    fn feet(self) -> Vec3 {
        self.at_height(0.0)
    }
}

impl Stand for Vec3 {
    fn feet(self) -> Vec3 {
        self
    }
}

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
    /// A floor over a floor, a stair, a roof one walks on, and a rail: it stops a step and
    /// no eye.
    Slab,
    Stair,
    Roof,
    Rail,
    /// Poles and boards of a scaffold, and a painted flat of a stage.
    Pole,
    Flat(u8),
    Velvet,
}

impl Stuff {
    /// Whether one can stand on it.
    pub fn bears(self) -> bool {
        !matches!(self, Stuff::Glass | Stuff::Fence | Stuff::Water | Stuff::Drop | Stuff::Hedge | Stuff::Bronze | Stuff::Rail | Stuff::Rubber | Stuff::Stair | Stuff::Pole)
    }

    /// Whether an eye and a shot go through it.
    pub fn is_clear(self) -> bool {
        matches!(self, Stuff::Glass | Stuff::Fence | Stuff::Rail)
    }
}

/// A box that stands in the place.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub low: Vec3,
    pub high: Vec3,
    pub stuff: Stuff,
}

impl Solid {
    /// Whether it stops one whose feet are `z` up and who needs `tall` over them.
    pub fn stops(&self, z: f32, tall: f32) -> bool {
        self.low.z < z + tall && self.high.z > z + if self.stuff == Stuff::Stair { STAIR_UP } else { STEP_UP }
    }

    fn is_under(&self, at: Vec2, more: f32) -> bool {
        at.x > self.low.x - more && at.x < self.high.x + more && at.y > self.low.y - more && at.y < self.high.y + more
    }
}

/// A flight of stairs, which one goes up as on a slope: its corners, the way up along x or
/// y, and the heights of its foot and its head.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    pub on: [f32; 4],
    pub up: Vec2,
    pub from: f32,
    pub to: f32,
}

impl Ramp {
    fn height(&self, at: Vec2) -> Option<f32> {
        let [x0, y0, x1, y1] = self.on;
        if at.x < x0 || at.x > x1 || at.y < y0 || at.y > y1 {
            return None;
        }
        let share = if self.up.x > 0.5 {
            (at.x - x0) / (x1 - x0)
        } else if self.up.x < -0.5 {
            (x1 - at.x) / (x1 - x0)
        } else if self.up.y > 0.5 {
            (at.y - y0) / (y1 - y0)
        } else {
            (y1 - at.y) / (y1 - y0)
        };
        Some(self.from + (self.to - self.from) * share)
    }
}

/// A door: where it is, which way its wall runs and how it is kept.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub low: Vec2,
    pub high: Vec2,
    /// How high the floor is that it stands on.
    pub z: f32,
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

    /// Its middle on its floor.
    pub fn foot(&self) -> Vec3 {
        self.middle().at_height(self.z)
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
    /// Over the ceilings of any house.
    Roof,
    // The opera house: round it, on the street's floor, on the first and over the stage.
    Square,
    Alley,
    Dock,
    StageCourt,
    Lobby,
    Stalls,
    Under,
    Boards,
    Backstage,
    Wardrobe,
    Strongroom,
    BoxOffice,
    Workshop,
    GreenRoom,
    WestStair,
    EastStair,
    CrushBar,
    Balcony,
    Circle,
    RoyalBox,
    Smoking,
    Manager,
    Rehearsal,
    Costumes,
    Dressing,
    Gallery,
    Catwalk,
}

impl Room {
    /// Whether a guest may be there while the house is open.
    pub fn is_public(self) -> bool {
        matches!(self, Room::Street | Room::Garden | Room::Foyer | Room::Hall | Room::West | Room::East | Room::Road
            | Room::Tickets | Room::Waiting | Room::Quay | Room::Point | Room::Drive | Room::Terrace | Room::Lookout | Room::Pines
            | Room::Great | Room::Dining | Room::Library | Room::Reception | Room::Floor | Room::Court
            | Room::Square | Room::Alley | Room::Lobby | Room::Stalls | Room::CrushBar | Room::Balcony | Room::Circle | Room::Smoking)
    }

    /// Whether even those who work there keep out of it.
    pub fn is_private(self) -> bool {
        matches!(self, Room::Office | Room::Guards | Room::Harbormaster | Room::Suite
            | Room::Strongroom | Room::Manager | Room::Dressing | Room::RoyalBox)
    }

    /// Open to all, even where the house is shut.
    pub fn is_street(self) -> bool {
        matches!(self, Room::Street | Room::Road | Room::Drive | Room::Floor | Room::Court | Room::Square | Room::Alley)
    }

    pub fn is_inside(self) -> bool {
        !matches!(self, Room::Street | Room::Garden | Room::Lane | Room::Yard | Room::Road | Room::Service | Room::Quay
            | Room::Point | Room::Berth | Room::Boxes | Room::Sea | Room::Drive | Room::Terrace | Room::Lookout | Room::Pines
            | Room::Pad | Room::LiftYard | Room::Drop | Room::Court | Room::Roof | Room::Square | Room::Alley | Room::Dock | Room::StageCourt | Room::Balcony)
    }

    /// Whether one is in it, on it or at it.
    pub fn lies(self) -> &'static str {
        match self {
            Room::Quay | Room::Terrace | Room::Drive | Room::Pad | Room::Road | Room::Street | Room::Roof
            | Room::Square | Room::Dock | Room::Boards | Room::WestStair | Room::EastStair | Room::Balcony | Room::Gallery | Room::Catwalk => "on",
            Room::Harbormaster | Room::Berth | Room::Lookout | Room::Reception | Room::Point | Room::CrushBar => "at",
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
            Room::Roof => "the roof",
            Room::Square => "Opera Square",
            Room::Alley => "the alley",
            Room::Dock => "the dock",
            Room::StageCourt => "the court",
            Room::Lobby => "the lobby",
            Room::Stalls => "the stalls",
            Room::Under => "the crawl under the stage",
            Room::Boards => "the stage",
            Room::Backstage => "backstage",
            Room::Wardrobe => "the wardrobe",
            Room::Strongroom => "the strongroom",
            Room::BoxOffice => "the box office",
            Room::Workshop => "the workshop",
            Room::GreenRoom => "the green room",
            Room::WestStair => "the west stair",
            Room::EastStair => "the east stair",
            Room::CrushBar => "the bar",
            Room::Balcony => "the balcony",
            Room::Circle => "the circle",
            Room::RoyalBox => "the royal box",
            Room::Smoking => "the smoking room",
            Room::Manager => "the manager's office",
            Room::Rehearsal => "the rehearsal room",
            Room::Costumes => "the costume store",
            Room::Dressing => "the dressing room",
            Room::Gallery => "the stage gallery",
            Room::Catwalk => "the catwalks",
        }
    }
}

/// Something in the place that a hand works at.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: Vec2,
    /// How high the floor is there.
    pub z: f32,
    pub name: &'static str,
}

impl Spot {
    pub fn on(&self) -> Vec3 {
        self.at.at_height(self.z)
    }
}

/// Which place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    Halden,
    Pier,
    Lodge,
    Opera,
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
    /// The rooms that are over others, inner ones first: each on its floor, from a height
    /// to a height.
    pub over: &'static [(Room, [f32; 4], [f32; 2])],
    /// How high what is not on the ground is.
    pub high: High,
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

/// How high the floor is under what a place has only one of.
#[derive(Clone, Copy, Debug, Default)]
pub struct High {
    pub safe: f32,
    pub winch: f32,
    pub tin: f32,
    pub fuses: f32,
    /// What the lamp falls on.
    pub lamp: f32,
    /// Where whoever minds the mark waits for him.
    pub post: f32,
    /// The room where a runaway hides.
    pub refuge: f32,
}

impl High {
    /// All of it on the ground.
    pub const NONE: High = High { safe: 0.0, winch: 0.0, tin: 0.0, fuses: 0.0, lamp: 0.0, post: 0.0, refuge: 0.0 };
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
    pub ramps: Vec<Ramp>,
    /// Ladders, pipes, ledges and ropes.
    pub lines: Vec<Line>,
    /// Which solids are near each stretch of the ground, two meters a side.
    near: Vec<Vec<u16>>,
    spans: (usize, usize),
    /// The floors a person can stand on in each cell of the grid, `levels` to a cell and
    /// the lowest first: how high each is, or `NONE`, and which part of the place it is in,
    /// all of which one can walk through.
    floors: Vec<f32>,
    parts: Vec<u16>,
    levels: usize,
    columns: usize,
    rows: usize,
    /// Where one stands to fight from behind something low.
    pub covers: Vec<Vec3>,
    /// What it is drawn as, made when it is first drawn.
    dress: OnceLock<Dress>,
    /// The ways between its rooms, found when they are first asked for.
    ways: OnceLock<Vec<WayIn>>,
}

/// The cells of the ways' grid, half a meter a side.
const CELL: f32 = 0.5;
/// No floor.
const NONE: f32 = -1000.0;
/// How far down the valley's floor is.
const VOID: f32 = -60.0;
/// The stretches of ground that solids are looked up by.
const SPAN: f32 = 2.0;

/// A gate in a fence: from, to, and the name of its leaf and whether that is locked.
pub type Gate = (f32, f32, Option<(&'static str, bool)>);

pub enum Gap {
    /// Nothing in it, to the height of a door.
    Open,
    Window,
    Leaf(&'static str, bool),
    /// A hole at the foot of it, that only one who crouches gets through.
    Crawl,
    /// Nothing over its foot, which is so high: a wall one looks over, and climbs.
    Low(f32),
}

#[derive(Default)]
pub struct Building {
    pub solids: Vec<Solid>,
    pub doors: Vec<Door>,
    pub hung: Vec<Hung>,
    pub ramps: Vec<Ramp>,
    pub lines: Vec<Line>,
    /// How high the floor is that is built on now: what is given to the rest is over it.
    pub base: f32,
}

impl Building {
    pub fn solid(&mut self, low: Vec3, high: Vec3, stuff: Stuff) {
        let up = vec3(0.0, 0.0, self.base);
        self.solids.push(Solid { low: low + up, high: high + up, stuff });
    }

    /// A floor whose top is `base`, with holes in it.
    pub fn slab(&mut self, on: [f32; 4], thick: f32, stuff: Stuff, holes: &[[f32; 4]]) {
        for [x0, y0, x1, y1] in without(on, holes) {
            self.solid(vec3(x0, y0, -thick), vec3(x1, y1, 0.0), stuff);
        }
    }

    /// Stairs from the floor up to `rise` over it, going up along `up`.
    pub fn stairs(&mut self, on: [f32; 4], up: Vec2, rise: f32) {
        let [x0, y0, x1, y1] = on;
        self.ramps.push(Ramp { on, up, from: self.base, to: self.base + rise });
        let count = (rise / 0.235).ceil() as u32;
        for k in 0..count {
            let (a, b) = (k as f32 / count as f32, (k + 1) as f32 / count as f32);
            let top = rise * b;
            let (low, high) = if up.x > 0.5 {
                (vec2(x0 + (x1 - x0) * a, y0), vec2(x0 + (x1 - x0) * b, y1))
            } else if up.x < -0.5 {
                (vec2(x1 - (x1 - x0) * b, y0), vec2(x1 - (x1 - x0) * a, y1))
            } else if up.y > 0.5 {
                (vec2(x0, y0 + (y1 - y0) * a), vec2(x1, y0 + (y1 - y0) * b))
            } else {
                (vec2(x0, y1 - (y1 - y0) * b), vec2(x1, y1 - (y1 - y0) * a))
            };
            self.solid(low.at_height(0.0), high.at_height(top), Stuff::Stair);
        }
    }

    /// A rail along x or y at `at`, with gaps in it.
    pub fn rail(&mut self, across: bool, at: f32, from: f32, to: f32, gaps: &[(f32, f32)]) {
        let mut here = from;
        for &(a, b) in gaps.iter().chain([&(to, to)]) {
            if a - here > 0.05 {
                self.stand(if across { [here, at - 0.05, a, at + 0.05] } else { [at - 0.05, here, at + 0.05, a] }, 1.0, Stuff::Rail);
            }
            here = b;
        }
    }

    /// A ladder or a pipe on what is behind it, up from the floor to `rise` over it.
    pub fn upright(&mut self, kind: Grasp, at: Vec2, out: Vec2, from: f32, rise: f32) {
        self.lines.push(Line { kind, from: at.at_height(self.base + from), to: at.at_height(self.base + rise), out, foot: None, head: None });
    }

    /// A ledge that hands hold on to, `up` over the floor, from a place to a place.
    pub fn ledge(&mut self, from: Vec2, to: Vec2, out: Vec2, up: f32) {
        self.lines.push(Line { kind: Grasp::Ledge, from: from.at_height(self.base + up), to: to.at_height(self.base + up), out, foot: None, head: None });
    }

    /// A rope one goes down at a run, from a place to a lower one.
    pub fn rope(&mut self, from: Vec3, to: Vec3) {
        let out = (to - from).ground().normalized();
        self.lines.push(Line { kind: Grasp::Rope, from, to, out, foot: None, head: None });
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
            let head = match gap {
                Gap::Open => 2.7,
                Gap::Crawl => LOW + 0.06,
                Gap::Low(_) => WALL,
                _ => DOOR,
            };
            if head < WALL {
                self.solid(vec3(low.x, low.y, head), high, stuff);
            }
            match gap {
                Gap::Open | Gap::Crawl => {}
                Gap::Low(up) => {
                    if *up > 0.0 {
                        let (low, high) = piece(*a, *b, 0.0, *up);
                        self.solid(low, high, stuff);
                    }
                }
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
                        z: self.base,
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
                self.doors.push(Door { low: vec2(x0, y0), high: vec2(x1, y1), z: self.base, across, locked: *locked, name });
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
        self.hung.push(Hung { at: (on + out * 0.02).at_height(self.base + 1.65), size: flat(0.05, 0.16), kind: Trim::Frame });
        self.hung.push(Hung { at: (on + out * 0.045).at_height(self.base + 1.65), size: flat(0.04, 0.0), kind: Trim::Picture(number) });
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
    static PLACES: [OnceLock<Place>; 4 + training::COUNT] = [const { OnceLock::new() }; 4 + training::COUNT];
    let at = match ground {
        Ground::Halden => 0,
        Ground::Pier => 1,
        Ground::Lodge => 2,
        Ground::Opera => 3,
        Ground::Room(room) => 4 + usize::from(room) % training::COUNT,
    };
    PLACES[at].get_or_init(|| match ground {
        Ground::Halden => Place::new(gallery::SPOTS, gallery::build()),
        Ground::Pier => Place::new(pier::SPOTS, pier::build()),
        Ground::Lodge => Place::new(lodge::SPOTS, lodge::build()),
        Ground::Opera => Place::new(opera::SPOTS, opera::build()),
        Ground::Room(_) => {
            let course = &training::COURSES[at - 4];
            Place::new(course.spots, course.raise())
        }
    })
}

/// Places a step off whatever is as high as a chest, all round it.
fn covers(place: &Place) -> Vec<Vec3> {
    let mut covers: Vec<Vec3> = Vec::new();
    let chest = |solid: &&Solid| {
        let foot = if solid.low.z < 0.4 { 0.0 } else { solid.low.z };
        (0.95..1.6).contains(&(solid.high.z - foot)) && !matches!(solid.stuff, Stuff::Rail | Stuff::Stair)
    };
    for low in place.solids.iter().filter(chest) {
        let foot = if low.low.z < 0.4 { 0.0 } else { low.low.z };
        let (a, b, off) = (low.low, low.high, BODY + 0.22);
        let along = |from: f32, to: f32| {
            let count = ((to - from) / 1.1).ceil().max(1.0) as u32;
            (0..count).map(move |k| from + (to - from) * (k as f32 + 0.5) / count as f32)
        };
        let round = along(a.x, b.x).flat_map(|x| [vec2(x, a.y - off), vec2(x, b.y + off)])
            .chain(along(a.y, b.y).flat_map(|y| [vec2(a.x - off, y), vec2(b.x + off, y)]));
        for at in round.map(|at| at.at_height(foot)) {
            if place.fits(at, BODY) && (foot == 0.0 || (place.floor(at) - foot).abs() < 0.05) && covers.iter().all(|other| other.far(at) > 0.6) {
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
    fn new(spots: Spots, Building { solids, doors, hung, ramps, lines, .. }: Building) -> Place {
        let panes = solids.iter().filter(|solid| solid.stuff == Stuff::Glass).map(|solid| (solid.low, solid.high)).collect();
        let (columns, rows) = ((spots.wide / CELL) as usize, (spots.deep / CELL) as usize);
        let spans = ((spots.wide / SPAN).ceil() as usize, (spots.deep / SPAN).ceil() as usize);
        let mut place = Place {
            spots, solids, doors, hung, panes, ramps, lines,
            near: Vec::new(), spans, floors: Vec::new(), parts: Vec::new(), levels: 0, columns, rows, covers: Vec::new(), dress: OnceLock::new(), ways: OnceLock::new(),
        };
        place.near = vec![Vec::new(); spans.0 * spans.1];
        for (k, solid) in place.solids.iter().enumerate() {
            let (a, b) = (place.span_of(solid.low.ground() - vec2(1.0, 1.0)), place.span_of(solid.high.ground() + vec2(1.0, 1.0)));
            for row in a.1..=b.1 {
                for column in a.0..=b.0 {
                    place.near[row * spans.0 + column].push(k as u16);
                }
            }
        }
        place.lay_floors();
        place.covers = covers(&place);
        for k in 0..place.lines.len() {
            let (foot, head) = place.lands(&place.lines[k]);
            (place.lines[k].foot, place.lines[k].head) = (foot, head);
        }
        place
    }

    fn span_of(&self, at: Vec2) -> (usize, usize) {
        let of = |v: f32, count: usize| ((v / SPAN).max(0.0) as usize).min(count - 1);
        (of(at.x, self.spans.0), of(at.y, self.spans.1))
    }

    /// The solids within a meter of `at`, and some others.
    pub(crate) fn solids_about(&self, at: Vec2) -> impl Iterator<Item = &Solid> {
        self.solids_near(at)
    }

    fn solids_near(&self, at: Vec2) -> impl Iterator<Item = &Solid> {
        let (column, row) = self.span_of(at);
        self.near[row * self.spans.0 + column].iter().map(|&k| &self.solids[usize::from(k)])
    }

    /// Finds the floors of each cell, and which hang together.
    fn lay_floors(&mut self) {
        let cells = self.columns * self.rows;
        let mut floors: Vec<Vec<f32>> = Vec::with_capacity(cells);
        for k in 0..cells {
            let at = self.cell_middle(k);
            let mut heights = vec![0.0];
            heights.extend(self.solids_near(at).filter(|solid| solid.stuff.bears() && solid.is_under(at, 0.0)).map(|solid| solid.high.z));
            heights.extend(self.ramps.iter().filter_map(|ramp| ramp.height(at)));
            heights.sort_by(f32::total_cmp);
            heights.dedup_by(|a, b| (*a - *b).abs() < 0.02);
            heights.retain(|&z| {
                let here = at.at_height(z);
                let firm = |off: Vec2| (self.floor((at + off).at_height(z)) - z).abs() < STAIR_UP;
                self.fits(here, BODY + 0.05) && (self.floor(here) - z).abs() < 0.02
                    && (z == 0.0 || [vec2(0.2, 0.0), vec2(-0.2, 0.0), vec2(0.0, 0.2), vec2(0.0, -0.2)].into_iter().all(firm))
            });
            floors.push(heights);
        }
        self.levels = floors.iter().map(Vec::len).max().unwrap_or(0).max(1);
        self.floors = vec![NONE; cells * self.levels];
        for (k, heights) in floors.into_iter().enumerate() {
            for (level, z) in heights.into_iter().enumerate() {
                self.floors[k * self.levels + level] = z;
            }
        }
        self.parts = vec![u16::MAX; self.floors.len()];
        let mut part = 0;
        for first in 0..self.floors.len() {
            if self.floors[first] == NONE || self.parts[first] != u16::MAX {
                continue;
            }
            self.parts[first] = part;
            let mut left = vec![first];
            while let Some(node) = left.pop() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if let Some(next) = self.beside(node, dx, dy)
                        && self.parts[next] == u16::MAX
                    {
                        self.parts[next] = part;
                        left.push(next);
                    }
                }
            }
            part = (part + 1).min(u16::MAX - 1);
        }
    }

    /// The floor one gets to by walking from `node` to the cell so far off, if one does.
    fn beside(&self, node: usize, dx: i32, dy: i32) -> Option<usize> {
        let cell = node / self.levels;
        let (x, y) = ((cell % self.columns) as i32 + dx, (cell / self.columns) as i32 + dy);
        if x < 0 || y < 0 || x >= self.columns as i32 || y >= self.rows as i32 {
            return None;
        }
        let (z, from) = (self.floors[node], self.cell_middle(cell));
        let next = y as usize * self.columns + x as usize;
        let to = self.cell_middle(next);
        (next * self.levels..(next + 1) * self.levels).find(|&other| {
            let step = (self.floors[other] - z).abs();
            step <= STEP_UP + 0.01 || step < STAIR_UP && (self.is_ramp(from.at_height(z), to - from) || self.is_ramp(to.at_height(self.floors[other]), to - from))
        })
    }

    /// Whether one is on stairs at `at` and goes up or down them, and not on from their side.
    fn is_ramp(&self, at: Vec3, way: Vec2) -> bool {
        self.ramps.iter().any(|ramp| way.dot(ramp.up).abs() > way.length() * 0.7 && ramp.height(at.ground()).is_some_and(|z| (z - at.z).abs() < 0.05))
    }

    /// Whether one who walks `way` at `at` keeps clear of an edge they would slip over.
    fn is_firm(&self, at: Vec3, way: Vec2) -> bool {
        let aside = way.normalized().perpendicular() * 0.26;
        self.ramps.is_empty() || at.z < STAIR_UP || [aside, aside * -1.0].into_iter().all(|off| at.z - self.floor(at + off.at_height(0.0)) < STAIR_UP)
    }

    /// How high the floor is under one who stands at `at`: the highest thing that bears
    /// them no more than a step over their feet.
    pub fn floor(&self, at: impl Stand) -> f32 {
        let at = at.feet();
        let (on, mut best) = (at.ground(), if at.z >= -0.01 { 0.0 } else if self.is_void(at.ground()) { VOID } else { at.z });
        for solid in self.solids_near(on) {
            if solid.high.z > best && solid.high.z <= at.z + STEP_UP + 0.01 && solid.stuff.bears() && solid.is_under(on, 0.1) {
                best = solid.high.z;
            }
        }
        for ramp in &self.ramps {
            if let Some(z) = ramp.height(on).filter(|z| *z > best && *z <= at.z + STAIR_UP) {
                best = z;
            }
        }
        best
    }

    /// Whether there is nothing there but a long way down.
    pub fn is_void(&self, at: Vec2) -> bool {
        self.spots.edge.is_some() && self.room(at) == Room::Drop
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

    /// Whether a room on the ground has a floor or a roof of its own over it.
    pub fn is_roofed(&self, at: Vec2) -> bool {
        !self.spots.over.is_empty() || self.solids_near(at).any(|solid| matches!(solid.stuff, Stuff::Roof | Stuff::Slab) && solid.is_under(at, 0.0))
    }

    /// The room somewhere is in.
    pub fn room(&self, at: impl Stand) -> Room {
        let at = at.feet();
        let is_in = |[x0, y0, x1, y1]: &[f32; 4]| at.x >= *x0 && at.x < *x1 && at.y >= *y0 && at.y < *y1;
        // A foot on the last step is up there.
        let over = self.spots.over.iter().find(|(_, on, [from, to])| at.z > from - 0.4 && at.z < to - 0.4 && is_in(on));
        if let Some((room, ..)) = over {
            return *room;
        }
        let on = self.spots.rooms.iter().find(|(_, on)| is_in(on)).map_or(Room::Street, |(room, _)| *room);
        let under = if self.spots.over.is_empty() { WALL } else { FLOOR };
        if at.z > under - 0.4 && on.is_inside() { Room::Roof } else { on }
    }

    pub fn rooms(&self) -> impl Iterator<Item = (Room, Rect)> {
        self.spots.rooms.iter().map(|(room, [x0, y0, x1, y1])| (*room, Rect::new(*x0, *y0, x1 - x0, y1 - y0)))
    }

    /// Whether somewhere is within the lot.
    pub fn holds(&self, at: Vec2) -> bool {
        at.x > 0.0 && at.y > 0.0 && at.x < self.spots.wide && at.y < self.spots.deep
    }

    /// The same with room for whoever stands there.
    pub fn holds_well(&self, at: Vec2) -> bool {
        at.x > 0.4 && at.y > 0.4 && at.x < self.spots.wide - 0.4 && at.y < self.spots.deep - 0.4
    }

    pub fn leaves(&self) -> Vec<Leaf> {
        self.doors.iter().map(|door| Leaf { open: 0.0, locked: door.locked, gone: false }).collect()
    }

    /// The number of the door named `name`.
    pub fn door(&self, name: &str) -> usize {
        self.doors.iter().position(|door| door.name == name).unwrap_or_else(|| panic!("no door `{name}`"))
    }

    /// Whether a person `wide` to each side stands clear of everything but doors.
    pub fn fits(&self, at: impl Stand, wide: f32) -> bool {
        self.fits_as(at, wide, TALL)
    }

    /// The same for one who needs `tall` over their feet.
    pub fn fits_as(&self, at: impl Stand, wide: f32, tall: f32) -> bool {
        let (at, z) = (at.feet().ground(), at.feet().z);
        // What stands for the valley stops a step, and no one who hangs over it.
        (self.solids_near(at).filter(|solid| solid.stops(z, tall) && (z >= 0.0 || solid.stuff != Stuff::Drop))).all(|solid| {
            let near = vec2(at.x.clamp(solid.low.x, solid.high.x), at.y.clamp(solid.low.y, solid.high.y));
            (at - near).dot(at - near) >= wide * wide
        })
    }

    /// `at` pushed out of what it is in, and of the doors in `leaves` that are
    /// locked when `locks` holds one who has no key.
    pub fn pushed(&self, at: impl Stand, wide: f32, leaves: &[Leaf], locks: bool) -> Vec2 {
        self.pushed_as(at, (wide, TALL), leaves, locks)
    }

    /// The same for one so wide and so tall.
    pub fn pushed_as(&self, at: impl Stand, (wide, tall): (f32, f32), leaves: &[Leaf], locks: bool) -> Vec2 {
        let (mut at, z) = (at.feet().ground(), at.feet().z);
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
            for solid in self.solids_near(at).filter(|solid| solid.stops(z, tall)) {
                clear(solid.low.ground(), solid.high.ground(), &mut at);
            }
            if locks {
                let shut = |(door, leaf): &(&Door, &Leaf)| leaf.locked && door.z < z + tall && door.z + DOOR > z + STEP_UP;
                for (door, _) in self.doors.iter().zip(leaves).filter(shut) {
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
            if !apart && !solid.stuff.is_clear() {
                meet(solid.low, solid.high);
            }
        }
        for (door, _) in self.doors.iter().zip(leaves).filter(|(_, leaf)| leaf.open < 0.5) {
            meet(door.low.at_height(door.z), door.high.at_height(door.z + DOOR));
        }
        best
    }

    /// Whether a hand at `a` gets to `b`: over a counter, but through no wall, no window
    /// and no shut door.
    pub fn reaches(&self, a: impl Stand, b: impl Stand, leaves: &[Leaf]) -> bool {
        let (a, b) = (a.feet(), b.feet());
        if (a.z - b.z).abs() > 1.3 {
            return false;
        }
        let up = a.z.max(b.z) + 1.3;
        let (from, way) = (a.ground().at_height(up), (b - a).ground().at_height(0.0));
        let clear = self.solids.iter().all(|solid| solid.low.z > up || solid.high.z < up || enter(from, way, solid.low, solid.high).is_none());
        clear && self.doors.iter().zip(leaves).all(|(door, leaf)| {
            leaf.open >= 0.4 || enter(from, way, door.low.at_height(door.z), door.high.at_height(door.z + DOOR)).is_none()
        })
    }

    pub fn sees(&self, a: Vec3, b: Vec3, leaves: &[Leaf]) -> bool {
        self.ray(a, b, leaves).is_none()
    }

    /// Whether one walks straight from `a` to `b`, doors being no matter.
    pub fn walks(&self, a: impl Stand, b: impl Stand) -> bool {
        let (a, b) = (a.feet(), b.feet());
        let (from, way) = (a.ground(), (b - a).ground());
        let steps = (way.length() / (CELL * 0.5)).ceil().max(1.0);
        let mut z = a.z;
        let gets = (0..=steps as u32).all(|k| {
            let at = from + way * (k as f32 / steps);
            let cell = self.cell_of(at) * self.levels;
            if self.ramps.is_empty() && self.floors[cell..cell + self.levels].iter().any(|floor| (floor - z).abs() < 0.02) {
                return true;
            }
            let floor = self.floor(at.at_height(z));
            if (floor - z).abs() > STEP_UP + 0.01 && !self.is_ramp(at.at_height(floor), way) && !(k > 0 && (floor - z).abs() < STAIR_UP && self.is_ramp((at - way * (1.0 / steps)).at_height(z), way)) {
                return false;
            }
            z = floor;
            self.fits(at.at_height(z), BODY) && self.is_firm(at.at_height(z), way)
        });
        gets && (z - b.z).abs() < 0.8
    }

    /// Steps every door: open while anyone in `near` who may stands by it. Of those who
    /// have a key, and where they walk to next, only one who means to go through it.
    pub fn step_doors(&self, leaves: &mut [Leaf], near: &[(Vec3, Option<Vec2>)]) {
        for (door, leaf) in self.doors.iter().zip(leaves).filter(|(_, leaf)| !leaf.gone) {
            let at = |p: Vec2| vec2(p.x.clamp(door.low.x, door.high.x), p.y.clamp(door.low.y, door.high.y));
            let through = |p: Vec2, next: Vec2| {
                let (a, b) = ((door.low - vec2(0.2, 0.2)).at_height(0.0), (door.high + vec2(0.2, 0.2)).at_height(2.0));
                enter(p.at_height(1.0), (next - p).at_height(0.0), a, b).is_some()
            };
            let by = near.iter().filter(|(p, _)| (p.z - door.z).abs() < 1.5).any(|&(p, next)| {
                let p = p.ground();
                let far = (p - at(p)).length();
                far < DOOR_REACH && next.map_or(!leaf.locked, |next| far < 0.45 || through(p, next))
            });
            leaf.open = (leaf.open + if by { 0.09 } else { -0.05 }).clamp(0.0, 1.0);
        }
    }

    /// The nearest floor to `at` where one stands clear, about as high.
    fn nearest_open(&self, at: Vec3) -> Option<usize> {
        let (columns, rows) = (self.columns, self.rows);
        let k = self.cell_of(at.ground());
        // Of the floors of a cell the one nearest to their feet.
        let of = |cell: usize| {
            let nodes = cell * self.levels..(cell + 1) * self.levels;
            let off = |node: &usize| (self.floors[*node] - at.z).abs();
            nodes.filter(|node| off(node) < 0.8).min_by(|a, b| off(a).total_cmp(&off(b)))
        };
        if let Some(node) = of(k) {
            return Some(node);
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
                    let far = (self.cell_middle(cell) - at.ground()).length();
                    if let Some(node) = of(cell).filter(|_| best.is_none_or(|(best, _)| far < best)) {
                        best = Some((far, node));
                    }
                }
            }
            if let Some((_, node)) = best {
                return Some(node);
            }
        }
        None
    }

    /// Which part of the place somewhere is in, all of which one can walk through, stairs
    /// and locked doors included.
    pub fn part(&self, at: impl Stand) -> Option<u16> {
        self.nearest_open(at.feet()).map(|node| self.parts[node])
    }

    /// The place nearest to `to` that one gets to on foot from the part `part`: under it,
    /// or beside it, for one who cannot climb.
    fn nearest_in(&self, part: u16, to: Vec3) -> Option<usize> {
        const FAR: i32 = 24;
        let k = self.cell_of(to.ground());
        let (column, row) = ((k % self.columns) as i32, (k / self.columns) as i32);
        let mut best: Option<(f32, usize)> = None;
        for y in (row - FAR).max(0)..(row + FAR + 1).min(self.rows as i32) {
            for x in (column - FAR).max(0)..(column + FAR + 1).min(self.columns as i32) {
                let cell = y as usize * self.columns + x as usize;
                let far = (self.cell_middle(cell) - to.ground()).length();
                for node in (cell * self.levels..(cell + 1) * self.levels).filter(|&node| self.parts[node] == part) {
                    let far = far + (self.floors[node] - to.z).abs() * 1.5;
                    if best.is_none_or(|(best, _)| far < best) {
                        best = Some((far, node));
                    }
                }
            }
        }
        best.map(|(_, node)| node)
    }

    /// The way from `from` to `to` in straight lines, the first place to walk to
    /// first, or nothing where there is none. With `leaves` it goes through no
    /// door that is locked in it.
    pub fn way(&self, from: impl Stand, to: impl Stand, leaves: Option<&[Leaf]>) -> Vec<Vec2> {
        self.way_round(from, to, leaves, &[])
    }

    /// The same, going a long way round rather than through any of the rooms `shuns`. To
    /// somewhere up or down that one only climbs to, it goes as near as one walks.
    pub fn way_round(&self, from: impl Stand, to: impl Stand, leaves: Option<&[Leaf]>, shuns: &[Room]) -> Vec<Vec2> {
        self.way_up(from.feet(), to.feet(), leaves, shuns).into_iter().map(Vec3::ground).collect()
    }

    /// The same, with the heights.
    pub fn way_up(&self, from: Vec3, to: Vec3, leaves: Option<&[Leaf]>, shuns: &[Room]) -> Vec<Vec3> {
        let columns = self.columns;
        if leaves.is_none() && self.walks(from, to) {
            return vec![to];
        }
        let Some(start) = self.nearest_open(from) else {
            return Vec::new();
        };
        let (mut goal, mut to) = (self.nearest_open(to), to);
        let apart = goal.is_none_or(|goal| self.parts[goal] != self.parts[start]);
        if apart && (to.z > 0.5 || from.z > 0.5) {
            goal = self.nearest_in(self.parts[start], to);
            to = goal.map_or(to, |node| self.stands_on(node));
        } else if apart {
            return Vec::new();
        }
        let Some(goal) = goal else {
            return Vec::new();
        };
        let shut: Vec<(Vec3, Vec3)> = leaves.map_or_else(Vec::new, |leaves| {
            (self.doors.iter().zip(leaves).filter(|(_, leaf)| leaf.locked))
                .map(|(door, _)| ((door.low - vec2(0.3, 0.3)).at_height(door.z - 0.5), (door.high + vec2(0.3, 0.3)).at_height(door.z + 1.5)))
                .collect()
        });
        // Whoever lies in the frame of a door is got to from their side of it.
        let blocked = |node: usize| {
            if node == goal {
                return false;
            }
            let at = self.stands_on(node);
            shut.iter().any(|(low, high)| at.x > low.x && at.x < high.x && at.y > low.y && at.y < high.y && at.z > low.z && at.z < high.z)
        };
        // A star over the cells, 10 a side and 14 a corner.
        const FAR: u32 = u32::MAX;
        let mut cost = vec![FAR; self.floors.len()];
        let mut came = vec![0u32; self.floors.len()];
        let aim = goal / self.levels;
        let guess = |node: usize| {
            let k = node / self.levels;
            let (dx, dy) = ((k % columns).abs_diff(aim % columns), (k / columns).abs_diff(aim / columns));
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
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let Some(next) = self.beside(k, dx, dy) else {
                    continue;
                };
                if dx != 0 && dy != 0 && (self.beside(k, dx, 0).is_none() || self.beside(k, 0, dy).is_none()) || blocked(next) {
                    continue;
                }
                let shun = if !shuns.is_empty() && shuns.contains(&self.room(self.stands_on(next))) { 90 } else { 0 };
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
        let mut points: Vec<Vec3> = cells.into_iter().map(|node| self.stands_on(node)).collect();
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

    /// Where one stands who is on a floor of the grid.
    fn stands_on(&self, node: usize) -> Vec3 {
        self.cell_middle(node / self.levels).at_height(self.floors[node])
    }
}

/// `on` without the parts of it that are in `holes`, in boxes.
pub fn without(on: [f32; 4], holes: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let mut left = vec![on];
    for &[a, b, c, d] in holes {
        left = left.into_iter().flat_map(|[x0, y0, x1, y1]| {
            let (a, b, c, d) = (a.max(x0), b.max(y0), c.min(x1), d.min(y1));
            if a >= c || b >= d {
                return vec![[x0, y0, x1, y1]];
            }
            [[x0, y0, x1, b], [x0, d, x1, y1], [x0, b, a, d], [c, b, x1, d]].into_iter().filter(|[x0, y0, x1, y1]| x1 - x0 > 0.001 && y1 - y0 > 0.001).collect()
        }).collect();
    }
    left
}
