use anyhow::{bail, ensure, Context, Result};
use bulanci_core::eap::Reader;

const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

fn word(r: &mut Reader<'_>) -> Result<usize> {
    Ok(u16::from_be_bytes(r.take(2)?.try_into().unwrap()) as usize)
}

fn marker(r: &mut Reader<'_>) -> Result<u8> {
    ensure!(r.byte()? == 0xff, "invalid JPEG marker");
    loop {
        let value = r.byte()?;
        if value != 0xff {
            return Ok(value);
        }
    }
}

struct Bits<'a> {
    stream: Reader<'a>,
    buffer: u32,
    left: u8,
}

impl Bits<'_> {
    fn get(&mut self, n: u8) -> Result<u32> {
        while self.left < n {
            let b = self.stream.byte()?;
            if b == 0xff {
                ensure!(self.stream.byte()? == 0, "unexpected JPEG marker");
            }
            self.buffer = (self.buffer << 8) | b as u32;
            self.left += 8;
        }
        self.left -= n;
        Ok((self.buffer >> self.left) & ((1 << n) - 1))
    }

    fn signed(&mut self, n: u8) -> Result<i32> {
        if n == 0 {
            return Ok(0);
        }
        let bits = self.get(n)? as i32;
        Ok(if bits < 1 << (n - 1) {
            bits + 1 - (1 << n)
        } else {
            bits
        })
    }
}

#[derive(Default)]
struct Huffman<'a> {
    sizes: &'a [u8],
    symbols: &'a [u8],
}

impl Huffman<'_> {
    fn symbol(&self, bits: &mut Bits<'_>) -> Result<u8> {
        let mut code = 0;
        let mut base = 0;
        for &count in self.sizes {
            code = code * 2 + bits.get(1)? as usize;
            if code < count as usize {
                return Ok(self.symbols[base + code]);
            }
            code -= count as usize;
            base += count as usize;
        }
        bail!("invalid JPEG Huffman code")
    }
}

fn scaled_quantizers(quant: &[u8]) -> [i64; 64] {
    let factor = |i: usize| {
        if i == 0 {
            1.0
        } else {
            std::f64::consts::SQRT_2 * (std::f64::consts::PI * i as f64 / 16.0).cos()
        }
    };
    let scales: [f64; 8] = std::array::from_fn(factor);
    std::array::from_fn(|i| {
        let frequency = ZIGZAG[i];
        let scale = (16384.0 * scales[frequency / 8] * scales[frequency % 8]).round() as i64;
        (quant[i] as i64 * scale + 2048) >> 12
    })
}

fn inverse([dc, a, b, c, d, e, f, g]: [i64; 8]) -> [i64; 8] {
    if a | b | c | d | e | f | g == 0 {
        return [dc; 8];
    }
    let sum = b + f;
    let diff = ((b - f) * 362 >> 8) - sum;
    let even = [dc + d + sum, dc - d + diff, dc - d - diff, dc + d - sum];
    let outer = a + g;
    let inner = c + e;
    let rotation = (e - c + a - g) * 473 >> 8;
    let first = outer + inner;
    let second = ((e - c) * -669 >> 8) + rotation - first;
    let third = ((outer - inner) * 362 >> 8) - second;
    let fourth = rotation - ((a - g) * 277 >> 8) - third;
    let odd = [first, second, third, fourth];
    let mut result = [0; 8];
    for i in 0..4 {
        result[i] = even[i] + odd[i];
        result[7 - i] = even[i] - odd[i];
    }
    result
}

#[derive(Default)]
struct Component {
    samples: Vec<u8>,
    stride: usize,
    predictor: i32,
    blocks: Vec<[i16; 64]>,
    next: usize,
    quant: usize,
    dc: usize,
    ac: usize,
}

