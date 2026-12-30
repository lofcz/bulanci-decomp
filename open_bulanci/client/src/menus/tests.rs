use super::*;
use bulanci_core::levels::LevelRuntime;
use bulanci_core::scene::{FrameInput, HostCommand, HostServices, SceneManager};
use bulanci_core::WorldState;
use std::path::Path;

pub(super) fn menus() -> Menus {
    Menus::new(Settings::default(), LevelRuntime::catalog(1).unwrap())
}

pub(super) fn click(menu: &mut Menus, x: i32, y: i32) -> Option<MenuAction> {
    let mut input = Input::default();
    input.mouse = (x as f32, y as f32);
    input.button(true);
    assert!(menu.update(&input).is_none());
    input.reset();
    input.button(false);
    menu.update(&input)
}

pub(super) fn press(menu: &mut Menus, key: KeyCode) -> Option<MenuAction> {
    let mut input = Input::default();
    input.key(key, true);
    menu.update(&input)
}

pub(super) fn type_text(menu: &mut Menus, text: &str) {
    let mut input = Input::default();
    input.text = text.into();
    menu.update(&input);
}

fn scene() -> SceneManager {
    scene_with_services(HostServices::default())
}

fn scene_with_services(services: HostServices) -> SceneManager {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../paks/base_ui");
    let read = |file: &str| std::fs::read(root.join(file)).ok();
    let libs = [
        ("widgets", "lib/widgets.luau"),
        ("fx", "lib/fx.luau"),
        ("cursor", "lib/cursor.luau"),
        ("poem", "lib/poem.luau"),
        ("startgame1", "lib/startgame1.luau"),
    ];
    SceneManager::load("main_menu", &read, &libs, services).unwrap()
}

