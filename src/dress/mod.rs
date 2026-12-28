//! How a place is dressed: which model is drawn in place of the boxes the rules have,
//! and what hangs on walls, lies on tables and floors, and stands where no one walks.
//! Nothing here is of the rules: what stops a step, an eye or a shot is `place`'s. The
//! models are solids of `assets/props.mesh`, which `examples/props` makes: each has a
//! kind, a paint and a size, and is made for just that size. Its front is to the south
//! until it is turned.

mod halden;
mod lodge;
mod opera;
mod pier;
pub mod shell;

use engine::assets::Assets;
use engine::prelude::*;

use crate::place::{FLOOR, Ground, Hung, Place, Room, Stuff, Trim, WALL};
use crate::town::Upper;

/// What a model is made from. Its size is in centimeters: across its front, from front
/// to back, and up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Model {
    pub kind: &'static str,
    pub paint: u8,
    pub size: [u16; 3],
}

impl Model {
    pub fn name(&self) -> String {
        let [wide, deep, tall] = self.size;
        format!("{}{}_{wide}_{deep}_{tall}", self.kind, self.paint)
    }
}

/// A model where it stands, by the middle of its foot, in meters.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub model: Model,
    pub at: Vec3,
    pub turn: f32,
}

/// The way a front faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    South,
    West,
    North,
    East,
}

impl Face {
    fn turn(self) -> f32 {
        std::f32::consts::FRAC_PI_2 * match self {
            Face::South => 0.0,
            Face::West => 1.0,
            Face::North => 2.0,
            Face::East => 3.0,
        }
    }

    pub fn out(self) -> Vec2 {
        match self {
            Face::South => vec2(0.0, 1.0),
            Face::West => vec2(-1.0, 0.0),
            Face::North => vec2(0.0, -1.0),
            Face::East => vec2(1.0, 0.0),
        }
    }

    fn is_across(self) -> bool {
        matches!(self, Face::South | Face::North)
    }
}

/// What a place is dressed in, before the models are looked up.
pub struct Plan {
    pub props: Vec<Prop>,
    /// Which solids and which hung things a model stands in for.
    pub solids: Vec<bool>,
    pub hung: Vec<bool>,
    pub shells: Vec<shell::Shell>,
}

/// Dresses a place.
pub struct Dresser<'a> {
    place: &'a Place,
    plan: Plan,
    /// The floor that is being dressed, where there is more than one: heights are from it,
    /// and only what stands on it counts.
    floor: Option<f32>,
}

