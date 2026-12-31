use super::*;
use winit::keyboard::KeyCode::{self, *};

fn key(l: &mut Lobby, k: KeyCode) -> Option<Action> {
    let mut i = Input::default();
    i.key(k, true);
    l.update(&i, Duration::ZERO)
}

#[test]
fn keyboard_starts_default_offline_match() {
    let mut l = Lobby::default();
    let Some(Action::Start {
        settings,
        watch: false,
        host: None,
        join: None,
        ..
    }) = key(&mut l, Enter)
    else {
        panic!()
    };
    assert_eq!(settings.mode, Mode::Tdm);
    settings.validate().unwrap();
}

fn point(t: Target) -> (f32, f32) {
    let a = t.area();
    (a.cx() as f32, a.cy() as f32)
}

fn click(l: &mut Lobby, t: Target) -> Option<Action> {
    let mut i = Input::default();
    i.mouse = point(t);
    i.button(true);
    i.button(false);
    l.update(&i, Duration::ZERO)
}

fn type_in(l: &mut Lobby, field: Field, s: &str) {
    click(l, Target::Edit(field));
    let mut i = Input::default();
    i.text = s.into();
    l.update(&i, Duration::ZERO);
    key(l, Enter);
}

#[test]
fn direct_and_local_routes_keep_separate_addresses_and_a_shared_name() {
    let mut l = Lobby::default();
    type_in(&mut l, Field::Name, "Švanda");
    click(&mut l, Target::Tab(Route::Join));
    type_in(&mut l, Field::Address, "[::1]:34571");
    let Some(Action::Start {
        watch: true,
        host: None,
        join: Some(addr),
        name,
        ..
    }) = click(&mut l, Target::Broadcast)
    else {
        panic!()
    };
    assert_eq!(addr, "[::1]:34571");
    assert_eq!(name, "Švanda");
    #[cfg(not(target_arch = "wasm32"))]
    {
        click(&mut l, Target::Tab(Route::Host));
        let Some(Action::Start {
            watch: false,
            host: Some(addr),
            join: None,
            ..
        }) = key(&mut l, Enter)
        else {
            panic!()
        };
        let endpoint: std::net::SocketAddr = addr.parse().unwrap();
        assert!(endpoint.ip().is_unspecified());
        assert_eq!(endpoint.port(), DEFAULT_PORT);
    }
    click(&mut l, Target::Tab(Route::Local));
    assert!(matches!(
        key(&mut l, KeyP),
        Some(Action::Start {
            host: None,
            join: None,
            ..
        })
    ));
    click(&mut l, Target::Tab(Route::Join));
    assert_eq!(l.address(), "[::1]:34571");
}

#[test]
fn competitive_loadout_is_a_per_mode_choice_for_hosts_and_players() {
    let mut l = Lobby::default();
    key(&mut l, Digit3);
    assert!(!l.settings().economy);
    click(&mut l, Target::Economy);
    assert!(l.settings().economy);
    key(&mut l, ArrowLeft);
    assert!(!l.settings().economy);
    key(&mut l, Space);
    assert!(l.settings().economy);
    key(&mut l, Digit5);
    assert!(!l.settings().economy);
    key(&mut l, Digit3);
    click(&mut l, Target::Tab(Route::Host));
    let Some(Action::Start { settings, .. }) = click(&mut l, Target::Play) else {
        panic!()
    };
    assert!(settings.economy);
    assert_eq!(settings.seats, 10);
    settings.validate().unwrap();
}

#[test]
fn selecting_modes_restores_their_rules_and_pins_competitive_seats() {
    let mut l = Lobby::default();
    for (mode, k) in Mode::ALL
        .into_iter()
        .zip([Digit1, Digit2, Digit3, Digit4, Digit5])
    {
        key(&mut l, k);
        let s = l.settings();
        assert_eq!(s.mode, mode);
        assert_eq!(s.seats, mode.seats());
        assert_eq!(s.limit, default_limit(mode));
        assert_eq!(s.map, mode.default_map());
        click(&mut l, Target::Step(Field::Players, -1));
        click(&mut l, Target::Step(Field::Limit, 1));
        key(&mut l, KeyM);
        let Some(Action::Start { settings, .. }) = key(&mut l, Enter) else {
            panic!()
        };
        assert_eq!(
            settings.seats,
            s.seats - u8::from(mode != Mode::Competitive)
        );
        assert_eq!(settings.limit, s.limit + 1);
        assert_eq!(settings.map, (s.map + 1) % MAP_COUNT);
        bulanci_core::arena::Arena::new(settings).unwrap();
    }
    key(&mut l, Digit1);
    assert_eq!(l.settings().seats, Mode::Tdm.seats() - 1);
}

