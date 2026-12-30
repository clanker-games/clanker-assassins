//! What is written over a training room: the first screen that asks a new player in, the
//! list of rooms, the card that says what to do, and the sheet at the end. `training` is
//! how a room goes.
//!
//! The owner, on 2026-12-28: "i still can't figure out how to do the training", and that
//! it was "finding it" that lost him. So the first screen asks, the book says it in
//! letters twice as high as its own, and a page that came to nothing says it once more.

use engine::prelude::*;

use crate::hud::{AMBER, BAR, DIM, FADED, GREEN, INK, PAPER, PRINT, RED, ROOM, STAMP, both, free, say_big, say_mid, sheet};
use crate::letters::{DIM_KEYS, HUGE, Hand, PRINTED, SAID, TITLE, foot};
use crate::pages::DRILL;
use crate::people::steps;
use crate::player::Player;
use crate::training::{COUNT, COURSES, Course, FADES, Run, STUCK};
use crate::view::{bearing, on_canvas};
use crate::{NAMES, SEATS, World};

/// How wide a line of the card may be, and how many lines the longest may have.
pub const WIDE: f32 = 288.0;
pub const LINES: usize = 6;
/// How wide one on the sheet at the right may be.
pub const NARROW: f32 = 152.0;

/// Between what to do in a step and what is good to know of it.
pub const APART: &str = " // ";

/// Where the list goes on to rooms of another kind: the first of each, and its name.
const PARTS: [(&str, &str); 4] = [
    ("FIRST STEPS", "START HERE"),
    ("QUIET GEAR", "QUIET CONTRACTS"),
    ("LOUD GEAR", "LOUD CONTRACTS"),
    ("BACK ON YOUR FEET", "WITH A PARTNER"),
];

/// The first thing one sees who has not been in a training room yet: go there, or to the
/// contracts. `at` is the choice they are at.
pub fn welcome(at: u8, tick: u32, d: &mut DrawList) {
    d.rect(Rect::new(0.0, 0.0, 640.0, 360.0), Color::rgba(6, 8, 14, 150)).tag("hud", 0);
    let on = Rect::new(120.0, 62.0, 400.0, 226.0);
    d.rect(Rect::new(on.x + 5.0, on.y + 5.0, on.w, on.h), Color::rgba(0, 0, 0, 110)).tag("hud", 0);
    d.rect(on, PAPER).tag("hud", 0);
    d.rect(Rect::new(on.x, on.y, 4.0, on.h), Color::hex(0x8a_2a_24)).tag("hud", 0);
    TITLE.print(d, vec2(144.0, 78.0), "FIRST TIME HERE?", PRINT, "hud");
    let words = "Training teaches you to sneak, hide, fight and use your gear, one short room at a time.";
    for (k, line) in PRINTED.wrap(words, 352.0).iter().enumerate() {
        PRINTED.print(d, vec2(144.0, 105.0 + k as f32 * PRINTED.pitch), line, PRINT, "hud");
    }
    let choices = [("START TRAINING", "Begins with walking and doors"), ("GO TO THE CONTRACTS", "Training stays open in the contract book")];
    for (k, (name, under)) in choices.into_iter().enumerate() {
        let here = usize::from(at) == k;
        let on = Rect::new(144.0, 138.0 + k as f32 * 56.0, 352.0, 46.0);
        // The one it is at beats.
        let edge = if !here { Color::hex(0xa8_9a_7c) } else if (tick / 24).is_multiple_of(2) { AMBER } else { INK };
        d.rect(on, edge).tag("hud", 0);
        let (fill, ink, dim) = if here { (Color::hex(0x1f_4c_3c), INK, Color::hex(0xb8_d8_c4)) } else { (Color::hex(0xc8_ba_98), PRINT, FADED) };
        d.rect(Rect::new(on.x + 2.0, on.y + 2.0, on.w - 4.0, on.h - 4.0), fill).tag("hud", 0);
        TITLE.print(d, vec2(on.x + 14.0, on.y + 9.0), name, ink, "hud");
        PRINTED.print(d, vec2(on.x + 14.0, on.y + 30.0), under, dim, "hud");
    }
    let foot = Rect::new(on.x + 4.0, 258.0, on.w - 4.0, 30.0);
    d.rect(foot, Color::hex(0x2a_24_1e)).tag("hud", 0);
    let foot = "Press {a} or {fire} to choose.  Up and down to move.";
    SAID.print(d, vec2(320.0 - SAID.wide(foot) / 2.0, 269.0), foot, INK, "hud");
}

