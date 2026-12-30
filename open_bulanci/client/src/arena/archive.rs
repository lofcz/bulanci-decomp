use anyhow::{anyhow, ensure, Context, Result};
use flate2::read::ZlibDecoder;
use std::collections::BTreeMap;
use std::io::Read;
use std::ops::Range;

const CHUNK_SIZE: usize = 32768;
const MAX_ARCHIVE: usize = 256 * 1024 * 1024;

#[derive(Clone, Copy)]
pub(super) struct Reader<'a>(pub &'a [u8]);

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

fn unpack(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut header = Reader(bytes);
    ensure!(header.take(4)? == b"GZIP", "missing GZIP directory");
    let directory = header.offset()?;
    let mut index = Reader(bytes.get(directory..).context("invalid block directory")?);
    let total = index.offset()?;
    ensure!((8..=MAX_ARCHIVE).contains(&total), "invalid EAP size");
    let chunks = total.div_ceil(CHUNK_SIZE);
    let index_size = index.dword()? as usize;
    let mut table = Vec::new();
    inflate(index.take(index_size)?, (chunks + 1) * 8, &mut table)?;
    let mut entries = Reader(&table);
    let mut start = entries.offset()?;
    ensure!(start == 12, "invalid first block");
    let mut output = Vec::with_capacity(total);
    for _ in 0..chunks {
        let end = entries.offset()?;
        ensure!(end > start && end <= directory, "invalid EAP block");
        let block = &bytes[start..end];
        let length = (total - output.len()).min(CHUNK_SIZE);
        if block.len() == length {
            output.extend_from_slice(block);
        } else {
            inflate(block, length, &mut output)?;
        }
        start = end;
    }
    ensure!(start == directory, "invalid last block");
    Ok(output)
}

pub(super) struct Archive {
    bytes: Vec<u8>,
    entries: BTreeMap<u32, (u32, Range<usize>)>,
}

impl Archive {
    pub fn parse(image: &[u8]) -> Result<(Self, &[u8])> {
        let offset = overlay_offset(image)?;
        let bytes = unpack(&image[offset..])?;
        let mut reader = Reader(&bytes);
        let count = reader.dword()? as usize;
        reader.dword()?;
        ensure!(count <= reader.0.len() / 24, "invalid EAP entry count");
        let data_start = 8 + count * 24;
        let mut entries = BTreeMap::new();
        for _ in 0..count {
            ensure!(reader.dword()? == 90, "missing stream resource header");
            let id = reader.dword()?;
            let class = reader.dword()?;
            let position = reader.offset()?;
            let size = reader.dword()? as usize;
            let data = bytes[data_start..]
                .get(position..)
                .ok_or_else(|| anyhow!("invalid offset for resource {id:#x}"))?;
            let mut item = Reader(data);
            ensure!(item.dword()? == class, "wrong class for resource {id:#x}");
            item.take(size)?;
            let start = data_start + position + 4;
            entries.insert(id, (class, start..start + size));
        }
        Ok((Self { bytes, entries }, &image[..offset]))
    }

    pub fn get(&self, id: u32) -> Option<(u32, &[u8])> {
        let (class, range) = self.entries.get(&id)?;
        Some((*class, &self.bytes[range.clone()]))
    }

    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.entries.keys().copied()
    }
}
