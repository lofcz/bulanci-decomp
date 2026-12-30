use super::{atlas, descriptor, image};
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::{content, map::Map};
use wgpu as gpu;

struct Layer {
    key: String,
    view: gpu::TextureView,
}

impl Layer {
    fn new(device: &gpu::Device, queue: &gpu::Queue, key: &str, cutouts: bool) -> Self {
        let surface = if key.is_empty() {
            None
        } else {
            match Sheet::load(key, device.limits().max_texture_dimension_2d, cutouts) {
                Ok(sheet) => Some(sheet),
                Err(error) => {
                    eprintln!("Arena artwork {key}: {error}");
                    None
                }
            }
        };
        let sheet = surface.unwrap_or_else(|| Sheet::new(vec![255; 4], 1, 1, 0));
        let mut desc = descriptor(
            "Painted scenery and surface relief",
            sheet.width,
            sheet.height,
            gpu::TextureFormat::Rgba8Unorm,
            gpu::TextureUsages::TEXTURE_BINDING,
        );
        desc.size.depth_or_array_layers = 2;
        desc.mip_level_count = sheet.levels + 1;
        Self {
            key: key.to_owned(),
            view: image(device, queue, &desc, &sheet.pixels),
        }
    }
}

pub(in super::super) struct Artwork {
    ground: Layer,
    cutouts: Layer,
}

impl Artwork {
    pub fn new(device: &gpu::Device, queue: &gpu::Queue, map: &Map) -> Self {
        Self {
            ground: Layer::new(device, queue, &map.ground_texture, false),
            cutouts: Layer::new(device, queue, &map.atlas, true),
        }
    }

    pub fn matches(&self, map: &Map) -> bool {
        self.ground.key == map.ground_texture && self.cutouts.key == map.atlas
    }

    pub fn ground(&self) -> &gpu::TextureView {
        &self.ground.view
    }

    pub fn cutouts(&self) -> &gpu::TextureView {
        &self.cutouts.view
    }
}

struct Sheet {
    pixels: Vec<u8>,
    width: u32,
    height: u32,
    levels: u32,
}

impl Sheet {
    fn load(key: &str, limit: u32, cutouts: bool) -> Result<Self> {
        let data = content::read(key).context("missing texture")?;
        let source = image::codecs::png::PngDecoder::new(std::io::Cursor::new(data))?;
        let (width, height) = image::ImageDecoder::dimensions(&source);
        ensure!(
            width <= limit && height <= limit,
            "texture exceeds GPU size limit"
        );
        let pixels = image::DynamicImage::from_decoder(source)?
            .into_rgba8()
            .into_raw();
        let levels = width.min(height).ilog2().min(if cutouts { 2 } else { 6 });
        Ok(Self::new(pixels, width, height, levels))
    }

    fn new(mut pixels: Vec<u8>, width: u32, height: u32, levels: u32) -> Self {
        let w = width as usize;
        let h = height as usize;
        let luma: Vec<i32> = pixels
            .chunks_exact(4)
            .map(|p| (i32::from(p[0]) * 54 + i32::from(p[1]) * 183 + i32::from(p[2]) * 19) >> 8)
            .collect();
        let mut relief = Vec::with_capacity(pixels.len());
        for (i, p) in pixels.chunks_exact(4).enumerate() {
            if p[3] == 0 {
                relief.extend_from_slice(&[128, 128, 128, 0]);
                continue;
            }
            let sample = |neighbor: usize| {
                (luma[neighbor] - luma[i]) * i32::from(pixels[neighbor * 4 + 3]) / 255
            };
            let x = i % w;
            let y = i / w;
            let left = if x > 0 { sample(i - 1) } else { 0 };
            let right = if x + 1 < w { sample(i + 1) } else { 0 };
            let top = if y > 0 { sample(i - w) } else { 0 };
            let bottom = if y + 1 < h { sample(i + w) } else { 0 };
            let pack = |v: i32| (v + 128).clamp(0, 255) as u8;
            relief.extend_from_slice(&[
                pack(left - right),
                pack(top - bottom),
                pack((left + right + top + bottom) / 2),
                p[3],
            ]);
        }
        for texel in pixels.chunks_exact_mut(4) {
            let a = u16::from(texel[3]);
            if a < 255 {
                for channel in &mut texel[..3] {
                    *channel = ((u16::from(*channel) * a + 127) / 255) as u8;
                }
            }
        }
        pixels.reserve(pixels.len() * 5 / 3);
        atlas::downsample(&mut pixels, w, h, levels);
        pixels.extend(relief);
        atlas::downsample(&mut pixels, w, h, levels);
        Self {
            pixels,
            width,
            height,
            levels,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relief_follows_painted_edges_but_ignores_rgb_outside_the_silhouette() {
        let mut row = vec![255; 20];
        row[..4].copy_from_slice(&[0; 4]);
        row[8..11].fill(0);
        let sheet = Sheet::new(row, 5, 1, 0);
        let relief = &sheet.pixels[20..];
        assert_eq!(&relief[..4], &[128, 128, 128, 0]);
        assert!(relief[4] > 128);
        assert!(relief[8 + 2] > 128);
        assert!(relief[12] < 128);
        assert_eq!(&relief[16..], &[128, 128, 128, 255]);
    }

    #[test]
    fn odd_sheets_have_contiguous_premultiplied_color_and_relief_pyramids() {
        let sheet = Sheet::new([36, 96, 164, 128].repeat(9 * 7), 9, 7, 2);
        let bytes = (9 * 7 + 4 * 3 + 2) * 4;
        assert_eq!(sheet.pixels.len(), 2 * bytes);
        assert_eq!(&sheet.pixels[..bytes], &[18, 48, 82, 128].repeat(bytes / 4));
        assert_eq!(&sheet.pixels[bytes..], &[128; 4].repeat(bytes / 4));
    }
}
