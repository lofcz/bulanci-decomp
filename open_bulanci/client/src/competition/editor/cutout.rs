use super::document::{list, vector};
use super::view::{Bounds, Pixel};
use super::world::Camera;
use anyhow::{ensure, Result};
use serde_json::{json, Value};

fn pose(v: &Value) -> Bounds {
    let mut b = Bounds::point(vector(&v["origin"]));
    let w = v["size"][0].as_f64().unwrap_or(1.) as f32;
    let h = v["size"][1].as_f64().unwrap_or(1.) as f32;
    b.yaw = v["yaw"].as_f64().unwrap_or_default() as f32;
    b.tilt = v["tilt"].as_f64().unwrap_or_default() as f32;
    let [x, y, z] = b.pivot;
    b.lo = [x - w * 0.5, y - 1., z];
    b.hi = [x + w * 0.5, y + 1., z + h];
    b
}

pub(super) fn bounds(v: &Value) -> Bounds {
    let mut points = list(v, "/vertices").iter().map(vector);
    let Some(first) = points.next() else {
        return pose(v);
    };
    let mut b = Bounds::point(first);
    for p in points {
        for i in 0..3 {
            b.lo[i] = b.lo[i].min(p[i]);
            b.hi[i] = b.hi[i].max(p[i]);
        }
    }
    b
}

pub(super) fn hit(v: &Value, camera: Camera, point: Pixel, depth: f32) -> Option<f32> {
    let vertices = list(v, "/vertices");
    if vertices.is_empty() {
        return Some(depth);
    }
    let project = |vertex: &Value| {
        let p = vector(vertex);
        let [x, y] = camera.project_f32(p);
        [x - point[0], y - point[1], p[2]]
    };
    let projected = vertices.iter().map(project).collect::<Vec<_>>();
    let cross = |a: [f32; 3], b: [f32; 3]| a[0] * b[1] - a[1] * b[0];
    list(v, "/indices")
        .chunks_exact(3)
        .filter_map(|tri| {
            let at = |i: usize| projected.get(tri[i].as_u64()? as usize).copied();
            let (a, b, c) = (at(0)?, at(1)?, at(2)?);
            let (u, v, w) = (cross(b, c), cross(c, a), cross(a, b));
            let area = u + v + w;
            if area.abs() < 1e-6 || u / area < -1e-5 || v / area < -1e-5 || w / area < -1e-5 {
                return None;
            }
            Some((u * a[2] + v * b[2] + w * c[2]) / area)
        })
        .max_by(f32::total_cmp)
}

fn uv(v: &Value) -> [f32; 4] {
    std::array::from_fn(|i| v["uv"][i].as_f64().unwrap_or(if i < 2 { 0. } else { 1. }) as f32)
}

pub(super) fn reshape(before: &Value, after: &mut Value) -> Result<()> {
    if list(after, "/vertices").is_empty() {
        return Ok(());
    }
    let a = pose(before);
    let b = pose(after);
    let from = uv(before);
    let to = uv(after);
    let moved = a.hi != b.hi || a.lo != b.lo || a.yaw != b.yaw || a.tilt != b.tilt;
    if !moved && from == to {
        return Ok(());
    }
    ensure!(
        b.hi[0] > b.lo[0] && b.hi[2] > b.lo[2],
        "Enter a positive sprite size"
    );
    let scale = |i: usize| (b.hi[i] - b.lo[i]) / (a.hi[i] - a.lo[i]);
    let (width, height) = (scale(0), scale(2));
    for v in after["vertices"].as_array_mut().unwrap() {
        if moved {
            let [x, y, z] = a.unrotate(vector(v), a.pivot);
            let next = b.rotate([
                b.pivot[0] + (x - a.pivot[0]) * width,
                b.pivot[1] + y - a.pivot[1],
                b.pivot[2] + (z - a.pivot[2]) * height,
            ]);
            for i in 0..3 {
                v[i] = json!(next[i]);
            }
        }
        for i in 0..2 {
            if from[i] != to[i] || from[i + 2] != to[i + 2] {
                let t = v[i + 3].as_f64().unwrap() as f32;
                let unit = ((t - from[i]) / (from[i + 2] - from[i])).clamp(0., 1.);
                v[i + 3] = json!(to[i] + (to[i + 2] - to[i]) * unit);
            }
        }
    }
    Ok(())
}
