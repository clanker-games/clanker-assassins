//! The Meridian: an opera house on a square, three floors and the roofs over them, made
//! to be climbed. In the middle is the house itself, stalls and stage under one tall
//! room; round it are the foyer and the bar over it to the south, offices to the west,
//! dressing rooms to the east and the dock to the north. Two stairs behind the walls lead
//! to all of it, and pipes, ledges, a scaffold, ladders and a rope to most. `place` has
//! what every place is made of.

use engine::prelude::*;

use crate::cameras::Mount;
use crate::climbs::Grasp;
use crate::place::{Alone, Building, FLOOR, Gap, Ground, High, Hung, Mood, Room, SLAB, Spot, Spots, Stage, Stuff, Trim, WALL};

const EAST: Vec2 = vec2(1.0, 0.0);
const WEST: Vec2 = vec2(-1.0, 0.0);
const NORTH: Vec2 = vec2(0.0, -1.0);
const SOUTH: Vec2 = vec2(0.0, 1.0);

/// How high the boards of the stage are, and what lies on them.
pub const BOARDS: f32 = 1.4;
/// The floors by number: the street's, the bar's and offices', and that of the roofs over
/// the wings and of the ways over the stage. The great roof is over them all.
pub const FIRST: f32 = FLOOR;
pub const SECOND: f32 = 2.0 * FLOOR;
pub const TOP: f32 = 3.0 * FLOOR;
pub const FLOORS: usize = 4;

const ROOMS: [(Room, [f32; 4]); 15] = [
    (Room::Under, [28.0, 12.5, 56.0, 22.6]),
    (Room::Wardrobe, [14.0, 10.0, 22.0, 22.0]),
    (Room::Strongroom, [14.0, 22.0, 22.0, 30.0]),
    (Room::BoxOffice, [14.0, 30.0, 22.0, 38.0]),
    (Room::Workshop, [62.0, 10.0, 70.0, 24.0]),
    (Room::GreenRoom, [62.0, 24.0, 70.0, 38.0]),
    (Room::WestStair, [22.0, 22.6, 26.0, 38.0]),
    (Room::EastStair, [58.0, 22.6, 62.0, 38.0]),
    (Room::Stalls, [26.0, 22.6, 58.0, 38.0]),
    (Room::Backstage, [22.0, 10.0, 62.0, 22.6]),
    (Room::Lobby, [14.0, 38.0, 70.0, 48.0]),
    (Room::Alley, [0.0, 10.0, 14.0, 48.0]),
    (Room::StageCourt, [70.0, 10.0, 84.0, 48.0]),
    (Room::Dock, [0.0, 0.0, 84.0, 10.0]),
    (Room::Square, [0.0, 48.0, 84.0, 62.0]),
];

/// What is over them: each on its floor, from a height to a height.
const OVER: [(Room, [f32; 4], [f32; 2]); 19] = [
    (Room::Boards, [28.0, 12.5, 56.0, 22.6], [BOARDS, FIRST]),
    (Room::Manager, [14.0, 22.0, 22.0, 31.0], [FIRST, SECOND]),
    (Room::Smoking, [14.0, 31.0, 22.0, 38.0], [FIRST, SECOND]),
    (Room::Rehearsal, [14.0, 10.0, 22.0, 22.0], [FIRST, SECOND]),
    (Room::Costumes, [62.0, 10.0, 70.0, 24.0], [FIRST, SECOND]),
    (Room::Dressing, [62.0, 24.0, 70.0, 38.0], [FIRST, SECOND]),
    (Room::WestStair, [22.0, 22.6, 26.0, 38.0], [FIRST, SECOND]),
    (Room::EastStair, [58.0, 22.6, 62.0, 38.0], [FIRST, SECOND]),
    (Room::RoyalBox, [26.0, 23.2, 30.0, 31.0], [FIRST, SECOND]),
    (Room::Circle, [26.0, 31.0, 58.0, 38.0], [FIRST, SECOND]),
    (Room::Circle, [54.0, 23.2, 58.0, 31.0], [FIRST, SECOND]),
    (Room::CrushBar, [14.0, 38.0, 70.0, 48.0], [FIRST, SECOND]),
    (Room::Balcony, [35.0, 48.0, 49.0, 51.0], [FIRST, SECOND]),
    (Room::Gallery, [22.0, 10.0, 62.0, 22.6], [FIRST, SECOND]),
    (Room::Stalls, [26.0, 22.6, 58.0, 38.0], [FIRST, SECOND]),
    (Room::WestStair, [22.0, 22.6, 26.0, 38.0], [SECOND, TOP]),
    (Room::EastStair, [58.0, 22.6, 62.0, 38.0], [SECOND, TOP]),
    (Room::Catwalk, [22.0, 10.0, 62.0, 22.6], [SECOND, TOP]),
    (Room::Catwalk, [26.0, 22.6, 58.0, 38.0], [SECOND, TOP]),
];

