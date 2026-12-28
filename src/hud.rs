//! What is written over the scene: the book of pages and the pay, and in a page the
//! sights, who is looking, what is asked, and what the buttons do.

use engine::prelude::*;

use crate::minds::{GOES, TURNS};
use crate::pages::{DRILL, Odds, PAGES, Way, pay_on, total};
use crate::people::{Kind, Mind, steps};
use crate::climbs::Grasp;
use crate::place::Stand;
use crate::place::Ground;
use crate::player::{Felt, Player, Task};
use crate::view::{bearing, camera, on_canvas, trespasses};
use crate::gear::{Armor, Gear, Row};
use crate::look::Outfit;
use crate::{Case, NAMES, Phase, World};

pub const INK: Color = Color::hex(0xf0_e8_d8);
pub const DIM: Color = Color::hex(0xa8_a4_9a);
pub const RED: Color = Color::hex(0xe0_40_38);
pub const AMBER: Color = Color::hex(0xf0_b0_40);
pub const GREEN: Color = Color::hex(0x7a_c8_88);
pub const BLUE: Color = Color::hex(0x80_b8_e0);
pub const BACK: Color = Color::rgba(10, 12, 18, 190);
const SHADE: Color = Color::rgba(0, 0, 0, 170);
const EDGE: Color = Color::rgba(8, 10, 16, 185);
pub const PAPER: Color = Color::hex(0xd8_cc_b0);
pub const PRINT: Color = Color::hex(0x2a_22_1c);
pub const FADED: Color = Color::hex(0x7a_6c_58);
pub const STAMP: Color = Color::hex(0x9a_2a_24);

pub const BAR: HintBar =
    HintBar { actions: World::ACTIONS, ..HintBar::new(Rect::new(0.0, 349.0, 640.0, 11.0)) };

/// Names the buttons of a frame as the window does for whoever plays: a picture made
/// without `sim` or `play` calls it before it is drawn.
pub fn name_buttons(d: &mut DrawList, device: Device) {
    d.name_marks(&buttons::Names::begin(World::ACTIONS, device));
}

/// Text with a shade under it, to read over anything.
pub fn say(d: &mut DrawList, at: Vec2, text: &str, color: Color) {
    // Dark on every side, to be read on snow and under a lamp alike.
    for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0)] {
        d.text(at + vec2(x, y), text, EDGE).tag("hud", 0);
    }
    d.text(at, text, color).tag("hud", 0);
}

pub fn say_mid(d: &mut DrawList, x: f32, y: f32, text: &str, color: Color) {
    say(d, vec2((x - text.len() as f32 * 4.0).round(), y), text, color);
}

pub fn say_big(d: &mut DrawList, x: f32, y: f32, text: &str, scale: u32, color: Color) {
    let at = vec2((x - text.len() as f32 * 4.0 * scale as f32).round(), y);
    d.text_scaled(at + vec2(scale as f32, scale as f32), text, scale, SHADE).tag("hud", 0);
    d.text_scaled(at, text, scale, color).tag("hud", 0);
}

/// Dollars, with commas.
pub fn dollars(much: i32) -> String {
    let digits = much.unsigned_abs().to_string();
    let mut out = String::new();
    for (k, digit) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    format!("{}${out}", if much < 0 { "-" } else { "" })
}

pub fn draw(world: &World, seat: usize, d: &mut DrawList) {
    match &world.phase {
        Phase::Book { ready } if world.training.is_some() => crate::school::list(world, seat, *ready, d),
        Phase::Book { ready } => book(world, seat, *ready, d),
        Phase::On => {
            if let Some(player) = world.player(seat) {
                on(world, seat, player, d);
            }
        }
        Phase::Over { .. } if world.training.is_some() => crate::school::done(world, d),
        Phase::Over { why, pay, new, since } => {
            over(world, why.as_deref(), *pay, d);
            if why.is_none() {
                crate::panel::earned(world, *new, *since, d);
            }
            crate::panel::deeds(world, d);
        }
    }
    if world.plans[seat] >= crate::plan::HELD && !matches!(world.phase, Phase::Over { .. }) {
        crate::plan::draw(world, seat, d);
        if let Some(player) = world.player(seat).filter(|player| world.phase == Phase::On && player.is_up()) {
            BAR.draw(&BAR.fit(other_buttons(player)), d);
        }
    }
}

/// A sheet of the book, at the left of the picture.
pub fn sheet(d: &mut DrawList, tall: f32) {
    d.rect(Rect::new(20.0, 26.0, 348.0 - 128.0 + 26.0, tall), Color::rgba(0, 0, 0, 90)).tag("hud", 0);
    d.rect(Rect::new(16.0, 22.0, 246.0, tall), PAPER).tag("hud", 0);
    d.rect(Rect::new(16.0, 22.0, 3.0, tall), Color::hex(0x8a_2a_24)).tag("hud", 0);
}