#[derive(Default)]
struct Tables<'a> {
    quant: [Option<[i64; 64]>; 4],
    dc: [Huffman<'a>; 4],
    ac: [Huffman<'a>; 4],
}

impl Component {
    fn decode(
        &mut self,
        bits: &mut Bits<'_>,
        tables: &Tables<'_>,
        index: usize,
        end: usize,
        skip: &mut usize,
    ) -> Result<()> {
        let block = &mut self.blocks[index];
        if self.next == 0 {
            let n = tables.dc[self.dc].symbol(bits)?;
            ensure!(n <= 11, "invalid JPEG DC coefficient");
            self.predictor += bits.signed(n)?;
            block[0] = self.predictor.try_into().context("JPEG DC overflow")?;
        }
        let mut k = self.next.max(1);
        if *skip > 0 {
            *skip -= 1;
            return Ok(());
        }
        while k <= end {
            let symbol = tables.ac[self.ac].symbol(bits)?;
            let zeros = symbol >> 4;
            let n = symbol & 15;
            if n == 0 {
                if zeros == 15 {
                    k += 16;
                    continue;
                }
                *skip = ((1 << zeros) - 1) + bits.get(zeros)? as usize;
                break;
            }
            k += zeros as usize;
            ensure!(k <= end && n <= 10, "invalid JPEG AC coefficient");
            block[k] = bits.signed(n)? as i16;
            k += 1;
        }
        Ok(())
    }

    fn finish(&mut self, tables: &Tables<'_>) -> Result<()> {
        ensure!(self.next > 0, "missing JPEG component");
        let quant = tables.quant[self.quant]
            .as_ref()
            .context("missing JPEG quantization table")?;
        self.samples = vec![0; self.blocks.len() * 64];
        for (index, coefficients) in std::mem::take(&mut self.blocks).into_iter().enumerate() {
            let x = index % (self.stride / 8);
            let y = index / (self.stride / 8);
            let mut block = [0; 64];
            for i in 0..64 {
                block[ZIGZAG[i]] = i64::from(coefficients[i]) * quant[i];
            }
            let mut rows = [[0; 8]; 8];
            for i in 0..8 {
                let column = inverse(std::array::from_fn(|j| block[8 * j + i]));
                for j in 0..8 {
                    rows[j][i] = column[j];
                }
            }
            for (i, row) in rows.into_iter().enumerate() {
                let start = (y * 8 + i) * self.stride + x * 8;
                let pixels = inverse(row).map(|p| (128 + (p >> 5)).clamp(0, 255) as u8);
                self.samples[start..start + 8].copy_from_slice(&pixels);
            }
        }
        Ok(())
    }

    fn sample(&self, x: usize, y: usize) -> i32 {
        self.samples[y * self.stride + x] as i32
    }

    fn chroma(&self, x: usize, y: usize, w: usize, h: usize, sx: usize, sy: usize) -> i32 {
        let cx = x / sx;
        let cy = y / sy;
        let value = self.sample(cx, cy);
        if sx == 1 || w <= 4 {
            return value - 128;
        }
        let neighbor = |i: usize, limit: usize| {
            if i % 2 == 0 {
                (i / 2).saturating_sub(1)
            } else {
                (i / 2 + 1).min((limit - 1) / 2)
            }
        };
        let other_x = neighbor(x, w);
        let side = self.sample(other_x, cy);
        if sy == 1 {
            return ((3 * value + side + 1 + (x & 1) as i32) >> 2) - 128;
        }
        let other_y = neighbor(y, h);
        let vertical = self.sample(cx, other_y);
        let diagonal = self.sample(other_x, other_y);
        ((9 * value + 3 * (side + vertical) + diagonal + 8 - (x & 1) as i32) >> 4) - 128
    }
}

struct Frame {
    width: usize,
    height: usize,
    sx: usize,
    sy: usize,
    channels: [Component; 3],
}

impl Frame {
    fn open(mut header: Reader<'_>) -> Result<Self> {
        ensure!(header.byte()? == 8, "invalid JPEG precision");
        let height = word(&mut header)?;
        let width = word(&mut header)?;
        ensure!(
            width > 0 && height > 0 && width * height <= 16_777_216,
            "invalid JPEG dimensions"
        );
        ensure!(header.byte()? == 3, "invalid JPEG components");
        let mut channels: [Component; 3] = Default::default();
        let (mut sx, mut sy) = (1, 1);
        for (i, c) in channels.iter_mut().enumerate() {
            ensure!(header.byte()? as usize == i + 1, "unexpected JPEG channel");
            let sampling = header.byte()?;
            if i == 0 {
                ensure!(
                    matches!(sampling, 0x11 | 0x21 | 0x22),
                    "unsupported JPEG sampling"
                );
                sx = (sampling >> 4) as usize;
                sy = (sampling & 15) as usize;
            } else {
                ensure!(sampling == 0x11, "unsupported JPEG chroma sampling");
            }
            c.quant = header.byte()? as usize;
            ensure!(c.quant < 4, "invalid JPEG quantization selector");
            let cols = width.div_ceil(8 * sx) * if i == 0 { sx } else { 1 };
            let rows = height.div_ceil(8 * sy) * if i == 0 { sy } else { 1 };
            c.stride = cols * 8;
            c.blocks = vec![[0; 64]; cols * rows];
        }
        Ok(Self {
            width,
            height,
            sx,
            sy,
            channels,
        })
    }

    fn scan(
        &mut self,
        stream: &mut Reader<'_>,
        mut selectors: Reader<'_>,
        tables: &Tables<'_>,
        interval: usize,
    ) -> Result<()> {
        let count = selectors.byte()? as usize;
        ensure!(count == 1 || count == 3, "invalid JPEG scan components");
        let mut indices = [0; 3];
        for (i, channel) in indices[..count].iter_mut().enumerate() {
            let id = selectors.byte()?;
            ensure!(
                (1..=3).contains(&id) && (count == 1 || id as usize == i + 1),
                "unexpected JPEG scan channel"
            );
            *channel = id as usize - 1;
            let c = &mut self.channels[*channel];
            let pair = selectors.byte()?;
            c.dc = (pair >> 4) as usize;
            c.ac = (pair & 15) as usize;
            ensure!(c.dc < 4 && c.ac < 4, "invalid JPEG Huffman selector");
            c.predictor = 0;
        }
        let start = selectors.byte()? as usize;
        let end = selectors.byte()? as usize;
        ensure!(
            start <= end && end < 64 && selectors.byte()? == 0,
            "invalid JPEG frequency range"
        );
        let indices = &indices[..count];
        ensure!(
            indices.iter().all(|&i| self.channels[i].next == start),
            "unordered JPEG scan"
        );
        let mut bits = Bits {
            stream: *stream,
            buffer: 0,
            left: 0,
        };
        let individual_luma = count == 1 && indices[0] == 0;
        let cols = self
            .width
            .div_ceil(if individual_luma { 8 } else { 8 * self.sx });
        let rows = self
            .height
            .div_ceil(if individual_luma { 8 } else { 8 * self.sy });
        let mut skip = 0;
        let mut mcu = 0;
        for row in 0..rows {
            for col in 0..cols {
                if interval != 0 && mcu > 0 && mcu % interval == 0 {
                    bits.left = 0;
                    let restart = marker(&mut bits.stream)?;
                    ensure!(matches!(restart, 0xd0..=0xd7), "missing JPEG restart");
                    skip = 0;
                    for c in &mut self.channels {
                        c.predictor = 0;
                    }
                }
                for &i in indices {
                    let (dx, dy) = if i == 0 && count > 1 {
                        (self.sx, self.sy)
                    } else {
                        (1, 1)
                    };
                    let c = &mut self.channels[i];
                    for y in 0..dy {
                        for x in 0..dx {
                            let index = (row * dy + y) * (c.stride / 8) + col * dx + x;
                            c.decode(&mut bits, tables, index, end, &mut skip)?;
                        }
                    }
                }
                mcu += 1;
            }
        }
        for &i in indices {
            self.channels[i].next = end + 1;
        }
        *stream = bits.stream;
        Ok(())
    }

    fn finish(self, tables: &Tables<'_>) -> Result<image::RgbImage> {
        let Self {
            width: w,
            height: h,
            sx,
            sy,
            mut channels,
        } = self;
        for channel in &mut channels {
            channel.finish(tables)?;
        }
        let mut rgb = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let luma = channels[0].sample(x, y);
                let cb = channels[1].chroma(x, y, w, h, sx, sy);
                let cr = channels[2].chroma(x, y, w, h, sx, sy);
                let convert = |v: i32| (luma + ((v + 32768) >> 16)).clamp(0, 255) as u8;
                rgb.extend_from_slice(&[
                    convert(91881 * cr),
                    convert(-22554 * cb - 46802 * cr),
                    convert(116130 * cb),
                ]);
            }
        }
        image::RgbImage::from_raw(w as u32, h as u32, rgb).context("invalid JPEG output")
    }
}

