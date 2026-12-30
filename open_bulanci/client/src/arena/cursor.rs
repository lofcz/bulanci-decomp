use crate::asset::AssetServer;
use crate::cursor_atlas::{frame_motion, CursorAtlasSet};
use crate::generated::assets::menu::cursor;
use crate::gfx::{Canvas, Color, Rect, Texture, HEIGHT, WIDTH};
use std::cell::RefCell;
use std::collections::VecDeque;

const TRAIL: usize = 30;
const SAMPLE_MS: u64 = 10;
const STORED_FRAME_MS: u64 = 85;
const DOT: Color = Color::new(255, 255, 255, 100);
const RETICLE: Color = Color::new(255, 255, 255, 128);
const SIGHT: Color = Color::new(255, 0, 0, 128);

#[derive(Default)]
pub struct Cursor {
    active: RefCell<Option<Animation>>,
}

struct Animation {
    pointer: (i32, i32),
    trail: VecDeque<(i32, i32)>,
    target: Option<(i32, i32)>,
    sample_ms: u64,
    track_start: u64,
    track: usize,
    frame: usize,
    offset: (i32, i32),
    pending: (i32, i32),
    rng: u32,
}

impl Animation {
    fn new(now: u64) -> Self {
        Self {
            pointer: (0, 0),
            trail: VecDeque::with_capacity(TRAIL),
            target: None,
            sample_ms: now,
            track_start: now,
            track: 0,
            frame: 0,
            offset: (2, 3),
            pending: (2, 3),
            rng: 1,
        }
    }

    fn advance(&mut self, now: u64, tracks: &CursorAtlasSet) {
        self.advance_track(now, tracks);
        if self.target.is_some() {
            self.offset = self.pending;
        }
        if now - self.sample_ms >= SAMPLE_MS {
            self.sample_ms += SAMPLE_MS;
            self.trail.push_back(self.pointer);
            if self.trail.len() == TRAIL {
                self.target = self.trail.pop_front();
            }
        }
    }

    fn advance_track(&mut self, now: u64, tracks: &CursorAtlasSet) {
        let tracks = tracks.atlases();
        let Some(atlas) = tracks.get(self.track) else {
            return;
        };
        let count = atlas.frame_count() as u64;
        let duration = (count + 1) * STORED_FRAME_MS;
        while let Some(frame) = atlas.frames.get(self.frame) {
            let next = (self.frame + 1) as u64 * duration / count;
            if now - self.track_start < next {
                break;
            }
            let (dx, dy) = frame_motion(frame);
            self.pending.0 += i32::from(dx);
            self.pending.1 += i32::from(dy);
            self.frame += 1;
            if self.frame >= atlas.frame_count() {
                self.rng = self.rng.wrapping_mul(214013).wrapping_add(2531011);
                self.track = ((self.rng >> 16) & 32767) as usize * tracks.len() / 32768;
                self.frame = 0;
                self.track_start = now;
                break;
            }
        }
    }

    fn draw_dot(&self, canvas: &mut Canvas, tracks: &CursorAtlasSet) {
        let Some((x, y)) = self.target else { return };
        let Some(track) = tracks.atlases().get(self.track) else {
            return;
        };
        let Some(frame) = track.frames.get(self.frame) else {
            return;
        };
        let rect = frame.rect;
        let source = Rect::new(rect.x as f32, rect.y as f32, rect.w as f32, rect.h as f32);
        let destination = Rect::new(
            (x + self.offset.0 - frame.origin.0) as f32,
            (y + self.offset.1 - frame.origin.1) as f32,
            source.width,
            source.height,
        );
        canvas.sprite(track.texture(), Some(source), destination, DOT);
    }
}

impl Cursor {
    pub fn load_tracks(assets: &AssetServer) -> anyhow::Result<CursorAtlasSet> {
        CursorAtlasSet::load(
            assets,
            cursor::CURSOR_COMPOSITION,
            &[
                (cursor::CURSOR_IDLE_A, cursor::CURSOR_IDLE_A_PNG),
                (cursor::CURSOR_IDLE_B, cursor::CURSOR_IDLE_B_PNG),
                (cursor::CURSOR_IDLE_C, cursor::CURSOR_IDLE_C_PNG),
            ],
        )
    }

    pub fn update(&self, active: bool, now_ms: u64, mouse: (f32, f32), tracks: &CursorAtlasSet) {
        let mut current = self.active.borrow_mut();
        if !active {
            *current = None;
            return;
        }
        let animation = current.get_or_insert_with(|| Animation::new(now_ms));
        if now_ms < animation.sample_ms || now_ms < animation.track_start {
            *animation = Animation::new(now_ms);
        }
        let x = mouse.0.round().clamp(0., WIDTH as f32 - 1.) as i32;
        let y = mouse.1.round().clamp(0., HEIGHT as f32 - 1.) as i32;
        animation.pointer = (x, y);
        animation.advance(now_ms, tracks);
    }

    pub fn draw(&self, canvas: &mut Canvas, tracks: &CursorAtlasSet, reticle: &Texture) {
        let current = self.active.borrow();
        let Some(animation) = current.as_ref() else {
            return;
        };
        animation.draw_dot(canvas, tracks);
        let (x, y) = animation.pointer;
        let (w, h) = (reticle.width() as i32, reticle.height() as i32);
        let (left, top) = (x - w / 2, y - h / 2);
        let (right, bottom) = (left + w, top + h);
        canvas.draw_rectangle(0, y, left, 1, SIGHT);
        canvas.draw_rectangle(right, y, WIDTH as i32 - right, 1, SIGHT);
        canvas.draw_rectangle(x, 0, 1, top, SIGHT);
        canvas.draw_rectangle(x, bottom, 1, HEIGHT as i32 - bottom, SIGHT);
        let bounds = Rect::new(left as f32, top as f32, w as f32, h as f32);
        canvas.sprite(reticle, None, bounds, RETICLE);
    }
}