fn book(world: &World, seat: usize, ready: [bool; 2], d: &mut DrawList) {
    let page = world.page();
    sheet(d, 281.0);
    let mut y = 32.0;
    let mut line = |d: &mut DrawList, x: f32, text: &str, color: Color, more: f32| {
        d.text(vec2(x, y), text, color).tag("hud", 0);
        y += more;
    };
    line(d, 28.0, "THE LEDGER", FADED, 14.0);
    let number = format!("PAGE {} OF {}", usize::from(world.page) % PAGES.len() + 1, PAGES.len());
    let at_page = world.rows[seat] == Row::Page;
    let from = 252.0 - number.len() as f32 * 8.0;
    if at_page {
        d.rect(Rect::new(from - 13.0, 29.0, number.len() as f32 * 8.0 + 21.0, 13.0), Color::hex(0xc0_b0_8c)).tag("hud", 0);
        d.text(vec2(from - 11.0, 32.0), "<", STAMP).tag("hud", 0);
        d.text(vec2(251.0, 32.0), ">", STAMP).tag("hud", 0);
    }
    d.text(vec2(from, 32.0), number, if at_page { STAMP } else { FADED }).tag("hud", 0);
    d.text_scaled(vec2(28.0, 46.0), page.name, 2, PRINT).tag("hud", 0);
    let line = |d: &mut DrawList, at: f32, text: &str, color: Color| {
        d.text(vec2(28.0, at), text, color).tag("hud", 0);
    };
    let kind = match page.way {
        Way::Quiet => "QUIET",
        Way::Loud => "LOUD",
    };
    line(d, 70.0, &format!("{kind}   {}", page.mark), STAMP);
    // The words of the page, broken where they fit.
    let mut at = 86.0;
    for text in wrap(page.hour, 27).into_iter().chain([String::new()]).chain(wrap(&page.asks.join(" "), 27)) {
        line(d, at, &text, PRINT);
        at += 10.0;
    }
    line(d, at + 6.0, "WORD IS", FADED);
    at += 17.0;
    for text in wrap(page.word, 27) {
        line(d, at, &text, FADED);
        at += 10.0;
    }
    let best = crate::pages::Tally::best(page);
    let at_odds = world.rows[seat] == Row::Odds;
    if at_odds {
        d.rect(Rect::new(25.0, 273.0, 64.0, 13.0), Color::hex(0xc0_b0_8c)).tag("hud", 0);
        d.text(vec2(27.0, 276.0), "<", STAMP).tag("hud", 0);
        d.text(vec2(80.0, 276.0), ">", STAMP).tag("hud", 0);
    }
    d.text(vec2(41.0, 276.0), world.odds.name(), if at_odds { STAMP } else { PRINT }).tag("hud", 0);
    d.text(vec2(96.0, 276.0), format!("odds, to {}", dollars(total(&pay_on(page, &best, world.odds)))), PRINT).tag("hud", 0);
    let paid = world.best[usize::from(world.page) % PAGES.len()];
    if paid > 0 {
        d.text(vec2(41.0, 289.0), format!("Your best: {}", dollars(paid)), STAMP).tag("hud", 0);
    }
    crate::school::pointer(world, d);
    both(world, seat, ready, d);
    crate::panel::kit(world, seat, d);
    let theirs = world.rows[seat] == Row::Mate && world.mate.is_some();
    let hints = vec![
        Hint::key("^v", "choose"),
        Hint::key("<>", if at_page { "turn the page" } else { "change it" }),
        Hint::key("{swap}", if theirs { "Sable's kit" } else { "outfit" }),
        Hint::key("{reload}", if theirs { "Sable's color" } else if world.rows[seat] == Row::Mouse { "up is down" } else { "color" }),
        Hint::key("{plan}", "the plan"),
        Hint::key(buttons::A, if ready[seat] { "wait" } else { "ready" }),
    ];
    BAR.draw(&BAR.fit(hints), d);
}

/// Who is there, under their feet, and whether they are ready.
pub fn both(world: &World, seat: usize, ready: [bool; 2], d: &mut DrawList) {
    let trains = world.training.is_some();
    let stays = world.training.as_ref().is_some_and(|run| !run.course().with);
    for k in 0..2 {
        let here = world.players[k].is_some();
        let (what, color) = match (here, ready[k]) {
            (false, _) if k == seat => ("move: join", INK),
            (false, _) => ("not here", DIM),
            (true, true) => ("ready", GREEN),
            (true, false) => ("reading", INK),
        };
        // Under their feet: who, in what, and whether they are ready.
        let camera = camera(world, seat);
        let x = on_canvas(&camera, crate::view::waiting(world, k)).map_or(320.0, |on| on.x);
        let look = world.looks[k];
        say_mid(d, x, 306.0, &if k == seat { format!("{}*", NAMES[k]) } else { NAMES[k].to_string() }, look.paint.color());
        if here && !trains {
            say_mid(d, x, 317.0, world.kit(k).name(), INK);
        }
        // Whether the second seat has someone made of code in it is the first one's to say.
        let what = if k == 1 && seat == 0 && world.mate.is_some() { if stays { "waits here" } else { "comes along" } } else { what };
        if k == 1 && world.rows[seat] == Row::Mate && !trains {
            say_mid(d, x, 328.0, &format!("< {what} >"), RED);
        } else {
            say_mid(d, x, 328.0, what, color);
        }
    }
}

/// `text` in lines of at most `wide` letters.
pub fn wrap(text: &str, wide: usize) -> Vec<String> {
    wrap_by(text, wide, &|line| line.len())
}

/// `text` in lines of at most `wide` letters, its marks as long as the names they show.
pub fn wrap_marks(text: &str, wide: usize) -> Vec<String> {
    let names = buttons::Names::begin(World::ACTIONS, Device::Keyboard);
    wrap_by(text, wide, &|line| names.shown_len(line))
}

