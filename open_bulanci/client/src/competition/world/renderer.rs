use super::geometry::{Batch, Chunk, Geometry, Instance, Vertex};
use super::lighting::{self, Uniforms};
use super::textures::{self, descriptor, paint::Artwork, Key, Sheets};
use super::{delta, dot, vector, Scene, Vec3, HEIGHT, VOLUME_RANGE, WIDTH};
use crate::gfx::{Color, Rect};
use anyhow::Result;
use bulanci_core::arena::destruction::Terrain;
use bulanci_core::arena::Point;
use bytemuck::{Pod, Zeroable};
use std::ops::Range;
use wgpu::{self as gpu, util::DeviceExt};

const DEPTH: gpu::TextureFormat = gpu::TextureFormat::Depth24Plus;
const MASK: gpu::TextureFormat = gpu::TextureFormat::R8Unorm;
const COLOR: gpu::TextureFormat = gpu::TextureFormat::Rgba8Unorm;
const SHADOW_SIDE: u32 = 2048;
const CONTACT: u32 = 2;
const GLOW: u32 = 3;
const STREAK: u32 = 4;
const CAST_SHADOW: u32 = 5;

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

struct Pipelines {
    terrain: gpu::RenderPipeline,
    ground: gpu::RenderPipeline,
    shadow: gpu::RenderPipeline,
    sky: gpu::RenderPipeline,
    sprites: gpu::RenderPipeline,
}

impl Pipelines {
    fn new(device: &gpu::Device) -> Self {
        let shader = device.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some("Arena lighting"),
            source: gpu::ShaderSource::Wgsl(include_str!("world.wgsl").into()),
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
                    topology: if vertex == "billboard" {
                        gpu::PrimitiveTopology::TriangleStrip
                    } else {
                        gpu::PrimitiveTopology::TriangleList
                    },
                    front_face: gpu::FrontFace::Cw,
                    cull_mode: (vertex == "mesh").then_some(gpu::Face::Back),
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
                MASK,
                Some(gpu::BlendState {
                    color: max,
                    alpha: max,
                }),
                None,
            ),
            sky: build("backdrop", "sky", &[], COLOR, None, depth(false)),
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
    ground: Range<u32>,
    models: Vec<Batch>,
    instances: gpu::Buffer,
    surface: gpu::BindGroup,
    floor: gpu::BindGroup,
    actors: gpu::BindGroup,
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
                MASK,
                gpu::TextureUsages::TEXTURE_BINDING | gpu::TextureUsages::RENDER_ATTACHMENT,
            ))
            .create_view(&Default::default());
        let camera = bind(
            device,
            &pipelines.shadow,
            uniforms,
            &[(4, artwork.cutouts())],
        );
        let lamps = lighting::Occlusion::new(device, queue, scenery.terrain());
        let contacts = lighting::contact::bake(device, queue, scenery);
        let masks = |sheet| [(1, &shadow), (2, &lamps.view), (3, &contacts), (4, sheet)];
        let level = Self {
            scenery: scenery.clone(),
            retained: false,
            uniforms: Uniforms::new(map),
            vertex,
            index,
            chunks: geometry.chunks,
            ground: geometry.ground,
            models: geometry.models,
            instances,
            surface: bind(
                device,
                &pipelines.terrain,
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
        self.lamps.refresh(queue, &self.scenery, scenery);
        lighting::contact::refresh(queue, &self.contacts, &self.scenery, scenery);
        self.scenery = scenery.clone();
        self.retained = false;
        self.sunlight(commands, pipeline);
    }
}

fn draw_model(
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
    background: Option<gpu::TextureView>,
    uniforms: gpu::Buffer,
    sky: gpu::BindGroup,
    level: Option<Level>,
    materials: [gpu::BindGroup; 2],
    sheets: Sheets,
    sprites: Vec<Billboard>,
    batches: Vec<(Key, Range<u32>)>,
    order: Vec<(usize, f32)>,
    layers: Vec<(u32, Key, Billboard)>,
    stream: gpu::Buffer,
}

