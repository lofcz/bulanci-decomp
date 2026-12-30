use super::{Map, Plot, Ramp, Texture, HEIGHT, WIDTH};
use bulanci_core::arena::{map::Solid, Point};
use std::cell::OnceCell;

pub(super) const SCALE: i32 = 4;
const W: i32 = WIDTH * SCALE;
const H: i32 = HEIGHT * SCALE;
const HALF_CELL: Point = Point::new(16, 16, 0);

pub(super) struct Atlas {
    pub heights: Vec<i32>,
    ramps: Vec<Solid>,
    textures: Vec<[OnceCell<Texture>; 2]>,
}

impl Atlas {
    pub fn new(map: &Map) -> Self {
        let mut heights = vec![0];
        let ramps: Vec<_> = map
            .solids
            .iter()
            .copied()
            .filter(|s| s.ramp != Ramp::Flat)
            .collect();
        for solid in &ramps {
            heights.extend([solid.min.z, solid.max.z]);
        }
        heights.sort_unstable();
        heights.dedup();
        let textures = (0..=heights.len()).map(|_| Default::default()).collect();
        Self {
            heights,
            ramps,
            textures,
        }
    }

    fn ramp(&self, p: Point) -> Option<&Solid> {
        self.ramps.iter().find(|r| {
            (r.min.x..r.max.x).contains(&p.x)
                && (r.min.y..r.max.y).contains(&p.y)
                && r.top(p.x, p.y).abs_diff(p.z) <= 1
        })
    }

    pub fn level(&self, p: Point) -> usize {
        let z = if let Some(ramp) = self.ramp(p) {
            if p.z.abs_diff(ramp.min.z) < p.z.abs_diff(ramp.max.z) {
                ramp.min.z
            } else {
                ramp.max.z
            }
        } else {
            p.z
        };
        self.heights
            .iter()
            .enumerate()
            .min_by_key(|(_, height)| height.abs_diff(z))
            .map_or(0, |(level, _)| level)
    }

    pub fn texture(&self, map: &Map, level: Option<usize>, mini: bool) -> &Texture {
        let index = level.map_or(0, |i| i + 1);
        self.textures[index][usize::from(mini)].get_or_init(|| {
            let pixels = self.render(map, level);
            if mini {
                Texture::from_rgba(WIDTH as u32, HEIGHT as u32, shrink(&pixels))
            } else {
                Texture::from_rgba(W as u32, H as u32, pixels)
            }
            .expect("fixed radar dimensions")
        })
    }

    pub fn render(&self, map: &Map, level: Option<usize>) -> Vec<u8> {
        let plot = Plot::new(map, 0, 0, SCALE);
        let mut mask = vec![0u8; (W * H) as usize];
        for (a, b) in map.walkable_surfaces() {
            let tone = if let Some(ramp) = self.ramp(a) {
                if level.is_none_or(|i| [ramp.min.z, ramp.max.z].contains(&self.heights[i])) {
                    5
                } else {
                    1
                }
            } else if level.is_none_or(|i| self.heights[i] == a.z) {
                2 + self.level(a).min(2) as u8
            } else {
                1
            };
            let [x1, y1] = plot.pos(a - HALF_CELL);
            let [x2, y2] = plot.pos(b + HALF_CELL);
            for y in y1.max(0)..y2.min(H) {
                let left = (y * W + x1.max(0)) as usize;
                let right = (y * W + x2.min(W)) as usize;
                for k in &mut mask[left..right] {
                    *k = (*k).max(tone);
                }
            }
        }
        let mut pixels = Vec::with_capacity(mask.len() * 4);
        for (i, &height) in mask.iter().enumerate() {
            let x = i as i32 % W;
            let y = i as i32 / W;
            let edge = height > 1
                && (x == 0
                    || y == 0
                    || x == W - 1
                    || y == H - 1
                    || mask[i - 1] < height
                    || mask[i + 1] < height
                    || mask[i - W as usize] < height
                    || mask[i + W as usize] < height);
            let rgb = match height {
                0 => [20, 30, 40],
                1 => [33, 46, 58],
                5 if edge || (x + y).rem_euclid(9) < 3 => [204, 176, 113],
                5 => [131, 118, 89],
                _ if edge => [149, 179, 185],
                2 => [63, 84, 99],
                3 => [72, 111, 123],
                _ => [85, 133, 140],
            };
            pixels.extend_from_slice(&rgb);
            pixels.push(255);
        }
        pixels
    }
}

fn shrink(pixels: &[u8]) -> Vec<u8> {
    let mut mini = vec![255; (WIDTH * HEIGHT * 4) as usize];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let mut rgb = [0u32; 3];
            for dy in 0..SCALE {
                let start = ((W * (y * SCALE + dy) + x * SCALE) * 4) as usize;
                for sample in pixels[start..start + (SCALE * 4) as usize].chunks_exact(4) {
                    for (sum, &c) in rgb.iter_mut().zip(sample) {
                        *sum += u32::from(c);
                    }
                }
            }
            let out = ((y * WIDTH + x) * 4) as usize;
            mini[out..out + 3].copy_from_slice(&rgb.map(|c| (c / (SCALE * SCALE) as u32) as u8));
        }
    }
    mini
}
