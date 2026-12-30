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
        if let Some(arena) = &self.competition {
            arena.draw(canvas, &self.fonts);
            return;
        }
        let mut foreground = Vec::new();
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
                    use bulanci_core::scene::NodeKind;
                    let menu = surface
                        .as_scene()
                        .filter(|_| surface.name() == crate::scene_runtime::MENU_SCENE_NAME);
                    if let Some(menu) = menu {
                        menu.host().set_state("menu_cursor", !self.menus.active());
                    }
                    let mut items = surface.draw_list();
                    if self.menus.showing_history() {
                        if let Some(first) = menu.and_then(|menu| {
                            menu.host().first_child_in_draw_list("ruch_layer", &items)
                        }) {
                            foreground = items.split_off(first);
                        }
                    }
                    let background = items.iter().position(|item| matches!(
                        item.kind,
                        NodeKind::Sprite { handle, .. } if handle == menu::backgrounds::BG_QUIT.raw()
                    ));
                    if let Some(position) = background {
                        let (base, controls) = items.split_at(position + 1);
                        crate::scene_runtime::draw_items(self, base, canvas);
                        self.menus.draw_exit(
                            canvas,
                            self.game.retail.as_ref(),
                            self.clock.elapsed_ms,
                        );
                        crate::scene_runtime::draw_items(self, controls, canvas);
                    } else {
                        crate::scene_runtime::draw_items(self, &items, canvas);
                    }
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
            crate::scene_runtime::draw_items(self, &foreground, canvas);
            self.cursor.draw(
                canvas,
                &self.cursor_atlas,
                self.texture(menu::cursor::CURSOR_RETICLE),
            );
        }
    }
}
