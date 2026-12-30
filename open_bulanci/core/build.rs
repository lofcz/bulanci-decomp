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

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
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
