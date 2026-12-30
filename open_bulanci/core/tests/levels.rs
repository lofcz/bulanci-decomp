use anyhow::Result;
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{
    GlobalVarValue, LevelAsset, LevelAssets, LevelEffect, LevelIntro, LevelRole, LevelRuntime,
    LevelSource, LevelState, ViewKind, STOCK_LEVELS,
};
use bulanci_core::{FrameInputs, GameEvent, Position, RoundRules, RIGHT};

fn start(key: u32, role: LevelRole) -> Result<(LevelRuntime, LevelState, EngineSimulation)> {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 530, 380);
    let (runtime, state) =
        LevelRuntime::load_with_role(LevelSource::stock(key)?, 17, &mut sim, role)?;
    Ok((runtime, state, sim))
}

fn advance(
    runtime: &mut LevelRuntime,
    state: &mut LevelState,
    sim: &mut EngineSimulation,
    ticks: usize,
) -> Result<()> {
    for _ in 0..ticks {
        runtime.step(state, sim, &[], sim.next_tick_ms())?;
    }
    Ok(())
}

#[test]
fn authored_scenes_initialize_and_replay_from_mid_animation() -> Result<()> {
    let en = LevelRuntime::catalog(0)?;
    let cs = LevelRuntime::catalog(1)?;
    assert_eq!(en.len(), 6);
    assert_eq!(cs[2].title, "Noční směna");
    assert_eq!(en[2].title, "Steel works");
    for (i, key) in STOCK_LEVELS.into_iter().enumerate() {
        assert_eq!(en[i].guid, cs[i].guid);
        assert_eq!(en[i].key, key);
        let (mut runtime, mut state, mut sim) = start(key, LevelRole::Offline)?;
        assert_eq!(state.descriptor, en[i]);
        assert!(state.preface != 0 && !sim.state.script_obstacles.is_empty());
        assert!(state
            .views
            .iter()
            .any(|v| v.is_visible() && v.width == 800 && v.height == 515));
        if key == 65855 {
            assert_eq!(sim.state.script_obstacles.len(), 6);
            assert_eq!(state.preface, 65847);
        }
        advance(&mut runtime, &mut state, &mut sim, 137)?;
        let bytes = postcard::to_allocvec(&state)?;
        let mut rewind: LevelState = postcard::from_bytes(&bytes)?;
        let mut restored = LevelRuntime::restore(&rewind)?;
        let mut other = sim.clone();
        advance(&mut runtime, &mut state, &mut sim, 540)?;
        advance(&mut restored, &mut rewind, &mut other, 540)?;
        assert_eq!(state, rewind, "script diverged for {key}");
        assert_eq!(sim, other, "simulation diverged for {key}");
        runtime.shutdown(&mut state, &mut sim)?;
        assert!(state.stopped && state.views.is_empty() && sim.state.script_obstacles.is_empty());
    }
    Ok(())
}

#[test]
fn switching_from_exitus_to_dj_slaughter_replaces_level_owned_actors_and_barriers() -> Result<()> {
    let (mut runtime, mut state, mut sim) = start(65860, LevelRole::Host)?;
    assert_eq!(
        sim.state.players.iter().filter(|p| p.is_vampire()).count(),
        4
    );
    assert!(sim.player(32).unwrap().is_alive);
    assert_eq!(
        sim.state
            .script_obstacles
            .iter()
            .filter(|o| o.fire_through)
            .count(),
        6
    );
    runtime.shutdown(&mut state, &mut sim)?;
    let (mut runtime, mut state) = LevelRuntime::load(65855, 17, &mut sim)?;
    assert_eq!(
        sim.state.players.iter().map(|p| p.id).collect::<Vec<_>>(),
        [0, 1]
    );
    assert!(sim.state.script_obstacles.iter().all(|o| !o.fire_through));
    let reel = state
        .views
        .iter()
        .position(|view| view.resource() == Some(65752))
        .unwrap();
    advance(&mut runtime, &mut state, &mut sim, 45)?;
    assert_eq!(state.views[reel].frame, 7);
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    assert_eq!(state.views[reel].frame, 0);
    assert!(state.views[reel].playing);
    Ok(())
}

