use super::{arrow, ArenaTouch, Button, Canvas, Contact, Input, KeyCode, TouchMode, TouchPad};
use super::{BORDER, DEAD_ZONE, FILL, INK, PRESSED};

#[cfg(test)]
mod tests;

const MOVE: Button = Button::new(89, 401, 72);
const AIM: Button = Button::new(711, 398, 74);
const PAUSE: Button = Button::new(748, 48, 28);
const SWITCH: Button = Button::new(588, 330, 26);
const USE: Button = Button::new(588, 396, 26);
const DASH: Button = Button::new(588, 462, 26);
const ZOOM_IN: Button = Button::new(209, 364, 26);
const ZOOM_OUT: Button = Button::new(209, 438, 26);
const TOUCH_MARGIN: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Move,
    Aim,
    Switch,
    Use,
    Dash,
    ZoomIn,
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
            ZoomIn => ZOOM_IN,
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

    fn apply(self, touch: &mut ArenaTouch, point: (f32, f32)) {
        match self {
            Move => {
                if let Some((x, y)) = self.direction(point) {
                    let axis = |axis: f32, other: f32| {
                        if axis.abs() < (std::f32::consts::SQRT_2 - 1.) * other.abs() {
                            0
                        } else {
                            axis.signum() as i8
                        }
                    };
                    touch.mx = axis(x, y);
                    touch.my = axis(y, x);
                }
            }
            Aim => {
                if let Some(direction) = self.direction(point) {
                    touch.aim = Some(direction);
                    touch.fire = true;
                }
            }
            Switch => touch.cycle = true,
            Use => touch.interact = true,
            Dash => touch.dash = true,
            ZoomIn | ZoomOut => {}
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Finger {
    control: Control,
    point: (f32, f32),
    pending: Option<(f32, f32)>,
}

impl Finger {
    fn new(control: Control, point: (f32, f32)) -> Self {
        Self {
            control,
            point,
            pending: Some(point),
        }
    }

    pub(super) fn drag(&mut self, point: (f32, f32)) {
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
        if let Some(point) = self.pending {
            self.control.apply(touch, point);
        }
    }

    fn read(&self, touch: &mut ArenaTouch) {
        self.complete(touch);
        if matches!(self.control, Move | Aim | Use) {
            self.control.apply(touch, self.point);
        }
    }
}

impl Input {
    pub(crate) fn arena_touch(&self) -> Option<ArenaTouch> {
        if self.touch.mode != TouchMode::Arena || !self.touch.visible {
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
        for control in [Move, Aim, Switch, Use, Dash, ZoomIn, ZoomOut] {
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
        for control in [Switch, Use, Dash, ZoomIn, ZoomOut] {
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
                Switch => {
                    for sign in [-1, 1] {
                        let row = y - sign * 6;
                        canvas.draw_rectangle(x - 11, row - 1, 22, 3, color);
                        arrow(canvas, x + sign * 11, row, sign * 5, 0, color);
                    }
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
        button.draw(canvas, finger.is_some());
        let (dx, dy) = direction.unwrap_or_default();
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
            canvas.draw_circle(
                x,
                y,
                20.,
                if direction.is_some() { PRESSED } else { BORDER },
            );
        } else {
            let color = if direction.is_some() { PRESSED } else { INK };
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
