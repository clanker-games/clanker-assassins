//! Who may be where, as one of the two is dressed now, and how they are told: a sign at
//! the foot of the picture that is always there, a line round the picture while they are
//! where they may not be, and at each way in a sign and a stripe on the floor before they
//! go through. Three kinds, told apart by their shape and their words as well as by their
//! color, for those who see colors alike: a round one, a square on its point with a `!`,
//! and a round one with a bar across. `plan` has the same three on its sheet.
//!
//! The rules are `Player::trespasses` and `Room::is_private`; nothing here is a rule.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::hud::{BACK, INK, PRINT, RED, say_mid};
use crate::letters::SAID;
use crate::look::Outfit;
use crate::pages::Page;
use crate::people::{steps, wrapped};
use crate::place::{BODY, DOOR, FLOOR, M, Place, Room, WALL};
use crate::player::Player;
use crate::{Phase, World};

/// What a place is to one of the two, the worse the later.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Area {
    /// No one minds them there.
    #[default]
    Open,
    /// For those who work there: the staff's clothes pass, and a guard's.
    Staff,
    /// Not even for them: only a guard's clothes pass.
    Private,
}

/// What it is where one of the two stands, and for how many steps it has been.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stood {
    pub area: Area,
    pub since: u32,
}

/// How long the sign says more than its name once it has changed.
const TELLS: u32 = steps(4.0);
/// How near a way in is told of, before one is through it.
const AHEAD: f32 = 3.4;
/// How far off the signs at the ways in are drawn.
const SHOWN: f32 = 24.0;

impl Area {
    /// What `room` is to `player` on `page`.
    pub fn of(player: &Player, page: &Page, room: Room) -> Area {
        if !player.trespasses(page, room) {
            Area::Open
        } else if room.is_private() {
            Area::Private
        } else {
            Area::Staff
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Area::Open => "PUBLIC",
            Area::Staff => "STAFF ONLY",
            Area::Private => "PRIVATE",
        }
    }

    /// Which clothes pass there, for who has just come in.
    pub fn says(self) -> &'static str {
        match self {
            Area::Open => "",
            Area::Staff => "Only staff and guard clothes pass here",
            Area::Private => "Only guard clothes pass here",
        }
    }

    pub const fn color(self) -> Color {
        match self {
            Area::Open => Color::hex(0x5c_cc_b4),
            Area::Staff => Color::hex(0xf4_b4_38),
            Area::Private => Color::hex(0xd0_30_30),
        }
    }

    /// The ink that is read on its color.
    fn ink(self) -> Color {
        if self == Area::Private { INK } else { PRINT }
    }

    /// Its shape, `size` from its middle to its edge.
    pub fn mark(self, d: &mut DrawList, at: Vec2, size: f32) {
        let s = size;
        match self {
            Area::Open => {
                d.ellipse(at, s * 0.8, s * 0.8, self.color()).tag("area", 0);
            }
            Area::Staff => {
                let ring = |s: f32| [at + vec2(0.0, -s), at + vec2(s, 0.0), at + vec2(0.0, s), at + vec2(-s, 0.0)];
                d.polygon(&ring(s * 1.15), PRINT).tag("area", 0);
                d.polygon(&ring(s * 0.95), self.color()).tag("area", 0);
                d.rect(Rect::new(at.x - s * 0.12, at.y - s * 0.52, s * 0.24, s * 0.6), PRINT).tag("area", 0);
                d.rect(Rect::new(at.x - s * 0.12, at.y + s * 0.24, s * 0.24, s * 0.24), PRINT).tag("area", 0);
            }
            Area::Private => {
                d.ellipse(at, s, s, INK).tag("area", 0);
                d.ellipse(at, s * 0.84, s * 0.84, self.color()).tag("area", 0);
                d.rect(Rect::new(at.x - s * 0.55, at.y - s * 0.18, s * 1.1, s * 0.36), INK).tag("area", 0);
            }
        }
    }
}

/// Where two rooms meet and one walks from one into the other: from where to where, the
/// room to the west or the north of it and the one to the other side, and whether
/// it runs along x.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayIn {
    pub from: Vec2,
    pub to: Vec2,
    /// How high the floor is that it is on.
    pub z: f32,
    pub rooms: [Room; 2],
    pub across: bool,
    /// Whether there is wall over it, for a sign to hang on.
    pub lintel: bool,
}

