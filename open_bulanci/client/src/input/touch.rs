use super::Input;
use crate::gfx::{Canvas, Color, Rect};
use std::collections::BTreeMap;
use winit::event::TouchPhase;
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TouchMode {
    #[default]
    Pointer,
    Play,
    Replay {
        paused: bool,
        finished: bool,
    },
}

#[derive(Clone, Copy)]
struct Button {
    x: i32,
    y: i32,
    radius: i32,
}

impl Button {
    const fn new(x: i32, y: i32, radius: i32) -> Self {
        Self { x, y, radius }
    }

    fn distance(self, position: (f32, f32)) -> (f32, f32) {
        (position.0 - self.x as f32, position.1 - self.y as f32)
    }

    fn hit(self, position: (f32, f32)) -> bool {
        let (x, y) = self.distance(position);
        x * x + y * y <= ((self.radius + 9) as f32).powi(2)
    }

    fn draw(self, canvas: &mut Canvas, down: bool) {
        let rim = if down { PRESSED } else { BORDER };
        canvas.draw_circle(self.x, self.y, self.radius as f32, rim);
        canvas.draw_circle(self.x, self.y, (self.radius - 2) as f32, FILL);
    }
}

const STICK: Button = Button::new(105, 392, 74);
const TRIGGER: Button = Button::new(703, 393, 53);
const CYCLE: Button = Button::new(592, 436, 34);
const MENU: Button = Button::new(748, 48, 30);
const BACK: Button = Button::new(306, 437, 32);
const PLAY: Button = Button::new(400, 437, 35);
const FORWARD: Button = Button::new(494, 437, 32);
const FILL: Color = Color::new(10, 12, 16, 158);
const BORDER: Color = Color::new(232, 234, 239, 104);
const INK: Color = Color::new(255, 255, 255, 206);
const PRESSED: Color = Color::new(255, 204, 71, 233);

#[derive(Clone, Copy, Debug)]
enum Contact {
    Move((f32, f32)),
    Fire,
    Cycle,
}

#[derive(Debug, Default)]
pub(super) struct TouchPad {
    mode: TouchMode,
    visible: bool,
    primary: Option<u64>,
    contacts: BTreeMap<u64, Contact>,
    held: [bool; 6],
    taps: [bool; 6],
}

impl TouchPad {
    fn refresh(&mut self) {
        let mut held = [false; 6];
        for contact in self.contacts.values() {
            match *contact {
                Contact::Move(point) => {
                    let (dx, dy) = STICK.distance(point);
                    let threshold =
                        13_f32.max(dx.abs().max(dy.abs()) * (std::f32::consts::SQRT_2 - 1.));
                    held[0] |= dx < -threshold;
                    held[1] |= dx > threshold;
                    held[2] |= dy < -threshold;
                    held[3] |= dy > threshold;
                }
                Contact::Fire => held[4] = true,
                Contact::Cycle => held[5] = true,
            }
        }
        for (i, &down) in held.iter().enumerate() {
            self.taps[i] |= down && !self.held[i];
        }
        self.held = held;
    }

    pub(super) fn cancel(&mut self) {
        self.primary = None;
        self.contacts.clear();
        self.held.fill(false);
        self.taps.fill(false);
    }

    pub(super) fn reset(&mut self) {
        self.taps.fill(false);
    }

    pub(super) fn physical_input(&mut self) {
        if self.contacts.is_empty() && self.primary.is_none() {
            self.visible = false;
        }
    }

    fn start(&mut self, id: u64, point: (f32, f32)) -> Option<KeyCode> {
        if MENU.hit(point) {
            return Some(KeyCode::Escape);
        }
        if let TouchMode::Replay { .. } = self.mode {
            if BACK.hit(point) {
                return Some(KeyCode::ArrowLeft);
            }
            if FORWARD.hit(point) {
                return Some(KeyCode::ArrowRight);
            }
            if PLAY.hit(point) {
                return Some(KeyCode::Space);
            }
        } else if STICK.hit(point) {
            self.contacts.insert(id, Contact::Move(point));
        } else if TRIGGER.hit(point) {
            self.contacts.insert(id, Contact::Fire);
        } else if CYCLE.hit(point) {
            self.contacts.insert(id, Contact::Cycle);
        }
        None
    }
}

