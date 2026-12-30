use super::{Opacity, SpriteOptions};
use anyhow::{bail, ensure, Context, Result};
use bulanci_core::eap::{
    image::{dimensions, point, Flx, BITMAP, BMP, FLX, FONT, JPEG, LARGE_JPEG},
    Archive, Reader,
};
use std::sync::Arc;

pub(super) type Palette = [[u8; 3]; 256];

pub fn player_color(id: u8) -> [u8; 3] {
    let rgb: u32 = match id {
        0 => 0x088d00,
        1 => 0xcf5757,
        2 => 0x9c7157,
        3 => 0xd73308,
        4 => 0xb3a900,
        5 => 0xbb64bb,
        6 => 0x7b7bc0,
        7 => 0x5f5f5f,
        _ => 0x888888,
    };
    let [_, r, g, b] = rgb.to_be_bytes();
    [r, g, b]
}

const PLAYER_FILE: u32 = 65554;
const EMBEDDED_FILE: u32 = 58;
const PALETTE_BYTES: usize = 256 * 4;

fn embedded_palette(data: &[u8]) -> Result<Option<&[u8]>> {
    let mut reader = Reader(data);
    let name_size = reader.dword()? as usize;
    let name = reader.take(name_size)?;
    reader.take(std::mem::size_of::<u64>())?;
    let size = reader.dword()? as usize;
    let payload = reader.take(size)?;
    match name {
        b"PLAYER.PAL" => {
            ensure!(
                payload.len() == PALETTE_BYTES,
                "invalid player palette size"
            );
            Ok(Some(payload))
        }
        b"BULANCI.TMP" => palette_in_executable(payload).map(Some),
        _ => Ok(None),
    }
}

fn palette_in_executable(executable: &[u8]) -> Result<&[u8]> {
    let ega = [
        0x00, 0x00, 0x00, 0, 0xab, 0, 0, 0, 0, 0xab, 0, 0, 0xab, 0xab, 0, 0,
    ];
    let first = executable
        .windows(ega.len())
        .position(|w| w == ega)
        .context("missing player palette")?;
    executable
        .get(first..first + PALETTE_BYTES)
        .context("incomplete player palette")
}

pub(super) fn player_palette(archive: &Archive, executable: &[u8]) -> Result<Palette> {
    let mut palette = [[0; 3]; 256];
    if !executable.is_empty() {
        read_palette(palette_in_executable(executable)?, &mut palette);
    } else if archive.class(PLAYER_FILE) == Some(EMBEDDED_FILE) {
        let (_, data) = archive.get(PLAYER_FILE).context("missing embedded file")?;
        if let Some(entries) = embedded_palette(data)? {
            read_palette(entries, &mut palette);
        }
    }
    Ok(palette)
}

fn read_palette(entries: &[u8], palette: &mut Palette) {
    for (out, pixel) in palette.iter_mut().zip(entries.chunks_exact(4)) {
        *out = [pixel[2], pixel[1], pixel[0]];
    }
}

#[test]
fn standalone_and_embedded_game_data_share_the_retail_palette() -> Result<()> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    let image = std::fs::read(path)?;
    let (archive, executable) = Archive::parse(&image)?;
    let full = player_palette(&archive, executable)?;
    assert_eq!(player_palette(&archive, &[])?, full);

    let entries = palette_in_executable(executable)?;
    let name = b"PLAYER.PAL";
    let mut file = (name.len() as u32).to_le_bytes().to_vec();
    file.extend_from_slice(name);
    file.extend_from_slice(&0u64.to_le_bytes());
    file.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    file.extend_from_slice(entries);
    let mut packed = [[0; 3]; 256];
    read_palette(embedded_palette(&file)?.unwrap(), &mut packed);
    assert_eq!(packed, full);
    file.pop();
    assert!(embedded_palette(&file).is_err());
    Ok(())
}

fn tinted(base: &Palette, tint: u8) -> Palette {
    let mut palette = *base;
    let color = player_color(tint);
    let pivot = 112 + 15;
    for step in 0..=15 {
        palette[pivot - step] = color.map(|c| c + (step * (255 - c) as usize / 15) as u8);
    }
    for step in 1..=24 {
        palette[pivot + step] = color.map(|c| c - (step * c as usize / 24) as u8);
    }
    palette
}