fn wrap_by(text: &str, wide: usize, long: &dyn Fn(&str) -> usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().expect("there is always a line");
        if !last.is_empty() && long(last) + 1 + long(word) > wide {
            lines.push(word.to_string());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    lines
}

/// What would have helped, for a page that came to nothing: what fits most, and at most
/// two of them.
pub fn next_time(world: &World, why: &str) -> Vec<&'static str> {
    let page = world.page();
    let kits: Vec<_> = (0..2).filter(|&seat| world.player(seat).is_some()).map(|seat| world.kit(seat)).collect();
    let mut told = Vec::new();
    match (why, page.way) {
        ("LET GO", _) => return told,
        ("THREE DEAD WHO WERE NOT ON THE PAGE", _) => {
            told.push("Put guards to sleep: a hand from behind, or a dart. Only a death counts.");
        }
        ("TWO OF THE STAFF ARE DEAD", _) => {
            told.push("The staff stand with their hands up. Look who is behind a gunman before you fire.");
        }
        ("DEAD, AND WORTH NOTHING", _) => {
            told.push("A dart or a hand from behind puts her to sleep. Leave every other gun put away.");
        }
        ("THE NAME ON THE PAGE GOT AWAY", _) => {
            told.push("A name runs once the bell rings. Have one of you by the way out before the other strikes.");
        }
        (_, Way::Quiet) => {
            told.push("You are not here to fight. When someone grows sure of you, get out of their sight.");
            told.push("A rock or a phone makes a guard walk away from where you want to be.");
        }
        (_, Way::Loud) => {
            if !kits.iter().any(|kit| kit.gear.contains(&Gear::Medkit)) {
                told.push("Let one of you bring a medkit: it mends, and brings a friend back quickly.");
            }
            if kits.iter().any(|kit| kit.armor == Armor::None) {
                told.push("Wear plates on a loud page. Nobody minds how you look.");
            }
            told.push("Keep a wall between you and most of them, and stay near enough to bring each other back.");
        }
    }
    let fell = matches!(why, "BOTH ARE DOWN" | "YOU BLED OUT");
    if world.odds == Odds::Easy || !fell {
        told.truncate(2);
    } else {
        told.truncate(1);
        told.push("Or turn the odds to EASY in the book: they are slower and hit softer, for less pay.");
    }
    told
}

fn over(world: &World, why: Option<&str>, paid: i32, d: &mut DrawList) {
    let page = world.page();
    sheet(d, 226.0);
    d.text(vec2(28.0, 32.0), page.name, FADED).tag("hud", 0);
    let title = if why.is_some() { "VOID" } else { "FILLED" };
    d.text_scaled(vec2(28.0, 46.0), title, 3, if why.is_some() { STAMP } else { PRINT }).tag("hud", 0);
    let mut y = 80.0;
    if let Some(why) = why {
        for text in wrap(why, 27) {
            d.text(vec2(28.0, y), text, PRINT).tag("hud", 0);
            y += 10.0;
        }
        y += 8.0;
        let told = next_time(world, why);
        if !told.is_empty() {
            d.text(vec2(28.0, y), "NEXT TIME", FADED).tag("hud", 0);
        }
        for told in told {
            for text in wrap(told, 27) {
                y += 11.0;
                d.text(vec2(28.0, y), text, PRINT).tag("hud", 0);
            }
            y += 5.0;
        }
    } else {
        for (what, much) in pay_on(page, &world.tally, world.odds) {
            d.text(vec2(28.0, y), what, if much == 0 { FADED } else { PRINT }).tag("hud", 0);
            d.text(vec2(28.0, y + 10.0), dollars(much), STAMP).tag("hud", 0);
            y += 22.0;
        }
    }
    let seconds = world.tally.steps / 60;
    d.text(vec2(28.0, 214.0), format!("In {}:{:02}", seconds / 60, seconds % 60), FADED).tag("hud", 0);
    d.text_scaled(vec2(28.0, 226.0), dollars(paid), 2, PRINT).tag("hud", 0);
    BAR.draw(&BAR.fit(vec![Hint::key(buttons::A, "back to the book"), Hint::key("{reload}", "the same page again")]), d);
}

fn on(world: &World, seat: usize, player: &Player, d: &mut DrawList) {
    let camera = camera(world, seat);
    hurt(player, d);
    marks(world, seat, player, &camera, d);
    if player.lost {
        say_big(d, 320.0, 64.0, "OUT OF IT", 2, RED);
        if let Some((other, _)) = world.left().next() {
            say_mid(d, 320.0, 86.0, &format!("You see what {} sees", NAMES[other]), INK);
        }
        asked(world, player, d);
        return;
    }
    if let Some(left) = player.down {
        // Out of the way of what they still shoot at.
        let high = if !player.fights_on() { 120.0 } else if world.training.is_some() { 92.0 } else { 64.0 };
        say_big(d, 320.0, high, "DOWN", 3, RED);
        let alone = world.left().count() == 1;
        let what = if alone { "getting up".to_string() } else { format!("{} can bring you back", NAMES[1 - seat]) };
        say_mid(d, 320.0, high + 28.0, &format!("{what}: {}", left / 60 + 1), INK);
        if player.fights_on() {
            sights(player, d);
            let arm = player.held();
            say_mid(d, 320.0, 226.0, &format!("You can still crawl and shoot: {} {}/{}", arm.gun().name, arm.clip, arm.spare), INK);
            BAR.draw(&BAR.fit(vec![Hint::key("{aim}", "aim"), Hint::key("{fire}", "fire"), Hint::key("{reload}", "reload")]), d);
        }
        asked(world, player, d);
        return;
    }
    stung(player, d);
    sights(player, d);
    if let Some(sure) = world.lined(seat) {
        // The line is on them.
        let color = if sure > 0.35 && (world.tick / 6).is_multiple_of(2) { INK } else { RED };
        say_mid(d, 320.0, 96.0, "MOVE: a marksman has you", color);
        bar(d, Rect::new(280.0, 107.0, 80.0, 3.0), sure, RED);
    }
    eyes(world, seat, player, d);
    asked(world, player, d);
    gauges(world, player, d);
    if world.plans[seat] < crate::plan::HELD {
        // The foot of the plan is written where it is.
        crate::panel::belt(world, seat, player, d);
    }
    crate::panel::marks(world, &camera, d);
    crate::panel::throw(world, seat, player, &camera, d);
    hand(world, seat, player, d);
    if let Some(line) = crate::lessons::line(world, seat).filter(|_| world.training.is_none()) {
        let wide = buttons::Names::begin(World::ACTIONS, Device::Keyboard).shown_len(&line) as f32 * 8.0;
        d.rect(Rect::new((316.0 - wide / 2.0).round(), 263.0, wide + 8.0, 13.0), BACK).tag("hud", 0);
        say(d, vec2((320.0 - wide / 2.0).round(), 266.0), &line, GREEN);
    }
    blinded(player, d);
    if world.turned[seat] > 0 {
        say_mid(d, 320.0, 176.0, &format!("view turns {} of 10", world.turns[seat].speed), INK);
    }
    if world.quits > 8 {
        say_mid(d, 320.0, 150.0, if world.training.is_some() { "Back to the list" } else { "Letting it go" }, INK);
        bar(d, Rect::new(280.0, 162.0, 80.0, 3.0), f32::from(world.quits) / f32::from(crate::QUITS), RED);
    }
    // The bar is for what holds a moment alone. The guns and the gear have their
    // buttons beside them, and the others are under the plan.
    let mut hints = Vec::new();
    if world.training.is_some() {
        hints.push(Hint::key("{start}", "hold: leave"));
    }
    if player.dragging.is_some() {
        hints.push(Hint::key("{use}", "let go"));
    } else if player.wind > 0 {
        hints.push(Hint::key("{gear}", "let go to throw"));
        hints.push(Hint::key("{aim}", "put it back"));
    }
    BAR.draw(&BAR.fit(hints), d);
}