/// In the book, between its two sheets: where to learn all this.
pub fn pointer(world: &World, d: &mut DrawList) {
    let gone = world.learnt.count_ones() as usize;
    let on = Rect::new(266.0, 22.0, 182.0, 47.0);
    // Until one has been in a room it beats.
    let beats = gone == 0 && (world.tick / 30).is_multiple_of(2);
    d.rect(on, if beats { AMBER } else { Color::hex(0x5c_8c_70) }).tag("hud", 0);
    d.rect(Rect::new(on.x + 2.0, on.y + 2.0, on.w - 4.0, on.h - 4.0), Color::hex(0x1f_4c_3c)).tag("hud", 0);
    let middle = |d: &mut DrawList, hand: &Hand, y: f32, text: &str, color: Color| {
        hand.print(d, vec2(on.center().x - hand.wide(text) / 2.0, on.y + y), text, color, "hud");
    };
    middle(d, &TITLE, 8.0, "TRAINING", INK);
    middle(d, &SAID, 30.0, &format!("Press {{use}}   {gone} of {COUNT} done"), Color::hex(0xb8_d8_c4));
}

/// The rooms, one under the other, and beside them what the one it is at teaches.
pub fn list(world: &World, seat: usize, ready: [bool; SEATS], d: &mut DrawList) {
    let Some(run) = &world.training else {
        return;
    };
    sheet(d, 322.0);
    PRINTED.print(d, vec2(28.0, 30.0), "TRAINING ROOMS", FADED, "hud");
    let gone = format!("{} OF {COUNT}", world.learnt.count_ones());
    PRINTED.print(d, vec2(252.0 - PRINTED.wide(&gone), 30.0), gone, FADED, "hud");
    let mut y = 45.0;
    for (k, course) in COURSES.iter().enumerate() {
        if let Some((_, part)) = PARTS.iter().find(|(first, _)| *first == course.page.name) {
            PRINTED.print(d, vec2(28.0, y), *part, STAMP, "hud");
            y += LINE;
        }
        let here = k == usize::from(run.room);
        if here {
            d.rect(Rect::new(22.0, y - 2.0, 236.0, 12.0), Color::hex(0x1f_4c_3c)).tag("hud", 0);
        }
        let ink = if here { INK } else { PRINT };
        // A box, and a tick in it once the room is done.
        d.rect(Rect::new(28.0, y, 8.0, 8.0), if here { INK } else { FADED }).tag("hud", 0);
        d.rect(Rect::new(29.0, y + 1.0, 6.0, 6.0), if here { Color::hex(0x1f_4c_3c) } else { PAPER }).tag("hud", 0);
        if world.learnt >> k & 1 == 1 {
            d.rect(Rect::new(30.0, y + 2.0, 4.0, 4.0), if here { INK } else { STAMP }).tag("hud", 0);
        }
        PRINTED.print(d, vec2(44.0, y), course.page.name, ink, "hud");
        y += LINE;
    }
    about(run.course(), d);
    starts(world, seat, ready, d);
    both(world, seat, ready, d);
    let hints = vec![Hint::key("^v", "choose a room"), Hint::key("{use}", "back to the contracts")];
    foot(d, Rect::new(270.0, BAR.y, 370.0, BAR.h), &hints);
}

/// How high a line of the list is: it has room for twenty rooms and their four headings.
const LINE: f32 = 12.0;

