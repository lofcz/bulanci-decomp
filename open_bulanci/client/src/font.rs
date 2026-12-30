use crate::gfx::{Canvas, Color, Rect, Texture};
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashMap;

pub(crate) type GlyphPalette = [u32; 4];
pub(crate) const CONTROL_COLORS: GlyphPalette = [0, 0xcecece, 0xadadad, 0x949494];
const MIDTONE: u8 = relative_brightness(CONTROL_COLORS[2]);
const SHADE: u8 = relative_brightness(CONTROL_COLORS[3]);

const fn relative_brightness(gray: u32) -> u8 {
    let ink = CONTROL_COLORS[1] & 255;
    ((gray & 255) * 255).div_ceil(ink) as u8
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct GlyphMetric {
    #[serde(rename = "offsetX")]
    pub offset_x: u16,
    pub width: u8,
    #[serde(rename = "offsetY")]
    pub offset_y: u8,
    pub height: u8,
}

#[derive(Debug, Deserialize)]
struct RawFontJson {
    #[serde(rename = "defaultWidth")]
    default_width: u32,
    #[serde(rename = "lineHeight")]
    line_height: u32,
    characters: Vec<RawCharEntry>,
}

#[derive(Debug, Deserialize)]
struct RawCharEntry {
    index: usize,
    #[serde(rename = "offsetX")]
    offset_x: u16,
    width: u8,
    #[serde(rename = "offsetY")]
    offset_y: u8,
    height: u8,
}

pub struct BitmapFont {
    pub atlas: Texture,
    monochrome: bool,
    palettes: RefCell<HashMap<GlyphPalette, Texture>>,
    pub line_height: u32,
    pub default_width: u32,
    pub glyphs: [GlyphMetric; 256],
    pub baseline: f32,
}

impl BitmapFont {
    fn char_advance(&self, b: u8) -> i32 {
        let w = self.glyphs[b as usize].width;
        if w != 0 {
            w as i32
        } else {
            (self.default_width as i32) >> 2
        }
    }

    pub fn advances(&self) -> [i32; 256] {
        let mut t = [0i32; 256];
        for (b, slot) in t.iter_mut().enumerate() {
            *slot = self.char_advance(b as u8);
        }
        t
    }

    pub fn measure(&self, text: &str, char_spacing: i32) -> f32 {
        let mut x: i32 = 0;
        for ch in text.chars() {
            let b = utf32_to_cp1250(ch as u32);
            x += self.char_advance(b) + char_spacing;
        }
        x.max(0) as f32
    }

    pub fn draw_cell_top(
        &self,
        d: &mut Canvas,
        text: &str,
        x: f32,
        y: f32,
        color: Color,
        char_spacing: i32,
    ) {
        self.draw_line(d, &self.atlas, text, (x, y), color, char_spacing);
    }

    fn palette_atlas(&self, palette: GlyphPalette) -> Texture {
        let mut pixels = self.atlas.0.rgba.clone();
        for pixel in pixels.chunks_exact_mut(4) {
            let slot = match pixel[0] {
                0 => continue,
                MIDTONE => 2,
                SHADE => 3,
                _ => 1,
            };
            pixel[..3].copy_from_slice(&palette[slot].to_be_bytes()[1..]);
        }
        Texture::from_rgba(self.atlas.width(), self.atlas.height(), pixels)
            .expect("A palette change preserves the atlas size")
    }

    pub(crate) fn draw_label(
        &self,
        canvas: &mut Canvas,
        text: &str,
        (x, y): (i32, i32),
        palette: GlyphPalette,
        opacity: u8,
        spacing: i32,
    ) {
        let mut palettes = self.palettes.borrow_mut();
        let (atlas, tint) = if self.monochrome || palette == CONTROL_COLORS {
            let [_, r, g, b] = palette[1].to_be_bytes();
            (&self.atlas, Color::new(r, g, b, opacity))
        } else {
            let atlas = palettes
                .entry(palette)
                .or_insert_with(|| self.palette_atlas(palette));
            (&*atlas, Color::new(255, 255, 255, opacity))
        };
        for (row, line) in text.lines().enumerate() {
            let top = y + row as i32 * self.line_height as i32;
            self.draw_line(canvas, atlas, line, (x as f32, top as f32), tint, spacing);
        }
    }

    fn draw_line(
        &self,
        d: &mut Canvas,
        atlas: &Texture,
        text: &str,
        (x, y): (f32, f32),
        color: Color,
        char_spacing: i32,
    ) {
        let mut pen_x = x.round();
        let y = y.round();
        for ch in text.chars() {
            let b = utf32_to_cp1250(ch as u32);
            let m = &self.glyphs[b as usize];
            if m.width != 0 && m.height as u16 > m.offset_y as u16 {
                let src_h = (m.height as u16 - m.offset_y as u16) as f32;
                let src = Rect::new(m.offset_x as f32, m.offset_y as f32, m.width as f32, src_h);
                let dest = Rect::new(pen_x, y + m.offset_y as f32, src.width, src.height);
                d.sprite(atlas, Some(src), dest, color);
            }
            pen_x += (self.char_advance(b) + char_spacing) as f32;
        }
    }
}

fn parse_metrics(json: &str) -> anyhow::Result<(u32, u32, [GlyphMetric; 256])> {
    let raw: RawFontJson = serde_json::from_str(json)?;
    let mut glyphs = [GlyphMetric::default(); 256];
    for ch in raw.characters {
        if ch.index < 256 {
            glyphs[ch.index] = GlyphMetric {
                offset_x: ch.offset_x,
                width: ch.width,
                offset_y: ch.offset_y,
                height: ch.height,
            };
        }
    }
    Ok((raw.default_width, raw.line_height, glyphs))
}

fn estimate_baseline(glyphs: &[GlyphMetric; 256]) -> f32 {
    for code in [b'A', b'M', b'H', b'0', b'I'] {
        let g = &glyphs[code as usize];
        if g.width != 0 && g.height > g.offset_y {
            return g.height as f32;
        }
    }
    0.0
}

fn atlas_png_to_texture(bytes: &[u8]) -> anyhow::Result<Texture> {
    let decoded = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)?.to_rgba8();
    let (w, h) = decoded.dimensions();
    let mut rgba = decoded.into_raw();
    for px in rgba.chunks_exact_mut(4) {
        match px[..3] {
            [0, 0, 0] => px[3] = 0,
            [204, 204, 204] => px[..3].fill(MIDTONE),
            [173, 173, 173] => px[..3].fill(SHADE),
            _ => {}
        }
    }
    Texture::from_rgba(w, h, rgba)
}

