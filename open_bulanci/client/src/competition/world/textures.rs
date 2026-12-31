use super::Sprite;
use crate::gfx::{Image, Rect, Texture};
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::content::{
    self,
    atlas::{MATERIAL_COLUMNS as COLUMNS, MATERIAL_COUNT as MATERIALS, MATERIAL_SIZE as TILE_SIDE},
};
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use wgpu::{self as gpu, util::DeviceExt};

mod atlas;
pub(super) mod current;
pub(super) mod paint;

pub(super) fn descriptor(
    label: &'static str,
    width: u32,
    height: u32,
    format: gpu::TextureFormat,
    usage: gpu::TextureUsages,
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
        format,
        usage,
        view_formats: &[],
    }
}

pub(super) fn image(
    device: &gpu::Device,
    queue: &gpu::Queue,
    desc: &gpu::TextureDescriptor<'_>,
    bytes: &[u8],
) -> gpu::TextureView {
    device
        .create_texture_with_data(queue, desc, gpu::util::TextureDataOrder::LayerMajor, bytes)
        .create_view(&Default::default())
}

fn tiles(device: &gpu::Device, queue: &gpu::Queue, path: &str) -> Result<gpu::TextureView> {
    let data = content::read(path).with_context(|| format!("missing material atlas {path}"))?;
    let source = image::load_from_memory_with_format(data, image::ImageFormat::Png)
        .with_context(|| format!("invalid material atlas {path}"))?
        .into_rgba8();
    let w = COLUMNS * TILE_SIDE;
    let h = MATERIALS / COLUMNS * TILE_SIDE;
    ensure!(
        source.dimensions() == (w as u32, h as u32),
        "arena surface atlas {path} has unexpected dimensions"
    );
    let mut pixels = Vec::with_capacity(w * h * 6);
    for tile in 0..MATERIALS {
        let start = (tile / COLUMNS * w + tile % COLUMNS) * TILE_SIDE;
        for row in 0..TILE_SIDE {
            let from = (start + row * w) * 4;
            pixels.extend_from_slice(&source.as_raw()[from..from + TILE_SIDE * 4]);
        }
        atlas::downsample(&mut pixels, TILE_SIDE, TILE_SIDE, TILE_SIDE.ilog2());
    }
    let mut desc = descriptor(
        "Arena surfaces",
        TILE_SIDE as u32,
        TILE_SIDE as u32,
        gpu::TextureFormat::Rgba8Unorm,
        gpu::TextureUsages::TEXTURE_BINDING,
    );
    desc.size.depth_or_array_layers = MATERIALS as u32;
    desc.mip_level_count = TILE_SIDE.ilog2() + 1;
    Ok(image(device, queue, &desc, &pixels))
}

pub(super) fn sampler(device: &gpu::Device) -> gpu::Sampler {
    device.create_sampler(&gpu::SamplerDescriptor {
        label: Some("Woven surfaces"),
        address_mode_u: gpu::AddressMode::Repeat,
        address_mode_v: gpu::AddressMode::Repeat,
        mag_filter: gpu::FilterMode::Linear,
        min_filter: gpu::FilterMode::Linear,
        mipmap_filter: gpu::MipmapFilterMode::Linear,
        ..Default::default()
    })
}

pub(super) fn materials<const N: usize>(
    device: &gpu::Device,
    queue: &gpu::Queue,
    pipelines: [&gpu::RenderPipeline; N],
) -> Result<[gpu::BindGroup; N]> {
    let albedo = tiles(device, queue, "studio/materials.png")?;
    let normals = tiles(device, queue, "studio/materials_normals.png")?;
    let sampler = sampler(device);
    Ok(pipelines.map(|pipeline| {
        device.create_bind_group(&gpu::BindGroupDescriptor {
            label: Some("Arena surface materials"),
            layout: &pipeline.get_bind_group_layout(1),
            entries: &[
                gpu::BindGroupEntry {
                    binding: 0,
                    resource: gpu::BindingResource::TextureView(&albedo),
                },
                gpu::BindGroupEntry {
                    binding: 1,
                    resource: gpu::BindingResource::TextureView(&normals),
                },
                gpu::BindGroupEntry {
                    binding: 2,
                    resource: gpu::BindingResource::Sampler(&sampler),
                },
            ],
        })
    }))
}

