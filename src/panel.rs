//! The kit as the player sees it: the page of the book it is chosen on, and the
//! belt at the foot of the picture with a small drawing of each thing.

use engine::buttons::{Align, LOOK, Look};
use engine::prelude::*;

use crate::gear::{Armor, GUNS, Gear, HIDES, Row, STARES, shown};
use crate::kept::{EVERY, lands};
use crate::hud::{AMBER, BACK, BLUE, DIM, FADED, GREEN, INK, NAME, PAPER, PRINT, RED, STAMP, bar, free, say, say_mid};
use crate::letters::{ON_KEYS, PRINTED, SAID};
use crate::pages::Way;
use crate::player::Player;
use crate::things::RINGS;
use crate::{Deeds, NAMES, SEATS, SLOTS, World};

/// How wide a line on the leaf at the right may be.
pub const LEAF: f32 = 158.0;

/// A small drawing: `#` in the ink, `+` in the second color, `o` in white.
type Icon = &'static [&'static str];

/// Of a gun, by its number.
const GUN_ICONS: [Icon; 8] = [
    &[
        "                    ",
        "########++++++++    ",
        "########++++++++    ",
        "#######             ",
        "###  #              ",
        "###                 ",
        "###                 ",
    ],
    &[
        "                    ",
        "    ###########     ",
        "    ###########     ",
        "    #######         ",
        "    ###  #          ",
        "    ###             ",
        "    ###             ",
    ],
    &[
        "       ##           ",
        "      ####          ",
        "###############+++++",
        "################    ",
        "## ###  ##          ",
        "#  ##   ###         ",
        "   ##    ##         ",
    ],
    &[
        "                    ",
        "     ###############",
        "++######+++++++     ",
        "++++### +++++++     ",
        "+++ ##              ",
        "+   ##              ",
        "                    ",
    ],
    &[
        "                    ",
        "      ##            ",
        "##########++++++++  ",
        "# ########++++++++  ",
        "# ### ##            ",
        "  ##  ##            ",
        "      ##            ",
    ],
    &[
        "    #######         ",
        "      ##            ",
        "+++#################",
        "+++++++++++         ",
        "++ ##               ",
        "   ##               ",
        "                    ",
    ],
    &[
        "                    ",
        "   ##############   ",
        "   ####++####       ",
        "   ####++##         ",
        "   ++ ##            ",
        "  +++               ",
        "  ++                ",
    ],
    &[
        "                    ",
        "   +#############   ",
        "    ####            ",
        "    #############   ",
        "    ++              ",
        "    ++              ",
        "    ++              ",
    ],
];

/// Of a piece of gear.
fn icon(gear: Gear) -> (Icon, Color) {
    match gear {
        Gear::Rock => (&[
            "             ",
            "    ####     ",
            "  ########   ",
            " ##########  ",
            " ###########+",
            "  +++++++++++",
            "   +++++++   ",
            "             ",
        ], Color::hex(0x6a_66_60)),
        Gear::Ringer => (&[
            "+   ####   + ",
            " +  #++#  +  ",
            "    #++#     ",
            "++  #++#  ++ ",
            "    #++#     ",
            " +  ####  +  ",
            "+   #  #   + ",
            "    ####     ",
        ], GREEN),
        Gear::Smoke => (&[
            "   ++++      ",
            "  +++++++    ",
            " ++++++++++  ",
            "  +++++++++  ",
            "     ##      ",
            "    ####     ",
            "    ####     ",
            "    ####     ",
        ], DIM),
        Gear::Flash => (&[
            "+    +    +  ",
            "  +  +  +    ",
            "    ###      ",
            "+++ ### +++  ",
            "    ###      ",
            "  + ### +    ",
            "+   ###   +  ",
            "             ",
        ], AMBER),
        Gear::Charge => (&[
            "       +     ",
            "      ++     ",
            "  #########  ",
            "  ##+++++##  ",
            "  ##+###+##  ",
            "  ##+++++##  ",
            "  #########  ",
            "             ",
        ], RED),
        Gear::Medkit => (&[
            "    ####     ",
            " ########### ",
            " #####+##### ",
            " ###+++++### ",
            " #####+##### ",
            " ########### ",
            " ########### ",
            "             ",
        ], RED),
        Gear::Rounds => (&[
            "  +   +   +  ",
            " +++ +++ +++ ",
            " ### ### ### ",
            " ### ### ### ",
            " ### ### ### ",
            " ### ### ### ",
            " ### ### ### ",
            "             ",
        ], AMBER),
        Gear::Jammer => (&[
            "  #  #  #  + ",
            "  #  #  #   +",
            "  #  #  # + +",
            " ##########+ ",
            " ##+####### +",
            " ##########  ",
            " ##########  ",
            "             ",
        ], BLUE),
        Gear::LockGun => (&[
            "             ",
            " #########   ",
            " ############",
            " #########   ",
            "  +++        ",
            "  +++        ",
            "  +++        ",
            "             ",
        ], AMBER),
    }
}

