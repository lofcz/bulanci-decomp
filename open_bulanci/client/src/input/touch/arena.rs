use super::{arrow, ArenaTouch, Button, Canvas, Contact, Input, KeyCode, TouchMode, TouchPad};
use super::{BORDER, DEAD_ZONE, FILL, INK, PRESSED};
use crate::gfx::{Color, Rect, Texture};
use crate::input::TouchMark;
use bulanci_core::arena::Command;
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

const STICK_RADIUS: i32 = 74;
const INNER_RADIUS: f32 = STICK_RADIUS as f32 * 0.55;
const HYSTERESIS: f32 = 3.;
const PRECISE: Color = Color::new(101, 223, 195, 220);
const MOVE: Button = Button::new(89, 401, STICK_RADIUS);
const AIM: Button = Button::new(711, 398, STICK_RADIUS);
const PAUSE: Button = Button::new(748, 48, 28);
const SWITCH: Button = Button::new(588, 330, 26);
const USE: Button = Button::new(588, 396, 26);
const DASH: Button = Button::new(588, 462, 26);
const JUMP: Button = Button::new(676, 278, 26);
const MARK: Button = Button::new(124, 278, 26);
const ZOOM_IN: Button = Button::new(209, 338, 25);
const SCOPE: Button = Button::new(209, 401, 25);
const ZOOM_OUT: Button = Button::new(209, 464, 25);
const TOUCH_MARGIN: i32 = 6;

fn stick_rim() -> &'static Texture {
    static RIM: OnceLock<Texture> = OnceLock::new();
    RIM.get_or_init(|| {
        let size = (STICK_RADIUS * 2) as u32;
        let radius = STICK_RADIUS as f32;
        let mut pixels = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let distance = (x as f32 + 0.5 - radius).hypot(y as f32 + 0.5 - radius);
                let coverage = (1.5 - (radius - 1.5 - distance).abs()).clamp(0., 1.);
                pixels.extend_from_slice(&[255, 255, 255, (255. * coverage) as u8]);
            }
        }
        Texture::from_rgba(size, size, pixels).unwrap()
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Move,
    Aim,
    Switch,
    Use,
    Dash,
    Jump,
    Mark,
    ZoomIn,
    Scope,
    ZoomOut,
}

use Control::*;

impl Control {
    fn button(self) -> Button {
        match self {
            Move => MOVE,
            Aim => AIM,
            Switch => SWITCH,
            Use => USE,
            Dash => DASH,
            Jump => JUMP,
            Mark => MARK,
            ZoomIn => ZOOM_IN,
            Scope => SCOPE,
            ZoomOut => ZOOM_OUT,
        }
    }

    fn contains(self, point: (f32, f32)) -> bool {
        let button = self.button();
        let (x, y) = button.distance(point);
        x * x + y * y <= ((button.radius + TOUCH_MARGIN) as f32).powi(2)
    }

    fn direction(self, point: (f32, f32)) -> Option<(f32, f32)> {
        let (x, y) = self.button().distance(point);
        let length = x.hypot(y);
        (length > DEAD_ZONE && length.is_finite()).then(|| (x / length, y / length))
    }

    fn distance(self, point: (f32, f32)) -> f32 {
        let (x, y) = self.button().distance(point);
        x.hypot(y)
    }

