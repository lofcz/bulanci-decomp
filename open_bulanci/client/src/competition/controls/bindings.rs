#[cfg(test)]
mod tests;

use crate::input::Input;
use crate::settings::SettingsStore;
use serde::{Deserialize, Serialize};
use winit::keyboard::KeyCode::{self, *};

const STORE_KEY: &str = "ArenaBindings";
const KEYS: &[(KeyCode, &str)] = &[
    (KeyA, "A"),
    (KeyC, "C"),
    (KeyD, "D"),
    (KeyE, "E"),
    (KeyF, "F"),
    (KeyG, "G"),
    (KeyJ, "J"),
    (KeyK, "K"),
    (KeyL, "L"),
    (KeyM, "M"),
    (KeyO, "O"),
    (KeyP, "P"),
    (KeyQ, "Q"),
    (KeyR, "R"),
    (KeyS, "S"),
    (KeyT, "T"),
    (KeyU, "U"),
    (KeyV, "V"),
    (KeyW, "W"),
    (KeyX, "X"),
    (KeyZ, "Z"),
    (Space, "Space"),
    (ShiftLeft, "Shift"),
    (ControlLeft, "Ctrl"),
    (BracketLeft, "["),
    (BracketRight, "]"),
    (Comma, ","),
    (Period, "."),
    (Slash, "/"),
    (Backslash, "\\"),
    (Semicolon, ";"),
    (Quote, "'"),
    (Minus, "-"),
    (Equal, "="),
];

fn canonical(key: KeyCode) -> KeyCode {
    match key {
        ShiftRight => ShiftLeft,
        ControlRight => ControlLeft,
        other => other,
    }
}

fn label(key: KeyCode) -> Option<&'static str> {
    KEYS.iter()
        .find_map(|&(code, name)| (code == key).then_some(name))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    Forward,
    Left,
    Back,
    Right,
    Walk,
    Jump,
    Dash,
    Fire,
    Cycle,
    Alternate,
    Interact,
    Drop,
    Mark,
    Danger,
}

impl Action {
    pub const ROWS: [(Self, &'static str, KeyCode); 14] = [
        (Self::Forward, "Move up", KeyW),
        (Self::Left, "Move left", KeyA),
        (Self::Back, "Move down", KeyS),
        (Self::Right, "Move right", KeyD),
        (Self::Walk, "Quiet walk", ShiftLeft),
        (Self::Jump, "Jump", KeyV),
        (Self::Dash, "Dash", Space),
        (Self::Fire, "Fire", ControlLeft),
        (Self::Cycle, "Next weapon", KeyQ),
        (Self::Alternate, "Next weapon, alternate", KeyC),
        (Self::Interact, "Plant or defuse", KeyE),
        (Self::Drop, "Drop bomb", KeyG),
        (Self::Mark, "Team marker", KeyF),
        (Self::Danger, "Danger", KeyX),
    ];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub(crate) enum Wheel {
    #[default]
    Zoom,
    JumpDown,
    JumpUp,
    JumpBoth,
}

impl Wheel {
    pub fn name(self) -> &'static str {
        match self {
            Self::Zoom => "Zoom",
            Self::JumpDown => "Jump down",
            Self::JumpUp => "Jump up",
            Self::JumpBoth => "Jump both",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Zoom => Self::JumpDown,
            Self::JumpDown => Self::JumpUp,
            Self::JumpUp => Self::JumpBoth,
            Self::JumpBoth => Self::Zoom,
        }
    }

    pub fn jump(self, input: &Input) -> bool {
        if input.down(AltLeft) || input.down(AltRight) {
            return false;
        }
        match self {
            Self::Zoom => false,
            Self::JumpDown => input.wheel < 0.,
            Self::JumpUp => input.wheel > 0.,
            Self::JumpBoth => true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Bindings {
    keys: [KeyCode; Action::ROWS.len()],
    pub wheel: Wheel,
    pub toggle_walk: bool,
    pub hold_scope: bool,
}

impl Default for Bindings {
    fn default() -> Self {
        Self {
            keys: Action::ROWS.map(|(_, _, key)| key),
            wheel: Wheel::Zoom,
            toggle_walk: false,
            hold_scope: false,
        }
    }
}

impl Bindings {
    pub fn load(store: &dyn SettingsStore) -> Self {
        store
            .get_bytes(STORE_KEY)
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|value| {
                value
                    .keys
                    .iter()
                    .enumerate()
                    .all(|(i, &key)| label(key).is_some() && !value.keys[..i].contains(&key))
            })
            .unwrap_or_default()
    }

    pub fn save(&self, store: &dyn SettingsStore) {
        if let Ok(bytes) = serde_json::to_vec(self) {
            store.set_bytes(STORE_KEY, &bytes);
        }
    }

    pub fn name(&self, action: Action) -> &'static str {
        label(self.keys[action as usize]).expect("validated arena binding")
    }

    pub fn assign(&mut self, action: Action, key: KeyCode) -> bool {
        let key = canonical(key);
        if label(key).is_none() {
            return false;
        }
        let target = action as usize;
        if let Some(i) = self.keys.iter().position(|&k| k == key) {
            self.keys.swap(target, i);
        } else {
            self.keys[target] = key;
        }
        true
    }

    pub fn pressed(&self, action: Action, input: &Input) -> bool {
        let key = self.keys[action as usize];
        input.pressed.iter().any(|&code| canonical(code) == key)
    }

    pub fn held(&self, action: Action, input: &Input) -> bool {
        let key = self.keys[action as usize];
        input.down(key)
            || self.pressed(action, input)
            || match key {
                ShiftLeft => input.down(ShiftRight),
                ControlLeft => input.down(ControlRight),
                _ => false,
            }
    }
}