/// How to begin the room the list is at, or whom it waits for.
fn starts(world: &World, seat: usize, ready: [bool; SEATS], d: &mut DrawList) {
    let on = Rect::new(456.0, 232.0, 174.0, 58.0);
    let waits = ready[seat];
    d.rect(on, if waits { DIM } else { AMBER }).tag("hud", 0);
    d.rect(Rect::new(on.x + 2.0, on.y + 2.0, on.w - 4.0, on.h - 4.0), Color::hex(0x1f_4c_3c)).tag("hud", 0);
    let other = NAMES[1 - seat];
    if waits {
        PRINTED.print(d, vec2(on.x + 11.0, on.y + 10.0), format!("Waiting for {other}"), INK, "hud");
        PRINTED.print(d, vec2(on.x + 11.0, on.y + 23.0), "to press the same.", INK, "hud");
        SAID.print(d, vec2(on.x + 11.0, on.y + 40.0), "{a}  cancel", INK, "hud");
        return;
    }
    TITLE.print(d, vec2(on.center().x - TITLE.wide("START") / 2.0, on.y + 8.0), "START", INK, "hud");
    let press = "Press {a} or {fire}";
    SAID.print(d, vec2(on.center().x - SAID.wide(press) / 2.0, on.y + 31.0), press, INK, "hud");
    if world.mate.is_none() && ready[1 - seat] {
        PRINTED.print(d, vec2(on.x + 11.0, on.y + 46.0), format!("{other} is ready."), GREEN, "hud");
    }
}

fn about(course: &Course, d: &mut DrawList) {
    let (x, wide) = (456.0, 174.0);
    d.rect(Rect::new(x + 4.0, 26.0, wide, 200.0), Color::rgba(0, 0, 0, 90)).tag("hud", 0);
    d.rect(Rect::new(x, 22.0, wide, 200.0), PAPER).tag("hud", 0);
    d.rect(Rect::new(x + wide - 3.0, 22.0, 3.0, 200.0), Color::hex(0x8a_2a_24)).tag("hud", 0);
    let mut y = 32.0;
    let mut line = |text: &str, color: Color, more: f32| {
        PRINTED.print(d, vec2(x + 10.0, y), text, color, "hud");
        y += more;
    };
    line("YOU LEARN", FADED, 15.0);
    for text in PRINTED.wrap(course.teaches, NARROW) {
        line(&text, PRINT, PRINTED.pitch);
    }
    line("", PRINT, 8.0);
    line("PLAYERS", FADED, 15.0);
    let whom = if course.with { "Two. Alone, Sable helps you" } else { "One or two" };
    for text in PRINTED.wrap(whom, NARROW) {
        line(&text, PRINT, PRINTED.pitch);
    }
    line("", PRINT, 8.0);
    for text in PRINTED.wrap("Nothing can go wrong here. Try it as often as you like.", NARROW) {
        line(&text, FADED, PRINTED.pitch);
    }
}

/// Between what to do on the card and what is good to know.
const GAP: f32 = 5.0;

/// What the card says to do, line by line, and what is good to know.
fn said(text: &str) -> (Vec<String>, Vec<String>) {
    let (does, tip) = text.split_once(APART).unwrap_or((text, ""));
    (SAID.wrap(does, WIDE), if tip.is_empty() { Vec::new() } else { SAID.wrap(tip, WIDE) })
}

/// What the card says last to one who is long at a step: there is always a way on.
const WAY_ON: &str = "Stuck? Press {start} to restart this step.";

fn is_stuck(run: &Run) -> bool {
    run.since > STUCK && run.passed.is_none() && run.again.is_none()
}

/// Where the card lies, in a training room.
pub fn card_on(world: &World) -> Option<Rect> {
    let run = world.training.as_ref()?;
    let (does, tip) = said(run.told().0.text);
    let gap = if tip.is_empty() { 0.0 } else { GAP };
    let way_on = if is_stuck(run) { SAID.pitch + 3.0 } else { 0.0 };
    Some(Rect::new(6.0, 6.0, WIDE + 18.0, 27.0 + (does.len() + tip.len()) as f32 * SAID.pitch + gap + way_on))
}

