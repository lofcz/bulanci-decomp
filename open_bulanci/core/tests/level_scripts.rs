use bulanci_core::eap::{map_key, Archive};
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{
    translate_level_script, LevelEffect, LevelRole, LevelRuntime, LevelSource, STOCK_LEVELS,
};
use bulanci_core::luau_vm::LuauScriptEngine;
use bulanci_core::{FrameInputs, RoundRules};
use mlua::{Error, Function, Lua, Table, VmState};
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn scripts(dir: &Path) -> Vec<PathBuf> {
    let mut files = vec![];
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(scripts(&path));
        } else if path.extension().is_some_and(|ext| ext == "luau")
            || path.to_string_lossy().ends_with("_2026_Script.lua")
        {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn script_vm(name: &str, source: &str) -> mlua::Result<(Lua, Function)> {
    let lua = Lua::new();
    lua.set_memory_limit(32 * 1024 * 1024)?;
    let budget = Cell::new(1_000_000_usize);
    lua.set_interrupt(move |_| {
        budget.set(
            budget
                .get()
                .checked_sub(1)
                .ok_or_else(|| Error::runtime("instruction limit"))?,
        );
        Ok(VmState::Continue)
    });
    lua.sandbox(true)?;
    let (engine, run): (Table, Function) = lua
        .load(include_str!("../../asset_pipeline/level_trace.luau"))
        .set_name("level_trace")
        .eval()?;
    lua.register_module("@engine", engine)?;
    lua.load(source).set_name(name).exec()?;
    Ok((lua, run))
}

fn trace(name: &str, source: &str, seed: u32, role: u8, full: bool) -> mlua::Result<String> {
    let (_lua, run) = script_vm(name, source)?;
    run.call((seed, role, full))
}

fn script_resource(body: &[u8]) -> Vec<u8> {
    let mut resource = Vec::new();
    for field in [body.len() as u32, 11, 3] {
        resource.extend(field.to_le_bytes());
    }
    resource.extend(body);
    resource.extend([0; 11 * 4]);
    resource
}

fn evaluate(body: &[u8], args: (i32, i32)) -> mlua::Result<i32> {
    let source = translate_level_script(&script_resource(body)).unwrap();
    let (lua, _run) = script_vm("formula", &source)?;
    lua.globals().get::<Function>("Describe")?.call(args)
}

#[test]
fn script_arithmetic_uses_signed_words_and_ordered_arguments() {
    for (op, x, y, expected) in [
        (4, i32::MAX, 1, i32::MIN),
        (5, i32::MIN, 1, i32::MAX),
        (6, i32::MAX, i32::MAX, 1),
        (7, -13, 3, -4),
        (31, -1, 33, i32::MAX),
        (32, 1, -1, i32::MIN),
        (33, -1, i32::MIN, i32::MIN),
        (34, i32::MIN, i32::MAX, -1),
    ] {
        assert_eq!(
            evaluate(&[0, 17, op, 3, 0, 3, 1], (x, y)).unwrap(),
            expected
        );
    }
    assert!(evaluate(&[0, 17, 7, 3, 0, 3, 1], (3, 0)).is_err());
    assert!(evaluate(&[0, 17, 7, 3, 0, 3, 1], (i32::MIN, -1)).is_err());
    let update = [1, 17, 5, 12, 1, 15, 16, 0, 0, 0, 0, 0];
    assert_eq!(evaluate(&update, (9, 3)).unwrap(), 0);
    assert!(evaluate(&[0, 17, 16, 15], (1, 2)).is_err());
}

#[test]
fn editor_random_ranges_match_the_signed_sample_and_following_draws() {
    let mut body = vec![0, 17, 0, 0, 0, 0, 0];
    let draw = body.len() as u32;
    body.extend([0, 17, 1, 3, 0, 3, 1]);
    let mut resource = script_resource(&body);
    let exports = &mut resource[12 + body.len()..];
    exports[..4].copy_from_slice(&draw.to_le_bytes());
    let code = translate_level_script(&resource).unwrap();
    let script = format!(
        r#"
        {code}
        local draw = Describe
        function Describe()
            engine.set_global(0, "Bounds")
            engine.set_global(1, 1)
            engine.set_global(2, "random-test")
            return 0
        end
        function Initialize()
            assert(draw(100, 0) == 45)
            assert(draw(31, 31) == 31)
            assert(draw(0, 199999) == -16740)
            assert(draw(-2147483648, 2147483647) == -2147483648)
            assert(draw(2147483647, -2147483641) == -2147483645)
            assert(draw(0, 32767) == 20831)
            return 0
        end
        "#
    );
    let seed = 0xdead_beef;
    let mut sim = EngineSimulation::new();
    sim.set_seed(seed);
    let vm = LuauScriptEngine::new(std::cell::RefCell::new(sim).into()).unwrap();
    vm.load_level_script(&script).unwrap();
    vm.call_on_init().unwrap();
    trace("editor random ranges", &script, seed, 0, false).unwrap();
}

#[test]
fn evaluate_and_return_first_preserves_wide_values_and_operand_order() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    let body = [0, 17, 61, 3, 0, 11, 1, 3, 0, 11, 2, 2, 1];
    let code = translate_level_script(&script_resource(&body)).unwrap();
    vm.load_level_script(&format!(
        r#"
        {code}
        for _, value in ipairs({{"Žluťoučký", "007", -1, 0}}) do
            assert(Describe(value) == value)
            assert(engine.get_global(1) == value)
            assert(engine.get_global(2) == value)
        end
        "#
    ))
    .unwrap();
}

