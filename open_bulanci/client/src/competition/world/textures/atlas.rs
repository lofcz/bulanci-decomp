use super::image;
use crate::gfx::{Rect, Texture};
use wgpu as gpu;

const RELIEF_MIPS: u32 = 3;
const PADDING: u32 = 1 << (RELIEF_MIPS - 1);

pub(super) fn downsample(pixels: &mut Vec<u8>, mut w: usize, mut h: usize, levels: u32) {
    for _ in 0..levels {
        let start = pixels.len() - w * h * 4;
        let stride = w * 4;
        for y in 0..h / 2 {
            for x in 0..w / 2 {
                let i = start + y * 2 * stride + x * 8;
                for j in i..i + 4 {
                    let top = u16::from(pixels[j]) + u16::from(pixels[j + 4]);
                    let bottom = u16::from(pixels[j + stride]) + u16::from(pixels[j + stride + 4]);
                    pixels.push(((top + bottom + 2) / 4) as u8);
                }
            }
        }
        w /= 2;
        h /= 2;
    }
}

pub(super) fn upload(
    device: &gpu::Device,
    queue: &gpu::Queue,
    mut desc: gpu::TextureDescriptor<'_>,
    sheet: &Texture,
) -> gpu::TextureView {
    let w = sheet.width();
    let h = sheet.height();
    let levels = RELIEF_MIPS.min((w | h).trailing_zeros());
    let mut bytes = Vec::with_capacity(sheet.0.rgba.len() * 4 / 3);
    bytes.extend_from_slice(&sheet.0.rgba);
    for texel in bytes.chunks_exact_mut(4) {
        let alpha = u16::from(texel[3]);
        for channel in &mut texel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    downsample(&mut bytes, w as usize, h as usize, levels);
    desc.mip_level_count = levels + 1;
    image(device, queue, &desc, &bytes)
}

pub(super) fn bounds(sheet: &Texture, source: Rect) -> Option<Rect> {
    if [source.x, source.y, source.width, source.height]
        .iter()
        .any(|v| *v < 0. || v.fract() != 0.)
        || source.x + source.width > sheet.width() as f32
        || source.y + source.height > sheet.height() as f32
    {
        return Some(source);
    }
    let (left, top) = (source.x as u32, source.y as u32);
    let (w, h) = (source.width as u32, source.height as u32);
    let (mut x0, mut x1, mut y0, mut y1) = (w, 0, h, 0);
    for y in 0..h {
        let start = (((top + y) * sheet.width() + left) * 4) as usize;
        let row = sheet.0.rgba[start..start + w as usize * 4].chunks_exact(4);
        if let Some(first) = row.clone().position(|p| p[3] != 0) {
            let last = row.rev().position(|p| p[3] != 0).unwrap();
            x0 = x0.min(first as u32);
            x1 = x1.max(w - last as u32);
            y0 = y0.min(y);
            y1 = y + 1;
        }
    }
    if x0 >= x1 {
        return None;
    }
    x0 = x0.saturating_sub(PADDING);
    x1 = (x1 + PADDING).min(w);
    y0 = y0.saturating_sub(PADDING);
    y1 = (y1 + PADDING).min(h);
    Some(Rect::new(
        (left + x0) as f32,
        (top + y0) as f32,
        (x1 - x0) as f32,
        (y1 - y0) as f32,
    ))
}

pub(super) fn placement(screen: Rect, source: Rect, bounds: Rect) -> Rect {
    let a = screen.width / source.width;
    let b = screen.height / source.height;
    Rect::new(
        screen.x + (bounds.x - source.x) * a,
        screen.y + (bounds.y - source.y) * b,
        bounds.width * a,
        bounds.height * b,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_frame_is_skipped_and_tight_bounds_keep_mirrored_pivots() {
        let mut pixels = vec![0; 128 * 64 * 4];
        pixels[(32 * 128 + 100) * 4 + 3] = 255;
        let sheet = Texture::from_rgba(128, 64, pixels).unwrap();
        assert_eq!(bounds(&sheet, Rect::new(0., 0., 64., 64.)), None);
        let source = Rect::new(64., 0., 64., 64.);
        let ink = bounds(&sheet, source).unwrap();
        let dst = Rect::new(250., 10., -192., 32.);
        let p = placement(dst, source, ink);
        assert!(p.width.abs() < dst.width.abs());
        assert_eq!(p.x + (100. - ink.x) * -3., 250. - (100. - 64.) * 3.);
        assert_eq!(p.y + (32. - ink.y) * 0.5, 26.);
    }

    #[test]
    fn levels_are_contiguous_across_non_square_sheets() {
        let mut pixels = Vec::new();
        for _ in 0..4 {
            pixels.extend([80, 20, 10, 255].repeat(4));
            pixels.extend([160, 40, 20, 255].repeat(4));
        }
        let offset = pixels.len();
        downsample(&mut pixels, 8, 4, 2);
        assert_eq!(pixels.len() - offset, (4 * 2 + 2) * 4);
        assert_eq!(
            &pixels[pixels.len() - 8..],
            &[80, 20, 10, 255, 160, 40, 20, 255]
        );
    }
}
