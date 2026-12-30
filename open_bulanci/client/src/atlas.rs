use std::collections::HashSet;

use crate::gfx::Texture;
use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use serde_json::Value;

use crate::asset::handle::AssetHandle;
use crate::asset::types::{BitmapSprite, BitmapSpritePng};
use crate::asset::AssetServer;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct AtlasRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[allow(dead_code)]
pub struct AtlasFrame {
    pub rect: AtlasRect,
    pub polygon: Option<Vec<(f32, f32)>>,
    pub origin: (i32, i32),
    pub meta: Value,
}

pub struct Atlas {
    #[allow(dead_code)]
    pub name: String,
    pub frames: Vec<AtlasFrame>,
    pub texture: Option<Texture>,
    #[allow(dead_code)]
    pub meta: Value,
    source: Option<(AssetHandle<BitmapSprite>, AssetHandle<BitmapSpritePng>)>,
}

impl Atlas {
    pub fn load(
        assets: &AssetServer,
        json: AssetHandle<BitmapSprite>,
        png: AssetHandle<BitmapSpritePng>,
    ) -> Result<Self> {
        let json_bytes = assets.bytes(json);
        let png_bytes = assets.bytes(png);

        let parsed: AtlasJson = if json_bytes.first() == Some(&b'{') {
            serde_json::from_slice(&json_bytes).context("parsing atlas json blob")?
        } else {
            rmp_serde::from_slice(&json_bytes).context("decoding atlas msgpack blob")?
        };

        let mut atlas = resolve(&parsed.name.clone(), parsed)?;
        if let Value::Object(ref mut map) = atlas.meta {
            map.remove("__image");
        }

        let texture = Texture::decode(&png_bytes).context("decoding sprite atlas")?;
        atlas.texture = Some(texture);
        atlas.source = Some((json, png));

        Ok(atlas)
    }

    #[inline]
    pub fn texture(&self) -> &Texture {
        self.texture
            .as_ref()
            .expect("sprite texture missing; only headless parses leave this None")
    }

    #[inline]
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn touched_by(&self, dirty: &HashSet<u64>) -> bool {
        match self.source {
            Some((json, png)) => dirty.contains(&json.raw()) || dirty.contains(&png.raw()),
            None => false,
        }
    }

    pub fn reload(&mut self, assets: &AssetServer) -> Result<()> {
        let Some((json, png)) = self.source else {
            return Ok(());
        };
        *self = Atlas::load(assets, json, png)?;
        Ok(())
    }
}

fn resolve(name: &str, raw: AtlasJson) -> Result<Atlas> {
    if raw.schema_version != 1 {
        return Err(anyhow!(
            "atlas {name}: unsupported schemaVersion {} (expected 1)",
            raw.schema_version
        ));
    }
    if !raw.name.is_empty() && raw.name != name {
        return Err(anyhow!(
            "atlas {name}: name field is '{}', folder name disagrees",
            raw.name
        ));
    }
    if raw.frames.is_empty() {
        return Err(anyhow!("atlas {name}: must declare at least one frame"));
    }

    let default_origin = raw.origin.map(|o| (o.x, o.y)).unwrap_or((0, 0));
    let default_dims = raw.frame;

    let mut frames = Vec::with_capacity(raw.frames.len());
    for (i, f) in raw.frames.into_iter().enumerate() {
        let rect = match f.rect {
            Some(r) => AtlasRect {
                x: r.x,
                y: r.y,
                w: r.w,
                h: r.h,
            },
            None => {
                let d = default_dims.ok_or_else(|| {
                    anyhow!(
                        "atlas {name}: frame {i} omits rect but atlas declares no default frame size"
                    )
                })?;
                AtlasRect {
                    x: (i as u32) * d.width,
                    y: 0,
                    w: d.width,
                    h: d.height,
                }
            }
        };
        if rect.w == 0 || rect.h == 0 {
            return Err(anyhow!(
                "atlas {name}: frame {i} has degenerate rect {}×{}",
                rect.w,
                rect.h
            ));
        }
        let polygon = f
            .polygon
            .map(|p| p.into_iter().map(|[x, y]| (x, y)).collect());
        let origin = match f.origin {
            Some(o) => (o.x, o.y),
            None => default_origin,
        };

        frames.push(AtlasFrame {
            rect,
            polygon,
            origin,
            meta: f.meta,
        });
    }

    let mut meta = raw.meta;
    match &mut meta {
        Value::Object(map) => {
            map.insert("__image".to_owned(), Value::String(raw.image));
        }
        _ => {
            meta = serde_json::json!({ "__image": raw.image });
        }
    }

    Ok(Atlas {
        name: raw.name,
        frames,
        texture: None,
        meta,
        source: None,
    })
}

#[derive(Deserialize)]
struct AtlasJson {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    image: String,
    #[serde(default)]
    frame: Option<FrameDims>,
    #[serde(default)]
    origin: Option<OriginJson>,
    frames: Vec<FrameJson>,
    #[serde(default)]
    meta: Value,
}

#[derive(Clone, Copy, Deserialize)]
struct FrameDims {
    width: u32,
    height: u32,
}

#[derive(Deserialize)]
struct OriginJson {
    x: i32,
    y: i32,
}

#[derive(Deserialize)]
struct FrameJson {
    #[serde(default)]
    rect: Option<RectJson>,
    #[serde(default)]
    polygon: Option<Vec<[f32; 2]>>,
    #[serde(default)]
    origin: Option<OriginJson>,
    #[serde(default)]
    meta: Value,
}

#[derive(Deserialize)]
struct RectJson {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

#[allow(dead_code)]
pub fn parse_atlas_bytes(name: &str, raw: &[u8]) -> Result<Atlas> {
    let parsed: AtlasJson = if raw.first() == Some(&b'{') {
        serde_json::from_slice(raw).with_context(|| format!("parsing atlas {name} (json)"))?
    } else {
        rmp_serde::from_slice(raw).with_context(|| format!("parsing atlas {name} (msgpack)"))?
    };
    let mut atlas = resolve(name, parsed)?;
    if let Value::Object(ref mut map) = atlas.meta {
        map.remove("__image");
    }
    Ok(atlas)
}
