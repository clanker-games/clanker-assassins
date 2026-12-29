//! What is written: on every screen each line has its room, on its sheet and off every
//! other line, in letters the game has, and the picture can be drawn at the window's size.

mod pupil;

use assassins::bot::{Style, play_out};
use assassins::gear::Row;
use assassins::letters::{Line, PRINTED, SAID, TITLE, read};
use assassins::menu::LOOK;
use assassins::pages::PAGES;
use assassins::plan::HELD;
use assassins::training::{COURSES, Again};
use assassins::{Phase, Tuning, World};
use engine::prelude::*;
use pupil::Pupil;

/// The sheets of the book, from their left to where a line has to end.
const SHEETS: [(f32, f32); 2] = [(16.0, 260.0), (452.0, 628.0)];

/// The lines under `tag`, each off the others and on the picture.
fn lines(d: &DrawList, tags: &[&'static str], what: &str) -> Vec<Line> {
    let lines: Vec<Line> = tags.iter().flat_map(|tag| read(d, tag)).collect();
    for (k, line) in lines.iter().enumerate() {
        let on = line.on;
        assert!(on.x >= 1.0 && on.right() <= 639.0 && on.y >= 1.0 && on.bottom() <= 360.0, "{what}: off the picture: {line:?}");
        // A tail may come as near the next line as a pixel.
        let body = |on: Rect| Rect::new(on.x, on.y + 0.8, on.w, (on.h - 1.6).max(0.1));
        let over = lines[k + 1..].iter().find(|other| body(other.on).overlaps(body(on)));
        assert!(over.is_none(), "{what}: {line:?} on {over:?}");
    }
    lines
}

/// The names in the scene cover none of `written`, nor each other: what a hand would do
/// here, what counts down and what the card says can be read whatever is behind them.
fn apart(d: &DrawList, written: &[Line], what: &str) {
    let marks = read(d, "mark");
    for (k, mark) in marks.iter().enumerate() {
        let over = written.iter().chain(&marks[k + 1..]).find(|other| other.on.overlaps(mark.on));
        assert!(over.is_none(), "{what}: {mark:?} on {over:?}");
    }
}

/// Looks at what `seat` sees of `world`.
fn look(world: &World, seat: usize, what: &str) {
    let mut d = DrawList::new();
    world.draw_seat(seat as u32, &mut d);
    assert!(d.first_unscaled().is_none(), "{what}: the window draws it at the canvas's size: {:?}", d.first_unscaled());
    if world.plans[seat] >= HELD && !matches!(world.phase, Phase::Over { .. }) {
        // The marks on it lie where they lie.
        let names: Vec<Line> = read(&d, "plan").into_iter().filter(|line| line.text != "?").collect();
        for line in &names {
            assert!(line.on.x > 1.0 && line.on.right() < 639.0, "{what}: {line:?}");
        }
        return;
    }
    let lines = lines(&d, &["hud", "area"], what);
    apart(&d, &lines, what);
    if world.phase != Phase::On && world.greets.is_none() {
        for line in &lines {
            let sheet = SHEETS.iter().find(|(from, _)| (*from..from + 170.0).contains(&line.on.x) && line.on.bottom() < 300.0);
            assert!(sheet.is_none_or(|(_, to)| line.on.right() <= *to), "{what}: past its sheet: {line:?}");
        }
    }
}

#[test]
fn a_line_is_as_wide_as_it_is_drawn_and_reads_as_it_was_written() {
    for text in ["The Halden Gallery, an evening showing", "hold {use}  put out the guard", "{a}  cancel", "12/36 $110,000 (ringer?)"] {
        let mut d = DrawList::new();
        SAID.say(&mut d, vec2(20.0, 50.0), text, Color::WHITE, "hud");
        let lines = read(&d, "hud");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, text.replace("  ", " "));
        let on = lines[0].on;
        assert!(on.x >= 19.0 && on.x < 23.0 && (on.w - SAID.wide(text)).abs() < 3.0, "{on:?} and {}", SAID.wide(text));
        // Its capitals are about the middle of a line 7 high.
        assert!((on.y..on.bottom()).contains(&53.5));
    }
    assert!(TITLE.wide("AV") < TITLE.wide("A") + TITLE.wide("V"), "a pair stands closer");
    for line in PRINTED.wrap("Put guards to sleep: a hand from behind, or a dart. Only a death counts.", 120.0) {
        assert!(PRINTED.wide(&line) <= 120.0, "{line}");
    }
}

