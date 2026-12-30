use super::*;
use crate::arena::{tape::Tape, Arena, Match, Settings};

fn arena(mode: Mode, limit: u16) -> Frame {
    Arena::new(Settings {
        limit,
        ..Settings::new(mode)
    })
    .unwrap()
    .frame
}

fn hit(player: u8, victim: u8, damage: u8) -> Event {
    Event::Hit {
        player,
        victim,
        damage,
    }
}

fn kill(killer: u8, victim: u8) -> Event {
    Event::Kill {
        killer,
        victim,
        weapon: Weapon::Pistol,
    }
}

fn play(rules: &mut Rules, frame: &mut Frame, events: &[Event]) {
    frame.events = events.to_vec();
    for event in events {
        if let Event::Kill { victim, .. } = *event {
            frame.players[victim as usize].hp = 0;
        }
    }
    rules.after(frame);
}

#[test]
fn each_death_settles_only_its_own_damage_and_the_highest_assist() {
    let mut frame = arena(Mode::Tdm, 2);
    let mut rules = Rules::default();
    play(
        &mut rules,
        &mut frame,
        &[hit(0, 1, 21), hit(2, 1, 47), hit(0, 1, 22), hit(0, 3, 64)],
    );
    assert!(frame.players.iter().all(|p| p.damage == 0 && p.score == 0));
    play(&mut rules, &mut frame, &[hit(4, 1, 10), kill(4, 1)]);
    assert_eq!(frame.players[0].damage, 43);
    assert_eq!(frame.players[0].assists, 0);
    assert_eq!(frame.players[2].damage, 47);
    assert_eq!(frame.players[2].assists, 1);
    assert_eq!(frame.players[2].score, 1);
    assert_eq!(frame.players[4].damage, 10);
    assert_eq!(frame.players[4].score, 2);
    assert!(frame.players.iter().all(|p| !p.round_mvp));
    play(&mut rules, &mut frame, &[hit(2, 3, 36), kill(2, 3)]);
    assert_eq!(frame.scores, [2, 0]);
    assert_eq!(frame.players[0].damage, 107);
    assert_eq!(frame.players[0].assists, 1);
    assert_eq!(frame.players[2].score, 3);
    assert_eq!(frame.players[2].damage, 83);
    assert!(frame.players[2].round_mvp);
    assert_eq!(frame.players.iter().filter(|p| p.round_mvp).count(), 1);
}

#[test]
fn first_equal_contributor_wins_and_forty_damage_is_below_threshold() {
    let mut frame = arena(Mode::Tdm, 3);
    let mut rules = Rules::default();
    play(
        &mut rules,
        &mut frame,
        &[
            hit(4, 1, 15),
            hit(2, 1, 45),
            hit(4, 1, 30),
            hit(0, 1, 10),
            kill(0, 1),
        ],
    );
    assert_eq!(frame.players[4].assists, 1);
    assert_eq!(frame.players[2].assists, 0);
    frame.tick = frame.players[1].respawn_at;
    rules.before(&mut frame, &[]);
    assert!(frame.players[1].alive());
    play(
        &mut rules,
        &mut frame,
        &[hit(4, 1, 40), hit(0, 1, 60), kill(0, 1)],
    );
    assert_eq!(frame.players[4].damage, 85);
    assert_eq!(frame.players[4].assists, 1);
    assert_eq!(frame.players[0].assists, 0);
}

#[test]
fn dying_first_does_not_forfeit_an_assist_or_disclose_pending_damage() {
    let mut frame = arena(Mode::Tdm, 3);
    let mut rules = Rules::default();
    play(
        &mut rules,
        &mut frame,
        &[hit(0, 1, 60), hit(1, 0, 100), kill(1, 0)],
    );
    assert_eq!(frame.players[0].damage, 0);
    assert_eq!(frame.players[1].damage, 100);
    play(&mut rules, &mut frame, &[hit(2, 1, 40), kill(2, 1)]);
    assert!(!frame.players[0].alive());
    assert_eq!(frame.players[0].assists, 1);
    assert_eq!(frame.players[0].damage, 60);
}