#[test]
fn setup_radios_restore_the_saved_route_and_keep_returning_locals_together() {
    for (route, returning, expected) in [
        ("setup/create/1/1/lan", None, "setup/create/1/1/lan"),
        ("setup/create/4/2/lan", None, "setup/create/4/2/lan"),
        ("setup/join/1/3/internet", None, "setup/join/1/3/internet"),
        ("setup/join/3/1/lan", Some(2), "setup/create/2/2/lan"),
    ] {
        let mut settings = Settings::default();
        assert!(settings.remember_lobby(route));
        let scene = scene_with_services(HostServices {
            lobby: settings.lobby,
            local_players: returning,
            ..HostServices::default()
        });
        scene
            .host()
            .tick(
                0,
                FrameInput {
                    keys_pressed: vec!["enter".into()],
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            scene.host().drain_commands(),
            [HostCommand::PushScene(expected.into())]
        );
    }
}

#[test]
fn luau_routes_the_selected_players_to_local_setup() {
    let scene = scene();
    let mut menu = menus();
    let mut now = 0;
    let mut tick = |x, y, pressed| {
        now += 16;
        scene
            .host()
            .tick(
                now,
                FrameInput {
                    x,
                    y,
                    pressed,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.host().drain_commands()
    };
    tick(0., 0., false);
    scene.host().drain_audio();
    tick(290., 195., true);
    assert_eq!(
        scene.host().drain_audio(),
        [bulanci_core::assets::hash_path("menu/sfx/sfx_radio_click")]
    );
    tick(290., 195., false);
    tick(292., 530., true);
    assert_eq!(
        scene.host().drain_audio(),
        [bulanci_core::assets::hash_path("menu/sfx/sfx_icon_click")]
    );
    let commands = tick(292., 530., false);
    assert!(scene.host().drain_audio().is_empty());
    let [HostCommand::PushScene(name)] = &commands[..] else {
        panic!("{commands:?}");
    };
    assert!(menu.open(name));
    let Some(MenuAction::StartLocal(setup)) = press(&mut menu, KeyCode::Enter) else {
        panic!()
    };
    assert_eq!((setup.total, setup.players.len()), (1, 1));
    assert_eq!(setup.players[0].keys[4], KeyCode::Space);
    assert_eq!(setup.level, 0x10140);
}

#[test]
fn continue_click_does_not_repeat_when_enter_is_pressed_during_capture() {
    let scene = scene();
    let host = scene.host();
    host.tick(0, FrameInput::default()).unwrap();
    host.drain_audio();
    let next = |time, pressed| {
        host.tick(
            time,
            FrameInput {
                x: 292.,
                y: 530.,
                pressed,
                keys_pressed: vec!["enter".into()],
                ..Default::default()
            },
        )
        .unwrap();
    };
    next(16, true);
    assert_eq!(
        host.drain_audio(),
        [bulanci_core::assets::hash_path("menu/sfx/sfx_icon_click")]
    );
    assert!(host.drain_commands().is_empty());
    next(32, false);
    assert!(host.drain_audio().is_empty());
    assert!(matches!(
        host.drain_commands().as_slice(),
        [HostCommand::PushScene(_)]
    ));
}

#[test]
fn button_and_radio_sounds_follow_press_and_enabled_default_actions() {
    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    let mut input = Input::default();
    input.mouse = (290., 270.);
    input.button(true);
    menu.update(&input);
    assert_eq!(menu.cue, Some(MenuCue::IconClick));
    input.reset();
    input.mouse = (0., 0.);
    input.button(false);
    menu.update(&input);
    assert_eq!(menu.cue, None);
    assert!(matches!(menu.page(), Some(Page::Lobby(_))));
    click(&mut menu, 290, 270);
    assert_eq!(menu.page(), Some(Page::Rules));
    assert_eq!(menu.cue, None);
    input.reset();
    input.mouse = (380., 260.);
    input.button(true);
    menu.update(&input);
    assert_eq!(menu.cue, Some(MenuCue::RadioPress));
    input.reset();
    input.button(false);
    menu.update(&input);
    assert_eq!(menu.cue, None);
    press(&mut menu, KeyCode::Enter);
    assert_eq!(menu.cue, Some(MenuCue::IconClick));
    assert!(matches!(menu.page(), Some(Page::Lobby(_))));
    input.reset();
    input.mouse = (280., 525.);
    input.button(true);
    menu.update(&input);
    assert_eq!(menu.cue, None);
    input.reset();
    input.button(false);
    let action = menu.update(&input);
    assert!(matches!(action, Some(MenuAction::StartLocal(_))));
    assert_eq!(menu.cue, None);
    menu.pause();
    press(&mut menu, KeyCode::F2);
    assert_eq!(menu.cue, None);
    press(&mut menu, KeyCode::Escape);
    assert_eq!(menu.cue, None);
    assert!(matches!(
        press(&mut menu, KeyCode::Enter),
        Some(MenuAction::Resume)
    ));
    assert_eq!(menu.cue, Some(MenuCue::IconClick));
}

#[test]
fn history_icon_sounds_only_when_released_inside_an_enabled_arrow() {
    let mut menu = menus();
    menu.open("history");
    press(&mut menu, KeyCode::Home);
    click(&mut menu, 291, 522);
    assert_eq!(menu.cue, None);
    let mut input = Input::default();
    input.mouse = (310., 522.);
    input.button(true);
    menu.update(&input);
    assert_eq!(menu.cue, None);
    input.reset();
    input.mouse = (0., 0.);
    input.button(false);
    menu.update(&input);
    assert_eq!(menu.cue, None);
    assert_eq!(menu.settings.history_page, 0);
    click(&mut menu, 310, 522);
    assert_eq!(menu.cue, Some(MenuCue::IconClick));
    assert_eq!(menu.settings.history_page, 1);
    press(&mut menu, KeyCode::ArrowLeft);
    assert_eq!(menu.cue, None);
}

#[test]
fn menu_dials_begin_on_the_first_frame_and_wait_for_each_track_to_finish() {
    use crate::generated::assets::menu::widgets::menu_button::*;
    use bulanci_core::scene::NodeKind;
    let scene = scene();
    let glow = MENU_BUTTON_OFF.raw();
    let dim = MENU_BUTTON_ON.raw();
    let tick = |time, hover| {
        scene
            .host()
            .tick(
                time,
                FrameInput {
                    x: if hover { 65. } else { 190. },
                    y: 145.,
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .host()
            .draw_list()
            .iter()
            .filter_map(|item| match item.kind {
                NodeKind::Sprite { handle, frame } if handle == glow || handle == dim => {
                    Some((handle, frame))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(tick(10, false), [(glow, 0); 3]);
    assert_eq!(tick(80, false)[0], (glow, 0));
    assert_eq!(tick(81, false)[0], (glow, 1));
    assert_eq!(tick(151, true)[1], (glow, 0));
    assert_eq!(tick(152, true), [(glow, 2), (glow, 1), (glow, 0)]);
    assert_eq!(tick(507, false), [(glow, 7), (glow, 6), (glow, 0)]);
    assert_eq!(tick(577, false)[1], (glow, 6));
    assert_eq!(tick(578, false)[1], (dim, 0));
    assert_eq!(tick(648, true)[1], (dim, 0));
    assert_eq!(tick(649, true)[1], (dim, 1));
    assert_eq!(tick(1074, true)[1], (dim, 6));
    assert_eq!(tick(1075, true)[1], (glow, 0));
    assert_eq!(tick(1146, true)[1], (glow, 1));
    assert_eq!(tick(1572, true)[1], (glow, 7));
    assert_eq!(tick(1573, false)[1], (dim, 0));
    assert_eq!(tick(1642, false)[1], (dim, 0));
    assert_eq!(tick(1643, false)[1], (dim, 1));
}

#[test]
fn leaving_start_commits_the_current_radios_and_only_alt_x_quits() {
    let scene = scene();
    let mut now = 0;
    let mut press = |key: &str, modifier: Option<&str>| {
        now += 16;
        scene
            .host()
            .tick(
                now,
                FrameInput {
                    keys_pressed: vec![key.to_owned()],
                    keys_down: modifier.into_iter().map(str::to_owned).collect(),
                    ..Default::default()
                },
            )
            .unwrap();
        scene.host().drain_commands()
    };
    for key in ["down", "space", "x"] {
        assert!(press(key, None).is_empty());
    }
    assert!(scene.host().is_state("sg1"));
    assert_eq!(
        press("h", None),
        [
            HostCommand::SaveSetup("setup/join/3/3/lan".into()),
            HostCommand::PushScene("history".into()),
        ]
    );
    scene.host().set_state("reading_history", true);
    assert_eq!(press("s", None), [HostCommand::PopScene]);
    assert!(press("up", None).is_empty());
    assert!(press("space", None).is_empty());
    assert_eq!(
        press("x", Some("altleft")),
        [
            HostCommand::SaveSetup("setup/create/3/3/lan".into()),
            HostCommand::Exit,
        ]
    );
    assert!(scene.host().is_state("sg1"));
}

#[test]
fn first_screen_keyboard_routes_and_exit_confirmation() {
    let scene = scene();
    let mut now = 0;
    let mut press = |key: &str| {
        now += 16;
        scene
            .host()
            .tick(
                now,
                FrameInput {
                    keys_pressed: vec![key.to_string()],
                    ..Default::default()
                },
            )
            .unwrap();
        scene.host().drain_commands()
    };
    assert_eq!(press("f1"), [HostCommand::PushScene("help".into())]);
    assert_eq!(press("h"), [HostCommand::PushScene("history".into())]);
    for key in ["down", "enter", "tab", "tab", "down", "space"] {
        assert!(press(key).is_empty());
    }
    assert_eq!(
        press("enter"),
        [HostCommand::PushScene("setup/join/3/3/internet".into())]
    );
    assert!(press("escape").is_empty());
    assert_eq!(press("enter"), [HostCommand::Exit]);
}

#[test]
fn scene_cursor_is_hidden_while_overlays_own_input() {
    use crate::generated::assets::menu::{backgrounds, cursor, icons, widgets::radio};
    use bulanci_core::scene::NodeKind;
    let scene = scene();
    let has_sprite = |id| {
        scene
            .host()
            .draw_list()
            .iter()
            .any(|item| matches!(item.kind, NodeKind::Sprite {handle, ..} if handle == id))
    };
    let mut time = 0;
    for (key, route) in [
        ("h", "history"),
        ("f1", "help"),
        ("f2", "settings"),
        ("r", "replay"),
        ("enter", "setup/create/3/3/lan"),
    ] {
        time += 20;
        scene
            .host()
            .tick(
                time,
                FrameInput {
                    keys_pressed: vec![key.to_string()],
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            scene.host().drain_commands(),
            [HostCommand::PushScene(route.to_owned())]
        );
        assert!(!has_sprite(cursor::CURSOR_RETICLE.raw()));
        assert!(!scene.host().draw_list().iter().any(|item| matches!(
            item.kind,
            NodeKind::Quad {
                color: 0xff000080,
                ..
            }
        )));
        assert_eq!(has_sprite(icons::ICON_HISTORY_HI.raw()), key == "h");
        assert_eq!(has_sprite(backgrounds::BG_START.raw()), key != "h");
        assert_eq!(
            has_sprite(radio::RADIO_SELECTED.raw()),
            matches!(key, "f1" | "f2" | "r")
        );
        time += 500;
        scene.host().tick(time, FrameInput::default()).unwrap();
        assert!(has_sprite(cursor::CURSOR_RETICLE.raw()));
        assert!(has_sprite(backgrounds::BG_START.raw()));
        assert!(has_sprite(icons::ICON_START_HI.raw()));
    }
}

#[test]
fn default_keys_apply_to_only_the_selected_player() {
    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    menu.settings.players_mut(2)[0].keys[4] = KeyCode::KeyX;
    menu.settings.players_mut(2)[1].keys[4] = KeyCode::KeyZ;
    click(&mut menu, 290, 230);
    click(&mut menu, 420, 310);
    click(&mut menu, 395, 366);
    assert_eq!(menu.capture, None);
    assert_eq!(menu.settings.players(2)[0].keys[4], KeyCode::KeyA);
    assert_eq!(menu.settings.players(2)[1].keys[4], KeyCode::KeyZ);
}

pub(super) fn replace_text(menu: &mut Menus, value: &str) {
    let mut input = Input::default();
    input.key(KeyCode::ControlLeft, true);
    input.key(KeyCode::KeyA, true);
    menu.update(&input);
    type_text(menu, value);
}

#[test]
fn limit_input_accepts_digits_at_the_caret_and_keeps_focus_when_disabled() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/3/3/lan");
    click(&mut menu, 304, 270);
    let mut input = Input::default();
    input.mouse = (586., 318.);
    input.button(true);
    menu.update_at(&input, 100);
    assert_eq!(menu.text_input_mode(), Some("numeric"));
    assert_eq!(menu.rules.entry.caret(100), Some((3, false)));
    input.reset();
    input.mouse = (225., 120.);
    input.button(false);
    menu.update_at(&input, 116);
    assert_eq!(menu.focus, Some(Target::Limit));
    press(&mut menu, ArrowLeft);
    press(&mut menu, Insert);
    type_text(&mut menu, "a7");
    assert_eq!(menu.rules.text(), "187");
    press(&mut menu, Home);
    click(&mut menu, 586, 318);
    press(&mut menu, Delete);
    assert_eq!(menu.rules.text(), "87");
    press(&mut menu, Insert);
    type_text(&mut menu, "3");
    assert_eq!(menu.rules.text(), "387");
    press(&mut menu, End);
    press(&mut menu, Backspace);
    press(&mut menu, Backspace);
    assert_eq!(menu.rules.text(), "3");
    assert!(!menu.enabled(Target::Save));
    click(&mut menu, 420, 369);
    assert!(press(&mut menu, Enter).is_none());
    assert_eq!(menu.focus, Some(Target::Limit));
    press(&mut menu, Backspace);
    assert!(menu.rules.text().is_empty());
    type_text(&mut menu, "40");
    assert_eq!(menu.rules.limit(), Some(40));
    press(&mut menu, Escape);
    assert_eq!(menu.focus, Some(Target::Rules));
    assert_eq!(menu.text_input_mode(), None);
    assert_eq!(menu.settings.limit(), 180);
}

#[test]
fn rules_keep_each_input_until_accepting_only_the_selected_mode() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    click(&mut menu, 288, 270);
    let initial = menu.settings.limits;
    press(&mut menu, Tab);
    replace_text(&mut menu, "22571");
    assert_eq!(menu.rules.text(), "2257");
    click(&mut menu, 383, 248);
    click(&mut menu, 584, 322);
    replace_text(&mut menu, "4");
    assert!(press(&mut menu, Enter).is_none());
    assert_eq!(menu.focus, Some(Target::Limit));
    click(&mut menu, 383, 265);
    assert_eq!(menu.rules.text(), "2257");
    press(&mut menu, ArrowUp);
    assert_eq!(menu.rules.text(), "2257");
    press(&mut menu, Space);
    press(&mut menu, Space);
    assert_eq!(menu.rules.text(), "4");
    assert!(!menu.enabled(Target::Save));
    press(&mut menu, Tab);
    replace_text(&mut menu, "1246");
    assert_eq!(menu.settings.mode, Mode::Time);
    assert_eq!(menu.settings.limits, initial);
    assert!(press(&mut menu, Enter).is_none());
    assert_eq!(menu.selected_round().mode, Mode::Kills);
    assert_eq!(menu.selected_round().limits, [124, initial[1], initial[2]]);
    assert_eq!(menu.settings.mode, Mode::Time);
    assert_eq!(menu.settings.limits, initial);
    assert_eq!(menu.focus, Some(Target::Rules));
    press(&mut menu, Enter);
    assert_eq!(menu.page(), Some(Page::Rules));
    press(&mut menu, Escape);
    assert!(matches!(
        click(&mut menu, 310, 523),
        Some(MenuAction::StartLocal(_))
    ));
    assert_eq!(menu.settings.mode, Mode::Kills);
    assert_eq!(menu.settings.limits, [124, initial[1], initial[2]]);
}

#[test]
fn local_level_and_rule_changes_wait_for_start_even_when_other_options_are_saved() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    let initial = menu.settings.clone();
    press(&mut menu, End);
    let chosen = menu.selected_round().level;
    assert_ne!(chosen, initial.level);
    click(&mut menu, 288, 270);
    click(&mut menu, 383, 248);
    click(&mut menu, 584, 322);
    replace_text(&mut menu, "17");
    click(&mut menu, 426, 376);
    click(&mut menu, 645, 272);
    press(&mut menu, Equal);
    assert!(matches!(
        press(&mut menu, Enter),
        Some(MenuAction::ApplySettings)
    ));
    assert_eq!(menu.selected_round().level, chosen);
    assert_eq!(menu.selected_round().limit(), 17);
    assert_eq!(menu.settings.level, initial.level);
    assert_eq!(menu.settings.mode, initial.mode);
    assert_eq!(menu.settings.limits, initial.limits);
    press(&mut menu, Escape);
    menu.open("setup/create/2/2/lan");
    assert_eq!(menu.selected_round().level, initial.level);
    assert_eq!(menu.selected_round().mode, initial.mode);
    assert_eq!(menu.selected_round().limits, initial.limits);
    assert_eq!(menu.settings.effects, initial.effects + 1);
}

#[test]
fn training_commits_its_time_and_selected_level_without_changing_shared_weapons() {
    use bulanci_core::{RoundRules, WeaponMode};
    let mut menu = menus();
    menu.settings.mode = Mode::Kills;
    menu.settings.weapon_mode = WeaponMode::BasicWeapons;
    let initial = menu.settings.clone();
    menu.open("setup/create/1/1/lan");
    let training = RoundRules::training();
    let round = menu.selected_round();
    assert_eq!((round.mode, round.limit()), (Mode::Time, training.limit));
    assert_eq!(round.weapon_mode, training.weapon_mode);
    press(&mut menu, KeyCode::Escape);
    assert_eq!(menu.settings.mode, initial.mode);
    assert_eq!(menu.settings.limits, initial.limits);
    menu.open("setup/create/1/1/lan");
    click(&mut menu, 300, 360);
    let selected = menu.levels[menu.visible_levels[2]].clone();
    assert_eq!(menu.selected_round().level, selected.key);
    let Some(MenuAction::StartLocal(setup)) = press(&mut menu, KeyCode::Enter) else {
        panic!()
    };
    assert_eq!(setup.level, selected.key);
    assert_eq!(setup.weapon_mode, training.weapon_mode);
    assert_eq!((setup.mode, setup.limit), (Mode::Time, training.limit));
    let mut expected = initial.limits;
    expected[Mode::Time as usize] = training.limit;
    assert_eq!(menu.settings.limits, expected);
    assert_eq!(menu.settings.mode, Mode::Time);
    assert_eq!(menu.settings.weapon_mode, initial.weapon_mode);
    menu.score(scores(1));
    assert_eq!(menu.score_level.as_ref(), Some(&selected.guid));
    assert!(menu.settings.records.contains_key(&selected.guid));
    menu.open("setup/create/2/2/lan");
    assert_eq!(menu.selected_round().level, selected.key);
    assert_eq!(menu.selected_round().limit(), training.limit);
    assert_eq!(menu.selected_round().weapon_mode, initial.weapon_mode);
}

#[test]
fn browser_edits_finish_in_their_original_field_before_the_next_tap() {
    use crate::input::keyboard::ob_text_edit;

    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    click(&mut menu, 297, 201);
    ob_text_edit("SelectAll", "");
    ob_text_edit("insert", "Žit");
    ob_text_edit("Backspace", "");
    ob_text_edit("insert", "žka");
    click(&mut menu, 420, 201);
    assert_eq!(menu.entries[0].name, "Žižka");
    assert_eq!(menu.entries[1].name, "Uzlík");
    assert_eq!(menu.editing, Some(Field::Name(1)));
    ob_text_edit("Home", "");
    ob_text_edit("Delete", "");
    ob_text_edit("insert", "Ú");
    ob_text_edit("Enter", "");
    let Some(MenuAction::StartLocal(setup)) = menu.update(&Input::default()) else {
        panic!()
    };
    assert_eq!(setup.players[0].name, "Žižka");
    assert_eq!(setup.players[1].name, "Úzlík");
}

#[test]
fn browser_keyboard_navigation_ends_the_previous_edit_session() {
    use crate::input::keyboard::ob_text_edit;

    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    click(&mut menu, 297, 201);
    ob_text_edit("Tab", "");
    ob_text_edit("insert", "late");
    menu.update(&Input::default());
    assert_eq!(menu.focus, Some(Target::Controls(0)));
    assert_eq!(menu.text_input_mode(), None);
    click(&mut menu, 420, 201);
    assert_eq!(menu.entries[1].name, "Uzlík");
    ob_text_edit("ShiftTab", "");
    menu.update(&Input::default());
    assert_eq!(menu.focus, Some(Target::Color(1)));
}

#[test]
fn mobile_editor_updates_only_the_tapped_player_and_honors_field_rules() {
    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    click(&mut menu, 297, 201);
    let name: TextEdit = menu.text_edit().unwrap();
    assert_eq!(name.text, "Bulík");
    assert_eq!(name.mode, "text");
    let mut input = Input::default();
    menu.commit_text(&name, "Žofka".into(), &mut input);
    assert!(menu.update(&input).is_none());
    assert_eq!(menu.entries[0].name, "Žofka");
    let name = menu.text_edit().unwrap();
    click(&mut menu, 420, 201);
    input.reset();
    menu.commit_text(&name, "Tonda".into(), &mut input);
    assert!(menu.update(&input).is_none());
    assert_eq!(menu.entries[1].name, "Uzlík");
    click(&mut menu, 304, 270);
    click(&mut menu, 586, 318);
    let limit = menu.text_edit().unwrap();
    assert_eq!(limit.mode, "numeric");
    input.reset();
    menu.commit_text(&limit, "4x2".into(), &mut input);
    assert!(menu.update(&input).is_none());
    assert_eq!(menu.rules.text(), "42");
    let limit = menu.text_edit().unwrap();
    input.reset();
    menu.commit_text(&limit, String::new(), &mut input);
    assert!(menu.update(&input).is_none());
    assert_eq!(menu.rules.limit(), None);
}

#[test]
fn mobile_chat_replaces_a_partial_draft_and_sends_once() {
    let mut menu = menus();
    menu.chat.set_players(vec![(1, 0), (3, 2)]);
    menu.waiting(vec!["Bulík".into(), "Uzlík".into()], 4);
    press(&mut menu, KeyCode::Tab);
    type_text(&mut menu, "Ahoj");
    let chat = menu.text_edit().unwrap();
    assert_eq!(chat.mode, "chat");
    assert_eq!(chat.text, "Ahoj");
    let mut input = Input::default();
    menu.commit_text(&chat, "Začneme?".into(), &mut input);
    assert!(
        matches!(menu.update(&input),Some(MenuAction::SendChat{slot:1,text}) if text=="Začneme?")
    );
    input.reset();
    assert!(menu.update(&input).is_none());
    assert_eq!(menu.text_edit().unwrap().text, "");
}

#[test]
fn browser_chat_submits_each_message_once_when_frames_are_delayed() {
    use crate::input::keyboard::ob_text_edit;

    let mut menu = menus();
    menu.chat.set_players(vec![(1, 0), (3, 2)]);
    menu.waiting(vec!["Bulík".into(), "Uzlík".into()], 4);
    press(&mut menu, KeyCode::Tab);
    for text in ["Ahoj", "Hrajeme?"] {
        ob_text_edit("insert", text);
        ob_text_edit("insert", "čř");
        ob_text_edit("Backspace", "");
        ob_text_edit("Backspace", "");
        ob_text_edit("Enter", "");
    }
    for expected in ["Ahoj", "Hrajeme?"] {
        assert!(matches!(
            menu.update(&Input::default()),
            Some(MenuAction::SendChat { slot: 1, text }) if text == expected
        ));
    }
    assert!(menu.update(&Input::default()).is_none());
}

#[test]
fn player_edits_follow_the_caret_and_only_commit_when_the_lobby_starts() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    let mut down = Input::default();
    down.mouse = (297., 201.);
    down.button(true);
    menu.update_at(&down, 40);
    assert_eq!(menu.text_input_mode(), Some("text"));
    assert_eq!(menu.entry.caret(40), Some(("Bulík".len(), false)));
    down.reset();
    down.mouse = (226., 118.);
    down.button(false);
    menu.update_at(&down, 56);
    press(&mut menu, ArrowLeft);
    type_text(&mut menu, "á");
    assert_eq!(menu.entries[0].name, "Bulíák");
    press(&mut menu, Home);
    press(&mut menu, Delete);
    press(&mut menu, Insert);
    type_text(&mut menu, "Ž");
    assert_eq!(menu.entries[0].name, "Žlíák");
    press(&mut menu, End);
    press(&mut menu, Backspace);
    press(&mut menu, ArrowLeft);
    click(&mut menu, 300, 198);
    type_text(&mut menu, "ø");
    assert_eq!(menu.entries[0].name, "Žlíø");
    click(&mut menu, 328, 82);
    assert_eq!(menu.entries[0].color, 7);
    click(&mut menu, 297, 201);
    press(&mut menu, Escape);
    assert!(!menu.active());
    menu.open("setup/create/2/2/lan");
    assert_eq!(menu.entries[0].name, "Bulík");
    assert_eq!(menu.entries[0].color, 0);
    press(&mut menu, Tab);
    type_text(&mut menu, "!");
    let Some(MenuAction::StartLocal(setup)) = press(&mut menu, Enter) else {
        panic!()
    };
    assert_eq!(setup.players[0].name, "Bulík!");
    assert_eq!(menu.settings.players(2)[0].name, "Bulík!");
}

#[test]
fn network_host_keeps_the_proposed_round_and_players_out_of_preferences() {
    let mut menu = menus();
    menu.settings.weapon_mode = bulanci_core::WeaponMode::BasicWeapons;
    menu.open("setup/create/3/1/lan");
    let original = menu.settings.clone();
    click(&mut menu, 270, 191);
    replace_text(&mut menu, "Žezlík");
    click(&mut menu, 328, 82);
    click(&mut menu, 288, 270);
    click(&mut menu, 383, 248);
    click(&mut menu, 584, 322);
    replace_text(&mut menu, "12");
    assert!(click(&mut menu, 426, 376).is_none());
    let row = menu
        .visible_levels
        .iter()
        .position(|&i| menu.levels[i].key != original.level)
        .unwrap();
    menu.select_level(row);
    let Some(MenuAction::Host(setup)) = click(&mut menu, 310, 523) else {
        panic!()
    };
    assert_eq!(setup.players[0].name, "Žezlík");
    assert_eq!(setup.players[0].color, 7);
    assert_eq!((setup.mode, setup.limit), (Mode::Kills, 12));
    assert_eq!(setup.weapon_mode, original.weapon_mode);
    assert_eq!(setup.level, menu.levels[menu.visible_levels[row]].key);
    menu.waiting(vec![setup.players[0].name.clone()], setup.total);
    menu.close();
    assert_eq!(menu.settings.mode, original.mode);
    assert_eq!(menu.settings.limits, original.limits);
    assert_eq!(menu.settings.level, original.level);
    assert_eq!(
        menu.settings.players(1)[0].name,
        original.players(1)[0].name
    );
    assert_eq!(
        menu.settings.players(1)[0].color,
        original.players(1)[0].color
    );
}

#[test]
fn canceling_a_guest_dialog_reverts_only_its_own_controls() {
    let mut menu = menus();
    menu.connect("127.0.0.1:3456".into());
    let controls = menu.settings.players(1)[0].keys;
    click(&mut menu, 645, 272);
    press(&mut menu, KeyCode::Equal);
    assert_eq!(menu.settings.effects, 51);
    let mut input = Input::default();
    input.key(KeyCode::F11, true);
    assert!(menu.handle_display_shortcut(&mut input));
    press(&mut menu, KeyCode::Escape);
    assert_eq!((menu.settings.music, menu.settings.effects), (50, 50));
    assert!(menu.settings.fullscreen);
    click(&mut menu, 290, 230);
    click(&mut menu, 420, 310);
    press(&mut menu, KeyCode::KeyX);
    assert_eq!(menu.settings.players(1)[0].keys[4], KeyCode::KeyX);
    menu.settings.players_mut(1)[0].name = "Karel".into();
    press(&mut menu, KeyCode::Escape);
    assert_eq!(menu.settings.players(1)[0].keys, controls);
    assert_eq!(menu.settings.players(1)[0].name, "Karel");
}

#[test]
fn duplicate_names_are_reported_only_for_the_local_seats() {
    let mut menu = menus();
    menu.open("setup/create/3/3/lan");
    menu.entries[2].name = menu.entries[0].name.clone();
    for (seats, expected) in [(0..1, Some(0)), (1..3, Some(2)), (1..2, None)] {
        let invalid = PlayerEntry::invalid(&menu.entries, seats);
        assert_eq!(invalid.map(|(slot, _)| slot), expected);
    }
}

#[test]
fn local_lobby_buttons_move_focus_without_changing_the_level_or_firing_on_space() {
    use KeyCode::*;
    for (count, next) in [(1, Target::Options), (2, Target::Rules), (3, Target::Rules)] {
        let mut menu = menus();
        menu.set_replay_available(true);
        menu.open(&format!("setup/create/{count}/{count}/lan"));
        let original = menu.settings.level;
        click(&mut menu, 240, 110);
        assert_eq!(menu.focus, None);
        assert!(press(&mut menu, Space).is_none());
        assert!(menu.showing_lobby());
        press(&mut menu, End);
        let level = menu.selected_round().level;
        let slot = count - 1;
        let x = 290 + 130 * slot as i32;
        let saved_name = menu.settings.players(count)[slot].name.clone();
        click(&mut menu, x, 198);
        replace_text(&mut menu, "Karel");
        click(&mut menu, x, 230);
        assert_eq!(menu.page(), Some(Page::Keys(slot)));
        press(&mut menu, Escape);
        assert_eq!(menu.focus, Some(Target::Controls(slot)));
        for modifier in [ControlLeft, AltRight] {
            let mut input = Input::default();
            input.key(modifier, true);
            input.key(ArrowRight, true);
            menu.update(&input);
            assert_eq!(menu.focus, Some(Target::Controls(slot)));
        }
        press(&mut menu, ArrowRight);
        assert_eq!(menu.focus, Some(next));
        press(&mut menu, ArrowUp);
        assert_eq!(menu.focus, Some(Target::Controls(slot)));
        press(&mut menu, ArrowDown);
        assert_eq!(menu.focus, Some(next));
        if next == Target::Rules {
            press(&mut menu, ArrowRight);
        }
        assert_eq!(menu.focus, Some(Target::Options));
        assert_eq!(menu.selected_round().level, level);
        press(&mut menu, ArrowRight);
        assert_eq!(menu.focus, Some(Target::Levels));
        press(&mut menu, Tab);
        assert_eq!(menu.focus, Some(Target::Start));
        assert!(press(&mut menu, Space).is_none());
        press(&mut menu, ArrowRight);
        assert_eq!(menu.focus, Some(Target::Back));
        press(&mut menu, Space);
        assert!(menu.showing_lobby());
        press(&mut menu, ArrowRight);
        assert_eq!(menu.focus, Some(Target::Color(0)));
        let mut previous = Input::default();
        previous.key(ShiftLeft, true);
        previous.key(Tab, true);
        menu.update(&previous);
        assert_eq!(menu.focus, Some(Target::Back));
        press(&mut menu, Enter);
        assert!(!menu.showing_lobby());
        assert_eq!(menu.settings.level, original);
        assert_eq!(menu.settings.players(count)[slot].name, saved_name);
    }
}

#[test]
fn rules_button_arrows_return_to_the_selected_mode() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/3/3/lan");
    click(&mut menu, 288, 270);
    click(&mut menu, 380, 280);
    press(&mut menu, Tab);
    press(&mut menu, Tab);
    assert_eq!(menu.focus, Some(Target::Save));
    press(&mut menu, ArrowRight);
    assert_eq!(menu.focus, Some(Target::Back));
    press(&mut menu, ArrowDown);
    assert_eq!(menu.focus, Some(Target::Rule(Mode::Lives)));
    press(&mut menu, Escape);
    assert_eq!(menu.selected_round().mode, Mode::Time);
}

#[test]
fn closing_a_launch_error_restores_the_local_name_editor() {
    let mut menu = menus();
    menu.open("setup/create/3/3/lan");
    click(&mut menu, 550, 199);
    replace_text(&mut menu, "Žan");
    press(&mut menu, KeyCode::ArrowLeft);
    assert!(matches!(
        press(&mut menu, KeyCode::Enter),
        Some(MenuAction::StartLocal(_))
    ));
    menu.show_message("Level nelze načíst.");
    assert_eq!(menu.text_input_mode(), None);
    press(&mut menu, KeyCode::Enter);
    assert_eq!(menu.editing, Some(Field::Name(2)));
    type_text(&mut menu, "bi");
    let Some(MenuAction::StartLocal(setup)) = press(&mut menu, KeyCode::Enter) else {
        panic!()
    };
    assert_eq!(setup.players[2].name, "Žabin");
}

#[test]
fn duplicate_names_return_focus_to_the_first_matching_player() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/3/3/lan");
    click(&mut menu, 297, 198);
    replace_text(&mut menu, "Uzlík");
    assert!(click(&mut menu, 297, 528).is_none());
    assert_eq!(menu.page(), Some(Page::InvalidName(0)));
    assert_eq!(menu.text_input_mode(), None);
    press(&mut menu, Enter);
    assert_eq!(menu.focus, Some(Target::Field(Field::Name(0))));
    type_text(&mut menu, " 2");
    let Some(MenuAction::StartLocal(setup)) = press(&mut menu, Enter) else {
        panic!()
    };
    assert_eq!(setup.players[0].name, "Uzlík 2");
    assert_eq!(setup.players[1].name, "Uzlík");
}

#[test]
#[cfg(not(target_os = "android"))]
fn local_lobby_keeps_the_two_original_actions_until_touch_or_replay_is_available() {
    use winit::event::TouchPhase;
    let mut menu = menus();
    menu.open("setup/create/1/1/lan");
    let actions = |m: &Menus| {
        m.controls(m.page().unwrap())
            .into_iter()
            .filter(|c| c.y == 516)
            .map(|c| c.target)
            .collect::<Vec<_>>()
    };
    assert_eq!(actions(&menu), [Target::Start, Target::Back]);
    press(&mut menu, KeyCode::F1);
    assert_eq!(menu.page(), Some(Page::Help));
    press(&mut menu, KeyCode::Escape);
    menu.set_replay_available(true);
    assert_eq!(
        actions(&menu),
        [Target::Start, Target::Back, Target::Help, Target::Replay]
    );
    menu.set_replay_available(false);
    let mut input = Input::default();
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        input.touch(1, phase, (501., 529.), crate::gfx::Rect::viewport(800, 600));
        menu.update(&input);
        input.reset();
    }
    assert_eq!(menu.page(), Some(Page::Help));
    press(&mut menu, KeyCode::Escape);
    assert_eq!(actions(&menu), [Target::Start, Target::Back, Target::Help]);
}

#[test]
fn closing_help_resumes_the_player_name_at_its_caret() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/1/1/lan");
    click(&mut menu, 270, 191);
    press(&mut menu, ArrowLeft);
    press(&mut menu, F1);
    assert_eq!(menu.page(), Some(Page::Help));
    assert_eq!(menu.text_input_mode(), None);
    press(&mut menu, Escape);
    assert_eq!(menu.editing, Some(Field::Name(0)));
    type_text(&mut menu, "če");
    assert_eq!(menu.entries[0].name, "Bulíček");
    press(&mut menu, F1);
    click(&mut menu, 400, 460);
    press(&mut menu, Backspace);
    assert_eq!(menu.entries[0].name, "Bulíčk");
}

#[test]
fn sound_shortcut_in_help_preserves_name_edits_and_remote_pause_ownership() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/1/1/lan");
    click(&mut menu, 270, 191);
    press(&mut menu, ArrowLeft);
    crate::input::keyboard::ob_text_edit("F2", "");
    menu.update(&Input::default());
    assert_eq!(menu.page(), Some(Page::Settings));
    assert_eq!(menu.text_input_mode(), None);
    press(&mut menu, Minus);
    assert!(matches!(
        press(&mut menu, Enter),
        Some(MenuAction::ApplySettings)
    ));
    assert_eq!(menu.settings.music, 51);
    type_text(&mut menu, "če");
    assert_eq!(menu.entries[0].name, "Bulíček");
    press(&mut menu, F2);
    press(&mut menu, Minus);
    press(&mut menu, Escape);
    assert_eq!(menu.settings.music, 51);
    press(&mut menu, Backspace);
    assert_eq!(menu.entries[0].name, "Bulíčk");
    menu.close();
    menu.sync_network_pause(1, &[1]);
    assert!(matches!(
        press(&mut menu, F2),
        Some(MenuAction::NetworkPause(true))
    ));
    assert_eq!(menu.page(), Some(Page::Settings));
    assert!(matches!(
        press(&mut menu, Escape),
        Some(MenuAction::NetworkPause(false))
    ));
    assert_eq!(menu.page(), Some(Page::Pause));
}

#[test]
fn binding_conflicts_use_the_current_lobby_names_before_start() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    click(&mut menu, 270, 191);
    replace_text(&mut menu, "Žezlík");
    click(&mut menu, 420, 230);
    click(&mut menu, 420, 310);
    press(&mut menu, KeyA);
    assert_eq!(menu.capture, Some(4));
    assert_eq!(menu.message, "Tuto klávesu používá Žezlík.");
    press(&mut menu, KeyX);
    click(&mut menu, 490, 366);
    click(&mut menu, 290, 230);
    click(&mut menu, 420, 310);
    press(&mut menu, Numpad0);
    click(&mut menu, 490, 366);
    click(&mut menu, 420, 230);
    press(&mut menu, F5);
    assert_eq!(menu.message, "Některou z kláves již používá Žezlík.");
    assert_eq!(menu.settings.players(2)[0].name, "Bulík");
    assert_eq!(menu.settings.players(2)[1].keys[4], KeyX);
}

