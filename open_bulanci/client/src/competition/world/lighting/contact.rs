use super::super::textures::{descriptor, image};
use super::super::Scenery;
use bulanci_core::arena::{scenery::Shape, Point};

struct Contacts {
    offset: [i32; 2],
    size: [usize; 2],
    spacing: i32,
    pixels: Vec<[u8; 4]>,
}

impl Contacts {
    fn patch(scenery: &Scenery, before: Option<&Scenery>) -> Self {
        let map = scenery.terrain();
        let scale = ((map.width.max(map.height) + 2047) / 2048).max(2);
        let extent = [(map.width / scale).max(1), (map.height / scale).max(1)];
        let mut offset = [0; 2];
        let mut end = extent;
        if let Some(previous) = before {
            offset = extent;
            end = [0; 2];
            let mut include = |lo: Point, hi: Point, pad: i32| {
                for (i, (a, b)) in [(lo.x, hi.x), (lo.y, hi.y)].into_iter().enumerate() {
                    offset[i] = offset[i].min(((a - pad) / scale).max(0));
                    end[i] = end[i].max(((b + pad) / scale + 1).min(extent[i]));
                }
            };
            let changed = |i| scenery.broken(i) != previous.broken(i);
            for (i, part) in map.parts.iter().enumerate() {
                if changed(i) {
                    include(
                        part.min,
                        part.max,
                        27.max(10 + (part.max.z - part.min.z) / 3),
                    );
                }
            }
            for mesh in &map.scenery {
                if mesh.contact > 0 && mesh.part.is_some_and(|id| changed(id as usize)) {
                    include(mesh.pos(), mesh.pos(), mesh.contact + 16);
                }
            }
        }
        let width = (end[0] - offset[0]).max(0) as usize;
        let height = (end[1] - offset[1]).max(0) as usize;
        let mut contacts = Self {
            offset,
            size: [width, height],
            spacing: scale,
            pixels: vec![[0; 4]; width * height],
        };
        let mut hidden = vec![false; map.solids.len()];
        for brush in &map.brushes {
            if brush.replace && matches!(brush.shape, Shape::Clip) {
                if let Some(slot) = brush.solid.and_then(|id| hidden.get_mut(usize::from(id))) {
                    *slot = true;
                }
            }
        }
        for image in map.cutouts.iter().filter(|image| !image.cast_shadow) {
            for id in image.solid.iter().chain(&image.solids) {
                if let Some(slot) = hidden.get_mut(usize::from(*id)) {
                    *slot = true;
                }
            }
        }
        for (s, hidden) in map.solids.iter().zip(hidden) {
            if !hidden && s.min.z == 0 {
                let height = s.max.z - s.min.z;
                contacts.stamp(s.min, s.max, 10 + height / 3, 0.84);
            }
        }
        for (index, part) in map.parts.iter().enumerate() {
            if !scenery.broken(index) {
                contacts.stamp(part.min, part.max, 10 + (part.max.z - part.min.z) / 3, 0.84);
            }
        }
        for prop in scenery.props().filter(|mesh| mesh.contact > 0) {
            let footprint = prop.contact;
            let span = Point::new(footprint, footprint, 0);
            contacts.stamp(prop.pos() - span, prop.pos() + span, 16, 1.);
        }
        let mut fixtures = 0u64;
        for mesh in &map.scenery {
            if let Some(slot) = mesh.light.filter(|&slot| mesh.replace && slot < 64) {
                fixtures |= 1u64 << slot;
            }
        }
        for (i, light) in map.lights.iter().enumerate() {
            if fixtures & (1u64 << i) != 0 {
                continue;
            }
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
        let range = |a: i32, b: i32, i: usize| {
            let first = ((a - radius) / step - self.offset[i]).max(0);
            let last = ((b + radius) / step - self.offset[i]).min(self.size[i] as i32 - 1);
            first..=last
        };
        let xs = range(lo.x, hi.x, 0);
        if xs.is_empty() {
            return;
        }
        let axis = |coord: i32, a: i32, b: i32| {
            let p = coord * step + step / 2;
            (a - p).max(p - b).max(0) as f32
        };
        for y in range(lo.y, hi.y, 1) {
            let dy = axis(y + self.offset[1], lo.y, hi.y);
            for x in xs.clone() {
                let dx = axis(x + self.offset[0], lo.x, hi.x);
                let brush = (1. - (dx * dx + dy * dy).sqrt() / radius as f32).max(0.);
                let value = (255. * strength * brush * brush) as u8;
                let sample = &mut self.pixels[y as usize * self.size[0] + x as usize];
                if lo.z == 0 {
                    sample[0] = sample[0].max(value);
                } else if sample[1] < value {
                    sample[1] = value;
                    sample[2..]
                        .copy_from_slice(&(lo.z.clamp(0, u16::MAX as i32) as u16).to_le_bytes());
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
    let contacts = Contacts::patch(scenery, None);
    let [width, height] = contacts.size;
    let desc = descriptor(
        "Floor and platform contacts",
        width as u32,
        height as u32,
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    );
    image(device, queue, &desc, bytemuck::cast_slice(&contacts.pixels))
}

pub(in super::super) fn refresh(
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    before: &Scenery,
    after: &Scenery,
) {
    let patch = Contacts::patch(after, Some(before));
    let [width, height] = patch.size.map(|dim| dim as u32);
    if width == 0 || height == 0 {
        return;
    }
    let mut target = view.texture().as_image_copy();
    target.origin = wgpu::Origin3d {
        x: patch.offset[0] as u32,
        y: patch.offset[1] as u32,
        z: 0,
    };
    queue.write_texture(
        target,
        bytemuck::cast_slice(&patch.pixels),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: None,
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn painted_clip_walls_skip_contact_shadows_but_adjacent_visible_walls_keep_them() {
        use bulanci_core::arena::map::Map;
        use serde_json::json;
        let mut source = Map::source(0);
        for field in ["scenery", "parts", "lights"] {
            source[field] = json!([]);
        }
        source["solids"] = json!([
            [[128, 128, 0], [256, 256, 64], "Flat", "Brick"],
            [[384, 128, 0], [512, 256, 64], "Flat", "Brick"],
            [[640, 128, 0], [768, 256, 64], "Flat", "Brick"],
            [[896, 128, 0], [1024, 256, 64], "Flat", "Brick"],
            [[1152, 128, 0], [1280, 256, 64], "Flat", "Brick"]
        ]);
        source["cutouts"] = json!([
            {"solid":1},
            {"solid":2,"cast_shadow":false},
            {"solids":[3,4],"cast_shadow":false}
        ]);
        source["brushes"] = json!([{"shape":"clip","solid":0,"replace":true}]);
        let scene = Scenery {
            preview: Some(std::sync::Arc::new(Map::preview(&source).unwrap())),
            ..Scenery::default()
        };
        let c = Contacts::patch(&scene, None);
        let at = |x| c.pixels[(192 / c.spacing) as usize * c.size[0] + (x / c.spacing) as usize][0];
        assert_eq!(at(192), 0);
        assert_ne!(at(448), 0);
        assert_eq!(at(704), 0);
        assert_eq!(at(960), 0);
        assert_eq!(at(1216), 0);
    }

    #[test]
    fn rooted_trunks_receive_ground_contact_without_a_floating_shadow_band() {
        let scene = Scenery {
            map: 1,
            banners: true,
            ..Scenery::default()
        };
        let contacts = Contacts::patch(&scene, None);
        assert!(scene.props().any(|tree| tree.canopy_z > 0));
        for tree in scene
            .props()
            .filter(|p| p.canopy > 0 && p.contact == 0 && p.solid.is_some() && p.canopy_z > 0)
        {
            let x = tree.pos().x / contacts.spacing;
            let y = tree.pos().y / contacts.spacing;
            let sample = contacts.pixels[y as usize * contacts.size[0] + x as usize];
            assert!(sample[0] > 0);
            assert_ne!(i32::from(sample[2]), tree.canopy_z);
        }
    }
}
