use super::*;

#[test]
fn editor_records_requested_opponents_before_randomization_and_spawn_checks() -> Result<()> {
    let script = r#"
        function Initialize()
            engine.insert_vampires()
            engine.insert_opponent(-1, 501, 200, -1)
        end
        function Start()
            engine.insert_opponent(3, 5, 65, 4)
        end
    "#;
    let (runtime, mut level) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    sim.set_seed(51);
    let mut reference = sim.clone();
    let mut expected = level.clone();
    let mut spawns = SpawnRequests::default();
    for callback in ["Initialize", "Start"] {
        runtime.call_with_spawns(&mut level, &mut sim, callback, &[], Some(&mut spawns))?;
        runtime.call(&mut expected, &mut reference, callback, &[])?;
    }
    assert_eq!(sim, reference);
    assert_eq!(level, expected);
    assert!(spawns.vampires);
    assert_eq!(
        spawns.opponents,
        [
            OpponentRequest {
                color: -1,
                hits: 501,
                speed_percent: 200,
                weapon: -1
            },
            OpponentRequest {
                color: 3,
                hits: 5,
                speed_percent: 65,
                weapon: 4
            },
        ]
    );
    assert!((0..8).contains(&sim.player(36).unwrap().color));
    Ok(())
}

fn scripted_runtime(script: &str, role: LevelRole) -> Result<(LevelRuntime, LevelState)> {
    let source = LevelSource::stock(STOCK_LEVELS[0])?;
    let state = LevelState::new(source.clone(), role);
    let program = Program::new().map_err(script_error)?;
    program.load(script, "level test").map_err(script_error)?;
    Ok((LevelRuntime { source, program }, state))
}

fn sound_calls(state: &LevelState) -> Vec<(i32, u8)> {
    state
        .effects
        .iter()
        .map(|effect| match *effect {
            LevelEffect::Sound { index, slot, .. } => (index, slot),
            _ => panic!("expected a sound, got {effect:?}"),
        })
        .collect()
}

#[test]
fn script_sounds_capture_the_bank_and_emitter_before_movement_and_slot_release() -> Result<()> {
    let script = r#"
        function Emit()
            local wall = engine.create_obstacle(100, 25, 180, 90)
            engine.bind_to_slot(engine.insert_view(wall), 10)
            engine.set_music(0, 0x10002)
            engine.play_slot_sound(1, 10)
            engine.set_position(wall, 200, 30)
            engine.set_active(wall, 0)
            engine.set_music(0, 0x10003)
            engine.play_slot_sound(2, 10)
            engine.set_music(0, 0)
            engine.hide_view(wall)
            engine.play_slot_sound(3, 10)
            engine.fire_shot(650, 200, 1, 10, 0x20)
            engine.bind_to_slot(wall, 255)
            engine.play_slot_sound(4, 10)
            engine.play_slot_sound(5, 0)
            engine.play_slot_sound(6, 100)
        end
    "#;
    for role in [LevelRole::Offline, LevelRole::Host, LevelRole::Client] {
        let (runtime, mut state) = scripted_runtime(script, role)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 320, 160);
        assert!(sim.place_pickup(crate::Weapon::Shotgun, crate::Position::new(480, 200)));
        runtime.call(&mut state, &mut sim, "Emit", &[])?;
        assert!(state.view_at_slot(10).is_none());
        let restored: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
        assert_eq!(restored, state);
        let cue = |index, slot, bank, source_x| LevelEffect::Sound {
            index,
            slot,
            bank,
            source_x,
        };
        assert_eq!(
            restored.effects,
            [
                cue(1, 10, 0x10002, Some(140)),
                cue(2, 10, 0x10003, Some(340)),
                cue(3, 10, 0x10003, Some(0)),
                LevelEffect::Shot {
                    x: 650,
                    y: 200,
                    direction: 1,
                    slot: 10,
                    flags: 0x20,
                    frames: vec![],
                    source_x: Some(200),
                },
                cue(4, 10, 0x10003, None),
                cue(
                    5,
                    0,
                    0x10003,
                    Some(sim.player(0).unwrap().bounds().center().x)
                ),
                cue(
                    6,
                    100,
                    0x10003,
                    Some(sim.state.pickups[0].bounds().center().x)
                ),
            ]
        );
    }
    Ok(())
}

#[test]
fn nested_release_preserves_surviving_slots_and_game_owned_streams_after_restore() -> Result<()> {
    let mut script = Vec::new();
    for field in [5u32, 1, 3] {
        script.extend(field.to_le_bytes());
    }
    script.extend([0, 17, 96, 3, 0]);
    script.extend(0u32.to_le_bytes());
    let source = LevelSource::community_with_resources(
        100006,
        &script,
        LevelAssets::new(),
        [u32::MAX].into_iter(),
    )?;
    let runtime = LevelRuntime::open(&source)?;
    let mut state = LevelState::new(source, LevelRole::Host);
    let mut sim = EngineSimulation::new();
    runtime
        .program
        .load(
            r#"
        function Build()
            local parent = engine.new_collection()
            local resource = engine.get_resource(-1)
            assert(resource ~= 0 and resource ~= parent)
            engine.free_object(resource)
            local child = engine.new_collection()
            local stream = engine.strm_create_mem(32, 32)
            engine.set_comm_strm(stream)
            engine.strm_write(stream, 7, 1)
            local function wall(slot)
                local wall = engine.create_obstacle(slot, 20, slot + 5, 50)
                return engine.bind_to_slot(engine.insert_view(wall), slot)
            end
            engine.collection_insert(parent, -1, wall(10))
            engine.collection_insert(parent, -1, 0)
            engine.collection_insert(parent, -1, child)
            engine.collection_insert(child, -1, wall(11))
            engine.collection_insert(child, -1, stream)
            wall(12)
            return parent
        end
    "#,
            "ownership setup",
        )
        .map_err(script_error)?;
    let parent = runtime.call(&mut state, &mut sim, "Build", &[])?;
    let dropped = state.view_at_slot(11).unwrap().id;
    let survivor = state.view_at_slot(12).unwrap().id;
    let stream = state.comm_stream;
    let mut restored: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
    let restored_runtime = LevelRuntime::restore(&restored)?;
    let mut resumed = sim.clone();
    runtime.call(&mut state, &mut sim, "Describe", &[parent])?;
    restored_runtime.call(&mut restored, &mut resumed, "Describe", &[parent])?;
    assert_eq!(state, restored);
    assert_eq!(sim, resumed);
    assert!(restored.collections.is_empty());
    assert!(restored.streams[&stream].script_released);
    assert_eq!(restored.streams[&stream].bytes, [7]);
    assert_eq!(restored.views.len(), 2);
    assert!(restored.view_at_slot(10).is_some());
    assert!(restored.view_at_slot(11).is_none());
    assert_eq!(restored.view_at_slot(12).unwrap().id, survivor);
    assert_eq!(resumed.state.script_obstacles.len(), 2);
    assert!(!resumed
        .state
        .script_obstacles
        .iter()
        .any(|o| o.id == dropped));
    let mut checkpoint: LevelState = postcard::from_bytes(&postcard::to_allocvec(&restored)?)?;
    let runtime = LevelRuntime::restore(&checkpoint)?;
    runtime
        .program
        .load(
            r#"
        function Rebind(dead, stream)
            assert(not pcall(engine.insert_view, dead))
            local replacement = engine.create_image(2, 4, 0x10013)
            assert(replacement ~= dead)
            engine.bind_to_slot(replacement, 12)
            engine.set_comm_strm(engine.strm_create_mem(32, 32))
            assert(not pcall(engine.strm_get_size, stream))
            return replacement
        end
    "#,
            "restored ownership",
        )
        .map_err(script_error)?;
    let replacement = runtime.call(
        &mut checkpoint,
        &mut resumed,
        "Rebind",
        &[dropped as i32, stream],
    )?;
    assert_eq!(checkpoint.view_at_slot(12).unwrap().id, replacement as u32);
    assert_eq!(checkpoint.views[1].id, survivor);
    assert_eq!(checkpoint.views[1].slot, u8::MAX);
    checkpoint.validate()?;
    checkpoint.slots.insert(11, dropped);
    assert!(LevelRuntime::restore(&checkpoint).is_err());
    Ok(())
}

#[test]
fn retained_views_can_be_reinserted_but_released_views_never_accumulate() -> Result<()> {
    let script = r#"
        function Initialize()
            local mine = engine.insert_view(engine.create_mine(100, 100))
            local other = engine.insert_view(engine.create_mine(100, 100))
            engine.bind_to_slot(other, 11)
            assert(engine.remove_view(mine, 0) == mine)
            engine.insert_view(mine)
            local owned = engine.new_collection()
            engine.collection_insert(owned, -1, mine)
            engine.collection_remove(owned, 0, 1, 0)
            engine.collection_insert(owned, -1, engine.bind_to_slot(mine, 12))
            engine.collection_resize(owned, 0, 1)
            assert(engine.get_slot(12) == 0)
            assert(not pcall(engine.insert_view, mine))
            for i = 1, 512 do
                local image = engine.insert_view(engine.create_image(1, i, 0x10013))
                if i % 2 == 0 then
                    engine.collection_insert(owned, -1, image)
                    engine.collection_remove(owned, 0, 1, 1)
                else
                    engine.remove_view(image, 1)
                end
                assert(not pcall(engine.insert_view, image))
            end
            engine.free_object(owned)
        end
        function Shutdown()
            assert(engine.get_slot(11) ~= 0)
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    assert_eq!(state.views.len(), 1);
    assert_eq!(sim.state.mines.len(), 1);
    assert_eq!(
        state.view_at_slot(11).unwrap().depth_order,
        sim.state.mines[0].depth_order
    );
    state.validate()?;
    runtime.shutdown(&mut state, &mut sim)?;
    assert!(state.views.is_empty());
    assert!(sim.state.mines.is_empty());
    state.validate()
}

