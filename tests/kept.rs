//! What a player finds again when they come back: kits, clothes, the best of each page
//! and its stamps, and no lesson twice.

use assassins::bot::{Style, play_out};
use assassins::gear::KITS;
use assassins::kept::{EVERY, Feat, Kept, STAMPS, stamps};
use assassins::pages::{Odds, PAGES, Tally, Way};
use assassins::player::Turns;
use assassins::{Phase, Tuning, World};
use engine::prelude::*;

#[test]
fn what_the_two_chose_and_earned_is_there_the_next_time() {
    let mut world = play_out(0, 1, [Style::Asked; 2], 60 * 600, |_, _| {});
    assert!(matches!(world.phase, Phase::Over { why: None, .. }));
    assert!(world.best[0] > 0 && world.stamps[0] != 0);
    world.kits[1][1] = KITS[5].1;
    world.looks[0] = world.looks[0].next_outfit(2).next_paint(3);
    world.turns[0] = Turns { speed: 8, flipped: true };
    let save = world.save().expect("it can be saved at any time");
    let again = World::load(9, Tuning::at_the_book(), &save).expect("it loads");
    assert_eq!((&again.kits, &again.looks, &again.best, &again.stamps), (&world.kits, &world.looks, &world.best, &world.stamps));
    assert_eq!((&again.lessons[0], again.turns[0]), (&world.lessons[0], world.turns[0]));
    assert!(matches!(again.phase, Phase::Book { .. }), "it opens on the book");
    assert_eq!(again.save(), Some(save));
}

#[test]
fn a_save_of_another_build_loads_with_what_is_known() {
    let world = World::new(1, Tuning::at_the_book());
    let mut kept = Kept::of(&world);
    kept.page = 200;
    kept.kits[0][0].long = Some(77);
    kept.kits[0][0].side = 99;
    kept.pages.push(assassins::kept::Filled { name: "A PAGE TORN OUT".into(), best: 5, stamps: 255 });
    kept.pages.push(assassins::kept::Filled { name: PAGES[2].name.into(), best: 70_000, stamps: 255 });
    let world = World::load(1, Tuning::at_the_book(), &Save::of(&kept)).expect("it loads");
    world.check_invariants().expect("all is as it may be");
    assert_eq!((world.kits[0][0].long, world.kits[0][0].side), (None, 0));
    assert_eq!((world.best[2], world.stamps[2]), (70_000, 0b1111));
}

#[test]
fn every_page_has_stamps_worth_coming_back_for() {
    for page in &PAGES {
        for (k, feat) in page.feats.iter().enumerate() {
            assert!(feat.name().len() <= 18, "{}", feat.name());
            assert!(!page.feats[..k].contains(feat), "{} twice on {}", feat.name(), page.name);
        }
        let clean = Tally::best(page);
        assert_eq!(stamps(page, &clean, Odds::Hard).count_ones() as usize, STAMPS, "{}", page.name);
        let worst = Tally { mark: true, alarm: true, seen: true, dressed: true, shots: 90, long: 80, downs: 3, loot: page.loot.least, steps: 60 * 3000, ..Tally::default() };
        assert_eq!(stamps(page, &worst, Odds::Fair), 0, "{}", page.name);
        assert_eq!(page.feats.contains(&Feat::Unseen), page.way == Way::Quiet);
    }
    assert_eq!(EVERY, 48);
}

/// What two bots who know the pages get, so that no stamp is out of anyone's reach.
#[test]
fn the_stamps_can_be_earned() {
    let all: Vec<(usize, u8)> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..PAGES.len())
            .map(|page| {
                scope.spawn(move || {
                    let mut had = 0;
                    for seed in 1..=6 {
                        for style in [Style::Asked, Style::Lamp, Style::Poison] {
                            let world = play_out(page as u8, seed, [style; 2], 60 * 600, |_, _| {});
                            had |= world.stamps[page];
                        }
                    }
                    (page, had)
                })
            })
            .collect();
        runs.into_iter().map(|run| run.join().expect("it plays")).collect()
    });
    for (page, had) in all {
        let names: Vec<_> = PAGES[page].feats.iter().enumerate().filter(|(k, _)| had >> k & 1 == 0).map(|(_, feat)| feat.name()).collect();
        println!("{}: not had {names:?}", PAGES[page].name);
        assert!(had.count_ones() >= 2, "{}: {names:?}", PAGES[page].name);
    }
}

/// Who did what adds up to what was done, and begins anew with the next page.
#[test]
fn the_deeds_of_the_two_add_up() {
    let world = play_out(1, 3, [Style::Asked; 2], 60 * 600, |_, _| {});
    assert!(matches!(world.phase, Phase::Over { why: None, .. }));
    let sum = |of: fn(&assassins::Deeds) -> u16| world.deeds.iter().map(of).sum::<u16>();
    // The name is one more than the guards.
    assert_eq!(sum(|deeds| deeds.down), world.tally.guards + 1);
    assert_eq!(sum(|deeds| deeds.shots), world.tally.shots);
    assert_eq!(sum(|deeds| deeds.fell), world.tally.downs);
    assert!(world.deeds.iter().all(|deeds| deeds.met > 0 && deeds.met <= deeds.shots && deeds.down > 0));
    let mut world = world;
    world.open_page();
    assert_eq!(world.deeds, [assassins::Deeds::default(); 2]);
}