impl Dresser<'_> {
    /// Goes on to the floor that is `up`.
    pub fn on_floor(&mut self, up: f32) {
        self.floor = Some(up);
    }

    /// `kind` in place of the boxes that stand within `on`, as large as they are together.
    pub fn over(&mut self, on: [f32; 4], kind: &'static str, paint: u8, face: Face) {
        let [x0, y0, x1, y1] = on;
        let mut round: Option<(Vec3, Vec3)> = None;
        for (solid, worn) in self.place.solids.iter().zip(&mut self.plan.solids) {
            let within = solid.low.x > x0 - 0.02 && solid.low.y > y0 - 0.02 && solid.high.x < x1 + 0.02 && solid.high.y < y1 + 0.02;
            let here = self.floor.is_none_or(|floor| solid.low.z > floor - 0.02 && solid.low.z < floor + 2.5);
            if within && here && !*worn {
                *worn = true;
                let (low, high) = round.unwrap_or((solid.low, solid.high));
                round = Some((
                    vec3(low.x.min(solid.low.x), low.y.min(solid.low.y), low.z.min(solid.low.z)),
                    vec3(high.x.max(solid.high.x), high.y.max(solid.high.y), high.z.max(solid.high.z)),
                ));
            }
        }
        let (low, high) = round.unwrap_or_else(|| panic!("no box for a {kind} at {on:?}"));
        self.fit(low, high, kind, paint, face);
    }

    /// `kind` from corner to corner.
    fn fit(&mut self, low: Vec3, high: Vec3, kind: &'static str, paint: u8, face: Face) {
        let size = high - low;
        let (wide, deep) = if face.is_across() { (size.x, size.y) } else { (size.y, size.x) };
        let at = ((low + high) * 0.5).ground().at_height(low.z);
        self.push(kind, paint, [wide, deep, size.z], at, face.turn());
    }

    /// `kind` of `size` meters, across, deep and high, with its foot at `at`.
    pub fn add(&mut self, kind: &'static str, paint: u8, size: [f32; 3], at: Vec3, turn: f32) {
        self.push(kind, paint, size, at + vec3(0.0, 0.0, self.floor.unwrap_or(0.0)), turn);
    }

    fn push(&mut self, kind: &'static str, paint: u8, size: [f32; 3], at: Vec3, turn: f32) {
        let size = size.map(|v| (v * 100.0).round().max(1.0) as u16);
        self.plan.props.push(Prop { model: Model { kind, paint, size }, at, turn });
    }

    /// The same at a place in three numbers, facing one way.
    pub fn set(&mut self, kind: &'static str, paint: u8, size: [f32; 3], [x, y, z]: [f32; 3], face: Face) {
        self.add(kind, paint, size, vec3(x, y, z), face.turn());
    }

    /// A flat thing on the floor, from corner to corner.
    pub fn lay(&mut self, kind: &'static str, paint: u8, [x0, y0, x1, y1]: [f32; 4], up: f32, face: Face) {
        let up = up + self.floor.unwrap_or(0.0);
        self.fit(vec3(x0, y0, up), vec3(x1, y1, up + 0.02), kind, paint, face);
    }

    /// Something flat against a wall whose middle runs through `at`, `up` to its foot.
    pub fn hang(&mut self, kind: &'static str, paint: u8, size: [f32; 3], at: Vec2, up: f32, face: Face) {
        let out = face.out() * (0.165 + size[1] / 2.0);
        self.add(kind, paint, size, (at + out).at_height(up), face.turn());
    }

    /// The pictures of the place, each a painting of its own, in `frame`'s kind.
    fn pictures(&mut self, frame: &'static str, light: bool) {
        let place = self.place;
        let mut number = 0;
        for (k, hung) in place.hung.iter().enumerate() {
            match hung.kind {
                Trim::Frame => self.plan.hung[k] = true,
                Trim::Picture(_) => {
                    self.plan.hung[k] = true;
                    let face = picture_face(place, hung);
                    let wide = if face.is_across() { hung.size.x } else { hung.size.y };
                    let foot = hung.at + (face.out() * 0.02).at_height(-hung.size.z / 2.0);
                    self.add(frame, number, [wide, 0.07, hung.size.z], foot, face.turn());
                    if light {
                        let up = hung.at + (face.out() * 0.03).at_height(hung.size.z / 2.0 + 0.1);
                        self.add("picture_lamp", 0, [0.5, 0.2, 0.12], up, face.turn());
                        let aside = Vec2::from_angle(face.turn()) * (wide / 2.0 + 0.24);
                        let label = hung.at.ground() + aside;
                        self.add("label", number % 3, [0.16, 0.02, 0.11], label.at_height(1.35), face.turn());
                    }
                    number += 1;
                }
                _ => {}
            }
        }
    }

    /// Something in place of every long lamp under the ceilings, by its room, and how far
    /// down it hangs.
    fn lamps(&mut self, kind: impl Fn(Room) -> (&'static str, u8, f32)) {
        for (k, hung) in self.place.hung.iter().enumerate() {
            let floor = (hung.at.z / FLOOR).floor() * FLOOR;
            let room = self.place.room(hung.at.ground().at_height(floor + 0.05));
            if hung.kind == Trim::Lamp && hung.at.z > floor + WALL - 0.1 && room.is_inside() {
                self.plan.hung[k] = true;
                let (kind, paint, drop) = kind(room);
                self.add(kind, paint, [hung.size.x, 0.26, drop], hung.at.ground().at_height(floor + WALL - drop), 0.0);
            }
        }
    }

    /// Drapes, or another thing as wide, inside each window of a wall along x or y, by the
    /// middles and widths of the windows.
    fn windows(&mut self, kind: &'static str, paint: u8, wall: f32, face: Face, windows: &[(f32, f32)]) {
        for &(middle, wide) in windows {
            let at = if face.is_across() { vec2(middle, wall) } else { vec2(wall, middle) };
            if kind == "blind" {
                // Drawn up over the heads: what a guard sees through it, one sees too.
                self.hang(kind, paint, [wide, 0.05, 0.34], at, 1.94, face);
            } else {
                self.hang(kind, paint, [wide + 0.7, 0.14, 2.45], at, 0.08, face);
            }
        }
    }

    /// Carpets from wall to wall of the rules' own size, with a border.
    fn runners(&mut self, paint: u8) {
        for (k, hung) in self.place.hung.iter().enumerate() {
            if hung.kind == Trim::Carpet {
                self.plan.hung[k] = true;
                let (at, size) = (hung.at.ground(), hung.size * 0.5);
                self.lay("runner", paint, [at.x - size.x, at.y - size.y, at.x + size.x, at.y + size.y], 0.02, Face::South);
            }
        }
    }

    /// The floors over a building's rooms.
    fn upper(&mut self, upper: &Upper) {
        let [x0, y0, x1, y1] = upper.on;
        self.add("upper", upper.paint, [x1 - x0, y1 - y0, upper.high - upper.from], vec3((x0 + x1) / 2.0, (y0 + y1) / 2.0, upper.from), 0.0);
    }

    /// Takes a hung thing off that something else is there for.
    fn bare(&mut self, off: impl Fn(&Hung) -> bool) {
        for (hung, worn) in self.place.hung.iter().zip(&mut self.plan.hung) {
            *worn |= off(hung);
        }
    }

    /// What is left to boxes and has a model by what it is made of.
    fn rest(&mut self) {
        let place = self.place;
        for (k, solid) in place.solids.iter().enumerate() {
            if self.plan.solids[k] || shell::is_wall(solid) {
                continue;
            }
            let long = if solid.high.x - solid.low.x >= solid.high.y - solid.low.y { Face::South } else { Face::East };
            // No two alike side by side.
            let odd = ((solid.low.x * 7.3 + solid.low.y * 3.1) as u32 % 3) as u8;
            let (kind, paint) = match solid.stuff {
                Stuff::Crate => ("crate", odd),
                Stuff::Hedge => ("hedge", odd),
                Stuff::Snow => ("drift", odd),
                Stuff::Container(paint) => ("container", paint),
                _ => continue,
            };
            self.plan.solids[k] = true;
            self.fit(solid.low, solid.high, kind, paint, long);
        }
    }
}