#[test]
fn moving_a_script_mine_preserves_its_timer_and_script_link() -> Result<()> {
    let script = r#"
        function Initialize()
            engine.set_insert_mode(1)
            engine.bind_to_slot(engine.insert_view(engine.create_mine(100, 125)), 10)
        end
        function Move()
            local mine = engine.get_slot(10)
            engine.set_position(mine, 400, 300)
            engine.set_order_axis(mine, -4)
            engine.set_opacity(mine, 112)
            engine.hide_view(mine)
        end
        function Reveal()
            engine.show_view(engine.get_slot(10))
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 415, 290);
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    let view = state.view_at_slot(10).unwrap();
    assert_eq!(
        (view.x, view.y, view.width, view.height, view.depth()),
        (85, 105, 31, 18, 109)
    );
    assert_eq!(sim.state.mines[0].pos, crate::Position::new(85, 105));
    runtime.step(&mut state, &mut sim, &[], 1000)?;
    runtime.call(&mut state, &mut sim, "Move", &[])?;
    let view = state.view_at_slot(10).unwrap();
    let mine = sim.state.mines[0];
    assert!(!view.is_visible());
    assert_eq!(view.opacity, Some(112));
    assert_eq!(view.depth(), 314);
    assert!(view.depth_order < 0);
    assert_eq!(mine.depth_order, view.depth_order);
    assert_eq!(mine.pos, crate::Position::new(400, 300));
    assert_eq!((mine.placed_ms, mine.frame), (0, 14));
    sim.validate().unwrap();
    runtime.call(&mut state, &mut sim, "Reveal", &[])?;
    runtime.step(&mut state, &mut sim, &[], 999)?;
    assert!(state.view_at_slot(10).unwrap().is_visible());
    assert!(!sim.state.mines[0].armed);
    runtime.step(&mut state, &mut sim, &[], 1)?;
    assert!(sim.state.mines.is_empty());
    assert!(state.view_at_slot(10).is_none());
    assert_eq!(sim.state.explosions[0].pos, crate::Position::new(365, 267));
    state.validate()
}

#[test]
fn armed_mines_keep_their_trigger_but_explode_at_the_moved_view_after_restore() -> Result<()> {
    let script = r#"
        function Initialize()
            engine.set_insert_mode(1)
            for slot = 10, 11 do
                engine.bind_to_slot(engine.insert_view(engine.create_mine(100, 125)), slot)
            end
            engine.register_timer(0, 2010, 0)
        end
        function Timer()
            local mine = engine.get_slot(10)
            engine.set_position(mine, 400, 300)
            engine.set_active(mine, 0)
            local other = engine.get_slot(11)
            engine.set_position(other, 600, 400)
            engine.remove_view(other, 1)
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 415, 290);
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    runtime.step(&mut state, &mut sim, &[], 2000)?;
    assert!(sim.state.mines.iter().all(|mine| mine.armed));
    let mut same_tick = sim.clone();
    let mut moving = state.clone();
    same_tick.player_mut(0).unwrap().pos = crate::Position::new(100, 100);
    runtime.step(&mut moving, &mut same_tick, &[], 10)?;
    runtime.step(&mut state, &mut sim, &[], 10)?;
    assert!(sim.mine_views.is_empty());
    assert_eq!(sim.state.mines.len(), 1);
    assert_eq!(sim.state.mines[0].pos, crate::Position::new(85, 105));
    assert_eq!(state.view_at_slot(10).unwrap().x, 400);
    assert!(state.view_at_slot(11).is_none());
    let mut resumed: EngineSimulation = postcard::from_bytes(&postcard::to_allocvec(&sim)?)?;
    let mut restored: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
    let mut restored_runtime = LevelRuntime::restore(&restored)?;
    assert_eq!(sim, resumed);
    resumed.player_mut(0).unwrap().pos = crate::Position::new(100, 100);
    restored_runtime.step(&mut restored, &mut resumed, &[], 1)?;
    for (state, sim) in [(restored, resumed), (moving, same_tick)] {
        assert!(sim.mine_views.is_empty());
        assert!(sim.state.mines.is_empty());
        assert!(state.views.is_empty());
        assert_eq!(sim.state.explosions.len(), 1);
        assert_eq!(sim.state.explosions[0].pos, crate::Position::new(365, 267));
        state.validate()?;
    }
    Ok(())
}

#[test]
fn blast_chains_follow_live_mine_bounds_in_reverse_paint_order() -> Result<()> {
    let script = r#"
        function Initialize()
            for layer = 0, 2 do
                engine.set_insert_mode(layer)
                local mine = engine.create_mine(700, 400)
                engine.set_position(mine, 85, 310 - layer * 30)
                engine.bind_to_slot(engine.insert_view(mine), 10 + layer)
            end
        end
        function Move()
            engine.set_position(engine.get_slot(10), 450, 310)
            engine.set_position(engine.get_slot(11), 425, 280)
            engine.set_position(engine.get_slot(12), 400, 250)
            engine.hide_view(engine.get_slot(12))
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    runtime.step(&mut state, &mut sim, &[], 2000)?;
    assert!(sim.state.mines.iter().all(|mine| mine.pos.x == 85));
    runtime.call(&mut state, &mut sim, "Move", &[])?;
    let source = crate::Position::new(390, 250);
    sim.state.obstacles.push(source.rect(2, 2));
    sim.explode(source.rect(101, 84), crate::NO_OWNER);
    runtime.step(&mut state, &mut sim, &[], 142)?;
    let blasts: Vec<_> = sim
        .state
        .explosions
        .iter()
        .map(|e| (e.pos.x, e.pos.y))
        .collect();
    assert_eq!(blasts, [(390, 250), (365, 217), (390, 247), (415, 277)]);
    assert!(sim.state.mines.is_empty());
    assert!(state.views.is_empty());
    state.validate()
}

#[test]
fn detonated_script_mines_are_unbound_after_a_restored_tick() -> Result<()> {
    let script = r#"
        function Initialize()
            local mine = engine.insert_view(engine.create_mine(100, 125))
            engine.bind_to_slot(mine, 10)
            engine.bind_to_slot(engine.insert_view(engine.create_mine(540, 300)), 11)
            engine.bind_to_slot(engine.create_mine(100, 125), 12)
        end
        function Shutdown()
            assert(engine.get_slot(10) == 0)
            assert(engine.get_slot(11) ~= 0)
            assert(engine.get_slot(12) ~= 0)
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    sim.place_mine(710, 450);
    let independent = sim.state.mines[2];
    let mut resumed = sim.clone();
    let mut restored: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
    let mut restored_runtime = LevelRuntime::restore(&restored)?;
    runtime.step(&mut state, &mut sim, &[], 2000)?;
    let expired = resumed.tick_with_elapsed(&[], 2000);
    restored_runtime.tick(&mut restored, &mut resumed, &expired)?;
    assert_eq!(state, restored);
    assert_eq!(sim, resumed);
    assert_eq!(sim.state.explosions.len(), 1);
    assert_eq!(state.views.len(), 2);
    assert!(state.view_at_slot(10).is_none());
    assert!(state.view_at_slot(11).unwrap().inserted);
    assert!(!state.view_at_slot(12).unwrap().inserted);
    state.validate()?;
    runtime.shutdown(&mut state, &mut sim)?;
    assert_eq!(sim.state.mines.len(), 1);
    assert_eq!(sim.state.mines[0].depth_order, independent.depth_order);
    Ok(())
}

#[test]
fn animation_markers_follow_rebinding_and_stop_after_the_emitter_is_released() -> Result<()> {
    let animation = LevelAsset {
        width: 10,
        height: 10,
        frames: vec![
            LevelFrame {
                duration_ms: 10,
                ..Default::default()
            },
            LevelFrame {
                duration_ms: 10,
                markers: vec![1, 2],
                ..Default::default()
            },
        ],
    };
    let mut script = Vec::new();
    for field in [7u32, 1, 3] {
        script.extend(field.to_le_bytes());
    }
    script.extend([0, 17, 0, 0, 0, 0, 0]);
    script.extend(0u32.to_le_bytes());
    let source =
        LevelSource::community(100006, &script, [(FIRST_LEVEL_RESOURCE, animation)].into())?;
    for seek in [false, true] {
        let runtime = LevelRuntime::open(&source)?;
        let mut state = LevelState::new(source.clone(), LevelRole::Offline);
        let mut sim = EngineSimulation::new();
        runtime
            .program
            .load(
                r#"
            local function insert(slot)
                local view = engine.create_anim(0, 0, 3, {100000})
                return engine.bind_to_slot(engine.insert_view(view), slot)
            end
            function Initialize(seek)
                local first = insert(10)
                insert(11)
                local last = insert(12)
                if seek ~= 0 then
                    engine.seek_anim(first, 1)
                    engine.seek_anim(last, 1)
                end
            end
            function ImageNotify(slot, marker)
                local count = engine.get_global(1)
                if count == 0 then
                    assert(slot == 10 and marker == 1)
                    engine.free_object(engine.get_slot(11))
                    engine.remove_view(engine.get_slot(10), 1)
                    insert(10)
                elseif count == 1 then
                    assert(slot == 12 and marker == 1)
                    engine.bind_to_slot(engine.get_slot(12), 13)
                else
                    assert(count == 2 and slot == 13 and marker == 2)
                end
                engine.set_global(1, count + 1)
                return 0
            end
        "#,
                "marker ownership",
            )
            .map_err(script_error)?;
        runtime.call(&mut state, &mut sim, "Initialize", &[i32::from(seek)])?;
        if !seek {
            state.now_ms = 10;
            runtime.advance_animations(&mut state, &mut sim)?;
        }
        assert_eq!(state.globals[&1], GlobalVarValue::Integer(3));
        assert_eq!(state.views.len(), 2);
        assert_eq!(state.view_at_slot(10).unwrap().frame, 0);
        assert_eq!(state.view_at_slot(13).unwrap().frame, 1);
        state.validate()?;
    }
    Ok(())
}

