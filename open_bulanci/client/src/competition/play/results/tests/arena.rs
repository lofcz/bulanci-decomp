mod render;

use super::*;
use bulanci_core::arena::{content, map::Map, rules, Arena};

fn end_zone(editor: bool) -> Result<Play> {
    let mut settings = Settings::new(Mode::BattleRoyale);
    settings.seats = if editor { 2 } else { 100 };
    settings.limit = 1;
    let mut game = if editor {
        let source = Map::source(map_id("mill")?);
        Match::playtest(settings, content::playtest(&source)?)?
    } else {
        Match::new(settings, true)?
    };
    for id in 0..settings.seats {
        game.assign(Pilot::human(id, &Pilot::bot(id).name))?;
    }
    for _ in 0..HZ {
        game.step()?;
    }
    assert_eq!(game.frame().objectives.reason, Some(EndReason::Draw));
    if editor {
        let mut play = local(Source::Local(game))?;
        for _ in 0..32 {
            if play.show_results() {
                break;
            }
            assert!(!update(&mut play, &Input::default())?);
        }
        assert!(play.show_results());
        Ok(play)
    } else {
        let mut play = local(Source::replay(game.finish()?.unwrap())?)?;
        assert!(!update(&mut play, &key(End))?);
        seek(&mut play)?;
        assert!(play.show_results());
        Ok(play)
    }
}

#[test]
fn editor_playtest_has_no_recording_and_can_leave_by_touch() -> Result<()> {
    let mut play = end_zone(true)?;
    assert!(play.feed.result.as_ref().unwrap().playtest.is_some());
    assert!(!update(&mut play, &key(KeyF))?);
    assert!(update(&mut play, &touch(508., 501., false))?);
    assert!(play.close()?.is_none());
    Ok(())
}

#[test]
fn a_hundred_player_draw_supports_touch_and_keyboard_standings() -> Result<()> {
    let mut play = end_zone(false)?;
    assert_eq!(scores::pages(play.feed.result.as_ref().unwrap()), 5);
    for action in [key(Tab), key(End), touch(479., 438., false)] {
        assert!(!update(&mut play, &action)?);
    }
    assert_eq!(play.results.inspect, Some(99));
    assert_eq!(play.results.page, None);
    assert!(!update(&mut play, &key(Enter))?);
    assert_eq!(play.results.inspect, None);
    for (input, page) in [
        (key(Tab), Some(0)),
        (touch(552., 480., false), Some(1)),
        (key(End), Some(4)),
        (mouse(81., 490.), Some(3)),
        (key(Home), Some(0)),
        (touch(680., 490., false), None),
    ] {
        assert!(!update(&mut play, &input)?);
        assert_eq!(play.results.page, page);
    }
    Ok(())
}

fn falling_cover() -> Result<Frame> {
    let mut source = Map::source(map_id("mill")?);
    source["parts"].as_array_mut().unwrap().extend([
        serde_json::json!({"min":[266,768,0],"max":[282,800,86],"material":"Glass","tag":"support"}),
        serde_json::json!({"min":[264,752,86],"max":[296,862,102],"material":"Steel","tag":"overhang"}),
    ]);
    let mut settings = Settings::new(Mode::Lives);
    settings.seats = 2;
    settings.limit = 1;
    settings.map = map_id("mill")?;
    let mut game = Arena::new(settings)?;
    game.frame.playtest = Some(content::playtest(&source)?);
    game.frame.players[0].pos = Point::new(240, 784, 0);
    game.frame.players[1].pos = Point::new(280, 836, 0);
    game.frame.players[0].weapon = Weapon::Sniper;
    let mut shot = Command {
        fire: true,
        scoped: true,
        aim: Point::new(274, 784, 23),
        ..Command::default()
    };
    for _ in 0..2 * HZ {
        game.step(&[shot, Command::default()]);
        shot.fire = false;
        if game.frame.phase == Phase::Finished {
            break;
        }
    }
    assert_eq!(game.frame.objectives.winner, Some(0));
    assert_eq!(game.frame.players[0].kills, 0);
    Ok(game.frame)
}

#[test]
fn falling_cover_gets_its_own_cause_of_death() -> Result<()> {
    let frame = falling_cover()?;
    let cue = cues(&frame)
        .find(|cue| matches!(cue.event, Event::Kill { .. }))
        .unwrap();
    assert_eq!(cue.subject, bulanci_core::arena::destruction::COLLAPSE);
    assert_eq!(draw::deciding_event(&frame), Some(cue.event));
    Ok(())
}

fn objective(mode: Mode, defuse: bool) -> Result<Frame> {
    let mut settings = Settings::new(mode);
    settings.limit = 1;
    settings.seats = 10;
    settings.map = map_id("mill")?;
    let mut game = Arena::new(settings)?;
    let mut commands = [Command::default(); 10];
    let f = &mut game.frame;
    match mode {
        Mode::Competitive => {
            f.phase = Phase::Live;
            f.phase_end = 115 * HZ;
            f.players[0].pos = f.map().sites[0];
            commands[0].interact = true;
            for _ in 0..rules::PLANT_TICKS {
                game.step(&commands);
            }
            let f = &mut game.frame;
            assert!(f.objectives.bomb.planted());
            if defuse {
                f.players[0].pos = f.players[2].pos;
                f.players[1].pos = f.objectives.bomb.pos;
                commands[0].interact = false;
                commands[1].interact = true;
                for _ in 0..rules::DEFUSE_TICKS {
                    game.step(&commands);
                    if game.frame.phase == Phase::Finished {
                        break;
                    }
                }
            } else {
                f.tick = f.objectives.bomb.explodes_at - 1;
                game.step(&commands);
            }
        }
        Mode::Ctf => {
            f.objectives.flags[1].carrier = Some(0);
            f.players[0].pos = f.objectives.flags[0].pos;
            game.step(&commands);
        }
        Mode::Tdm => {
            f.players[0].pos = Point::new(240, 784, 0);
            f.players[1].pos = Point::new(312, 784, 0);
            f.players[0].weapon = Weapon::Sniper;
            commands[0] = Command {
                aim: aim_at(&f.players[1]),
                fire: true,
                scoped: true,
                ..Command::default()
            };
            game.step(&commands);
        }
        _ => unreachable!(),
    }
    assert_eq!(
        game.frame.phase,
        Phase::Finished,
        "{mode:?} {:?}",
        game.frame.events
    );
    Ok(game.frame)
}

#[test]
fn team_wins_identify_the_deciding_event_without_inventing_filtered_events() -> Result<()> {
    for (mode, reason) in [
        (Mode::Competitive, EndReason::Detonated),
        (Mode::Competitive, EndReason::Defused),
        (Mode::Tdm, EndReason::Kills),
        (Mode::Ctf, EndReason::Captures),
    ] {
        let mut frame = objective(mode, reason == EndReason::Defused)?;
        assert_eq!(frame.objectives.reason, Some(reason));
        assert!(draw::deciding_event(&frame).is_some());
        frame.events.clear();
        assert!(draw::deciding_event(&frame).is_none());
    }
    Ok(())
}
