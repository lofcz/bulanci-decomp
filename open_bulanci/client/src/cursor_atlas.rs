use std::collections::HashSet;

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use serde_json::Value;

use crate::asset::handle::AssetHandle;
use crate::asset::types::{BitmapSprite, BitmapSpritePng, CursorComposition};
use crate::asset::AssetServer;
#[cfg(test)]
use crate::atlas::parse_atlas_bytes;
use crate::atlas::{Atlas, AtlasFrame};

struct CursorSource {
    composition: AssetHandle<CursorComposition>,
    idle_tracks: Vec<(AssetHandle<BitmapSprite>, AssetHandle<BitmapSpritePng>)>,
}

pub struct CursorAtlasSet {
    atlases: Vec<Atlas>,
    #[allow(dead_code)]
    meta: Value,
    source: Option<CursorSource>,
}

impl CursorAtlasSet {
    pub fn load(
        assets: &AssetServer,
        composition_handle: AssetHandle<CursorComposition>,
        idle_tracks: &[(AssetHandle<BitmapSprite>, AssetHandle<BitmapSpritePng>)],
    ) -> Result<Self> {
        let comp_bytes = assets.bytes(composition_handle);
        let composition: CursorJson = if comp_bytes.first() == Some(&b'{') {
            serde_json::from_slice(&comp_bytes).context("decoding cursor composition JSON")?
        } else {
            rmp_serde::from_slice(&comp_bytes).context("decoding cursor composition MsgPack")?
        };
        if composition.schema_version != 1 {
            return Err(anyhow!(
                "cursor composition: unsupported schemaVersion {}",
                composition.schema_version
            ));
        }
        if composition.idle_tracks.is_empty() {
            return Err(anyhow!("cursor composition: idleTracks is empty"));
        }
        if composition.idle_tracks.len() != idle_tracks.len() {
            return Err(anyhow!(
                "cursor composition lists {} tracks but the caller provided {} handle pairs",
                composition.idle_tracks.len(),
                idle_tracks.len(),
            ));
        }

        let mut atlases = Vec::with_capacity(idle_tracks.len());
        for (idx, &(json_h, png_h)) in idle_tracks.iter().enumerate() {
            let atlas = Atlas::load(assets, json_h, png_h)
                .with_context(|| format!("loading cursor idle track #{idx}"))?;
            atlases.push(atlas);
        }

        Ok(Self {
            atlases,
            meta: composition.meta,
            source: Some(CursorSource {
                composition: composition_handle,
                idle_tracks: idle_tracks.to_vec(),
            }),
        })
    }

    pub fn touched_by(&self, dirty: &HashSet<u64>) -> bool {
        let Some(src) = &self.source else {
            return false;
        };
        if dirty.contains(&src.composition.raw()) {
            return true;
        }
        src.idle_tracks
            .iter()
            .any(|(j, p)| dirty.contains(&j.raw()) || dirty.contains(&p.raw()))
    }

    pub fn reload(&mut self, assets: &AssetServer) -> Result<()> {
        let Some(src) = &self.source else {
            return Ok(());
        };
        let composition = src.composition;
        let idle_tracks = src.idle_tracks.clone();
        *self = CursorAtlasSet::load(assets, composition, &idle_tracks)?;
        Ok(())
    }

    pub fn atlases(&self) -> &[Atlas] {
        &self.atlases
    }

    #[allow(dead_code)]
    pub fn meta(&self) -> &Value {
        &self.meta
    }

    #[allow(dead_code)]
    pub fn into_atlases(self) -> Vec<Atlas> {
        self.atlases
    }
}

#[inline]
pub fn frame_motion(frame: &AtlasFrame) -> (i8, i8) {
    if let Some(motion_val) = frame.meta.get("motion") {
        if let Some(arr) = motion_val.as_array() {
            if arr.len() == 2 {
                let dx = arr[0].as_i64().unwrap_or(0) as i8;
                let dy = arr[1].as_i64().unwrap_or(0) as i8;
                return (dx, dy);
            }
        }
    }
    (0, 0)
}

#[derive(Deserialize)]
struct CursorJson {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    #[serde(rename = "idleTracks")]
    idle_tracks: Vec<IdleTrackEntry>,
    #[serde(default)]
    meta: Value,
}

#[derive(Deserialize, Default)]
struct IdleTrackEntry {
    #[cfg(test)]
    #[serde(default)]
    atlas: String,
}