#[test]
fn frame_markers_and_end_notifications_follow_arena_attachment() -> Result<()> {
    let script = r#"
        function ImageNotify(slot, marker)
            engine.play_slot_sound(marker, slot)
        end
        function Initialize()
            local view = engine.create_anim(0, 0, 0, {65714})
            engine.insert_view(engine.bind_to_slot(view, 10))
            engine.play_anim(view, 0)
        end
        function Probe()
            local view = engine.get_slot(10)
            engine.seek_anim(view, 0)
            engine.seek_anim(view, 2)
            engine.play_anim(view, 0)
            engine.pause_anim(view)
        end
        function Detach()
            local view = engine.remove_view(engine.get_slot(10), 0)
            engine.bind_to_slot(view, 10)
        end
        function Attach()
            engine.insert_view(engine.get_slot(10))
        end
        function Shutdown()
            Probe()
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    state.stopped = true;
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    state.now_ms = 1000;
    runtime.advance_animations(&mut state, &mut sim)?;
    let view = state.view_at_slot(10).unwrap();
    assert_eq!((view.frame, view.playing), (10, false));
    runtime.call(&mut state, &mut sim, "Probe", &[])?;
    assert!(state.effects.is_empty());
    state.stopped = false;
    let marker = (0, 10);
    let end = (i32::from(u16::MAX), 10);
    runtime.call(&mut state, &mut sim, "Probe", &[])?;
    assert_eq!(sound_calls(&state), [marker, end]);
    state.effects.clear();
    runtime.call(&mut state, &mut sim, "Detach", &[])?;
    runtime.call(&mut state, &mut sim, "Probe", &[])?;
    assert!(state.effects.is_empty());
    runtime.call(&mut state, &mut sim, "Attach", &[])?;
    state.now_ms += 1000;
    runtime.advance_animations(&mut state, &mut sim)?;
    assert_eq!(sound_calls(&state), [end]);
    state.effects.clear();
    runtime.shutdown(&mut state, &mut sim)?;
    assert!(state.effects.is_empty());
    state.validate()
}

#[test]
fn bedtime_mouse_aim_and_death_follow_the_host_in_both_lanes() -> Result<()> {
    let start = |role| -> Result<_> {
        let mut sim = EngineSimulation::new();
        let (runtime, state) =
            LevelRuntime::load_with_role(LevelSource::stock(65856)?, 17, &mut sim, role)?;
        Ok((runtime, state, sim))
    };
    for (zone, side, muzzle_x, sprite_y, direction, shot) in [
        (0, 1, -10, -30, crate::LEFT, 65773),
        (1, 0, 65, -25, crate::RIGHT, 65769),
    ] {
        let (mut host, mut arena, mut sim) = start(LevelRole::Host)?;
        let (mut client, mut replica, mut peer) = start(LevelRole::Client)?;
        let rock = arena
            .views
            .iter()
            .find(|view| view.resource() == Some(65606))
            .unwrap();
        let (x, y) = (rock.x, rock.y);
        for packet in [[3, 0], [1, side], [2, side]] {
            host.step(&mut arena, &mut sim, &[], 355)?;
            client.step(&mut replica, &mut peer, &[], 355)?;
            if packet[0] == 1 {
                sim.set_seed(1);
                host.call(&mut arena, &mut sim, "EnterZone", &[zone, 0])?;
            }
            assert!(arena.effects.contains(&LevelEffect::Packet(packet.into())));
            client.receive(&mut replica, &mut peer, &packet)?;
        }
        for state in [&arena, &replica] {
            let mouse = state.view_at_slot(9).unwrap();
            assert_eq!(mouse.resource(), Some(shot));
            assert_eq!((mouse.x, mouse.y), (x + 13, y + sprite_y));
            assert!(state.effects.contains(&LevelEffect::Shot {
                x: x + muzzle_x,
                y: y + 10,
                direction,
                slot: 9,
                flags: 1,
                frames: vec![],
                source_x: None,
            }));
        }
        assert!(arena.view_at_slot(10).is_some());
        assert!(replica.view_at_slot(10).is_none());
        host.hit(&mut arena, &mut sim, 10, 0, direction)?;
        assert!(arena.effects.contains(&LevelEffect::Packet(vec![0, 10])));
        client.receive(&mut replica, &mut peer, &[0, 10])?;
        host.step(&mut arena, &mut sim, &[], 355)?;
        client.step(&mut replica, &mut peer, &[], 355)?;
        for state in [&arena, &replica] {
            let mouse = state.view_at_slot(9).unwrap();
            assert!(state.view_at_slot(10).is_none());
            assert_eq!(mouse.resource(), Some(shot + 1));
            assert_eq!((mouse.frame, mouse.playing), (5, false));
        }
    }
    Ok(())
}

#[test]
fn eight_bit_breakables_keep_their_own_collision_until_the_last_frame() -> Result<()> {
    let mut sim = EngineSimulation::new();
    let (mut client, mut state) =
        LevelRuntime::load_with_role(LevelSource::stock(65859)?, 17, &mut sim, LevelRole::Client)?;
    for (slot, target, resource, hits, hits_per_frame) in [
        (10, 11, 65790, 9, 3),
        (12, 13, 65792, 4, 2),
        (14, 15, 65793, 4, 2),
        (16, 17, 65791, 2, 1),
    ] {
        let frames = &state.source.asset(resource).unwrap().frames;
        let frame_ms = frames[0].duration_ms;
        let last = frames.len() - 1;
        for hit in 1..hits {
            client.receive(&mut state, &mut sim, &[2, target])?;
            client.step(&mut state, &mut sim, &[], frame_ms)?;
            let prop = state.view_at_slot(slot).unwrap();
            assert_eq!(prop.resource(), Some(resource));
            assert_eq!((prop.frame, prop.playing), (hit / hits_per_frame, false));
        }
        client.receive(&mut state, &mut sim, &[2, target])?;
        let current = state.view_at_slot(slot).unwrap().frame;
        let remaining = (last - current) as u32 * frame_ms;
        client.step(&mut state, &mut sim, &[], remaining - 1)?;
        assert!(state.view_at_slot(target).is_some());
        assert!(sim.state.script_obstacles.iter().any(|o| o.slot == target));
        client.step(&mut state, &mut sim, &[], 1)?;
        assert!(state.view_at_slot(target).is_none());
        assert!(!sim.state.script_obstacles.iter().any(|o| o.slot == target));
        let rubble = state.view_at_slot(slot).unwrap();
        assert_eq!((rubble.frame, rubble.playing), (last, false));
        assert_eq!(rubble.depth_offset, -120);
    }
    state.validate()
}

#[test]
fn visibility_changes_preserve_animation_clocks_and_marker_ownership() -> Result<()> {
    let script = r#"
        function Initialize()
            local function animation(slot)
                return engine.bind_to_slot(engine.create_anim(0, 0, 1, {65714}), slot)
            end
            engine.hide_view(engine.insert_view(animation(10)))
            engine.insert_view(engine.hide_view(animation(11)))
            local paused = engine.insert_view(engine.create_anim(0, 0, 1, {65714}))
            engine.pause_anim(paused)
            engine.bind_to_slot(engine.hide_view(paused), 12)
            engine.play_anim(animation(13), 0)
        end
        function Reveal()
            engine.show_view(engine.get_slot(10))
            engine.show_view(engine.get_slot(12))
        end
        function ImageNotify(slot, marker)
            engine.play_slot_sound(marker, slot)
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    state.now_ms = 150;
    runtime.advance_animations(&mut state, &mut sim)?;
    for slot in [10, 11, 13] {
        let view = state.view_at_slot(slot).unwrap();
        assert!(!view.is_visible());
        assert_eq!((view.frame, view.playing), (2, true));
    }
    assert_eq!(sound_calls(&state), [(0, 10), (0, 11)]);
    state.effects.clear();
    runtime.call(&mut state, &mut sim, "Reveal", &[])?;
    state.now_ms = 213;
    runtime.advance_animations(&mut state, &mut sim)?;
    let revealed = state.view_at_slot(10).unwrap();
    assert!(revealed.is_visible());
    assert_eq!(revealed.frame, 3);
    let paused = state.view_at_slot(12).unwrap();
    assert!(paused.is_visible());
    assert_eq!((paused.frame, paused.playing), (0, false));
    state.now_ms = 710;
    runtime.advance_animations(&mut state, &mut sim)?;
    assert_eq!(
        sound_calls(&state),
        [10, 11].map(|slot| (i32::from(u16::MAX), slot))
    );
    assert!(state.views.iter().all(|view| !view.playing));
    state.validate()
}

#[test]
fn attaching_a_running_track_notifies_before_resuming_the_same_view() -> Result<()> {
    let script = r#"
        function Initialize()
            local view = engine.create_anim(0, 0, 0, {65714})
            engine.play_anim(engine.bind_to_slot(view, 10), 0)
        end
        function Attach()
            local view = engine.get_slot(10)
            engine.insert_view(view)
            assert(engine.is_animation_playing(view) == 1)
        end
        function ImageNotify(slot, marker)
            if marker == 65535 then
                local view = engine.get_slot(slot)
                assert(engine.is_animation_playing(view) == 0)
                engine.bind_to_slot(view, 11)
            end
            engine.play_slot_sound(marker, slot)
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    state.now_ms = 89;
    runtime.advance_animations(&mut state, &mut sim)?;
    runtime.call(&mut state, &mut sim, "Attach", &[])?;
    assert_eq!(sound_calls(&state), [(i32::from(u16::MAX), 10)]);
    state.effects.clear();
    state.now_ms = 159;
    runtime.advance_animations(&mut state, &mut sim)?;
    assert_eq!(state.view_at_slot(11).unwrap().frame, 1);
    state.now_ms += 1;
    runtime.advance_animations(&mut state, &mut sim)?;
    assert_eq!(sound_calls(&state), [(0, 11)]);
    state.validate()
}