#[test]
fn nonterminating_callbacks_are_bounded_and_do_not_poison_later_calls() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    let body = [0, 13, 1, 0, 0, 0, 0, 17, 11, 1, 0, 42, 0, 0, 0];
    let mut resource = script_resource(&body);
    let start = 12 + body.len() + 10 * 4;
    resource[start..start + 4].copy_from_slice(&6u32.to_le_bytes());
    vm.load_level_script(&translate_level_script(&resource).unwrap())
        .unwrap();
    let error = vm.call_on_init().unwrap_err().to_string();
    assert!(error.contains("instruction limit"), "{error}");
    vm.call_on_game_start().unwrap();
    vm.load_level_script("assert(engine.get_global(1) == 42)")
        .unwrap();
}

#[test]
fn script_collection_operations_accept_null_objects() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    for (opcode, arguments) in [(90, 1), (91, 3), (92, 2), (93, 3), (94, 4), (95, 3)] {
        let mut body = vec![0, 17, opcode];
        for index in 0..arguments {
            body.extend([3, index]);
        }
        let code = translate_level_script(&script_resource(&body)).unwrap();
        vm.load_level_script(&format!("{code}\nassert(Describe(0, 1, 2, 3) == 0)"))
            .unwrap_or_else(|e| panic!("opcode {opcode}: {e}"));
    }
}

#[test]
fn script_collection_release_respects_capacity_and_nested_ownership() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    let resize = translate_level_script(&script_resource(&[0, 17, 91, 3, 0, 3, 1, 3, 2])).unwrap();
    let remove =
        translate_level_script(&script_resource(&[0, 17, 94, 3, 0, 3, 1, 3, 2, 3, 3])).unwrap();
    let free = translate_level_script(&script_resource(&[0, 17, 96, 3, 0])).unwrap();
    vm.load_level_script(&format!(
        r#"
        {resize}
        local resize = Describe
        {remove}
        local remove = Describe
        {free}
        local free = Describe
        local parent = engine.new_collection()
        local child = engine.new_collection()
        local leaf = engine.new_collection()
        engine.collection_insert(parent, -1, child)
        engine.collection_insert(child, -1, leaf)
        assert(engine.collection_get(parent, 0) == child)
        assert(resize(parent, 8, 1) == parent)
        assert(engine.collection_count(parent) == 1)
        assert(remove(parent, 0, 1, 0) == parent)
        assert(engine.collection_count(child) == 1)
        engine.collection_insert(parent, -1, child)
        assert(resize(parent, 0, 1) == parent)
        assert(not pcall(engine.collection_count, child))
        assert(not pcall(engine.collection_count, leaf))
        local kept = engine.new_collection()
        local dropped = engine.new_collection()
        engine.collection_insert(parent, -1, kept)
        engine.collection_insert(parent, -1, dropped)
        remove(parent, 1, 1, 1)
        assert(not pcall(engine.collection_count, dropped))
        engine.collection_insert(parent, -1, 0)
        local last = engine.new_collection()
        engine.collection_insert(parent, -1, last)
        assert(free(parent) == 0)
        assert(not pcall(engine.collection_count, last))
        assert(engine.collection_count(kept) == 0)
        "#
    ))
    .unwrap();
}

