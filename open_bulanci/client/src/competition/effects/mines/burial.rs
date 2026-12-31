use super::{Rect, Result, Texture};
use bulanci_core::Mine;

const COLUMNS: u32 = 4;
const ROWS: u32 = (Mine::BURIAL_FRAMES as u32).div_ceil(COLUMNS);

#[derive(Clone)]
pub(super) struct Burial {
    pub color: Texture,
    pub normals: Texture,
    pub relief: Texture,
    side: u32,
}

impl Burial {
    pub fn from_payload(color: &Texture, normals: &Texture, relief: &Texture) -> Result<Self> {
        let source = super::atlas(4, 0);
        let side = (source.width as u32).min(192);
        let width = COLUMNS * side;
        let height = ROWS * side;
        let bytes = (width * height * 4) as usize;
        let mut pigment = vec![0; bytes];
        let mut lighting = vec![0; bytes];
        let mut depth = vec![0; bytes];
        for f in 0..Mine::BURIAL_FRAMES {
            let frame = u32::from(f);
            let progress = f32::from(f) / f32::from(Mine::BURIAL_FRAMES - 1);
            let origin = side * (frame % COLUMNS + frame / COLUMNS * width);
            let scale = source.width / side as f32;
            for x in 0..side {
                let col = (source.x + (x as f32 + 0.5) * scale) as u32;
                let axis = (x as f32 + 0.5) / side as f32 - 0.5;
                let ripple = (axis * 66.).sin() * 0.012 + (axis * 189.).sin() * 0.009;
                let crest = 0.68 - progress * (0.219 + 1.07 * axis * axis - ripple);
                for y in 0..side {
                    let row = (source.y + (y as f32 + 0.5) * scale) as u32;
                    let src = ((col + row * color.width()) * 4) as usize;
                    let dst = ((origin + x + width * y) * 4) as usize;
                    let sy = (y as f32 + 0.5) / side as f32;
                    let soil = (sy - crest) * side as f32;
                    let mut paint: [u8; 4] = color.rgba()[src..src + 4].try_into().unwrap();
                    let mut normal: [u8; 4] = normals.rgba()[src..src + 4].try_into().unwrap();
                    let mut material: [u8; 4] = relief.rgba()[src..src + 4].try_into().unwrap();
                    if f > 0 && soil >= -2. && paint[3] > 0 {
                        let amount = (soil + 2.).clamp(0., 1.);
                        let shade =
                            (0.50 + (axis * 141.).sin() * 0.19 + soil.max(0.) * 0.14).clamp(0., 1.);
                        let alpha = (4. - soil).clamp(0., 1.);
                        for value in &mut paint[..3] {
                            *value = (*value as f32 * (1. - amount) + shade * 255. * amount) as u8;
                        }
                        material[1] = (amount * 255.) as u8;
                        material[2] = (f32::from(material[2]) * (1. - amount)) as u8;
                        for image in [&mut paint, &mut normal, &mut material] {
                            image[3] = (f32::from(image[3]) * alpha) as u8;
                        }
                    }
                    pigment[dst..dst + 4].copy_from_slice(&paint);
                    lighting[dst..dst + 4].copy_from_slice(&normal);
                    depth[dst..dst + 4].copy_from_slice(&material);
                }
            }
        }
        Ok(Self {
            color: Texture::from_rgba(width, height, pigment)?,
            normals: Texture::from_rgba(width, height, lighting)?,
            relief: Texture::from_rgba(width, height, depth)?,
            side,
        })
    }

    pub fn cell(&self, frame: u8) -> Rect {
        let i = u32::from(frame);
        let side = self.side as f32;
        Rect::new(
            (i % COLUMNS) as f32 * side,
            (i / COLUMNS) as f32 * side,
            side,
            side,
        )
    }
}
