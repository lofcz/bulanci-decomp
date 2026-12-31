use super::*;
use bulanci_core::arena::scenery::MeshInstance;

fn span(b: Bounds) -> Vec3 {
    std::array::from_fn(|i| b.hi[i] - b.lo[i])
}
fn extent(size: Vec3) -> f32 {
    size.into_iter().fold(0., f32::max)
}
fn shape(name: &str) -> Result<Bounds> {
    let (lo, hi) = scenery::bounds(name).context("Missing mesh bounds")?;
    Ok(Bounds {
        hi,
        ..Bounds::point(lo)
    })
}

pub(super) fn profile(
    source: &Value,
    mesh: &str,
    active: Option<Id>,
    bounds: Bounds,
) -> Option<Id> {
    if mesh.is_empty() {
        return None;
    }
    let size = span(bounds);
    Kind::Part
        .list(source)
        .iter()
        .enumerate()
        .filter(|(_, part)| part["mesh"] == mesh)
        .map(|(i, _)| Id(Kind::Part, i))
        .min_by_key(|&id| {
            let native = span(id.bounds(source));
            let error: f32 = (0..3).map(|i| (size[i] - native[i]).abs()).sum();
            (Some(id) != active, error.round() as i32)
        })
}

pub(super) fn apply_profile(source: &Value, id: Id, bounds: Bounds, value: &mut Value) {
    let template = id.value(source);
    for key in ["tag", "material", "health"] {
        if let Some(field) = template.get(key) {
            value[key] = field.clone();
        }
    }
    let native = span(id.bounds(source));
    let size = span(bounds);
    if (0..3).all(|i| (native[i] - size[i]).abs() < 0.001) {
        if let Some(mass) = template.get("mass_grams") {
            value["mass_grams"] = mass.clone();
        }
    }
}

fn fitted(raw: Vec3, target: Vec3) -> Vec3 {
    std::array::from_fn(|i| {
        if raw[i] > f32::EPSILON && target[i] > f32::EPSILON {
            target[i] / raw[i]
        } else {
            1.
        }
    })
}

fn transform(mut b: Bounds, size: Vec3, base: Vec3, yaw: f32) -> Bounds {
    b.lo = std::array::from_fn(|i| b.lo[i] * size[i]);
    b.hi = std::array::from_fn(|i| b.hi[i] * size[i]);
    b.pivot = [0.; 3];
    b.yaw = yaw;
    let [x, y, _] = b.center();
    b.translate([base[0] - x, base[1] - y, base[2] - b.lo[2]])
}

impl Editor {
    fn model_size(&self, name: &str, raw: Vec3, fallback: f32) -> Vec3 {
        let map = &self.doc.full;
        let instance = |id: Id| match id {
            Id(Kind::Mesh, i) => map
                .scenery
                .get(i)
                .filter(|m| m.mesh == name)
                .map(|m| m.size),
            Id(Kind::Part, i) => map
                .parts
                .get(i)
                .filter(|part| part.mesh == name)
                .map(|p| fitted(raw, span(Bounds::between(p.min, p.max)))),
            _ => None,
        };
        self.doc
            .active()
            .and_then(instance)
            .or_else(|| map.scenery.iter().find(|m| m.mesh == name).map(|m| m.size))
            .or_else(|| {
                map.parts
                    .iter()
                    .find(|p| p.mesh == name)
                    .map(|p| fitted(raw, span(Bounds::between(p.min, p.max))))
            })
            .unwrap_or_else(|| [fallback / extent(raw).max(f32::EPSILON); 3])
    }

    pub(super) fn model_draft(
        &self,
        point: Vec3,
        drag: Option<Vec3>,
        fallback: f32,
    ) -> Result<(Value, Bounds)> {
        let name = *self
            .meshes
            .get(self.asset)
            .context("Pack contains no meshes")?;
        let native = shape(name)?;
        let mut size = self.model_size(name, span(native), fallback);
        let mut base = point;
        if let Some(end) = drag {
            let footprint = span(transform(native, size, point, 0.));
            let width = footprint[0].max(footprint[1]);
            let gesture = (end[0] - point[0]).abs().max((end[1] - point[1]).abs());
            if width > 0. && gesture > 0. {
                size = size.map(|axis| axis * gesture / width);
                for i in 0..2 {
                    base[i] = (point[i] + end[i]) * 0.5;
                }
            }
        }
        let bounds = transform(native, size, base, 0.);
        let item = MeshInstance::new(name, bounds.pivot, size);
        Ok((serde_json::to_value(item)?, bounds))
    }

    pub(in crate::competition::editor) fn replace_model(
        &mut self,
        id: Id,
        name: Option<String>,
    ) -> Result<()> {
        let current = &self.doc.full.scenery[id.1];
        if name.as_deref() == Some(current.mesh.as_str()) {
            return Ok(());
        }
        let bounds = id.bounds(&self.doc.source);
        let [x, y, _] = bounds.center();
        let base = [x, y, bounds.lo[2]];
        let (model, scale) = if let Some(name) = name {
            let raw = span(shape(&name)?);
            let scale = if id.owner(&self.doc.source).is_some() {
                fitted(raw, span(bounds))
            } else {
                [extent(span(bounds)) / extent(raw).max(f32::EPSILON); 3]
            };
            (name, scale)
        } else {
            (current.mesh.clone(), [1.; 3])
        };
        let pivot = transform(shape(&model)?, scale, base, bounds.yaw).pivot;
        self.doc.edit("Model", |src, _| {
            let item = &mut id.0.items(src)?[id.1];
            item["mesh"] = json!(model);
            item["origin"] = json!(pivot);
            item["size"] = json!(scale);
            Ok(())
        })
    }
}