pub fn load_bitmap_font_from_bytes(
    png_bytes: &[u8],
    json_bytes: &[u8],
) -> anyhow::Result<BitmapFont> {
    let json_str = std::str::from_utf8(json_bytes)
        .map_err(|e| anyhow::anyhow!("font metrics JSON is not UTF-8: {e}"))?;
    let (default_width, line_height, glyphs) = parse_metrics(json_str)?;
    let baseline = estimate_baseline(&glyphs);
    let atlas = atlas_png_to_texture(png_bytes)?;
    let monochrome = atlas
        .0
        .rgba
        .chunks_exact(4)
        .all(|px| px[3] == 0 || px[..3] == [255; 3]);
    Ok(BitmapFont {
        atlas,
        monochrome,
        palettes: RefCell::default(),
        line_height,
        default_width,
        glyphs,
        baseline,
    })
}

#[allow(dead_code)]
pub trait FontProvider {
    fn measure(&self, text: &str, size_px: u16, char_spacing: i32) -> f32;
    fn line_height(&self, size_px: u16) -> f32;
    fn ascent(&self, size_px: u16) -> f32;
}

pub struct BitmapFontProvider {
    pub small: BitmapFont,
    pub medium: BitmapFont,
    pub large: BitmapFont,
}

impl BitmapFontProvider {
    pub fn from_handles(assets: &crate::asset::AssetServer) -> anyhow::Result<Self> {
        use crate::generated::assets::engine::fonts as fh;
        let load = |png: crate::asset::handle::AssetHandle<crate::asset::types::Font>,
                    json: crate::asset::handle::AssetHandle<crate::asset::types::FontJson>|
         -> anyhow::Result<BitmapFont> {
            let png_bytes = assets.bytes(png);
            let json_bytes = assets.bytes(json);
            load_bitmap_font_from_bytes(&png_bytes, &json_bytes)
        };
        Ok(Self {
            small: load(fh::FONT_SMALL, fh::FONT_SMALL_JSON)?,
            medium: load(fh::FONT_MEDIUM, fh::FONT_MEDIUM_JSON)?,
            large: load(fh::FONT_LARGE, fh::FONT_LARGE_JSON)?,
        })
    }

    pub fn source_hashes() -> [u64; 6] {
        use crate::generated::assets::engine::fonts as fh;
        [
            fh::FONT_SMALL.raw(),
            fh::FONT_SMALL_JSON.raw(),
            fh::FONT_MEDIUM.raw(),
            fh::FONT_MEDIUM_JSON.raw(),
            fh::FONT_LARGE.raw(),
            fh::FONT_LARGE_JSON.raw(),
        ]
    }

    pub fn touched_by(&self, dirty: &std::collections::HashSet<u64>) -> bool {
        Self::source_hashes().iter().any(|h| dirty.contains(h))
    }

    pub fn reload(&mut self, assets: &crate::asset::AssetServer) -> anyhow::Result<()> {
        *self = Self::from_handles(assets)?;
        Ok(())
    }

    pub fn draw_text(
        &self,
        d: &mut Canvas,
        text: &str,
        x: f32,
        y_baseline: f32,
        size_px: u16,
        color: Color,
        char_spacing: i32,
    ) {
        let f = self.pick(size_px);
        let cell_top = y_baseline - f.baseline;
        f.draw_cell_top(d, text, x, cell_top, color, char_spacing);
    }

    pub fn pick(&self, size_px: u16) -> &BitmapFont {
        match size_px {
            0..=12 => &self.small,
            13..=15 => &self.medium,
            _ => &self.large,
        }
    }
}