#[derive(Clone)]
pub(super) struct Frame {
    pub pixels: Arc<Vec<u8>>,
    palette: Option<Arc<Palette>>,
    mask: Arc<Vec<u8>>,
    pub opacity: u8,
    pub anchor: Option<(i32, i32)>,
}

pub(super) struct Sprite {
    pub width: usize,
    pub height: usize,
    pub frames: Vec<Frame>,
    pub duration: u32,
    bits: usize,
    stride: usize,
    color_key: u32,
}

impl Sprite {
    pub(super) fn texture_opacity(&self, frame: usize, options: SpriteOptions) -> Opacity {
        let image = &self.frames[frame];
        if options.opacity == Opacity::Blended
            && self.bits == 32
            && self.color_key == u32::MAX
            && image.mask.is_empty()
            && options.mask.is_none()
        {
            Opacity::Blended
        } else if options.opacity != Opacity::Source && image.opacity != u8::MAX {
            Opacity::Opaque
        } else {
            Opacity::Source
        }
    }

    pub fn indices(&self, frame: usize) -> Option<impl Iterator<Item = u8> + '_> {
        let bits = self.bits;
        if bits > 8 {
            return None;
        }
        let width = self.width;
        let mask = u8::MAX >> (8 - bits);
        let rows = self.frames[frame].pixels.chunks_exact(self.stride);
        Some(rows.flat_map(move |row| {
            (0..width).map(move |x| {
                if bits == 8 {
                    row[x]
                } else {
                    let bit = x * bits;
                    row[bit / 8] >> (8 - bits - bit % 8) & mask
                }
            })
        }))
    }

    pub fn rgba(
        &self,
        frame: usize,
        options: SpriteOptions,
        mask: Option<&[u8]>,
    ) -> Result<Vec<u8>> {
        let image = &self.frames[frame];
        let mask = mask.unwrap_or(&image.mask);
        let opacity = if options.opacity == Opacity::Source {
            image.opacity
        } else {
            u8::MAX
        };
        let area = self.width * self.height;
        ensure!(
            mask.is_empty() || mask.len() >= area,
            "mask smaller than sprite"
        );
        let keyed = self.color_key != u32::MAX
            || !mask.is_empty()
            || opacity != u8::MAX
            || options.opacity == Opacity::Blended;
        let mut output = Vec::with_capacity(area * 4);
        let mut push = |index: usize, key: u32, rgb: [u8; 3]| {
            let alpha = if keyed && key == self.color_key {
                0
            } else {
                mask.get(index)
                    .copied()
                    .unwrap_or(255)
                    .saturating_sub(255 - opacity)
            };
            output.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
        };
        if let Some(base) = &image.palette {
            let replacement = options.color.map(|id| tinted(base, id));
            let palette = replacement.as_ref().unwrap_or(base);
            for (i, pixel) in self
                .indices(frame)
                .context("invalid palette format")?
                .enumerate()
            {
                push(i, pixel as u32, palette[pixel as usize]);
            }
        } else {
            let bytes = self.bits / 8;
            let rows = image.pixels.chunks_exact(self.stride);
            for (y, row) in rows.enumerate() {
                for (x, pixel) in row[..self.width * bytes].chunks_exact(bytes).enumerate() {
                    let index = y * self.width + x;
                    if bytes == 2 {
                        let packed = u16::from_le_bytes([pixel[0], pixel[1]]);
                        let red = (packed >> 8) as u8 & 0xf8;
                        let green = (packed >> 3) as u8 & 0xfc;
                        let blue = (packed << 3) as u8;
                        push(index, u32::from(packed), [red, green, blue]);
                    } else {
                        let [b, g, r] = [pixel[0], pixel[1], pixel[2]];
                        let raw = u32::from_le_bytes([b, g, r, pixel.get(3).copied().unwrap_or(0)]);
                        push(index, raw, [r, g, b]);
                    }
                }
            }
        }
        Ok(output)
    }

    fn still(
        width: usize,
        height: usize,
        bits: usize,
        stride: usize,
        color_key: u32,
        image: Frame,
    ) -> Self {
        Self {
            width,
            height,
            bits,
            stride,
            frames: vec![image],
            duration: 0,
            color_key,
        }
    }

    pub fn decode(class: u32, raw: &[u8], base: &Palette) -> Result<Self> {
        match class {
            FLX => decode_flx(raw, base),
            BITMAP | FONT => decode_bitmap(raw, base),
            BMP | JPEG | LARGE_JPEG => {
                if class == BMP {
                    if let Ok(sprite) = decode_bmp(raw) {
                        return Ok(sprite);
                    }
                }
                let (w, h) = image::io::Reader::new(std::io::Cursor::new(raw))
                    .with_guessed_format()?
                    .into_dimensions()?;
                ensure!(
                    w > 0 && h > 0 && u64::from(w) * u64::from(h) <= 16_777_216,
                    "invalid image dimensions"
                );
                let rgb = if class == JPEG || class == LARGE_JPEG {
                    super::jpeg::decode(raw)?
                } else {
                    image::load_from_memory(raw)?.into_rgb8()
                };
                let width = rgb.width() as usize;
                let height = rgb.height() as usize;
                let bytes = width * 3;
                let stride = bytes.next_multiple_of(4);
                let mut pixels = rgb.into_raw();
                for pixel in pixels.chunks_exact_mut(3) {
                    pixel.swap(0, 2);
                }
                if bytes != stride {
                    pixels.resize(stride * height, 0);
                    for y in (0..height).rev() {
                        pixels.copy_within(y * bytes..(y + 1) * bytes, y * stride);
                        pixels[y * stride + bytes..(y + 1) * stride].fill(0);
                    }
                }
                Ok(Self::still(
                    width,
                    height,
                    24,
                    stride,
                    u32::MAX,
                    Frame {
                        pixels: Arc::new(pixels),
                        palette: None,
                        mask: Arc::default(),
                        opacity: 255,
                        anchor: None,
                    },
                ))
            }
            _ => bail!("unsupported image class {class}"),
        }
    }
}

