use super::super::textures::{descriptor, image};
use super::super::Scenery;
use bulanci_core::arena::map::PropKind;
use bulanci_core::arena::Point;

struct Contacts {
    size: [usize; 2],
    spacing: i32,
    pixels: Vec<[u8; 4]>,
}

impl Contacts {
    fn new(scenery: &Scenery) -> Self {
        let map = scenery.terrain();
        let scale = ((map.width.max(map.height) + 2047) / 2048).max(2);
        let width = (map.width / scale) as usize;
        let height = (map.height / scale) as usize;
        let mut contacts = Self {
            size: [width, height],
            spacing: scale,
            pixels: vec![[0; 4]; width * height],
        };
        for s in &map.solids {
            if s.min.z == 0 {
                let height = s.max.z - s.min.z;
                contacts.stamp(s.min, s.max, 10 + height / 3, 0.84);
            }
        }
        for (index, part) in map.parts.iter().enumerate() {
            if !scenery.broken(index) {
                contacts.stamp(part.min, part.max, 10 + (part.max.z - part.min.z) / 3, 0.84);
            }
        }
        for prop in scenery.props() {
            let footprint = match prop.kind {
                PropKind::Pillow => prop.size * 3 / 10,
                PropKind::Tower => prop.size / 3,
                PropKind::Crown => prop.size / 7,
                PropKind::Mushroom | PropKind::Pine => continue,
                PropKind::Spool => prop.size / 4,
                PropKind::Banner => 3,
            };
            let span = Point::new(footprint, footprint, 0);
            contacts.stamp(prop.pos - span, prop.pos + span, 16, 1.);
        }
        for light in &map.lights {
            let base = Point {
                z: map.floor(light.pos),
                ..light.pos
            };
            contacts.stamp(base, base, 27, 1.);
        }
        contacts
    }

    fn stamp(&mut self, lo: Point, hi: Point, radius: i32, strength: f32) {
        let step = self.spacing;
        let range = |a: i32, b: i32, extent: usize| {
            let first = (a - radius).max(0) / step;
            let last = ((b + radius) / step).min(extent as i32 - 1);
            first..=last
        };
        let axis = |coord: i32, a: i32, b: i32| {
            let p = coord * step + step / 2;
            (a - p).max(p - b).max(0) as f32
        };
        for y in range(lo.y, hi.y, self.size[1]) {
            let dy = axis(y, lo.y, hi.y);
            for x in range(lo.x, hi.x, self.size[0]) {
                let dx = axis(x, lo.x, hi.x);
                let brush = (1. - (dx * dx + dy * dy).sqrt() / radius as f32).max(0.);
                let value = (255. * strength * brush * brush) as u8;
                let sample = &mut self.pixels[y as usize * self.size[0] + x as usize];
                if lo.z == 0 {
                    sample[0] = sample[0].max(value);
                } else if sample[1] < value {
                    sample[1] = value;
                    sample[2] = lo.z.min(255) as u8;
                }
            }
        }
    }
}

pub(in super::super) fn bake(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scenery: &Scenery,
) -> wgpu::TextureView {
    let contacts = Contacts::new(scenery);
    let [width, height] = contacts.size;
    let desc = descriptor(
        "Floor and platform contacts",
        width as u32,
        height as u32,
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureUsages::TEXTURE_BINDING,
    );
    image(device, queue, &desc, bytemuck::cast_slice(&contacts.pixels))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooted_trunks_receive_ground_contact_without_a_floating_shadow_band() {
        let scene = Scenery {
            map: 1,
            banners: true,
            ..Scenery::default()
        };
        let contacts = Contacts::new(&scene);
        for tree in scene
            .props()
            .filter(|p| matches!(p.kind, PropKind::Pine | PropKind::Mushroom))
        {
            let x = tree.pos.x / contacts.spacing;
            let y = tree.pos.y / contacts.spacing;
            let sample = contacts.pixels[y as usize * contacts.size[0] + x as usize];
            assert!(sample[0] > 0);
            assert_ne!(i32::from(sample[2]), tree.pos.z);
        }
    }
}