#[test]
fn shared_keyboard_setup_and_rule_changes_reach_start() {
    let mut menu = menus();
    assert!(menu.open("setup/create/2/2/lan"));
    click(&mut menu, 270, 191);
    replace_text(&mut menu, "Žezlík");
    click(&mut menu, 328, 82);
    click(&mut menu, 290, 230);
    click(&mut menu, 420, 310);
    for reserved in [KeyCode::Pause, KeyCode::F3, KeyCode::F11, KeyCode::Numpad0] {
        press(&mut menu, reserved);
        assert_eq!(menu.capture, Some(4));
        assert_eq!(menu.settings.players(2)[0].keys[4], KeyCode::KeyA);
    }
    press(&mut menu, KeyCode::Space);
    assert!(matches!(
        click(&mut menu, 490, 366),
        Some(MenuAction::ApplySettings)
    ));
    click(&mut menu, 288, 270);
    click(&mut menu, 383, 248);
    click(&mut menu, 584, 322);
    replace_text(&mut menu, "4");
    assert!(!menu.enabled(Target::Save));
    assert!(click(&mut menu, 426, 376).is_none());
    assert_eq!(menu.page(), Some(Page::Rules));
    click(&mut menu, 584, 322);
    replace_text(&mut menu, "12");
    click(&mut menu, 426, 376);
    click(&mut menu, 310, 329);
    let Some(MenuAction::StartLocal(setup)) = click(&mut menu, 310, 523) else {
        panic!()
    };
    assert_eq!(setup.level, menu.levels[0].key);
    assert_eq!((setup.mode, setup.limit), (Mode::Kills, 12));
    assert_eq!(setup.players[0].name, "Žezlík");
    assert_eq!(setup.players[0].keys[4], KeyCode::Space);
    assert_eq!(setup.players[0].color, 7);
    assert_eq!(setup.players[1].keys[4], KeyCode::Numpad0);
}

