//! The two kinds of page held level, by two simulated players who fill both from
//! the book to the pay (`src/bot.rs`), and by what the pages pay.
//! `cargo run -q --release --example bots -- PAGE` shows what a run came to.

use assassins::bot::{Style, play_on, play_out, play_with};
use assassins::gear::KITS;
use assassins::pages::{Odds, PAGES, Tally, Way, pay, pay_on, total, void};
use assassins::{Event, Phase, World};
use engine::prelude::*;

const QUIET: u8 = 0;
const LOUD: u8 = 1;
const FERRY: u8 = 2;
const FREIGHT: u8 = 3;
const MARRS: u8 = 4;
const PARTY: u8 = 5;
const STORM: u8 = 6;
const PASSAGE: u8 = 7;
const PAPERS: u8 = 8;
const CURTAIN: u8 = 9;
const HOUSE: u8 = 10;
const GHOST: u8 = 11;
const SEEDS: u64 = 12;
/// Ten minutes, in steps: longer than any page takes.
const LONG: u32 = 60 * 600;

struct Came {
    world: World,
    downs: u32,
    revived: u32,
    waves: u32,
}

fn came(page: u8, seed: u64, styles: [Style; 2]) -> Came {
    let (mut downs, mut revived, mut waves) = (0, 0, 0);
    let world = play_out(page, seed, styles, LONG, |world, events| {
        world.check_invariants().unwrap_or_else(|why| panic!("page {page}, seed {seed}, step {}: {why}", world.tick));
        for event in events {
            downs += u32::from(matches!(event, Event::Downed { .. }));
            revived += u32::from(matches!(event, Event::Revived { .. }));
            waves += u32::from(matches!(event, Event::Wave { .. }));
        }
    });
    Came { world, downs, revived, waves }
}

/// What a page paid, or why it is void.
fn paid(world: &World) -> Result<i32, String> {
    match &world.phase {
        Phase::Over { why: None, pay, .. } => Ok(*pay),
        Phase::Over { why: Some(why), .. } => Err(why.clone()),
        other => Err(format!("{other:?}")),
    }
}

#[test]
fn two_fill_the_quiet_pages_without_a_soul_the_wiser() {
    // Not every evening: a guard may come by at the wrong moment, as for people.
    for page in [QUIET, FERRY, PARTY, CURTAIN, GHOST] {
        let whole = (1..=SEEDS).filter(|&seed| {
            let came = came(page, seed, [Style::Asked; 2]);
            let tally = came.world.tally;
            paid(&came.world) == Ok(100_000) && !tally.alarm && tally.guards + tally.bystanders + tally.found == 0
        });
        let whole = whole.count() as u64;
        assert!(whole * 4 >= SEEDS * 3, "page {page}: {whole} of {SEEDS}");
    }
    // Two at one time leave more to go wrong.
    let filled = (1..=SEEDS).filter(|&seed| paid(&came(MARRS, seed, [Style::Asked; 2]).world).is_ok()).count() as u64;
    let whole = (1..=SEEDS).filter(|&seed| paid(&came(MARRS, seed, [Style::Asked; 2]).world) == Ok(100_000)).count() as u64;
    assert!(filled * 4 >= SEEDS * 3 && whole * 2 >= SEEDS, "{filled} filled and {whole} whole of {SEEDS}");
}

#[test]
fn two_fill_the_loud_pages_through_whoever_comes() {
    let (mut downs, mut revived) = (0, 0);
    for page in [LOUD, FREIGHT, STORM, PAPERS, HOUSE] {
        let mut filled = 0;
        for seed in 1..=SEEDS {
            let came = came(page, seed, [Style::Asked; 2]);
            filled += u64::from(paid(&came.world).is_ok_and(|pay| pay >= 75_000));
            // It is a fight: the house is up, and more come more than once.
            assert!(came.world.tally.alarm && came.waves >= 2, "page {page}, seed {seed}: {} waves", came.waves);
            assert!(came.world.tally.guards >= 10, "page {page}, seed {seed}: {:?}", came.world.tally);
            (downs, revived) = (downs + came.downs, revived + came.revived);
        }
        assert!(filled * 4 >= SEEDS * 3, "page {page}: {filled} of {SEEDS}");
    }
    // Now and then one goes down, and the other brings them back.
    assert!(downs > 0 && revived > 0, "{downs} down, {revived} brought back");
}

