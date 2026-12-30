use super::*;
use crate::arena::{
    tape::{IndexedPlayback, Recorder, Tape},
    Arena, Pilot, Settings,
};

fn game(mode: Mode) -> Arena {
    let mut settings = Settings::new(mode);
    settings.map = 0;
    let mut game = Arena::new(settings).unwrap();
    game.frame.players[0].spawn(Point::new(80, 260, 0), 0);
    game
}

fn request(kind: Radio) -> Command {
    Command {
        aim: Point::new(80, 450, HEIGHT / 2),
        radio: Some(kind),
        ..Command::default()
    }
}

fn advance(game: &mut Arena, command: Command, ticks: u32) {
    let mut inputs = vec![Command::default(); game.frame.players.len()];
    inputs[0] = command;
    for _ in 0..ticks {
        game.step(&inputs);
    }
}

#[test]
fn targets_clip_to_geometry_without_acquiring_an_enemy() {
    let mark = request(Radio::Mark);
    let mut game = game(Mode::Tdm);
    game.frame.players[1].spawn(Point::new(80, 355, 0), 0);
    advance(&mut game, mark, 1);
    assert_eq!(game.frame.objectives.radio[0].pos, mark.aim);
    game.frame.players[1].pos.x += 120;
    advance(&mut game, Command::default(), COOLDOWN);
    assert_eq!(game.frame.objectives.radio[0].pos, mark.aim);
    let aim = Point::new(550, 260, HEIGHT / 2);
    let eye = aim_at(&game.frame.players[0]);
    let wall = game.frame.map().trace(eye, aim).unwrap();
    advance(
        &mut game,
        Command {
            aim,
            ..request(Radio::Danger)
        },
        1,
    );
    let danger = game.frame.objectives.radio[0];
    assert_eq!(game.frame.objectives.radio.len(), 1);
    assert_eq!(danger.kind, Radio::Danger);
    assert_eq!(danger.pos, wall.pos);
    assert_ne!(danger.pos, aim);
    let map = game.frame.map();
    let p = &game.frame.players[0];
    let far = target(map, p, Point::new(80, 32000, eye.z));
    assert!(eye.distance_squared(far) <= i64::from(view_range(p.weapon)).pow(2));
    let sky = target(map, p, Point::new(80, 260, 30000));
    assert!(sky.z <= map.floor(sky) + HEIGHT);
    let edge = target(map, p, Point::new(-200, 260, eye.z));
    assert_eq!(edge, Point::new(0, 260, eye.z));
}

#[test]
fn held_input_cannot_refresh_an_expired_call_or_bypass_the_cooldown() {
    let mut game = game(Mode::Ctf);
    let mark = request(Radio::Mark);
    advance(&mut game, mark, 1);
    let old = game.frame.objectives.radio.clone();
    advance(&mut game, Command::default(), COOLDOWN - 2);
    advance(&mut game, request(Radio::Danger), 1);
    assert_eq!(game.frame.objectives.radio, old);
    advance(&mut game, request(Radio::Danger), RADIO_LIFETIME);
    assert!(game.frame.objectives.radio.is_empty());
    advance(&mut game, Command::default(), 1);
    advance(&mut game, mark, 1);
    assert_eq!(
        game.frame.objectives.radio[0].expires,
        game.frame.tick + RADIO_LIFETIME
    );
    advance(&mut game, mark, RADIO_LIFETIME - 1);
    assert_eq!(game.frame.objectives.radio.len(), 1);
    advance(&mut game, mark, 1);
    assert!(game.frame.objectives.radio.is_empty());
}

