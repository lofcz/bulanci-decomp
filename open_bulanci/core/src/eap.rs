use crate::levels::{LevelAssets, LevelDescriptor, LevelRuntime, LevelSource};
use anyhow::{ensure, Context, Result};
use blake2::{Blake2s256, Digest};
use flate2::read::ZlibDecoder;
use std::collections::BTreeMap;
use std::io::Read;
use std::ops::Range;
use std::sync::OnceLock;

pub mod image;

pub const CHUNK_SIZE: usize = 32768;
pub const COMMUNITY_MAP_FLAG: u32 = 1 << 31;
const LEVEL_SCRIPT_CLASS: u32 = 2026;
const MAX_ARCHIVE: usize = 256 * 1024 * 1024;

#[derive(Clone, Copy)]
pub struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        ensure!(n <= self.0.len(), "truncated resource");
        let (data, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(data)
    }

    pub fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn word(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    pub fn dword(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn offset(&mut self) -> Result<usize> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()).try_into()?)
    }

    pub fn chunk(&mut self) -> Result<(u8, Reader<'a>)> {
        let size = self.dword()? as usize;
        ensure!(size >= 5, "invalid FLX chunk length");
        Ok((self.byte()?, Reader(self.take(size - 5)?)))
    }
}

fn overlay_offset(bytes: &[u8]) -> Result<usize> {
    if bytes.starts_with(b"GZIP") {
        return Ok(0);
    }
    ensure!(
        bytes.starts_with(b"MZ"),
        "expected a game executable or an EAP"
    );
    let mut image = Reader(bytes);
    image.take(0x3c)?;
    let pe = image.dword()? as usize;
    let mut headers = Reader(bytes.get(pe..).context("invalid PE offset")?);
    ensure!(headers.take(4)? == b"PE\0\0", "invalid PE signature");
    headers.take(2)?;
    let sections = headers.word()?;
    headers.take(12)?;
    let optional = headers.word()?;
    headers.take(optional as usize + 2)?;
    let mut end = 0;
    for _ in 0..sections {
        let mut section = Reader(headers.take(40)?);
        section.take(16)?;
        let size = section.dword()? as usize;
        let start = section.dword()? as usize;
        end = end.max(start.checked_add(size).context("invalid PE section")?);
    }
    ensure!(end <= bytes.len(), "missing game overlay");
    Ok(end)
}

fn inflate(chunk: &[u8], expected: usize, output: &mut Vec<u8>) -> Result<()> {
    let count = ZlibDecoder::new(chunk)
        .take(expected as u64 + 1)
        .read_to_end(output)?;
    ensure!(count == expected, "invalid compressed block length");
    Ok(())
}

struct Blocks {
    bytes: Vec<u8>,
    positions: Vec<usize>,
    size: usize,
}

impl Blocks {
    fn open(bytes: &[u8]) -> Result<Self> {
        let mut header = Reader(bytes);
        ensure!(header.take(4)? == b"GZIP", "missing GZIP directory");
        let directory = header.offset()?;
        let mut index = Reader(bytes.get(directory..).context("invalid block directory")?);
        let total = index.offset()?;
        ensure!(total <= MAX_ARCHIVE, "invalid stream size");
        let chunks = total.div_ceil(CHUNK_SIZE).max(1);
        let index_size = index.dword()? as usize;
        let mut table = Vec::new();
        inflate(index.take(index_size)?, (chunks + 1) * 8, &mut table)?;
        let mut entries = Reader(&table);
        let mut positions = Vec::with_capacity(chunks + 1);
        for _ in 0..=chunks {
            positions.push(entries.offset()?);
        }
        ensure!(
            positions[0] == 12
                && positions[chunks] == directory
                && if total == 0 {
                    directory == 12
                } else {
                    positions.windows(2).all(|p| p[0] < p[1])
                },
            "invalid stream block directory"
        );
        Ok(Self {
            bytes: bytes.to_vec(),
            positions,
            size: total,
        })
    }

