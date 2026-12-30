use crate::levels::{
    LevelAssets, LevelDescriptor, LevelRuntime, LevelSource, MAX_LEVEL_SCRIPT_BYTES,
};
use anyhow::{ensure, Context, Result};
use blake2::{Blake2s256, Digest};
use flate2::{Decompress, FlushDecompress, Status};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::Read;
use std::ops::Range;
use std::path::Path;
use std::sync::{Arc, OnceLock};

pub mod extension;
pub mod image;
pub mod write;

pub const CHUNK_SIZE: usize = 32768;
pub const COMMUNITY_MAP_FLAG: u32 = 1 << 31;
const LEVEL_SCRIPT_CLASS: u32 = 2026;
pub const MAX_ARCHIVE: usize = 256 * 1024 * 1024;

pub fn read_pack(path: &Path) -> Result<Arc<Vec<u8>>> {
    let mut file = std::fs::File::open(path)?;
    let size = file.metadata()?.len();
    ensure!(size <= MAX_ARCHIVE as u64, "archive too large");
    let mut bytes = vec![0; size as usize];
    file.read_exact(&mut bytes)?;
    ensure!(file.read(&mut [0])? == 0, "archive grew while reading");
    Ok(Arc::new(bytes))
}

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
    let start = output.len();
    output.resize(start + expected, 0);
    let mut decoder = Decompress::new(true);
    let status = decoder.decompress(chunk, &mut output[start..], FlushDecompress::Finish)?;
    ensure!(
        status == Status::StreamEnd && decoder.total_out() == expected as u64,
        "invalid compressed block length"
    );
    Ok(())
}

