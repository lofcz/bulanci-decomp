use super::{delta, dot, unit, vector, Camera, Scenery, Vec3, HEIGHT, WIDTH};
use bulanci_core::arena::map::{Map, Material, Ramp, Solid};
use bytemuck::{Pod, Zeroable};
use std::collections::BTreeMap;
use std::ops::Range;

mod brushes;
mod falling;
mod lantern;
mod models;
mod runner;
#[cfg(test)]
mod tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests_gpu;
#[cfg(test)]
fn map_by_slug(slug: &str) -> &'static Map {
    (0..Map::count())
        .map(Map::get)
        .find(|map| map.slug == slug)
        .unwrap()
}
pub(super) use falling::Loads;
pub(super) use models::{Batch, Instance};

const CELL: i32 = 256;
const PAINT: u32 = 10;
const PAVING: u32 = 15;
const LANTERN: u32 = 24;
const UP: Vec3 = [0., 0., 1.];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Vertex {
    pos: Vec3,
    normal: Vec3,
    uv: [f32; 2],
    tint: [u8; 4],
    surface: u32,
}

impl Vertex {
    pub fn format() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBUTES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Unorm8x4, 4 => Uint32
        ];
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as _,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        }
    }
}

pub(super) struct Chunk {
    center: Vec3,
    half: Vec3,
    range: Range<u32>,
    part: Option<u16>,
    cast_shadow: bool,
}

impl Chunk {
    fn new(lo: Vec3, hi: Vec3, range: Range<u32>, part: Option<u16>, cast_shadow: bool) -> Self {
        let center = offset(lo, hi).map(|p| p * 0.5);
        Self {
            center,
            half: delta(hi, center),
            range,
            part,
            cast_shadow,
        }
    }

    pub fn intact(chunks: &[Self], scenery: &Scenery, submit: impl FnMut(Range<u32>)) {
        Self::ranges(
            chunks.iter().rev(),
            scenery,
            |chunk| chunk.cast_shadow,
            submit,
        )
    }

    pub fn visible(
        chunks: &[Self],
        camera: Camera,
        scenery: &Scenery,
        submit: impl FnMut(Range<u32>),
    ) {
        Self::ranges(chunks.iter().rev(), scenery, Self::in_view(camera), submit)
    }

    pub fn overlays(
        chunks: &[Self],
        camera: Camera,
        scenery: &Scenery,
        submit: impl FnMut(Range<u32>),
    ) {
        Self::ranges(chunks.iter(), scenery, Self::in_view(camera), submit)
    }

    fn in_view(camera: Camera) -> impl Fn(&Self) -> bool {
        let [right, down, _] = camera.axes();
        let radius = [right.map(f32::abs), down.map(f32::abs)];
        let limits = [
            WIDTH as f32 / (2. * camera.zoom),
            HEIGHT as f32 / (2. * camera.zoom),
        ];
        move |chunk| {
            let d = delta(chunk.center, camera.center);
            dot(d, right).abs() <= limits[0] + dot(chunk.half, radius[0])
                && dot(d, down).abs() <= limits[1] + dot(chunk.half, radius[1])
        }
    }

    fn ranges<'a>(
        chunks: impl Iterator<Item = &'a Self>,
        scenery: &Scenery,
        include: impl Fn(&Self) -> bool,
        mut submit: impl FnMut(Range<u32>),
    ) {
        let mut batch: Option<Range<u32>> = None;
        for chunk in chunks {
            if chunk.part.is_some_and(|p| scenery.broken(p as usize)) || !include(chunk) {
                continue;
            }
            if let Some(active) = &mut batch {
                if active.start == chunk.range.end {
                    active.start = chunk.range.start;
                    continue;
                }
                if active.end == chunk.range.start {
                    active.end = chunk.range.end;
                    continue;
                }
                submit(active.clone());
            }
            batch = Some(chunk.range.clone());
        }
        if let Some(active) = batch {
            submit(active);
        }
    }
}