#[test]
fn training_rabbit_and_bird_follow_the_recorded_track_sequence() -> Result<()> {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.start_round(RoundRules::training(), 6592);
    let (mut runtime, mut level) = LevelRuntime::load(65856, 6592, &mut sim)?;
    for (time, slot, track, frame) in [(512, 6, 2, 1), (784, 4, 2, 2), (1152, 6, 2, 10)] {
        for poll in sim.state.tick..time / 16 {
            let input = FrameInputs {
                right: poll < 15,
                shoot: (31..46).contains(&poll) || (62..77).contains(&poll),
                ..FrameInputs::default()
            };
            runtime.step(&mut level, &mut sim, &[Some(input)], 16)?;
        }
        let view = level.view_at_slot(slot).unwrap();
        assert_eq!((view.track, view.frame), (track, frame), "at {time} ms");
    }
    Ok(())
}

#[test]
fn scenery_bounds_activate_collision_in_both_bedtime_layouts() -> Result<()> {
    let mut layouts = std::collections::BTreeSet::new();
    for seed in [17, 10000] {
        let mut sim = EngineSimulation::new();
        let (_, state) = LevelRuntime::load(65856, seed, &mut sim)?;
        let house = state
            .views
            .iter()
            .find(|view| view.resource() == Some(65642))
            .unwrap();
        layouts.insert((house.x, house.y));
        let bounds = sim
            .state
            .script_obstacles
            .iter()
            .find(|item| item.id == house.id)
            .unwrap()
            .bounds;
        assert_eq!((bounds.x1, bounds.y1), (house.x + 27, house.y + 180));
        assert_eq!((bounds.x2, bounds.y2), (house.x + 180, house.y + 216));
    }
    assert_eq!(layouts.len(), 2);
    Ok(())
}

#[test]
fn restore_rejects_animation_state_attached_to_a_still_image() -> Result<()> {
    let (_, mut state, _) = start(65857, LevelRole::Offline)?;
    let image = state
        .views
        .iter_mut()
        .find(|view| view.kind == ViewKind::Image)
        .unwrap();
    image.playing = true;
    assert!(LevelRuntime::restore(&state).is_err());
    Ok(())
}

#[test]
fn a_pipe_hit_schedules_the_exit_shot_and_the_client_reproduces_it() -> Result<()> {
    let (mut runtime, mut state, mut sim) = start(65857, LevelRole::Host)?;
    runtime.hit(&mut state, &mut sim, 10, 1, 3)?;
    assert_eq!(state.timers.len(), 1);
    runtime.hit(&mut state, &mut sim, 10, 1, 2)?;
    assert_eq!(state.timers[1].as_ref().unwrap().data, 0x0103);
    advance(&mut runtime, &mut state, &mut sim, 119)?;
    assert!(!state
        .effects
        .iter()
        .any(|e| matches!(e, LevelEffect::Shot { .. })));
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    assert!(state.timers[1].is_none());
    let shot = LevelEffect::Shot {
        x: 500,
        y: 440,
        direction: 2,
        slot: 1,
        flags: 1,
        frames: vec![],
        source_x: None,
    };
    assert!(state.effects.contains(&shot));
    let bytes = state
        .effects
        .iter()
        .find_map(|effect| match effect {
            LevelEffect::Packet(bytes) => Some(bytes),
            _ => None,
        })
        .unwrap();
    assert_eq!(bytes, &[1, 3, 1]);
    let (client, mut remote, mut other) = start(65857, LevelRole::Client)?;
    client.receive(&mut remote, &mut other, bytes)?;
    assert!(remote.effects.contains(&shot));
    assert!(!remote
        .effects
        .iter()
        .any(|e| matches!(e, LevelEffect::Packet(_))));
    assert_eq!(sim.state.bullets.len(), other.state.bullets.len());
    assert!(!other.state.bullets.is_empty());
    Ok(())
}

