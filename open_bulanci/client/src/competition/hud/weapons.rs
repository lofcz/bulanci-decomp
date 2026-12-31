use super::super::{controls, studio::Cast};
use super::{widgets::*, Hud, Panel};
use crate::{
    gfx::{Color, Rect},
    input::Input,
};
use bulanci_core::arena::{
    combat::{pistol_reload, spawn_ammo},
    rules::economy::{buy_time, can_buy, price},
    Actor, Frame, Phase, Weapon, HZ,
};
use winit::keyboard::KeyCode;

const LEFT: i32 = 44;
const TOP: i32 = 229;
const WIDTH: i32 = 136;
const HEIGHT: i32 = 124;
const GAP: i32 = 8;
const COLS: i32 = 5;
const PRICE_TOP: i32 = 84;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Weapon(Weapon),
    Purchase(Weapon),
    Close,
}

fn origin(weapon: Weapon) -> (i32, i32) {
    let n = weapon as i32;
    (
        LEFT + (WIDTH + GAP) * (n % COLS),
        TOP + (HEIGHT + GAP) * (n / COLS),
    )
}

fn target(frame: &Frame, (x, y): (i32, i32)) -> Option<Target> {
    if (656..756).contains(&x) && (186..224).contains(&y) {
        return Some(Target::Close);
    }
    Weapon::ALL.into_iter().find_map(|weapon| {
        let (left, top) = origin(weapon);
        if !(left..left + WIDTH).contains(&x) || !(top..top + HEIGHT).contains(&y) {
            return None;
        }
        if buy_time(frame) && price(weapon) > 0 && y >= top + PRICE_TOP {
            Some(Target::Purchase(weapon))
        } else {
            Some(Target::Weapon(weapon))
        }
    })
}

pub(super) fn strip(frame: &Frame, (x, y): (i32, i32)) -> bool {
    let start = if buy_time(frame) { 188 } else { 300 };
    (start..535).contains(&x) && (520..588).contains(&y)
}

#[derive(Default)]
pub(super) struct Picker {
    pressed: Option<Target>,
    over: Option<Target>,
    cursor: Option<Weapon>,
    armory: bool,
}

impl Hud {
    pub(super) fn refresh_inventory(&mut self, frame: &Frame, local: u8) {
        if self.panel == Panel::Weapons
            && (!self.can_choose(frame, local) || (self.picker.armory && !buy_time(frame)))
        {
            self.dismiss();
        }
    }

    pub(super) fn toggle_inventory(&mut self, frame: &Frame) {
        self.toggle(Panel::Weapons);
        self.picker.armory = self.panel == Panel::Weapons && buy_time(frame);
    }

    pub(super) fn can_choose(&self, frame: &Frame, local: u8) -> bool {
        self.following.is_none()
            && matches!(frame.phase, Phase::Warmup | Phase::Live)
            && frame.objectives.bomb.user != Some(local)
            && frame.player(local).is_some_and(|p| p.visible && p.alive())
    }

    pub(super) fn choose(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        input: &Input,
        click: Option<(i32, i32)>,
    ) {
        if input.pointer_cancelled || input.focus_lost || !input.focused() {
            self.picker = Picker {
                armory: self.picker.armory,
                ..Default::default()
            };
            return;
        }
        let over = target(
            frame,
            (input.mouse.0.floor() as i32, input.mouse.1.floor() as i32),
        )
        .filter(|_| input.inside);
        if click.is_some() || input.pointer_moved || !buy_time(frame) {
            self.picker.cursor = None;
        }
        self.picker.over = over.filter(|_| !input.touch_active() || input.left_down);
        if let Some(pos) = click {
            self.picker.pressed = target(frame, pos);
        }
        if buy_time(frame) {
            self.picker.navigate(input, actor.weapon);
        }
        let pick = if let Some(w) = controls::weapon_key(actor, input) {
            Some(Target::Weapon(w))
        } else if input.just_pressed(KeyCode::Enter) || input.just_pressed(KeyCode::NumpadEnter) {
            self.picker.cursor.map(Target::Purchase)
        } else if input.left_released {
            self.picker.pressed.take().filter(|t| Some(*t) == over)
        } else {
            None
        };
        match pick {
            Some(Target::Purchase(w)) if can_buy(frame, actor, w) => {
                self.purchase_requested = Some(w);
                self.picker.pressed = None;
                return;
            }
            Some(Target::Weapon(w)) if controls::available(actor, w) => {
                self.weapon_requested = Some(w);
            }
            Some(Target::Close) => (),
            _ => return,
        }
        self.capture = true;
        self.panel = Panel::Play;
        self.picker = Picker::default();
    }
}

