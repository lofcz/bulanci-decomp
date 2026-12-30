#[path = "src/arena/content/bake.rs"]
mod bake;
#[path = "src/arena/content/format.rs"]
mod pack;
#[path = "../tools/map_builder/visibility.rs"]
mod visibility;

use blake2::{Blake2s256, Digest};
use std::collections::BTreeMap;
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

fn add_sources(root: &Path, dir: &Path, entries: &mut Vec<(String, PathBuf)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            add_sources(root, &path, entries);
        } else if path.file_name().unwrap() != "pak.json"
            && matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("luau" | "json")
            )
        {
            let resource = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .replace('\\', "/");
            entries.push((resource, path.canonicalize().unwrap()));
        }
    }
}

fn simulation_id() -> [u8; 32] {
    let mut inputs = BTreeMap::new();
    for path in [
        "src/lib.rs",
        "src/engine.rs",
        "src/engine",
        "src/gameplay/patch.rs",
        "src/levels.rs",
        "src/levels",
        "src/luau_vm.rs",
        "src/lockstep.rs",
        "src/replay.rs",
        "src/transport.rs",
        "src/transport/lobby.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
        let path = Path::new(path);
        let files = if path.is_dir() {
            fs::read_dir(path)
                .unwrap()
                .map(|f| f.unwrap().path())
                .filter(|f| f.extension().is_some_and(|ext| ext == "rs"))
                .collect::<Vec<_>>()
        } else {
            vec![path.to_owned()]
        };
        for file in files {
            let key = file.to_str().unwrap().replace('\\', "/");
            let source = fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
            let source = if key == "src/lib.rs" {
                source.replace("pub mod arena;\n", "")
            } else {
                source
            };
            inputs.insert(key, source);
        }
    }
    println!("cargo:rerun-if-changed=../Cargo.lock");
    let lock = fs::read_to_string("../Cargo.lock").expect("missing workspace lock file");
    for package in lock.split("[[package]]").skip(1) {
        let field = |key: &str| {
            package
                .lines()
                .find_map(|s| s.strip_prefix(key))
                .unwrap()
                .trim_matches('"')
        };
        let name = field("name = ");
        if matches!(
            name,
            "mlua" | "mlua-sys" | "luau0-src" | "serde" | "postcard"
        ) {
            inputs.insert(format!("dependency/{name}"), field("version = ").to_owned());
        }
    }
    let mut hash = Blake2s256::new();
    for (name, data) in inputs {
        for part in [name, data] {
            hash.update((part.len() as u64).to_le_bytes());
            hash.update(part.as_bytes());
        }
    }
    hash.finalize().into()
}

fn arena_ids() -> ([u8; 32], [u8; 32]) {
    fn gather(dir: &Path, files: &mut Vec<PathBuf>) {
        if !dir.is_dir() {
            return;
        }
        for item in fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            if path.is_dir() {
                gather(&path, files);
            } else if matches!(
                path.extension().and_then(|s| s.to_str()),
                Some("rs" | "arena")
            ) {
                files.push(path);
            }
        }
    }

    let mut files = vec![PathBuf::from("../tools/map_builder/visibility.rs")];
    for dir in ["src/arena", "../assets/arenas"] {
        println!("cargo:rerun-if-changed={dir}");
        gather(Path::new(dir), &mut files);
    }
    files.sort_by_key(|path| path.to_str().unwrap().replace('\\', "/"));
    let mut simulation = Blake2s256::new();
    let mut wire = Blake2s256::new();
    for path in files {
        let name = path.to_str().unwrap().replace('\\', "/");
        let module = name
            .strip_prefix("src/arena/")
            .and_then(|s| s.split(['/', '.']).next());
        if name.ends_with("/tests.rs") || matches!(module, Some("bots" | "live")) {
            continue;
        }
        let networking = matches!(module, Some("wire" | "host" | "net" | "lan"));
        let body = if name.ends_with(".rs") {
            fs::read_to_string(&path)
                .unwrap()
                .replace("\r\n", "\n")
                .into_bytes()
        } else {
            fs::read(&path).unwrap()
        };
        for part in [name.as_bytes(), &body] {
            let len = (part.len() as u64).to_le_bytes();
            if !networking {
                simulation.update(len);
                simulation.update(part);
            }
            wire.update(len);
            wire.update(part);
        }
    }
    (simulation.finalize().into(), wire.finalize().into())
}

fn navigation(output: &Path, entries: &mut pack::Entries) {
    let maps = entries
        .keys()
        .filter(|name| {
            name.starts_with("maps/") && name.ends_with(".json") && name.matches('/').count() == 1
        })
        .cloned()
        .collect::<Vec<_>>();
    for path in &maps {
        let name = path
            .strip_prefix("maps/")
            .unwrap()
            .strip_suffix(".json")
            .unwrap();
        let cache = output.join(format!("{name}.nav"));
        let key = cache.with_extension("stamp");
        let source = &entries[path];
        let mut digest = Blake2s256::new();
        digest.update(source);
        digest.update(include_bytes!("src/arena/content/bake.rs"));
        digest.update(include_bytes!("../tools/map_builder/visibility.rs"));
        let stamp = digest.finalize();
        if !cache.is_file() || fs::read(&key).as_deref().ok() != Some(&stamp[..]) {
            let map = serde_json::from_slice(source).unwrap();
            let result = bake::compile(&map).unwrap_or_else(|e| panic!("{path}: {e:#}"));
            fs::write(&cache, result).unwrap();
            fs::write(key, stamp).unwrap();
        }
        entries.insert(format!("navigation/{name}.nav"), fs::read(cache).unwrap());
    }
    fs::write(output.join("map_count"), maps.len().to_string()).unwrap();
}

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut assets = pack::Entries::new();
    for (path, prefix) in [
        ("../content", ""),
        ("../assets/studio", "studio/"),
        ("../assets/arenas", "geometry/"),
    ] {
        println!("cargo:rerun-if-changed={path}");
        pack::collect(Path::new(path), prefix, &mut assets).unwrap();
    }
    navigation(&output, &mut assets);
    let library = pack::encode(&assets).unwrap();
    fs::write(output.join("arenas.pack"), library).unwrap();
    println!("cargo:rerun-if-changed=../tools/map_builder/visibility.rs");
    visibility::compile(Path::new("../assets/arenas"), &output);
    let (simulation, wire) = arena_ids();
    fs::write(output.join("arena.id"), simulation).unwrap();
    fs::write(output.join("wire.id"), wire).unwrap();
    fs::write(output.join("simulation.id"), simulation_id()).unwrap();
    let pack_path = Path::new("../assets.pack");
    println!("cargo:rerun-if-changed={}", pack_path.display());
    let data = fs::read(pack_path).expect("missing assets.pack");
    fs::write(
        output.join("assets.pack.zst"),
        zstd::encode_all(data.as_slice(), 9).unwrap(),
    )
    .unwrap();
    let mut entries = Vec::new();
    for dir in ["../paks/base_ui", "../paks/base_levels"] {
        let root = Path::new(dir);
        println!("cargo:rerun-if-changed={dir}");
        add_sources(root, root, &mut entries);
    }
    entries.sort();
    let mut sources = String::from("&[\n");
    for (name, path) in entries {
        writeln!(sources, "({name:?},include_bytes!({path:?}) as &[u8]),").unwrap();
    }
    sources.push(']');
    fs::write(output.join("base.rs"), sources).unwrap();
}