#[derive(Default)]
pub(super) struct Geometry {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub chunks: Vec<Chunk>,
    pub overlays: usize,
    #[cfg(test)]
    pub terrain: Range<u32>,
    pub ground: Range<u32>,
    pub models: Vec<Batch>,
    pub instances: Vec<Instance>,
}

impl Geometry {
    pub fn ceiling(&self) -> f32 {
        self.chunks
            .iter()
            .chain(self.models.iter().flat_map(|batch| &batch.chunks))
            .map(|chunk| chunk.center[2] + chunk.half[2])
            .fold(0., f32::max)
    }

    pub fn new(scenery: &Scenery) -> Self {
        let map = scenery.level();
        let mut mesh = Builder::default();
        let mut covered = vec![false; map.solids.len()];
        let mut dressed = vec![false; map.parts.len()];
        let mut fixtures = vec![false; map.lights.len()];
        let mut cover = |solid: Option<u16>, part: Option<u16>| {
            if let Some(flag) = solid.and_then(|i| covered.get_mut(usize::from(i))) {
                *flag = true;
            }
            if let Some(flag) = part.and_then(|i| dressed.get_mut(usize::from(i))) {
                *flag = true;
            }
        };

        mesh.floor(map);
        for item in &map.scenery {
            if item.banner && !scenery.banners {
                continue;
            }
            if let Some(model) = models::model(&item.mesh) {
                if let Some(slot) = item
                    .light
                    .filter(|_| item.replace)
                    .and_then(|i| fixtures.get_mut(usize::from(i)))
                {
                    *slot = true;
                }
                cover(item.solid.filter(|_| item.replace), item.part);
                model.instance(&mut mesh, item);
            }
        }
        for brush in &map.brushes {
            if brush.replace {
                cover(brush.solid, brush.part);
            }
        }
        for animation in &map.interactions.animations {
            if !animation.on_break || !animation.stages.is_empty() {
                cover(None, animation.part);
            }
        }
        if !map.atlas.is_empty() {
            for cutout in &map.cutouts {
                if cutout.validate().is_err() {
                    continue;
                }
                cover(cutout.solid, cutout.part);
                for &solid in &cutout.solids {
                    cover(Some(solid), None);
                }
                mesh.image(cutout);
            }
        }
        for (index, solid) in map.solids.iter().enumerate() {
            if !covered[index] {
                mesh.add(midpoint(solid), None, true, |m| m.solid(solid, map.ground));
            }
        }
        for brush in &map.brushes {
            mesh.brush(brush, map);
        }
        for (index, part) in map.parts.iter().enumerate() {
            if dressed[index] {
                continue;
            }
            let lo = vector(part.min);
            let hi = vector(part.max);
            if let Some(model) = models::model(&part.mesh) {
                model.fit(&mut mesh, lo, hi, index as u16);
            } else {
                mesh.add(vector(part.center()), Some(index as u16), true, |m| {
                    m.block(lo, hi, Paint::tile(part.material), 1.5)
                });
            }
        }

        for (index, lamp) in map.lights.iter().enumerate() {
            if fixtures[index] {
                continue;
            }
            let pos = vector(lamp.pos);
            mesh.add(pos, None, true, |m| {
                m.lantern(pos, map.floor(lamp.pos) as f32, index as u32, lamp.color)
            });
        }
        mesh.finish()
    }
}

fn midpoint(solid: &Solid) -> Vec3 {
    offset(vector(solid.min), vector(solid.max)).map(|n| n * 0.5)
}

#[derive(Clone, Copy)]
struct Paint {
    surface: u32,
    color: [u8; 3],
    period: f32,
}

impl Paint {
    fn tile(mat: Material) -> Self {
        use Material::*;
        let (surface, period) = match mat {
            Brick => (0, 144.),
            Timber => (1, 120.),
            Tile => (2, 176.),
            Steel => (3, 144.),
            Canvas => (4, 112.),
            Grass => (5, 194.),
            Stone => (6, 160.),
            Glass => (7, 96.),
            Sand => (8, 216.),
            Carpet => (9, 144.),
        };
        Self {
            surface,
            period,
            color: [255; 3],
        }
    }

