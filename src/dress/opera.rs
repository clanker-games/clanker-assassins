//! What the Meridian is dressed in, floor by floor.

use engine::prelude::*;

use super::Dresser;
use super::Face::{East, North, South, West};
use crate::opera::{BOARDS, FIRST, SECOND, TOP};
use crate::place::Room;

pub fn dress(on: &mut Dresser) {
    on.lamps(|room| match room {
        Room::Lobby | Room::CrushBar => ("lanterns", 1, 0.9),
        Room::Circle | Room::Stalls | Room::Manager | Room::Smoking | Room::Dressing => ("lanterns", 1, 0.6),
        _ => ("strip", 0, 0.14),
    });
    on.runners(1);
    on.on_floor(0.0);
    street(on);
    on.on_floor(BOARDS);
    stage(on);
    on.on_floor(FIRST);
    first(on);
    on.on_floor(SECOND);
    second(on);
    on.on_floor(TOP);
    for x in [31.0, 50.0] {
        on.over([x, 14.0, x + 3.0, 16.0], "chimney", 0, South);
    }
    for x in [30.0, 52.0] {
        on.over([x, 31.0, x + 2.4, 32.4], "generator", 0, South);
    }
    on.on_floor(0.0);
    outside(on);
}

fn street(on: &mut Dresser) {
    // The lobby.
    on.over([40.0, 39.6, 44.0, 40.4], "reception", 0, South);
    for x in [28.0, 36.0, 48.0, 56.0] {
        on.over([x - 0.35, 42.65, x + 0.35, 43.35], "column", 0, South);
    }
    for x in [26.0, 55.0] {
        on.over([x, 38.3, x + 3.0, 38.8], "bench", 0, South);
    }
    for (k, [x, y]) in [[15.0, 39.0], [68.4, 39.0], [34.2, 47.0], [49.2, 47.0]].into_iter().enumerate() {
        on.over([x, y, x + 0.62, y + 0.62], "plant", 3 + k as u8 % 2, South);
    }
    for (x, paint) in [(20.6, 0), (28.6, 3), (36.0, 1), (47.6, 4), (56.0, 2), (63.6, 5)] {
        on.hang("poster", paint, [0.9, 0.06, 1.3], vec2(x, 38.0), 1.05, South);
    }
    for x in [30.2, 33.8, 50.2, 53.8] {
        on.hang("sconce", 0, [0.24, 0.2, 0.4], vec2(x, 38.0), 1.9, South);
    }
    on.windows("drapes", 0, 48.0, North, &[(18.5, 3.0), (25.5, 3.0), (31.5, 3.0), (52.5, 3.0), (58.5, 3.0), (65.5, 3.0)]);

    // The house, and what frames the stage.
    for k in 0..6 {
        let y = 25.2 + 1.55 * k as f32;
        for (from, to) in [(28.4, 40.6), (43.4, 55.6)] {
            on.over([from, y, to, y + 0.55], "stalls", 0, North);
        }
    }
    for (from, to) in [(31.0, 33.0), (34.2, 49.8), (51.0, 53.0)] {
        on.over([from, 22.45, to, 22.75], "apron", 0, South);
    }
    for x in [31.0, 36.5, 47.5, 53.0] {
        for y in [14.0, 17.4, 20.6] {
            on.over([x - 0.1, y - 0.1, x + 0.1, y + 0.1], "prop", 0, South);
        }
    }
    for x in [31.0, 52.0] {
        on.over([x, 22.9, x + 1.0, 23.1], "velvet", 0, South);
    }
    on.set("pelmet", 0, [22.0, 0.3, 1.2], [42.0, 23.0, 6.6], South);
    on.set("chandelier", 0, [3.6, 3.6, 2.6], [42.0, 31.4, 9.1], South);

    // The wardrobe, the strongroom and the box office.
    for (k, y) in [14.8, 18.2].into_iter().enumerate() {
        on.over([15.4, y, 20.2, y + 0.7], "costumes", k as u8, South);
    }
    on.over([17.2, 10.2, 18.8, 10.8], "lockers", 0, South);
    on.hang("wall_shelf", 1, [1.8, 0.3, 0.7], vec2(15.6, 22.0), 1.8, North);
    on.over([15.6, 22.2, 17.2, 23.1], "safe", 0, South);
    on.over([19.6, 22.3, 21.6, 22.9], "lockers", 0, South);
    on.over([18.6, 27.0, 20.2, 28.2], "table", 0, South);
    on.set("cards", 0, [1.3, 0.8, 0.1], [19.4, 27.6, 0.78], South);
    on.over([14.3, 26.2, 14.8, 29.4], "rack", 1, East);
    on.over([14.6, 36.6, 16.4, 37.3], "sideboard", 0, North);
    on.over([16.0, 32.0, 18.6, 32.9], "desk", 1, South);
    on.over([20.9, 30.4, 21.7, 33.6], "bookcase", 0, West);
    on.set("screen", 1, [0.46, 0.2, 0.42], [17.0, 32.4, 0.785], North);
    on.set("papers", 1, [0.6, 0.36, 0.02], [18.0, 32.4, 0.785], South);
    on.hang("notices", 0, [1.3, 0.05, 0.9], vec2(19.8, 30.0), 1.2, South);

    // The workshop and the green room.
    on.over([64.4, 13.4, 67.4, 14.6], "table", 1, South);
    on.over([62.6, 17.4, 63.4, 21.0], "rack", 0, East);
    on.hang("leaning", 1, [1.0, 0.26, 1.2], vec2(70.0, 15.4), 0.0, West);
    on.over([64.4, 29.4, 67.4, 30.4], "bench", 0, South);
    on.over([64.8, 31.4, 67.0, 32.2], "coffee_table", 0, South);
    on.over([68.4, 24.6, 69.6, 25.8], "hamper", 0, South);
    on.over([62.4, 25.0, 63.2, 28.6], "counter", 0, East);
    on.set("glasses", 0, [0.7, 0.3, 0.26], [62.9, 27.6, 1.0], East);
    on.hang("clock", 1, [0.36, 0.08, 0.36], vec2(66.0, 38.0), 2.0, North);

    // Behind the stage.
    on.over([45.0, 10.4, 47.4, 11.0], "flat", 1, South);
    on.over([59.4, 19.4, 61.6, 20.4], "dimmer", 0, South);
    on.hang("extinguisher", 0, [0.2, 0.2, 0.56], vec2(30.0, 22.6), 0.8, North);
    on.hang("hooks", 0, [0.9, 0.2, 1.0], vec2(56.6, 22.6), 0.95, North);
}

