use super::hud::widgets::{GOLD, WHITE};
use super::Font;
use crate::app::ClientApp;
use crate::gfx::{Canvas, Color};
use crate::input::Input;
use crate::state::AppPhase;
use winit::keyboard::KeyCode::F4;

const LEFT: i32 = 34;
const TOP: i32 = 304;
const WIDTH: i32 = 151;
const HEIGHT: i32 = 42;

fn contains((x, y): (f32, f32)) -> bool {
    (LEFT as f32..(LEFT + WIDTH) as f32).contains(&x)
        && (TOP as f32..(TOP + HEIGHT) as f32).contains(&y)
}

impl ClientApp {
    fn arenas_available(&self) -> bool {
        self.competition.is_none()
            && self.phase == AppPhase::Menu
            && self.exit_at_ms.is_none()
            && self.game.session.is_none()
            && !self.menus.active()
    }

    pub(super) fn arena_requested(&self, input: &Input) -> bool {
        if self.phase == AppPhase::Intro && self.exit_at_ms.is_none() {
            return input.just_pressed(F4);
        }
        self.arenas_available()
            && (input.just_pressed(F4)
                || input.left_pressed
                    && !input.pointer_cancelled
                    && contains(input.pressed_at.unwrap_or(input.mouse)))
    }

    pub(crate) fn draw_arena_shortcut(&self, canvas: &mut Canvas, mouse: (f32, f32)) {
        if !self.arenas_available() {
            return;
        }
        let font = Font(&self.fonts.large);
        let hover = contains(mouse);
        let fg = if hover { GOLD } else { WHITE };
        let bg = if hover {
            Color::new(47, 44, 37, 240)
        } else {
            Color::new(19, 22, 25, 224)
        };
        let label = if cfg!(target_os = "android") {
            "ARÉNY"
        } else {
            "ARÉNY    F4"
        };
        let x = LEFT + 24;
        let y = TOP + HEIGHT / 2;
        canvas.draw_rectangle(LEFT, TOP, WIDTH, HEIGHT, bg);
        canvas.draw_rectangle_lines(
            LEFT,
            TOP,
            WIDTH,
            HEIGHT,
            if hover {
                GOLD
            } else {
                Color::new(206, 216, 221, 108)
            },
        );
        canvas.draw_rectangle(LEFT, TOP, 3, HEIGHT, GOLD);

        for (dx, dy) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
            canvas.draw_rectangle(x + dx * 6 - 2, y + dy * 8, 5, 1, GOLD);
            canvas.draw_rectangle(x + dx * 8, y + dy * 6 - 2, 1, 5, GOLD);
        }
        canvas.draw_circle(x, y, 2.4, GOLD);
        font.center(
            canvas,
            LEFT + (WIDTH + 28) / 2,
            y - font.height() / 2,
            label,
            fg,
        );
    }
}