impl WayIn {
    pub fn middle(&self) -> Vec2 {
        (self.from + self.to) * 0.5
    }

    /// The way out of it on the side of its first room, or of its second.
    fn out(&self, side: usize) -> Vec2 {
        let to = if side == 0 { -1.0 } else { 1.0 };
        if self.across { vec2(0.0, to) } else { vec2(to, 0.0) }
    }

    /// Of its two rooms the one that is worse to `player`, by its side, and what it is.
    /// None where they are alike.
    pub fn worse(&self, player: &Player, page: &Page) -> Option<(usize, Area)> {
        let [a, b] = self.rooms.map(|room| Area::of(player, page, room));
        match a.cmp(&b) {
            std::cmp::Ordering::Less => Some((1, b)),
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Greater => Some((0, a)),
        }
    }
}

/// How far apart a line between two rooms is looked at.
const PACE: f32 = 0.1;

/// Every way between two rooms of `place`, doors among them.
pub(crate) fn ways(place: &Place) -> Vec<WayIn> {
    let floors = if place.spots.over.is_empty() { 1 } else { crate::opera::FLOORS };
    (0..floors).flat_map(|floor| ways_on(place, floor as f32 * FLOOR)).collect()
}

/// Those on the floor that is `z` up.
fn ways_on(place: &Place, z: f32) -> Vec<WayIn> {
    let mut ways: Vec<WayIn> = Vec::new();
    // Every line a room begins or ends at, once.
    let edges = |pick: fn(&Rect) -> [f32; 2]| {
        let over = place.spots.over.iter().filter(|(_, _, [from, to])| *from < z + 0.1 && *to > z + 0.1);
        let over = over.map(|(_, [x0, y0, x1, y1], _)| Rect::new(*x0, *y0, x1 - x0, y1 - y0));
        let mut all: Vec<f32> = place.rooms().map(|(_, on)| on).chain(over).flat_map(|on| pick(&on)).collect();
        all.sort_by(f32::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        all
    };
    for (across, lines, long) in [
        (true, edges(|over| [over.y, over.bottom()]), place.spots.wide),
        (false, edges(|over| [over.x, over.right()]), place.spots.deep),
    ] {
        for line in lines {
            let at = |along: f32, off: f32| if across { vec2(along, line + off) } else { vec2(line + off, along) };
            let meets = |along: f32| {
                let sides = [at(along, -0.1), at(along, 0.1)];
                let rooms = sides.map(|side| place.room(side.at_height(z)));
                // Over the ground the way from one roof to the next is no way in.
                let through = rooms[0] != rooms[1] && (z == 0.0 || rooms.iter().any(|room| room.is_inside())) && sides.iter().all(|side| place.holds(*side) && (place.floor(side.at_height(z)) - z).abs() < 0.3);
                (through && [-0.5, 0.0, 0.5].iter().all(|off| place.fits(at(along, *off).at_height(z), BODY))).then_some(rooms)
            };
            let mut open: Option<(f32, [Room; 2])> = None;
            for k in 0..=(long / PACE) as u32 {
                let along = k as f32 * PACE;
                let rooms = if along < long { meets(along) } else { None };
                if open.is_some_and(|(_, was)| Some(was) != rooms) {
                    let (from, rooms) = open.take().expect("one is open");
                    // As wide as the gap, not as what of it a body's middle goes through.
                    let (from, to) = (at((from - BODY).max(0.0), 0.0), at((along - PACE + BODY).min(long), 0.0));
                    let over = ((from + to) * 0.5).at_height(z + DOOR + 0.35);
                    let lintel = place.solids.iter().any(|solid| {
                        (solid.low.x..=solid.high.x).contains(&over.x) && (solid.low.y..=solid.high.y).contains(&over.y) && (solid.low.z..=solid.high.z).contains(&over.z)
                    });
                    ways.push(WayIn { from, to, z, rooms, across, lintel });
                }
                if open.is_none() {
                    open = rooms.map(|rooms| (along, rooms));
                }
            }
        }
    }
    ways
}

impl World {
    /// What it is to a seat where they stand. None where it is no matter any more: once
    /// the bell has gone everyone is after them wherever they are.
    pub fn area(&self, seat: usize) -> Option<Area> {
        let player = self.player(seat).filter(|_| self.phase == Phase::On && self.alarm.is_none())?;
        Some(Area::of(player, self.page(), self.ground().room(player.at())))
    }

    /// The way in before a seat that is worse than where they are: what lies behind it.
    pub fn ahead(&self, seat: usize) -> Option<(Area, Room)> {
        self.area(seat)?;
        let player = self.player(seat).filter(|player| player.is_up())?;
        let near = self.ground().ways().iter().filter(|way| (way.z - player.z).abs() < 1.5).filter_map(|way| {
            let (side, area) = way.worse(player, self.page())?;
            let along = way.to - way.from;
            let share = ((player.pos - way.from).dot(along) / along.dot(along).max(0.01)).clamp(0.0, 1.0);
            let to = way.from + along * share - player.pos;
            let far = to.length();
            // From its better side, and only where they are headed.
            let outside = (player.pos - way.middle()).dot(way.out(side)) < 0.0;
            let faces = far < 0.5 || wrapped(to.angle() - player.heading).abs() < 0.8;
            (outside && faces && far < AHEAD && self.ground().walks(player.at(), (player.pos + to).at_height(way.z))).then_some((far, area, way.rooms[side]))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, area, room)| (area, room))
    }

    /// Counts for how long each has been where it is as it is.
    pub(crate) fn step_areas(&mut self) {
        for seat in 0..self.areas.len() {
            let area = self.area(seat).unwrap_or_default();
            let stood = &mut self.areas[seat];
            *stood = if stood.area == area { Stood { area, since: stood.since.saturating_add(1) } } else { Stood { area, since: 0 } };
        }
    }
}

/// The name of the clothes they pass in.
fn passes(player: &Player) -> Option<&'static str> {
    Some(match player.wears? {
        Outfit::Guard => "YOU PASS: GUARD",
        Outfit::Staff => "YOU PASS: STAFF",
        Outfit::Docker => "YOU PASS: DOCKER",
        _ => return None,
    })
}