    fn read(&self, range: Range<usize>) -> Result<Vec<u8>> {
        ensure!(
            range.start <= range.end && range.end <= self.size,
            "invalid EAP range"
        );
        let mut output = Vec::with_capacity(range.len());
        let mut scratch = Vec::new();
        for index in range.start / CHUNK_SIZE..range.end.div_ceil(CHUNK_SIZE) {
            let at = index * CHUNK_SIZE;
            let block = &self.bytes[self.positions[index]..self.positions[index + 1]];
            let size = CHUNK_SIZE.min(self.size - at);
            let start = range.start.saturating_sub(at);
            let end = size.min(range.end - at);
            if block.len() == size {
                output.extend_from_slice(&block[start..end]);
            } else if start == 0 && end == size {
                inflate(block, size, &mut output)?;
            } else {
                scratch.clear();
                inflate(block, size, &mut scratch)?;
                output.extend_from_slice(&scratch[start..end]);
            }
        }
        Ok(output)
    }
}

pub fn decode_stream(bytes: &[u8], max_size: usize) -> Result<Vec<u8>> {
    let stream = Blocks::open(bytes)?;
    ensure!(stream.size <= max_size, "stream too large");
    stream.read(0..stream.size)
}

struct Entry {
    class: u32,
    range: Range<usize>,
    bytes: OnceLock<Option<Vec<u8>>>,
}

pub struct Archive {
    blocks: Blocks,
    key: OnceLock<u32>,
    entries: BTreeMap<u32, Entry>,
}

impl Archive {
    pub fn parse(image: &[u8]) -> Result<(Self, &[u8])> {
        let offset = overlay_offset(image)?;
        let blocks = Blocks::open(&image[offset..])?;
        let header = blocks.read(0..8)?;
        let count = Reader(&header).dword()? as usize;
        ensure!(
            count <= 65536 && count <= (blocks.size - 8) / 24,
            "invalid EAP entry count"
        );
        let data_start = 8 + count * 24;
        let table = blocks.read(8..data_start)?;
        let mut reader = Reader(&table);
        let mut entries = BTreeMap::new();
        let mut total_size = 0;
        for _ in 0..count {
            ensure!(reader.dword()? == 90, "missing stream resource header");
            let id = reader.dword()?;
            let class = reader.dword()?;
            let position = reader.offset()?;
            let size = reader.dword()? as usize;
            ensure!(
                position <= blocks.size - data_start,
                "invalid offset for resource {id:#x}"
            );
            let start = data_start + position;
            ensure!(
                size <= MAX_ARCHIVE && size + 4 <= blocks.size - start,
                "invalid size for resource {id:#x}"
            );
            total_size += size + 4;
            ensure!(total_size <= MAX_ARCHIVE, "excessive EAP resource sizes");
            entries.insert(
                id,
                Entry {
                    class,
                    range: start..start + size + 4,
                    bytes: OnceLock::new(),
                },
            );
        }
        Ok((
            Self {
                blocks,
                entries,
                key: OnceLock::new(),
            },
            &image[..offset],
        ))
    }

    pub fn get(&self, id: u32) -> Option<(u32, &[u8])> {
        let entry = self.entries.get(&id)?;
        let bytes = entry
            .bytes
            .get_or_init(|| {
                let data = self.blocks.read(entry.range.clone()).ok()?;
                (data[..4] == entry.class.to_le_bytes()).then_some(data)
            })
            .as_ref()?;
        Some((entry.class, &bytes[4..]))
    }

    pub fn class(&self, id: u32) -> Option<u32> {
        self.entries.get(&id).map(|entry| entry.class)
    }

    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.entries.keys().copied()
    }

    pub fn level_assets(&self) -> Result<LevelAssets> {
        let mut assets = LevelAssets::new();
        for (&id, entry) in &self.entries {
            if !image::is_image(entry.class) {
                continue;
            }
            let (class, raw) = self
                .get(id)
                .with_context(|| format!("reading level image {id:#x}"))?;
            if let Some(asset) = image::metadata(class, raw)
                .with_context(|| format!("reading level asset {id:#x}"))?
            {
                assets.insert(id, asset);
            }
        }
        Ok(assets)
    }

    fn map_key(&self) -> u32 {
        *self.key.get_or_init(|| map_key(&self.blocks.bytes))
    }

    fn level_script(&self) -> Result<&[u8]> {
        let id = self
            .ids()
            .find(|&id| self.class(id) == Some(LEVEL_SCRIPT_CLASS))
            .context("missing EAP level script")?;
        let (_, script) = self.get(id).context("invalid EAP level script")?;
        Ok(script)
    }

    fn source_with_assets(&self, assets: LevelAssets) -> Result<LevelSource> {
        LevelSource::community_with_resources(
            self.map_key(),
            self.level_script()?,
            assets,
            self.ids(),
        )
    }

    pub fn describe_level(&self, language: i32) -> Result<LevelDescriptor> {
        let description = self.source_with_assets(LevelAssets::new())?;
        LevelRuntime::describe(&description, language).or_else(|_| {
            let full = self.level_source()?;
            LevelRuntime::describe(&full, language)
        })
    }

    pub fn level_source(&self) -> Result<LevelSource> {
        self.source_with_assets(self.level_assets()?)
    }
}

