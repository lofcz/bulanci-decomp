mod arena;

use super::*;
use crate::gfx::Rect;
use bulanci_core::arena::{
    combat::{visible, SNIPER_RANGE},
    map_id, Weapon,
};
use winit::event::TouchPhase::*;

const SILENT: Media<'static> = Media {
    assets: None,
    audio: None,
};

fn key(k: winit::keyboard::KeyCode) -> Input {
    let mut i = Input::default();
    i.pressed.push(k);
    i
}

fn mouse(x: f32, y: f32) -> Input {
    let mut i = Input::default();
    i.mouse = (x, y);
    i.inside = true;
    i.left_pressed = true;
    i.left_down = true;
    i.pressed_at = Some((x, y));
    i
}

fn touch(x: f32, y: f32, cancelled: bool) -> Input {
    let mut i = Input::default();
    i.set_touch_mode(TouchMode::Pointer);
    let at = (x * 2. + 224., y * 2.);
    let viewport = Rect::viewport(2048, 1200);
    i.touch(19, Started, at, viewport);
    i.touch(19, if cancelled { Cancelled } else { Ended }, at, viewport);
    i
}

fn update(play: &mut Play, i: &Input) -> Result<bool> {
    play.update(SILENT, i, Duration::from_millis(250), None)
}

fn seek(play: &mut Play) -> Result<()> {
    for _ in 0..1024 {
        if play.seek.is_none() {
            return Ok(());
        }
        assert!(!update(play, &Input::default())?);
    }
    anyhow::bail!("seek did not finish")
}

fn duel(record: bool) -> Result<Match> {
    let mut settings = Settings::new(Mode::Lives);
    settings.seats = 2;
    settings.limit = 1;
    settings.map = map_id("mill")?;
    for seed in 1..=128 {
        settings.seed = seed;
        let mut game = Match::new(settings, record)?;
        let frame = game.frame();
        let shooter = aim_at(&frame.players[0]);
        let target = aim_at(&frame.players[1]);
        if shooter.distance_squared(target) >= i64::from(SNIPER_RANGE).pow(2)
            || !visible(frame, shooter, target)
        {
            continue;
        }
        game.assign(Pilot::human(0, "Iris"))?;
        game.assign(Pilot::human(1, "Cobalt"))?;
        for _ in 0..LAST_PLAY + HZ {
            game.set(
                0,
                Command {
                    aim: target,
                    weapon: Some(Weapon::Sniper),
                    scoped: true,
                    ..Command::default()
                },
            )?;
            game.step()?;
        }
        game.set(
            0,
            Command {
                aim: target,
                scoped: true,
                fire: true,
                ..Command::default()
            },
        )?;
        let frame = game.step()?;
        if frame.phase == Phase::Finished {
            return Ok(game);
        }
    }
    anyhow::bail!("no opening sightline")
}

fn local(source: Source) -> Result<Play> {
    Play::new(source, "Iris".to_string(), SILENT, None, None)
}

#[test]
fn the_deciding_shot_survives_review_and_the_match_is_still_saved() -> Result<()> {
    let mut play = local(Source::Local(duel(true)?))?;
    let end = play.source.frame().unwrap().clone();
    assert!(play.show_results());
    assert_eq!(play.touch_mode(), TouchMode::Pointer);
    assert_eq!(end.objectives.winner, Some(0));
    assert!(end.players[0].round_mvp);
    assert!(matches!(
        draw::deciding_event(play.feed.result.as_ref().unwrap()),
        Some(Event::Kill {
            killer: 0,
            victim: 1,
            ..
        })
    ));
    assert!(!update(&mut play, &touch(140., 503., true))?);
    assert_eq!(play.results.page, None);
    assert!(!update(&mut play, &touch(140., 503., false))?);
    assert_eq!(play.results.page, Some(0));
    assert!(!update(&mut play, &key(Escape))?);
    assert_eq!(play.results.page, None);
    assert!(!update(&mut play, &mouse(320., 505.))?);
    seek(&mut play)?;
    assert_eq!(play.source.frame().unwrap().tick, end.tick - LAST_PLAY);
    assert!(matches!(play.source, Source::Replay(_)));
    assert!(!play.show_results());
    for _ in 0..38 {
        assert!(!update(&mut play, &Input::default())?);
    }
    assert_eq!(play.source.frame(), Some(&end));
    assert!(play.show_results());
    assert!(!update(&mut play, &key(KeyR))?);
    seek(&mut play)?;
    assert_eq!(play.source.frame().unwrap().tick, 0);
    let tape = play.close()?.unwrap();
    let mut replay = local(Source::replay(Tape::decode(&tape.encode()?)?)?)?;
    assert_eq!(tape.verify()?, end);
    assert!(!update(&mut replay, &key(End))?);
    seek(&mut replay)?;
    assert!(replay.show_results());
    assert!(update(&mut replay, &touch(661., 496., false))?);
    assert!(replay.close()?.is_none());
    Ok(())
}

#[test]
fn recorded_spectator_padding_cannot_erase_the_final_action() -> Result<()> {
    let mut game = duel(true)?;
    let decided = game.frame().clone();
    for _ in 0..7 {
        game.step()?;
    }
    assert!(game.frame().events.is_empty());
    let mut play = local(Source::replay(game.finish()?.unwrap())?)?;
    assert!(!update(&mut play, &key(End))?);
    seek(&mut play)?;
    assert_eq!(play.feed.result.as_deref(), Some(&decided));
    assert!(play.show_results());
    assert!(!update(&mut play, &key(KeyF))?);
    seek(&mut play)?;
    assert_eq!(play.source.frame().unwrap().tick, decided.tick - LAST_PLAY);
    assert!(play.close()?.is_none());
    Ok(())
}