impl Input {
    pub(crate) fn set_touch_mode(&mut self, mode: TouchMode) {
        if self.touch.mode == mode {
            return;
        }
        if self.touch.primary.is_some() {
            self.button(false);
        }
        self.touch.cancel();
        self.touch.mode = mode;
    }

    pub(crate) fn touch_button(&self, index: usize) -> bool {
        self.touch.held[index]
    }

    pub(crate) fn touch_pressed(&self, index: usize) -> bool {
        self.touch.taps[index]
    }

    pub(super) fn touch(
        &mut self,
        id: u64,
        phase: TouchPhase,
        location: (f32, f32),
        viewport: Rect,
    ) {
        use TouchPhase::*;
        if phase == Started {
            self.touch.visible = true;
        }
        if self.touch.mode == TouchMode::Pointer {
            if phase == Started && self.touch.primary.is_none() {
                self.touch.primary = Some(id);
            }
            if self.touch.primary != Some(id) {
                return;
            }
            self.pointer_moved |= phase == Moved;
            self.pointer = Some(location);
            self.remap(viewport);
            self.inside = phase != Cancelled;
            if phase == Started {
                self.button(true);
            }
            if matches!(phase, Ended | Cancelled) {
                self.touch.primary = None;
                if phase == Cancelled {
                    self.left_pressed = false;
                    self.mouse = (-1., -1.);
                }
                self.button(false);
            }
            return;
        }
        let point = viewport.logical(location.0, location.1);
        match phase {
            Started => {
                if let Some(key) = self.touch.start(id, point) {
                    self.pressed.push(key);
                }
            }
            Moved => {
                if let Some(Contact::Move(pos)) = self.touch.contacts.get_mut(&id) {
                    *pos = point;
                }
            }
            Ended | Cancelled => {
                self.touch.contacts.remove(&id);
            }
        }
        self.touch.refresh();
        if phase == Cancelled {
            self.touch.reset();
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn tapped_field(&self) -> bool {
        self.left_released
            && self.inside
            && self.touch.visible
            && self.touch.mode == TouchMode::Pointer
    }

    pub(crate) fn draw_touch(&self, canvas: &mut Canvas) {
        if !self.touch.visible || self.touch.mode == TouchMode::Pointer {
            return;
        }
        let pause = |d: &mut Canvas, button: Button| {
            d.draw_rectangle(button.x - 8, button.y - 10, 5, 20, INK);
            d.draw_rectangle(button.x + 3, button.y - 10, 5, 20, INK);
        };
        MENU.draw(canvas, false);
        pause(canvas, MENU);
        let arrow = |d: &mut Canvas, x: i32, y: i32, dx: i32, dy: i32, color| {
            for sign in [-1, 1] {
                d.line(
                    x as f32,
                    y as f32,
                    (-dx + dy * sign) as f32,
                    (-dy - dx * sign) as f32,
                    4.,
                    color,
                );
            }
        };
        if let TouchMode::Replay { paused, finished } = self.touch.mode {
            for button in [BACK, PLAY, FORWARD] {
                button.draw(canvas, false);
            }
            for dx in [-6, 6] {
                arrow(canvas, BACK.x + dx - 4, BACK.y, -9, 0, INK);
                arrow(canvas, FORWARD.x + dx + 4, FORWARD.y, 9, 0, INK);
            }
            if paused || finished {
                arrow(canvas, PLAY.x + 7, PLAY.y, 13, 0, INK);
            } else {
                pause(canvas, PLAY);
            }
            return;
        }
        let held = self.touch.held;
        STICK.draw(canvas, held[..4].contains(&true));
        for (i, (dx, dy)) in [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().enumerate() {
            arrow(
                canvas,
                STICK.x + 54 * dx,
                STICK.y + 54 * dy,
                12 * dx,
                12 * dy,
                if held[i] { PRESSED } else { INK },
            );
        }
        let x = i32::from(held[1]) - i32::from(held[0]);
        let y = i32::from(held[3]) - i32::from(held[2]);
        canvas.draw_circle(
            STICK.x + 23 * x,
            STICK.y + 23 * y,
            21.,
            if x != 0 || y != 0 { PRESSED } else { BORDER },
        );
        TRIGGER.draw(canvas, held[4]);
        let tint = if held[4] { PRESSED } else { INK };
        canvas.draw_circle(TRIGGER.x, TRIGGER.y, 19., tint);
        canvas.draw_circle(TRIGGER.x, TRIGGER.y, 16., FILL);
        canvas.draw_circle(TRIGGER.x, TRIGGER.y, 4., tint);
        for off in [-26, 13] {
            canvas.draw_rectangle(TRIGGER.x + off, TRIGGER.y - 1, 13, 3, tint);
            canvas.draw_rectangle(TRIGGER.x - 1, TRIGGER.y + off, 3, 13, tint);
        }
        CYCLE.draw(canvas, held[5]);
        for sign in [-1, 1] {
            let y = CYCLE.y - sign * 7;
            canvas.draw_rectangle(CYCLE.x - 13, y - 1, 26, 3, INK);
            arrow(canvas, CYCLE.x + 14 * sign, y, sign * 6, 0, INK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TouchPhase::*;

    #[test]
    fn drag_and_quick_shot_use_independent_fingers() {
        let viewport = Rect::viewport(1600, 1200);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play);
        input.touch(5, Started, (210., 784.), viewport);
        input.touch(5, Moved, (300., 710.), viewport);
        input.touch(8, Started, (1406., 786.), viewport);
        input.touch(8, Ended, (1406., 786.), viewport);
        assert!(input.touch_button(1) && input.touch_button(2));
        assert!(input.touch_pressed(4));
        assert!(!input.touch_button(4));
        input.reset();
        assert!(!input.touch_pressed(4));
        assert!(input.touch_button(1));
        input.touch(5, Cancelled, (300., 710.), viewport);
        assert!(!input.touch_button(1));
    }

    #[test]
    fn only_the_first_contact_can_press_a_menu_item() {
        let viewport = Rect::viewport(1300, 600);
        let mut input = Input::default();
        input.touch(7, Started, (450., 317.), viewport);
        input.touch(10, Started, (580., 340.), viewport);
        input.touch(10, Ended, (580., 340.), viewport);
        assert!(input.left_down && input.left_pressed);
        assert_eq!(input.mouse, (200., 317.));
        input.set_touch_mode(TouchMode::Play);
        assert!(!input.left_down);
        input.touch(7, Moved, (850., 436.), viewport);
        assert!(!input.touch_button(5));
        input.touch(3, Started, (998., 48.), viewport);
        assert!(input.just_pressed(KeyCode::Escape));
    }

    #[test]
    fn replay_touches_seek_and_use_play_at_the_end() {
        let viewport = Rect::viewport(800, 600);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Replay {
            paused: true,
            finished: false,
        });
        input.touch(55, Started, (306., 437.), viewport);
        assert!(input.just_pressed(KeyCode::ArrowLeft));
        input.touch(55, Ended, (306., 437.), viewport);
        input.reset();
        input.set_touch_mode(TouchMode::Replay {
            paused: false,
            finished: true,
        });
        input.touch(54, Started, (400., 437.), viewport);
        assert!(input.just_pressed(KeyCode::Space));
        assert!(!input.touch_button(4));
    }
}