#[test]
fn team_capacity_is_independent_and_handoffs_and_rounds_drop_stale_markers() {
    let mut game = game(Mode::Competitive);
    let inputs = vec![request(Radio::Mark); game.frame.players.len()];
    game.step(&inputs);
    for team in 0..2 {
        assert_eq!(
            game.frame
                .objectives
                .radio
                .iter()
                .filter(|c| c.team == team)
                .count(),
            TEAM_LIMIT
        );
    }
    game.assign(&Pilot::human(0, "New")).unwrap();
    assert!(game.frame.objectives.radio.iter().all(|c| c.player != 0));
    game.frame.phase = Phase::RoundOver;
    game.frame.phase_end = game.frame.tick + 1;
    advance(&mut game, Command::default(), 1);
    assert_eq!(game.frame.round, 2);
    assert!(game.frame.objectives.radio.is_empty());
    advance(&mut game, request(Radio::Danger), 1);
    assert_eq!(game.frame.objectives.radio.len(), 1);
    game.frame.phase = Phase::RoundOver;
    game.frame.objectives.next_map = Some(2);
    game.frame.phase_end = game.frame.tick + 1;
    advance(&mut game, Command::default(), 1);
    assert_eq!(game.frame.map, 2);
    assert!(game.frame.objectives.radio.is_empty());
}

#[test]
fn a_held_callout_cannot_cross_the_round_break_or_map_change() {
    for next_map in [None, Some(2)] {
        let mut game = game(Mode::Competitive);
        let mark = request(Radio::Mark);
        advance(&mut game, mark, 1);
        assert_eq!(game.frame.objectives.radio.len(), 1);
        game.frame.phase = Phase::RoundOver;
        game.frame.phase_end = game.frame.tick + 3;
        game.frame.objectives.next_map = next_map;
        advance(&mut game, mark, 3);
        assert!(game.frame.objectives.radio.is_empty());
        advance(&mut game, Command::default(), 1);
        advance(&mut game, mark, 1);
        assert_eq!(game.frame.objectives.radio.len(), 1);
    }
}

#[test]
fn no_callouts_from_dead_disconnected_solo_or_invalid_senders() {
    let mark = request(Radio::Mark);
    for mode in [Mode::Lives, Mode::BattleRoyale] {
        let mut game = game(mode);
        advance(&mut game, mark, 1);
        assert!(game.frame.objectives.radio.is_empty());
    }
    for aim in [Point::default(), Point::new(i32::MIN, 0, 0)] {
        let mut game = game(Mode::Competitive);
        advance(&mut game, Command { aim, ..mark }, 1);
        assert!(game.frame.objectives.radio.is_empty());
    }
    for alive in [true, false] {
        let mut game = game(Mode::Competitive);
        if alive {
            game.frame.players[0].connected = false;
        } else {
            game.frame.players[0].hp = 0;
        }
        advance(&mut game, mark, 1);
        assert!(game.frame.objectives.radio.is_empty());
    }
}

#[test]
fn seeking_through_a_held_command_does_not_repeat_the_marker() -> anyhow::Result<()> {
    let settings = Settings::new(Mode::Tdm);
    let mut game = Arena::new(settings)?;
    let mut recorder = Recorder::new(settings);
    let mut commands = vec![Command::default(); settings.seats as usize];
    let sent = 7 * HZ;
    for tick in 1..=sent + RADIO_LIFETIME + 1 {
        if tick == sent {
            commands[0] = request(Radio::Danger);
        }
        game.step(&commands);
        recorder.append(&game.frame, &[], &commands)?;
    }
    let tape = Tape::decode(&recorder.finish()?.encode()?)?;
    assert_eq!(tape.verify()?, game.frame);
    let mut replay = IndexedPlayback::new(tape)?;
    while replay.frame().tick < replay.duration() {
        replay.advance()?;
    }
    assert_eq!(replay.frame(), &game.frame);
    for tick in [
        sent - 1,
        sent,
        sent + HZ * 2,
        sent + RADIO_LIFETIME,
        sent + HZ,
    ] {
        replay.restore(tick)?;
        while replay.frame().tick < tick {
            replay.advance()?;
        }
        let calls = &replay.frame().objectives.radio;
        assert_eq!(
            calls.len(),
            usize::from((sent..sent + RADIO_LIFETIME).contains(&tick))
        );
        if let Some(call) = calls.first() {
            assert_eq!(call.kind, Radio::Danger);
            assert_eq!(call.expires, sent + RADIO_LIFETIME);
        }
    }
    Ok(())
}
