use super::{delta, dot, unit, vector, Camera, Scene, Vec3, HEIGHT, WIDTH};
use bulanci_core::arena::{
    map::{Map, Theme},
    Point, HZ,
};
use bytemuck::{Pod, Zeroable};

pub(super) mod contact;
mod redraw;

const LAMPS: usize = 64;
const FLASHES: usize = 32;
const COLUMNS: usize = 10;
const ROWS: usize = 8;
const LIGHTS_PER_TILE: usize = 8;
const TILE_COUNT: usize = COLUMNS * ROWS;
const SUN_SLOPE: f32 = 432.;
const BANK: f32 = 245.;
const OCTANT: usize = 48;
pub(super) const ATLAS_SIDE: usize = 8 * OCTANT;

type Vector = [f32; 4];

#[derive(Clone, Copy, Pod, Zeroable, PartialEq)]
#[repr(C)]
struct Light {
    origin: Vector,
    color: Vector,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Uniforms {
    center: Vector,
    right: Vector,
    down: Vector,
    eye: Vector,
    focus: Vector,
    ambient: Vector,
    sun: Vector,
    daylight: Vector,
    sky: Vector,
    haze: Vector,
    shadow_uv: Vector,
    bounds: Vector,
    zone: Vector,
    next_zone: Vector,
    lights: [Light; LAMPS + FLASHES],
    tiles: [[u32; LIGHTS_PER_TILE]; TILE_COUNT],
}

fn extend([x, y, z]: Vec3, w: f32) -> Vector {
    [x, y, z, w]
}

fn rgb(color: [u8; 3], intensity: f32) -> Vector {
    extend(color.map(|c| f32::from(c) / 255.), intensity)
}

impl Uniforms {
    fn zone(&mut self, scene: &Scene, map: &Map) {
        self.zone = [0., 0., -1., 0.];
        self.next_zone = [0.; 4];
        let Some((zone, tick)) = scene.zone else {
            return;
        };
        let camera = scene.camera;
        let bounds = [map.width as f32, map.height as f32];
        let mut lo = bounds;
        let mut hi = [0_f32; 2];
        for x in [0., WIDTH as f32] {
            for y in [0., HEIGHT as f32] {
                for z in [0., 510.] {
                    let p = camera.unproject([x, y], z);
                    for i in 0..2 {
                        lo[i] = lo[i].min(p[i]).max(0.);
                        hi[i] = hi[i].max(p[i]).min(bounds[i]);
                    }
                }
            }
        }
        let separation = |point: Point, radius: i32| {
            let [x, y, _] = vector(point);
            let dx = (lo[0] - x).max(x - hi[0]).max(0.);
            let dy = (lo[1] - y).max(y - hi[1]).max(0.);
            let span_x = (x - lo[0]).abs().max((x - hi[0]).abs());
            let span_y = (y - lo[1]).abs().max((y - hi[1]).abs());
            [
                dx.hypot(dy) - radius as f32,
                span_x.hypot(span_y) - radius as f32,
            ]
        };
        let pixel = 1. / camera.zoom;
        let margin = 16_f32.max(5.4 * pixel);
        let [near, far] = separation(zone.center, zone.radius);
        if near > margin || zone.radius == 0 {
            self.zone = [0.; 4];
            return;
        }
        let [inner, outer] = separation(zone.next_center, zone.next_radius);
        if zone.next_radius > 0 && inner <= margin && outer >= -margin {
            self.next_zone = [
                zone.next_center.x as f32,
                zone.next_center.y as f32,
                zone.next_radius as f32,
                pixel,
            ];
        }
        let edge_x = zone.center.x.max(map.width - zone.center.x) as f32;
        let edge_y = zone.center.y.max(map.height - zone.center.y) as f32;
        let reaches_map = edge_x.hypot(edge_y) > zone.radius as f32;
        if far >= -margin || self.next_zone[2] > 0. {
            let phase = (tick % HZ) as f32 * std::f32::consts::TAU / HZ as f32;
            self.zone = [
                zone.center.x as f32,
                zone.center.y as f32,
                zone.radius as f32,
                if reaches_map && far >= -margin {
                    0.5 + 0.5 * phase.cos()
                } else {
                    0.5
                },
            ];
            self.next_zone[3] = pixel;
        }
    }

