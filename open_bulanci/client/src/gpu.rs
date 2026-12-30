#[cfg(target_os = "android")]
use crate::android::Window;
use crate::gfx::{Canvas, Coverage, Image, Quad, Rect, Texture, HEIGHT, WIDTH};
use anyhow::{bail, Context, Result};
use std::collections::{hash_map::Entry, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use wgpu::{self as gpu, util::DeviceExt};
#[cfg(not(target_os = "android"))]
use winit::window::Window;

const FORMAT: gpu::TextureFormat = gpu::TextureFormat::Rgba8Unorm;
const MAX_IDLE_FRAMES: u8 = 120;
const SHEET_BYTE_BUDGET: u64 = 64 * 1024 * 1024;
const INITIAL_INSTANCE_BYTES: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorDepth {
    #[default]
    TrueColor,
    Rgb565,
}

struct SpriteSheet {
    image: Weak<Image>,
    binding: gpu::BindGroup,
    bytes: u64,
    idle_frames: u8,
}

impl SpriteSheet {
    fn new(
        device: &gpu::Device,
        queue: &gpu::Queue,
        pipeline: &gpu::RenderPipeline,
        texture: &Texture,
    ) -> Result<Self> {
        let max = device.limits().max_texture_dimension_2d;
        if texture.width() > max || texture.height() > max {
            bail!(
                "sprite sheet {}x{} exceeds device limit {max}",
                texture.width(),
                texture.height()
            );
        }
        let sheet = device.create_texture_with_data(
            queue,
            &image_descriptor(texture.width(), texture.height(), "Sprites"),
            gpu::util::TextureDataOrder::LayerMajor,
            &texture.0.rgba,
        );
        Ok(Self {
            image: Arc::downgrade(&texture.0),
            binding: bind(device, pipeline, &sheet.create_view(&Default::default()), 0),
            bytes: texture.0.rgba.len() as u64,
            idle_frames: 0,
        })
    }
}

fn trim_idle_sheets(sheets: &mut HashMap<usize, SpriteSheet>, mut excess: u64) {
    let mut idle: Vec<_> = sheets
        .iter()
        .filter(|(_, sheet)| sheet.idle_frames > 0)
        .map(|(&key, sheet)| (sheet.idle_frames, sheet.bytes, key))
        .collect();
    idle.sort_unstable();
    for (_, bytes, key) in idle.into_iter().rev() {
        sheets.remove(&key);
        if bytes >= excess {
            break;
        }
        excess -= bytes;
    }
}

#[derive(Clone, Copy)]
struct Bounds {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

impl Bounds {
    fn visible(quad: &Quad) -> Option<Self> {
        let axis = |index: usize, limit: u32| {
            let origin = quad.origin[index];
            let a = quad.across[index];
            let b = quad.down[index];
            let from = (origin + a.min(0.) + b.min(0.)).floor() as u32;
            let to = (origin + a.max(0.) + b.max(0.)).ceil() as u32;
            (from, to.min(limit))
        };
        let (left, right) = axis(0, WIDTH);
        let (top, bottom) = axis(1, HEIGHT);
        (left < right && top < bottom).then_some(Self {
            left,
            top,
            right,
            bottom,
        })
    }

    fn overlaps(&self, other: Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }

    fn include(&mut self, other: Self) {
        self.left = self.left.min(other.left);
        self.top = self.top.min(other.top);
        self.right = self.right.max(other.right);
        self.bottom = self.bottom.max(other.bottom);
    }

    fn copy(&self, encoder: &mut gpu::CommandEncoder, from: &gpu::Texture, to: &gpu::Texture) {
        let mut src = from.as_image_copy();
        let mut dst = to.as_image_copy();
        src.origin = gpu::Origin3d {
            x: self.left,
            y: self.top,
            z: 0,
        };
        dst.origin = src.origin;
        encoder.copy_texture_to_texture(
            src,
            dst,
            gpu::Extent3d {
                width: self.right - self.left,
                height: self.bottom - self.top,
                depth_or_array_layers: 1,
            },
        );
    }
}

#[derive(Default)]
struct Layer {
    draws: Vec<(usize, std::ops::Range<u32>)>,
    background: Option<Bounds>,
}

const GRID_SIZE: usize = 10;
const TILE_WIDTH: u32 = WIDTH.div_ceil(GRID_SIZE as u32);
const TILE_HEIGHT: u32 = HEIGHT.div_ceil(GRID_SIZE as u32);

type Tile = Vec<(Bounds, usize)>;

#[derive(Default)]
struct LayerGrid {
    tiles: [[Tile; GRID_SIZE]; GRID_SIZE],
    deepest: usize,
}

impl LayerGrid {
    fn clear(&mut self) {
        if self.deepest != 0 {
            for tile in self.tiles.iter_mut().flatten() {
                tile.clear();
            }
            self.deepest = 0;
        }
    }

    fn place(&mut self, area: Bounds, blend: bool) -> usize {
        if !blend && self.deepest == 0 {
            return 0;
        }
        let rows = (area.top / TILE_HEIGHT) as usize..area.bottom.div_ceil(TILE_HEIGHT) as usize;
        let columns = (area.left / TILE_WIDTH) as usize..area.right.div_ceil(TILE_WIDTH) as usize;
        let mut depth = 0;
        'search: for row in &self.tiles[rows.clone()] {
            for tile in &row[columns.clone()] {
                for &(rect, layer) in tile.iter().rev() {
                    if layer > depth && rect.overlaps(area) {
                        depth = layer;
                        if depth == self.deepest {
                            break 'search;
                        }
                    }
                }
            }
        }
        depth += usize::from(blend);
        if depth > 0 {
            self.deepest = self.deepest.max(depth);
            for row in &mut self.tiles[rows] {
                for tile in &mut row[columns.clone()] {
                    tile.push((area, depth));
                }
            }
        }
        depth
    }
}

#[derive(Default)]
struct DrawPlan {
    layers: Vec<Layer>,
    writes: LayerGrid,
    compacted: Vec<Quad>,
}

impl DrawPlan {
    fn prepare<'a>(
        &'a mut self,
        canvas: &'a Canvas,
        mut upload: impl FnMut(&Texture) -> Result<()>,
    ) -> Result<&'a [Quad]> {
        for layer in &mut self.layers {
            layer.draws.clear();
            layer.background = None;
        }
        self.writes.clear();
        self.compacted.clear();
        let mut instances = 0u32;
        let mut count = 1;
        if self.layers.is_empty() {
            self.layers.push(Layer::default());
        }
        for batch in &canvas.batches {
            let mut visible = batch
                .range
                .clone()
                .filter_map(|index| {
                    let area = Bounds::visible(&canvas.quads[index as usize])?;
                    Some((index, area))
                })
                .peekable();
            if visible.peek().is_none() {
                continue;
            }
            let masked = match batch.texture.coverage() {
                Coverage::Empty => continue,
                Coverage::Binary => false,
                Coverage::Translucent => true,
            };
            let key = batch.texture.key();
            upload(&batch.texture)?;
            for (source, area) in visible {
                let quad = &canvas.quads[source as usize];
                let index = instances;
                if source != index {
                    if self.compacted.is_empty() {
                        self.compacted
                            .extend_from_slice(&canvas.quads[..index as usize]);
                    }
                    self.compacted.push(*quad);
                }
                instances += 1;
                let blend = masked || quad.blends();
                let depth = self.writes.place(area, blend);
                if self.layers.len() <= depth {
                    self.layers.push(Layer::default());
                }
                count = count.max(depth + 1);
                let layer = &mut self.layers[depth];
                if blend {
                    layer.background.get_or_insert(area).include(area);
                }
                if let Some((sheet, range)) = layer.draws.last_mut() {
                    if *sheet == key && range.end == index {
                        range.end += 1;
                        continue;
                    }
                }
                layer.draws.push((key, index..index + 1));
            }
        }
        self.layers.truncate(count);
        Ok(if self.compacted.is_empty() {
            &canvas.quads[..instances as usize]
        } else {
            &self.compacted
        })
    }
}

