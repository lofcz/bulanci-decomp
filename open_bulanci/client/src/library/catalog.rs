use super::describe_map;
use anyhow::{Context, Result};
use bulanci_core::eap::COMMUNITY_MAP_FLAG;
use bulanci_core::levels::LevelDescriptor;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const MAX_READERS: usize = 6;
const INDEX_NAME: &str = "map-catalog-v1.json";

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    size: u64,
    modified: SystemTime,
    #[cfg(unix)]
    changed: (u64, i64, i64),
    #[cfg(windows)]
    created: SystemTime,
}

impl FileStamp {
    fn read(path: &Path) -> Option<Self> {
        let file = path.metadata().ok()?;
        Some(Self {
            size: file.len(),
            modified: file.modified().ok()?,
            #[cfg(unix)]
            changed: (file.ino(), file.ctime(), file.ctime_nsec()),
            #[cfg(windows)]
            created: file.created().ok()?,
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
    describe_map(&bytes).with_context(|| format!("describing {}", path.display()))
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
    let mut ready = Catalog::new();
    let mut pending = Vec::new();
    for path in paths {
        let stamp = FileStamp::read(&path);
        if let Some(record) = entries
            .remove(&path)
            .filter(|r| Some(r.stamp) == stamp && r.descriptor.key & COMMUNITY_MAP_FLAG != 0)
        {
            ready.insert(path, record);
        } else {
            pending.push((path, stamp, None));
        }
    }
    drop(entries);
    let levels = |entries: Catalog| {
        entries
            .into_iter()
            .map(|(path, entry)| (path, entry.descriptor))
            .collect::<Vec<_>>()
    };
    if pending.is_empty() {
        return levels(ready);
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
    let mut uncached = Vec::new();
    for (path, stamp, descriptor) in pending {
        let Some(descriptor) = descriptor else {
            continue;
        };
        if let Some(stamp) = stamp {
            ready.insert(path, CachedLevel { stamp, descriptor });
        } else {
            uncached.push((path, descriptor));
        }
    }
    if let Some(index) = index {
        let _ = save(index, &ready);
    }
    let mut result = levels(ready);
    if !uncached.is_empty() {
        result.extend(uncached);
        result.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    }
    result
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
        let name = format!("arena-{}.EAP", fastrand::u32(..));
        let path = dir.join(&name);
        let options = crate::options::Options::parse([
            "--maps".into(),
            dir.to_string_lossy().into_owned(),
            "--level".into(),
            name,
        ])?;
        assert_eq!(options.map_path().as_ref(), Some(&path));
        let scan = || load(vec![path.clone()], Some(&index));
        std::fs::copy(base.join("autobusy.eap"), &path)?;
        let first = scan();
        assert_eq!(first.len(), 1);
        assert!(index.is_file());
        assert_eq!(first, scan());
        std::fs::write(&index, b"{")?;
        assert_eq!(first, scan());
        #[cfg(unix)]
        {
            let metadata = path.metadata()?;
            let replacement = dir.join("replacement");
            let file = std::fs::File::create(&replacement)?;
            file.set_len(metadata.len())?;
            file.set_modified(metadata.modified()?)?;
            std::fs::rename(replacement, &path)?;
            assert!(scan().is_empty());
        }
        std::fs::copy(base.join("myLevel.eap"), &path)?;
        let second = scan();
        assert_eq!(second.len(), 1);
        assert_ne!(first[0].1.key, second[0].1.key);
        let other = dir.join("broken.eap");
        std::fs::write(&other, b"")?;
        assert_eq!(load(vec![path.clone(), other], Some(&index)), second);
        std::fs::write(&path, b"")?;
        assert!(scan().is_empty());
        assert!(super::super::MapLibrary::load(&options, None).is_err());
        assert!(load(Vec::new(), Some(&index)).is_empty());
        Ok(())
    }
}