    pub fn new(map: &Map) -> Self {
        let mut frame = Self::zeroed();
        frame.bounds = [
            1. / map.width as f32,
            1. / map.height as f32,
            map.width as f32,
            map.height as f32,
        ];
        let direction = match map.theme {
            Theme::Castle => {
                frame.ambient = [0.35, 0.35, 0.59, 1.];
                frame.daylight = [0.66, 0.57, 0.69, 1.];
                frame.sky = [0.13, 0.125, 0.32, 1.];
                frame.haze = [0.68, 0.43, 0.76, 1.];
                [-0.74, -0.55, 1.]
            }
            Theme::Mill => {
                frame.ambient = [0.37, 0.40, 0.53, 1.];
                frame.daylight = [0.37, 0.42, 0.51, 1.];
                frame.sky = [0.09, 0.105, 0.20, 1.];
                frame.haze = [0.32, 0.27, 0.45, 1.];
                [-0.62, -0.5, 1.]
            }
            Theme::Grove => {
                frame.ambient = [0.52, 0.61, 0.62, 1.];
                frame.daylight = [0.69, 0.66, 0.57, 1.];
                frame.sky = [0.115, 0.32, 0.47, 1.];
                frame.haze = [0.57, 0.81, 0.83, 1.];
                [-0.48, -0.43, 1.]
            }
            Theme::Fair => {
                frame.ambient = [0.58, 0.48, 0.53, 1.];
                frame.daylight = [0.85, 0.71, 0.59, 1.];
                frame.sky = [0.26, 0.17, 0.32, 1.];
                frame.haze = [0.90, 0.55, 0.42, 1.];
                [-0.78, -0.28, 1.]
            }
        };
        frame.sun = extend(unit(direction), 0.);
        let w = map.width as f32 + direction[0].abs() * SUN_SLOPE + 2. * BANK;
        let h = map.height as f32 + direction[1].abs() * SUN_SLOPE + 2. * BANK;
        frame.shadow_uv = [
            1. / w,
            1. / h,
            (BANK + direction[0].max(0.) * SUN_SLOPE) / w,
            (BANK + direction[1].max(0.) * SUN_SLOPE) / h,
        ];
        frame
    }

