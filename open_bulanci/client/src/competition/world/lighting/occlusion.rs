use super::super::{textures, VOLUMES, VOLUME_RANGE};
use super::{delta, dot, unit, vector, Point, Uniforms, Vec3, Vector, FLASHES, LAMPS};
use bulanci_core::arena::destruction::Terrain;
use wgpu as gpu;

const LAMP: usize = 48;
const BURST: usize = 24;
const WIDTH: usize = 8 * LAMP;
const COLUMNS: usize = WIDTH / BURST;
const SOURCES: usize = FLASHES + VOLUMES;
const HEIGHT: usize = WIDTH + SOURCES.div_ceil(COLUMNS) * BURST;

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
    origins: [Vector; SOURCES],
}

impl Occlusion {
    pub fn new(device: &gpu::Device, queue: &gpu::Queue, map: Terrain<'_>) -> Self {
        let mut atlas = vec![255; WIDTH * HEIGHT];
        let directions = rays(LAMP);
        let mut tile = [255; LAMP * LAMP];
        for (i, light) in map.lights.iter().enumerate() {
            blockers(map, light.pos, light.radius as f32, &directions, &mut tile);
            let start = (i / 8 * WIDTH + i % 8) * LAMP;
            for (row, data) in tile.chunks_exact(LAMP).enumerate() {
                let offset = start + row * WIDTH;
                atlas[offset..offset + LAMP].copy_from_slice(data);
            }
        }
        let desc = textures::descriptor(
            "Local light occlusion",
            WIDTH as u32,
            HEIGHT as u32,
            gpu::TextureFormat::R8Unorm,
            gpu::TextureUsages::TEXTURE_BINDING | gpu::TextureUsages::COPY_DST,
        );
        Self {
            view: textures::image(device, queue, &desc, &atlas),
            directions: rays(BURST),
            origins: [[0.; 4]; SOURCES],
        }
    }

    pub fn update(
        &mut self,
        queue: &gpu::Queue,
        map: Terrain<'_>,
        frame: &Uniforms,
        count: usize,
        volumes: &[Point],
    ) {
        let flashes = frame.lights[LAMPS..LAMPS + count]
            .iter()
            .map(|l| l.origin)
            .enumerate();
        let clouds = volumes.iter().enumerate().map(|(i, &point)| {
            let [x, y, z] = vector(point);
            (FLASHES + i, [x, y, z, VOLUME_RANGE])
        });
        for (i, origin) in flashes.chain(clouds) {
            if self.origins[i] == origin {
                continue;
            }
            let [x, y, z, radius] = origin;
            let source = Point::new(x as i32, y as i32, z as i32);
            let mut tile = [255; BURST * BURST];
            blockers(map, source, radius, &self.directions, &mut tile);
            let mut target = self.view.texture().as_image_copy();
            target.origin = gpu::Origin3d {
                x: ((i % COLUMNS) * BURST) as u32,
                y: (WIDTH + (i / COLUMNS) * BURST) as u32,
                z: 0,
            };
            queue.write_texture(
                target,
                &tile,
                gpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(BURST as u32),
                    rows_per_image: None,
                },
                gpu::Extent3d {
                    width: BURST as u32,
                    height: BURST as u32,
                    depth_or_array_layers: 1,
                },
            );
            self.origins[i] = origin;
        }
    }
}
