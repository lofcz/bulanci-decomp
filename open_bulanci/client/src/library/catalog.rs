use super::CZECH;
use anyhow::{Context, Result};
use bulanci_core::levels::{LevelDescriptor, LevelRuntime, LevelSource};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const MAX_READERS: usize = 6;
const INDEX_NAME: &str = "map-catalog-v1.json";

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    size: u64,
    modified: SystemTime,
}

impl FileStamp {
    fn read(path: &Path) -> Option<Self> {
        let file = path.metadata().ok()?;
        Some(Self {
            size: file.len(),
            modified: file.modified().ok()?,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct CachedLevel {
    stamp: FileStamp,
    descriptor: LevelDescriptor,
}

type Catalog = BTreeMap<PathBuf, CachedLevel>;

pub(super) fn describe(path: &Path) -> Result<LevelDescriptor> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let source =
        LevelSource::from_eap(&bytes).with_context(|| format!("loading {}", path.display()))?;
    LevelRuntime::describe(&source, CZECH).with_context(|| format!("describing {}", path.display()))
}

fn save(index: &Path, entries: &Catalog) -> Result<()> {
    if let Some(dir) = index.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = index.with_extension(format!("{}.tmp", std::process::id()));
    let data = serde_json::to_vec(entries)?;
    std::fs::write(&tmp, data)?;
    if let Err(e) = std::fs::rename(&tmp, index) {
        let _ = std::fs::remove_file(tmp);
        return Err(e.into());
    }
    Ok(())
}

pub(super) fn installed(paths: Vec<PathBuf>) -> Vec<(PathBuf, LevelDescriptor)> {
    let index = crate::settings::data_dir().map(|dir| dir.join(INDEX_NAME));
    load(paths, index.as_deref())
}

fn load(paths: Vec<PathBuf>, index: Option<&Path>) -> Vec<(PathBuf, LevelDescriptor)> {
    if paths.is_empty() {
        return Vec::new();
    }
    let mut entries: Catalog = index
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    let mut ready = BTreeMap::new();
    let mut pending = Vec::new();
    for path in paths {
        let stamp = FileStamp::read(&path);
        if let Some(record) = entries.get(&path).filter(|r| Some(r.stamp) == stamp) {
            ready.insert(path, record.descriptor.clone());
        } else {
            pending.push((path, stamp, None));
        }
    }
    if pending.is_empty() {
        return ready.into_iter().collect();
    }
    let readers = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(MAX_READERS);
    let batch = pending.len().div_ceil(readers);
    std::thread::scope(|scope| {
        for files in pending.chunks_mut(batch) {
            scope.spawn(move || {
                for (path, _, descriptor) in files {
                    match describe(path) {
                        Ok(level) => *descriptor = Some(level),
                        Err(error) => eprintln!("Skipped map {error:#}"),
                    }
                }
            });
        }
    });
    entries.retain(|path, _| ready.contains_key(path));
    for (path, stamp, descriptor) in pending {
        let Some(descriptor) = descriptor else {
            continue;
        };
        if let Some(stamp) = stamp {
            entries.insert(
                path.clone(),
                CachedLevel {
                    stamp,
                    descriptor: descriptor.clone(),
                },
            );
        }
        ready.insert(path, descriptor);
    }
    if let Some(index) = index {
        let _ = save(index, &entries);
    }
    ready.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_reloads_changed_maps_and_recovers_from_a_damaged_index() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "bulanci-catalog-{}-{}",
            std::process::id(),
            fastrand::u32(..)
        ));
        std::fs::create_dir(&dir)?;
        let result = exercise(&dir);
        std::fs::remove_dir_all(&dir)?;
        result
    }

    fn exercise(dir: &Path) -> Result<()> {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig");
        let index = dir.join(INDEX_NAME);
        let path = dir.join("level.EAP");
        let scan = || load(vec![path.clone()], Some(&index));
        std::fs::copy(base.join("autobusy.eap"), &path)?;
        let first = scan();
        assert_eq!(first.len(), 1);
        assert!(index.is_file());
        assert_eq!(first, scan());
        std::fs::write(&index, b"{")?;
        assert_eq!(first, scan());
        std::fs::copy(base.join("myLevel.eap"), &path)?;
        let second = scan();
        assert_eq!(second.len(), 1);
        assert_ne!(first[0].1.key, second[0].1.key);
        std::fs::write(&path, b"")?;
        assert!(scan().is_empty());
        assert!(load(Vec::new(), Some(&index)).is_empty());
        Ok(())
    }
}