#[test]
fn track_changes_only_preserve_flags_for_the_keep_sentinel() -> Result<()> {
    let script = r#"
        function Initialize()
            local view = engine.create_anim(0, 0, 0, {65714, 65732})
            engine.insert_view(engine.hide_view(view))
            engine.set_anim(view, 1, -3)
            assert(engine.is_animation_playing(view) == 1)
            engine.set_anim(view, 0, -1)
            assert(engine.is_animation_playing(view) == 1)
            engine.set_anim(view, 1, -2)
            assert(engine.is_animation_playing(view) == 0)
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    state.validate()
}

#[test]
fn animation_mask_and_opacity_follow_the_reused_frame_image() -> Result<()> {
    let script = r#"
        function Initialize()
            local view = engine.create_anim(0, 0, 0, {65767, 65769, 65714})
            engine.set_image_mask(view, 65606)
            engine.set_opacity(view, 96)
            engine.insert_view(engine.bind_to_slot(view, 10))
        end
        function Switch(track)
            engine.set_anim(engine.get_slot(10), track, 0)
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    for (track, overrides) in [
        (0, (Some(65606), Some(96))),
        (1, (Some(65606), Some(96))),
        (2, (None, None)),
        (0, (None, None)),
    ] {
        runtime.call(&mut state, &mut sim, "Switch", &[track])?;
        let view = state.view_at_slot(10).unwrap();
        assert_eq!((view.mask, view.opacity), overrides, "track {track}");
    }
    state.validate()
}

#[test]
fn seeking_runs_markers_before_later_frame_motion_and_preserves_playback_time() -> Result<()> {
    let script = r#"
        function Initialize()
            local walker = engine.create_anim(0, 0, 1, {65732})
            engine.insert_view(engine.bind_to_slot(walker, 10))
        end
        function Seek(frame, replace)
            engine.set_global(3, replace)
            engine.seek_anim(engine.get_slot(10), frame)
        end
        function ImageNotify(slot, marker)
            engine.play_slot_sound(marker, slot)
            if engine.get_global(3) ~= 0 then
                engine.remove_view(engine.get_slot(slot), 1)
                Initialize()
            elseif marker == 0 then
                engine.set_position(engine.get_slot(slot), 100, 100)
            end
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    state.now_ms = 20;
    runtime.call(&mut state, &mut sim, "Seek", &[5, 0])?;
    let walker = state.view_at_slot(10).unwrap();
    assert_eq!((walker.frame, walker.x, walker.y), (5, 103, 118));
    state.now_ms = 47;
    runtime.advance_animations(&mut state, &mut sim)?;
    let walker = state.view_at_slot(10).unwrap();
    assert_eq!((walker.frame, walker.x, walker.y), (6, 105, 124));
    for frame in [-1, 8] {
        runtime.call(&mut state, &mut sim, "Seek", &[frame, 0])?;
        assert_eq!(state.view_at_slot(10).unwrap().frame, 7);
        assert_eq!(sound_calls(&state), [(0, 10), (1, 10)]);
        state.effects.clear();
        runtime.call(&mut state, &mut sim, "Seek", &[5, 0])?;
    }
    let original = state.view_at_slot(10).unwrap().id;
    runtime.call(&mut state, &mut sim, "Seek", &[1, 1])?;
    let replacement = state.view_at_slot(10).unwrap();
    assert_ne!(replacement.id, original);
    assert_eq!(replacement.frame, 0);
    state.validate()
}

#[test]
fn changing_the_level_track_keeps_the_previous_sound_bank_until_replaced() -> Result<()> {
    let script = r#"
        function Select(track, bank)
            engine.set_music(track, bank)
        end
    "#;
    let (runtime, mut stage) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    for (track, bank, expected) in [
        (0, 0, 0),
        (65863, 65538, 65538),
        (0, 0, 65538),
        (0, 65539, 65539),
    ] {
        runtime.call(&mut stage, &mut sim, "Select", &[track, bank])?;
        assert_eq!((stage.music, stage.sound_bank), (track as u32, expected));
    }
    Ok(())
}

#[test]
fn raster_operands_resolve_before_replacing_the_view_or_loading_image() -> Result<()> {
    let script = r#"
        function Initialize()
            local image = engine.create_image(0, 0, 0x10013)
            engine.set_image_mask(image, 0x10013)
            engine.load_preface(65847)
            local frames = engine.new_collection()
            engine.collection_insert(frames, 0, engine.get_resource(0x100c4))
            assert(not pcall(engine.fire_shot_ex, 200, 200, 0, 0, 1, frames))
            engine.free_object(frames)
            for _, resource in ipairs({0x100c4, 100010}) do
                assert(not pcall(engine.load_preface, resource))
                assert(not pcall(engine.set_image_mask, image, resource))
                assert(engine.set_image_mask(0, resource) == 0)
            end
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    assert_eq!(state.preface, 65847);
    assert_eq!(state.views[0].mask, Some(0x10013));
    assert!(state.effects.is_empty());
    assert!(sim.state.bullets.is_empty());
    LevelRuntime::restore(&state)?;
    for bad_image in [0x100c4, 100010] {
        let mut checkpoint = state.clone();
        checkpoint.preface = bad_image;
        assert!(LevelRuntime::restore(&checkpoint).is_err());
        checkpoint.preface = state.preface;
        checkpoint.views[0].mask = Some(bad_image);
        assert!(LevelRuntime::restore(&checkpoint).is_err());
    }
    Ok(())
}

#[test]
fn snapshots_distinguish_source_opacity_from_a_script_override() -> Result<()> {
    let script = r#"
        function Initialize()
            local function image(x)
                return engine.create_image(x, 0, 0x10075)
            end
            image(0)
            engine.set_opacity(image(1), 255)
            engine.set_opacity(image(2), 128)
            engine.set_opacity(image(3), 0)
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Host)?;
    runtime.call(&mut state, &mut EngineSimulation::new(), "Initialize", &[])?;
    let restored: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
    assert_eq!(
        restored
            .views
            .iter()
            .map(|view| view.opacity)
            .collect::<Vec<_>>(),
        [None, Some(255), Some(128), Some(0)]
    );
    Ok(())
}

#[test]
fn insert_mode_returns_and_places_views_in_the_low_byte_layer() -> Result<()> {
    let script = r#"
        function Place(layer)
            local selected = engine.set_insert_mode(layer)
            engine.insert_view(engine.create_obstacle(10, 20, 15, 25))
            return selected
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    for (input, expected) in [(0x100, 0), (0x201, 1), (-254, 2)] {
        let selected = runtime.call(&mut state, &mut sim, "Place", &[input])?;
        assert_eq!(selected, expected);
        assert_eq!(state.views.last().unwrap().layer, expected as u8);
    }
    assert!(runtime
        .call(&mut state, &mut sim, "Place", &[0x103])
        .is_err());
    assert_eq!(state.layer, 2);
    assert_eq!(state.views.len(), 3);
    state.validate()
}

#[test]
fn shared_shot_and_blast_targets_use_opposite_ends_of_the_scene_order() -> Result<()> {
    let script = r#"
        function Cover(layer, depth, transparent)
            engine.set_insert_mode(layer)
            local cover = engine.create_obstacle(175, 94, 226, 131)
            engine.set_order_axis(cover, depth)
            engine.enable_fire_through(cover, transparent)
            engine.bind_to_slot(engine.insert_view(cover), 20)
        end
    "#;
    for (layer, depth, transparent, first, last) in [
        (0, 200, 0, 20, 1),
        (1, 130, 0, 20, 1),
        (1, 131, 0, 1, 20),
        (1, 132, 0, 1, 20),
        (2, 0, 0, 1, 20),
        (0, 0, 1, 1, 1),
        (2, 0, 1, 1, 1),
    ] {
        let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 50, 100);
        sim.add_player(1, 1, 200, 100);
        runtime.call(&mut state, &mut sim, "Cover", &[layer, depth, transparent])?;
        let mut blast: EngineSimulation = postcard::from_bytes(&postcard::to_allocvec(&sim)?)?;
        let victim = |sim: &EngineSimulation| {
            sim.state.events.iter().find_map(|event| match event {
                GameEvent::Hit { victim, .. } => Some(*victim),
                _ => None,
            })
        };
        for x in [150, 180] {
            let mut shot = sim.clone();
            shot.spawn_shot(x, 94, crate::RIGHT, 0, 1);
            if x == 150 {
                shot.tick_with_elapsed(&[], 50);
            }
            assert!(shot.state.bullets.is_empty());
            assert_eq!(
                victim(&shot),
                Some(first),
                "shot at {x}, layer {layer}, depth {depth}"
            );
            assert_eq!(shot.player(1).unwrap().is_alive, first == 20);
        }
        blast.explode(blast.player(1).unwrap().hitbox(), 0);
        blast.tick_with_elapsed(&[], 142);
        assert_eq!(
            victim(&blast),
            Some(last),
            "blast on layer {layer}, depth {depth}"
        );
        assert_eq!(blast.player(1).unwrap().is_alive, last == 20);
    }
    Ok(())
}

