use super::geometry::{Batch, Chunk, Geometry, Instance, Loads, Vertex};
use super::lighting::{self, Uniforms};
use super::textures::{self, descriptor, paint::Artwork, Key, Sheets};
use super::{
    delta, dot, vector, Decal, Finish, Projection, Scene, Vec3, HEIGHT, VOLUME_RANGE, WIDTH,
};
use crate::gfx::{Color, Rect};
use anyhow::Result;
use bulanci_core::arena::destruction::{Fragment, Terrain};
use bulanci_core::arena::Point;
use bytemuck::{Pod, Zeroable};
use std::ops::Range;
use wgpu::{self as gpu, util::DeviceExt};

const DEPTH: gpu::TextureFormat = gpu::TextureFormat::Depth24Plus;
const SUNLIGHT: gpu::TextureFormat = gpu::TextureFormat::Rg8Unorm;
const COLOR: gpu::TextureFormat = gpu::TextureFormat::Rgba8Unorm;
const SHADOW_SIDE: u32 = 2048;
const CONTACT: u32 = 2;
const GLOW: u32 = 3;
const STREAK: u32 = 4;
const CAST_SHADOW: u32 = 5;
const TUMBLE: u32 = 6;
const SCATTER: u32 = 1 << 12;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Billboard {
    area: [f32; 4],
    source: [f32; 4],
    feet: Vec3,
    tint: Color,
    kind: u32,
    slope: [f32; 2],
}

impl Billboard {
    fn format() -> gpu::VertexBufferLayout<'static> {
        const ATTRIBUTES: [gpu::VertexAttribute; 6] = gpu::vertex_attr_array![
            0=>Float32x4,1=>Float32x4,2=>Float32x3,3=>Unorm8x4,4=>Uint32,5=>Float32x2
        ];
        gpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as _,
            step_mode: gpu::VertexStepMode::Instance,
            attributes: &ATTRIBUTES,
        }
    }
}

impl Billboard {
    fn decal(mark: &Decal, volumes: &[Point]) -> Self {
        let normal = super::unit(vector(mark.normal));
        let (s, c) = mark.rotation.sin_cos();
        let ratio = match mark.finish {
            Finish::Splinter => 0.46,
            Finish::Rip => 0.54,
            Finish::Blood => 0.77,
            _ => 1.,
        };
        let slot = if mark.finish.clip_to_volume() {
            let origin = mark.pos + Point::new(0, 0, 1);
            volumes
                .iter()
                .position(|&p| p == origin)
                .map_or(0, |i| lighting::FIRST_VOLUME + i as u32)
        } else {
            0
        };
        let depth = (mark.radius * 0.42).clamp(2.4, 6.);
        Self {
            area: [mark.radius, mark.radius * ratio, c, s],
            source: [normal[0], normal[1], normal[2], depth],
            feet: vector(mark.pos),
            tint: mark.tint,
            kind: mark.finish as u32,
            slope: [slot as f32, VOLUME_RANGE],
        }
    }

    fn debris(fragment: &Fragment) -> Self {
        let [x, y, z] = fragment.half;
        let (kind, [r, g, b]) = Finish::for_material(fragment.material);
        Self {
            area: fragment.rotation,
            source: [
                x,
                y,
                z,
                (fragment.id.wrapping_mul(0x9e3779b9) >> 8) as f32 / 16777216.,
            ],
            feet: fragment.pos,
            tint: Color::new(r, g, b, ((fragment.life * 6.).min(1.) * 255.) as u8),
            kind: kind as u32,
            slope: [0.; 2],
        }
    }
}

struct Layers {
    marks: Range<u32>,
    debris: Range<u32>,
    shadows: u32,
    strokes: u32,
}

fn floor_gradient(map: Terrain<'_>, foot: Point) -> [f32; 2] {
    let top = foot + Point::new(0, 0, 5);
    let gradient = |offset: Point| {
        let a = map.floor(top + offset);
        let b = map.floor(top - offset);
        if a.abs_diff(foot.z) <= 5 && b.abs_diff(foot.z) <= 5 {
            (a - b) as f32 / 12.
        } else {
            0.
        }
    };
    [gradient(Point::new(6, 0, 0)), gradient(Point::new(0, 6, 0))]
}

fn sunlight_receiver(map: Terrain<'_>, foot: Point) -> Option<Point> {
    let drop = foot.z as f32 + 1.;
    let [x, y] = map.lighting.sun.map(|axis| (axis * drop).round() as i32);
    let below = Point::new(foot.x - x, foot.y - y, -1);
    let hit = map.trace(foot, below)?;
    (hit.normal.z > 0).then_some(hit.pos)
}