/// The sign at the foot of the picture, what lies ahead over it, and the line round the
/// picture where they may not be.
pub fn draw(world: &World, seat: usize, player: &Player, d: &mut DrawList) {
    let Some(area) = world.area(seat) else {
        return;
    };
    let stood = world.areas[seat];
    let fresh = stood.area == area && stood.since < TELLS && area != Area::Open;
    if area != Area::Open {
        frame(area, stood.since, d);
    }
    // Where no one minds them for their clothes alone, those are what holds it.
    let text = if area == Area::Open && !player.wanted { passes(player).unwrap_or(area.name()) } else { area.name() };
    let wide = SAID.wide(text) + 27.0;
    let on = Rect::new((320.0 - wide / 2.0).round(), 329.0, wide, 15.0);
    let (back, ink) = if area == Area::Open { (BACK, area.color()) } else { (area.color(), area.ink()) };
    d.rect(Rect::new(on.x - 1.0, on.y - 1.0, on.w + 2.0, on.h + 2.0), Color::rgba(8, 10, 16, 200)).tag("area", 0);
    d.rect(on, back).tag("area", 0);
    area.mark(d, vec2(on.x + 10.0, on.y + 7.5), 5.5);
    SAID.print(d, vec2(on.x + 20.0, on.y + 4.0), text, ink, "area");
    let y = 313.0;
    if player.wanted {
        return say_mid(d, 320.0, y + 3.0, "They know your face", RED);
    }
    if let Some((next, room)) = world.ahead(seat).filter(|_| !fresh) {
        let text = format!("{} AHEAD: {}", next.name(), room.name());
        let wide = SAID.wide(&text) + 25.0;
        let on = Rect::new((320.0 - wide / 2.0).round(), y, wide, 13.0);
        d.rect(on, BACK).tag("area", 0);
        next.mark(d, vec2(on.x + 9.0, on.y + 6.5), 5.0);
        let color = if next == Area::Private { Color::hex(0xff_8a_80) } else { next.color() };
        SAID.print(d, vec2(on.x + 19.0, on.y + 3.0), text, color, "area");
    } else if fresh {
        let wide = SAID.wide(area.says()) + 8.0;
        d.rect(Rect::new((320.0 - wide / 2.0).round(), y, wide, 13.0), BACK).tag("area", 0);
        SAID.print(d, vec2((324.0 - wide / 2.0).round(), y + 3.0), area.says(), INK, "area");
    }
}

