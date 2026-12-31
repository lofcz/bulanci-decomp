use super::super::Camera;
use super::{Rect, Texture};
use bulanci_core::arena::{interactions::Animation, map::Map, Point};

impl super::Scene {
    pub(in crate::competition) fn sentry_muzzle(
        &self,
        frame: &bulanci_core::arena::Frame,
        tick: u32,
        pos: Point,
    ) -> Option<Point> {
        let map = self.scenery.level();
        let state = &frame.interactions;
        let watch = state.watches.iter().find(|watch| {
            watch
                .warning(map, &frame.destruction)
                .is_some_and(|(lane, fire)| {
                    lane.muzzle == pos
                        && tick.abs_diff(fire.end) <= bulanci_core::arena::net::SNAPSHOT_INTERVAL
                })
        })?;
        self.barrel_tip(watch, frame.seed, state, &frame.destruction, tick)
    }

    pub(super) fn barrel_tip(
        &self,
        watch: &bulanci_core::arena::interactions::Watch,
        seed: u64,
        state: &super::State,
        damage: &super::destruction::State,
        tick: u32,
    ) -> Option<Point> {
        let map = self.scenery.level();
        let (lane, _) = watch.warning(map, damage)?;
        let clip = map
            .interactions
            .animations
            .iter()
            .find(|clip| !clip.on_break && clip.trigger == Some([watch.index, watch.lane]))?;
        let (feet, frame) = clip.placement(map, tick, seed, state, damage)?;
        let feet = anchor(self.camera, map, clip, feet);
        let texture = super::SHEETS.with_borrow_mut(|s| s.get(&clip.texture))?;
        let src = Rect::new(
            f32::from(frame.left),
            f32::from(frame.top),
            f32::from(clip.width),
            f32::from(clip.height),
        );
        let scale = f32::from(clip.scale) * 0.001;
        origin(self.camera, &texture, src, feet, scale, lane.facing)
    }
}

pub(super) fn anchor(camera: Camera, map: &Map, clip: &Animation, feet: Point) -> Point {
    let Some(part) = clip.part else { return feet };
    if camera.yaw == 0. || !map.interactions.sentries.iter().any(|s| s.body == part) {
        return feet;
    }
    let pivot = map.parts[usize::from(part)].center();
    let (s, c) = camera.yaw.sin_cos();
    let x = (feet.x - pivot.x) as f32 * if c < 0. { -1. } else { 1. };
    let y = (feet.y - pivot.y) as f32;
    Point::new(
        pivot.x + (c * x - s * y).round() as i32,
        pivot.y + (s * x + c * y).round() as i32,
        feet.z,
    )
}

pub(super) fn flip(camera: Camera, lead: Point) -> bool {
    lead.x != 0 && camera.yaw.cos() < 0.
}

fn origin(
    camera: Camera,
    texture: &Texture,
    source: Rect,
    feet: Point,
    size: f32,
    lead: Point,
) -> Option<Point> {
    let width = source.width as i32;
    let height = source.height as i32;
    let [right, down, eye] = camera.axes();
    let horizontal = lead.x != 0;
    let (length, breadth, sign) = if horizontal {
        (width, height, lead.x)
    } else {
        (height, width, lead.y)
    };
    let cell = |offset: i32, u: i32| if horizontal { (offset, u) } else { (u, offset) };
    for depth in 0..length {
        let v = if sign < 0 { depth } else { length - 1 - depth };
        let mut start = 0;
        let mut span = 0;
        let mut run = 0;
        for u in 0..breadth {
            let (x, y) = cell(v, u);
            let col = source.x as usize + x as usize;
            let row = source.y as usize + y as usize;
            let offset = row * texture.width() as usize + col;
            if *texture.rgba().get(offset * 4 + 3)? < 128 {
                run = 0;
                continue;
            }
            run += 1;
            if run > span {
                start = u + 1 - run;
                span = run;
            }
        }
        if span == 0 {
            continue;
        }
        let (x, y) = cell(v, start + (span - 1) / 2);
        let x = if flip(camera, lead) { width - 1 - x } else { x };
        let x = (x as f32 + 0.5 - source.width * 0.5) * size;
        let y = (y as f32 + 0.5 - source.height) * size;
        let project = |i: usize| (right[i] * x + down[i] * y + eye[i] * 3.).round() as i32;
        return Some(feet + Point::new(project(0), project(1), project(2)));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_separate_antenna_does_not_drag_the_flash_off_the_barrel() {
        let mut pixels = vec![0; 16 * 16 * 4];
        for row in [2, 10, 11, 12] {
            pixels[(row * 16 + 13) * 4 + 3] = 255;
        }
        let texture = Texture::from_rgba(16, 16, pixels).unwrap();
        let bounds = Rect::new(1., 1., 14., 14.);
        let feet = Point::default();
        for turn in [0., 0.79, 2.35, std::f32::consts::PI] {
            let camera = Camera {
                yaw: turn,
                zoom: 1.,
                ..Camera::default()
            };
            let muzzle = origin(camera, &texture, bounds, feet, 4., Point::new(1, 0, 0)).unwrap();
            let [x, y] = camera.project(muzzle);
            let [cx, cy] = camera.project(feet);
            assert!((x - cx - 22. * turn.cos().signum()).abs() < 1.);
            assert!((y - cy + 14.).abs() < 1.);
        }
    }
}
