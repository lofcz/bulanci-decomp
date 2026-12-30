use crate::gameplay::Game;
use crate::gfx::Texture;
use crate::input::Input;
use crate::menus::{Menus, MovieEvent};
use crate::options::Options;
use crate::settings::{self, SettingsStore};
use anyhow::{Context, Result};
use chrono::Timelike;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use bulanci_core::assets::AssetFileSystem;

use bulanci_core::{EngineClock, Scheduler};

use crate::asset::types::{AudioSample, Mp3};
use crate::asset::{AssetHandle, AssetServer};
use crate::audio::{AudioFade, AudioManager, MenuCue};
use crate::cursor_atlas::CursorAtlasSet;
use crate::font::BitmapFontProvider;
use crate::state::{AppPhase, SLOT_AUDIO_FADE, SLOT_DAY_NIGHT};
use crate::surface::{Surface, SurfaceLayer, SurfaceStack};

pub struct ClientApp {
    pub(crate) competition: Option<Box<crate::competition::Competition>>,
    pub menus: Menus,
    pub game: Game,
    pub preferences: Box<dyn SettingsStore>,
    pub focused: bool,
    pub direct: bool,
    last_time: Duration,
    pub phase: AppPhase,
    pub exit_at_ms: Option<u64>,

    pub clock: EngineClock,
    pub last_frame_ms: u64,
    pub scheduler: Scheduler,
    pub menu_started: bool,

    pub assets: Arc<AssetServer>,
    pub audio: Option<AudioManager>,
    pub fonts: BitmapFontProvider,
    pub textures: HashMap<u64, Texture>,
    pub fallback_texture: Texture,
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(dead_code)]
    pub mods: Option<crate::asset::mods::Mods>,
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(dead_code)]
    pub dev_link: Option<crate::asset::ws_dev::WsDevClient>,

    pub night: Option<bool>,
    pub no_main_menu_bg: bool,

    pub surfaces: SurfaceStack,

    pub mouse_logical: (f32, f32),
    pub mouse_left_down: bool,
    pub(crate) wait_for_release: bool,

    pub menu_btn_off: crate::atlas::Atlas,
    pub menu_btn_on: crate::atlas::Atlas,
    pub cursor_atlas: CursorAtlasSet,
    pub(crate) cursor: crate::arena::Cursor,
}

impl ClientApp {
    pub fn new(options: &Options) -> Result<Self> {
        Self::initialize(options, Game::load(options)?, settings::default_store())
    }

    pub fn isolated(options: &Options) -> Result<Self> {
        Self::initialize(
            options,
            Game::isolated(options)?,
            Box::<settings::MemoryStore>::default(),
        )
    }

