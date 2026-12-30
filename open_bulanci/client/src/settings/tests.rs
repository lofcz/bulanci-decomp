use super::*;
use crate::{config_blob, gameplay::LAST_REPLAY, menus::Mode};
use base64::{engine::general_purpose::STANDARD, Engine};
use bulanci_core::WeaponMode;
use std::fs;
use std::process::Command;
use winit::keyboard::KeyCode;

struct Sandbox(PathBuf);

impl Sandbox {
    fn open() -> Self {
        let path = std::env::temp_dir().join(format!("open-bulanci-tests-{}", fastrand::u64(..)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn session(&self) -> Preferences<file::FileStore> {
        Preferences::new(file::FileStore(self.0.join(PORTABLE_FILENAME)))
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn keeping_the_last_match_does_not_replace_earlier_replay_parts() -> Result<()> {
    let dir = Sandbox::open();
    let store = dir.session();
    file::save_replay_part(&dir.0, 1, b"opening")?;
    file::save_replay_part(&dir.0, 2, b"middle")?;
    store.set_bytes(LAST_REPLAY, b"end");
    assert_eq!(fs::read(dir.0.join("last-match-part-1.obr"))?, b"opening");
    assert_eq!(fs::read(dir.0.join("last-match-part-2.obr"))?, b"middle");
    assert_eq!(store.get_bytes(LAST_REPLAY).unwrap(), b"end");
    Ok(())
}

#[test]
fn retail_first_run_config_restores_the_original_names_and_keys() -> Result<()> {
    let dir = Sandbox::open();
    let store = dir.session();
    let config = STANDARD.decode(concat!(
        "R1pJUI4AAAAAAAAAeNrbwnL67IkLlnryikIKcgIqauKqRobevh4+Qf4MDKwMDAxODKUMOQxvGbIZGBhR",
        "+UzMIH4oQxUueSZUeRZmNiDflyERoYOJiYGRUQ4ougWIQTQyUAFiAxcXJzMjZ0NdI1cjV10TY4NkXUdL",
        "QxNdc2NHFyMzM0tzSzNHkFoA8/sgcsYAAAAAAAAADgAAAHja42GAgD4oDQAFQACb"
    ))?;
    store.set_bytes(KEY_CONFIG, &config);
    store.set_u32(KEY_WINDOWED, 0);
    let mut settings = load(&store);
    assert!(settings.fullscreen);
    settings.fullscreen = false;
    assert_eq!(
        serde_json::to_value(&settings)?,
        serde_json::to_value(Settings::default())?
    );
    settings.profiles[0].name = "Kůň 😀".into();
    save(&store, &settings);
    assert_eq!(load(&dir.session()).profiles[0].name, "Kůň 😀");
    assert_eq!(store.get_u32(KEY_WINDOWED), Some(1));
    assert_eq!(store.get_bytes(KEY_CONFIG), Some(config));
    Ok(())
}

#[test]
fn unsupported_binding_keeps_other_players_and_settings_across_restarts() -> Result<()> {
    use crate::menus::MenuAction;
    use crate::options::Options;

    let dir = Sandbox::open();
    let store = dir.session();
    let mut saved = Settings::default();
    saved.music = 37;
    saved.effects = 63;
    saved.history_page = 2;
    saved.profiles[0].keys[4] = KeyCode::KeyX;
    saved.profiles[1].name = "Čáp 🦜".into();
    saved.profiles[2].keys[4] = KeyCode::KeyA;
    saved.profiles[2].color = 7;
    saved.profiles[5].name = "Strašák".into();
    saved.records.insert(
        "arena".into(),
        vec![ScoreRow::record("Čáp 🦜".into(), 17, 8)],
    );
    let mut document = serde_json::to_value(&saved)?;
    document["profiles"][1]["keys"][4] = "UnknownFireKey".into();
    store.set_bytes(PLAYER_SETTINGS, &serde_json::to_vec(&document)?);

    let mut loaded = load(&store);
    assert_eq!(
        (loaded.music, loaded.effects, loaded.history_page),
        (37, 63, 2)
    );
    assert_eq!(loaded.records["arena"][0].name, "Čáp 🦜");
    assert_eq!(loaded.players(1)[0].keys[4], KeyCode::KeyX);
    assert_eq!(loaded.players(3)[2].name, "Strašák");
    let options = Options::parse(["--players".into(), "2".into()])?;
    let levels = LevelRuntime::catalog(0)?;
    let Some(MenuAction::StartLocal(setup)) = options.launch(&loaded, &levels, None)? else {
        panic!()
    };
    assert_eq!(setup.players[0].name, "Čáp 🦜");
    assert_eq!(setup.players[0].keys[4], KeyCode::Numpad0);
    assert_eq!(setup.players[1].keys[4], KeyCode::KeyA);
    assert_eq!(setup.players[1].color, 7);
    loaded.fullscreen = !loaded.fullscreen;
    save(&store, &loaded);
    let stored: Value = serde_json::from_slice(&store.get_bytes(PLAYER_SETTINGS).unwrap())?;
    assert_eq!(stored["profiles"][1]["keys"][4], "UnknownFireKey");
    loaded.profiles[1].keys[4] = KeyCode::KeyZ;
    save(&store, &loaded);
    let reopened = load(&dir.session());
    assert_eq!(reopened.players(2)[0].keys[4], KeyCode::KeyZ);
    assert_eq!(reopened.players(2)[1].keys[4], KeyCode::KeyA);
    assert_eq!(reopened.records["arena"][0].kills, 17);
    Ok(())
}

#[test]
fn partial_profiles_keep_valid_values_and_restore_only_missing_fields() -> Result<()> {
    let dir = Sandbox::open();
    let store = dir.session();
    let document = serde_json::json!({
        "profiles": [
            {"name": "Žížala", "color": 6, "keys": ["KeyX"]},
            {"name": "  ", "color": 99, "keys": []},
            {"name": "A\nB", "color": 5}
        ],
        "music": 24
    });
    store.set_bytes(PLAYER_SETTINGS, &serde_json::to_vec(&document)?);
    let settings = load(&store);
    let defaults = Settings::default();
    assert_eq!((settings.music, settings.effects), (24, 76));
    assert_eq!(settings.profiles[0].name, "Žížala");
    assert_eq!(settings.profiles[0].color, 6);
    assert_eq!(settings.profiles[0].keys[0], KeyCode::KeyX);
    assert_eq!(
        settings.profiles[0].keys[1..],
        defaults.profiles[0].keys[1..]
    );
    assert_eq!(settings.profiles[1].name, "Bulík");
    assert_eq!(settings.profiles[1].color, defaults.profiles[1].color);
    assert_eq!(settings.profiles[2].name, "Uzlík");
    assert_eq!(settings.profiles[2].color, 5);
    assert_eq!(settings.profiles[5].keys, defaults.profiles[5].keys);
    Ok(())
}

#[test]
fn replacing_an_eap_preserves_its_selection_and_records_by_guid() -> Result<()> {
    use crate::menus::{MenuAction, Menus};
    use crate::options::Options;
    let dir = Sandbox::open();
    let store = dir.session();
    let mut settings = Settings::default();
    let edition = |key, guid: &str, version| LevelDescriptor {
        key,
        guid: guid.into(),
        title: "Aréna".into(),
        version,
    };
    settings.select_level(&edition(0x80000010, "level-a", 1));
    settings.records.insert(
        settings.level.to_string(),
        vec![ScoreRow::record("Karel".into(), 21, 3)],
    );
    save(&store, &settings);
    let mut levels = LevelRuntime::catalog(1)?;
    let stock = levels.iter().min_by_key(|l| l.version).unwrap().key;
    levels.push(edition(0x80000011, "level-b", 1));
    let options = Options::parse(["--players".into(), "1".into()])?;
    let launch = |levels: &[LevelDescriptor]| -> Result<u32> {
        let current = load_with_levels(&dir.session(), levels);
        let Some(MenuAction::StartLocal(setup)) = options.launch(&current, levels, None)? else {
            unreachable!()
        };
        Ok(setup.level)
    };
    assert_eq!(launch(&levels)?, stock);
    levels.push(edition(0x80000013, "level-a", 3));
    levels.push(edition(0x80000012, "level-a", 2));
    assert_eq!(launch(&levels)?, 0x80000013);
    let updated = Menus::new(load_with_levels(&dir.session(), &levels), levels.clone());
    assert_eq!(updated.settings.level, 0x80000013);
    assert_eq!(updated.settings.records["level-a"][0].name, "Karel");
    assert!(!updated.settings.records.contains_key("level-b"));
    levels.push(edition(settings.level, "level-a", 1));
    assert_eq!(launch(&levels)?, 0x80000013);
    levels.reverse();
    assert_eq!(launch(&levels)?, 0x80000013);
    Ok(())
}

#[test]
fn merging_numeric_and_guid_tables_keeps_one_starter_set_and_repeated_runs() -> Result<()> {
    let dir = Sandbox::open();
    let store = dir.session();
    let levels = LevelRuntime::catalog(1)?;
    let mut menu = crate::menus::Menus::new(Settings::default(), levels.clone());
    let level = menu.settings.installed_level(&levels).unwrap();
    let run = ScoreRow::record("Emil".into(), 18, 10);
    menu.score(vec![run.clone()]);
    let earlier = menu.settings.records.remove(&level.guid).unwrap();
    menu.score(vec![run]);
    menu.settings.records.insert(level.key.to_string(), earlier);
    save(&store, &menu.settings);
    let restored = load_with_levels(&store, &levels);
    save(&store, &restored);
    for settings in [restored, load_with_levels(&dir.session(), &levels)] {
        assert_eq!(settings.records.len(), 1);
        assert_eq!(
            settings.records[&level.guid]
                .iter()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            ["Žezlík", "Kapslík", "Čmelík", "Emil", "Emil", "Uhlík"]
        );
    }
    Ok(())
}

#[test]
fn narrow_legacy_bindings_and_wide_score_names_use_their_own_encoding() -> Result<()> {
    let dir = Sandbox::open();
    let store = dir.session();
    let guid = "0106164F-4EAA-4B6E-B9E3-07C9211D4A21";
    let level = LevelDescriptor {
        key: 7654321,
        guid: guid.into(),
        title: "Zkouška".into(),
        version: 1000,
    };
    let mut data = vec![180, 1, 0x1e, 0x20, 0x11, 0x1f, 0x9d, 0x9c];
    for i in 0..6 {
        data.extend([i, 0, 6, 0, 0, 0]);
        data.extend(b"P\xf8\xedli\x9a");
    }
    data.extend([1, 0, 1, 1, 2, 0]);
    for value in [19i32, 150, 32, -14, 0x13579bdf] {
        data.extend(value.to_le_bytes());
    }
    let history_offset = data.len();
    data.extend(2i32.to_le_bytes());
    data.extend(36u32.to_le_bytes());
    data.extend(guid.as_bytes());
    let wide = |bytes: &mut Vec<u8>, s: &str| {
        bytes.extend((s.encode_utf16().count() as u32).to_le_bytes());
        bytes.extend(s.encode_utf16().flat_map(u16::to_le_bytes));
    };
    data.extend([1u32, 2067].into_iter().flat_map(u32::to_le_bytes));
    wide(&mut data, guid);
    data.extend([1u32, 2066].into_iter().flat_map(u32::to_le_bytes));
    wide(&mut data, "Žluťoučký 🦜");
    data.extend([9u32, 2].into_iter().flat_map(u32::to_le_bytes));
    config_blob::save(&store, &data);
    let settings = load_with_levels(&store, std::slice::from_ref(&level));
    assert_eq!(settings.level, 7654321);
    assert!(settings.lobby.join && !settings.lobby.internet);
    assert_eq!((settings.lobby.total, settings.lobby.local), (1, 2));
    assert_eq!(settings.level_guid, guid);
    assert_eq!(settings.mode, Mode::Lives);
    assert_eq!(settings.weapon_mode, WeaponMode::BasicWeapons);
    assert_eq!(settings.limits, [19, 150, 32]);
    assert_eq!(
        (settings.music, settings.effects, settings.history_page),
        (64, 36, 2)
    );
    assert_eq!(&settings.profiles[5].name, "Příliš");
    assert_eq!(settings.profiles[5].color, 5);
    assert_eq!(settings.profiles[5].keys[4], KeyCode::ControlRight);
    assert_eq!(settings.profiles[5].keys[5], KeyCode::NumpadEnter);
    let mut remapped = data.clone();
    remapped[2..8].copy_from_slice(&[0x39, 0xcd, 0xc8, 0xd0, 0x94, 0x2e]);
    let imported = legacy::read(&remapped, &[])?;
    assert_eq!(imported.players(1)[0].keys[0], KeyCode::Space);
    assert_eq!(imported.players(1)[0].keys[4], KeyCode::ArrowLeft);
    let best = &settings.records[guid][0];
    assert_eq!(
        (best.name.as_str(), best.kills, best.deaths, best.score),
        ("Žluťoučký 🦜", 9, 2, 7)
    );
    assert!(legacy::read(&data[..data.len() - 1], &[]).is_err());
    data[history_offset..history_offset + 4].copy_from_slice(&(-1i32).to_le_bytes());
    let mut menu = crate::menus::Menus::new(legacy::read(&data, &[])?, vec![level.clone()]);
    assert!(menu.open("history"));
    assert_eq!(menu.settings.history_page, 0);
    save(&store, &settings);
    let replacement = LevelDescriptor {
        key: 7654322,
        version: 1001,
        ..level
    };
    let levels = [replacement];
    let reopened = load_with_levels(&dir.session(), &levels);
    assert_eq!(reopened.installed_level(&levels).unwrap().key, 7654322);
    assert_eq!(reopened.profiles[5].name, "Příliš");
    assert_eq!(reopened.records[guid][0].name, "Žluťoučký 🦜");
    store.set_bytes(PLAYER_SETTINGS, br#"{"music":34}"#);
    let mut upgraded = load_with_levels(&store, &[]);
    assert_eq!((upgraded.music, upgraded.effects), (34, 66));
    assert_eq!(upgraded.lobby, settings.lobby);
    assert_eq!(upgraded.profiles[5].keys, settings.profiles[5].keys);
    assert_eq!(upgraded.profiles[5].name, "Příliš");
    assert_eq!(upgraded.history_page, 2);
    assert_eq!(upgraded.limits, [19, 150, 32]);
    assert_eq!(upgraded.records[guid][0].name, "Žluťoučký 🦜");
    assert_eq!(upgraded.weapon_mode, WeaponMode::BasicWeapons);
    save(&store, &upgraded);
    let saved: Settings = serde_json::from_slice(&store.get_bytes(PLAYER_SETTINGS).unwrap())?;
    assert_eq!(saved.weapon_mode, WeaponMode::BasicWeapons);
    upgraded.weapon_mode = WeaponMode::AllWeapons;
    save(&store, &upgraded);
    assert_eq!(load(&dir.session()).weapon_mode, WeaponMode::AllWeapons);
    Ok(())
}

#[test]
fn restored_setup_bounds_and_one_sided_volume_survive_a_second_save() -> Result<()> {
    let dir = Sandbox::open();
    let store = dir.session();
    store.set_bytes(
        PLAYER_SETTINGS,
        br#"{"effects":83,"lobby":{"total":2,"local":3}}"#,
    );
    let mut settings = load(&store);
    assert_eq!((settings.music, settings.effects), (17, 83));
    assert_eq!((settings.lobby.total, settings.lobby.local), (2, 2));
    assert!(settings.remember_lobby("setup/join/2/3/internet"));
    save(&store, &settings);
    let reopened = load(&dir.session());
    assert_eq!(reopened.lobby, settings.lobby);
    assert!(reopened.lobby.join && reopened.lobby.internet);
    assert_eq!((reopened.lobby.total, reopened.lobby.local), (2, 3));
    assert_eq!((reopened.music, reopened.effects), (17, 83));
    Ok(())
}

#[test]
fn simultaneous_clients_retain_independent_changes_and_the_latest_replay() -> Result<()> {
    let dir = Sandbox::open();
    let one = dir.session();
    let two = dir.session();
    let mut first = load_with_levels(&one, &[]);
    let mut second = load_with_levels(&two, &[]);
    first.effects = 11;
    first.weapon_mode = WeaponMode::BasicWeapons;
    first.fullscreen = true;
    first.profiles[0].name = "Černý".into();
    first.records.insert(
        "arena".into(),
        vec![ScoreRow::record("Černý".into(), 17, 8)],
    );
    save(&one, &first);
    one.set_bytes(LAST_REPLAY, b"old");
    second.music = 19;
    second.profiles[0].keys[5] = KeyCode::Tab;
    second.records.insert(
        "arena".into(),
        vec![ScoreRow::record("Modrý".into(), 21, 9)],
    );
    two.set_bytes(LAST_REPLAY, b"new");
    save(&two, &second);
    first.history_page = 2;
    save(&one, &first);
    let latest = load_with_levels(&dir.session(), &[]);
    assert_eq!(
        (latest.music, latest.effects, latest.history_page),
        (19, 11, 2)
    );
    assert!(latest.fullscreen);
    assert_eq!(latest.weapon_mode, WeaponMode::BasicWeapons);
    assert_eq!(one.get_u32(KEY_WINDOWED), Some(0));
    assert_eq!(latest.profiles[0].name, "Černý");
    assert_eq!(latest.profiles[0].keys[5], KeyCode::Tab);
    assert_eq!(
        latest.records["arena"]
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>(),
        ["Modrý", "Černý"]
    );
    assert_eq!(one.get_bytes(LAST_REPLAY).unwrap(), b"new");
    Ok(())
}

#[test]
fn last_match_reopens_as_a_replay_without_rewriting_preferences() -> Result<()> {
    use bulanci_core::lockstep::{Authority, Command, MatchConfig, RosterEntry};
    use bulanci_core::replay::Replay;
    let dir = Sandbox::open();
    let root = dir.0.join("Černý kůň 🦜");
    let config_file = root.join(PORTABLE_FILENAME);
    let session = || Preferences::new(file::FileStore(config_file.clone()));
    let mut settings = Settings::default();
    settings.profiles[0].name = "Žofie 🦜".into();
    let game = session();
    save(&game, &settings);
    let document = fs::read(&config_file)?;
    let config = MatchConfig::default();
    let roster = vec![
        RosterEntry {
            id: 0,
            name: settings.profiles[0].name.clone(),
            team: 0,
        },
        RosterEntry {
            id: 1,
            name: "Modrý".into(),
            team: 2,
        },
    ];
    let simulation = config.simulation()?;
    let mut host = Authority::new(config, simulation, roster)?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for _ in 0..10 {
        replay.record(host.advance()?)?;
    }
    game.set_bytes(LAST_REPLAY, &replay.encode()?);
    assert_eq!(fs::read(&config_file)?, document);
    let path = root.join(file::MATCH_FILENAME);
    assert_eq!(Replay::load(&path)?.verify()?, host.snapshot());
    let reopened = session();
    let mut edited = load_with_levels(&reopened, &[]);
    assert_eq!(edited.profiles[0].name, "Žofie 🦜");
    edited.profiles[0].name = "Čáp".into();
    save(&reopened, &edited);
    assert_eq!(
        Replay::decode(&session().get_bytes(LAST_REPLAY).unwrap())?,
        replay
    );
    Ok(())
}

#[test]
fn arena_and_classic_recordings_restore_independently() -> Result<()> {
    use crate::competition::SAVED_GAME;
    use bulanci_core::arena::{tape::Tape, Match, Mode, Settings};
    let dir = Sandbox::open();
    let storage = dir.session();
    let mut game = Match::new(Settings::new(Mode::Ctf), true)?;
    for _ in 0..21 {
        game.step()?;
    }
    let bytes = game.finish()?.unwrap().encode()?;
    storage.set_bytes(LAST_REPLAY, b"last classic match");
    storage.set_bytes(SAVED_GAME, &bytes);
    storage.set_u32(KEY_WINDOWED, 1);
    let reopened = dir.session();
    assert_eq!(
        reopened.get_bytes(LAST_REPLAY).unwrap(),
        b"last classic match"
    );
    let saved = reopened.get_bytes(SAVED_GAME).unwrap();
    assert_eq!(Tape::decode(&saved)?.verify()?, *game.frame());
    assert_eq!(fs::read(dir.0.join("last-arena.obr"))?, saved);
    assert!(fs::metadata(dir.0.join(PORTABLE_FILENAME))?.len() < 1024);
    Ok(())
}

#[test]
fn long_last_match_and_legacy_config_have_independent_limits() -> Result<()> {
    let dir = Sandbox::open();
    let store = dir.session();
    config_blob::save(&store, b"preserve");
    let mut bytes = vec![0; config_blob::MAX_CONFIG + 1];
    bytes[0] = 1;
    bytes[config_blob::MAX_CONFIG] = 2;
    config_blob::save(&store, &bytes);
    assert_eq!(config_blob::load(&store).unwrap(), b"preserve");
    store.set_bytes(LAST_REPLAY, &bytes);
    let reopened = dir.session();
    assert!(reopened.get_bytes(LAST_REPLAY).as_deref() == Some(bytes.as_slice()));
    reopened.set_u32(KEY_WINDOWED, 1);
    assert!(fs::metadata(dir.0.join(PORTABLE_FILENAME))?.len() < 1024);
    reopened.set_bytes(LAST_REPLAY, b"short");
    reopened.set_bytes(LAST_REPLAY, &[]);
    assert_eq!(store.get_bytes(LAST_REPLAY).unwrap(), b"short");
    let path = dir.0.join(file::MATCH_FILENAME);
    fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .set_len(file::MAX_MATCH_BYTES as u64 + 1)?;
    assert!(store.get_bytes(LAST_REPLAY).is_none());
    assert_eq!(store.get_u32(KEY_WINDOWED), Some(1));
    Ok(())
}

#[test]
fn inline_last_match_is_migrated_only_after_a_successful_file_write() -> Result<()> {
    let dir = Sandbox::open();
    let config = dir.0.join(PORTABLE_FILENAME);
    let path = dir.0.join(file::MATCH_FILENAME);
    let old = serde_json::json!({
        "binary_b64": {"LastMatch": STANDARD.encode(b"old"), "Other": STANDARD.encode(b"unrelated")}
    });
    fs::write(&config, serde_json::to_vec(&old)?)?;
    let store = dir.session();
    assert_eq!(store.get_bytes(LAST_REPLAY).unwrap(), b"old");
    fs::create_dir(&path)?;
    store.set_u32(KEY_WINDOWED, 1);
    assert_eq!(dir.session().get_bytes(LAST_REPLAY).unwrap(), b"old");
    fs::remove_dir(&path)?;
    store.set_u32(KEY_WINDOWED, 0);
    assert_eq!(fs::read(&path)?, b"old");
    let doc: Value = serde_json::from_slice(&fs::read(&config)?)?;
    assert!(doc["binary_b64"].get(LAST_REPLAY).is_none());
    fs::write(&config, serde_json::to_vec(&old)?)?;
    store.set_bytes(LAST_REPLAY, b"new");
    save(&store, &Settings::default());
    assert_eq!(dir.session().get_bytes(LAST_REPLAY).unwrap(), b"new");
    assert_eq!(dir.session().get_bytes("Other").unwrap(), b"unrelated");
    Ok(())
}

#[test]
fn falling_back_from_registry_merges_the_same_live_preferences() -> Result<()> {
    let dir = Sandbox::open();
    let file = file::FileStore(dir.0.join(PORTABLE_FILENAME));
    let before = serde_json::to_value(Settings::default())?;
    let mut edited = before.clone();
    edited["music"] = 20.into();
    let change = Change::Preferences(Edit {
        previous: Some(&before),
        current: &edited,
    });
    let mut registry = before.clone();
    registry["profiles"][0]["name"] = "Dlouhý 🦜".into();
    registry["fullscreen"] = true.into();
    registry["external"] = 42.into();
    let bytes = serde_json::to_vec(&registry)?;
    file.write_with_base(change, Some(&bytes))?;
    let settings = load_with_levels(&dir.session(), &[]);
    assert_eq!(settings.music, 20);
    assert_eq!(settings.profiles[0].name, "Dlouhý 🦜");
    assert!(settings.fullscreen);
    assert_eq!(file.number(KEY_WINDOWED), Some(0));
    let saved: Value = serde_json::from_slice(&file.bytes(PLAYER_SETTINGS).unwrap())?;
    assert_eq!(saved["external"], 42);
    Ok(())
}

#[test]
fn invalid_documents_and_unrelated_values_survive_writes() -> Result<()> {
    let dir = Sandbox::open();
    let path = dir.0.join(PORTABLE_FILENAME);
    let store = dir.session();
    fs::write(&path, b"{truncated")?;
    store.set_bytes(LAST_REPLAY, b"replay");
    assert_eq!(fs::read(&path)?, b"{truncated");
    fs::write(&path, br#"{"dwords":{"extra":55},"extra":{"newer":true}}"#)?;
    store.set_bytes(PLAYER_SETTINGS, br#"{"music":34,"custom":"keep"}"#);
    let mut s = load_with_levels(&store, &[]);
    assert_eq!(s.music, 34);
    assert_eq!(s.weapon_mode, WeaponMode::AllWeapons);
    s.effects = 100;
    save(&store, &s);
    let doc: Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(doc["extra"]["newer"], true);
    assert_eq!(doc["dwords"]["extra"], 55);
    let bytes = store.get_bytes(PLAYER_SETTINGS).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&bytes)?["custom"], "keep");
    Ok(())
}

#[test]
fn concurrent_processes_write_complete_documents() -> Result<()> {
    const WORKER: &str = "OPEN_BULANCI_TEST_WRITER";
    if let Ok(key) = std::env::var(WORKER) {
        let root = std::env::current_dir()?;
        assert!(root
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("open-bulanci-tests-"));
        let store = Preferences::new(file::FileStore(root.join(PORTABLE_FILENAME)));
        let tag = key.parse::<u8>()?;
        store.set_bytes(LAST_REPLAY, &vec![tag; 8192 + usize::from(tag)]);
        for i in 0..8 {
            store.set_u32(&key, i);
            assert_eq!(store.get_u32(&key), Some(i));
            let replay = store.get_bytes(LAST_REPLAY).unwrap();
            assert_eq!(replay.len(), 8192 + usize::from(replay[0]));
            assert!(replay.iter().all(|byte| *byte == replay[0]));
        }
        return Ok(());
    }
    let dir = Sandbox::open();
    let executable = std::env::current_exe()?;
    let children = (0..5)
        .map(|id| {
            Command::new(&executable)
                .args([
                    "--exact",
                    "settings::tests::concurrent_processes_write_complete_documents",
                ])
                .env(WORKER, id.to_string())
                .current_dir(&dir.0)
                .stdout(std::process::Stdio::null())
                .spawn()
        })
        .collect::<std::io::Result<Vec<_>>>()?;
    for (i, mut child) in children.into_iter().enumerate() {
        assert!(child.wait()?.success());
        assert_eq!(dir.session().get_u32(&i.to_string()), Some(7));
    }
    Ok(())
}