    fn apply(self, touch: &mut ArenaTouch, point: (f32, f32), outer: bool) {
        match self {
            Move => {
                if let Some((x, y)) = self.direction(point) {
                    let axis = |axis: f32| {
                        if axis.abs() < 0.02 {
                            0
                        } else {
                            (axis * i16::MAX as f32).round() as i16
                        }
                    };
                    (touch.mx, touch.my) = Command::direction(axis(x), axis(y));
                    touch.walk = !outer;
                }
            }
            Aim => {
                if let Some(direction) = self.direction(point) {
                    touch.aim = Some(direction);
                    touch.pull = ((self.distance(point) - DEAD_ZONE)
                        / (STICK_RADIUS as f32 - DEAD_ZONE))
                        .clamp(0., 1.);
                    touch.fire = outer;
                }
            }
            Switch => touch.cycle = true,
            Use => touch.interact = true,
            Dash => touch.dash = true,
            Jump => touch.jump = true,
            Mark => {
                touch.mark = Some(if Mark.contains(point) {
                    TouchMark::Here
                } else {
                    TouchMark::Location(point.0, point.1)
                })
            }
            Scope => touch.scope = true,
            ZoomIn | ZoomOut => {}
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Finger {
    control: Control,
    point: (f32, f32),
    pending: Option<(f32, f32)>,
    outer: bool,
}

impl Finger {
    fn new(control: Control, point: (f32, f32)) -> Self {
        Self {
            control,
            point,
            pending: Some(point),
            outer: control.distance(point) > INNER_RADIUS,
        }
    }

    pub(super) fn drag(&mut self, point: (f32, f32)) {
        if matches!(self.control, Move | Aim) {
            let threshold = if self.outer { -HYSTERESIS } else { HYSTERESIS };
            self.outer = self.control.distance(point) > INNER_RADIUS + threshold;
        }
        if matches!(self.control, Move | Aim)
            && self.control.direction(point).is_some()
            && (self.pending.is_some() || self.control.direction(self.point).is_none())
        {
            self.pending = Some(point);
        }
        self.point = point;
    }

    pub(super) fn zoom(&self) -> f32 {
        if !self.control.contains(self.point) {
            return 0.;
        }
        match self.control {
            ZoomIn => 1.,
            ZoomOut => -1.,
            _ => 0.,
        }
    }

    pub(super) fn sampled(&mut self) {
        self.pending = None;
    }

    pub(super) fn complete(&self, touch: &mut ArenaTouch) {
        if self.control == Mark {
            if (0.0..800.).contains(&self.point.0) && (0.0..600.).contains(&self.point.1) {
                self.control.apply(touch, self.point, self.outer);
            }
            return;
        }
        if self.control == Aim {
            self.control
                .apply(touch, self.point, self.outer && self.pending.is_some());
            touch.released = touch.aim.is_some();
            return;
        }
        if let Some(point) = self.pending {
            self.control.apply(touch, point, self.outer);
        }
    }

    fn read(&self, touch: &mut ArenaTouch) {
        if self.control == Mark {
            return;
        }
        if matches!(self.control, Move | Aim | Use) {
            self.control.apply(touch, self.point, self.outer);
        } else {
            self.complete(touch);
        }
    }
}

impl Input {
    pub(crate) fn arena_touch(&self) -> Option<ArenaTouch> {
        if !self.touch.mode.is_arena() || !self.touch.visible {
            return None;
        }
        let mut sample = self.touch.taps;
        for contact in self.touch.contacts.values() {
            if let Contact::Arena(finger) = contact {
                finger.read(&mut sample);
            }
        }
        Some(sample)
    }
}

impl TouchPad {
    fn actions(&self) -> impl Iterator<Item = Control> {
        let radio = matches!(self.mode, TouchMode::Arena { team: true });
        [Switch, Use, Dash, Jump, ZoomIn, Scope, ZoomOut]
            .into_iter()
            .chain(radio.then_some(Mark))
    }

    fn finger(&self, control: Control) -> Option<&Finger> {
        self.contacts.values().find_map(|contact| match contact {
            Contact::Arena(finger) if finger.control == control => Some(finger),
            _ => None,
        })
    }

    pub(super) fn start_arena(&mut self, id: u64, point: (f32, f32)) -> bool {
        if PAUSE.hit(point) {
            self.shortcuts.push((Some(id), KeyCode::Escape));
            return true;
        }
        for control in [Move, Aim].into_iter().chain(self.actions()) {
            if control.contains(point) {
                if self.finger(control).is_none() {
                    self.contacts
                        .insert(id, Contact::Arena(Finger::new(control, point)));
                }
                return true;
            }
        }
        false
    }

    pub(super) fn draw_arena(&self, canvas: &mut Canvas) {
        PAUSE.draw(canvas, self.shortcut(KeyCode::Escape));
        for offset in [-8, 3] {
            canvas.draw_rectangle(PAUSE.x + offset, PAUSE.y - 10, 5, 20, INK);
        }
        self.draw_stick(canvas, Move);
        self.draw_stick(canvas, Aim);
        for control in self.actions() {
            let button = control.button();
            let down = self.finger(control).is_some();
            button.draw(canvas, down);
            let color = if down { PRESSED } else { INK };
            let (x, y) = (button.x, button.y);
            match control {
                ZoomIn | ZoomOut => {
                    canvas.draw_rectangle(x - 11, y - 2, 22, 4, color);
                    if control == ZoomIn {
                        canvas.draw_rectangle(x - 2, y - 11, 4, 22, color);
                    }
                }
                Scope => {
                    canvas.draw_circle(x, y, 13., color);
                    canvas.draw_circle(x, y, 10., FILL);
                    canvas.draw_circle(x, y, 2., color);
                    for offset in [-17, 7] {
                        canvas.draw_rectangle(x + offset, y - 1, 10, 2, color);
                        canvas.draw_rectangle(x - 1, y + offset, 2, 10, color);
                    }
                }
                Switch => {
                    for sign in [-1, 1] {
                        let row = y - sign * 6;
                        canvas.draw_rectangle(x - 11, row - 1, 22, 3, color);
                        arrow(canvas, x + sign * 11, row, sign * 5, 0, color);
                    }
                }
                Mark => {
                    canvas.draw_circle(x, y - 4, 10., color);
                    canvas.draw_circle(x, y - 4, 6., FILL);
                    arrow(canvas, x, y + 13, 0, 9, color);
                    if let Some(finger) = self
                        .finger(Mark)
                        .filter(|finger| !Mark.contains(finger.point))
                    {
                        let (u, v) = finger.point;
                        if (0.0..800.).contains(&u) && (0.0..600.).contains(&v) {
                            let (tx, ty) = (u as i32, v as i32);
                            canvas.draw_circle(tx, ty, 5., PRESSED);
                            for sign in [-1, 1] {
                                canvas.draw_rectangle(tx + sign * 11 - 1, ty - 5, 2, 10, PRESSED);
                                canvas.draw_rectangle(tx - 5, ty + sign * 11 - 1, 10, 2, PRESSED);
                            }
                        }
                    }
                }
                Jump => {
                    arrow(canvas, x, y - 14, 0, -10, color);
                    canvas.draw_rectangle(x - 2, y - 10, 4, 17, color);
                    canvas.draw_rectangle(x - 10, y + 11, 20, 3, color);
                }
                Dash => {
                    for offset in [2, 12] {
                        arrow(canvas, x + offset, y, 9, 0, color);
                    }
                    canvas.draw_rectangle(x - 15, y - 2, 10, 4, color);
                }
                Use => {
                    for (dx, length) in [(-8, 13), (-3, 16), (2, 14), (7, 10)] {
                        canvas.draw_rectangle(x + dx, y - length, 4, length + 4, color);
                    }
                    canvas.draw_rectangle(x - 8, y - 2, 19, 11, color);
                    canvas.draw_rectangle(x - 6, y + 9, 15, 5, color);
                    canvas.line((x - 15) as f32, (y - 2) as f32, 9., 9., 5., color);
                }
                Move | Aim => unreachable!(),
            }
        }
    }

    fn draw_stick(&self, canvas: &mut Canvas, control: Control) {
        let button = control.button();
        let finger = self.finger(control);
        let direction = finger.and_then(|finger| control.direction(finger.point));
        let radius = button.radius as f32;
        canvas.draw_circle(button.x, button.y, radius - 1., Color { a: 92, ..FILL });
        canvas.sprite(
            stick_rim(),
            None,
            Rect::new(
                button.x as f32 - radius,
                button.y as f32 - radius,
                radius * 2.,
                radius * 2.,
            ),
            if finger.is_some_and(|f| f.outer) {
                PRESSED
            } else {
                BORDER
            },
        );
        let (dx, dy) = direction.unwrap_or_default();
        let active = if direction.is_none() {
            BORDER
        } else if finger.is_some_and(|f| f.outer) {
            PRESSED
        } else {
            PRECISE
        };
        canvas.sprite(
            stick_rim(),
            None,
            Rect::new(
                button.x as f32 - INNER_RADIUS,
                button.y as f32 - INNER_RADIUS,
                INNER_RADIUS * 2.,
                INNER_RADIUS * 2.,
            ),
            if direction.is_some() && finger.is_some_and(|f| !f.outer) {
                PRECISE
            } else {
                BORDER
            },
        );
        let travel = finger.map_or(0., |f| {
            let (x, y) = button.distance(f.point);
            x.hypot(y).min((button.radius - 24) as f32)
        });
        let x = button.x + (travel * dx).round() as i32;
        let y = button.y + (travel * dy).round() as i32;
        if control == Move {
            for (sx, sy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                arrow(
                    canvas,
                    button.x + 54 * sx,
                    button.y + 54 * sy,
                    10 * sx,
                    10 * sy,
                    INK,
                );
            }
            canvas.draw_circle(x, y, 20., active);
        } else {
            let color = if direction.is_some() { active } else { INK };
            canvas.draw_circle(x, y, 17., color);
            canvas.draw_circle(x, y, 14., FILL);
            canvas.draw_circle(x, y, 4., color);
            for offset in [-23, 12] {
                canvas.draw_rectangle(x + offset, y - 2, 11, 4, color);
                canvas.draw_rectangle(x - 2, y + offset, 4, 11, color);
            }
        }
    }
}