    fn initialize(
        options: &Options,
        (mut game, levels): (Game, Vec<bulanci_core::levels::LevelDescriptor>),
        preferences: Box<dyn SettingsStore>,
    ) -> Result<Self> {
        let vfs = Arc::new(AssetFileSystem::load()?);
        let audio = if options.muted {
            None
        } else {
            AudioManager::new()
        };
        let mut settings = settings::load_with_levels(&*preferences, &levels);
        if let Some(full) = options.fullscreen {
            settings.fullscreen = full;
        }
        if !game.replay_available() {
            if let Some(bytes) = preferences.get_bytes(crate::gameplay::LAST_REPLAY) {
                game.restore_last(&bytes);
            }
        }
        let launch = options.launch(&settings, &levels, game.maps.custom)?;
        let mut menus = Menus::new(settings, levels);
        menus.set_replay_available(game.replay_available());
        let clock = EngineClock::new();
        let scheduler = Scheduler::new();
        let assets = Arc::new(AssetServer::new(vfs.clone()));
        eprintln!(
            "[asset] server ready — {} packed entries",
            assets.handle_count()
        );

        #[cfg(target_arch = "wasm32")]
        crate::asset::web_bridge::init(assets.clone());

        #[cfg(not(target_arch = "wasm32"))]
        let mods = crate::asset::mods::Mods::bootstrap(assets.clone());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref m) = mods {
            assets.drain_dirty();
            if m.initial_loaded > 0 {
                eprintln!(
                    "[mods] running with {} active override(s)",
                    m.initial_loaded
                );
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        let dev_link = crate::asset::ws_dev::WsDevClient::start(assets.clone());

        let fonts = BitmapFontProvider::from_handles(&assets)
            .context("bitmap font metrics JSON failed to parse")?;

        use crate::generated::assets::menu as menu_h;
        let cursor_atlas = crate::arena::Cursor::load_tracks(&assets)?;
        let menu_seed = options.seed.unwrap_or_else(|| {
            let now = chrono::Local::now();
            now.num_seconds_from_midnight() * 1000 + now.timestamp_subsec_millis()
        });
        let cursor = crate::arena::Cursor::new(&cursor_atlas, menu_seed);
        menus.set_random(cursor.random.clone());
        let menu_btn_off = crate::atlas::Atlas::load(
            &assets,
            menu_h::widgets::menu_button::MENU_BUTTON_OFF,
            menu_h::widgets::menu_button::MENU_BUTTON_OFF_PNG,
        )
        .context("menu button (off) atlas failed to parse")?;
        let menu_btn_on = crate::atlas::Atlas::load(
            &assets,
            menu_h::widgets::menu_button::MENU_BUTTON_ON,
            menu_h::widgets::menu_button::MENU_BUTTON_ON_PNG,
        )
        .context("menu button (on) atlas failed to parse")?;

        let mut app = ClientApp {
            competition: None,
            phase: AppPhase::Intro,
            exit_at_ms: None,
            clock,
            last_frame_ms: 0,
            last_time: Duration::ZERO,
            scheduler,
            menu_started: false,
            game,
            menus,
            preferences,
            focused: true,
            direct: launch.is_some(),
            audio,
            fonts,
            textures: HashMap::new(),
            fallback_texture: Texture::from_rgba(2, 2, [255u8, 0, 255, 255].repeat(4))?,
            #[cfg(not(target_arch = "wasm32"))]
            mods,
            #[cfg(not(target_arch = "wasm32"))]
            dev_link,
            night: None,
            no_main_menu_bg: options.no_music,
            surfaces: SurfaceStack::new(),
            mouse_logical: (400.0, 300.0),
            mouse_left_down: false,
            wait_for_release: false,
            menu_btn_off,
            menu_btn_on,
            cursor_atlas,
            cursor,
            assets,
        };

        app.warm_textures();

        let menu = crate::scene_runtime::load_menu(&app).context("could not load the main menu")?;
        app.surfaces = SurfaceStack::from_base(Surface::scene(menu, SurfaceLayer::Base));
        app.set_volumes();
        if options.arena.is_some() || options.arenas {
            app.enter_competition(options)?;
        } else if let Some(action) = launch {
            app.menu_started = true;
            register_menu_slots(&mut app.scheduler, 0);
            app.phase = AppPhase::Menu;
            app.update_surfaces(&Input::default(), 0);
            app.perform(action)?;
        } else if options.skip_intro {
            app.enter_menu_from_intro(0);
        } else {
            app.push_overlay("intro");
        }
        Ok(app)
    }

    pub fn set_volumes(&self) {
        if let Some(audio) = &self.audio {
            audio.set_volumes(self.menus.settings.music, self.menus.settings.effects);
        }
    }

    pub fn save_preferences(&self) {
        settings::save(&*self.preferences, &self.menus.committed_settings());
        self.set_volumes();
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn preview_goto(&mut self, name: &str, now_ms: u64) {
        if self.phase == AppPhase::Intro {
            self.enter_menu_from_intro(now_ms);
        }
        while self.surfaces.pop_overlay().is_some() {}
        if self.surfaces.name_at(0) == Some(name) {
            return;
        }
        match crate::scene_runtime::load_scene(self, name) {
            Some(s) => {
                self.surfaces
                    .set_base(Surface::scene(s, SurfaceLayer::Base));
                eprintln!("[preview] goto base scene '{name}'");
            }
            None => eprintln!("[preview] scene '{name}' missing — preview unchanged"),
        }
    }

    pub(crate) fn push_overlay(&mut self, name: &str) {
        match crate::scene_runtime::load_scene(self, name) {
            Some(s) => {
                self.surfaces.push(Surface::scene(s, SurfaceLayer::Overlay));
                eprintln!("[scene] push overlay '{name}'");
            }
            None => eprintln!("[scene] overlay '{name}' missing — not shown"),
        }
    }

    pub fn play_sfx_h(&self, handle: AssetHandle<AudioSample>) {
        let Some(audio) = &self.audio else { return };
        if handle.raw() == bulanci_core::assets::hash_path("menu/sfx/sfx_icon_click")
            && !self.assets.is_real(handle)
        {
            return self.play_menu_cue(MenuCue::IconClick);
        }
        let bytes = self.assets.bytes(handle);
        audio.play_sfx(&bytes);
    }

    pub(crate) fn play_menu_cue(&self, cue: MenuCue) {
        if let (Some(audio), Some(assets)) = (&self.audio, &self.game.retail) {
            audio.play_menu_cue(assets, cue);
        }
    }

    pub fn play_sfx_with_duration_h(&self, handle: AssetHandle<AudioSample>) -> Option<u64> {
        let audio = self.audio.as_ref()?;
        let bytes = self.assets.bytes(handle);
        audio.play_sfx_with_duration(&bytes)
    }

    fn apply_hot_reload(&mut self, dirty: &std::collections::HashSet<u64>) {
        let assets = self.assets.clone();

        for h in dirty {
            self.textures.remove(h);
        }
        self.warm_textures();

        if self.menu_btn_off.touched_by(dirty) {
            if let Err(e) = self.menu_btn_off.reload(&assets) {
                eprintln!("[asset] menu button (off) reload failed: {e:#}");
            }
        }
        if self.menu_btn_on.touched_by(dirty) {
            if let Err(e) = self.menu_btn_on.reload(&assets) {
                eprintln!("[asset] menu button (on) reload failed: {e:#}");
            }
        }

        if self.cursor_atlas.touched_by(dirty) {
            if let Err(e) = self.cursor_atlas.reload(&assets) {
                eprintln!("[asset] cursor atlas reload failed: {e:#}");
            } else {
                self.cursor.set_tracks(&self.cursor_atlas);
            }
        }

        if self.fonts.touched_by(dirty) {
            if let Err(e) = self.fonts.reload(&assets) {
                eprintln!("[asset] font reload failed: {e:#}");
            }
        }

        {
            use crate::generated::assets::menu::music;
            let music_dirty = dirty.contains(&music::DAY_AMBIENT.raw())
                || dirty.contains(&music::NIGHT_AMBIENT.raw());
            if music_dirty {
                self.night = None;
                self.on_day_night_tick();
            }
        }

        if self.surfaces.is_empty() {
            let hash = bulanci_core::assets::hash_path;
            if crate::scene_runtime::HOT_RELOAD_PATHS
                .iter()
                .any(|p| dirty.contains(&hash(p)))
            {
                if let Some(menu) = crate::scene_runtime::load_menu(self) {
                    self.surfaces
                        .set_base(Surface::scene(menu, SurfaceLayer::Base));
                    eprintln!("[scene] booted menu base after pak mount");
                }
            }
        } else {
            let plan = self.surfaces.rebuild_plan(dirty);
            for (idx, name, layer) in plan {
                match crate::scene_runtime::load_scene(self, &name) {
                    Some(s) => {
                        if self.menus.active() && name == crate::scene_runtime::MENU_SCENE_NAME {
                            let (x, y) = self.mouse_logical;
                            s.tick(
                                self.clock.elapsed_ms,
                                bulanci_core::scene::FrameInput {
                                    x,
                                    y,
                                    ..Default::default()
                                },
                            );
                        }
                        self.surfaces.replace_at(idx, Surface::scene(s, layer));
                        eprintln!("[scene] hot-reloaded surface '{name}'");
                    }
                    None => eprintln!("[scene] hot-reload skipped — scene '{name}' missing"),
                }
            }
        }

        eprintln!("[asset] hot-reloaded {} entries this frame", dirty.len());
    }

    pub fn update(&mut self, input: &Input, now: Duration) -> Result<()> {
        let now_ms = now.as_millis() as u64;
        let delta = now.saturating_sub(self.last_time);
        self.last_time = now;
        self.clock.set_elapsed_ms(now_ms);
        let focused = self.focused;
        if let Some(ref audio) = self.audio {
            audio.set_focused(focused);
            audio.update();
        }
        if self.arena_input(input, delta, now_ms)? {
            return Ok(());
        }

        let dirty = self.assets.drain_dirty();
        if !dirty.is_empty() {
            self.apply_hot_reload(&dirty);
        }

        let scene_patches = self.assets.drain_scene_patches();
        if !scene_patches.is_empty() {
            use bulanci_core::scene::PatchOutcome;
            for raw in &scene_patches {
                let bytes = raw.as_bytes();
                let target = bulanci_core::scene::patch::peek_surface(bytes)
                    .unwrap_or_else(|| "<unparseable>".into());
                match self.surfaces.route_patch(bytes) {
                    PatchOutcome::Applied => {
                        eprintln!(
                            "[scene-patch] applied -> '{target}' ({} bytes)",
                            bytes.len()
                        );
                    }
                    PatchOutcome::NotMine => {
                        let stack: Vec<&str> = self.surfaces.iter().map(|s| s.name()).collect();
                        eprintln!(
                            "[scene-patch] no live surface owns '{target}' (stack now: [{}])",
                            stack.join(", "),
                        );
                    }
                    PatchOutcome::Failed => {
                        let doc_path = format!("scenes/{target}.scene.json");
                        let hash = bulanci_core::assets::hash_path(&doc_path);
                        self.assets
                            .mark_dirty(crate::asset::handle::RawHandle(hash));
                        eprintln!(
                            "[scene-patch] '{target}' refused patch — scheduling full rebuild"
                        );
                    }
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        if let Some(name) = crate::asset::web_bridge::take_preview_goto() {
            let now = self.clock.elapsed_ms;
            self.preview_goto(&name, now);
        }

        if input.pointer_cancelled {
            for scene in self.surfaces.iter().filter_map(Surface::as_scene) {
                scene.host().cancel_pointer();
            }
        }
        self.mouse_logical = input.mouse;
        if !input.left_down || input.left_pressed {
            self.wait_for_release = false;
        }
        self.mouse_left_down = !self.wait_for_release && (input.left_down || input.left_pressed);
        let mut total_fires = 0u32;
        const MAX_FIRES_PER_FRAME: u32 = 4096;
        while let Some(slot_id) = self.scheduler.next_due_event(now_ms) {
            self.dispatch_slot(slot_id);
            total_fires += 1;
            if total_fires >= MAX_FIRES_PER_FRAME {
                eprintln!("[scheduler] catch-up cap hit ({MAX_FIRES_PER_FRAME}); snapping forward");
                self.scheduler.snap_all_to(now_ms);
                break;
            }
        }
        if self.exit_at_ms.is_some() {
            self.mouse_left_down = false;
            if self.phase == AppPhase::Menu {
                let idle = Input::default();
                if self.menus.movie_playing() {
                    let movie = self.poll_history_movie(&idle, now_ms);
                    self.apply_movie_event(movie, now_ms);
                }
                self.update_surfaces(&idle, now_ms);
            }
        } else if let Err(e) = self.update_mode(input, now_ms, delta) {
            if self.direct {
                return Err(e);
            }
            eprintln!("Match error {e:#}");
            if self.phase != AppPhase::Menu {
                self.leave_match()?;
            }
            self.menus.show_message(format!("{e:#}"));
        }
        if let Some(audio) = &self.audio {
            audio.set_volume_preview(self.game.retail.as_ref(), self.menus.volume_preview());
        }
        self.cursor.update(
            !self.menus.showing_scores() && (self.menus.active() || self.phase == AppPhase::Menu),
            now_ms,
            self.mouse_logical,
        );
        self.last_frame_ms = now_ms;
        Ok(())
    }

    fn poll_history_movie(&mut self, input: &Input, now_ms: u64) -> Option<MovieEvent> {
        self.menus.update_movie(
            input,
            self.game.retail.as_ref(),
            now_ms,
            self.audio.as_ref().and_then(AudioManager::movie_position),
        )
    }

    fn apply_movie_event(&mut self, movie: Option<MovieEvent>, now_ms: u64) {
        let (Some(event), Some(audio)) = (movie, &self.audio) else {
            return;
        };
        let target = match event {
            MovieEvent::Play(track) => {
                audio.play_movie(&track.samples, track.rate, track.channels);
                70
            }
            MovieEvent::Stop => {
                audio.stop_movie();
                100
            }
        };
        audio.start_bg_fade(AudioFade::linear_percent(target, 1));
        self.scheduler.unpause(SLOT_AUDIO_FADE, now_ms);
    }

    fn update_mode(&mut self, input: &Input, now_ms: u64, delta: Duration) -> Result<()> {
        let before = self.phase;
        if let Some(session) = self.game.session.as_mut() {
            session.age_prediction_errors(delta);
        }
        self.poll_network()?;
        if self.phase != before {
            return Ok(());
        }
        let blocked = self.menus.active();
        if blocked {
            self.update_browser()?;
            let history = self.phase == AppPhase::Menu && self.menus.showing_history();
            let page = self.menus.settings.history_page;
            let mut movie = self.poll_history_movie(input, now_ms);
            if history {
                self.update_surfaces(input, now_ms);
            }
            let volume = (self.menus.settings.music, self.menus.settings.effects);
            let action = self.menus.update_at(input, now_ms);
            if let Some(cue) = self.menus.cue.take() {
                self.play_menu_cue(cue);
            }
            self.menus
                .update_portraits(self.game.retail.as_ref(), self.last_frame_ms, now_ms);
            if volume != (self.menus.settings.music, self.menus.settings.effects) {
                self.set_volumes();
            }
            if history
                && (!self.menus.showing_history() || self.menus.settings.history_page != page)
            {
                if self.menus.settings.history_page != page && !self.direct {
                    self.save_preferences();
                }
                movie = self.menus.stop_history_movie().or(movie);
            }
            if matches!(self.phase, AppPhase::Menu | AppPhase::Connecting)
                && self.menus.active()
                && !history
            {
                if let Some(menu) = self
                    .surfaces
                    .iter()
                    .find(|surface| surface.name() == crate::scene_runtime::MENU_SCENE_NAME)
                    .and_then(Surface::as_scene)
                {
                    menu.host()
                        .set_state("in_lobby", self.menus.showing_lobby());
                    menu.host().tick_background(now_ms).map_err(|error| {
                        anyhow::anyhow!("updating the menu behind a dialog: {error}")
                    })?;
                }
            }
            self.apply_movie_event(movie, now_ms);
            if let Some(action) = action {
                self.perform(action)?;
                return Ok(());
            }
        }
        match self.phase {
            AppPhase::Intro if !blocked => self.update_intro(input, now_ms),
            AppPhase::Menu if !blocked => self.update_surfaces(input, now_ms),
            AppPhase::Menu if !self.menus.active() => {
                self.wait_for_release = std::mem::take(&mut self.mouse_left_down);
                self.update_surfaces(&Input::default(), now_ms);
            }
            AppPhase::Starting { .. } => self.update_match_start(now_ms),
            AppPhase::Playing => self.update_game(input, delta, blocked)?,
            _ => {}
        }
        if !blocked {
            let previous = if self.menus.showing_scores() {
                now_ms
            } else {
                self.last_frame_ms
            };
            self.menus
                .update_portraits(self.game.retail.as_ref(), previous, now_ms);
        }
        Ok(())
    }

    fn update_intro(&mut self, controller: &Input, now_ms: u64) {
        if self.surfaces.top().map(|s| s.name()) != Some("intro") {
            self.enter_menu_from_intro(now_ms);
            return;
        }

        let (mx, my) = controller
            .either_button_press()
            .unwrap_or(self.mouse_logical);
        let input = bulanci_core::scene::FrameInput {
            x: mx,
            y: my,
            pressed: self.mouse_left_down || controller.right_pressed_at.is_some(),
            keys_pressed: controller.scene_keys(false),
            keys_down: controller.scene_keys(true),
            chars: controller
                .text
                .chars()
                .map(|ch| ch.to_string())
                .collect::<Vec<_>>(),
        };

        let (audio, _goto, commands) = match self.surfaces.top() {
            Some(top) => top.tick(now_ms, input),
            None => return,
        };
        for h in audio {
            self.play_sfx_h(AssetHandle::<AudioSample>::new(h));
        }
        for cmd in commands {
            self.on_scene_command(cmd, now_ms);
        }
    }

    pub(crate) fn update_surfaces(&mut self, controller: &Input, now_ms: u64) {
        let n = self.surfaces.len();
        if n == 0 {
            return;
        }
        let (mx, my) = controller.pressed_at.unwrap_or(self.mouse_logical);
        let keys_pressed = controller.scene_keys(false);
        let chars = controller
            .text
            .chars()
            .map(|ch| ch.to_string())
            .collect::<Vec<_>>();

        let mut audio_all: Vec<u64> = Vec::new();
        let mut gotos: Vec<(usize, String)> = Vec::new();
        let mut commands: Vec<bulanci_core::scene::HostCommand> = Vec::new();
        for (i, s) in self.surfaces.iter().enumerate() {
            let is_top = i + 1 == n;
            let menu = s
                .as_scene()
                .filter(|_| s.name() == crate::scene_runtime::MENU_SCENE_NAME);
            if let Some(menu) = menu {
                menu.host()
                    .set_state("in_lobby", self.menus.showing_lobby());
                menu.host()
                    .set_state("reading_history", self.menus.showing_history());
                let starting = matches!(self.phase, AppPhase::Starting { .. });
                menu.host().set_state("starting", starting);
                menu.host()
                    .set_state("closing", starting || self.exit_at_ms.is_some());
                menu.host()
                    .set_state("history_playing", self.menus.movie_playing());
            }
            let input = bulanci_core::scene::FrameInput {
                x: mx,
                y: my,
                pressed: is_top && self.mouse_left_down,
                keys_pressed: if is_top {
                    keys_pressed.clone()
                } else {
                    Vec::new()
                },
                keys_down: if is_top {
                    controller.scene_keys(true)
                } else {
                    Vec::new()
                },
                chars: if is_top { chars.clone() } else { Vec::new() },
            };
            let (audio, goto, cmds) = s.tick(now_ms, input);
            if let Some(menu) = menu {
                let host = menu.host();
                self.menus.update_credits(
                    host.is_state("exit") && !host.is_state("reading_history"),
                    self.last_frame_ms,
                );
            }
            audio_all.extend(audio);
            if let Some(g) = goto {
                gotos.push((i, g));
            }
            commands.extend(cmds);
        }

        for h in audio_all {
            self.play_sfx_h(AssetHandle::<AudioSample>::new(h));
        }
        for cmd in commands {
            self.on_scene_command(cmd, now_ms);
        }
        for (idx, target) in gotos {
            if self.surfaces.name_at(idx) == Some(target.as_str()) {
                continue;
            }
            let layer = self.surfaces.layer_at(idx).unwrap_or(SurfaceLayer::Base);
            match crate::scene_runtime::load_scene(self, &target) {
                Some(s) => {
                    self.surfaces.replace_at(idx, Surface::scene(s, layer));
                    eprintln!("[scene] goto '{target}'");
                }
                None => eprintln!("[scene] goto '{target}' failed — scene missing"),
            }
        }
    }

    fn on_scene_command(&mut self, cmd: bulanci_core::scene::HostCommand, now_ms: u64) {
        use bulanci_core::scene::HostCommand;
        match cmd {
            HostCommand::Connect(addr) => {
                self.menus.connect(addr);
            }
            HostCommand::Exit => self.begin_retail_exit(),
            HostCommand::SaveSetup(route) => self.remember_setup(&route),
            HostCommand::PushScene(name) => {
                if !self
                    .menus
                    .open_at(&name, self.mouse_logical, self.last_frame_ms)
                {
                    self.push_overlay(&name);
                } else {
                    self.remember_setup(&name);
                }
            }
            HostCommand::PopScene => {
                if self.phase == AppPhase::Intro {
                    self.enter_menu_from_intro(now_ms);
                } else if self.menus.showing_history() {
                    self.menus.close();
                } else if self.surfaces.pop_overlay().is_some() {
                    eprintln!("[scene] pop overlay");
                }
            }
        }
    }

    fn remember_setup(&mut self, route: &str) {
        if self.menus.settings.remember_lobby(route) && !self.direct {
            self.save_preferences();
        }
    }

    fn dispatch_slot(&mut self, slot_id: u32) {
        match slot_id {
            SLOT_AUDIO_FADE => self.on_audio_fade_tick(),
            SLOT_DAY_NIGHT => self.on_day_night_tick(),

            _ => {}
        }
    }

    pub(crate) fn on_day_night_tick(&mut self) {
        if self.phase != AppPhase::Menu {
            return;
        }
        let night = is_night(chrono::Local::now().hour());
        if self.night == Some(night) {
            return;
        }
        self.night = Some(night);
        if self.no_main_menu_bg {
            self.scheduler.pause(SLOT_AUDIO_FADE);
            return;
        }

        use crate::generated::assets::menu::music;
        let track: AssetHandle<Mp3> = if !night {
            music::DAY_AMBIENT
        } else {
            music::NIGHT_AMBIENT
        };
        if let Some(audio) = &self.audio {
            let bytes = self.assets.bytes(track);
            audio.play_bg_music_at_percent(&bytes, 70);
            audio.start_bg_fade(AudioFade::linear_percent(100, 1));
            self.scheduler
                .unpause(SLOT_AUDIO_FADE, self.clock.elapsed_ms);
        }
    }

    fn on_audio_fade_tick(&mut self) {
        if let Some(audio) = &self.audio {
            if !audio.step_bg_fade() {
                self.scheduler.pause(SLOT_AUDIO_FADE);
            }
        } else {
            self.scheduler.pause(SLOT_AUDIO_FADE);
        }
    }

    pub(crate) fn begin_retail_exit(&mut self) {
        if self.exit_at_ms.is_some() {
            return;
        }
        let delay_ms = self
            .play_sfx_with_duration_h(crate::generated::assets::menu::sfx::SFX_FORCE_EXIT)
            .unwrap_or(RETAIL_EXIT_FALLBACK_DELAY_MS);
        self.exit_at_ms = Some(self.clock.elapsed_ms.saturating_add(delay_ms));
        self.fade_menu();
    }

    pub(crate) fn fade_menu(&mut self) {
        if let Some(audio) = &self.audio {
            audio.start_bg_fade(AudioFade::linear_percent(70, 1));
            self.scheduler
                .unpause(SLOT_AUDIO_FADE, self.clock.elapsed_ms);
        }
    }
}

const RETAIL_EXIT_FALLBACK_DELAY_MS: u64 = 2_083;

pub(crate) fn register_menu_slots(scheduler: &mut Scheduler, now_ms: u64) {
    scheduler.register(SLOT_DAY_NIGHT, 5_000, true, now_ms);

    scheduler.register(SLOT_AUDIO_FADE, 120, true, now_ms);
    scheduler.pause(SLOT_AUDIO_FADE);
}

fn is_night(hour: u32) -> bool {
    const DAY_START: u32 = 6;
    const NIGHT_START: u32 = 22;
    !(DAY_START..NIGHT_START).contains(&hour)
}

#[test]
fn menu_lighting_changes_at_six_and_twenty_two() {
    assert!(is_night(5));
    assert!(!is_night(6));
    assert!(!is_night(21));
    assert!(is_night(22));
}
