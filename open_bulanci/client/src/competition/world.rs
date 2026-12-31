use crate::gfx::{Color, Rect, Texture, HEIGHT, WIDTH};
use bulanci_core::arena::{
    destruction::{Falling, Fragment, State, Terrain},
    map::Map,
    rules::Zone,
    scenery::{Cutout, MeshInstance},
    Frame, Mode, Point,
};

use std::sync::Arc;

mod geometry;
mod landmarks;
mod lighting;
mod marks;
mod renderer;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests_gpu;
mod textures;

pub(super) use marks::{Decal, Finish};
pub(crate) use renderer::Renderer;

type Vec3 = [f32; 3];
const VOLUMES: usize = 3 * bulanci_core::arena::MAX_PLAYERS;
const VOLUME_RANGE: f32 = 255.;

#[derive(Clone, Default)]
struct Scenery {
    map: u8,
    banners: bool,
    preview: Option<Arc<Map>>,
    revision: u64,
    fractures: State,
}

impl PartialEq for Scenery {
    fn eq(&self, rhs: &Self) -> bool {
        self.fractures == rhs.fractures && self.same_level(rhs)
    }
}

impl Scenery {
    fn same_level(&self, rhs: &Self) -> bool {
        self.map == rhs.map
            && self.banners == rhs.banners
            && self.revision == rhs.revision
            && match (&self.preview, &rhs.preview) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
    }

    fn broken(&self, index: usize) -> bool {
        self.fractures.broken(index)
    }

    fn terrain(&self) -> Terrain<'_> {
        Terrain::new(self.level(), &self.fractures)
    }

    fn level(&self) -> &Map {
        self.preview
            .as_deref()
            .unwrap_or_else(|| Map::get(self.map))
    }

    fn props(&self) -> impl Iterator<Item = &MeshInstance> {
        self.level().scenery.iter().filter(move |p| {
            (self.banners || !p.banner) && p.part.is_none_or(|id| !self.broken(usize::from(id)))
        })
    }
}

fn vector(p: Point) -> Vec3 {
    [p.x as f32, p.y as f32, p.z as f32]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn delta(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn unit(v: Vec3) -> Vec3 {
    let length = dot(v, v).sqrt().max(f32::EPSILON);
    v.map(|c| c / length)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub center: Vec3,
    pub zoom: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            center: [0.; 3],
            zoom: 1.,
            yaw: 0.,
            pitch: 55_f32.to_radians(),
        }
    }
}

impl Camera {
    fn axes(self) -> [Vec3; 3] {
        let (s, c) = self.yaw.sin_cos();
        let (tilt, rise) = self.pitch.sin_cos();
        [
            [c, s, 0.],
            [-s * tilt, c * tilt, -rise],
            [-s * rise, c * rise, tilt],
        ]
    }

    pub fn project(self, point: Point) -> [f32; 2] {
        self.project_f32(vector(point))
    }

    pub fn project_f32(self, point: Vec3) -> [f32; 2] {
        let p = delta(point, self.center);
        let [right, down, _] = self.axes();
        [
            WIDTH as f32 * 0.5 + dot(right, p) * self.zoom,
            HEIGHT as f32 * 0.5 + dot(down, p) * self.zoom,
        ]
    }

    pub fn unproject(self, [x, y]: [f32; 2], z: f32) -> [f32; 2] {
        let (s, c) = self.yaw.sin_cos();
        let (tilt, rise) = self.pitch.sin_cos();
        let scale = self.zoom.max(f32::EPSILON);
        let u = (x - WIDTH as f32 * 0.5) / scale;
        let v = ((y - HEIGHT as f32 * 0.5) / scale + (z - self.center[2]) * rise)
            / tilt.max(f32::EPSILON);
        [
            self.center[0] + u * c - v * s,
            self.center[1] + v * c + u * s,
        ]
    }
}

#[derive(Clone, Copy)]
enum Projection {
    Upright,
    Tumble(f32),
    Volume { index: u32, scatter: bool },
}

pub(super) enum VolumePaint {
    Image(Option<Rect>),
    Cloud { flat: Rect, detail: Rect },
}

impl From<Option<Rect>> for VolumePaint {
    fn from(rect: Option<Rect>) -> Self {
        Self::Image(rect)
    }
}

struct Sprite {
    base: Texture,
    relief: Option<(Texture, Texture)>,
    source: Rect,
    screen: Rect,
    tint: Color,
    feet: Point,
    projection: Projection,
}

struct Flash {
    pos: Point,
    color: [u8; 3],
    radius: f32,
    intensity: f32,
}

struct Shadow {
    foot: Point,
    floor: Point,
    radius: f32,
}

#[derive(Clone, Copy)]
enum Trail {
    Beam,
    Flare,
    Tracer,
    Drop,
    Spark,
}

struct Streak {
    from: Vec3,
    to: Vec3,
    width: f32,
    tint: Color,
    style: Trail,
}

