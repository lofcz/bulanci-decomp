use super::super::{textures, Scene, Scenery, VOLUMES, VOLUME_RANGE};
use super::{delta, dot, unit, vector, Point, Uniforms, Vec3, Vector, FLASHES, LAMPS};
use bulanci_core::arena::destruction::Terrain;
use std::collections::VecDeque;
use wgpu as gpu;

mod moving;

const LAMP: usize = 48;
const BURST: usize = 24;
const WIDTH: usize = 8 * LAMP;
const COLUMNS: usize = WIDTH / BURST;
const SOURCES: usize = FLASHES + VOLUMES;
const HEIGHT: usize = WIDTH + SOURCES.div_ceil(COLUMNS) * BURST;
const HISTORY: usize = 4 * FLASHES;

fn rays(side: usize) -> Vec<Vec3> {
    let coordinate = |n: usize| (2. * n as f32 + 1.) / side as f32 - 1.;
    (0..side * side)
        .map(|p| {
            let x = coordinate(p % side);
            let y = coordinate(p / side);
            let z = x.abs() + y.abs() - 1.;
            let fold = z.max(0.);
            unit([x - x.signum() * fold, y - y.signum() * fold, z])
        })
        .collect()
}

fn blockers(map: Terrain<'_>, source: Point, radius: f32, directions: &[Vec3], out: &mut [u8]) {
    for (&dir, texel) in directions.iter().zip(out) {
        let [x, y, z] = dir.map(|n| (n * radius).round() as i32);
        let end = source + Point::new(x, y, z);
        let blocker = map.trace(source, end).and_then(|hit| {
            if hit.pos.z == 0 {
                map.trace(source, Point { z: 1, ..end })
            } else {
                Some(hit)
            }
        });
        *texel = if let Some(hit) = blocker {
            let p = delta(vector(hit.pos), vector(source));
            (dot(p, p).sqrt() * 255. / radius).round() as u8
        } else {
            255
        };
    }
}

pub(in super::super) struct Occlusion {
    pub view: gpu::TextureView,
    directions: Vec<Vec3>,
    emitters: Vec<moving::Emitter>,
    lamp_rays: moving::Directions,
    flash_rays: moving::Directions,
    nearby: Vec<moving::Caster>,
    origins: [Vector; SOURCES],
    recent: VecDeque<(Vector, [u8; BURST * BURST])>,
}

impl Occlusion {
    pub fn new(device: &gpu::Device, map: Terrain<'_>) -> Self {
        let mut emitters: Vec<moving::Emitter> = std::iter::repeat_with(Default::default)
            .take(LAMPS + FLASHES)
            .collect();
        let directions = rays(LAMP);
        let mut tile = [255; LAMP * LAMP];
        for (i, light) in map.lights.iter().enumerate() {
            blockers(map, light.pos, light.radius as f32, &directions, &mut tile);
            emitters[i].reset(&tile);
        }
        let desc = textures::descriptor(
            "Local light occlusion",
            WIDTH as u32,
            HEIGHT as u32,
            gpu::TextureFormat::Rgba8Unorm,
            gpu::TextureUsages::TEXTURE_BINDING | gpu::TextureUsages::COPY_DST,
        );
        Self {
            view: device
                .create_texture(&desc)
                .create_view(&Default::default()),
            emitters,
            lamp_rays: moving::Directions::new(LAMP),
            flash_rays: moving::Directions::new(BURST),
            nearby: Vec::new(),
            directions: rays(BURST),
            origins: [[0.; 4]; SOURCES],
            recent: VecDeque::new(),
        }
    }

    pub fn refresh(&mut self, before: &Scenery, after: &Scenery) {
        let map = after.terrain();
        let changes = map
            .parts
            .iter()
            .enumerate()
            .filter_map(|(i, part)| (before.broken(i) != after.broken(i)).then_some(part))
            .collect::<Vec<_>>();
        let changed = |p: Point, radius: i32| {
            let reach = i64::from(radius + 1);
            changes
                .iter()
                .any(|part| p.distance_squared(part.closest(p)) <= reach * reach)
        };
        let mut directions = None;
        let mut tile = [255; LAMP * LAMP];
        for (i, light) in map.lights.iter().enumerate() {
            if !changed(light.pos, light.radius) {
                continue;
            }
            let rays = directions.get_or_insert_with(|| rays(LAMP));
            blockers(map, light.pos, light.radius as f32, rays, &mut tile);
            self.emitters[i].reset(&tile);
        }
        let dirty = |[x, y, z, reach]: Vector| {
            reach > 0.
                && changed(
                    Point::new(x as i32, y as i32, z as i32),
                    reach.ceil() as i32,
                )
        };
        self.recent.retain(|(origin, _)| !dirty(*origin));
        for origin in &mut self.origins {
            if dirty(*origin) {
                *origin = [0.; 4];
            }
        }
    }

    fn write(
        view: &gpu::TextureView,
        queue: &gpu::Queue,
        i: usize,
        base: usize,
        side: usize,
        tile: &[[u8; 4]],
    ) {
        let mut target = view.texture().as_image_copy();
        let columns = WIDTH / side;
        target.origin = gpu::Origin3d {
            x: ((i % columns) * side) as u32,
            y: (base + (i / columns) * side) as u32,
            z: 0,
        };
        queue.write_texture(
            target,
            bytemuck::cast_slice(tile),
            gpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * side as u32),
                rows_per_image: None,
            },
            gpu::Extent3d {
                width: side as u32,
                height: side as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn update(
        &mut self,
        queue: &gpu::Queue,
        map: Terrain<'_>,
        frame: &Uniforms,
        count: usize,
        scene: &Scene,
    ) -> u128 {
        let flashes = frame.lights[LAMPS..LAMPS + count]
            .iter()
            .map(|l| l.origin)
            .enumerate();
        let clouds = scene.volumes.iter().enumerate().map(|(i, &point)| {
            let [x, y, z] = vector(point);
            (FLASHES + i, [x, y, z, VOLUME_RANGE])
        });
        for (i, origin) in flashes.chain(clouds) {
            if self.origins[i] == origin {
                continue;
            }
            let tile = if let Some((_, tile)) =
                self.recent.iter().find(|(position, _)| *position == origin)
            {
                tile
            } else {
                let [x, y, z, radius] = origin;
                let source = Point::new(x as i32, y as i32, z as i32);
                let mut tile = [255; BURST * BURST];
                blockers(map, source, radius, &self.directions, &mut tile);
                if self.recent.len() == HISTORY {
                    self.recent.pop_back();
                }
                self.recent.push_front((origin, tile));
                &self.recent[0].1
            };
            if i < FLASHES {
                self.emitters[LAMPS + i].reset(tile);
            } else {
                let pixels = tile.map(|v| [v, 255, 0, 0]);
                Self::write(&self.view, queue, i, WIDTH, BURST, &pixels);
            }
            self.origins[i] = origin;
        }
        self.project(queue, frame, scene)
    }
}
