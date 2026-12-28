//! The plan of the place, on a sheet each of the two can hold up: the rooms, who may be
//! where, the doors that are locked, and all that the two know of.

use engine::prelude::*;

use crate::areas::Area;
use crate::hud::say;
use crate::letters::{PRINTED, SMALL};
use crate::pages::Way;
use crate::people::Kind;
use crate::place::{Room, Stuff};
use crate::{Case, NAMES, Phase, World};

/// How long `reload` is held until the plan is up, on a pad, which has no key for it.
pub const HELD: u8 = 24;

const PAPER: Color = Color::hex(0xe0_d6_bc);
const PRINT: Color = Color::hex(0x2c_26_22);
const FADED: Color = Color::hex(0x7c_70_60);
const RED: Color = Color::hex(0xc0_30_28);
const GREEN: Color = Color::hex(0x2c_7c_48);
const BLUE: Color = Color::hex(0x3c_70_a0);
const AMBER: Color = Color::hex(0xc0_70_18);

/// Where only the staff may be, and where not even they may.
const STAFF: u32 = 0xf0_cc_80;
const PRIVATE: u32 = 0xd8_80_70;

/// What tells the three kinds of room apart without their color: nothing on one that is
/// open, lines on the staff's, and squares on a private one.
fn hatch(d: &mut DrawList, on: Rect, area: Area) {
    let ink = Color::rgba(90, 40, 10, 70);
    if area == Area::Open {
        return;
    }
    let step = if on.w < 12.0 { 3.0 } else { 6.0 };
    // By the sheet and not by the room, so that two beside each other go on.
    let from = |low: f32| (low / step).floor() * step + step;
    let mut y = from(on.y);
    while y < on.bottom() {
        d.rect(Rect::new(on.x, y, on.w, 1.0), ink).tag("plan", 0);
        y += step;
    }
    if area == Area::Private {
        let mut x = from(on.x);
        while x < on.right() {
            d.rect(Rect::new(x, on.y, 1.0, on.h), ink).tag("plan", 0);
            x += step;
        }
    }
}