#[test]
fn receive_stream_lives_until_both_script_and_game_release_it() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    let register = translate_level_script(&script_resource(&[0, 17, 76, 3, 0])).unwrap();
    let release = translate_level_script(&script_resource(&[0, 17, 38, 3, 0])).unwrap();
    vm.load_level_script(&format!(
        r#"
        {register}
        local register = Describe
        {release}
        local release = Describe
        local first = engine.strm_create_mem(32, 32)
        local second = engine.strm_create_mem(32, 32)
        engine.strm_write(first, 42, 4)
        assert(register(first) == first)
        register(second)
        assert(engine.strm_get_size(first) == 4)
        register(first)
        assert(release(first) == 0)
        register(first)
        assert(engine.strm_get_size(first) == 4)
        register(second)
        assert(not pcall(engine.strm_get_size, first))
        assert(not pcall(register, first))
        release(second)
        assert(engine.strm_get_size(second) == 0)
        "#
    ))
    .unwrap();
}

#[test]
fn releasing_an_absent_timer_returns_zero() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    let code = translate_level_script(&script_resource(&[0, 17, 71, 3, 0])).unwrap();
    vm.load_level_script(&format!("{code}\nassert(Describe(19) == 0)"))
        .unwrap();
}

#[test]
fn omitted_callbacks_and_shared_empty_entries_return_zero() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    let body = [
        0, 17, 0, 42, 0, 0, 0, 0, 11, 1, 0, 23, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0,
    ];
    let mut resource = script_resource(&body);
    resource.truncate(12 + body.len());
    resource[4..8].copy_from_slice(&4u32.to_le_bytes());
    for offset in [0u32, 7, 21, 21] {
        resource.extend(offset.to_le_bytes());
    }
    let code = translate_level_script(&resource).unwrap();
    vm.load_level_script(&format!(
        r#"
        {code}
        assert(Describe(0) == 42)
        assert(Initialize() == 0 and engine.get_global(1) == 23)
        assert(Shutdown() == 0 and ImageNotify(5, 1) == 0)
        assert(Hit(7, 1, 3) == 0 and Timer(0) == 0 and Start() == 0)
        "#
    ))
    .unwrap();
    resource.pop();
    assert!(translate_level_script(&resource).is_err());
}

#[test]
fn additional_exports_can_be_called_without_exposing_extra_level_events() {
    let body = [0, 17, 14, 8, 0, 0, 0, 0, 0, 17, 0, 73, 0, 0, 0];
    let mut resource = script_resource(&body);
    resource[4..8].copy_from_slice(&12u32.to_le_bytes());
    resource.extend(8u32.to_le_bytes());
    let source = translate_level_script(&resource).unwrap();
    let (lua, _run) = script_vm("extended exports", &source).unwrap();
    for name in ["Describe", "Start"] {
        let callback = lua.globals().get::<Function>(name).unwrap();
        assert_eq!(callback.call::<i32>(()).unwrap(), 73);
    }
    assert!(!lua.globals().contains_key("export_11").unwrap());
    let last = resource.len() - 4;
    resource[last..].copy_from_slice(&(body.len() as u32).to_le_bytes());
    assert!(translate_level_script(&resource).is_err());
    resource[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(translate_level_script(&resource).is_err());
}

#[test]
fn remove_view_evaluates_its_release_expression_after_detaching() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    let body = [0, 17, 86, 62, 3, 0, 11, 1, 62, 3, 1];
    let code = translate_level_script(&script_resource(&body)).unwrap();
    vm.load_level_script(&format!(
        r#"
        {code}
        local image = engine.create_image(0, 0, 0x10013)
        engine.bind_to_slot(image, 11)
        assert(engine.remove_view(image, 0) == image)
        assert(engine.get_slot(11) == image)
        engine.insert_view(image)
        assert(Describe(11, 11) == image)
        assert(engine.get_slot(11) == 0 and engine.get_global(1) == 0)
        local other = engine.bind_to_slot(engine.insert_view(engine.create_image(0, 0, 0x10013)), 12)
        assert(Describe(11, 12) == 0 and engine.get_global(1) == other)
        engine.bind_to_slot(engine.insert_view(image), 11)
        assert(Describe(11, 12) == 0)
        assert(engine.get_slot(11) == 0 and engine.get_slot(12) == other)
        "#
    ))
    .unwrap();
}

