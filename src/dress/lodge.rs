//! What Kestrel Lodge is dressed in.

use engine::prelude::*;

use super::Dresser;
use super::Face::{East, North, South, West};
use crate::lodge::TREES;
use crate::place::{Room, Trim};

pub fn dress(on: &mut Dresser) {
    on.pictures("picture", false);
    on.lamps(|room| match room {
        Room::Kitchen => ("pendants", 0, 0.7),
        Room::LiftHouse => ("strip", 0, 0.14),
        Room::Suite | Room::Library => ("lanterns", 0, 0.8),
        _ => ("lanterns", 0, 0.9),
    });

    // The great room.
    on.over([32.0, 10.15, 35.8, 11.2], "fireplace", 0, South);
    on.bare(|hung| matches!(hung.kind, Trim::Paint(0x1a_12_10) | Trim::Carpet));
    on.lay("rug", 4, [30.9, 12.4, 36.9, 16.8], 0.02, South);
    for (x, y) in [(23.4, 14.0), (23.4, 19.4), (32.6, 19.4)] {
        on.over([x - 0.3, y - 0.3, x + 0.3, y + 0.3], "post", 0, South);
    }
    on.over([31.2, 13.8, 31.9, 16.0], "sofa", 3, East);
    on.over([35.8, 13.8, 36.5, 16.0], "sofa", 3, West);
    on.over([33.2, 14.6, 34.6, 15.4], "coffee_table", 0, South);
    on.over([20.0, 11.4, 21.0, 13.0], "sofa", 4, East);
    on.over([19.2, 20.4, 21.6, 21.2], "sideboard", 0, North);
    on.over([36.2, 20.5, 37.0, 21.3], "sculpture", 3, West);
    on.set("lamp", 1, [0.34, 0.34, 0.5], [19.5, 20.8, 0.95], North);
    on.set("glasses", 0, [0.7, 0.3, 0.26], [20.5, 20.8, 0.95], North);
    on.set("vase", 1, [0.4, 0.4, 0.6], [21.3, 20.8, 0.95], North);
    on.set("trophy", 0, [1.3, 0.5, 1.0], [33.9, 11.28, 2.2], South);
    on.set("clock", 2, [0.3, 0.1, 0.3], [33.1, 11.2, 1.41], South);
    on.set("vase", 2, [0.24, 0.24, 0.34], [35.0, 11.14, 1.4], South);
    on.lay("rug", 2, [24.6, 15.0, 30.0, 18.2], 0.02, South);
    on.hang("trophy", 0, [1.1, 0.44, 0.9], vec2(24.9, 10.0), 2.0, South);
    on.hang("skis", 0, [1.0, 0.1, 1.9], vec2(30.6, 10.0), 1.0, South);
    on.hang("snowshoes", 0, [0.9, 0.08, 0.8], vec2(23.6, 22.0), 1.5, North);
    on.hang("skis", 1, [1.0, 0.1, 1.9], vec2(33.2, 22.0), 1.0, North);
    on.windows("drapes", 0, 10.0, South, &[(21.7, 3.4)]);
    on.set("mat", 0, [2.2, 0.9, 0.02], [28.0, 10.8, 0.015], South);

    // The dining room.
    on.over([13.7, 12.4, 14.3, 17.6], "counter", 0, East);
    on.over([10.2, 12.6, 10.7, 17.4], "bar_shelf", 0, East);
    on.set("glasses", 1, [1.2, 0.3, 0.28], [14.0, 16.5, 1.12], East);
    on.set("lamp", 2, [0.28, 0.28, 0.42], [14.0, 12.8, 1.12], East);
    for y in [13.2, 14.1, 15.9, 16.8] {
        on.set("stool", 0, [0.34, 0.34, 0.76], [14.48, y, 0.0], East);
    }
    for (k, (x, y)) in [(16.0, 19.4), (12.4, 19.8), (16.4, 11.4)].into_iter().enumerate() {
        on.over([x - 0.5, y - 0.5, x + 0.5, y + 0.5], "table", 1, South);
        on.set("chairs", 1, [1.0, 1.0, 0.76], [x, y, 0.0], South);
        if k > 0 {
            on.set("places", 0, [0.9, 0.9, 0.3], [x, y, 0.76], South);
        }
    }
    on.lay("rug", 3, [15.0, 18.4, 17.0, 20.4], 0.02, South);
    on.windows("drapes", 2, 10.0, South, &[(14.0, 4.0)]);
    on.hang("trophy", 0, [1.0, 0.4, 0.8], vec2(15.6, 22.0), 2.0, North);
    on.hang("sconce", 1, [0.24, 0.2, 0.4], vec2(10.0, 19.8), 1.8, East);
    on.hang("sconce", 1, [0.24, 0.2, 0.4], vec2(18.0, 13.4), 1.8, West);

    // The library.
    on.over([45.2, 10.4, 45.8, 13.6], "bookcase", 0, West);
    on.over([45.2, 17.4, 45.8, 21.6], "bookcase", 0, West);
    on.over([38.2, 18.6, 38.7, 21.6], "bookcase", 1, East);
    on.over([41.0, 13.4, 42.4, 16.6], "table", 1, East);
    on.set("chairs", 1, [3.2, 1.4, 0.76], [41.7, 15.0, 0.0], East);
    on.set("pile", 2, [0.32, 0.24, 0.2], [41.5, 13.8, 0.76], East);
    on.set("lamp", 0, [0.34, 0.34, 0.48], [41.9, 13.74, 0.76], East);
    on.set("globe", 0, [0.34, 0.34, 0.46], [41.8, 16.2, 0.76], South);
    on.set("papers", 3, [0.6, 0.4, 0.02], [41.4, 16.0, 0.76], East);
    on.lay("rug", 0, [39.6, 12.2, 43.8, 17.8], 0.02, South);
    on.windows("drapes", 3, 46.0, West, &[(15.5, 3.0)]);
    on.hang("sconce", 1, [0.24, 0.2, 0.4], vec2(40.0, 10.0), 1.8, South);
    on.hang("sconce", 1, [0.24, 0.2, 0.4], vec2(44.8, 10.0), 1.8, South);
    on.hang("clock", 2, [0.4, 0.09, 0.4], vec2(44.0, 22.0), 1.9, North);

    // The reception.
    on.over([30.2, 23.4, 33.4, 24.2], "reception", 1, South);
    on.over([22.3, 23.0, 22.9, 26.0], "bench", 0, East);
    on.over([23.0, 30.6, 23.9, 31.5], "plant", 1, South);
    on.lay("runner", 0, [26.9, 24.4, 29.1, 31.6], 0.02, South);
    on.set("mat", 0, [2.2, 0.8, 0.02], [28.0, 31.3, 0.035], South);
    on.hang("keys", 0, [1.3, 0.08, 0.8], vec2(32.2, 22.0), 1.3, South);
    on.hang("skis", 2, [1.0, 0.1, 1.9], vec2(22.0, 24.0), 1.0, East);
    on.hang("skis", 0, [1.0, 0.1, 1.9], vec2(22.0, 25.2), 1.0, East);
    on.hang("chart", 1, [1.5, 0.05, 1.1], vec2(34.0, 29.0), 1.3, West);
    on.windows("drapes", 0, 32.0, North, &[(24.5, 2.2), (31.5, 2.2)]);
    on.set("umbrella_stand", 0, [0.28, 0.28, 0.8], [26.3, 31.66, 0.0], North);
    on.hang("sign_board", 2, [1.4, 0.05, 0.32], vec2(28.0, 22.0), 2.86, South);

    // The kitchen.
    on.over([13.0, 26.2, 18.4, 27.6], "range", 0, South);
    on.over([18.6, 22.2, 20.2, 22.85], "lockers", 1, South);
    on.over([11.0, 28.8, 11.7, 31.4], "fridge", 0, East);
    on.over([20.6, 29.6, 21.7, 31.2], "freezer", 0, West);
    on.set("pots", 0, [3.4, 0.4, 0.7], [15.7, 26.9, 2.24], South);
    on.hang("wall_shelf", 0, [2.0, 0.28, 0.7], vec2(14.6, 22.0), 1.6, South);
    on.hang("wall_shelf", 1, [2.2, 0.28, 0.7], vec2(18.0, 32.0), 1.6, North);
    on.hang("clock", 0, [0.36, 0.08, 0.36], vec2(22.0, 25.0), 2.1, West);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(10.0, 27.2), 0.8, East);
    on.hang("hooks", 1, [0.9, 0.2, 1.0], vec2(10.0, 24.4), 0.95, East);
    on.windows("blind", 0, 32.0, North, &[(14.2, 2.4)]);

    // The suite.
    on.over([36.0, 23.0, 38.2, 25.4], "bed", 0, South);
    on.over([39.4, 30.2, 42.4, 31.2], "desk", 1, South);
    on.over([34.3, 30.4, 35.8, 31.4], "wardrobe", 0, North);
    on.over([43.8, 22.6, 45.4, 23.4], "sofa", 0, South);
    on.over([43.2, 31.38, 45.2, 31.84], "sideboard", 0, North);
    on.over([45.38, 24.0, 45.84, 25.4], "bookcase", 0, West);
    for x in [35.1, 38.45] {
        on.over([x, 22.2, x + 0.65, 22.7], "sideboard", 0, South);
        on.set("lamp", 1, [0.26, 0.26, 0.38], [x + 0.32, 22.42, 0.5], South);
    }
    on.set("vase", 0, [0.36, 0.36, 0.56], [43.7, 31.6, 0.85], North);
    on.set("pile", 3, [0.3, 0.22, 0.16], [44.7, 31.6, 0.85], North);
    on.lay("rug", 2, [38.9, 24.6, 44.4, 28.4], 0.026, South);
    on.set("lamp", 1, [0.32, 0.32, 0.46], [42.1, 30.7, 0.785], North);
    on.set("papers", 1, [0.6, 0.36, 0.02], [39.8, 30.6, 0.785], North);
    on.windows("drapes", 0, 32.0, North, &[(39.5, 3.0)]);
    on.hang("trophy", 0, [1.0, 0.4, 0.8], vec2(46.0, 26.2), 2.0, West);
    on.hang("hooks", 0, [0.9, 0.2, 1.0], vec2(34.0, 28.4), 0.95, East);

    // The terrace, over the valley.
    on.over([13.0, 4.4, 16.6, 7.6], "tub", 0, South);
    on.bare(|hung| hung.kind == Trim::Paint(0x58_a8_b8));
    on.over([11.2, 8.2, 12.8, 9.3], "chest", 0, South);
    for (k, x) in [21.0, 23.4, 31.0].into_iter().enumerate() {
        on.over([x, 4.6, x + 0.8, 6.4], "lounger", k as u8, North);
    }
    for x in [26.0, 29.6] {
        on.over([x - 0.45, 8.6, x + 0.45, 9.5], "planter_snow", 0, South);
    }
    on.over([39.8, 4.6, 40.5, 7.9], "woodpile", 0, East);
    on.set("garland", 0, [16.0, 0.1, 0.8], [26.0, 5.06, 3.0], South);
    for x in 0..5 {
        on.set("snowcap", 0, [12.3, 0.5, 0.12], [6.2 + x as f32 * 12.4, 3.12, 0.6], South);
    }
    for x in [17.4, 25.6, 30.4, 38.6] {
        on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(x, 10.0), 1.9, North);
    }
    on.hang("snowshoes", 0, [0.9, 0.08, 0.8], vec2(24.6, 10.0), 1.4, North);
    on.hang("skis", 2, [1.0, 0.1, 1.9], vec2(32.0, 10.0), 0.6, North);
    on.hang("skis", 1, [1.0, 0.1, 1.9], vec2(33.4, 10.0), 0.6, North);

    // The outside of the lodge.
    for (x, y) in [(9.9, 9.9), (46.1, 9.9), (9.9, 32.1), (46.1, 32.1)] {
        on.set("log_ends", 0, [0.46, 0.46, 2.76], [x, y, 0.0], South);
    }
    for y in [8.85, 33.15] {
        for x in [16.0, 28.0, 40.0] {
            on.set("eaves", 0, [12.0, 0.2, 0.06], [x, y, 3.13], South);
        }
    }
    on.hang("shutters", 1, [2.4, 0.05, 1.55], vec2(14.2, 32.0), 0.76, South);
    on.hang("shutters", 1, [3.0, 0.05, 1.55], vec2(39.5, 32.0), 0.76, South);
    on.hang("shutters", 1, [4.0, 0.05, 1.55], vec2(14.0, 10.0), 0.76, North);
    on.hang("shutters", 1, [4.0, 0.05, 1.55], vec2(10.0, 15.4), 0.76, West);
    on.hang("shutters", 1, [3.0, 0.05, 1.55], vec2(46.0, 15.5), 0.76, East);
    for x in [26.2, 29.8, 35.4, 43.0, 18.4] {
        on.hang("wall_lamp", 0, [0.26, 0.26, 0.46], vec2(x, 32.0), 1.95, South);
    }
    on.hang("skis", 0, [1.0, 0.1, 1.9], vec2(20.4, 32.0), 0.4, South);
    on.hang("skis", 1, [1.0, 0.1, 1.9], vec2(21.6, 32.0), 0.4, South);
    on.hang("snowshoes", 0, [0.9, 0.08, 0.8], vec2(34.0, 32.0), 1.3, South);
    on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(10.0, 24.8), 1.9, West);
    on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(46.0, 28.0), 1.9, East);
    on.hang("vent_box", 0, [0.9, 0.4, 0.62], vec2(46.0, 24.6), 2.4, East);

    // The pines.
    for (k, at) in TREES.into_iter().enumerate() {
        on.over([at.x - 0.25, at.y - 0.25, at.x + 0.25, at.y + 0.25], "trunk", k as u8 % 2, South);
    }
    on.over([0.3, 19.8, 1.7, 21.6], "woodshed", 0, East);

    // The pad, the yard and the house of the cable car.
    on.over([47.0, 6.2, 47.9, 7.1], "drum", 1, South);
    on.over([56.4, 24.8, 60.4, 27.2], "snowcat", 0, South);
    on.hang("wall_lamp", 0, [0.28, 0.28, 0.48], vec2(50.0, 15.4), 2.3, West);
    on.hang("wall_lamp", 0, [0.28, 0.28, 0.48], vec2(53.4, 22.0), 2.3, South);
    on.hang("sign_board", 3, [1.6, 0.05, 0.4], vec2(54.8, 22.0), 2.5, South);
    on.hang("vent_box", 0, [0.9, 0.4, 0.62], vec2(51.6, 22.0), 2.4, South);
    on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(50.0, 20.0), 0.0, West);
    on.over([56.6, 12.4, 57.8, 13.4], "safe", 0, South);
    on.over([58.6, 12.4, 59.6, 14.0], "rack", 0, West);
    on.set("bullwheel", 0, [2.8, 2.8, 0.5], [53.9, 14.8, 2.76], South);
    on.hang("monitors", 0, [0.9, 0.16, 0.7], vec2(50.0, 13.6), 1.3, East);
    on.hang("notices", 0, [1.3, 0.05, 0.9], vec2(60.0, 20.4), 1.2, West);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(56.2, 22.0), 0.8, North);
    on.set("pipes", 0, [9.2, 0.2, 0.5], [55.0, 21.72, 2.7], North);

    // The drive.
    for (x, long, paint) in [(5.4, 4.6, 0), (16.0, 4.4, 4), (42.0, 4.6, 1)] {
        on.over([x - 0.1, 40.5, x + long + 0.1, 42.65], "snowy_car", paint, South);
    }
    for x in [24.6, 30.4] {
        on.over([x, 32.9, x + 1.0, 33.9], "planter_snow", 0, South);
    }
    on.over([48.6, 34.0, 51.4, 35.4], "sledge", 0, South);
    on.over([0.4, 43.0, 1.4, 44.8], "woodpile", 1, East);
}
