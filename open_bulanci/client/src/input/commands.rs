use super::Input;
use std::time::Duration;
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Key(KeyCode),
    Touch(usize),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ButtonChange {
    pub at: Duration,
    source: Source,
    pressed: bool,
    cancelled: bool,
}

impl Input {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub(crate) fn modifier_at_press(&self, index: usize, modifiers: &[KeyCode]) -> bool {
        let key = self.pressed[index];
        let previous = self.pressed[..index].iter().filter(|&&k| k == key).count();
        let after = self
            .changes
            .iter()
            .enumerate()
            .filter(|(_, event)| event.pressed && event.source == Source::Key(key))
            .nth(previous)
            .map_or(&[][..], |(at, _)| &self.changes[at + 1..]);
        modifiers.iter().any(|&modifier| {
            after
                .iter()
                .find(|event| event.source == Source::Key(modifier))
                .map_or_else(|| self.down(modifier), |event| !event.pressed)
        })
    }

    pub(super) fn record_button(&mut self, source: Source, pressed: bool, cancelled: bool) {
        self.changes.push(ButtonChange {
            at: self.command_time,
            source,
            pressed,
            cancelled,
        });
    }
}

#[derive(Clone, Copy, Default)]
struct Button {
    key: bool,
    touch: bool,
    presses: u8,
    cancellable: bool,
    submitted: bool,
}

impl Button {
    fn held(&self) -> bool {
        self.key || self.touch
    }

    fn change(&mut self, event: ButtonChange) {
        let held = self.held();
        let touch = matches!(event.source, Source::Touch(_));
        if touch {
            self.touch = event.pressed;
            if !self.touch {
                if event.cancelled && self.cancellable {
                    self.presses -= 1;
                }
                self.cancellable = false;
            }
        } else {
            self.key = event.pressed;
            if self.key {
                self.cancellable = false;
            }
        }
        if !held && self.held() {
            const MAX_PENDING_PRESSES: u8 = 2;
            if self.presses < MAX_PENDING_PRESSES {
                self.presses += 1;
                self.cancellable = touch;
            }
        }
    }

    fn sample(&mut self, needs_release: bool) -> bool {
        if needs_release && self.submitted && self.presses != 0 {
            self.submitted = false;
            return false;
        }
        self.submitted = self.held() || self.presses != 0;
        self.presses = self.presses.saturating_sub(1);
        self.cancellable &= self.presses != 0;
        self.submitted
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct CommandButtons([Button; 6]);

impl CommandButtons {
    const DIRECTIONS: usize = 4;

    pub fn cancel(&mut self) {
        for button in &mut self.0 {
            *button = Button {
                submitted: button.submitted,
                ..Button::default()
            };
        }
    }

    pub fn begin(&mut self, input: &Input, keys: &[KeyCode; 6], touch: bool, blocked: bool) {
        if blocked || input.focus_lost {
            self.cancel();
        }
        let initial = |source, current| {
            if blocked {
                return current;
            }
            input
                .changes
                .iter()
                .find(|change| change.source == source)
                .map_or(current, |change| !change.pressed)
        };
        for (i, button) in self.0.iter_mut().enumerate() {
            button.key = initial(Source::Key(keys[i]), input.down(keys[i]));
            button.touch = touch && initial(Source::Touch(i), input.touch_button(i));
        }
    }

    pub fn apply(&mut self, event: ButtonChange, keys: &[KeyCode; 6], touch: bool) {
        for (i, &key) in keys.iter().enumerate() {
            if event.source != Source::Key(key) && !(touch && event.source == Source::Touch(i)) {
                continue;
            }
            if i < Self::DIRECTIONS && event.pressed && !self.0[i].held() {
                for direction in &mut self.0[..Self::DIRECTIONS] {
                    direction.presses = 0;
                    direction.cancellable = false;
                }
            }
            self.0[i].change(event);
        }
    }

    pub fn sample(&mut self) -> [bool; 6] {
        std::array::from_fn(|i| self.0[i].sample(i >= Self::DIRECTIONS))
    }
}
