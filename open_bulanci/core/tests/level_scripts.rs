use bulanci_core::eap::{map_key, Archive};
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{
    translate_level_script, LevelEffect, LevelRole, LevelRuntime, LevelSource, STOCK_LEVELS,
};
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
    let update = [1, 17, 5, 12, 1, 15, 16, 0, 0, 0, 0, 0];
    assert_eq!(evaluate(&update, (9, 3)).unwrap(), 0);
    assert!(evaluate(&[0, 17, 16, 15], (1, 2)).is_err());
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
fn authored_levels_match_original_simulations() -> anyhow::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    let (archive, _) = Archive::parse(&fs::read(path)?)?;
    for key in STOCK_LEVELS {
        let (_, bytes) = archive.get(key).unwrap();
        let authored = LevelSource::stock(key)?;
        let original = LevelSource::community(map_key(bytes), bytes, authored.assets().clone())?;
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
