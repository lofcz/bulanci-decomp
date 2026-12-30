mod hud;
mod jpeg;
mod playfield;
mod sprite;
#[cfg(test)]
mod tests;

use crate::gfx::Texture;
use anyhow::{Context, Result};
use bulanci_core::eap::Archive;
use bulanci_core::levels::{LevelAssets, LevelSource};
use sprite::{Palette, Sprite};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::Path;

pub use hud::Hud;
pub use playfield::{draw, draw_loading};
pub use sprite::player_color;

pub(crate) fn decode_jpeg(bytes: &[u8]) -> Result<Texture> {
    let rgb = jpeg::decode(bytes)?;
    let rgba = image::DynamicImage::ImageRgb8(rgb).into_rgba8();
    Texture::from_rgba(rgba.width(), rgba.height(), rgba.into_raw())
}

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
struct ImageKey {
    id: u32,
    frame: usize,
    color: Option<u8>,
    mask: Option<u32>,
}

pub struct RetailAssets {
    archive: Archive,
    palette: Palette,
    sprites: HashMap<u32, OnceCell<Option<Sprite>>>,
    textures: RefCell<HashMap<ImageKey, Texture>>,
    timer_font: OnceCell<Option<Texture>>,
}

impl RetailAssets {
    pub fn load(path: &Path) -> Result<Self> {
        let path = if path.is_dir() {
            let direct = path.join("bulanci.exe");
            if direct.is_file() {
                direct
            } else {
                path.join("orig/bulanci.exe")
            }
        } else {
            path.to_owned()
        };
        let image = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        Self::from_bytes(&image).with_context(|| format!("loading {}", path.display()))
    }

    pub fn from_bytes(image: &[u8]) -> Result<Self> {
        let (archive, executable) = Archive::parse(image)?;
        let palette = sprite::player_palette(executable)?;
        let sprites = archive.ids().map(|id| (id, OnceCell::new())).collect();
        Ok(Self {
            archive,
            palette,
            sprites,
            textures: RefCell::new(HashMap::new()),
            timer_font: OnceCell::new(),
        })
    }

    pub fn resource(&self, id: u32) -> Option<&[u8]> {
        self.archive.get(id).map(|(_, raw)| raw)
    }

    pub fn class(&self, id: u32) -> Option<u32> {
        self.archive.class(id)
    }

    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.archive.ids()
    }

    pub fn level_assets(&self) -> Result<LevelAssets> {
        self.archive.level_assets()
    }

    pub fn level_source(&self) -> Result<LevelSource> {
        self.archive.level_source()
    }

    fn sprite(&self, id: u32) -> Option<&Sprite> {
        self.sprites
            .get(&id)?
            .get_or_init(|| {
                let (class, raw) = self.archive.get(id)?;
                match Sprite::decode(class, raw, &self.palette) {
                    Ok(sprite) => Some(sprite),
                    Err(error) => {
                        eprintln!("Cannot decode resource {id:#x}: {error:#}");
                        None
                    }
                }
            })
            .as_ref()
    }

    pub fn frame_at(&self, id: u32, elapsed_ms: u32) -> usize {
        self.animation_frame(id, elapsed_ms, true)
    }

    pub fn frame_once(&self, id: u32, elapsed_ms: u32) -> usize {
        self.animation_frame(id, elapsed_ms, false)
    }

    fn animation_frame(&self, id: u32, elapsed_ms: u32, repeating: bool) -> usize {
        let Some(track) = self.sprite(id) else {
            return 0;
        };
        if track.duration == 0 {
            return 0;
        }
        if !repeating && elapsed_ms >= track.duration {
            return track.frames.len() - 1;
        }
        let elapsed = (elapsed_ms % track.duration) as u64;
        (((elapsed + 1) * track.frames.len() as u64 - 1) / track.duration as u64) as usize
    }

    pub fn texture(&self, id: u32, frame: usize) -> Option<Texture> {
        self.variant(id, frame, None, None)
    }

    pub fn tinted(&self, id: u32, frame: usize, color: u8) -> Option<Texture> {
        self.variant(id, frame, Some(color), None)
    }

    fn variant(
        &self,
        id: u32,
        frame: usize,
        color: Option<u8>,
        mask: Option<u32>,
    ) -> Option<Texture> {
        let sprite = self.sprite(id)?;
        let frame = frame % sprite.frames.len();
        let key = ImageKey {
            id,
            frame,
            color,
            mask,
        };
        if let Some(texture) = self.textures.borrow().get(&key) {
            return Some(texture.clone());
        }
        let plane = mask
            .and_then(|key| self.sprite(key))
            .map(|sprite| sprite.frames[0].pixels.as_slice());
        let rgba = sprite.rgba(frame, color, plane).ok()?;
        let texture = Texture::from_rgba(sprite.width as u32, sprite.height as u32, rgba).ok()?;
        self.textures.borrow_mut().insert(key, texture.clone());
        Some(texture)
    }
}