#[test]
fn animation_queries_reject_non_animations_without_losing_argument_effects() {
    let vm = LuauScriptEngine::new(Default::default()).unwrap();
    let body = [0, 17, 88, 3, 0, 11, 1, 3, 1];
    let code = translate_level_script(&script_resource(&body)).unwrap();
    vm.load_level_script(&format!(
        r#"
        {code}
        local image = engine.create_image(0, 0, 0x10013)
        local obstacle = engine.create_obstacle(0, 0, 3, 4)
        for index, view in ipairs({{0, image, obstacle}}) do
            assert(Describe(view, index) == 0)
            assert(engine.get_global(1) == index)
            assert(engine.is_animation_playing(view) == 0)
        end
        assert(not pcall(engine.play_anim, image, 1))
        assert(engine.is_animation_playing(image) == 0)
        "#
    ))
    .unwrap();
}

#[test]
fn callback_trace_respects_animation_types_and_nonzero_script_flags() {
    let defaults = translate_level_script(&script_resource(&[0, 17, 0, 0, 0, 0, 0])).unwrap();
    let script = format!(
        r#"
        {defaults}
        local image, animation, sawPlayback
        function Describe()
            engine.set_global(0, "Animation")
            engine.set_global(1, 1)
            engine.set_global(2, "animation-test")
            return 0
        end
        function Initialize()
            image = engine.create_image(0, 0, 0x10013)
            animation = engine.create_anim(0, 0, 1, {{0x100c4}})
            assert(engine.seek_anim(0, 1) == 0)
            assert(engine.seek_anim(image, 1) == 0)
            assert(engine.seek_anim(animation, 1) == animation)
            assert(engine.teleport_player_to(0, 200, 200, -1) == 1)
            return 0
        end
        function Timer()
            assert(engine.is_animation_playing(0) == 0)
            assert(engine.is_animation_playing(image) == 0)
            sawPlayback = sawPlayback or engine.is_animation_playing(animation) ~= 0
            return 0
        end
        function Shutdown()
            assert(sawPlayback)
            return 0
        end
        "#
    );
    trace("animation queries", &script, 42, 0, true).unwrap();
}

#[test]
fn nested_calls_support_the_full_argument_count_byte() {
    let count = u8::MAX;
    let mut body = vec![0, 17, 14];
    body.extend((8 + u32::from(count) * 5).to_le_bytes());
    body.push(count);
    for argument in 0..count {
        body.push(0);
        body.extend(i32::from(argument).to_le_bytes());
    }
    body.extend([2, 17, 4, 15, 16, 0]);
    body.extend(i32::from(count - 1).to_le_bytes());
    assert_eq!(evaluate(&body, (0, 0)).unwrap(), i32::from(count) * 2 - 1);
}

