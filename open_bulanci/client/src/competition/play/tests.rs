use super::*;
use bulanci_core::arena::Mode;
use winit::keyboard::KeyCode;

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