#[derive(Default)]
struct CachedCanvas {
    instances: Vec<u8>,
    batches: Vec<(std::ops::Range<u32>, Weak<Image>)>,
    complete_upload: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reuse {
    None,
    Instances,
    Canvas,
}

impl CachedCanvas {
    fn reusable(&self, canvas: &Canvas) -> Reuse {
        if self.instances != bytemuck::cast_slice::<Quad, u8>(&canvas.quads) {
            return Reuse::None;
        }
        if self.batches.len() == canvas.batches.len()
            && self
                .batches
                .iter()
                .zip(&canvas.batches)
                .all(|((range, image), batch)| {
                    *range == batch.range && image.as_ptr() == Arc::as_ptr(&batch.texture.0)
                })
        {
            Reuse::Canvas
        } else if self.complete_upload {
            Reuse::Instances
        } else {
            Reuse::None
        }
    }

    fn record(&mut self, canvas: &Canvas, complete_upload: bool) {
        self.complete_upload = complete_upload;
        self.instances.clear();
        self.instances
            .extend_from_slice(bytemuck::cast_slice(&canvas.quads));
        self.batches
            .resize_with(canvas.batches.len(), || (0..0, Weak::new()));
        for ((range, image), batch) in self.batches.iter_mut().zip(&canvas.batches) {
            *range = batch.range.clone();
            if image.as_ptr() != Arc::as_ptr(&batch.texture.0) {
                *image = Arc::downgrade(&batch.texture.0);
            }
        }
    }
}

struct Display {
    window: Arc<Window>,
    surface: gpu::Surface<'static>,
    config: gpu::SurfaceConfiguration,
    max_side: u32,
    pipeline: gpu::RenderPipeline,
    binding: gpu::BindGroup,
    reconfigure: bool,
}

pub struct Renderer {
    world: Option<crate::competition::world::Renderer>,
    device: gpu::Device,
    lost: Arc<AtomicBool>,
    queue: gpu::Queue,
    sprites: gpu::RenderPipeline,
    sheets: HashMap<usize, SpriteSheet>,
    sheet_byte_budget: u64,
    instance_buffer: gpu::Buffer,
    logical: gpu::Texture,
    target: gpu::TextureView,
    background: gpu::Texture,
    background_binding: gpu::BindGroup,
    plan: DrawPlan,
    previous: Option<CachedCanvas>,
    display: Option<Display>,
    headless_submission: Option<gpu::SubmissionIndex>,
}

fn image_descriptor(
    width: u32,
    height: u32,
    label: &'static str,
) -> gpu::TextureDescriptor<'static> {
    gpu::TextureDescriptor {
        label: Some(label),
        size: gpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: gpu::TextureDimension::D2,
        format: FORMAT,
        usage: gpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    }
}

fn bind(
    device: &gpu::Device,
    pipeline: &gpu::RenderPipeline,
    view: &gpu::TextureView,
    group: u32,
) -> gpu::BindGroup {
    device.create_bind_group(&gpu::BindGroupDescriptor {
        label: Some("Sprite sheet"),
        layout: &pipeline.get_bind_group_layout(group),
        entries: &[gpu::BindGroupEntry {
            binding: 0,
            resource: gpu::BindingResource::TextureView(view),
        }],
    })
}

