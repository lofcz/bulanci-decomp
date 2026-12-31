use super::*;
use crate::gpu::Renderer;
#[test]
#[ignore = "requires a wgpu adapter"]
fn final_frames_review_and_editor_return() -> Result<()> {
    let cast = Cast::load()?;
    let large = crate::font::load_bitmap_font_from_bytes(
        include_bytes!("../../../../../../../assets/fonts/bitmap/font_large.png"),
        include_bytes!("../../../../../../../assets/fonts/bitmap/font_large.json"),
    )?;
    let font = Font(&large);
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut capture = |canvas: &Canvas, label: &str| -> Result<_> {
        renderer.draw(canvas)?;
        let image = renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_HUD_CAPTURE_DIR") {
            std::fs::create_dir_all(&dir)?;
            image.save(std::path::PathBuf::from(dir).join(format!("{label}.png")))?;
        }
        Ok(image)
    };
    let gameplay = |play: &Play| {
        let mut canvas = Canvas::new();
        play.draw(&mut canvas, &font, &cast);
        canvas
    };
    let mut play = local(Source::Local(duel(true)?))?;
    let solo = capture(&gameplay(&play), "duel")?;
    assert!(!update(&mut play, &touch(140., 503., false))?);
    let scores = capture(&gameplay(&play), "duel_board")?;
    assert!(solo != scores);
    assert!(!update(&mut play, &mouse(696., 480.))?);
    assert!(!update(&mut play, &mouse(320., 505.))?);
    seek(&mut play)?;
    let clip = capture(&gameplay(&play), "review")?;
    assert!(solo != clip && scores != clip);
    assert!(!update(&mut play, &key(End))?);
    seek(&mut play)?;
    assert!(!update(&mut play, &touch(517., 494., false))?);
    assert!(play.feed.director.browsing());
    let browser = capture(&gameplay(&play), "events")?;
    assert!(browser != clip);
    assert!(!update(&mut play, &key(Escape))?);
    assert!(play.show_results());
    assert!(!update(&mut play, &touch(382., 494., false))?);
    seek(&mut play)?;
    assert!(!update(&mut play, &key(KeyB))?);
    assert!(play.feed.director.browsing());
    capture(&gameplay(&play), "restarted_events")?;
    assert!(play.close()?.is_some());

    let mut play = end_zone(false)?;
    let draw = capture(&gameplay(&play), "royale")?;
    assert!(!update(&mut play, &touch(140., 503., false))?);
    assert!(!update(&mut play, &key(End))?);
    let roster = capture(&gameplay(&play), "royale_board")?;
    assert!(draw != roster);
    assert!(!update(&mut play, &touch(523., 440., false))?);
    assert_eq!(play.results.inspect, Some(99));
    let player = capture(&gameplay(&play), "royale_player")?;
    assert!(player != draw);
    assert!(!update(&mut play, &touch(127., 362., false))?);
    assert_eq!(play.results.inspect, None);
    assert!(capture(&gameplay(&play), "royale_back")? == draw);
    for (name, mode, defuse, local) in [
        ("detonation", Mode::Competitive, false, None),
        ("defusal", Mode::Competitive, true, Some(0)),
        ("ctf", Mode::Ctf, false, Some(0)),
        ("tdm", Mode::Tdm, false, Some(0)),
    ] {
        let mut frame = objective(mode, defuse)?;
        let screen = |frame: &Frame, owner| {
            let mut canvas = Canvas::new();
            let mut deck = Deck {
                canvas: &mut canvas,
                font: &font,
            };
            Summary::default().draw(&mut deck, frame, owner, true, &cast);
            canvas
        };
        let img = capture(&screen(&frame, local), name)?;
        assert!(img != solo);
        if defuse {
            let player = &mut frame.players[1];
            player.visible = false;
            player.pos = Point::new(120, 156, 22);
            player.weapon = Weapon::Rocket;
            player.ammo = [37; Weapon::ALL.len()];
            player.cash = 9999;
            player.hp = 4;
            let hidden = capture(&screen(&frame, local), "hidden")?;
            assert!(img == hidden);
        }
    }

    let fall = falling_cover()?;
    let mut feed = Feed::new(SILENT, None, None)?;
    feed.from_game(SILENT, &fall, None);
    feed.focus(SILENT, Duration::ZERO);
    let mut canvas = Canvas::new();
    let (frame, camera, seat) = feed.view().unwrap();
    feed.scene(&mut canvas, &cast, frame, camera, seat);
    let mut deck = Deck {
        canvas: &mut canvas,
        font: &font,
    };
    let death = cues(&fall)
        .find(|cue| matches!(cue.event, Event::Kill { .. }))
        .unwrap();
    assert_eq!(
        deck.message(&death, &fall),
        "Feather was crushed by falling cover"
    );
    Summary::default().draw(&mut deck, &fall, None, false, &cast);
    let recap = capture(&canvas, "falling_cover")?;
    feed.director.key(KeyB, true);
    let mut browser = Canvas::new();
    feed.draw(&mut browser, &font, &cast);
    let table = capture(&browser, "falling_events")?;
    assert!(table != recap);

    #[cfg(not(target_os = "android"))]
    {
        use crate::competition::Competition;
        let store = crate::settings::MemoryStore::default();
        let mut options = crate::options::Options::default();
        options.editor = Some(std::path::PathBuf::new());
        let mut app = Competition::new(&options, SILENT, &store)?;
        let render = |app: &Competition| {
            let mut canvas = Canvas::new();
            app.editor
                .as_ref()
                .unwrap()
                .draw(&mut canvas, &font, &app.cast);
            canvas
        };
        let pristine = capture(&render(&app), "pristine")?;
        let mut release = mouse(361., 338.);
        release.left_pressed = false;
        release.left_down = false;
        release.left_released = true;
        for action in [key(Digit4), mouse(322., 302.), release, key(ArrowRight)] {
            assert!(!app.update(SILENT, &store, &action, Duration::from_millis(16))?);
        }
        let before = capture(&render(&app), "editing")?;
        assert!(pristine != before);
        app.current = Some(end_zone(true)?);
        let editor = capture(&gameplay(app.current.as_ref().unwrap()), "editor")?;
        assert!(editor != before);
        assert!(!app.update(SILENT, &store, &touch(539., 495., false), Duration::ZERO)?);
        assert!(app.current.is_none());
        assert!(app.last.is_none());
        let restored = capture(&render(&app), "returned")?;
        assert!(before == restored);
    }
    Ok(())
}
