use super::*;

fn scripted_runtime(script: &str, role: LevelRole) -> Result<(LevelRuntime, LevelState)> {
    let source = LevelSource::stock(STOCK_LEVELS[0])?;
    let state = LevelState::new(source.clone(), role);
    let program = Program::new().map_err(script_error)?;
    program.load(script, "level test").map_err(script_error)?;
    Ok((LevelRuntime { source, program }, state))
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
        assert_eq!(
            state.effects,
            [1, 0, 127, 125].map(|slot| LevelEffect::Sound { index: 13, slot })
        );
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
