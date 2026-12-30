use super::Reader;
use crate::levels::{LevelAsset, LevelFrame};
use anyhow::{bail, ensure, Result};

pub const FLX: u32 = 52;
pub const BITMAP: u32 = 28;
pub const FONT: u32 = 54;
pub const JPEG: u32 = 21;
pub const BMP: u32 = 22;
/// Extended Bulánci: full background of a map larger than the screen (see
/// [`super::extension`]). It is an ordinary JPEG under a class the retail game skips.
pub const LARGE_JPEG: u32 = 9002;

pub fn is_image(class: u32) -> bool {
    matches!(class, FLX | BITMAP | FONT | JPEG | BMP | LARGE_JPEG)
}

pub(super) fn header_size(class: u32) -> Option<usize> {
    match class {
        BITMAP | FONT => Some(8),
        BMP => Some(14 + 12),
        _ => None,
    }
}

pub fn dimensions(reader: &mut Reader<'_>) -> Result<(usize, usize)> {
    let width = reader.dword()? as usize;
    let height = reader.dword()? as usize;
    ensure!(
        (1..=8192).contains(&width) && (1..=8192).contains(&height) && width * height <= 16_777_216,
        "invalid sprite dimensions {width}x{height}"
    );
    Ok((width, height))
}

pub struct Flx<'a> {
    pub width: usize,
    pub height: usize,
    pub count: usize,
    pub duration: u32,
    pub key: u32,
    reader: Reader<'a>,
}

impl<'a> Flx<'a> {
    pub fn open(raw: &'a [u8]) -> Result<Self> {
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
            count > 0
                && count <= 65536
                && count <= (size - 36) / 5
                && width * height <= 64 * 1024 * 1024 / count,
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

    fn read_cues(&mut self, duration_ms: u32) -> Result<LevelFrame> {
        const MOVE: u8 = 10;
        const FRAME_MARKER: u8 = 12;
        let mut frame = LevelFrame {
            duration_ms,
            ..LevelFrame::default()
        };
        self.next(|opcode, mut data| {
            match opcode {
                MOVE => {
                    let (dx, dy) = point(&mut data)?;
                    frame.offset.0 += dx;
                    frame.offset.1 += dy;
                }
                FRAME_MARKER => frame.markers.push(data.word()?),
                _ => {}
            }
            Ok(())
        })?;
        Ok(frame)
    }

    pub fn next(&mut self, mut visit: impl FnMut(u8, Reader<'_>) -> Result<()>) -> Result<()> {
        let (chunks, mut frame) = self.reader.chunk()?;
        for _ in 0..chunks {
            let (opcode, data) = frame.chunk()?;
            visit(opcode, data)?;
        }
        Ok(())
    }
}

pub fn point(r: &mut Reader<'_>) -> Result<(i32, i32)> {
    Ok((r.word()? as i16 as i32, r.word()? as i16 as i32))
}

fn bitmap_size(bytes: &[u8]) -> Result<(usize, usize)> {
    let mut r = Reader(bytes);
    ensure!(r.take(2)? == b"BM", "invalid BMP signature");
    r.take(12)?;
    match r.dword()? {
        12 => Ok((r.word()? as usize, r.word()? as usize)),
        size if size >= 40 => Ok((
            r.dword()? as usize,
            (r.dword()? as i32).unsigned_abs() as usize,
        )),
        _ => bail!("unsupported BMP header"),
    }
}

pub(crate) fn jpeg_size(bytes: &[u8]) -> Result<(usize, usize)> {
    fn big_word(r: &mut Reader<'_>) -> Result<usize> {
        Ok(u16::from_be_bytes(r.take(2)?.try_into().unwrap()) as usize)
    }
    let mut r = Reader(bytes);
    ensure!(big_word(&mut r)? == 0xffd8, "invalid JPEG signature");
    loop {
        ensure!(r.byte()? == 0xff, "invalid JPEG marker");
        let mut marker = r.byte()?;
        while marker == 0xff {
            marker = r.byte()?;
        }
        match marker {
            0xd9 | 0xda => bail!("missing JPEG frame header"),
            0x01 | 0xd0..=0xd7 => continue,
            _ => {}
        }
        let length = big_word(&mut r)?;
        ensure!(length >= 2, "invalid JPEG segment");
        let mut segment = Reader(r.take(length - 2)?);
        if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            segment.byte()?;
            let height = big_word(&mut segment)?;
            let width = big_word(&mut segment)?;
            return Ok((width, height));
        }
    }
}

pub(super) fn metadata(class: u32, raw: &[u8]) -> Result<Option<LevelAsset>> {
    let mut frames = Vec::new();
    let (width, height) = match class {
        FLX => {
            let mut track = Flx::open(raw)?;
            let frame_time =
                move |i: usize| (i as u64 * track.duration as u64 / track.count as u64) as u32;
            for i in 0..track.count {
                frames.push(track.read_cues(frame_time(i + 1) - frame_time(i))?);
            }
            if !track.reader.0.is_empty() {
                let loop_frame = track.read_cues(frames[0].duration_ms)?;
                frames[0] = loop_frame;
            }
            (track.width, track.height)
        }
        BITMAP | FONT => dimensions(&mut Reader(raw))?,
        BMP => bitmap_size(raw)?,
        JPEG | LARGE_JPEG => jpeg_size(raw)?,
        _ => return Ok(None),
    };
    ensure!(
        (1..=32768).contains(&width)
            && (1..=32768).contains(&height)
            && width * height <= 16_777_216,
        "invalid image dimensions"
    );
    Ok(Some(LevelAsset {
        width: width as i32,
        height: height as i32,
        frames,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_flx_frame_headers_are_rejected_before_decode() {
        let data: Vec<_> = [36u32, 0, 0, 0, 4096, 4096, 3, 400, 4]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        assert!(Flx::open(&data).is_err());
    }

    #[test]
    fn image_metadata_obeys_the_decoded_pixel_limit() {
        let mut bmp = b"BM".to_vec();
        bmp.extend([0; 12]);
        bmp.extend(40u32.to_le_bytes());
        bmp.extend(8192u32.to_le_bytes());
        bmp.extend(8192u32.to_le_bytes());
        assert!(metadata(BMP, &bmp).is_err());
        let jpeg = [0xff, 0xd8, 0xff, 0xc0, 0, 7, 8, 32, 0, 32, 0];
        assert!(metadata(JPEG, &jpeg).is_err());
    }
}