#[test]
fn crane_pauses_at_its_marker_then_completes_the_return_trip() -> Result<()> {
    let (mut runtime, mut state, mut sim) = start(65857, LevelRole::Host)?;
    let first = state.timers[0].as_ref().unwrap().delay_ms;
    advance(
        &mut runtime,
        &mut state,
        &mut sim,
        first as usize * 60 / 1000,
    )?;
    assert!(state.effects.contains(&LevelEffect::Packet(vec![0])));
    assert!(state.view_at_slot(6).unwrap().playing);
    advance(&mut runtime, &mut state, &mut sim, 258)?;
    let crane = state.view_at_slot(6).unwrap();
    assert_eq!((crane.frame, crane.y, crane.playing), (60, -100, false));
    let timer = state.timers[0].as_ref().unwrap();
    assert!(!timer.suspended());
    assert_eq!(timer.delay_ms, 10_000);
    advance(&mut runtime, &mut state, &mut sim, 600)?;
    assert!(state.view_at_slot(6).unwrap().playing);
    advance(&mut runtime, &mut state, &mut sim, 260)?;
    let crane = state.view_at_slot(6).unwrap();
    assert_eq!((crane.frame, crane.y, crane.playing), (119, -364, false));
    let timer = state.timers[0].as_ref().unwrap();
    assert!(!timer.suspended());
    assert!((30_000..=60_000).contains(&timer.delay_ms));
    let remaining = timer.next_fire_ms() as u64 - state.now_ms;
    advance(
        &mut runtime,
        &mut state,
        &mut sim,
        (remaining * 60 / 1000) as usize + 6,
    )?;
    let crane = state.view_at_slot(6).unwrap();
    assert_eq!((crane.frame, crane.y, crane.playing), (0, -347, true));
    Ok(())
}

#[test]
fn malaria_foliage_keeps_the_frames_played_under_the_loading_screen() -> Result<()> {
    for (interval, elapsed_ms, next_fire_ms, samples) in [
        (
            17,
            8908,
            1092,
            [
                (1, [45, 45, 44, 44, 53, 51, 45, 54]),
                (91, [62, 62, 4, 4, 5, 20, 62, 75]),
                (633, [53, 53, 48, 48, 55, 51, 53, 63]),
            ],
        ),
        (
            20,
            9580,
            420,
            [
                (1, [53, 53, 48, 48, 55, 51, 53, 63]),
                (47, [63, 63, 9, 9, 11, 11, 63, 75]),
                (543, [61, 61, 4, 4, 5, 5, 61, 74]),
            ],
        ),
        (
            24,
            10536,
            4464,
            [
                (1, [63, 63, 5, 5, 6, 6, 63, 76]),
                (91, [81, 67, 30, 30, 36, 36, 81, 94]),
                (631, [6, 6, 6, 6, 8, 8, 6, 8]),
            ],
        ),
    ] {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 124, 235);
        let seed = 17;
        let intro = LevelIntro {
            elapsed_ms,
            frame_interval_ms: Some(interval),
            ..LevelIntro::default()
        };
        sim.start_round(RoundRules::training(), seed);
        let (mut runtime, mut level) = LevelRuntime::load_with_intro(
            LevelSource::stock(65858)?,
            seed,
            &mut sim,
            LevelRole::Offline,
            intro,
        )?;
        sim.advance_level_intro(intro.elapsed_ms);
        assert_eq!(level.now_ms, 0);
        assert_eq!(
            level.timers[0].as_ref().unwrap().next_fire_ms(),
            next_fire_ms
        );
        let mut polls = 0;
        for (sample, expected) in samples {
            while polls < sample {
                runtime.step(&mut level, &mut sim, &[], interval)?;
                polls += 1;
            }
            let foliage =
                [6, 7, 8, 9, 10, 11, 12, 13].map(|slot| level.view_at_slot(slot).unwrap().frame);
            assert_eq!(foliage, expected, "{interval} ms, poll {polls}");
        }
    }
    Ok(())
}

#[test]
fn malaria_restarts_playback_before_a_simultaneous_frame_deadline() -> Result<()> {
    let (mut runtime, mut state, mut sim) = start(65858, LevelRole::Offline)?;
    assert_eq!(state.timers[0].as_ref().unwrap().delay_ms, 5000);
    advance(&mut runtime, &mut state, &mut sim, 599)?;
    for slot in [6, 12] {
        assert_eq!(state.view_at_slot(slot).unwrap().frame, 57);
    }
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    for slot in [6, 12] {
        let view = state.view_at_slot(slot).unwrap();
        assert_eq!(view.frame, 57);
        assert!(view.playing);
    }
    advance(&mut runtime, &mut state, &mut sim, 6)?;
    for slot in [6, 12] {
        assert_eq!(state.view_at_slot(slot).unwrap().frame, 58);
    }
    Ok(())
}

