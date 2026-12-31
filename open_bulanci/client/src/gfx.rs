use anyhow::{ensure, Result};
use bytemuck::{Pod, Zeroable};
use std::ops::Range;
use std::sync::{Arc, OnceLock};

pub const WIDTH: u32 = 800;
pub const HEIGHT: u32 = 600;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn viewport(width: u32, height: u32) -> Self {
        let scale = (width as f32 / WIDTH as f32).min(height as f32 / HEIGHT as f32);
        let w = (WIDTH as f32 * scale).round();
        let h = (HEIGHT as f32 * scale).round();
        Self::new(
            ((width as f32 - w) / 2.).floor(),
            ((height as f32 - h) / 2.).floor(),
            w,
            h,
        )
    }

    pub fn logical(self, x: f32, y: f32) -> (f32, f32) {
        (
            (x - self.x) * WIDTH as f32 / self.width.max(1.0),
            (y - self.y) * HEIGHT as f32 / self.height.max(1.0),
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const WHITE: Self = Self::new(255, 255, 255, 255);
    pub const BLACK: Self = Self::new(0, 0, 0, 255);

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

#[derive(Clone, Debug)]
pub struct Texture(pub(crate) Arc<Image>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Coverage {
    Empty,
    Binary,
    Translucent,
}

#[derive(Debug)]
pub(crate) struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    coverage: OnceLock<Coverage>,
}

impl Texture {
    pub fn from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self> {
        ensure!(
            width > 0
                && height > 0
                && (width as usize)
                    .checked_mul(height as usize)
                    .and_then(|n| n.checked_mul(4))
                    == Some(rgba.len()),
            "invalid RGBA image {width}x{height}"
        );
        Ok(Self(Arc::new(Image {
            width,
            height,
            rgba,
            coverage: OnceLock::new(),
        })))
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.starts_with(b"BM") {
            if let Ok(texture) = crate::arena::decode_bmp(bytes) {
                return Ok(texture);
            }
        }
        if bytes.starts_with(&[0xff, 0xd8]) {
            if let Ok(texture) = crate::arena::decode_jpeg(bytes) {
                return Ok(texture);
            }
        }
        let (width, height) = image::io::Reader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()?
            .into_dimensions()?;
        ensure!(
            width > 0 && height > 0 && u64::from(width) * u64::from(height) <= 16_777_216,
            "invalid image dimensions"
        );
        let image = image::load_from_memory(bytes)?.into_rgba8();
        Self::from_rgba(image.width(), image.height(), image.into_raw())
    }

    pub fn width(&self) -> u32 {
        self.0.width
    }
    pub fn height(&self) -> u32 {
        self.0.height
    }

    pub fn rgba(&self) -> &[u8] {
        &self.0.rgba
    }

    pub(crate) fn coverage(&self) -> Coverage {
        *self.0.coverage.get_or_init(|| {
            let mut coverage = Coverage::Empty;
            for pixel in self.0.rgba.chunks_exact(4) {
                match pixel[3] {
                    0 => {}
                    255 => coverage = Coverage::Binary,
                    _ => return Coverage::Translucent,
                }
            }
            coverage
        })
    }

    pub(crate) fn key(&self) -> usize {
        Arc::as_ptr(&self.0) as usize
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Quad {
    pub(crate) origin: [f32; 2],
    pub(crate) across: [f32; 2],
    pub(crate) down: [f32; 2],
    region: [f32; 4],
    pub(crate) tint: Color,
    shape: u32,
}

impl Quad {
    const GLYPH: u32 = 3;
    const CHANNEL_FILL: u32 = 1 << 24;

    pub(crate) fn blends(&self) -> bool {
        self.tint.a < 255 || self.shape & Self::CHANNEL_FILL != 0
    }
}

pub(crate) struct Batch {
    pub texture: Texture,
    pub range: Range<u32>,
}

pub struct Canvas {
    pub(crate) world: Option<crate::competition::world::Scene>,
    pub(crate) quads: Vec<Quad>,
    pub(crate) batches: Vec<Batch>,
    white: Texture,
}

impl Canvas {
    pub fn new() -> Self {
        Self {
            world: None,
            quads: Vec::with_capacity(1024),
            batches: Vec::with_capacity(128),
            white: Texture::from_rgba(1, 1, vec![255; 4]).unwrap(),
        }
    }

    pub fn clear(&mut self) {
        self.world = None;
        self.quads.clear();
        self.batches.clear();
    }

    fn emit(&mut self, texture: Option<&Texture>, quad: Quad) {
        if quad.tint.a == 0 {
            return;
        }
        let texture = texture.unwrap_or(&self.white);
        let index = self.quads.len() as u32;
        self.quads.push(quad);
        if let Some(last) = self.batches.last_mut() {
            if texture.key() == last.texture.key() {
                last.range.end += 1;
                return;
            }
        }
        self.batches.push(Batch {
            texture: texture.clone(),
            range: index..index + 1,
        });
    }

    pub(crate) fn glyph(&mut self, atlas: &Texture, src: Rect, dest: Rect, tint: Color) {
        if self.world.is_none() {
            return self.sprite(atlas, Some(src), dest, tint);
        }
        self.emit(
            Some(atlas),
            Quad {
                origin: [dest.x - 1., dest.y - 1.],
                across: [dest.width + 2., 0.],
                down: [0., dest.height + 2.],
                region: [src.x, src.y, src.width, src.height],
                tint,
                shape: Quad::GLYPH,
            },
        );
    }

    pub fn sprite(&mut self, texture: &Texture, source: Option<Rect>, mut dest: Rect, tint: Color) {
        if dest.width == 0. || dest.height == 0. {
            return;
        }
        let width = texture.width() as f32;
        let height = texture.height() as f32;
        let mut src = source.unwrap_or(Rect::new(0., 0., width, height));
        if src.width <= 0. || src.height <= 0. {
            return;
        }
        let right = src.x + src.width;
        let bottom = src.y + src.height;
        if src.x < 0. || src.y < 0. || right > width || bottom > height {
            let left = src.x.max(0.);
            let top = src.y.max(0.);
            let w = right.min(width) - left;
            let h = bottom.min(height) - top;
            if w <= 0. || h <= 0. {
                return;
            }
            let sx = dest.width / src.width;
            let sy = dest.height / src.height;
            dest = Rect::new(
                dest.x + (left - src.x) * sx,
                dest.y + (top - src.y) * sy,
                w * sx,
                h * sy,
            );
            src = Rect::new(left, top, w, h);
        }
        self.emit(
            Some(texture),
            Quad {
                origin: [dest.x, dest.y],
                across: [dest.width, 0.],
                down: [0., dest.height],
                region: [src.x, src.y, src.width, src.height],
                tint,
                shape: 0,
            },
        );
    }

    fn solid(
        &mut self,
        origin: [f32; 2],
        across: [f32; 2],
        down: [f32; 2],
        tint: Color,
        circle: bool,
    ) {
        self.emit(
            None,
            Quad {
                origin,
                across,
                down,
                region: [0., 0., 1., 1.],
                tint,
                shape: if circle { 2 } else { 1 },
            },
        );
    }

    pub fn draw_rectangle(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        if w > 0 && h > 0 {
            self.solid(
                [x as f32, y as f32],
                [w as f32, 0.],
                [0., h as f32],
                color,
                false,
            );
        }
    }

    pub(crate) fn fill_channels(&mut self, area: Rect, rgb: [u8; 3], opacity: [u8; 3]) {
        if area.width <= 0. || area.height <= 0. || opacity == [0; 3] {
            return;
        }
        let [red, green, blue] = opacity;
        self.emit(
            None,
            Quad {
                origin: [area.x, area.y],
                across: [area.width, 0.],
                down: [0., area.height],
                region: [0., 0., 1., 1.],
                tint: Color::new(rgb[0], rgb[1], rgb[2], 255),
                shape: Quad::CHANNEL_FILL | u32::from_be_bytes([0, red, green, blue]),
            },
        );
    }

    pub fn draw_rectangle_lines(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.draw_rectangle(x, y, w, 1, color);
        if h > 1 {
            self.draw_rectangle(x, y + h - 1, w, 1, color);
        }
        if h > 2 {
            self.draw_rectangle(x, y + 1, 1, h - 2, color);
            self.draw_rectangle(x + w - 1, y + 1, 1, h - 2, color);
        }
    }

    pub fn draw_circle(&mut self, x: i32, y: i32, radius: f32, color: Color) {
        if radius > 0. {
            self.solid(
                [x as f32 - radius, y as f32 - radius],
                [radius * 2., 0.],
                [0., radius * 2.],
                color,
                true,
            );
        }
    }

    pub fn line(&mut self, x: f32, y: f32, dx: f32, dy: f32, thickness: f32, color: Color) {
        let length = dx.hypot(dy);
        if length == 0. || thickness <= 0. {
            return;
        }
        let nx = -dy * thickness / length;
        let ny = dx * thickness / length;
        self.solid(
            [x - nx * 0.5, y - ny * 0.5],
            [dx, dy],
            [nx, ny],
            color,
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grayscale_jpeg() -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut bytes).encode(
            &[85; 64],
            8,
            8,
            image::ColorType::L8,
        )?;
        Ok(bytes)
    }

    #[test]
    fn fallback_decoder_checks_the_pixel_limit_before_reading_the_image() -> Result<()> {
        let mut bytes = grayscale_jpeg()?;
        let frame = bytes.windows(2).position(|w| w == [0xff, 0xc0]).unwrap();
        bytes[frame + 5..frame + 7].copy_from_slice(&4096u16.to_be_bytes());
        bytes[frame + 7..frame + 9].copy_from_slice(&4097u16.to_be_bytes());
        assert_eq!(
            Texture::decode(&bytes).unwrap_err().to_string(),
            "invalid image dimensions"
        );
        Ok(())
    }

    #[test]
    fn grayscale_jpegs_still_decode_as_opaque_textures() -> Result<()> {
        let texture = Texture::decode(&grayscale_jpeg()?)?;
        assert_eq!((texture.width(), texture.height()), (8, 8));
        assert!(texture
            .0
            .rgba
            .chunks_exact(4)
            .all(|p| p == [85, 85, 85, 255]));
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires orig/bulanci.exe"]
    fn menu_jpeg_matches_the_retail_background() -> Result<()> {
        use crate::arena::RetailAssets;
        use crate::asset::AssetServer;
        use crate::generated::assets::menu::backgrounds::BG_MENU;
        use bulanci_core::assets::AssetFileSystem;
        use std::path::Path;

        let server = AssetServer::new(Arc::new(AssetFileSystem::load()?));
        let menu = Texture::decode(&server.bytes(BG_MENU))?;
        let retail = RetailAssets::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
        let expected = retail.texture(0x1013b, 0).unwrap();
        assert_eq!(
            (menu.width(), menu.height()),
            (expected.width(), expected.height())
        );
        let differences = menu
            .0
            .rgba
            .chunks_exact(4)
            .zip(expected.0.rgba.chunks_exact(4))
            .filter(|(actual, reference)| actual != reference)
            .count();
        assert_eq!(differences, 0);
        Ok(())
    }

    #[test]
    fn viewport_and_input_share_the_same_transform() {
        for (w, h) in [(800, 600), (1920, 1080), (640, 1136), (1733, 1001)] {
            let r = Rect::viewport(w, h);
            assert_eq!(r.logical(r.x, r.y), (0., 0.));
            assert_eq!(r.logical(r.x + r.width, r.y + r.height), (800., 600.));
            assert!(r.logical(r.x - 1., r.y).0 < 0.);
        }
    }
    #[test]
    fn source_clipping_offsets_scaled_destinations_and_skips_empty_regions() -> Result<()> {
        let texture = Texture::from_rgba(4, 3, vec![255; 4 * 3 * 4])?;
        let mut canvas = Canvas::new();
        let dest = Rect::new(12., 20., -16., 15.);
        for src in [
            Rect::new(4., 1., 1., 1.),
            Rect::new(0., 3., 1., 1.),
            Rect::new(-2., 0., 2., 2.),
            Rect::new(0., -3., 2., 3.),
            Rect::new(1., 1., 0., 2.),
        ] {
            canvas.sprite(&texture, Some(src), dest, Color::WHITE);
        }
        assert!(canvas.quads.is_empty() && canvas.batches.is_empty());
        let src = Rect::new(-1., -1., 8., 5.);
        canvas.sprite(&texture, Some(src), dest, Color::WHITE);
        let quad = &canvas.quads[0];
        assert_eq!(quad.origin, [10., 23.]);
        assert_eq!(quad.across, [-8., 0.]);
        assert_eq!(quad.down, [0., 9.]);
        assert_eq!(quad.region, [0., 0., 4., 3.]);
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter"]
    fn clipped_blits_keep_their_source_offset_and_outline_edges_overlap() -> Result<()> {
        let mut renderer = futures_lite::future::block_on(crate::gpu::Renderer::new(None))?;
        let sheet = Texture::from_rgba(
            2,
            2,
            vec![
                248, 0, 0, 255, 0, 248, 0, 132, 0, 0, 248, 132, 248, 248, 248, 255,
            ],
        )?;
        let mut canvas = Canvas::new();
        let source = Some(Rect::new(-1., -1., 4., 4.));
        canvas.sprite(&sheet, source, Rect::new(2., 2., 4., 4.), Color::WHITE);
        canvas.sprite(&sheet, source, Rect::new(-2., -2., 4., 4.), Color::WHITE);
        canvas.draw_rectangle(7, 2, 1, 5, Color::new(0, 128, 0, 255));
        canvas.draw_rectangle_lines(7, 2, 1, 5, Color::new(0, 0, 0, 127));
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        for y in 0..7 {
            for x in 0..8 {
                let expected = match (x, y) {
                    (0, 0) | (4, 4) => [248, 248, 248, 255],
                    (3, 3) => [248, 0, 0, 255],
                    (4, 3) => [0, 128, 0, 255],
                    (3, 4) => [0, 0, 128, 255],
                    (7, 2 | 6) => [0, 64, 0, 255],
                    (7, 3..=5) => [0, 32, 0, 255],
                    _ => [0, 0, 0, 255],
                };
                assert_eq!(image[(x, y)].0, expected, "pixel {x},{y}");
            }
        }
        Ok(())
    }

    #[test]
    fn consecutive_sprites_batch_without_reordering_alpha() {
        let mut d = Canvas::new();
        let t = Texture::from_rgba(1, 1, vec![128; 4]).unwrap();
        let r = Rect::new(0., 0., 32., 32.);
        d.sprite(&t, None, r, Color::WHITE);
        d.sprite(&t.clone(), None, r, Color::WHITE);
        d.draw_rectangle(1, 2, 3, 4, Color::BLACK);
        d.sprite(&t, None, r, Color::WHITE);
        assert_eq!(
            d.batches
                .iter()
                .map(|b| b.range.clone())
                .collect::<Vec<_>>(),
            [0..2, 2..3, 3..4]
        );
        d.clear();
        assert!(d.batches.is_empty() && d.quads.is_empty());
    }
}