#[test]
fn castle_has_a_distinct_lobby_target_and_keeps_the_selected_rules() {
    use bulanci_core::arena::{map::Map, map_id};
    let mut lobby = Lobby::default();
    let id = map_id("castle").unwrap();
    assert_eq!(Map::get(id).theme, "Castle");
    for _ in 0..MAP_COUNT.div_ceil(MAPS_PER_PAGE) {
        for map in lobby.maps() {
            let target = Target::Map(map);
            assert_eq!(lobby.hit(point(target)), Some(target));
        }
        if MAP_COUNT > MAPS_PER_PAGE {
            click(&mut lobby, Target::MapPage(1));
        }
    }
    click(&mut lobby, Target::Mode(Mode::Competitive));
    click(&mut lobby, Target::Map(id));
    let Some(Action::Start {
        settings,
        watch: true,
        ..
    }) = click(&mut lobby, Target::Broadcast)
    else {
        panic!()
    };
    assert_eq!(settings.map, id);
    assert_eq!(settings.mode, Mode::Competitive);
    settings.validate().unwrap();
    key(&mut lobby, KeyM);
    assert_eq!(lobby.settings().map, (id + 1) % MAP_COUNT);
}

#[test]
fn gallery_keeps_every_pack_size_between_the_header_and_actions() {
    use super::layout::Gallery;
    for count in 1..=u8::MAX {
        let grid = Gallery::new(count);
        assert!(grid.filters() >= 245);
        for id in 0..count {
            let tile = grid.card(id);
            assert!(tile.x >= 24 && tile.x + tile.w <= 396);
            assert!(tile.y >= grid.top && tile.y + tile.h <= 517);
            for other in (id - id % MAPS_PER_PAGE)..id {
                let prev = grid.card(other);
                assert!(tile.x > prev.x + prev.w || tile.y > prev.y + prev.h);
            }
        }
    }
}

#[test]
fn valid_edits_survive_blur_and_uncommitted_text_can_be_discarded() {
    let mut l = Lobby::default();
    type_in(&mut l, Field::Players, "999");
    type_in(&mut l, Field::Limit, "0000");
    assert_eq!(l.settings().seats, MAX_PLAYERS as u8);
    assert_eq!(l.settings().limit, 1);
    click(&mut l, Target::Edit(Field::Name));
    assert_eq!(l.text_input_mode(), Some("text"));
    let name = "Český hráč".repeat(4);
    let mut i = Input::default();
    i.text = name.clone();
    l.update(&i, Duration::ZERO);
    let draft = &l.editing.as_ref().unwrap().draft;
    assert!(name.starts_with(draft) && draft.len() <= NAME_LIMIT);
    assert!(key(&mut l, Escape).is_none());
    assert_eq!(l.name, "Bulík");
    assert!(l.text_input_mode().is_none());
    assert!(matches!(key(&mut l, Escape), Some(Action::Back)));
}

#[test]
fn stale_browser_edits_never_launch_a_match_after_the_keyboard_closes() {
    use crate::input::keyboard::ob_text_edit;
    let mut l = Lobby::default();
    click(&mut l, Target::Edit(Field::Name));
    ob_text_edit("insert", "Vlna");
    ob_text_edit("Enter", "");
    ob_text_edit("Enter", "");
    assert!(l.update(&Input::default(), Duration::ZERO).is_none());
    assert_eq!(l.name, "Vlna");
    ob_text_edit("Enter", "");
    assert!(l.update(&Input::default(), Duration::ZERO).is_none());
}

