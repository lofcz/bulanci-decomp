use super::{descriptor, image};
use bulanci_core::arena::map::Map;
use std::f32::consts::TAU;
use wgpu as gpu;

const WAVELENGTH: f32 = 96.;
const MAX_SIDE: u32 = 1024;

pub(in super::super) fn bake(
    device: &gpu::Device,
    queue: &gpu::Queue,
    map: &Map,
) -> gpu::TextureView {
    let edge = |size: i32| {
        if map.interactions.currents.is_empty() {
            1
        } else {
            (size as u32).div_ceil(2).min(MAX_SIDE)
        }
    };
    let w = edge(map.width);
    let h = edge(map.height);
    let dx = map.width as f32 / w as f32;
    let dy = map.height as f32 / h as f32;
    let mut field = vec![[128u8, 128, 0, 128]; (w * h) as usize];
    for current in &map.interactions.currents {
        let r = current.radius as f32;
        let mut length = 0.;
        let span = |a: f32, b: f32, step: f32, side: u32| {
            let from = ((a.min(b) - r) / step).floor() as u32;
            let to = ((a.max(b) + r) / step).ceil() as u32;
            from..to.min(side)
        };
        for segment in current.path.windows(2) {
            let a = segment[0];
            let b = segment[1];
            let x = a.x as f32;
            let y = a.y as f32;
            let u = (b.x - a.x) as f32;
            let v = (b.y - a.y) as f32;
            let distance = u.hypot(v);
            if distance == 0. {
                continue;
            }
            let tx = u / distance;
            let ty = v / distance;
            let columns = span(x, x + u, dx, w);
            for row in span(y, y + v, dy, h) {
                let py = (row as f32 + 0.5) * dy - y;
                for col in columns.clone() {
                    let px = (col as f32 + 0.5) * dx - x;
                    let travel = (px * tx + py * ty).clamp(0., distance);
                    let bank = (px - tx * travel).hypot(py - ty * travel);
                    let weight = ((1. - bank / r) * 255.) as u8;
                    let texel = &mut field[(row * w + col) as usize];
                    if weight > texel[2] {
                        let encode = |x: f32| ((1. + x) * 127.5).round() as u8;
                        let (s, c) = ((length + travel) * TAU / WAVELENGTH).sin_cos();
                        *texel = [
                            encode(s),
                            encode(c),
                            weight,
                            encode((py * tx - px * ty) / r),
                        ];
                    }
                }
            }
            length += distance;
        }
    }
    image(
        device,
        queue,
        &descriptor(
            "Arena stream paths",
            w,
            h,
            gpu::TextureFormat::Rgba8Unorm,
            gpu::TextureUsages::TEXTURE_BINDING,
        ),
        bytemuck::cast_slice(&field),
    )
}
