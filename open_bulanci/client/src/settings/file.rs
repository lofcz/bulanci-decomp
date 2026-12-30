use super::{Backend, Change, KEY_WINDOWED, PLAYER_SETTINGS, PORTABLE_FILENAME};
use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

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
        Ok(self
            .binary_b64
            .get(key)
            .map(|s| STANDARD.decode(s))
            .transpose()?)
    }

    fn apply(&mut self, change: Change<'_>) -> Result<()> {
        match change {
            Change::Number(key, value) => {
                self.dwords.insert(key.to_owned(), value);
            }
            Change::Bytes(key, bytes) => {
                self.binary_b64
                    .insert(key.to_owned(), STANDARD.encode(bytes));
            }
            Change::Preferences(edit) => {
                let (bytes, windowed) = edit.merge(self.bytes(PLAYER_SETTINGS)?.as_deref())?;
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

fn replace(path: &Path, doc: &Document) -> Result<()> {
    let tmp = path.with_extension(format!("{}.{}.tmp", std::process::id(), fastrand::u64(..)));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    let result = (|| -> Result<()> {
        let bytes = serde_json::to_vec_pretty(doc)?;
        file.write_all(&bytes)?;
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

impl Backend for FileStore {
    fn number(&self, key: &str) -> Option<u32> {
        Document::read(&self.0).ok()?.dwords.get(key).copied()
    }

    fn bytes(&self, key: &str) -> Option<Vec<u8>> {
        Document::read(&self.0).ok()?.bytes(key).ok()?
    }

    fn write(&self, change: Change<'_>) -> Result<()> {
        let _lock = lock(&self.0.with_extension("json.lock"))?;
        let mut doc = Document::read(&self.0).with_context(|| self.0.display().to_string())?;
        doc.apply(change)?;
        replace(&self.0, &doc).with_context(|| self.0.display().to_string())
    }
}
