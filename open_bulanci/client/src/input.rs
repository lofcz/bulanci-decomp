#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) mod keyboard;
mod touch;
pub(crate) use touch::TouchMode;

use crate::gfx::Rect;
use std::collections::BTreeSet;
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};

fn keyboard_code(physical: PhysicalKey, logical: &Key) -> Option<KeyCode> {
    match (physical, logical) {
        (_, Key::Named(NamedKey::NumLock)) => Some(KeyCode::NumLock),
        (_, Key::Named(NamedKey::Pause)) => Some(KeyCode::Pause),
        (PhysicalKey::Code(code), _) => Some(code),
        _ => None,
    }
}

pub(crate) fn bonus_key(key: KeyCode) -> Option<u8> {
    match key {
        KeyCode::F5 => Some(0),
        KeyCode::F6 => Some(1),
        KeyCode::F7 => Some(2),
        KeyCode::F8 => Some(3),
        _ => None,
    }
}

#[derive(Default, Debug)]
pub struct Input {
    pub mouse: (f32, f32),
    pub(crate) pressed_at: Option<(f32, f32)>,
    pub(crate) pointer_moved: bool,
    pub(crate) pointer_cancelled: bool,
    pub left_down: bool,
    pub left_pressed: bool,
    pub left_released: bool,
    pub wheel: f32,
    pub text: String,
    pub pressed: Vec<KeyCode>,
    pub inside: bool,
    held: BTreeSet<KeyCode>,
    pointer: Option<(f32, f32)>,
    touch: touch::TouchPad,
}

impl Input {
    pub fn down(&self, key: KeyCode) -> bool {
        self.held.contains(&key)
    }
    pub fn just_pressed(&self, key: KeyCode) -> bool {
        self.pressed.contains(&key) || self.touch.shortcut(key)
    }

    pub fn handle(&mut self, event: &WindowEvent, viewport: Rect) {
        match event {
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                if let Some(key) = keyboard_code(event.physical_key, &event.logical_key) {
                    self.key(key, event.state.is_pressed());
                }
                if event.state.is_pressed() {
                    if let Some(text) = &event.text {
                        self.text.extend(text.chars().filter(|c| !c.is_control()));
                    }
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                self.text.extend(text.chars().filter(|c| !c.is_control()));
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer_moved = true;
                self.pointer = Some((position.x as f32, position.y as f32));
                self.inside = true;
                self.remap(viewport);
            }
            WindowEvent::Touch(touch) => self.touch(
                touch.id,
                touch.phase,
                (touch.location.x as f32, touch.location.y as f32),
                viewport,
            ),
            WindowEvent::Resized(_) => self.remap(viewport),
            WindowEvent::CursorLeft { .. } => self.inside = false,
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                self.touch.physical_input();
                self.button(*state == ElementState::Pressed);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.,
                };
            }
            WindowEvent::Focused(false) => {
                self.reset();
                self.touch.cancel();
                self.held.clear();
                self.cancel_pointer();
            }
            _ => {}
        }
    }

    pub fn remap(&mut self, viewport: Rect) {
        if let Some((x, y)) = self.pointer {
            self.mouse = viewport.logical(x, y);
        }
    }

    fn cancel_pointer(&mut self) {
        self.pointer = None;
        self.pressed_at = None;
        self.mouse = (-1., -1.);
        self.inside = false;
        self.pointer_cancelled = true;
        self.left_down = false;
        self.left_pressed = false;
        self.left_released = false;
    }

    pub fn button(&mut self, down: bool) {
        if down && !self.left_down {
            self.pressed_at = Some(self.mouse);
            self.left_pressed = true;
        }
        self.left_released |= !down && self.left_down;
        self.left_down = down;
    }

    pub fn key(&mut self, key: KeyCode, down: bool) {
        if down {
            self.touch.physical_input();
            if self.held.insert(key) {
                self.pressed.push(key);
            }
        } else {
            self.held.remove(&key);
        }
    }

    pub fn reset(&mut self) {
        self.touch.reset();
        self.pointer_moved = false;
        self.pointer_cancelled = false;
        self.pressed_at = None;
        self.left_pressed = false;
        self.left_released = false;
        self.pressed.clear();
        self.text.clear();
        self.wheel = 0.;
    }

    pub fn scene_keys(&self, held: bool) -> Vec<String> {
        fn key_name(key: &KeyCode) -> String {
            use KeyCode::*;
            match key {
                NumpadEnter => String::from("enter"),
                _ => {
                    let name = format!("{key:?}");
                    name.strip_prefix("Arrow")
                        .or_else(|| name.strip_prefix("Key"))
                        .or_else(|| name.strip_prefix("Digit"))
                        .unwrap_or(&name)
                        .to_ascii_lowercase()
                }
            }
        }
        if held {
            self.held.iter().map(key_name).collect()
        } else {
            self.pressed.iter().map(key_name).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn num_lock_and_pause_do_not_steal_split_keyboard_controls() {
        for (physical, logical, expected) in [
            (KeyCode::Pause, NamedKey::NumLock, KeyCode::NumLock),
            (KeyCode::ControlLeft, NamedKey::Pause, KeyCode::Pause),
            (
                KeyCode::ControlLeft,
                NamedKey::Control,
                KeyCode::ControlLeft,
            ),
            (KeyCode::Numpad8, NamedKey::ArrowUp, KeyCode::Numpad8),
            (KeyCode::Numpad0, NamedKey::Insert, KeyCode::Numpad0),
        ] {
            assert_eq!(
                keyboard_code(PhysicalKey::Code(physical), &Key::Named(logical)),
                Some(expected)
            );
        }
    }

    #[test]
    fn composed_text_is_inserted_on_commit_only() {
        let mut input = Input::default();
        for change in [
            Ime::Enabled,
            Ime::Preedit("Ž".into(), Some((0, 0))),
            Ime::Preedit(String::new(), None),
        ] {
            input.handle(&WindowEvent::Ime(change), Rect::default());
            assert!(input.text.is_empty());
        }
        let commit = Ime::Commit("Žluťoučký\n".into());
        input.handle(&WindowEvent::Ime(commit), Rect::default());
        assert_eq!(input.text, "Žluťoučký");
        assert!(input.pressed.is_empty());
        input.reset();
        assert!(input.text.is_empty());
    }

    #[test]
    fn edges_outlive_fast_taps_and_focus_loss_clears_held_keys() {
        let mut input = Input::default();
        input.key(KeyCode::Space, true);
        input.key(KeyCode::Space, true);
        input.key(KeyCode::Space, false);
        input.button(true);
        input.button(false);
        assert!(input.left_pressed && input.left_released && !input.left_down);
        assert_eq!(input.scene_keys(false), ["space"]);
        input.reset();
        assert!(!input.just_pressed(KeyCode::Space));
        input.key(KeyCode::ArrowLeft, true);
        input.pointer = Some((220., 170.));
        input.button(true);
        input.handle(&WindowEvent::Focused(false), Rect::default());
        assert!(!input.down(KeyCode::ArrowLeft));
        assert!(input.pointer_cancelled);
        assert!(!input.left_down && !input.left_pressed && !input.left_released);
        input.remap(Rect::viewport(1600, 1200));
        assert_eq!(input.mouse, (-1., -1.));
        input.reset();
        assert!(!input.pointer_cancelled);
    }
}