#[cfg(test)]
pub(crate) fn parse_cursor_set_for_tests(
    composition_raw: &[u8],
    atlas_blobs: &[(&str, &[u8])],
) -> Result<CursorAtlasSet> {
    let composition: CursorJson = if composition_raw.first() == Some(&b'{') {
        serde_json::from_slice(composition_raw).context("parsing cursor composition (json)")?
    } else {
        rmp_serde::from_slice(composition_raw).context("decoding cursor composition (msgpack)")?
    };
    if composition.schema_version != 1 {
        return Err(anyhow!("cursor composition: unsupported schemaVersion"));
    }

    let mut atlases = Vec::with_capacity(composition.idle_tracks.len());
    for entry in &composition.idle_tracks {
        let bytes = atlas_blobs
            .iter()
            .find(|(n, _)| *n == entry.atlas)
            .map(|(_, b)| *b)
            .ok_or_else(|| anyhow!("test stub missing atlas blob '{}'", entry.atlas))?;
        atlases.push(parse_atlas_bytes(&entry.atlas, bytes)?);
    }

    Ok(CursorAtlasSet {
        atlases,
        meta: composition.meta,
        source: None,
    })
}

#[cfg(test)]
mod tests {

    use super::*;

    fn shipped_cursor_set() -> CursorAtlasSet {
        let composition = std::fs::read("../assets/cursor/cursor.json")
            .expect("run open_bulanci/asset_pipeline/build_assets.py first (missing cursor.json)");
        let composition_parsed: CursorJson =
            serde_json::from_slice(&composition).expect("cursor.json schema regression");

        let blobs: Vec<(String, Vec<u8>)> = composition_parsed
            .idle_tracks
            .iter()
            .map(|t| {
                let path = format!("../assets/atlases/{}/atlas.json", t.atlas);
                let bytes =
                    std::fs::read(&path).unwrap_or_else(|_| panic!("missing atlas json: {path}"));
                (t.atlas.clone(), bytes)
            })
            .collect();
        let blob_refs: Vec<(&str, &[u8])> = blobs
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_slice()))
            .collect();
        parse_cursor_set_for_tests(&composition, &blob_refs)
            .expect("composition fails its own invariants")
    }

    #[test]
    fn shipped_composition_has_three_closed_idle_tracks() {
        let set = shipped_cursor_set();
        assert_eq!(
            set.atlases().len(),
            3,
            "expected exactly 3 idle-twitch tracks"
        );

        let names: Vec<&str> = set.atlases().iter().map(|a| a.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["cursor_idle_a", "cursor_idle_b", "cursor_idle_c"]
        );

        let expected_engine_ids = [65803_i64, 65802, 65801];
        for (atlas, expected_id) in set.atlases().iter().zip(expected_engine_ids.iter()) {
            let engine_id = atlas
                .meta
                .get("engineSpriteId")
                .and_then(|v| v.as_i64())
                .unwrap_or_else(|| panic!("{}: missing meta.engineSpriteId", atlas.name));
            assert_eq!(
                engine_id, *expected_id,
                "{}: engineSpriteId mismatch",
                atlas.name
            );

            for f in &atlas.frames {
                assert_eq!(
                    f.rect.w, 14,
                    "{}: frame rect width regressed ({}×{})",
                    atlas.name, f.rect.w, f.rect.h
                );
                assert_eq!(
                    f.rect.h, 13,
                    "{}: frame rect height regressed ({}×{})",
                    atlas.name, f.rect.w, f.rect.h
                );
                assert_eq!(
                    f.origin,
                    (7, 6),
                    "{}: frame origin should center the 14×13 dot (got {:?})",
                    atlas.name,
                    f.origin
                );
            }

            let (sx, sy) = atlas
                .frames
                .iter()
                .map(|f| frame_motion(f))
                .fold((0_i32, 0_i32), |(ax, ay), (dx, dy)| {
                    (ax + dx as i32, ay + dy as i32)
                });
            assert_eq!(
                (sx, sy),
                (0, 0),
                "{}: motion deltas don't close to origin",
                atlas.name
            );
        }

        let lens: Vec<usize> = set.atlases().iter().map(|a| a.frames.len()).collect();
        assert_eq!(
            lens,
            vec![9, 22, 24],
            "track lengths regressed (hand-verified against engine sprites 65803/65802/65801)"
        );
    }
}
