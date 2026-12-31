use super::*;
use bulanci_core::arena::Mode;
use winit::keyboard::KeyCode;

#[cfg(not(target_arch = "wasm32"))]
mod analog;
mod bindings;
#[cfg(not(target_arch = "wasm32"))]
mod height;

const SILENT: Media<'static> = Media {
    audio: None,
    assets: None,
};

fn session(host: Option<&str>) -> Result<Play> {
    let source = Source::play(Settings::new(Mode::Tdm), "Linen", false, host, None, None)?;
    Play::new(source, "Linen".to_string(), SILENT, None, None)
}

fn key(k: KeyCode) -> Input {
    let mut input = Input::default();
    input.pressed.push(k);
    input
}

fn tap(x: f32, y: f32) -> Input {
    let mut input = Input::default();
    input.left_pressed = true;
    input.pressed_at = Some((x, y));
    input.left_down = true;
    input
}

fn advance(play: &mut Play, input: &Input, ms: u64) -> Result<bool> {
    play.update(SILENT, input, Duration::from_millis(ms), None)
}

#[test]
fn scoped_shots_and_burst_recovery_replay_across_multi_tick_inputs() -> Result<()> {
    use bulanci_core::arena::{combat, Event, Weapon};
    let mut play = session(None)?;
    let mut burst = tap(521., 306.);
    burst.inside = true;
    burst.pressed.push(Digit3);
    advance(&mut play, &burst, 200)?;
    burst.pressed.clear();
    advance(&mut play, &burst, 200)?;
    let mut rifle = tap(521., 306.);
    rifle.inside = true;
    rifle.pressed.push(Digit7);
    rifle.right_pressed_at = rifle.pressed_at;
    advance(&mut play, &rifle, 200)?;
    let result = play.source.frame().unwrap().clone();
    assert!(play.feed.controls.scoped);
    let mut recording = IndexedPlayback::new(play.finish()?.unwrap())?;
    let mut shots = Vec::new();
    let mut scoped = false;
    while recording.frame().tick < recording.duration() {
        let frame = recording.advance()?;
        let actor = &frame.players[0];
        let cone = combat::accuracy(frame, actor);
        if actor.weapon == Weapon::Sniper {
            assert_eq!(cone, combat::Accuracy::default());
        }
        for event in &frame.events {
            if let Event::Shot {
                player: 0, weapon, ..
            } = *event
            {
                match weapon {
                    Weapon::MachineGun => shots.push(cone.recoil),
                    Weapon::Sniper => scoped = true,
                    _ => {}
                }
            }
        }
    }
    assert!(shots.len() >= 2 && shots[0] != shots[1]);
    assert!(scoped);
    assert_eq!(recording.frame(), &result);
    Ok(())
}

#[test]
fn offline_menu_freezes_ticks_and_consumes_resume_click() -> Result<()> {
    let mut play = session(None)?;
    advance(&mut play, &key(KeyD), 100)?;
    let frozen = play.source.frame().unwrap().clone();
    assert_eq!(frozen.tick, 6);
    assert!(!advance(&mut play, &key(Escape), 250)?);
    assert_eq!(play.touch_mode(), TouchMode::Pointer);
    assert!(play.menu.is_some());
    advance(&mut play, &key(Space), 500)?;
    let mut click = tap(366., 260.);
    assert!(!advance(&mut play, &click, 200)?);
    assert_eq!(play.source.frame().unwrap(), &frozen);
    assert!(play.menu.is_none());
    click.left_pressed = false;
    assert!(!advance(&mut play, &click, 10)?);
    assert_eq!(play.feed.controls.pending(), Command::default());
    advance(&mut play, &Input::default(), 90)?;
    assert_eq!(play.source.frame().unwrap().tick, 12);
    Ok(())
}

