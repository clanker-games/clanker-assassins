//! Pier Nine: the ferry terminal of Port Vesper at first light, with the road north of
//! it, the quay and the sea to the south, and behind a fence the yard where the boxes
//! stand. `place` has what every place is made of.

use engine::prelude::*;

use crate::cameras::Mount;
use crate::climbs::Grasp;
use crate::place::{Alone, Building, FLOOR, Gap, Ground, High, Hung, Mood, Room, SLAB, Spot, Spots, Stage, Stuff, Trim, WALL};

const PI: f32 = std::f32::consts::PI;

const ROOMS: [(Room, [f32; 4]); 12] = [
    (Room::Harbormaster, [24.0, 13.0, 32.0, 20.0]),
    (Room::Baggage, [16.0, 13.0, 24.0, 20.0]),
    (Room::Tickets, [4.0, 13.0, 16.0, 20.0]),
    (Room::Waiting, [4.0, 20.0, 32.0, 29.0]),
    (Room::Shed, [50.0, 3.0, 64.0, 14.0]),
    (Room::Service, [32.0, 9.0, 36.0, 29.0]),
    (Room::Point, [0.0, 30.0, 4.4, 36.0]),
    (Room::Quay, [0.0, 29.0, 36.0, 36.0]),
    (Room::Berth, [36.0, 29.0, 66.0, 36.0]),
    (Room::Boxes, [36.0, 0.0, 66.0, 29.0]),
    (Room::Road, [0.0, 0.0, 36.0, 29.0]),
    // However far one throws.
    (Room::Sea, [-90.0, 36.0, 160.0, 160.0]),
];

/// The safe in the customs shed, by its front.
pub const SAFE: Vec2 = vec2(60.4, 5.7);
/// Where a load hangs from the crane, and the box that lets it down.
pub const LOAD_AT: Vec2 = vec2(48.0, 32.0);
pub const CRANE: Vec2 = vec2(54.3, 29.6);
/// Where one leans on the rail and looks at the sea, and the way he faces.
pub const RAIL: Vec2 = vec2(2.2, 35.3);
/// Where the two leave: a car on the road, or a boat at the berth. And where the ferry
/// is boarded.
pub const CAR: Rect = Rect { x: 2.0, y: 0.8, w: 10.0, h: 7.0 };
pub const BOAT: Rect = Rect { x: 56.0, y: 32.0, w: 7.5, h: 4.0 };
pub const GANGWAY: Vec2 = vec2(18.0, 35.0);

pub const SPOTS: Spots = Spots {
    ground: Ground::Pier,
    wide: 66.0,
    deep: 48.0,
    rooms: &ROOMS,
    safe: SAFE,
    bins: &[
        Spot { at: vec2(22.5, 17.8), z: 0.0, name: "luggage cage" },
        Spot { at: vec2(2.1, 17.2), z: 0.0, name: "dumpster" },
        Spot { at: vec2(34.0, 14.0), z: 0.0, name: "skip" },
        Spot { at: vec2(45.6, 17.8), z: 0.0, name: "open container" },
    ],
    stones: &[vec2(2.6, 11.4), vec2(33.4, 26.4), vec2(37.4, 20.7), vec2(46.0, 28.0), vec2(8.6, 30.0)],
    come_in: [vec2(1.4, 4.4), vec2(1.4, 31.4), vec2(64.8, 1.2), vec2(64.8, 27.4)],
    front: vec2(12.0, 21.0),
    flees: [vec2(1.2, 3.0), vec2(34.4, 3.0)],
    alone: &[
        Alone { room: Room::Harbormaster, post: vec2(21.6, 16.9), facing: 0.0 },
        Alone { room: Room::Point, post: vec2(9.0, 32.2), facing: PI },
    ],
    lamp: LOAD_AT,
    hangs: 4.4,
    wide_lamp: 0.95,
    winch: CRANE,
    fuses: vec2(32.27, 22.6),
    fuses_out: vec2(1.0, 0.0),
    // Down the service way, over the gate of the berth, and before the shed.
    cameras: &[
        Mount { at: vec3(32.4, 13.4, 3.0), facing: 1.2 },
        Mount { at: vec3(46.0, 27.5, 3.4), facing: 2.6 },
        Mount { at: vec3(49.7, 8.6, 3.0), facing: 2.7 },
    ],
    // Over the yard from the north and the east, and on the cab of the crane.
    nests: &[vec3(43.0, -0.6, 6.4), vec3(66.7, 26.0, 6.4), vec3(49.4, 31.5, 8.7)],
    over: &[],
    high: High::NONE,
    guns: None,
    tin: None,
    glass: None,
    edge: Some(RAIL),
    stage: Stage { from: vec3(22.6, 30.1, 1.4), to: vec3(22.6, 36.6, 1.04), stand: vec3(22.33, 34.3, 0.0) },
    lights: &[
        vec2(6.0, 8.4), vec2(24.0, 8.4), vec2(8.0, 34.9), vec2(20.0, 34.9), vec2(32.0, 34.9), vec2(46.0, 27.6), vec2(64.0, 34.0),
        vec2(47.2, 5.6),
    ],
    mood: Mood {
        horizon: Color::hex(0xc8_84_68),
        above: Color::hex(0x3c_4c_78),
        light: vec3(0.72, 0.42, 0.78),
        warm: Color::rgba(255, 190, 130, 60),
        shade: Color::rgba(48, 56, 110, 84),
    },
};