/// What to do now, at the top left, and what went well or did not.
pub fn card(world: &World, d: &mut DrawList) {
    let (Some(run), Some(on)) = (&world.training, card_on(world)) else {
        return;
    };
    let (step, at, count) = run.told();
    let (does, tip) = said(step.text);
    d.rect(on, Color::rgba(10, 12, 18, 225)).tag("hud", 0);
    d.rect(Rect::new(on.x, on.y, 3.0, on.h), AMBER).tag("hud", 0);
    SAID.print(d, vec2(16.0, 11.0), run.course().page.name, AMBER, "hud");
    let which = format!("STEP {} OF {count}", at + 1);
    SAID.print(d, vec2(16.0 + WIDE - SAID.wide(&which), 11.0), which, DIM, "hud");
    // What to do, and under it what is good to know.
    let mut y = 27.0;
    for line in &does {
        SAID.print(d, vec2(16.0, y), line, Color::hex(0xff_ff_ff), "hud");
        y += SAID.pitch;
    }
    y += GAP;
    for line in &tip {
        SAID.draw(d, vec2(16.0, y), line, Color::hex(0xb4_b0_a4), DIM_KEYS, "hud");
        y += SAID.pitch;
    }
    if is_stuck(run) {
        SAID.print(d, vec2(16.0, y + 3.0), WAY_ON, AMBER, "hud");
    }
    // What counts down in this room.
    if let Some((text, color)) = counts(world) {
        say_mid(d, 320.0, 104.0, &text, color);
    }
    if let Some(again) = &run.again {
        say_big(d, 320.0, 124.0, "TRY AGAIN", &TITLE, RED);
        say_mid(d, 320.0, 146.0, &again.why, INK);
    } else if run.passed.is_some() {
        say_big(d, 320.0, 124.0, "DONE", &TITLE, GREEN);
    }
    // Dark for a moment as things are put back in their places.
    let begins = run.laid && run.anew && run.since < FADES;
    let dark = if !run.laid { 1.0 } else if begins { 1.0 - run.since as f32 / FADES as f32 } else { 0.0 };
    if dark > 0.0 {
        d.rect(Rect::new(0.0, 0.0, 640.0, 360.0), Color::rgba(6, 8, 12, (dark * 255.0) as u8)).tag("hud", 0);
    }
}

fn counts(world: &World) -> Option<(String, Color)> {
    if world.guns_in().is_some() || world.is_drowned() {
        return Some(match world.guns_in() {
            _ if world.is_drowned() => ("Now! No one hears you".to_string(), GREEN),
            Some(left) if left < steps(9.0) => (format!("The noise comes in {}", left / 60 + 1), AMBER),
            _ => return None,
        });
    }
    if let Some(hears) = world.hears.filter(|_| world.marks_left().next().is_some()) {
        return Some((format!("The other one hears of it in {}", hears.div_ceil(60)), RED));
    }
    if world.jam > 0 {
        return Some((format!("Calls blocked for {}", world.jam / 60 + 1), GREEN));
    }
    if world.drill.jammed {
        return Some(("The drill has jammed".to_string(), RED));
    }
    // It waits for the charge where one is to be used, so there is nothing to count.
    let waits = world.training.as_ref().is_some_and(|run| run.passed.is_none() && run.told().0.name == "drill_blown");
    if world.drill.on && !world.drill.open && !waits {
        return Some((format!("The safe opens in {}", (DRILL - world.drill.turned.min(DRILL)) / 60 + 1), AMBER));
    }
    if world.people.iter().any(|person| person.calling.is_some() && person.is_up()) && world.page().way == crate::pages::Way::Quiet {
        return Some(("A guard is calling for help".to_string(), AMBER));
    }
    None
}

