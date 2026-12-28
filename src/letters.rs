//! What the game is written in: smooth letters, each an outline that is filled, so they
//! are sharp at whatever size the window has. The owner, on 2026-12-28: "pixel art font
//! doesnt really make sense for htis game".
//!
//! `scripts/letters.py` makes the outlines from the fonts. A [`Hand`] is one of them at a
//! size, for one use: [`SAID`] over the scene, [`PRINTED`] on paper, [`TITLE`] and
//! [`HUGE`]. Letters are as wide as they are, so a line is measured with [`Hand::wide`]
//! and broken with [`Hand::wrap`], never by how many letters it has.
//!
//! A button in a line, `{use}`, is drawn on a key. Its name is the player's own, which
//! only the engine knows as it draws, in the engine's letters.

use engine::buttons::{Align, LOOK, Look};
use engine::prelude::*;

use crate::World;

mod barlow;
mod barlow_title;
mod courier;
mod figtree_bold;
mod figtree_semi;

pub struct Letter {
    /// From this letter to the next, in the font's units.
    wide: i32,
    /// Closed, y down from the foot of the line, and the same a little fatter.
    ink: &'static [(i16, i16)],
    shade: &'static [(i16, i16)],
}

pub struct Face {
    /// The units of a size.
    em: i32,
    /// How high a capital is.
    cap: i32,
    /// From the space to `~`.
    letters: &'static [Letter],
    /// Two letters that stand nearer than they are wide, and by how much.
    pairs: &'static [(u8, u8, i32)],
}

impl Face {
    fn letter(&self, letter: u8) -> &'static Letter {
        &self.letters[usize::from(if (b' '..=b'~').contains(&letter) { letter } else { b'?' }) - 32]
    }

    /// From one letter to the next, in units.
    fn step(&self, letter: u8, next: Option<u8>) -> i32 {
        let nearer = next.and_then(|next| self.pairs.binary_search_by_key(&(letter, next), |&(a, b, _)| (a, b)).ok());
        self.letter(letter).wide + nearer.map_or(0, |at| self.pairs[at].2)
    }
}

/// A face at a size, for a use.
pub struct Hand {
    face: &'static Face,
    size: f32,
    /// From the top of its line to the middle of a capital.
    middle: f32,
    /// From a line to the next of the same words.
    pub pitch: f32,
}

const fn hand(face: &'static Face, size: f32, middle: f32, pitch: f32) -> Hand {
    Hand { face, size, middle, pitch }
}

// While the owner picks: `LETTERS=2 cargo run ...`.
const PICK: u8 = match option_env!("LETTERS") {
    Some(pick) => pick.as_bytes()[0] - b'0',
    None => 2,
};

/// Over the scene.
pub const SAID: Hand = match PICK {
    1 => hand(&figtree_semi::FACE, 11.5, 3.5, 12.5),
    _ => hand(&barlow::FACE, 13.0, 3.5, 12.5),
};
/// On paper.
pub const PRINTED: Hand = match PICK {
    1 => hand(&figtree_semi::FACE, 11.5, 3.5, 12.5),
    3 => hand(&courier::FACE, 12.4, 3.5, 10.6),
    _ => hand(&barlow::FACE, 13.0, 3.5, 12.5),
};
/// The small print of the plan.
pub const SMALL: Hand = match PICK {
    1 => hand(&figtree_semi::FACE, 10.0, 3.5, 12.5),
    3 => hand(&courier::FACE, 11.5, 3.5, 11.0),
    _ => hand(&barlow::FACE, 11.5, 3.5, 12.5),
};
pub const TITLE: Hand = match PICK {
    1 => hand(&figtree_bold::FACE, 21.0, 7.0, 24.0),
    3 => hand(&courier::FACE, 25.0, 7.0, 24.0),
    _ => hand(&barlow_title::FACE, 25.0, 7.0, 24.0),
};
pub const HUGE: Hand = match PICK {
    1 => hand(&figtree_bold::FACE, 31.0, 10.5, 34.0),
    3 => hand(&courier::FACE, 36.0, 10.5, 34.0),
    _ => hand(&barlow_title::FACE, 36.0, 10.5, 34.0),
};

/// How the buttons in a line look: the key, and the name on it.
#[derive(Clone, Copy)]
pub struct Keys {
    pub cap: Color,
    pub letter: Color,
}

pub const KEYS: Keys = Keys { cap: Color::hex(0xf0_b0_40), letter: Color::hex(0x1c_16_10) };
/// In what is only good to know.
pub const DIM_KEYS: Keys = Keys { cap: Color::hex(0x4a_44_38), letter: Color::hex(0xf0_e8_d8) };

const MOUSE: Look = Look { align: Align::Middle, ..LOOK };
/// Dark round a letter over the scene, to be read on snow and under a lamp alike.
const SHADE: Color = Color::rgba(8, 10, 16, 175);

