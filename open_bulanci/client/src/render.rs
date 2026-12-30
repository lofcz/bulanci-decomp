use crate::app::ClientApp;
use crate::asset::class::AssetClass;
use crate::asset::handle::{AssetHandle, RawHandle};
use crate::generated::assets::menu;
use crate::gfx::{Canvas, Color, Rect, Texture, HEIGHT, WIDTH};
use crate::state::AppPhase;

impl ClientApp {
    pub(crate) fn warm<T: AssetClass>(&mut self, handle: AssetHandle<T>) {
        let key = RawHandle::from(handle).0;
        if self.textures.contains_key(&key) {
            return;
        }
        let bytes = self.assets.bytes(handle);
        if let Ok(tex) = Texture::decode(&bytes) {
            self.textures.insert(key, tex);
        }
    }

    pub(crate) fn warm_textures(&mut self) {
        self.warm(menu::backgrounds::BG_MENU);
        self.warm(menu::backgrounds::BG_HERO);
        self.warm(menu::backgrounds::BG_START);
        self.warm(menu::backgrounds::BG_HISTORY);
        self.warm(menu::backgrounds::BG_QUIT);
        self.warm(menu::intro::INTRO_SPLASH);
        self.warm(menu::cursor::CURSOR_RETICLE);
        self.warm(menu::icons::ICON_START);
        self.warm(menu::icons::ICON_START_HI);
        self.warm(menu::icons::ICON_HISTORY);
        self.warm(menu::icons::ICON_HISTORY_HI);
        self.warm(menu::icons::ICON_QUIT);
        self.warm(menu::icons::ICON_QUIT_HI);
        self.warm(menu::widgets::radio::RADIO_SELECTED);
        self.warm(menu::widgets::radio::RADIO_UNSELECTED);
        self.warm(menu::widgets::radio::RADIO_ACTIVE);
        self.warm(menu::widgets::radio::RADIO_SELECTED_HOVER);
        self.warm(menu::widgets::radio::RADIO_UNSELECTED_HOVER);
        self.warm(menu::widgets::dialog_button::BTN_DIALOG_NORMAL);
        self.warm(menu::widgets::dialog_button::BTN_DIALOG_HOVER);
        self.warm(menu::widgets::dialog_button::BTN_DIALOG_PRESSED);
    }

    pub fn texture<T: AssetClass>(&self, handle: AssetHandle<T>) -> &Texture {
        let key = RawHandle::from(handle).0;
        self.textures.get(&key).unwrap_or(&self.fallback_texture)
    }

    pub fn draw(&self, canvas: &mut Canvas) {
        canvas.clear();
        match self.phase {
            AppPhase::Playing => self.draw_gameplay(canvas),
            _ if self.surfaces.is_empty() => {
                let bg = self.texture(menu::backgrounds::BG_MENU);
                canvas.sprite(
                    bg,
                    None,
                    Rect::new(0., 0., WIDTH as f32, HEIGHT as f32),
                    Color::WHITE,
                );
            }
            _ => {
                for surface in self.surfaces.iter() {
                    crate::scene_runtime::draw_items(self, &surface.draw_list(), canvas);
                }
            }
        }
        if self.menus.active() {
            self.menus.draw(
                canvas,
                &self.fonts,
                self.game.retail.as_ref(),
                self.clock.elapsed_ms,
            );
            let cursor = self.texture(menu::cursor::CURSOR_RETICLE);
            let (x, y) = self.mouse_logical;
            let (w, h) = (cursor.width() as i32, cursor.height() as i32);
            let (mx, my) = (x.round() as i32, y.round() as i32);
            let (left, top) = (mx - w / 2, my - h / 2);
            let (right, bottom) = (left + w, top + h);
            const HALF: u8 = 128;
            let red = Color::new(255, 0, 0, HALF);
            canvas.draw_rectangle(0, my, left, 1, red);
            canvas.draw_rectangle(right, my, WIDTH as i32 - right, 1, red);
            canvas.draw_rectangle(mx, 0, 1, top, red);
            canvas.draw_rectangle(mx, bottom, 1, HEIGHT as i32 - bottom, red);
            canvas.sprite(
                cursor,
                None,
                Rect::new(left as f32, top as f32, w as f32, h as f32),
                Color::new(255, 255, 255, HALF),
            );
        }
    }
}