impl Picker {
    fn offer(d: &mut Deck, actor: &Actor, w: Weapon, can_buy: bool, highlighted: bool) {
        let (x, y) = origin(w);
        let y = y + PRICE_TOP;
        let cost = price(w);
        let ammo = actor.ammo[w as usize];
        let (label, background, ink) = if can_buy {
            let action = if ammo > 0 { "Refill" } else { "Buy" };
            (
                format!("{action}   ${cost}"),
                if highlighted { GOLD } else { AQUA },
                INK,
            )
        } else if w == Weapon::Pistol {
            ("Included".into(), LINE, PALE)
        } else if w == Weapon::Detonator {
            ("With mines".into(), LINE, PALE)
        } else if ammo >= spawn_ammo()[w as usize] {
            ("Full".into(), LINE, AQUA)
        } else {
            (format!("${cost}"), LINE, RED)
        };
        d.panel(x + 5, y, WIDTH - 10, HEIGHT - PRICE_TOP - 5, background);
        d.center(x + WIDTH / 2, y + (HEIGHT - PRICE_TOP - 5) / 2, &label, ink);
    }

    fn navigate(&mut self, input: &Input, current: Weapon) {
        let pressed = |key| i32::from(input.just_pressed(key));
        let dx = pressed(KeyCode::ArrowRight) - pressed(KeyCode::ArrowLeft);
        let dy = pressed(KeyCode::ArrowDown) - pressed(KeyCode::ArrowUp);
        if (dx, dy) == (0, 0) {
            return;
        }
        let i = self.cursor.unwrap_or(current) as i32;
        let row = (i / COLS + dy).rem_euclid(Weapon::ALL.len() as i32 / COLS);
        let col = (i % COLS + dx).rem_euclid(COLS);
        self.cursor = Some(Weapon::ALL[(row * COLS + col) as usize]);
    }

    pub(super) fn draw(
        &self,
        d: &mut Deck,
        cast: &Cast,
        actor: &Actor,
        frame: &Frame,
        touch: bool,
    ) {
        let store = buy_time(frame);
        d.panel(30, 182, 740, 320, INK);
        d.fill(32, 182, 736, 2, AQUA);
        if store {
            d.text(LEFT + 4, 205, "Armory", GOLD);
            d.text(134, 205, &format!("${}", actor.cash), AQUA);
            let seconds = (frame.phase_end - frame.tick).div_ceil(HZ);
            d.text(
                214,
                205,
                &format!("{seconds}s"),
                if seconds <= 3 { RED } else { WHITE },
            );
            let hint = if touch {
                "Tap a price to buy, a weapon to equip"
            } else {
                "Click a price or use arrows + Enter to buy"
            };
            d.center(450, 205, hint, PALE);
        } else {
            d.text(LEFT + 4, 205, "Weapons", GOLD);
            let hint = if touch {
                "Tap a weapon to equip it"
            } else {
                "Click a weapon or press its number key"
            };
            d.center(400, 205, hint, PALE);
        }
        d.panel(
            656,
            188,
            100,
            34,
            if self.over == Some(Target::Close) {
                PALE
            } else {
                LINE
            },
        );
        let ink = if self.over == Some(Target::Close) {
            INK
        } else {
            WHITE
        };
        d.center(696, 205, "Close", ink);
        for dir in [-1., 1.] {
            d.canvas
                .line(729., 205. - 5. * dir, 10., 10. * dir, 2., ink);
        }
        for weapon in Weapon::ALL {
            self.card(d, cast, actor, frame, weapon);
        }
    }