/// The way a picture faces: away from the wall it hangs on.
fn picture_face(place: &Place, hung: &Hung) -> Face {
    let ways = if hung.size.x > hung.size.y { [Face::South, Face::North] } else { [Face::East, Face::West] };
    let inside = |face: Face| {
        let at = hung.at - (face.out() * 0.12).at_height(0.0);
        place.solids.iter().any(|solid| at.x > solid.low.x && at.x < solid.high.x && at.y > solid.low.y && at.y < solid.high.y && solid.high.z > at.z)
    };
    if inside(ways[0]) { ways[0] } else { ways[1] }
}

/// How `place` is dressed.
pub fn plan(place: &Place) -> Plan {
    let plan = Plan {
        props: Vec::new(),
        solids: vec![false; place.solids.len()],
        hung: vec![false; place.hung.len()],
        shells: shell::shells(place),
    };
    let mut dresser = Dresser { place, plan, floor: None };
    match place.spots.ground {
        Ground::Halden => halden::dress(&mut dresser),
        Ground::Pier => pier::dress(&mut dresser),
        Ground::Lodge => lodge::dress(&mut dresser),
        Ground::Opera => opera::dress(&mut dresser),
        // A training room is as bare as it is meant to be.
        Ground::Room(_) => return dresser.plan,
    }
    dresser.rest();
    dresser.plan
}

/// A solid as it is drawn.
struct Piece {
    name: &'static str,
    /// The same under the moon, for what has snow on it.
    night: Option<&'static str>,
    at: Vec3,
    turn: f32,
    /// Its middle, and how near one has to be to see it.
    middle: Vec3,
    far: f32,
    casts: bool,
    /// Some of it gives light, and goes out with the house's power.
    lit: bool,
    inside: bool,
}