/// The buttons that have no place of their own on the screen, under the plan while one
/// holds it up.
fn other_buttons(player: &Player) -> Vec<Hint> {
    vec![
        Hint::key("{aim}", "aim"),
        Hint::key("{reload}", "reload"),
        Hint::key("{crouch}", "crouch"),
        Hint::key("{run}", "run"),
        Hint::key(buttons::A, "what helps"),
        Hint::key("{draw}", if player.drawn { "put it away" } else { "draw" }),
    ]
}

/// White, for one who faced a flash.
fn blinded(player: &Player, d: &mut DrawList) {
    if player.blind > 0 {
        let much = (player.blind as f32 / 50.0).min(1.0);
        d.rect(Rect::new(0.0, 0.0, 640.0, 360.0), Color::rgba(255, 252, 240, (much * 235.0) as u8)).tag("hud", 0);
    }
}

/// Red at the edges when hurt, and while there is little left.
fn hurt(player: &Player, d: &mut DrawList) {
    let fresh = 1.0 - (player.hurt as f32 / 40.0).min(1.0);
    let low = (1.0 - player.health / 50.0).clamp(0.0, 1.0) * 0.5;
    let much = (fresh * 0.55).max(low);
    if much <= 0.01 {
        return;
    }
    for k in 0..6 {
        let color = Color::rgba(150, 16, 12, (much * 60.0 * (1.0 - k as f32 / 6.0)) as u8);
        let (a, t) = (k as f32 * 9.0, 9.0);
        d.rect(Rect::new(0.0, a, 640.0, t), color).tag("hud", 0);
        d.rect(Rect::new(0.0, 360.0 - a - t, 640.0, t), color).tag("hud", 0);
        d.rect(Rect::new(a, 0.0, t, 360.0), color).tag("hud", 0);
        d.rect(Rect::new(640.0 - a - t, 0.0, t, 360.0), color).tag("hud", 0);
    }
}

/// What a shot of one's own did, over the cross: white for a hit, amber for one to the
/// head, short and dim where a shield or plates took it, and red and wide for the last.
fn landed(felt: Felt, ago: u8, d: &mut DrawList) {
    let (long, color, lasts) = match felt {
        Felt::Stopped => (2, DIM, 10),
        Felt::Hit => (4, Color::hex(0xff_ff_ff), 12),
        Felt::Head => (5, AMBER, 14),
        Felt::Killed => (7, RED, 24),
    };
    if ago >= lasts {
        return;
    }
    // It opens as it comes.
    let gap = 4 + i32::from(ago / 3).min(3);
    for k in gap..gap + long {
        for (x, y) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let at = vec2((320 + x * k) as f32 - 1.0, (180 + y * k) as f32 - 1.0);
            d.rect(Rect::new(at.x + 1.0, at.y + 1.0, 2.0, 2.0), SHADE).tag("hud", 0);
            d.rect(Rect::new(at.x, at.y, 2.0, 2.0), color).tag("hud", 0);
        }
    }
}

/// Where a shot that met one came from: a red bow round the middle on that side.
fn stung(player: &Player, d: &mut DrawList) {
    let ago = player.hurt as f32 / 70.0;
    if ago >= 1.0 || player.hurt_from.distance(player.pos) < 0.05 {
        return;
    }
    let round = bearing(player, player.hurt_from) - std::f32::consts::FRAC_PI_2;
    let color = Color::rgba(214, 40, 30, ((1.0 - ago) * 210.0) as u8);
    let on = |turn: f32, out: f32| vec2(320.0, 180.0) + Vec2::from_angle(round + turn) * out;
    const PARTS: i32 = 6;
    for k in -PARTS..PARTS {
        let (a, b) = (k as f32 * 0.06, (k + 1) as f32 * 0.06);
        // Thick in the middle and thin at its ends.
        let thick = |turn: f32| 60.0 + 9.0 * (1.0 - (turn / 0.37).abs()).max(0.0);
        d.triangle(on(a, 60.0), on(b, 60.0), on(b, thick(b)), color).tag("hud", 0);
        d.triangle(on(a, 60.0), on(b, thick(b)), on(a, thick(a)), color).tag("hud", 0);
    }
}

