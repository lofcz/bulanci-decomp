use super::document::{Document, Id, Kind};
use super::world::Camera;
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) type Vec3 = [f32; 3];
pub(super) type Pixel = [f32; 2];
pub(super) const CENTER: Pixel = [322., 302.];

pub(super) fn dist(a: Pixel, b: Pixel) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn segment_distance(a: Pixel, b: Pixel, p: Pixel) -> f32 {
    let [x, y] = [b[0] - a[0], b[1] - a[1]];
    let t = (((p[0] - a[0]) * x + (p[1] - a[1]) * y) / (x * x + y * y).max(0.001)).clamp(0., 1.);
    dist(p, [a[0] + t * x, a[1] + t * y])
}

pub(super) fn snap(value: f32, grid: i32) -> f32 {
    (value / grid as f32).round() * grid as f32
}

fn transform(p: Vec3, o: Vec3, yaw: f32) -> Vec3 {
    if yaw == 0. {
        return p;
    }
    let (s, c) = yaw.sin_cos();
    let x = p[0] - o[0];
    let y = p[1] - o[1];
    [o[0] + x * c - y * s, o[1] + x * s + y * c, p[2]]
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Bounds {
    pub lo: Vec3,
    pub hi: Vec3,
    pub ramp: Option<(usize, bool)>,
    pub pivot: Vec3,
    pub yaw: f32,
    pub tilt: f32,
}

impl Bounds {
    pub fn point(p: Vec3) -> Self {
        Self {
            lo: p,
            hi: p,
            pivot: p,
            yaw: 0.,
            tilt: 0.,
            ramp: None,
        }
    }

    pub fn between(lo: bulanci_core::arena::Point, hi: bulanci_core::arena::Point) -> Self {
        let v = |p: bulanci_core::arena::Point| [p.x as f32, p.y as f32, p.z as f32];
        Self {
            hi: v(hi),
            ..Self::point(v(lo))
        }
    }

    pub fn translate(&self, delta: Vec3) -> Self {
        let shift = |p: Vec3| std::array::from_fn(|i| p[i] + delta[i]);
        Self {
            lo: shift(self.lo),
            hi: shift(self.hi),
            pivot: shift(self.pivot),
            ..*self
        }
    }

    pub fn rotate(self, p: Vec3) -> Vec3 {
        let [x, y, z] = self.pivot;
        let (s, c) = self.tilt.sin_cos();
        transform(
            [
                p[0],
                y + c * (p[1] - y) - s * (p[2] - z),
                z + s * (p[1] - y) + c * (p[2] - z),
            ],
            [x, y, z],
            self.yaw,
        )
    }

    pub fn unrotate(self, p: Vec3, o: Vec3) -> Vec3 {
        let [x, y, z] = transform(p, o, -self.yaw);
        let (s, c) = self.tilt.sin_cos();
        [
            x,
            o[1] + c * (y - o[1]) + s * (z - o[2]),
            o[2] - s * (y - o[1]) + c * (z - o[2]),
        ]
    }

    pub fn center(self) -> Vec3 {
        let m = std::array::from_fn(|i| (self.lo[i] + self.hi[i]) * 0.5);
        self.rotate(m)
    }

    fn corners(self) -> [Vec3; 8] {
        std::array::from_fn(|corner| {
            let mut xyz = std::array::from_fn(|i| {
                if corner & (1 << i) == 0 {
                    self.lo[i]
                } else {
                    self.hi[i]
                }
            });
            if let Some((axis, rising)) = self.ramp {
                if (corner & (1 << axis) != 0) != rising {
                    xyz[2] = self.lo[2];
                }
            }
            self.rotate(xyz)
        })
    }

    pub fn faces(self, camera: Camera) -> [Pixel; 8] {
        self.corners().map(|p| camera.project_f32(p))
    }

    pub fn envelope(self, grid: i32) -> ([i32; 3], [i32; 3]) {
        let corners = self.corners();
        let lower = std::array::from_fn(|i| {
            let step = if i == 2 { 1. } else { grid as f32 };
            let coordinate = corners.iter().map(|p| p[i]).fold(f32::INFINITY, f32::min);
            ((coordinate / step + 0.0001).floor() * step) as i32
        });
        let upper = std::array::from_fn(|i| {
            let step = if i == 2 { 1. } else { grid as f32 };
            let coordinate = corners
                .iter()
                .map(|p| p[i])
                .fold(f32::NEG_INFINITY, f32::max);
            (((coordinate / step - 0.0001).ceil() * step) as i32).max(lower[i] + step as i32)
        });
        (lower, upper)
    }

    pub fn hit(self, ray: Ray) -> Option<f32> {
        if self.lo == self.hi {
            return None;
        }
        let origin = self.unrotate(ray.origin, self.pivot);
        let direction = self.unrotate(ray.direction, [0.; 3]);
        let mut near = f32::INFINITY;
        let mut far = f32::NEG_INFINITY;
        let mut clip = |b: f32, m: f32| {
            if m.abs() < 1e-6 {
                return b >= 0.;
            }
            if m > 0. {
                far = far.max(-b / m)
            } else {
                near = near.min(-b / m)
            }
            near >= far
        };
        for axis in 0..3 {
            if !clip(origin[axis] - self.lo[axis], direction[axis])
                || !clip(self.hi[axis] - origin[axis], -direction[axis])
            {
                return None;
            }
        }
        if let Some((axis, rising)) = self.ramp {
            let slope = (self.hi[2] - self.lo[2]) / (self.hi[axis] - self.lo[axis]);
            let (run, d) = if rising {
                (origin[axis] - self.lo[axis], direction[axis])
            } else {
                (self.hi[axis] - origin[axis], -direction[axis])
            };
            if !clip(
                self.lo[2] - origin[2] + slope * run,
                slope * d - direction[2],
            ) {
                return None;
            }
        }
        Some(near)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    fn new(camera: Camera, p: Pixel) -> Self {
        let [x, y] = camera.unproject(p, 0.);
        let (s, c) = camera.yaw.sin_cos();
        let v = camera.pitch.tan().recip();
        Self {
            origin: [x, y, 0.],
            direction: [-s * v, c * v, 1.],
        }
    }
}

pub(super) struct View {
    pub camera: Camera,
    pub grid: i32,
    pub draw_grid: bool,
    pub markers: bool,
    pub logic: bool,
    pub pins: Option<Kind>,
    pub planes: bool,
    pub guides: bool,
    anchor: Pixel,
    target_zoom: f32,
    min_zoom: f32,
    last_click: Option<(Pixel, Id)>,
}

impl View {
    pub fn new(document: &Document) -> Self {
        let mut view = Self {
            camera: Camera::default(),
            grid: 32,
            draw_grid: false,
            markers: true,
            logic: false,
            pins: None,
            planes: false,
            guides: true,
            anchor: CENTER,
            target_zoom: 1.,
            min_zoom: 0.01,
            last_click: None,
        };
        view.fit(document);
        view
    }

    pub fn fit(&mut self, doc: &Document) {
        let map = &doc.map;
        let size = [map.width as f32, map.height as f32];
        self.camera = Camera::default();
        self.min_zoom = (505. / size[0]).min(446. / size[1] / self.camera.pitch.sin());
        self.focus(
            [size[0] / 2., size[1] / 2., doc.floor as f32],
            self.min_zoom,
        );
    }

    pub fn focus(&mut self, point: Vec3, zoom: f32) {
        self.camera.zoom = zoom.clamp(self.min_zoom * 0.5, 6.);
        self.target_zoom = self.camera.zoom;
        self.camera.center = point;
        self.pan([400., 300.], CENTER);
    }

    pub fn frame_selection(&mut self, doc: &Document) {
        let Some(id) = doc.active() else {
            self.fit(doc);
            return;
        };
        let b = id.bounds(&doc.source);
        let map = &doc.full.interactions;
        let cam = self.camera;
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        let mut include = |pixel: Pixel| {
            for i in 0..2 {
                lo[i] = lo[i].min(pixel[i]);
                hi[i] = hi[i].max(pixel[i]);
            }
        };
        if doc.selected.len() > 1 {
            for selected in &doc.selected {
                selected
                    .bounds(&doc.source)
                    .faces(cam)
                    .into_iter()
                    .for_each(&mut include);
            }
        }
        match id.0 {
            Kind::Mine => {
                let radius = bulanci_core::arena::combat::MINE_PROXIMITY as f32 * cam.zoom;
                for &Id(kind, i) in &doc.selected {
                    if kind == Kind::Mine {
                        let [x, y] = cam.project(map.mines[i]);
                        include([x - radius, y - radius]);
                        include([x + radius, y + radius]);
                    }
                }
            }
            Kind::Actor => {
                let clip = &map.animations[id.1];
                let scale = f32::from(clip.scale) * cam.zoom / 1000.;
                let w = f32::from(clip.width) * scale * 0.5;
                let h = f32::from(clip.height) * scale;
                include(cam.project(clip.anchor));
                for cel in &clip.frames {
                    let [x, y] = cam.project(clip.anchor + cel.offset);
                    include([x - w, y - h]);
                    include([x + w, y]);
                }
            }
            Kind::Flow => {
                for &p in &map.currents[id.1].path {
                    include(cam.project(p));
                }
            }
            Kind::Portal => {
                let portal = &map.portals[id.1];
                b.faces(cam).into_iter().for_each(&mut include);
                for &exit in &portal.exits {
                    include(cam.project(map.portals[usize::from(exit)].landing));
                }
            }
            Kind::Pipe => {
                let pipe = &map.pipes[id.1];
                b.faces(cam).into_iter().for_each(&mut include);
                include(cam.project(map.pipes[usize::from(pipe.outlet)].exit));
            }
            Kind::Sentry => {
                for lane in &map.sentries[id.1].lanes {
                    Bounds::between(lane.min, lane.max)
                        .faces(cam)
                        .into_iter()
                        .for_each(&mut include);
                    include(cam.project(lane.muzzle));
                }
                for zone in &map.sentries[id.1].exclusions {
                    Bounds::between(zone.min, zone.max)
                        .faces(cam)
                        .into_iter()
                        .for_each(&mut include);
                }
            }
            _ => {}
        }
        if lo[0].is_finite() {
            let at = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
            let [x, y] = cam.unproject(at, b.lo[2]);
            let zoom = cam.zoom * (426. / (hi[0] - lo[0])).min(333. / (hi[1] - lo[1]));
            self.focus([x, y, b.lo[2]], zoom.min(2.4));
            return;
        }
        let dim = (0..3).map(|i| b.hi[i] - b.lo[i]).fold(180f32, f32::max);
        self.focus(b.center(), (300. / dim).min(1.7));
    }

    pub fn pan(&mut self, from: Pixel, to: Pixel) {
        let [a, b] = self.camera.unproject(from, 0.);
        let [x, y] = self.camera.unproject(to, 0.);
        self.camera.center[0] += a - x;
        self.camera.center[1] += b - y;
        self.last_click = None;
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        let z = self.camera.center[2];
        let [x, y] = self.camera.unproject(CENTER, z);
        self.camera.yaw = (self.camera.yaw + dx).rem_euclid(TAU);
        self.camera.pitch = (self.camera.pitch + dy).clamp(23f32.to_radians(), FRAC_PI_2);
        self.focus([x, y, z], self.camera.zoom);
    }

    pub fn top(&mut self) {
        let pitch = if self.camera.pitch == FRAC_PI_2 {
            Camera::default().pitch
        } else {
            FRAC_PI_2
        };
        self.orbit(-self.camera.yaw, pitch - self.camera.pitch);
    }

    pub fn zoom(&mut self, anchor: Pixel, steps: f32) {
        self.anchor = anchor;
        self.target_zoom = (self.target_zoom * 1.22f32.powf(steps)).clamp(self.min_zoom * 0.5, 6.);
    }

    pub fn advance(&mut self, dt: f32) {
        if self.target_zoom == self.camera.zoom {
            return;
        }
        let anchor = self.anchor;
        let z = self.camera.center[2];
        let [x, y] = self.camera.unproject(anchor, z);
        let fade = (-25. * dt).exp();
        self.camera.zoom = self.target_zoom + fade * (self.camera.zoom - self.target_zoom);
        if (self.camera.zoom - self.target_zoom).abs() < 0.0001 {
            self.camera.zoom = self.target_zoom;
        }
        self.pan(self.camera.project_f32([x, y, z]), anchor);
    }

    pub fn at(&self, p: Pixel, z: f32) -> Vec3 {
        let [x, y] = self.camera.unproject(p, z);
        [snap(x, self.grid), snap(y, self.grid), z]
    }

    pub fn height_at(&self, doc: &Document, p: Pixel) -> f32 {
        let ray = Ray::new(self.camera, p);
        let z = doc
            .marks
            .iter()
            .filter(|(id, _)| matches!(id.0, Kind::Solid | Kind::Part))
            .filter_map(|(_, b)| b.hit(ray))
            .fold(doc.floor as f32, f32::max);
        z.round()
    }

    pub fn ground(&self, doc: &Document, p: Pixel) -> Vec3 {
        self.at(p, self.height_at(doc, p))
    }

    pub fn marker(&self, id: Id) -> bool {
        if self.logic && (id.0.logic() || self.pins == Some(id.0)) {
            return true;
        }
        self.markers
            && match id.0 {
                Kind::Site | Kind::Flag => true,
                Kind::Light => self.camera.zoom >= 0.18,
                Kind::Blue | Kind::Red => self.logic || self.camera.zoom >= 0.34,
                Kind::Drop | Kind::Loot => self.camera.zoom > 0.65,
                _ => false,
            }
    }

    pub fn under(&self, doc: &Document, p: Pixel) -> Vec<Id> {
        let ray = Ray::new(self.camera, p);
        let mut hits = Vec::new();
        for &(id, b) in doc.marks.iter().rev() {
            if id.0.logic() && !self.logic && !doc.selected.contains(&id) {
                continue;
            }
            if id.0 == Kind::Sentry {
                let guard = &doc.full.interactions.sentries[id.1];
                let hit = guard
                    .lanes
                    .iter()
                    .filter_map(|lane| Bounds::between(lane.min, lane.max).hit(ray))
                    .chain(
                        guard
                            .exclusions
                            .iter()
                            .filter_map(|zone| Bounds::between(zone.min, zone.max).hit(ray)),
                    )
                    .max_by(f32::total_cmp);
                if let Some(depth) = hit {
                    hits.push((id, depth, 0.))
                }
            } else if b.lo == b.hi || (id.0 == Kind::Portal && b.lo[..2] == b.hi[..2]) {
                let d = if id.0 == Kind::Flow {
                    doc.full.interactions.currents[id.1]
                        .path
                        .windows(2)
                        .map(|pair| {
                            segment_distance(
                                self.camera.project(pair[0]),
                                self.camera.project(pair[1]),
                                p,
                            )
                        })
                        .fold(f32::INFINITY, f32::min)
                } else {
                    dist(self.camera.project_f32(b.lo), p)
                };
                if (self.marker(id) || doc.selected.contains(&id)) && d < 10. {
                    hits.push((id, f32::MAX, -d));
                }
            } else if let Some(depth) = b.hit(ray) {
                let depth = if id.0 == Kind::Cutout {
                    let Some(hit) =
                        super::cutout::hit(id.value(&doc.source), self.camera, p, depth)
                    else {
                        continue;
                    };
                    hit
                } else {
                    depth
                };
                hits.push((id, depth, 0.));
            }
        }
        let rank = |id: Id| match id.0 {
            Kind::Zone => 1,
            kind if self.logic && (kind.logic() || kind.marker()) => 2,
            _ => 0,
        };
        hits.sort_by(|a, b| {
            rank(b.0)
                .cmp(&rank(a.0))
                .then_with(|| b.1.total_cmp(&a.1))
                .then_with(|| b.2.total_cmp(&a.2))
        });
        hits.into_iter().map(|(id, _, _)| id).collect()
    }

    pub fn pick(&mut self, doc: &Document, p: Pixel) -> Option<Id> {
        let candidates = self.under(doc, p);
        let pick = self
            .last_click
            .take()
            .filter(|(at, _)| dist(*at, p) <= 4.)
            .and_then(|(_, last)| candidates.iter().position(|&id| id == last))
            .and_then(|i| candidates.get(i + 1))
            .or_else(|| candidates.first())
            .copied();
        self.last_click = pick.map(|id| (p, id));
        pick
    }
}