/// The safe with the season's takings, by its front.
pub const SAFE: Vec2 = vec2(16.4, 23.6);
/// Whatever hides one who lies there.
pub const BINS: [Spot; 12] = [
    Spot { at: vec2(21.2, 11.0), z: 0.0, name: "costume hamper" },
    Spot { at: vec2(63.2, 22.8), z: 0.0, name: "prop trunk" },
    Spot { at: vec2(69.0, 25.2), z: 0.0, name: "linen basket" },
    Spot { at: vec2(24.0, 11.2), z: 0.0, name: "rope chest" },
    Spot { at: vec2(3.0, 17.0), z: 0.0, name: "dumpster" },
    Spot { at: vec2(81.6, 22.0), z: 0.0, name: "skip" },
    Spot { at: vec2(30.0, 2.0), z: 0.0, name: "crate" },
    Spot { at: vec2(15.0, 21.0), z: FIRST, name: "costume rail" },
    Spot { at: vec2(15.0, 30.2), z: FIRST, name: "wardrobe" },
    Spot { at: vec2(23.1, 37.2), z: FIRST, name: "linen cupboard" },
    Spot { at: vec2(69.0, 37.0), z: FIRST, name: "wicker trunk" },
    Spot { at: vec2(59.0, 37.2), z: SECOND, name: "sandbag chest" },
];
pub const STONES: [Vec2; 5] = [vec2(6.0, 24.0), vec2(20.0, 53.0), vec2(64.0, 53.4), vec2(76.0, 40.0), vec2(48.0, 3.0)];
/// What looks like bad luck: a tin in the wardrobe, the glass that is kept for the name at
/// the bar upstairs, and the counterweight over the middle of the stage, which a winch on
/// the gallery holds.
pub const TIN: Vec2 = vec2(18.0, 10.5);
pub const GLASS_AT: Vec3 = vec3(37.0, 40.95, FIRST + 1.12);
pub const WEIGHT: Vec2 = vec2(42.0, 18.0);
pub const WINCH: Vec2 = vec2(24.6, 10.3);
/// Where the name looks out over the square from, and down on the house from.
pub const RAIL: Vec2 = vec2(42.0, 50.45);
pub const BOX_RAIL: Vec2 = vec2(29.4, 28.0);
/// Where the two leave: a car on the square, or a van at its other end.
pub const CAR: Rect = Rect { x: 4.0, y: 53.0, w: 10.0, h: 7.0 };
pub const VAN: Rect = Rect { x: 68.0, y: 52.6, w: 11.0, h: 7.0 };

pub const SPOTS: Spots = Spots {
    ground: Ground::Opera,
    wide: 84.0,
    deep: 62.0,
    rooms: &ROOMS,
    safe: SAFE,
    bins: &BINS,
    stones: &STONES,
    come_in: [vec2(1.6, 58.0), vec2(82.4, 30.0), vec2(1.6, 3.0), vec2(82.4, 3.0)],
    front: vec2(42.0, 49.4),
    flees: [vec2(34.0, 60.4), vec2(50.0, 60.4)],
    alone: &[
        Alone { room: Room::Manager, post: vec2(23.2, 24.6), facing: 1.57 },
        Alone { room: Room::Dressing, post: vec2(60.8, 24.6), facing: 1.57 },
    ],
    lamp: WEIGHT,
    hangs: 8.6,
    wide_lamp: 0.8,
    edge: None,
    winch: WINCH,
    fuses: vec2(48.0, 9.73),
    fuses_out: NORTH,
    cameras: &[
        // On the safe, down the west stair, and over the dock.
        Mount { at: vec3(21.6, 29.6, 2.9), facing: -2.4 },
        Mount { at: vec3(25.6, 23.0, 2.9), facing: 1.7 },
        Mount { at: vec3(38.0, 9.6, 3.2), facing: -0.9 },
        Mount { at: vec3(70.4, 12.0, 3.2), facing: 0.9 },
    ],
    // Across the square, over the court, and over the dock.
    nests: &[vec3(42.0, 62.8, 9.0), vec3(84.8, 34.0, 9.0), vec3(30.0, -0.8, 9.0)],
    over: &OVER,
    high: High { safe: 0.0, winch: FIRST, tin: 0.0, fuses: 0.0, lamp: BOARDS, post: FIRST, refuge: 0.0 },
    guns: None,
    tin: Some(TIN),
    glass: Some(GLASS_AT),
    stage: Stage { from: vec3(41.75, 58.6, 1.5), to: vec3(41.75, 52.0, 1.12), stand: vec3(42.02, 54.4, 0.03) },
    lights: &[vec2(6.0, 51.6), vec2(24.0, 51.6), vec2(60.0, 51.6), vec2(78.0, 51.6)],
    mood: Mood {
        horizon: Color::hex(0x2c_24_3e),
        above: Color::hex(0x0e_0e_26),
        light: vec3(-0.5, 0.7, 1.0),
        warm: Color::rgba(255, 204, 150, 50),
        shade: Color::rgba(44, 36, 100, 100),
    },
};

/// The holes the stairs come up through: from the lobby on each side, and by the two
/// stairs behind the walls, first to first floor and then to the second.
const FLIGHTS: [[f32; 4]; 6] = [
    [16.0, 44.8, 23.0, 47.4],
    [61.0, 44.8, 68.0, 47.4],
    [22.15, 26.0, 23.95, 33.0],
    [60.05, 26.0, 61.85, 33.0],
    [24.05, 26.0, 25.85, 33.0],
    [58.15, 26.0, 59.95, 33.0],
];

