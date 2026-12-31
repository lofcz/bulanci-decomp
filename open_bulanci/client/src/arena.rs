mod cursor;
mod hud;
mod jpeg;
mod playfield;
mod sprite;
#[cfg(test)]
mod tests;

use crate::gfx::Texture;
use anyhow::{Context, Result};
use bulanci_core::eap::Archive;
use bulanci_core::levels::{LevelAssets, LevelSource, FIRST_LEVEL_RESOURCE};
use sprite::{Palette, Sprite};
use std::cell::{OnceCell, RefCell};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::path::Path;
use std::sync::Arc;

pub use cursor::Cursor;
pub use hud::Hud;
pub use playfield::{draw, draw_loading, draw_with_offsets};
pub(crate) use playfield::{draw_with_frames, Loading, PlayerFrame, PlayerFrames, PORTAL};
pub use sprite::player_color;

pub(crate) fn decode_jpeg(bytes: &[u8]) -> Result<Texture> {
    let rgb = jpeg::decode(bytes)?;
    let rgba = image::DynamicImage::ImageRgb8(rgb).into_rgba8();
    Texture::from_rgba(rgba.width(), rgba.height(), rgba.into_raw())
}

pub(crate) fn decode_bmp(bytes: &[u8]) -> Result<Texture> {
    let image = sprite::decode_bmp(bytes)?;
    let rgba = image.rgba(0, SpriteOptions::default(), None)?;
    Texture::from_rgba(image.width as u32, image.height as u32, rgba)
}

#[derive(Clone, Copy, Default, Hash, Eq, PartialEq, Ord, PartialOrd)]
enum Opacity {
    #[default]
    Source,
    Opaque,
    Blended,
}

impl From<Option<u8>> for Opacity {
    fn from(value: Option<u8>) -> Self {
        match value {
            None => Self::Source,
            Some(u8::MAX) => Self::Opaque,
            Some(_) => Self::Blended,
        }
    }
}

#[derive(Clone, Copy, Default, Hash, Eq, PartialEq, Ord, PartialOrd)]
struct SpriteOptions {
    color: Option<u8>,
    mask: Option<u32>,
    opacity: Opacity,
}

#[derive(Clone, Copy, Hash, Eq, PartialEq, Ord, PartialOrd)]
struct ImageKey {
    id: u32,
    frame: usize,
    options: SpriteOptions,
}

struct CachedTexture {
    texture: Texture,
    last_used: u64,
}

struct TextureCache {
    entries: HashMap<ImageKey, CachedTexture>,
    eviction: BinaryHeap<Reverse<(u64, ImageKey)>>,
    byte_limit: usize,
    bytes: usize,
    clock: u64,
}

impl TextureCache {
    fn new(byte_limit: usize) -> Self {
        Self {
            entries: HashMap::new(),
            eviction: BinaryHeap::new(),
            byte_limit,
            bytes: 0,
            clock: 0,
        }
    }

    fn get_or_load(
        &mut self,
        key: ImageKey,
        load: impl FnOnce() -> Option<Texture>,
    ) -> Option<Texture> {
        self.clock += 1;
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.last_used = self.clock;
            return Some(entry.texture.clone());
        }
        let texture = load()?;
        let size = texture.0.rgba.len();
        if size > self.byte_limit {
            return Some(texture);
        }
        while self.bytes + size > self.byte_limit || self.entries.len() >= 4096 {
            let Reverse((seen, key)) = self.eviction.pop()?;
            let last_used = self.entries.get(&key)?.last_used;
            if seen != last_used {
                self.eviction.push(Reverse((last_used, key)));
                continue;
            }
            let removed = self.entries.remove(&key)?;
            self.bytes -= removed.texture.0.rgba.len();
        }
        self.eviction.push(Reverse((self.clock, key)));
        self.entries.insert(
            key,
            CachedTexture {
                texture: texture.clone(),
                last_used: self.clock,
            },
        );
        self.bytes += size;
        Some(texture)
    }
}

