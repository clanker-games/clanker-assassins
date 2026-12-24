//! What each pair of kits comes to on a page, over many runs of two simulated
//! players: `cargo run -q --release --example kits -- PAGE [SEEDS]`.

use assassins::bot::{Style, play_with};
use assassins::gear::KITS;
use assassins::pages::PAGES;
use assassins::{Event, Phase};

#[derive(Default)]
struct Sum {
    filled: u32,
    pay: i64,
    seconds: u32,
    downs: u32,
    alarms: u32,
    dead: u32,
    gear: [u32; 7],
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let page: u8 = args.first().and_then(|a| a.parse().ok()).unwrap_or(0);
    let seeds: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(16);
    println!("{}: of {seeds} runs, filled, mean pay, seconds, downs, alarms, others dead, and gear used: thrown, answered, bonked, flash, blast, mended, jam", PAGES[page as usize].name);
    let pairs: Vec<(usize, usize)> = (0..KITS.len()).flat_map(|a| (a..KITS.len()).map(move |b| (a, b))).filter(|(a, b)| a == b || b - a == 1 || a / 3 == b / 3).collect();
    let lines: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = pairs.iter().map(|&(a, b)| scope.spawn(move || line(page, seeds, a, b))).collect();
        runs.into_iter().map(|run| run.join().expect("it ran")).collect()
    });
    for line in lines {
        println!("{line}");
    }
}

fn line(page: u8, seeds: u64, a: usize, b: usize) -> String {
    let mut sum = Sum::default();
    for seed in 1..=seeds {
        let world = play_with(page, seed, [Style::Asked; 2], [KITS[a].1, KITS[b].1], 60 * 600, |_, events| {
            for event in events {
                match event {
                    Event::Downed { .. } => sum.downs += 1,
                    Event::Threw { .. } => sum.gear[0] += 1,
                    Event::Answered { .. } => sum.gear[1] += 1,
                    Event::Bonked { .. } => sum.gear[2] += 1,
                    Event::Flashed { .. } => sum.gear[3] += 1,
                    Event::Blasted { .. } => sum.gear[4] += 1,
                    Event::Mended { .. } => sum.gear[5] += 1,
                    Event::Jammed { .. } => sum.gear[6] += 1,
                    _ => {}
                }
            }
        });
        if let Phase::Over { why: None, pay, .. } = world.phase {
            sum.filled += 1;
            sum.pay += i64::from(pay);
        }
        sum.seconds += world.tally.steps / 60;
        sum.alarms += u32::from(world.tally.alarm);
        sum.dead += u32::from(world.tally.guards + world.tally.bystanders);
    }
    let count = seeds as f32;
    format!(
        "{:>8} + {:<8} {:>3} filled  {:>7}  {:>4.0} s  downs {:.1}  alarms {:>2}  dead {:>4.1}  gear {:?}",
        KITS[a].0, KITS[b].0, sum.filled, sum.pay / seeds as i64, sum.seconds as f32 / count, sum.downs as f32 / count, sum.alarms,
        sum.dead as f32 / count, sum.gear,
    )
}