#[test]
fn every_page_of_the_book_fits_on_its_sheets() {
    for page in 0..PAGES.len() as u8 {
        for (k, row) in Row::ALL.into_iter().enumerate() {
            for odds in 0..3 {
                let mut world = World::new(3, Tuning { page, odds, ..Tuning::at_the_book() });
                world.step_players(&[Input::NONE, if k % 2 == 0 { Input::AWAY } else { Input::NONE }], &mut Vec::new());
                world.rows = [row; 2];
                world.best = vec![110_000; PAGES.len()];
                look(&world, 0, &format!("page {page}, {row:?}, odds {odds}"));
            }
        }
        // What each gun and piece of gear says of itself.
        let mut world = World::new(3, Tuning { page, ..Tuning::at_the_book() });
        world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
        for row in [Row::Kit, Row::Long, Row::Side, Row::First, Row::Second, Row::Armor, Row::Outfit, Row::Color] {
            for turn in 0..12 {
                world.rows = [row; 2];
                world.step_players(&[Input { right: true, ..Input::NONE }, Input::AWAY], &mut Vec::new());
                world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
                look(&world, 0, &format!("{row:?}, turned {turn} times"));
            }
        }
    }
}

#[test]
fn the_first_screen_the_list_and_every_card_fit() {
    let mut world = World::new(3, Tuning::default());
    world.step(&Input::NONE, &mut Vec::new());
    look(&world, 0, "the first screen");
    for (k, course) in COURSES.iter().enumerate() {
        for begin in [false, true] {
            let mut world = World::new(3, Tuning { room: k as u8 + 1, begin, ..Tuning::at_the_book() });
            for _ in 0..40 {
                world.step_players(&[Input::NONE, Input::AWAY], &mut Vec::new());
            }
            look(&world, 0, &format!("{}, begun {begin}", course.page.name));
            if let Some(run) = &mut world.training {
                run.again = Some(Again { why: "They have found the one you put to sleep".to_string(), left: 60 });
            }
            look(&world, 0, &format!("{}, once more", course.page.name));
            world.phase = Phase::Over { why: None, pay: 0, new: 0, since: 90 };
            look(&world, 0, &format!("{}, done", course.page.name));
        }
    }
}

/// The owner's word on 2026-12-28, "Fix the label now": the arrow that says HERE lay on what
/// a hand would do at the first wall. So each room is gone through and looked at all the way.
#[test]
fn the_arrow_of_a_room_is_on_nothing_that_is_written() {
    std::thread::scope(|scope| {
        for (k, course) in COURSES.iter().enumerate() {
            scope.spawn(move || {
                let mut world = World::new(7, Tuning { room: k as u8 + 1, begin: true, ..Tuning::at_the_book() });
                let mut pupil = Pupil::new(0);
                for tick in 0..60 * 150 {
                    let input = pupil.input(&world);
                    world.step_players(&[input, Input::NONE], &mut Vec::new());
                    if matches!(world.phase, Phase::Over { .. }) {
                        return;
                    }
                    if tick % 7 == 0 {
                        look(&world, 0, &format!("{} at {tick}", course.page.name));
                    }
                }
            });
        }
    });
}