struct Blocks {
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
            positions,
            size: total,
        })
    }

    fn read(&self, bytes: &[u8], range: Range<usize>) -> Result<Vec<u8>> {
        ensure!(
            range.start <= range.end && range.end <= self.size,
            "invalid EAP range"
        );
        let mut output = Vec::with_capacity(range.len());
        let mut scratch = Vec::new();
        for index in range.start / CHUNK_SIZE..range.end.div_ceil(CHUNK_SIZE) {
            let at = index * CHUNK_SIZE;
            let block = &bytes[self.positions[index]..self.positions[index + 1]];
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
    stream.read(bytes, 0..stream.size)
}

struct Entry {
    class: u32,
    range: Range<usize>,
    bytes: OnceLock<Option<Vec<u8>>>,
}

pub struct Archive {
    image: Arc<Vec<u8>>,
    offset: usize,
    blocks: Blocks,
    key: OnceLock<u32>,
    entries: BTreeMap<u32, Entry>,
    /// Extended Bulánci: JSON of the map editor's extension, see [`extension`].
    extension: Option<String>,
}

impl Archive {
    pub fn parse(image: &[u8]) -> Result<(Self, &[u8])> {
        Self::parse_image(image, None)
    }

    pub fn parse_shared(image: &Arc<Vec<u8>>) -> Result<(Self, &[u8])> {
        Self::parse_image(image, Some(image))
    }

    fn parse_image<'a>(image: &'a [u8], shared: Option<&Arc<Vec<u8>>>) -> Result<(Self, &'a [u8])> {
        let offset = overlay_offset(image)?;
        let payload = &image[offset..];
        ensure!(payload.len() <= MAX_ARCHIVE, "archive too large");
        let blocks = Blocks::open(payload)?;
        let header = blocks.read(payload, 0..8)?;
        let count = Reader(&header).dword()? as usize;
        ensure!(
            count <= 65536 && count <= (blocks.size - 8) / 24,
            "invalid EAP entry count"
        );
        let data_start = 8 + count * 24;
        let table = blocks.read(payload, 8..data_start)?;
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
        let extension = entries
            .values()
            .find(|entry| entry.class == extension::EXTENSION_CLASS)
            .and_then(|entry| blocks.read(payload, entry.range.clone()).ok())
            .and_then(|data| extension::decode(&data[4..]));
        if let Some(world) = extension.as_deref().and_then(extension::world) {
            show_large_background(&mut entries, &blocks, payload, &world);
        }
        Ok((
            Self {
                image: shared
                    .cloned()
                    .unwrap_or_else(|| Arc::new(payload.to_vec())),
                offset: if shared.is_some() { offset } else { 0 },
                blocks,
                entries,
                key: OnceLock::new(),
                extension,
            },
            &image[..offset],
        ))
    }

    /// Extended Bulánci: JSON of the map editor's extension, if the map has one.
    pub fn extension(&self) -> Option<&str> {
        self.extension.as_deref()
    }

    fn read_entry(&self, entry: &Entry, range: Range<usize>) -> Option<Vec<u8>> {
        let data = self.blocks.read(&self.image[self.offset..], range).ok()?;
        (data[..4] == entry.class.to_le_bytes()).then_some(data)
    }

    pub fn get(&self, id: u32) -> Option<(u32, &[u8])> {
        let entry = self.entries.get(&id)?;
        let bytes = entry
            .bytes
            .get_or_init(|| self.read_entry(entry, entry.range.clone()))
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
            let data = match entry.bytes.get() {
                Some(cached) => cached.as_deref().map(Cow::Borrowed),
                None => {
                    let mut range = entry.range.clone();
                    if let Some(header) = image::header_size(entry.class) {
                        range.end = range.end.min(range.start + 4 + header);
                    }
                    self.read_entry(entry, range).map(Cow::Owned)
                }
            }
            .with_context(|| format!("reading level image {id:#x}"))?;
            if let Some(asset) = image::metadata(entry.class, &data[4..])
                .with_context(|| format!("reading level asset {id:#x}"))?
            {
                assets.insert(id, asset);
            }
        }
        Ok(assets)
    }

    fn map_key(&self) -> u32 {
        *self.key.get_or_init(|| map_key(&self.image[self.offset..]))
    }

    fn level_script(&self) -> Result<&[u8]> {
        let (&id, entry) = self
            .entries
            .iter()
            .find(|(_, entry)| entry.class == LEVEL_SCRIPT_CLASS)
            .context("missing EAP level script")?;
        ensure!(
            entry.range.len() <= 4 + MAX_LEVEL_SCRIPT_BYTES,
            "level script is too large"
        );
        let (_, script) = self.get(id).context("invalid EAP level script")?;
        Ok(script)
    }

    fn source_with_assets(&self, script: &[u8], assets: LevelAssets) -> Result<LevelSource> {
        LevelSource::community_with_extension(
            self.map_key(),
            script,
            assets,
            self.ids(),
            self.extension.clone(),
        )
    }

    pub fn describe_level(&self, language: i32) -> Result<LevelDescriptor> {
        let script = self.level_script()?;
        let description = self.source_with_assets(script, LevelAssets::new())?;
        LevelRuntime::describe(&description, language).or_else(|_| {
            let full = self.source_with_assets(script, self.level_assets()?)?;
            LevelRuntime::describe(&full, language)
        })
    }

    pub fn level_source(&self) -> Result<LevelSource> {
        self.source_with_assets(self.level_script()?, self.level_assets()?)
    }
}

