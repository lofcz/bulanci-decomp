use super::{commands::Source, ArenaTouch, Input};
use crate::gfx::{Canvas, Color, Rect};
use std::collections::BTreeMap;
use winit::event::TouchPhase;
use winit::keyboard::KeyCode;

mod arena;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TouchMode {
    #[default]
    Pointer,
    Arena {
        team: bool,
    },
    Play {
        shared: bool,
    },
    Replay {
        paused: bool,
        finished: bool,
    },
}

impl TouchMode {
    fn is_arena(self) -> bool {
        matches!(self, Self::Arena { .. })
    }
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
const DEAD_ZONE: f32 = 13.;
const TRIGGER: Button = Button::new(703, 393, 53);
const CYCLE: Button = Button::new(592, 436, 34);
const MENU: Button = Button::new(748, 48, 30);
const SLOWER: Button = Button::new(212, 437, 32);
const BACK: Button = Button::new(306, 437, 32);
const PLAY: Button = Button::new(400, 437, 35);
const FORWARD: Button = Button::new(494, 437, 32);
const FASTER: Button = Button::new(588, 437, 32);
const FILL: Color = Color::new(10, 12, 16, 158);
const BORDER: Color = Color::new(232, 234, 239, 104);
const INK: Color = Color::new(255, 255, 255, 206);
const PRESSED: Color = Color::new(255, 204, 71, 233);

fn arrow(d: &mut Canvas, x: i32, y: i32, dx: i32, dy: i32, color: Color) {
    for sign in [-1, 1] {
        let vx = (-dx + dy * sign) as f32;
        let vy = (-dy - dx * sign) as f32;
        let half_pixel = 0.5 * std::f32::consts::FRAC_1_SQRT_2;
        let cap_x = half_pixel.copysign(vx);
        let cap_y = half_pixel.copysign(vy);
        d.line(
            x as f32 - cap_x,
            y as f32 - cap_y,
            vx + 2. * cap_x,
            vy + 2. * cap_y,
            4.,
            color,
        );
    }
}

#[derive(Clone, Copy, Debug)]
enum Contact {
    Move((f32, f32)),
    Fire,
    Cycle,
    Arena(arena::Finger),
}

#[derive(Debug, Default)]
pub(super) struct TouchPad {
    mode: TouchMode,
    viewport: Rect,
    visible: bool,
    primary: Option<u64>,
    contacts: BTreeMap<u64, Contact>,
    held: [bool; 6],
    completed: [bool; 6],
    taps: ArenaTouch,
    shortcuts: Vec<(Option<u64>, KeyCode)>,
}

impl TouchPad {
    pub(super) fn owns_pointer(&self) -> bool {
        self.primary.is_some()
    }

    pub(super) fn shortcut(&self, key: KeyCode) -> bool {
        self.shortcuts.iter().any(|&(_, pressed)| pressed == key)
    }

    fn buttons(&self) -> [bool; 6] {
        let mut held = [false; 6];
        for contact in self.contacts.values() {
            match *contact {
                Contact::Move(point) => {
                    let (dx, dy) = STICK.distance(point);
                    if dx.abs() > dy.abs() {
                        held[0] = dx < -DEAD_ZONE;
                        held[1] = dx > DEAD_ZONE;
                    } else {
                        held[2] = dy < -DEAD_ZONE;
                        held[3] = dy > DEAD_ZONE;
                    }
                }
                Contact::Fire => held[4] = true,
                Contact::Cycle => held[5] = true,
                Contact::Arena(_) => {}
            }
        }
        held
    }

    fn finish(&mut self, id: u64, completed: bool) {
        match self.contacts.remove(&id) {
            Some(Contact::Fire) if completed => self.completed[4] = true,
            Some(Contact::Cycle) if completed => self.completed[5] = true,
            Some(Contact::Arena(finger)) if completed => finger.complete(&mut self.taps),
            _ => {}
        }
        self.shortcuts.retain_mut(|(owner, _)| {
            if *owner != Some(id) {
                return true;
            }
            *owner = None;
            completed
        });
    }

    pub(super) fn cancel(&mut self) {
        self.primary = None;
        self.contacts.clear();
        self.held.fill(false);
        self.completed.fill(false);
        self.reset();
    }

    pub(super) fn reset(&mut self) {
        self.taps = ArenaTouch::default();
        if self.mode.is_arena() {
            for contact in self.contacts.values_mut() {
                if let Contact::Arena(finger) = contact {
                    finger.sampled();
                }
            }
        }
        self.shortcuts.clear();
    }

