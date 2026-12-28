//! What stays from one evening to the next: the kits and clothes the two chose, what
//! each page has paid at best, the stamps it bears, and what the first player has been
//! told already.

use engine::lessons::Lessons;
use serde::{Deserialize, Serialize};

use crate::gear::Kit;
use crate::look::Look;
use crate::pages::{Odds, PAGES, Page, Tally};
use crate::player::Turns;
use crate::people::steps;
use crate::{SEATS, World, lessons, training};

/// What earns a stamp on a page: one way to have done it that is worth coming back for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feat {
    /// No one grew sure of either of the two.
    Unseen,
    /// The name died of bad luck.
    Luck,
    /// Neither took anyone's clothes.
    Own,
    /// Not a shot fired by the two.
    NoShot,
    /// Done inside so many minutes.
    Quick(u8),
    /// Neither of the two went down.
    Stood,
    /// Everything there was to take.
    All,
    /// All the papers there were to burn.
    Ash,
    /// No long gun fired.
    Sidearms,
    /// On hard odds.
    Hard,
}

impl Feat {
    /// Its words, of at most eighteen letters.
    pub fn name(self) -> &'static str {
        match self {
            Feat::Unseen => "Never made out",
            Feat::Luck => "Bad luck",
            Feat::Own => "In our own clothes",
            Feat::NoShot => "Not a shot fired",
            Feat::Quick(2) => "Inside two minutes",
            Feat::Quick(3) => "Inside 3 minutes",
            Feat::Quick(4) => "Inside 4 minutes",
            Feat::Quick(5) => "Inside 5 minutes",
            Feat::Quick(_) => "In good time",
            Feat::Stood => "Neither of us fell",
            Feat::All => "Every last bag",
            Feat::Ash => "Every last page",
            Feat::Sidearms => "Sidearms only",
            Feat::Hard => "On hard odds",
        }
    }

    /// Whether a page that was filled with `tally` on `odds` earns it.
    pub fn earned(self, page: &Page, tally: &Tally, odds: Odds) -> bool {
        match self {
            Feat::Unseen => !tally.seen && !tally.alarm,
            Feat::Luck => tally.mishap,
            Feat::Own => !tally.dressed,
            Feat::NoShot => tally.shots == 0,
            Feat::Quick(minutes) => tally.steps <= steps(60.0) * u32::from(minutes),
            Feat::Stood => tally.downs == 0,
            Feat::All | Feat::Ash => tally.loot >= page.loot.count,
            Feat::Sidearms => tally.long == 0,
            Feat::Hard => odds == Odds::Hard,
        }
    }
}

/// How many stamps a page has room for, and all of them together.
pub const STAMPS: usize = 4;
pub const EVERY: usize = STAMPS * PAGES.len();

/// The stamps a filled page earns, a bit for each of the page's own.
pub fn stamps(page: &Page, tally: &Tally, odds: Odds) -> u8 {
    page.feats.iter().enumerate().filter(|(_, feat)| feat.earned(page, tally, odds)).fold(0, |all, (k, _)| all | 1 << k)
}

/// The step after a page is over at which the new stamp `k` comes down.
pub fn lands(k: u32) -> u32 {
    40 + 22 * k
}

fn yes() -> bool {
    true
}

/// What is saved. Its own type, so that a save outlives a change to `World`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    #[serde(default)]
    pub page: u8,
    #[serde(default)]
    pub odds: Odds,
    pub looks: [Look; SEATS],
    pub kits: [[Kit; 2]; SEATS],
    /// By the page's name, since a later build may put a page between two others.
    #[serde(default)]
    pub pages: Vec<Filled>,
    /// The first player's own. The second is whoever sits beside them tonight.
    #[serde(default)]
    pub lessons: Lessons,
    /// Theirs too: how the view follows their mouse.
    #[serde(default)]
    pub turns: Turns,
    /// Whether someone comes along with one who plays alone.
    #[serde(default = "yes")]
    pub with: bool,
    /// The training rooms gone through, by their names.
    #[serde(default)]
    pub learnt: Vec<String>,
    /// Whether the first screen has been answered.
    #[serde(default)]
    pub greeted: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Filled {
    pub name: String,
    pub best: i32,
    pub stamps: u8,
}

impl Kept {
    pub fn of(world: &World) -> Kept {
        let pages = PAGES.iter().zip(world.best.iter().zip(&world.stamps));
        Kept {
            page: world.page,
            odds: world.odds,
            looks: world.looks,
            kits: world.kits,
            pages: pages
                .filter(|(_, (best, stamps))| **best > 0 || **stamps > 0)
                .map(|(page, (&best, &stamps))| Filled { name: page.name.to_string(), best, stamps })
                .collect(),
            lessons: world.lessons[0].clone(),
            turns: world.turns[0],
            with: world.with,
            learnt: training::names(world.learnt),
            greeted: world.greets.is_none(),
        }
    }

    /// Puts what was kept into a world that has just begun. A page this build does not
    /// have is left out, and a kit is made one that can be carried.
    pub fn put(self, world: &mut World) {
        world.page = self.page % PAGES.len() as u8;
        world.odds = self.odds;
        world.with = self.with;
        world.learnt = training::learnt(&self.learnt);
        // Once, and one who has been in a room knows where they are.
        world.greets = world.greets.filter(|_| !self.greeted && world.learnt == 0);
        world.looks = self.looks;
        world.turns[0] = self.turns.faster(0);
        world.kits = self.kits.map(|kits| kits.map(Kit::mended));
        for filled in self.pages {
            if let Some(k) = PAGES.iter().position(|page| page.name == filled.name) {
                world.best[k] = filled.best.max(0);
                world.stamps[k] = filled.stamps & ((1 << STAMPS) - 1);
            }
        }
        world.lessons[0] = self.lessons;
        world.lessons[0].taken.retain(|taken| lessons::of(0).iter().any(|lesson| lesson.name == taken.lesson));
    }
}
