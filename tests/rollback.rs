//! A match between two machines (the engine's A128), with no window and no network:
//! two clients over the engine's packet link in memory, which is late and loses
//! packets by a seed. Each hand is a bot that reads the world as its own machine
//! guesses it, so both look round, shoot and work, and guesses of the other are often
//! wrong. Both must end on the world a straight run of the settled inputs gives.

use assassins::bot::{Bot, Style};
use assassins::{SEATS, Tuning, World};
use engine::prelude::*;
use net::{DirectRelay, MemoryPackets, PacketHub, Rollback, RollbackLink};

/// The window the shipped player plays a rollback match with.
const WINDOW: u32 = 12;

struct Client {
    bot: Bot,
    link: RollbackLink<World, DirectRelay<MemoryPackets>>,
    settled: Vec<Vec<Input>>,
    again: u64,
}

fn ends_as_one(page: u8, end: u64) -> World {
    let start = World::new(4, Tuning { page, begin: true, ..Tuning::at_the_book() });
    let hub = PacketHub::new(SEATS as u32, 11, (2, 6), 100);
    let mut clients: Vec<Client> = (0..SEATS)
        .map(|seat| Client {
            bot: Bot::new(seat, Style::Asked),
            link: RollbackLink::new(
                Rollback::new(SEATS as u32, seat as u32, 0, WINDOW),
                DirectRelay::new(SEATS as u32, seat as u32, 7, hub.packets(seat as u32)),
                start.clone(),
            ),
            settled: Vec::new(),
            again: 0,
        })
        .collect();
    let done = |client: &Client| client.link.frame() >= end && client.settled.len() as u64 >= end;
    for _ in 0..end * 4 {
        if clients.iter().all(done) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            let mut events = Vec::new();
            client.again += client.link.poll(&mut events, &mut client.settled).expect("the link holds");
            if client.link.frame() < end {
                let input = client.bot.input(client.link.state());
                client.link.step(input, &mut events, &mut client.settled);
            }
        }
    }
    assert!(clients.iter().all(done), "the match did not end");
    let mut straight = start;
    for inputs in &clients[0].settled {
        straight.step_players(inputs, &mut Vec::new());
    }
    for client in &clients {
        assert_eq!(client.settled, clients[0].settled);
        assert_eq!(client.link.rollback().desync(), None);
        assert!(client.again > 30, "only {} stepped again", client.again);
        assert!(*client.link.state() == straight, "two machines, two worlds");
    }
    straight
}

#[test]
fn two_machines_in_a_firefight_end_on_one_world() {
    let world = ends_as_one(1, 60 * 45);
    assert!(world.tally.guards >= 6 && world.alarm.is_some(), "{:?}", world.tally);
}

#[test]
fn two_machines_at_a_quiet_page_end_on_one_world() {
    let world = ends_as_one(0, 60 * 45);
    assert!(world.alarm.is_none() && world.left().count() == 2);
}

#[test]
fn two_machines_at_the_pier_end_on_one_world() {
    let world = ends_as_one(2, 60 * 45);
    assert!(world.alarm.is_none() && world.left().count() == 2);
    let world = ends_as_one(3, 60 * 45);
    assert!(world.tally.guards >= 3 && world.alarm.is_some(), "{:?}", world.tally);
}

/// Boxes that burn, a wave or two, and whoever goes down on their knees.
#[test]
fn two_machines_among_burning_boxes_end_on_one_world() {
    let world = ends_as_one(8, 60 * 60);
    assert!(world.alarm.is_some() && world.fires.iter().any(|fire| fire.burnt > 0), "{:?} {:?}", world.fires, world.tally);
}

/// Up a scaffold, in at a window and down a rope: all of it is of the one world too.
#[test]
fn two_machines_that_climb_end_on_one_world() {
    let world = ends_as_one(11, 60 * 120);
    assert!(world.alarm.is_none() && world.left().any(|(_, player)| player.z > 3.0), "{:?}", world.left().map(|(_, player)| player.at()).collect::<Vec<_>>());
    let world = ends_as_one(10, 60 * 80);
    assert!(world.tally.guards >= 3 && world.alarm.is_some(), "{:?}", world.tally);
}