fn stage(on: &mut Dresser) {
    for (k, [x0, x1, y]) in [[30.6, 34.4, 13.6], [37.0, 41.4, 13.2], [43.0, 47.0, 13.2], [49.6, 53.4, 13.6], [29.4, 31.0, 17.2], [53.0, 54.6, 17.2]].into_iter().enumerate() {
        on.over([x0, y, x1, y + 0.12], "flat", k as u8, South);
    }
    on.over([45.4, 15.6, 46.3, 16.5], "throne", 0, South);
}

fn first(on: &mut Dresser) {
    // The bar.
    on.over([36.0, 40.6, 48.0, 41.3], "counter", 0, South);
    on.over([38.0, 38.2, 46.0, 38.7], "bar_shelf", 0, South);
    on.set("glasses", 1, [0.84, 0.3, 0.28], [45.0, 40.95, 1.12], South);
    on.set("lamp", 0, [0.3, 0.3, 0.46], [39.2, 40.95, 1.12], South);
    on.set("lamp", 0, [0.3, 0.3, 0.46], [47.4, 40.95, 1.12], South);
    for x in [40.6, 42.0, 43.4] {
        on.set("stool", 0, [0.34, 0.34, 0.76], [x, 41.46, 0.0], South);
    }
    for [x, y] in [[28.6, 43.0], [32.4, 45.2], [52.4, 45.2], [56.0, 43.0]] {
        on.over([x - 0.35, y - 0.35, x + 0.35, y + 0.35], "bistro", 0, South);
    }
    for x in [36.0, 48.0] {
        on.over([x - 0.3, 44.9, x + 0.3, 45.5], "column", 0, South);
    }
    for (k, x) in [21.4, 28.6, 53.4, 62.6].into_iter().enumerate() {
        on.hang("picture", 3 + k as u8 * 4, [1.6, 0.07, 1.1], vec2(x, 38.0), 1.3, South);
    }
    for x in [32.2, 36.4, 47.6, 51.8] {
        on.hang("sconce", 0, [0.24, 0.2, 0.4], vec2(x, 38.0), 1.9, South);
    }
    on.windows("drapes", 0, 48.0, North, &[(18.5, 3.0), (25.5, 3.0), (31.5, 3.0), (52.5, 3.0), (58.5, 3.0), (65.5, 3.0)]);

    // The circle and the boxes.
    for (from, to) in [(31.4, 40.8), (43.2, 52.6)] {
        for y in [32.6, 34.4] {
            on.over([from, y, to, y + 0.55], "stalls", 0, North);
        }
    }
    for y in [27.0, 28.6] {
        on.over([27.2, y, 27.8, y + 0.6], "stalls", 0, East);
        on.over([56.2, y, 56.8, y + 0.6], "stalls", 0, West);
    }

    // The manager's, the smoking room and the rehearsal room.
    on.over([15.6, 25.4, 16.6, 28.0], "desk", 0, West);
    on.set("lamp", 0, [0.34, 0.34, 0.46], [16.0, 25.8, 0.785], West);
    on.set("papers", 0, [0.7, 0.36, 0.02], [16.1, 26.8, 0.785], East);
    on.over([14.4, 29.6, 15.6, 30.8], "wardrobe", 0, East);
    on.over([17.6, 22.3, 21.0, 22.8], "bookcase", 0, South);
    on.over([18.6, 28.8, 20.6, 29.7], "sofa", 4, North);
    on.lay("rug", 0, [16.9, 24.6, 20.6, 28.2], 0.02, South);
    on.windows("drapes", 3, 14.0, East, &[(26.8, 2.4), (34.6, 2.4)]);
    for y in [32.0, 36.0] {
        on.over([15.0, y, 16.0, y + 1.0], "sofa", 2, East);
    }
    on.over([17.2, 33.8, 18.4, 35.0], "coffee_table", 0, South);
    on.lay("rug", 1, [16.4, 32.6, 19.6, 36.2], 0.02, East);
    on.hang("picture", 9, [1.6, 0.07, 1.1], vec2(16.2, 38.0), 1.3, North);
    on.over([16.2, 12.0, 18.2, 13.6], "piano", 0, South);
    on.set("stool", 0, [0.34, 0.34, 0.5], [17.2, 13.84, 0.0], South);
    on.over([14.4, 20.4, 15.8, 21.6], "costumes", 2, South);
    on.hang("mirror", 0, [3.2, 0.08, 1.9], vec2(18.6, 22.0), 0.4, North);

    // The costumes and the star's own room.
    for (k, y) in [11.8, 14.0, 19.4, 21.6].into_iter().enumerate() {
        on.over([63.6, y, 68.4, y + 0.7], "costumes", k as u8 % 2, South);
    }
    on.over([26.75, 9.9, 26.85, 11.7], "velvet", 0, East);
    on.over([72.3, 25.0, 72.4, 33.4], "velvet", 1, East);
    on.over([70.2, 24.9, 72.4, 25.0], "velvet", 1, North);
    on.over([62.3, 32.0, 63.2, 34.4], "sideboard", 0, East);
    on.hang("mirror", 0, [2.2, 0.08, 1.2], vec2(62.0, 33.2), 0.9, East);
    on.set("vase", 1, [0.3, 0.3, 0.5], [62.7, 34.1, 0.78], East);
    on.over([68.6, 31.4, 69.6, 33.8], "sofa", 3, West);
    on.over([63.0, 36.9, 65.0, 37.5], "costumes", 3, North);
    on.lay("rug", 2, [64.6, 29.8, 67.6, 33.8], 0.02, South);
    on.windows("drapes", 0, 70.0, West, &[(28.6, 2.4)]);
    on.over([22.4, 36.6, 23.7, 37.7], "wardrobe", 0, North);
}