    pub fn update(&mut self, scene: &Scene, map: &Map) {
        let cam = scene.camera;
        let [right, down, eye] = cam.axes();
        self.center = extend(cam.center, cam.zoom);
        self.right = extend(right, 0.);
        self.down = extend(down, 0.);
        self.eye = extend(eye, 0.);
        self.focus = scene.cutaway(map);
        self.zone(scene, map);
        self.tiles.fill([0; LIGHTS_PER_TILE]);
        let mut tiles = Tiles::default();
        for (i, lamp) in map.lights.iter().enumerate() {
            let enabled = scene.broken_lights & (1u64 << i) == 0;
            let intensity = if enabled {
                match map.theme {
                    Theme::Mill => 1.04,
                    Theme::Grove => 0.60,
                    Theme::Fair => 0.92,
                    Theme::Castle => 1.15,
                }
            } else {
                0.
            };
            let light = Light {
                origin: extend(vector(lamp.pos), lamp.radius as f32),
                color: rgb(lamp.color, intensity),
            };
            self.lights[i] = light;
            if enabled {
                tiles.assign(&mut self.tiles, cam, light, i);
            }
        }
        let mut visible = 0;
        for flash in scene.flashes.iter().rev() {
            let light = Light {
                origin: extend(vector(flash.pos), flash.radius),
                color: rgb(flash.color, flash.intensity),
            };
            if tiles.assign(&mut self.tiles, cam, light, LAMPS + visible) {
                self.lights[LAMPS + visible] = light;
                visible += 1;
                if visible == FLASHES {
                    break;
                }
            }
        }
    }
}

struct Tiles {
    weights: [[f32; LIGHTS_PER_TILE]; TILE_COUNT],
}

impl Default for Tiles {
    fn default() -> Self {
        Self {
            weights: [[0.; LIGHTS_PER_TILE]; TILE_COUNT],
        }
    }
}

impl Tiles {
    fn assign(
        &mut self,
        slots: &mut [[u32; LIGHTS_PER_TILE]; TILE_COUNT],
        camera: Camera,
        light: Light,
        index: usize,
    ) -> bool {
        const W: f32 = WIDTH as f32 / COLUMNS as f32;
        const H: f32 = HEIGHT as f32 / ROWS as f32;
        let [x, y, z, radius] = light.origin;
        let [u, v] = camera.project_f32([x, y, z]);
        let r = radius * camera.zoom;
        let left = ((u - r) / W).floor() as usize;
        let right = (((u + r) / W).ceil() as usize).min(COLUMNS);
        let top = ((v - r) / H).floor() as usize;
        let bottom = (((v + r) / H).ceil() as usize).min(ROWS);
        let mut visible = false;
        for row in top..bottom {
            for col in left..right {
                let x = u - W * (col as f32 + 0.5);
                let y = v - H * (row as f32 + 0.5);
                let dx = (x.abs() - W * 0.5).max(0.);
                let dy = (y.abs() - H * 0.5).max(0.);
                if dx * dx + dy * dy >= r * r {
                    continue;
                }
                let weight = light.color[3] * r * r / (x * x + y * y + r * r);
                let i = col + row * COLUMNS;
                let weights = &mut self.weights[i];
                let lane = &mut slots[i];
                let position = weights.partition_point(|&w| w >= weight);
                if position < LIGHTS_PER_TILE {
                    weights[position..].rotate_right(1);
                    lane[position..].rotate_right(1);
                    weights[position] = weight;
                    lane[position] = (index + 1) as u32;
                    visible = true;
                }
            }
        }
        visible
    }
}

impl Scene {
    fn cutaway(&self, map: &Map) -> Vector {
        let camera = self.camera;
        let foot = if let Some(foot) = self.focus {
            let [x, y] = camera.project(foot);
            let width = 24. * camera.zoom;
            let height = 46. * camera.zoom;
            if x + width < 0.
                || y + width < 0.
                || x - width >= WIDTH as f32
                || y - height >= HEIGHT as f32
            {
                return [0.; 4];
            }
            foot
        } else {
            if camera.zoom < 0.28 {
                return [0.; 4];
            }
            let mut nearest = 88. * 88.;
            let mut candidate = None;
            for &(foot, _) in &self.shadows {
                let d = delta(vector(foot), camera.center);
                let separation = dot(d, d);
                if separation < nearest {
                    nearest = separation;
                    candidate = Some(foot);
                }
            }
            let Some(foot) = candidate else {
                return [0.; 4];
            };
            foot
        };
        let [_, _, eye] = camera.axes();
        let [x, y, z] = eye.map(|c| (c * 768.) as i32);
        let blocked = [4, 18, 29].into_iter().any(|h| {
            let p = foot + Point::new(0, 0, h);
            map.trace(p, p + Point::new(x, y, z)).is_some_and(|hit| {
                hit.pos.x > 0 && hit.pos.y > 0 && hit.pos.x < map.width && hit.pos.y < map.height
            })
        });
        let overhang = self.scenery.props().any(|prop| {
            let center = prop.pos + Point::new(0, 0, prop.size * 2 / 3);
            let path = delta(vector(center), vector(foot));
            let along = dot(path, eye);
            let reach = prop.size as f32 * 0.52 + 18.;
            along > 15. && dot(path, path) - along * along < reach * reach
        });
        let radius = if blocked {
            70.
        } else if overhang {
            43.
        } else {
            23.
        };
        extend(vector(foot), camera.zoom * radius)
    }
}

fn ray(x: usize, y: usize) -> Vec3 {
    let coordinate = |n: usize| (2. * n as f32 + 1.) / OCTANT as f32 - 1.;
    let x = coordinate(x);
    let y = coordinate(y);
    let z = x.abs() + y.abs() - 1.;
    let fold = z.max(0.);
    unit([x - x.signum() * fold, y - y.signum() * fold, z])
}

pub(super) fn visibility(map: &Map) -> Vec<u8> {
    let mut atlas = vec![255; ATLAS_SIDE * ATLAS_SIDE];
    let rays: Vec<_> = (0..OCTANT * OCTANT)
        .map(|p| ray(p % OCTANT, p / OCTANT))
        .collect();
    for (i, light) in map.lights.iter().enumerate() {
        let start = (i / 8 * ATLAS_SIDE + i % 8) * OCTANT;
        let radius = light.radius as f32;
        for (j, &dir) in rays.iter().enumerate() {
            let [x, y, z] = dir.map(|n| (n * radius).round() as i32);
            let end = light.pos + Point::new(x, y, z);
            if let Some(hit) = map.trace(light.pos, end) {
                if hit.pos.z == 0 {
                    continue;
                }
                let p = delta(vector(hit.pos), vector(light.pos));
                let dist = dot(p, p).sqrt();
                atlas[start + (j / OCTANT) * ATLAS_SIDE + j % OCTANT] =
                    (dist * 255. / radius).round() as u8;
            }
        }
    }
    atlas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_strongest_lights_reach_the_tile_and_none_spill_into_others() {
        let mut tiles = Tiles::default();
        let mut slots = [[0; LIGHTS_PER_TILE]; TILE_COUNT];
        let camera = Camera::default();
        let center = 4 * COLUMNS + 5;
        for i in 0..15 {
            let light = Light {
                origin: [36., 36., 0., 12.],
                color: [1., 1., 1., (i + 1) as f32],
            };
            assert!(tiles.assign(&mut slots, camera, light, i));
        }
        assert_eq!(slots[center], [15, 14, 13, 12, 11, 10, 9, 8]);
        assert_eq!(
            slots.iter().flatten().filter(|&&i| i != 0).count(),
            LIGHTS_PER_TILE
        );
    }
}
