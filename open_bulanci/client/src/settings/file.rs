use super::{Backend, Change, KEY_WINDOWED, PLAYER_SETTINGS, PORTABLE_FILENAME};
use crate::competition::SAVED_GAME;
use crate::gameplay::LAST_REPLAY;
use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use bulanci_core::transport::{CHUNK_BYTES, MAX_REPLAY_CHUNKS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub(super) const MATCH_FILENAME: &str = "last-match.obr";
const ARENA_FILENAME: &str = "last-arena.obr";
pub(super) const MAX_MATCH_BYTES: usize = MAX_REPLAY_CHUNKS * CHUNK_BYTES;

#[derive(Default, Serialize, Deserialize)]
struct Document {
    #[serde(default)]
    dwords: BTreeMap<String, u32>,
    #[serde(default)]
    binary_b64: BTreeMap<String, String>,
    #[serde(flatten)]
    other: BTreeMap<String, serde_json::Value>,
}

impl Document {
    fn read(path: &Path) -> Result<Self> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };
        let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Ok(Self::default());
        }
        let doc = serde_json::from_slice::<Self>(bytes)?;
        ensure!(
            doc.other.is_empty() || !doc.dwords.is_empty() || !doc.binary_b64.is_empty(),
            "unrecognized configuration document"
        );
        Ok(doc)
    }

    fn bytes(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let Some(value) = self.binary_b64.get(key) else {
            return Ok(None);
        };
        if key == LAST_REPLAY {
            ensure!(
                value.len() <= MAX_MATCH_BYTES.div_ceil(3) * 4,
                "oversized LastMatch"
            );
        }
        let bytes = STANDARD.decode(value)?;
        if key == LAST_REPLAY {
            check_match_size(bytes.len())?;
        }
        Ok(Some(bytes))
    }

    fn apply(&mut self, change: Change<'_>, previous: Option<&[u8]>) -> Result<()> {
        match change {
            Change::Number(key, value) => {
                self.dwords.insert(key.to_owned(), value);
            }
            Change::Bytes(key, bytes) => {
                self.binary_b64
                    .insert(key.to_owned(), STANDARD.encode(bytes));
            }
            Change::Preferences(edit) => {
                let (bytes, windowed) =
                    edit.merge(self.bytes(PLAYER_SETTINGS)?.as_deref().or(previous))?;
                self.binary_b64
                    .insert(PLAYER_SETTINGS.into(), STANDARD.encode(bytes));
                self.dwords.insert(KEY_WINDOWED.into(), windowed);
            }
        }
        Ok(())
    }
}

pub(super) fn portable_dir() -> Option<PathBuf> {
    let path = std::env::current_exe()
        .ok()?
        .with_file_name(PORTABLE_FILENAME);
    if path.is_file() {
        match Document::read(&path) {
            Ok(_) => return path.parent().map(Path::to_path_buf),
            Err(error) => eprintln!("[settings] skipping {}: {error}", path.display()),
        }
    }
    None
}

pub(super) fn lock(path: &Path) -> Result<File> {
    if let Some(parent) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.lock()?;
    Ok(file)
}

pub(crate) fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension(format!("{}.{}.tmp", std::process::id(), fastrand::u64(..)));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let replay =
            cfg!(target_os = "android") && path.extension().is_some_and(|ext| ext == "obr");
        options.mode(if replay { 0o640 } else { 0o600 });
    }
    let mut file = options.open(&tmp)?;
    let result = (|| -> Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub(super) struct FileStore(pub PathBuf);

fn check_match_size(size: usize) -> Result<()> {
    ensure!(
        (1..=MAX_MATCH_BYTES).contains(&size),
        "invalid LastMatch size"
    );
    Ok(())
}

pub(super) fn save_replay_part(dir: &Path, part: u64, bytes: &[u8]) -> Result<()> {
    check_match_size(bytes.len())?;
    let _lock = lock(&dir.join(PORTABLE_FILENAME).with_extension("json.lock"))?;
    let path = dir.join(format!("last-match-part-{part}.obr"));
    replace(&path, bytes).with_context(|| path.display().to_string())
}

impl FileStore {
    fn last_match_path(&self) -> PathBuf {
        #[cfg(target_os = "android")]
        if let Some(dir) = crate::android::shared() {
            return dir.join(MATCH_FILENAME);
        }
        self.0.with_file_name(MATCH_FILENAME)
    }

    fn last_match(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let mut path = self.last_match_path();
        if key == SAVED_GAME {
            path.set_file_name(ARENA_FILENAME);
        }
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let size = usize::try_from(file.metadata()?.len())?;
        if key == SAVED_GAME {
            ensure!(
                (1..=bulanci_core::arena::tape::MAX_FILE).contains(&size),
                "invalid arena replay size"
            );
        } else {
            check_match_size(size)?;
        }
        let mut bytes = Vec::with_capacity(size);
        file.take(size as u64 + 1).read_to_end(&mut bytes)?;
        ensure!(bytes.len() == size, "LastMatch changed during read");
        Ok(Some(bytes))
    }

    pub(super) fn write_with_base(
        &self,
        change: Change<'_>,
        previous: Option<&[u8]>,
    ) -> Result<()> {
        let _lock = lock(&self.0.with_extension("json.lock"))?;
        let path = self.last_match_path();
        if let Change::Bytes(SAVED_GAME, bytes) = change {
            ensure!(
                (1..=bulanci_core::arena::tape::MAX_FILE).contains(&bytes.len()),
                "invalid arena replay size"
            );
            let path = path.with_file_name(ARENA_FILENAME);
            return replace(&path, bytes).with_context(|| path.display().to_string());
        }
        if let Change::Bytes(LAST_REPLAY, bytes) = change {
            check_match_size(bytes.len())?;
            return replace(&path, bytes).with_context(|| path.display().to_string());
        }
        let mut doc = Document::read(&self.0).with_context(|| self.0.display().to_string())?;
        doc.apply(change, previous)?;
        if doc.binary_b64.contains_key(LAST_REPLAY) {
            let current = path.metadata().is_ok_and(|info| {
                info.is_file() && (1..=MAX_MATCH_BYTES as u64).contains(&info.len())
            });
            let migrated = current
                || doc
                    .bytes(LAST_REPLAY)
                    .ok()
                    .flatten()
                    .is_some_and(|bytes| replace(&path, &bytes).is_ok());
            if migrated {
                doc.binary_b64.remove(LAST_REPLAY);
            }
        }
        replace(&self.0, &serde_json::to_vec_pretty(&doc)?)
            .with_context(|| self.0.display().to_string())
    }
}

impl Backend for FileStore {
    fn number(&self, key: &str) -> Option<u32> {
        Document::read(&self.0).ok()?.dwords.get(key).copied()
    }

    fn bytes(&self, key: &str) -> Option<Vec<u8>> {
        if key == LAST_REPLAY || key == SAVED_GAME {
            if let Ok(Some(bytes)) = self.last_match(key) {
                return Some(bytes);
            }
        }
        Document::read(&self.0).ok()?.bytes(key).ok()?
    }

    fn write(&self, change: Change<'_>) -> Result<()> {
        self.write_with_base(change, None)
    }
}
