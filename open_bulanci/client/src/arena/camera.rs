//! Extended Bulánci: views onto maps larger than the screen.
//!
//! The original only knows an 800 × 515 arena above the HUD. A level can make its
//! world larger with `engine.set_tunable("arena_w", …)` and `"arena_h"`. The
//! camera then keeps each local player in the middle of their own view and stops
//! at the edges of the world. One player gets the whole arena, two players share
//! it side by side and three or four get a quarter each.
//!
//! The camera follows with a critically damped spring (the usual “smooth damp”),
//! so the uneven 5–10 px walking steps do not shake the whole map. After a jump
//! such as a respawn or a teleport it moves straight to the new place. Arenas
//! that fit the screen keep the original fixed view, pixel for pixel.

use crate::gfx::Rect;
use bulanci_core::engine::{ARENA_HEIGHT, ARENA_WIDTH};
use bulanci_core::lockstep::MAX_PLAYERS;

/// Time in seconds for the camera to catch up with a moving player. Chosen by
/// eye in the browser version, not measured: the original has no camera.
const SMOOTH_TIME_S: f32 = 0.12;
/// A larger move than this is a jump, and the camera follows it at once.
const SNAP_DISTANCE: f32 = 260.0;
/// Width of the dark line between split views.
const DIVIDER: i32 = 2;

/// One part of the screen showing the world from `origin`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen rectangle in logical 800 × 600 pixels.
    pub screen: (i32, i32, i32, i32),
    /// World point drawn at the top left corner of `screen`.
    pub origin: (i32, i32),
}

impl View {
    /// The original fixed arena.
    pub const FULL: Self = Self {
        screen: (0, 0, ARENA_WIDTH, ARENA_HEIGHT),
        origin: (0, 0),
    };

    pub fn is_full_screen(&self) -> bool {
        *self == Self::FULL
    }
}

/// Screen rectangles for `count` followed players, as in the browser version.
pub fn layout(count: usize) -> Vec<(i32, i32, i32, i32)> {
    let (w, h) = (ARENA_WIDTH, ARENA_HEIGHT);
    match count {
        0 | 1 => vec![(0, 0, w, h)],
        2 => vec![(0, 0, w / 2, h), (w / 2, 0, w / 2, h)],
        n => {
            let top = (h + 1) / 2;
            [
                (0, 0, w / 2, top),
                (w / 2, 0, w / 2, top),
                (0, top, w / 2, h - top),
                (w / 2, top, w / 2, h - top),
            ]
            .into_iter()
            .take(n.min(4))
            .collect()
        }
    }
}

/// The world is larger than the arena, so the views need a camera.
pub fn scrolls(world: (i32, i32)) -> bool {
    world.0 > ARENA_WIDTH || world.1 > ARENA_HEIGHT
}

/// One step of a critically damped spring towards `target`.
fn smooth_damp(current: f32, target: f32, velocity: &mut f32, dt: f32) -> f32 {
    let omega = 2.0 / SMOOTH_TIME_S;
    let x = omega * dt;
    let decay = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
    let change = current - target;
    let temp = (*velocity + omega * change) * dt;
    *velocity = (*velocity - omega * temp) * decay;
    target + (change + temp) * decay
}

#[derive(Clone, Copy, Debug, Default)]
struct Follow {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    ready: bool,
}

/// Camera state of every followed player, advanced by simulation time.
#[derive(Clone, Debug, Default)]
pub struct Cameras {
    follow: [Follow; MAX_PLAYERS as usize],
    last_ms: Option<u64>,
}

