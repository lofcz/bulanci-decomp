use super::SpriteOptions;
use anyhow::{bail, ensure, Context, Result};
use bulanci_core::eap::{
    image::{dimensions, point, Flx, BITMAP, BMP, FLX, FONT, JPEG},
    Archive, Reader,
};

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
    pub pixels: Vec<u8>,
    palette: Option<Box<Palette>>,
    mask: Vec<u8>,
    pub opacity: u8,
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
    pub fn rgba(
        &self,
        frame: usize,
        options: SpriteOptions,
        mask: Option<&[u8]>,
    ) -> Result<Vec<u8>> {
        let image = &self.frames[frame];
        let mask = mask.unwrap_or(&image.mask);
        let opacity = if options.override_opacity {
            u8::MAX
        } else {
            image.opacity
        };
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
                    .saturating_sub(255 - opacity)
            };
            output.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
        };
        if let Some(base) = &image.palette {
            let replacement = options.color.map(|id| tinted(base, id));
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
                let (w, h) = image::io::Reader::new(std::io::Cursor::new(raw))
                    .with_guessed_format()?
                    .into_dimensions()?;
                ensure!(
                    w > 0 && h > 0 && u64::from(w) * u64::from(h) <= 16_777_216,
                    "invalid image dimensions"
                );
                let rgb = if class == JPEG {
                    super::jpeg::decode(raw)?
                } else {
                    image::load_from_memory(raw)?.into_rgb8()
                };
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
                8 => image
                    .pixels
                    .get_mut(..data.0.len())
                    .context("FLX copy outside image")?
                    .copy_from_slice(data.0),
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
    assert_eq!(sprite.frames[0].pixels, [1, 2, 3]);
    assert_eq!(sprite.frames[1].pixels, [7, 2, 3]);
    assert!(decode(&[7, 8, 9, 10]).is_err());
    Ok(())
}