fn draw_icon(d: &mut DrawList, at: Vec2, icon: Icon, ink: Color, second: Color) {
    for (y, row) in icon.iter().enumerate() {
        let row = row.as_bytes();
        let mut x = 0;
        while x < row.len() {
            let kind = row[x];
            let long = row[x..].iter().take_while(|&&other| other == kind).count();
            if kind != b' ' {
                let on = Rect::new(at.x + x as f32, at.y + y as f32, long as f32, 1.0);
                d.rect(on, if kind == b'#' { ink } else { second }).tag("hud", 0);
            }
            x += long;
        }
    }
}

/// The place of a button over the middle of a square.
fn over(on: Rect) -> Vec2 {
    vec2(on.x + (on.w / 2.0).round(), on.y - 10.0)
}

/// Over a square of the belt, the button that takes out what is in it: the one of its
/// place, or `other` for a device that has none for places.
fn key(d: &mut DrawList, on: Rect, slot: Act, other: Option<&str>) {
    let slot = World::ACTIONS[slot.index()].name;
    let mark = match other {
        Some(other) => format!("{{{slot}|{other}}}"),
        None => format!("{{{slot}}}"),
    };
    d.button(over(on), mark, &OVER).tag("key", 0);
}

fn frame(d: &mut DrawList, on: Rect, color: Color) {
    // Four rects: with an outline in it a picture is not drawn at the window's own size.
    for side in [Rect::new(on.x, on.y, on.w, 1.0), Rect::new(on.x, on.bottom() - 1.0, on.w, 1.0), Rect::new(on.x, on.y + 1.0, 1.0, on.h - 2.0), Rect::new(on.right() - 1.0, on.y + 1.0, 1.0, on.h - 2.0)] {
        d.rect(side, color).tag("hud", 0);
    }
}

/// A button before a line that ends at the right, and one over a square.
const BEFORE: Look = Look { align: Align::Right, letters: Some(ON_KEYS), ..LOOK };
const OVER: Look = Look { align: Align::Middle, ..BEFORE };