pub struct Scene {
    camera: Camera,
    focus: Option<Point>,
    pub(super) exposure: Option<(Point, f32)>,
    clearings: Vec<Point>,
    scenery: Scenery,
    broken_lights: u64,
    tick: u32,
    zone: Option<(Zone, u32)>,
    sprites: Vec<Sprite>,
    decals: Vec<Decal>,
    fragments: Vec<Fragment>,
    falling: Vec<Falling>,
    shadows: Vec<Shadow>,
    streaks: Vec<Streak>,
    flashes: Vec<Flash>,
    volumes: Vec<Point>,
}

impl Scene {
    pub fn new(camera: Camera, frame: &Frame) -> Self {
        let zone = frame.objectives.zone;
        let royale = frame.mode == Mode::BattleRoyale && (zone.radius > 0 || zone.deadline != 0);
        let scenery = Scenery {
            map: frame.map,
            banners: frame.mode != Mode::Ctf,
            fractures: frame.destruction.fractures(),
            preview: frame.working_map().cloned(),
            ..Scenery::default()
        };
        let mut scene = Self::empty(camera, scenery);
        scene.zone = royale.then_some((zone, frame.tick));
        scene.broken_lights = frame.broken_lights;
        scene.tick = frame.tick;
        scene.loads(&frame.destruction);
        scene.landmarks(frame.seed, &frame.interactions, &frame.destruction);
        if frame.map().cutouts.iter().any(Cutout::overhead) {
            scene.clearings.extend(
                frame
                    .players
                    .iter()
                    .filter(|player| player.visible && player.alive())
                    .map(|player| player.pos),
            );
        }
        scene
    }

    #[cfg(test)]
    pub fn preview(camera: Camera, map: Arc<Map>, revision: u64) -> Self {
        Self::preview_at(camera, map, revision, 0)
    }

    pub fn preview_at(camera: Camera, map: Arc<Map>, revision: u64, tick: u32) -> Self {
        Self::preview_state(
            camera,
            map,
            revision,
            tick,
            &Default::default(),
            &Default::default(),
        )
    }

    pub fn preview_state(
        camera: Camera,
        map: Arc<Map>,
        revision: u64,
        tick: u32,
        state: &bulanci_core::arena::interactions::State,
        damage: &State,
    ) -> Self {
        let scenery = Scenery {
            map: map.id,
            banners: true,
            preview: Some(map),
            revision,
            fractures: damage.fractures(),
        };
        let mut scene = Self::empty(camera, scenery);
        scene.tick = tick;
        scene.loads(damage);
        scene.landmarks(0, state, damage);
        scene
    }

    fn empty(camera: Camera, scenery: Scenery) -> Self {
        Self {
            camera,
            focus: None,
            exposure: None,
            clearings: Vec::new(),
            scenery,
            broken_lights: 0,
            tick: 0,
            zone: None,
            sprites: Vec::new(),
            decals: Vec::new(),
            fragments: Vec::new(),
            falling: Vec::new(),
            shadows: Vec::new(),
            streaks: Vec::new(),
            flashes: Vec::new(),
            volumes: Vec::new(),
        }
    }

    fn loads(&mut self, damage: &State) {
        self.falling
            .extend(damage.falling(self.scenery.level(), self.tick));
        for i in 0..self.falling.len() {
            let body = self.falling[i];
            let part = &self.scenery.level().parts[usize::from(body.index)];
            let size = part.max - part.min;
            let center = part.center();
            let feet = Point::new(center.x, center.y, part.min.z - body.drop);
            let floor = Point::new(center.x, center.y, body.floor);
            self.raised_shadow(feet, floor, size.x.min(size.y) as f32 * 0.5);
        }
    }

    pub fn focus(&mut self, feet: Point) {
        self.focus = Some(feet);
    }

    pub fn billboard(
        &mut self,
        texture: &Texture,
        source: Option<Rect>,
        screen: Rect,
        tint: Color,
        feet: Point,
    ) {
        self.push_sprite(texture, None, source, screen, tint, feet);
    }

    pub(super) fn tumble(
        &mut self,
        texture: &Texture,
        source: Rect,
        size: [f32; 2],
        tint: Color,
        center: Point,
        roll: f32,
    ) {
        let [w, h] = size.map(|length| length * self.camera.zoom);
        let [x, y] = self.camera.project(center);
        let bounds = |w: f32, h: f32| Rect::new(x - 0.5 * w, y - 0.5 * h, w, h);
        let span = w.hypot(h);
        if let Some(sprite) = self.push_sprite(
            texture,
            None,
            Some(source),
            bounds(span, span),
            tint,
            center,
        ) {
            sprite.projection = Projection::Tumble(roll);
            sprite.screen = bounds(w, h);
        }
    }

