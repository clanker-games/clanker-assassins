//! Kestrel Lodge: a house of logs on a ledge over a valley, deep in snow, with a
//! terrace and the drop to the north, a drive to the south and the house of the cable
//! car to the east. `place` has what every place is made of.

use engine::prelude::*;

use crate::cameras::Mount;
use crate::climbs::Grasp;
use crate::fires::Papers;
use crate::people::steps;
use crate::place::{Alone, Building, FLOOR, Gap, Ground, High, Hung, Mood, Room, SLAB, Spot, Spots, Stage, Stuff, Trim, WALL};

const PI: f32 = std::f32::consts::PI;

const ROOMS: [(Room, [f32; 4]); 14] = [
    (Room::Suite, [34.0, 22.0, 46.0, 32.0]),
    (Room::Kitchen, [10.0, 22.0, 22.0, 32.0]),
    (Room::Reception, [22.0, 22.0, 34.0, 32.0]),
    (Room::Dining, [10.0, 10.0, 18.0, 22.0]),
    (Room::Library, [38.0, 10.0, 46.0, 22.0]),
    (Room::Great, [18.0, 10.0, 38.0, 22.0]),
    (Room::LiftHouse, [50.0, 12.0, 60.0, 22.0]),
    (Room::Lookout, [40.6, 3.3, 46.0, 7.6]),
    (Room::Pad, [46.0, 3.3, 62.0, 11.0]),
    (Room::Terrace, [10.0, 3.3, 46.0, 10.0]),
    (Room::Pines, [0.0, 3.3, 10.0, 32.0]),
    (Room::LiftYard, [46.0, 11.0, 62.0, 32.0]),
    (Room::Drive, [0.0, 32.0, 62.0, 46.0]),
    // However far one throws.
    (Room::Drop, [-90.0, -120.0, 160.0, 3.3]),
];

/// The safe in the house of the cable car, by its front.
pub const SAFE: Vec2 = vec2(57.2, 13.9);
/// A tin on the kitchen's shelf, the glass at the bar, the great lamp of antlers and
/// the winch that holds it, on the kitchen's side of the wall.
pub const TIN: Vec2 = vec2(19.4, 23.0);
pub const GLASS_AT: Vec3 = vec3(14.0, 15.0, 1.12);
pub const LAMP_AT: Vec2 = vec2(28.0, 16.4);
pub const WINCH: Vec2 = vec2(16.6, 22.25);
/// Where one leans on the wall over the valley.
pub const LEDGE: Vec2 = vec2(43.0, 3.9);
/// Where the two leave: a car on the drive, or the helicopter on the pad, which comes
/// down beside it at `LANDS`.
pub const CAR: Rect = Rect { x: 3.0, y: 37.0, w: 10.0, h: 6.5 };
pub const PAD: Rect = Rect { x: 49.6, y: 4.2, w: 5.4, h: 5.6 };
pub const LANDS: Vec2 = vec2(57.6, 7.2);

/// Where boxes of papers lie on the night they are burnt, two in each wing.
pub const PAPERS: [Papers; 4] = [
    Papers { at: vec3(15.7, 26.9, 0.92), by: vec2(15.7, 28.1), name: "kitchen" },
    Papers { at: vec3(16.0, 19.4, 0.76), by: vec2(16.95, 19.4), name: "dining room" },
    Papers { at: vec3(41.7, 15.0, 0.76), by: vec2(40.5, 15.0), name: "library" },
    Papers { at: vec3(40.9, 30.7, 0.78), by: vec2(40.9, 29.7), name: "suite" },
];

