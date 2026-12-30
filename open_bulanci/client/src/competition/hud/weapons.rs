use super::super::{controls, studio::Cast};
use super::{widgets::*, Hud, Panel};
use crate::{
    gfx::{Color, Rect},
    input::Input,
};
use bulanci_core::arena::{combat::PISTOL_RELOAD, Actor, Frame, Phase, Weapon, HZ};

const LEFT: i32 = 44;
const TOP: i32 = 229;
const WIDTH: i32 = 136;
const HEIGHT: i32 = 124;
const GAP: i32 = 8;
const COLS: i32 = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Weapon(Weapon),
    Close,
}

fn origin(weapon: Weapon) -> (i32, i32) {
    let n = weapon as i32;
    (
        LEFT + (WIDTH + GAP) * (n % COLS),
        TOP + (HEIGHT + GAP) * (n / COLS),
    )
}

fn target((x, y): (i32, i32)) -> Option<Target> {
    if (656..756).contains(&x) && (186..224).contains(&y) {
        return Some(Target::Close);
    }
    Weapon::ALL.into_iter().find_map(|weapon| {
        let (left, top) = origin(weapon);
        ((left..left + WIDTH).contains(&x) && (top..top + HEIGHT).contains(&y))
            .then_some(Target::Weapon(weapon))
    })
}

pub(super) fn strip((x, y): (i32, i32)) -> bool {
    (300..535).contains(&x) && (520..588).contains(&y)
}

#[derive(Default)]
pub(super) struct Picker {
    pressed: Option<Target>,
    over: Option<Target>,
}

impl Hud {
    pub(super) fn can_choose(&self, frame: &Frame, local: u8) -> bool {
        self.following.is_none()
            && matches!(frame.phase, Phase::Warmup | Phase::Live)
            && frame.objectives.bomb.user != Some(local)
            && frame.player(local).is_some_and(|p| p.visible && p.alive())
    }

    pub(super) fn choose(&mut self, actor: &Actor, input: &Input, click: Option<(i32, i32)>) {
        if input.pointer_cancelled || input.focus_lost || !input.focused() {
            self.picker = Picker::default();
            return;
        }
        let over = target((input.mouse.0.floor() as i32, input.mouse.1.floor() as i32))
            .filter(|_| input.inside);
        self.picker.over = over.filter(|_| !input.touch_active() || input.left_down);
        if let Some(pos) = click {
            self.picker.pressed = target(pos);
        }
        let pick = if let Some(w) = controls::weapon_key(actor, input) {
            Some(Target::Weapon(w))
        } else if input.left_released {
            self.picker.pressed.take().filter(|t| Some(*t) == over)
        } else {
            None
        };
        match pick {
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
    pub(super) fn draw(&self, d: &mut Deck, cast: &Cast, actor: &Actor, now: u32, touch: bool) {
        d.panel(30, 182, 740, 320, INK);
        d.fill(32, 182, 736, 2, AQUA);
        d.text(LEFT + 4, 205, "Weapons", GOLD);
        let hint = if touch {
            "Tap a weapon to equip it"
        } else {
            "Click a weapon or press its number key"
        };
        d.center(400, 205, hint, PALE);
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
            let (x, y) = origin(weapon);
            let active = actor.weapon == weapon;
            let available = controls::available(actor, weapon);
            let selected = self.over == Some(Target::Weapon(weapon)) && available;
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
            if active {
                d.text(x + 47, y + 17, "Equipped", GOLD);
            }
            let (texture, src) = cast.weapon_icon(weapon);
            let scale = (108. / src.width).min(48. / src.height).min(3.);
            let (w, h) = (src.width * scale, src.height * scale);
            let area = Rect::new(
                (x as f32 + (WIDTH as f32 - w) * 0.5).round(),
                (y as f32 + 54. - h * 0.5).round(),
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
            let tint = if available {
                Color::WHITE
            } else {
                Color::new(186, 197, 210, 165)
            };
            d.canvas.sprite(texture, Some(src), area, tint);
            d.center(
                x + WIDTH / 2,
                y + 89,
                weapon.name(),
                if available { WHITE } else { PALE },
            );
            let reload = actor.reload_ready.saturating_sub(now);
            if weapon == Weapon::Pistol && reload > 0 {
                let progress = PISTOL_RELOAD.saturating_sub(reload);
                d.fill(x + 9, y + 119, WIDTH - 18, 2, LINE);
                d.fill(
                    x + 9,
                    y + 119,
                    (WIDTH - 18) * progress as i32 / PISTOL_RELOAD as i32,
                    2,
                    GOLD,
                );
                d.center(
                    x + WIDTH / 2,
                    y + 108,
                    &format!("Reloading  {:.1}s", reload as f32 / HZ as f32),
                    GOLD,
                );
            } else if available {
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
}

#[cfg(test)]
mod tests;