fn sights(player: &Player, d: &mut DrawList) {
    let (x, y) = (320.0, 180.0);
    if !player.drawn {
        d.rect(Rect::new(x - 1.0, y - 1.0, 2.0, 2.0), Color::rgba(240, 232, 216, 150)).tag("hud", 0);
        return;
    }
    let gun = player.held().gun();
    let steady = player.aim;
    let gap = 3.0 + (1.0 - steady) * 9.0 + if player.fired < 8 { 3.0 } else { 0.0 };
    if let Some((felt, ago)) = player.felt {
        landed(felt, ago, d);
    }
    let color = INK;
    let long = 5.0;
    for (w, h, ax, ay) in [(long, 1.0, 1.0, 0.0), (1.0, long, 0.0, 1.0)] {
        for side in [-1.0f32, 1.0] {
            let at = vec2(x + ax * side * (gap + long / 2.0), y + ay * side * (gap + long / 2.0));
            let rect = Rect::new((at.x - w / 2.0).round(), (at.y - h / 2.0).round(), w, h);
            d.rect(Rect::new(rect.x + 1.0, rect.y + 1.0, w, h), SHADE).tag("hud", 0);
            d.rect(rect, color).tag("hud", 0);
        }
    }
    if player.reload > 0 {
        let share = 1.0 - player.reload as f32 / gun.reload as f32;
        bar(d, Rect::new(x - 20.0, y + 22.0, 40.0, 3.0), share, INK);
    } else if player.held().clip == 0 {
        say_mid(d, x, y + 20.0, if player.held().spare > 0 { "RELOAD" } else { "EMPTY" }, RED);
    }
}

pub fn bar(d: &mut DrawList, on: Rect, share: f32, color: Color) {
    d.rect(Rect::new(on.x - 1.0, on.y - 1.0, on.w + 2.0, on.h + 2.0), BACK).tag("hud", 0);
    d.rect(Rect::new(on.x, on.y, (on.w * share.clamp(0.0, 1.0)).round(), on.h), color).tag("hud", 0);
}

/// Who is making them out, round the middle: where they are and how sure.
fn eyes(world: &World, seat: usize, player: &Player, d: &mut DrawList) {
    let people = world.people.iter().filter(|person| person.is_up())
        .map(|person| (person.pos, person.notice[seat], matches!(person.mind, Mind::Fight { .. })));
    let cameras = world.lenses.iter().zip(world.ground().spots.cameras).map(|(lens, mount)| (mount.at.ground(), lens.sure[seat], false));
    for (from, sure, fights) in people.chain(cameras) {
        if sure < 0.04 && !(fights && from.distance(player.pos) < 40.0) {
            continue;
        }
        let round = bearing(player, from);
        let out = Vec2::from_angle(round - std::f32::consts::FRAC_PI_2);
        let color = match sure {
            _ if fights => RED,
            sure if sure >= GOES => RED,
            sure if sure >= TURNS => AMBER,
            _ => INK,
        };
        let middle = vec2(320.0, 180.0);
        let at = middle + out * 86.0;
        let side = out.perpendicular();
        // A pointer that fills from its foot.
        let tip = at + out * 12.0;
        d.triangle(at - side * 7.0, at + side * 7.0, tip, Color::rgba(10, 12, 18, 150)).tag("hud", 0);
        let full = if fights { 1.0 } else { sure };
        let top = at + out * (12.0 * full);
        let narrow = 7.0 * (1.0 - full);
        d.triangle(at - side * 6.0, at + side * 6.0, top + side * narrow * 0.8, color).tag("hud", 0);
        if full < 0.98 {
            d.triangle(at - side * 6.0, top + side * narrow * 0.8, top - side * narrow * 0.8, color).tag("hud", 0);
        }
    }
}

