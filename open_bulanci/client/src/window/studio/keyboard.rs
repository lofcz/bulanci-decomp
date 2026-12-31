use super::Bridge;
use egui::{Event, Key, Modifiers};
use winit::event::KeyEvent;
use winit::keyboard::{Key as Logical, KeyCode, ModifiersState, NamedKey, PhysicalKey};

impl Bridge {
    pub(super) fn modify(&mut self, modifiers: Modifiers) {
        if self.modifiers != modifiers {
            self.modifiers = modifiers;
            self.events.push(Event::ModifiersChanged(modifiers));
        }
    }

    pub(super) fn modifiers(&mut self, state: ModifiersState) {
        let mac = cfg!(target_os = "macos");
        self.modify(Modifiers {
            alt: state.alt_key(),
            ctrl: state.control_key(),
            shift: state.shift_key(),
            mac_cmd: mac && state.super_key(),
            command: if mac {
                state.super_key()
            } else {
                state.control_key()
            },
        });
    }

    fn modifier(&mut self, key: &Logical, physical: PhysicalKey, pressed: bool) -> bool {
        use PhysicalKey::Code;
        let mut modifiers = self.modifiers;
        match (key, physical) {
            (Logical::Named(NamedKey::Control), _)
            | (_, Code(KeyCode::ControlLeft | KeyCode::ControlRight)) => modifiers.ctrl = pressed,
            (Logical::Named(NamedKey::Alt), _)
            | (_, Code(KeyCode::AltLeft | KeyCode::AltRight)) => modifiers.alt = pressed,
            (Logical::Named(NamedKey::Shift), _)
            | (_, Code(KeyCode::ShiftLeft | KeyCode::ShiftRight)) => modifiers.shift = pressed,
            (Logical::Named(NamedKey::Super | NamedKey::Meta), _)
            | (_, Code(KeyCode::SuperLeft | KeyCode::SuperRight))
                if cfg!(target_os = "macos") =>
            {
                modifiers.mac_cmd = pressed
            }
            _ => return false,
        }
        modifiers.command = if cfg!(target_os = "macos") {
            modifiers.mac_cmd
        } else {
            modifiers.ctrl
        };
        self.modify(modifiers);
        true
    }

    pub(super) fn key(&mut self, event: &KeyEvent, synthetic: bool) {
        let pressed = event.state.is_pressed();
        if self.modifier(&event.logical_key, event.physical_key, pressed) || (synthetic && pressed)
        {
            return;
        }
        self.keystroke(
            &event.logical_key,
            event.physical_key,
            event.text.as_deref(),
            pressed,
            event.repeat,
        );
    }

    pub(super) fn keystroke(
        &mut self,
        logical: &Logical,
        physical: PhysicalKey,
        text: Option<&str>,
        pressed: bool,
        repeat: bool,
    ) {
        let modifiers = self.modifiers;
        let physical_key = match physical {
            PhysicalKey::Code(code) => Key::from_name(&format!("{code:?}")),
            _ => None,
        };
        if let Some(key) = logical_key(logical).or(physical_key) {
            self.events.push(Event::Key {
                key,
                physical_key,
                pressed,
                repeat,
                modifiers,
            });
            if pressed && !modifiers.alt {
                match key {
                    Key::Copy => self.events.push(Event::Copy),
                    Key::Cut => self.events.push(Event::Cut),
                    Key::Paste => self.events.push(Event::Paste(String::new())),
                    Key::C | Key::Insert if modifiers.command => self.events.push(Event::Copy),
                    Key::X if modifiers.command => self.events.push(Event::Cut),
                    Key::V if modifiers.command => self.events.push(Event::Paste(String::new())),
                    Key::Insert if modifiers.shift => self.events.push(Event::Paste(String::new())),
                    _ => {}
                }
            }
        }
        let alt_graph = modifiers.ctrl && modifiers.alt && !modifiers.mac_cmd;
        if pressed && (alt_graph || !(modifiers.command || modifiers.ctrl)) {
            if let Some(text) = text.filter(|s| !s.is_empty() && !s.chars().any(char::is_control)) {
                self.events.push(Event::Text(text.to_owned()));
            }
        }
    }
}

fn logical_key(key: &Logical) -> Option<Key> {
    match key {
        Logical::Named(name) => Key::from_name(&format!("{name:?}")),
        Logical::Character(text) => match text.as_bytes() {
            [code @ 1..=26] => Key::from_name(&char::from(b'A' + *code - 1).to_string()),
            _ => Key::from_name(text),
        },
        _ => None,
    }
}