#[test]
fn moving_cover_joins_equal_depth_on_the_side_it_approached_from() -> Result<()> {
    let script = r#"
        function Cover()
            engine.set_insert_mode(1)
            local wall = engine.create_obstacle(175, 94, 226, 131)
            engine.set_order_axis(wall, 131)
            engine.bind_to_slot(engine.insert_view(wall), 20)
        end
        function Move(y)
            local wall = engine.get_slot(20)
            engine.set_position(wall, 0, y)
            engine.set_position(wall, 0, 0)
            engine.hide_view(wall)
            engine.show_view(wall)
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Cover", &[])?;
    sim.add_player(1, 1, 200, 100);
    for y in [0, 1, -1] {
        runtime.call(&mut state, &mut sim, "Move", &[y])?;
        let mut shot = sim.clone();
        shot.spawn_shot(180, 95, crate::RIGHT, 0, 1);
        assert_eq!(shot.player(1).unwrap().is_alive, y <= 0);
    }
    Ok(())
}

#[test]
fn player_insertion_after_cover_preserves_equal_depth_across_rounds() -> Result<()> {
    let script = r#"
        function Initialize()
            engine.set_insert_mode(1)
            local cover = engine.create_obstacle(175, 25, 226, 62)
            engine.set_order_axis(cover, 62)
            engine.bind_to_slot(engine.insert_view(cover), 20)
            engine.set_active(cover, 0)
            engine.insert_bulanci()
            engine.set_active(cover, 1)
            local second = engine.create_obstacle(175, 25, 226, 62)
            engine.set_order_axis(second, 62)
            engine.bind_to_slot(engine.insert_view(second), 21)
        end
        function Uncover()
            engine.hide_view(engine.get_slot(20))
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 0, 0);
    sim.pending_spawn_points.push(crate::Position::new(200, 31));
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    let player = sim.player(0).unwrap();
    assert_eq!(player.hitbox().y2, state.views[0].depth());
    assert!(player.depth_order > state.views[0].depth_order);
    let covered = |mut sim: EngineSimulation| {
        sim.spawn_shot(180, 30, crate::RIGHT, 1, 1);
        assert!(sim.state.bullets.is_empty());
        sim.player(0).unwrap().is_alive
    };
    assert!(covered(sim.clone()));
    runtime.call(&mut state, &mut sim, "Uncover", &[])?;
    assert!(!covered(sim.clone()));
    sim.start_round(crate::RoundRules::default(), 0);
    sim.validate().unwrap();
    assert!(covered(sim));
    Ok(())
}

#[test]
fn foreground_cover_and_an_actor_at_a_corner_clip_movement_in_scene_order() -> Result<()> {
    let script = r#"
        function Cover(layer)
            engine.set_insert_mode(layer)
            local wall = engine.create_obstacle(130, 224, 181, 261)
            engine.enable_fire_through(wall, 1)
            engine.insert_view(wall)
        end
    "#;
    for (layer, x) in [(0, 104), (2, 106)] {
        let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        runtime.call(&mut state, &mut sim, "Cover", &[layer])?;
        sim.add_player(0, 0, 157, 170);
        sim.add_player(1, 1, 100, 200);
        let inputs = [
            None,
            Some(FrameInputs {
                right: true,
                ..Default::default()
            }),
        ];
        sim.tick(&inputs);
        sim.tick_with_elapsed(&inputs, 48);
        assert_eq!(sim.player(1).unwrap().pos.x, x);
    }
    Ok(())
}

#[test]
fn view_order_tracks_insertion_reinsertion_and_movement_through_equal_depth() -> Result<()> {
    let script = r#"
        function Initialize(layer)
            engine.set_insert_mode(layer)
            local first = engine.create_image(0, 0, 0x10013)
            local second = engine.create_image(0, 0, 0x10013)
            engine.set_order_axis(first, 0)
            engine.set_order_axis(second, 0)
            engine.bind_to_slot(engine.insert_view(second), 11)
            engine.bind_to_slot(engine.insert_view(first), 10)
        end
        function Reinsert()
            local view = engine.remove_view(engine.get_slot(11), 0)
            engine.bind_to_slot(engine.insert_view(view), 11)
        end
        function MoveAndReturn(y)
            local view = engine.get_slot(10)
            engine.set_position(view, 0, y)
            engine.set_position(view, 0, 0)
        end
    "#;
    for layer in 0..=2 {
        let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        runtime.call(&mut state, &mut sim, "Initialize", &[layer])?;
        assert!(state.views[1].depth_order < state.views[0].depth_order);
        sim.add_player(0, 0, 40, 40);
        let player_order = sim.player(0).unwrap().depth_order;
        runtime.call(&mut state, &mut sim, "Reinsert", &[])?;
        assert!(state.views[0].depth_order < player_order);
        assert!(player_order < state.views[1].depth_order);
        runtime.call(&mut state, &mut sim, "MoveAndReturn", &[1])?;
        assert_eq!(
            state.views[0].depth_order > state.views[1].depth_order,
            layer == 1
        );
        runtime.call(&mut state, &mut sim, "MoveAndReturn", &[-1])?;
        assert!(state.views[0].depth_order < state.views[1].depth_order);
        let restored: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
        assert_eq!(restored.views, state.views);
    }
    Ok(())
}

