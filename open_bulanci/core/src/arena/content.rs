use anyhow::{ensure, Context, Result};
use format::{Entries, HEADER, MAGIC, MAX_BYTES, MAX_FILES};
use std::sync::OnceLock;

mod format;

static BUILTIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/arenas.pack"));
static ACTIVE: OnceLock<Library> = OnceLock::new();

pub fn read(path: &str) -> Option<&'static [u8]> {
    active().assets.get(path).map(Vec::as_slice)
}

pub fn files(prefix: &str) -> Vec<&'static str> {
    active()
        .assets
        .keys()
        .filter(|p| p.starts_with(prefix))
        .map(String::as_str)
        .collect()
}

fn active() -> &'static Library {
    ACTIVE.get_or_init(|| Library::open(BUILTIN, false).expect("invalid embedded arenas"))
}

struct Library {
    assets: Entries,
    id: [u8; 32],
}

fn number(bytes: &[u8], cursor: &mut usize) -> Result<usize> {
    let n = bytes
        .get(*cursor..*cursor + 4)
        .context("incomplete pack header")?;
    *cursor += 4;
    Ok(u32::from_le_bytes(n.try_into()?) as usize)
}

impl Library {
    fn open(bytes: &[u8], verify: bool) -> Result<Self> {
        ensure!(
            bytes.len() <= MAX_BYTES && bytes.starts_with(MAGIC),
            "expected a BLKP v2 file"
        );
        let mut cur = MAGIC.len();
        let size = number(bytes, &mut cur)?;
        ensure!(size <= 8 << 20, "asset directory is too large");
        let header: serde_json::Value = serde_json::from_slice(
            bytes
                .get(cur..cur + size)
                .context("incomplete pack manifest")?,
        )?;
        cur += size;
        ensure!(
            header["id"] == HEADER && header["schema"] == 1,
            "unsupported arena pack"
        );
        let id: [u8; 32] = serde_json::from_value(header["digest"].clone())?;
        let names = header["files"].as_array().context("missing file list")?;
        let n = number(bytes, &mut cur)?;
        ensure!(
            (1..=MAX_FILES).contains(&n) && n == names.len(),
            "bad asset count"
        );
        let mut assets = Entries::new();
        for entry in names {
            let name = entry.as_str().context("asset path is not a string")?;
            ensure!(format::valid_name(name), "invalid asset path");
            let hash = bytes.get(cur..cur + 8).context("missing asset key")?;
            cur += 8;
            ensure!(
                hash == format::key(name).to_le_bytes(),
                "wrong asset key for {name}"
            );
            let length = number(bytes, &mut cur)?;
            ensure!(length <= bytes.len() - cur, "incomplete asset {name}");
            let data = &bytes[cur..cur + length];
            cur += length;
            ensure!(
                assets.insert(name.to_owned(), data.to_vec()).is_none(),
                "duplicate asset {name}"
            );
        }
        ensure!(cur == bytes.len(), "unexpected trailing data");
        ensure!(
            !verify || format::identity(&assets) == id,
            "arena pack checksum mismatch"
        );
        Ok(Self { assets, id })
    }
}
