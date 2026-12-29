//! What people say: a line over someone's head for a moment, when what they are about
//! changes, and now and then when nothing does. It tells the two what a guard has made
//! of a noise, and who the name on the page is.

use engine::prelude::*;

use crate::place::Stand;
use serde::{Deserialize, Serialize};

use crate::{Event, World};
use crate::hud::{AMBER, INK, RED};
use crate::people::{Kind, Mind, Person, steps};

/// What sort of line it is. The words themselves are in `says`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Line {
    /// Something caught an eye or an ear.
    Wonders,
    /// They go to see.
    Goes,
    /// And it was nothing.
    Settles,
    /// They made someone out.
    Sees,
    /// They lost whoever it was.
    Lost,
    Calls,
    Answers,
    Runs,
    Begs,
    Dazed,
    /// The name talks, as the page has it.
    Talks,
    /// A guest, or one of the staff, or a guard with nothing to do.
    Idles,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    pub line: Line,
    /// Which of its words.
    pub pick: u8,
    pub left: u8,
}

/// How long a line stands, and how near one of the two has to be for it to be said.
const STANDS: u8 = 110;
const HEARD: f32 = 16.0;
/// How far off a guard's boots are heard, and how far off they are heard as near.
const BOOTS: f32 = 12.0;
const BOOTS_NEAR: f32 = 5.0;
/// How often the name says something, and how often anyone else does.
const TALKS: u32 = steps(17.0);
const IDLES: u32 = steps(41.0);
/// How far off a line can be read.
const READ: f32 = 24.0;

const GUESTS: [&str; 6] =
    ["Have you met the host?", "I never know what to say.", "Is there more of this?", "One hears such things.", "Lovely. What is it?", "I should not have come."];
const STAFF: [&str; 4] = ["Nearly done here.", "Mind your step.", "They never say thanks.", "Is it still not nine?"];
const GUARDS: [&str; 5] = ["Quiet night.", "My feet hurt.", "All clear.", "Did you lock the back?", "Who keeps moving that?"];