/// Marks that show through walls: the other of the two, whom both know of, the way
/// out and what is asked.
fn marks(world: &World, seat: usize, player: &Player, camera: &Camera3, d: &mut DrawList) {
    let far = |at: Vec2| format!("{}m", at.distance(player.pos).round());
    // What is written so far, so that no name is written over another.
    let mut written: Vec<Rect> = Vec::new();
    // What people say, over their heads.
    for (k, words, color) in world.heard(seat) {
        let person = &world.people[k];
        let Some(on) = on_canvas(camera, person.over(person.tall() + 0.32)).filter(|on| (0.0..640.0).contains(&on.x) && on.y > 60.0) else {
            continue;
        };
        let wide = words.len() as f32 * 8.0;
        let line = Rect::new((on.x - wide / 2.0).min(636.0 - wide).max(4.0).round(), (on.y - 9.0).min(300.0).round(), wide, 8.0);
        if !written.iter().any(|other| other.overlaps(line)) {
            written.push(line);
            say(d, vec2(line.x, line.y), words, color);
        }
    }
    let mut pin = |at: Vec3, text: &str, color: Color, small: bool| {
        // At the edge of the picture when it is out of it.
        let on = on_canvas(camera, at).filter(|on| on.x > 24.0 && on.x < 616.0 && on.y > 46.0 && on.y < 330.0);
        let on = on.unwrap_or_else(|| {
            let round = bearing(player, at.ground());
            let out = Vec2::from_angle(round - std::f32::consts::FRAC_PI_2);
            vec2(320.0 + out.x * 270.0, 180.0 + out.y * 130.0)
        });
        let s = if small { 2.0 } else { 3.5 };
        d.triangle(on + vec2(-s, 0.0), on + vec2(0.0, -s), on + vec2(s, 0.0), color).tag("mark", 0);
        d.triangle(on + vec2(-s, 0.0), on + vec2(s, 0.0), on + vec2(0.0, s), color).tag("mark", 0);
        if !text.is_empty() {
            let wide = text.len() as f32 * 8.0;
            // A long name near a side stays on the screen.
            let x = (on.x - wide / 2.0).min(638.0 - wide).max(2.0);
            let mut line = Rect::new(x, on.y - 13.0, wide, 8.0);
            while let Some(other) = written.iter().find(|other| {
                line.x < other.right() && other.x < line.right() && line.y < other.bottom() + 1.0 && other.y < line.bottom() + 1.0
            }) {
                line.y = other.y - 10.0;
            }
            written.push(line);
            say(d, vec2(line.x, line.y), text, color);
        }
    };
    // Not the name of one who stands beside them.
    let says = world.mate_says();
    let apart = |them: &Player| them.down.is_some() || says.is_some() || them.at().far(player.at()) > 2.5;
    for (other, them) in world.left().filter(|(other, them)| *other != seat && apart(them)) {
        let (text, color) = match them.down {
            Some(left) => (format!("{} DOWN {}", NAMES[other], left / 60 + 1), RED),
            None if says.is_some() => (format!("{}: {}", NAMES[other], says.unwrap_or_default()), world.looks[other].paint.color()),
            None => (format!("{} {}", NAMES[other], far(them.pos)), world.looks[other].paint.color()),
        };
        pin(them.over(them.tall() + 0.35), &text, color, false);
    }
    for (by, ping) in world.pings.iter().enumerate().filter_map(|(by, ping)| ping.as_ref().map(|ping| (by, ping))) {
        // Loud for a moment, then only there.
        if ping.left < 420 || ping.left / 8 % 2 == 0 {
            pin(ping.at, &format!("{} {}", world.pointed_at(ping), far(ping.at.ground())), world.looks[by].paint.color(), false);
        }
    }
    let pointed = |k: usize| world.pings.iter().flatten().any(|ping| ping.person == Some(k as u8));
    for (k, person) in world.people.iter().enumerate().filter(|(k, person)| person.is_up() && person.marked > 0 && !pointed(*k)) {
        if person.kind == Kind::Mark {
            pin(person.over(2.1), &format!("{} {}", world.mark_name(k), far(person.pos)), RED, false);
        } else {
            let color = if person.kind.is_armed() { AMBER } else { INK };
            pin(person.over(2.0), "", color, true);
        }
    }
    for trap in crate::traps::Trap::ALL.into_iter().filter(|trap| world.training.is_none() && world.knows_of(seat, *trap)) {
        if let Some(at) = trap.on(&world.ground().spots) {
            pin(at + vec3(0.0, 0.0, 1.5), trap.name(), DIM, true);
        }
    }
    if let Some(man) = world.marksman.as_ref().filter(|man| man.is_up() && man.seat.is_some()) {
        let nest = world.ground().spots.nests[usize::from(man.nest)];
        pin(nest + vec3(0.0, 0.0, 2.1), &format!("marksman {}", far(nest.ground())), RED, false);
    }
    let page = world.page();
    let sleeps = page.alive && world.training.is_none() && world.people.first().is_some_and(|mark| mark.sleeps());
    if sleeps && !world.tally.mark && player.dragging != Some(0) {
        let lies = &world.people[0];
        pin(lies.over(0.8), &format!("{} {}", page.mark, far(lies.pos)), GREEN, false);
    }
    for (_, papers, fire) in world.papers().filter(|(_, _, fire)| !fire.is_ash()) {
        // How far one that burns has got, and how far off one is that does not.
        let text = if fire.lit { format!("{} {}%", papers.name, (fire.share() * 100.0) as u32) } else { format!("{} {}", papers.name, far(papers.at.ground())) };
        let color = if !fire.lit { GREEN } else if fire.stamped > 0 { RED } else { AMBER };
        pin(papers.at + vec3(0.0, 0.0, 0.9), &text, color, false);
    }
    if world.training.is_some() {
        // What the card asks for, and nothing beside it.
        if let Some(at) = world.points() {
            pin(at, &far(at.ground()), GREEN, false);
        }
    } else if world.done() || sleeps {
        let out = page.exit.center();
        if !world.is_out(player) {
            pin(out.at_height(page.exit_up + 1.2), &format!("{} {}", page.exit_name, far(out)), GREEN, false);
        }
    } else if page.way == Way::Loud {
        let safe = world.safe();
        if world.cases.contains(&Case::InSafe) {
            pin(safe + vec3(0.0, 0.0, 1.7), &format!("safe {}", far(safe.ground())), GREEN, false);
        }
        for case in &world.cases {
            if let Case::Floor { at } = case {
                pin(*at + vec3(0.0, 0.0, 0.6), &format!("{} {}", page.loot.name, far(at.ground())), GREEN, false);
            }
        }
        if page.loot.count > 1 && world.carries(seat).is_some() {
            let out = page.exit.center();
            pin(out.at_height(page.exit_up + 1.2), &format!("{} {}", page.exit_name, far(out)), GREEN, false);
        }
    }
}