fn pipeline(
    device: &gpu::Device,
    shader: &gpu::ShaderModule,
    surface: Option<gpu::TextureFormat>,
    depth: ColorDepth,
) -> gpu::RenderPipeline {
    let attributes = gpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Unorm8x4, 5 => Uint32];
    let layout = [Some(gpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Quad>() as u64,
        step_mode: gpu::VertexStepMode::Instance,
        attributes: &attributes,
    })];
    let (vertex, fragment) = match surface {
        None if depth == ColorDepth::Rgb565 => ("quad", "sprite_rgb565"),
        None => ("quad", "sprite"),
        Some(f) if f.is_srgb() => ("screen", "present_srgb"),
        Some(_) => ("screen", "present"),
    };
    device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
        label: Some(fragment),
        layout: None,
        vertex: gpu::VertexState {
            module: shader,
            entry_point: Some(vertex),
            compilation_options: Default::default(),
            buffers: if surface.is_none() { &layout } else { &[] },
        },
        primitive: gpu::PrimitiveState {
            topology: gpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(gpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(gpu::ColorTargetState {
                format: surface.unwrap_or(FORMAT),
                blend: None,
                write_mask: gpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn instance_capacity(required: u64, limit: u64) -> Result<u64> {
    if required > limit {
        bail!("sprite instances need {required} bytes, exceeding the device limit of {limit}");
    }
    Ok(required
        .checked_next_power_of_two()
        .unwrap_or(limit)
        .min(limit))
}

fn vertex_buffer(device: &gpu::Device, capacity: u64) -> gpu::Buffer {
    device.create_buffer(&gpu::BufferDescriptor {
        label: Some("Sprite instances"),
        size: capacity,
        usage: gpu::BufferUsages::VERTEX | gpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn surface_extent(width: u32, height: u32, max_side: u32) -> Option<(u32, u32)> {
    if width == 0 || height == 0 || max_side == 0 {
        return None;
    }
    let longest = width.max(height);
    if longest <= max_side {
        return Some((width, height));
    }
    let scale = |side| {
        let pixels = u64::from(side) * u64::from(max_side) + u64::from(longest / 2);
        (pixels / u64::from(longest)).max(1) as u32
    };
    Some((scale(width), scale(height)))
}

impl Display {
    fn acquire(
        &mut self,
        device: &gpu::Device,
        lost: &AtomicBool,
    ) -> Result<Option<gpu::SurfaceTexture>> {
        let size = self.window.inner_size();
        let Some((width, height)) = surface_extent(size.width, size.height, self.max_side) else {
            self.reconfigure = true;
            return Ok(None);
        };
        if self.reconfigure || (width, height) != (self.config.width, self.config.height) {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(device, &self.config);
            self.reconfigure = false;
            if lost.load(Ordering::Relaxed) {
                return Ok(None);
            }
        }
        use gpu::CurrentSurfaceTexture::*;
        match self.surface.get_current_texture() {
            Success(output) => Ok(Some(output)),
            Suboptimal(output) => {
                self.reconfigure = true;
                Ok(Some(output))
            }
            Outdated => {
                self.reconfigure = true;
                Ok(None)
            }
            Timeout | Occluded => Ok(None),
            Lost => {
                lost.store(true, Ordering::Relaxed);
                Ok(None)
            }
            Validation if lost.load(Ordering::Relaxed) => Ok(None),
            Validation => bail!("invalid surface acquisition"),
        }
    }
}

impl Renderer {
    pub(crate) fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    pub async fn new(window: Option<Arc<Window>>) -> Result<Self> {
        Self::with_color_depth(window, ColorDepth::default()).await
    }

    pub async fn with_color_depth(window: Option<Arc<Window>>, depth: ColorDepth) -> Result<Self> {
        let descriptor = match &window {
            Some(window) => {
                gpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone()))
            }
            None => gpu::InstanceDescriptor::new_without_display_handle_from_env(),
        };
        let instance = gpu::util::new_instance_with_webgpu_detection(descriptor).await;
        let surface = window
            .as_ref()
            .map(|w| instance.create_surface(w.clone()))
            .transpose()?;
        let adapter = instance
            .request_adapter(&gpu::RequestAdapterOptions {
                compatible_surface: surface.as_ref(),
                ..Default::default()
            })
            .await
            .context("no compatible graphics adapter")?;
        let info = adapter.get_info();
        eprintln!("Graphics {:?} {}", info.backend, info.name);
        let limits = if info.backend == gpu::Backend::Gl {
            gpu::Limits::downlevel_webgl2_defaults()
        } else {
            gpu::Limits::downlevel_defaults()
        };
        let (device, queue) = adapter
            .request_device(&gpu::DeviceDescriptor {
                label: Some("OpenBulanci"),
                required_limits: limits.using_resolution(adapter.limits()),
                memory_hints: gpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await
            .context("requesting the graphics device")?;
        let lost = Arc::new(AtomicBool::new(false));
        let signal = lost.clone();
        device.set_device_lost_callback(move |_, _| signal.store(true, Ordering::Relaxed));
        let module = device.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some("Bulánci sprites"),
            source: gpu::ShaderSource::Wgsl(include_str!("sprites.wgsl").into()),
        });
        let sprites = pipeline(&device, &module, None, depth);
        let mut desc = image_descriptor(WIDTH, HEIGHT, "Game canvas");
        desc.usage |= gpu::TextureUsages::RENDER_ATTACHMENT
            | gpu::TextureUsages::COPY_SRC
            | gpu::TextureUsages::COPY_DST;
        let logical = device.create_texture(&desc);
        let target = logical.create_view(&Default::default());
        let mut desc = image_descriptor(WIDTH, HEIGHT, "Sprite background");
        desc.usage |= gpu::TextureUsages::COPY_DST;
        let background = device.create_texture(&desc);
        let background_binding = bind(
            &device,
            &sprites,
            &background.create_view(&Default::default()),
            1,
        );
        let display = if let (Some(surface), Some(window)) = (surface, window) {
            let size = window.inner_size();
            let mut config = surface
                .get_default_config(&adapter, size.width.max(1), size.height.max(1))
                .context("no supported display format")?;
            if let Some(format) = surface
                .get_capabilities(&adapter)
                .formats
                .into_iter()
                .find(|f| !f.is_srgb())
            {
                config.format = format;
            }
            config.present_mode = gpu::PresentMode::AutoVsync;
            let pipeline = pipeline(&device, &module, Some(config.format), depth);
            let binding = bind(&device, &pipeline, &target, 0);
            Some(Display {
                window,
                surface,
                config,
                max_side: device.limits().max_texture_dimension_2d,
                pipeline,
                binding,
                reconfigure: true,
            })
        } else {
            None
        };
        let instance_buffer = vertex_buffer(&device, INITIAL_INSTANCE_BYTES);
        Ok(Self {
            world: None,
            device,
            lost,
            queue,
            sprites,
            sheets: HashMap::new(),
            sheet_byte_budget: SHEET_BYTE_BUDGET,
            instance_buffer,
            logical,
            target,
            background,
            background_binding,
            plan: DrawPlan::default(),
            previous: None,
            display,
            headless_submission: None,
        })
    }

    fn prepare_canvas(&mut self, canvas: &Canvas) -> Result<bool> {
        if canvas.world.is_some() {
            self.previous = None;
        }
        let reuse = self
            .previous
            .as_ref()
            .map_or(Reuse::None, |last| last.reusable(canvas));
        let mut resident = 0;
        self.sheets.retain(|_, sheet| {
            if sheet.idle_frames >= MAX_IDLE_FRAMES || sheet.image.strong_count() == 0 {
                return false;
            }
            if reuse != Reuse::Canvas || sheet.idle_frames > 0 {
                sheet.idle_frames += 1;
            }
            resident += sheet.bytes;
            true
        });
        if reuse == Reuse::Canvas {
            return Ok(false);
        }
        let mut previous = self.previous.take().unwrap_or_default();
        let instances = self.plan.prepare(canvas, |texture| {
            let sheet = match self.sheets.entry(texture.key()) {
                Entry::Occupied(slot) => slot.into_mut(),
                Entry::Vacant(slot) => {
                    let sheet =
                        SpriteSheet::new(&self.device, &self.queue, &self.sprites, texture)?;
                    resident += sheet.bytes;
                    slot.insert(sheet)
                }
            };
            sheet.idle_frames = 0;
            Ok(())
        })?;
        if resident > self.sheet_byte_budget {
            trim_idle_sheets(&mut self.sheets, resident - self.sheet_byte_budget);
        }
        let bytes = bytemuck::cast_slice(instances);
        if bytes.len() as u64 > self.instance_buffer.size() {
            let size = instance_capacity(bytes.len() as u64, self.device.limits().max_buffer_size)?;
            self.instance_buffer = vertex_buffer(&self.device, size);
        }
        let complete_upload = instances.len() == canvas.quads.len();
        if !bytes.is_empty() && (reuse != Reuse::Instances || !complete_upload) {
            self.queue.write_buffer(&self.instance_buffer, 0, bytes);
        }
        if canvas.world.is_none()
            && std::mem::size_of_val(canvas.quads.as_slice()) as u64 <= INITIAL_INSTANCE_BYTES
        {
            previous.record(canvas, complete_upload);
            self.previous = Some(previous);
        }
        Ok(true)
    }

    fn render_canvas(&self, commands: &mut gpu::CommandEncoder, clear: bool) {
        for layer in &self.plan.layers {
            if layer.draws.is_empty() && !clear {
                continue;
            }
            if let Some(area) = layer.background {
                area.copy(commands, &self.logical, &self.background);
            }
            let mut pass = pass(commands, &self.target, clear && layer.background.is_none());
            pass.set_pipeline(&self.sprites);
            pass.set_vertex_buffer(0, self.instance_buffer.slice(..));
            pass.set_bind_group(1, &self.background_binding, &[]);
            for (key, range) in &layer.draws {
                pass.set_bind_group(0, &self.sheets[key].binding, &[]);
                pass.draw(0..4, range.clone());
            }
        }
    }

    pub fn draw(&mut self, canvas: &Canvas) -> Result<()> {
        if self.is_lost() {
            if self.display.is_some() {
                return Ok(());
            }
            bail!("graphics device lost");
        }
        let frame = if let Some(display) = self.display.as_mut() {
            if display.reconfigure {
                self.previous = None;
            }
            let Some(frame) = display.acquire(&self.device, &self.lost)? else {
                return Ok(());
            };
            Some(frame)
        } else {
            None
        };
        let redraw = self.prepare_canvas(canvas)?;
        if !redraw && frame.is_none() {
            return Ok(());
        }
        let mut commands = self.device.create_command_encoder(&Default::default());
        if redraw {
            if let Some(scene) = &canvas.world {
                if self.world.is_none() {
                    self.world = Some(crate::competition::world::Renderer::new(
                        &self.device,
                        &self.queue,
                    )?);
                }
                self.world.as_mut().unwrap().draw(
                    &self.device,
                    &self.queue,
                    &mut commands,
                    &self.target,
                    scene,
                );
            } else {
                self.world = None;
            }
            self.render_canvas(&mut commands, canvas.world.is_none());
        }
        if let (Some(frame), Some(display)) = (frame.as_ref(), self.display.as_ref()) {
            let backbuffer = frame.texture.create_view(&Default::default());
            let mut pass = pass(&mut commands, &backbuffer, true);
            let area = Rect::viewport(display.config.width, display.config.height);
            pass.set_viewport(area.x, area.y, area.width, area.height, 0.0, 1.0);
            pass.set_pipeline(&display.pipeline);
            pass.set_bind_group(0, &display.binding, &[]);
            pass.draw(0..4, 0..1);
        }
        let submission = self.queue.submit([commands.finish()]);
        if let Some(frame) = frame {
            self.queue.present(frame);
        } else if let Some(previous) = self.headless_submission.replace(submission) {
            self.wait_for_submission(previous)?;
        }
        Ok(())
    }

    fn wait_for_submission(&self, submission: gpu::SubmissionIndex) -> Result<()> {
        self.device.poll(gpu::PollType::Wait {
            submission_index: Some(submission),
            timeout: Some(std::time::Duration::from_secs(20)),
        })?;
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture(&self) -> Result<image::RgbaImage> {
        if self.is_lost() {
            bail!("graphics device lost");
        }
        let row = (WIDTH * 4).next_multiple_of(gpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let readback = self.device.create_buffer(&gpu::BufferDescriptor {
            label: Some("Screenshot"),
            size: u64::from(row) * u64::from(HEIGHT),
            usage: gpu::BufferUsages::COPY_DST | gpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut commands = self.device.create_command_encoder(&Default::default());
        commands.copy_texture_to_buffer(
            self.logical.as_image_copy(),
            gpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: gpu::TexelCopyBufferLayout {
                    bytes_per_row: Some(row),
                    ..Default::default()
                },
            },
            self.logical.size(),
        );
        let submission = self.queue.submit([commands.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        readback.slice(..).map_async(gpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.wait_for_submission(submission)?;
        rx.recv()??;
        let pixels = readback.slice(..).get_mapped_range()?;
        let mut image = image::RgbaImage::new(WIDTH, HEIGHT);
        for (src, dst) in pixels
            .chunks_exact(row as usize)
            .zip(image.chunks_exact_mut(WIDTH as usize * 4))
        {
            dst.copy_from_slice(&src[..dst.len()]);
        }
        Ok(image)
    }
}

fn pass<'a>(
    encoder: &'a mut gpu::CommandEncoder,
    view: &gpu::TextureView,
    clear: bool,
) -> gpu::RenderPass<'a> {
    encoder.begin_render_pass(&gpu::RenderPassDescriptor {
        color_attachments: &[Some(gpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: gpu::Operations {
                load: if clear {
                    gpu::LoadOp::Clear(gpu::Color::BLACK)
                } else {
                    gpu::LoadOp::Load
                },
                store: gpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod scenarios;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::gfx::Color;

    #[test]
    fn presentation_extent_handles_minimize_and_high_density_displays() {
        assert_eq!(surface_extent(0, 900, 4096), None);
        assert_eq!(surface_extent(1600, 0, 4096), None);
        assert_eq!(surface_extent(1600, 900, 4096), Some((1600, 900)));
        assert_eq!(surface_extent(12000, 9000, 8192), Some((8192, 6144)));
        assert_eq!(surface_extent(9000, 12000, 8192), Some((6144, 8192)));
        assert_eq!(surface_extent(1, u32::MAX, 4096), Some((1, 4096)));
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn destroyed_device_requires_a_fresh_renderer_for_the_same_canvas() -> Result<()> {
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(30, 40, 100, 100, Color::WHITE);
        canvas.draw_rectangle(60, 75, 120, 40, Color::new(80, 120, 160, 137));
        let make_renderer =
            || futures_lite::future::block_on(Renderer::with_color_depth(None, ColorDepth::Rgb565));
        let mut original = make_renderer()?;
        original.draw(&canvas)?;
        let expected = original.capture()?;
        assert_eq!(expected[(30, 40)].0, [248, 252, 248, 255]);
        original.device.destroy();
        original.device.poll(gpu::PollType::Poll)?;
        assert!(original.is_lost());
        assert!(original.draw(&canvas).is_err());
        assert!(original.capture().is_err());
        drop(original);
        let mut restored = make_renderer()?;
        assert!(!restored.is_lost());
        restored.draw(&canvas)?;
        assert!(restored.capture()? == expected);
        Ok(())
    }

    #[test]
    fn cached_canvas_requires_identical_geometry_tints_sources_and_batch_ranges() -> Result<()> {
        let first = Texture::from_rgba(2, 1, vec![255; 8])?;
        let second = Texture::from_rgba(2, 1, vec![127; 8])?;
        let mut canvas = Canvas::new();
        let mut stored = CachedCanvas::default();
        let paint = |canvas: &mut Canvas, middle: &Texture, x, source, tint| {
            canvas.clear();
            let rect = Rect::new(0., 0., 1., 1.);
            canvas.sprite(&first, None, rect, Color::WHITE);
            canvas.sprite(
                middle,
                Some(Rect::new(source, 0., 1., 1.)),
                Rect::new(x, 0., 1., 1.),
                tint,
            );
            canvas.sprite(&second, None, rect, Color::WHITE);
        };
        paint(&mut canvas, &first, 1., 0., Color::WHITE);
        stored.record(&canvas, true);
        assert_eq!(stored.reusable(&canvas), Reuse::Canvas);
        paint(&mut canvas, &second, 1., 0., Color::WHITE);
        assert_eq!(stored.reusable(&canvas), Reuse::Instances);
        paint(&mut canvas, &first, 2., 0., Color::WHITE);
        assert_eq!(stored.reusable(&canvas), Reuse::None);
        paint(&mut canvas, &first, 1., 1., Color::WHITE);
        assert_eq!(stored.reusable(&canvas), Reuse::None);
        paint(&mut canvas, &first, 1., 0., Color::BLACK);
        assert_eq!(stored.reusable(&canvas), Reuse::None);
        paint(&mut canvas, &first, 1., 0., Color::WHITE);
        assert_eq!(stored.reusable(&canvas), Reuse::Canvas);
        canvas.clear();
        drop(first);
        drop(second);
        assert!(stored
            .batches
            .iter()
            .all(|(_, image)| image.strong_count() == 0));
        Ok(())
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn animation_frame_changes_reuse_only_complete_instance_uploads() -> Result<()> {
        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let mut canvas = Canvas::new();
        let clear = Texture::from_rgba(1, 1, vec![0; 4])?;
        let red = Texture::from_rgba(1, 1, vec![255, 0, 0, 255])?;
        let blue = Texture::from_rgba(1, 1, vec![0, 0, 255, 255])?;
        let white = Texture::from_rgba(1, 1, vec![255; 4])?;
        for (frame, reuse, expected) in [
            (&red, Reuse::None, [255, 0, 0, 255]),
            (&blue, Reuse::Instances, [0, 0, 255, 255]),
            (&clear, Reuse::Instances, [0, 0, 0, 255]),
            (&clear, Reuse::Canvas, [0, 0, 0, 255]),
            (&red, Reuse::None, [255, 0, 0, 255]),
        ] {
            canvas.clear();
            canvas.sprite(frame, None, Rect::new(1., 0., 1., 1.), Color::WHITE);
            canvas.sprite(&white, None, Rect::new(2., 0., 1., 1.), Color::WHITE);
            if let Some(previous) = &renderer.previous {
                assert_eq!(previous.reusable(&canvas), reuse);
            }
            renderer.draw(&canvas)?;
            let image = renderer.capture()?;
            assert_eq!(image[(1, 0)].0, expected);
            assert_eq!(image[(2, 0)].0, [255; 4]);
        }
        Ok(())
    }

    #[test]
    fn visible_instances_close_batch_gaps_without_reordering_blends() -> Result<()> {
        let mut plan = DrawPlan::default();
        let mut canvas = Canvas::new();
        let hidden = Texture::from_rgba(1, 1, vec![255; 4])?;
        canvas.draw_rectangle(0, 0, 5, 5, Color::WHITE);
        canvas.sprite(&hidden, None, Rect::new(-8., 0., 8., 8.), Color::WHITE);
        let upload = |texture: &Texture| {
            assert_ne!(texture.key(), hidden.key());
            Ok(())
        };
        let prefix = plan.prepare(&canvas, upload)?;
        assert_eq!(prefix.len(), 1);
        assert_eq!(prefix.as_ptr(), canvas.quads.as_ptr());
        canvas.draw_rectangle(2, 0, 6, 6, Color::BLACK);
        canvas.draw_rectangle(0, HEIGHT as i32, 4, 4, Color::WHITE);
        canvas.draw_rectangle(1, 1, 3, 3, Color::new(1, 2, 3, 127));
        let packed = plan.prepare(&canvas, upload)?;
        assert_eq!(packed.len(), 3);
        assert_eq!(packed[0].origin, [0., 0.]);
        assert_eq!(packed[1].origin, [2., 0.]);
        assert_eq!(packed[2].origin, [1., 1.]);
        let white = canvas.batches[0].texture.key();
        assert_eq!(plan.layers[0].draws, [(white, 0..2)]);
        assert_eq!(plan.layers[1].draws, [(white, 2..3)]);
        canvas.clear();
        canvas.draw_rectangle(-1, -1, 1, 1, Color::BLACK);
        assert!(plan.prepare(&canvas, upload)?.is_empty());
        assert!(plan.layers[0].draws.is_empty());
        canvas.draw_rectangle(1, 2, 1, 1, Color::BLACK);
        let only = plan.prepare(&canvas, upload)?;
        assert_eq!(only.len(), 1);
        assert_eq!(only[0].origin, [1., 2.]);
        Ok(())
    }

    #[test]
    fn empty_frames_skip_uploads_and_only_partial_masks_read_the_background() -> Result<()> {
        let empty = Texture::from_rgba(1, 1, vec![30, 50, 90, 0])?;
        let keyed = Texture::from_rgba(2, 1, vec![0, 0, 0, 0, 30, 50, 90, 255])?;
        let partial = Texture::from_rgba(2, 1, vec![0, 0, 0, 255, 30, 50, 90, 254])?;
        let mut canvas = Canvas::new();
        for texture in [&empty, &keyed, &empty, &partial] {
            canvas.sprite(texture, None, Rect::new(1., 2., 2., 1.), Color::WHITE);
        }
        let mut plan = DrawPlan::default();
        let mut uploads = Vec::new();
        let instances = plan.prepare(&canvas, |texture| {
            uploads.push(texture.key());
            Ok(())
        })?;
        assert_eq!(uploads, [keyed.key(), partial.key()]);
        assert_eq!(instances.len(), 2);
        assert_eq!(plan.layers.len(), 2);
        assert_eq!(plan.layers[0].draws, [(keyed.key(), 0..1)]);
        assert!(plan.layers[0].background.is_none());
        assert_eq!(plan.layers[1].draws, [(partial.key(), 1..2)]);
        assert!(plan.layers[1].background.is_some());
        Ok(())
    }

    #[test]
    fn instance_buffer_growth_respects_the_adapter_limit() -> Result<()> {
        assert_eq!(instance_capacity(65_568, 256_000)?, 131_072);
        assert_eq!(instance_capacity(65_568, 96_000)?, 96_000);
        assert!(instance_capacity(96_048, 96_000).is_err());
        Ok(())
    }

    #[test]
    fn tile_boundaries_preserve_exact_blend_dependencies() {
        let mut grid = LayerGrid::default();
        for cell in [TILE_WIDTH, TILE_HEIGHT, WIDTH - 1, HEIGHT - 1] {
            grid.clear();
            let mut writes: Vec<(Bounds, usize)> = Vec::new();
            for y in (0..HEIGHT).step_by(cell as usize) {
                for x in (0..WIDTH).step_by(cell as usize) {
                    for (inset, blend) in [(0, false), (1, true), (2, true), (1, false), (0, true)]
                    {
                        let area = Bounds {
                            left: x.saturating_sub(inset),
                            top: y.saturating_sub(inset),
                            right: (x + cell).min(WIDTH),
                            bottom: (y + cell).min(HEIGHT),
                        };
                        let dependency = writes
                            .iter()
                            .filter(|(rect, _)| rect.overlaps(area))
                            .map(|&(_, depth)| depth)
                            .max()
                            .unwrap_or(0);
                        let depth = dependency + usize::from(blend);
                        assert_eq!(grid.place(area, blend), depth);
                        writes.push((area, depth));
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn fitted_display_preserves_thin_strokes_and_expands_whole_pixels() -> Result<()> {
        let renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let shader = renderer
            .device
            .create_shader_module(gpu::ShaderModuleDescriptor {
                label: None,
                source: gpu::ShaderSource::Wgsl(include_str!("sprites.wgsl").into()),
            });
        let display = pipeline(
            &renderer.device,
            &shader,
            Some(FORMAT),
            ColorDepth::TrueColor,
        );
        let stripes = Texture::from_rgba(
            4,
            4,
            (0..16)
                .flat_map(|i| {
                    let red = if i % 4 == 0 { 240 } else { 0 };
                    let green = if i / 4 == 3 { 240 } else { 0 };
                    [red, green, 0, 255]
                })
                .collect(),
        )?;
        let sheet = SpriteSheet::new(&renderer.device, &renderer.queue, &display, &stripes)?;
        let mut commands = renderer.device.create_command_encoder(&Default::default());
        {
            let mut draw = pass(&mut commands, &renderer.target, true);
            draw.set_pipeline(&display);
            draw.set_bind_group(0, &sheet.binding, &[]);
            for size in [2, 3, 4, 8] {
                draw.set_viewport((size * 8) as f32, 0., size as f32, size as f32, 0., 1.);
                draw.draw(0..4, 0..1);
            }
        }
        renderer.queue.submit([commands.finish()]);
        let pixels = renderer.capture()?;
        for (size, intensity, stroke) in [(2, 120, 1), (3, 180, 1), (4, 240, 1), (8, 240, 2)] {
            for y in 0..size {
                for x in 0..size {
                    let red = if x < stroke { intensity } else { 0 };
                    let green = if y >= size - stroke { intensity } else { 0 };
                    assert_eq!(
                        pixels[(size * 8 + x, y)].0,
                        [red, green, 0, 255],
                        "{size} at ({x}, {y})"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn scene_changes_trim_idle_sheets_and_restore_pixels_after_seeking() -> Result<()> {
        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        renderer.sheet_byte_budget = 12;
        let first = Texture::from_rgba(1, 1, vec![13, 0, 0, 255])?;
        let second = Texture::from_rgba(2, 1, [0, 29, 0, 255].repeat(2))?;
        let third = Texture::from_rgba(1, 1, vec![0, 0, 47, 255])?;
        let draw = |renderer: &mut Renderer, frames: &[&Texture]| {
            let mut canvas = Canvas::new();
            for (x, texture) in frames.iter().enumerate() {
                let area = Rect::new(x as f32, 0., 1., 1.);
                canvas.sprite(texture, None, area, Color::WHITE);
            }
            renderer.draw(&canvas)
        };
        draw(&mut renderer, &[&first])?;
        let original = renderer.capture()?;
        draw(&mut renderer, &[&second])?;
        assert_eq!(renderer.sheets.len(), 2);
        draw(&mut renderer, &[&third])?;
        assert!(!renderer.sheets.contains_key(&first.key()));
        assert!(renderer.sheets.contains_key(&second.key()));
        draw(&mut renderer, &[&first])?;
        assert!(!renderer.sheets.contains_key(&second.key()));
        assert!(renderer.sheets.contains_key(&third.key()));
        assert!(renderer.capture()? == original);
        draw(&mut renderer, &[&first, &second, &third])?;
        assert_eq!(renderer.sheets.len(), 3);
        let pixels = renderer.capture()?;
        assert_eq!(pixels[(0, 0)].0, [13, 0, 0, 255]);
        assert_eq!(pixels[(1, 0)].0, [0, 29, 0, 255]);
        assert_eq!(pixels[(2, 0)].0, [0, 0, 47, 255]);
        draw(&mut renderer, &[])?;
        assert!(
            renderer
                .sheets
                .values()
                .map(|sheet| sheet.bytes)
                .sum::<u64>()
                <= 12
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn offscreen_and_idle_sprites_do_not_hold_gpu_textures() -> Result<()> {
        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let mut canvas = Canvas::new();
        let width = renderer.device.limits().max_texture_dimension_2d + 1;
        let hidden = Texture::from_rgba(width, 1, vec![255; width as usize * 4])?;
        let sprite = Texture::from_rgba(1, 1, vec![12, 34, 56, 255])?;
        let dest = Rect::new(1., 1., 10., 10.);
        let initial_capacity = renderer.instance_buffer.size();
        for _ in 0..2048 {
            canvas.sprite(
                &hidden,
                None,
                Rect::new(WIDTH as f32, 0., width as f32, 1.),
                Color::WHITE,
            );
        }
        canvas.sprite(&sprite, None, dest, Color::WHITE);
        renderer.draw(&canvas)?;
        assert_eq!(renderer.instance_buffer.size(), initial_capacity);
        assert!(renderer.previous.is_none());
        assert_eq!(renderer.sheets.len(), 1);
        let first = renderer.capture()?;
        assert_eq!(first[(1, 1)].0, [12, 34, 56, 255]);
        canvas.clear();
        for _ in 0..=MAX_IDLE_FRAMES {
            renderer.draw(&canvas)?;
        }
        assert!(renderer.sheets.is_empty());
        canvas.sprite(&sprite, None, dest, Color::WHITE);
        renderer.draw(&canvas)?;
        assert!(renderer.capture()? == first);
        Ok(())
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn offscreen_blending_clipping_and_source_rects() {
        let mut renderer = futures_lite::future::block_on(Renderer::new(None)).unwrap();
        let mut c = Canvas::new();
        let sheet = Texture::from_rgba(2, 1, vec![255, 0, 0, 255, 0, 200, 100, 255]).unwrap();
        c.sprite(
            &sheet,
            Some(Rect::new(1., 0., 1., 1.)),
            Rect::new(-8., 4., 32., 32.),
            Color::WHITE,
        );
        c.draw_rectangle(10, 10, 12, 12, Color::new(200, 0, 0, 128));
        c.draw_circle(770, 570, 10., Color::WHITE);
        renderer.draw(&c).unwrap();
        let pixels = renderer.capture().unwrap();
        assert_eq!(pixels[(0, 4)].0, [0, 200, 100, 255]);
        assert_eq!(pixels[(23, 35)].0, [0, 200, 100, 255]);
        assert_eq!(pixels[(24, 35)].0, [0, 0, 0, 255]);
        assert_eq!(pixels[(15, 15)].0, [101, 99, 49, 255]);
        assert_eq!(pixels[(770, 570)].0, [255; 4]);
        assert_eq!(pixels[(760, 560)].0, [0, 0, 0, 255]);
        let sprite_key = sheet.key();
        drop(sheet);
        c.clear();
        renderer.draw(&c).unwrap();
        assert!(!renderer.sheets.contains_key(&sprite_key));
        assert_eq!(renderer.sheets.len(), 1);
        drop(c);
        renderer.draw(&Canvas::new()).unwrap();
        assert!(renderer.sheets.is_empty());
        assert_eq!(renderer.capture().unwrap()[(15, 15)].0, [0, 0, 0, 255]);
    }

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn overlapping_masks_read_the_current_destination_in_both_display_modes() {
        let mut canvas = Canvas::new();
        let base = [33, 201, 88];
        let src = [217, 14, 143];
        let ramp = Texture::from_rgba(
            256,
            1,
            (0..=255)
                .flat_map(|alpha| [src[0], src[1], src[2], alpha])
                .collect(),
        )
        .unwrap();
        canvas.draw_rectangle(0, 0, 512, 3, Color::new(base[0], base[1], base[2], 255));
        for y in 0..3 {
            canvas.sprite(&ramp, None, Rect::new(0., y as f32, 256., 1.), Color::WHITE);
        }
        canvas.sprite(
            &ramp,
            None,
            Rect::new(0., 1., 256., 1.),
            Color::new(255, 255, 255, 191),
        );
        canvas.draw_rectangle(0, 2, 256, 1, Color::new(10, 115, 254, 163));
        for depth in [ColorDepth::TrueColor, ColorDepth::Rgb565] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth)).unwrap();
            renderer.draw(&canvas).unwrap();
            let pixels = renderer.capture().unwrap();
            for x in 0..=255 {
                for channel in 0..3 {
                    let mask = match depth {
                        ColorDepth::TrueColor => 255,
                        ColorDepth::Rgb565 => [248, 252, 248][channel],
                    };
                    let dst = i32::from(base[channel]) & mask;
                    let fg = i32::from(src[channel]);
                    let first = if x == 0 {
                        i32::from(base[channel])
                    } else {
                        dst + (fg - dst) * x / 255
                    };
                    let dst = first & mask;
                    let alpha = (x - 64).max(0);
                    let second = if alpha == 0 {
                        first
                    } else {
                        dst + (fg - dst) * alpha / 255
                    };
                    let fill = [10, 115, 254][channel];
                    let solid = fill + (dst - fill) * (255 - 163) / 255;
                    for (y, expected) in [first, second, solid].into_iter().enumerate() {
                        assert_eq!(
                            i32::from(pixels[(x as u32, y as u32)][channel]),
                            expected & mask,
                            "{depth:?}, channel {channel}, alpha {x}, row {y}"
                        );
                    }
                }
            }
        }
    }
}