/// The belt, at the foot of the picture on the right: the guns, then the gear, the
/// ones in hand framed, and the one that would help lit. Over each is the button that
/// takes it out, and before the names of the two in hand the ones that use them.
pub fn belt(world: &World, seat: usize, player: &Player, d: &mut DrawList) {
    let suggests = world.suggests(seat);
    let (wide, tall) = (26.0, 17.0);
    let (left, top) = (630.0 - 5.0 * wide - 4.0 * 3.0, 328.0);
    let place = |k: usize| Rect::new(left + k as f32 * (wide + 3.0), top, wide, tall);
    let long = player.arms.iter().position(|arm| arm.gun().is_long());
    let side = player.arms.iter().position(|arm| !arm.gun().is_long());
    for (k, which) in [long, side].into_iter().enumerate() {
        let on = place(k);
        d.rect(on, BACK).tag("hud", 0);
        let Some(which) = which else {
            continue;
        };
        let arm = &player.arms[which];
        let held = which == usize::from(player.arm) % player.arms.len();
        let ink = if crate::belt::is_spent(arm) { RED } else if held { INK } else { DIM };
        draw_icon(d, vec2(on.x + 3.0, on.y + 5.0), GUN_ICONS[usize::from(arm.gun) % GUN_ICONS.len()], ink, Color::hex(0x7a_76_6e));
        if held {
            frame(d, on, if player.drawn { INK } else { DIM });
        }
        // A pad has no button for a place, and one that changes to the other gun.
        key(d, on, SLOTS[k], if held { None } else { Some("swap") });
    }
    // Where the button for what helps goes: to that, and else to the next.
    let next = world.next_pick(seat);
    for (k, pouch) in player.belt.iter().enumerate() {
        let on = place(k + 2);
        let helps = suggests == Some(k);
        // It beats while it would help.
        let beat = helps && (world.tick / 15).is_multiple_of(2);
        d.rect(on, if beat { Color::rgba(90, 74, 24, 220) } else { BACK }).tag("hud", 0);
        let (icon, second) = icon(pouch.gear);
        let ready = pouch.is_ready();
        let (ink, second) = if ready { (INK, second) } else { (Color::hex(0x4a_4a_50), Color::hex(0x4a_4a_50)) };
        draw_icon(d, vec2(on.x + 2.0, on.y + 4.0), icon, ink, second);
        if pouch.gear != Gear::LockGun {
            let left = pouch.left.to_string();
            SAID.print(d, vec2(on.right() - 2.0 - SAID.wide(&left), on.y + 8.0), left, if ready { INK } else { RED }, "hud");
        }
        if usize::from(player.pick) == k {
            frame(d, on, AMBER);
        }
        if helps && next == Some(k) {
            d.button(over(on), buttons::A, &OVER).tag("key", 0);
        } else {
            key(d, on, SLOTS[k + 2], if next == Some(k) { Some("a") } else { None });
        }
    }
    // What is in hand: the gun with its rounds, and under it the gear.
    let right = |text: &str| 630.0 - SAID.wide(text);
    let arm = player.held();
    let gun = format!("{} {}/{}", arm.gun().name, arm.clip, arm.spare);
    let busy = player.dragging.is_some();
    if !busy {
        d.button(vec2(right(&gun) - 5.0, 292.0), "{fire}", &BEFORE).tag("key", 0);
    }
    say(d, vec2(right(&gun), 292.0), &gun, if arm.clip == 0 { RED } else if player.drawn { INK } else { DIM });
    let pouch = player.belt[usize::from(player.pick) % 3];
    let mut gear = pouch.gear.name().to_string();
    let mut color = AMBER;
    if pouch.gear == Gear::Charge && world.things.iter().any(|thing| thing.gear == Gear::Charge && usize::from(thing.by) == seat) {
        (gear, color) = ("charge set: again to blow".to_string(), RED);
    } else if let Some(k) = suggests.filter(|&k| k != usize::from(player.pick)) {
        let name = player.belt[k].gear.name();
        gear = format!("{gear} ({name}?)");
    }
    // A lock gun is used by the hand at the lock, and by no button of its own.
    if !busy && pouch.gear != Gear::LockGun {
        d.button(vec2(right(&gear) - 5.0, 305.0), "{gear}", &BEFORE).tag("key", 0);
    }
    say(d, vec2(right(&gear), 305.0), &gear, color);
    if player.mend > 0 {
        bar(d, Rect::new(290.0, 238.0, 60.0, 4.0), 1.0 - player.mend as f32 / crate::belt::MENDS as f32, GREEN);
    }
}

/// While they wind up: where it comes down, and whom it draws.
pub fn throw(world: &World, seat: usize, player: &Player, camera: &Camera3, d: &mut DrawList) {
    if player.wind == 0 {
        return;
    }
    let arc = world.arc(seat);
    let Some(end) = arc.last() else {
        return;
    };
    let gear = player.belt[usize::from(player.pick) % 3].gear;
    let mut said = gear.name().to_string();
    let meets = world.rock_meets(seat).filter(|_| gear == Gear::Rock);
    if let Some((_, head)) = meets {
        said = if head { "on the head: he sees nothing for a while" } else { "not the head: he is put off for a moment" }.to_string();
    } else if gear == Gear::Rock {
        let goes = world.drawn_by(*end, crate::things::ROCK_HEARD);
        said = match world.hears_rock(*end) {
            0 => "no guard comes for it".to_string(),
            _ if goes.is_none() => "they know that one by now".to_string(),
            1 => "one guard hears it, and goes".to_string(),
            count => format!("{count} hear it, the nearest goes"),
        };
        if let Some(who) = goes
            && let Some(on) = crate::view::on_canvas(camera, world.people[who].pos.at_height(2.15))
        {
            // Over the head of the one who goes.
            d.triangle(on + vec2(-5.0, -8.0), on + vec2(5.0, -8.0), on, AMBER).tag("mark", 0);
        }
    }
    say_mid(d, 320.0, 244.0, &said, INK);
}