/// The sheet over the picture, for `seat`.
pub fn draw(world: &World, seat: usize, d: &mut DrawList) {
    let ground = world.ground();
    let spots = &ground.spots;
    let scale = (384.0 / spots.wide).min(262.0 / spots.deep);
    let wide = spots.wide * scale;
    let all = Rect::new((320.0 - (wide + 150.0) / 2.0).round(), 36.0, (wide + 150.0).round(), 290.0);
    let from = vec2(all.x + 10.0, all.y + 20.0);
    d.rect(Rect::new(0.0, 0.0, 640.0, 360.0), Color::rgba(6, 8, 14, 120)).tag("plan", 0);
    d.rect(Rect::new(all.x + 4.0, all.y + 4.0, all.w, all.h), Color::rgba(0, 0, 0, 110)).tag("plan", 0);
    d.rect(all, PAPER).tag("plan", 0);
    let on = |at: Vec2| {
        let at = from + at * scale;
        vec2(at.x.round(), at.y.round())
    };
    let keep = |at: Vec2| vec2(at.x.clamp(0.0, spots.wide), at.y.clamp(0.0, spots.deep));
    let space = |low: Vec2, high: Vec2| {
        // The sea goes on; the sheet does not.
        let (low, high) = (on(keep(low)), on(keep(high)));
        Rect::new(low.x, low.y, (high.x - low.x).max(1.0), (high.y - low.y).max(1.0))
    };
    let title = match spots.ground {
        crate::place::Ground::Halden => "THE HALDEN GALLERY",
        crate::place::Ground::Pier => "PIER NINE",
        crate::place::Ground::Lodge => "KESTREL LODGE",
        crate::place::Ground::Room(_) => world.page().name,
    };
    PRINTED.print(d, vec2(from.x, all.y + 7.0), title, PRINT, "plan");

    // The rooms, outermost first, in the color of who may be there as one is dressed.
    let player = world.player(seat);
    let quiet = world.page().way == Way::Quiet;
    let area = |room: Room| player.filter(|_| quiet).map_or(Area::Open, |player| Area::of(player, world.page(), room));
    let rooms: Vec<(Room, Rect)> = ground.rooms().collect();
    for (room, over) in rooms.iter().rev() {
        let color = match room {
            Room::Sea | Room::Drop => 0x8c_a8_bc,
            room if area(*room) == Area::Private => PRIVATE,
            room if area(*room) == Area::Staff => STAFF,
            room if room.is_inside() => 0xf4_ec_d8,
            Room::Garden | Room::Pines => 0xb8_c8_98,
            _ => 0xcc_c4_b0,
        };
        let on = space(vec2(over.x, over.y), vec2(over.right(), over.bottom()));
        d.rect(on, Color::hex(color)).tag("plan", 0);
        hatch(d, on, if matches!(room, Room::Sea | Room::Drop) { Area::Open } else { area(*room) });
    }
    for solid in ground.solids.iter().filter(|solid| !matches!(solid.stuff, Stuff::Water | Stuff::Drop) && solid.low.z < 0.9) {
        let color = match solid.stuff {
            Stuff::Glass => BLUE,
            _ if solid.high.z > 2.4 => PRINT,
            _ => Color::hex(0xa8_9c_84),
        };
        if solid.high.z > 0.4 {
            d.rect(space(solid.low.ground(), solid.high.ground()), color).tag("plan", 0);
        }
    }
    for (door, leaf) in ground.doors.iter().zip(&world.leaves) {
        let color = if leaf.locked && !leaf.gone { RED } else { Color::hex(0xc8_9c_5c) };
        d.rect(space(door.low, door.high), color).tag("plan", 0);
    }
    // Their names, where there is room for them.
    for (room, over) in &rooms {
        let name = room.name().trim_start_matches("the ");
        let free = over.w * scale - 6.0;
        let lines = SMALL.wrap(name, free);
        let fits = lines.iter().all(|line| SMALL.wide(line) <= free) && lines.len() as f32 * 10.0 < over.h * scale - 4.0;
        // What is inside another may cover its middle.
        if !fits || ground.room(over.center()) != *room {
            continue;
        }
        let middle = on(over.center());
        for (k, line) in lines.iter().enumerate() {
            let y = middle.y + (k as f32 - lines.len() as f32 / 2.0) * 10.0 + 1.5;
            SMALL.print(d, vec2(middle.x - SMALL.wide(line) / 2.0, y), line, FADED, "plan");
        }
    }

    let spot = |d: &mut DrawList, at: Vec2, size: f32, color: Color| {
        d.triangle(at + vec2(-size, 0.0), at + vec2(0.0, -size), at + vec2(size, 0.0), color).tag("plan", 0);
        d.triangle(at + vec2(-size, 0.0), at + vec2(size, 0.0), at + vec2(0.0, size), color).tag("plan", 0);
    };
    let square = |d: &mut DrawList, at: Vec2, size: f32, color: Color| {
        d.rect(Rect::new(at.x - size, at.y - size, size * 2.0, size * 2.0), color).tag("plan", 0);
    };
    let arrow = |d: &mut DrawList, at: Vec2, heading: f32, size: f32, color: Color| {
        let ahead = Vec2::from_angle(heading);
        let aside = ahead.perpendicular() * (size * 0.7);
        for (more, color) in [(1.6, PRINT), (0.0, color)] {
            let (tip, back) = (at + ahead * (size + more * 1.4), at - ahead * (size * 0.8 + more));
            let aside = aside * (1.0 + more / size);
            d.triangle(tip, back + aside, back - aside, color).tag("plan", 0);
        }
    };
    let page = world.page();
    if ground.holds(page.exit.center()) {
        let out = on(page.exit.center());
        square(d, out, 4.0, PRINT);
        square(d, out, 3.0, GREEN);
    }
    for bin in spots.bins {
        square(d, on(bin.at), 2.0, Color::hex(0x6c_58_40));
    }
    if ground.holds(spots.fuses) {
        square(d, on(spots.fuses), 2.0, AMBER);
    }
    for (lens, mount) in world.lenses.iter().zip(spots.cameras) {
        if quiet && !lens.broken {
            arrow(d, on(mount.at.ground()), mount.facing, 3.0, BLUE);
        }
    }
    // In the book everything is still where it was.
    let book = matches!(world.phase, Phase::Book { .. });
    if book {
        for papers in page.papers {
            spot(d, on(papers.at.ground()), 4.0, GREEN);
        }
    }
    if !quiet && (book && page.papers.is_empty() || world.cases.contains(&Case::InSafe)) {
        spot(d, on(spots.safe), 4.0, GREEN);
    }
    for (_, papers, fire) in world.papers().filter(|(_, _, fire)| !book && !fire.is_ash()) {
        spot(d, on(papers.at.ground()), 4.0, if fire.lit { AMBER } else { GREEN });
    }
    for case in &world.cases {
        if let Case::Floor { at } = case {
            spot(d, on(*at), 3.0, GREEN);
        }
    }
    if world.phase == Phase::On {
        // Whom one of the two sees or has marked, and no one else.
        let seen = |at: Vec3| world.left().any(|(_, player)| ground.sees(player.eye(), at, &world.leaves));
        if let Some(mark) = world.people.first().filter(|mark| page.alive && mark.sleeps() && !mark.hidden) {
            spot(d, on(mark.pos), 5.0, GREEN);
        }
        for person in world.people.iter().filter(|person| person.is_up()) {
            if person.marked == 0 && !seen(person.pos.at_height(1.4)) {
                if person.kind == Kind::Mark {
                    // Where they were, and are no more for sure.
                    spot(d, on(person.last), 5.0, Color::hex(0xd8_90_84));
                    SMALL.print(d, on(person.last) + vec2(5.0, -3.0), "?", RED, "plan");
                }
                continue;
            }
            let at = on(person.pos);
            match person.kind {
                Kind::Mark => spot(d, at, 5.0, RED),
                kind if kind.is_armed() => arrow(d, at, person.heading, 3.5, AMBER),
                _ => square(d, at, 1.0, FADED),
            }
        }
        for (by, ping) in world.pings.iter().enumerate() {
            if let Some(ping) = ping {
                spot(d, on(ping.at.ground()), 4.0, world.looks[by].paint.color());
            }
        }
        for (k, them) in world.left() {
            arrow(d, on(them.pos), them.heading, 5.0, world.looks[k].paint.color());
        }
    }

    // What is what, beside it.
    let x = from.x + wide + 10.0;
    let mut y = all.y + 22.0;
    let mut line = |d: &mut DrawList, text: &str, sign: &dyn Fn(&mut DrawList, Vec2)| {
        sign(d, vec2(x + 4.0, y + 4.0));
        PRINTED.print(d, vec2(x + 14.0, y), text, PRINT, "plan");
        y += 14.0;
    };
    for (k, _) in world.left() {
        let text = if k == seat { "you" } else { NAMES[k] };
        line(d, text, &|d, at| arrow(d, at, -std::f32::consts::FRAC_PI_2, 5.0, world.looks[k].paint.color()));
    }
    line(d, "your target", &|d, at| spot(d, at, 5.0, RED));
    if world.phase == Phase::On {
        line(d, "was last there", &|d, at| {
            spot(d, at, 5.0, Color::hex(0xd8_90_84));
            SMALL.print(d, at + vec2(2.0, -3.0), "?", RED, "plan");
        });
    }
    line(d, "a guard seen", &|d, at| arrow(d, at, -std::f32::consts::FRAC_PI_2, 3.5, AMBER));
    line(d, "the way out", &|d, at| square(d, at, 3.0, GREEN));
    if !quiet {
        let boxes = !page.papers.is_empty();
        line(d, if boxes { "a box to burn" } else { "the safe" }, &|d, at| spot(d, at, 4.0, GREEN));
        if boxes {
            line(d, "one alight", &|d, at| spot(d, at, 4.0, AMBER));
        }
    }
    if quiet {
        line(d, "a camera", &|d, at| arrow(d, at, 0.0, 3.0, BLUE));
    }
    line(d, "fuse box", &|d, at| square(d, at, 2.0, AMBER));
    line(d, "hides a body", &|d, at| square(d, at, 2.0, Color::hex(0x6c_58_40)));
    line(d, "locked", &|d, at| {
        d.rect(Rect::new(at.x - 4.0, at.y - 1.0, 9.0, 2.0), RED).tag("plan", 0);
    });
    if quiet {
        // As one is dressed now.
        for (area, text, color) in [(Area::Open, "public", 0xf4_ec_d8), (Area::Staff, "staff only", STAFF), (Area::Private, "private", PRIVATE)] {
            line(d, text, &|d, at| {
                let on = Rect::new(at.x - 5.0, at.y - 5.0, 11.0, 11.0);
                d.rect(on, PRINT).tag("plan", 0);
                let on = Rect::new(on.x + 1.0, on.y + 1.0, 9.0, 9.0);
                d.rect(on, Color::hex(color)).tag("plan", 0);
                hatch(d, on, area);
            });
        }
    }
    if world.phase == Phase::On {
        say(d, vec2(all.x + 10.0, all.bottom() + 4.0), &format!("No one stops while you read. Hold {} to let the page go.", engine::buttons::START), Color::hex(0xd8_d2_c4));
    }
}
