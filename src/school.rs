//! What is written over a training room: the list of rooms in the book, the card that
//! says what to do, and the sheet at the end. `training` is how a room goes.

use engine::prelude::*;

use crate::hud::{AMBER, BACK, BAR, DIM, FADED, GREEN, INK, PAPER, PRINT, RED, STAMP, both, say_big, say_mid, sheet, wrap, wrap_marks};
use crate::pages::DRILL;
use crate::people::steps;
use crate::training::{COUNT, COURSES, Course, FADES};
use crate::{SEATS, World};

/// How many letters a line of the card has, and how many lines the longest may have.
pub const WIDE: usize = 36;
pub const LINES: usize = 6;
/// How many letters fit on the sheet at the right.
pub const NARROW: usize = 19;

const LIT: Color = Color::hex(0xc0_b0_8c);

/// In the book, over its pages: where to learn all this.
pub fn pointer(world: &World, d: &mut DrawList) {
    let gone = world.learnt.count_ones() as usize;
    d.rect(Rect::new(268.0, 22.0, 178.0, 29.0), BACK).tag("hud", 0);
    d.text(vec2(276.0, 27.0), "{use} training rooms", GREEN).tag("hud", 0);
    let under = if gone == 0 { "new here? begin there".to_string() } else { format!("{gone} of {COUNT} gone through") };
    d.text(vec2(276.0, 39.0), under, INK).tag("hud", 0);
}

/// The rooms, one under the other, and beside them what the one it is at teaches.
pub fn list(world: &World, seat: usize, ready: [bool; SEATS], d: &mut DrawList) {
    let Some(run) = &world.training else {
        return;
    };
    sheet(d, 281.0);
    d.text(vec2(28.0, 32.0), "TRAINING", FADED).tag("hud", 0);
    let gone = format!("{} OF {COUNT} DONE", world.learnt.count_ones());
    d.text(vec2(252.0 - gone.len() as f32 * 8.0, 32.0), gone, FADED).tag("hud", 0);
    for (k, course) in COURSES.iter().enumerate() {
        let y = 50.0 + k as f32 * 13.0;
        let here = k == usize::from(run.room);
        if here {
            d.rect(Rect::new(23.0, y - 3.0, 234.0, 13.0), LIT).tag("hud", 0);
            d.text(vec2(246.0, y), ">", STAMP).tag("hud", 0);
        }
        d.text(vec2(28.0, y), format!("{:2}", k + 1), FADED).tag("hud", 0);
        d.text(vec2(52.0, y), course.page.name, if here { STAMP } else { PRINT }).tag("hud", 0);
        if world.learnt >> k & 1 == 1 {
            d.text(vec2(206.0, y), "done", STAMP).tag("hud", 0);
        }
    }
    about(run.course(), d);
    both(world, seat, ready, d);
    let hints = vec![
        Hint::key("^v", "choose"),
        Hint::key(buttons::A, if ready[seat] { "wait" } else { "begin" }),
        Hint::key("{use}", "back to the contracts"),
        Hint::key("{plan}", "the plan"),
    ];
    BAR.draw(&BAR.fit(hints), d);
}

fn about(course: &Course, d: &mut DrawList) {
    let (x, wide) = (456.0, 174.0);
    d.rect(Rect::new(x + 4.0, 26.0, wide, 200.0), Color::rgba(0, 0, 0, 90)).tag("hud", 0);
    d.rect(Rect::new(x, 22.0, wide, 200.0), PAPER).tag("hud", 0);
    d.rect(Rect::new(x + wide - 3.0, 22.0, 3.0, 200.0), Color::hex(0x8a_2a_24)).tag("hud", 0);
    let mut y = 32.0;
    let mut line = |text: &str, color: Color, more: f32| {
        d.text(vec2(x + 10.0, y), text, color).tag("hud", 0);
        y += more;
    };
    line("YOU LEARN", FADED, 15.0);
    for text in wrap(course.teaches, NARROW) {
        line(&text, PRINT, 11.0);
    }
    line("", PRINT, 8.0);
    line("WITH WHOM", FADED, 15.0);
    let whom = if course.with { "A friend. Alone, Sable comes along" } else { "Alone, or with a friend" };
    for text in wrap(whom, NARROW) {
        line(&text, PRINT, 11.0);
    }
    line("", PRINT, 8.0);
    for text in wrap("Nothing here counts for pay", NARROW) {
        line(&text, FADED, 11.0);
    }
}

