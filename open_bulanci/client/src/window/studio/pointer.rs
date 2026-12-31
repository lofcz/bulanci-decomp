use super::Bridge;
use egui::{
    pos2, vec2, Event, MouseWheelUnit, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase,
};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};
use winit::event::{MouseButton, MouseScrollDelta, Touch, TouchPhase as Phase, WindowEvent};

fn phase(phase: Phase) -> TouchPhase {
    match phase {
        Phase::Started => TouchPhase::Start,
        Phase::Moved => TouchPhase::Move,
        Phase::Ended => TouchPhase::End,
        Phase::Cancelled => TouchPhase::Cancel,
    }
}

impl Bridge {
    pub(super) fn pointer_event(&mut self, event: &WindowEvent, scale: f32) {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(scale.into());
                self.point(pos2(p.x, p.y));
            }
            WindowEvent::CursorLeft { .. } if self.buttons.is_empty() => self.leave(),
            WindowEvent::MouseInput { state, button, .. } => {
                let button = match button {
                    MouseButton::Left => PointerButton::Primary,
                    MouseButton::Right => PointerButton::Secondary,
                    MouseButton::Middle => PointerButton::Middle,
                    MouseButton::Back => PointerButton::Extra1,
                    MouseButton::Forward => PointerButton::Extra2,
                    MouseButton::Other(_) => return,
                };
                self.button(button, state.is_pressed());
            }
            WindowEvent::MouseWheel {
                delta,
                phase: state,
                ..
            } => {
                let (unit, delta) = match *delta {
                    MouseScrollDelta::LineDelta(x, y) => {
                        let now = Instant::now();
                        let smooth = x.fract() != 0.
                            || y.fract() != 0.
                            || self.scrolling.is_some_and(|t| {
                                now.duration_since(t) < Duration::from_millis(250)
                            });
                        if smooth {
                            self.scrolling = Some(now);
                            (MouseWheelUnit::Point, vec2(x, y) * 40.)
                        } else {
                            (MouseWheelUnit::Line, vec2(x, y))
                        }
                    }
                    MouseScrollDelta::PixelDelta(delta) => {
                        let p = delta.to_logical::<f32>(scale.into());
                        (MouseWheelUnit::Point, vec2(p.x, p.y))
                    }
                };
                self.events.push(Event::MouseWheel {
                    unit,
                    delta,
                    modifiers: self.modifiers,
                    phase: phase(*state),
                });
            }
            WindowEvent::PanGesture {
                delta,
                phase: state,
                ..
            } => {
                let p = delta.to_logical::<f32>(scale.into());
                self.events.push(Event::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta: vec2(p.x, p.y),
                    modifiers: self.modifiers,
                    phase: phase(*state),
                });
            }
            WindowEvent::PinchGesture { delta, .. } => {
                let factor = 1. + *delta as f32;
                if factor.is_finite() && factor > 0. {
                    self.events.push(Event::Zoom(factor));
                }
            }
            WindowEvent::RotationGesture { delta, .. } => {
                self.events.push(Event::Rotate(-delta.to_radians()))
            }
            WindowEvent::Touch(touch) => self.finger(touch, scale),
            _ => {}
        }
    }

    fn finger(&mut self, touch: &Touch, scale: f32) {
        let p = touch.location.to_logical::<f32>(scale.into());
        let pos = pos2(p.x, p.y);
        let mut hash = DefaultHasher::new();
        touch.device_id.hash(&mut hash);
        let device_id = TouchDeviceId(hash.finish());
        let id = TouchId(touch.id);
        self.events.push(Event::Touch {
            device_id,
            id,
            pos,
            phase: phase(touch.phase),
            force: touch.force.map(|v| v.normalized() as f32),
        });
        if touch.phase == Phase::Started && self.touch.is_none() {
            self.touch = Some((device_id, id));
        }
        if self.touch != Some((device_id, id)) {
            return;
        }
        if self.pointer != Some(pos) {
            self.point(pos);
        }
        match touch.phase {
            Phase::Started => self.button(PointerButton::Primary, true),
            Phase::Moved => {}
            Phase::Ended | Phase::Cancelled => {
                self.button(PointerButton::Primary, false);
                self.touch = None;
                self.leave();
            }
        }
    }

    fn point(&mut self, pos: Pos2) {
        self.pointer = Some(pos);
        self.events.push(Event::PointerMoved(pos));
    }

    fn leave(&mut self) {
        if self.pointer.take().is_some() {
            self.events.push(Event::PointerGone);
        }
    }

    fn button(&mut self, button: PointerButton, pressed: bool) {
        let Some(pos) = self.pointer else { return };
        if self.buttons.contains(&button) == pressed {
            return;
        }
        if pressed {
            self.buttons.push(button);
        } else {
            self.buttons.retain(|b| *b != button);
        }
        self.events.push(Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: self.modifiers,
        });
    }

    pub(super) fn cancel_pointer(&mut self) {
        for button in std::mem::take(&mut self.buttons) {
            if let Some(pos) = self.pointer {
                self.events.push(Event::PointerButton {
                    pos,
                    button,
                    pressed: false,
                    modifiers: self.modifiers,
                });
            }
        }
        self.touch = None;
        self.scrolling = None;
        self.leave();
    }

    pub(super) fn take_events(&mut self) -> Vec<Event> {
        let mut button = None;
        let mut moved = false;
        let mut released = false;
        let mut copied = false;
        let boundary = self.events.iter().position(|event| {
            match event {
                Event::Copy | Event::Cut => copied = true,
                Event::Paste(_) if copied => return true,
                Event::PointerMoved(pos) => {
                    if button.is_some_and(|at| at != *pos) {
                        return true;
                    }
                    moved = button.is_none();
                }
                Event::PointerGone => return button.is_some(),
                Event::PointerButton { pos, pressed, .. } => {
                    if released || (!pressed && moved) {
                        return true;
                    }
                    button = Some(*pos);
                    released = !pressed;
                    moved = false;
                }
                _ => {}
            }
            false
        });
        let mut events = if let Some(end) = boundary {
            self.events.drain(..end).collect()
        } else {
            std::mem::take(&mut self.events)
        };
        events.retain_mut(|event| {
            if let Event::Paste(text) = event {
                let Some(content) = self.paste() else {
                    return false;
                };
                *text = content;
            }
            true
        });
        events
    }
}