/// A line round the picture: broken where only the staff may be, and whole where not even
/// they may. Thick as one comes in.
fn frame(area: Area, since: u32, d: &mut DrawList) {
    let thick = if since < 45 { 5.0 } else { 2.0 };
    let color = area.color();
    let (long, gap): (f32, f32) = if area == Area::Staff { (24.0, 16.0) } else { (640.0, 0.0) };
    let mut along = |total: f32, side: &dyn Fn(f32, f32) -> [Rect; 2]| {
        let mut at = 0.0;
        while at < total {
            for rect in side(at, long.min(total - at)) {
                d.rect(rect, color).tag("area", 0);
            }
            at += long + gap;
        }
    };
    along(640.0, &|at, long| [Rect::new(at, 0.0, long, thick), Rect::new(at, 360.0 - thick, long, thick)]);
    along(360.0, &|at, long| [Rect::new(0.0, at, thick, long), Rect::new(640.0 - thick, at, thick, long)]);
}

/// The signs and stripes at the ways in, in the scene.
pub fn draw_ways(d: &mut DrawList, world: &World, seat: usize, eye: Vec3) {
    let Some(player) = world.player(seat).filter(|_| world.area(seat).is_some()) else {
        return;
    };
    for way in world.ground().ways() {
        if (way.middle().at_height(way.z + 1.6) - eye).length() > SHOWN {
            continue;
        }
        if let Some((side, area)) = way.worse(player, world.page()) {
            draw_way(d, way, side, area);
        }
    }
}

fn draw_way(d: &mut DrawList, way: &WayIn, side: usize, area: Area) {
    // On the better side, before one is through.
    let out = way.out(1 - side);
    let along = (way.to - way.from).normalized();
    let long = way.from.distance(way.to);
    let color = area.color();
    let lies = |d: &mut DrawList, middle: f32, long: f32, off: f32, wide: f32, color: Color| {
        let at = way.from + along * middle + out * off;
        let size = if way.across { vec3(long, wide, 0.012) } else { vec3(wide, long, 0.012) };
        d.block(at.at_height(way.z + 0.014) * M, size * M, color).no_shadow().tag("way", 0);
    };
    match area {
        Area::Staff => {
            // Broken, as the line round the picture.
            let count = (long / 0.5).round().max(2.0);
            let step = long / count;
            for k in 0..count as u32 {
                lies(d, (k as f32 + 0.5) * step, step * 0.62, 0.42, 0.16, color);
            }
        }
        _ => {
            lies(d, long / 2.0, long, 0.38, 0.12, color);
            lies(d, long / 2.0, long, 0.58, 0.12, color);
        }
    }
    // Over the door, or on a post beside it where there is nothing over it.
    let (at, up) = if way.lintel {
        (way.middle() + out * 0.21, way.z + (DOOR + 0.3).min(WALL - 0.3))
    } else {
        let at = way.from + along * 0.06 + out * 0.24;
        d.block(at.at_height(way.z + 0.8) * M, vec3(0.05, 0.05, 1.6) * M, Color::hex(0x3a_3c_44)).tag("way", 0);
        (at + out * 0.04, way.z + 1.62)
    };
    let mut plate = |right: f32, up: f32, wide: f32, tall: f32, off: f32, color: Color, lean: f32| {
        let at = (at + along * right + out * off).at_height(up);
        let (size, about) = if way.across { (vec3(wide, 0.03, tall), vec3(0.0, 1.0, 0.0)) } else { (vec3(0.03, wide, tall), vec3(1.0, 0.0, 0.0)) };
        d.block(at * M, size * M, color).orient(Turn3::about(about, lean)).no_shadow().shine(0.35).tag("way", 0);
    };
    if area == Area::Staff {
        // A square on its point, and a `!`.
        let lean = std::f32::consts::FRAC_PI_4;
        plate(0.0, up, 0.36, 0.36, 0.0, PRINT, lean);
        plate(0.0, up, 0.30, 0.30, 0.012, color, lean);
        plate(0.0, up + 0.05, 0.045, 0.14, 0.024, PRINT, 0.0);
        plate(0.0, up - 0.08, 0.045, 0.045, 0.024, PRINT, 0.0);
    } else {
        // Eight sides of red, each pair a bar from one to the other, and a bar across.
        for k in 0..4 {
            let lean = k as f32 * std::f32::consts::FRAC_PI_4;
            plate(0.0, up, 0.44, 0.44 * 0.414, 0.0, INK, lean);
            plate(0.0, up, 0.38, 0.38 * 0.414, 0.012, color, lean);
        }
        plate(0.0, up, 0.26, 0.075, 0.024, INK, 0.0);
    }
}