pub(super) fn decode_bmp(raw: &[u8]) -> Result<Sprite> {
    let mut r = Reader(raw);
    ensure!(r.take(2)? == b"BM", "invalid BMP signature");
    r.take(8)?;
    let offset = r.dword()? as usize;
    let header = r.dword()? as usize;
    ensure!(header >= 40, "unsupported BMP header");
    let (width, height) = dimensions(&mut r)?;
    ensure!(r.word()? == 1, "invalid BMP plane count");
    let bits = r.word()? as usize;
    ensure!(
        matches!(bits, 1 | 2 | 4 | 8 | 16 | 24 | 32),
        "unsupported BMP depth"
    );
    ensure!(r.dword()? == 0, "compressed BMP");
    r.take(12)?;
    let colors = r.dword()? as usize;
    r.take(header - 36)?;
    let palette = if bits <= 8 {
        let count = if colors == 0 { 1 << bits } else { colors };
        ensure!(count <= 256, "oversized BMP palette");
        let mut palette = [[0; 3]; 256];
        read_palette(r.take(count * 4)?, &mut palette);
        Some(Arc::new(palette))
    } else {
        None
    };
    ensure!(offset >= raw.len() - r.0.len(), "invalid BMP offset");
    let stride = (width * bits).div_ceil(32) * 4;
    let rows = raw
        .get(offset..)
        .and_then(|bytes| bytes.get(..stride * height))
        .context("truncated BMP pixels")?;
    let mut pixels = Vec::with_capacity(rows.len());
    for row in rows.chunks_exact(stride).rev() {
        pixels.extend_from_slice(row);
    }
    if bits == 16 {
        for row in pixels.chunks_exact_mut(stride) {
            for pixel in row[..width * 2].chunks_exact_mut(2) {
                let raw = u16::from_le_bytes([pixel[0], pixel[1]]);
                let rgb565 = ((raw & 0x7fe0) << 1) | (raw & 0x001f);
                pixel.copy_from_slice(&rgb565.to_le_bytes());
            }
        }
    }
    Ok(Sprite::still(
        width,
        height,
        bits,
        stride,
        u32::MAX,
        Frame {
            pixels: Arc::new(pixels),
            palette,
            mask: Arc::default(),
            opacity: u8::MAX,
            anchor: None,
        },
    ))
}