    const fn solid(color: [u8; 3]) -> Self {
        Self {
            surface: PAINT,
            color,
            period: 1.,
        }
    }

    fn shade(mut self, amount: f32) -> Self {
        self.color = self.color.map(|c| (c as f32 * amount).round() as u8);
        self
    }
}

struct Bounds {
    lo: Vec3,
    hi: Vec3,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            lo: [f32::MAX; 3],
            hi: [f32::MIN; 3],
        }
    }
}

impl Bounds {
    fn include(&mut self, point: Vec3) {
        for (i, p) in point.into_iter().enumerate() {
            self.lo[i] = self.lo[i].min(p);
            self.hi[i] = self.hi[i].max(p);
        }
    }

    fn corners(&self) -> impl Iterator<Item = Vec3> + '_ {
        (0..8).map(move |mask| {
            std::array::from_fn(|i| {
                if mask & (1 << i) == 0 {
                    self.lo[i]
                } else {
                    self.hi[i]
                }
            })
        })
    }

    fn chunk(self, range: Range<u32>, part: Option<u16>, cast_shadow: bool) -> Chunk {
        Chunk::new(self.lo, self.hi, range, part, cast_shadow)
    }
}

#[derive(Default)]
struct Cell {
    bounds: Bounds,
    indices: Vec<u32>,
}

#[derive(Default)]
struct Builder {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    ground: Vec<u32>,
    overlays: Vec<Chunk>,
    overlay_indices: Vec<u32>,
    cells: BTreeMap<(Option<u16>, bool, i32, i32), Cell>,
    groups: BTreeMap<&'static str, models::Group>,
}

