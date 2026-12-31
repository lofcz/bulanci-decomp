use image::RgbaImage;
use std::collections::VecDeque;

fn key([r, g, b, a]: [u8; 4]) -> bool {
    r >= 240 && b >= 240 && g <= 15 && a != 0
}

fn matte([r, g, b, _]: [u8; 4]) -> bool {
    r.min(b) >= 192 && g <= 48 && r.abs_diff(b) <= 48
}

fn neighbors(i: usize, w: usize, count: usize) -> impl Iterator<Item = usize> {
    [
        i.checked_sub(w),
        (i + w < count).then_some(i + w),
        (!i.is_multiple_of(w)).then(|| i - 1),
        (!(i + 1).is_multiple_of(w)).then_some(i + 1),
    ]
    .into_iter()
    .flatten()
}

pub fn remove_matte(sprite: &mut RgbaImage) -> bool {
    let (width, height) = sprite.dimensions();
    if width < 2 || height < 2 {
        return false;
    }
    let w = width as usize;
    let rgba: &mut [u8] = sprite;
    let (pixels, _) = rgba.as_chunks_mut::<4>();
    let count = pixels.len();
    if ![0, w - 1, count - w, count - 1]
        .iter()
        .all(|&i| key(pixels[i]))
    {
        return false;
    }
    if pixels.iter().any(|pixel| pixel[3] == 0) || pixels.iter().all(|&pixel| matte(pixel)) {
        return false;
    }
    let mut fringe = VecDeque::new();
    for (i, pixel) in pixels.iter_mut().enumerate() {
        if (i < w || i >= count - w || i % w == 0 || i % w == w - 1) && key(*pixel) {
            pixel[3] = 0;
            fringe.push_back(i);
        }
    }
    let mut fill = VecDeque::new();
    while let Some(i) = fringe.pop_front() {
        for j in neighbors(i, w, count) {
            if pixels[j][3] == 0 {
                continue;
            }
            if matte(pixels[j]) {
                pixels[j][3] = 0;
                fringe.push_back(j);
            } else {
                fill.push_back(j);
            }
        }
    }
    while let Some(i) = fill.pop_front() {
        for j in neighbors(i, w, count) {
            if pixels[j][3] == 0 && matte(pixels[j]) {
                let [r, g, b, _] = pixels[i];
                pixels[j] = [r, g, b, 0];
                fill.push_back(j);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn remove_the_border_key_without_bleeding_through_the_silhouette() {
        let pink = Rgba([255, 0, 255, 255]);
        let mut sprite = RgbaImage::from_pixel(7, 7, pink);
        for y in 1..6 {
            for x in 1..6 {
                sprite.put_pixel(x, y, Rgba([155, 25, 48, 255]));
            }
        }
        sprite.put_pixel(1, 1, Rgba([211, 19, 239, 255]));
        sprite.put_pixel(3, 3, pink);
        assert!(remove_matte(&mut sprite));
        assert_eq!(sprite.get_pixel(3, 3), &pink);
        for (x, y) in [(0, 0), (1, 1), (6, 3)] {
            assert_eq!(sprite.get_pixel(x, y), &Rgba([155, 25, 48, 0]));
        }
        assert!(!remove_matte(&mut sprite));
    }

    #[test]
    fn avoid_recoloring_masked_sprites_and_magenta_art() {
        let mut sprite = RgbaImage::from_pixel(7, 7, Rgba([255, 0, 255, 255]));
        assert!(!remove_matte(&mut sprite));
        sprite.put_pixel(3, 3, Rgba([155, 25, 48, 0]));
        assert!(!remove_matte(&mut sprite));
        sprite.put_pixel(0, 0, Rgba([255, 22, 131, 255]));
        sprite.put_pixel(3, 3, Rgba([155, 25, 48, 255]));
        assert!(!remove_matte(&mut sprite));
    }
}