    pub(super) fn physical_input(&mut self) {
        if matches!(self.mode, TouchMode::Play { shared: true }) {
            return;
        }
        if self.contacts.is_empty() && self.primary.is_none() {
            self.visible = false;
        }
    }

    fn start(&mut self, id: u64, point: (f32, f32)) -> Option<KeyCode> {
        if MENU.hit(point) {
            return Some(KeyCode::Escape);
        }
        if let TouchMode::Replay { paused, .. } = self.mode {
            if SLOWER.hit(point) {
                return Some(if paused {
                    KeyCode::Comma
                } else {
                    KeyCode::ArrowDown
                });
            }
            if FASTER.hit(point) {
                return Some(if paused {
                    KeyCode::Period
                } else {
                    KeyCode::ArrowUp
                });
            }
            if BACK.hit(point) {
                return Some(KeyCode::ArrowLeft);
            }
            if FORWARD.hit(point) {
                return Some(KeyCode::ArrowRight);
            }
            if PLAY.hit(point) {
                return Some(KeyCode::Space);
            }
        } else if STICK.hit(point)
            && !self
                .contacts
                .values()
                .any(|c| matches!(c, Contact::Move(_)))
        {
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
    fn refresh_touch(&mut self, cancelled: bool) {
        let held = self.touch.buttons();
        for (i, &down) in held.iter().enumerate() {
            if self.touch.held[i] != down {
                let completed = std::mem::take(&mut self.touch.completed[i]);
                self.record_button(Source::Touch(i), down, cancelled && !completed);
            }
        }
        self.touch.held = held;
    }

    pub(super) fn remap_touch(&mut self, viewport: Rect) {
        if self.touch.viewport == viewport {
            return;
        }
        self.touch.viewport = viewport;
        if self.touch.primary.take().is_some() {
            self.cancel_pointer();
        }
        self.touch.contacts.clear();
        self.touch.shortcuts.retain(|(owner, _)| owner.is_none());
        self.refresh_touch(true);
    }

    pub(crate) fn set_touch_mode(&mut self, mode: TouchMode) {
        if self.touch.mode == mode {
            return;
        }
        if matches!(
            (self.touch.mode, mode),
            (TouchMode::Replay { .. }, TouchMode::Replay { .. })
        ) {
            self.touch.mode = mode;
            return;
        }
        if self.touch.primary.is_some() {
            self.cancel_pointer();
        }
        self.touch.cancel();
        self.changes.clear();
        self.touch.mode = mode;
        if mode.is_arena() && cfg!(target_os = "android") {
            self.touch.visible = true;
        }
    }

    pub(crate) fn touch_button(&self, index: usize) -> bool {
        self.touch.held[index]
    }

    #[cfg(any(test, target_os = "android"))]
    pub(super) fn touch_pointer(
        &mut self,
        id: u64,
        phase: TouchPhase,
        changed: bool,
        location: (f32, f32),
        viewport: Rect,
    ) {
        if changed || matches!(phase, TouchPhase::Moved | TouchPhase::Cancelled) {
            self.touch(id, phase, location, viewport);
        } else if matches!(
            self.touch.contacts.get(&id),
            Some(Contact::Move(_) | Contact::Arena(_))
        ) {
            self.touch(id, TouchPhase::Moved, location, viewport);
        }
    }

    pub(crate) fn touch(
        &mut self,
        id: u64,
        phase: TouchPhase,
        location: (f32, f32),
        viewport: Rect,
    ) {
        use TouchPhase::*;
        self.remap_touch(viewport);
        if phase == Started {
            if self.touch.primary == Some(id) {
                self.touch.primary = None;
                self.cancel_pointer();
            }
            if self.touch.contacts.contains_key(&id)
                || self
                    .touch
                    .shortcuts
                    .iter()
                    .any(|&(owner, _)| owner == Some(id))
            {
                self.touch.finish(id, false);
                self.refresh_touch(true);
            }
            self.touch.visible = true;
        }
        let point = viewport.logical(location.0, location.1);
        let replay = matches!(self.touch.mode, TouchMode::Replay { .. });
        let arena = self.touch.mode.is_arena();
        if arena && phase == Started && self.touch.start_arena(id, point) {
            return;
        }
        if replay && phase == Started {
            if let Some(key) = self.touch.start(id, point) {
                self.touch.shortcuts.push((Some(id), key));
                return;
            }
        }
        if self.touch.mode == TouchMode::Pointer
            || ((replay || arena) && (phase == Started || self.touch.primary == Some(id)))
        {
            if phase == Started && self.touch.primary.is_none() {
                self.touch.primary = Some(id);
            }
            if self.touch.primary != Some(id) {
                return;
            }
            self.pointer_moved |= phase == Moved;
            self.pointer = None;
            self.mouse = point;
            self.inside = phase != Cancelled;
            if phase == Started {
                self.button(true);
            }
            if matches!(phase, Ended | Cancelled) {
                self.touch.primary = None;
                if phase == Cancelled {
                    self.cancel_pointer();
                } else {
                    self.button(false);
                }
            }
            return;
        }
        match phase {
            Started => {
                if let Some(key) = self.touch.start(id, point) {
                    self.touch.shortcuts.push((Some(id), key));
                }
            }
            Moved | Ended => {
                if let Some(Contact::Arena(finger)) = self.touch.contacts.get_mut(&id) {
                    finger.drag(point);
                    if phase == Ended {
                        self.wheel += finger.zoom();
                    }
                }
                if let Some(Contact::Move(pos)) = self.touch.contacts.get_mut(&id) {
                    *pos = point;
                    self.refresh_touch(false);
                }
                if phase == Moved {
                    return;
                }
                self.touch.finish(id, true);
            }
            Cancelled => self.touch.finish(id, false),
        }
        self.refresh_touch(phase == Cancelled);
    }

    pub(crate) fn touch_active(&self) -> bool {
        self.touch.visible
    }

    #[cfg(any(target_arch = "wasm32", target_os = "android"))]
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
        if self.touch.mode.is_arena() {
            self.touch.draw_arena(canvas);
            return;
        }
        let pause = |d: &mut Canvas, button: Button| {
            d.draw_rectangle(button.x - 8, button.y - 10, 5, 20, INK);
            d.draw_rectangle(button.x + 3, button.y - 10, 5, 20, INK);
        };
        MENU.draw(canvas, false);
        pause(canvas, MENU);
        if let TouchMode::Replay { paused, finished } = self.touch.mode {
            for button in [SLOWER, BACK, PLAY, FORWARD, FASTER] {
                button.draw(canvas, false);
            }
            for (button, sign) in [(SLOWER, -1), (FASTER, 1)] {
                let (x, y) = (button.x, button.y);
                if paused {
                    arrow(canvas, x + sign * 7, y, sign * 12, 0, INK);
                    canvas.draw_rectangle(x + sign * 14 - 2, y - 13, 4, 26, INK);
                } else {
                    canvas.draw_rectangle(x - 13, y - 2, 26, 4, INK);
                    if sign > 0 {
                        canvas.draw_rectangle(x - 2, y - 13, 4, 26, INK);
                    }
                }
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
    use crate::input::CommandButtons;
    use TouchPhase::*;

    fn collect(input: &Input, buttons: &mut CommandButtons) {
        let keys = crate::menus::Settings::default().profiles[0].keys;
        buttons.begin(input, &keys, true, false);
        for &change in &input.changes {
            buttons.apply(change, &keys, true);
        }
    }

    fn sample(input: &Input) -> [bool; 6] {
        let mut buttons = CommandButtons::default();
        collect(input, &mut buttons);
        buttons.sample()
    }

    #[test]
    #[ignore = "requires an offscreen GPU"]
    fn touch_arrows_cover_the_same_pixels_in_both_directions() -> anyhow::Result<()> {
        use crate::gpu::{ColorDepth, Renderer};
        let mut renderer = futures_lite::future::block_on(Renderer::with_color_depth(
            None,
            ColorDepth::TrueColor,
        ))?;
        let mut input = Input::default();
        for mode in [
            TouchMode::Play { shared: false },
            TouchMode::Replay {
                paused: true,
                finished: false,
            },
        ] {
            input.set_touch_mode(mode);
            input.touch.visible = true;
            let mut canvas = Canvas::new();
            input.draw_touch(&mut canvas);
            renderer.draw(&canvas)?;
            let frame = renderer.capture()?;
            let buttons: &[Button] = if matches!(mode, TouchMode::Play { .. }) {
                &[STICK]
            } else {
                &[SLOWER, BACK, PLAY, FORWARD, FASTER]
            };
            for (&button, &opposite) in buttons.iter().zip(buttons.iter().rev()) {
                let pixel =
                    |x: i32, y: i32| frame.get_pixel((button.x + x) as u32, (button.y + y) as u32);
                let mut ink = false;
                for y in 0..button.radius {
                    for x in -button.radius..button.radius {
                        assert_eq!(
                            pixel(x, y),
                            pixel(x, -y - 1),
                            "button at {} offset {x}, {y}",
                            button.x
                        );
                        if button.x != PLAY.x {
                            assert_eq!(
                                pixel(x, y),
                                frame.get_pixel(
                                    (opposite.x - x - 1) as u32,
                                    (opposite.y + y) as u32
                                ),
                                "mirrored button at {} offset {x}, {y}",
                                button.x
                            );
                        }
                        ink |= pixel(x, y)[0] > BORDER.a;
                    }
                }
                assert!(ink);
            }
        }
        Ok(())
    }

    #[test]
    fn drag_and_quick_shot_use_independent_fingers() {
        let viewport = Rect::viewport(1600, 1200);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: false });
        input.touch(5, Started, (210., 784.), viewport);
        input.touch(5, Moved, (300., 710.), viewport);
        input.touch(8, Started, (1406., 786.), viewport);
        input.touch(8, Ended, (1406., 786.), viewport);
        assert!(input.touch_button(1) && !input.touch_button(2));
        assert!(sample(&input)[4]);
        assert!(!input.touch_button(4));
        input.reset();
        assert!(!sample(&input)[4]);
        assert!(input.touch_button(1));
        input.touch(5, Cancelled, (300., 710.), viewport);
        assert!(!input.touch_button(1));
    }

    #[test]
    fn quick_flick_aims_a_simultaneous_shot_even_without_a_move_event() {
        let viewport = Rect::viewport(1600, 1200);
        let right = (310., 784.);
        let fire = (1406., 786.);
        for start in [(210., 784.), (210., 680.)] {
            for moved in [false, true] {
                let mut input = Input::default();
                input.set_touch_mode(TouchMode::Play { shared: true });
                input.touch(1, Started, start, viewport);
                input.touch(2, Started, fire, viewport);
                if moved {
                    input.touch(1, Moved, right, viewport);
                }
                input.touch(1, Ended, right, viewport);
                input.touch(2, Ended, fire, viewport);
                let mut buttons = CommandButtons::default();
                collect(&input, &mut buttons);
                assert_eq!(buttons.sample(), [false, true, false, false, true, false]);
                assert_eq!(buttons.sample(), [false; 6]);
            }
        }
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: false });
        input.touch(1, Started, (210., 784.), viewport);
        input.touch(1, Cancelled, right, viewport);
        assert_eq!(sample(&input), [false; 6]);
    }