    fn card(&self, d: &mut Deck, cast: &Cast, actor: &Actor, frame: &Frame, weapon: Weapon) {
        let store = buy_time(frame);
        let (x, y) = origin(weapon);
        let active = actor.weapon == weapon;
        let available = controls::available(actor, weapon);
        let purchasable = store && can_buy(frame, actor, weapon);
        let focus = self.cursor == Some(weapon);
        let buying = self.over == Some(Target::Purchase(weapon)) && self.cursor.is_none();
        let selected = focus
            || buying && purchasable
            || self.over == Some(Target::Weapon(weapon)) && self.cursor.is_none() && available;
        let key = if active {
            GOLD
        } else if selected {
            AQUA
        } else {
            PALE
        };
        let background = if active {
            Color::new(72, 59, 39, 255)
        } else if selected {
            Color::new(32, 77, 78, 255)
        } else if available {
            Color::new(39, 53, 68, 255)
        } else {
            Color::new(28, 36, 45, 255)
        };
        d.panel(x, y, WIDTH, HEIGHT, background);
        if active || selected {
            d.canvas.draw_rectangle_lines(x, y, WIDTH, HEIGHT, key);
        }
        d.fill(x + 8, y + 7, 23, 20, if available { key } else { LINE });
        d.center(
            x + 19,
            y + 17,
            &((weapon as usize + 1) % 10).to_string(),
            if available { INK } else { PALE },
        );
        if store {
            let count = actor.ammo[weapon as usize];
            let capacity = spawn_ammo()[weapon as usize];
            let label = if active {
                format!("Held   {count}/{capacity}")
            } else {
                format!("{count}/{capacity}")
            };
            d.text(x + WIDTH - 10 - d.font.width(&label), y + 17, &label, key);
        } else if active {
            d.text(x + 47, y + 17, "Equipped", GOLD);
        }
        Self::art(d, cast, weapon, store, available || purchasable);
        if store {
            Self::offer(d, actor, weapon, purchasable, buying || focus);
        } else {
            Self::stock(d, actor, weapon, frame.tick);
        }
    }

    fn art(d: &mut Deck, cast: &Cast, weapon: Weapon, store: bool, enabled: bool) {
        let (x, y) = origin(weapon);
        let (texture, src) = cast.weapon_icon(weapon);
        let icon_height = if store { 32. } else { 48. };
        let icon_y = if store { 44. } else { 54. };
        let scale = (108. / src.width).min(icon_height / src.height).min(3.);
        let (w, h) = (src.width * scale, src.height * scale);
        let area = Rect::new(
            (x as f32 + (WIDTH as f32 - w) * 0.5).round(),
            (y as f32 + icon_y - h * 0.5).round(),
            w,
            h,
        );
        d.canvas.sprite(
            texture,
            Some(src),
            Rect {
                y: area.y + 3.,
                ..area
            },
            Color::new(0, 0, 0, 120),
        );
        let tint = if enabled {
            Color::WHITE
        } else {
            Color::new(186, 197, 210, 165)
        };
        d.canvas.sprite(texture, Some(src), area, tint);
        d.center(
            x + WIDTH / 2,
            y + if store { 72 } else { 89 },
            weapon.name(),
            if enabled { WHITE } else { PALE },
        );
    }

    fn stock(d: &mut Deck, actor: &Actor, weapon: Weapon, now: u32) {
        let (x, y) = origin(weapon);
        let reload = actor.reload_ready.saturating_sub(now);
        if weapon == Weapon::Pistol && reload > 0 {
            let progress = pistol_reload().saturating_sub(reload);
            d.fill(x + 9, y + 119, WIDTH - 18, 2, LINE);
            d.fill(
                x + 9,
                y + 119,
                (WIDTH - 18) * progress as i32 / pistol_reload() as i32,
                2,
                GOLD,
            );
            d.center(
                x + WIDTH / 2,
                y + 108,
                &format!("Reloading  {:.1}s", reload as f32 / HZ as f32),
                GOLD,
            );
        } else if controls::available(actor, weapon) {
            d.center(
                x + WIDTH / 2,
                y + 109,
                &format!("{} left", actor.ammo[weapon as usize]),
                AQUA,
            );
        } else {
            d.center(x + WIDTH / 2, y + 109, "Unavailable", RED);
        }
    }
}

#[cfg(test)]
mod tests;