fn cross([ax, ay, az]: Vec3, [bx, by, bz]: Vec3) -> Vec3 {
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

fn offset(p: Vec3, d: Vec3) -> Vec3 {
    std::array::from_fn(|i| p[i] + d[i])
}

impl Builder {
    fn add(
        &mut self,
        origin: Vec3,
        part: Option<u16>,
        cast_shadow: bool,
        build: impl FnOnce(&mut Self),
    ) {
        let sector = (
            part,
            cast_shadow,
            (origin[0] as i32).div_euclid(CELL),
            (origin[1] as i32).div_euclid(CELL),
        );
        let start = self.vertices.len();
        build(self);
        if self.indices.is_empty() {
            return;
        }
        let cell = self.cells.entry(sector).or_default();
        for v in &self.vertices[start..] {
            cell.bounds.include(v.pos);
        }
        cell.indices.append(&mut self.indices);
    }

    fn finish(mut self) -> Geometry {
        let mut chunks = self.overlays;
        let overlays = chunks.len();
        self.indices.append(&mut self.overlay_indices);
        for ((part, cast_shadow, _, _), mut cell) in self.cells {
            let start = self.indices.len() as u32;
            self.indices.append(&mut cell.indices);
            chunks.push(
                cell.bounds
                    .chunk(start..self.indices.len() as u32, part, cast_shadow),
            );
        }
        let deck = self.indices.len() as u32;
        self.indices.append(&mut self.ground);
        let mut geometry = Geometry {
            #[cfg(test)]
            terrain: 0..self.indices.len() as u32,
            ground: deck..self.indices.len() as u32,
            vertices: self.vertices,
            indices: self.indices,
            chunks,
            overlays,
            models: Vec::new(),
            instances: vec![Instance::IDENTITY],
        };
        for group in self.groups.into_values() {
            group.batch(&mut geometry);
        }
        geometry
    }

    fn vertex(&mut self, pos: Vec3, normal: Vec3, paint: Paint) {
        let tangent = if normal[2].abs() > 0.75 {
            unit(cross([0., normal[2].signum(), 0.], normal))
        } else {
            unit(cross(normal, UP))
        };
        let down = cross(normal, tangent);
        let [r, g, b] = paint.color;
        self.vertices.push(Vertex {
            pos,
            normal,
            uv: [
                dot(pos, tangent) / paint.period,
                dot(pos, down) / paint.period,
            ],
            tint: [r, g, b, 255],
            surface: paint.surface,
        });
    }

    fn face(&mut self, points: [Vec3; 4], paint: Paint, shade: f32) {
        let normal = unit(cross(
            delta(points[2], points[0]),
            delta(points[3], points[1]),
        ));
        if dot(normal, normal) < 0.5 {
            return;
        }
        let i = self.vertices.len() as u32;
        for (j, point) in points.into_iter().enumerate() {
            self.vertex(
                point,
                normal,
                if j < 2 { paint.shade(shade) } else { paint },
            );
        }
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    fn cap(&mut self, points: &[Vec3], normal: Vec3, paint: Paint) {
        let start = self.vertices.len() as u32;
        for &p in points {
            self.vertex(p, normal, paint);
        }
        for i in 1..points.len() as u32 - 1 {
            if normal[2] > 0. {
                self.indices.extend([start, start + i, start + i + 1]);
            } else {
                self.indices.extend([start, start + i + 1, start + i]);
            }
        }
    }

    fn block(&mut self, lo: Vec3, hi: Vec3, paint: Paint, edge: f32) {
        let [x, y, z] = lo;
        let [w, h, height] = delta(hi, lo);
        let r = edge.min(w * 0.2).min(h * 0.2).min(height * 0.33);
        let ring = |inset: f32, level| {
            let a = r + inset;
            [
                [x + a, y + inset, level],
                [x + w - a, y + inset, level],
                [x + w - inset, y + a, level],
                [x + w - inset, y + h - a, level],
                [x + w - a, y + h - inset, level],
                [x + a, y + h - inset, level],
                [x + inset, y + h - a, level],
                [x + inset, y + a, level],
            ]
        };
        let bottom = ring(0., z);
        let rim = ring(0., hi[2] - r);
        let top = ring(r, hi[2]);
        let start = self.indices.len();
        self.cap(&top, UP, paint);
        let side = if z < 0. && hi[2] == 0. {
            self.ground.extend(self.indices.drain(start..));
            Paint::solid([107, 71, 54])
        } else {
            paint
        };
        for i in 0..8 {
            let j = (i + 1) % 8;
            self.face([bottom[i], bottom[j], rim[j], rim[i]], side, 0.66);
            self.face([rim[i], rim[j], top[j], top[i]], paint, 1.);
        }
        if z > 0. {
            self.cap(&bottom, [0., 0., -1.], paint.shade(0.55));
        }
    }

    fn solid(&mut self, solid: &Solid, ground: Material) {
        let lo = vector(solid.min);
        let hi = vector(solid.max);
        let hash = (solid.min.x * 17 + solid.min.y * 43 + solid.max.z * 3).unsigned_abs();
        let paint = Paint::tile(solid.material).shade(1. - (hash % 11) as f32 * 0.01);
        let bridge = ground == Material::Grass
            && matches!(solid.material, Material::Stone | Material::Timber)
            && (solid.min.z > 0 || solid.ramp != Ramp::Flat);
        if solid.ramp == Ramp::Flat && !bridge {
            self.block(lo, hi, paint, 2.5);
            return;
        }
        let bottom = [
            [lo[0], lo[1], lo[2]],
            [hi[0], lo[1], lo[2]],
            [hi[0], hi[1], lo[2]],
            [lo[0], hi[1], lo[2]],
        ];
        let top = bottom.map(|[x, y, _]| [x, y, solid.top(x as i32, y as i32) as f32]);
        if bridge {
            let mut deck = Paint::tile(solid.material);
            if solid.material == Material::Stone {
                deck.surface = PAVING;
            }
            let start = self.vertices.len();
            self.face(top, deck, 1.);
            for v in &mut self.vertices[start..] {
                v.uv = [v.pos[0] / deck.period, v.pos[1] / deck.period];
            }
        } else {
            self.face(top, paint, 1.);
        }
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.face([bottom[i], bottom[j], top[j], top[i]], paint, 0.52);
        }
        if lo[2] > 0. {
            self.cap(&bottom, [0., 0., -1.], paint.shade(0.55));
        }
    }
}