fn decode_bitmap(raw: &[u8], base: &Palette) -> Result<Sprite> {
    let mut r = Reader(raw);
    let (width, height) = dimensions(&mut r)?;
    let format = r.dword()?;
    let bits = match format {
        0..=4 => 1usize << format,
        5 => 24,
        6 => 32,
        _ => bail!("unsupported bitmap format {format}"),
    };
    let stride = r.dword()? as usize;
    let key = r.dword()?;
    let opacity = r.byte()?;
    let count = r.dword()? as usize;
    let has_mask = r.byte()? != 0;
    let palette = if bits <= 8 {
        ensure!(count <= 256, "oversized palette");
        let mut palette = *base;
        read_palette(r.take(count * 4)?, &mut palette);
        Some(Arc::new(palette))
    } else {
        None
    };
    ensure!(
        stride >= (width * bits).div_ceil(8) && stride <= r.0.len() / height,
        "invalid bitmap stride"
    );
    let pixels = r.take(stride * height)?.to_vec();
    let mask = if has_mask {
        r.take(width * height)?.to_vec()
    } else {
        Vec::new()
    };
    Ok(Sprite::still(
        width,
        height,
        bits,
        stride,
        key,
        Frame {
            pixels: Arc::new(pixels),
            palette,
            mask: Arc::new(mask),
            opacity,
            anchor: None,
        },
    ))
}

fn runs(mut r: Reader<'_>, plane: &mut [u8], delta: bool) -> Result<()> {
    let mut cursor = 0;
    while !r.0.is_empty() {
        if delta {
            let skip = r.byte()?;
            cursor += if skip == 255 {
                r.word()? as usize
            } else {
                skip as usize
            };
            ensure!(cursor <= plane.len(), "FLX skip outside image");
        }
        let length = match (delta, r.byte()? as i8) {
            (false, 0) => r.word()? as i32,
            (true, 0) => continue,
            (true, -128) => r.word()? as i16 as i32,
            (_, value) => value as i32,
        };
        let count = if length < 0 { -length } else { length + 1 } as usize;
        let destination = plane
            .get_mut(cursor..cursor + count)
            .context("FLX run outside image")?;
        if length < 0 {
            destination.copy_from_slice(r.take(count)?);
        } else {
            destination.fill(r.byte()?);
        }
        cursor += count;
    }
    Ok(())
}

fn palette_ranges(mut data: Reader<'_>, palette: &mut Palette) -> Result<()> {
    let mut cursor = 0;
    while !data.0.is_empty() {
        cursor += data.byte()? as usize;
        let count = data.byte()? as usize + 1;
        ensure!(cursor + count <= palette.len(), "FLX palette overflow");
        for entry in &mut palette[cursor..cursor + count] {
            let pixel = data.take(3)?;
            *entry = [pixel[2], pixel[1], pixel[0]];
        }
        cursor += count;
    }
    Ok(())
}

fn decode_flx(raw: &[u8], base: &Palette) -> Result<Sprite> {
    let mut track = Flx::open(raw)?;
    let area = track.width * track.height;
    let mut image = Frame {
        pixels: Arc::new(vec![0; area]),
        palette: Some(Arc::new(*base)),
        mask: Arc::default(),
        opacity: 255,
        anchor: None,
    };
    let mut frames = Vec::with_capacity(track.count);
    for _ in 0..track.count {
        track.next(|opcode, mut data| {
            match opcode {
                0 | 4 => runs(
                    data,
                    Arc::make_mut(&mut image.pixels).as_mut_slice(),
                    opcode == 4,
                )?,
                8 => Arc::make_mut(&mut image.pixels)
                    .get_mut(..data.0.len())
                    .context("FLX copy outside image")?
                    .copy_from_slice(data.0),
                9 => palette_ranges(data, Arc::make_mut(image.palette.as_mut().unwrap()))?,
                11 if !data.0.is_empty() => {
                    data.byte()?;
                    image.anchor = Some(point(&mut data)?);
                }
                13 => image.opacity = data.byte()?,
                14 | 15 => {
                    let mask = Arc::make_mut(&mut image.mask);
                    mask.resize(area, 0);
                    runs(data, mask, opcode == 15)?;
                }
                _ => {}
            }
            Ok(())
        })?;
        frames.push(image.clone());
    }
    Ok(Sprite {
        width: track.width,
        height: track.height,
        bits: 8,
        stride: track.width,
        frames,
        duration: track.duration,
        color_key: track.key,
    })
}