pub const SPOTS: Spots = Spots {
    ground: Ground::Lodge,
    wide: 62.0,
    deep: 46.0,
    rooms: &ROOMS,
    safe: SAFE,
    bins: &[
        Spot { at: vec2(21.1, 30.4), z: 0.0, name: "chest freezer" },
        Spot { at: vec2(1.0, 20.7), z: 0.0, name: "woodshed" },
        Spot { at: vec2(12.0, 8.7), z: 0.0, name: "towel chest" },
        Spot { at: vec2(48.2, 27.0), z: 0.0, name: "tool crate" },
        Spot { at: vec2(35.0, 30.9), z: 0.0, name: "wardrobe" },
    ],
    stones: &[vec2(6.4, 24.4), vec2(3.0, 9.6), vec2(24.6, 34.4), vec2(48.4, 23.4), vec2(34.2, 5.0)],
    come_in: [vec2(1.4, 35.0), vec2(60.4, 44.4), vec2(1.4, 6.6), vec2(61.0, 28.2)],
    front: vec2(28.0, 32.0),
    flees: [vec2(22.0, 44.6), vec2(35.0, 44.6)],
    alone: &[
        Alone { room: Room::Suite, post: vec2(32.4, 28.6), facing: 0.0 },
        Alone { room: Room::Lookout, post: vec2(37.4, 6.4), facing: 0.0 },
    ],
    lamp: LAMP_AT,
    hangs: 2.55,
    wide_lamp: 0.8,
    edge: Some(LEDGE),
    winch: WINCH,
    fuses: vec2(46.27, 21.0),
    fuses_out: vec2(1.0, 0.0),
    // Over the kitchen, the yard and the pad.
    cameras: &[
        Mount { at: vec3(10.4, 31.6, 2.8), facing: -0.8 },
        Mount { at: vec3(49.7, 21.0, 3.0), facing: 2.2 },
        Mount { at: vec3(46.4, 9.6, 3.0), facing: -0.3 },
    ],
    // A tower of the cable car, and the water tower over the drive.
    nests: &[vec3(62.8, 21.0, 6.6), vec3(41.0, 46.8, 6.2)],
    over: &[],
    high: High::NONE,
    guns: Some(steps(60.0)),
    tin: Some(TIN),
    glass: Some(GLASS_AT),
    stage: Stage { from: vec3(27.75, 40.5, 1.4), to: vec3(27.75, 34.0, 1.06), stand: vec3(28.02, 36.3, 0.0) },
    lights: &[vec2(8.0, 38.5), vec2(20.0, 38.5), vec2(36.0, 38.5), vec2(50.0, 38.5), vec2(18.0, 5.4), vec2(34.0, 5.4)],
    mood: Mood {
        horizon: Color::hex(0xb0_bc_d4),
        above: Color::hex(0x4c_68_a0),
        light: vec3(-0.62, 0.52, 0.72),
        warm: Color::rgba(255, 206, 160, 54),
        shade: Color::rgba(58, 74, 140, 92),
    },
};

