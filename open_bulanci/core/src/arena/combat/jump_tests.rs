use super::*;
use crate::arena::{map_id, Phase};

fn crossing(z: i32) -> Frame {
    let mut actor = Actor {
        connected: true,
        ..Actor::default()
    };
    actor.spawn(Point::new(1456, 1200, z), 0);
    Frame {
        map: map_id("castle").unwrap(),
        phase: Phase::Live,
        players: vec![actor],
        ..Frame::default()
    }
}

fn advance(combat: &mut Combat, frame: &mut Frame, command: Command) {
    frame.events.clear();
    frame.tick += 1;
    let mut predicted = frame.players[0].clone();
    Combat::predict(frame, &mut predicted, command);
    combat.step(frame, &[command]);
    assert_eq!(frame.players[0], predicted);
    assert!(frame.map().fits(predicted.pos));
}

#[test]
fn jumps_clip_against_each_crossing_and_land_once_on_the_same_material() {
    for z in [0, 64, 128] {
        let mut frame = crossing(z);
        let mut combat = Combat::default();
        let start = frame.players[0].pos;
        let material = frame.map().ground_material(start).unwrap();
        let mut peak = z;
        let mut contacts = Vec::new();
        for tick in 1..=HZ {
            let cmd = Command {
                jump: matches!(tick, 1 | 3),
                ..Command::default()
            };
            advance(&mut combat, &mut frame, cmd);
            let player = &frame.players[0];
            peak = peak.max(player.pos.z);
            for event in &frame.events {
                if let Event::Step { player: 0, step } = event {
                    assert_eq!(player.pos, start);
                    assert_eq!(step.surface, material.into());
                    assert!(!step.light);
                    contacts.push(tick);
                }
            }
        }
        assert_eq!(peak - z, if z == 128 { 25 } else { 16 });
        assert_eq!(contacts.len(), 1);
        assert!(contacts[0] > 10 && contacts[0] <= 21);
        assert_eq!(frame.players[0].pos, start);
    }
}

#[test]
fn players_cannot_pass_through_each_other_or_jump_while_planting_or_dashing() {
    let mut frame = crossing(128);
    let mut combat = Combat::default();
    let mut rider = frame.players[0].clone();
    rider.id = 1;
    rider.pos.z += HEIGHT;
    frame.players.push(rider);
    let jump = Command {
        jump: true,
        ..Command::default()
    };
    advance(&mut combat, &mut frame, jump);
    assert_eq!(frame.players[0].pos.z, 128);
    assert_eq!(frame.players[1].pos.z, 128 + HEIGHT);
    frame.players.pop();
    frame.objectives.bomb.user = Some(0);
    advance(&mut combat, &mut frame, jump);
    assert_eq!(frame.players[0].pos.z, 128);
    frame.objectives.bomb.user = None;
    advance(
        &mut combat,
        &mut frame,
        Command {
            dash: true,
            my: 1,
            ..jump
        },
    );
    for _ in 1..dash_ticks() {
        assert_eq!(frame.players[0].pos.z, 128);
        advance(&mut combat, &mut frame, jump);
    }
    advance(&mut combat, &mut frame, jump);
    assert!(frame.players[0].pos.z > 128);
}

#[test]
fn a_jump_off_the_high_bridge_lands_on_the_middle_deck() {
    let mut frame = crossing(128);
    let mut combat = Combat::default();
    for tick in 1..=HZ {
        let cmd = Command {
            mx: 1,
            jump: tick == 6,
            ..Command::default()
        };
        advance(&mut combat, &mut frame, cmd);
    }
    let player = &frame.players[0];
    assert!(player.pos.x > 1504 + RADIUS);
    assert_eq!(player.pos.z, 64);
    assert_eq!(player.velocity.z, 0);
}

#[test]
fn rooftop_shortcuts_reward_two_timed_running_jumps() {
    let run = |first, second, walk| {
        let mut frame = crossing(0);
        frame.map = map_id("rooftops").unwrap();
        frame.players[0].spawn(Point::new(48 * 32 - 80, 45 * 32 + 16, 0), 0);
        let mut combat = Combat::default();
        for tick in 1..=65 {
            let cmd = Command {
                mx: i8::from(tick < 24 || tick > 35),
                jump: tick == first || tick == second,
                walk,
                ..Command::default()
            };
            advance(&mut combat, &mut frame, cmd);
        }
        frame.players[0].pos
    };
    assert_eq!(run(0, 0, false).z, 0);
    assert_eq!(run(8, 39, true).z, 0);
    assert_eq!(run(8, 0, false).z, 32);
    let landed = run(8, 39, false);
    assert_eq!(landed.z, 64, "{landed:?}");
    assert!(landed.x > 50 * 32 + RADIUS);
}