pub struct RetailAssets {
    archive: Archive,
    palette: Palette,
    sprites: HashMap<u32, OnceCell<Option<Sprite>>>,
    textures: RefCell<TextureCache>,
    timer_font: OnceCell<Option<Texture>>,
}

impl RetailAssets {
    pub(crate) fn level_owner<'a>(&'a self, level: Option<&'a Self>, id: u32) -> &'a Self {
        if id >= FIRST_LEVEL_RESOURCE {
            level.unwrap_or(self)
        } else {
            self
        }
    }

    pub(crate) fn game_file(path: &Path) -> std::path::PathBuf {
        if !path.is_dir() {
            return path.to_owned();
        }
        [
            "bulanci.dat",
            "bulanci.exe",
            "data/bulanci.dat",
            "data/bulanci.exe",
            "orig/bulanci.exe",
        ]
        .into_iter()
        .map(|name| path.join(name))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| path.join("bulanci.dat"))
    }

    pub fn load(path: &Path) -> Result<Self> {
        let path = Self::game_file(path);
        let image = bulanci_core::eap::read_pack(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        Self::from_shared(&image).with_context(|| format!("loading {}", path.display()))
    }

    pub fn from_bytes(image: &[u8]) -> Result<Self> {
        let (archive, executable) = Archive::parse(image)?;
        Self::from_archive(archive, executable)
    }

    pub(crate) fn from_shared(image: &Arc<Vec<u8>>) -> Result<Self> {
        let (archive, executable) = Archive::parse_shared(image)?;
        Self::from_archive(archive, executable)
    }

    fn from_archive(archive: Archive, executable: &[u8]) -> Result<Self> {
        let palette = sprite::player_palette(&archive, executable)?;
        let sprites = archive.ids().map(|id| (id, OnceCell::new())).collect();
        Ok(Self {
            archive,
            palette,
            sprites,
            textures: RefCell::new(TextureCache::new(64 * 1024 * 1024)),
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

    pub(crate) fn last_frame_ms(&self, id: u32) -> Option<u64> {
        let track = self.sprite(id)?;
        let frames = track.frames.len() as u64;
        Some((frames.checked_sub(1)? * u64::from(track.duration)) / frames)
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
        self.variant(None, id, frame, SpriteOptions::default())
    }

    pub fn view_texture(
        &self,
        level: Option<&Self>,
        view: &bulanci_core::levels::LevelView,
    ) -> Option<Texture> {
        self.variant(
            level,
            view.resource()?,
            view.frame,
            playfield::view_options(view),
        )
    }

    pub fn tinted(&self, id: u32, frame: usize, color: u8) -> Option<Texture> {
        self.variant(
            None,
            id,
            frame,
            SpriteOptions {
                color: Some(color),
                ..Default::default()
            },
        )
    }

    fn variant(
        &self,
        level: Option<&Self>,
        id: u32,
        frame: usize,
        mut options: SpriteOptions,
    ) -> Option<Texture> {
        let owner = self.level_owner(level, id);
        let sprite = owner.sprite(id)?;
        let frame = frame % sprite.frames.len();
        options.color = options.color.map(|color| color.min(8));
        options.opacity = sprite.texture_opacity(frame, options);
        let key = ImageKey { id, frame, options };
        let cache = match options.mask {
            Some(mask) if mask >= FIRST_LEVEL_RESOURCE => self.level_owner(level, mask),
            _ => owner,
        };
        cache.textures.borrow_mut().get_or_load(key, || {
            let plane = match options.mask {
                Some(mask) => {
                    let source = self.level_owner(level, mask).sprite(mask)?;
                    Some(source.frames[0].pixels.as_slice())
                }
                None => None,
            };
            let rgba = sprite.rgba(frame, options, plane).ok()?;
            Texture::from_rgba(sprite.width as u32, sprite.height as u32, rgba).ok()
        })
    }
}