/// An arrow over what the step is about, and how far off it is: at the edge of the picture,
/// and which way to turn, where it is out of sight.
pub fn arrow(world: &World, player: &Player, camera: &Camera3, written: &[Rect], d: &mut DrawList) {
    let Some(at) = world.points() else {
        return;
    };
    let (bob, _) = trig::sin_cos(world.tick as f32 * 0.12);
    let far = format!("{}m", at.ground().distance(player.pos).round());
    let seen = on_canvas(camera, at).filter(|on| on.x > 24.0 && on.x < 616.0 && on.y > 30.0 && on.y < 330.0);
    let point = |d: &mut DrawList, tip: Vec2, toward: Vec2, size: f32, color: Color| {
        let aside = toward.perpendicular() * (size * 0.75);
        d.triangle(tip, tip - toward * size + aside, tip - toward * size - aside, color).tag("mark", 0);
    };
    let edge = |x: f32, wide: f32| x.clamp(4.0, 636.0 - wide).round();
    let (tip, toward, text, y) = if let Some(on) = seen {
        let text = format!("HERE {far}");
        let wide = SAID.wide(&text);
        // Over the place, or beside what is written there and not on it.
        let x = edge(on.x - wide / 2.0, wide).min(on.x - 14.0);
        // The arrow bobs, and has room for it.
        let block = Rect::new(x, on.y - 36.0, wide.max(28.0), 38.0);
        let to = free(block, written);
        let moved = to.y - block.y;
        if moved > 14.0 {
            // From under it the arrow points up.
            (vec2(on.x, to.y + 5.0 + bob * 3.0), vec2(0.0, -1.0), text, to.y + 22.0 + bob * 3.0)
        } else {
            let tip = vec2(on.x, to.bottom() - 6.0 + bob * 3.0);
            (tip, vec2(0.0, 1.0), text, tip.y - 28.0)
        }
    } else {
        let round = bearing(player, at.ground());
        let out = Vec2::from_angle(round - std::f32::consts::FRAC_PI_2);
        let text = if round < 0.0 { "< TURN LEFT" } else { "TURN RIGHT >" }.to_string();
        let wide = SAID.wide(&text);
        // Under the card, wherever it lies.
        let on = vec2(320.0 + out.x * 250.0, (200.0 + out.y * 90.0).max(150.0));
        let to = free(Rect::new(on.x - wide / 2.0, on.y - 18.0, wide, 45.0), written);
        let tip = vec2(on.x + out.x * bob * 3.0, to.y + 18.0);
        (tip, out, text, tip.y + 14.0)
    };
    let wide = SAID.wide(&text);
    point(d, tip + toward * 2.0, toward, 17.0, Color::hex(0x10_20_18));
    point(d, tip, toward, 13.0, GREEN);
    SAID.say(d, vec2(edge(tip.x - wide / 2.0, wide), y), &text, GREEN, "mark");
}

/// The sheet once a room is gone through.
pub fn done(world: &World, d: &mut DrawList) {
    let Some(run) = &world.training else {
        return;
    };
    sheet(d, 226.0);
    PRINTED.print(d, vec2(28.0, 32.0), run.course().page.name, FADED, "hud");
    HUGE.print(d, vec2(28.0, 46.0), "DONE", PRINT, "hud");
    let gone = world.learnt.count_ones() as usize;
    let mut y = 80.0;
    let mut line = |text: &str, color: Color, more: f32| {
        PRINTED.print(d, vec2(28.0, y), text, color, "hud");
        y += more;
    };
    line(&format!("{gone} of {COUNT} rooms done"), PRINT, 22.0);
    let next = COURSES.get(usize::from(run.room) + 1);
    if let Some(next) = next {
        line("NEXT", FADED, 13.0);
        line(next.page.name, STAMP, 13.0);
        for text in PRINTED.wrap(next.teaches, ROOM) {
            line(&text, PRINT, PRINTED.pitch);
        }
    } else {
        line("That was the last room.", PRINT, 11.0);
        line("The contracts are waiting.", PRINT, 11.0);
    }
    if next.is_some() {
        let on = Rect::new(28.0, 192.0, 218.0, 44.0);
        d.rect(on, AMBER).tag("hud", 0);
        d.rect(Rect::new(on.x + 2.0, on.y + 2.0, on.w - 4.0, on.h - 4.0), Color::hex(0x1f_4c_3c)).tag("hud", 0);
        TITLE.print(d, vec2(on.x + 12.0, on.y + 8.0), "NEXT ROOM", INK, "hud");
        SAID.print(d, vec2(on.x + 12.0, on.y + 29.0), "Press {a} or {fire}", INK, "hud");
    }
    let hints = vec![Hint::key("{use}", "list of rooms"), Hint::key("{reload}", "this one again")];
    foot(d, BAR, &hints);
}