#[test]
fn nested_calls_own_their_slots_and_argument_updates() {
    let mut body = vec![0, 17, 5, 14];
    body.extend(13i32.to_le_bytes());
    body.extend([1, 3, 0, 3, 0]);
    body.extend([1, 12, 1, 4, 16, 0, 0, 0, 0, 0, 15, 17, 16, 0, 0, 0, 0, 0]);
    assert_eq!(evaluate(&body, (47, 19)).unwrap(), 1);
    assert_eq!(evaluate(&body, (i32::MAX, 19)).unwrap(), 1);
    assert!(evaluate(&[0, 17, 12, 2, 15], (1, 2)).is_err());
    assert!(evaluate(&[1, 17, 12, 3, 15], (1, 2)).is_err());
    assert!(evaluate(&[0, 3, 2, 17, 15], (1, 2)).is_err());
}

#[test]
fn switch_dispatch_keeps_the_first_match_and_signed_fallthrough() {
    let mut body = vec![0, 24, 3, 0, 2];
    for word in [-7i32, 27, -7, 33] {
        body.extend(word.to_le_bytes());
    }
    for value in [19i32, 31, 46] {
        body.extend([17, 0]);
        body.extend(value.to_le_bytes());
    }
    assert_eq!(evaluate(&body, (-7, 0)).unwrap(), 31);
    assert_eq!(evaluate(&body, (7, 0)).unwrap(), 19);
    for (lhs, rhs) in [(i32::MIN, 0), (i32::MAX, -1), (-5, -5)] {
        let comparisons = [
            lhs == rhs,
            lhs < rhs,
            lhs > rhs,
            lhs <= rhs,
            lhs >= rhs,
            lhs != rhs,
        ];
        for (index, expected) in comparisons.into_iter().enumerate() {
            let mut branch = vec![0, 18 + index as u8, 3, 0, 3, 1];
            branch.extend(16i32.to_le_bytes());
            branch.extend([17, 0, 0, 0, 0, 0, 17, 0, 1, 0, 0, 0]);
            assert_eq!(evaluate(&branch, (lhs, rhs)).unwrap(), i32::from(expected));
        }
    }
}

#[test]
fn quoted_script_literals_round_trip_with_control_bytes() {
    let text = "Příběh \"A\"\\\r\n\u{1f}002";
    let mut body = vec![0, 17, 27];
    for unit in text.encode_utf16().chain([0]) {
        body.extend(unit.to_le_bytes());
    }
    let source = translate_level_script(&script_resource(&body)).unwrap();
    let (lua, _run) = script_vm("text", &source).unwrap();
    let literal: String = lua
        .globals()
        .get::<Function>("Describe")
        .unwrap()
        .call(())
        .unwrap();
    assert_eq!(literal, text);
    assert!(source.contains("Příběh"));
}

#[test]
fn script_selection_uses_the_last_match_and_strings_index_utf16_units() {
    let mut select = vec![0, 17, 25, 3, 0, 2];
    for word in [7i32, 99, 7, 0] {
        select.extend(word.to_le_bytes());
    }
    assert_eq!(evaluate(&select, (7, 0)).unwrap(), 0);
    assert_eq!(evaluate(&select, (8, 0)).unwrap(), -1);
    let mut text = vec![0, 17, 29, 26, 27];
    let units: Vec<_> = "Ž🌙".encode_utf16().collect();
    for unit in units.iter().copied().chain([0]) {
        text.extend(unit.to_le_bytes());
    }
    assert_eq!(evaluate(&text, (0, 0)).unwrap(), units.len() as i32);
    text[2] = 30;
    text.extend([3, 0]);
    for (index, unit) in units.into_iter().enumerate() {
        assert_eq!(evaluate(&text, (index as i32, 0)).unwrap(), i32::from(unit));
    }
}

#[test]
fn malformed_script_operands_and_overlapping_instructions_are_rejected() {
    for body in [
        &[0, 17, 45, 3, 0, 3, 1, 0, 2, 0, 0, 0, 0][..],
        &[0, 17, 97, 3, 2, 1],
        &[0, 17, 25, 3, 0, 1, 0, 0, 0, 0],
        &[0, 17, 27, 0, 216, 0, 0],
        &[0, 17, 2, 3],
        &[0, 13, 2, 0, 0, 0],
        &[0, 17, 14, 1, 0, 0, 0, 0],
        &[0, 17, 15, 0],
        &[0, 17, 255],
    ] {
        assert!(
            translate_level_script(&script_resource(body)).is_err(),
            "{body:?}"
        );
    }
    let mut nested = vec![0, 17];
    nested.extend([36; 64]);
    nested.push(15);
    assert!(translate_level_script(&script_resource(&nested)).is_err());
}

