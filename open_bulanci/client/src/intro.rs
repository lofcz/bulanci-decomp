use crate::app::{register_menu_slots, ClientApp};
use crate::input::Input;
use crate::state::AppPhase;

impl ClientApp {
    pub(crate) fn enter_menu_from_intro(&mut self, now_ms: u64) {
        if self.menu_started {
            return;
        }
        self.menu_started = true;
        self.phase = AppPhase::Menu;
        self.last_frame_ms = now_ms;
        self.surfaces.pop_overlay_named("intro");
        register_menu_slots(&mut self.scheduler, now_ms);
        self.wait_for_release = std::mem::take(&mut self.mouse_left_down);
        self.update_surfaces(&Input::default(), now_ms);
        self.play_sfx_h(crate::generated::assets::menu::sfx::SFX_START);
        self.on_day_night_tick();
    }
}