#[test]
fn flx_frames_share_unmodified_planes_without_overwriting_prior_frames() -> Result<()> {
    let mut frames = Vec::new();
    let mut chunk = |opcode, payload: &[u8]| {
        frames.extend((10 + payload.len() as u32).to_le_bytes());
        frames.push(1);
        frames.extend((5 + payload.len() as u32).to_le_bytes());
        frames.push(opcode);
        frames.extend_from_slice(payload);
    };
    chunk(8, &[1, 2, 3]);
    chunk(14, &[2, 255]);
    chunk(9, &[1, 0, 0, 0, 255]);
    chunk(13, &[180]);
    let mut bytes = Vec::new();
    for field in [36 + frames.len() as u32, 13, 0, u32::MAX, 3, 1, 3, 400, 4] {
        bytes.extend(field.to_le_bytes());
    }
    bytes.extend(frames);
    let sprite = decode_flx(&bytes, &[[0; 3]; 256])?;
    let frames = &sprite.frames;
    assert!(Arc::ptr_eq(&frames[0].pixels, &frames[3].pixels));
    assert!(frames[0].mask.is_empty());
    assert_eq!(frames[1].mask.as_slice(), [255; 3]);
    assert!(Arc::ptr_eq(&frames[1].mask, &frames[3].mask));
    assert_eq!(frames[1].palette.as_ref().unwrap()[1], [0, 0, 0]);
    assert_eq!(frames[2].palette.as_ref().unwrap()[1], [255, 0, 0]);
    for (index, expected) in [
        (1, [0, 0, 0, 255]),
        (2, [255, 0, 0, 255]),
        (3, [255, 0, 0, 180]),
    ] {
        assert_eq!(
            sprite.rgba(index, SpriteOptions::default(), None)?[..4],
            expected
        );
    }
    Ok(())
}

#[test]
fn flx_copy_overwrites_only_the_supplied_pixels() -> Result<()> {
    let decode = |second: &[u8]| {
        let mut frames = Vec::new();
        for pixels in [&[1, 2, 3][..], second] {
            frames.extend((10 + pixels.len() as u32).to_le_bytes());
            frames.push(1);
            frames.extend((5 + pixels.len() as u32).to_le_bytes());
            frames.push(8);
            frames.extend_from_slice(pixels);
        }
        let mut bytes = Vec::new();
        for field in [36 + frames.len() as u32, 13, 0, u32::MAX, 3, 1, 3, 140, 2] {
            bytes.extend(field.to_le_bytes());
        }
        bytes.extend(frames);
        decode_flx(&bytes, &[[0; 3]; 256])
    };
    let sprite = decode(&[7])?;
    assert_eq!(sprite.frames[0].pixels.as_slice(), [1, 2, 3]);
    assert_eq!(sprite.frames[1].pixels.as_slice(), [7, 2, 3]);
    assert!(decode(&[7, 8, 9, 10]).is_err());
    Ok(())
}

#[cfg(test)]
mod bitmap_tests {
    use super::*;

    fn bitmap(header: [u32; 5], pixels: &[u8], mask: &[u8]) -> Result<Sprite> {
        let mut raw = Vec::new();
        for field in header {
            raw.extend(field.to_le_bytes());
        }
        raw.push(255);
        raw.extend(0u32.to_le_bytes());
        raw.push(u8::from(!mask.is_empty()));
        raw.extend(pixels);
        raw.extend(mask);
        decode_bitmap(&raw, &[[0; 3]; 256])
    }

    #[test]
    fn masks_copy_packed_bytes_while_glyphs_read_individual_indices() -> Result<()> {
        let packed = [0b00011011, 0xfe, 0b11100100, 0x55];
        let source = bitmap([4, 2, 1, 2, u32::MAX], &packed, &[])?;
        assert_eq!(
            source.indices(0).unwrap().collect::<Vec<_>>(),
            [0, 1, 2, 3, 3, 2, 1, 0]
        );
        let image = bitmap([2, 2, 3, 2, u32::MAX], &[1; 4], &[])?;
        let rgba = image.rgba(0, SpriteOptions::default(), Some(&source.frames[0].pixels))?;
        let alpha: Vec<_> = rgba.chunks_exact(4).map(|p| p[3]).collect();
        assert_eq!(alpha, packed);
        Ok(())
    }