/// What a place is dressed in, ready to draw.
pub struct Dress {
    pieces: Vec<Piece>,
    pub solids: Vec<bool>,
    pub hung: Vec<bool>,
    /// Each door's leaf, open to whoever comes and locked.
    pub doors: Vec<[&'static str; 2]>,
    pub lamp: &'static str,
}

/// Kinds with snow on them, which have a second make for the night: their paint and a hundred.
pub const SNOWY: [&str; 8] = ["drift", "eaves", "snowcap", "planter_snow", "trunk", "woodshed", "snowy_car", "sledge"];
/// Kinds that cast no shadow: what is flat, and what hangs under a ceiling, whose shadow
/// would fall as from the sun.
const FLAT: [&str; 23] = [
    "rug", "runner", "mat", "strip", "track", "lanterns", "pendants", "pots", "pipes", "duct", "garland", "bullwheel", "departures", "manhole", "drain", "zebra",
    "stepping", "eaves", "ivy", "upper", "snowcap", "pelmet", "chandelier",
];
/// A street lamp, by the foot of its post.
pub const LAMP: Model = Model { kind: "street_lamp", paint: 0, size: [30, 90, 447] };

/// The leaf of a door `wide` meters wide, by its paint.
pub fn leaf(ground: Ground, wide: f32, locked: bool) -> Model {
    let paint = match ground {
        Ground::Halden => 0,
        Ground::Pier => 1,
        Ground::Opera => 0,
        _ => 2,
    };
    Model { kind: "door", paint: paint * 2 + u8::from(locked), size: [(wide * 100.0).round() as u16, 7, 223] }
}

impl Dress {
    pub fn of(place: &Place) -> Dress {
        let assets = Assets::of::<crate::World>().expect("the assets load");
        let plan = plan(place);
        let mut pieces = Vec::new();
        let mut add = |name: String, night: Option<String>, at: Vec3, turn: f32, casts: bool, inside: bool| {
            for part in 0.. {
                let named = |name: &str| if part == 0 { name.to_string() } else { format!("{name}_{part}") };
                let this = named(&name);
                let Some(mesh) = assets.mesh(&this) else {
                    assert!(part > 0, "assets/props.mesh has no {name}: run `cargo run -q --release --example props`");
                    break;
                };
                let ([x0, y0, z0], [x1, y1, z1]) = mesh.bounds();
                let (low, high) = (vec3(x0, y0, z0), vec3(x1, y1, z1));
                let size = (high - low) * (1.0 / crate::place::M);
                let middle = Turn3::about_z(turn).apply((low + high) * (0.5 / crate::place::M)) + at;
                let large = size.x.max(size.y).max(size.z);
                pieces.push(Piece {
                    name: this.leak(),
                    night: night.as_deref().map(|night| &*named(night).leak()),
                    at,
                    turn,
                    middle,
                    far: large / 2.0 + if large < 0.35 { 11.0 } else if large < 0.8 { 19.0 } else if large < 1.6 { 32.0 } else { 90.0 },
                    casts,
                    lit: mesh.triangles().iter().any(|facet| facet.shine),
                    inside,
                });
            }
        };
        for prop in &plan.props {
            let Prop { model, at, turn } = *prop;
            let night = SNOWY.contains(&model.kind).then(|| Model { paint: model.paint + 100, ..model }.name());
            // Nor does what is thin and hangs on a wall.
            let casts = !FLAT.contains(&model.kind) && model.size[1] > 14 && model.size.iter().any(|&side| side > 30);
            add(model.name(), night, at, turn, casts, if place.spots.over.is_empty() { place.room(at.ground()).is_inside() && at.z < WALL } else { place.room(at + vec3(0.0, 0.0, 0.05)).is_inside() });
        }
        for shell in &plan.shells {
            add(shell.name(place.spots.ground), None, shell.at, 0.0, false, false);
        }
        // Solids of one name one after another are one draw.
        pieces.sort_by(|a, b| a.name.cmp(b.name));
        let doors = place.doors.iter().map(|door| [false, true].map(|locked| &*leaf(place.spots.ground, door.leaf(), locked).name().leak())).collect();
        Dress { pieces, solids: plan.solids, hung: plan.hung, doors, lamp: LAMP.name().leak() }
    }

    /// Everything that can be seen from `eye`, with the house's lamps out when it is `dark`.
    pub fn draw(&self, d: &mut DrawList, eye: Vec3, dark: bool, night: bool) {
        for piece in &self.pieces {
            if (piece.middle - eye).length() > piece.far {
                continue;
            }
            let name = if night { piece.night.unwrap_or(piece.name) } else { piece.name };
            let mut solid = d.solid(name, piece.at * crate::place::M);
            if piece.turn != 0.0 {
                solid = solid.turn(piece.turn);
            }
            if !piece.casts {
                solid = solid.no_shadow();
            }
            if piece.lit {
                solid.shine(if dark && piece.inside { 0.0 } else { 1.0 });
            }
        }
    }
}
