use anyhow::{ensure, Result};
use std::collections::VecDeque;

pub const DATAGRAM_LIMIT: usize = crate::transport::DATAGRAM_LIMIT - 64;

const HEADER: usize = 14;
const PAYLOAD: usize = DATAGRAM_LIMIT - HEADER;
const MAX_SLICES: usize = 128;
const MAX_ENCODED: usize = MAX_SLICES * PAYLOAD;
const MAX_DECODED: usize = 512 * 1024;
const PIPELINE: usize = 6;
const PLAIN: u8 = 0x51;
const COMPRESSED: u8 = 0x52;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Stamp {
    pub tick: u32,
    pub baseline_age: u8,
    pub lead: u8,
    pub latency: u8,
    pub jitter: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Header {
    stamp: Stamp,
    codec: u8,
    len: usize,
}

impl Header {
    fn wrap(self, index: usize, payload: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER + payload.len());
        bytes.extend([
            self.codec,
            index as u8,
            self.stamp.baseline_age,
            self.stamp.lead,
        ]);
        bytes.extend(self.stamp.tick.to_le_bytes());
        bytes.extend((self.len as u32).to_le_bytes());
        bytes.extend([self.stamp.latency, self.stamp.jitter]);
        bytes.extend(payload);
        bytes
    }

    fn parse(bytes: &[u8]) -> Result<(Self, usize)> {
        ensure!(
            (HEADER + 1..=DATAGRAM_LIMIT).contains(&bytes.len()),
            "invalid snapshot packet length"
        );
        let codec = bytes[0];
        ensure!(
            matches!(codec, PLAIN | COMPRESSED),
            "invalid snapshot codec"
        );
        let index = bytes[1] as usize;
        let stamp = Stamp {
            tick: u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            baseline_age: bytes[2],
            lead: bytes[3],
            latency: bytes[12],
            jitter: bytes[13],
        };
        let len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        ensure!((1..=MAX_ENCODED).contains(&len), "invalid snapshot size");
        let header = Self { stamp, codec, len };
        let count = header.slices();
        let expected = if index < count {
            PAYLOAD.min(len - index * PAYLOAD)
        } else {
            ensure!(index == count && count > 1, "invalid snapshot slice");
            PAYLOAD
        };
        ensure!(bytes.len() == HEADER + expected, "truncated snapshot slice");
        Ok((header, index))
    }

    fn slices(self) -> usize {
        self.len.div_ceil(PAYLOAD)
    }

    fn unpack(self, bytes: Vec<u8>) -> Result<(Stamp, Vec<u8>)> {
        let data = if self.codec == COMPRESSED {
            zstd::bulk::decompress(&bytes, MAX_DECODED)?
        } else {
            bytes
        };
        Ok((self.stamp, data))
    }
}

fn xor(dst: &mut [u8], src: &[u8]) {
    for (out, byte) in dst.iter_mut().zip(src) {
        *out ^= byte;
    }
}

pub(super) struct Payload {
    codec: u8,
    bytes: Vec<u8>,
    parity: Option<Vec<u8>>,
}

impl Payload {
    pub fn new(mut bytes: Vec<u8>, shared: bool) -> Result<Self> {
        ensure!(
            (1..=MAX_DECODED).contains(&bytes.len()),
            "invalid snapshot size"
        );
        let mut codec = PLAIN;
        if bytes.len() > PAYLOAD || shared && bytes.len() > PAYLOAD / 4 {
            let compressed = zstd::bulk::compress(&bytes, 1)?;
            if compressed.len() < bytes.len() {
                codec = COMPRESSED;
                bytes = compressed;
            }
        }
        ensure!(bytes.len() <= MAX_ENCODED, "encoded snapshot too large");
        let parity = (bytes.len() > PAYLOAD).then(|| {
            let mut parity = vec![0; PAYLOAD];
            for block in bytes.chunks(PAYLOAD) {
                xor(&mut parity, block);
            }
            parity
        });
        Ok(Self {
            codec,
            bytes,
            parity,
        })
    }

    pub fn packets(&self, stamp: Stamp) -> Vec<Vec<u8>> {
        let header = Header {
            stamp,
            codec: self.codec,
            len: self.bytes.len(),
        };
        self.bytes
            .chunks(PAYLOAD)
            .chain(self.parity.as_deref())
            .enumerate()
            .map(|(index, block)| header.wrap(index, block))
            .collect()
    }
}

struct Assembly {
    header: Header,
    contents: Vec<u8>,
    parity: Option<Vec<u8>>,
    received: u128,
}

impl Assembly {
    fn append(&mut self, index: usize, payload: &[u8]) -> bool {
        let slices = self.header.slices();
        if index == slices {
            self.parity = Some(payload.to_vec());
        } else {
            let start = index * PAYLOAD;
            self.contents[start..start + payload.len()].copy_from_slice(payload);
            self.received |= 1u128 << index;
        }
        let missing = slices - self.received.count_ones() as usize;
        if missing == 0 {
            return true;
        }
        if missing == 1 {
            if let Some(mut recovered) = self.parity.take() {
                for block in self.contents.chunks(PAYLOAD) {
                    xor(&mut recovered, block);
                }
                let offset = self.received.trailing_ones() as usize * PAYLOAD;
                let len = (self.contents.len() - offset).min(PAYLOAD);
                self.contents[offset..offset + len].copy_from_slice(&recovered[..len]);
                return true;
            }
        }
        false
    }
}

#[derive(Default)]
pub(super) struct Receiver(VecDeque<Assembly>);

impl Receiver {
    pub fn accept(&mut self, bytes: &[u8], last: Option<u32>) -> Result<Option<(Stamp, Vec<u8>)>> {
        let (header, index) = Header::parse(bytes)?;
        if last.is_some_and(|tick| header.stamp.tick <= tick) {
            return Ok(None);
        }
        let payload = &bytes[HEADER..];
        if header.slices() == 1 {
            return Ok(Some(header.unpack(payload.to_vec())?));
        }
        self.0
            .retain(|a| last.is_none_or(|tick| a.header.stamp.tick > tick));
        let position = if let Some(i) = self.0.iter().position(|a| a.header == header) {
            i
        } else {
            if self.0.len() == PIPELINE {
                self.0.pop_front();
            }
            self.0.push_back(Assembly {
                header,
                contents: vec![0; header.len],
                parity: None,
                received: 0,
            });
            self.0.len() - 1
        };
        if self.0[position].append(index, payload) {
            let complete = self.0.remove(position).unwrap();
            return Ok(Some(header.unpack(complete.contents)?));
        }
        Ok(None)
    }
}
