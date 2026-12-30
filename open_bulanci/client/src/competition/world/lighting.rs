use super::{delta, dot, unit, vector, Camera, Scene, Vec3, HEIGHT, WIDTH};
use bulanci_core::arena::{
    map::{Map, Theme},
    scenery::{mesh, CutoutFx},
    Point, HZ,
};
use bytemuck::{Pod, Zeroable};

pub(super) mod contact;
mod occlusion;
mod redraw;
pub(super) use occlusion::Occlusion;

const LAMPS: usize = 64;
const FLASHES: usize = 32;
pub(super) const FIRST_VOLUME: u32 = (LAMPS + FLASHES) as u32;
const COLUMNS: usize = 10;
const ROWS: usize = 8;
const LIGHTS_PER_TILE: usize = 8;
const TILE_COUNT: usize = COLUMNS * ROWS;
const SUN_SLOPE: f32 = 432.;
const BANK: f32 = 245.;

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
    motion: Vector,
    lights: [Light; LAMPS + FLASHES],
    tiles: [[u32; LIGHTS_PER_TILE]; TILE_COUNT],
    coverage: [[u32; LIGHTS_PER_TILE]; TILE_COUNT],
    clearings: [Vector; bulanci_core::arena::MAX_PLAYERS],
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
        if map.cutouts.iter().any(|c| c.fx != CutoutFx::None)
            || map
                .scenery
                .iter()
                .map(|s| &s.mesh)
                .chain(map.parts.iter().map(|p| &p.mesh))
                .any(|id| mesh(id).is_some_and(|m| m.animated))
        {
            frame.motion[1] = 1.;
        }
        if !map.interactions.currents.is_empty() {
            frame.motion[2] = 1.;
        }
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

    pub(super) fn show_canopy(&self) -> bool {
        self.motion[3] > 0.
    }

    fn clearings(&mut self, scene: &Scene) {
        if self.motion[3] == 0. && scene.clearings.is_empty() {
            return;
        }
        self.motion[3] = 0.;
        self.coverage.fill([0; LIGHTS_PER_TILE]);
        self.clearings.fill([0.; 4]);
        let mut tiles = Tiles::default();
        for (index, &feet) in scene
            .clearings
            .iter()
            .take(self.clearings.len())
            .enumerate()
        {
            let at = feet + Point::new(0, 0, 14);
            let xy = scene.camera.project(at);
            let r = (scene.camera.zoom * 118.).max(66.);
            if tiles.rank(&mut self.coverage, xy, r, 1., index) {
                self.clearings[index] = [xy[0], xy[1], feet.z as f32, r];
                self.motion[3] = 1.;
            }
        }
    }

    pub fn update(&mut self, scene: &Scene, map: &Map) -> usize {
        let cam = scene.camera;
        let [right, down, eye] = cam.axes();
        self.center = extend(cam.center, cam.zoom);
        self.right = extend(right, 0.);
        self.down = extend(down, 0.);
        self.eye = extend(eye, 0.);
        if self.motion[1] + self.motion[2] > 0. {
            const PERIOD: u32 = 16 * HZ;
            self.motion[0] = std::f32::consts::TAU * (scene.tick % PERIOD) as f32 / PERIOD as f32;
        }
        self.clearings(scene);
        self.focus = scene.cutaway();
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
                color: rgb(lamp.color, intensity * scene.modulation(i)),
            };
            self.lights[i] = light;
            if enabled {
                tiles.assign(&mut self.tiles, cam, light, i);
            }
        }
        let mut bursts = [Light::zeroed(); FLASHES];
        let mut visible = 0;
        for flash in scene.flashes.iter().rev() {
            let light = Light {
                origin: extend(vector(flash.pos), flash.radius),
                color: rgb(flash.color, flash.intensity),
            };
            if tiles.assign(&mut self.tiles, cam, light, LAMPS + visible) {
                bursts[visible] = light;
                visible += 1;
                if visible == FLASHES {
                    break;
                }
            }
        }
        self.keep_shadow_slots(&bursts[..visible]);
        visible
    }

    fn keep_shadow_slots(&mut self, bursts: &[Light]) {
        let slots = &mut self.lights[LAMPS..LAMPS + bursts.len()];
        if bursts.len() < 2 {
            slots.copy_from_slice(bursts);
            return;
        }
        let mut remap = [usize::MAX; FLASHES];
        let mut reserved = [false; FLASHES];
        for (i, light) in bursts.iter().enumerate() {
            if let Some((j, _)) = slots
                .iter()
                .enumerate()
                .find(|&(j, previous)| !reserved[j] && previous.origin == light.origin)
            {
                remap[i] = j;
                reserved[j] = true;
            }
        }
        let mut free = 0;
        for (light, destination) in bursts.iter().zip(&mut remap) {
            if *destination == usize::MAX {
                while reserved[free] {
                    free += 1;
                }
                *destination = free;
                free += 1;
            }
            slots[*destination] = *light;
        }
        for handle in self.tiles.iter_mut().flatten() {
            if *handle > LAMPS as u32 {
                let i = *handle as usize - LAMPS - 1;
                *handle = (LAMPS + 1 + remap[i]) as u32;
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
        let [x, y, z, radius] = light.origin;
        self.rank(
            slots,
            camera.project_f32([x, y, z]),
            radius * camera.zoom,
            light.color[3],
            index,
        )
    }

    fn rank(
        &mut self,
        slots: &mut [[u32; LIGHTS_PER_TILE]; TILE_COUNT],
        [u, v]: [f32; 2],
        r: f32,
        strength: f32,
        index: usize,
    ) -> bool {
        const W: f32 = WIDTH as f32 / COLUMNS as f32;
        const H: f32 = HEIGHT as f32 / ROWS as f32;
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
                let weight = strength * r * r / (x * x + y * y + r * r);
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
    pub(super) fn modulation(&self, index: usize) -> f32 {
        let map = self.scenery.level();
        let Some(pulse) = map
            .interactions
            .pulses
            .iter()
            .find(|p| usize::from(p.light) == index)
        else {
            return 1.;
        };
        let period = pulse.period.max(1);
        let phase = self.tick.wrapping_add(pulse.phase) % period;
        let beat = 0.5 + 0.5 * (std::f32::consts::TAU * phase as f32 / period as f32).cos();
        let low = f32::from(pulse.minimum) * 0.01;
        low + (1. - low) * beat * beat
    }

    fn cutaway(&self) -> Vector {
        let map = self.scenery.terrain();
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
        let ahead = |center: Vec3, radius: f32| {
            let path = delta(center, vector(foot));
            let along = dot(path, eye);
            let reach = radius + 18.;
            along > 15. && dot(path, path) - along * along < reach * reach
        };
        let overhang = self.scenery.props().any(|prop| {
            if prop.canopy <= 0 {
                return false;
            }
            let center = prop.pos() + Point::new(0, 0, prop.canopy_z + prop.canopy * 2 / 3);
            ahead(vector(center), prop.canopy as f32 * 0.52)
        }) || map.cutouts.iter().any(|cutout| {
            if cutout
                .part
                .is_some_and(|id| self.scenery.broken(usize::from(id)))
                || cutout.tilt.cos().abs() < 0.1
            {
                return false;
            }
            let corners = cutout.corners();
            let center = std::array::from_fn(|i| (corners[0][i] + corners[2][i]) * 0.5);
            let [w, h] = cutout.size;
            ahead(center, w.hypot(h) * 0.5)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_bursts_keep_shadow_maps_while_light_priority_changes() {
        let mut frame = Uniforms::zeroed();
        let flash = |i: usize, level: f32| Light {
            origin: [i as f32, 16., 42., 84.],
            color: [1., 0.6, 0.2, level],
        };
        let first: [Light; FLASHES] = std::array::from_fn(|i| flash(i, 1.));
        frame.keep_shadow_slots(&first);
        let second: [Light; FLASHES] = std::array::from_fn(|i| flash((i + 7) % FLASHES + 1, 0.72));
        for (i, tile) in frame.tiles.iter_mut().take(FLASHES).enumerate() {
            tile[0] = 1;
            tile[1] = (LAMPS + i + 1) as u32;
        }
        frame.keep_shadow_slots(&second);
        for i in 1..FLASHES {
            assert!(frame.lights[LAMPS + i] == flash(i, 0.72));
        }
        for (tile, light) in frame.tiles.iter().zip(second) {
            assert_eq!(tile[0], 1);
            assert!(frame.lights[tile[1] as usize - 1] == light);
        }
    }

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