/// Extended Bulánci: a large map keeps a reduced preview of its world in the
/// ordinary arena background for the retail game. Our game shows the full
/// background instead, so the background resource reads the large image.
fn show_large_background(
    entries: &mut BTreeMap<u32, Entry>,
    blocks: &Blocks,
    payload: &[u8],
    _world: &extension::World,
) {
    let Some(large) = entries
        .values()
        .find(|entry| entry.class == image::LARGE_JPEG)
        .map(|entry| entry.range.clone())
    else {
        return;
    };
    let background = entries.iter().find_map(|(&id, entry)| {
        if entry.class != image::JPEG {
            return None;
        }
        let data = blocks.read(payload, entry.range.clone()).ok()?;
        let (width, height) = image::jpeg_size(&data[4..]).ok()?;
        // The arena background is 800 × 515, the loading screen 800 × 600.
        (width == 800 && height < 560).then_some(id)
    });
    let Some(id) = background else {
        return;
    };
    let fits = blocks
        .read(payload, large.clone())
        .ok()
        .and_then(|data| image::jpeg_size(&data[4..]).ok())
        .is_some_and(|(w, h)| w > 800 || h > 515);
    if fits {
        entries.insert(
            id,
            Entry {
                class: image::LARGE_JPEG,
                range: large,
                bytes: OnceLock::new(),
            },
        );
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
    use std::io::Write;

    fn compressed(bytes: &[u8]) -> Result<Vec<u8>> {
        let mut writer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        writer.write_all(bytes)?;
        Ok(writer.finish()?)
    }

    #[test]
    fn compressed_block_requires_its_checksum_and_exact_length() -> Result<()> {
        let plain = vec![19; CHUNK_SIZE];
        let packed = compressed(&plain)?;
        let mut output = vec![1, 2];
        inflate(&packed, plain.len(), &mut output)?;
        assert_eq!(&output[2..], plain);
        assert!(inflate(&packed[..packed.len() - 1], plain.len(), &mut Vec::new()).is_err());
        assert!(inflate(&packed, plain.len() - 1, &mut Vec::new()).is_err());
        assert!(inflate(&packed, plain.len() + 1, &mut Vec::new()).is_err());
        Ok(())
    }

    fn single_resource(class: u32, payload: &[u8]) -> Result<Arc<Vec<u8>>> {
        let data: Vec<u8> = [1, 0, 90, 12, class, 0, 0, payload.len() as u32, class]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .chain(payload.iter().copied())
            .collect();
        let directory = 12 + data.len() as u64;
        let positions: Vec<_> = (12..directory)
            .step_by(CHUNK_SIZE)
            .chain([directory])
            .flat_map(u64::to_le_bytes)
            .collect();
        let table = compressed(&positions)?;
        let mut bytes = b"GZIP".to_vec();
        bytes.extend(directory.to_le_bytes());
        bytes.extend(&data);
        bytes.extend((data.len() as u64).to_le_bytes());
        bytes.extend((table.len() as u32).to_le_bytes());
        bytes.extend(table);
        Ok(Arc::new(bytes))
    }

    #[test]
    fn oversized_level_script_is_rejected_before_resource_reads() -> Result<()> {
        let shared = single_resource(LEVEL_SCRIPT_CLASS, &vec![0; MAX_LEVEL_SCRIPT_BYTES + 1])?;
        let (archive, _) = Archive::parse_shared(&shared)?;
        assert!(archive.describe_level(1).is_err());
        assert!(archive.level_source().is_err());
        assert!(archive.entries[&12].bytes.get().is_none());
        assert!(archive.key.get().is_none());
        Ok(())
    }

    #[test]
    fn shared_pack_metadata_does_not_cache_bitmap_pixels() -> Result<()> {
        let pixels = [2u32, 1, 3, 2, u32::MAX]
            .into_iter()
            .flat_map(u32::to_le_bytes);
        let bitmap: Vec<u8> = pixels.chain([255, 0, 0, 0, 0, 0, 7, 8]).collect();
        let shared = single_resource(image::BITMAP, &bitmap)?;
        let (archive, _) = Archive::parse_shared(&shared)?;
        assert!(Arc::ptr_eq(&archive.image, &shared));
        let assets = archive.level_assets()?;
        assert_eq!((assets[&12].width, assets[&12].height), (2, 1));
        assert!(archive.entries[&12].bytes.get().is_none());
        assert_eq!(archive.get(12), Some((image::BITMAP, bitmap.as_slice())));
        assert_eq!(archive.level_assets()?, assets);
        Ok(())
    }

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
            let index = archive.source_with_assets(archive.level_script()?, LevelAssets::new())?;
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
