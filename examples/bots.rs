//! Two simulated players at a page: `cargo run -q --release --example bots -- PAGE[:easy|:hard]
//! [SEEDS] [asked|wild|lamp|poison|solo|mate] [KIT KIT] [LOUDLY]`, what came of each seed on a line,
//! with the kits of those numbers, and with a last word every event but steps.

// What a step costs is asked here. The game itself reads no clock.
#![allow(clippy::disallowed_types)]

use assassins::bot::{Style, play_on};
use assassins::gear::{KITS, Kit};
use assassins::pages::{Odds, PAGES};
use assassins::{Event, Phase};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (page, odds) = args.first().map_or(("0", ""), |a| a.split_once(':').unwrap_or((a, "")));
    let page: u8 = page.parse().unwrap_or(0);
    let odds = Odds::ALL.into_iter().find(|one| one.name().eq_ignore_ascii_case(odds)).unwrap_or_default();
    let seeds: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(4);
    let styles = match args.get(2).map(String::as_str) {
        Some("wild") => [Style::Wild; 2],
        Some("lamp") => [Style::Lamp; 2],
        Some("poison") => [Style::Poison; 2],
        Some("solo") => [Style::Asked, Style::Away],
        Some("mate") => [Style::Asked, Style::Along],
        _ => [Style::Asked; 2],
    };
    let kit = |seat: usize| {
        let named = args.get(3 + seat).and_then(|a| a.parse::<usize>().ok());
        named.map_or(Kit::first(PAGES[page as usize].way, seat), |k| KITS[k].1)
    };
    let kits = [kit(0), kit(1)];
    let loudly = args.len() > 5;
    for seed in 1..=seeds {
        let start = std::time::Instant::now();
        let (mut downs, mut waves, mut worst) = (0, 0, 0.0f32);
        let mut last = start;
        let world = play_on((page, odds), seed, styles, kits, 60 * 900, |world, events| {
            worst = worst.max(last.elapsed().as_secs_f32() * 1000.0);
            for event in events {
                downs += u32::from(matches!(event, Event::Downed { .. }));
                waves += u32::from(matches!(event, Event::Wave { .. }));
                let small = matches!(event, Event::Step { .. } | Event::Struck { .. } | Event::Shot { .. } | Event::DoorOpened { .. });
                if loudly && !small {
                    let at: Vec<String> = world.left().map(|(_, p)| format!("{:.1},{:.1} {:.0}", p.pos.x, p.pos.y, p.health)).collect();
                    println!("{:6.1}s {event:?}  [{}]", world.tick as f32 / 60.0, at.join(" | "));
                }
            }
            last = std::time::Instant::now();
        });
        let end = match &world.phase {
            Phase::Over { why: None, pay, .. } => format!("filled ${pay}"),
            Phase::Over { why: Some(why), .. } => format!("void: {why}"),
            _ => "not over".to_string(),
        };
        let step = start.elapsed().as_secs_f32() * 1000.0 / world.tick as f32;
        let at: Vec<String> = world.left().map(|(_, p)| format!("{:.1},{:.1}", p.pos.x, p.pos.y)).collect();
        let t = world.tally;
        println!(
            "seed {seed}: {end}, {:.0} s, alarm {}, guards {}, bystanders {}, found {}, downs {downs}, waves {waves}, {step:.3} ms a step, {worst:.1} worst, at {}",
            t.steps as f32 / 60.0, t.alarm, t.guards, t.bystanders, t.found, at.join(" "),
        );
    }
}