#[test]
fn shooting_through_a_quiet_page_does_not_fill_it() {
    for (page, seed) in [QUIET, FERRY, MARRS, PARTY, PASSAGE, CURTAIN, GHOST].into_iter().flat_map(|page| (1..=SEEDS).map(move |seed| (page, seed))) {
        let came = came(page, seed, [Style::Wild; 2]);
        assert!(paid(&came.world).is_err(), "page {page}, seed {seed} paid {:?}", paid(&came.world));
    }
}

#[test]
fn both_pay_the_same_at_best_and_take_about_as_long() {
    let best = PAGES.iter().map(|page| total(&pay(page, &Tally::best(page)))).collect::<Vec<_>>();
    let (least, most) = (best.iter().min().expect("pages"), best.iter().max().expect("pages"));
    assert!((most - least) * 10 <= *most, "{best:?}");
    let time = |page| {
        let steps: u32 = (1..=SEEDS).map(|seed| came(page, seed, [Style::Asked; 2]).world.tally.steps).sum();
        steps as f32 / SEEDS as f32
    };
    for (quiet, loud) in [(QUIET, LOUD), (FERRY, FREIGHT), (PARTY, STORM), (PASSAGE, FREIGHT), (PASSAGE, PAPERS), (CURTAIN, HOUSE), (GHOST, HOUSE)] {
        let (quiet, loud) = (time(quiet), time(loud));
        assert!(quiet < loud * 2.0 && loud < quiet * 2.0, "{} s and {} s", quiet / 60.0, loud / 60.0);
    }
}

#[test]
fn each_more_who_die_cost_a_quiet_page_dear_and_the_third_voids_it() {
    let of = |guards, bystanders| Tally { mark: true, alarm: true, guards, bystanders, ..Tally::default() };
    let (quiet, loud) = (&PAGES[QUIET as usize], &PAGES[LOUD as usize]);
    let much = |tally: &Tally| total(&pay(quiet, tally));
    assert!(much(&of(1, 0)) < much(&of(0, 0)) && much(&of(2, 0)) < much(&of(1, 0)));
    assert!(much(&of(0, 1)) < much(&of(1, 0)), "a bystander costs more than a guard");
    assert!(void(Way::Quiet, &of(2, 0)).is_none() && void(Way::Quiet, &of(2, 1)).is_some());
    // A loud page minds no guard, and two of the staff void it.
    assert_eq!(total(&pay(loud, &of(0, 0))), total(&pay(loud, &of(30, 0))));
    assert!(void(Way::Loud, &of(30, 1)).is_none() && void(Way::Loud, &of(0, 2)).is_some());
}

#[test]
fn one_alone_can_fill_a_quiet_page() {
    for page in [QUIET, FERRY, MARRS, PARTY, PASSAGE, CURTAIN, GHOST] {
        let filled = (1..=SEEDS).filter(|&seed| paid(&came(page, seed, [Style::Away, Style::Asked]).world).is_ok()).count();
        assert!(filled as u64 * 2 >= SEEDS, "page {page}: {filled} of {SEEDS}");
    }
}

/// Every kit the Ledger offers fills the kind of page it is for, in both hands, and
/// no loud one gets by at a quiet page.
#[test]
fn every_kit_is_of_use_on_its_own_kind_of_page() {
    const RUNS: u64 = 12;
    let filled = |page: u8, k: usize| {
        let runs = (1..=RUNS).filter(|&seed| {
            let world = play_with(page, seed, [Style::Asked; 2], [KITS[k].1; 2], LONG, |world, _| {
                world.check_invariants().unwrap_or_else(|why| panic!("page {page}, kit {k}, seed {seed}, step {}: {why}", world.tick));
            });
            paid(&world).is_ok()
        });
        runs.count() as u64
    };
    std::thread::scope(|scope| {
        for (k, (name, _)) in KITS.iter().enumerate() {
            let filled = &filled;
            scope.spawn(move || {
                let came = [QUIET, LOUD, FERRY, FREIGHT, PARTY, STORM, PASSAGE, PAPERS, CURTAIN, HOUSE].map(|page| filled(page, k));
                println!("{name}: {came:?} of {RUNS}");
                for [quiet, loud] in [[came[0], came[1]], [came[2], came[3]], [came[4], came[5]], [came[6], came[7]], [came[8], came[9]]] {
                    let own = if k < 3 { quiet } else { loud };
                    assert!(own * 3 >= RUNS * 2, "{name} fills its own {own} times of {RUNS}");
                    // Once in a long while two run in, shoot him and are gone, for a third of the pay.
                    assert!(k < 3 || quiet <= 1, "{name} fills a quiet page {quiet} times");
                }
            });
        }
    });
}

