//! The menu Esc opens, on a sheet of the book in the game's own letters. What it does is
//! the engine's, and so are its `Controls`, dressed in the colors of [`LOOK`].

use engine::prelude::*;

use crate::World;
use crate::hud::{FADED, INK, PRINT, STAMP, sheet};
use crate::letters::{PRINTED, TITLE};

/// How high the sheet is.
const TALL: f32 = 268.0;
/// Where the words of the sheet begin and end.
const LEFT: f32 = 28.0;
const RIGHT: f32 = 252.0;

pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Smooth,
    back: 0x14_18_1f,
    row: 0x1d_22_2c,
    chosen: 0x1f_4c_3c,
    edge: 0xf0_b0_40,
    ink: 0xf0_e8_d8,
    dim: 0xa8_a4_9a,
    warn: 0xf0_b0_40,
    rows: Some(MenuRows { at: (22.0, 88.0), wide: 236.0, pitch: 24.0, gap: 2.0, foot: 262.0 }),
};

pub fn draw(world: &World, menu: &MenuView, d: &mut DrawList) {
    sheet(d, TALL);
    // The page they are on, or the room.
    let name = if world.phase == crate::Phase::On { world.page().name } else { "THE LEDGER" };
    PRINTED.print(d, vec2(LEFT, 32.0), name, FADED, "menu");
    let title = menu.title.to_uppercase();
    if TITLE.wide(&title) <= RIGHT - LEFT {
        TITLE.print(d, vec2(LEFT, 48.0), title, PRINT, "menu");
    } else {
        // Who paused it can be a long name.
        for (k, line) in PRINTED.wrap(&menu.title, RIGHT - LEFT).iter().take(2).enumerate() {
            PRINTED.print(d, vec2(LEFT, 50.0 + k as f32 * PRINTED.pitch), line, PRINT, "menu");
        }
    }
    let mut foot = 0.0f32;
    for row in &menu.rows {
        let [x, y, w, h] = row.at;
        foot = foot.max(y + h);
        if row.chosen {
            d.rect(Rect::new(x, y, w, h), Color::hex(LOOK.chosen)).tag("menu", 0);
        }
        let ink = if row.chosen { INK } else { PRINT };
        let at = y + (h - 7.0) / 2.0;
        PRINTED.print(d, vec2(LEFT, at), &row.words, ink, "menu");
        if let Some(value) = &row.value {
            let value = if row.chosen { format!("< {value} >") } else { value.clone() };
            PRINTED.print(d, vec2(RIGHT - PRINTED.wide(&value), at), value, ink, "menu");
        }
    }
    if let Some((note, _)) = &menu.note {
        for (k, line) in PRINTED.wrap(note, RIGHT - LEFT).iter().take(2).enumerate() {
            PRINTED.print(d, vec2(LEFT, foot + 6.0 + k as f32 * PRINTED.pitch), line, STAMP, "menu");
        }
    }
}