pub fn build() -> Building {
    use Gap::{Leaf, Open, Window};
    use Stuff::{Brick, Cloth, Crate, DarkWood, Flat, Hedge, Marble, Metal, Orange, Plaster, Pole, Roof, Rubber, Safe, Slab, Stone, Van, Velvet, Wood};
    let mut b = Building::default();

    // Round the lot, and between its yards.
    b.wall(true, 0.0, 0.0, 84.0, Brick, &[]);
    b.wall(true, 62.0, 0.0, 84.0, Brick, &[]);
    b.wall(false, 0.0, 0.15, 61.85, Brick, &[]);
    b.wall(false, 84.0, 0.15, 61.85, Brick, &[]);
    b.wall(true, 10.0, 0.15, 13.85, Brick, &[(5.0, 8.0, Open)]);
    b.fence(true, 48.0, 70.15, 83.85, &[(76.0, 78.0, Some(("court gate", false)))]);

    // The street's floor. The outer walls first.
    b.wall(true, 48.0, 14.0, 70.0, Stone, &[
        (17.0, 20.0, Window), (24.0, 27.0, Window), (30.0, 33.0, Window),
        (37.0, 39.2, Leaf("front", false)), (40.9, 43.1, Leaf("front middle", false)), (44.8, 47.0, Leaf("front right", false)),
        (51.0, 54.0, Window), (57.0, 60.0, Window), (64.0, 67.0, Window),
    ]);
    b.wall(true, 10.0, 14.0, 70.0, Brick, &[(32.0, 35.0, Leaf("dock", true)), (64.6, 67.4, Leaf("workshop", false))]);
    b.wall(false, 14.0, 10.15, 47.85, Brick, &[(16.0, 18.0, Window), (32.4, 34.4, Window)]);
    b.wall(false, 70.0, 10.15, 47.85, Brick, &[(18.6, 20.6, Leaf("props", true)), (28.0, 29.2, Leaf("stage door", false)), (33.0, 35.0, Window)]);
    // Inside: the lobby's back wall, and the four that run north.
    b.wall(true, 38.0, 14.15, 69.85, Plaster, &[
        (17.0, 18.2, Leaf("box office", true)), (23.4, 24.6, Leaf("west staff", true)),
        (31.0, 33.0, Leaf("stalls left", false)), (51.0, 53.0, Leaf("stalls right", false)),
        (59.4, 60.6, Leaf("east staff", true)),
    ]);
    b.wall(false, 22.0, 10.15, 37.85, Plaster, &[(13.0, 14.4, Leaf("wardrobe", false)), (24.0, 25.2, Leaf("strongroom", true)), (35.0, 36.2, Leaf("cashier", false))]);
    b.wall(false, 26.0, 22.75, 37.85, Plaster, &[(34.4, 35.6, Leaf("stalls west", false))]);
    b.wall(false, 58.0, 22.75, 37.85, Plaster, &[(34.4, 35.6, Leaf("stalls east", false))]);
    b.wall(false, 62.0, 10.15, 37.85, Plaster, &[(13.0, 14.4, Leaf("shop", false)), (34.6, 35.8, Leaf("green room", false))]);
    b.wall(true, 22.0, 14.15, 21.85, Plaster, &[]);
    b.wall(true, 30.0, 14.15, 21.85, Plaster, &[(15.2, 16.4, Leaf("strongroom back", false))]);
    b.wall(true, 24.0, 62.15, 69.85, Plaster, &[(66.0, 67.2, Leaf("shop back", false))]);
    // Behind the stage's own wall: a way through on each side, and the great opening.
    b.wall(true, 22.6, 22.15, 31.0, Plaster, &[(24.1, 25.9, Open)]);
    b.wall(true, 22.6, 53.0, 61.85, Plaster, &[(58.1, 59.9, Open)]);
    // The stage: boards on posts, with a way to crawl in under them from the house.
    b.base = BOARDS;
    b.slab([28.0, 12.5, 56.0, 22.45], 0.2, Wood, &[]);
    b.base = 0.0;
    for (from, to) in [(31.0, 33.0), (34.2, 49.8), (51.0, 53.0)] {
        b.stand([from, 22.45, to, 22.75], BOARDS, DarkWood);
    }
    for x in [31.0, 36.5, 47.5, 53.0] {
        for y in [14.0, 17.4, 20.6] {
            b.stand([x - 0.1, y - 0.1, x + 0.1, y + 0.1], BOARDS - 0.2, Wood);
        }
    }
    b.stairs([25.6, 15.2, 28.0, 16.8], EAST, BOARDS);
    b.stairs([56.0, 15.2, 58.4, 16.8], WEST, BOARDS);
    // What stands on it: painted flats, a throne and a chest.
    b.base = BOARDS;
    for (k, [x0, x1, y]) in [[30.6, 34.4, 13.6], [37.0, 41.4, 13.2], [43.0, 47.0, 13.2], [49.6, 53.4, 13.6], [29.4, 31.0, 17.2], [53.0, 54.6, 17.2]].into_iter().enumerate() {
        b.stand([x0, y, x1, y + 0.12], 2.2 - BOARDS + 1.4 + (k % 2) as f32 * 0.3, Flat(k as u8));
    }
    b.stand([45.4, 15.6, 46.3, 16.5], 1.2, Velvet);
    b.stand([36.8, 15.4, 38.2, 16.2], 0.7, Crate);
    b.base = 0.0;
    // Drapes at the sides of the opening.
    b.solid(vec3(31.0, 22.9, 0.0), vec3(32.0, 23.1, 7.6), Velvet);
    b.solid(vec3(52.0, 22.9, 0.0), vec3(53.0, 23.1, 7.6), Velvet);

    // Stairs: two in the lobby, two behind the walls.
    b.stairs(FLIGHTS[0], WEST, FLOOR);
    b.stairs(FLIGHTS[1], EAST, FLOOR);
    b.stairs(FLIGHTS[2], NORTH, FLOOR);
    // A wall along the back stairs, so that no one walks up them with their head in the floor.
    b.wall(false, 24.0, 26.0, 33.0, Plaster, &[]);
    b.wall(false, 60.0, 26.0, 33.0, Plaster, &[]);
    b.stairs(FLIGHTS[3], NORTH, FLOOR);

    // Rows of seats, an aisle down the middle and one on each side.
    for k in 0..6 {
        let y = 25.2 + 1.55 * k as f32;
        for (from, to) in [(28.4, 40.6), (43.4, 55.6)] {
            b.stand([from, y, to, y + 0.55], 0.95, Velvet);
        }
    }

    // The lobby: a ticket desk, pillars that carry the bar, benches and green.
    b.stand([40.0, 39.6, 44.0, 40.4], 1.1, DarkWood);
    for x in [28.0, 36.0, 48.0, 56.0] {
        b.stand([x - 0.35, 42.65, x + 0.35, 43.35], WALL, Marble);
    }
    for x in [26.0, 55.0] {
        b.stand([x, 38.3, x + 3.0, 38.8], 0.46, Wood);
    }
    for [x, y] in [[15.0, 39.0], [68.4, 39.0], [34.2, 47.0], [49.2, 47.0]] {
        b.stand([x, y, x + 0.62, y + 0.62], 0.6, Hedge);
    }
    // The wardrobe, the strongroom and the cashier's.
    for y in [14.8, 18.2] {
        b.stand([15.4, y, 20.2, y + 0.7], 1.7, Cloth);
    }
    b.stand([17.2, 10.2, 18.8, 10.8], 2.0, Metal);
    b.stand([20.6, 10.4, 21.8, 11.6], 1.0, Crate);
    b.stand([15.6, 22.2, 17.2, 23.1], 1.6, Safe);
    b.stand([19.6, 22.3, 21.6, 22.9], 2.0, Metal);
    b.stand([18.6, 27.0, 20.2, 28.2], 0.78, DarkWood);
    b.stand([14.3, 26.2, 14.8, 29.4], 2.0, Metal);
    b.stand([14.6, 36.6, 16.4, 37.3], 1.0, DarkWood);
    b.stand([16.0, 32.0, 18.6, 32.9], 0.78, DarkWood);
    b.stand([20.9, 30.4, 21.7, 33.6], 2.0, DarkWood);
    // The workshop and the green room.
    b.stand([64.4, 13.4, 67.4, 14.6], 0.85, Wood);
    b.stand([62.6, 17.4, 63.4, 21.0], 2.0, Metal);
    b.stand([62.4, 22.2, 64.0, 23.4], 1.0, Crate);
    b.stand([66.0, 17.6, 68.0, 19.0], 1.3, Crate);
    b.stand([64.4, 29.4, 67.4, 30.4], 0.46, Velvet);
    b.stand([64.8, 31.4, 67.0, 32.2], 0.45, Wood);
    b.stand([68.4, 24.6, 69.6, 25.8], 0.95, Cloth);
    b.stand([62.4, 25.0, 63.2, 28.6], 1.0, DarkWood);
    // Behind the stage.
    b.stand([22.4, 10.5, 24.6, 11.7], 0.95, Crate);
    b.stand([38.0, 10.4, 43.0, 11.2], 1.3, Crate);
    b.stand([59.6, 10.4, 61.6, 12.0], 1.3, Crate);
    b.stand([45.0, 10.4, 47.4, 11.0], 2.2, Flat(1));
    b.stand([59.4, 19.4, 61.6, 20.4], 1.2, Metal);

    // The first floor, with holes for the stairs and none over the house.
    let holes = &FLIGHTS[..4];
    b.base = FIRST;
    b.slab([13.85, 38.0, 70.15, 48.15], SLAB, Slab, &holes[..2]);
    b.slab([13.85, 9.85, 22.0, 38.0], SLAB, Slab, &[]);
    b.slab([62.0, 9.85, 70.15, 38.0], SLAB, Slab, &[]);
    b.slab([22.0, 22.45, 26.15, 38.0], SLAB, Slab, holes);
    b.slab([57.85, 22.45, 62.0, 38.0], SLAB, Slab, holes);
    b.slab([26.15, 31.0, 57.85, 38.0], SLAB, Slab, &[]);
    b.slab([26.15, 23.2, 30.0, 31.0], SLAB, Slab, &[]);
    b.slab([54.0, 23.2, 57.85, 31.0], SLAB, Slab, &[]);
    // The galleries over the wings of the stage, and the balcony over the front doors.
    b.slab([22.0, 9.85, 27.0, 22.45], SLAB, Slab, &[]);
    b.slab([57.0, 9.85, 62.0, 22.45], SLAB, Slab, &[]);
    b.slab([35.0, 48.15, 49.0, 51.0], SLAB, Slab, &[]);
    b.wall(true, 48.0, 14.0, 70.0, Stone, &[
        (17.0, 20.0, Window), (24.0, 27.0, Window), (30.0, 33.0, Window),
        (37.0, 39.0, Leaf("balcony left", false)), (45.0, 47.0, Leaf("balcony right", false)),
        (51.0, 54.0, Window), (57.0, 60.0, Window), (64.0, 67.0, Window),
    ]);
    b.wall(true, 10.0, 14.0, 70.0, Brick, &[(16.4, 19.0, Window), (65.0, 67.6, Window)]);
    b.wall(false, 14.0, 10.15, 47.85, Brick, &[(14.0, 16.4, Window), (25.6, 28.0, Window), (33.4, 35.8, Window), (41.6, 44.0, Window)]);
    b.wall(false, 70.0, 10.15, 47.85, Brick, &[(15.0, 17.4, Window), (27.4, 29.8, Window), (41.6, 44.0, Window)]);
    b.wall(true, 38.0, 14.15, 69.85, Plaster, &[
        (17.4, 18.6, Leaf("smoking room", false)), (24.4, 25.6, Leaf("linen", false)),
        (33.0, 35.0, Leaf("circle left", false)), (49.0, 51.0, Leaf("circle right", false)),
        (58.4, 59.6, Leaf("sandbags", false)), (65.0, 66.2, Leaf("star", true)),
    ]);
    b.wall(false, 22.0, 10.15, 37.85, Plaster, &[(16.0, 17.2, Leaf("rehearsal", false)), (23.4, 24.6, Leaf("manager", false))]);
    b.wall(false, 26.0, 22.75, 37.85, Plaster, &[(24.0, 25.2, Leaf("royal box", true))]);
    b.wall(false, 58.0, 22.75, 37.85, Plaster, &[]);
    b.wall(false, 62.0, 10.15, 37.85, Plaster, &[(16.0, 17.2, Leaf("costumes", false)), (24.4, 25.6, Leaf("dressing room", false))]);
    b.wall(true, 22.0, 14.15, 21.85, Plaster, &[]);
    b.wall(true, 31.0, 14.15, 21.85, Plaster, &[(19.6, 20.8, Leaf("manager's back", false))]);
    b.wall(true, 24.0, 62.15, 69.85, Plaster, &[]);
    b.wall(true, 22.6, 22.15, 31.0, Plaster, &[(23.2, 24.8, Open)]);
    b.wall(true, 22.6, 53.0, 61.85, Plaster, &[(59.2, 60.8, Open)]);
    b.wall(true, 31.0, 26.15, 30.0, Plaster, &[]);
    // Rails: the circle, the boxes, the galleries, the balcony and round the stairs.
    b.rail(true, 31.1, 30.0, 54.0, &[]);
    b.rail(false, 29.9, 23.25, 31.0, &[]);
    b.rail(true, 23.25, 26.15, 29.95, &[]);
    b.rail(false, 54.1, 23.25, 31.0, &[]);
    b.rail(true, 23.25, 54.05, 57.85, &[]);
    b.rail(false, 26.9, 10.15, 22.45, &[(17.4, 18.6)]);
    b.rail(false, 57.1, 10.15, 22.45, &[(17.4, 18.6)]);
    b.rail(true, 50.9, 35.05, 48.95, &[]);
    b.rail(false, 35.05, 48.15, 50.9, &[]);
    b.rail(false, 48.95, 48.15, 50.9, &[]);
    b.rail(true, 44.7, 16.0, 23.0, &[]);
    b.rail(true, 44.7, 61.0, 68.0, &[]);
    b.rail(false, 23.1, 44.7, 47.85, &[]);
    b.rail(false, 60.9, 44.7, 47.85, &[]);
    b.rail(true, 33.1, 22.15, 24.0, &[]);
    b.rail(true, 33.1, 60.0, 61.85, &[]);
    b.stairs(FLIGHTS[4], SOUTH, FLOOR);
    b.stairs(FLIGHTS[5], SOUTH, FLOOR);
    // The bar, its shelf, tables to stand at and pillars.
    b.stand([36.0, 40.6, 48.0, 41.3], 1.12, DarkWood);
    b.stand([38.0, 38.2, 46.0, 38.7], 2.2, DarkWood);
    for [x, y] in [[28.6, 43.0], [32.4, 45.2], [52.4, 45.2], [56.0, 43.0]] {
        b.stand([x - 0.35, y - 0.35, x + 0.35, y + 0.35], 1.08, Marble);
    }
    for x in [36.0, 48.0] {
        b.stand([x - 0.3, 44.9, x + 0.3, 45.5], WALL, Marble);
    }
    // Seats of the circle.
    for (from, to) in [(31.4, 40.8), (43.2, 52.6)] {
        b.stand([from, 32.6, to, 33.15], 0.95, Velvet);
        b.stand([from, 34.4, to, 34.95], 0.95, Velvet);
    }
    for y in [27.0, 28.6] {
        b.stand([27.2, y, 27.8, y + 0.6], 0.95, Velvet);
        b.stand([56.2, y, 56.8, y + 0.6], 0.95, Velvet);
    }
    // The manager's, the smoking room and the rehearsal room.
    b.stand([15.6, 25.4, 16.6, 28.0], 0.78, DarkWood);
    b.stand([14.4, 29.6, 15.6, 30.8], 2.1, DarkWood);
    b.stand([17.6, 22.3, 21.0, 22.8], 2.2, DarkWood);
    b.stand([18.6, 28.8, 20.6, 29.7], 0.8, Cloth);
    b.stand([15.0, 32.0, 16.0, 33.0], 0.8, Cloth);
    b.stand([15.0, 36.0, 16.0, 37.0], 0.8, Cloth);
    b.stand([17.2, 33.8, 18.4, 35.0], 0.5, Wood);
    b.stand([16.2, 12.0, 18.2, 13.6], 1.1, DarkWood);
    b.stand([14.4, 20.4, 15.8, 21.6], 1.6, Cloth);
    // The costume store and the star's dressing room.
    for y in [11.8, 14.0, 19.4, 21.6] {
        b.stand([63.6, y, 68.4, y + 0.7], 1.7, Cloth);
    }
    // Her table is by the wall away from the window.
    b.stand([62.3, 32.0, 63.2, 34.4], 0.78, DarkWood);
    b.stand([68.6, 31.4, 69.6, 33.8], 0.8, Velvet);
    b.stand([68.4, 36.4, 69.6, 37.6], 0.9, Crate);
    b.stand([63.0, 36.9, 65.0, 37.5], 1.7, Cloth);
    b.stand([22.4, 36.6, 23.7, 37.7], 2.0, DarkWood);

    // The second floor: roofs over the wings, and the ways over stage and house.
    b.base = SECOND;
    b.slab([13.85, 38.0, 70.15, 48.15], SLAB, Roof, &[]);
    b.slab([13.85, 9.85, 22.0, 38.0], SLAB, Roof, &[]);
    b.slab([62.0, 9.85, 70.15, 38.0], SLAB, Roof, &[]);
    b.slab([22.0, 22.45, 26.15, 38.0], SLAB, Slab, &FLIGHTS[4..]);
    b.slab([57.85, 22.45, 62.0, 38.0], SLAB, Slab, &FLIGHTS[4..]);
    b.slab([22.0, 9.85, 26.0, 22.45], 0.2, Wood, &[]);
    b.slab([58.0, 9.85, 62.0, 22.45], 0.2, Wood, &[]);
    b.slab([26.0, 18.6, 58.0, 20.0], 0.2, Wood, &[]);
    b.slab([26.15, 24.0, 57.85, 25.4], 0.2, Wood, &[]);
    b.rail(false, 25.9, 10.15, 22.45, &[(18.6, 20.0)]);
    b.rail(false, 58.1, 10.15, 22.45, &[(18.6, 20.0)]);
    for y in [20.0, 24.0, 25.4] {
        b.rail(true, y, 26.15, 57.85, &[]);
    }
    // Open to the stage's side but for the middle, over where the weight hangs.
    b.rail(true, 18.6, 26.15, 57.85, &[(40.4, 43.6)]);
    b.wall(false, 22.0, 9.85, 38.15, Brick, &[(35.0, 36.2, Leaf("west roof", false))]);
    b.wall(false, 62.0, 9.85, 38.15, Brick, &[(35.0, 36.2, Leaf("east roof", false))]);
    b.wall(true, 10.0, 22.0, 62.0, Brick, &[]);
    b.wall(true, 38.0, 22.0, 62.0, Brick, &[(23.4, 24.6, Leaf("front roof", false))]);
    b.wall(true, 22.6, 22.15, 61.85, Plaster, &[(23.2, 24.8, Open), (59.2, 60.8, Open)]);
    b.wall(false, 26.0, 22.75, 37.85, Plaster, &[(24.1, 25.3, Leaf("lights west", false))]);
    b.wall(false, 58.0, 22.75, 37.85, Plaster, &[(24.1, 25.3, Leaf("lights east", false))]);
    b.rail(false, 24.0, 26.0, 33.0, &[]);
    b.rail(false, 60.0, 26.0, 33.0, &[]);
    b.rail(true, 25.95, 24.0, 25.85, &[]);
    b.rail(true, 25.95, 58.15, 60.0, &[]);
    b.stand([58.4, 36.6, 59.8, 37.7], 0.9, Crate);
    // Chimneys and boxes of air to hide behind, on the roofs.
    for [x0, y0, x1, y1] in [[17.0, 13.0, 18.6, 14.6], [16.4, 27.0, 18.0, 28.0], [65.4, 16.0, 67.0, 17.6], [66.0, 30.0, 67.6, 31.0], [28.0, 42.0, 30.4, 43.2], [53.6, 42.0, 56.0, 43.2]] {
        b.stand([x0, y0, x1, y1], 1.3, Brick);
    }

    // What holds the rope, at the edge of the front roof.
    for x in [55.5, 56.7] {
        b.stand([x - 0.06, 47.64, x + 0.06, 47.76], 2.55, Pole);
    }
    b.solid(vec3(55.44, 47.64, 2.45), vec3(56.76, 47.76, 2.57), Pole);

    // The great roof, with a window in it over the way with the lamps.
    let light = [40.8, 23.9, 43.2, 25.5];
    b.base = TOP;
    b.slab([21.85, 9.85, 62.15, 38.15], SLAB, Roof, &[light]);
    b.solid(vec3(light[0], light[1], -0.1), vec3(light[2], light[3], 0.0), Stuff::Glass);
    b.stand([31.0, 14.0, 34.0, 16.0], 1.4, Brick);
    b.stand([50.0, 14.0, 53.0, 16.0], 1.4, Brick);
    b.stand([30.0, 31.0, 32.4, 32.4], 1.2, Metal);
    b.stand([52.0, 31.0, 54.4, 32.4], 1.2, Metal);
    b.base = 0.0;

    // Ways up. A drainpipe in the alley and one in front, a scaffold in the court, ladders
    // on the dock's wall and between the roofs, ledges round the first floor, and a rope
    // from the front roof to the square.
    b.upright(Grasp::Pipe, vec2(13.85, 21.0), WEST, 0.0, SECOND);
    b.upright(Grasp::Pipe, vec2(34.2, 48.15), SOUTH, 0.0, SECOND);
    b.upright(Grasp::Pipe, vec2(70.15, 44.0), EAST, 0.0, SECOND);
    b.upright(Grasp::Ladder, vec2(60.6, 9.85), NORTH, 0.0, TOP);
    b.upright(Grasp::Ladder, vec2(21.85, 30.0), WEST, SECOND, TOP);
    b.upright(Grasp::Ladder, vec2(62.15, 20.0), EAST, SECOND, TOP);
    b.upright(Grasp::Ladder, vec2(27.4, 11.4), EAST, 0.0, FIRST);
    b.upright(Grasp::Ladder, vec2(25.9, 12.4), EAST, FIRST, SECOND);
    let sill = FIRST + 0.4;
    b.ledge(vec2(13.85, 10.4), vec2(13.85, 47.6), WEST, sill);
    b.ledge(vec2(14.4, 48.15), vec2(34.9, 48.15), SOUTH, sill);
    b.ledge(vec2(49.1, 48.15), vec2(69.6, 48.15), SOUTH, sill);
    b.ledge(vec2(70.15, 10.4), vec2(70.15, 47.6), EAST, sill);
    b.ledge(vec2(35.2, 51.0), vec2(48.8, 51.0), SOUTH, FIRST);
    b.ledge(vec2(30.0, 30.8), vec2(30.0, 23.4), EAST, FIRST);
    b.ledge(vec2(30.2, 31.0), vec2(53.8, 31.0), NORTH, FIRST);
    b.ledge(vec2(27.0, 10.4), vec2(27.0, 22.2), EAST, FIRST);
    b.rope(vec3(56.1, 47.85, SECOND + 2.45), vec3(64.4, 57.0, 2.35));
    b.upright(Grasp::Ladder, vec2(46.0, 38.15), SOUTH, SECOND, TOP);
    // The scaffold: three decks on poles.
    for (up, from) in [(FIRST, 25.0), (SECOND, 26.0)] {
        b.solid(vec3(70.15, from, up - 0.12), vec3(72.3, 36.0, up), Wood);
    }
    for x in [70.4, 72.2] {
        for y in [26.1, 29.4, 32.6, 35.9] {
            b.stand([x - 0.05, y - 0.05, x + 0.05, y + 0.05], SECOND + 1.0, Pole);
        }
    }
    // Sheets on its outer side: who waits at the window is not seen from the court.
    // A curtain by the winch, which hides whoever works it from the back of the stage.
    b.solid(vec3(26.75, 9.9, FIRST), vec3(26.85, 11.7, FIRST + 2.4), Velvet);
    b.solid(vec3(72.3, 25.0, FIRST), vec3(72.4, 33.4, FIRST + 2.3), Cloth);
    b.solid(vec3(70.2, 24.9, FIRST), vec3(72.4, 25.0, FIRST + 2.3), Cloth);
    b.upright(Grasp::Ladder, vec2(72.35, 34.4), EAST, 0.0, FIRST);
    b.upright(Grasp::Ladder, vec2(71.6, 25.95), NORTH, FIRST, SECOND);

    // The alley: a shed to get up on, crates and bins.
    b.stand([10.6, 32.0, 13.7, 36.6], 2.5, Stuff::Rust);
    b.stand([9.0, 33.0, 10.5, 34.6], 1.2, Crate);
    b.stand([1.8, 16.2, 4.2, 17.8], 1.4, Metal);
    b.stand([3.0, 26.0, 5.0, 27.4], 1.3, Crate);
    b.stand([8.6, 40.0, 10.4, 41.4], 1.3, Crate);
    b.stand([2.0, 38.0, 3.2, 41.0], 1.2, Crate);
    // The dock: a van, crates and a frame for flats.
    b.stand([16.0, 3.2, 21.2, 5.3], 2.3, Van);
    b.stand([21.2, 3.2, 22.5, 5.3], 1.35, Van);
    b.stand([28.8, 1.2, 31.2, 2.8], 1.3, Crate);
    b.stand([40.0, 5.0, 42.4, 6.6], 1.3, Crate);
    b.stand([53.0, 2.0, 57.0, 2.6], 2.6, Flat(2));
    b.stand([70.0, 4.0, 72.0, 5.6], 1.3, Crate);
    // The court: a skip, crates, a bench by the stage door.
    b.stand([79.6, 20.8, 83.4, 23.2], 1.4, Orange);
    b.stand([75.0, 14.0, 76.6, 15.8], 1.3, Crate);
    b.stand([79.0, 32.0, 80.8, 34.0], 1.3, Crate);
    b.stand([74.6, 40.4, 76.2, 42.0], 1.3, Crate);
    b.stand([70.3, 30.4, 70.8, 32.0], 0.46, Wood);
    // The square: columns under the balcony, cars, planters and stone blocks.
    for x in [35.5, 39.9, 44.1, 48.5] {
        b.stand([x - 0.3, 50.3, x + 0.3, 50.9], WALL, Stone);
    }
    for (x, long) in [(6.0, 4.6), (28.0, 4.4), (52.0, 4.6)] {
        b.car(x, 57.4, long);
    }
    b.stand([70.6, 55.0, 75.8, 57.1], 2.3, Van);
    b.stand([75.8, 55.0, 77.1, 57.1], 1.35, Van);
    b.solid(vec3(71.6, 54.9, 0.0), vec3(72.3, 57.2, 0.66), Rubber);
    for x in [18.0, 27.0, 56.0, 65.0] {
        b.stand([x, 49.0, x + 1.4, 50.0], 0.9, Stone);
        b.solid(vec3(x + 0.1, 49.1, 0.9), vec3(x + 1.3, 49.9, 1.6), Hedge);
    }
    for x in [32.0, 37.0, 46.4, 51.4] {
        b.stand([x, 53.4, x + 0.6, 54.0], 0.8, Stone);
    }

    // Lamps, by the floor they are on.
    for (floor, x0, x1, y) in [
        (0.0, 18.0, 32.0, 41.0), (0.0, 52.0, 66.0, 41.0), (0.0, 38.0, 46.0, 46.0), (0.0, 15.6, 20.4, 13.6), (0.0, 16.0, 20.0, 26.0), (0.0, 16.0, 20.0, 34.6),
        (0.0, 64.0, 68.0, 16.0), (0.0, 64.0, 68.0, 32.0), (0.0, 24.2, 25.6, 30.0), (0.0, 58.4, 59.8, 30.0), (0.0, 34.0, 50.0, 35.0),
        (FIRST, 18.0, 32.0, 42.0), (FIRST, 52.0, 66.0, 42.0), (FIRST, 37.0, 47.0, 43.4), (FIRST, 16.0, 20.0, 16.0), (FIRST, 16.0, 20.0, 26.4),
        (FIRST, 16.0, 20.0, 34.6), (FIRST, 64.0, 68.0, 17.4), (FIRST, 64.0, 68.0, 30.0), (FIRST, 23.0, 25.0, 24.4), (FIRST, 59.0, 61.0, 24.4),
        (FIRST, 34.0, 50.0, 36.4), (SECOND, 23.0, 25.0, 24.4), (SECOND, 59.0, 61.0, 24.4), (SECOND, 30.0, 38.0, 25.6), (SECOND, 46.0, 54.0, 25.6),
        (SECOND, 32.0, 40.0, 16.4), (SECOND, 44.0, 52.0, 16.4),
    ] {
        b.hung.push(Hung { at: vec3((x0 + x1) / 2.0, y, floor + WALL - 0.06), size: vec3(x1 - x0, 0.22, 0.08), kind: Trim::Lamp });
    }
    // The pavement, and a carpet from the doors to the stalls.
    b.hung.push(Hung { at: vec3(42.0, 51.2, 0.015), size: vec3(83.6, 6.2, 0.03), kind: Trim::Slab(0x7c_74_74) });
    b.hung.push(Hung { at: vec3(42.0, 44.2, 0.012), size: vec3(2.4, 7.0, 0.024), kind: Trim::Carpet });
    for k in 0..16 {
        b.hung.push(Hung { at: vec3(3.0 + k as f32 * 5.2, 55.6, 0.008), size: vec3(2.4, 0.14, 0.016), kind: Trim::Line });
    }
    b
}