impl Renderer {
    pub fn new(device: &gpu::Device, queue: &gpu::Queue) -> Result<Self> {
        let pipelines = Pipelines::new(device);
        let materials =
            textures::materials(device, queue, [&pipelines.terrain, &pipelines.ground])?;
        let sheets = Sheets::new(device, queue, &pipelines.sprites);
        let depth = device
            .create_texture(&descriptor(
                "Scene depth",
                WIDTH,
                HEIGHT,
                DEPTH,
                gpu::TextureUsages::RENDER_ATTACHMENT,
            ))
            .create_view(&Default::default());
        let uniforms = device.create_buffer(&gpu::BufferDescriptor {
            label: Some("Arena camera and lights"),
            size: std::mem::size_of::<Uniforms>() as _,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sky = bind(device, &pipelines.sky, &uniforms, &[]);
        Ok(Self {
            materials,
            pipelines,
            depth,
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
    ) -> u32 {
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
        for &(foot, radius) in &scene.shadows {
            if !intersects(foot, 64. + radius * 2.) {
                continue;
            }
            let shadow = Billboard {
                area: [radius * 1.35, radius, 0., 0.],
                slope: floor_gradient(map, foot),
                source: [0.; 4],
                feet: vector(foot),
                tint: Color::new(21, 13, 22, 187),
                kind: CONTACT,
            };
            self.sprites.push(shadow);
            self.sprites.push(Billboard {
                kind: CAST_SHADOW,
                tint: Color::new(23, 13, 31, 104),
                ..shadow
            });
        }
        for (index, lamp) in map.lights.iter().enumerate() {
            if scene.broken_lights & (1u64 << index) != 0 {
                continue;
            }
            let [r, g, b] = lamp.color;
            let size = lamp.radius as f32 * 0.19;
            if !intersects(lamp.pos, size) {
                continue;
            }
            self.sprites.push(Billboard {
                area: [size, size, 0., 0.],
                source: [0.; 4],
                feet: vector(lamp.pos),
                tint: Color::new(r, g, b, 180),
                kind: GLOW,
                slope: [0.; 2],
            });
        }
        for &(from, to, width, tint) in &scene.streaks {
            let [x, y, z] = vector(to);
            self.sprites.push(Billboard {
                area: [x, y, z, width],
                source: [0.; 4],
                feet: vector(from),
                tint,
                kind: STREAK,
                slope: [0.; 2],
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
            let (feet, kind, slope) = if let Some(index) = item.volume {
                let source = vector(scene.volumes[index as usize]);
                let offset = dot(delta(vector(item.feet), source), front);
                (
                    source,
                    lighting::FIRST_VOLUME + index,
                    [offset, VOLUME_RANGE],
                )
            } else {
                (
                    vector(item.feet),
                    u32::from(item.relief.is_some()),
                    floor_gradient(map, item.feet),
                )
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
        let bytes = bytemuck::cast_slice(&self.sprites);
        if bytes.len() as u64 > self.stream.size() {
            self.stream = stream(device, self.sprites.len().next_power_of_two());
        }
        if !bytes.is_empty() {
            queue.write_buffer(&self.stream, 0, bytes);
        }
        count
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

    fn terrain(&self, pass: &mut gpu::RenderPass<'_>, level: &Level, camera: super::Camera) {
        pass.set_pipeline(&self.pipelines.terrain);
        pass.set_bind_group(0, &level.surface, &[]);
        pass.set_bind_group(1, &self.materials[0], &[]);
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
        pass.set_vertex_buffer(1, level.instances.slice(..));
        Chunk::visible(&level.chunks, camera, &level.scenery, |range| {
            pass.draw_indexed(range, 0, 0..1);
        });
        pass.set_pipeline(&self.pipelines.ground);
        pass.set_bind_group(0, &level.floor, &[]);
        pass.set_bind_group(1, &self.materials[1], &[]);
        pass.draw_indexed(level.ground.clone(), 0, 0..1);
        pass.set_pipeline(&self.pipelines.sky);
        pass.set_bind_group(0, &self.sky, &[]);
        pass.draw(0..3, 0..1);
    }

    pub fn draw(
        &mut self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        commands: &mut gpu::CommandEncoder,
        target: &gpu::TextureView,
        scene: &Scene,
    ) {
        let map = scene.scenery.terrain();
        let count = self.prepare(device, queue, scene, map);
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
        let previous = level.uniforms;
        let flashes = level.uniforms.update(scene, &map);
        level
            .lamps
            .update(queue, map, &level.uniforms, flashes, &scene.volumes);
        let region = level.uniforms.changed_lights(&previous);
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
                        WIDTH,
                        HEIGHT,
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
                self.terrain(&mut pass, level, scene.camera);
            } else if region.width > 0 {
                let mut pass = self.world_pass(
                    commands,
                    background,
                    Some(gpu::StoreOp::Store),
                    gpu::LoadOp::Load,
                );
                pass.set_scissor_rect(region.left, region.top, region.width, region.height);
                self.terrain(&mut pass, level, region.camera(scene.camera));
            }
            commands.copy_texture_to_texture(
                background.texture().as_image_copy(),
                target.texture().as_image_copy(),
                target.texture().size(),
            );
        }
        let mut pass = self.world_pass(
            commands,
            target,
            (!retain).then_some(gpu::StoreOp::Discard),
            if retain { gpu::LoadOp::Load } else { clear },
        );
        if !retain {
            self.terrain(&mut pass, level, scene.camera);
        }
        pass.set_pipeline(&self.pipelines.sprites);
        pass.set_bind_group(0, &level.actors, &[]);
        pass.set_vertex_buffer(0, self.stream.slice(..));
        if count > 0 {
            pass.set_bind_group(1, &self.sheets.blank, &[]);
            pass.draw(0..4, 0..count);
        }
        for (key, range) in &self.batches {
            pass.set_bind_group(1, self.sheets.get(*key), &[]);
            pass.draw(0..4, range.clone());
        }
    }
}
