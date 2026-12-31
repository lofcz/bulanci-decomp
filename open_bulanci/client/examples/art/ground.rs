use bulanci_core::arena::map::Material;
use image::RgbaImage;

pub fn ground(image: &RgbaImage) -> Material {
    let (width, height) = image.dimensions();
    let mut grass = 0;
    let mut samples = 0;
    for top in (0..height.saturating_sub(1)).step_by(32) {
        for left in (0..width.saturating_sub(1)).step_by(32) {
            let mut vegetation = 0;
            let mut patches = 0u16;
            let mut count = 0;
            for y in (top..(top + 32).min(height - 1)).step_by(4) {
                for x in (left..(left + 32).min(width - 1)).step_by(4) {
                    let [r, g, b, a] = image.get_pixel(x, y).0;
                    if a < 128 {
                        continue;
                    }
                    count += 1;
                    if g.saturating_sub(r) < 10 || g.saturating_sub(b) < 25 {
                        continue;
                    }
                    vegetation += 1;
                    if g.abs_diff(image.get_pixel(x + 1, y)[1]) >= 10
                        && g.abs_diff(image.get_pixel(x, y + 1)[1]) >= 10
                    {
                        let patch = (x - left) / 8 + (y - top) / 8 * 4;
                        patches |= 1 << patch;
                    }
                }
            }
            if count != 0 {
                samples += 1;
                if 3 * vegetation >= 2 * count && patches.count_ones() >= 8 {
                    grass += 1;
                }
            }
        }
    }
    if samples != 0 && 5 * grass >= 3 * samples {
        Material::Grass
    } else {
        Material::Stone
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn texture_and_ground_coverage_are_both_required() {
        let field = RgbaImage::from_fn(96, 96, |x, y| {
            let green = if (x + y) % 2 == 0 { 92 } else { 117 };
            Rgba([46, green, 28, 255])
        });
        assert_eq!(ground(&field), Material::Grass);
        let mut court = RgbaImage::from_pixel(96, 96, Rgba([40, 123, 31, 255]));
        assert_eq!(ground(&court), Material::Stone);
        image::imageops::overlay(&mut court, &field, 60, 0);
        assert_eq!(ground(&court), Material::Stone);
    }
}
