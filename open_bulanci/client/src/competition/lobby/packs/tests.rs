use super::*;
use std::fs;

#[test]
fn navigation_and_open_in_one_frame_follow_input_order() {
    let mut browser = Browser::new(None);
    browser.files.truncate(1);
    browser.files.push(Entry {
        path: Some("latest.pack".into()),
        bytes: None,
    });
    browser.current = 1;
    browser.selected = 1;
    let mut input = Input::default();
    input.key(Home, true);
    input.key(Enter, true);
    input.key(ArrowDown, true);
    assert!(matches!(
        browser.update(&input).unwrap(),
        Outcome::Load(None)
    ));
    assert!(!browser.busy());
    assert_eq!(browser.selected, 0);
}

#[test]
fn keyboard_stays_in_the_pack_list_and_single_clicks_only_select_rows() {
    let mut browser = Browser::new(None);
    browser.files.extend((0..ROWS + 2).map(|id| Entry {
        path: Some(format!("level{id}.pack").into()),
        bytes: None,
    }));
    browser.selected = 0;
    let go = |browser: &mut Browser, key| {
        let mut input = Input::default();
        input.key(key, true);
        assert!(matches!(browser.update(&input).unwrap(), Outcome::Stay));
    };
    go(&mut browser, PageDown);
    assert_eq!(browser.selected, ROWS);
    let at = Button::Row(1).area();
    let mut input = Input::default();
    input.mouse = (at.cx() as f32, at.cy() as f32);
    input.button(true);
    input.button(false);
    assert!(matches!(browser.update(&input).unwrap(), Outcome::Stay));
    assert_eq!(browser.selected, ROWS + 1);
    assert!(browser.checking.is_none());
    go(&mut browser, End);
    assert_eq!(browser.selected, browser.files.len() - 1);
    go(&mut browser, Home);
    assert_eq!(browser.selected, 0);
}

#[test]
fn checking_a_broken_file_keeps_the_current_library_and_reports_the_error() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("browser-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let broken = dir.join("Unfinished.PACK");
    fs::write(&broken, b"unfinished test")?;
    fs::write(dir.join("ignore.json"), b"{}")?;
    fs::create_dir_all(dir.join("Folder.pack"))?;
    let id = content::id();
    let files = entries([dir.clone(), dir.join(".")], [location(&broken)]);
    assert_eq!(files.len(), 2);
    assert_eq!(files[1].path.as_deref(), Some(location(&broken).as_path()));
    let mut lobby = Lobby::default();
    lobby.show_packs(Some(broken.clone()));
    let browser = lobby.packs.as_mut().unwrap();
    assert_eq!(
        browser.files[browser.selected].path,
        Some(location(&broken))
    );
    assert!(matches!(browser.open()?, Outcome::Stay));
    let finished = browser
        .checking
        .take()
        .unwrap()
        .recv_timeout(std::time::Duration::from_secs(8))?;
    let (sender, receiver) = mpsc::channel();
    sender.send(finished)?;
    browser.checking = Some(receiver);
    assert!(lobby.pack_input(&Input::default()).is_none());
    assert!(lobby
        .packs
        .as_ref()
        .unwrap()
        .error
        .as_deref()
        .unwrap()
        .contains("BLKP"));
    assert!(lobby.switch.is_none());
    assert_eq!(content::id(), id);
    fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn relaunch_preserves_paths_mute_and_display_without_repeating_a_match() -> Result<()> {
    let source = Options::parse(
        [
            "--data",
            "Game data/bulanci.dat",
            "--maps",
            "Home levels",
            "--mute",
            "--windowed",
            "--no-main-menu-bg",
            "--rgb565",
            "--seed",
            "505",
            "--arena",
            "ctf",
            "--total",
            "22",
        ]
        .map(String::from),
    )?;
    let switch = Switch {
        name: "Bublina".to_owned(),
        bot_skill: 400,
        path: None,
    };
    let command = switch.command(&source)?;
    let next = Options::parse(command.get_args().map(|s| s.to_str().unwrap().to_string()))?;
    assert_eq!(next.data, source.data);
    assert_eq!(next.maps, source.maps);
    assert_eq!(next.name.as_deref(), Some("Bublina"));
    let mut lobby = Lobby::default();
    lobby.configure(&next)?;
    assert_eq!(lobby.name, "Bublina");
    assert_eq!(lobby.settings().bot_skill, 400);
    assert_eq!(next.seed, source.seed);
    assert_eq!(next.color_depth, source.color_depth);
    assert_eq!(next.fullscreen, source.fullscreen);
    assert!(next.muted && next.no_music);
    assert!(next.arenas && next.arena.is_none());
    let choose = Switch {
        path: Some("Custom maps/Lázně.pack".into()),
        ..switch
    };
    let command = choose.command(&next)?;
    let args: Vec<_> = command.get_args().collect();
    assert!(args
        .windows(2)
        .any(|s| s[0] == "--pack" && s[1] == "Custom maps/Lázně.pack"));
    Ok(())
}