pub(super) fn decode(bytes: &[u8]) -> Result<image::RgbImage> {
    let mut input = Reader(bytes);
    ensure!(marker(&mut input)? == 0xd8, "invalid JPEG signature");
    let mut frame: Option<Frame> = None;
    let mut tables = Tables::default();
    let mut interval = 0;
    loop {
        let code = marker(&mut input)?;
        if code == 0xd9 {
            return frame.context("missing JPEG frame")?.finish(&tables);
        }
        let length = word(&mut input)?;
        ensure!(length >= 2, "invalid JPEG segment length");
        let mut segment = Reader(input.take(length - 2)?);
        match code {
            0xc0 | 0xc2 => {
                ensure!(frame.is_none(), "repeated JPEG frame");
                frame = Some(Frame::open(segment)?);
            }
            0xc4 => {
                while !segment.0.is_empty() {
                    let selector = segment.byte()?;
                    let index = (selector & 15) as usize;
                    ensure!(selector & 0xec == 0, "invalid JPEG Huffman selector");
                    let sizes = segment.take(16)?;
                    let count = sizes.iter().map(|&n| n as usize).sum();
                    ensure!(count <= 256, "oversized JPEG Huffman table");
                    let table = Huffman {
                        sizes,
                        symbols: segment.take(count)?,
                    };
                    if selector >= 16 {
                        tables.ac[index] = table;
                    } else {
                        tables.dc[index] = table;
                    }
                }
            }
            0xdb => {
                while !segment.0.is_empty() {
                    let index = segment.byte()? as usize;
                    ensure!(index < 4, "invalid JPEG quantization selector");
                    tables.quant[index] = Some(scaled_quantizers(segment.take(64)?));
                }
            }
            0xdd => interval = word(&mut segment)?,
            0xda => {
                if segment.0.last().is_some_and(|&n| n != 0) {
                    ensure!(frame.is_some(), "missing JPEG frame");
                    drop(frame);
                    return Ok(image::load_from_memory(bytes)?.into_rgb8());
                }
                let frame = frame.as_mut().context("missing JPEG frame")?;
                frame.scan(&mut input, segment, &tables, interval)?;
            }
            0xe0..=0xef | 0xfe => {}
            _ => bail!("unsupported JPEG marker {code:#x}"),
        }
    }
}