#[test]
fn a_run_comes_to_the_same_world_twice() {
    for page in 0..PAGES.len() as u8 {
        let twice = [0, 1].map(|_| came(page, 3, [Style::Asked; 2]).world);
        assert_eq!(twice[0], twice[1]);
    }
}

/// A quiet page has other ways in than a hand round a neck: at the gallery the lamp
/// over the hall and the glass at the bar, at the pier the crane, for whoever takes a
/// docker's clothes, and the edge of the quay, at the opera the weight over the stage and
/// the rail of the balcony. No one who finds him thinks of murder,
/// and that pays.
#[test]
fn bad_luck_fills_a_quiet_page_too_and_pays_more() {
    for page in [QUIET, FERRY, PARTY, CURTAIN] {
        let best = total(&pay(&PAGES[page as usize], &Tally::best(&PAGES[page as usize])));
        assert_eq!(best, 110_000);
        for style in [Style::Lamp, Style::Poison] {
            // At the lodge the two know only the wall over the valley.
            // The lamp in the hall hangs over so many that the two have to run for it.
            let least = if (page, style) == (QUIET, Style::Lamp) { 1 } else { best };
            let worlds = (1..=8).map(|seed| came(page, seed, [style; 2]).world);
            let filled = worlds.filter(|world| paid(world).is_ok_and(|pay| pay >= least) && world.tally.mishap).count();
            assert!(filled >= 6, "page {page}, {style:?}: {filled} of 8");
        }
    }
}

/// The odds the two choose in the book: hard ones pay half as much again and are
/// harder, and still can be beaten; easy ones pay less and forgive.
#[test]
fn hard_odds_are_harder_and_pay_for_it() {
    for page in &PAGES {
        let best = |odds| total(&pay_on(page, &Tally::best(page), odds));
        assert!(best(Odds::Easy) < best(Odds::Fair) && best(Odds::Hard) == best(Odds::Fair) * 3 / 2);
    }
    let come = |page: u8, odds: Odds| {
        let (mut downs, mut filled) = (0, 0);
        // Hard ones go either way, so it takes more evenings to say how often.
        for seed in 1..=if odds == Odds::Hard { SEEDS * 2 } else { SEEDS } {
            let kits = [0, 1].map(|seat| assassins::gear::Kit::first(PAGES[page as usize].way, seat));
            let world = play_on((page, odds), seed, [Style::Asked; 2], kits, LONG, |world, _| {
                world.check_invariants().unwrap_or_else(|why| panic!("page {page}, {odds:?}, seed {seed}: {why}"));
            });
            downs += u32::from(world.tally.downs);
            filled += u32::from(paid(&world).is_ok());
        }
        (downs, filled)
    };
    let (easy, hard): (Vec<_>, Vec<_>) = (0..PAGES.len() as u8).map(|page| (come(page, Odds::Easy), come(page, Odds::Hard))).unzip();
    assert!(easy.iter().all(|(_, filled)| *filled >= 9), "{easy:?}");
    assert!(hard.iter().all(|(_, filled)| *filled >= 12), "{hard:?}");
    let downs = |of: &[(u32, u32)]| of.iter().map(|(downs, _)| downs).sum::<u32>();
    assert!(downs(&hard) > (downs(&easy) * 3 + 4) * 2, "{} and {}", downs(&hard), downs(&easy));
}