/// The tag's number of a letter: the letter itself, whether it begins a line and whether
/// a space is before it, for [`read`].
const BEGINS: u32 = 1 << 8;
const SPACED: u32 = 1 << 9;

/// `text` in pieces: its buttons, each alone, and the words between them.
fn pieces(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let mark = |at: usize| rest[at..].find('}').map(|end| at + end + 1);
        let (piece, button) = match rest.find('{').and_then(|at| Some((at, mark(at)?))) {
            _ if rest.is_empty() => return None,
            Some((0, end)) => (&rest[..end], true),
            Some((at, _)) => (&rest[..at], false),
            None => (rest, false),
        };
        rest = &rest[piece.len()..];
        Some((piece, button))
    })
}

impl Hand {
    fn words(&self, words: &str) -> f32 {
        let bytes = words.as_bytes();
        let units: i32 = (0..bytes.len()).map(|k| self.face.step(bytes[k], bytes.get(k + 1).copied())).sum();
        units as f32 * self.size / self.face.em as f32
    }

    /// How wide `text` is on one line, its buttons on their keys.
    pub fn wide(&self, text: impl AsRef<str>) -> f32 {
        pieces(text.as_ref()).map(|(piece, button)| if button { key_wide(piece) } else { self.words(piece) }).sum()
    }

    /// `text` in lines no wider than `room`.
    pub fn wrap(&self, text: &str, room: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split_whitespace() {
            let last = lines.last_mut().expect("there is always a line");
            let longer = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
            if last.is_empty() || self.wide(&longer) <= room {
                *last = longer;
            } else {
                lines.push(word.to_string());
            }
        }
        lines
    }

    /// `text` from `at`, the top left of its line. A line is 7 high, more for a title:
    /// that is where its capitals are, and a tail goes under it.
    pub fn print(&self, d: &mut DrawList, at: Vec2, text: impl AsRef<str>, color: Color, tag: &'static str) {
        self.draw(d, at, text.as_ref(), color, KEYS, tag);
    }

    /// `text` with a shade behind it, to read over anything.
    pub fn say(&self, d: &mut DrawList, at: Vec2, text: impl AsRef<str>, color: Color, tag: &'static str) {
        let text = text.as_ref();
        let mut x = at.x;
        for (piece, button) in pieces(text) {
            if !button {
                self.each(vec2(x, at.y), piece, |letter, points, _| {
                    if let Some(letter) = letter {
                        d.polygon(&points(letter.shade), SHADE).tag("shade", 0);
                    }
                });
            }
            x += if button { key_wide(piece) } else { self.words(piece) };
        }
        self.draw(d, at, text, color, KEYS, tag);
    }

    /// `print` with keys of other colors.
    pub fn draw(&self, d: &mut DrawList, at: Vec2, text: &str, color: Color, keys: Keys, tag: &'static str) {
        let (mut x, mut number) = (at.x, BEGINS);
        for (piece, button) in pieces(text) {
            if button {
                self.key(d, vec2(x, at.y), piece, keys, (tag, number));
                (x, number) = (x + key_wide(piece), 0);
                continue;
            }
            self.each(vec2(x, at.y), piece, |letter, points, byte| match letter {
                Some(letter) => {
                    d.polygon(&points(letter.ink), color).tag(tag, number | byte);
                    number = 0;
                }
                None => number |= SPACED,
            });
            x += self.words(piece);
        }
    }

    /// The button `mark` on its key, `at` the left of it.
    fn key(&self, d: &mut DrawList, at: Vec2, mark: &str, keys: Keys, tag: (&'static str, u32)) {
        // Its middle is a capital's.
        let (x, top) = (at.x.round(), at.y + self.middle - 3.5);
        let wide = key_wide(mark);
        if ["{fire}", "{aim}"].contains(&mark) {
            // A small mouse with that side lit says more than `LMB` does.
            d.round_rect(Rect::new(x, top - 3.0, wide, 13.0), 2.0, Color::hex(0x3c_38_34)).tag("cap", 0);
            d.button(vec2(x + (wide / 2.0).floor(), top), mark, &MOUSE).tag(tag.0, tag.1);
        } else if option_env!("MOCK").is_some() {
            d.round_rect(Rect::new(x, top - 2.5, wide, 12.0), 2.0, keys.cap).tag("cap", 0);
            let names = buttons::Names::begin(World::ACTIONS, Device::Keyboard);
            let name = names.named(mark).trim().to_string();
            self::SAID.print(d, vec2(x + wide / 2.0 - SAID.wide(&name) / 2.0, top), name, keys.letter, "mock");
        } else {
            d.round_rect(Rect::new(x, top - 2.5, wide, 12.0), 2.0, keys.cap).tag("cap", 0);
            let name = Look { color: keys.letter, edge: Color::rgba(0, 0, 0, 0), ..MOUSE };
            d.button(vec2(x + (wide / 2.0).round(), top), mark, &name).tag(tag.0, tag.1);
        }
    }

    /// Goes through the letters of `words`, which have no button: each, None for a space,
    /// how to place its points, and what it is.
    fn each(&self, at: Vec2, words: &str, mut then: impl FnMut(Option<&'static Letter>, &dyn Fn(&'static [(i16, i16)]) -> Vec<Vec2>, u32)) {
        let k = self.size / self.face.em as f32;
        let foot = at.y + self.middle + self.face.cap as f32 * k / 2.0;
        let mut x = at.x;
        let bytes = words.as_bytes();
        for (place, &byte) in bytes.iter().enumerate() {
            let letter = self.face.letter(byte);
            let points = |of: &'static [(i16, i16)]| of.iter().map(|&(px, py)| vec2(x + f32::from(px) * k, foot + f32::from(py) * k)).collect();
            then(Some(letter).filter(|letter| !letter.ink.is_empty()), &points, u32::from(byte));
            x += self.face.step(byte, bytes.get(place + 1).copied()) as f32 * k;
        }
    }
}

