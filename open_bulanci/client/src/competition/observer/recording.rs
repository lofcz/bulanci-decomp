use super::{KeyCode, Observer, Timeline};
use bulanci_core::arena::HZ;

#[derive(Clone, Copy)]
pub(super) struct Recording {
    pub total: u32,
    pub quarters: u8,
    pub paused: bool,
    pub seek: Option<u32>,
}

impl Observer {
    pub fn set_recording(&mut self, total: u32) {
        self.recording
            .get_or_insert(Recording {
                total,
                quarters: 4,
                paused: false,
                seek: None,
            })
            .total = total;
    }

    pub fn reset_timeline(&mut self) {
        self.timeline = Timeline::default();
        self.director.resume();
        if let Some(tape) = self.recording.as_mut() {
            tape.seek = None;
        }
    }

    pub fn take_seek(&mut self) -> Option<u32> {
        self.recording.as_mut()?.seek.take()
    }

    pub fn playback_speed(&self) -> u8 {
        if self.reviewing() || self.at_end() {
            return 0;
        }
        self.recording
            .map_or(4, |r| if r.paused { 0 } else { r.quarters })
    }

    pub(super) fn at_end(&self) -> bool {
        self.recording.is_some_and(|r| {
            !self.reviewing()
                && r.seek
                    .or_else(|| self.frame().map(|f| f.tick))
                    .is_some_and(|t| t >= r.total)
        })
    }

    pub(super) fn request_seek(&mut self, tick: u32) {
        if let Some(tape) = self.recording.as_mut() {
            tape.seek = Some(tick.min(tape.total));
            self.timeline.live();
            self.director.resume();
        }
    }

    pub(super) fn recording_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        let Some(tape) = self.recording else {
            return false;
        };
        let now = tape
            .seek
            .or_else(|| self.frame().map(|f| f.tick))
            .unwrap_or_default();
        let review = self.reviewing();
        let control = self.recording.as_mut().unwrap();
        let target = match key {
            Home => 0,
            End => tape.total,
            ArrowLeft => now.saturating_sub(3 * HZ),
            ArrowRight => now.saturating_add(3 * HZ),
            _ if review => return false,
            Space if now >= tape.total => {
                control.paused = false;
                0
            }
            Space => {
                control.paused = !control.paused;
                return true;
            }
            Comma | Period => {
                control.paused = true;
                if key == Comma {
                    now.saturating_sub(1)
                } else {
                    now.saturating_add(1)
                }
            }
            BracketLeft | BracketRight => {
                control.quarters = if key == BracketLeft {
                    (control.quarters / 2).max(1)
                } else {
                    (control.quarters * 2).min(16)
                };
                return true;
            }
            _ => return false,
        };
        self.request_seek(target);
        true
    }
}