    #[test]
    fn android_fire_pointer_samples_the_stick_without_lifting_it() {
        let viewport = Rect::viewport(800, 600);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: false });
        input.touch_pointer(1, Started, true, (105., 392.), viewport);
        input.touch_pointer(1, Started, false, (55., 392.), viewport);
        input.touch_pointer(2, Started, true, (703., 393.), viewport);
        let mut buttons = CommandButtons::default();
        collect(&input, &mut buttons);
        assert_eq!(buttons.sample(), [true, false, false, false, true, false]);
        input.reset();
        input.touch_pointer(2, Ended, true, (703., 393.), viewport);
        input.touch_pointer(1, Ended, false, (105., 440.), viewport);
        collect(&input, &mut buttons);
        assert_eq!(buttons.sample(), [false, false, false, true, false, false]);
        assert!(input.touch_button(3));
        input.reset();
        input.touch_pointer(1, Cancelled, false, (55., 392.), viewport);
        collect(&input, &mut buttons);
        assert_eq!(buttons.sample(), [false; 6]);
    }

    #[test]
    fn stick_has_one_owner_and_reports_the_latest_cardinal_direction() {
        let viewport = Rect::viewport(800, 600);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: false });
        input.touch(1, Started, (105., 340.), viewport);
        input.touch(2, Started, (155., 392.), viewport);
        assert_eq!(input.touch.held[..4], [false, false, true, false]);
        input.touch(1, Moved, (140., 350.), viewport);
        input.touch(1, Moved, (148., 358.), viewport);
        assert_eq!(input.touch.held[..4], [false, true, false, false]);
        assert_eq!(sample(&input)[..4], [false, true, false, false]);
        input.touch(1, Ended, (148., 358.), viewport);
        input.touch(2, Moved, (105., 445.), viewport);
        assert!(!input.touch.held[..4].contains(&true));
        input.touch(3, Started, (104., 448.), viewport);
        assert_eq!(sample(&input)[..4], [false, false, false, true]);
    }

    #[test]
    fn a_keyboard_teammate_does_not_hide_the_idle_touch_controls() {
        for shared in [true, false] {
            let viewport = Rect::viewport(800, 600);
            let mut input = Input::default();
            input.set_touch_mode(TouchMode::Play { shared });
            input.touch(1, Started, (703., 393.), viewport);
            input.touch(1, Ended, (703., 393.), viewport);
            input.reset();
            input.key(KeyCode::Numpad0, true);
            let mut canvas = Canvas::new();
            input.draw_touch(&mut canvas);
            assert_eq!(!canvas.quads.is_empty(), shared);
        }
    }

    #[test]
    fn cancelling_the_stick_preserves_a_quick_shot_on_another_finger() {
        let viewport = Rect::viewport(800, 600);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: false });
        input.touch(1, Started, (155., 392.), viewport);
        input.touch(2, Started, (703., 393.), viewport);
        input.touch(2, Ended, (703., 393.), viewport);
        input.touch(1, Cancelled, (155., 392.), viewport);
        assert_eq!(sample(&input), [false, false, false, false, true, false]);
        assert!(!input.touch_button(1) && !input.touch_button(4));
        input.reset();
        assert!(!sample(&input)[4]);
        input.touch(2, Started, (703., 393.), viewport);
        input.touch(2, Cancelled, (703., 393.), viewport);
        assert!(!sample(&input)[4] && !input.touch_button(4));
    }

    #[test]
    fn overlapping_fingers_keep_one_completed_trigger_even_if_the_last_contact_cancels() {
        let viewport = Rect::viewport(800, 600);
        for (index, point) in [(4, (703., 393.)), (5, (592., 436.))] {
            for first in [Ended, Cancelled] {
                let mut input = Input::default();
                let mut buttons = CommandButtons::default();
                input.set_touch_mode(TouchMode::Play { shared: false });
                input.touch(1, Started, point, viewport);
                input.touch(2, Started, point, viewport);
                input.touch(1, first, point, viewport);
                collect(&input, &mut buttons);
                input.reset();
                input.touch(2, Cancelled, point, viewport);
                collect(&input, &mut buttons);
                assert_eq!(buttons.sample()[index], first == Ended);
                assert!(!buttons.sample()[index]);
            }
        }
    }

    #[test]
    fn reused_finger_ids_do_not_inherit_a_lost_release() {
        let viewport = Rect::viewport(800, 600);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: false });
        input.touch(1, Started, (105., 340.), viewport);
        input.touch(2, Started, (703., 393.), viewport);
        let mut buttons = CommandButtons::default();
        collect(&input, &mut buttons);
        assert!(input.touch_button(4));
        input.reset();
        input.touch(2, Started, (400., 320.), viewport);
        assert!(!input.touch_button(4));
        collect(&input, &mut buttons);
        assert_eq!(buttons.sample(), [false, false, true, false, false, false]);
        input.touch(3, Started, (748., 48.), viewport);
        input.touch(3, Started, (592., 436.), viewport);
        assert!(input.touch_button(5) && !input.just_pressed(KeyCode::Escape));
        input.set_touch_mode(TouchMode::Pointer);
        input.touch(1, Started, (290., 317.), viewport);
        input.reset();
        input.touch(1, Started, (490., 317.), viewport);
        assert!(input.pointer_cancelled && input.left_down && input.left_pressed);
        assert_eq!(input.pressed_at, Some((490., 317.)));
    }

    #[test]
    fn rotation_cancels_active_fingers_but_keeps_finished_taps_and_keys() {
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: true });
        let viewport = Rect::viewport(800, 600);
        input.key(KeyCode::Numpad0, true);
        input.touch(1, Started, (105., 340.), viewport);
        input.touch(2, Started, (703., 393.), viewport);
        let mut buttons = CommandButtons::default();
        collect(&input, &mut buttons);
        assert!(input.touch_button(4));
        input.reset();
        input.touch(3, Started, (592., 436.), viewport);
        input.touch(3, Ended, (592., 436.), viewport);
        input.touch(4, Started, (748., 48.), viewport);
        input.remap(viewport);
        assert!(input.touch_button(2) && input.touch_button(4));
        let rotated = Rect::viewport(600, 800);
        input.remap(rotated);
        input.touch(1, Moved, (130., 449.), rotated);
        input.touch(2, Ended, (528., 470.), rotated);
        collect(&input, &mut buttons);
        assert_eq!(buttons.sample(), [false, false, false, false, false, true]);
        assert!(!input.touch.held.contains(&true));
        assert!(input.down(KeyCode::Numpad0));
        assert!(!input.just_pressed(KeyCode::Escape));
    }

    #[test]
    fn menu_release_after_rotation_cannot_click_a_different_item() {
        let mut input = Input::default();
        input.touch(1, Started, (280., 450.), Rect::viewport(800, 600));
        input.reset();
        input.touch(1, Ended, (280., 450.), Rect::viewport(600, 800));
        assert!(input.pointer_cancelled);
        assert!(!input.left_down && !input.left_released);
    }

    #[test]
    fn completed_tap_stays_on_its_field_when_the_keyboard_resizes_the_canvas() {
        let mut input = Input::default();
        let viewport = Rect::viewport(1600, 1200);
        input.touch(5, Started, (840., 390.), viewport);
        input.touch(5, Ended, (840., 390.), viewport);
        input.remap(Rect::viewport(800, 600));
        assert_eq!(input.mouse, (420., 195.));
        assert!(input.left_pressed && input.left_released);
        input.reset();
        input.remap(Rect::viewport(1600, 800));
        assert_eq!(input.mouse, (420., 195.));
    }

    #[test]
    fn cancelled_touch_cannot_return_as_a_click_after_resize() {
        let mut input = Input::default();
        let viewport = Rect::viewport(800, 600);
        input.touch(5, Started, (300., 529.), viewport);
        input.reset();
        input.touch(5, Cancelled, (300., 529.), viewport);
        input.remap(Rect::viewport(1600, 1200));
        assert!(input.pointer_cancelled);
        assert_eq!(input.mouse, (-1., -1.));
        assert!(!input.left_down && !input.left_released);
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
        input.set_touch_mode(TouchMode::Play { shared: false });
        assert!(!input.left_down);
        input.touch(7, Moved, (850., 436.), viewport);
        assert!(!input.touch_button(5));
        input.touch(3, Started, (998., 48.), viewport);
        assert!(input.just_pressed(KeyCode::Escape));
    }

    #[test]
    fn cancelled_shortcuts_do_not_pause_or_seek_on_a_delayed_frame() {
        let viewport = Rect::viewport(800, 600);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Play { shared: false });
        input.touch(1, Started, (748., 48.), viewport);
        input.touch(1, Cancelled, (748., 48.), viewport);
        assert!(!input.just_pressed(KeyCode::Escape));
        input.set_touch_mode(TouchMode::Replay {
            paused: false,
            finished: false,
        });
        input.touch(1, Started, (400., 437.), viewport);
        input.touch(1, Ended, (400., 437.), viewport);
        input.touch(1, Started, (306., 437.), viewport);
        input.touch(1, Cancelled, (306., 437.), viewport);
        assert!(input.just_pressed(KeyCode::Space));
        assert!(!input.just_pressed(KeyCode::ArrowLeft));
        input.reset();
        assert!(!input.just_pressed(KeyCode::Space));
    }

    #[test]
    fn replay_speed_and_step_taps_leave_the_scrubber_finger_in_control() {
        let viewport = Rect::viewport(1600, 1200);
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Replay {
            paused: false,
            finished: false,
        });
        input.touch(1, Started, (520., 40.), viewport);
        assert!(input.left_pressed);
        for (paused, left, right) in [
            (false, KeyCode::ArrowDown, KeyCode::ArrowUp),
            (true, KeyCode::Comma, KeyCode::Period),
        ] {
            input.set_touch_mode(TouchMode::Replay {
                paused,
                finished: false,
            });
            for (x, key) in [(424., left), (1176., right)] {
                input.reset();
                input.touch(2, Started, (x, 874.), viewport);
                input.touch(2, Cancelled, (x, 874.), viewport);
                assert!(!input.just_pressed(key));
                input.touch(2, Started, (x, 874.), viewport);
                input.touch(2, Ended, (x, 874.), viewport);
                assert!(input.just_pressed(key));
                assert!(input.left_down && !input.left_pressed && !input.left_released);
                assert_eq!(input.mouse, (260., 20.));
            }
        }
        input.touch(1, Moved, (940., 40.), viewport);
        input.touch(1, Ended, (960., 40.), viewport);
        assert!(input.left_released && !input.pointer_cancelled);
        assert_eq!(input.mouse, (480., 20.));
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