fn debris_shadow(sprites: &mut Vec<Billboard>, map: Terrain<'_>, fragment: &Fragment) {
    let [x, y, z] = fragment.pos.map(|v| v.round() as i32);
    let at = Point::new(x, y, z);
    let floor = Point {
        z: map.floor(at),
        ..at
    };
    let height = (fragment.pos[2] - floor.z as f32).max(0.);
    let [a, b, c] = fragment.half;
    let area = (a * b).max(b * c).max(c * a);
    let radius = area.sqrt();
    let style = Finish::for_material(fragment.material).0;
    let density = match style {
        Finish::Rip => 84.,
        Finish::Leaves => 70.,
        Finish::Splinter => 134.,
        Finish::Fracture => 55.,
        _ => 157.,
    } * (fragment.life * 6.).min(1.);
    let mut stamp = |surface: Point, kind, spread: f32, blur: f32, alpha: f32| {
        if alpha < 6. {
            return;
        }
        let [x, y, z] = fragment.half.map(|size| size * spread);
        sprites.push(Billboard {
            area: fragment.rotation,
            source: [x, y, z, blur],
            slope: floor_gradient(map, surface),
            feet: vector(surface),
            tint: Color::new(21, 13, 28, alpha as u8),
            kind,
        });
    };
    if height < 7. * radius {
        let opacity = density * radius / (radius + height * 1.4);
        stamp(floor, CONTACT, 1.52, 1.35 + height * 0.19, opacity);
    }
    let blur = 1. + height * 0.085;
    if area * 2. < blur * blur {
        return;
    }
    if let Some(receiver) = sunlight_receiver(map, at) {
        let drop = (fragment.pos[2] - receiver.z as f32).max(0.);
        let blur = 1. + drop * 0.085;
        let opacity = density * 0.56 * area / (area + blur * blur);
        stamp(receiver, CAST_SHADOW, 1.16, blur, opacity);
    }
}

struct Pipelines {
    terrain: gpu::RenderPipeline,
    bridge: gpu::RenderPipeline,
    canopy: gpu::RenderPipeline,
    ground: gpu::RenderPipeline,
    shadow: gpu::RenderPipeline,
    sky: gpu::RenderPipeline,
    clear_tile: gpu::RenderPipeline,
    sprites: gpu::RenderPipeline,
    marks: gpu::RenderPipeline,
    debris: gpu::RenderPipeline,
}

