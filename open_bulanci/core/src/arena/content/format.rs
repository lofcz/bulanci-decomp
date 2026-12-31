use anyhow::{bail, ensure, Context, Result};
use blake2::{digest::consts::U8, Blake2b, Blake2s256, Digest};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const MAX_BYTES: usize = 384 * 1024 * 1024;
pub(super) const MAGIC: &[u8] = b"BLKP\x02\0\0\0";
pub(super) const MAX_FILES: usize = 16384;
pub(super) const HEADER: &str = "open_bulanci.arenas";

pub type Entries = BTreeMap<String, bytes::Bytes>;

pub(crate) const MESH_DIRS: [&str; 2] = ["studio/props/", "meshes/"];

pub(crate) fn mesh_id(path: &str) -> Option<&str> {
    MESH_DIRS
        .iter()
        .find_map(|dir| path.strip_prefix(*dir))?
        .strip_suffix(".obms")
}

pub(crate) fn valid_mesh_id(name: &str) -> bool {
    name.split('/').all(|segment| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
            && segment != "."
            && segment != ".."
    })
}

fn check_mesh_ids(entries: &Entries) -> Result<()> {
    let mut ids = BTreeMap::new();
    for (path, data) in entries {
        let Some(id) = mesh_id(path) else {
            continue;
        };
        ensure!(valid_mesh_id(id), "invalid mesh identifier in {path}");
        if let Some((previous, bytes)) = ids.insert(id.to_ascii_lowercase(), (path, data)) {
            ensure!(
                mesh_id(previous) == Some(id) && bytes == data,
                "conflicting mesh identifiers in {previous} and {path}"
            );
        }
    }
    Ok(())
}

pub(super) fn key(name: &str) -> u64 {
    u64::from_be_bytes(Blake2b::<U8>::digest(name.as_bytes()).into())
}

pub(super) fn valid_name(name: &str) -> bool {
    name.len() <= 255
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | ':'))
        && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

pub(super) fn identity(entries: &Entries) -> [u8; 32] {
    let mut digest = Blake2s256::new();
    for (name, data) in entries {
        digest.update((name.len() as u32).to_le_bytes());
        digest.update(name.as_bytes());
        digest.update((data.len() as u32).to_le_bytes());
        digest.update(data);
    }
    digest.finalize().into()
}

pub fn encode(entries: &Entries) -> Result<Vec<u8>> {
    check_mesh_ids(entries)?;
    ensure!(
        (1..=MAX_FILES).contains(&entries.len()),
        "invalid file count"
    );
    let header = serde_json::to_vec(&serde_json::json!({
        "id":HEADER, "kind":"arena", "order":0, "schema":1,
        "files":entries.keys().collect::<Vec<_>>(), "digest":identity(entries),
    }))?;
    let mut keys = BTreeSet::new();
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&(header.len() as u32).to_le_bytes());
    out.extend(header);
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (name, data) in entries {
        ensure!(
            valid_name(name) && keys.insert(key(name)),
            "invalid or duplicate asset key {name}"
        );
        ensure!(
            out.len() + 12 + data.len() <= MAX_BYTES,
            "arena pack exceeds the size limit"
        );
        out.extend_from_slice(&key(name).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(data);
    }
    Ok(out)
}

pub fn collect(root: &Path, prefix: &str, entries: &mut Entries) -> Result<()> {
    for entry in std::fs::read_dir(root).with_context(|| format!("read {}", root.display()))? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            bail!("asset name must be UTF-8")
        };
        if name.starts_with('.') || name == "__pycache__" {
            continue;
        }
        let key = format!("{prefix}{name}");
        if kind.is_dir() {
            collect(&path, &format!("{key}/"), entries)?;
        } else if kind.is_file() && !name.ends_with(".pack") {
            ensure!(
                entry.metadata()?.len() <= MAX_BYTES as u64,
                "asset too large {key}"
            );
            let mut data = std::fs::read(&path)?;
            if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("json" | "luau" | "wgsl" | "toml")
            ) {
                data = std::str::from_utf8(&data)?
                    .replace("\r\n", "\n")
                    .into_bytes();
            }
            ensure!(
                entries.insert(key.clone(), data.into()).is_none(),
                "duplicate asset {key}"
            );
        }
    }
    Ok(())
}