#[test]
fn match_events_and_frame_controls_work_after_the_finish() -> Result<()> {
    let mut play = local(Source::Local(duel(true)?))?;
    let finish = play.source.frame().unwrap().tick;
    assert!(!update(&mut play, &touch(535., 504., false))?);
    seek(&mut play)?;
    assert!(play.feed.director.browsing());
    assert!(!play.show_results());
    assert!(!update(&mut play, &key(Escape))?);
    assert!(play.show_results());
    assert!(!update(&mut play, &key(Comma))?);
    seek(&mut play)?;
    assert_eq!(play.source.frame().unwrap().tick, finish - 1);
    assert!(!play.show_results());
    assert!(!update(&mut play, &key(Period))?);
    seek(&mut play)?;
    assert!(play.show_results());
    assert!(!update(&mut play, &key(KeyB))?);
    assert!(play.feed.director.browsing());
    assert_eq!(play.close()?.unwrap().ticks, finish);
    Ok(())
}

#[test]
fn returning_to_the_lobby_saves_the_complete_recording_once() -> Result<()> {
    use crate::competition::{Competition, SAVED_GAME};
    use crate::settings::{MemoryStore, SettingsStore};
    let store = MemoryStore::default();
    let mut arena = Competition::new(&crate::options::Options::default(), SILENT, &store)?;
    let game = duel(true)?;
    let end = game.frame().clone();
    arena.current = Some(local(Source::Local(game))?);
    for action in [touch(281., 493., false), key(Escape)] {
        assert!(!arena.update(SILENT, &store, &action, Duration::ZERO)?);
    }
    assert!(arena.current.is_none());
    assert_eq!(arena.last.as_ref().unwrap().verify()?, end);
    let bytes = store.get_bytes(SAVED_GAME).unwrap();
    assert_eq!(Tape::decode(&bytes)?.verify()?, end);
    arena.current = Some(local(Source::replay(Tape::decode(&bytes)?)?)?);
    assert!(!arena.update(SILENT, &store, &key(End), Duration::ZERO)?);
    seek(arena.current.as_mut().unwrap())?;
    assert!(!arena.update(SILENT, &store, &mouse(662., 502.), Duration::ZERO)?);
    assert!(arena.current.is_none());
    assert!(store.get_bytes(SAVED_GAME).as_deref() == Some(bytes.as_slice()));
    Ok(())
}

#[test]
fn unrecorded_matches_only_offer_standings_and_exit() -> Result<()> {
    let mut play = local(Source::Local(duel(false)?))?;
    assert!(!update(&mut play, &key(KeyR))?);
    assert!(!update(&mut play, &key(KeyF))?);
    assert!(play.show_results());
    assert!(!update(&mut play, &mouse(200., 502.))?);
    assert_eq!(play.results.page, Some(0));
    assert!(!update(&mut play, &mouse(712., 486.))?);
    assert_eq!(play.results.page, None);
    assert!(update(&mut play, &mouse(498., 502.))?);
    assert!(play.close()?.is_none());
    Ok(())
}

#[test]
fn the_host_player_and_delayed_spectator_each_finish_from_their_own_feed() -> Result<()> {
    let mut settings = Settings::new(Mode::BattleRoyale);
    settings.seats = 2;
    settings.limit = 1;
    let host = Host::bind("127.0.0.1:0".parse()?, settings, Some("Alpha"), true)?;
    let address = host.local_addr()?.to_string();
    let mut player = local(Source::Remote(Box::new(Connection::new(
        &address, "Beta", false, None,
    )?)))?;
    let mut observer = local(Source::Remote(Box::new(Connection::new(
        &address, "Camera", true, None,
    )?)))?;
    let mut host = local(Source::Host(Box::new(host)))?;
    let dt = Duration::from_secs_f64(1. / f64::from(HZ));
    for _ in 0..(2 * HZ + net::SPECTATOR_DELAY) {
        for side in [&mut host, &mut player, &mut observer] {
            assert!(!side.update(SILENT, &Input::default(), dt, None)?);
        }
        let tick = host.source.frame().unwrap().tick;
        if tick < HZ + net::SPECTATOR_DELAY {
            assert!(observer.feed.result.is_none());
            assert!(!observer.show_results());
        }
        if host.show_results() && player.show_results() && observer.show_results() {
            break;
        }
    }
    assert_eq!(player.feed.local, Some(1));
    assert_eq!(observer.feed.local, None);
    for side in [&host, &player, &observer] {
        assert!(side.show_results());
        let recap = side.feed.result.as_ref().unwrap();
        assert_eq!(recap.objectives.reason, Some(EndReason::Draw));
        assert_eq!(end_tick(recap), HZ);
    }
    for mut side in [player, observer] {
        assert!(!side.source.recorded());
        assert!(!update(&mut side, &key(KeyF))?);
        assert!(side.show_results());
        assert!(!update(&mut side, &touch(213., 499., false))?);
        assert_eq!(side.results.page, Some(0));
        assert!(!update(&mut side, &key(Escape))?);
        assert!(update(&mut side, &touch(523., 499., false))?);
        assert!(side.close()?.is_none());
    }
    assert!(host.source.recorded());
    assert!(!update(&mut host, &key(KeyF))?);
    seek(&mut host)?;
    assert_eq!(host.source.frame().unwrap().tick, 0);
    let tape = host.close()?.unwrap();
    assert!(tape.ticks >= HZ + net::SPECTATOR_DELAY);
    assert_eq!(tape.verify()?.objectives.reason, Some(EndReason::Draw));
    Ok(())
}