fn second(on: &mut Dresser) {
    for [x0, y0, x1, y1] in [[17.0, 13.0, 18.6, 14.6], [16.4, 27.0, 18.0, 28.0], [65.4, 16.0, 67.0, 17.6], [66.0, 30.0, 67.6, 31.0], [28.0, 42.0, 30.4, 43.2], [53.6, 42.0, 56.0, 43.2]] {
        on.over([x0, y0, x1, y1], "chimney", 0, South);
    }
}

fn outside(on: &mut Dresser) {
    // The square.
    for x in [35.5, 39.9, 44.1, 48.5] {
        on.over([x - 0.3, 50.3, x + 0.3, 50.9], "column", 0, South);
    }
    for (x, long, paint) in [(6.0, 4.6, 0), (28.0, 4.4, 4), (52.0, 4.6, 1)] {
        on.over([x - 0.1, 57.2, x + long + 0.1, 59.6], "car", paint, South);
    }
    on.over([70.5, 54.8, 77.2, 57.3], "van", 0, East);
    for x in [18.0, 27.0, 56.0, 65.0] {
        on.over([x, 49.0, x + 1.4, 50.0], "trough", 0, South);
    }
    for x in [32.0, 37.0, 46.4, 51.4] {
        on.over([x, 53.4, x + 0.6, 54.0], "block", 0, South);
    }
    for (x, paint) in [(22.0, 0), (28.4, 3), (55.6, 4), (62.0, 1)] {
        on.hang("poster", paint, [0.8, 0.06, 1.2], vec2(x, 48.0), 0.95, South);
    }
    for x in [36.2, 40.05, 43.95, 47.8] {
        on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(x, 48.0), 1.9, South);
    }
    for (x, paint) in [(15.6, 0), (22.0, 1), (62.0, 1), (68.4, 0)] {
        on.hang("banner", paint, [0.9, 0.06, 2.1], vec2(x, 48.0), FIRST + 0.7, South);
    }
    for (x, y) in [(18.0, 60.2), (42.0, 57.0), (64.0, 60.0), (10.0, 6.0), (62.0, 6.4)] {
        on.set("manhole", 0, [0.8, 0.8, 0.012], [x, y, 0.0], South);
    }

    // The alley, the dock and the court.
    on.over([1.8, 16.2, 4.2, 17.8], "dumpster", 0, South);
    on.over([10.6, 32.0, 13.7, 36.6], "shed", 0, West);
    on.over([15.9, 3.1, 22.6, 5.4], "van", 0, East);
    on.over([53.0, 2.0, 57.0, 2.6], "flat", 2, South);
    on.over([79.6, 20.8, 83.4, 23.2], "skip", 0, South);
    on.over([70.3, 30.4, 70.8, 32.0], "bench", 2, East);
    on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(70.0, 27.2), 2.0, East);
    on.hang("sign_board", 3, [1.0, 0.04, 0.3], vec2(70.0, 26.2), 2.2, East);
    on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(31.2, 10.0), 2.0, North);
    on.hang("wall_lamp", 0, [0.24, 0.24, 0.42], vec2(35.8, 10.0), 2.0, North);
    on.hang("pallet_up", 0, [1.2, 0.28, 1.2], vec2(54.0, 10.0), 0.0, North);
    on.hang("vent_box", 0, [0.9, 0.4, 0.62], vec2(28.0, 10.0), 2.4, North);
    for (y, paint) in [(20.0, 2), (29.0, 5), (44.0, 1)] {
        on.hang("poster", paint, [0.9, 0.05, 1.3], vec2(0.0, y), 0.9, East);
    }
}