/// What the page still asks, at the top left, and what has gone wrong at the top.
fn asked(world: &World, player: &Player, d: &mut DrawList) {
    if world.training.is_some() {
        return crate::school::card(world, d);
    }
    let page = world.page();
    let mut lines: Vec<(String, bool)> = Vec::new();
    match page.way {
        Way::Quiet => {
            if let Some(names) = page.twins {
                for (k, name) in names.into_iter().enumerate() {
                    lines.push((name.to_string(), !world.marks_left().any(|(left, _)| left == k)));
                }
                if let (Some(hears), Some((k, _)), false) = (world.hears, world.marks_left().next(), world.tally.mark) {
                    let text = if hears == 0 { format!("{} has heard, and runs", names[k]) } else { format!("{} hears of it in {}", names[k], hears.div_ceil(60)) };
                    lines.push((text, false));
                }
            } else if page.alive {
                let out = world.tally.mark || world.people.first().is_some_and(|mark| mark.sleeps());
                lines.push((format!("Put {} out, alive", page.mark), out));
                if out {
                    lines.push((format!("Bring her to {}", page.exit_name), world.tally.mark));
                }
            } else {
                lines.push((format!("{}, and no one else", page.mark), world.tally.mark));
            }
            if let Some(sails) = page.sails.filter(|_| !world.tally.mark) {
                let left = sails.saturating_sub(world.tally.steps) / 60;
                let text = if left == 0 { "He goes aboard".to_string() } else { format!("The ferry sails in {}:{:02}", left / 60, left % 60) };
                lines.push((text, false));
            }
            if world.tally.mark {
                lines.push((format!("Leave by {}", page.exit_name), false));
            }
        }
        Way::Loud => {
            lines.push((format!("Kill {}", page.mark), world.tally.mark));
            let safe = if world.drill.open {
                if page.loot.count == 1 { "Take the case".to_string() } else { format!("Bags to {}: {} of {}", page.exit_name, world.tally.loot, page.loot.count) }
            } else if world.drill.jammed {
                "The drill has jammed".to_string()
            } else if world.drill.on {
                format!("Hold while it drills: {}", (DRILL - world.drill.turned.min(DRILL)) / 60)
            } else {
                format!("Drill the safe in {}", world.ground().room(world.ground().spots.safe).name())
            };
            let work = if page.papers.is_empty() { safe } else { format!("Boxes burnt: {} of {}, {} will do", world.tally.loot, page.loot.count, page.loot.least) };
            lines.push((work, world.tally.loot >= page.loot.least));
            if world.done() {
                lines.push((format!("Get to {}", page.exit_name), false));
            }
        }
    }
    // Once a quiet page has gone wrong, how to have done with it.
    if page.way == Way::Quiet && world.alarm.is_some() && !world.tally.mark {
        lines.push((format!("hold {} to let it go", buttons::START), false));
    }
    let mut y = 10.0;
    for (text, done) in lines {
        let color = if done { DIM } else { INK };
        d.rect(Rect::new(10.0, y + 1.0, 5.0, 5.0), if done { GREEN } else { STAMP }).tag("hud", 0);
        say(d, vec2(20.0, y), &text, color);
        y += 12.0;
        // Under a name what to look for, and where, with the color of it beside.
        let known = world.marks_left().find(|(k, person)| !person.sleeps() && !person.hidden && text.contains(world.mark_name(*k)));
        if let Some((_, person)) = known.filter(|_| !done) {
            let look = person.known_by();
            let room = world.ground().room(person.last);
            let place = if person.marked > 0 { String::new() } else { format!(", {} {}?", room.lies(), room.name()) };
            d.rect(Rect::new(20.0, y - 1.0, 9.0, 9.0), SHADE).tag("hud", 0);
            d.rect(Rect::new(21.0, y, 7.0, 7.0), look.paint.color()).tag("hud", 0);
            say(d, vec2(34.0, y), &format!("{} {}{place}", look.paint.name(), look.outfit.name()), INK);
            y += 12.0;
        }
    }
    if page.way == Way::Quiet && world.tally.guards + world.tally.bystanders > 0 {
        let others = world.tally.guards + world.tally.bystanders;
        say(d, vec2(20.0, y), &format!("Others dead: {others} of the 3 that void it"), RED);
    }
    if let Some(left) = world.rides_in().filter(|_| world.drill.open) {
        let text = if left > 0 { format!("Helicopter in {}", left / 60 + 1) } else { "The helicopter is down: go".to_string() };
        say_mid(d, 320.0, 44.0, &text, if left > 0 { AMBER } else { GREEN });
    }
    if page.way == Way::Quiet && world.alarm.is_none() {
        // The guns on the ridge: a moment before, and while no one hears.
        match world.guns_in() {
            _ if world.is_drowned() => say_mid(d, 320.0, 32.0, "The snow comes down: no one hears a thing", GREEN),
            Some(left) if left < steps(5.0) => say_mid(d, 320.0, 32.0, &format!("The guns on the ridge in {}", left / 60 + 1), AMBER),
            _ => {}
        }
    }
    if let Some(since) = world.alarm {
        if since < steps(6.0) && since / 20 % 2 == 0 || since >= steps(6.0) {
            say_mid(d, 320.0, 10.0, "ALARM", RED);
        }
        if page.way == Way::Loud && world.waves > 0 {
            say_mid(d, 320.0, 21.0, &format!("wave {}", world.waves), DIM);
            if world.people.iter().any(|person| person.kind == Kind::Plated && person.is_up()) {
                say_mid(d, 320.0, 32.0, "one in plates: his back is open", AMBER);
            }
        }
    } else if world.people.iter().any(|person| person.calling.is_some() && person.is_up()) {
        say_mid(d, 320.0, 44.0, "A guard is calling it in", AMBER);
    }
    if world.leaving > 0 {
        say_mid(d, 320.0, 60.0, "GOING", GREEN);
    } else if world.done() && player.is_up() && world.is_out(player) {
        let what = if world.rides_in().is_some_and(|left| left > 0) { "Hold here until it is down" } else { "Waiting for the other" };
        say_mid(d, 320.0, 60.0, what, INK);
    }
}

