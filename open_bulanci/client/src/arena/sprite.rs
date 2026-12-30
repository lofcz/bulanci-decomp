use super::archive::Reader;
use anyhow::{bail, ensure, Context, Result};
use bulanci_core::levels::{LevelAsset, LevelFrame};

pub(super) const FLX: u32 = 52;
pub(super) const BITMAP: u32 = 28;
pub(super) const FONT: u32 = 54;
pub(super) const JPEG: u32 = 21;
pub(super) const BMP: u32 = 22;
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

pub(super) fn player_palette(executable: &[u8]) -> Result<Palette> {
    let mut palette = [[0; 3]; 256];
    if !executable.is_empty() {
        let ega = [
            0x00, 0x00, 0x00, 0, 0xab, 0, 0, 0, 0, 0xab, 0, 0, 0xab, 0xab, 0, 0,
        ];
        let first = executable
            .windows(ega.len())
            .position(|w| w == ega)
            .context("missing player palette")?;
        let entries = executable
            .get(first..first + 256 * 4)
            .context("incomplete player palette")?;
        read_palette(entries, &mut palette);
    }
    Ok(palette)
}

fn read_palette(entries: &[u8], palette: &mut Palette) {
    for (out, pixel) in palette.iter_mut().zip(entries.chunks_exact(4)) {
        *out = [pixel[2], pixel[1], pixel[0]];
    }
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

fn dimensions(reader: &mut Reader<'_>) -> Result<(usize, usize)> {
    let width = reader.dword()? as usize;
    let height = reader.dword()? as usize;
    ensure!(
        (1..=8192).contains(&width) && (1..=8192).contains(&height) && width * height <= 16_777_216,
        "invalid sprite dimensions {width}x{height}"
    );
    Ok((width, height))
}

#[derive(Clone)]
pub(super) struct Frame {
    pub pixels: Vec<u8>,
    palette: Option<Box<Palette>>,
    mask: Vec<u8>,
    opacity: u8,
    pub anchor: Option<(i32, i32)>,
}

pub(super) struct Sprite {
    pub width: usize,
    pub height: usize,
    pub frames: Vec<Frame>,
    pub duration: u32,
    color_key: u32,
}

impl Sprite {
    pub fn rgba(&self, frame: usize, color: Option<u8>, mask: Option<&[u8]>) -> Result<Vec<u8>> {
        let image = &self.frames[frame];
        let mask = mask.unwrap_or(&image.mask);
        let area = self.width * self.height;
        ensure!(
            mask.is_empty() || mask.len() >= area,
            "mask smaller than sprite"
        );
        let mut output = Vec::with_capacity(area * 4);
        let mut push = |index: usize, key: u32, rgb: [u8; 3]| {
            let alpha = if key == self.color_key {
                0
            } else {
                mask.get(index)
                    .copied()
                    .unwrap_or(255)
                    .saturating_sub(255 - image.opacity)
            };
            output.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
        };
        if let Some(base) = &image.palette {
            let replacement = color.map(|id| tinted(base, id));
            let palette = replacement.as_ref().unwrap_or(base);
            for (i, &pixel) in image.pixels.iter().enumerate() {
                push(i, pixel as u32, palette[pixel as usize]);
            }
        } else {
            for (i, p) in image.pixels.chunks_exact(3).enumerate() {
                push(
                    i,
                    u32::from_be_bytes([0, p[0], p[1], p[2]]),
                    [p[0], p[1], p[2]],
                );
            }
        }
        Ok(output)
    }

    fn still(width: usize, height: usize, color_key: u32, image: Frame) -> Self {
        Self {
            width,
            height,
            frames: vec![image],
            duration: 0,
            color_key,
        }
    }

    pub fn decode(class: u32, raw: &[u8], base: &Palette) -> Result<Self> {
        match class {
            FLX => decode_flx(raw, base),
            BITMAP | FONT => decode_bitmap(raw, base),
            BMP | JPEG => {
                let rgb = image::load_from_memory(raw)?.into_rgb8();
                let (w, h) = rgb.dimensions();
                Ok(Self::still(
                    w as usize,
                    h as usize,
                    u32::MAX,
                    Frame {
                        pixels: rgb.into_raw(),
                        palette: None,
                        mask: Vec::new(),
                        opacity: 255,
                        anchor: None,
                    },
                ))
            }
            _ => bail!("unsupported image class {class}"),
        }
    }
}

fn decode_bitmap(raw: &[u8], base: &Palette) -> Result<Sprite> {
    let mut r = Reader(raw);
    let (width, height) = dimensions(&mut r)?;
    let format = r.dword()?;
    let stride = r.dword()? as usize;
    let key = r.dword()?;
    let opacity = r.byte()?;
    let count = r.dword()? as usize;
    let has_mask = r.byte()? != 0;
    let palette = if format <= 3 {
        ensure!(count <= 256, "oversized palette");
        let mut palette = Box::new(*base);
        read_palette(r.take(count * 4)?, &mut palette);
        Some(palette)
    } else {
        None
    };
    ensure!(
        stride > 0 && stride <= r.0.len() / height,
        "invalid bitmap stride"
    );
    let rows = r.take(stride * height)?;
    let mut pixels = Vec::with_capacity(width * height);
    for row in rows.chunks_exact(stride) {
        match format {
            0..=3 => {
                let bits = 1usize << format;
                ensure!(stride >= (width * bits).div_ceil(8), "short bitmap row");
                let mask = ((1 << bits) - 1) as u8;
                for x in 0..width {
                    let bit = x * bits;
                    pixels.push(row[bit / 8] >> (8 - bits - bit % 8) & mask);
                }
            }
            5 | 6 => {
                let bytes = (format - 2) as usize;
                ensure!(width * bytes <= stride, "short BGR row");
                for p in row[..width * bytes].chunks_exact(bytes) {
                    pixels.extend_from_slice(&[p[2], p[1], p[0]]);
                }
            }
            _ => bail!("unsupported bitmap format {format}"),
        }
    }
    let mask = if has_mask {
        r.take(width * height)?.to_vec()
    } else {
        Vec::new()
    };
    Ok(Sprite::still(
        width,
        height,
        key,
        Frame {
            pixels,
            palette,
            mask,
            opacity,
            anchor: None,
        },
    ))
}

struct Flx<'a> {
    width: usize,
    height: usize,
    count: usize,
    duration: u32,
    key: u32,
    reader: Reader<'a>,
}