fn compare_traces(expected: &str, observed: &str, name: &str, seed: u32, role: u8) {
    let mut expected = expected.lines();
    let mut observed = observed.lines();
    let mut previous = None;
    loop {
        let (a, b) = (expected.next(), observed.next());
        assert_eq!(a, b, "{name}, role {role}, seed {seed}, after {previous:?}");
        if a.is_none() {
            break;
        }
        previous = a;
    }
}

#[test]
fn community_exports_run_in_all_network_roles() {
    let dir = std::env::var_os("BULANCI_MAP_SCRIPTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/levels"));
    let baseline = std::env::var_os("BULANCI_MAP_REFERENCE").map(PathBuf::from);
    let maps = scripts(&dir);
    assert!(!maps.is_empty());
    if let Some(reference) = &baseline {
        assert_eq!(maps.len(), scripts(reference).len());
    }
    let mut failures = vec![];
    for path in &maps {
        let name = path.to_string_lossy();
        let source = fs::read_to_string(path).unwrap();
        let original = baseline.as_ref().map(|reference| {
            let path = reference.join(path.strip_prefix(&dir).unwrap());
            fs::read_to_string(path).unwrap()
        });
        for role in 0..=2 {
            match trace(&name, &source, 42, role, false) {
                Ok(actual) => {
                    if let Some(original) = &original {
                        let expected = trace("original", original, 42, role, false).unwrap();
                        compare_traces(&expected, &actual, &name, 42, role);
                    }
                }
                Err(err) => {
                    failures.push(format!("{name}, role {role}: {err}"));
                    break;
                }
            }
        }
    }
    eprintln!(
        "{} community scripts, {} failures",
        maps.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "requires the supplied 1.80 game executable"]
fn authored_levels_match_original_callback_traces() {
    compare_stock_scripts("bulanci.exe", authored_script);
}

#[test]
#[ignore = "requires the supplied 1.82 game executable"]
fn authored_levels_match_original_callback_traces_182() {
    compare_stock_scripts("versions/bulanci_v1.82.exe", authored_script);
}

