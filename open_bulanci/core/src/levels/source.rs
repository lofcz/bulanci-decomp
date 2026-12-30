use super::{community, LevelAsset, LevelAssets, LevelFrame};
use anyhow::{bail, ensure, Context, Result};
use blake2::{Blake2s256, Digest};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::sync::{Arc, OnceLock};

pub const FIRST_LEVEL_RESOURCE: u32 = 100_000;
pub const STOCK_LEVELS: [u32; 6] = [65855, 65856, 65857, 65858, 65859, 65860];
const STOCK_RESOURCES: [RangeInclusive<u32>; 2] = [65_536..=65_874, 77_824..=77_831];

const SCRIPTS: [&str; STOCK_LEVELS.len()] = [
    include_str!("../../../paks/base_levels/levels/dj_slaughter.luau"),
    include_str!("../../../paks/base_levels/levels/bedtime_story.luau"),
    include_str!("../../../paks/base_levels/levels/steel_works.luau"),
    include_str!("../../../paks/base_levels/levels/malaria.luau"),
    include_str!("../../../paks/base_levels/levels/eight_bit.luau"),
    include_str!("../../../paks/base_levels/levels/exitus.luau"),
];

const STOCK_METADATA: &str = include_str!("stock.json");

#[derive(Deserialize, Default)]
#[serde(default)]
struct Track {
    width: i32,
    height: i32,
    duration_ms: u32,
    frames: u32,
    moves: Vec<(usize, i32, i32)>,
    markers: Vec<(usize, u16)>,
}

fn stock_assets() -> &'static LevelAssets {
    static ASSETS: OnceLock<LevelAssets> = OnceLock::new();
    ASSETS.get_or_init(|| {
        let tracks: BTreeMap<u32, Track> =
            serde_json::from_str(STOCK_METADATA).expect("built-in level metadata");
        tracks
            .into_iter()
            .map(|(key, track)| {
                let time = |i| i * track.duration_ms / track.frames;
                let mut frames: Vec<_> = (0..track.frames)
                    .map(|i| LevelFrame {
                        duration_ms: time(i + 1) - time(i),
                        ..LevelFrame::default()
                    })
                    .collect();
                for (index, dx, dy) in track.moves {
                    let frame = &mut frames[index % track.frames as usize];
                    frame.offset.0 += dx;
                    frame.offset.1 += dy;
                }
                for (index, marker) in track.markers {
                    frames[index % track.frames as usize].markers.push(marker);
                }
                (
                    key,
                    LevelAsset {
                        width: track.width,
                        height: track.height,
                        frames,
                    },
                )
            })
            .collect()
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CommunityLevel {
    bytecode: Vec<u8>,
    assets: LevelAssets,
    #[serde(default)]
    other_resources: BTreeSet<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelSource {
    key: u32,
    community: Option<Arc<CommunityLevel>>,
}

impl Serialize for LevelSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (self.key, self.community.as_deref()).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for LevelSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (key, level) = <(u32, Option<CommunityLevel>)>::deserialize(deserializer)?;
        Ok(Self {
            key,
            community: level.map(Arc::new),
        })
    }
}

fn stock_script(key: u32) -> Result<&'static str> {
    let index = STOCK_LEVELS
        .iter()
        .position(|&id| id == key)
        .with_context(|| format!("unknown stock level {key}"))?;
    Ok(SCRIPTS[index])
}

pub fn content_hash(map_key: u32) -> Result<[u8; 32]> {
    LevelSource::stock(map_key)?.content_hash()
}

fn hash_text(hash: &mut Blake2s256, text: &str) {
    let mut segments = text.split("\r\n");
    hash.update(segments.next().unwrap());
    for segment in segments {
        hash.update(b"\n");
        hash.update(segment);
    }
}

impl LevelSource {
    pub fn stock(key: u32) -> Result<Self> {
        stock_script(key)?;
        Ok(Self {
            key,
            community: None,
        })
    }

    pub fn community(key: u32, bytes: &[u8], assets: LevelAssets) -> Result<Self> {
        Self::community_with_resources(key, bytes, assets, std::iter::empty())
    }

    pub(crate) fn community_with_resources(
        key: u32,
        bytes: &[u8],
        assets: LevelAssets,
        resources: impl Iterator<Item = u32>,
    ) -> Result<Self> {
        ensure!(
            bytes.len() <= community::MAX_BYTES,
            "level script is too large"
        );
        let other_resources = resources
            .filter(|id| *id >= FIRST_LEVEL_RESOURCE && !assets.contains_key(id))
            .collect();
        let source = Self {
            key,
            community: Some(Arc::new(CommunityLevel {
                bytecode: bytes.to_vec(),
                assets,
                other_resources,
            })),
        };
        source.validate()?;
        Ok(source)
    }

    pub fn map_key(&self) -> u32 {
        self.key
    }

    pub fn is_stock(&self) -> bool {
        self.community.is_none()
    }

    pub fn content_hash(&self) -> Result<[u8; 32]> {
        let mut hash = Blake2s256::new();
        hash.update(self.key.to_le_bytes());
        if let Some(level) = self.community.as_deref() {
            hash.update(postcard::to_allocvec(level)?);
        } else {
            hash_text(&mut hash, stock_script(self.key)?);
        }
        hash_text(&mut hash, STOCK_METADATA);
        Ok(hash.finalize().into())
    }

    pub fn validate(&self) -> Result<()> {
        if let Some(level) = self.community.as_deref() {
            ensure!(
                self.key != 0 && !STOCK_LEVELS.contains(&self.key),
                "invalid external level key"
            );
            ensure!(
                level.assets.len() + level.other_resources.len() <= 65536,
                "too many resources"
            );
            for asset in level.assets.values() {
                if !(1..=32768).contains(&asset.width)
                    || !(1..=32768).contains(&asset.height)
                    || asset.frames.len() > 65536
                    || asset.frames.iter().any(|frame| frame.duration_ms == 0)
                {
                    bail!("invalid level asset");
                }
            }
            community::translate(&level.bytecode)?;
        } else {
            stock_script(self.key)?;
        }
        Ok(())
    }

    pub(super) fn script(&self) -> Result<Cow<'static, str>> {
        match self.community.as_deref() {
            Some(level) => community::translate(&level.bytecode).map(Cow::Owned),
            None => Ok(Cow::Borrowed(stock_script(self.key)?)),
        }
    }

    pub(crate) fn has_resource(&self, id: u32) -> bool {
        if id < FIRST_LEVEL_RESOURCE {
            return STOCK_RESOURCES.iter().any(|range| range.contains(&id));
        }
        self.community.as_ref().is_some_and(|level| {
            level.assets.contains_key(&id) || level.other_resources.contains(&id)
        })
    }

    pub fn asset(&self, id: u32) -> Option<&LevelAsset> {
        if id < FIRST_LEVEL_RESOURCE {
            stock_assets().get(&id)
        } else {
            self.community.as_deref()?.assets.get(&id)
        }
    }

    pub fn assets(&self) -> &LevelAssets {
        match self.community.as_deref() {
            Some(level) => &level.assets,
            None => stock_assets(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_text_digest_is_independent_of_checkout_line_endings() {
        let mut unix = Blake2s256::new();
        let mut windows = Blake2s256::new();
        for text in SCRIPTS.into_iter().chain([STOCK_METADATA]) {
            let lf = text.replace("\r\n", "\n");
            unix.update(&lf);
            hash_text(&mut windows, &lf.replace('\n', "\r\n"));
        }
        assert_eq!(unix.finalize(), windows.finalize());
    }
}
