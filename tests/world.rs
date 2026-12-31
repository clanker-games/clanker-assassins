//! The game: its assets folder is its asset list, its frames are ones the GPU draws,
//! and the book is where one dresses.

use std::path::Path;

use engine::assets::check_folder;
use engine::parts::check_gpu;
use engine::prelude::*;
use assassins::bot::{Style, play_out};
use assassins::look::PLAYERS;
use assassins::pages::PAGES;
use assassins::{FASTER, Phase, RELOAD, SLOWER, SWAP, Tuning, World};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn a_player_dresses_while_the_book_is_open_and_wears_it_on_the_page() {
    let (none, ready) = (Input::NONE, Input { a: true, ..Input::NONE });
    let (swap, reload) = (none.holding(SWAP), none.holding(RELOAD));
    let mut world = World::new(1, Tuning::at_the_book());
    // The second has moved, so both are waited for.
    world.step_players(&[none, reload], &mut Vec::new());
    world.step_players(&[none, none], &mut Vec::new());
    for inputs in [[swap, none], [none, none], [reload, none], [none, none], [reload, none], [none, none], [ready, ready]] {
        world.step_players(&inputs, &mut Vec::new());
    }
    assert_eq!(world.phase, Phase::On);
    assert_eq!(world.looks[0], PLAYERS[0].next_outfit(1).next_paint(2));
    assert_eq!(world.looks[1], PLAYERS[1], "what brings one in is not pressed anew");
}

