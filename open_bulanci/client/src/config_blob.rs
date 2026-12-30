use crate::settings::{SettingsStore, KEY_CONFIG};
use bulanci_core::eap::{decode_stream, CHUNK_SIZE};
use flate2::{read::GzDecoder, write::ZlibEncoder, Compression};
use std::io::{Read, Write};

pub(crate) const MAX_CONFIG: usize = 16 * 1024 * 1024;

fn deflate(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

pub fn compress(payload: &[u8]) -> Vec<u8> {
    let mut output = b"GZIP".to_vec();
    output.extend(0u64.to_le_bytes());
    let mut offsets = Vec::new();
    offsets.extend((output.len() as u64).to_le_bytes());
    for block in payload.chunks(CHUNK_SIZE) {
        let packed = deflate(block);
        if packed.len() * 100 / block.len() < 80 {
            output.extend(packed);
        } else {
            output.extend(block);
        }
        offsets.extend((output.len() as u64).to_le_bytes());
    }
    let directory = output.len() as u64;
    if payload.is_empty() {
        offsets.extend(directory.to_le_bytes());
    }
    output[4..12].copy_from_slice(&directory.to_le_bytes());
    let table = deflate(&offsets);
    output.extend((payload.len() as u64).to_le_bytes());
    output.extend((table.len() as u32).to_le_bytes());
    output.extend(table);
    output
}

pub fn decompress(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.starts_with(&[0x1f, 0x8b]) {
        let mut output = Vec::new();
        GzDecoder::new(bytes)
            .take(MAX_CONFIG as u64 + 1)
            .read_to_end(&mut output)
            .ok()?;
        return (output.len() <= MAX_CONFIG).then_some(output);
    }
    decode_stream(bytes, MAX_CONFIG).ok()
}

pub fn save(store: &dyn SettingsStore, payload: &[u8]) {
    if payload.len() > MAX_CONFIG {
        eprintln!("[settings] Config exceeds {MAX_CONFIG} bytes");
        return;
    }
    store.set_bytes(KEY_CONFIG, &compress(payload));
}

pub fn load(store: &dyn SettingsStore) -> Option<Vec<u8>> {
    decompress(&store.get_bytes(KEY_CONFIG)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_and_compressed_blocks_share_the_retail_directory() {
        let mut rng = fastrand::Rng::with_seed(11);
        let mut bytes = vec![0; CHUNK_SIZE * 2 + 13];
        rng.fill(&mut bytes[CHUNK_SIZE..]);
        for len in [0, 1, CHUNK_SIZE, 2 * CHUNK_SIZE, bytes.len()] {
            let encoded = compress(&bytes[..len]);
            assert_eq!(&encoded[..4], b"GZIP");
            assert_eq!(decompress(&encoded).as_deref(), Some(&bytes[..len]));
            if len > 0 {
                assert!(decode_stream(&encoded, len - 1).is_err());
            }
            assert!(decompress(&encoded[..encoded.len() - 1]).is_none());
        }
        let encoded = compress(&bytes);
        let directory = u64::from_le_bytes(encoded[4..12].try_into().unwrap()) as usize;
        assert_eq!(
            &encoded[directory - 13..directory],
            &bytes[bytes.len() - 13..]
        );
        assert!(directory < CHUNK_SIZE * 2);
    }

    #[test]
    fn accepts_the_earlier_port_gzip_and_ignores_invalid_data() {
        let mut writer = flate2::write::GzEncoder::new(Vec::new(), Compression::default());
        writer.write_all(b"previous settings").unwrap();
        assert_eq!(
            decompress(&writer.finish().unwrap()).unwrap(),
            b"previous settings"
        );
        assert!(decompress(&[0x1f, 0x8b, 0]).is_none());
        assert!(decompress(b"GZIP").is_none());
        assert!(decompress(b"").is_none());
    }
}
