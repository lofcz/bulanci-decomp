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

fn trace(name: &str, source: &str, seed: u32, role: u8, full: bool) -> mlua::Result<String> {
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
    run.call((seed, role, full))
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
#[ignore = "requires Python 3 and the supplied 1.80 and 1.82 game executables"]
fn authored_levels_match_original_callback_traces() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for version in ["bulanci.exe", "versions/bulanci_v1.82.exe"] {
        compare_stock_scripts(&root, version);
    }
}

fn compare_stock_scripts(root: &Path, version: &str) {
    let names = [
        "dj_slaughter",
        "bedtime_story",
        "steel_works",
        "malaria",
        "eight_bit",
        "exitus",
    ];
    for (key, name) in bulanci_core::levels::STOCK_LEVELS.into_iter().zip(names) {
        let generated = Command::new("python3")
            .arg("-B")
            .arg(root.join("asset_pipeline/asm_to_luau.py"))
            .arg("--resource")
            .arg(key.to_string())
            .arg(root.join("../orig").join(version))
            .output()
            .unwrap();
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );
        let original = String::from_utf8(generated.stdout).unwrap();
        let authored =
            fs::read_to_string(root.join(format!("paks/base_levels/levels/{name}.luau"))).unwrap();
        for seed in [1, 3, 7, 48, 1344, 0xdead_beef] {
            for role in 0..=2 {
                let reference = trace("original", &original, seed, role, true).unwrap();
                let actual = trace(name, &authored, seed, role, true).unwrap();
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
