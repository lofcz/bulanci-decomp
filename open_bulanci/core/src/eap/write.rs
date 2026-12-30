//! Extended Bulánci: writing `.eap` maps, as the map editor of OpenBulánci does.
//!
//! The layout is the one [`super::Archive`] reads: a `GZIP` header with the
//! offset of the block directory, the resource stream in 32 KiB blocks, each
//! a separate zlib stream, then the stream size and the zlib-compressed block
//! offsets. The resource stream starts with the resource count, the size of
//! that header (8) and a 24-byte record per resource (`90`, id, class, offset
//! from the end of the records, size), followed by each resource as its class
//! and its data.

use super::{decode_stream, Reader, CHUNK_SIZE, MAX_ARCHIVE};
use anyhow::{ensure, Result};
use flate2::{write::ZlibEncoder, Compression};
use std::io::Write;

/// One resource of a map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: u32,
    pub class: u32,
    pub data: Vec<u8>,
}

/// The resources of a map in the order of its records, as stored (unlike
/// [`super::Archive`], which shows the full background of a large map in place
/// of its preview).
pub fn items(map: &[u8]) -> Result<Vec<Item>> {
    let stream = decode_stream(map, MAX_ARCHIVE)?;
    let mut header = Reader(&stream);
    let count = header.dword()? as usize;
    header.dword()?;
    ensure!(count <= 65536, "invalid EAP entry count");
    let data_start = 8 + count * 24;
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        ensure!(header.dword()? == 90, "missing stream resource header");
        let id = header.dword()?;
        let class = header.dword()?;
        let position = u64::from_le_bytes(header.take(8)?.try_into().unwrap()) as usize;
        let size = header.dword()? as usize;
        let start = data_start
            .checked_add(position)
            .and_then(|start| start.checked_add(4))
            .filter(|start| start.saturating_add(size) <= stream.len());
        let Some(start) = start else {
            anyhow::bail!("invalid range for resource {id:#x}");
        };
        ensure!(
            stream[start - 4..start] == class.to_le_bytes(),
            "invalid class header of resource {id:#x}"
        );
        items.push(Item {
            id,
            class,
            data: stream[start..start + size].to_vec(),
        });
    }
    Ok(items)
}

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// A complete `.eap` with these resources.
pub fn compose(items: &[Item]) -> Vec<u8> {
    let mut stream = Vec::new();
    stream.extend((items.len() as u32).to_le_bytes());
    stream.extend(8u32.to_le_bytes());
    let mut position = 0u64;
    for item in items {
        stream.extend(90u32.to_le_bytes());
        stream.extend(item.id.to_le_bytes());
        stream.extend(item.class.to_le_bytes());
        stream.extend(position.to_le_bytes());
        stream.extend((item.data.len() as u32).to_le_bytes());
        position += 4 + item.data.len() as u64;
    }
    for item in items {
        stream.extend(item.class.to_le_bytes());
        stream.extend(&item.data);
    }
    let mut blocks = Vec::new();
    let mut offsets = vec![12u64];
    for chunk in stream.chunks(CHUNK_SIZE) {
        blocks.extend(zlib(chunk));
        offsets.push(12 + blocks.len() as u64);
    }
    let directory = *offsets.last().unwrap();
    let table: Vec<u8> = offsets.iter().flat_map(|o| o.to_le_bytes()).collect();
    let table = zlib(&table);
    let mut map = Vec::with_capacity(12 + blocks.len() + 12 + table.len());
    map.extend(b"GZIP");
    map.extend(directory.to_le_bytes());
    map.extend(blocks);
    map.extend((stream.len() as u64).to_le_bytes());
    map.extend((table.len() as u32).to_le_bytes());
    map.extend(table);
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eap::Archive;

    #[test]
    fn written_maps_read_back() -> Result<()> {
        let big = (0..100_000u32)
            .map(|i| (i * 7 % 251) as u8)
            .collect::<Vec<_>>();
        let written = vec![
            Item {
                id: 100000,
                class: 94,
                data: vec![1, 2, 3],
            },
            Item {
                id: 100001,
                class: 2026,
                data: big,
            },
            Item {
                id: 100002,
                class: 9001,
                data: Vec::new(),
            },
        ];
        let map = compose(&written);
        assert_eq!(items(&map)?, written);
        let (archive, _) = Archive::parse(&map)?;
        assert_eq!(archive.get(100000), Some((94, &[1u8, 2, 3][..])));
        assert_eq!(archive.get(100001).unwrap().1, &written[1].data[..]);
        assert_eq!(archive.ids().collect::<Vec<_>>(), [100000, 100001, 100002]);
        assert_eq!(compose(&[]).len(), compose(&[]).len());
        assert!(items(&compose(&[]))?.is_empty());
        Ok(())
    }
}