pub fn map_key(bytes: &[u8]) -> u32 {
    let digest = Blake2s256::digest(bytes);
    u32::from_le_bytes(digest[..4].try_into().unwrap()) | COMMUNITY_MAP_FLAG
}

impl LevelSource {
    pub fn from_eap(bytes: &[u8]) -> Result<Self> {
        let (archive, _) = Archive::parse(bytes)?;
        archive.level_source()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_level_descriptions_match_the_menu_without_reading_images() -> Result<()> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
        let (mut archive, _) = Archive::parse(&std::fs::read(path)?)?;
        let key = archive.map_key();
        assert_ne!(key & COMMUNITY_MAP_FLAG, 0);
        let stock = LevelSource::stock(crate::levels::STOCK_LEVELS[0])?;
        assert!(archive
            .ids()
            .eq((0..crate::levels::FIRST_LEVEL_RESOURCE).filter(|&id| stock.has_resource(id))));
        for mut expected in LevelRuntime::catalog(1)? {
            let resource = expected.key;
            expected.key = key;
            assert_eq!(archive.describe_level(1)?, expected);
            let script = archive.entries.remove(&resource).unwrap();
            assert!(script.bytes.get().is_some());
        }
        assert!(archive
            .entries
            .values()
            .all(|entry| entry.bytes.get().is_none()));
        Ok(())
    }

    #[test]
    fn map_list_reads_scripts_without_inflating_images() -> Result<()> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig");
        for name in ["autobusy.eap", "myLevel.eap"] {
            let bytes = std::fs::read(root.join(name))?;
            let (archive, _) = Archive::parse(&bytes)?;
            let descriptor = archive.describe_level(1)?;
            let index = archive.source_with_assets(LevelAssets::new())?;
            assert!(archive.ids().all(|id| index.has_resource(id)));
            assert!(archive.entries.values().all(|entry| {
                (entry.class == LEVEL_SCRIPT_CLASS) == entry.bytes.get().is_some()
            }));
            let full = archive.level_source()?;
            assert!(archive.ids().all(|id| full.has_resource(id)));
            assert_eq!(descriptor, LevelRuntime::describe(&full, 1)?);
        }
        Ok(())
    }

    #[test]
    fn corrupt_audio_does_not_prevent_hosting_a_level() -> Result<()> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/myLevel.eap");
        let mut bytes = std::fs::read(path)?;
        let (original, _) = Archive::parse(&bytes)?;
        let source = original.level_source()?;
        assert_eq!(source.map_key(), 0xd9d1ee1b);
        let (&id, audio) = original
            .entries
            .iter()
            .find(|(_, e)| e.class == 48)
            .unwrap();
        assert!(audio.bytes.get().is_none());
        let block = audio.range.start.div_ceil(CHUNK_SIZE);
        assert!((block + 1) * CHUNK_SIZE <= audio.range.end);
        bytes[original.blocks.positions[block + 1] - 1] ^= 1;
        let (damaged, _) = Archive::parse(&bytes)?;
        assert!(damaged.get(id).is_none());
        assert_eq!(damaged.level_assets()?, original.level_assets()?);
        let other = LevelSource::from_eap(&bytes)?;
        assert_ne!(other.map_key(), source.map_key());
        assert_eq!(other.map_key(), map_key(&bytes));
        Ok(())
    }
}