fn community_catalog(size: u32) -> Vec<LevelDescriptor> {
    (1..=size)
        .map(|key| LevelDescriptor {
            key,
            guid: format!("map-{key}"),
            version: 1,
            title: format!("Aréna {key}"),
        })
        .collect()
}

#[test]
fn volume_balance_previews_arrows_repeats_and_reverts_on_cancel() {
    let mut menu = menus();
    menu.open("settings");
    let mut input = Input::default();
    input.mouse = (516., 278.);
    input.button(true);
    for (time, effects) in [
        (0, 51),
        (299, 51),
        (300, 52),
        (569, 52),
        (570, 53),
        (810, 54),
    ] {
        menu.update_at(&input, time);
        assert_eq!(menu.volume_preview(), Some(true));
        assert_eq!(
            (menu.settings.music, menu.settings.effects),
            (100 - effects, effects)
        );
        input.reset();
    }
    input.button(false);
    menu.update_at(&input, 1000);
    assert_eq!(menu.volume_preview(), None);
    assert_eq!(menu.settings.effects, 54);
    click(&mut menu, 349, 277);
    assert_eq!((menu.settings.music, menu.settings.effects), (66, 34));
    press(&mut menu, KeyCode::Escape);
    assert_eq!((menu.settings.music, menu.settings.effects), (50, 50));
}

#[test]
fn volume_hold_preserves_deadlines_and_returns_focus_to_the_buttons() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/3/3/lan");
    click(&mut menu, 666, 271);
    let mut input = Input::default();
    input.mouse = (382., 283.);
    menu.update_at(&input, 100);
    input.button(true);
    for (time, effects) in [
        (116, 49),
        (399, 49),
        (404, 48),
        (669, 48),
        (676, 47),
        (916, 46),
    ] {
        menu.update_at(&input, time);
        assert_eq!(menu.settings.effects, effects);
        input.reset();
    }
    input.button(false);
    menu.update_at(&input, 932);
    press(&mut menu, ArrowRight);
    assert_eq!(menu.settings.effects, 46);
    press(&mut menu, Minus);
    assert_eq!(menu.settings.effects, 45);
    press(&mut menu, NumpadAdd);
    assert_eq!(menu.settings.effects, 46);
    press(&mut menu, Tab);
    assert_eq!(menu.focus, Some(Target::Save));
    press(&mut menu, ArrowRight);
    assert_eq!(menu.focus, Some(Target::Back));
    press(&mut menu, Enter);
    assert_eq!(menu.settings.effects, 50);
    assert_eq!(menu.focus, Some(Target::Options));
}

#[test]
fn motion_at_the_same_pixel_is_distinct_from_holding_the_thumb_still() {
    use winit::event::{DeviceId, WindowEvent};
    let mut menu = menus();
    menu.open("setup/create/3/3/lan");
    click(&mut menu, 666, 271);
    let motion = WindowEvent::CursorMoved {
        device_id: DeviceId::dummy(),
        position: (495., 283.).into(),
    };
    let viewport = crate::gfx::Rect::viewport(800, 600);
    let mut input = Input::default();
    input.handle(&motion, viewport);
    input.button(true);
    menu.update_at(&input, 16);
    input.reset();
    menu.update_at(&input, 32);
    assert_eq!(menu.settings.effects, 50);
    input.handle(&motion, viewport);
    menu.update_at(&input, 48);
    assert_eq!(menu.settings.effects, 49);
}

fn assert_modified_window_commands_ignored(menu: &mut Menus) {
    use KeyCode::*;
    let page = menu.page();
    let focus = menu.focus;
    for (modifier, key) in [
        (ControlLeft, Enter),
        (ControlRight, NumpadEnter),
        (AltLeft, Tab),
        (AltRight, Escape),
    ] {
        let mut input = Input::default();
        input.key(modifier, true);
        input.key(key, true);
        assert!(menu.update(&input).is_none());
        assert_eq!(menu.page(), page);
        assert_eq!(menu.focus, focus);
    }
}

#[test]
fn history_and_messages_ignore_modified_window_commands() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("history");
    assert_modified_window_commands_ignored(&mut menu);
    menu.open("setup/create/2/2/lan");
    click(&mut menu, 297, 198);
    replace_text(&mut menu, "Uzlík");
    press(&mut menu, Enter);
    assert_eq!(menu.page(), Some(Page::InvalidName(0)));
    assert_modified_window_commands_ignored(&mut menu);
    press(&mut menu, Enter);
    assert_eq!(menu.editing, Some(Field::Name(0)));
    menu.show_message("Level nelze načíst.");
    assert_eq!(menu.focus, Some(Target::Back));
    assert_modified_window_commands_ignored(&mut menu);
    press(&mut menu, Escape);
    assert_eq!(menu.editing, Some(Field::Name(0)));
    for key in [Enter, NumpadEnter, Escape] {
        menu.waiting(vec!["Bulík".into()], 2);
        assert_eq!(menu.focus, Some(Target::Leave));
        assert_modified_window_commands_ignored(&mut menu);
        click(&mut menu, 400, 231);
        assert_eq!(menu.focus, Some(Target::Leave));
        assert!(matches!(
            press(&mut menu, key),
            Some(MenuAction::LeaveMatch)
        ));
        assert!(!menu.active());
    }
}

#[test]
fn configuration_dialogs_ignore_modified_window_commands() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/create/2/2/lan");
    for (x, y) in [(666, 271), (290, 230), (288, 270)] {
        click(&mut menu, x, y);
        if menu.page() == Some(Page::Settings) {
            press(&mut menu, Minus);
            assert_eq!(menu.settings.music, 51);
        }
        assert!(matches!(
            menu.page(),
            Some(Page::Settings | Page::Keys(0) | Page::Rules)
        ));
        assert_modified_window_commands_ignored(&mut menu);
        press(&mut menu, Escape);
        assert!(matches!(menu.page(), Some(Page::Lobby(_))));
        assert_eq!(menu.settings.music, 50);
    }
}

#[test]
fn fast_volume_drags_start_on_the_pressed_part_even_between_frames() {
    let mut menu = menus();
    menu.open("setup/create/1/1/lan");
    click(&mut menu, 666, 271);
    for (from, to, effects) in [(495., 569., 85), (382., 615., 84), (615., 382., 85)] {
        let mut input = Input::default();
        input.mouse = (from, 283.);
        input.button(true);
        input.mouse = (to, 283.);
        input.button(false);
        menu.update(&input);
        assert_eq!(menu.settings.effects, effects);
        assert_eq!(menu.volume_preview(), None);
    }
}

#[test]
fn volume_balance_follows_the_drag_outside_the_window_and_saves() {
    let mut menu = menus();
    menu.open("setup/create/1/1/lan");
    click(&mut menu, 666, 271);
    let mut input = Input::default();
    input.mouse = (495., 283.);
    input.button(true);
    menu.update(&input);
    assert_eq!(menu.settings.effects, 50);
    input.reset();
    input.mouse = (569., 283.);
    menu.update(&input);
    assert_eq!((menu.settings.music, menu.settings.effects), (15, 85));
    input.mouse = (800., 100.);
    input.button(false);
    menu.update(&input);
    assert_eq!(menu.volume_preview(), None);
    assert_eq!((menu.settings.music, menu.settings.effects), (0, 100));
    assert!(matches!(
        press(&mut menu, KeyCode::Enter),
        Some(MenuAction::ApplySettings)
    ));
    assert_eq!(menu.settings.effects, 100);
}

#[test]
fn scrolling_the_catalog_keeps_the_selection_until_a_visible_row_is_pressed() {
    let mut menu = Menus::new(Settings::default(), community_catalog(760));
    menu.open("setup/create/1/1/lan");
    assert_eq!(menu.selected_round().level, 1);
    let mut input = Input::default();
    input.mouse = (450., 338.);
    input.button(true);
    menu.update_at(&input, 100);
    input.reset();
    input.mouse = (620., 580.);
    menu.update_at(&input, 120);
    input.button(false);
    menu.update_at(&input, 140);
    assert_eq!(menu.level_top, menu.level_list().bottom());
    assert_eq!(menu.selected_round().level, 1);
    click(&mut menu, 350, 467);
    assert_eq!(menu.selected_round().level, 760);
    click(&mut menu, 437, 479);
    assert_eq!(menu.level_left, 1);
    click(&mut menu, 450, 327);
    assert_eq!(menu.level_top, menu.level_list().bottom() - 1);
    assert_eq!(menu.selected_round().level, 760);
    input = Input::default();
    input.key(KeyCode::ControlLeft, true);
    input.key(KeyCode::ArrowUp, true);
    menu.update(&input);
    assert_eq!(menu.level_top, menu.level_list().bottom() - 21);
    press(&mut menu, KeyCode::Home);
    assert_eq!(menu.selected_round().level, 1);
    assert_eq!(menu.settings.level, 1);
    assert_eq!(menu.level_top, 0);
}

#[test]
fn disappearing_lan_scrollbar_releases_capture_without_joining() {
    let mut menu = menus();
    menu.open("setup/join/4/1/lan");
    press(&mut menu, KeyCode::Enter);
    let game = |port| LanGame {
        instance: (port as u128).to_be_bytes(),
        address: ([192, 168, 0, 9], port).into(),
        name: "Aréna".into(),
        players: 2,
        capacity: 4,
    };
    menu.set_lan_games((3400..3416).map(game).collect());
    let mut input = Input::default();
    input.mouse = (605., 348.);
    input.button(true);
    menu.update_at(&input, 10);
    assert_eq!(menu.game_top, 1);
    input.reset();
    menu.set_lan_games(vec![game(3456)]);
    menu.update_at(&input, 400);
    assert_eq!(menu.game_top, 0);
    assert!(menu.press.is_none());
    input.mouse = (408., 390.);
    input.button(false);
    assert!(menu.update_at(&input, 440).is_none());
    assert!(menu.browsing_lan());
}

#[test]
fn pending_local_and_hosted_launch_follow_an_updated_map_but_join_and_replay_stay_exact() {
    let levels = community_catalog(3);
    let revision = LevelDescriptor {
        key: 10,
        version: 2,
        title: "Lepší aréna".into(),
        ..levels[0].clone()
    };
    let change = || crate::library::MapChange {
        old: 1,
        retained: true,
        replacement: Some(revision.clone()),
    };
    for (route, host) in [
        ("setup/create/1/1/lan", false),
        ("setup/create/2/1/lan", true),
    ] {
        let mut settings = Settings::default();
        settings.room = "ROOM".into();
        settings.select_level(&levels[0]);
        let mut menu = Menus::new(settings, levels.clone());
        assert!(menu.open(route));
        let mut start = menu.start().unwrap();
        assert_eq!(matches!(start, MenuAction::Host(_)), host);
        assert!(menu.action_still_selected(&start));
        menu.replace_map(change(), Some(&mut start));
        assert!(menu.action_still_selected(&start));
        let (MenuAction::StartLocal(setup) | MenuAction::Host(setup)) = start else {
            panic!()
        };
        assert_eq!(setup.level, 10);
        assert!(menu.installed_maps().any(|key| key == 1));
        let mut join = setup;
        join.level = 1;
        for mut action in [
            MenuAction::Join(join),
            MenuAction::Replay,
            MenuAction::StartRoom {
                map_key: 1,
                revision: 3,
            },
        ] {
            let mut menu = Menus::new(Settings::default(), levels.clone());
            menu.replace_map(change(), Some(&mut action));
            match action {
                MenuAction::Join(setup) => assert_eq!(setup.level, 1),
                MenuAction::Replay
                | MenuAction::StartRoom {
                    map_key: 1,
                    revision: 3,
                } => {}
                _ => panic!(),
            }
        }
    }
}

#[test]
fn unrelated_map_downgrade_and_key_collision_cannot_redirect_a_pending_start() {
    let levels = community_catalog(3);
    for replacement in [
        None,
        Some(levels[1].clone()),
        Some(LevelDescriptor {
            key: 4,
            version: 0,
            ..levels[0].clone()
        }),
        Some(LevelDescriptor {
            key: 2,
            version: 2,
            ..levels[0].clone()
        }),
    ] {
        let mut menu = Menus::new(Settings::default(), levels.clone());
        assert!(menu.open("setup/create/1/1/lan"));
        let mut start = menu.start().unwrap();
        let change = crate::library::MapChange {
            old: 1,
            retained: false,
            replacement,
        };
        menu.replace_map(change, Some(&mut start));
        let MenuAction::StartLocal(setup) = start else {
            panic!()
        };
        assert_eq!(setup.level, 1);
        assert!(!menu.installed_maps().any(|key| key == 1));
        assert_eq!(
            menu.levels.iter().find(|map| map.key == 2),
            Some(&levels[1])
        );
    }
}

