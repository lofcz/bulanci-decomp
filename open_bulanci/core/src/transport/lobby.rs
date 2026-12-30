use super::{LocalPlayer, CHUNK_BYTES};
use crate::levels::STOCK_LEVELS;
use crate::RoundRules;
use serde::{Deserialize, Serialize};

const MAX_VARINT_BYTES: usize = u32::BITS.div_ceil(7) as usize;
const KEYS_PER_PAGE: usize = CHUNK_BYTES / MAX_VARINT_BYTES;
pub const MAX_LEVELS: usize = u16::MAX as usize;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapPage {
    pub offset: u16,
    pub keys: Vec<u32>,
    pub last: bool,
}

impl MapPage {
    pub fn from_keys(keys: &[u32], offset: u16) -> Option<Self> {
        let pending = keys.get(offset as usize..)?;
        let count = pending.len().min(KEYS_PER_PAGE);
        Some(Self {
            offset,
            keys: pending[..count].to_vec(),
            last: count == pending.len(),
        })
    }

    pub fn append_to(self, keys: &mut Vec<u32>) -> bool {
        if self.offset as usize != keys.len()
            || self.keys.len() > KEYS_PER_PAGE
            || (!self.last && self.keys.len() != KEYS_PER_PAGE)
            || keys.len() + self.keys.len() > MAX_LEVELS
            || self
                .keys
                .iter()
                .any(|key| *key == 0 || STOCK_LEVELS.contains(key))
            || self.keys.windows(2).any(|pair| pair[0] >= pair[1])
            || keys
                .last()
                .zip(self.keys.first())
                .is_some_and(|(prev, next)| prev >= next)
        {
            return false;
        }
        keys.extend(self.keys);
        true
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameChoice {
    pub map_key: u32,
    pub rules: RoundRules,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RoomStatus {
    pub revision: u32,
    pub acknowledged: u32,
    pub choice: GameChoice,
    pub request: Option<u16>,
    pub catalog: u32,
    pub shared_count: Option<u16>,
    pub can_start: bool,
    pub started: bool,
    pub confirmed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum RoomCommand {
    Maps(MapPage),
    RequestMaps {
        catalog: u32,
        offset: u16,
    },
    Edit {
        sequence: u32,
        players: Vec<LocalPlayer>,
        choice: Option<GameChoice>,
    },
    Start {
        revision: u32,
    },
    Confirm {
        revision: u32,
    },
    Source {
        revision: u32,
        index: u32,
        count: u32,
        data: Vec<u8>,
    },
}