fn gauges(world: &World, player: &Player, d: &mut DrawList) {
    // Where they are, and whether they may be.
    let here = world.ground().room(player.at()).name();
    let shut = trespasses(world, player);
    say(d, vec2(10.0, 312.0), here, if shut { AMBER } else { DIM });
    let after = 10.0 + here.len() as f32 * 8.0 + 8.0;
    let passes = match player.wears {
        Some(Outfit::Guard) => "you pass for a guard",
        Some(Outfit::Staff) => "you pass for staff",
        Some(Outfit::Docker) => "you pass for a docker",
        _ => "",
    };
    if !passes.is_empty() && !player.wanted && !shut {
        say(d, vec2(after, 312.0), passes, GREEN);
    } else if shut && !player.wanted {
        say(d, vec2(10.0 + here.len() as f32 * 8.0 + 8.0, 312.0), if player.wears.is_some() { "- not for staff" } else { "- no guests" }, AMBER);
    } else if player.wanted {
        say(d, vec2(10.0 + here.len() as f32 * 8.0 + 8.0, 312.0), "- they know you", RED);
    }
    bar(d, Rect::new(10.0, 326.0, 110.0, 5.0), player.health / 100.0, if player.health < 35.0 { RED } else { INK });
    let armor = player.kit.armor.holds();
    if armor > 0.0 {
        bar(d, Rect::new(10.0, 335.0, 1.1 * armor, 3.0), player.armor / armor, BLUE);
    }
}

/// What a hand would do here, and how far it has got.
fn hand(world: &World, seat: usize, player: &Player, d: &mut DrawList) {
    if player.climb.is_some() {
        return;
    }
    let task = player.doing.map(|doing| doing.task).or_else(|| world.task(seat));
    if player.doing.is_none()
        && let Some(Task::Dress { person }) = world.clothes(seat)
    {
        let whose = if world.people[person as usize].kind == Kind::Clerk { "staff" } else { "the guard's" };
        let text = format!("hold {{swap}}  put on {whose} clothes");
        let shown = buttons::Names::begin(World::ACTIONS, Device::Keyboard).shown_len(&text);
        say(d, vec2((320.0 - shown as f32 * 4.0).round(), 238.0), &text, INK);
    }
    let Some(task) = task else {
        if let Some(grip) = player.grip.filter(|_| player.doing.is_none()) {
            let text = match grip.kind {
                Grasp::Rope => "",
                Grasp::Ledge => "{crouch}  let go",
                _ => "{crouch}  let go",
            };
            let shown = buttons::Names::begin(World::ACTIONS, Device::Keyboard).shown_len(text);
            say(d, vec2((320.0 - shown as f32 * 4.0).round(), 226.0), text, DIM);
        }
        return;
    };
    let person = |id: u8| {
        world.people.get(id as usize).map_or("them", |person| match person.kind {
            Kind::Mark => world.mark_name(id as usize),
            Kind::Guard | Kind::Heavy | Kind::Shield | Kind::Plated => "the guard",
            Kind::Guest | Kind::Clerk => "them",
        })
    };
    let what = match task {
        Task::Revive { seat } => format!("bring {} back", NAMES[seat as usize % 2]),
        Task::Subdue { person: id } => {
            let dead = !world.page().alive && world.people.get(id as usize).is_some_and(|person| person.kind == Kind::Mark);
            format!("{} {}", if dead { "kill" } else { "put out" }, person(id))
        }
        Task::Shove { person: id } => format!("shove {}", person(id)),
        Task::Pick { .. } => "pick the lock".to_string(),
        Task::Drill => "set the drill".to_string(),
        Task::Light { .. } => "set the box alight".to_string(),
        Task::Fix => "free the drill".to_string(),
        Task::Take | Task::Lift => format!("take {} {}", if world.page().loot.count == 1 { "the" } else { "a" }, world.page().loot.name),
        Task::Grab { person: id } => format!("drag {}", person(id)),
        Task::Drop => "let go".to_string(),
        Task::Hide { bin } => format!("hide them in the {}", world.ground().spots.bins[bin as usize].name),
        Task::Arm { drop } => format!("take the {}", world.drops.get(drop as usize).map_or("gun", |lies| lies.arm.gun().name)),
        Task::Fill { .. } => "fill up on rounds".to_string(),
        Task::Dress { .. } => "change".to_string(),
        Task::Tin => "take the rat poison".to_string(),
        Task::Pour => "pour it in the glass".to_string(),
        Task::Winch => "let it down".to_string(),
        Task::Fuses => "put out the lights".to_string(),
        Task::Vault => "climb over".to_string(),
        Task::Mount => "climb up".to_string(),
        Task::Lower => "climb down".to_string(),
        Task::Grasp { line } => {
            let line = &world.ground().lines[usize::from(line)];
            let down = line.kind != Grasp::Rope && line.head.is_some_and(|head| head.z < player.z + 0.5) || line.is_ledge() && line.from.z < player.z + 0.9;
            match line.kind {
                Grasp::Rope => "slide down the rope".to_string(),
                kind if down => format!("climb down {} {}", if line.is_ledge() { "to the" } else { "the" }, kind.name()),
                Grasp::Ledge => "hang on the ledge".to_string(),
                kind => format!("climb the {}", kind.name()),
            }
        }
        Task::Leap { person: id } => format!("drop on {}", person(id)),
        Task::Pull { person: id } => format!("pull {} over", person(id)),
        Task::Push { person: id } if !matches!(world.page().ground, Ground::Pier) => format!("push {} over the edge", person(id)),
        Task::Push { person: id } => format!("push {} in the sea", person(id)),
        Task::Finish { person: id } => format!("kill {}", person(id)),
        Task::Force { .. } => "force the window".to_string(),
        Task::Climb { .. } => "climb through".to_string(),
    };
    let hold = if matches!(task, Task::Dress { .. }) { "{swap}" } else { "{use}" };
    let text = format!("hold {hold}  {what}");
    let shown = buttons::Names::begin(World::ACTIONS, Device::Keyboard).shown_len(&text);
    say(d, vec2((320.0 - shown as f32 * 4.0).round(), 226.0), &text, INK);
    if let Some(doing) = player.doing {
        bar(d, Rect::new(280.0, 240.0, 80.0, 4.0), doing.held as f32 / world.takes(seat, doing.task) as f32, AMBER);
    }
}