pub fn build() -> Building {
    use Gap::{Leaf, Open, Window};
    use Stuff::{Boat, Brick, Cloth, Crate, Curb, Hedge, Metal, Orange, Panel, Rust, Safe, Steel, Tile, Water, Wood, Yellow};
    let mut b = Building::default();

    // The terminal's outside.
    b.wall(true, 13.0, 4.0, 32.0, Panel, &[
        (5.4, 7.8, Window), (9.4, 11.8, Leaf("front", false)), (13.0, 15.0, Window), (26.0, 29.6, Window),
    ]);
    b.wall(true, 29.0, 4.0, 32.0, Panel, &[
        (5.4, 8.6, Window), (9.6, 12.2, Window), (13.2, 15.6, Leaf("quay", false)), (16.8, 20.0, Window), (21.4, 24.6, Window),
        (26.4, 29.6, Window),
    ]);
    b.wall(false, 4.0, 13.15, 28.85, Panel, &[(15.2, 17.6, Window), (22.6, 26.0, Window)]);
    b.wall(false, 32.0, 13.15, 28.85, Panel, &[(15.0, 17.0, Window), (24.0, 25.2, Leaf("side", true))]);
    // Its rooms.
    b.wall(true, 20.0, 4.15, 31.85, Tile, &[
        (6.0, 13.0, Open), (18.6, 19.8, Leaf("staff", false)), (28.0, 29.2, Leaf("private", true)),
    ]);
    b.wall(false, 16.0, 13.15, 19.85, Tile, &[(16.4, 17.6, Leaf("baggage", false))]);
    b.wall(false, 24.0, 13.15, 19.85, Tile, &[(14.6, 15.8, Leaf("office", false))]);

    // The customs shed in the yard.
    b.wall(false, 50.0, 3.0, 14.0, Rust, &[(9.4, 10.8, Leaf("shed", false))]);
    b.wall(false, 64.0, 3.0, 14.0, Rust, &[(6.6, 8.6, Window)]);
    b.wall(true, 3.0, 50.15, 63.85, Rust, &[(53.0, 55.0, Window)]);
    b.wall(true, 14.0, 50.15, 63.85, Rust, &[(52.0, 54.0, Window), (56.4, 59.6, Leaf("roller", false))]);

    // Its flat roof, with a window over the floor by the safe, and a ladder up to it from
    // the yard.
    let light = [58.2, 7.4, 59.8, 8.8];
    b.base = FLOOR;
    b.slab([49.85, 2.85, 64.15, 14.15], SLAB, Stuff::Roof, &[light]);
    b.solid(vec3(light[0], light[1], -0.1), vec3(light[2], light[3], 0.0), Stuff::Glass);
    b.base = 0.0;
    b.upright(Grasp::Ladder, vec2(49.85, 4.6), vec2(-1.0, 0.0), 0.0, FLOOR);

    // Round the lot, and the fence between who waits and who works.
    b.wall(true, 0.0, 0.0, 66.0, Brick, &[]);
    b.wall(false, 0.0, 0.15, 36.0, Brick, &[]);
    b.wall(false, 66.0, 0.15, 36.0, Brick, &[]);
    b.fence(false, 36.0, 0.2, 35.8, &[(3.6, 6.0, Some(("gate", true))), (31.0, 33.6, None)]);
    b.fence(true, 9.0, 32.0, 35.9, &[]);
    b.fence(true, 29.0, 32.2, 35.9, &[(33.4, 34.6, Some(("service", true)))]);

    // The edge of the quay, and the sea behind it.
    b.stand([0.0, 35.9, 66.0, 36.25], 0.3, Curb);
    b.stand([0.0, 36.25, 66.0, 48.0], 0.29, Water);
    for k in 0..13 {
        let x = 2.6 + k as f32 * 5.1;
        b.stand([x - 0.16, 35.35, x + 0.16, 35.67], 0.55, Metal);
    }

    // The ticket hall and the waiting hall: a counter, benches, a buffet.
    b.stand([6.2, 14.4, 6.9, 18.8], 1.1, Wood);
    b.stand([4.2, 14.4, 4.6, 18.8], 2.0, Steel);
    b.stand([14.6, 13.6, 15.7, 14.6], 1.3, Orange);
    for (x, y) in [(8.0, 22.6), (8.0, 25.6), (16.4, 22.6), (16.4, 25.6)] {
        b.stand([x, y, x + 3.4, y + 0.55], 0.46, Orange);
        b.stand([x, y + 0.55, x + 3.4, y + 0.7], 0.95, Metal);
    }
    b.stand([24.2, 22.4, 24.9, 26.4], 1.1, Wood);
    b.stand([31.2, 21.4, 31.7, 23.4], 2.1, Steel);
    b.stand([27.6, 26.6, 28.6, 27.6], 0.76, Wood);
    b.stand([21.2, 20.4, 22.0, 21.0], 1.9, Orange);
    // Pots of green in its corners.
    for (x, y) in [(4.2, 28.2), (31.2, 28.2), (4.2, 20.2)] {
        b.stand([x, y, x + 0.62, y + 0.62], 0.6, Hedge);
    }
    // The baggage room: a belt, racks and a cage.
    b.stand([17.0, 13.4, 19.8, 14.4], 0.8, Metal);
    b.stand([21.0, 13.3, 23.4, 13.8], 2.0, Steel);
    b.stand([21.4, 18.5, 23.6, 19.7], 1.2, Steel);
    b.stand([16.4, 18.4, 17.8, 19.6], 1.1, Cloth);
    // The harbormaster's office.
    b.stand([27.0, 13.9, 29.8, 14.8], 0.78, Wood);
    b.stand([25.0, 13.3, 26.0, 14.0], 1.4, Steel);
    b.stand([31.2, 17.6, 31.7, 19.7], 2.2, Wood);
    b.stand([24.3, 18.8, 26.4, 19.6], 0.8, Cloth);

    // The west side: a dumpster and rubble. The service way: a skip.
    b.stand([0.4, 16.2, 1.5, 18.4], 1.4, Metal);
    b.stand([32.6, 11.4, 34.6, 13.2], 1.2, Rust);
    b.stand([32.4, 19.4, 33.4, 21.6], 1.2, Crate);

    // The quay: a kiosk, crates that hide the end of it, luggage.
    b.stand([4.6, 31.0, 7.2, 33.6], 2.5, Orange);
    b.solid(vec3(4.4, 30.8, 2.5), vec3(7.4, 33.8, 2.66), Panel);
    b.stand([4.8, 33.6, 6.6, 35.2], 1.95, Crate);
    b.stand([11.0, 30.0, 13.0, 30.5], 0.46, Wood);
    b.stand([26.0, 30.0, 28.0, 30.5], 0.46, Wood);
    b.stand([29.0, 29.3, 30.8, 30.3], 1.15, Crate);
    b.stand([22.4, 30.2, 23.2, 31.0], 0.8, Cloth);

    // The yard: boxes in rows, one or two high.
    let mut tall = |on: [f32; 4], colors: &[u8]| {
        for (k, color) in colors.iter().enumerate() {
            let [x0, y0, x1, y1] = on;
            let low = k as f32 * 2.6;
            b.solid(vec3(x0, y0, low), vec3(x1, y1, low + 2.56), Stuff::Container(*color));
        }
    };
    tall([39.0, 16.6, 45.0, 19.0], &[0]);
    tall([47.6, 16.8, 53.6, 19.2], &[1, 3]);
    tall([56.0, 16.8, 62.0, 19.2], &[2]);
    tall([38.4, 22.2, 44.4, 24.6], &[3, 2]);
    tall([46.8, 22.6, 52.8, 25.0], &[4]);
    tall([55.4, 22.2, 61.4, 24.6], &[0, 1]);
    tall([38.8, 8.2, 41.2, 14.2], &[1]);
    tall([44.0, 6.4, 46.4, 12.4], &[4, 0]);
    for (on, high) in [
        ([42.2, 26.6, 43.8, 27.8], 1.2), ([53.9, 20.5, 55.1, 21.8], 1.2), ([63.4, 20.2, 64.8, 22.2], 1.25), ([47.4, 14.4, 48.8, 15.5], 1.1),
        ([38.0, 1.4, 39.6, 2.8], 1.25), ([42.4, 3.6, 44.0, 4.8], 1.2), ([39.4, 31.4, 40.8, 32.6], 1.15), ([58.0, 29.8, 59.8, 30.8], 1.2),
        ([64.4, 9.4, 65.6, 11.0], 1.2),
    ] {
        b.stand(on, high, Crate);
    }
    // Drums of oil along the walls.
    for (x, y) in [(65.1, 4.65), (65.1, 5.35), (65.1, 13.05), (61.25, 14.2), (62.05, 14.2), (36.25, 25.25)] {
        b.stand([x, y, x + 0.56, y + 0.56], 0.88, Rust);
    }
    // A forklift.
    b.stand([49.0, 26.8, 50.8, 27.9], 1.1, Yellow);
    b.solid(vec3(49.0, 26.9, 1.1), vec3(49.9, 27.8, 2.0), Metal);
    // The shed: the safe, and what was never declared.
    b.stand([59.8, 4.2, 61.2, 5.2], 1.5, Safe);
    b.stand([51.0, 4.0, 52.8, 5.2], 1.25, Crate);
    b.stand([54.4, 7.6, 56.2, 8.8], 1.2, Crate);
    b.stand([57.4, 9.6, 58.8, 10.6], 1.1, Crate);
    b.stand([61.8, 9.4, 63.4, 12.4], 1.3, Crate);
    b.stand([51.0, 11.8, 52.6, 13.2], 1.9, Steel);
    b.stand([55.4, 3.4, 58.0, 4.0], 2.0, Steel);

    // The crane over the berth: four legs, two beams and a cab, and the box that works it.
    for (x, y) in [(43.0, 29.8), (43.0, 35.0), (53.0, 29.8), (53.0, 35.0)] {
        b.stand([x - 0.3, y - 0.3, x + 0.3, y + 0.3], 8.4, Yellow);
    }
    for y in [29.8, 35.0] {
        b.solid(vec3(42.4, y - 0.25, 8.0), vec3(53.6, y + 0.25, 8.7), Yellow);
    }
    b.solid(vec3(47.5, 28.0, 8.7), vec3(48.5, 44.0, 9.4), Yellow);
    b.solid(vec3(48.6, 30.6, 7.4), vec3(50.2, 32.4, 8.7), Metal);
    b.stand([54.0, 29.0, 54.6, 29.45], 1.5, Yellow);

    // The ferry, and at the berth a boat.
    b.solid(vec3(8.0, 38.4, -0.4), vec3(37.0, 46.6, 0.9), Rust);
    b.solid(vec3(7.6, 38.2, 0.9), vec3(37.6, 46.8, 3.2), Panel);
    b.solid(vec3(11.0, 39.2, 3.2), vec3(33.0, 45.8, 5.8), Panel);
    b.solid(vec3(26.0, 40.0, 5.8), vec3(32.0, 45.0, 7.8), Panel);
    b.solid(vec3(16.0, 41.4, 5.8), vec3(19.0, 43.6, 9.2), Orange);
    b.solid(vec3(56.4, 36.8, -0.2), vec3(63.0, 39.2, 0.75), Boat);
    b.solid(vec3(58.0, 37.2, 0.75), vec3(60.4, 38.8, 1.75), Panel);
    b.solid(vec3(17.0, 35.7, 0.3), vec3(19.0, 38.3, 0.42), Metal);

    for (x, y, long) in [(3.0, 1.2, 4.6), (13.4, 1.2, 4.4), (25.0, 1.2, 4.6)] {
        b.car(x, y, long);
    }

    // Lamps, stripes, posters and lit windows.
    for (x0, x1, y) in [
        (5.4, 14.6, 16.6), (6.0, 14.0, 23.0), (17.0, 29.0, 23.0), (6.0, 14.0, 27.0), (17.0, 29.0, 27.0), (17.4, 22.6, 16.4),
        (26.0, 30.6, 17.0), (52.4, 61.6, 6.4), (52.4, 61.6, 11.4),
    ] {
        b.hung.push(Hung { at: vec3((x0 + x1) / 2.0, y, WALL - 0.06), size: vec3(x1 - x0, 0.22, 0.08), kind: Trim::Lamp });
    }
    for k in 0..12 {
        let x = 9.4 + k as f32 * 2.3;
        b.hung.push(Hung { at: vec3(x, 38.18, 2.1), size: vec3(1.1, 0.08, 0.7), kind: Trim::Lamp });
        if (12.0..32.0).contains(&x) {
            b.hung.push(Hung { at: vec3(x, 39.18, 4.5), size: vec3(1.4, 0.08, 0.9), kind: Trim::Lamp });
        }
    }
    b.hung.push(Hung { at: vec3(29.0, 39.96, 6.9), size: vec3(5.2, 0.08, 0.7), kind: Trim::Lamp });
    b.hung.push(Hung { at: vec3(22.6, 38.18, 0.98), size: vec3(29.4, 0.06, 0.3), kind: Trim::Paint(0xd8_6a_30) });
    for k in 0..7 {
        b.hung.push(Hung { at: vec3(2.6 + k as f32 * 5.0, 5.6, 0.008), size: vec3(2.4, 0.14, 0.016), kind: Trim::Line });
    }
    // A yellow line along the edge of the quay, and lanes in the yard.
    b.hung.push(Hung { at: vec3(33.0, 34.9, 0.01), size: vec3(65.4, 0.16, 0.02), kind: Trim::Paint(0xd8_a8_30) });
    b.hung.push(Hung { at: vec3(50.0, 20.7, 0.01), size: vec3(27.0, 0.14, 0.02), kind: Trim::Paint(0xd8_a8_30) });
    b.hung.push(Hung { at: vec3(48.0, 32.0, 0.012), size: vec3(3.0, 3.0, 0.02), kind: Trim::Paint(0xb8_54_30) });
    b.hung.push(Hung { at: vec3(48.0, 32.0, 0.016), size: vec3(2.6, 2.6, 0.02), kind: Trim::Paint(0x5c_60_66) });
    // The road before the house.
    b.hung.push(Hung { at: vec3(18.0, 11.0, 0.015), size: vec3(35.6, 3.8, 0.03), kind: Trim::Slab(0x86_80_7a) });
    let (north, south, east, west) = (vec2(0.0, -1.0), vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0));
    for (at, out, wide, tall, number) in [
        (vec2(14.4, 20.0), north, 1.1, 1.5, 0), (vec2(15.4, 20.0), south, 1.2, 1.6, 4), (vec2(24.6, 20.0), south, 1.8, 1.2, 9),
        (vec2(4.0, 21.4), east, 1.1, 1.5, 8), (vec2(16.0, 15.0), west, 1.2, 1.6, 2), (vec2(32.0, 27.0), west, 1.4, 1.5, 5),
        (vec2(24.0, 17.6), east, 1.6, 1.0, 11),
    ] {
        b.picture(at, out, wide, tall, number);
    }
    b
}
