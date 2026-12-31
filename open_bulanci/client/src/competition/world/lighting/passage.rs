use super::{extend, vector, Camera, Map, Region, Scene, Uniforms, Vector};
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
    pub(in super::super) fn passage_region(&self, camera: Camera, clip: &Region) -> Option<Region> {
        let [x, y, radius, _] = self.passage.lens;
        let [u, v, z, width] = self.exposure;
        if radius <= 0. && width <= 0. {
            return None;
        }
        let mut left = clip.left + clip.width;
        let mut top = clip.top + clip.height;
        let mut right = clip.left;
        let mut bottom = clip.top;
        let mut include = |[x, y]: [f32; 2], r: f32| {
            let r = r + 1.;
            let x0 = clip.left.max((x - r).floor() as u32);
            let y0 = clip.top.max((y - r).floor() as u32);
            let x1 = (clip.left + clip.width).min((x + r).ceil() as u32);
            let y1 = (clip.top + clip.height).min((y + r).ceil() as u32);
            if x0 < x1 && y0 < y1 {
                left = left.min(x0);
                top = top.min(y0);
                right = right.max(x1);
                bottom = bottom.max(y1);
            }
        };
        if radius > 0. {
            include([x, y], radius);
        }
        if width > 0. {
            include(camera.project_f32([u, v, z]), width);
        }
        (left < right && top < bottom).then(|| Region {
            left,
            top,
            width: right - left,
            height: bottom - top,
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

#[test]
fn a_flash_between_the_bridge_and_scope_skips_both_overlays() {
    let camera = Camera {
        center: [1024., 768., 16.],
        zoom: 1.5,
        yaw: 0.6,
        ..Default::default()
    };
    let [x, y] = camera.unproject([710., 210.], 0.);
    let mut scene = Uniforms::zeroed();
    scene.passage.lens = [135., 190., 100., 1.];
    scene.exposure = [x, y, 0., 48.];
    let mut tile = Region {
        left: 320,
        top: 150,
        width: 80,
        height: 75,
    };
    assert!(scene.passage_region(camera, &tile).is_none());
    for (left, center) in [(80, 135), (640, 710)] {
        tile.left = left;
        let part = scene.passage_region(camera, &tile).unwrap();
        assert!(part.left <= center && center < part.left + part.width);
        assert!(part.left >= left && part.left + part.width <= left + tile.width);
        assert!(part.top >= tile.top && part.top + part.height <= tile.top + tile.height);
    }
}