#[test]
fn delayed_preview_cannot_move_a_new_selection_or_restart_a_cancelled_launch() {
    let levels = community_catalog(3);
    let mut menu = Menus::new(Settings::default(), levels.clone());
    assert!(menu.open("setup/create/1/1/lan"));
    let start = menu.start().unwrap();
    menu.select_level(1);
    assert!(!menu.action_still_selected(&start));
    let revision = LevelDescriptor {
        key: 4,
        version: 2,
        ..levels[0].clone()
    };
    let change = crate::library::MapChange {
        old: 1,
        retained: false,
        replacement: Some(revision),
    };
    menu.replace_map(change, None);
    assert_eq!(menu.requested_preview(), Some(2));
    let start = menu.start().unwrap();
    assert!(menu.action_still_selected(&start));
    menu.close();
    assert!(!menu.action_still_selected(&start));
    assert!(!menu.action_still_selected(&MenuAction::Replay));
}

#[test]
fn changed_map_replaces_the_selected_preview_and_search_entry_once() {
    let change = |old, replacement| crate::library::MapChange {
        old,
        retained: false,
        replacement,
    };
    let levels = community_catalog(760);
    let other = levels[6].clone();
    let mut settings = Settings::default();
    settings.select_level(&levels[759]);
    let updated = LevelDescriptor {
        key: 761,
        version: 2,
        title: "Nová aréna".into(),
        ..levels[759].clone()
    };
    let mut menu = Menus::new(settings, levels);
    menu.open("setup/create/1/1/lan");
    menu.set_level_preview(760, None);
    menu.replace_map(change(760, Some(updated)), None);
    assert_eq!(menu.settings.level, 761);
    assert_eq!(menu.requested_preview(), Some(761));
    assert!(!menu.unavailable_images.contains(&760));
    menu.search = "NOVÁ".into();
    menu.filter_levels();
    assert_eq!(menu.visible_levels.len(), 1);
    assert_eq!(menu.levels[menu.visible_levels[0]].key, 761);
    menu.search.clear();
    menu.replace_map(change(761, Some(other)), None);
    assert_eq!(menu.requested_preview(), Some(7));
    assert_eq!(menu.visible_levels.len(), 759);
    menu.replace_map(change(7, None), None);
    assert_eq!(menu.visible_levels.len(), 758);
    assert!(menu
        .installed_maps()
        .all(|key| ![7, 760, 761].contains(&key)));
    assert_eq!(menu.search_titles.len(), menu.previews.len());
    assert_eq!(menu.levels.len(), menu.previews.len());
}

#[test]
fn repeated_backspace_refreshes_the_map_search_on_each_edit() {
    let mut menu = Menus::new(Settings::default(), community_catalog(50));
    menu.open("setup/create/1/1/lan");
    click(&mut menu, 324, 302);
    type_text(&mut menu, "Aréna 32x");
    assert!(menu.visible_levels.is_empty());
    let mut input = Input::default();
    input.key(KeyCode::Backspace, true);
    menu.update(&input);
    assert_eq!(menu.visible_levels.len(), 1);
    input.reset();
    input.edit_keys.push(KeyCode::Backspace);
    menu.update(&input);
    assert_eq!(menu.search, "Aréna 3");
    assert_eq!(menu.visible_levels.len(), 11);
}

#[test]
fn large_catalog_search_and_paging_launch_the_visible_map() {
    let mut menu = Menus::new(Settings::default(), community_catalog(760));
    menu.open("setup/create/1/1/lan");
    press(&mut menu, KeyCode::End);
    assert_eq!(menu.requested_preview(), Some(760));
    menu.set_level_preview(760, None);
    assert_eq!(menu.requested_preview(), None);
    press(&mut menu, KeyCode::PageUp);
    assert_eq!(menu.requested_preview(), Some(751));
    press(&mut menu, KeyCode::PageDown);
    assert_eq!(menu.requested_preview(), None);
    press(&mut menu, KeyCode::Home);
    assert_eq!(menu.requested_preview(), Some(1));
    click(&mut menu, 324, 302);
    type_text(&mut menu, "Není zde");
    assert!(menu.requested_preview().is_none());
    assert!(click(&mut menu, 310, 523).is_none());
    click(&mut menu, 324, 302);
    type_text(&mut menu, "ARÉNA 132");
    assert!(menu.requested_preview().is_none());
    press(&mut menu, KeyCode::Enter);
    assert_eq!(menu.requested_preview(), Some(132));
    let Some(MenuAction::StartLocal(setup)) = press(&mut menu, KeyCode::Enter) else {
        panic!()
    };
    assert_eq!(setup.level, 132);
}

#[test]
fn browser_lan_join_takes_an_address_and_network_hosting_takes_a_room() {
    let mut menu = menus();
    let direct = Lobby::parse("setup/join/4/1/lan", true).unwrap();
    menu.push(Page::Lobby(direct));
    assert!(!menu.browsing_lan());
    click(&mut menu, 300, 460);
    type_text(&mut menu, "wss://host.test/play?region=cz");
    let Some(MenuAction::Join(setup)) = click(&mut menu, 290, 530) else {
        panic!()
    };
    assert_eq!(setup.network, Network::Lan);
    assert_eq!(setup.address, "wss://host.test/play?region=cz");
    menu.close();
    let room = Lobby::parse("setup/create/4/1/lan", true).unwrap();
    menu.push(Page::Lobby(room));
    assert!(press(&mut menu, KeyCode::Enter).is_none());
    click(&mut menu, 500, 330);
    type_text(&mut menu, "ws://localhost:34570");
    click(&mut menu, 500, 390);
    type_text(&mut menu, "periny-5");
    let Some(MenuAction::Host(setup)) = click(&mut menu, 290, 530) else {
        panic!()
    };
    assert_eq!(setup.network, Network::Internet);
    assert_eq!(setup.address, "ws://localhost:34570");
    assert_eq!(setup.room, "periny-5");
    let local = Lobby::parse("setup/create/2/2/lan", true).unwrap();
    assert_eq!(local.network, Network::Local);
}

#[test]
fn gateway_and_room_editors_accept_the_default_action_from_the_keyboard() {
    use crate::input::keyboard::ob_text_edit;

    let mut menu = menus();
    menu.push(Page::Lobby(
        Lobby::parse("setup/join/4/1/lan", true).unwrap(),
    ));
    click(&mut menu, 300, 460);
    ob_text_edit("insert", "wss://host.test/play");
    ob_text_edit("Enter", "");
    let Some(MenuAction::Join(setup)) = menu.update(&Input::default()) else {
        panic!()
    };
    assert_eq!(setup.address, "wss://host.test/play");
    menu.close();
    menu.push(Page::Lobby(
        Lobby::parse("setup/create/4/1/internet", true).unwrap(),
    ));
    click(&mut menu, 500, 330);
    type_text(&mut menu, "ws://localhost:34570");
    click(&mut menu, 500, 390);
    type_text(&mut menu, "periny-5");
    let Some(MenuAction::Host(setup)) = press(&mut menu, KeyCode::NumpadEnter) else {
        panic!()
    };
    assert_eq!(setup.room, "periny-5");
}

