use super::{extend, vector, Camera, Map, Scene, Uniforms, Vector};
use bulanci_core::arena::combat::HEIGHT;
use bulanci_core::arena::map::Ramp;
use bytemuck::{Pod, Zeroable};

const MAX_DECKS: usize = 24;
const RADIUS_WORLD: i32 = HEIGHT * 6;
const EDGE: f32 = 3.;
const CENTER_LIFT: f32 = 14.;

#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
struct Deck {
    min: Vector,
    max: Vector,
}

#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Passage {
    lens: Vector,
    decks: [Deck; MAX_DECKS],
}

impl Uniforms {
    pub(in super::super) fn passage_view(&self, camera: Camera) -> Option<Camera> {
        let radius = self.passage.lens[2];
        if self.exposure[3] > 0. {
            if radius > 0. {
                return Some(camera);
            }
            let [x, y, z, width] = self.exposure;
            return Some(Camera {
                center: [x, y, z],
                zoom: super::HEIGHT as f32 * 0.5 * self.center[3] / width,
                ..camera
            });
        }
        if radius <= 0. {
            return None;
        }
        let [x, y, z, _] = self.focus;
        Some(Camera {
            center: [x, y, z],
            zoom: super::HEIGHT as f32 * 0.5 / (radius / self.center[3] + CENTER_LIFT),
            ..camera
        })
    }

    pub(super) fn crossings(&mut self, scene: &Scene, map: &Map) {
        self.passage = Passage::zeroed();
        let Some(foot) = scene.focus.filter(|_| self.focus[3] > 0.) else {
            return;
        };
        let altitude = foot.z + HEIGHT;
        let mut count = 0;
        for &index in &map.walkable {
            let Some(solid) = map.solids.get(usize::from(index)) else {
                continue;
            };
            let (min, max) = (solid.min, solid.max);
            if solid.ramp != Ramp::Flat || min.z < altitude {
                continue;
            }
            let dx = foot.x.clamp(min.x, max.x) - foot.x;
            let dy = foot.y.clamp(min.y, max.y) - foot.y;
            let distance = i64::from(dx).pow(2) + i64::from(dy).pow(2);
            if distance >= i64::from(RADIUS_WORLD).pow(2) {
                continue;
            }
            let d = distance as f32;
            let list = &mut self.passage.decks;
            let at = list[..count].partition_point(|entry| entry.min[3] <= d);
            if at == list.len() {
                continue;
            }
            count = (count + 1).min(MAX_DECKS);
            list.copy_within(at..count - 1, at + 1);

            list[at] = Deck {
                min: extend(vector(min).map(|p| p - EDGE), d),
                max: extend(vector(max).map(|p| p + EDGE), 0.),
            };
        }
        if count > 0 {
            let nearest = self.passage.decks[0].min[3];
            let approach = (2. - nearest.sqrt() * 2. / RADIUS_WORLD as f32).min(1.);
            let radius = RADIUS_WORLD as f32 * approach * approach * (3. - 2. * approach);
            let [x, y] = scene.camera.project(foot);
            let zoom = scene.camera.zoom;
            self.focus[3] = self.focus[3].min((HEIGHT as f32 + 8.) * zoom);
            self.passage.lens = [x, y - CENTER_LIFT * zoom, radius * zoom, count as f32];
        }
    }
}