    pub(super) fn plume(
        &mut self,
        texture: &Texture,
        paint: impl Into<VolumePaint>,
        screen: Rect,
        tint: Color,
        center: Point,
        origin: Point,
    ) {
        let next = self.volumes.len();
        let (source, detail) = match paint.into() {
            VolumePaint::Image(source) => (source, None),
            VolumePaint::Cloud { flat, detail } => (Some(flat), Some(detail)),
        };
        let slot = self
            .volumes
            .iter()
            .rposition(|&p| p == origin)
            .unwrap_or(next);
        if slot >= VOLUMES {
            self.billboard(texture, source, screen, tint, center);
            return;
        }
        if let Some(sprite) =
            self.push_sprite(texture, None, detail.or(source), screen, tint, center)
        {
            sprite.projection = Projection::Volume {
                index: slot as u32,
                scatter: detail.is_some(),
            };
            if slot == next {
                self.volumes.push(origin);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn relief(
        &mut self,
        texture: &Texture,
        normals: &Texture,
        depth: &Texture,
        source: Option<Rect>,
        screen: Rect,
        tint: Color,
        feet: Point,
    ) {
        self.push_sprite(
            texture,
            Some((normals.clone(), depth.clone())),
            source,
            screen,
            tint,
            feet,
        );
    }

    fn push_sprite(
        &mut self,
        texture: &Texture,
        relief: Option<(Texture, Texture)>,
        source: Option<Rect>,
        screen: Rect,
        tint: Color,
        feet: Point,
    ) -> Option<&mut Sprite> {
        if tint.a == 0
            || screen.width == 0.
            || screen.height == 0.
            || screen.x + screen.width.max(0.) <= 0.
            || screen.y + screen.height.max(0.) <= 0.
            || screen.x + screen.width.min(0.) >= WIDTH as f32
            || screen.y + screen.height.min(0.) >= HEIGHT as f32
        {
            return None;
        }
        let source = source
            .unwrap_or_else(|| Rect::new(0., 0., texture.width() as f32, texture.height() as f32));
        self.sprites.push(Sprite {
            base: texture.clone(),
            relief,
            source,
            screen,
            tint,
            feet,
            projection: Projection::Upright,
        });
        self.sprites.last_mut()
    }

    pub fn streak(&mut self, from: Point, to: Point, width: f32, tint: Color) {
        self.streak_f32(vector(from), vector(to), width, tint)
    }

    pub fn streak_f32(&mut self, from: Vec3, to: Vec3, width: f32, tint: Color) {
        self.trail(from, to, width, tint, Trail::Beam)
    }

    pub fn flare(&mut self, from: Point, to: Point, width: f32, tint: Color) {
        self.trail(vector(from), vector(to), width, tint, Trail::Flare)
    }

    pub fn tracer(&mut self, from: Point, to: Point, width: f32, tint: Color) {
        self.trail(vector(from), vector(to), width, tint, Trail::Tracer)
    }

    pub fn droplet(&mut self, from: Point, to: Point, width: f32, tint: Color) {
        self.trail(vector(from), vector(to), width, tint, Trail::Drop)
    }

    pub fn spark(&mut self, from: Point, to: Point, width: f32, tint: Color) {
        self.trail(
            vector(from),
            vector(to),
            width.max(3.6 / self.camera.zoom),
            tint,
            Trail::Spark,
        )
    }

    fn trail(&mut self, from: Vec3, to: Vec3, width: f32, tint: Color, style: Trail) {
        if width > 0. && tint.a > 0 && (from != to || matches!(style, Trail::Spark)) {
            self.streaks.push(Streak {
                from,
                to,
                width,
                tint,
                style,
            });
        }
    }

    pub fn shadow(&mut self, feet: Point, radius: f32) {
        self.raised_shadow(feet, feet, radius);
    }

    pub(super) fn raised_shadow(&mut self, foot: Point, floor: Point, radius: f32) {
        if radius > 0. {
            self.shadows.push(Shadow {
                foot,
                floor,
                radius,
            });
        }
    }

    pub fn light(&mut self, pos: Point, color: [u8; 3], radius: f32, intensity: f32) {
        if radius > 0. && intensity > 0. {
            self.flashes.push(Flash {
                pos,
                color,
                radius,
                intensity,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_capture_bases_are_clear_of_decorative_banners_on_every_map() {
        for id in 0..Map::count() {
            let map = Map::get(id);
            let mut frame = Frame {
                map: id,
                mode: Mode::Ctf,
                ..Default::default()
            };
            let flags = Scene::new(Camera::default(), &frame).scenery;
            assert!(flags.props().eq(map.scenery.iter().filter(|p| !p.banner)));
            frame.mode = Mode::Tdm;
            let regular = Scene::new(Camera::default(), &frame).scenery;
            assert!(regular.props().eq(map.scenery.iter()));
            assert!(flags != regular);
        }
    }

    #[test]
    fn inclined_camera_projects_the_same_aim_across_floors_and_zoom_levels() {
        for pitch in [25., 55., 90.] {
            for yaw in [0., 97., 215., 340.] {
                for zoom in [0.06, 1., 3.5] {
                    let camera = Camera {
                        center: [512.5, 800., 83.],
                        zoom,
                        yaw: f32::to_radians(yaw),
                        pitch: f32::to_radians(pitch),
                    };
                    for z in [0., 50., 147.] {
                        let point = [232.5, 760., z];
                        let [x, y] = camera.unproject(camera.project_f32(point), z);
                        assert!((x - point[0]).abs() < 0.002);
                        assert!((y - point[1]).abs() < 0.002);
                    }
                }
            }
        }
    }
}