/// Alone, the window gives the second seat an input that holds nothing and is not
/// away: the page must begin all the same.
#[test]
fn one_who_plays_alone_begins_a_page_and_the_other_may_come_later() {
    let script = Script::parse_inline("wait:10 a:4 wait:20").expect("a valid script");
    let run = Run::<World>::new(1, Tuning::at_the_book(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let mut world = runner.into_state();
    assert_eq!(world.phase, Phase::On);
    // Until then someone made of code comes along, unless they are told not to.
    assert!(world.players[0].is_some() && world.players[1].is_some() && world.mate.is_some());
    world.with = false;
    world.step_players(&[Input::NONE; 2], &mut Vec::new());
    assert!(world.players[1].is_none() && world.mate.is_none());
    // The first thing the other does brings them in.
    world.step_players(&[Input::NONE, Input { look: (3, 0), ..Input::NONE }], &mut Vec::new());
    assert!(world.players[1].is_some());
    world.check_invariants().expect("both are well");
}

/// The launcher's time played begins for a friend who comes to a page that is on with the first
/// thing they do, whether Sable had their seat until then or no one.
#[test]
fn the_time_played_of_a_friend_begins_as_they_come_in() {
    for with in [true, false] {
        let mut world = World::new(1, Tuning { begin: true, ..Tuning::at_the_book() });
        world.with = with;
        for _ in 0..30 {
            world.step_players(&[Input::NONE; 2], &mut Vec::new());
        }
        assert_eq!((world.players[1].is_some(), world.mate.is_some()), (with, with));
        assert_eq!((world.in_play(0), world.in_play(1)), (true, false));
        world.step_players(&[Input::NONE, Input { look: (3, 0), ..Input::NONE }], &mut Vec::new());
        world.step_players(&[Input::NONE; 2], &mut Vec::new());
        assert_eq!((world.in_play(0), world.in_play(1)), (true, true));
    }
}

/// A game in 3D is drawn by the GPU in its window. Once the game has scenes,
/// give the script what brings each kind of screen up.
#[test]
fn every_frame_with_a_scene_is_drawn_on_the_gpu() {
    let script = Script::parse_inline("wait:10 right:4 wait:10 a:4 up:40 a:30").expect("a valid script");
    let run = Run::<World>::new(1, Tuning::at_the_book(), script);
    let mut runner = run.runner();
    for frame in 0..=run.end() {
        runner.run_to(frame);
        let mut list = DrawList::new();
        runner.state().draw(&mut list);
        if let Err(why) = check_gpu::<World>(&list) {
            panic!("frame {frame}: {why}");
        }
    }
}

/// The same of every kind of moment the two bots come to on every page.
#[test]
fn a_page_played_through_is_drawn_on_the_gpu() {
    for page in 0..PAGES.len() as u8 {
        play_out(page, 1, [Style::Asked; 2], 60 * 600, |world, _| {
            if world.tick.is_multiple_of(90) || matches!(world.phase, Phase::Over { .. }) {
                let mut list = DrawList::new();
                world.draw_seat(world.tick / 90 % 2, &mut list);
                if let Err(why) = check_gpu::<World>(&list) {
                    panic!("page {page}, step {}: {why}", world.tick);
                }
            }
        });
    }
}

/// What a first player is told: each line fits the picture, names its lessons once, and
/// a page played through has shown and passed most of them.
#[test]
fn a_first_player_is_told_what_matters_when_it_does() {
    use assassins::lessons::{line, of};
    for seat in 0..2 {
        engine::lessons::check_lessons(of(seat)).expect("the lessons are well");
    }
    let mut lines = std::collections::BTreeSet::new();
    for page in 0..PAGES.len() as u8 {
        let world = play_out(page, 2, [Style::Asked; 2], 60 * 600, |world, _| {
            lines.extend((0..2).filter_map(|seat| line(world, seat)));
        });
        for told in &world.lessons {
            assert!(!told.taken.is_empty(), "page {page} tells nothing");
        }
    }
    for line in &lines {
        assert!(assassins::letters::SAID.wide(line) <= 600.0, "{line}");
    }
    assert!(lines.len() >= 7, "{lines:?}");
    println!("{lines:#?}");
}

/// A page that has gone wrong is let go of by holding `start`, and begun again from its
/// end without the book.
#[test]
fn a_page_can_be_let_go_and_begun_again() {
    let mut world = World::new(1, Tuning { begin: true, page: 2, ..Tuning::at_the_book() });
    let step = |world: &mut World, input: Input, count: u32| {
        for _ in 0..count {
            world.step_players(&[input, Input::NONE], &mut Vec::new());
            world.check_invariants().expect("all is as it may be");
        }
    };
    let start = Input { start: true, ..Input::NONE };
    step(&mut world, start, 40);
    step(&mut world, Input::NONE, 2);
    step(&mut world, start, 60);
    assert_eq!(world.phase, Phase::On, "not by a short press or two");
    step(&mut world, start, 20);
    assert!(matches!(world.phase, Phase::Over { why: Some(_), pay: 0, .. }));
    step(&mut world, Input::NONE, 120);
    step(&mut world, Input::NONE.holding(assassins::RELOAD), 1);
    assert_eq!((&world.phase, world.page), (&Phase::On, 2));
    assert!(world.tally.steps < 3 && world.mate.is_some());
}

/// The view follows the mouse as each of the two likes, on the page as in the book.
#[test]
fn a_player_sets_how_fast_their_view_turns() {
    let right = Input { look: (40, 40), ..Input::NONE };
    let turned = |world: &mut World| {
        let was = world.players[0].clone().expect("one plays");
        world.step(&right, &mut Vec::new());
        let now = world.players[0].clone().expect("one plays");
        (now.heading - was.heading, now.tilt - was.tilt)
    };
    let mut world = World::new(1, Tuning { begin: true, ..Tuning::at_the_book() });
    let (as_made, down) = turned(&mut world);
    for _ in 0..3 {
        world.step(&Input::NONE.holding(FASTER), &mut Vec::new());
        world.step(&Input::NONE, &mut Vec::new());
    }
    assert_eq!(world.turns[0].speed, 8);
    let (faster, _) = turned(&mut world);
    assert!(faster > as_made * 1.8, "{as_made} and {faster}");
    world.turns[0].flipped = true;
    assert!(turned(&mut world).1 * down < 0.0);
    for _ in 0..30 {
        world.step(&Input::NONE.holding(SLOWER), &mut Vec::new());
        world.step(&Input::NONE, &mut Vec::new());
    }
    assert_eq!(world.turns[0].speed, 1);
    assert!(turned(&mut world).0 > 0.0);
}

/// A page that came to nothing says what would have helped, and never runs off its sheet.
#[test]
fn a_void_page_says_what_would_have_helped() {
    use assassins::hud::{ROOM, next_time};
    use assassins::letters::PRINTED;
    let whys = ["BOTH ARE DOWN", "YOU BLED OUT", "THE NAME ON THE PAGE GOT AWAY", "DEAD, AND WORTH NOTHING", "THREE DEAD WHO WERE NOT ON THE PAGE", "TWO OF THE STAFF ARE DEAD"];
    for page in 0..PAGES.len() as u8 {
        for odds in 0..3 {
            let world = World::new(3, Tuning { page, odds, begin: true, ..Tuning::at_the_book() });
            for (k, why) in whys.into_iter().enumerate() {
                let told = next_time(&world, why);
                assert!((1..=2).contains(&told.len()), "page {page}: {told:?}");
                let lines = |text: &str| PRINTED.wrap(text, ROOM).len() as f32 * PRINTED.pitch;
                let tall: f32 = told.iter().map(|told| lines(told) + 5.0).sum();
                assert!(80.0 + lines(why) + 21.0 + tall <= 212.0, "page {page} {why}: {tall} tall");
                assert_eq!(told.iter().any(|told| told.contains("EASY")), odds != 0 && k < 2);
            }
            assert!(next_time(&world, "LET GO").is_empty());
        }
    }
}
