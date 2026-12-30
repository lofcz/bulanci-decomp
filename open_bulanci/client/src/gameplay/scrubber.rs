use crate::font::BitmapFontProvider;
use crate::gfx::{Canvas, Color};
use crate::input::Input;
use bulanci_core::engine::TICK_RATE;
use winit::keyboard::KeyCode;

const START_X: i32 = 196;
const END_X: i32 = 686;
const TRACK_WIDTH: i32 = END_X - START_X;
const TRACK_Y: i32 = 20;
const GRAB_RADIUS: i32 = 16;
const SKIP: u64 = 5 * TICK_RATE;
const GOLD: Color = Color::new(255, 204, 71, 255);

#[derive(Default)]
pub(super) struct Scrubber {
    dragging: bool,
    destination: Option<u64>,
}

fn stamp(tick: u64) -> String {
    let seconds = tick / TICK_RATE;
    let minutes = seconds / 60;
    if minutes < 60 {
        format!("{minutes}:{:02}", seconds % 60)
    } else {
        format!("{}:{:02}:{:02}", minutes / 60, minutes % 60, seconds % 60)
    }
}

fn on_track((x, y): (f32, f32)) -> bool {
    x >= (START_X - GRAB_RADIUS) as f32
        && x <= (END_X + GRAB_RADIUS) as f32
        && (y - TRACK_Y as f32).abs() <= GRAB_RADIUS as f32
}

impl Scrubber {
    pub(super) fn active(&self) -> bool {
        self.dragging || self.destination.is_some()
    }

    pub(super) fn arrive(&mut self) {
        self.destination = None;
    }

    pub(super) fn request(
        &mut self,
        input: &Input,
        first: u64,
        now: u64,
        end: u64,
        paused: &mut bool,
    ) -> Option<u64> {
        let mut target = self.destination.unwrap_or(now);
        if input.left_pressed {
            self.dragging = on_track(input.pressed_at.unwrap_or(input.mouse));
        }
        if self.dragging {
            if input.pointer_cancelled || (!input.left_down && !input.left_released) {
                target = now;
            } else {
                let fraction =
                    ((input.mouse.0 as f64 - START_X as f64) / TRACK_WIDTH as f64).clamp(0., 1.);
                target = first + ((end - first) as f64 * fraction).round() as u64;
            }
            self.dragging = input.left_down && !input.pointer_cancelled;
        }
        if input.just_pressed(KeyCode::Space) {
            if now == end {
                target = first;
                *paused = false;
            } else {
                *paused = !*paused;
            }
        }
        if input.just_pressed(KeyCode::ArrowRight) {
            target = target.saturating_add(SKIP).min(end);
        }
        if input.just_pressed(KeyCode::ArrowLeft) {
            target = target.saturating_sub(SKIP).max(first);
        }
        if input.just_pressed(KeyCode::Home) {
            target = first;
        }
        if input.just_pressed(KeyCode::End) {
            target = end;
        }
        if *paused && input.just_pressed(KeyCode::Comma) {
            target = target.saturating_sub(1).max(first);
        }
        self.destination = (target != now).then_some(target);
        self.destination
    }

    pub(super) fn draw(
        &self,
        canvas: &mut Canvas,
        fonts: &BitmapFontProvider,
        first: u64,
        status: (u64, u64, bool, u64),
    ) {
        let (now, end, paused, speed) = status;
        let shown = self.destination.unwrap_or(now);
        let label = if self.destination.is_some() {
            "Přesun"
        } else if now == end {
            "Konec"
        } else if paused {
            "Pauza"
        } else {
            "Záznam"
        };
        let text = format!("{label}   {} / {}   {speed}×", stamp(shown), stamp(end));
        canvas.draw_rectangle(10, 9, END_X + 2, 23, Color::new(0, 0, 0, 160));
        fonts.draw_text(canvas, &text, 18., 27., 16, Color::WHITE, 0);
        let marker = |tick: u64| {
            START_X + (((tick - first) * TRACK_WIDTH as u64) / (end - first).max(1)) as i32
        };
        let head = marker(now);
        canvas.draw_rectangle(
            START_X,
            TRACK_Y - 2,
            TRACK_WIDTH,
            4,
            Color::new(255, 255, 255, 85),
        );
        canvas.draw_rectangle(START_X, TRACK_Y - 2, head - START_X, 4, GOLD);
        if self.destination.is_some() {
            canvas.draw_circle(head, TRACK_Y, 4., GOLD);
        }
        canvas.draw_circle(
            marker(shown),
            TRACK_Y,
            if self.dragging { 8. } else { 6. },
            Color::WHITE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Rect;
    use crate::input::TouchMode;
    use winit::event::TouchPhase::*;

    #[test]
    fn tap_and_flick_use_the_press_location_and_the_final_release_position() {
        let mut bar = Scrubber::default();
        let mut input = Input::default();
        let mut paused = true;
        let mut request = |input: &Input| bar.request(input, 40, 100, 640, &mut paused);
        input.mouse = (500., 100.);
        input.button(true);
        input.mouse = ((START_X + END_X) as f32 / 2., TRACK_Y as f32);
        input.button(false);
        assert_eq!(request(&input), None);
        input.reset();
        input.button(true);
        input.button(false);
        assert_eq!(request(&input), Some(340));
        input.reset();
        input.button(true);
        input.mouse = (800., 100.);
        input.button(false);
        assert_eq!(request(&input), Some(640));
        input.reset();
        input.key(KeyCode::ArrowLeft, true);
        assert_eq!(request(&input), Some(340));
        assert!(paused && bar.active());
    }

    #[test]
    fn a_finger_can_drag_back_from_the_end_and_cancel_during_a_seek() {
        let mut bar = Scrubber::default();
        let mut input = Input::default();
        let mut paused = false;
        let view = Rect::viewport(1600, 1200);
        input.set_touch_mode(TouchMode::Replay {
            paused,
            finished: false,
        });
        input.touch(1, Started, (2. * END_X as f32, 2. * TRACK_Y as f32), view);
        assert_eq!(bar.request(&input, 0, 0, 600, &mut paused), Some(600));
        bar.arrive();
        assert!(bar.active());
        input.reset();
        input.set_touch_mode(TouchMode::Replay {
            paused,
            finished: true,
        });
        input.touch(
            1,
            Moved,
            ((START_X + END_X) as f32, 2. * TRACK_Y as f32),
            view,
        );
        assert_eq!(bar.request(&input, 0, 600, 600, &mut paused), Some(300));
        input.reset();
        input.touch(1, Cancelled, (0., 0.), view);
        assert_eq!(bar.request(&input, 0, 325, 600, &mut paused), None);
        assert!(!bar.active() && !paused);
    }
}