#[test]
fn lan_addresses_validate_before_setup_and_dismiss_without_saving() {
    use KeyCode::*;
    let mut menu = menus();
    let original = menu.settings.lan_address.clone();
    menu.open("setup/join/3/2/lan");
    type_text(&mut menu, "192.168.0.44");
    press(&mut menu, Escape);
    assert!(!menu.active());
    assert_eq!(menu.settings.lan_address, original);
    menu.open("setup/join/3/2/lan");
    assert!(menu.lan_query.is_empty());
    type_text(&mut menu, "127.0.0.1:0");
    press(&mut menu, Enter);
    assert!(matches!(menu.page(), Some(Page::LanAddress(_))));
    assert_eq!(menu.text_input_mode(), Some("url"));
    assert!(!menu.message.is_empty());
    replace_text(&mut menu, "[::1]:4000");
    press(&mut menu, Enter);
    assert_eq!(menu.text_input_mode(), None);
    assert!(!menu.browsing_lan());
    let Some(MenuAction::Join(setup)) = press(&mut menu, Enter) else {
        panic!()
    };
    assert_eq!(setup.address, "[::1]:4000");
    assert_eq!(setup.players.len(), 2);
    menu.connect("arena.test".into());
    let Some(MenuAction::Join(direct)) = press(&mut menu, Enter) else {
        panic!()
    };
    assert_eq!(
        direct.address,
        format!("arena.test:{}", bulanci_core::transport::DEFAULT_PORT)
    );
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn lan_addresses_preserve_the_ipv6_interface_through_the_join_dialog() {
    let port = bulanci_core::transport::DEFAULT_PORT;
    for (address, expected) in [
        ("[fe80::a%2]:4000", "[fe80::a%2]:4000".into()),
        ("fe80::a%12", format!("[fe80::a%12]:{port}")),
        ("[fe80::a%7]", format!("[fe80::a%7]:{port}")),
        ("[::1]", format!("[::1]:{port}")),
    ] {
        let mut menu = menus();
        menu.open("setup/join/4/1/lan");
        type_text(&mut menu, address);
        assert_eq!(menu.lan_query, address);
        press(&mut menu, KeyCode::Enter);
        let Some(MenuAction::Join(setup)) = press(&mut menu, KeyCode::Enter) else {
            panic!("join failed for {address}");
        };
        assert_eq!(setup.address, expected);
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn lan_selection_follows_the_session_and_cancels_connect_when_its_address_is_reused() {
    let mut menu = menus();
    menu.open("setup/join/4/1/lan");
    press(&mut menu, KeyCode::Enter);
    let game = |id, port| LanGame {
        instance: [id; 16],
        address: ([192, 168, 0, 9], port).into(),
        name: "Aréna".into(),
        players: 2,
        capacity: 4,
    };
    menu.set_lan_games(vec![game(1, 3400), game(2, 4500)]);
    press(&mut menu, KeyCode::ArrowDown);
    menu.set_lan_games(vec![game(3, 4500), game(2, 3500), game(1, 3400)]);
    assert_eq!(menu.selected_lan_address(), Some(game(2, 3500).address));
    let mut input = Input::default();
    input.mouse = (416., 390.);
    input.button(true);
    menu.update(&input);
    let replacement = game(4, 3500);
    menu.set_lan_games(vec![game(1, 3400), replacement.clone(), game(3, 4500)]);
    input.reset();
    input.button(false);
    assert!(menu.update(&input).is_none());
    assert!(menu.browsing_lan());
    assert!(!menu.enabled(Target::Start));
    click(&mut menu, 335, 252);
    press(&mut menu, KeyCode::Enter);
    let Some(MenuAction::Join(setup)) = press(&mut menu, KeyCode::Enter) else {
        panic!()
    };
    assert_eq!(setup.address, replacement.address.to_string());
    assert_eq!(
        menu.lan_session(replacement.address),
        Some(replacement.instance)
    );
    menu.connect(replacement.address.to_string());
    assert_eq!(menu.lan_session(replacement.address), None);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn a_missing_lan_room_keeps_its_identity_across_other_hosts_refreshes() {
    let mut menu = menus();
    menu.open("setup/join/4/2/lan");
    press(&mut menu, KeyCode::Enter);
    let game = |id, port| LanGame {
        instance: [id; 16],
        address: ([192, 168, 0, 9], port).into(),
        name: "Aréna".into(),
        players: 2,
        capacity: 4,
    };
    let mut first = game(1, 3400);
    let mut selected = game(2, 4500);
    menu.set_lan_games(vec![first.clone(), selected.clone()]);
    press(&mut menu, KeyCode::ArrowDown);
    assert_eq!(menu.selected_lan_address(), Some(selected.address));
    menu.set_lan_games(vec![first.clone()]);
    assert!(!menu.enabled(Target::Start));
    first.players = 1;
    menu.set_lan_games(vec![first.clone(), game(3, 4500)]);
    assert!(!menu.enabled(Target::Start));
    press(&mut menu, KeyCode::Enter);
    assert!(menu.browsing_lan());
    selected.address = "[fe80::a%3]:4000".parse().unwrap();
    menu.set_lan_games(vec![first, game(3, 4500), selected.clone()]);
    assert_eq!(menu.selected_lan_address(), Some(selected.address));
    press(&mut menu, KeyCode::Enter);
    let Some(MenuAction::Join(setup)) = press(&mut menu, KeyCode::Enter) else {
        panic!()
    };
    assert_eq!(setup.address, selected.address.to_string());
    assert_eq!(menu.lan_session(selected.address), Some(selected.instance));
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn lan_player_setup_tracks_the_original_session_while_editing_split_names() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/join/4/2/lan");
    press(&mut menu, Enter);
    let mut selected = LanGame {
        instance: [11; 16],
        address: ([192, 168, 1, 21], 34567).into(),
        name: "Aréna".into(),
        players: 2,
        capacity: 4,
    };
    menu.set_lan_games(vec![selected.clone()]);
    press(&mut menu, Enter);
    assert!(!menu.browsing_lan());
    assert!(menu.discovering_lan());
    click(&mut menu, 285, 195);
    replace_text(&mut menu, "Zora");
    press(&mut menu, ArrowLeft);
    press(&mut menu, F1);
    let replacement = LanGame {
        instance: [22; 16],
        ..selected.clone()
    };
    selected.address = "[fe80::a%3]:4000".parse().unwrap();
    selected.players = 3;
    menu.set_lan_games(vec![replacement.clone(), selected.clone()]);
    press(&mut menu, Escape);
    assert!(menu.lan_unavailable());
    assert!(!menu.enabled(Target::Start));
    type_text(&mut menu, "k");
    assert!(press(&mut menu, Enter).is_none());
    assert!(menu.discovering_lan());
    selected.players = 2;
    menu.set_lan_games(vec![replacement.clone(), selected.clone()]);
    assert!(menu.enabled(Target::Start));
    assert_eq!(menu.settings.lan_address, selected.address.to_string());
    let Some(MenuAction::Join(setup)) = press(&mut menu, Enter) else {
        panic!()
    };
    assert_eq!(setup.players[0].name, "Zorka");
    assert_eq!(setup.address, selected.address.to_string());
    assert_eq!(menu.lan_session(selected.address), Some(selected.instance));
    assert_eq!(menu.lan_session(replacement.address), None);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn a_manual_lan_address_takes_over_from_discovery_during_player_setup() {
    use KeyCode::*;
    let mut menu = menus();
    menu.open("setup/join/4/1/lan");
    press(&mut menu, Enter);
    let mut game = LanGame {
        instance: [11; 16],
        address: "[fe80::1234%3]:34567".parse().unwrap(),
        name: "Aréna".into(),
        players: 1,
        capacity: 4,
    };
    menu.set_lan_games(vec![game.clone()]);
    press(&mut menu, Enter);
    click(&mut menu, 295, 330);
    press(&mut menu, End);
    game.address = ([10, 0, 0, 2], 4000).into();
    menu.set_lan_games(vec![game.clone()]);
    assert_eq!(menu.entry.cursor, menu.settings.lan_address.len());
    assert!(menu.discovering_lan());
    replace_text(&mut menu, "arena.local:4200");
    assert!(!menu.discovering_lan());
    menu.set_lan_games(vec![game.clone()]);
    let Some(MenuAction::Join(setup)) = press(&mut menu, Enter) else {
        panic!()
    };
    assert_eq!(setup.address, "arena.local:4200");
    assert_eq!(menu.lan_session(game.address), None);
}

#[test]
fn a_departed_server_cannot_be_joined_by_releasing_the_connect_button() {
    let mut menu = menus();
    menu.open("setup/join/4/1/lan");
    press(&mut menu, KeyCode::Enter);
    let game = |port| LanGame {
        instance: (port as u128).to_be_bytes(),
        address: ([192, 168, 0, 9], port).into(),
        name: "Aréna".into(),
        players: 2,
        capacity: 4,
    };
    menu.set_lan_games(vec![game(3400), game(4500)]);
    click(&mut menu, 335, 252);
    assert_eq!(menu.selected_lan_address(), Some(game(4500).address));
    let mut input = Input::default();
    input.mouse = (416., 390.);
    input.button(true);
    menu.update(&input);
    menu.set_lan_games(vec![game(3400)]);
    input.reset();
    input.button(false);
    assert!(menu.update(&input).is_none());
    assert!(menu.browsing_lan());
    assert!(!menu.enabled(Target::Start));
    assert!(press(&mut menu, KeyCode::Enter).is_none());
    click(&mut menu, 335, 238);
    assert!(menu.enabled(Target::Start));
    click(&mut menu, 416, 390);
    assert_eq!(menu.settings.lan_address, "192.168.0.9:3400");
}

#[test]
fn discovery_selection_is_stable_and_internet_requires_a_room() {
    let mut menu = menus();
    assert!(menu.open("setup/join/1/2/lan"));
    assert!(!menu.browsing_lan());
    assert_eq!(menu.text_input_mode(), Some("url"));
    assert!(menu.lan_query.is_empty());
    assert!(click(&mut menu, 395, 349).is_none());
    assert!(menu.browsing_lan());
    assert!(!menu.enabled(Target::Start));
    let game = |port| LanGame {
        instance: (port as u128).to_be_bytes(),
        address: ([192, 168, 0, 9], port).into(),
        name: "Aréna".into(),
        players: 2,
        capacity: 4,
    };
    menu.set_lan_games(vec![game(4000), game(3400)]);
    assert_eq!(menu.selected_lan_address(), Some(game(3400).address));
    press(&mut menu, KeyCode::ArrowDown);
    let mut full = game(3456);
    full.players = 3;
    menu.set_lan_games(vec![game(3400), full, game(4000)]);
    assert_eq!(menu.games.len(), 2);
    assert_eq!(menu.selected_lan_address(), Some(game(4000).address));
    assert!(press(&mut menu, KeyCode::Enter).is_none());
    assert!(!menu.browsing_lan());
    assert_eq!(menu.lobby().unwrap().local, 2);
    let Some(MenuAction::Join(setup)) = press(&mut menu, KeyCode::Enter) else {
        panic!()
    };
    assert_eq!(setup.network, Network::Lan);
    assert_eq!(setup.address, "192.168.0.9:4000");
    assert_eq!(setup.players.len(), 2);
    menu.waiting(vec!["Bulík".into()], 4);
    menu.waiting(vec!["Bulík".into(), "Uzlík".into()], 4);
    assert!(matches!(
        press(&mut menu, KeyCode::Escape),
        Some(MenuAction::LeaveMatch)
    ));
    assert!(!menu.active());
    menu.open("setup/create/4/2/internet");
    assert!(press(&mut menu, KeyCode::Enter).is_none());
    click(&mut menu, 515, 328);
    type_text(&mut menu, "arena.test");
    click(&mut menu, 515, 391);
    type_text(&mut menu, "periny-3");
    let Some(MenuAction::Host(setup)) = click(&mut menu, 294, 532) else {
        panic!()
    };
    assert_eq!(setup.network, Network::Internet);
    assert_eq!(setup.address, "arena.test:34569");
    assert_eq!(setup.room, "periny-3");
    assert_eq!(setup.total, 4);
}

#[test]
fn history_tab_stops_are_distinct_even_with_shared_destinations() {
    let mut menu = menus();
    menu.open("history");
    press(&mut menu, KeyCode::Home);
    press(&mut menu, KeyCode::ArrowRight);
    assert_eq!(menu.settings.history_page, 1);
    for _ in 0..5 {
        press(&mut menu, KeyCode::Tab);
    }
    press(&mut menu, KeyCode::Enter);
    assert!(!menu.active());
    menu.open("history");
    press(&mut menu, KeyCode::Home);
    press(&mut menu, KeyCode::Tab);
    press(&mut menu, KeyCode::Enter);
    assert_eq!(menu.settings.history_page, 1);
}

#[test]
fn dragging_across_pause_buttons_between_frames_does_not_leave_the_match() {
    let mut menu = menus();
    menu.pause();
    let mut input = Input::default();
    input.mouse = (290., 317.);
    input.button(true);
    input.mouse = (490., 317.);
    input.button(false);
    assert!(menu.update_at(&input, 250).is_none());
    assert_eq!(menu.page(), Some(Page::Pause));
    assert_eq!(menu.press, None);
    input.reset();
    input.button(true);
    input.button(false);
    assert!(matches!(
        menu.update_at(&input, 500),
        Some(MenuAction::EndRound)
    ));
}

#[test]
fn focus_loss_cancels_the_pressed_button_before_a_new_click() {
    use crate::gfx::Rect;
    use winit::event::WindowEvent;

    let mut menu = menus();
    menu.pause();
    let mut input = Input::default();
    input.mouse = (490., 317.);
    input.button(true);
    assert!(menu.update(&input).is_none());
    assert_eq!(menu.press, Some(Target::Leave));
    input.reset();
    input.handle(&WindowEvent::Focused(false), Rect::default());
    input.handle(&WindowEvent::Focused(true), Rect::default());
    input.mouse = (490., 317.);
    assert!(menu.update(&input).is_none());
    assert_eq!(menu.page(), Some(Page::Pause));
    assert_eq!(menu.press, None);
    assert!(matches!(
        click(&mut menu, 490, 317),
        Some(MenuAction::EndRound)
    ));
}

#[test]
fn bonus_keys_stay_reserved_when_rebinding_player_two() {
    use KeyCode::*;

    let mut menu = menus();
    assert!(menu.open("setup/create/2/2/lan"));
    click(&mut menu, 420, 230);
    click(&mut menu, 420, 310);
    let previous = menu.settings.players(2)[1].keys;
    for key in [F5, F6, F7, F8] {
        press(&mut menu, key);
        assert_eq!(menu.capture, Some(4));
        assert!(menu.message.contains(&format!("{key:?}")));
        assert_eq!(menu.settings.players(2)[1].keys, previous);
    }
    press(&mut menu, KeyZ);
    assert_eq!(menu.settings.players(2)[1].keys[4], KeyZ);
    press(&mut menu, F5);
    assert_eq!(menu.settings.players(2)[1].keys, previous);
}

#[test]
fn display_shortcuts_wait_for_key_capture_to_finish() {
    use KeyCode::*;

    let mut menu = menus();
    menu.open("setup/create/1/1/lan");
    click(&mut menu, 290, 230);
    click(&mut menu, 420, 310);
    let mut input = Input::default();
    input.key(F11, true);
    assert!(!menu.handle_display_shortcut(&mut input));
    menu.update(&input);
    assert!(!menu.settings.fullscreen);
    assert_eq!(menu.capture, Some(4));
    assert!(menu.message.contains("F11"));
    press(&mut menu, KeyZ);
    assert_eq!(menu.capture, None);
    assert_eq!(menu.settings.players(1)[0].keys[4], KeyZ);
    assert!(menu.handle_display_shortcut(&mut input));
    assert!(!input.just_pressed(F11));
    assert!(menu.settings.fullscreen);
    input.key(AltLeft, true);
    input.key(Enter, true);
    assert!(menu.handle_display_shortcut(&mut input));
    assert!(!input.just_pressed(Enter));
    assert!(!menu.settings.fullscreen);
}

#[test]
fn batched_alt_enter_never_confirms_the_focused_pause_button() {
    use KeyCode::*;

    for alt in [AltLeft, AltRight] {
        let mut menu = menus();
        menu.pause();
        press(&mut menu, Tab);
        press(&mut menu, ArrowRight);
        assert_eq!(menu.focus, Some(Target::Leave));
        let mut input = Input::default();
        input.key(alt, true);
        input.key(Enter, true);
        input.key(Enter, false);
        input.key(alt, false);
        assert!(menu.handle_display_shortcut(&mut input));
        assert!(!menu.handle_display_shortcut(&mut input));
        assert!(menu.update(&input).is_none());
        assert_eq!(menu.page(), Some(Page::Pause));
        assert_eq!(menu.focus, Some(Target::Leave));
    }
}

#[test]
fn pause_buttons_do_not_consume_fire_or_control_chords() {
    use KeyCode::*;

    let mut menu = menus();
    menu.pause();
    assert!(press(&mut menu, Space).is_none());
    press(&mut menu, Tab);
    assert!(press(&mut menu, Space).is_none());
    assert_eq!(menu.page(), Some(Page::Pause));
    let mut input = Input::default();
    input.key(ControlLeft, true);
    input.key(Enter, true);
    assert!(menu.update(&input).is_none());
    assert_eq!(menu.page(), Some(Page::Pause));
    press(&mut menu, ArrowRight);
    assert_eq!(menu.focus, Some(Target::Leave));
    assert!(press(&mut menu, Space).is_none());
    assert_eq!(menu.page(), Some(Page::Pause));
}

#[test]
fn pause_reopens_at_the_last_active_button() {
    use KeyCode::*;

    let mut menu = menus();
    menu.pause();
    press(&mut menu, Tab);
    assert!(matches!(press(&mut menu, Escape), Some(MenuAction::Resume)));
    menu.pause();
    assert_eq!(menu.focus, Some(Target::Options));
    press(&mut menu, Enter);
    assert_eq!(menu.page(), Some(Page::Settings));
    press(&mut menu, Escape);
    press(&mut menu, Tab);
    assert!(matches!(press(&mut menu, Escape), Some(MenuAction::Resume)));
    menu.pause();
    assert_eq!(menu.focus, Some(Target::Leave));
    menu.begin_round();
    menu.pause();
    assert_eq!(menu.focus, Some(Target::Resume));
}

#[test]
fn score_window_ignores_system_keys_while_return_still_dismisses_it() {
    use KeyCode::*;
    let mut menu = menus();
    menu.score(scores(2));
    for (modifier, key) in [
        (AltLeft, Tab),
        (AltRight, Escape),
        (AltLeft, Enter),
        (AltRight, NumpadEnter),
    ] {
        let mut input = Input::default();
        input.key(modifier, true);
        input.key(key, true);
        assert!(menu.update(&input).is_none());
        assert_eq!(menu.page(), Some(Page::Scores));
        assert!(menu.focus.is_none());
    }
    let mut input = Input::default();
    input.key(ControlLeft, true);
    input.key(Enter, true);
    assert!(matches!(menu.update(&input), Some(MenuAction::LeaveMatch)));
}

#[test]
fn keyboard_rematch_can_be_requested_without_leaving_the_scoreboard() {
    let mut menu = menus();
    menu.score(scores(2));
    press(&mut menu, KeyCode::Tab);
    assert_eq!(menu.focus, Some(Target::Restart));
    assert!(matches!(
        press(&mut menu, KeyCode::Enter),
        Some(MenuAction::Restart)
    ));
}

#[test]
fn history_settings_and_pause_restore_the_parent_screen() {
    let mut menu = menus();
    menu.open("history");
    assert_eq!(menu.history.len(), 3);
    assert!(matches!(&menu.history[0][0], history::Item::Text { text, .. } if text == "Bulánek"));
    assert_eq!(
        menu.history[1]
            .iter()
            .filter(|item| matches!(item, history::Item::Movie(_)))
            .count(),
        2
    );
    press(&mut menu, KeyCode::End);
    assert_eq!(menu.settings.history_page, 2);
    click(&mut menu, 291, 522);
    assert_eq!(menu.settings.history_page, 1);
    press(&mut menu, KeyCode::Escape);
    menu.pause();
    click(&mut menu, 405, 319);
    click(&mut menu, 516, 278);
    assert_eq!((menu.settings.music, menu.settings.effects), (49, 51));
    press(&mut menu, KeyCode::Escape);
    assert_eq!(menu.settings.music, 50);
    assert_eq!(menu.page(), Some(Page::Pause));
    assert!(matches!(
        press(&mut menu, KeyCode::Escape),
        Some(MenuAction::Resume)
    ));
}

#[test]
fn chat_keeps_the_selected_network_player_and_does_not_activate_a_dialog_button() {
    let mut menu = menus();
    menu.chat.set_players(vec![(1, 0), (3, 2)]);
    menu.waiting(vec!["Bulík".into(), "Uzlík".into()], 4);
    press(&mut menu, KeyCode::Tab);
    assert_eq!(menu.focus, Some(Target::Chat));
    type_text(&mut menu, "Připraven");
    assert!(matches!(press(&mut menu, KeyCode::Enter),
        Some(MenuAction::SendChat { slot: 1, text }) if text == "Připraven"));
    assert_eq!(menu.focus, Some(Target::Chat));
    assert!(press(&mut menu, KeyCode::Enter).is_none());
    press(&mut menu, KeyCode::Tab);
    assert_eq!(menu.focus, Some(Target::Leave));
    click(&mut menu, 665, 377);
    type_text(&mut menu, "Ahoj");
    assert!(matches!(press(&mut menu, KeyCode::NumpadEnter),
        Some(MenuAction::SendChat { slot: 3, text }) if text == "Ahoj"));
    assert!(matches!(
        press(&mut menu, KeyCode::Escape),
        Some(MenuAction::LeaveMatch)
    ));
    menu.sync_network_pause(1 << 1, &[1, 3]);
    click(&mut menu, 366, 382);
    type_text(&mut menu, "Pokračujeme?");
    assert!(matches!(press(&mut menu, KeyCode::Enter),
        Some(MenuAction::SendChat { slot: 3, text }) if text == "Pokračujeme?"));
    assert!(matches!(
        press(&mut menu, KeyCode::Escape),
        Some(MenuAction::NetworkPause(false))
    ));
    menu.sync_network_pause(1 << 2, &[1, 3]);
    assert!(matches!(
        click(&mut menu, 282, 414),
        Some(MenuAction::NetworkPause(true))
    ));
    assert_eq!(menu.page(), Some(Page::Pause));
    menu.sync_network_pause(0, &[1, 3]);
    menu.set_network_chat(None);
    assert!(!menu.active());
    assert!(!menu.chat.enabled());
}

#[test]
fn remote_pause_survives_local_resume_and_temporarily_holds_settings() {
    let mut menu = menus();
    menu.sync_network_pause(1, &[1, 2]);
    assert_eq!(menu.page(), Some(Page::Pause));
    assert!(press(&mut menu, KeyCode::Escape).is_none());
    assert_eq!(menu.page(), Some(Page::Pause));
    assert!(matches!(
        click(&mut menu, 305, 316),
        Some(MenuAction::NetworkPause(true))
    ));
    menu.sync_network_pause(0b101, &[1, 2]);
    assert!(matches!(
        click(&mut menu, 305, 316),
        Some(MenuAction::NetworkPause(false))
    ));
    assert_eq!(menu.page(), Some(Page::Pause));
    menu.sync_network_pause(1, &[1, 2]);
    assert_eq!(menu.page(), Some(Page::Pause));
    assert!(matches!(
        click(&mut menu, 405, 319),
        Some(MenuAction::NetworkPause(true))
    ));
    menu.sync_network_pause(0b011, &[1, 2]);
    assert_eq!(menu.page(), Some(Page::Settings));
    click(&mut menu, 516, 278);
    assert_eq!((menu.settings.music, menu.settings.effects), (49, 51));
    assert!(matches!(
        press(&mut menu, KeyCode::Escape),
        Some(MenuAction::NetworkPause(false))
    ));
    assert_eq!(menu.settings.music, 50);
    assert_eq!(menu.page(), Some(Page::Pause));
    menu.sync_network_pause(0, &[1, 2]);
    assert!(!menu.active());
    menu.pause();
    menu.sync_network_pause(0, &[0]);
    assert_eq!(menu.page(), Some(Page::Pause));
    menu.sync_network_pause(1, &[0]);
    assert!(matches!(
        press(&mut menu, KeyCode::Escape),
        Some(MenuAction::NetworkPause(false))
    ));
    menu.sync_network_pause(0, &[0]);
    assert!(!menu.active());
}

fn scores(count: usize) -> Vec<ScoreRow> {
    let players = ["Bulík", "Uzlík", "Mazlík", "Kapslík"]
        .into_iter()
        .take(count)
        .enumerate()
        .map(|(i, name)| bulanci_core::Player {
            id: i as u8,
            name: name.into(),
            color: [0, 7, 4, 6][i],
            kills: 18 + i as i32,
            deaths: 4,
            score: 14 + i as i32,
            kills_by_victim: std::array::from_fn(|j| {
                if j < count && i != j {
                    1 + j as u32
                } else {
                    0
                }
            }),
            ..Default::default()
        })
        .collect();
    ScoreRow::from_world(&bulanci_core::WorldState {
        players,
        ..Default::default()
    })
}

#[test]
fn training_records_follow_the_played_map_even_if_the_selection_changes() {
    let mut menu = menus();
    let played = menu
        .levels
        .iter()
        .find(|map| map.key != menu.settings.level)
        .unwrap()
        .clone();
    let mut world = WorldState {
        level_id: played.key,
        players: vec![bulanci_core::Player {
            name: "Kulička".into(),
            kills: 16,
            ..Default::default()
        }],
        ..Default::default()
    };
    world.round.rules = bulanci_core::RoundRules::training();
    menu.score_match(&world, Default::default());
    assert_eq!(menu.score_level.as_ref(), Some(&played.guid));
    let board = &menu.settings.records[&played.guid];
    assert_eq!(board[menu.record_index.unwrap()].name, "Kulička");
}

pub(super) fn network_departure() -> anyhow::Result<(WorldState, WorldState)> {
    use bulanci_core::lockstep::{Authority, Command, MatchConfig, RosterEntry};

    let config = MatchConfig {
        networked: true,
        ..Default::default()
    };
    let roster = ["Bulík", "Uzlík"]
        .into_iter()
        .enumerate()
        .map(|(id, name)| RosterEntry {
            id: id as u8,
            name: name.into(),
            team: id as u8,
        })
        .collect();
    let simulation = config.simulation()?;
    let mut host = Authority::new(config, simulation, roster)?;
    host.schedule(1, Command::Start)?;
    host.advance()?;
    let initial = host.world().clone();
    host.schedule(2, Command::Leave(0))?;
    host.schedule(2, Command::End)?;
    host.advance()?;
    Ok((initial, host.world().clone()))
}

#[test]
fn a_network_survivor_never_replaces_a_training_record() -> anyhow::Result<()> {
    let mut menu = menus();
    menu.score(scores(1));
    let records = serde_json::to_value(&menu.settings.records)?;
    let (_, survivor) = network_departure()?;
    assert_eq!(survivor.round.winner, Some(1));
    menu.score_match(&survivor, Default::default());
    assert_eq!(menu.scores.len(), 1);
    assert_eq!(menu.scores[0].name, "Uzlík");
    assert!(menu.score_level.is_none());
    assert!(menu.record_index.is_none());
    assert_eq!(serde_json::to_value(&menu.settings.records)?, records);
    Ok(())
}

#[test]
fn podium_keeps_victim_markers_after_departure_and_uses_current_colors_on_rematch() {
    let mut menu = menus();
    let mut world = WorldState::default();
    world.players = vec![bulanci_core::Player {
        id: 2,
        color: 3,
        kills: 4,
        score: 4,
        kills_by_victim: [1, 0, 0, 3],
        ..Default::default()
    }];
    menu.score_match(&world, [Some(1), None, Some(3), Some(7)]);
    assert_eq!(menu.scores.len(), 1);
    assert_eq!(menu.scores[0].tallies, [(1, 1), (7, 3)]);
    assert!(menu.score_level.is_none());
    world.players.push(bulanci_core::Player {
        id: 3,
        color: 6,
        ..Default::default()
    });
    menu.score_match(&world, [None, None, Some(3), Some(7)]);
    assert_eq!(menu.scores[0].tallies, [(6, 3)]);
}

#[test]
fn tied_scores_follow_the_podium_and_record_table_order() {
    let mut menu = menus();
    let mut tied = scores(2);
    for row in &mut tied {
        row.score = 0;
        row.kills = 0;
        row.deaths = 0;
        row.tallies.clear();
    }
    menu.score(tied.clone());
    assert_eq!(menu.scores[0].name, "Uzlík");
    tied.pop();
    menu.score(tied);
    let board = &menu.settings.records[menu.score_level.as_ref().unwrap()];
    assert_eq!(board[4].name, "Bulík");
    assert_eq!(board[5].name, "Terčík");
    let mut last = scores(1);
    last[0].name = "Kulička".into();
    last[0].kills = 9;
    last[0].deaths = 9;
    menu.score(last);
    assert!(menu.record_index.is_some());
    assert!(menu.settings.records[menu.score_level.as_ref().unwrap()]
        .iter()
        .any(|row| row.name == "Kulička"));
}

#[test]
fn empty_saved_board_still_starts_with_default_training_scores() {
    let mut settings = Settings::default();
    settings.records.insert("training".into(), Vec::new());
    let player = ScoreRow::record("Karel".into(), 0, 6);
    assert_eq!(settings.record("training", &player), None);
    let board = &settings.records["training"];
    assert_eq!(board.len(), 6);
    assert!(board[0].matches_record(&ScoreRow::record("Žezlík".into(), 30, 10)));
    assert!(board[5].matches_record(&ScoreRow::record("Cvalík".into(), 5, 10)));
}

#[test]
fn identical_training_scores_retain_the_new_runs_position() {
    let mut menu = menus();
    repeated_training_score(&mut menu);
    let board = &menu.settings.records[menu.score_level.as_ref().unwrap()];
    assert_eq!(
        (board[2].name.as_str(), board[3].name.as_str()),
        ("Karel", "Karel")
    );
    assert_eq!(menu.record_index, Some(3));
    assert!(board[2].matches_record(&board[3]));
}

pub(super) fn repeated_training_score(menu: &mut Menus) {
    let level = menu.settings.installed_level(&menu.levels).unwrap();
    let previous = [
        ("A", 50),
        ("B", 40),
        ("C", 30),
        ("Karel", 30),
        ("D", 20),
        ("E", 20),
    ]
    .into_iter()
    .map(|(name, kills)| ScoreRow::record(name.into(), kills, 0))
    .collect();
    menu.settings.records.insert(level.guid.clone(), previous);
    menu.score(vec![ScoreRow::record("Karel".into(), 30, 0)]);
}

#[test]
fn podium_tallies_follow_victim_ids_while_places_follow_elimination_order() {
    use bulanci_core::{Player, RoundMode, WorldState};
    let mut world = WorldState::default();
    world.round.rules.mode = RoundMode::DeathLimit;
    world.round.elimination_order = vec![2, 0];
    world.players = vec![
        Player {
            id: 2,
            color: 7,
            kills_by_victim: [4, 0, 0, 0],
            ..Default::default()
        },
        Player {
            id: 32,
            color: 4,
            ..Default::default()
        },
        Player {
            id: 0,
            color: 1,
            kills_by_victim: [0, 0, 5, 0],
            ..Default::default()
        },
    ];
    let mut menu = menus();
    menu.score(ScoreRow::from_world(&world));
    assert_eq!(menu.scores.len(), 2);
    assert_eq!(menu.scores[0].color, 1);
    assert_eq!(menu.scores[0].tallies, [(7, 5)]);
    assert_eq!(menu.scores[1].tallies, [(1, 4)]);
}

#[test]
fn rematch_votes_stay_on_the_podium_until_the_server_starts_the_next_round() {
    let mut menu = menus();
    menu.score(scores(3));
    menu.set_rematch_status(0, 3, false);
    assert!(menu.rematch.is_none());
    menu.set_rematch_status(1, 3, false);
    assert!(matches!(
        click(&mut menu, 347, 554),
        Some(MenuAction::Restart)
    ));
    menu.set_rematch_status(2, 3, true);
    assert!(press(&mut menu, KeyCode::Enter).is_none());
    assert!(click(&mut menu, 347, 554).is_none());
    assert_eq!(menu.page(), Some(Page::Scores));
    assert!(matches!(
        press(&mut menu, KeyCode::Escape),
        Some(MenuAction::LeaveMatch)
    ));
    assert!(menu.rematch.is_none());
    menu.score(scores(2));
    menu.set_rematch_status(1, 2, true);
    menu.close();
    assert!(menu.rematch.is_none());
}

#[test]
fn solo_records_are_ranked_per_level_and_survive_settings_reload() {
    let mut menu = menus();
    menu.score(scores(1));
    let payload = serde_json::to_vec(&menu.settings).unwrap();
    let settings: Settings = serde_json::from_slice(&payload).unwrap();
    let descriptor = menu
        .levels
        .iter()
        .find(|level| level.key == settings.level)
        .unwrap();
    let board = &settings.records[&descriptor.guid];
    assert_eq!(board.len(), 6);
    assert_eq!(board[2].name, "Bulík");
    assert_eq!(menu.record_index, Some(2));
    let mut last = scores(1);
    last[0].deaths = 99;
    menu.score(last);
    assert!(menu.record_index.is_none());
    assert_eq!(
        menu.settings.records[menu.score_level.as_ref().unwrap()][2].deaths,
        4
    );
    menu.set_replay_available(true);
    menu.score(scores(3));
    assert_eq!(menu.scores[0].name, "Mazlík");
    assert!(matches!(
        click(&mut menu, 490, 556),
        Some(MenuAction::Replay)
    ));
    assert!(matches!(
        press(&mut menu, KeyCode::Escape),
        Some(MenuAction::LeaveMatch)
    ));
}

#[test]
fn training_records_survive_a_map_update_but_do_not_follow_its_title() {
    let mut menu = menus();
    let mut update = menu.levels[0].clone();
    menu.settings.level = update.key;
    menu.score(scores(1));
    let guid = update.guid.clone();
    update.key = 100001;
    update.version += 1;
    menu.settings.level = update.key;
    let mut updated = Menus::new(menu.settings, vec![update.clone()]);
    updated.score(scores(1));
    assert_eq!(updated.settings.records.len(), 1);
    assert_eq!(
        updated.settings.records[&guid]
            .iter()
            .filter(|row| row.name == "Bulík")
            .count(),
        2
    );
    update.guid = menu.levels[1].guid.clone();
    let mut unrelated = Menus::new(updated.settings, vec![update]);
    unrelated.score(scores(1));
    assert_eq!(unrelated.settings.records.len(), 2);
}

#[cfg(not(target_arch = "wasm32"))]
fn menu_renderer<'a>(
    retail: &'a crate::arena::RetailAssets,
    clock: &'a std::cell::Cell<u64>,
) -> anyhow::Result<impl FnMut(&Menus, &str) -> anyhow::Result<image::RgbaImage> + 'a> {
    use crate::font::{load_bitmap_font_from_bytes, BitmapFontProvider};
    use crate::gfx::{Canvas, Color, Rect};
    use crate::gpu::Renderer;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let load = |name| {
        let path = root.join(format!("assets/fonts/bitmap/font_{name}"));
        load_bitmap_font_from_bytes(
            &std::fs::read(path.with_extension("png"))?,
            &std::fs::read(path.with_extension("json"))?,
        )
    };
    let fonts = BitmapFontProvider {
        small: load("small")?,
        medium: load("medium")?,
        large: load("large")?,
    };
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    Ok(
        move |menu: &Menus, name: &str| -> anyhow::Result<image::RgbaImage> {
            let mut canvas = Canvas::new();
            let background = retail.texture(0x1013b, 0).unwrap();
            canvas.sprite(
                &background,
                None,
                Rect::new(0., 0., 800., 600.),
                Color::WHITE,
            );
            menu.draw(&mut canvas, &fonts, Some(retail), clock.get());
            renderer.draw(&canvas)?;
            let frame = renderer.capture()?;
            if let Some(dir) = std::env::var_os("BULANCI_MENU_CAPTURE_DIR") {
                std::fs::create_dir_all(&dir)?;
                frame.save(Path::new(&dir).join(format!("{name}.png")))?;
            }
            Ok(frame)
        },
    )
}

#[test]
#[ignore = "requires a wgpu adapter, the supplied game and Bludiste.eap"]
fn render_community_preview() -> anyhow::Result<()> {
    use crate::arena::RetailAssets;
    use image::GenericImageView;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let retail = RetailAssets::load(&root.join("../orig"))?;
    let clock = std::cell::Cell::new(214);
    let mut capture = menu_renderer(&retail, &clock)?;
    let pack = RetailAssets::load(&root.join("../orig/Bludiste.eap"))?;
    let source = pack.level_source()?;
    let mut catalog = community_catalog(760);
    catalog.push(LevelRuntime::describe(&source, 1)?);
    let (_, state) = LevelRuntime::load_source(
        source,
        0,
        &mut bulanci_core::engine::EngineSimulation::new(),
    )?;
    let mut browsing = Menus::new(Settings::default(), catalog);
    browsing.open("setup/create/1/1/lan");
    press(&mut browsing, KeyCode::End);
    let key = browsing.requested_preview().unwrap();
    let empty = capture(&browsing, "community-pending")?;
    browsing.set_level_preview(key, pack.texture(state.preface, 0));
    assert!(browsing.requested_preview().is_none());
    let loaded = capture(&browsing, "community")?;
    assert!(
        loaded.view(485, 321, 218, 160).to_image() != empty.view(485, 321, 218, 160).to_image()
    );
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn render_menu_pages() -> anyhow::Result<()> {
    use crate::arena::RetailAssets;
    use image::GenericImageView;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let retail = RetailAssets::load(&root.join("../orig"))?;
    let clock = std::cell::Cell::new(214);
    let mut capture = menu_renderer(&retail, &clock)?;
    let mut menu = menus();
    menu.open("setup/create/1/1/lan");
    let training = capture(&menu, "training-setup")?;
    click(&mut menu, 666, 271);
    let settings = capture(&menu, "training-volume")?;
    assert!(
        settings.view(350, 235, 290, 140).to_image()
            != training.view(350, 235, 290, 140).to_image()
    );
    let mut drag = Input::default();
    drag.mouse = (495., 283.);
    menu.update(&drag);
    let hover = capture(&menu, "volume-hover")?;
    drag.button(true);
    menu.update(&drag);
    let held = capture(&menu, "volume-held")?;
    assert!(hover.view(494, 279, 6, 11).to_image() != held.view(494, 279, 6, 11).to_image());
    drag.reset();
    drag.mouse = (569., 283.);
    menu.update(&drag);
    let dragged = capture(&menu, "volume-drag")?;
    assert!(held.view(494, 279, 6, 11).to_image() != dragged.view(494, 279, 6, 11).to_image());
    assert_eq!(menu.settings.effects, 85);
    drag.button(false);
    menu.update(&drag);
    capture(&menu, "volume-up")?;
    press(&mut menu, KeyCode::Escape);
    menu.open("setup/create/3/3/lan");
    let lobby = capture(&menu, "local")?;
    click(&mut menu, 304, 229);
    let keys = capture(&menu, "keyboard")?;
    click(&mut menu, 510, 304);
    let binding = capture(&menu, "keyboard-capture")?;
    assert!(keys.view(510, 299, 107, 16).to_image() != binding.view(510, 299, 107, 16).to_image());
    press(&mut menu, KeyCode::Escape);
    press(&mut menu, KeyCode::Escape);
    click(&mut menu, 385, 365);
    click(&mut menu, 305, 270);
    let rules = capture(&menu, "local-rules")?;
    click(&mut menu, 383, 248);
    menu.update(&Input::default());
    let kills = capture(&menu, "rules-kills")?;
    click(&mut menu, 383, 280);
    menu.update(&Input::default());
    let lives = capture(&menu, "rules-lives")?;
    assert!(rules.view(375, 241, 84, 49).to_image() != kills.view(375, 241, 84, 49).to_image());
    assert!(lives.view(355, 314, 210, 16).to_image() != kills.view(355, 314, 210, 16).to_image());
    press(&mut menu, KeyCode::Escape);
    click(&mut menu, 327, 83);
    let changed = capture(&menu, "color")?;
    assert_ne!(lobby[(261, 60)], changed[(261, 60)]);
    assert!(lobby.view(274, 118, 55, 62).to_image() != changed.view(274, 118, 55, 62).to_image());
    menu.open("setup/create/4/2/internet");
    capture(&menu, "internet")?;
    for (route, name) in [
        ("setup/join/4/1/lan", "browser-join"),
        ("setup/create/4/1/lan", "browser-host"),
    ] {
        menu.close();
        menu.push(Page::Lobby(Lobby::parse(route, true).unwrap()));
        capture(&menu, name)?;
    }
    click(&mut menu, 282, 264);
    capture(&menu, "rules")?;
    menu.open("setup/join/3/1/lan");
    capture(&menu, "lan")?;
    menu.open("history");
    for i in 0..menu.history.len() {
        if i > 0 {
            press(&mut menu, KeyCode::ArrowRight);
        }
        let page = capture(&menu, &format!("history-{i}"))?;
        if i == 0 {
            continue;
        }
        let mut input = Input::default();
        input.mouse = (320., 380.);
        input.button(true);
        menu.update(&input);
        let Some(MovieEvent::Play(track)) =
            menu.update_movie(&input, Some(&retail), clock.get(), None)
        else {
            panic!("History movie did not start");
        };
        assert!(track.samples.len() > track.channels as usize * track.rate as usize * 2);
        input.reset();
        input.button(false);
        menu.update(&input);
        assert!(menu
            .update_movie(&input, Some(&retail), clock.get() + 2000, None)
            .is_none());
        let movie = capture(&menu, &format!("history-playing-{i}"))?;
        assert!(
            page.view(261, 302, 166, 153).to_image() != movie.view(261, 302, 166, 153).to_image()
        );
        input.reset();
        input.button(true);
        menu.update(&input);
        assert!(matches!(
            menu.update_movie(&input, Some(&retail), clock.get() + 2100, None),
            Some(MovieEvent::Stop)
        ));
        assert!(capture(&menu, &format!("history-stopped-{i}"))? == page);
    }
    menu.open("help");
    let help = capture(&menu, "help")?;
    menu.open("setup/create/1/1/lan");
    click(&mut menu, 290, 230);
    click(&mut menu, 420, 310);
    press(&mut menu, KeyCode::KeyX);
    assert!(matches!(
        click(&mut menu, 490, 366),
        Some(MenuAction::ApplySettings)
    ));
    menu.open("help");
    let rebound = capture(&menu, "help-rebound")?;
    assert!(help.view(199, 276, 402, 32).to_image() == rebound.view(199, 276, 402, 32).to_image());
    assert!(help.view(199, 308, 402, 16).to_image() != rebound.view(199, 308, 402, 16).to_image());
    menu.open("settings");
    capture(&menu, "settings")?;
    menu.waiting(vec!["Bulík".into(), "Uzlík".into()], 4);
    capture(&menu, "waiting")?;
    menu.chat.set_players(vec![(0, 0), (1, 2)]);
    let cancel = |frame: image::RgbaImage| frame.view(219, 368, 82, 25).to_image();
    let focused = cancel(capture(&menu, "waiting-cancel")?);
    press(&mut menu, KeyCode::Tab);
    assert_ne!(cancel(capture(&menu, "waiting-typing")?), focused);
    press(&mut menu, KeyCode::Tab);
    assert_eq!(cancel(capture(&menu, "waiting-return")?), focused);
    menu.push_chat("Bulík", "Připraveni na další kolo?".into());
    menu.push_chat("Uzlík", "Ano, můžeme hrát.".into());
    click(&mut menu, 665, 377);
    type_text(&mut menu, "Ještě chvíli");
    let waiting = capture(&menu, "waiting-chat")?;
    assert!(matches!(
        press(&mut menu, KeyCode::Enter),
        Some(MenuAction::SendChat { slot: 1, .. })
    ));
    menu.pause();
    menu.sync_network_pause(4, &[0, 1]);
    let paused = capture(&menu, "paused-chat")?;
    assert!(
        waiting.view(410, 221, 260, 145).to_image() != paused.view(410, 221, 260, 145).to_image()
    );
    click(&mut menu, 345, 382);
    type_text(&mut menu, "Odveta?");
    let editing = capture(&menu, "paused-chat-edit")?;
    assert!(
        paused.view(272, 369, 260, 23).to_image() != editing.view(272, 369, 260, 23).to_image()
    );
    menu.set_network_chat(None);
    menu.pause();
    let local_pause = capture(&menu, "pause")?;
    menu.sync_network_pause(1, &[1]);
    let remote_pause = capture(&menu, "remote-pause")?;
    assert!(
        remote_pause.view(262, 305, 82, 25).to_image()
            != local_pause.view(262, 305, 82, 25).to_image()
    );
    menu.sync_network_pause(3, &[1]);
    assert!(capture(&menu, "both-paused")? == local_pause);
    menu.sync_network_pause(0, &[1]);
    menu.set_replay_available(true);
    let mut tied = scores(2);
    for (i, player) in tied.iter_mut().enumerate() {
        player.color = menu.settings.players(2)[i].color;
        player.score = 0;
        player.kills = 0;
        player.deaths = 0;
        player.tallies.clear();
    }
    menu.score(tied.clone());
    capture(&menu, "duo-tie-start")?;
    clock.set(clock.get() + 5000);
    capture(&menu, "duo-tie")?;
    tied.pop();
    menu.score(tied);
    capture(&menu, "solo-tie-start")?;
    clock.set(clock.get() + 5000);
    capture(&menu, "solo-tie")?;
    for count in 1..=4 {
        menu.score(scores(count));
        let first = capture(&menu, &format!("title-{count}"))?;
        clock.set(clock.get() + 60_000);
        let podium = capture(&menu, &format!("scores-{count}"))?;
        if count == 4 {
            let marker = |y| podium[(180, y)].0;
            assert_eq!(marker(459), [8, 141, 0, 255]);
            assert_eq!(marker(445), [47, 47, 47, 255]);
            assert_eq!(marker(431), [179, 169, 0, 255]);
            menu.set_rematch_status(1, 4, false);
            let vote = capture(&menu, "rematch")?;
            menu.set_rematch_status(3, 4, true);
            let waiting = capture(&menu, "rematch-waiting")?;
            assert!(
                vote.view(260, 510, 279, 22).to_image()
                    != podium.view(260, 510, 279, 22).to_image()
            );
            assert!(
                vote.view(259, 540, 82, 25).to_image() != waiting.view(259, 540, 82, 25).to_image()
            );
            menu.set_rematch_status(0, 4, false);
        }
        assert!(
            first.view(120, 50, 450, 130).to_image() != podium.view(120, 50, 450, 130).to_image()
        );
        clock.set(clock.get() + 537);
        let held = capture(&menu, &format!("held-{count}"))?;
        assert!(
            held == podium,
            "score animations must hold their last frame"
        );
    }
    Ok(())
}