impl<'a> Flx<'a> {
    fn open(raw: &'a [u8]) -> Result<Self> {
        let mut header = Reader(raw);
        let size = header.dword()? as usize;
        ensure!((36..=raw.len()).contains(&size), "invalid FLX length");
        header.take(8)?;
        let key = header.dword()?;
        let (width, height) = dimensions(&mut header)?;
        ensure!(header.dword()? == 3, "unsupported FLX pixel format");
        let duration = header.dword()?;
        let count = header.dword()? as usize;
        ensure!(
            count > 0 && count <= 65536 && width * height <= 64 * 1024 * 1024 / count,
            "invalid FLX frame count"
        );
        Ok(Self {
            width,
            height,
            count,
            duration,
            key,
            reader: Reader(&raw[36..size]),
        })
    }

    fn next(&mut self, mut visit: impl FnMut(u8, Reader<'_>) -> Result<()>) -> Result<()> {
        let (chunks, mut frame) = self.reader.chunk()?;
        for _ in 0..chunks {
            let (opcode, data) = frame.chunk()?;
            visit(opcode, data)?;
        }
        Ok(())
    }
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

fn point(r: &mut Reader<'_>) -> Result<(i32, i32)> {
    Ok((r.word()? as i16 as i32, r.word()? as i16 as i32))
}

fn decode_flx(raw: &[u8], base: &Palette) -> Result<Sprite> {
    let mut track = Flx::open(raw)?;
    let area = track.width * track.height;
    let mut image = Frame {
        pixels: vec![0; area],
        palette: Some(Box::new(*base)),
        mask: Vec::new(),
        opacity: 255,
        anchor: None,
    };
    let mut frames = Vec::with_capacity(track.count);
    for _ in 0..track.count {
        track.next(|opcode, mut data| {
            match opcode {
                0 | 4 => runs(data, &mut image.pixels, opcode == 4)?,
                8 => image.pixels.copy_from_slice(data.take(area)?),
                9 => palette_ranges(data, image.palette.as_mut().unwrap())?,
                11 if !data.0.is_empty() => {
                    data.byte()?;
                    image.anchor = Some(point(&mut data)?);
                }
                13 => image.opacity = data.byte()?,
                14 | 15 => {
                    image.mask.resize(area, 0);
                    runs(data, &mut image.mask, opcode == 15)?;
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
        frames,
        duration: track.duration,
        color_key: track.key,
    })
}

pub(super) fn metadata(class: u32, raw: &[u8]) -> Result<Option<LevelAsset>> {
    let mut frames = Vec::new();
    let (width, height) = match class {
        FLX => {
            let mut track = Flx::open(raw)?;
            let frame_time =
                move |i: usize| (i as u64 * track.duration as u64 / track.count as u64) as u32;
            for i in 0..track.count {
                let mut frame = LevelFrame {
                    duration_ms: frame_time(i + 1) - frame_time(i),
                    markers: Vec::new(),
                    offset: (0, 0),
                };
                track.next(|opcode, mut data| {
                    match opcode {
                        10 => frame.offset = point(&mut data)?,
                        12 => frame.markers.push(data.word()?),
                        _ => {}
                    }
                    Ok(())
                })?;
                frames.push(frame);
            }
            (track.width, track.height)
        }
        BITMAP | FONT => dimensions(&mut Reader(raw))?,
        BMP | JPEG => {
            let (w, h) = image::io::Reader::new(std::io::Cursor::new(raw))
                .with_guessed_format()?
                .into_dimensions()?;
            (w as usize, h as usize)
        }
        _ => return Ok(None),
    };
    Ok(Some(LevelAsset {
        width: width as i32,
        height: height as i32,
        frames,
    }))
}
