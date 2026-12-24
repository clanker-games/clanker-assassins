//! What people say: that it fits over a head, and that a guard says what he makes of a
//! noise.

use assassins::bot::{Style, play_out};
use assassins::pages::PAGES;
use assassins::people::Kind;
use assassins::words::{Line, Said, says};

const LINES: [Line; 12] = [
    Line::Wonders, Line::Goes, Line::Settles, Line::Sees, Line::Lost, Line::Calls, Line::Answers, Line::Runs, Line::Begs, Line::Dazed,
    Line::Talks, Line::Idles,
];

#[test]
fn every_line_is_short_enough_to_read_in_passing() {
    for page in &PAGES {
        for line in LINES {
            for kind in [Kind::Mark, Kind::Guard, Kind::Guest, Kind::Clerk, Kind::Heavy] {
                for pick in 0..12 {
                    let words = says(Said { line, pick, left: 1 }, kind, &page.talk);
                    assert!((3..=30).contains(&words.len()), "{words}");
                    assert!(words.ends_with(['.', '?', '!']) && words.is_ascii(), "{words}");
                }
            }
        }
    }
}

#[test]
fn on_every_page_something_is_said_and_never_by_one_who_lies_there() {
    for page in 0..PAGES.len() as u8 {
        let mut said = 0;
        play_out(page, 4, [Style::Asked; 2], 60 * 200, |world, _| {
            for seat in 0..2 {
                for (k, words, _) in world.heard(seat) {
                    assert!(world.people[k].is_up() && !words.is_empty(), "{words}");
                    said += 1;
                }
            }
        });
        assert!(said > 60, "page {page}: {said}");
    }
}