pub(super) type Key = [usize; 3];

struct Sheet {
    sources: [Weak<Image>; 3],
    binding: gpu::BindGroup,
    bounds: HashMap<[u32; 4], Option<Rect>>,
}

pub(super) struct Sheets {
    sheets: HashMap<Key, Sheet>,
    layout: gpu::BindGroupLayout,
    sampler: gpu::Sampler,
    pub blank: gpu::BindGroup,
}

fn bind(
    device: &gpu::Device,
    layout: &gpu::BindGroupLayout,
    views: [&gpu::TextureView; 3],
    sampler: &gpu::Sampler,
) -> gpu::BindGroup {
    let entries: [gpu::BindGroupEntry<'_>; 4] = std::array::from_fn(|i| gpu::BindGroupEntry {
        binding: i as u32 + 3,
        resource: if i < 3 {
            gpu::BindingResource::TextureView(views[i])
        } else {
            gpu::BindingResource::Sampler(sampler)
        },
    });
    device.create_bind_group(&gpu::BindGroupDescriptor {
        label: Some("Actor albedo, normals and depth"),
        layout,
        entries: &entries,
    })
}

impl Sheets {
    pub fn new(device: &gpu::Device, queue: &gpu::Queue, pipeline: &gpu::RenderPipeline) -> Self {
        let layout = pipeline.get_bind_group_layout(1);
        let desc = descriptor(
            "Blank sprite",
            1,
            1,
            gpu::TextureFormat::Rgba8Unorm,
            gpu::TextureUsages::TEXTURE_BINDING,
        );
        let white = image(device, queue, &desc, &[255; 4]);
        let sampler = device.create_sampler(&gpu::SamplerDescriptor {
            label: Some("Relief portrait filtering"),
            mag_filter: gpu::FilterMode::Linear,
            min_filter: gpu::FilterMode::Linear,
            mipmap_filter: gpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        Self {
            sheets: HashMap::new(),
            blank: bind(device, &layout, [&white; 3], &sampler),
            sampler,
            layout,
        }
    }

    pub fn prune(&mut self) {
        self.sheets
            .retain(|_, sheet| sheet.sources.iter().all(|t| t.strong_count() > 0));
    }

    pub fn get(&self, key: Key) -> &gpu::BindGroup {
        &self.sheets[&key].binding
    }

    pub fn prepare(
        &mut self,
        device: &gpu::Device,
        queue: &gpu::Queue,
        sprite: &Sprite,
    ) -> Option<(Key, Rect, Rect)> {
        let base = &sprite.base;
        let (normal, depth) = sprite.relief.as_ref().map_or((base, base), |(n, d)| (n, d));
        let textures = [base, normal, depth];
        let key = textures.map(Texture::key);
        let sheet = self.sheets.entry(key).or_insert_with(|| {
            let upload = |t: &Texture| {
                let desc = descriptor(
                    "Arena sprite",
                    t.width(),
                    t.height(),
                    gpu::TextureFormat::Rgba8Unorm,
                    gpu::TextureUsages::TEXTURE_BINDING,
                );
                if sprite.relief.is_some() {
                    atlas::upload(device, queue, desc, t)
                } else {
                    image(device, queue, &desc, &t.0.rgba)
                }
            };
            let base = upload(base);
            let views = if sprite.relief.is_some() {
                [base, upload(normal), upload(depth)]
            } else {
                [base.clone(), base.clone(), base]
            };
            Sheet {
                sources: textures.map(|t| Arc::downgrade(&t.0)),
                binding: bind(device, &self.layout, views.each_ref(), &self.sampler),
                bounds: HashMap::new(),
            }
        });
        let s = sprite.source;
        if sprite.relief.is_none() {
            return Some((key, s, sprite.screen));
        }
        let cell = [s.x, s.y, s.width, s.height].map(f32::to_bits);
        let trimmed = (*sheet
            .bounds
            .entry(cell)
            .or_insert_with(|| atlas::bounds(base, s)))?;
        Some((key, trimmed, atlas::placement(sprite.screen, s, trimmed)))
    }
}