#[test]
fn steel_works_starts_the_crane_before_arming_bots_in_depth_order() -> Result<()> {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    let seed = 7240;
    sim.start_round(RoundRules::training(), seed);
    let (_, level) = LevelRuntime::load(65857, seed, &mut sim)?;
    let crane = level.timers[0].as_ref().unwrap();
    assert_eq!(crane.delay_ms, 50_000);
    assert_eq!(crane.suspend_depth, 0);
    let teleport_times = [126, 127, 125].map(|id| sim.player(id).unwrap().bot.teleport_ms);
    assert_eq!(teleport_times, [6_000, 14_000, 9_000]);
    Ok(())
}

#[test]
fn eight_bit_guard_reacts_to_the_starting_positions_before_bots_arm() -> Result<()> {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    let seed = 6592;
    sim.start_round(RoundRules::training(), seed);
    let (_, level) = LevelRuntime::load(65859, seed, &mut sim)?;
    let guard = level.view_at_slot(9).unwrap();
    assert!(guard.playing);
    assert_eq!(guard.track, 1);
    let teleport_times = [125, 126, 127].map(|id| sim.player(id).unwrap().bot.teleport_ms);
    assert_eq!(teleport_times, [6_000, 8_000, 15_000]);
    Ok(())
}

#[test]
fn guard_shot_carries_its_directional_sprite_into_the_simulation() -> Result<()> {
    for (track, resource, w, h) in [(4, 65634, 9, 5), (5, 65632, 5, 9)] {
        let (mut runtime, mut state, mut sim) = start(65859, LevelRole::Client)?;
        runtime.receive(&mut state, &mut sim, &[1, track])?;
        advance(&mut runtime, &mut state, &mut sim, 34)?;
        assert!(sim.state.bullets.is_empty());
        advance(&mut runtime, &mut state, &mut sim, 1)?;
        let shot = sim.state.bullets.first().unwrap();
        let sprite = shot.sprite.unwrap();
        assert_eq!(
            (sprite.resource, sprite.width, sprite.height),
            (resource, w, h)
        );
    }
    Ok(())
}