impl Cameras {
    /// Views for this frame. `targets` are the followed players' ids and the
    /// world points to keep in the middle of their views, `now_ms` is the level
    /// clock, so the camera stops when the game is paused.
    pub fn views(
        &mut self,
        world: (i32, i32),
        targets: &[(u8, i32, i32)],
        now_ms: u64,
    ) -> Vec<View> {
        if !scrolls(world) {
            self.last_ms = None;
            self.follow = Default::default();
            return vec![View::FULL];
        }
        let dt = self.last_ms.map_or(0.0, |last| {
            now_ms.saturating_sub(last).min(250) as f32 / 1000.0
        });
        self.last_ms = Some(now_ms);
        let rects = layout(targets.len());
        let mut views = Vec::with_capacity(rects.len());
        for (i, &(sx, sy, sw, sh)) in rects.iter().enumerate() {
            let Some(&(id, px, py)) = targets.get(i) else {
                views.push(View {
                    screen: (sx, sy, sw, sh),
                    origin: (0, 0),
                });
                continue;
            };
            let max_x = (world.0 - sw).max(0) as f32;
            let max_y = (world.1 - sh).max(0) as f32;
            let tx = (px as f32 - sw as f32 / 2.0).clamp(0.0, max_x);
            let ty = (py as f32 - sh as f32 / 2.0).clamp(0.0, max_y);
            let f = &mut self.follow[usize::from(id) % MAX_PLAYERS as usize];
            if !f.ready || (tx - f.x).hypot(ty - f.y) > SNAP_DISTANCE {
                *f = Follow {
                    x: tx,
                    y: ty,
                    vx: 0.0,
                    vy: 0.0,
                    ready: true,
                };
            } else if dt > 0.0 {
                f.x = smooth_damp(f.x, tx, &mut f.vx, dt).clamp(0.0, max_x);
                f.y = smooth_damp(f.y, ty, &mut f.vy, dt).clamp(0.0, max_y);
            }
            views.push(View {
                screen: (sx, sy, sw, sh),
                origin: (f.x.round() as i32, f.y.round() as i32),
            });
        }
        views
    }
}

/// Lines between split views, as screen rectangles.
pub fn dividers(views: &[View]) -> Vec<Rect> {
    if views.len() < 2 {
        return Vec::new();
    }
    let half = DIVIDER / 2;
    let mut lines = vec![Rect::new(
        (ARENA_WIDTH / 2 - half) as f32,
        0.,
        DIVIDER as f32,
        ARENA_HEIGHT as f32,
    )];
    if views.len() > 2 {
        let top = (ARENA_HEIGHT + 1) / 2;
        lines.push(Rect::new(
            0.,
            (top - half) as f32,
            ARENA_WIDTH as f32,
            DIVIDER as f32,
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_worlds_keep_the_original_view() {
        let mut cams = Cameras::default();
        assert_eq!(
            cams.views((800, 515), &[(0, 700, 400)], 0),
            vec![View::FULL]
        );
    }

    #[test]
    fn views_split_for_local_players() {
        assert_eq!(layout(1), vec![(0, 0, 800, 515)]);
        assert_eq!(layout(2), vec![(0, 0, 400, 515), (400, 0, 400, 515)]);
        assert_eq!(layout(3).len(), 3);
        assert_eq!(layout(4)[3], (400, 258, 400, 257));
    }

    #[test]
    fn camera_centres_the_player_and_stops_at_the_edges() {
        let mut cams = Cameras::default();
        let world = (2000, 1200);
        let v = cams.views(world, &[(0, 1000, 600)], 0);
        assert_eq!(v[0].origin, (600, 343));
        let v = cams.views(world, &[(0, 10, 10)], 16);
        assert_eq!(v[0].origin, (0, 0), "a jump moves the camera at once");
        let v = cams.views(world, &[(0, 1990, 1190)], 32);
        assert_eq!(v[0].origin, (1200, 685));
    }

    #[test]
    fn camera_eases_after_a_walking_step() {
        let mut cams = Cameras::default();
        let world = (2000, 1200);
        cams.views(world, &[(0, 1000, 600)], 0);
        let v = cams.views(world, &[(0, 1010, 600)], 16);
        let x = v[0].origin.0;
        assert!((600..610).contains(&x), "eases towards the player, got {x}");
        let mut last = x;
        for step in 2..60 {
            last = cams.views(world, &[(0, 1010, 600)], step * 16)[0].origin.0;
        }
        assert_eq!(last, 610);
    }
}
