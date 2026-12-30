use crate::gfx::{Canvas, Image, Quad, Rect, Texture, HEIGHT, WIDTH};
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use wgpu::{self as gpu, util::DeviceExt};
use winit::window::Window;

const FORMAT: gpu::TextureFormat = gpu::TextureFormat::Rgba8Unorm;

struct SpriteSheet {
    image: Weak<Image>,
    binding: gpu::BindGroup,
}

struct Display {
    instance: gpu::Instance,
    window: Arc<Window>,
    surface: gpu::Surface<'static>,
    config: gpu::SurfaceConfiguration,
    pipeline: gpu::RenderPipeline,
    binding: gpu::BindGroup,
    reconfigure: bool,
}

pub struct Renderer {
    device: gpu::Device,
    queue: gpu::Queue,
    sprites: gpu::RenderPipeline,
    sheets: HashMap<usize, SpriteSheet>,
    instance_buffer: gpu::Buffer,
    logical: gpu::Texture,
    target: gpu::TextureView,
    display: Option<Display>,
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
) -> gpu::BindGroup {
    device.create_bind_group(&gpu::BindGroupDescriptor {
        label: Some("Sprite sheet"),
        layout: &pipeline.get_bind_group_layout(0),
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
) -> gpu::RenderPipeline {
    let attributes = gpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Unorm8x4, 5 => Uint32];
    let layout = [Some(gpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Quad>() as u64,
        step_mode: gpu::VertexStepMode::Instance,
        attributes: &attributes,
    })];
    let (vertex, fragment) = match surface {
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
                blend: surface.is_none().then_some(gpu::BlendState::ALPHA_BLENDING),
                write_mask: gpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn vertex_buffer(device: &gpu::Device, capacity: u64) -> gpu::Buffer {
    device.create_buffer(&gpu::BufferDescriptor {
        label: Some("Sprite instances"),
        size: capacity,
        usage: gpu::BufferUsages::VERTEX | gpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Display {
    fn acquire(&mut self, device: &gpu::Device) -> Result<Option<gpu::SurfaceTexture>> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(None);
        }
        if self.reconfigure || (size.width, size.height) != (self.config.width, self.config.height)
        {
            self.config.width = size.width;
            self.config.height = size.height;
            self.surface.configure(device, &self.config);
            self.reconfigure = false;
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
                self.surface = self.instance.create_surface(self.window.clone())?;
                self.reconfigure = true;
                Ok(None)
            }
            Validation => bail!("invalid surface acquisition"),
        }
    }
}

impl Renderer {
    pub async fn new(window: Option<Arc<Window>>) -> Result<Self> {
        let instance =
            gpu::Instance::new(gpu::InstanceDescriptor::new_without_display_handle_from_env());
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
        let (device, queue) = adapter
            .request_device(&gpu::DeviceDescriptor {
                label: Some("OpenBulanci"),
                required_limits: gpu::Limits::downlevel_defaults()
                    .using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .context("requesting the graphics device")?;
        let module = device.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some("Bulánci sprites"),
            source: gpu::ShaderSource::Wgsl(include_str!("sprites.wgsl").into()),
        });
        let sprites = pipeline(&device, &module, None);
        let mut desc = image_descriptor(WIDTH, HEIGHT, "Game canvas");
        desc.usage |= gpu::TextureUsages::RENDER_ATTACHMENT | gpu::TextureUsages::COPY_SRC;
        let logical = device.create_texture(&desc);
        let target = logical.create_view(&Default::default());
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
            let pipeline = pipeline(&device, &module, Some(config.format));
            let binding = bind(&device, &pipeline, &target);
            Some(Display {
                instance,
                window,
                surface,
                config,
                pipeline,
                binding,
                reconfigure: true,
            })
        } else {
            None
        };
        let instance_buffer = vertex_buffer(&device, 64 * 1024);
        Ok(Self {
            device,
            queue,
            sprites,
            sheets: HashMap::new(),
            instance_buffer,
            logical,
            target,
            display,
        })
    }

    fn upload(&mut self, texture: &Texture) -> Result<()> {
        if let std::collections::hash_map::Entry::Vacant(slot) = self.sheets.entry(texture.key()) {
            let max = self.device.limits().max_texture_dimension_2d;
            if texture.width() > max || texture.height() > max {
                bail!(
                    "sprite sheet {}x{} exceeds device limit {max}",
                    texture.width(),
                    texture.height()
                );
            }
            let sheet = self.device.create_texture_with_data(
                &self.queue,
                &image_descriptor(texture.width(), texture.height(), "Sprites"),
                gpu::util::TextureDataOrder::LayerMajor,
                &texture.0.rgba,
            );
            let binding = bind(
                &self.device,
                &self.sprites,
                &sheet.create_view(&Default::default()),
            );
            slot.insert(SpriteSheet {
                image: Arc::downgrade(&texture.0),
                binding,
            });
        }
        Ok(())
    }

    pub fn draw(&mut self, canvas: &Canvas) -> Result<()> {
        let frame = if let Some(display) = self.display.as_mut() {
            let Some(frame) = display.acquire(&self.device)? else {
                return Ok(());
            };
            Some(frame)
        } else {
            None
        };
        self.sheets
            .retain(|_, sheet| sheet.image.strong_count() != 0);
        for batch in &canvas.batches {
            self.upload(&batch.texture)?;
        }
        let bytes = bytemuck::cast_slice(&canvas.quads);
        if bytes.len() as u64 > self.instance_buffer.size() {
            self.instance_buffer =
                vertex_buffer(&self.device, bytes.len().next_power_of_two() as u64);
        }
        if !bytes.is_empty() {
            self.queue.write_buffer(&self.instance_buffer, 0, bytes);
        }
        let mut commands = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = pass(&mut commands, &self.target);
            pass.set_pipeline(&self.sprites);
            pass.set_vertex_buffer(0, self.instance_buffer.slice(..));
            for batch in &canvas.batches {
                pass.set_bind_group(0, &self.sheets[&batch.texture.key()].binding, &[]);
                pass.draw(0..4, batch.range.clone());
            }
        }
        if let (Some(frame), Some(display)) = (frame.as_ref(), self.display.as_ref()) {
            let backbuffer = frame.texture.create_view(&Default::default());
            let mut pass = pass(&mut commands, &backbuffer);
            let area = Rect::viewport(display.config.width, display.config.height);
            pass.set_viewport(area.x, area.y, area.width, area.height, 0.0, 1.0);
            pass.set_pipeline(&display.pipeline);
            pass.set_bind_group(0, &display.binding, &[]);
            pass.draw(0..4, 0..1);
        }
        self.queue.submit([commands.finish()]);
        if let Some(frame) = frame {
            self.queue.present(frame);
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture(&self) -> Result<image::RgbaImage> {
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
        self.device.poll(gpu::PollType::Wait {
            submission_index: Some(submission),
            timeout: Some(std::time::Duration::from_secs(20)),
        })?;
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

fn pass<'a>(encoder: &'a mut gpu::CommandEncoder, view: &gpu::TextureView) -> gpu::RenderPass<'a> {
    encoder.begin_render_pass(&gpu::RenderPassDescriptor {
        color_attachments: &[Some(gpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: gpu::Operations {
                load: gpu::LoadOp::Clear(gpu::Color::BLACK),
                store: gpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::gfx::Color;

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
        assert_eq!(pixels[(15, 15)].0, [100, 100, 50, 255]);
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
}