    #[test]
    fn rgb565_keys_compare_packed_words_and_masks_ignore_row_padding() -> Result<()> {
        let pixels = [
            0, 248, 224, 7, 31, 0, 255, 255, 255, 255, 0, 0, 32, 0, 128, 128,
        ];
        let mask = [255, 224, 199, 100, 79, 253];
        let sprite = bitmap([3, 2, 4, 8, 0x07e0], &pixels, &mask)?;
        let rgba = sprite.rgba(0, SpriteOptions::default(), None)?;
        assert_eq!(
            rgba,
            [
                248, 0, 0, 255, 0, 252, 0, 0, 0, 0, 248, 199, 248, 252, 248, 100, 0, 0, 0, 79, 0,
                4, 0, 253,
            ]
        );
        assert!(bitmap([3, 2, 4, 5, 0], &pixels, &[]).is_err());
        Ok(())
    }

    #[test]
    fn bgra_key_uses_all_four_bytes_but_plain_copy_ignores_the_high_byte() -> Result<()> {
        let pixels = [3, 2, 1, 128, 3, 2, 1, 0, 255, 255, 255, 255];
        let keyed = bitmap([3, 1, 6, 12, 0x80010203], &pixels, &[])?;
        let plain = bitmap([3, 1, 6, 12, u32::MAX], &pixels, &[])?;
        let options = SpriteOptions::default();
        assert_eq!(
            keyed.rgba(0, options, None)?,
            [1, 2, 3, 0, 1, 2, 3, 255, 255, 255, 255, 255]
        );
        assert_eq!(
            plain.rgba(0, options, None)?,
            [1, 2, 3, 255, 1, 2, 3, 255, 255, 255, 255, 255]
        );
        Ok(())
    }

    #[test]
    fn jpeg_uses_padded_bgr_rows_for_mask_sources_without_changing_visible_pixels() -> Result<()> {
        let mut bytes = Vec::new();
        let colors = [190, 65, 24].repeat(6);
        image::codecs::jpeg::JpegEncoder::new(&mut bytes).encode(
            &colors,
            3,
            2,
            image::ColorType::Rgb8,
        )?;
        let sprite = Sprite::decode(JPEG, &bytes, &[[0; 3]; 256])?;
        let texture = crate::arena::decode_jpeg(&bytes)?;
        assert_eq!(
            sprite.rgba(0, SpriteOptions::default(), None)?,
            texture.0.rgba
        );
        assert_eq!(sprite.stride, 12);
        for y in 0..2 {
            let rgb = &texture.0.rgba[y * 12..];
            let bgr = &sprite.frames[0].pixels[y * sprite.stride..];
            assert_ne!(rgb[0], rgb[2]);
            assert_eq!(bgr[..3], [rgb[2], rgb[1], rgb[0]]);
        }
        Ok(())
    }

    #[test]
    fn uncompressed_16_bit_bmp_expands_555_without_repeating_channel_bits() -> Result<()> {
        let mut bytes = b"BM".to_vec();
        for field in [70u32, 0, 54, 40, 3, 2, (16 << 16) | 1, 0, 16, 0, 0, 0, 0] {
            bytes.extend(field.to_le_bytes());
        }
        for word in [
            0x7c00u16, 0x03e0, 0x001f, 0xaa55, 0x7fff, 0x0200, 0x8000, 0x1234,
        ] {
            bytes.extend(word.to_le_bytes());
        }
        let image = Sprite::decode(BMP, &bytes, &[[0; 3]; 256])?;
        assert_eq!(
            &image.frames[0].pixels[..8],
            &[223, 255, 0, 4, 0, 0, 52, 18]
        );
        let rgba = image.rgba(0, SpriteOptions::default(), None)?;
        assert_eq!(
            rgba,
            [
                248, 248, 248, 255, 0, 128, 0, 255, 0, 0, 0, 255, 248, 0, 0, 255, 0, 248, 0, 255,
                0, 0, 248, 255,
            ]
        );
        let texture = crate::gfx::Texture::decode(&bytes)?;
        assert_eq!(texture.0.rgba, rgba);
        bytes.pop();
        assert!(decode_bmp(&bytes).is_err());
        Ok(())
    }
}