/// Phones that ring and charges that wait, over the picture.
pub fn marks(world: &World, camera: &Camera3, d: &mut DrawList) {
    let mut written = Vec::new();
    for thing in &world.things {
        let (text, color) = match thing.gear {
            Gear::Ringer if thing.still.is_some_and(|since| since < RINGS) => ("...", DIM),
            Gear::Ringer if thing.is_ringing() => ("RING", GREEN),
            Gear::Charge => ("charge", RED),
            Gear::Flash if thing.is_theirs() => ("LOOK AWAY", RED),
            Gear::Rounds => ("rounds", AMBER),
            _ => continue,
        };
        if let Some(on) = crate::view::on_canvas(camera, thing.at + vec3(0.0, 0.0, 0.5)) {
            let wide = SAID.wide(text);
            let to = free(Rect::new(on.x - wide / 2.0, on.y - 9.0, wide, NAME), &written);
            written.push(to);
            SAID.say(d, vec2(to.x, to.y + 1.0), text, color, "mark");
        }
    }
    // The card of a training room says it itself.
    if world.jam > 0 && world.training.is_none() {
        let text = format!("NO CALL GETS OUT {}", world.jam / 60 + 1);
        say_mid(d, 320.0, 32.0, &text, BLUE);
    }
}

/// The kit, on a leaf of its own at the right of the book.
/// A line for each stamp: a box, and the red mark in it if it is there.
fn stamps(of: impl Iterator<Item = (&'static str, bool, bool)>, at: Vec2, d: &mut DrawList) {
    for (k, (name, there, new)) in of.enumerate() {
        let y = at.y + k as f32 * 14.0;
        d.rect(Rect::new(at.x, y - 1.0, 9.0, 9.0), FADED).tag("hud", 0);
        d.rect(Rect::new(at.x + 1.0, y, 7.0, 7.0), PAPER).tag("hud", 0);
        if there {
            d.rect(Rect::new(at.x + 2.0, y + 1.0, 5.0, 5.0), STAMP).tag("hud", 0);
        }
        PRINTED.print(d, vec2(at.x + 14.0, y), name, if new { STAMP } else if there { PRINT } else { FADED }, "hud");
    }
}

/// What a filled page earned, on a sheet of its own: the new ones come down one by one.
pub fn earned(world: &World, new: u8, since: u32, d: &mut DrawList) {
    let (x, wide) = (452.0, 178.0);
    d.rect(Rect::new(x + 4.0, 26.0, wide, 96.0), Color::rgba(0, 0, 0, 90)).tag("hud", 0);
    d.rect(Rect::new(x, 22.0, wide, 96.0), PAPER).tag("hud", 0);
    d.rect(Rect::new(x + wide - 3.0, 22.0, 3.0, 96.0), Color::hex(0x8a_2a_24)).tag("hud", 0);
    let has = world.stamps[usize::from(world.page)];
    PRINTED.print(d, vec2(x + 10.0, 32.0), if new == 0 { "STAMPS" } else { "STAMPED" }, FADED, "hud");
    let down = |k: usize| new & ((1u8 << k) - 1);
    let feats = world.page().feats.iter().enumerate().map(|(k, feat)| {
        let fresh = new >> k & 1 == 1;
        let landed = since >= lands(down(k).count_ones());
        (feat.name(), has >> k & 1 == 1 && (!fresh || landed), fresh && landed)
    });
    stamps(feats, vec2(x + 10.0, 50.0), d);
}

/// Who did what on the page that is over, side by side.
pub fn deeds(world: &World, d: &mut DrawList) {
    let here: Vec<usize> = (0..SEATS).filter(|&seat| world.players[seat].is_some()).collect();
    let (x, y, wide, tall) = (452.0, 130.0, 178.0, 104.0);
    d.rect(Rect::new(x + 4.0, y + 4.0, wide, tall), Color::rgba(0, 0, 0, 90)).tag("hud", 0);
    d.rect(Rect::new(x, y, wide, tall), PAPER).tag("hud", 0);
    d.rect(Rect::new(x + wide - 3.0, y, 3.0, tall), Color::hex(0x8a_2a_24)).tag("hud", 0);
    let shown = |d: &mut DrawList, k: usize, line: f32, text: &str, color: Color| {
        // Each column ends where its name does.
        let end = x + if here.len() > 1 { 124.0 + k as f32 * 44.0 } else { 168.0 };
        PRINTED.print(d, vec2(end - PRINTED.wide(text), y + line), text, color, "hud");
    };
    for (k, &seat) in here.iter().enumerate() {
        shown(d, k, 10.0, NAMES[seat], PRINT);
    }
    type Column = (&'static str, fn(&Deeds) -> String);
    let rows: [Column; 5] = [
        ("Down", |deeds| deeds.down.to_string()),
        ("Heads", |deeds| deeds.heads.to_string()),
        ("On target", |deeds| if deeds.shots == 0 { "-".to_string() } else { format!("{}%", u32::from(deeds.met) * 100 / u32::from(deeds.shots)) }),
        ("Fell", |deeds| deeds.fell.to_string()),
        ("Helped up", |deeds| deeds.back.to_string()),
    ];
    for (row, (name, of)) in rows.into_iter().enumerate() {
        let line = 28.0 + row as f32 * 14.0;
        PRINTED.print(d, vec2(x + 10.0, y + line), name, FADED, "hud");
        for (k, &seat) in here.iter().enumerate() {
            shown(d, k, line, &of(&world.deeds[seat]), STAMP);
        }
    }
}

pub fn kit(world: &World, seat: usize, d: &mut DrawList) {
    let (x, wide) = (452.0, 178.0);
    d.rect(Rect::new(x + 4.0, 26.0, wide, 268.0), Color::rgba(0, 0, 0, 90)).tag("hud", 0);
    d.rect(Rect::new(x, 22.0, wide, 268.0), PAPER).tag("hud", 0);
    d.rect(Rect::new(x + wide - 3.0, 22.0, 3.0, 268.0), Color::hex(0x8a_2a_24)).tag("hud", 0);
    PRINTED.print(d, vec2(x + 10.0, 32.0), "WHAT YOU TAKE", FADED, "hud");
    let (kit, look, row) = (world.kit(seat), world.looks[seat], world.rows[seat]);
    let gun = |gun: u8| GUNS[gun as usize].name;
    let turns = world.turns[seat];
    let mouse = format!("{}{}", turns.speed, if turns.flipped { ", flipped" } else { " of 10" });
    let rows = [
        (Row::Kit, "KIT", kit.name()),
        (Row::Long, "LONG", kit.long.map_or("none", gun)),
        (Row::Side, "SIDE", gun(kit.side)),
        (Row::First, "GEAR", kit.gear[0].name()),
        (Row::Second, "GEAR", kit.gear[1].name()),
        (Row::Armor, "BODY", kit.armor.name()),
        (Row::Outfit, "WEAR", look.outfit.name()),
        (Row::Color, "COLOR", look.paint.name()),
        (Row::Mouse, "MOUSE", &mouse),
    ];
    let mut y = 47.0;
    for (which, name, value) in rows {
        let here = which == row;
        if here {
            d.rect(Rect::new(x + 6.0, y - 3.0, wide - 14.0, 13.0), Color::hex(0xc0_b0_8c)).tag("hud", 0);
            PRINTED.print(d, vec2(x + wide - 18.0, y), ">", STAMP, "hud");
            PRINTED.print(d, vec2(x + 47.0, y), "<", STAMP, "hud");
        }
        PRINTED.print(d, vec2(x + 10.0, y), name, FADED, "hud");
        PRINTED.print(d, vec2(x + 56.0, y), value, if here { STAMP } else { PRINT }, "hud");
        y += 14.0;
        if which == Row::Kit {
            d.rect(Rect::new(x + 10.0, y - 4.0, wide - 22.0, 1.0), FADED).tag("hud", 0);
            y += 2.0;
        }
    }
    // The thing itself, and what there is to say of it.
    let drawn: Option<(Icon, Color)> = match row {
        Row::Long => kit.long.map(|gun| (GUN_ICONS[gun as usize], FADED)),
        Row::Side => Some((GUN_ICONS[kit.side as usize], FADED)),
        Row::First => Some(icon(kit.gear[0])),
        Row::Second => Some(icon(kit.gear[1])),
        _ => None,
    };
    let mut at = 180.0;
    if let Some((icon, second)) = drawn {
        // Three times its size, in blocks.
        for (k, line) in icon.iter().enumerate() {
            for (j, kind) in line.bytes().enumerate().filter(|(_, kind)| *kind != b' ') {
                let on = Rect::new(x + 12.0 + j as f32 * 3.0, at + k as f32 * 3.0, 3.0, 3.0);
                d.rect(on, if kind == b'#' { PRINT } else { second }).tag("hud", 0);
            }
        }
        let much = match row {
            Row::First => kit.gear[0].facts().count,
            Row::Second => kit.gear[1].facts().count,
            _ => 0,
        };
        if much > 0 {
            PRINTED.print(d, vec2(x + 62.0, at + 8.0), format!("x {much}"), PRINT, "hud");
        }
        at += 27.0;
    }
    let of_page = matches!(row, Row::Page | Row::Odds);
    if of_page {
        let of = usize::from(world.page);
        stamps(world.page().feats.iter().enumerate().map(|(k, feat)| (feat.name(), world.stamps[of] >> k & 1 == 1, false)), vec2(x + 10.0, at + 14.0), d);
        let all: u32 = world.stamps.iter().map(|stamps| stamps.count_ones()).sum();
        PRINTED.print(d, vec2(x + 10.0, at), format!("STAMPS {all} of {EVERY}"), FADED, "hud");
    }
    for text in PRINTED.wrap(kit.says(row), LEAF).into_iter().filter(|_| !of_page) {
        PRINTED.print(d, vec2(x + 10.0, at), text, PRINT, "hud");
        at += PRINTED.pitch;
    }
    // What it all weighs: a guest shows it, and a runner feels it.
    let bulk = kit.bulk();
    let quiet = world.page().way == Way::Quiet;
    let (says, color) = match (quiet, shown(bulk)) {
        (true, 0.0) => ("No one looks twice.", GREEN),
        (true, _) if bulk <= STARES => ("Guards look twice.", AMBER),
        (true, _) => ("Guards will stare.", RED),
        (false, _) if bulk <= HIDES + 2 => ("Light on your feet.", GREEN),
        (false, _) if bulk < 13 => ("Slows you a little.", AMBER),
        (false, _) => ("Heavy going.", RED),
    };
    PRINTED.print(d, vec2(x + 10.0, 256.0), if quiet { "SHOWS" } else { "WEIGHS" }, FADED, "hud");
    for k in 0..16u8 {
        let on = Rect::new(x + 62.0 + f32::from(k) * 6.0, 256.0, 5.0, 7.0);
        d.rect(on, if k < bulk { color } else { Color::hex(0xb8_aa_8c) }).tag("hud", 0);
    }
    d.rect(Rect::new(x + 61.5 + f32::from(HIDES) * 6.0 - 1.0, 253.0, 1.0, 13.0), PRINT).tag("hud", 0);
    let dark = Color::hex(match color {
        GREEN => 0x2e_6a_3e,
        AMBER => 0x8a_5a_10,
        _ => 0x9a_2a_24,
    });
    PRINTED.print(d, vec2(x + 10.0, 271.0), says, dark, "hud");
    debug_assert!(seat < SEATS && Armor::ALL.contains(&kit.armor));
}
