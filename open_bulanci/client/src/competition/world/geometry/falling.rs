use super::{Chunk, Geometry, Instance, Map};
use bulanci_core::arena::destruction::Falling;
use std::ops::Range;
use wgpu as gpu;

struct Piece {
    indices: Range<u32>,
    placement: Instance,
}

pub(in super::super) struct Loads {
    parts: Vec<Vec<Piece>>,
    previous: Vec<Falling>,
    transforms: Vec<Instance>,
    draws: Vec<(Range<u32>, Range<u32>)>,
    buffer: Option<gpu::Buffer>,
}

impl Loads {
    pub fn new(device: &gpu::Device, geometry: &Geometry, map: &Map) -> Self {
        let mut parts = Vec::new();
        parts.resize_with(map.parts.len(), Vec::new);
        let mut count = 0;
        let mut add = |chunk: &Chunk, indices: Range<u32>, placement| {
            let Some(id) = chunk.part.map(usize::from) else {
                return;
            };
            if !map.parts[id].supports().is_empty() {
                parts[id].push(Piece { indices, placement });
                count += 1;
            }
        };
        for chunk in &geometry.chunks {
            add(chunk, chunk.range.clone(), Instance::IDENTITY);
        }
        for batch in &geometry.models {
            for chunk in &batch.chunks {
                if chunk.part.is_none() {
                    continue;
                }
                for index in chunk.range.clone() {
                    add(
                        chunk,
                        batch.indices.clone(),
                        geometry.instances[index as usize],
                    );
                }
            }
        }
        let buffer = (count > 0).then(|| {
            device.create_buffer(&gpu::BufferDescriptor {
                label: Some("Falling scenery"),
                size: (count * std::mem::size_of::<Instance>()) as u64,
                usage: gpu::BufferUsages::VERTEX | gpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        Self {
            parts,
            previous: Vec::new(),
            transforms: Vec::new(),
            draws: Vec::new(),
            buffer,
        }
    }

    pub fn update(&mut self, queue: &gpu::Queue, falls: &[Falling]) -> bool {
        if self.previous == falls {
            return false;
        }
        self.previous.clear();
        self.previous.extend_from_slice(falls);
        self.transforms.clear();
        self.draws.clear();

        for body in falls {
            for piece in &self.parts[usize::from(body.index)] {
                let first = self.transforms.len() as u32;
                self.transforms.push(piece.placement.lower(body.drop));
                if let Some((indices, instances)) = self.draws.last_mut() {
                    if *indices == piece.indices {
                        instances.end += 1;
                        continue;
                    }
                }
                self.draws.push((piece.indices.clone(), first..first + 1));
            }
        }
        if let Some(buffer) = self.buffer.as_ref().filter(|_| !self.transforms.is_empty()) {
            queue.write_buffer(buffer, 0, bytemuck::cast_slice(&self.transforms));
        }
        true
    }

    pub fn draw(&self, pass: &mut gpu::RenderPass<'_>) {
        if let Some(buffer) = &self.buffer {
            for (indices, instances) in &self.draws {
                super::super::renderer::draw_model(
                    pass,
                    buffer,
                    indices.clone(),
                    instances.clone(),
                );
            }
        }
    }
}