pub fn build() -> Building {
    use Gap::{Leaf, Open, Window};
    use Stuff::{Bronze, Cloth, Crate, DarkWood, Drop, Fence, Log, Metal, Pine, Rubber, Rust, Safe, Snow, Steel, Stone, Wood, Yellow};
    let mut b = Building::default();

    // The lodge's outside.
    b.wall(true, 32.0, 10.0, 46.0, Log, &[
        (13.0, 15.4, Window), (23.4, 25.6, Window), (26.8, 29.2, Leaf("front", false)), (30.4, 32.6, Window), (38.0, 41.0, Window),
    ]);
    b.wall(true, 10.0, 10.0, 46.0, Log, &[
        (12.0, 16.0, Window), (20.0, 23.4, Window), (26.8, 29.2, Leaf("terrace", false)),
    ]);
    b.wall(false, 10.0, 10.15, 31.85, Log, &[(13.4, 17.4, Window), (25.4, 26.6, Leaf("kitchen", true))]);
    b.wall(false, 46.0, 10.15, 31.85, Log, &[(14.0, 17.0, Window), (28.6, 29.8, Leaf("suite", true))]);
    // Its rooms.
    b.wall(true, 22.0, 10.15, 45.85, Pine, &[
        (12.0, 13.2, Leaf("staff", false)), (25.0, 31.0, Open), (41.0, 42.2, Leaf("private", true)),
    ]);
    b.wall(false, 34.0, 22.15, 31.85, Pine, &[(26.0, 27.2, Leaf("office", false))]);
    b.wall(false, 22.0, 22.15, 31.85, Pine, &[(27.6, 28.8, Leaf("pantry", false))]);
    b.wall(false, 18.0, 10.15, 21.85, Pine, &[(14.4, 18.0, Open)]);
    b.wall(false, 38.0, 10.15, 21.85, Pine, &[(14.4, 18.0, Open)]);
    // The house of the cable car.
    b.wall(false, 50.0, 12.0, 22.0, Rust, &[(16.0, 17.4, Leaf("hatch", false))]);
    b.wall(false, 60.0, 12.0, 22.0, Rust, &[(15.4, 18.4, Window)]);
    b.wall(true, 12.0, 50.15, 59.85, Rust, &[(52.4, 55.4, Leaf("cable", false))]);
    b.wall(true, 22.0, 50.15, 59.85, Rust, &[(54.0, 55.6, Leaf("lift", true)), (57.0, 59.0, Window)]);

    // Its flat roof, with a window over the drill's place, and a ladder up to it.
    let light = [57.0, 16.0, 58.6, 17.4];
    b.base = FLOOR;
    b.slab([49.85, 11.85, 60.15, 22.15], SLAB, Stuff::Roof, &[light]);
    b.solid(vec3(light[0], light[1], -0.1), vec3(light[2], light[3], 0.0), Stuff::Glass);
    b.base = 0.0;
    b.upright(Grasp::Ladder, vec2(49.85, 19.4), vec2(-1.0, 0.0), 0.0, FLOOR);
    // Under the low wall over the drop one hangs by the hands, and goes along it out of
    // everyone's sight.
    b.ledge(vec2(10.6, 2.95), vec2(45.4, 2.95), vec2(0.0, -1.0), 0.3);

    // Round the lot: wire, and to the north a low wall over the drop.
    b.fence(true, 46.0, 0.0, 62.0, &[]);
    b.fence(false, 0.0, 3.3, 45.9, &[]);
    b.fence(false, 62.0, 3.3, 45.9, &[]);
    b.stand([0.0, 2.95, 62.0, 3.3], 0.62, Stone);
    b.stand([0.0, -9.0, 62.0, 2.95], 0.6, Drop);
    // The pines are a guest's to walk in from the terrace, and the yard is not.
    b.fence(true, 32.0, 0.1, 9.8, &[(4.0, 6.0, None)]);
    b.fence(true, 32.0, 46.2, 61.9, &[(53.4, 56.4, Some(("yard gate", true)))]);
    b.fence(false, 46.0, 3.3, 9.8, &[(7.8, 9.2, Some(("pad gate", true)))]);

    // The great room: a fire, posts, and seats before it.
    b.stand([32.0, 10.15, 35.8, 11.2], WALL, Stone);
    for (x, y) in [(23.4, 14.0), (23.4, 19.4), (32.6, 19.4)] {
        b.stand([x - 0.22, y - 0.22, x + 0.22, y + 0.22], WALL, Log);
    }
    b.stand([31.2, 13.8, 31.9, 16.0], 0.8, Cloth);
    b.stand([35.8, 13.8, 36.5, 16.0], 0.8, Cloth);
    b.stand([33.2, 14.6, 34.6, 15.4], 0.42, Wood);
    b.stand([20.0, 11.4, 21.0, 13.0], 0.8, Cloth);
    b.stand([19.2, 20.4, 21.6, 21.2], 0.95, DarkWood);
    b.plinth(vec2(36.6, 20.9), 0.7, Bronze);
    // The dining room: a bar with its shelf, and three tables.
    b.stand([13.7, 12.4, 14.3, 17.6], 1.12, DarkWood);
    b.stand([10.2, 12.6, 10.7, 17.4], 2.1, DarkWood);
    for (x, y) in [(16.0, 19.4), (12.4, 19.8), (16.4, 11.4)] {
        b.stand([x - 0.5, y - 0.5, x + 0.5, y + 0.5], 0.76, Wood);
    }
    // The library: shelves, and a long table.
    b.stand([45.2, 10.4, 45.8, 13.6], 2.4, DarkWood);
    b.stand([45.2, 17.4, 45.8, 21.6], 2.4, DarkWood);
    b.stand([38.2, 18.6, 38.7, 21.6], 2.4, DarkWood);
    b.stand([41.0, 13.4, 42.4, 16.6], 0.76, Wood);
    // The reception.
    b.stand([30.2, 23.4, 33.4, 24.2], 1.1, DarkWood);
    b.stand([22.3, 23.0, 22.9, 26.0], 0.46, Wood);
    b.stand([23.0, 30.6, 23.9, 31.5], 0.9, Snow);
    // The kitchen: ranges down the middle, a shelf by the winch, and a freezer.
    b.stand([13.0, 26.2, 18.4, 27.6], 0.92, Steel);
    b.stand([18.6, 22.2, 20.2, 22.85], 2.0, Metal);
    b.stand([11.0, 28.8, 11.7, 31.4], 1.9, Steel);
    b.stand([20.6, 29.6, 21.7, 31.2], 1.0, Metal);
    // The suite: a bed, a desk at the window, a wardrobe.
    b.stand([36.0, 23.0, 38.2, 25.4], 0.55, Cloth);
    b.stand([39.4, 30.2, 42.4, 31.2], 0.78, DarkWood);
    b.stand([34.3, 30.4, 35.8, 31.4], 2.1, DarkWood);
    b.stand([43.8, 22.6, 45.4, 23.4], 0.8, Cloth);
    b.stand([43.2, 31.38, 45.2, 31.84], 0.85, DarkWood);
    b.stand([45.38, 24.0, 45.84, 25.4], 2.2, DarkWood);
    for x in [35.1, 38.45] {
        b.stand([x, 22.2, x + 0.65, 22.7], 0.5, DarkWood);
    }

    // The terrace: a tub, a chest, seats, planters in snow.
    b.stand([13.0, 4.4, 16.6, 7.6], 0.85, Wood);
    b.stand([11.2, 8.2, 12.8, 9.3], 0.8, Wood);
    for x in [21.0, 23.4, 31.0] {
        b.stand([x, 4.6, x + 0.8, 6.4], 0.44, Wood);
    }
    for x in [26.0, 29.6] {
        b.stand([x - 0.45, 8.6, x + 0.45, 9.5], 0.8, Snow);
    }
    // Wood stacked for the winter, which hides the end of it.
    b.stand([39.8, 4.6, 40.5, 7.9], 2.0, Wood);
    // The pines, with the woodshed. Their trunks stop a step; the rest is drawn.
    for at in TREES {
        b.stand([at.x - 0.2, at.y - 0.2, at.x + 0.2, at.y + 0.2], 3.0, Log);
    }
    b.stand([0.3, 19.8, 1.7, 21.6], 1.7, Wood);
    b.stand([7.6, 28.6, 9.2, 30.6], 1.0, Snow);

    // The pad: fuel, crates to be behind, and a pole.
    for on in [[47.0, 4.0, 48.4, 5.2], [59.8, 9.4, 61.4, 10.6], [51.4, 10.0, 53.0, 11.0]] {
        b.stand(on, 1.2, Crate);
    }
    b.stand([47.0, 6.2, 47.9, 7.1], 1.15, Rust);
    // The yard: a plow, crates, drifts.
    b.stand([57.0, 25.0, 60.4, 27.0], 1.5, Yellow);
    b.solid(vec3(57.2, 25.2, 1.5), vec3(58.8, 26.8, 2.4), Metal);
    b.stand([56.4, 24.8, 56.9, 27.2], 1.0, Steel);
    b.stand([47.4, 26.2, 49.0, 27.8], 1.2, Crate);
    b.stand([50.6, 24.4, 52.0, 25.6], 1.2, Crate);
    b.stand([47.2, 14.0, 48.4, 15.8], 1.15, Snow);
    b.stand([59.6, 29.2, 61.6, 31.2], 1.0, Snow);
    // The house of the cable car: a safe, the wheel, a cabin, and crates.
    b.stand([56.6, 12.4, 57.8, 13.4], 1.5, Safe);
    b.stand([50.4, 18.6, 51.8, 21.4], 1.2, Crate);
    b.stand([53.2, 14.2, 54.4, 15.4], 1.15, Crate);
    b.stand([58.0, 17.2, 59.4, 18.6], 1.2, Crate);
    b.stand([58.6, 12.4, 59.6, 14.0], 2.0, Steel);

    // The drive: cars, blocks of cut snow, a sledge.
    for (x, long) in [(5.4, 4.6), (16.0, 4.4), (42.0, 4.6)] {
        b.car(x, 40.6, long);
    }
    for x in [24.6, 30.4] {
        b.stand([x, 32.9, x + 1.0, 33.9], 0.8, Snow);
    }
    for (x, y) in [(21.0, 37.2), (34.0, 37.4), (39.0, 36.6), (12.0, 35.0)] {
        b.stand([x, y, x + 1.4, y + 0.8], 0.95, Snow);
    }
    b.stand([48.6, 34.0, 51.4, 35.4], 0.6, Rubber);
    b.stand([0.4, 43.0, 1.4, 44.8], 1.3, Wood);
    let _ = Fence;

    // Lamps, rugs, pictures, the fire, and what is painted on the pad.
    for (x0, x1, y) in [
        (11.4, 16.6, 13.4), (11.4, 16.6, 19.0), (20.0, 36.0, 12.6), (20.0, 25.6, 19.8), (31.0, 36.6, 19.8), (39.4, 44.6, 13.0),
        (39.4, 44.6, 19.0), (24.0, 32.0, 25.4), (24.0, 32.0, 29.6), (12.0, 20.0, 25.0), (12.0, 20.0, 29.4), (36.0, 44.0, 27.4),
        (52.0, 58.0, 15.0), (52.0, 58.0, 19.4),
    ] {
        b.hung.push(Hung { at: vec3((x0 + x1) / 2.0, y, WALL - 0.06), size: vec3(x1 - x0, 0.2, 0.08), kind: Trim::Lamp });
    }
    b.hung.push(Hung { at: vec3(33.9, 11.24, 0.62), size: vec3(1.7, 0.06, 0.9), kind: Trim::Paint(0x1a_12_10) });
    for (x, tall) in [(33.4, 0.5), (33.8, 0.72), (34.2, 0.56), (34.5, 0.36)] {
        b.hung.push(Hung { at: vec3(x, 10.96, 0.2 + tall / 2.0), size: vec3(0.26, 0.05, tall), kind: Trim::Fire });
    }
    b.hung.push(Hung { at: vec3(33.9, 14.6, 0.012), size: vec3(6.0, 4.4, 0.024), kind: Trim::Carpet });
    b.hung.push(Hung { at: vec3(28.0, 28.0, 0.012), size: vec3(2.2, 7.4, 0.024), kind: Trim::Carpet });
    b.hung.push(Hung { at: vec3(14.8, 6.0, 0.86), size: vec3(3.0, 2.6, 0.04), kind: Trim::Paint(0x58_a8_b8) });
    b.hung.push(Hung { at: vec3(31.0, 38.6, 0.012), size: vec3(61.6, 5.0, 0.024), kind: Trim::Slab(0xa8_b0_c0) });
    b.hung.push(Hung { at: vec3(28.0, 6.7, 0.012), size: vec3(35.6, 6.4, 0.024), kind: Trim::Slab(0x9a_70_48) });
    let pad = LANDS;
    b.hung.push(Hung { at: pad.at_height(0.012), size: vec3(7.4, 6.6, 0.024), kind: Trim::Slab(0x5c_64_74) });
    for (x, wide, deep) in [(-0.9, 0.3, 2.4), (0.9, 0.3, 2.4), (0.0, 1.6, 0.3)] {
        b.hung.push(Hung { at: vec3(pad.x + x, pad.y, 0.03), size: vec3(wide, deep, 0.02), kind: Trim::Paint(0xe8_c0_40) });
    }
    let (north, south, east, west) = (vec2(0.0, -1.0), vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0));
    for (at, out, wide, tall, number) in [
        (vec2(20.6, 22.0), north, 1.7, 1.2, 3), (vec2(35.4, 22.0), north, 1.7, 1.2, 8), (vec2(18.0, 12.4), east, 1.2, 1.4, 1),
        (vec2(38.0, 12.4), west, 1.2, 1.4, 6), (vec2(18.0, 20.0), west, 1.4, 1.1, 10), (vec2(34.0, 24.4), west, 1.2, 1.5, 4),
        (vec2(43.8, 22.0), south, 1.4, 1.1, 2), (vec2(42.4, 10.0), south, 2.6, 1.6, 7), (vec2(39.4, 22.0), south, 1.8, 1.2, 9),
    ] {
        b.picture(at, out, wide, tall, number);
    }
    let _ = PI;
    b
}

/// The trees inside the fence.
pub const TREES: [Vec2; 9] = [
    vec2(2.4, 5.4), vec2(7.6, 6.6), vec2(4.8, 13.4), vec2(8.4, 17.0), vec2(2.2, 16.6), vec2(6.2, 21.4), vec2(3.4, 28.4), vec2(3.4, 24.8),
    vec2(8.2, 24.0),
];
