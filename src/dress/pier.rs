//! What Pier Nine is dressed in.

use engine::prelude::*;

use super::Dresser;
use crate::town::UPPER_PIER;
use super::Face::{East, North, South, West};
use crate::place::{Room, Trim, WALL};

pub fn dress(on: &mut Dresser) {
    on.pictures("poster", false);
    on.lamps(|room| match room {
        Room::Shed => ("pendants", 1, 0.8),
        Room::Harbormaster => ("pendants", 0, 0.7),
        Room::Baggage => ("strip", 0, 0.16),
        _ => ("strip", 0, 0.34),
    });

    // The ticket hall.
    on.over([6.2, 14.4, 6.9, 18.8], "counter", 2, East);
    on.over([4.2, 14.4, 4.6, 18.8], "rack", 1, East);
    on.over([14.6, 13.6, 15.7, 14.6], "ticket_machine", 0, South);
    for y in [15.3, 16.7, 18.1] {
        on.set("screen", 0, [0.44, 0.2, 0.4], [6.5, y, 1.1], West);
    }
    on.set("papers", 1, [0.5, 0.3, 0.02], [6.6, 16.0, 1.1], East);
    on.set("departures", 0, [2.6, 0.18, 0.8], [10.6, 15.6, 2.36], South);
    on.windows("blind", 1, 13.0, South, &[(6.6, 2.4), (14.0, 2.0)]);
    on.hang("clock", 0, [0.5, 0.1, 0.5], vec2(16.0, 18.6), 2.3, West);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(12.4, 13.0), 0.8, South);
    on.set("mat", 0, [2.4, 1.0, 0.02], [10.6, 13.8, 0.015], South);
    on.hang("sign_board", 0, [1.6, 0.05, 0.34], vec2(9.5, 20.0), 2.86, North);

    // The waiting hall, with its buffet.
    for (x, y, paint) in [(8.0, 22.6, 0), (8.0, 25.6, 1), (16.4, 22.6, 1), (16.4, 25.6, 0)] {
        on.over([x, y, x + 3.4, y + 0.7], "seats", paint, North);
    }
    on.over([24.2, 22.4, 24.9, 26.4], "counter", 3, West);
    on.over([31.2, 21.4, 31.7, 23.4], "bar_shelf", 1, West);
    on.over([27.6, 26.6, 28.6, 27.6], "table", 0, South);
    on.set("chairs", 2, [1.0, 1.0, 0.76], [28.1, 27.1, 0.0], South);
    on.set("cards", 0, [0.7, 0.7, 0.1], [28.1, 27.1, 0.76], South);
    on.over([21.2, 20.4, 22.0, 21.0], "vending", 0, South);
    for y in [22.9, 23.7, 24.5, 25.3] {
        on.set("stool", 1, [0.34, 0.34, 0.76], [24.02, y, 0.0], West);
    }
    on.set("glasses", 0, [1.0, 0.3, 0.26], [24.6, 25.7, 1.1], West);
    on.set("cards", 0, [0.9, 0.36, 0.1], [24.5, 23.6, 1.1], West);
    on.set("lamp", 2, [0.28, 0.28, 0.42], [24.6, 22.7, 1.1], West);
    on.set("departures", 0, [3.2, 0.18, 0.86], [14.4, 24.35, 2.3], South);
    on.windows("blind", 1, 29.0, North, &[(7.0, 3.2), (10.9, 2.6), (18.4, 3.2), (23.0, 3.2), (28.0, 3.2)]);
    on.windows("blind", 1, 4.0, East, &[(24.3, 3.4)]);
    on.hang("clock", 0, [0.6, 0.1, 0.6], vec2(17.2, 20.0), 2.4, South);
    on.hang("sign_board", 1, [1.8, 0.05, 0.36], vec2(14.4, 29.0), 2.6, North);
    on.hang("exit", 0, [0.6, 0.06, 0.24], vec2(32.0, 24.6), 2.56, West);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(16.2, 29.0), 0.8, North);
    on.hang("notices", 2, [1.3, 0.05, 0.9], vec2(26.6, 20.0), 1.2, South);
    on.hang("life_ring", 0, [0.72, 0.14, 0.72], vec2(4.0, 27.4), 1.5, East);
    on.set("bin", 1, [0.4, 0.3, 0.74], [13.55, 20.32, 0.0], South);
    on.set("bin", 1, [0.4, 0.3, 0.74], [20.7, 28.68, 0.0], South);
    for (x, y, paint) in [(4.15, 28.15, 4), (31.15, 28.15, 6), (4.15, 20.15, 5)] {
        on.over([x, y, x + 0.72, y + 0.72], "plant", paint, South);
    }

    // The baggage room.
    on.over([17.0, 13.4, 19.8, 14.4], "belt", 0, South);
    on.over([21.0, 13.3, 23.4, 13.8], "rack", 2, South);
    on.over([21.4, 18.5, 23.6, 19.7], "cage", 0, North);
    on.over([16.4, 18.4, 17.8, 19.6], "luggage", 0, North);
    on.set("duct", 0, [7.4, 0.5, 0.34], [20.0, 19.2, WALL - 0.36], North);
    on.hang("notices", 1, [1.0, 0.05, 0.7], vec2(20.4, 13.0), 1.4, South);
    on.hang("hooks", 0, [0.9, 0.2, 1.0], vec2(16.0, 15.4), 0.95, East);
    on.hang("sign_board", 3, [0.9, 0.04, 0.28], vec2(24.0, 16.8), 1.7, West);

    // The harbormaster's office.
    on.over([27.0, 13.9, 29.8, 14.8], "desk", 1, South);
    on.over([25.0, 13.3, 26.0, 14.0], "radio", 0, South);
    on.over([31.2, 17.6, 31.7, 19.7], "bookcase", 1, West);
    on.over([24.3, 18.8, 26.4, 19.6], "sofa", 1, North);
    on.lay("rug", 1, [26.2, 15.4, 30.6, 18.2], 0.02, South);
    on.set("lamp", 0, [0.32, 0.32, 0.44], [27.3, 14.14, 0.785], South);
    on.set("papers", 2, [0.8, 0.4, 0.02], [28.3, 14.3, 0.785], North);
    on.set("screen", 1, [0.46, 0.2, 0.42], [29.3, 14.3, 0.785], North);
    on.set("globe", 0, [0.28, 0.28, 0.4], [27.7, 14.1, 0.78], South);
    on.hang("chart", 0, [1.6, 0.05, 1.1], vec2(26.8, 20.0), 1.3, North);
    on.hang("wheel", 0, [1.0, 0.1, 1.0], vec2(25.1, 20.0), 1.3, North);
    on.hang("clock", 1, [0.34, 0.08, 0.34], vec2(30.4, 20.0), 1.9, North);
    on.hang("life_ring", 0, [0.62, 0.14, 0.62], vec2(32.0, 14.2), 1.6, West);
    on.windows("blind", 0, 13.0, South, &[(27.8, 3.6)]);

    // Round the terminal, and the floor over it.
    on.upper(&UPPER_PIER);
    on.hang("awning", 1, [3.4, 1.1, 0.6], vec2(10.6, 13.0), 2.5, North);
    on.hang("awning", 1, [3.4, 1.1, 0.6], vec2(14.4, 29.0), 2.5, South);
    for x in [8.4, 12.8, 25.0, 30.6] {
        on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(x, 13.0), 2.0, North);
    }
    for x in [4.7, 16.2, 25.5] {
        on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(x, 29.0), 2.0, South);
    }
    for x in [12.7, 20.7, 30.6] {
        on.hang("life_ring", 0, [0.7, 0.14, 0.7], vec2(x, 29.0), 1.2, South);
    }
    for (x, paint) in [(16.4, 0), (17.6, 4), (18.8, 2), (22.4, 5), (23.6, 3)] {
        on.hang("poster", paint, [0.9, 0.06, 1.3], vec2(x, 13.0), 0.95, North);
    }
    for x in [4.4, 20.6, 31.4] {
        on.hang("downpipe", 0, [0.11, 0.13, 3.5], vec2(x, 13.0), 0.0, North);
    }
    for x in [9.1, 31.5] {
        on.hang("downpipe", 0, [0.11, 0.13, 3.5], vec2(x, 29.0), 0.0, South);
    }
    for y in [18.4, 27.0] {
        on.hang("vent_box", 0, [0.9, 0.4, 0.62], vec2(32.0, y), 2.5, East);
    }
    on.hang("vent_box", 0, [0.9, 0.4, 0.62], vec2(4.0, 19.4), 2.5, West);
    on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(32.0, 25.7), 2.1, East);
    on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(4.0, 21.2), 2.1, West);
    on.over([0.4, 16.2, 1.5, 18.4], "dumpster", 1, East);
    on.hang("sacks", 0, [0.9, 0.34, 0.5], vec2(0.0, 19.2), 0.0, East);
    on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(0.0, 13.6), 0.0, East);
    for (y, long, tall) in [(24.6, 3.4, 2.5), (10.4, 2.4, 2.0)] {
        on.hang("ivy", y as u8, [long, 0.2, tall], vec2(0.0, y), 0.1, East);
    }
    on.over([32.6, 11.4, 34.6, 13.2], "skip", 1, South);

    // The road.
    for (x, long, paint) in [(3.0, 4.6, 2), (13.4, 4.4, 5), (25.0, 4.6, 1)] {
        on.over([x - 0.1, 1.1, x + long + 0.1, 3.25], "car", paint, South);
    }
    for (x, paint) in [(9.4, 6), (11.0, 1), (20.6, 4), (22.0, 2), (31.4, 3)] {
        on.hang("poster", paint, [0.9, 0.05, 1.3], vec2(x, 0.0), 0.9, South);
    }
    on.set("zebra", 0, [6.4, 2.6, 0.012], [10.6, 5.6, 0.0], East);
    for (x, y) in [(5.6, 7.0), (20.0, 4.4), (30.6, 7.4)] {
        on.set("manhole", 0, [0.8, 0.8, 0.012], [x, y, 0.0], South);
    }
    for x in [4.0, 17.0, 29.0] {
        on.set("drain", 0, [1.0, 0.4, 0.012], [x, 8.8, 0.0], South);
    }

    // The quay.
    on.over([4.4, 30.8, 7.4, 33.8], "kiosk", 0, East);
    on.over([11.0, 30.0, 13.0, 30.5], "bench", 2, South);
    on.over([26.0, 30.0, 28.0, 30.5], "bench", 2, South);
    on.over([22.4, 30.2, 23.2, 31.0], "luggage", 3, South);
    for k in 0..13 {
        let x = 2.6 + k as f32 * 5.1;
        on.over([x - 0.16, 35.35, x + 0.16, 35.67], "bollard", 0, South);
        if k % 3 == 1 {
            on.set("rope", 0, [0.56, 0.56, 0.12], [x + 0.62, 35.58, 0.0], South);
        }
    }
    on.over([17.0, 35.7, 19.0, 38.3], "gangway", 0, South);
    on.over([7.6, 38.2, 37.6, 46.8], "ferry", 0, South);
    // What the rules have hung on her sides is in her own.
    on.bare(|hung| hung.at.y > 38.0 && hung.at.x < 38.0 && matches!(hung.kind, Trim::Lamp | Trim::Paint(_)));
    on.over([56.4, 36.8, 63.0, 39.2], "boat", 0, South);

    // The yard: the crane, a forklift, and along the walls what no one has taken away.
    for (x, y) in [(43.0, 29.8), (43.0, 35.0), (53.0, 29.8), (53.0, 35.0)] {
        on.over([x - 0.3, y - 0.3, x + 0.3, y + 0.3], "crane_leg", 0, South);
    }
    for y in [29.8, 35.0] {
        on.over([42.4, y - 0.25, 53.6, y + 0.25], "crane_beam", 0, South);
    }
    on.over([47.5, 28.0, 48.5, 44.0], "crane_beam", 0, South);
    on.over([48.6, 30.6, 50.2, 32.4], "crane_cab", 0, South);
    on.over([54.0, 29.0, 54.6, 29.45], "control", 0, South);
    on.over([49.0, 26.8, 50.8, 27.9], "forklift", 0, South);
    for (x, y, paint) in [(65.05, 4.6, 0), (65.05, 5.3, 1), (65.05, 13.0, 2), (61.2, 14.2, 0), (62.0, 14.2, 1), (36.2, 25.2, 0)] {
        on.over([x, y, x + 0.62, y + 0.62], "drum", paint, South);
    }
    for (x, y, face) in [(55.0, 0.0, South), (56.4, 0.0, South), (46.4, 0.0, South)] {
        on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(x, y), 0.0, face);
    }
    on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(66.0, 24.4), 0.0, West);
    on.hang("sign_board", 3, [1.4, 0.05, 0.4], vec2(50.0, 12.2), 1.6, West);
    on.hang("wall_lamp", 0, [0.28, 0.28, 0.48], vec2(50.0, 9.0), 2.3, West);
    on.hang("wall_lamp", 0, [0.28, 0.28, 0.48], vec2(58.0, 14.0), 2.6, South);
    on.hang("vent_box", 0, [0.9, 0.4, 0.62], vec2(61.6, 14.0), 2.4, South);
    on.hang("sign_board", 1, [2.2, 0.05, 0.5], vec2(58.0, 14.0), 2.95, South);
    for y in [6.0, 12.6] {
        on.hang("downpipe", 0, [0.11, 0.13, 3.4], vec2(50.0, y), 0.0, West);
    }

    // The customs shed.
    on.over([59.8, 4.2, 61.2, 5.2], "safe", 0, South);
    on.over([51.0, 11.8, 52.6, 13.2], "rack", 0, North);
    on.over([55.4, 3.4, 58.0, 4.0], "rack", 0, South);
    on.hang("leaning", 0, [1.4, 0.26, 1.0], vec2(64.0, 5.0), 0.0, West);
    on.hang("leaning", 1, [0.9, 0.26, 1.1], vec2(62.6, 3.0), 0.0, South);
    on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(61.0, 14.0), 0.0, North);
    on.hang("notices", 0, [1.3, 0.05, 0.9], vec2(50.0, 7.6), 1.2, East);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(55.6, 14.0), 0.8, North);
    on.set("pipes", 0, [13.2, 0.2, 0.5], [57.0, 3.3, WALL - 0.9], South);
}
