use super::{community, LevelAsset, LevelAssets, LevelFrame};
use anyhow::{bail, ensure, Context, Result};
use blake2::{Blake2s256, Digest};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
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

#[derive(Debug, Serialize, Deserialize)]
#[serde(from = "CommunityWire", into = "CommunityWire")]
struct CommunityLevel {
    bytecode: Vec<u8>,
    assets: LevelAssets,
    other_resources: BTreeSet<u32>,
    translation: OnceLock<String>,
    /// Extended Bulánci: JSON of the map editor's extension (see
    /// [`crate::eap::extension`]), shared with every peer as part of the level.
    extension: Option<String>,
}

/// How a community level travels and enters its content hash. A level without
/// the map editor's extension keeps exactly the bytes of the original format.
/// Extended Bulánci appends the extension to the bytecode as
/// `JSON, u32 length, "OBX1"`: a level script never ends like that, because its
/// last word is an export address below the 1 MiB script limit.
#[derive(Serialize, Deserialize)]
struct CommunityWire {
    bytecode: Vec<u8>,
    assets: LevelAssets,
    #[serde(default)]
    other_resources: BTreeSet<u32>,
}

const EXTENSION_FOOTER: &[u8; 4] = b"OBX1";

impl From<CommunityWire> for CommunityLevel {
    fn from(wire: CommunityWire) -> Self {
        let mut bytecode = wire.bytecode;
        let mut extension = None;
        if let Some(end) = bytecode.len().checked_sub(8) {
            if &bytecode[end + 4..] == EXTENSION_FOOTER {
                let length =
                    u32::from_le_bytes(bytecode[end..end + 4].try_into().unwrap()) as usize;
                if let Some(start) = end.checked_sub(length) {
                    if let Ok(json) = std::str::from_utf8(&bytecode[start..end]) {
                        extension = Some(json.to_owned());
                        bytecode.truncate(start);
                    }
                }
            }
        }
        Self {
            bytecode,
            assets: wire.assets,
            other_resources: wire.other_resources,
            translation: OnceLock::new(),
            extension,
        }
    }
}

impl From<CommunityLevel> for CommunityWire {
    fn from(level: CommunityLevel) -> Self {
        let mut bytecode = level.bytecode;
        if let Some(json) = &level.extension {
            bytecode.extend(json.as_bytes());
            bytecode.extend((json.len() as u32).to_le_bytes());
            bytecode.extend(EXTENSION_FOOTER);
        }
        Self {
            bytecode,
            assets: level.assets,
            other_resources: level.other_resources,
        }
    }
}

impl Clone for CommunityLevel {
    fn clone(&self) -> Self {
        Self {
            bytecode: self.bytecode.clone(),
            assets: self.assets.clone(),
            other_resources: self.other_resources.clone(),
            translation: OnceLock::new(),
            extension: self.extension.clone(),
        }
    }
}

impl PartialEq for CommunityLevel {
    fn eq(&self, other: &Self) -> bool {
        self.bytecode == other.bytecode
            && self.assets == other.assets
            && self.other_resources == other.other_resources
            && self.extension == other.extension
    }
}

impl Eq for CommunityLevel {}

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
        Self::community_with_extension(key, bytes, assets, resources, None)
    }

    /// Extended Bulánci: a community level with the map editor's extension.
    pub(crate) fn community_with_extension(
        key: u32,
        bytes: &[u8],
        assets: LevelAssets,
        resources: impl Iterator<Item = u32>,
        extension: Option<String>,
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
                translation: OnceLock::new(),
                extension,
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
        self.script().map(|_| ())
    }

    pub(super) fn script(&self) -> Result<&str> {
        if let Some(level) = self.community.as_deref() {
            ensure!(
                self.key != 0 && !STOCK_LEVELS.contains(&self.key),
                "invalid external level key"
            );
            if let Some(script) = level.translation.get() {
                return Ok(script);
            }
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
            let mut script = community::translate(&level.bytecode)?;
            if let Some(extension) = level.extension.as_deref() {
                script.extend(crate::eap::extension::script(extension));
            }
            Ok(level.translation.get_or_init(|| script))
        } else {
            stock_script(self.key)
        }
    }

    /// Extended Bulánci: world size and spawn points of a large map from the
    /// map editor (see [`crate::eap::extension`]).
    pub fn extension_world(&self) -> Option<crate::eap::extension::World> {
        let level = self.community.as_deref()?;
        crate::eap::extension::world(level.extension.as_deref()?)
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
    fn shared_translation_keeps_community_snapshot_bytes_and_identity() -> Result<()> {
        let key = FIRST_LEVEL_RESOURCE + 6;
        let mut bytecode = Vec::new();
        for field in [7u32, 11, 3] {
            bytecode.extend(field.to_le_bytes());
        }
        bytecode.extend([0, 17, 0, 7, 0, 0, 0]);
        bytecode.extend([0; 11 * 4]);
        let assets = LevelAssets::from([(
            FIRST_LEVEL_RESOURCE,
            LevelAsset {
                width: 15,
                height: 12,
                ..Default::default()
            },
        )]);
        let resources = BTreeSet::from([FIRST_LEVEL_RESOURCE + 1]);
        let identity = (&bytecode, &assets, &resources);
        let wire = postcard::to_allocvec(&(key, Some(identity)))?;
        let mut expected = Blake2s256::new();
        expected.update(key.to_le_bytes());
        expected.update(postcard::to_allocvec(&identity)?);
        hash_text(&mut expected, STOCK_METADATA);
        let hash: [u8; 32] = expected.finalize().into();
        let source =
            LevelSource::community_with_resources(key, &bytecode, assets, resources.into_iter())?;
        let restored: LevelSource = postcard::from_bytes(&wire)?;
        assert!(restored
            .community
            .as_ref()
            .unwrap()
            .translation
            .get()
            .is_none());
        assert_eq!(source, restored);
        assert_eq!(source.content_hash()?, hash);
        assert_eq!(restored.content_hash()?, hash);
        let prediction = restored.clone();
        restored.validate()?;
        assert!(std::ptr::eq(restored.script()?, prediction.script()?));
        assert_eq!(prediction.script()?, source.script()?);
        assert_eq!(prediction, source);
        assert_eq!(postcard::to_allocvec(&prediction)?, wire);
        assert_eq!(prediction.content_hash()?, hash);
        Ok(())
    }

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