#[test]
fn a_falling_guard_blocks_the_second_shot_in_the_same_tick() -> Result<()> {
    let (mut runtime, mut state, mut sim) = start(65859, LevelRole::Host)?;
    for _ in 0..2 {
        runtime.hit(&mut state, &mut sim, 17, 0, RIGHT)?;
        advance(&mut runtime, &mut state, &mut sim, 21)?;
    }
    runtime.receive(&mut state, &mut sim, &[1, 4])?;
    for _ in 0..40 {
        advance(&mut runtime, &mut state, &mut sim, 1)?;
        if state.view_at_slot(19).unwrap().is_visible() {
            break;
        }
    }
    assert!(state.view_at_slot(19).unwrap().is_visible());
    for _ in 0..7 {
        runtime.hit(&mut state, &mut sim, 19, 0, RIGHT)?;
    }
    for _ in 0..2 {
        sim.spawn_shot(175, 95, RIGHT, 0, 1);
    }
    runtime.step(&mut state, &mut sim, &[], 50)?;
    let victims = sim
        .state
        .events
        .iter()
        .filter_map(|event| match event {
            GameEvent::Hit { victim, .. } => Some(*victim),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(victims, [19, 18]);
    assert_eq!(state.globals[&13], GlobalVarValue::Integer(8));
    assert!(!state.view_at_slot(19).unwrap().is_visible());
    assert!(state.view_at_slot(20).unwrap().playing);
    advance(&mut runtime, &mut state, &mut sim, 120)?;
    assert!(!state.view_at_slot(18).unwrap().is_visible());
    assert!(!state.view_at_slot(20).unwrap().playing);
    assert_eq!(state.view_at_slot(20).unwrap().depth_offset, -120);
    Ok(())
}

#[test]
fn cover_markers_remove_the_collision_shape_and_portals_move_the_actor() -> Result<()> {
    let (mut runtime, mut state, mut sim) = start(65859, LevelRole::Host)?;
    assert_eq!(state.zones.len(), 7);
    for expected in [true, false] {
        runtime.hit(&mut state, &mut sim, 17, 0, 1)?;
        assert!(state.effects.contains(&LevelEffect::Packet(vec![2, 17])));
        advance(&mut runtime, &mut state, &mut sim, 21)?;
        assert_eq!(state.view_at_slot(17).is_some(), expected);
        assert_eq!(
            sim.state.script_obstacles.iter().any(|o| o.slot == 17),
            expected
        );
    }
    let actor = sim.player_mut(0).unwrap();
    let bounds = actor.hitbox();
    actor.pos.x += 40 - bounds.x1;
    actor.pos.y += 195 - bounds.y1;
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    let destination = sim
        .state
        .teleports
        .iter()
        .find(|t| t.player_id == 0)
        .unwrap()
        .destination;
    assert!(destination == Position::new(452, 77) || destination == Position::new(704, 387));
    advance(&mut runtime, &mut state, &mut sim, 32)?;
    let bounds = sim.player(0).unwrap().hitbox();
    assert_eq!((bounds.x1, bounds.y1), (destination.x, destination.y));
    Ok(())
}

fn editor_script(opponent: bool) -> Vec<u8> {
    editor_script_with_background(opponent, 100002)
}

fn editor_script_with_background(opponent: bool, background: u32) -> Vec<u8> {
    let mut code = vec![0, 11, 1, 0];
    code.extend_from_slice(&1000i32.to_le_bytes());
    for (slot, text) in [
        (0, "Příliš žluťoučký"),
        (2, "0106164F-4EAA-4B6E-B9E3-07C9211D4A21"),
    ] {
        code.extend([11, slot, 27]);
        for unit in text.encode_utf16().chain([0]) {
            code.extend(unit.to_le_bytes());
        }
    }
    let ret = [17, 0, 0, 0, 0, 0];
    code.extend(ret);
    let init = code.len() as u32;
    code.extend([0, 53]);
    code.extend(100001u32.to_le_bytes());
    code.extend([52, 0, 0, 0, 0, 0, 51, 46, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    code.extend(background.to_le_bytes());
    code.extend([51, 47]);
    for value in [13i32, 24, 121, 99] {
        code.push(0);
        code.extend(value.to_le_bytes());
    }
    code.push(83);
    let flags = if opponent { 12 } else { 4 };
    for value in [19i32, 0, 0, 800, 515, flags] {
        code.push(0);
        code.extend(value.to_le_bytes());
    }
    code.push(50);
    if opponent {
        code.push(101);
        for value in [2i32, 1, 100, 0] {
            code.push(0);
            code.extend(value.to_le_bytes());
        }
    }
    code.extend(ret);
    let empty = code.len() as u32;
    code.push(0);
    code.extend(ret);
    let enter = code.len() as u32;
    code.extend([0, 11, 3, 3, 0]);
    code.extend([85, 3, 1]);
    for value in [460i32, 200, 1] {
        code.push(0);
        code.extend(value.to_le_bytes());
    }
    code.extend(ret);
    let leave = code.len() as u32;
    code.extend([0, 11, 3, 0, 0, 0, 0, 0]);
    code.extend(ret);
    let mut bytes = Vec::new();
    for field in [code.len() as u32, 11, 4] {
        bytes.extend(field.to_le_bytes());
    }
    bytes.extend(code);
    for addr in [
        0, init, empty, empty, empty, empty, empty, enter, leave, empty, empty,
    ] {
        bytes.extend(addr.to_le_bytes());
    }
    bytes
}

fn editor_loading_screen() -> LevelAssets {
    LevelAssets::from([(
        100001,
        LevelAsset {
            width: 800,
            height: 600,
            frames: Vec::new(),
        },
    )])
}

fn editor_assets() -> LevelAssets {
    let mut assets = editor_loading_screen();
    assets.insert(
        100002,
        LevelAsset {
            width: 800,
            height: 515,
            frames: Vec::new(),
        },
    );
    assets
}

#[test]
fn roaming_opponents_only_retest_zones_after_a_change() -> Result<()> {
    let level = LevelSource::community(100006, &editor_script(true), editor_assets())?;
    let mut sim = EngineSimulation::new();
    let (mut runtime, mut state) = LevelRuntime::load_source(level, 4, &mut sim)?;
    assert_eq!(state.zones[0].occupants, 0);
    runtime.tick(&mut state, &mut sim, &[])?;
    assert!(sim.state.teleports.is_empty());
    sim.player_mut(36).unwrap().pos = Position::new(240, 230);
    runtime.tick(&mut state, &mut sim, &[])?;
    assert_eq!(state.zones[0].occupants, 1 << 4);
    assert_eq!(sim.state.teleports[0].player_id, 36);
    assert_eq!(sim.state.teleports[0].destination, Position::new(460, 200));
    sim.add_player(1, 1, 660, 300);
    runtime.tick(&mut state, &mut sim, &[])?;
    assert_eq!(state.zones[0].occupants, (1 << 4) | (1 << 1));
    sim.add_player(39, 2, 0, 0);
    runtime.tick(&mut state, &mut sim, &[])?;
    assert_eq!(state.zones[0].occupants, 1 << 4);
    let mut restored: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
    LevelRuntime::restore(&restored)?.tick(&mut restored, &mut sim, &[])?;
    assert_eq!(restored.zones[0].occupants, 1 << 4);
    sim.player_mut(1).unwrap().pos.x += 1;
    runtime.tick(&mut state, &mut sim, &[])?;
    assert_eq!(state.zones[0].occupants, (1 << 4) | (1 << 1));
    Ok(())
}

#[test]
fn editor_maps_resolve_shared_images_from_the_game_even_with_conflicting_entries() -> Result<()> {
    let stock = LevelSource::stock(STOCK_LEVELS[0])?;
    let (&background, image) = stock
        .assets()
        .iter()
        .find(|(_, a)| a.frames.is_empty() && (a.width, a.height) == (800, 515))
        .unwrap();
    let script = editor_script_with_background(false, background);
    let mut local = editor_loading_screen();
    local.insert(
        background,
        LevelAsset {
            width: 1,
            height: 1,
            ..Default::default()
        },
    );
    for supplied in [editor_loading_screen(), local] {
        let map = LevelSource::community(100006, &script, supplied)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 10, 10);
        let (_, state) = LevelRuntime::load_source(map, 4, &mut sim)?;
        let view = &state.views[0];
        assert_eq!(view.resource(), Some(background));
        assert_eq!((view.width, view.height), (image.width, image.height));
        state.validate()?;
    }
    Ok(())
}

#[test]
fn an_editor_map_cannot_load_an_absent_countdown_image() -> Result<()> {
    let mut assets = editor_assets();
    assets.remove(&100001);
    let source = LevelSource::community(100006, &editor_script(false), assets)?;
    let mut sim = EngineSimulation::new();
    let Err(error) = LevelRuntime::load_source(source, 4, &mut sim) else {
        panic!("map initialized without its countdown image");
    };
    assert!(format!("{error:#}").contains("missing level image"));
    Ok(())
}

#[test]
fn editor_bytecode_supplies_metadata_assets_and_collision_shapes() -> Result<()> {
    let assets = editor_assets();
    let bytes = editor_script(false);
    let level = LevelSource::community(100006, &bytes, assets.clone())?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 10, 10);
    let (mut runtime, mut state) = LevelRuntime::load_source(level, 4, &mut sim)?;
    assert_eq!(state.descriptor.title, "Příliš žluťoučký");
    assert_eq!(state.preface, 100001);
    assert_eq!(state.views[0].resource(), Some(100002));
    assert_eq!(sim.state.script_obstacles[0].bounds.x2, 121);
    assert_eq!(state.globals.get(&3), Some(&GlobalVarValue::Integer(19)));
    assert!(sim.state.teleports.is_empty());
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    assert!(sim.state.teleports.is_empty());
    sim.player_mut(0).unwrap().invisible = true;
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    assert_eq!(state.globals[&3], GlobalVarValue::Integer(0));
    sim.player_mut(0).unwrap().invisible = false;
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    assert_eq!(state.globals[&3], GlobalVarValue::Integer(19));
    assert_eq!(sim.state.teleports.len(), 1);
    assert_eq!(sim.state.teleports[0].destination, Position::new(460, 200));
    sim.remove_player(0);
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    assert_eq!(state.globals[&3], GlobalVarValue::Integer(0));
    let saved = postcard::to_allocvec(&state)?;
    let restored: LevelState = postcard::from_bytes(&saved)?;
    assert_eq!(state.content_hash()?, restored.content_hash()?);
    LevelRuntime::restore(&restored)?;
    let mut bad = bytes.clone();
    bad[13] = 255;
    assert!(LevelSource::community(100006, &bad, assets.clone()).is_err());
    assert!(LevelSource::community(100006, &bytes[..bytes.len() - 1], assets).is_err());
    Ok(())
}