#[test]
fn self_damage_allies_and_environment_never_create_assists() {
    let mut frame = arena(Mode::Tdm, 3);
    let mut rules = Rules::default();
    play(
        &mut rules,
        &mut frame,
        &[
            hit(0, 1, 54),
            hit(1, 1, 46),
            kill(1, 1),
            hit(2, 3, 51),
            hit(SOLO, 3, 49),
            kill(SOLO, 3),
            hit(2, 5, 65),
            hit(7, 5, 35),
            kill(7, 5),
        ],
    );
    assert!(frame.players.iter().all(|p| p.assists == 0 && p.kills == 0));
    assert_eq!(frame.players[0].damage, 54);
    assert_eq!(frame.players[2].damage, 116);
    assert_eq!(frame.players[1].damage, 0);
    assert_eq!(frame.players[7].damage, 0);
    assert_eq!(frame.scores, [0, 0]);
    let mut solo = arena(Mode::Lives, 2);
    let mut rules = Rules::default();
    play(
        &mut rules,
        &mut solo,
        &[hit(0, 1, 70), hit(2, 1, 30), kill(2, 1)],
    );
    assert_eq!(solo.players[0].damage, 70);
    assert_eq!(solo.players[0].assists, 0);
    assert_eq!(solo.players[2].score, 1);
}

#[test]
fn halftime_preserves_totals_but_starts_a_fresh_mvp_and_assist_race() {
    let mut frame = arena(Mode::Competitive, 2);
    let mut rules = Rules::default();
    frame.phase = Phase::Live;
    frame.tick = frame.phase_end;
    play(&mut rules, &mut frame, &[hit(1, 0, 60), hit(0, 1, 95)]);
    assert_eq!(frame.objectives.reason, Some(EndReason::Time));
    assert!(frame.players[1].round_mvp);
    assert_eq!(frame.players[1].damage, 60);
    assert_eq!(frame.players[0].damage, 95);
    frame.tick = frame.phase_end;
    rules.before(&mut frame, &[]);
    assert_eq!(frame.round, 2);
    assert!(frame.players.iter().all(|p| !p.round_mvp));
    assert_eq!(frame.players[1].mvps, 1);
    frame.phase = Phase::Live;
    play(&mut rules, &mut frame, &[hit(3, 0, 100), kill(3, 0)]);
    assert_eq!(frame.players[1].assists, 0);
    assert_eq!(frame.players[1].damage, 60);
    play(&mut rules, &mut frame, &[hit(5, 2, 53)]);
    assert_eq!(frame.players[5].damage, 0);
    rules.init(&mut frame);
    frame.phase = Phase::Live;
    play(&mut rules, &mut frame, &[hit(3, 2, 100), kill(3, 2)]);
    assert_eq!(frame.players[1].mvps, 0);
    assert_eq!(frame.players[1].damage, 0);
    assert_eq!(frame.players[3].kills, 1);
    assert_eq!(frame.players[5].assists, 0);
    assert_eq!(frame.players[5].damage, 0);
}

#[test]
fn recorded_team_match_rebuilds_every_settlement_and_mvp() {
    let mut game = Match::new(
        Settings {
            limit: 5,
            ..Settings::new(Mode::Tdm)
        },
        true,
    )
    .unwrap();
    while game.frame().phase != Phase::Finished {
        assert!(game.frame().tick < TEAM_TIME_LIMIT);
        game.step().unwrap();
    }
    let players = &game.frame().players;
    assert_eq!(players.iter().filter(|p| p.round_mvp).count(), 1);
    assert!(players.iter().any(|p| p.damage > 0));
    let encoded = game.finish().unwrap().unwrap().encode().unwrap();
    let tape = Tape::decode(&encoded).unwrap();
    assert_eq!(&tape.verify().unwrap(), game.frame());
}
