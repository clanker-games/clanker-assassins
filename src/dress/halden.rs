//! What the Halden Gallery is dressed in.

use engine::prelude::*;

use super::Dresser;
use crate::town::UPPER_HALDEN;
use super::Face::{East, North, South, West};
use crate::gallery::POTS;
use crate::place::{Room, WALL};

pub fn dress(on: &mut Dresser) {
    on.pictures("picture", true);
    on.runners(0);
    on.lamps(|room| match room {
        Room::West | Room::East => ("track", 0, 0.3),
        Room::Foyer | Room::Hall => ("strip", 0, 0.2),
        Room::Office => ("pendants", 0, 0.7),
        _ => ("strip", 0, 0.14),
    });

    // The great hall.
    for (x, y) in [(24.0, 15.4), (36.0, 15.4), (24.0, 20.8), (36.0, 20.8)] {
        on.over([x - 0.5, y - 0.5, x + 0.5, y + 0.5], "column", 0, South);
    }
    on.over([28.7, 16.8, 31.3, 19.4], "monument", 0, South);
    on.over([36.9, 13.0, 37.6, 16.4], "counter", 0, West);
    on.over([39.3, 12.8, 39.8, 16.6], "bar_shelf", 0, West);
    on.over([20.4, 21.2, 20.9, 23.0], "bench", 0, East);
    on.set("glasses", 1, [0.84, 0.3, 0.28], [37.3, 15.7, 1.12], West);
    on.set("lamp", 0, [0.3, 0.3, 0.46], [37.25, 13.3, 1.12], West);
    for y in [13.6, 14.4, 15.2, 16.0] {
        on.set("stool", 0, [0.34, 0.34, 0.76], [36.74, y, 0.0], West);
    }
    for x in [24.05, 28.1, 31.7, 36.0] {
        on.hang("sconce", 0, [0.24, 0.2, 0.4], vec2(x, 12.0), 1.9, South);
    }
    for y in [14.8, 20.9] {
        on.hang("sconce", 0, [0.24, 0.2, 0.4], vec2(20.0, y), 1.9, East);
        on.hang("sconce", 0, [0.24, 0.2, 0.4], vec2(40.0, y), 1.9, West);
    }

    // The foyer.
    on.over([33.6, 26.4, 36.8, 27.2], "reception", 0, South);
    on.over([22.0, 25.4, 24.4, 26.1], "bench", 0, South);
    on.over([20.4, 30.9, 21.3, 31.7], "plant", 3, East);
    on.over([38.7, 30.9, 39.6, 31.7], "plant", 3, West);
    on.over([38.2, 24.4, 39.6, 25.2], "coats", 0, South);
    on.set("vase", 0, [0.42, 0.42, 0.7], [36.3, 27.02, 1.1], South);
    on.set("mat", 0, [2.2, 0.9, 0.02], [30.0, 31.3, 0.03], South);
    on.set("umbrella_stand", 0, [0.28, 0.28, 0.8], [27.9, 31.66, 0.0], North);
    on.hang("sign_board", 2, [1.3, 0.05, 0.3], vec2(30.0, 24.0), 2.86, South);
    on.windows("drapes", 0, 32.0, North, &[(23.5, 3.0), (36.5, 3.0)]);
    for x in [27.0, 33.0] {
        on.hang("sconce", 0, [0.24, 0.2, 0.4], vec2(x, 32.0), 1.9, North);
    }
    for (x, face) in [(20.0, East), (40.0, West)] {
        on.hang("sconce", 0, [0.24, 0.2, 0.4], vec2(x, 26.3), 1.9, face);
    }

    // The west gallery and the east.
    for (rect, paint, face) in [
        ([13.6, 18.4, 13.9, 21.6], 0, East), ([13.6, 25.0, 13.9, 28.4], 0, East), ([43.8, 20.4, 48.4, 20.7], 1, South),
        ([43.8, 25.6, 48.4, 25.9], 1, South),
    ] {
        on.over(rect, "partition", paint, face);
    }
    for (x, y, paint, face) in [
        (10.4, 20.0, 0, East), (17.0, 25.5, 2, South), (10.2, 30.4, 3, East), (42.0, 23.2, 1, South), (50.0, 23.2, 6, West), (46.0, 17.2, 4, South),
    ] {
        on.over([x - 0.4, y - 0.4, x + 0.4, y + 0.4], "sculpture", paint, face);
    }
    on.over([15.6, 19.0, 16.1, 21.0], "bench", 1, West);
    on.over([10.6, 25.6, 11.1, 27.6], "bench", 1, East);
    on.over([45.0, 23.0, 47.2, 23.5], "bench", 0, South);
    on.over([45.0, 28.6, 47.2, 29.1], "bench", 0, South);
    on.windows("drapes", 1, 32.0, North, &[(12.0, 2.0), (16.0, 2.0)]);
    on.windows("drapes", 1, 8.0, East, &[(19.0, 2.0), (28.0, 2.0)]);
    on.windows("drapes", 0, 32.0, North, &[(44.0, 2.0), (48.0, 2.0)]);
    on.windows("drapes", 0, 52.0, West, &[(20.0, 2.0), (27.0, 2.0)]);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(18.4, 15.0), 0.7, South);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(42.4, 15.0), 0.7, South);

    for (k, at) in POTS.into_iter().enumerate() {
        on.over([at.x, at.y, at.x + 0.62, at.y + 0.62], "plant", [4, 3, 5, 4, 9][k], South);
    }

    // The office.
    on.over([10.4, 10.6, 12.8, 11.5], "desk", 0, South);
    on.over([11.2, 9.4, 11.9, 10.0], "office_chair", 1, South);
    on.over([8.2, 12.6, 8.7, 14.6], "bookcase", 0, East);
    on.over([14.4, 8.2, 18.0, 8.7], "bookcase", 0, South);
    on.over([15.0, 11.4, 15.9, 13.4], "sofa", 2, West);
    on.over([12.6, 14.1, 14.6, 14.8], "sofa", 2, North);
    on.lay("rug", 0, [10.2, 11.7, 14.8, 13.9], 0.02, South);
    on.set("lamp", 0, [0.34, 0.34, 0.46], [10.8, 10.86, 0.785], South);
    on.set("papers", 0, [0.7, 0.36, 0.02], [11.7, 11.02, 0.785], North);
    on.set("globe", 0, [0.3, 0.3, 0.42], [12.5, 10.9, 0.78], South);
    on.set("pile", 1, [0.3, 0.22, 0.16], [12.05, 11.22, 0.785], South);
    on.windows("drapes", 3, 8.0, South, &[(12.25, 2.5)]);
    on.hang("picture", 20, [1.2, 0.07, 0.9], vec2(8.0, 10.6), 1.35, East);
    on.hang("picture", 26, [0.8, 0.07, 1.0], vec2(10.4, 15.0), 1.35, North);
    on.hang("clock", 1, [0.36, 0.08, 0.36], vec2(15.6, 15.0), 2.0, North);
    on.hang("sconce", 0, [0.24, 0.2, 0.4], vec2(9.4, 8.0), 1.7, South);

    // The staff corridor.
    on.over([21.2, 8.25, 22.3, 9.1], "hamper", 0, South);
    on.over([25.4, 11.2, 27.4, 11.8], "cart", 0, North);
    on.over([33.2, 8.25, 34.8, 8.9], "lockers", 0, South);
    on.set("duct", 0, [17.6, 0.5, 0.34], [30.0, 8.9, WALL - 0.36], South);
    on.set("pipes", 0, [17.6, 0.2, 0.5], [30.0, 11.72, WALL - 0.64], North);
    on.hang("notices", 0, [1.5, 0.05, 0.9], vec2(28.6, 8.0), 1.15, South);
    on.hang("hooks", 0, [0.9, 0.2, 1.0], vec2(31.4, 8.0), 0.95, South);
    on.hang("clock", 0, [0.34, 0.07, 0.34], vec2(26.4, 8.0), 2.1, South);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(31.6, 12.0), 0.8, North);
    on.hang("exit", 0, [0.6, 0.06, 0.24], vec2(37.6, 8.0), 2.55, South);
    on.hang("wall_shelf", 0, [1.4, 0.26, 0.7], vec2(34.6, 12.0), 1.7, North);

    // The guards' room.
    on.over([41.6, 11.6, 43.2, 12.6], "table", 0, South);
    on.set("chairs", 0, [1.6, 1.0, 0.75], [42.4, 12.1, 0.0], South);
    on.set("cards", 0, [1.3, 0.8, 0.1], [42.4, 12.1, 0.75], South);
    on.over([44.7, 8.3, 45.3, 11.2], "lockers", 0, West);
    on.hang("monitors", 0, [2.1, 0.18, 1.02], vec2(42.6, 8.0), 1.1, South);
    on.hang("notices", 1, [1.0, 0.05, 0.8], vec2(40.0, 13.0), 1.2, East);
    on.hang("hooks", 1, [0.9, 0.2, 1.0], vec2(41.6, 15.0), 0.95, North);
    on.hang("clock", 0, [0.34, 0.07, 0.34], vec2(45.5, 14.2), 2.0, West);

    // The store: the safe, and pictures not yet hung.
    on.over([49.8, 8.2, 51.2, 9.2], "safe", 0, South);
    on.hang("leaning", 1, [1.0, 0.26, 1.2], vec2(48.7, 8.0), 0.0, South);
    on.hang("leaning", 0, [1.3, 0.26, 0.9], vec2(45.5, 9.8), 0.0, East);
    on.hang("leaning", 3, [0.9, 0.26, 0.7], vec2(47.2, 15.0), 0.0, North);
    on.hang("wall_shelf", 1, [1.8, 0.3, 0.7], vec2(47.0, 8.0), 1.8, South);
    on.hang("wall_shelf", 2, [1.6, 0.3, 0.7], vec2(49.2, 15.0), 2.1, North);
    on.set("duct", 0, [6.0, 0.5, 0.34], [48.8, 9.9, WALL - 0.36], South);

    // The garden.
    on.over([0.4, 20.2, 1.4, 21.8], "compost", 0, East);
    on.set("stepping", 0, [0.7, 21.0, 0.03], [4.3, 20.2, 0.0], South);
    for (y, long, paint) in [(12.0, 6.6, 0), (15.9, 1.0, 2), (31.0, 1.4, 1)] {
        on.hang("flowerbed", paint, [long, 0.3, 0.34], vec2(8.0, y), 0.0, West);
    }
    for (y, long, paint) in [(13.0, 8.0, 1), (27.0, 7.0, 3)] {
        on.hang("flowerbed", paint, [long, 0.3, 0.4], vec2(0.0, y), 0.0, East);
    }
    for (y, long, tall) in [(10.6, 3.4, 2.6), (17.4, 2.6, 2.0), (25.6, 4.0, 2.8)] {
        on.hang("ivy", y as u8, [long, 0.2, tall], vec2(0.0, y), 0.1, East);
    }
    on.hang("ivy", 3, [1.8, 0.16, 3.0], vec2(8.0, 16.6), 0.1, West);
    on.hang("window_box", 0, [1.9, 0.26, 0.36], vec2(8.0, 19.0), 0.5, West);
    on.hang("window_box", 0, [1.9, 0.26, 0.36], vec2(8.0, 28.0), 0.5, West);
    on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(8.0, 22.6), 1.9, West);

    // The lane and the yard.
    on.over([24.0, 0.4, 26.4, 1.6], "dumpster", 0, South);
    on.hang("sacks", 0, [0.9, 0.34, 0.5], vec2(27.0, 0.0), 0.0, South);
    on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(36.4, 0.0), 0.0, South);
    on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(37.0, 0.0), 0.0, South);
    for x in [27.6, 34.2, 46.2] {
        on.hang("vent_box", 0, [0.9, 0.4, 0.62], vec2(x, 8.0), 2.5, North);
    }
    for x in [9.4, 41.4, 50.6] {
        on.hang("downpipe", 0, [0.11, 0.13, 3.5], vec2(x, 8.0), 0.0, North);
    }
    for x in [15.6, 36.3, 48.4] {
        on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(x, 8.0), 2.0, North);
    }
    on.hang("sign_board", 3, [1.0, 0.04, 0.3], vec2(39.2, 8.0), 1.6, North);
    for (x, paint) in [(12.0, 1), (44.6, 5), (52.6, 2)] {
        on.hang("poster", paint, [0.9, 0.05, 1.3], vec2(x, 0.0), 0.9, South);
    }
    for (x, y) in [(20.6, 4.2), (39.4, 3.0)] {
        on.set("manhole", 0, [0.8, 0.8, 0.012], [x, y, 0.0], South);
    }
    on.over([55.4, 20.0, 57.5, 26.5], "van", 0, South);
    on.over([57.6, 28.2, 59.4, 30.0], "skip", 0, South);
    on.over([53.0, 28.6, 54.0, 30.0], "generator", 0, East);
    on.hang("vent_box", 0, [0.9, 0.4, 0.62], vec2(52.0, 23.4), 2.5, East);
    for y in [14.0, 24.6] {
        on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(52.0, y), 2.3, East);
    }
    on.hang("downpipe", 0, [0.11, 0.13, 3.5], vec2(52.0, 30.8), 0.0, East);
    on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(60.0, 14.4), 0.0, West);
    on.hang("sacks", 0, [0.9, 0.34, 0.5], vec2(60.0, 17.2), 0.0, West);
    on.hang("ivy", 5, [3.6, 0.2, 2.8], vec2(60.0, 22.0), 0.2, West);
    on.set("drain", 0, [0.9, 0.5, 0.012], [54.4, 18.2, 0.0], South);

    // The front, on the street, and the floors over it.
    let [x0, y0, x1, y1] = UPPER_HALDEN.on;
    on.on_floor(WALL);
    on.over([x0, y0, x1, y1], "upper", UPPER_HALDEN.paint, South);
    on.floor = None;
    for (x, y) in [(7.94, 7.94), (52.06, 7.94), (7.94, 32.06), (52.06, 32.06)] {
        on.set("quoins", 0, [0.42, 0.42, 3.6], [x, y, 0.0], South);
    }
    on.hang("pediment", 0, [3.2, 0.42, 1.0], vec2(30.0, 32.0), 2.58, South);
    for x in [28.0, 32.0] {
        on.hang("wall_lamp", 0, [0.3, 0.3, 0.52], vec2(x, 32.0), 1.85, South);
    }
    for (x, paint) in [(18.6, 0), (26.4, 1), (33.6, 1), (41.2, 0)] {
        on.hang("banner", paint, [0.9, 0.06, 2.1], vec2(x, 32.0), 1.3, South);
    }
    for (x, paint) in [(14.0, 0), (46.0, 4)] {
        on.hang("poster", paint, [0.8, 0.06, 1.2], vec2(x, 32.0), 0.95, South);
    }
    for x in [9.4, 50.6] {
        on.hang("downpipe", 0, [0.11, 0.13, 3.5], vec2(x, 32.0), 0.0, South);
    }
    for x in [23.5, 36.5] {
        on.hang("window_box", 0, [2.8, 0.26, 0.36], vec2(x, 32.0), 0.5, South);
    }
    for (x, long, paint) in [(5.4, 4.6, 0), (16.0, 4.4, 1), (40.0, 4.6, 5), (50.0, 4.4, 3)] {
        on.over([x - 0.1, 40.5, x + long + 0.1, 42.65], "car", paint, South);
    }
    for x in [13.0, 45.0] {
        on.over([x, 32.36, x + 2.0, 32.84], "bench", 2, South);
    }
    for x in [26.6, 32.4] {
        on.over([x, 32.9, x + 1.0, 33.9], "urn", 0, South);
    }
    for x in [22.0, 28.0, 34.0, 38.0] {
        on.over([x, 37.4, x + 0.6, 38.0], "block", 0, South);
    }
    on.set("zebra", 0, [7.0, 2.6, 0.012], [31.1, 42.2, 0.0], East);
    for (x, y) in [(13.4, 43.6), (36.6, 40.2), (47.6, 43.8)] {
        on.set("manhole", 0, [0.8, 0.8, 0.012], [x, y, 0.0], South);
    }
    for x in [2.6, 24.6, 45.4] {
        on.set("drain", 0, [1.0, 0.4, 0.012], [x, 38.72, 0.0], South);
    }
    for (x, paint) in [(8.0, 3), (9.2, 6), (22.6, 1), (38.4, 0), (52.0, 5)] {
        on.hang("poster", paint, [0.9, 0.05, 1.3], vec2(x, 46.0), 0.9, North);
    }
    for (x, long, tall) in [(15.0, 3.0, 2.4), (44.0, 4.0, 2.9)] {
        on.hang("ivy", x as u8, [long, 0.2, tall], vec2(x, 46.0), 0.1, North);
    }
}