/// Right at the wall, looking at it from any side: the button and the arrow are both there.
#[test]
fn at_the_first_wall_both_the_button_and_the_arrow_can_be_read() {
    let k = COURSES.iter().position(|course| course.page.name == "UP AND OVER").expect("the room to climb in");
    let mut world = World::new(7, Tuning { room: k as u8 + 1, begin: true, ..Tuning::at_the_book() });
    let walks = Input { up: true, ..Input::NONE };
    let mut there = 0;
    for tick in 0..60 * 4 {
        world.step_players(&[if world.task(0).is_none() { walks } else { Input::NONE }, Input::NONE], &mut Vec::new());
        for tilt in [-0.5, -0.25, 0.0, 0.25, 0.5] {
            let mut turned = world.clone();
            turned.players[0].as_mut().expect("someone plays").tilt = tilt;
            look(&turned, 0, &format!("at the wall, {tick}, tilted {tilt}"));
            let mut d = DrawList::new();
            turned.draw_seat(0, &mut d);
            let button = read(&d, "hud").iter().any(|line| line.text.contains("climb over"));
            there += u32::from(button && read(&d, "mark").iter().any(|line| line.text.starts_with("HERE")));
        }
    }
    assert!(there > 300, "{there}");
}

/// Two players made of code go through every page: what either sees, twice a second, and
/// the sheet at its end.
#[test]
fn nothing_is_written_over_anything_on_a_page_that_is_played() {
    std::thread::scope(|scope| {
        for page in 0..PAGES.len() as u8 {
            scope.spawn(move || {
                let mut at = 0;
                let world = play_out(page, 5, [Style::Asked; 2], 60 * 400, |world, _| {
                    at += 1;
                    if at % 30 == 0 {
                        look(world, at / 30 % 2, &format!("page {page} at {at}"));
                    }
                });
                look(&world, 0, &format!("the end of page {page}"));
            });
        }
    });
}

#[test]
fn a_void_page_and_the_plan_fit() {
    for page in 0..PAGES.len() as u8 {
        let mut world = World::new(3, Tuning { page, begin: true, ..Tuning::at_the_book() });
        world.step_players(&[Input::NONE; 2], &mut Vec::new());
        world.plans = [HELD; 2];
        look(&world, 0, &format!("the plan of page {page}"));
        for why in ["BOTH ARE DOWN", "YOU BLED OUT", "THE NAME ON THE PAGE GOT AWAY", "DEAD, AND WORTH NOTHING", "THREE DEAD WHO WERE NOT ON THE PAGE", "TWO OF THE STAFF ARE DEAD"] {
            world.phase = Phase::Over { why: Some(why.to_string()), pay: 0, new: 0, since: 90 };
            look(&world, 0, &format!("page {page}: {why}"));
        }
    }
}

#[test]
fn the_menu_has_room_for_every_row_it_can_have() {
    let mut world = World::new(3, Tuning { begin: true, ..Tuning::at_the_book() });
    world.step(&Input::NONE, &mut Vec::new());
    let rows = LOOK.rows.expect("the game draws it");
    let row = |words: &str, value: Option<&str>| (words.to_string(), value.map(str::to_string));
    let long = vec![row("Resume", None), row("Sound", Some("100%")), row("Music", Some("100%")), row("Effects", Some("on")), row("Controls", None), row("Settings", None), row("Quit to title", None), row("Back", None)];
    let note = Some(("The game is not saved. Leave it all the same? Press again to leave".to_string(), true));
    for title in ["Paused", "Settings", "Paused by someone with a name that goes on"] {
        for chosen in 0..long.len() {
            let menu = menu_view(&rows, title, long.clone(), chosen, note.clone());
            let mut d = DrawList::new();
            world.draw_menu(0, &menu, &mut d);
            assert!(d.first_unscaled().is_none());
            for line in lines(&d, &["menu"], title) {
                assert!(line.on.right() <= SHEETS[0].1 && line.on.bottom() <= 290.0, "{line:?}");
            }
        }
    }
}