/// Before the name on a key, and after it.
const PAD: f32 = 3.0;

/// How wide the key of a button is: the same on a keyboard as on a gamepad, so what
/// follows it stands well.
fn key_wide(mark: &str) -> f32 {
    buttons::Names::begin(World::ACTIONS, Device::Keyboard).shown_len(mark) as f32 * 8.0 + PAD * 2.0 - 1.0
}

/// A line that is written on a picture, and where its letters are.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub on: Rect,
}

/// The lines written on a picture under `tag`, as they were given, since letters are only
/// outlines there: for a test to read. Two spaces in a line are one.
pub fn read(d: &DrawList, tag: &'static str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for command in d.tagged(tag) {
        let id = command.tag.as_ref().map_or(0, |tag| tag.id);
        let (text, on) = match &command.op {
            Op::Polygon { points, .. } if id & 0xff > 32 => {
                let (low, high) = points.iter().fold((points[0], points[0]), |(low, high), at| (vec2(low.x.min(at.x), low.y.min(at.y)), vec2(high.x.max(at.x), high.y.max(at.y))));
                (char::from((id & 0xff) as u8).to_string(), Rect::new(low.x, low.y, high.x - low.x, high.y - low.y))
            }
            Op::Button { pos, text, .. } => {
                let wide = key_wide(text);
                (text.clone(), Rect::new(pos.x - wide / 2.0, pos.y - 2.5, wide, 12.0))
            }
            _ => continue,
        };
        match lines.last_mut() {
            Some(line) if id & BEGINS == 0 => {
                if id & SPACED != 0 {
                    line.text.push(' ');
                }
                line.text.push_str(&text);
                let (x, y) = (line.on.x.min(on.x), line.on.y.min(on.y));
                line.on = Rect::new(x, y, line.on.right().max(on.right()) - x, line.on.bottom().max(on.bottom()) - y);
            }
            _ => lines.push(Line { text, on }),
        }
    }
    lines
}

/// The bar of buttons at the foot of the picture, `band`: none for no hints.
pub fn foot(d: &mut DrawList, band: Rect, hints: &[Hint]) {
    if hints.is_empty() {
        return;
    }
    d.rect(band, Color::hex(0x1a_1c_2c)).tag("hud", 0);
    let mut x = band.x + 6.0;
    let y = band.y + (band.h - 7.0) / 2.0;
    for hint in hints {
        if let Some(key) = hint.key {
            // `hold {start}`: the word before a key is no key.
            x += match key {
                "^v" | "<>" => {
                    arrows(d, vec2(x, y - 2.5), key == "^v");
                    17.0
                }
                key => {
                    SAID.print(d, vec2(x, y), key, INK, "hud");
                    SAID.wide(key)
                }
            } + 4.0;
        }
        SAID.print(d, vec2(x, y), &hint.text, INK, "hud");
        x += SAID.wide(&hint.text) + 14.0;
    }
}

const INK: Color = Color::hex(0xf2_ef_e0);

/// A key with two arrows on it, up and down or left and right.
fn arrows(d: &mut DrawList, at: Vec2, up: bool) {
    d.round_rect(Rect::new(at.x, at.y, 17.0, 12.0), 2.0, KEYS.cap).tag("cap", 0);
    let middle = at + vec2(8.5, 6.0);
    for side in [-1.0, 1.0] {
        let (tip, aside) = if up { (vec2(3.5 * side, 3.0 * side), vec2(2.5, 0.0)) } else { (vec2(6.0 * side, 0.0), vec2(0.0, 3.0)) };
        let back = if up { vec2(3.5 * side, -2.0 * side) } else { vec2(1.5 * side, 0.0) };
        d.triangle(middle + tip, middle + back + aside, middle + back - aside, KEYS.letter).tag("cap", 0);
    }
}