#[test]
fn switching_roles_from_the_menu_is_recorded_and_reproduces_the_match() -> Result<()> {
    let mut play = session(None)?;
    advance(&mut play, &key(KeyD), 100)?;
    assert!(!advance(&mut play, &tap(749., 33.), 50)?);
    assert!(!advance(&mut play, &key(ArrowDown), 50)?);
    assert!(!advance(&mut play, &key(Enter), 50)?);
    assert_eq!(play.feed.local, None);
    assert!(play.source.frame().unwrap().players[0].bot);
    advance(&mut play, &Input::default(), 100)?;
    assert!(!advance(&mut play, &key(F9), 100)?);
    assert_eq!(play.feed.local, Some(0));
    assert_eq!(play.source.frame().unwrap().players[0].name, "Linen");
    assert!(!advance(&mut play, &key(Escape), 20)?);
    assert!(advance(&mut play, &tap(400., 357.), 100)?);
    let tape = play.finish()?.unwrap();
    assert_eq!(tape.ticks, 18);
    assert_eq!(&tape.verify()?, play.source.frame().unwrap());
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn host_menu_keeps_advancing_and_confirms_dismissal() -> Result<()> {
    let mut play = session(Some("127.0.0.1:0"))?;
    advance(&mut play, &Input::default(), 100)?;
    assert!(!advance(&mut play, &key(Escape), 100)?);
    assert!(!advance(&mut play, &key(ArrowDown), 100)?);
    assert_eq!(play.source.frame().unwrap().tick, 18);
    assert!(advance(&mut play, &key(Enter), 100)?);
    Ok(())
}

#[test]
fn recording_frame_steps_and_seek_do_not_consume_time_while_stopped() -> Result<()> {
    let mut game = session(None)?;
    for _ in 0..48 {
        advance(&mut game, &Input::default(), 250)?;
    }
    let final_frame = game.source.frame().unwrap().clone();
    let source = Source::replay(game.finish()?.unwrap())?;
    let mut play = Play::new(source, String::new(), SILENT, None, None)?;
    advance(&mut play, &key(End), 100)?;
    while play.seek.is_some() {
        advance(&mut play, &Input::default(), 20)?;
    }
    assert_eq!(&final_frame, play.source.frame().unwrap());
    assert!(play.ended());
    advance(&mut play, &Input::default(), 250)?;
    advance(&mut play, &key(Comma), 100)?;
    while play.seek.is_some() {
        advance(&mut play, &Input::default(), 20)?;
    }
    advance(&mut play, &Input::default(), 250)?;
    assert_eq!(play.source.frame().unwrap().tick, final_frame.tick - 1);
    advance(&mut play, &key(Period), 100)?;
    assert_eq!(&final_frame, play.source.frame().unwrap());
    advance(&mut play, &key(Space), 100)?;
    advance(&mut play, &key(BracketRight), 100)?;
    assert_eq!(play.source.frame().unwrap().tick, 12);
    Ok(())
}

#[test]
fn dead_players_can_only_switch_between_living_allies() -> Result<()> {
    use bulanci_core::arena::Arena;
    let mut frame = Arena::new(Settings::new(Mode::Competitive))?.frame;
    frame.phase = Phase::Live;
    let mut feed = Feed::new(SILENT, None, None)?;
    let owner = 0;
    frame.players[owner].hp = 0;
    let mut allies = frame
        .players
        .iter()
        .filter(|actor| actor.alive() && actor.allied(&frame.players[owner]))
        .map(|p| p.id);
    let first = allies.next().unwrap();
    let next = allies.next().unwrap();
    let update = |feed: &mut Feed, frame: &mut Frame| {
        frame.tick += 1;
        feed.from_game(SILENT, frame, Some(0));
        feed.focus(SILENT, Duration::ZERO);
    };
    update(&mut feed, &mut frame);
    assert_eq!(feed.route, Perspective::Following(first));
    assert!(!feed.sample(&key(KeyE)));
    assert_eq!(feed.controls.pending(), Command::default());
    update(&mut feed, &mut frame);
    assert_eq!(feed.view().unwrap().2, Some(next));
    assert!(!feed.sample(&tap(250., 475.)));
    update(&mut feed, &mut frame);
    assert_eq!(feed.route, Perspective::Following(first));
    frame.players[first as usize].hp = 0;
    update(&mut feed, &mut frame);
    assert_eq!(feed.route, Perspective::Following(next));
    frame.players[owner].hp = 100;
    update(&mut feed, &mut frame);
    assert!(feed.alive);
    assert_eq!(feed.view().unwrap().2, Some(0));
    assert_eq!(feed.preferred, None);
    Ok(())
}

#[test]
fn the_elimination_camera_waits_three_seconds_and_discards_the_old_view() -> Result<()> {
    use bulanci_core::arena::Arena;
    let mut frame = Arena::new(Settings::new(Mode::BattleRoyale))?.frame;
    let mut feed = Feed::new(SILENT, None, None)?;
    let owner = 0;
    frame.phase = Phase::Live;
    frame.players[owner].hp = 0;
    frame.players[owner].lives = 0;
    frame.tick = 500;
    for _ in 0..net::SPECTATOR_DELAY {
        feed.from_game(SILENT, &frame, Some(0));
        assert_eq!(feed.route, Perspective::Playing(0));
        assert!(feed
            .screen
            .as_ref()
            .unwrap()
            .players
            .iter()
            .skip(1)
            .all(|p| !p.visible));
        frame.tick += 1;
    }
    feed.from_game(SILENT, &frame, Some(0));
    assert!(feed.observing());
    assert_eq!(feed.route, Perspective::Delayed);
    assert_eq!(feed.view().unwrap().0.tick, 500);
    assert!(feed.view().unwrap().0.players[1].visible);
    assert_eq!(feed.director.frame().unwrap().tick, 500);
    frame.round += 1;
    frame.players[owner].hp = 100;
    frame.tick += 1;
    feed.from_game(SILENT, &frame, Some(0));
    assert_eq!(feed.route, Perspective::Playing(0));
    assert_eq!(feed.director.frame().unwrap().tick, frame.tick);
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_dedicated_wait_screen_survives_the_session_timeout_then_joins_the_live_game() -> Result<()> {
    let settings = Settings::new(Mode::Tdm);
    let mut host = Host::bind("127.0.0.1:0".parse()?, settings, None, false)?;
    let server = host.local_addr()?.to_string();
    let source = Source::play(settings, "Linen", false, None, Some(&server), None)?;
    let mut play = Play::new(source, "Linen".into(), SILENT, None, None)?;
    let ticks = bulanci_core::transport::SESSION_TIMEOUT.as_millis() / 100;
    for _ in 0..ticks * 2 {
        host.poll()?;
        host.notify_waiting(2)?;
        assert!(!advance(&mut play, &Input::default(), 100)?);
    }
    let Source::Remote(connection) = &play.source else {
        unreachable!()
    };
    assert_eq!(connection.waiting, Some((1, 2)));
    assert!(connection.link.client.latest().is_none());
    assert_eq!(host.frame().tick, 0);
    let mut joining = Connection::new(&server, "Quilt", false, None)?;
    for tick in 1..=12 {
        host.poll()?;
        joining.poll(Duration::from_millis(tick * 20), |_, _, _, _| {})?;
        if host.active() == 2 {
            host.step(Command::default())?;
        }
        advance(&mut play, &Input::default(), 20)?;
    }
    let Source::Remote(connection) = &play.source else {
        unreachable!()
    };
    assert_eq!(connection.waiting, None);
    assert!(play.source.frame().unwrap().tick > 0);
    assert_eq!(play.feed.local, Some(0));
    Ok(())
}

#[test]
fn quiet_walk_survives_multiple_ticks_before_the_next_render_and_replays() -> Result<()> {
    use bulanci_core::arena::Event;
    let mut play = session(None)?;
    let position = |p: &Play| p.source.frame().unwrap().players[0].pos.x;
    let start = position(&play);
    let mut quiet = key(KeyD);
    quiet.pressed.push(ShiftLeft);
    advance(&mut play, &quiet, 200)?;
    assert_eq!(position(&play) - start, 24);
    let after = position(&play);
    advance(&mut play, &key(KeyD), 200)?;
    assert!(position(&play) - after > 24);
    let tape = play.finish()?.unwrap();
    let mut recording = IndexedPlayback::new(tape)?;
    let mut steps = Vec::new();
    while recording.frame().tick < recording.duration() {
        let f = recording.advance()?;
        if f.events
            .iter()
            .any(|e| matches!(e, Event::Step { player: 0, .. }))
        {
            steps.push(f.tick);
        }
    }
    assert!(steps.iter().all(|&tick| tick > 12));
    assert!(!steps.is_empty());
    assert_eq!(recording.frame(), play.source.frame().unwrap());
    Ok(())
}

#[test]
fn a_short_jump_tap_survives_until_the_first_simulation_tick_then_releases() -> Result<()> {
    let mut play = session(None)?;
    let pose = |p: &Play| p.source.frame().unwrap().players[0].pos;
    let start = pose(&play);
    advance(&mut play, &key(KeyV), 4)?;
    assert_eq!(pose(&play), start);
    advance(&mut play, &Input::default(), 160)?;
    assert!(pose(&play).z > start.z);
    assert!(!play.feed.controls.pending().jump);
    advance(&mut play, &Input::default(), 200)?;
    assert_eq!(pose(&play), start);
    let at_end = play.source.frame().unwrap().clone();
    assert_eq!(play.finish()?.unwrap().verify()?, at_end);
    Ok(())
}

#[test]
fn competitive_freeze_allows_aim_and_weapon_changes_without_firing_or_moving() -> Result<()> {
    use bulanci_core::arena::Weapon;
    let settings = Settings::new(Mode::Competitive);
    let source = Source::play(settings, "Linen", false, None, None, None)?;
    let mut play = Play::new(source, "Linen".to_string(), SILENT, None, None)?;
    let player = play.source.frame().unwrap().players[0].clone();
    let mut control = tap(370., 215.);
    control.inside = true;
    control.pressed.extend([Digit7, KeyD, Space, KeyV]);
    advance(&mut play, &control, 120)?;
    let frame = play.source.frame().unwrap();
    let equipped = &frame.players[0];
    assert_eq!(frame.phase, Phase::Warmup);
    assert_eq!(equipped.weapon, Weapon::Sniper);
    assert_eq!(equipped.pos, player.pos);
    assert_eq!(equipped.ammo, player.ammo);
    assert_ne!(equipped.aim, player.aim);
    assert_eq!(equipped.dash_ready, 0);
    for _ in 0..15 {
        advance(&mut play, &Input::default(), 200)?;
    }
    let frame = play.source.frame().unwrap();
    assert_eq!(frame.phase, Phase::Live);
    assert_eq!(frame.players[0].weapon, Weapon::Sniper);
    assert_eq!(frame.players[0].ammo, player.ammo);
    assert_eq!(
        play.finish()?.unwrap().verify()?.players[0].weapon,
        Weapon::Sniper
    );
    Ok(())
}