#[test]
fn touch_release_requires_the_original_target_and_a_saved_tape() {
    use crate::{gfx::Rect, input::TouchMode};
    use winit::event::TouchPhase::*;
    let mut l = Lobby::default();
    let mut i = Input::default();
    i.set_touch_mode(TouchMode::Pointer);
    let mut tap = |l: &mut Lobby, down, up, phase| {
        let viewport = Rect::viewport(800, 600);
        i.reset();
        i.touch(12, Started, point(down), viewport);
        i.touch(12, phase, point(up), viewport);
        l.update(&i, Duration::from_millis(16))
    };
    assert!(tap(&mut l, Target::Play, Target::Play, Cancelled).is_none());
    assert!(tap(&mut l, Target::Play, Target::Broadcast, Ended).is_none());
    assert!(tap(&mut l, Target::Replay, Target::Replay, Ended).is_none());
    l.last_replay = true;
    assert!(matches!(
        tap(&mut l, Target::Replay, Target::Replay, Ended),
        Some(Action::Replay)
    ));
    assert!(matches!(
        tap(&mut l, Target::Broadcast, Target::Broadcast, Ended),
        Some(Action::Start { watch: true, .. })
    ));
}

#[test]
fn room_codes_switch_the_address_without_overwriting_local_servers() {
    let mut l = Lobby::default();
    click(&mut l, Target::Tab(Route::Join));
    let server = l.address().to_owned();
    type_in(&mut l, Field::Room, "My-room_07");
    let broker = if cfg!(target_arch = "wasm32") {
        format!("ws://127.0.0.1:{}", BROKER_PORT + 1)
    } else {
        format!("127.0.0.1:{BROKER_PORT}")
    };
    assert_eq!(l.address(), broker);
    type_in(&mut l, Field::Address, "host.example:34569");
    let Some(Action::Start {
        host: None,
        join: Some(addr),
        room: Some(code),
        watch: true,
        ..
    }) = key(&mut l, KeyB)
    else {
        panic!()
    };
    assert_eq!(
        (addr.as_str(), code.as_str()),
        ("host.example:34569", "My-room_07")
    );
    click(&mut l, Target::Tab(Route::Local));
    assert!(matches!(
        key(&mut l, KeyP),
        Some(Action::Start { room: None, .. })
    ));
    click(&mut l, Target::Tab(Route::Join));
    click(&mut l, Target::RoomAction);
    assert_eq!(l.address(), server);
    type_in(&mut l, Field::Room, "invalid code");
    assert!(click(&mut l, Target::Play).is_none());
    assert!(l.error.is_some());
    assert_eq!(l.text_input_mode(), Some("text"));
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn hosts_can_generate_and_clear_a_valid_room_code() {
    let mut l = Lobby::default();
    click(&mut l, Target::Tab(Route::Host));
    let bind = l.bind.clone();
    click(&mut l, Target::RoomAction);
    let Some(Action::Start {
        host: Some(addr),
        join: None,
        room: Some(code),
        watch: false,
        ..
    }) = key(&mut l, KeyP)
    else {
        panic!()
    };
    assert_eq!(addr, format!("127.0.0.1:{BROKER_PORT}"));
    assert!(valid_room(&code));
    click(&mut l, Target::RoomAction);
    assert_eq!(l.address(), bind);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn lan_discovery_is_independent_of_direct_servers_rooms_and_local_settings() {
    use bulanci_core::arena::host::Host;
    use std::{net::Ipv4Addr, time::Instant};

    let mut lobby = Lobby::default();
    assert_eq!(lobby.hit((594., 58.)), Some(Target::Tab(Route::Host)));
    assert_eq!(lobby.hit((710., 58.)), Some(Target::Tab(Route::Join)));
    let original = lobby.settings();
    click(&mut lobby, Target::Tab(Route::Join));
    type_in(&mut lobby, Field::Room, "LocalParty");
    type_in(&mut lobby, Field::Address, "my.broker:34569");
    click(&mut lobby, Target::Tab(Route::Lan));
    assert!(!lobby.enabled(Target::Play));
    assert!(!lobby.enabled(Target::Broadcast));
    let settings = Settings::new(Mode::Competitive);
    let mut host = Host::bind((Ipv4Addr::LOCALHOST, 0).into(), settings, None, false).unwrap();
    let addr = host.local_addr().unwrap();
    host.advertise("Sklad", 1).unwrap();
    type_in(&mut lobby, Field::Address, &addr.port().to_string());
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        lobby.update(&Input::default(), Duration::from_millis(16));
        host.poll().unwrap();
        if lobby.lan.current().is_some_and(|game| game.addr == addr) {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(lobby.settings().mode, settings.mode);
    assert!(lobby.enabled(Target::Play) && lobby.enabled(Target::Broadcast));
    click(&mut lobby, Target::Game(0));
    let Some(Action::Start {
        join: Some(endpoint),
        watch: true,
        host: None,
        room: None,
        ..
    }) = key(&mut lobby, KeyB)
    else {
        panic!()
    };
    assert_eq!(endpoint, addr.to_string());
    click(&mut lobby, Target::Tab(Route::Join));
    assert_eq!(lobby.address(), "my.broker:34569");
    assert_eq!(lobby.room, "LocalParty");
    click(&mut lobby, Target::Tab(Route::Local));
    assert_eq!(lobby.settings(), original);
}

#[test]
fn find_map_tracks_the_chosen_mode_and_requires_confirmation() {
    let mut lobby = Lobby::default();
    click(&mut lobby, Target::Mode(Mode::Competitive));
    let before = lobby.settings();
    key(&mut lobby, KeyF);
    assert_eq!(lobby.text_input_mode(), Some("text"));
    let mut text = Input::default();
    text.text = "MESTEM pradel".into();
    lobby.update(&text, Duration::ZERO);
    let roofs = bulanci_core::arena::map_id("rooftops").unwrap();
    assert_eq!(lobby.picker.rows(), &[roofs]);
    assert_eq!(lobby.settings(), before);
    assert!(key(&mut lobby, Enter).is_none());
    assert_eq!(lobby.text_input_mode(), None);
    assert_eq!(
        lobby.settings(),
        Settings {
            map: roofs,
            ..before
        }
    );
    key(&mut lobby, Slash);
    text.text = "missing location".into();
    lobby.update(&text, Duration::ZERO);
    assert!(lobby.picker.rows().is_empty());
    assert!(key(&mut lobby, Enter).is_none());
    assert!(lobby.searching());
    assert!(key(&mut lobby, Escape).is_none());
    assert!(!lobby.searching());
    assert_eq!(lobby.settings().map, roofs);
    type_in(&mut lobby, Field::Search, "castle");
    assert_eq!(
        lobby.settings().map,
        bulanci_core::arena::map_id("castle").unwrap()
    );
}

#[test]
fn find_map_wraps_sparse_pages_and_disarms_the_match_buttons() {
    let mut lobby = Lobby::default();
    let before = lobby.settings();
    click(&mut lobby, Target::Edit(Field::Search));
    click(&mut lobby, Target::SearchPage(-1));
    let end = Level::count() - 1;
    let last = usize::from(end) % picker::ROWS;
    assert_eq!(lobby.picker.rows().last(), Some(&end));
    assert_eq!(
        lobby.hit(point(Target::Result(last))),
        Some(Target::Result(last))
    );
    assert!(click(&mut lobby, Target::Play).is_none());
    assert_eq!(lobby.settings(), before);
    assert!(!lobby.searching());
    key(&mut lobby, KeyF);
    key(&mut lobby, PageUp);
    click(&mut lobby, Target::Result(last));
    assert_eq!(lobby.settings().map, end);
    key(&mut lobby, KeyF);
    key(&mut lobby, ArrowDown);
    key(&mut lobby, Enter);
    assert_eq!(lobby.settings().map, 0);
    type_in(&mut lobby, Field::Search, &format!("#{end}"));
    assert_eq!(lobby.settings().map, end);
    click(&mut lobby, Target::Tab(Route::Join));
    key(&mut lobby, KeyF);
    assert!(!lobby.searching());
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
#[test]
fn chooser_owns_the_pointer_and_shortcuts_until_closed() {
    let mut lobby = Lobby::default();
    assert!(click(&mut lobby, Target::Packs).is_none());
    assert!(lobby.packs.is_some());
    assert!(click(&mut lobby, Target::Play).is_none());
    assert!(key(&mut lobby, KeyP).is_none());
    assert!(lobby.packs.is_some());
    key(&mut lobby, Escape);
    assert!(lobby.packs.is_none());
    assert!(lobby.switch.is_none());
    assert!(key(&mut lobby, KeyO).is_none());
    key(&mut lobby, Home);
    key(&mut lobby, Enter);
    assert!(lobby.packs.is_none());
    assert!(lobby.switch.is_none());
}
