#[cfg(target_os = "android")]
pub(crate) mod android;
mod commands;
pub(crate) use commands::{ButtonChange, CommandButtons};
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) mod keyboard;
mod touch;
pub(crate) use touch::TouchMode;

use crate::gfx::Rect;
use std::collections::BTreeSet;
use std::time::Duration;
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
    pub(crate) right_pressed_at: Option<(f32, f32)>,
    pub(crate) pointer_moved: bool,
    pub(crate) pointer_cancelled: bool,
    pub(crate) focus_lost: bool,
    pub(crate) command_time: Duration,
    pub(crate) changes: Vec<ButtonChange>,
    pub left_down: bool,
    pub right_down: bool,
    pub left_pressed: bool,
    pub left_released: bool,
    pub wheel: f32,
    pub text: String,
    pub pressed: Vec<KeyCode>,
    pub(crate) edit_keys: Vec<KeyCode>,
    pub inside: bool,
    held: BTreeSet<KeyCode>,
    alt_enter_held: bool,
    display_shortcuts: Vec<usize>,
    unfocused: bool,
    pub(crate) occluded: bool,
    pointer: Option<(f32, f32)>,
    touch: touch::TouchPad,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TouchMark {
    Here,
    Location(f32, f32),
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct ArenaTouch {
    pub mx: i8,
    pub my: i8,
    pub walk: bool,
    pub aim: Option<(f32, f32)>,
    pub pull: f32,
    pub released: bool,
    pub fire: bool,
    pub cycle: bool,
    pub dash: bool,
    pub jump: bool,
    pub interact: bool,
    pub scope: bool,
    pub mark: Option<TouchMark>,
}

impl Input {
    pub fn down(&self, key: KeyCode) -> bool {
        self.held.contains(&key)
    }
    pub fn just_pressed(&self, key: KeyCode) -> bool {
        self.pressed.contains(&key) || self.touch.shortcut(key)
    }

    pub(crate) fn focused(&self) -> bool {
        !self.unfocused && !self.occluded
    }

    fn keyboard_event(
        &mut self,
        key: Option<KeyCode>,
        pressed: bool,
        synthetic: bool,
        repeat: bool,
        text: Option<&str>,
    ) {
        if !pressed {
            if let Some(key) = key {
                self.key(key, false);
            }
            return;
        }
        if synthetic || !self.focused() || (repeat && key.is_some_and(|key| !self.down(key))) {
            return;
        }
        if let Some(key) = key {
            if repeat {
                self.edit_key(key);
            } else {
                self.key(key, true);
            }
        }
        if let Some(text) = text.filter(|_| !self.text_shortcut()) {
            self.text.extend(text.chars().filter(|c| !c.is_control()));
        }
    }

    pub fn handle(&mut self, event: &WindowEvent, viewport: Rect) {
        match event {
            WindowEvent::Focused(focused) => {
                self.unfocused = !focused;
                if !focused {
                    self.cancel_controls();
                }
            }
            WindowEvent::Occluded(hidden) => {
                self.occluded = *hidden;
                if *hidden {
                    self.cancel_all();
                }
            }
            _ if self.occluded => {}
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => self.keyboard_event(
                keyboard_code(event.physical_key, &event.logical_key),
                event.state.is_pressed(),
                *is_synthetic,
                event.repeat,
                event.text.as_deref(),
            ),
            WindowEvent::Ime(Ime::Commit(text)) if self.focused() => {
                self.text.extend(text.chars().filter(|c| !c.is_control()));
            }
            WindowEvent::CursorMoved { position, .. } if !self.touch.owns_pointer() => {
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
            WindowEvent::CursorLeft { .. } if !self.touch.owns_pointer() => self.inside = false,
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if !self.touch.owns_pointer() => {
                self.touch.physical_input();
                self.button(*state == ElementState::Pressed);
            }
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state,
                ..
            } if !self.touch.owns_pointer() => {
                self.right_button(*state == ElementState::Pressed);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.,
                };
            }
            _ => {}
        }
    }

    pub(crate) fn cancel_all(&mut self) {
        #[cfg(any(test, target_arch = "wasm32"))]
        keyboard::clear();
        self.cancel_controls();
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn take_browser_blur(&mut self) -> bool {
        let blurred = keyboard::take_blur();
        if blurred {
            self.cancel_controls();
        }
        blurred
    }

    fn cancel_controls(&mut self) {
        self.reset();
        self.focus_lost = true;
        self.touch.cancel();
        self.release_keys();
        self.cancel_pointer();
    }

    pub(crate) fn release_keys(&mut self) {
        self.held.clear();
        self.alt_enter_held = false;
    }

    pub fn remap(&mut self, viewport: Rect) {
        self.remap_touch(viewport);
        if let Some((x, y)) = self.pointer {
            self.mouse = viewport.logical(x, y);
        }
    }

    fn cancel_pointer(&mut self) {
        self.pointer = None;
        self.mouse = (-1., -1.);
        self.inside = false;
        self.cancel_button();
    }

    fn cancel_button(&mut self) {
        self.pressed_at = None;
        self.right_pressed_at = None;
        self.pointer_cancelled = true;
        self.left_down = false;
        self.right_down = false;
        self.left_pressed = false;
        self.left_released = false;
    }

    pub fn button(&mut self, down: bool) {
        if down && (self.left_down || self.left_released) {
            self.cancel_button();
        }
        if down {
            self.pressed_at = Some(self.mouse);
            self.left_pressed = true;
        }
        self.left_released |= !down && self.left_down;
        self.left_down = down;
    }

    fn right_button(&mut self, down: bool) {
        self.touch.physical_input();
        if down {
            self.right_pressed_at = Some(self.mouse);
        }
        self.right_down = down;
    }

    pub(crate) fn either_button_press(&self) -> Option<(f32, f32)> {
        self.left_pressed
            .then_some(self.pressed_at.unwrap_or(self.mouse))
            .or(self.right_pressed_at)
    }

    fn text_shortcut(&self) -> bool {
        use KeyCode::*;
        self.down(SuperLeft)
            || self.down(SuperRight)
            || (self.down(ControlLeft) || self.down(ControlRight))
                && !self.down(AltLeft)
                && !self.down(AltRight)
    }

    fn edit_key(&mut self, key: KeyCode) {
        use KeyCode::*;
        if self.text_shortcut() {
            if key == KeyA {
                self.edit_keys.push(key);
            }
            return;
        }
        if matches!(
            key,
            Backspace | Delete | ArrowLeft | ArrowRight | Home | End | Insert
        ) {
            self.edit_keys.push(key);
        }
    }

    pub(crate) fn press_key(&mut self, key: KeyCode) {
        self.pressed.push(key);
        self.edit_key(key);
    }

    pub fn key(&mut self, key: KeyCode, down: bool) {
        use KeyCode::*;
        if key == Enter && self.alt_enter_held {
            self.alt_enter_held = down;
            return;
        }
        if down {
            self.touch.physical_input();
            if !self.held.insert(key) {
                return;
            }
            let alt_enter = key == Enter && (self.down(AltLeft) || self.down(AltRight));
            if alt_enter || key == F11 {
                self.display_shortcuts.push(self.pressed.len());
            }
            self.press_key(key);
            if alt_enter {
                self.held.remove(&key);
                self.alt_enter_held = true;
                return;
            }
        } else if !self.held.remove(&key) {
            return;
        }
        self.record_button(commands::Source::Key(key), down, false);
    }

    pub(crate) fn take_display_shortcut(&mut self) -> bool {
        if self.display_shortcuts.is_empty() {
            return false;
        }
        for index in self.display_shortcuts.drain(..).rev() {
            self.pressed.remove(index);
        }
        true
    }

    pub fn reset(&mut self) {
        self.touch.reset();
        self.pointer_moved = false;
        self.pointer_cancelled = false;
        self.focus_lost = false;
        self.changes.clear();
        self.pressed_at = None;
        self.right_pressed_at = None;
        self.left_pressed = false;
        self.left_released = false;
        self.pressed.clear();
        self.display_shortcuts.clear();
        self.edit_keys.clear();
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
    fn select_all_applies_at_press_even_if_released_before_text_edit() {
        use KeyCode::*;
        for key in [ControlLeft, ControlRight, SuperLeft, SuperRight] {
            let mut input = Input::default();
            let mut line = crate::menus::LineEdit::default();
            let mut text = String::from("starý název");
            line.focus(text.len(), 0, false);
            input.key(key, true);
            input.keyboard_event(Some(KeyA), true, false, false, Some("a"));
            input.key(KeyA, false);
            input.key(key, false);
            input.keyboard_event(Some(KeyZ), true, false, false, Some("Ž"));
            line.edit(&mut text, &input, 32, |_| true, |_| true);
            assert_eq!(text, "Ž");
            input.reset();
            input.key(ControlLeft, true);
            input.key(AltRight, true);
            input.keyboard_event(Some(KeyA), true, false, false, Some("ą"));
            line.edit(&mut text, &input, 64, |_| true, |_| true);
            assert_eq!(text, "Žą");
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
    fn suspension_discards_held_controls_without_waiting_for_a_blur_event() {
        use winit::event::TouchPhase::*;

        let viewport = Rect::viewport(800, 600);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: true });
        input.touch(1, Started, (105., 340.), viewport);
        input.touch(2, Started, (703., 393.), viewport);
        input.key(KeyCode::Numpad0, true);
        input.reset();
        input.touch(3, Started, (748., 48.), viewport);
        input.cancel_all();
        input.touch(1, Moved, (155., 392.), viewport);
        input.touch(2, Ended, (703., 393.), viewport);
        assert!(input.focus_lost);
        assert!(!input.down(KeyCode::Numpad0) && !input.just_pressed(KeyCode::Escape));
        assert!(!(0..6).any(|i| input.touch_button(i)));
        assert!(input.changes.is_empty());
        input.reset();
        input.touch(1, Started, (155., 392.), viewport);
        assert!(!input.focus_lost && input.touch_button(1));
    }

    #[test]
    fn visibility_and_focus_must_both_return_before_accepting_keys() {
        let viewport = Rect::viewport(800, 600);
        for hide_first in [false, true] {
            let mut input = Input::default();
            input.key(KeyCode::Space, true);
            input.button(true);
            keyboard::ob_text_edit("Enter", "");
            input.handle(&WindowEvent::Occluded(true), viewport);
            assert!(!input.focused() && input.focus_lost);
            assert!(!input.down(KeyCode::Space) && !input.left_down && !input.left_released);
            assert!(keyboard::next_edit().is_none());
            input.handle(&WindowEvent::Focused(false), viewport);
            let shown = WindowEvent::Occluded(false);
            let focused = WindowEvent::Focused(true);
            let (first, last) = if hide_first {
                (shown, focused)
            } else {
                (focused, shown)
            };
            input.handle(&first, viewport);
            assert!(!input.focused());
            input.keyboard_event(Some(KeyCode::KeyX), true, false, false, Some("x"));
            input.handle(&WindowEvent::Ime(Ime::Commit("x".into())), viewport);
            assert!(!input.down(KeyCode::KeyX) && input.text.is_empty());
            input.handle(&last, viewport);
            assert!(input.focused());
            input.keyboard_event(Some(KeyCode::KeyX), true, false, false, Some("x"));
            assert!(input.down(KeyCode::KeyX));
            assert_eq!(input.text, "x");
        }
    }

    #[test]
    fn held_edit_keys_repeat_in_player_names_without_new_control_presses() {
        use crate::menus::{Menus, Settings};
        use KeyCode::*;

        let mut menu = Menus::new(Settings::default(), Vec::new());
        assert!(menu.open("setup/create/2/2/lan"));
        let mut input = Input::default();
        input.mouse = (290., 200.);
        for down in [true, false] {
            input.button(down);
            menu.update(&input);
            input.reset();
        }
        assert_eq!(menu.text_edit().unwrap().text, "Bulík");
        input.keyboard_event(Some(ArrowLeft), true, false, false, None);
        menu.update(&input);
        input.reset();
        for _ in 0..2 {
            input.keyboard_event(Some(ArrowLeft), true, false, true, None);
        }
        assert!(input.down(ArrowLeft));
        assert!(!input.just_pressed(ArrowLeft));
        assert!(input.scene_keys(false).is_empty());
        input.key(ArrowLeft, false);
        input.keyboard_event(Some(Delete), true, false, false, None);
        input.keyboard_event(Some(Delete), true, false, true, None);
        assert_eq!(input.pressed, [Delete]);
        menu.update(&input);
        assert_eq!(menu.text_edit().unwrap().text, "Buk");
        input.reset();
        input.key(Delete, false);
        input.keyboard_event(Some(Backspace), true, false, false, None);
        menu.update(&input);
        input.reset();
        input.keyboard_event(Some(Backspace), true, false, true, None);
        menu.update(&input);
        assert_eq!(menu.text_edit().unwrap().text, "k");
        input.cancel_all();
        input.keyboard_event(Some(Backspace), true, false, true, None);
        assert!(input.edit_keys.is_empty());
    }

    #[test]
    fn repeats_cannot_restart_a_released_or_suspended_control() {
        let mut input = Input::default();
        let key = Some(KeyCode::KeyC);
        input.keyboard_event(key, true, false, false, Some("c"));
        input.keyboard_event(key, true, false, true, Some("c"));
        assert_eq!(input.pressed, [KeyCode::KeyC]);
        assert_eq!(input.text, "cc");
        input.reset();
        input.keyboard_event(key, false, true, false, None);
        assert!(!input.down(KeyCode::KeyC));
        input.keyboard_event(key, true, true, false, Some("c"));
        input.keyboard_event(key, true, false, true, Some("c"));
        assert!(input.text.is_empty() && input.pressed.is_empty());
        input.keyboard_event(key, true, false, false, Some("c"));
        assert!(input.just_pressed(KeyCode::KeyC));
        input.cancel_all();
        input.keyboard_event(key, true, false, true, Some("c"));
        assert!(!input.down(KeyCode::KeyC) && input.text.is_empty());
    }

    #[test]
    fn right_button_stays_held_until_release_or_pointer_cancellation() {
        use winit::event::DeviceId;
        let viewport = Rect::viewport(800, 600);
        let mut input = Input::default();
        let right = |state| WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: MouseButton::Right,
        };
        input.mouse = (340., 225.);
        input.handle(&right(ElementState::Pressed), viewport);
        assert!(input.right_down && input.right_pressed_at == Some(input.mouse));
        input.reset();
        assert!(input.right_down && input.right_pressed_at.is_none());
        input.handle(&right(ElementState::Released), viewport);
        assert!(!input.right_down);
        input.handle(&right(ElementState::Pressed), viewport);
        input.handle(&right(ElementState::Released), viewport);
        assert!(!input.right_down && input.right_pressed_at == Some(input.mouse));
        input.handle(&right(ElementState::Pressed), viewport);
        input.handle(&WindowEvent::Focused(false), viewport);
        assert!(!input.right_down && input.right_pressed_at.is_none());
    }

    #[test]
    fn a_new_mouse_press_does_not_inherit_a_lost_release() {
        let mut input = Input::default();
        input.mouse = (290., 317.);
        input.button(true);
        input.reset();
        input.mouse = (490., 317.);
        input.button(true);
        assert!(input.left_pressed && input.left_down && input.pointer_cancelled);
        assert_eq!(input.pressed_at, Some((490., 317.)));
        input.button(false);
        input.mouse = (115., 85.);
        input.button(true);
        assert!(!input.left_released && input.left_down);
        assert_eq!(input.pressed_at, Some((115., 85.)));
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