#[test]
#[ignore = "requires the supplied 1.80 game executable"]
fn built_in_animation_tracks_match_the_game_archive() -> anyhow::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    let (archive, _) = Archive::parse(&fs::read(path)?)?;
    let tracks = archive.level_assets()?;
    let game = LevelSource::stock(STOCK_LEVELS[0])?;
    assert_eq!(game.assets().len(), tracks.len());
    for (id, asset) in game.assets() {
        let expected = &tracks[id];
        assert_eq!(
            (asset.width, asset.height),
            (expected.width, expected.height),
            "resource {id}"
        );
        assert_eq!(asset.frames.len(), expected.frames.len(), "resource {id}");
        for (frame, (actual, original)) in asset.frames.iter().zip(&expected.frames).enumerate() {
            assert_eq!(actual, original, "resource {id}, frame {frame}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires the supplied 1.80 game executable"]
fn authored_levels_match_original_simulations() -> anyhow::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    let (archive, _) = Archive::parse(&fs::read(path)?)?;
    for key in STOCK_LEVELS {
        let (_, bytes) = archive.get(key).unwrap();
        let authored = LevelSource::stock(key)?;
        let original = LevelSource::community(map_key(bytes), bytes, Default::default())?;
        for seed in [17, 6592, 10000] {
            let mut packets = vec![Vec::<Vec<u8>>::new(); 960];
            for role in [LevelRole::Offline, LevelRole::Host, LevelRole::Client] {
                let mut reference = EngineSimulation::new();
                reference.add_player(0, 0, 0, 0);
                reference.start_round(RoundRules::training(), seed);
                let mut game = reference.clone();
                let (mut decoder, mut expected) =
                    LevelRuntime::load_with_role(original.clone(), seed, &mut reference, role)?;
                let (mut runtime, mut actual) =
                    LevelRuntime::load_with_role(authored.clone(), seed, &mut game, role)?;
                reference.state.level_id = key;
                let case = format!("level {key}, seed {seed}, {role:?}");
                assert_eq!(*expected, *actual, "{case} initialization");
                assert_eq!(reference, game, "{case} initialization");
                for (tick, messages) in packets.iter_mut().enumerate() {
                    let direction = (tick / 90) % 4;
                    let inputs = [Some(FrameInputs {
                        right: direction == 0,
                        down: direction == 1,
                        left: direction == 2,
                        up: direction == 3,
                        shoot: tick % 31 < 15,
                        next_weapon: false,
                    })];
                    let elapsed = reference.next_tick_ms();
                    decoder.step(&mut expected, &mut reference, &inputs, elapsed)?;
                    runtime.step(&mut actual, &mut game, &inputs, elapsed)?;
                    if role == LevelRole::Host {
                        for effect in &expected.effects {
                            if let LevelEffect::Packet(bytes) = effect {
                                messages.push(bytes.clone());
                            }
                        }
                    } else if role == LevelRole::Client {
                        for packet in messages {
                            decoder.receive(&mut expected, &mut reference, packet)?;
                            runtime.receive(&mut actual, &mut game, packet)?;
                        }
                    }
                    assert_eq!(*expected, *actual, "{case} tick {tick}");
                    assert_eq!(reference, game, "{case} tick {tick}");
                }
                decoder.shutdown(&mut expected, &mut reference)?;
                runtime.shutdown(&mut actual, &mut game)?;
                assert_eq!(*expected, *actual, "{case} shutdown");
                assert_eq!(reference, game, "{case} shutdown");
            }
        }
    }
    Ok(())
}

fn authored_script(root: &Path, _: &Path, _: u32, name: &str) -> String {
    fs::read_to_string(root.join(format!("paks/base_levels/levels/{name}.luau"))).unwrap()
}

#[test]
#[ignore = "requires Python 3"]
fn generated_functions_match_bytecode_frames_arithmetic_and_utf16() {
    let count = u8::MAX;
    let mut wide = vec![0, 17, 14];
    wide.extend((8 + u32::from(count) * 5).to_le_bytes());
    wide.push(count);
    for argument in 0..count {
        wide.push(0);
        wide.extend(i32::from(argument).to_le_bytes());
    }
    wide.extend([0, 12, 254, 15, 17, 4, 15, 16, 0]);
    wide.extend(254i32.to_le_bytes());
    let title = "Příběh 🌙\u{85}ArgCount(\u{2028}GetArg(\u{2029}";
    let mut text = vec![0, 17, 29, 27];
    for unit in title.encode_utf16().chain([0]) {
        text.extend(unit.to_le_bytes());
    }
    let cases = [
        (wide, vec![(0, 0, Some(510))]),
        (
            vec![
                0, 18, 3, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 17, 14, 29, 0, 0, 0, 0, 17, 14, 29, 0,
                0, 0, 1, 3, 1, 1, 12, 1, 0, 42, 0, 0, 0, 17, 3, 1,
            ],
            vec![(1, 7, None), (0, 7, Some(42))],
        ),
        (
            vec![
                1, 18, 3, 1, 0, 0, 0, 0, 0, 23, 0, 0, 0, 12, 0, 4, 3, 0, 0, 1, 0, 0, 0, 19, 3, 0,
                3, 2, 13, 0, 0, 0, 17, 3, 0,
            ],
            vec![(0, 0, Some(0)), (1, 0, Some(1)), (0, 5, Some(5))],
        ),
        (
            vec![0, 17, 5, 3, 0, 12, 0, 3, 1],
            vec![(8, 3, Some(5)), (2, 12, Some(-10))],
        ),
        (
            vec![1, 12, 0, 3, 1, 17, 5, 3, 0, 12, 0, 3, 2],
            vec![(8, 3, Some(5)), (2, 12, Some(-10))],
        ),
        (
            vec![
                0, 17, 5, 3, 0, 4, 12, 0, 3, 1, 5, 3, 0, 12, 0, 0, 1, 0, 0, 0,
            ],
            vec![(8, 3, Some(3)), (2, 12, Some(-21))],
        ),
        (
            vec![
                0, 20, 3, 0, 12, 0, 3, 1, 18, 0, 0, 0, 17, 0, 0, 0, 0, 0, 17, 0, 1, 0, 0, 0,
            ],
            vec![(8, 3, Some(1)), (2, 12, Some(0))],
        ),
        (
            vec![0, 17, 29, 61, 27, 65, 0, 66, 0, 0, 0, 3, 0, 3, 1],
            vec![(0, 1, Some(2))],
        ),
        (
            text,
            vec![(0, 0, Some(title.encode_utf16().count() as i32))],
        ),
        (
            vec![255, 12, 254, 3, 255, 17, 3, 254],
            vec![(37, 1, Some(37))],
        ),
        (
            vec![0, 17, 16, 3, 0],
            vec![(1, 23, Some(23)), (-1, 23, None), (2, 23, None)],
        ),
        (
            vec![0, 17, 7, 3, 0, 3, 1],
            vec![(-9, 2, Some(-4)), (1, 0, None), (i32::MIN, -1, None)],
        ),
    ];
    let mut command = Command::new("python3");
    command
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../asset_pipeline"))
        .args(["-B", "-c"])
        .arg("import asm_to_luau as a, json, sys; print(json.dumps([a.transpile_resource(bytes.fromhex(x)) for x in sys.argv[1:]]))");
    for (body, _) in &cases {
        let hex: String = script_resource(body)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        command.arg(hex);
    }
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let generated: Vec<String> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(generated.len(), cases.len());
    for ((body, inputs), source) in cases.into_iter().zip(generated) {
        let original = translate_level_script(&script_resource(&body)).unwrap();
        for (name, code) in [("runtime", original), ("export", source)] {
            let (lua, _run) = script_vm(name, &code).unwrap();
            let function = lua.globals().get::<Function>("Describe").unwrap();
            for &(a, b, expected) in &inputs {
                let result = function.call::<Option<i32>>((a, b));
                assert_eq!(result.ok(), expected.map(Some), "{name}({a}, {b})");
            }
        }
    }
}

#[test]
#[ignore = "requires Python 3 and the supplied 1.80 game executable"]
fn generated_levels_match_original_callback_traces() {
    compare_stock_scripts("bulanci.exe", |root, path, key, _| {
        let generated = Command::new("python3")
            .arg("-B")
            .arg(root.join("asset_pipeline/asm_to_luau.py"))
            .arg("--resource")
            .arg(key.to_string())
            .arg(path)
            .output()
            .unwrap();
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );
        String::from_utf8(generated.stdout).unwrap()
    });
}

fn compare_stock_scripts(version: &str, load: impl Fn(&Path, &Path, u32, &str) -> String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let path = root.join("../orig").join(version);
    let image = fs::read(&path).unwrap();
    let (archive, _) = Archive::parse(&image).unwrap();
    let names = [
        "dj_slaughter",
        "bedtime_story",
        "steel_works",
        "malaria",
        "eight_bit",
        "exitus",
    ];
    for (key, name) in STOCK_LEVELS.into_iter().zip(names) {
        let (class, bytes) = archive.get(key).unwrap();
        assert_eq!(class, 2026);
        let original = translate_level_script(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        let candidate = load(&root, &path, key, name);
        for seed in [1, 3, 7, 48, 1344, 0xdead_beef] {
            for role in 0..=2 {
                let reference = trace("original", &original, seed, role, true).unwrap();
                let actual = trace(name, &candidate, seed, role, true).unwrap();
                compare_traces(
                    &reference,
                    &actual,
                    &format!("{version} {name}"),
                    seed,
                    role,
                );
            }
        }
        eprintln!("{name} matched {version} callback traces");
    }
}
