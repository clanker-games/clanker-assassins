//! The Halden Gallery: a private house of pictures on the quay, with a street before
//! it, a garden on one side and a yard on the other. `place` has what every place is
//! made of.

use engine::prelude::*;

use crate::cameras::Mount;
use crate::climbs::Grasp;
use crate::place::{Alone, Building, FLOOR, Gap, Ground, High, Hung, Mood, Room, SLAB, Spot, Spots, Stage, Stuff, Trim, WALL};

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

/// The safe in the store, by its front.
pub const SAFE: Vec2 = vec2(50.4, 9.7);
/// Bins and hampers a body goes into.
pub const BINS: [Spot; 5] = [
    Spot { at: vec2(21.7, 9.6), z: 0.0, name: "hamper" },
    Spot { at: vec2(25.2, 2.2), z: 0.0, name: "dumpster" },
    Spot { at: vec2(1.9, 21.0), z: 0.0, name: "compost bin" },
    Spot { at: vec2(47.0, 9.5), z: 0.0, name: "packing crate" },
    Spot { at: vec2(58.5, 27.3), z: 0.0, name: "skip" },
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


pub const SPOTS: Spots = Spots {
    ground: Ground::Halden,
    wide: 60.0,
    deep: 46.0,
    rooms: &ROOMS,
    safe: SAFE,
    bins: &BINS,
    stones: &STONES,
    come_in: [vec2(1.4, 35.0), vec2(58.4, 44.4), vec2(1.4, 2.0), vec2(58.4, 2.0)],
    front: vec2(30.0, 32.0),
    flees: [vec2(24.0, 44.6), vec2(36.6, 44.6)],
    alone: &[Alone { room: Room::Office, post: vec2(22.0, 10.9), facing: 0.0 }],
    lamp: LAMP_AT,
    hangs: 2.55,
    wide_lamp: 0.8,
    edge: None,
    winch: WINCH,
    fuses: vec2(52.27, 17.4),
    fuses_out: vec2(1.0, 0.0),
    // Down the staff corridor, over the yard, and on the safe.
    cameras: &[
        Mount { at: vec3(39.6, 9.0, 2.7), facing: std::f32::consts::PI },
        Mount { at: vec3(52.4, 9.2, 3.0), facing: 1.1 },
        Mount { at: vec3(46.0, 14.6, 2.7), facing: -0.9 },
    ],
    // Over the street, over the yard and over the lane.
    nests: &[vec3(40.0, 46.6, 5.6), vec3(60.7, 15.0, 5.6), vec3(46.0, -0.6, 5.6)],
    over: &[],
    high: High::NONE,
    guns: None,
    tin: Some(TIN),
    glass: Some(GLASS_AT),
    stage: Stage { from: vec3(29.75, 40.5, 1.4), to: vec3(29.75, 34.0, 1.06), stand: vec3(30.02, 36.3, 0.03) },
    lights: &[vec2(4.0, 38.5), vec2(20.0, 38.5), vec2(40.0, 38.5), vec2(56.0, 38.5)],
    mood: Mood {
        horizon: Color::hex(0x1b_24_36),
        above: Color::hex(0x0a_10_20),
        light: vec3(-0.46, 0.62, 1.12),
        warm: Color::rgba(255, 214, 158, 46),
        shade: Color::rgba(34, 48, 104, 96),
    },
};

/// The corners of the rooms where something green stands.
pub const POTS: [Vec2; 5] = [vec2(39.2, 23.2), vec2(20.2, 23.2), vec2(19.2, 31.2), vec2(40.2, 31.2), vec2(51.2, 15.2)];

pub fn build() -> Building {
    use Gap::{Leaf, Open, Window};
    use Stuff::{Brick, Bronze, Cloth, Crate, DarkWood, Hedge, Marble, Metal, Plaster, Rubber, Safe, Stone, Van, Wood};
    let mut b = Building::default();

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

    // The rear is one floor high under a flat roof, with a window in it over the office and
    // one over the store. The house goes on up over the galleries.
    let lights = [[16.4, 12.6, 18.0, 13.8], [47.4, 9.2, 48.8, 10.4]];
    b.base = FLOOR;
    b.slab([7.85, 7.85, 52.15, 15.15], SLAB, Stuff::Roof, &lights);
    for [x0, y0, x1, y1] in lights {
        b.solid(vec3(x0, y0, -0.1), vec3(x1, y1, 0.0), Stuff::Glass);
    }
    b.base = 0.0;
    b.solid(vec3(7.85, 15.15, WALL), vec3(52.15, 32.15, 7.6), Stone);
    // Up to it: a drainpipe in the lane and one in the garden.
    b.upright(Grasp::Pipe, vec2(22.6, 7.85), vec2(0.0, -1.0), 0.0, FLOOR);
    b.upright(Grasp::Pipe, vec2(7.85, 11.0), vec2(-1.0, 0.0), 0.0, FLOOR);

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

    // Pots of green in corners, and seats before the house.
    for Vec2 { x, y } in POTS {
        b.stand([x, y, x + 0.62, y + 0.62], 0.6, Hedge);
    }
    for x in [13.0, 45.0] {
        b.stand([x, 32.36, x + 2.0, 32.84], 0.46, Wood);
    }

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
        b.car(x, 40.6, long);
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
    // The pavement before the house, a little up.
    b.hung.push(Hung { at: vec3(30.0, 35.3, 0.015), size: vec3(59.6, 6.2, 0.03), kind: Trim::Slab(0x74_70_6c) });
    b.hung.push(Hung { at: vec3(30.0, 28.6, 0.012), size: vec3(2.2, 6.4, 0.024), kind: Trim::Carpet });
    b.hung.push(Hung { at: vec3(30.0, 22.0, 0.012), size: vec3(2.2, 4.6, 0.024), kind: Trim::Carpet });
    for k in 0..12 {
        b.hung.push(Hung { at: vec3(2.6 + k as f32 * 5.0, 39.3, 0.008), size: vec3(2.4, 0.14, 0.016), kind: Trim::Line });
    }
    b
}