/// The words of a line, `talk` being the page's for its name.
pub fn says(said: Said, kind: Kind, talk: &[&'static str; 4]) -> &'static str {
    let of = |all: &[&'static str]| all[usize::from(said.pick) % all.len()];
    let armed = kind.is_armed();
    match said.line {
        Line::Wonders => of(&["Hm?", "What was that?", "Hello?"]),
        Line::Goes if armed => of(&["I'll take a look.", "Who's there?", "Something over there."]),
        Line::Goes => of(&["What is that?", "Is someone there?"]),
        Line::Settles => of(&["Nothing.", "Must be the pipes.", "I need more sleep."]),
        Line::Sees => of(&["There!", "Stop right there!", "Over here!", "I see them!"]),
        Line::Lost => of(&["Where did they go?", "Lost them.", "Keep looking."]),
        Line::Calls => of(&["Send everyone. Now.", "Ring the bell!"]),
        Line::Answers => of(&["Yes? Hello?", "Who is this?"]),
        Line::Runs if kind == Kind::Mark => of(&["Get me out of here!", "Do your job!"]),
        Line::Runs => of(&["Run!", "Help!"]),
        Line::Begs => of(&["Please, no.", "I saw nothing!", "Don't shoot!"]),
        Line::Dazed => of(&["Agh!", "My head!"]),
        Line::Talks => of(talk),
        Line::Idles if armed => of(&GUARDS),
        Line::Idles if kind == Kind::Clerk => of(&STAFF),
        Line::Idles => of(&GUESTS),
    }
}

/// A mind as far as words go.
fn sort(person: &Person) -> u8 {
    match person.mind {
        Mind::Calm if person.calling.is_some() => 9,
        Mind::Calm | Mind::Board { .. } => 0,
        Mind::Look { .. } if person.calling.is_none() => 1,
        Mind::Check { .. } if person.calling.is_none() => 2,
        Mind::Fight { .. } if person.calling.is_none() => 3,
        Mind::Look { .. } | Mind::Check { .. } | Mind::Fight { .. } => 9,
        Mind::Flee { .. } => 4,
        Mind::Cower => 5,
        Mind::Dazed { .. } => 6,
        Mind::Answer { .. } => 7,
        Mind::Held { .. } | Mind::Down { .. } | Mind::Gone => 8,
    }
}

/// What someone says as their mind goes from one sort to another.
fn turned(was: u8, now: u8) -> Option<Line> {
    Some(match (was, now) {
        (0, 1) => Line::Wonders,
        (0 | 1, 2) => Line::Goes,
        (1 | 2, 0) => Line::Settles,
        (3, 2 | 0) => Line::Lost,
        (0..=2, 3) => Line::Sees,
        (_, 4) => Line::Runs,
        (_, 5) => Line::Begs,
        (_, 6) => Line::Dazed,
        (_, 7) => Line::Answers,
        (0..=8, 9) => Line::Calls,
        _ => return None,
    })
}

impl World {
    pub(crate) fn step_words(&mut self, events: &mut Vec<Event>) {
        let near: Vec<Vec2> = self.left().map(|(_, player)| player.pos).collect();
        let (tick, loud) = (self.tally.steps, self.alarm.is_some());
        for k in 0..self.people.len() {
            let person = &self.people[k];
            let now = sort(person);
            let (was, at, kind) = (person.sort, person.pos, person.kind);
            let salt = k as u32 * 397;
            let idle = now == 0 && was == 0 && !loud && person.says.is_none();
            let line = match turned(was, now) {
                _ if now == 8 => None,
                Some(line) => Some(line),
                None if idle && kind == Kind::Mark && (tick + salt) % TALKS == TALKS / 3 => Some(Line::Talks),
                None if idle && kind != Kind::Mark && (tick + salt) % IDLES == IDLES / 2 => Some(Line::Idles),
                None => None,
            };
            // Not everyone shouts the same at once.
            let line = line.filter(|line| {
                near.iter().any(|player| player.distance(at) < HEARD)
                    && !self.people.iter().any(|other| {
                        other.pos.distance(at) < 12.0 && other.says.is_some_and(|said| said.line == *line && said.left > STANDS / 2)
                    })
            });
            // What a player must not miss is heard as well as read.
            if line == Some(Line::Wonders) && kind.is_armed() || line == Some(Line::Goes) && kind.is_armed() {
                events.push(Event::Wondered { x: at.x, y: at.y });
            }
            // One hears a guard come before one sees him.
            let foot = self.people[k].stride >= 0.5;
            if foot != self.people[k].foot && kind.is_armed() && !loud && self.people[k].speed > 0.5 {
                let far = near.iter().map(|player| player.distance(at)).fold(f32::MAX, f32::min);
                if far < BOOTS {
                    events.push(Event::Tread { near: far < BOOTS_NEAR, x: at.x, y: at.y });
                }
            }
            let person = &mut self.people[k];
            person.foot = foot;
            person.sort = now;
            person.says = match line {
                Some(line) => {
                    let pick = if line == Line::Talks { (tick + salt) / TALKS } else { (tick / 7) + k as u32 };
                    Some(Said { line, pick: (pick % 64) as u8, left: STANDS })
                }
                None if now == 8 => None,
                None => person.says.map(|said| Said { left: said.left.saturating_sub(1), ..said }).filter(|said| said.left > 0),
            };
        }
    }

    /// The lines one of the two can read: over whom, the words, and their color.
    pub fn heard(&self, seat: usize) -> Vec<(usize, &'static str, Color)> {
        let Some(player) = self.player(seat) else {
            return Vec::new();
        };
        let (eye, ground, talk) = (player.eye(), self.ground(), &self.page().talk);
        let said = self.people.iter().enumerate().filter_map(|(k, person)| Some((k, person, person.says?)));
        said.filter(|(_, person, _)| {
            !person.hidden && person.at().far(player.at()) < READ && ground.sees(eye, person.eye(), &self.leaves)
        })
        .map(|(k, person, said)| {
            let color = match said.line {
                Line::Sees | Line::Calls | Line::Runs => RED,
                Line::Wonders | Line::Goes | Line::Lost => AMBER,
                _ => INK,
            };
            (k, says(said, person.kind, talk), color)
        })
        .collect()
    }
}