impl FontProvider for BitmapFontProvider {
    fn measure(&self, text: &str, size_px: u16, char_spacing: i32) -> f32 {
        self.pick(size_px).measure(text, char_spacing)
    }

    fn line_height(&self, size_px: u16) -> f32 {
        self.pick(size_px).line_height as f32
    }

    fn ascent(&self, size_px: u16) -> f32 {
        self.pick(size_px).baseline
    }
}

pub fn utf32_to_cp1250(cp: u32) -> u8 {
    if cp < 0x80 {
        return cp as u8;
    }
    match cp {
        0x20AC => 0x80,
        0x201A => 0x82,
        0x201E => 0x84,
        0x2026 => 0x85,
        0x2020 => 0x86,
        0x2021 => 0x87,
        0x2030 => 0x89,
        0x0160 => 0x8A,
        0x2039 => 0x8B,
        0x015A => 0x8C,
        0x0164 => 0x8D,
        0x017D => 0x8E,
        0x0179 => 0x8F,
        0x2018 => 0x91,
        0x2019 => 0x92,
        0x201C => 0x93,
        0x201D => 0x94,
        0x2022 => 0x95,
        0x2013 => 0x96,
        0x2014 => 0x97,
        0x2122 => 0x99,
        0x0161 => 0x9A,
        0x203A => 0x9B,
        0x015B => 0x9C,
        0x0165 => 0x9D,
        0x017E => 0x9E,
        0x017A => 0x9F,
        0x00A0 => 0xA0,
        0x02C7 => 0xA1,
        0x02D8 => 0xA2,
        0x0141 => 0xA3,
        0x00A4 => 0xA4,
        0x0104 => 0xA5,
        0x00A6 => 0xA6,
        0x00A7 => 0xA7,
        0x00A8 => 0xA8,
        0x00A9 => 0xA9,
        0x015E => 0xAA,
        0x00AB => 0xAB,
        0x00AC => 0xAC,
        0x00AD => 0xAD,
        0x00AE => 0xAE,
        0x017B => 0xAF,
        0x00B0 => 0xB0,
        0x00B1 => 0xB1,
        0x02DB => 0xB2,
        0x0142 => 0xB3,
        0x00B4 => 0xB4,
        0x00B5 => 0xB5,
        0x00B6 => 0xB6,
        0x00B7 => 0xB7,
        0x00B8 => 0xB8,
        0x0105 => 0xB9,
        0x015F => 0xBA,
        0x00BB => 0xBB,
        0x013D => 0xBC,
        0x02DD => 0xBD,
        0x013E => 0xBE,
        0x017C => 0xBF,
        0x0154 => 0xC0,
        0x00C1 => 0xC1,
        0x00C2 => 0xC2,
        0x0102 => 0xC3,
        0x00C4 => 0xC4,
        0x0139 => 0xC5,
        0x0106 => 0xC6,
        0x00C7 => 0xC7,
        0x010C => 0xC8,
        0x00C9 => 0xC9,
        0x0118 => 0xCA,
        0x00CB => 0xCB,
        0x011A => 0xCC,
        0x00CD => 0xCD,
        0x00CE => 0xCE,
        0x010E => 0xCF,
        0x0110 => 0xD0,
        0x0143 => 0xD1,
        0x0147 => 0xD2,
        0x00D3 => 0xD3,
        0x00D4 => 0xD4,
        0x0150 => 0xD5,
        0x00D6 => 0xD6,
        0x00D7 => 0xD7,
        0x0158 => 0xD8,
        0x016E => 0xD9,
        0x00DA => 0xDA,
        0x0170 => 0xDB,
        0x00DC => 0xDC,
        0x00DD => 0xDD,
        0x0162 => 0xDE,
        0x00DF => 0xDF,
        0x0155 => 0xE0,
        0x00E1 => 0xE1,
        0x00E2 => 0xE2,
        0x0103 => 0xE3,
        0x00E4 => 0xE4,
        0x013A => 0xE5,
        0x0107 => 0xE6,
        0x00E7 => 0xE7,
        0x010D => 0xE8,
        0x00E9 => 0xE9,
        0x0119 => 0xEA,
        0x00EB => 0xEB,
        0x011B => 0xEC,
        0x00ED => 0xED,
        0x00EE => 0xEE,
        0x010F => 0xEF,
        0x0111 => 0xF0,
        0x0144 => 0xF1,
        0x0148 => 0xF2,
        0x00F3 => 0xF3,
        0x00F4 => 0xF4,
        0x0151 => 0xF5,
        0x00F6 => 0xF6,
        0x00F7 => 0xF7,
        0x0159 => 0xF8,
        0x016F => 0xF9,
        0x00FA => 0xFA,
        0x0171 => 0xFB,
        0x00FC => 0xFC,
        0x00FD => 0xFD,
        0x0163 => 0xFE,
        0x02D9 => 0xFF,
        _ => b'?',
    }
}

#[cfg(test)]
#[path = "font_tests.rs"]
mod tests;