/// What to do now, at the top left, and what went well or did not.
pub fn card(world: &World, d: &mut DrawList) {
    let Some(run) = &world.training else {
        return;
    };
    let (step, at, count) = run.told();
    let lines = wrap_marks(step.text, WIDE);
    d.rect(Rect::new(6.0, 6.0, WIDE as f32 * 8.0 + 12.0, 21.0 + lines.len() as f32 * 11.0), BACK).tag("hud", 0);
    d.text(vec2(12.0, 11.0), run.course().page.name, AMBER).tag("hud", 0);
    let which = format!("{} of {count}", at + 1);
    d.text(vec2(12.0 + (WIDE - which.len()) as f32 * 8.0, 11.0), which, DIM).tag("hud", 0);
    for (k, line) in lines.iter().enumerate() {
        d.text(vec2(12.0, 24.0 + k as f32 * 11.0), line, INK).tag("hud", 0);
    }
    // What counts down in this room.
    if let Some((text, color)) = counts(world) {
        say_mid(d, 320.0, 104.0, &text, color);
    }
    if let Some(again) = &run.again {
        say_big(d, 320.0, 124.0, "ONCE MORE", 2, RED);
        say_mid(d, 320.0, 146.0, &again.why, INK);
    } else if run.passed.is_some() {
        say_big(d, 320.0, 124.0, "GOOD", 2, GREEN);
    }
    // Dark for a moment as things are put back in their places.
    let begins = run.laid && run.scene().at.is_some() && run.since < FADES;
    let dark = if !run.laid { 1.0 } else if begins { 1.0 - run.since as f32 / FADES as f32 } else { 0.0 };
    if dark > 0.0 {
        d.rect(Rect::new(0.0, 0.0, 640.0, 360.0), Color::rgba(6, 8, 12, (dark * 255.0) as u8)).tag("hud", 0);
    }
}

fn counts(world: &World) -> Option<(String, Color)> {
    if world.guns_in().is_some() || world.is_drowned() {
        return Some(match world.guns_in() {
            _ if world.is_drowned() => ("The snow comes down: now".to_string(), GREEN),
            Some(left) if left < steps(9.0) => (format!("The guns on the ridge in {}", left / 60 + 1), AMBER),
            _ => return None,
        });
    }
    if let Some(hears) = world.hears.filter(|_| world.marks_left().next().is_some()) {
        return Some((format!("The other hears of it in {}", hears.div_ceil(60)), RED));
    }
    if world.jam > 0 {
        return Some((format!("No call gets out for {}", world.jam / 60 + 1), GREEN));
    }
    if world.drill.jammed {
        return Some(("The drill has jammed".to_string(), RED));
    }
    if world.drill.on && !world.drill.open {
        return Some((format!("The drill is through in {}", (DRILL - world.drill.turned.min(DRILL)) / 60 + 1), AMBER));
    }
    if world.people.iter().any(|person| person.calling.is_some() && person.is_up()) && world.page().way == crate::pages::Way::Quiet {
        return Some(("A guard is calling it in".to_string(), AMBER));
    }
    None
}

/// The sheet once a room is gone through.
pub fn done(world: &World, d: &mut DrawList) {
    let Some(run) = &world.training else {
        return;
    };
    sheet(d, 190.0);
    d.text(vec2(28.0, 32.0), run.course().page.name, FADED).tag("hud", 0);
    d.text_scaled(vec2(28.0, 46.0), "DONE", 3, PRINT).tag("hud", 0);
    let gone = world.learnt.count_ones() as usize;
    let mut y = 80.0;
    let mut line = |text: &str, color: Color, more: f32| {
        d.text(vec2(28.0, y), text, color).tag("hud", 0);
        y += more;
    };
    line(&format!("{gone} of {COUNT} rooms gone through"), PRINT, 22.0);
    let next = COURSES.get(usize::from(run.room) + 1);
    if let Some(next) = next {
        line("NEXT", FADED, 13.0);
        line(next.page.name, STAMP, 13.0);
        for text in wrap(next.teaches, 27) {
            line(&text, PRINT, 11.0);
        }
    } else {
        line("That was the last of them.", PRINT, 11.0);
        line("The contracts are waiting.", PRINT, 11.0);
    }
    let mut hints = Vec::new();
    if next.is_some() {
        hints.push(Hint::key(buttons::A, "the next room"));
    }
    hints.push(Hint::key("{use}", "the list"));
    hints.push(Hint::key("{reload}", "this one again"));
    BAR.draw(&BAR.fit(hints), d);
}
