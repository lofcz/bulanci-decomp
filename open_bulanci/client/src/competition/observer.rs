mod browser;
mod dashboard;
mod director;
mod recording;
mod tactics;
#[cfg(test)]
mod tests;
mod timeline;

use super::hud::widgets::{cues, Cue};
use super::world::Camera;
use super::Font;
use crate::gfx::Canvas;
use bulanci_core::arena::{net::Sound, Frame};
#[cfg(test)]
use bulanci_core::arena::{rules::ObjectiveEvent, Event};
use director::{Director, View};
use std::time::Duration;
use timeline::Timeline;
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Drag {
    Timeline,
    World(i32, i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Panel {
    #[default]
    None,
    Scores,
    Tactics,
    Help,
    Events,
}

#[derive(Default)]
pub(super) struct Observer {
    timeline: Timeline,
    director: Director,
    panel: Panel,
    tactics: tactics::Tactics,
    page: usize,
    drag: Option<Drag>,
    hidden: bool,
    delay: u32,
    recording: Option<recording::Recording>,
    highlights: recording::Highlights,
    browser: browser::Browser,
}

impl Observer {
    pub fn set_delay(&mut self, seconds: u32) {
        self.delay = seconds;
    }

    pub fn reviewing(&self) -> bool {
        self.timeline.rate().is_some()
    }

    pub fn dismiss(&mut self) -> bool {
        self.release();
        if self.hidden || self.panel != Panel::None {
            self.hidden = false;
            self.panel = Panel::None;
            true
        } else if self.reviewing() {
            self.key(KeyCode::KeyL, true)
        } else {
            false
        }
    }

    pub fn review_paused(&self) -> bool {
        self.timeline.paused()
    }

    pub fn review_frames(
        &self,
        after: u32,
        through: u32,
    ) -> impl Iterator<Item = (&Frame, &[Sound])> {
        self.timeline.review_frames(after, through)
    }

    #[cfg(test)]
    pub fn push(&mut self, frame: &Frame) {
        self.push_with_sound(frame, &[]);
    }

    pub fn push_with_sound(&mut self, frame: &Frame, sounds: &[Sound]) {
        if self.timeline.latest().is_some_and(|last| {
            last.tick > frame.tick
                || last.map != frame.map
                || last.seed != frame.seed
                || last.mode != frame.mode
        }) {
            if self.recording.is_some() {
                self.reset_timeline();
            } else {
                *self = Self {
                    delay: self.delay,
                    ..Self::default()
                };
            }
        }
        self.index_recording(frame);
        self.timeline.push(frame, sounds);
        if let Some((tick, cue)) = self.highlights.pending {
            if frame.tick >= tick {
                self.highlights.pending = None;
                if self.timeline.bounds().0 <= cue.tick {
                    self.replay(Some(cue));
                }
            }
        }
    }

    pub fn frame(&self) -> Option<&Frame> {
        self.timeline.frame()
    }

    pub fn camera(&self) -> Camera {
        self.director.camera()
    }

    pub fn update(&mut self, dt: Duration) {
        let playing = self.timeline.rate().is_some();
        self.timeline.update(dt);
        if playing && self.timeline.rate().is_none() {
            self.director.resume();
        }
        self.director.update(&self.timeline, dt);
        self.refresh_events();
    }

    pub fn draw(&self, canvas: &mut Canvas, font: &Font) {
        if let Some(scene) = &mut canvas.world {
            if let Some(point) = self.frame().and_then(|frame| self.director.cutaway(frame)) {
                scene.focus(point);
            }
        }
        if !self.hidden {
            self.dashboard(canvas, font);
        }
    }

    pub fn death_cam(&mut self, victim: u8) -> bool {
        if self.timeline.rate().is_some() {
            return false;
        }
        let Some(frame) = self.frame() else {
            return false;
        };
        let Some(cue) = self.timeline.cues().iter().rev().find(|cue| {
            cue.tick == u64::from(frame.tick)
                && cue.other == Some(victim)
                && cue.subject != victim
                && self.timeline.witnessed(cue)
        }) else {
            return false;
        };
        self.replay(Some(*cue));
        true
    }

    fn replay(&mut self, cue: Option<Cue>) {
        self.timeline.instant(cue);
        self.director.replay(cue);
        self.panel = Panel::None;
    }

    fn show(&mut self, panel: Panel) {
        self.hidden = false;
        self.panel = if self.panel == panel {
            Panel::None
        } else {
            panel
        };
        self.page = 0;
    }

    fn select(&mut self, view: View) {
        self.director.select(view);
        self.panel = Panel::None;
    }

    pub fn key(&mut self, key: KeyCode, pressed: bool) -> bool {
        use KeyCode::*;
        if self.director.movement(key, pressed) {
            return true;
        }
        if !pressed {
            return false;
        }
        if self.browsing() && self.event_key(key) {
            return true;
        }
        if self.recording_key(key) {
            return true;
        }
        match key {
            Digit1 => self.select(View::Auto),
            Digit2 => self.select(View::Follow),
            Digit3 => self.select(View::Overview),
            Digit4 => self.select(View::Free),
            Digit5 => self.select(View::Macro),
            KeyQ | KeyE => self.director.cycle(&self.timeline, key == KeyQ),
            KeyG => self.director.grenade(&self.timeline),
            Equal | NumpadAdd => self.wheel(1.),
            Minus | NumpadSubtract => self.wheel(-1.),
            Space => self.timeline.toggle(),
            Home => self.timeline.scrub(0.),
            End | KeyL => {
                self.timeline.live();
                self.director.resume();
            }
            KeyR => self.replay(self.timeline.cues().back().copied()),
            KeyJ | KeyK => self.jump(key == KeyJ),
            ArrowLeft | ArrowRight => self.timeline.skip(if key == ArrowLeft { -3 } else { 3 }),
            Comma | Period => self.timeline.step(if key == Comma { -1 } else { 1 }),
            BracketLeft | BracketRight => {
                self.timeline.speed(if key == BracketLeft { -1 } else { 1 })
            }
            KeyM => self.toggle_map(),
            KeyB => self.events_panel(),
            ArrowUp | ArrowDown if self.panel == Panel::Tactics => {
                self.change_level(key == ArrowUp)
            }
            Tab => self.show(Panel::Scores),
            KeyH | F1 => self.show(Panel::Help),
            KeyV => {
                self.panel = Panel::None;
                self.hidden = !self.hidden;
            }
            PageUp | PageDown => self.turn_page(key == PageUp),
            _ => return false,
        }
        true
    }

    fn jump(&mut self, back: bool) {
        let now = self.timeline.highlight().map_or_else(
            || self.frame().map_or(0, |f| u64::from(f.tick)),
            |cue| cue.tick,
        );
        if self.recording.is_some() {
            if let Some(cue) = self.highlights.adjacent(now, back) {
                self.highlight(cue);
            }
            return;
        }
        let mut cues = self.timeline.cues().iter();
        let found = if back {
            cues.rev().find(|cue| cue.tick < now)
        } else {
            cues.find(|cue| cue.tick > now)
        };
        if let Some(&cue) = found {
            self.replay(Some(cue));
        }
    }

    pub fn wheel(&mut self, lines: f32) {
        if !lines.is_finite() || lines == 0. {
            return;
        }
        if self.browsing() {
            let rows = lines.abs().round().clamp(1., 7.) as isize;
            self.browser.scroll(if lines > 0. { -rows } else { rows });
        } else if self.panel == Panel::Scores {
            self.turn_page(lines > 0.);
        } else if self.panel == Panel::Tactics {
            self.change_level(lines > 0.);
        } else {
            self.director.zoom(lines);
        }
    }

    pub fn click(&mut self, x: i32, y: i32) -> bool {
        self.release();
        if !self.hidden && self.controls(x, y) {
            return true;
        }
        self.director.pick(&self.timeline, x, y);
        self.drag = Some(Drag::World(x, y));
        true
    }

    pub fn drag(&mut self, x: i32, y: i32) {
        if self.browsing() && self.drag.is_none() {
            self.browser.motion(x, y);
            return;
        }
        match self.drag {
            Some(Drag::Timeline) => self.scrub(x),
            Some(Drag::World(px, py)) => {
                self.director.pan(px - x, py - y);
                self.drag = Some(Drag::World(x, y));
            }
            None => (),
        }
    }

    pub fn release(&mut self) {
        self.browser.cancel();
        self.drag = None;
    }
}