#[test]
fn blast_rays_follow_collected_views_when_an_earlier_hit_rebinds_their_slots() -> Result<()> {
    let script = r#"
        local function cover()
            local wall = engine.create_obstacle(322, 198, 323, 202)
            engine.bind_to_slot(engine.insert_view(wall), 21)
        end
        function Setup(slot)
            engine.set_global(1, slot)
            local trigger = engine.create_obstacle(298, 198, 302, 202)
            engine.bind_to_slot(engine.insert_view(trigger), 20)
            cover()
        end
        function Hit(victim)
            if victim == 20 then
                engine.remove_view(engine.get_slot(20), 1)
                engine.bind_to_slot(engine.get_slot(21), engine.get_global(1))
                cover()
            end
            engine.play_slot_sound(1, victim)
        end
    "#;
    for (slot, expected) in [(22, &[20, 22, 22, 22, 22][..]), (255, &[20][..])] {
        let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        sim.state.round.rules.mode = crate::RoundMode::DeathLimit;
        sim.state.round.rules.limit = 1;
        sim.add_player(0, 0, 211, 200);
        sim.add_player(1, 1, 389, 200);
        sim.add_player(36, 2, 300, 125);
        let opponent = sim.player_mut(36).unwrap();
        opponent.hits_remaining = 4;
        opponent.max_hits = 4;
        runtime.call(&mut state, &mut sim, "Setup", &[slot])?;
        sim.explode(crate::Position::new(250, 158).rect(101, 84), 0);
        runtime.step(&mut state, &mut sim, &[], 142)?;
        let hits = state
            .effects
            .iter()
            .filter_map(|effect| match effect {
                LevelEffect::Sound { slot, .. } => Some(*slot),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(hits, expected);
        assert_eq!(sim.player(1).unwrap().is_alive, slot == 22);
        let deaths = sim
            .state
            .deaths
            .iter()
            .map(|death| death.player_id)
            .collect::<Vec<_>>();
        assert_eq!(
            deaths,
            if slot == 22 {
                &[36, 0][..]
            } else {
                &[36, 1, 0][..]
            }
        );
        assert_eq!(sim.state.round.elimination_order, &deaths[1..]);
        assert!(sim.player(36).unwrap().respawn_ms.is_some());
        assert!(sim.player(0).unwrap().respawn_ms.is_none());
        let owner = sim.player(0).unwrap();
        assert_eq!(owner.kills, deaths.len() as i32);
        assert_eq!(owner.kills_by_victim, [1, u32::from(slot != 22), 0, 0]);
        state.validate()?;
    }
    Ok(())
}

#[test]
fn each_blast_probe_reacquires_the_hit_slot_after_a_view_replaces_itself() -> Result<()> {
    let script = r#"
        function Cover()
            local wall = engine.create_obstacle(270, 180, 330, 220)
            engine.bind_to_slot(engine.insert_view(wall), 20)
        end
        function Hit(victim)
            engine.remove_view(engine.get_slot(victim), 1)
            Cover()
            engine.play_slot_sound(1, victim)
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    runtime.call(&mut state, &mut sim, "Cover", &[])?;
    sim.explode(crate::Position::new(250, 158).rect(101, 84), 0);
    runtime.step(&mut state, &mut sim, &[], 142)?;
    assert_eq!(state.effects.len(), 9 * 4);
    assert_eq!(state.views.len(), 1);
    state.validate()?;
    Ok(())
}

#[test]
fn native_weapon_insertions_restore_depth_order_after_their_muzzle_callbacks() -> Result<()> {
    use crate::Weapon;

    let script = r#"
        function Setup()
            local wall = engine.create_obstacle(130, 50, 180, 160)
            engine.bind_to_slot(engine.insert_view(wall), 20)
            engine.set_insert_mode(2)
        end
        function Mark()
            engine.insert_view(engine.create_image(0, 0, 0x10013))
        end
        function Hit(victim)
            assert(victim == 20)
            Mark()
            engine.set_insert_mode(0)
        end
    "#;
    for (weapon, marker_ms, wall_hit) in [
        (Weapon::Pistol, 0, true),
        (Weapon::Shotgun, 0, true),
        (Weapon::MachineGun, 71, true),
        (Weapon::RocketLauncher, 142, false),
        (Weapon::Mine, 142, false),
    ] {
        let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.give_weapon(0, weapon);
        runtime.call(&mut state, &mut sim, "Setup", &[])?;
        let input = Some(FrameInputs {
            shoot: true,
            ..Default::default()
        });
        runtime.step(&mut state, &mut sim, &[input], 10)?;
        if marker_ms != 0 {
            assert_eq!(state.layer, 2, "{weapon:?} before its marker");
            runtime.step(&mut state, &mut sim, &[], marker_ms)?;
        }
        runtime.call(&mut state, &mut sim, "Mark", &[])?;
        let layers = state.views[1..]
            .iter()
            .map(|view| view.layer)
            .collect::<Vec<_>>();
        let expected = if wall_hit { &[2, 1][..] } else { &[1][..] };
        assert_eq!(layers, expected, "{weapon:?}");
    }
    Ok(())
}

#[test]
fn death_inserts_its_animation_before_the_victim_leaves_a_scripted_zone() -> Result<()> {
    let script = r#"
        function Watch()
            engine.define_simple_trace_area(5, 145, 10, 290, 190)
            engine.set_insert_mode(2)
        end
        function EnterZone(id, slot)
            assert(id == 5 and slot == 1)
        end
        function LeaveZone(id, slot)
            assert(id == 5 and slot == 1)
            engine.insert_view(engine.create_image(0, 0, 0x10013))
        end
        function Shoot()
            engine.fire_shot(165, 100, 1, 0, 1)
        end
    "#;
    for scripted in [true, false] {
        let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(1, 1, 165, 100);
        runtime.call(&mut state, &mut sim, "Watch", &[])?;
        if scripted {
            runtime.call(&mut state, &mut sim, "Shoot", &[])?;
        } else {
            let input = Some(FrameInputs {
                shoot: true,
                ..Default::default()
            });
            runtime.step(&mut state, &mut sim, &[input], 10)?;
        }
        assert_eq!(sim.player(1).unwrap().deaths, 1);
        assert_eq!(state.views.len(), 1);
        assert_eq!(state.views[0].layer, 1, "scripted = {scripted}");
    }
    Ok(())
}

#[test]
fn world_item_insertions_change_the_layer_before_same_poll_script_timers() -> Result<()> {
    let script = r#"
        function Setup()
            engine.set_insert_mode(2)
            engine.register_timer(1, 16, 6)
        end
        function Timer()
            engine.insert_view(engine.create_image(0, 0, 0x10013))
            engine.set_insert_mode(0)
        end
    "#;
    for (bonus, seed, placed) in [(true, 6592, true), (false, 6592, true), (false, 2, false)] {
        let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.start_round(crate::RoundRules::default(), seed);
        if bonus {
            sim.state.round.rules.training = true;
            sim.state.round.next_bonus_ms = 16;
        } else {
            sim.state.round.next_pickup_ms = 16;
        }
        runtime.call(&mut state, &mut sim, "Setup", &[])?;
        let mut split = (state.clone(), sim.clone());
        for _ in 0..2 {
            runtime.step(&mut state, &mut sim, &[], 16)?;
            let expired = split.1.tick_with_elapsed(&[], 16);
            runtime.tick(&mut split.0, &mut split.1, &expired)?;
            assert_eq!(split.0, state);
            assert_eq!(split.1, sim);
        }
        assert_eq!(sim.state.bonuses.len(), usize::from(bonus));
        assert_eq!(sim.state.pickups.len(), usize::from(placed && !bonus));
        assert_eq!(
            state.views[0].layer,
            if placed {
                layer::BY_DEPTH
            } else {
                layer::FOREGROUND
            }
        );
        assert_eq!(state.views[1].layer, layer::BACKGROUND);
        state.validate()?;
    }
    Ok(())
}

#[test]
fn nested_muzzle_hits_finish_before_the_next_script_instruction() -> Result<()> {
    let script = r#"
        function Setup()
            local function wall(slot, x)
                local view = engine.create_obstacle(x, 90, x + 20, 120)
                engine.bind_to_slot(engine.insert_view(view), slot)
            end
            engine.set_insert_mode(0)
            wall(12, 550)
            wall(20, 180)
            wall(21, 320)
            engine.define_simple_trace_area(5, 170, 80, 230, 160)
            engine.register_timer(0, 1, 0)
        end
        function EnterZone(id, slot)
            assert(id == 5 and slot == 0)
        end
        function LeaveZone(id, slot)
            engine.play_slot_sound(-id, slot)
        end
        function Hit(victim, attacker, direction)
            assert(attacker == 12)
            engine.remove_view(engine.get_slot(victim), 1)
            if victim == 20 then
                assert(direction == 1)
                engine.insert_view(engine.create_image(0, 0, 0x10013))
                local frames = engine.new_collection()
                engine.collection_insert(frames, 0, engine.get_resource(0x10013))
                engine.fire_shot_ex(320, 95, 0, attacker, 1, frames)
                engine.free_object(frames)
                assert(engine.get_global(1) == 21)
                engine.set_insert_mode(0)
            else
                assert(victim == 21 and direction == 0)
            end
            return 1
        end
        function HitSuccess(attacker, victim)
            engine.play_slot_sound(victim, attacker)
            engine.set_global(1, victim)
        end
        function Timer()
            engine.set_insert_mode(2)
            engine.fire_shot(180, 95, 1, 12, 1)
            assert(engine.get_slot(20) == 0 and engine.get_global(1) == 20)
            engine.insert_view(engine.create_image(0, 0, 0x10013))
            engine.fire_shot(180, 95, 1, 12, 1)
            assert(engine.get_global(1) == 0)
        end
    "#;
    for role in [LevelRole::Offline, LevelRole::Host, LevelRole::Client] {
        let (mut runtime, mut state) = scripted_runtime(script, role)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 200, 100);
        runtime.call(&mut state, &mut sim, "Setup", &[])?;
        runtime.step(&mut state, &mut sim, &[], 1)?;
        assert_eq!(sim.player(0).unwrap().deaths, 1);
        assert!(sim.state.bullets.is_empty());
        assert_eq!(
            state
                .views
                .iter()
                .map(|view| view.layer)
                .collect::<Vec<_>>(),
            [0, 2, 1]
        );
        let mut effects = state.effects.iter();
        assert!(matches!(
            effects.next(),
            Some(LevelEffect::Sound {
                index: 21,
                slot: 12,
                ..
            })
        ));
        assert!(matches!(
            effects.next(),
            Some(LevelEffect::Shot { x: 320, .. })
        ));
        assert!(matches!(
            effects.next(),
            Some(LevelEffect::Sound {
                index: 20,
                slot: 12,
                ..
            })
        ));
        assert!(matches!(
            effects.next(),
            Some(LevelEffect::Shot { x: 180, .. })
        ));
        assert!(matches!(
            effects.next(),
            Some(LevelEffect::Sound {
                index: -5,
                slot: 0,
                ..
            })
        ));
        assert!(matches!(
            effects.next(),
            Some(LevelEffect::Sound {
                index: 0,
                slot: 12,
                ..
            })
        ));
        assert!(matches!(
            effects.next(),
            Some(LevelEffect::Shot { x: 180, .. })
        ));
        assert_eq!(effects.next(), None);
        let victims = sim
            .state
            .events
            .iter()
            .filter_map(|event| match event {
                GameEvent::Hit { victim, .. } => Some(*victim),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(victims, [20, 21, 0]);
        state.validate()?;
    }
    Ok(())
}

#[test]
fn muzzle_hit_credit_is_checked_against_the_shooter_after_the_callback() -> Result<()> {
    let script = r#"
        function Setup()
            engine.bind_to_slot(engine.insert_view(engine.create_obstacle(0, 0, 20, 20)), 12)
            engine.bind_to_slot(engine.insert_view(engine.create_obstacle(180, 90, 200, 120)), 20)
            engine.set_global(1, 0)
            engine.register_timer(0, 1, 0)
        end
        function Hit(victim, attacker)
            local count = engine.get_global(1) + 1
            engine.set_global(1, count)
            if count == 1 then return 0 end
            assert(count == 2)
            engine.remove_view(engine.get_slot(attacker), 1)
            return 1
        end
        function HitSuccess() error("unearned hit credit") end
        function Timer()
            for i = 1, 2 do
                engine.fire_shot(180, 95, 1, 12, 1)
                assert(engine.get_global(1) == i)
            end
        end
    "#;
    for combined in [true, false] {
        let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        runtime.call(&mut state, &mut sim, "Setup", &[])?;
        if combined {
            runtime.step(&mut state, &mut sim, &[], 1)?;
        } else {
            sim.tick_with_elapsed(&[], 1);
            runtime.tick(&mut state, &mut sim, &[])?;
        }
        assert_eq!(state.globals[&1], GlobalVarValue::Integer(2));
        assert!(state.view_at_slot(12).is_none());
        assert!(state.view_at_slot(20).is_some());
        assert_eq!(state.effects.len(), 2);
        state.validate()?;
    }
    Ok(())
}

#[test]
fn only_projectiles_resolve_frame_collections_and_switch_to_depth_sorting() -> Result<()> {
    let script = r#"
        function Initialize()
            local function markLayer()
                engine.insert_view(engine.create_image(0, 0, 0x10013))
            end
            local frames = engine.new_collection()
            engine.set_insert_mode(2)
            for _, sound in ipairs({0x10, 0x20, 0x40}) do
                engine.fire_shot_ex(200, 200, 0, 0, sound, frames)
            end
            markLayer()
            engine.fire_shot_ex(200, 200, 0, 0, 1, 0)
            markLayer()
            engine.set_insert_mode(0)
            engine.collection_insert(frames, 0, engine.get_resource(0x10013))
            engine.fire_shot_ex(200, 200, 0, 0, 1, frames)
            markLayer()
            engine.free_object(frames)
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    assert_eq!(
        state
            .views
            .iter()
            .map(|view| view.layer)
            .collect::<Vec<_>>(),
        [2, 1, 1]
    );
    assert_eq!(sim.state.bullets.len(), 2);
    assert!(sim.state.bullets[0].sprite.is_none());
    assert_eq!(sim.state.bullets[1].sprite.unwrap().resource, 0x10013);
    assert_eq!(state.effects.len(), 5);
    for (index, flags) in [0x10, 0x20, 0x40, 1, 1].into_iter().enumerate() {
        assert_eq!(
            state.effects[index],
            LevelEffect::Shot {
                x: 200,
                y: 200,
                direction: 0,
                slot: 0,
                flags,
                frames: if index == 4 { vec![0x10013] } else { vec![] },
                source_x: None,
            }
        );
    }
    state.validate()
}

#[test]
fn animation_creation_resolves_every_unsigned_track_before_registration() -> Result<()> {
    let high_id = 0x8000_0001u32;
    for (second, valid) in [(high_id, true), (high_id + 1, false), (0x10013, false)] {
        let mut body = vec![0, 17, 45];
        for coordinate in [12i32, 34] {
            body.push(0);
            body.extend(coordinate.to_le_bytes());
        }
        body.extend([1, 2]);
        body.extend(0x100c4u32.to_le_bytes());
        body.extend(second.to_le_bytes());
        let mut script = Vec::new();
        for field in [body.len() as u32, 1, 3] {
            script.extend(field.to_le_bytes());
        }
        script.extend(body);
        script.extend(0u32.to_le_bytes());
        let animation = LevelAsset {
            width: 18,
            height: 24,
            frames: vec![LevelFrame {
                duration_ms: 20,
                ..Default::default()
            }],
        };
        let source = LevelSource::community(100006, &script, [(high_id, animation)].into())?;
        let runtime = LevelRuntime::open(&source)?;
        let mut state = LevelState::new(source, LevelRole::Host);
        let mut sim = EngineSimulation::new();
        let result = runtime.call(&mut state, &mut sim, "Describe", &[]);
        if valid {
            assert_eq!(result?, 1);
            assert_eq!(state.views[0].resources, [0x100c4, high_id]);
        } else {
            assert!(result.is_err());
            assert!(state.views.is_empty());
        }
        state.validate()?;
    }
    Ok(())
}

#[test]
fn animated_view_reaches_an_equal_depth_from_above() -> Result<()> {
    let script = r#"
        function Initialize()
            engine.set_insert_mode(1)
            local still = engine.create_anim(0, 11, 0, {0x100c4})
            local walker = engine.create_anim(0, 0, 0, {0x100c4})
            engine.insert_view(engine.set_order_axis(still, 0))
            engine.insert_view(engine.set_order_axis(walker, 0))
            engine.seek_anim(walker, 1)
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    runtime.call(&mut state, &mut EngineSimulation::new(), "Initialize", &[])?;
    let (still, walker) = (&state.views[0], &state.views[1]);
    assert_eq!(still.depth(), walker.depth());
    assert!(walker.depth_order < still.depth_order);
    Ok(())
}

#[test]
fn repeating_timers_recheck_changed_delays_before_visiting_the_next_slot() -> Result<()> {
    let script = r#"
        function Initialize()
            engine.register_timer(0, 10, 2)
            engine.register_timer(1, 10, 6)
        end
        function Timer(index)
            if index == 0 then
                engine.play_slot_sound(0, index)
                return
            end
            local count = engine.get_timer_data(index) + 1
            engine.set_timer_data(index, count)
            engine.play_slot_sound(count, index)
            if count == 1 then
                engine.set_timer_delay(index, 0)
            elseif count == 2 then
                engine.set_timer_delay(index, 20)
            else
                engine.suspend_timer(index)
            end
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Initialize", &[])?;
    runtime.step(&mut state, &mut sim, &[], 10)?;
    assert_eq!(sound_calls(&state), [(1, 1), (2, 1), (0, 0)]);
    assert!(state.timers[0].is_none());
    assert_eq!(state.timers[1].as_ref().unwrap().next_fire_ms(), 30);
    let mut state: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
    runtime.step(&mut state, &mut sim, &[], 19)?;
    assert!(state.effects.is_empty());
    runtime.step(&mut state, &mut sim, &[], 1)?;
    assert_eq!(sound_calls(&state), [(3, 1)]);
    assert!(state.timers[1].as_ref().unwrap().suspended());
    runtime.step(&mut state, &mut sim, &[], 20)?;
    assert!(state.effects.is_empty());
    state.validate()
}

#[test]
fn movement_retests_zones_at_its_registered_position_relative_to_level_timers() -> Result<()> {
    let script = r#"
        function Setup(tracks)
            for i = 1, tracks do
                engine.create_anim(0, 0, 0, {0x100c4})
            end
            engine.insert_bulanci()
        end
        function Watch()
            engine.define_simple_trace_area(8, 128, 90, 150, 135)
            engine.register_timer(1, 48, 2)
        end
        function EnterZone(id, slot)
            engine.play_slot_sound(id, slot)
        end
        function Timer(index)
            engine.play_slot_sound(index, 0)
        end
    "#;
    for (tracks, expected) in [(0, [1, 8]), (16, [8, 1])] {
        let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.begin_level_setup(state.map_key(), 17);
        sim.pending_spawn_points
            .push(crate::Position::new(100, 100));
        runtime.call(&mut state, &mut sim, "Setup", &[tracks])?;
        sim.finish_level_setup();
        let inputs = [Some(FrameInputs {
            right: true,
            ..Default::default()
        })];
        runtime.step(&mut state, &mut sim, &inputs, 16)?;
        runtime.call(&mut state, &mut sim, "Watch", &[])?;
        assert_eq!(state.zones[0].occupants, 0);
        runtime.step(&mut state, &mut sim, &inputs, 48)?;
        assert_eq!(state.zones[0].occupants, 1);
        assert_eq!(sound_calls(&state), expected.map(|index| (index, 0)));
        state.validate()?;
    }
    Ok(())
}

#[test]
fn linked_opponents_enter_zones_before_insert_returns_and_a_full_roster_keeps_the_layer(
) -> Result<()> {
    let script = r#"
        function EnterZone(id, slot)
            engine.set_global(1, engine.get_global(1) + 1)
            engine.play_slot_sound(id, slot)
        end
        function Spawn()
            engine.define_trace_area(41, 0, 0, 800, 515, 8)
            engine.define_simple_trace_area(42, 0, 0, 800, 515)
            engine.define_trace_area(43, 0, 0, 800, 515, 12)
            for i = 1, 5 do
                engine.set_insert_mode(2)
                engine.insert_opponent(2, 1, 100, 0)
                assert(engine.get_global(1) == 2 * math.min(i, 4))
                engine.insert_view(engine.create_image(0, 0, 0x10013))
            end
        end
    "#;
    let (runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    runtime.call(&mut state, &mut sim, "Spawn", &[])?;
    runtime.update_zones(&mut state, &mut sim)?;
    assert_eq!(sim.state.players.len(), 4);
    assert_eq!(
        state
            .views
            .iter()
            .map(|view| view.layer)
            .collect::<Vec<_>>(),
        [1, 1, 1, 1, 2]
    );
    assert_eq!(
        sound_calls(&state),
        (36..40)
            .flat_map(|slot| [43, 41].map(|index| (index, slot)))
            .collect::<Vec<_>>()
    );
    state.validate()
}

#[test]
fn teleport_landing_retests_zones_while_the_pair_is_still_active() -> Result<()> {
    let script = r#"
        function Launch()
            engine.define_simple_trace_area(4, 300, 100, 365, 150)
            engine.set_insert_mode(2)
            assert(engine.teleport_player_to(0, 300, 100, 1) == 1)
            engine.insert_view(engine.create_image(0, 0, 0x10013))
        end
        function EnterZone(id, slot)
            engine.set_insert_mode(2)
            assert(engine.teleport_player_to(slot, 500, 200, 1) == 0)
            engine.insert_view(engine.create_image(0, 0, 0x10013))
            engine.play_slot_sound(id, slot)
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Host)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    runtime.call(&mut state, &mut sim, "Launch", &[])?;
    runtime.step(&mut state, &mut sim, &[], 426)?;
    assert!(sim.state.teleports.is_empty());
    assert_eq!(state.views[0].layer, 1);
    assert_eq!(state.views[1].layer, 2);
    assert_eq!(sound_calls(&state), [(4, 0)]);
    assert_eq!(
        sim.player(0).unwrap().hitbox().origin(),
        crate::Position::new(300, 100)
    );
    state.validate()
}

#[test]
fn landing_traps_can_end_one_teleport_and_start_another_without_skipping_arrivals() -> Result<()> {
    let script = r#"
        function Launch(replace)
            engine.set_global(1, replace)
            engine.define_simple_trace_area(4, 300, 100, 365, 150)
            assert(engine.teleport_player_to(0, 300, 100, 1) == 1)
            assert(engine.teleport_player_to(1, 500, 200, 1) == 1)
        end
        function EnterZone(id, slot)
            assert(slot == 0)
            engine.fire_shot(310, 110, 1, 1, 1)
            if engine.get_global(1) == 1 then
                assert(engine.teleport_player_to(2, 610, 300, 1) == 1)
            end
        end
        function LeaveZone() end
    "#;
    for replace in [false, true] {
        let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Host)?;
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(1, 1, 100, 220);
        sim.add_player(2, 2, 100, 360);
        runtime.call(&mut state, &mut sim, "Launch", &[i32::from(replace)])?;
        runtime.step(&mut state, &mut sim, &[], 213)?;
        assert!(!sim.player(0).unwrap().is_alive);
        assert_eq!(sim.player(1).unwrap().kills, 1);
        assert_eq!(
            sim.player(1).unwrap().hitbox().origin(),
            crate::Position::new(500, 200)
        );
        assert_eq!(sim.state.teleports.len(), 1 + usize::from(replace));
        assert_eq!(sim.state.teleports[0].player_id, 1);
        assert_eq!(sim.state.teleports[0].frame, 3);
        if replace {
            assert_eq!(sim.state.teleports[1].player_id, 2);
            assert_eq!(sim.state.teleports[1].frame, 0);
            runtime.step(&mut state, &mut sim, &[], 212)?;
            assert_eq!(sim.player(2).unwrap().pos, crate::Position::new(100, 360));
            runtime.step(&mut state, &mut sim, &[], 1)?;
            assert_eq!(
                sim.player(2).unwrap().hitbox().origin(),
                crate::Position::new(610, 300)
            );
        }
        runtime.step(&mut state, &mut sim, &[], 213)?;
        assert!(sim.state.teleports.is_empty());
        state.validate()?;
    }
    Ok(())
}

#[test]
fn invisibility_expiring_during_a_new_code_retests_the_zone_twice() -> Result<()> {
    let script = r#"
        function Watch()
            engine.define_simple_trace_area(7, 0, 0, 200, 200)
        end
        function EnterZone(id, slot)
            engine.play_slot_sound(id, slot)
        end
        function LeaveZone(id, slot)
            engine.play_slot_sound(-id, slot)
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Offline)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(1, 1, 600, 400);
    sim.start_round(crate::RoundRules::default(), 7240);
    sim.give_bonus(0, crate::BonusKind::Invisibility);
    runtime.call(&mut state, &mut sim, "Watch", &[])?;
    runtime.step(&mut state, &mut sim, &[], 19_600)?;
    for key in [0, 3, 3, 1] {
        assert!(sim.press_bonus_key(0, key));
    }
    let mut split = (state.clone(), sim.clone());
    runtime.step(&mut state, &mut sim, &[], 400)?;
    let expired = split.1.tick_with_elapsed(&[], 400);
    runtime.tick(&mut split.0, &mut split.1, &expired)?;
    assert_eq!(split.0, state);
    assert_eq!(split.1, sim);
    assert!(sim.player(0).unwrap().invisible);
    assert_eq!(sound_calls(&state), [(7, 0), (-7, 0)]);
    Ok(())
}

#[test]
fn posted_respawns_precede_level_timers_and_invisibility_expires_after_them() -> Result<()> {
    fn advance(
        runtime: &mut LevelRuntime,
        state: &mut LevelState,
        sim: &mut EngineSimulation,
        delay: u32,
    ) -> Result<()> {
        let mut split_state = state.clone();
        let mut split_sim = sim.clone();
        runtime.step(state, sim, &[], delay)?;
        let expired = split_sim.tick_with_elapsed(&[], delay);
        runtime.tick(&mut split_state, &mut split_sim, &expired)?;
        assert_eq!(split_state, *state);
        assert_eq!(split_sim, *sim);
        Ok(())
    }

    let script = r#"
        function Watch()
            engine.bind_to_slot(engine.insert_view(engine.create_image(0, 0, 0x10013)), 10)
            engine.define_simple_trace_area(8, 0, 0, 800, 515)
        end
        function Arm(delay)
            engine.register_timer(1, delay, 2)
        end
        function EnterZone(id, slot)
            engine.play_slot_sound(id, slot)
        end
        function LeaveZone(id, slot)
            engine.play_slot_sound(-id, slot)
        end
        function HitSuccess(attacker, victim)
            engine.play_slot_sound(attacker, victim)
        end
        function Timer(index)
            engine.play_slot_sound(index, 0)
        end
    "#;
    let (mut runtime, mut state) = scripted_runtime(script, LevelRole::Client)?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    runtime.call(&mut state, &mut sim, "Watch", &[])?;
    let enter = (8, 0);
    let leave = (-8, 0);
    let timer = (1, 0);
    assert_eq!(sound_calls(&state), [enter]);
    assert!(sim.hit(0, 10, crate::RIGHT));
    runtime.tick(&mut state, &mut sim, &[])?;
    assert_eq!(sound_calls(&state), [leave, (10, 0)]);
    let death_ms = sim.state.deaths[0].duration_ms as u32;
    advance(&mut runtime, &mut state, &mut sim, death_ms)?;
    runtime.call(&mut state, &mut sim, "Arm", &[1])?;
    advance(&mut runtime, &mut state, &mut sim, 1)?;
    assert_eq!(sound_calls(&state), [enter, timer]);
    sim.give_bonus(0, crate::BonusKind::Invisibility);
    runtime.tick(&mut state, &mut sim, &[])?;
    assert_eq!(sound_calls(&state), [leave]);
    let expires = sim.player(0).unwrap().bonus_until_ms[crate::BonusKind::Invisibility as usize];
    let delay = (expires - sim.elapsed_ms()) as u32;
    runtime.call(&mut state, &mut sim, "Arm", &[delay as i32])?;
    advance(&mut runtime, &mut state, &mut sim, delay)?;
    assert_eq!(sound_calls(&state), [timer, enter]);
    state.validate()
}

#[test]
fn newly_linked_zones_notify_stationary_actors_before_returning() -> Result<()> {
    let script = r#"
        function EnterZone(id, slot)
            engine.set_global(id, engine.get_global(id) + 1)
            engine.play_slot_sound(id, slot)
        end
        function Initialize()
            engine.define_simple_trace_area(11, 0, 0, 800, 515)
            assert(engine.get_global(11) == 0)
        end
        function Start()
            engine.define_simple_trace_area(12, 0, 0, 800, 515)
            assert(engine.get_global(12) == 2)
            engine.register_timer(0, 0, 0)
        end
        function Timer()
            engine.define_trace_area(13, 0, 0, 800, 515, 8)
            assert(engine.get_global(13) == 4)
        end
    "#;
    for role in [LevelRole::Offline, LevelRole::Host, LevelRole::Client] {
        let (mut runtime, mut state) = scripted_runtime(script, role)?;
        let mut sim = EngineSimulation::new();
        for slot in [0, 1, 125, 127] {
            sim.add_player(slot, 0, 200, 200);
        }
        state.stopped = true;
        runtime.call(&mut state, &mut sim, "Initialize", &[])?;
        runtime.call(&mut state, &mut sim, "Start", &[])?;
        runtime.update_zones(&mut state, &mut sim)?;
        assert_eq!(state.globals[&11], GlobalVarValue::Integer(2));
        assert_eq!(state.globals[&12], GlobalVarValue::Integer(2));
        state.stopped = false;
        runtime.tick(&mut state, &mut sim, &[])?;
        assert_eq!(sound_calls(&state), [1, 0, 127, 125].map(|slot| (13, slot)));
        assert_eq!(state.zones[2].occupants, 3 | (1 << 9) | (1 << 11));
        runtime.tick(&mut state, &mut sim, &[])?;
        assert!(state.effects.is_empty());
    }
    Ok(())
}

#[test]
fn script_packets_respect_network_role_and_payload_capacity() -> Result<()> {
    let script = r#"
        function Start()
            local stream = engine.strm_create_mem(4096, 0)
            engine.set_comm_strm(stream)
            engine.strm_write(stream, 0x44332211, 4)
            engine.strm_set_size(stream, 4093)
            engine.strm_seek(stream, 1)
            assert(engine.strm_send(stream) == stream)
            engine.set_global(0, engine.strm_get_pos(stream))
            engine.strm_set_size(stream, 4094)
            engine.strm_seek(stream, 2)
            local sent = pcall(engine.strm_send, stream)
            assert(sent == (engine.is_net() == 0))
            assert(engine.strm_get_pos(stream) == 2)
        end
        function Receive(stream)
            assert(engine.strm_get_pos(stream) == 0)
            engine.set_global(1, engine.strm_read(stream, 4))
        end
    "#;
    for role in [LevelRole::Offline, LevelRole::Host, LevelRole::Client] {
        let (runtime, mut state) = scripted_runtime(script, role)?;
        let mut sim = EngineSimulation::new();
        runtime.call(&mut state, &mut sim, "Start", &[])?;
        if role == LevelRole::Offline {
            assert_eq!(state.globals[&0], GlobalVarValue::Integer(1));
            assert!(state.effects.is_empty());
            continue;
        }
        assert_eq!(state.globals[&0], GlobalVarValue::Integer(4093));
        let mut payload = vec![0; 4093];
        payload[..4].copy_from_slice(&0x44332211i32.to_le_bytes());
        assert_eq!(state.effects, [LevelEffect::Packet(payload.clone())]);
        runtime.receive(&mut state, &mut sim, &payload)?;
        assert_eq!(state.globals[&1], GlobalVarValue::Integer(0x44332211));
        payload.push(0);
        assert!(runtime.receive(&mut state, &mut sim, &payload).is_err());
    }
    Ok(())
}

#[test]
fn resource_opcode_checks_the_selected_archive_after_restore() -> Result<()> {
    let mut assets = LevelAssets::new();
    for id in [6, FIRST_LEVEL_RESOURCE] {
        assets.insert(
            id,
            LevelAsset {
                width: 1,
                height: 1,
                ..Default::default()
            },
        );
    }
    for (id, present) in [
        (6u32, false),
        (65_536, true),
        (65_555, true),
        (FIRST_LEVEL_RESOURCE - 1, false),
        (FIRST_LEVEL_RESOURCE, true),
        (FIRST_LEVEL_RESOURCE + 1, true),
        (FIRST_LEVEL_RESOURCE + 2, false),
    ] {
        let mut script = Vec::new();
        for field in [7u32, 11, 3] {
            script.extend(field.to_le_bytes());
        }
        script.extend([0, 17, 97]);
        script.extend(id.to_le_bytes());
        script.extend([0; 11 * 4]);
        let source = LevelSource::community_with_resources(
            100006,
            &script,
            assets.clone(),
            [6, FIRST_LEVEL_RESOURCE + 1].into_iter(),
        )?;
        let missing = LevelSource::community(100006, &script, assets.clone())?;
        assert_ne!(source.content_hash()?, missing.content_hash()?);
        let state = LevelState::new(source, LevelRole::Host);
        let mut restored: LevelState = postcard::from_bytes(&postcard::to_allocvec(&state)?)?;
        let runtime = LevelRuntime::restore(&restored)?;
        let value = runtime.call(&mut restored, &mut EngineSimulation::new(), "Start", &[])?;
        assert_eq!(value, if present { id as i32 } else { 0 });
    }
    Ok(())
}
