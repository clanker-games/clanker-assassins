//! The two kinds of page held level, by two simulated players who fill both from
//! the book to the pay (`src/bot.rs`), and by what the pages pay.
//! `cargo run -q --release --example bots -- PAGE` shows what a run came to.

use assassins::bot::{Style, play_out, play_with};
use assassins::gear::KITS;
use assassins::pages::{PAGES, Tally, Way, pay, total, void};
use assassins::{Event, Phase, World};
use engine::prelude::*;

const QUIET: u8 = 0;
const LOUD: u8 = 1;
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
fn two_fill_the_quiet_page_without_a_soul_the_wiser() {
    // Not every evening: a guard may come by at the wrong moment, as for people.
    let whole = (1..=SEEDS).filter(|&seed| {
        let came = came(QUIET, seed, [Style::Asked; 2]);
        let tally = came.world.tally;
        paid(&came.world) == Ok(100_000) && !tally.alarm && tally.guards + tally.bystanders + tally.found == 0
    });
    let whole = whole.count() as u64;
    assert!(whole * 4 >= SEEDS * 3, "{whole} of {SEEDS}");
}

#[test]
fn two_fill_the_loud_page_through_whoever_comes() {
    let (mut downs, mut revived, mut filled) = (0, 0, 0);
    for seed in 1..=SEEDS {
        let came = came(LOUD, seed, [Style::Asked; 2]);
        filled += u64::from(paid(&came.world).is_ok_and(|pay| pay >= 75_000));
        // It is a fight: the house is up, and more come more than once.
        assert!(came.world.tally.alarm && came.waves >= 3, "seed {seed}: {} waves", came.waves);
        assert!(came.world.tally.guards >= 10, "seed {seed}: {:?}", came.world.tally);
        (downs, revived) = (downs + came.downs, revived + came.revived);
    }
    assert!(filled * 4 >= SEEDS * 3, "{filled} of {SEEDS}");
    // Now and then one goes down, and the other brings them back.
    assert!(downs > 0 && revived > 0, "{downs} down, {revived} brought back");
}

#[test]
fn shooting_through_the_quiet_page_does_not_fill_it() {
    for seed in 1..=SEEDS {
        let came = came(QUIET, seed, [Style::Wild; 2]);
        assert!(paid(&came.world).is_err(), "seed {seed} paid {:?}", paid(&came.world));
    }
}

#[test]
fn both_pay_the_same_at_best_and_take_about_as_long() {
    let best = |way| {
        total(&pay(way, &Tally::best(way)))
    };
    let (quiet, loud) = (best(Way::Quiet), best(Way::Loud));
    assert!((quiet - loud).abs() * 10 <= quiet, "{quiet} and {loud}");
    let time = |page| {
        let steps: u32 = (1..=SEEDS).map(|seed| came(page, seed, [Style::Asked; 2]).world.tally.steps).sum();
        steps as f32 / SEEDS as f32
    };
    let (quiet, loud) = (time(QUIET), time(LOUD));
    assert!(quiet < loud * 2.0 && loud < quiet * 2.0, "{} s and {} s", quiet / 60.0, loud / 60.0);
}

#[test]
fn each_more_who_die_cost_a_quiet_page_dear_and_the_third_voids_it() {
    let of = |guards, bystanders| Tally { mark: true, alarm: true, guards, bystanders, ..Tally::default() };
    let much = |tally: &Tally| total(&pay(Way::Quiet, tally));
    assert!(much(&of(1, 0)) < much(&of(0, 0)) && much(&of(2, 0)) < much(&of(1, 0)));
    assert!(much(&of(0, 1)) < much(&of(1, 0)), "a bystander costs more than a guard");
    assert!(void(Way::Quiet, &of(2, 0)).is_none() && void(Way::Quiet, &of(2, 1)).is_some());
    // A loud page minds no guard, and two of the staff void it.
    assert_eq!(total(&pay(Way::Loud, &of(0, 0))), total(&pay(Way::Loud, &of(30, 0))));
    assert!(void(Way::Loud, &of(30, 1)).is_none() && void(Way::Loud, &of(0, 2)).is_some());
}

#[test]
fn one_alone_can_fill_a_quiet_page() {
    let filled = (1..=SEEDS).filter(|&seed| paid(&came(QUIET, seed, [Style::Away, Style::Asked]).world).is_ok()).count();
    assert!(filled as u64 * 2 >= SEEDS, "{filled} of {SEEDS}");
}

/// Every kit the Ledger offers fills the kind of page it is for, in both hands, and
/// no loud one gets by at a quiet page.
#[test]
fn every_kit_is_of_use_on_its_own_kind_of_page() {
    const RUNS: u64 = 8;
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
                let (quiet, loud) = (filled(QUIET, k), filled(LOUD, k));
                let own = if k < 3 { quiet } else { loud };
                assert!(own * 4 >= RUNS * 3, "{name} fills its own {own} times of {RUNS}");
                assert!(k < 3 || quiet == 0, "{name} fills a quiet page {quiet} times");
                println!("{name}: quiet {quiet}, loud {loud} of {RUNS}");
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

/// The quiet page has other ways in than a hand round a neck: the lamp over the hall,
/// and the glass at the bar. No one who finds him thinks of murder, and that pays.
#[test]
fn bad_luck_fills_the_quiet_page_too_and_pays_more() {
    let runs = |style: Style| (1..=8).map(|seed| came(QUIET, seed, [style; 2]).world).collect::<Vec<_>>();
    let lamp = runs(Style::Lamp);
    let paid_lamp = lamp.iter().filter(|world| paid(world).is_ok() && world.tally.mishap).count();
    assert!(paid_lamp >= 6, "the lamp: {paid_lamp} of 8");
    let glass = runs(Style::Poison);
    let best = total(&pay(Way::Quiet, &Tally::best(Way::Quiet)));
    let clean = glass.iter().filter(|world| paid(world) == Ok(best)).count();
    assert!(clean >= 6, "the glass: {clean} of 8");
}
