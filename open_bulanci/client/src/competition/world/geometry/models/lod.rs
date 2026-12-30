use super::{Batch, Geometry, Group, Range, Vec3};
use std::collections::BTreeMap;

const MIN_TRIANGLES: usize = 192;
const MIN_BATCH: usize = 16_384;
const MAX_SPAN: f32 = 14.;
const MAX_PIXEL_ERROR: f32 = 0.5;
const OVERVIEW_ZOOM: f32 = 0.125;

pub(super) struct Distant {
    indices: Range<u32>,
    threshold: f32,
}

impl Batch {
    pub(in super::super::super) fn indices_at(&self, zoom: f32) -> Range<u32> {
        if let Some(model) = self.distant.as_ref().filter(|m| zoom <= m.threshold) {
            return model.indices.clone();
        }
        self.indices.clone()
    }
}

struct Cluster {
    parent: usize,
    lo: Vec3,
    hi: Vec3,
}

fn root(groups: &[Cluster], mut index: usize) -> usize {
    while groups[index].parent != index {
        index = groups[index].parent;
    }
    index
}

fn distance2(a: Vec3, b: Vec3, scale: Vec3) -> f32 {
    (0..3).map(|i| ((b[i] - a[i]) * scale[i]).powi(2)).sum()
}

fn merge_edges(groups: &mut [Cluster], points: &[usize], indices: &[u32], scale: Vec3, limit: f32) {
    let mut edges = Vec::new();
    for triangle in indices.chunks_exact(3) {
        for j in 0..3 {
            let a = points[triangle[j] as usize];
            let b = points[triangle[(j + 1) % 3] as usize];
            let d = distance2(groups[a].lo, groups[b].lo, scale);
            if d <= limit * limit {
                edges.push((d.to_bits(), a.min(b), a.max(b)));
            }
        }
    }
    edges.sort_unstable();
    for (_, a, b) in edges {
        let a = root(groups, a);
        let b = root(groups, b);
        if a == b {
            continue;
        }
        let lo = std::array::from_fn(|i| groups[a].lo[i].min(groups[b].lo[i]));
        let hi = std::array::from_fn(|i| groups[a].hi[i].max(groups[b].hi[i]));
        if distance2(lo, hi, scale) <= limit * limit {
            groups[a] = Cluster { parent: a, lo, hi };
            groups[b].parent = a;
        }
    }
}

impl Group {
    pub(super) fn distant(&self, mesh: &mut Geometry) -> Option<Distant> {
        let model = self.model;
        if model.indices.len() < 3 * MIN_TRIANGLES
            || model.indices.len().saturating_mul(self.placements.len()) < 3 * MIN_BATCH
        {
            return None;
        }
        let scale: Vec3 = std::array::from_fn(|i| {
            self.placements
                .iter()
                .map(|(p, _)| p.size[i].abs())
                .fold(0., f32::max)
        });
        let span = (0..3)
            .map(|i| (model.bounds.hi[i] - model.bounds.lo[i]) * scale[i])
            .fold(0., f32::max);
        let limit = (span / 10.).min(MAX_SPAN);
        let mut points = BTreeMap::new();
        let mut groups = Vec::new();
        let mut ids = Vec::new();
        for v in &model.vertices {
            let key = v.pos.map(|x| if x == 0. { 0 } else { x.to_bits() });
            let id = *points.entry(key).or_insert_with(|| {
                let parent = groups.len();
                groups.push(Cluster {
                    parent,
                    lo: v.pos,
                    hi: v.pos,
                });
                parent
            });
            ids.push(id);
        }
        merge_edges(&mut groups, &ids, &model.indices, scale, limit);
        let mut error = 0_f32;
        let mut vertices = model.vertices.to_vec();
        for (v, id) in vertices.iter_mut().zip(ids) {
            let group = &groups[root(&groups, id)];
            let p = std::array::from_fn(|i| (group.lo[i] + group.hi[i]) * 0.5);
            error = error.max(distance2(v.pos, p, scale));
            v.pos = p;
        }
        let first = mesh.indices.len() as u32;
        let start = mesh.vertices.len() as u32;
        for t in model.indices.chunks_exact(3) {
            let [a, b, c] = std::array::from_fn(|i| vertices[t[i] as usize].pos);
            if a != b && b != c && c != a {
                mesh.indices.extend(t.iter().map(|i| start + i));
            }
        }
        let indices = first..mesh.indices.len() as u32;
        if indices.is_empty() || indices.len() * 5 > model.indices.len() * 4 {
            mesh.indices.truncate(first as usize);
            return None;
        }
        let threshold = (MAX_PIXEL_ERROR / error.sqrt()).min(OVERVIEW_ZOOM);
        mesh.vertices.extend(vertices);
        Some(Distant { indices, threshold })
    }
}

#[test]
fn distant_mesh_preserves_seams_and_stays_within_half_a_pixel() {
    use super::Builder;
    let pine = super::model("pine").unwrap();
    let mut scene = Builder::default();
    for i in 0..48 {
        let height = 96. + i as f32 * 2.;
        pine.place(
            &mut scene,
            [i as f32 * 200., 0., 0.],
            [height, height, 202.],
            i as f32,
            [255; 4],
            None,
        );
    }
    let geometry = scene.finish();
    let model = &geometry.models[0];
    let distant = model.distant.as_ref().unwrap();
    assert_eq!(model.indices_at(1.), model.indices);
    assert!(model.indices_at(distant.threshold).len() < model.indices.len());
    let (near, far) = geometry.vertices.split_at(pine.vertices.len());
    assert_eq!(near.len(), far.len());
    for (a, b) in near.iter().zip(far) {
        assert_eq!(
            (a.uv, a.normal, a.surface, a.tint),
            (b.uv, b.normal, b.surface, b.tint)
        );
        for item in &geometry.instances[1..] {
            let d = distance2(item.transform(a.pos), item.transform(b.pos), [1.; 3]);
            assert!(d.sqrt() * distant.threshold <= MAX_PIXEL_ERROR + 0.001);
        }
    }
}