impl Pipelines {
    fn new(device: &gpu::Device) -> Self {
        let shader = device.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some("Arena lighting"),
            source: gpu::ShaderSource::Wgsl(
                concat!(
                    include_str!("world.wgsl"),
                    "\n",
                    include_str!("marks.wgsl"),
                    "\n",
                    include_str!("shards.wgsl")
                )
                .into(),
            ),
        });
        let max = gpu::BlendComponent {
            src_factor: gpu::BlendFactor::One,
            dst_factor: gpu::BlendFactor::One,
            operation: gpu::BlendOperation::Max,
        };
        let build = |vertex: &'static str,
                     fragment: &'static str,
                     buffers: &[Option<gpu::VertexBufferLayout>],
                     format,
                     blend,
                     depth| {
            device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
                label: Some(fragment),
                layout: None,
                vertex: gpu::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    buffers,
                    compilation_options: Default::default(),
                },
                primitive: gpu::PrimitiveState {
                    topology: if matches!(vertex, "billboard" | "stamp") {
                        gpu::PrimitiveTopology::TriangleStrip
                    } else {
                        gpu::PrimitiveTopology::TriangleList
                    },
                    front_face: gpu::FrontFace::Cw,
                    cull_mode: matches!(vertex, "mesh" | "shard").then_some(gpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: depth,
                multisample: Default::default(),
                fragment: Some(gpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    targets: &[Some(gpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: gpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let depth = |write| {
            Some(gpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(gpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            })
        };
        Self {
            terrain: build(
                "mesh",
                "surface",
                &[Some(Vertex::format()), Some(Instance::format())],
                COLOR,
                None,
                depth(true),
            ),
            bridge: build(
                "mesh",
                "bridge",
                &[Some(Vertex::format()), Some(Instance::format())],
                COLOR,
                Some(gpu::BlendState::ALPHA_BLENDING),
                depth(true),
            ),
            canopy: build(
                "mesh",
                "canopy",
                &[Some(Vertex::format()), Some(Instance::format())],
                COLOR,
                Some(gpu::BlendState::ALPHA_BLENDING),
                depth(false),
            ),
            ground: build(
                "mesh",
                "ground",
                &[Some(Vertex::format()), Some(Instance::format())],
                COLOR,
                None,
                depth(true),
            ),
            shadow: build(
                "sun_projection",
                "altitude",
                &[Some(Vertex::format()), Some(Instance::format())],
                SUNLIGHT,
                Some(gpu::BlendState {
                    color: max,
                    alpha: max,
                }),
                None,
            ),
            sky: build("backdrop", "sky", &[], COLOR, None, depth(false)),
            clear_tile: build(
                "backdrop",
                "clear_tile",
                &[],
                COLOR,
                None,
                Some(gpu::DepthStencilState {
                    depth_compare: Some(gpu::CompareFunction::Always),
                    ..depth(true).unwrap()
                }),
            ),
            marks: build(
                "stamp",
                "stain",
                &[Some(Billboard::format())],
                COLOR,
                Some(gpu::BlendState::ALPHA_BLENDING),
                None,
            ),
            debris: build(
                "shard",
                "filings",
                &[Some(Billboard::format())],
                COLOR,
                Some(gpu::BlendState::ALPHA_BLENDING),
                depth(false),
            ),
            sprites: build(
                "billboard",
                "figure",
                &[Some(Billboard::format())],
                COLOR,
                Some(gpu::BlendState::ALPHA_BLENDING),
                depth(false),
            ),
        }
    }
}

fn bind(
    device: &gpu::Device,
    pipeline: &gpu::RenderPipeline,
    uniforms: &gpu::Buffer,
    masks: &[(u32, &gpu::TextureView)],
) -> gpu::BindGroup {
    let mut entries = vec![gpu::BindGroupEntry {
        binding: 0,
        resource: uniforms.as_entire_binding(),
    }];
    entries.extend(masks.iter().map(|&(binding, view)| gpu::BindGroupEntry {
        binding,
        resource: gpu::BindingResource::TextureView(view),
    }));
    device.create_bind_group(&gpu::BindGroupDescriptor {
        label: Some("Arena illumination"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    })
}

struct Level {
    scenery: super::Scenery,
    artwork: Artwork,
    shadow: gpu::TextureView,
    sun: gpu::BindGroup,
    contacts: gpu::TextureView,
    lamps: lighting::Occlusion,
    retained: bool,
    uniforms: Uniforms,
    vertex: gpu::Buffer,
    index: gpu::Buffer,
    chunks: Vec<Chunk>,
    overlays: usize,
    ground: Range<u32>,
    models: Vec<Batch>,
    loads: Loads,
    instances: gpu::Buffer,
    surface: gpu::BindGroup,
    bridge: gpu::BindGroup,
    canopy: gpu::BindGroup,
    floor: gpu::BindGroup,
    actors: gpu::BindGroup,
    marks: gpu::BindGroup,
    debris: gpu::BindGroup,
}

impl Level {
    fn new(
        device: &gpu::Device,
        queue: &gpu::Queue,
        commands: &mut gpu::CommandEncoder,
        scenery: &super::Scenery,
        pipelines: &Pipelines,
        uniforms: &gpu::Buffer,
        previous: Option<Self>,
    ) -> Self {
        let map = scenery.level();
        let artwork = previous
            .map(|level| level.artwork)
            .filter(|art| art.matches(map))
            .unwrap_or_else(|| Artwork::new(device, queue, map));
        let geometry = Geometry::new(scenery);
        let vertex = device.create_buffer_init(&gpu::util::BufferInitDescriptor {
            label: Some("Arena geometry"),
            contents: bytemuck::cast_slice(&geometry.vertices),
            usage: gpu::BufferUsages::VERTEX,
        });
        let index = device.create_buffer_init(&gpu::util::BufferInitDescriptor {
            label: Some("Arena indices"),
            contents: bytemuck::cast_slice(&geometry.indices),
            usage: gpu::BufferUsages::INDEX,
        });
        let instances = device.create_buffer_init(&gpu::util::BufferInitDescriptor {
            label: Some("Scenery transforms"),
            contents: bytemuck::cast_slice(&geometry.instances),
            usage: gpu::BufferUsages::VERTEX,
        });
        let shadow = device
            .create_texture(&descriptor(
                "Sunlight",
                SHADOW_SIDE,
                SHADOW_SIDE,
                SUNLIGHT,
                gpu::TextureUsages::TEXTURE_BINDING | gpu::TextureUsages::RENDER_ATTACHMENT,
            ))
            .create_view(&Default::default());
        let camera = bind(
            device,
            &pipelines.shadow,
            uniforms,
            &[(4, artwork.cutouts())],
        );
        let lamps = lighting::Occlusion::new(device, scenery.terrain());
        let contacts = lighting::contact::bake(device, queue, scenery);
        let currents = textures::current::bake(device, queue, map);
        let masks = |sheet| {
            [
                (1, &shadow),
                (2, &lamps.view),
                (3, &contacts),
                (4, sheet),
                (5, &currents),
            ]
        };
        let level = Self {
            scenery: scenery.clone(),
            retained: false,
            uniforms: Uniforms::new(map, geometry.ceiling()),
            vertex,
            index,
            loads: Loads::new(device, &geometry, map),
            chunks: geometry.chunks,
            overlays: geometry.overlays,
            ground: geometry.ground,
            models: geometry.models,
            instances,
            surface: bind(
                device,
                &pipelines.terrain,
                uniforms,
                &masks(artwork.cutouts()),
            ),
            bridge: bind(
                device,
                &pipelines.bridge,
                uniforms,
                &masks(artwork.cutouts()),
            ),
            canopy: bind(
                device,
                &pipelines.canopy,
                uniforms,
                &masks(artwork.cutouts()),
            ),
            floor: bind(
                device,
                &pipelines.ground,
                uniforms,
                &masks(artwork.ground()),
            ),
            actors: bind(
                device,
                &pipelines.sprites,
                uniforms,
                &[(1, &shadow), (2, &lamps.view)],
            ),
            marks: bind(
                device,
                &pipelines.marks,
                uniforms,
                &[(1, &shadow), (2, &lamps.view)],
            ),
            debris: bind(
                device,
                &pipelines.debris,
                uniforms,
                &[(1, &shadow), (2, &lamps.view)],
            ),
            artwork,
            lamps,
            sun: camera,
            shadow,
            contacts,
        };
        level.sunlight(commands, &pipelines.shadow);
        level
    }

    fn sunlight(&self, commands: &mut gpu::CommandEncoder, pipeline: &gpu::RenderPipeline) {
        let mut pass = commands.begin_render_pass(&gpu::RenderPassDescriptor {
            label: Some("Bake sunlight"),
            color_attachments: &[Some(attachment(&self.shadow))],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.sun, &[]);
        pass.set_vertex_buffer(0, self.vertex.slice(..));
        pass.set_index_buffer(self.index.slice(..), gpu::IndexFormat::Uint32);
        pass.set_vertex_buffer(1, self.instances.slice(..));
        Chunk::intact(&self.chunks, &self.scenery, |range| {
            pass.draw_indexed(range, 0, 0..1)
        });
        for model in &self.models {
            Chunk::intact(&model.chunks, &self.scenery, |range| {
                draw_model(&mut pass, &self.instances, model.indices.clone(), range)
            });
        }
    }

    fn fracture(
        &mut self,
        queue: &gpu::Queue,
        commands: &mut gpu::CommandEncoder,
        scenery: &super::Scenery,
        pipeline: &gpu::RenderPipeline,
    ) {
        self.lamps.refresh(&self.scenery, scenery);
        lighting::contact::refresh(queue, &self.contacts, &self.scenery, scenery);
        self.scenery = scenery.clone();
        self.retained = false;
        self.sunlight(commands, pipeline);
    }
}

pub(super) fn draw_model(
    pass: &mut gpu::RenderPass<'_>,
    buffer: &gpu::Buffer,
    indices: Range<u32>,
    range: Range<u32>,
) {
    let offset = range.start as u64 * std::mem::size_of::<Instance>() as u64;
    pass.set_vertex_buffer(1, buffer.slice(offset..));
    pass.draw_indexed(indices, 0, 0..range.end - range.start);
}

fn attachment(view: &gpu::TextureView) -> gpu::RenderPassColorAttachment<'_> {
    gpu::RenderPassColorAttachment {
        view,
        resolve_target: None,
        depth_slice: None,
        ops: gpu::Operations {
            load: gpu::LoadOp::Clear(gpu::Color::BLACK),
            store: gpu::StoreOp::Store,
        },
    }
}

fn batch_by_sheet(sprites: &mut [(u32, Key, Billboard)]) {
    const SIZE: usize = 8;
    const COLS: usize = (WIDTH as usize).div_ceil(SIZE);
    const ROWS: usize = (HEIGHT as usize).div_ceil(SIZE);
    let mut occupied = [0u32; COLS * ROWS];
    let span = |a: f32, b: f32, limit: usize| {
        let lower = ((a.min(b) - 1.) as usize / SIZE).min(limit - 1);
        let upper = ((a.max(b) + 1.) as usize / SIZE).min(limit - 1);
        lower..=upper
    };
    for (layer, _, item) in sprites.iter_mut() {
        let [x, y, w, h] = item.area;
        let [x, y, w, h] = if item.kind == TUMBLE {
            let [s, c] = item.slope;
            let rw = (c * w).abs() + (s * h).abs();
            let rh = (s * w).abs() + (c * h).abs();
            [x + (w - rw) * 0.5, y + (h - rh) * 0.5, rw, rh]
        } else {
            item.area
        };
        let columns = span(x, x + w, COLS);
        let rows = span(y, y + h, ROWS);
        let range = |row: usize| row * COLS + columns.start()..=row * COLS + columns.end();
        let last = rows
            .clone()
            .flat_map(|r| &occupied[range(r)])
            .copied()
            .max()
            .unwrap_or(0);
        *layer = last + 1;
        for row in rows {
            occupied[range(row)].fill(*layer);
        }
    }
    sprites.sort_unstable_by_key(|(layer, key, _)| (*layer, *key));
}

#[cfg(test)]
#[test]
fn disjoint_sprites_share_draws_and_mirrored_sprites_keep_occlusion_order() {
    let mut sprites = Vec::new();
    for pair in 0..100 {
        let x = (pair % 10) as f32 * 64.;
        let y = (pair / 10) as f32 * 55.;
        let mut sprite = Billboard::zeroed();
        sprite.area = [x, y, 35., 37.];
        sprite.feet[0] = pair as f32;
        sprites.push((0, [2; 3], sprite));
        sprite.area = [x + 36., y + 24., -30., -14.];
        sprites.push((0, [1; 3], sprite));
    }
    batch_by_sheet(&mut sprites);
    assert!(sprites[..100]
        .iter()
        .all(|&(layer, key, _)| layer == 1 && key == [2; 3]));
    assert!(sprites[100..]
        .iter()
        .all(|&(layer, key, _)| layer == 2 && key == [1; 3]));
}

fn stream(device: &gpu::Device, count: usize) -> gpu::Buffer {
    device.create_buffer(&gpu::BufferDescriptor {
        label: Some("Arena billboards"),
        size: (count * std::mem::size_of::<Billboard>()) as u64,
        usage: gpu::BufferUsages::VERTEX | gpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(crate) struct Renderer {
    pipelines: Pipelines,
    depth: gpu::TextureView,
    depth_reader: gpu::BindGroup,
    background: Option<gpu::TextureView>,
    uniforms: gpu::Buffer,
    sky: gpu::BindGroup,
    level: Option<Level>,
    materials: [gpu::BindGroup; 3],
    leaves: gpu::BindGroup,
    sheets: Sheets,
    sprites: Vec<Billboard>,
    batches: Vec<(Key, Range<u32>)>,
    order: Vec<(usize, f32)>,
    layers: Vec<(u32, Key, Billboard)>,
    stream: gpu::Buffer,
}

impl Renderer {
    fn depth_target(
        device: &gpu::Device,
        pipelines: &Pipelines,
        [width, height]: [u32; 2],
    ) -> (gpu::TextureView, gpu::BindGroup) {
        let depth = device
            .create_texture(&descriptor(
                "Scene depth",
                width,
                height,
                DEPTH,
                gpu::TextureUsages::RENDER_ATTACHMENT | gpu::TextureUsages::TEXTURE_BINDING,
            ))
            .create_view(&Default::default());
        let depth_test = device.create_sampler(&gpu::SamplerDescriptor {
            label: Some("Surface mark clipping"),
            compare: Some(gpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let depth_reader = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: Some("Arena surface depth"),
            layout: &pipelines.marks.get_bind_group_layout(1),
            entries: &[
                gpu::BindGroupEntry {
                    binding: 7,
                    resource: gpu::BindingResource::TextureView(&depth),
                },
                gpu::BindGroupEntry {
                    binding: 8,
                    resource: gpu::BindingResource::Sampler(&depth_test),
                },
            ],
        });
        (depth, depth_reader)
    }

    pub fn new(device: &gpu::Device, queue: &gpu::Queue, size: [u32; 2]) -> Result<Self> {
        let pipelines = Pipelines::new(device);
        let materials = textures::materials(
            device,
            queue,
            [&pipelines.terrain, &pipelines.ground, &pipelines.bridge],
        )?;
        let leaves = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: Some("Overhead foliage"),
            layout: &pipelines.canopy.get_bind_group_layout(1),
            entries: &[gpu::BindGroupEntry {
                binding: 2,
                resource: gpu::BindingResource::Sampler(&textures::sampler(device)),
            }],
        });
        let sheets = Sheets::new(device, queue, &pipelines.sprites);
        let (depth, depth_reader) = Self::depth_target(device, &pipelines, size);
        let uniforms = device.create_buffer(&gpu::BufferDescriptor {
            label: Some("Arena camera and lights"),
            size: std::mem::size_of::<Uniforms>() as _,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sky = bind(device, &pipelines.sky, &uniforms, &[]);
        Ok(Self {
            materials,
            leaves,
            pipelines,
            depth,
            depth_reader,
            background: None,
            uniforms,
            sky,
            sheets,
            level: None,
            sprites: Vec::new(),
            batches: Vec::new(),
            order: Vec::new(),
            layers: Vec::new(),
            stream: stream(device, 512),
        })
    }

    fn prepare(
        &mut self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        scene: &Scene,
        map: Terrain<'_>,
    ) -> Layers {
        self.sprites.clear();
        self.batches.clear();
        self.order.clear();
        self.sheets.prune();
        let intersects = |point, radius: f32| {
            let [x, y] = scene.camera.project(point);
            let range = radius * scene.camera.zoom;
            x + range >= 0.
                && y + range >= 0.
                && x - range < WIDTH as f32
                && y - range < HEIGHT as f32
        };
        for caster in &scene.shadows {
            let foot = caster.floor;
            let radius = caster.radius;
            if !intersects(foot, 64. + radius * 2.) {
                continue;
            }
            let height = (caster.foot.z - foot.z).max(0) as f32;
            let contact = radius / (radius + height * 1.5);
            let reach = radius + height.min(radius) * 0.3;
            let shadow = Billboard {
                area: [reach * 1.35, reach, 0., 0.],
                slope: floor_gradient(map, foot),
                source: [0.; 4],
                feet: vector(foot),
                tint: Color::new(21, 13, 22, (187. * contact) as u8),
                kind: CONTACT,
            };
            self.sprites.push(shadow);
            let receiver = if height > 0. {
                let Some(pos) = sunlight_receiver(map, caster.foot) else {
                    continue;
                };
                pos
            } else {
                foot
            };
            let drop = (caster.foot.z - receiver.z).max(0) as f32;
            let penumbra = (drop * 0.075).min(radius);
            self.sprites.push(Billboard {
                kind: CAST_SHADOW,
                feet: vector(receiver),
                slope: if height > 0. {
                    floor_gradient(map, receiver)
                } else {
                    shadow.slope
                },
                area: [radius, radius, penumbra, 0.],
                tint: Color::new(23, 13, 31, (104. * radius / (radius + penumbra)) as u8),
                ..shadow
            });
        }
        for fragment in &scene.fragments {
            debris_shadow(&mut self.sprites, map, fragment);
        }
        let shadows = if scene.fragments.is_empty() {
            0
        } else {
            self.sprites.len() as u32
        };
        for (index, lamp) in map.lights.iter().enumerate() {
            if scene.broken_lights & (1u64 << index) != 0 {
                continue;
            }
            let [r, g, b] = lamp.color;
            let glow = scene.modulation(index);
            let size = lamp.radius as f32 * 0.19 * (0.68 + 0.32 * glow);
            if !intersects(lamp.pos, size) {
                continue;
            }
            self.sprites.push(Billboard {
                area: [size, size, 0., 0.],
                source: [0.; 4],
                feet: vector(lamp.pos),
                tint: Color::new(r, g, b, (180. * glow) as u8),
                kind: GLOW,
                slope: [0.; 2],
            });
        }
        for beam in &scene.streaks {
            let [x, y, z] = beam.to;
            self.sprites.push(Billboard {
                area: [x, y, z, beam.width],
                source: [0.; 4],
                feet: beam.from,
                tint: beam.tint,
                kind: STREAK,
                slope: [0., f32::from(beam.style as u8)],
            });
        }
        let count = self.sprites.len() as u32;
        let [_, _, front] = scene.camera.axes();
        self.order.extend(
            scene
                .sprites
                .iter()
                .enumerate()
                .map(|(i, s)| (i, dot(vector(s.feet), front))),
        );
        self.order.sort_by(|a, b| a.1.total_cmp(&b.1));
        for &(i, _) in &self.order {
            let item = &scene.sprites[i];
            let Some((key, source, screen)) = self.sheets.prepare(device, queue, item) else {
                continue;
            };
            let area = |r: Rect| [r.x, r.y, r.width, r.height];
            let (feet, kind, slope) = match item.projection {
                Projection::Volume { index, scatter } => {
                    let source = vector(scene.volumes[index as usize]);
                    let offset = dot(delta(vector(item.feet), source), front);
                    (
                        source,
                        (lighting::FIRST_VOLUME + index) | if scatter { SCATTER } else { 0 },
                        [offset, VOLUME_RANGE],
                    )
                }
                Projection::Tumble(roll) => {
                    let (s, c) = roll.sin_cos();
                    (vector(item.feet), TUMBLE, [s, c])
                }
                Projection::Upright => (
                    vector(item.feet),
                    u32::from(item.relief.is_some()),
                    floor_gradient(map, item.feet),
                ),
            };
            self.layers.push((
                0,
                key,
                Billboard {
                    area: area(screen),
                    source: area(source),
                    feet,
                    tint: item.tint,
                    kind,
                    slope,
                },
            ));
        }
        if self.layers.len() > 8 {
            batch_by_sheet(&mut self.layers);
        }
        for (_, key, sprite) in self.layers.drain(..) {
            let at = self.sprites.len() as u32;
            self.sprites.push(sprite);
            if let Some((_, range)) = self.batches.last_mut().filter(|(k, _)| *k == key) {
                range.end += 1;
            } else {
                self.batches.push((key, at..at + 1));
            }
        }
        let mark_start = self.sprites.len() as u32;
        self.sprites.extend(
            scene
                .decals
                .iter()
                .map(|mark| Billboard::decal(mark, &scene.volumes)),
        );
        let fragment_start = self.sprites.len();
        self.sprites
            .extend(scene.fragments.iter().map(Billboard::debris));
        self.sprites[fragment_start..]
            .sort_unstable_by(|a, b| dot(a.feet, front).total_cmp(&dot(b.feet, front)));
        let bytes = bytemuck::cast_slice(&self.sprites);
        if bytes.len() as u64 > self.stream.size() {
            self.stream = stream(device, self.sprites.len().next_power_of_two());
        }
        if !bytes.is_empty() {
            queue.write_buffer(&self.stream, 0, bytes);
        }
        Layers {
            marks: mark_start..fragment_start as u32,
            debris: fragment_start as u32..self.sprites.len() as u32,
            shadows,
            strokes: count,
        }
    }

    fn world_pass<'a>(
        &self,
        commands: &'a mut gpu::CommandEncoder,
        target: &gpu::TextureView,
        depth: Option<gpu::StoreOp>,
        load: gpu::LoadOp<f32>,
    ) -> gpu::RenderPass<'a> {
        let mut color = attachment(target);
        if matches!(load, gpu::LoadOp::Load) {
            color.ops.load = gpu::LoadOp::Load;
        }
        commands.begin_render_pass(&gpu::RenderPassDescriptor {
            label: Some("Arena depth and lighting"),
            color_attachments: &[Some(color)],
            depth_stencil_attachment: Some(gpu::RenderPassDepthStencilAttachment {
                view: &self.depth,
                depth_ops: depth.map(|store| gpu::Operations { load, store }),
                stencil_ops: None,
            }),
            ..Default::default()
        })
    }

    fn geometry(&self, pass: &mut gpu::RenderPass<'_>, level: &Level, camera: super::Camera) {
        pass.set_vertex_buffer(0, level.vertex.slice(..));
        pass.set_index_buffer(level.index.slice(..), gpu::IndexFormat::Uint32);
        for model in &level.models {
            Chunk::visible(&model.chunks, camera, &level.scenery, |range| {
                draw_model(
                    pass,
                    &level.instances,
                    model.indices_at(level.uniforms.zoom()),
                    range,
                )
            });
        }
        level.loads.draw(pass);
        pass.set_vertex_buffer(1, level.instances.slice(..));
        Chunk::visible(&level.chunks, camera, &level.scenery, |range| {
            pass.draw_indexed(range, 0, 0..1);
        });
    }

    fn scissor(&self, pass: &mut gpu::RenderPass<'_>, clip: &lighting::Region) {
        let texture = self.depth.texture();
        let [x, y, width, height] = crate::gpu::raster::region(
            [clip.left, clip.top, clip.width, clip.height],
            [texture.width(), texture.height()],
        );
        pass.set_scissor_rect(x, y, width, height);
    }

    fn terrain(
        &self,
        pass: &mut gpu::RenderPass<'_>,
        level: &Level,
        camera: super::Camera,
        clip: &lighting::Region,
    ) {
        let view = clip.camera(camera);
        pass.set_pipeline(&self.pipelines.terrain);
        pass.set_bind_group(0, &level.surface, &[]);
        pass.set_bind_group(1, &self.materials[0], &[]);
        self.geometry(pass, level, view);
        pass.set_pipeline(&self.pipelines.ground);
        pass.set_bind_group(0, &level.floor, &[]);
        pass.set_bind_group(1, &self.materials[1], &[]);
        pass.draw_indexed(level.ground.clone(), 0, 0..1);
        pass.set_pipeline(&self.pipelines.sky);
        pass.set_bind_group(0, &self.sky, &[]);
        pass.draw(0..3, 0..1);
        if let Some(area) = level.uniforms.passage_region(camera, clip) {
            self.scissor(pass, &area);
            pass.set_pipeline(&self.pipelines.bridge);
            pass.set_bind_group(0, &level.bridge, &[]);
            pass.set_bind_group(1, &self.materials[2], &[]);
            self.geometry(pass, level, area.camera(camera));
            self.scissor(pass, clip);
        }
        if level.uniforms.show_canopy() {
            pass.set_pipeline(&self.pipelines.canopy);
            pass.set_bind_group(0, &level.canopy, &[]);
            pass.set_bind_group(1, &self.leaves, &[]);
            Chunk::overlays(
                &level.chunks[..level.overlays],
                view,
                &level.scenery,
                |range| pass.draw_indexed(range, 0, 0..1),
            );
        }
    }

    pub fn draw(
        &mut self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        commands: &mut gpu::CommandEncoder,
        target: &gpu::TextureView,
        scene: &Scene,
    ) {
        let texture = target.texture();
        let size = [texture.width(), texture.height()];
        if self.depth.texture().size() != texture.size() {
            (self.depth, self.depth_reader) = Self::depth_target(device, &self.pipelines, size);
            self.background = None;
        }
        let map = scene.scenery.terrain();
        let layers = self.prepare(device, queue, scene, map);
        if self
            .level
            .as_ref()
            .is_none_or(|level| !level.scenery.same_level(&scene.scenery))
        {
            self.level = Some(Level::new(
                device,
                queue,
                commands,
                &scene.scenery,
                &self.pipelines,
                &self.uniforms,
                self.level.take(),
            ));
        }
        let level = self.level.as_mut().unwrap();
        if level.scenery != scene.scenery {
            level.fracture(queue, commands, &scene.scenery, &self.pipelines.shadow);
        }
        if level.loads.update(queue, &scene.falling) {
            level.retained = false;
        }
        let previous = level.uniforms;
        level.uniforms.raster = [
            WIDTH as f32 / size[0] as f32,
            HEIGHT as f32 / size[1] as f32,
            size[0] as f32,
            size[1] as f32,
        ];
        let flashes = level.uniforms.update(scene, &map);
        let changed = level
            .lamps
            .update(queue, map, &level.uniforms, flashes, scene);
        let region = level.uniforms.changed_lights(&previous, changed);
        let retain = region.is_some();
        let store = retain && !level.retained;
        level.retained = retain;
        if region.as_ref().is_none_or(|r| r.width > 0) {
            queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&level.uniforms));
        }
        if retain && self.background.is_none() {
            self.background = Some(
                device
                    .create_texture(&descriptor(
                        "Retained terrain",
                        size[0],
                        size[1],
                        COLOR,
                        gpu::TextureUsages::RENDER_ATTACHMENT | gpu::TextureUsages::COPY_SRC,
                    ))
                    .create_view(&Default::default()),
            );
        }
        let level = self.level.as_ref().unwrap();
        let clear = gpu::LoadOp::Clear(1.);
        if let Some(region) = region {
            let background = self.background.as_ref().unwrap();
            if store {
                let mut pass =
                    self.world_pass(commands, background, Some(gpu::StoreOp::Store), clear);
                self.terrain(&mut pass, level, scene.camera, &lighting::Region::FULL);
            } else if region.width > 0 {
                let mut pass = self.world_pass(
                    commands,
                    background,
                    Some(gpu::StoreOp::Store),
                    gpu::LoadOp::Load,
                );
                self.scissor(&mut pass, &region);
                pass.set_pipeline(&self.pipelines.clear_tile);
                pass.draw(0..3, 0..1);
                self.terrain(&mut pass, level, scene.camera, &region);
            }
            commands.copy_texture_to_texture(
                background.texture().as_image_copy(),
                target.texture().as_image_copy(),
                target.texture().size(),
            );
        }
        let stained = !layers.marks.is_empty();
        if stained {
            if !retain {
                let mut pass = self.world_pass(commands, target, Some(gpu::StoreOp::Store), clear);
                self.terrain(&mut pass, level, scene.camera, &lighting::Region::FULL);
            }
            let mut color = attachment(target);
            color.ops.load = gpu::LoadOp::Load;
            let mut pass = commands.begin_render_pass(&gpu::RenderPassDescriptor {
                label: Some("Project scars onto scene depth"),
                color_attachments: &[Some(color)],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipelines.marks);
            pass.set_bind_group(0, &level.marks, &[]);
            pass.set_bind_group(1, &self.depth_reader, &[]);
            pass.set_vertex_buffer(0, self.stream.slice(..));
            pass.draw(0..4, layers.marks);
        }
        let load_terrain = retain || stained;
        let mut pass = self.world_pass(
            commands,
            target,
            (!load_terrain).then_some(gpu::StoreOp::Discard),
            if load_terrain {
                gpu::LoadOp::Load
            } else {
                clear
            },
        );
        if !load_terrain {
            self.terrain(&mut pass, level, scene.camera, &lighting::Region::FULL);
        }
        if layers.shadows > 0 {
            pass.set_pipeline(&self.pipelines.sprites);
            pass.set_bind_group(0, &level.actors, &[]);
            pass.set_bind_group(1, &self.sheets.blank, &[]);
            pass.set_vertex_buffer(0, self.stream.slice(..));
            pass.draw(0..4, 0..layers.shadows);
        }
        if !layers.debris.is_empty() {
            pass.set_pipeline(&self.pipelines.debris);
            pass.set_bind_group(0, &level.debris, &[]);
            pass.set_vertex_buffer(0, self.stream.slice(..));
            pass.draw(0..36, layers.debris);
        }
        pass.set_pipeline(&self.pipelines.sprites);
        pass.set_bind_group(0, &level.actors, &[]);
        pass.set_vertex_buffer(0, self.stream.slice(..));
        if layers.strokes > layers.shadows {
            pass.set_bind_group(1, &self.sheets.blank, &[]);
            pass.draw(0..4, layers.shadows..layers.strokes);
        }
        for (key, range) in &self.batches {
            pass.set_bind_group(1, self.sheets.get(*key), &[]);
            pass.draw(0..4, range.clone());
        }
    }
}
