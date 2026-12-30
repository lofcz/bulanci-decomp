#[path = "score_reference.rs"]
mod score_reference;

use super::{Mode, Network, Page};
use crate::app::ClientApp;
use crate::gfx::Canvas;
use crate::gpu::Renderer;
use crate::input::Input;
use crate::options::Options;
use crate::settings::MemoryStore;
use crate::state::AppPhase;
use anyhow::Result;
use image::{GenericImageView, RgbaImage};
use std::path::Path;
use std::time::Duration;
use winit::keyboard::KeyCode;

struct Client {
    app: ClientApp,
    renderer: Renderer,
    input: Input,
}

impl Client {
    const REFERENCE_NOON_MS: u32 = 12 * 60 * 60 * 1000;

    fn new(skip_intro: bool) -> Result<Self> {
        Self::with_seed(skip_intro, Self::REFERENCE_NOON_MS)
    }

    fn with_seed(skip_intro: bool, seed: u32) -> Result<Self> {
        Self::with_display(skip_intro, seed, crate::gpu::ColorDepth::default())
    }

    fn rgb565(skip_intro: bool, seed: u32) -> Result<Self> {
        Self::with_display(skip_intro, seed, crate::gpu::ColorDepth::Rgb565)
    }

    fn with_display(skip_intro: bool, seed: u32, depth: crate::gpu::ColorDepth) -> Result<Self> {
        let mut args = vec!["--seed".into(), seed.to_string()];
        if skip_intro {
            args.push("--skip-intro".into());
        }
        let app = ClientApp::isolated(&Options::reference(args)?)?;
        assert!(app.audio.is_none());
        Ok(Self {
            app,
            renderer: futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?,
            input: Input::default(),
        })
    }

    fn reload_menu(&mut self) -> Result<()> {
        use crate::surface::{Surface, SurfaceLayer};
        self.app.menus.close();
        self.app.menus.settings = crate::settings::load(&*self.app.preferences);
        let scene = crate::scene_runtime::load_menu(&self.app).unwrap();
        self.app
            .surfaces
            .set_base(Surface::scene(scene, SurfaceLayer::Base));
        self.input.mouse = (170., 555.);
        self.frame(16)
    }

    fn frame(&mut self, ms: u64) -> Result<()> {
        let now = Duration::from_millis(self.app.clock.elapsed_ms + ms);
        self.app.update(&self.input, now)?;
        self.input.reset();
        self.input
            .set_touch_mode(crate::window::touch_mode(&self.app));
        assert_ne!(
            self.app.menus.page(),
            Some(Page::Message),
            "{}",
            self.app.menus.message
        );
        Ok(())
    }

    fn advance_until(&mut self, ready: impl Fn(&ClientApp) -> bool) -> Result<()> {
        for _ in 0..100 {
            if ready(&self.app) {
                return Ok(());
            }
            self.frame(250)?;
        }
        anyhow::bail!(
            "Timed out on {:?}, {:?}",
            self.app.phase,
            self.app.menus.page()
        )
    }

    fn key(&mut self, key: KeyCode) -> Result<()> {
        self.input.key(key, true);
        self.frame(20)?;
        self.input.key(key, false);
        self.frame(20)
    }

    fn click(&mut self, x: i32, y: i32) -> Result<()> {
        self.input.mouse = (x as f32, y as f32);
        self.input.button(true);
        self.frame(20)?;
        self.input.button(false);
        self.frame(20)
    }

    fn right_click(&mut self, x: i32, y: i32) -> Result<()> {
        use winit::event::{DeviceId, ElementState, MouseButton, WindowEvent};
        self.input.mouse = (x as f32, y as f32);
        for state in [ElementState::Pressed, ElementState::Released] {
            self.input.handle(
                &WindowEvent::MouseInput {
                    device_id: DeviceId::dummy(),
                    state,
                    button: MouseButton::Right,
                },
                crate::gfx::Rect::viewport(800, 600),
            );
        }
        self.input.mouse = (170., 555.);
        self.frame(20)
    }

    fn capture(&mut self, name: &str) -> Result<RgbaImage> {
        let mut canvas = Canvas::new();
        self.app.draw(&mut canvas);
        self.input.draw_touch(&mut canvas);
        self.renderer.draw(&canvas)?;
        let pixels = self.renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_MENU_CAPTURE_DIR") {
            std::fs::create_dir_all(&dir)?;
            pixels.save(Path::new(&dir).join(format!("client-{name}.png")))?;
        }
        Ok(pixels)
    }

    fn finish_from_pause(&mut self, players: usize) -> Result<()> {
        self.key(KeyCode::Escape)?;
        assert_eq!(self.app.menus.page(), Some(Page::Pause));
        let tick = self.app.game.session.as_ref().unwrap().confirmed().0;
        self.click(495, 317)?;
        self.frame(20)?;
        assert_eq!(self.app.phase, AppPhase::Playing);
        assert!(self.app.game.session.as_ref().unwrap().complete());
        self.advance_until(|app| app.menus.page() == Some(Page::Scores))?;
        let game = self.app.game.session.as_ref().unwrap();
        let data = self
            .app
            .preferences
            .get_bytes(crate::gameplay::LAST_REPLAY)
            .unwrap();
        let replay = bulanci_core::replay::Replay::decode(&data)?;
        let result = replay.verify()?;
        assert_eq!(result.tick, tick + 1);
        assert_eq!((result.tick, result.hash), game.confirmed());
        assert_eq!(result.phase, bulanci_core::lockstep::Phase::Ended);
        assert!(!game.world().round.paused);
        assert!(game.world().round.remaining_seconds > 0);
        assert_eq!(self.app.menus.scores.len(), players);
        let score = self.capture(&format!("early-score-{players}"))?;
        if players == 1 {
            let mut crc = flate2::Crc::new();
            crc.update(score.view(330, 190, 350, 130).to_image().as_raw());
            assert_eq!(crc.sum(), 0x8a70f7c6);
        }
        self.key(KeyCode::Escape)?;
        assert_eq!(self.app.phase, AppPhase::Menu);
        assert_eq!(self.app.menus.lobby().unwrap().local, players);
        self.key(KeyCode::Escape)?;
        assert!(!self.app.menus.active());
        Ok(())
    }

    fn leave(&mut self) -> Result<()> {
        self.key(KeyCode::Escape)?;
        assert_eq!(self.app.menus.page(), Some(Page::Pause));
        self.click(495, 319)?;
        self.frame(20)?;
        assert_eq!(self.app.phase, AppPhase::Menu);
        assert!(!self.app.menus.active());
        assert!(self.app.game.session.is_none());
        Ok(())
    }

    fn watch_history_page(&mut self, page: usize) -> Result<()> {
        self.key(KeyCode::ArrowRight)?;
        assert_eq!(self.app.menus.settings.history_page, page);
        assert_eq!(
            crate::settings::load(&*self.app.preferences).history_page,
            page
        );
        assert!(self.app.menus.movie.is_none());
        let capture = |client: &mut Client, name: &str| -> Result<_> {
            client.input.mouse = (170., 555.);
            for _ in 0..40 {
                client.frame(50)?;
            }
            let frame = client.capture(&format!("history-{page}-{name}"))?;
            Ok((
                frame.view(581, 126, 166, 153).to_image(),
                frame.view(261, 302, 166, 153).to_image(),
            ))
        };
        let posters = capture(self, "posters")?;
        self.input.mouse = (635., 165.);
        self.input.button(true);
        self.input.mouse = (320., 379.);
        self.input.button(false);
        self.frame(20)?;
        let right = capture(self, "right")?;
        assert!(right.0 != posters.0 && right.1 == posters.1);
        self.click(320, 379)?;
        let left = capture(self, "left")?;
        assert!(left.0 == posters.0 && left.1 != posters.1);
        self.click(320, 379)?;
        assert!(self.app.menus.movie.is_none());
        assert!(capture(self, "stopped")? == posters);
        self.click(320, 379)?;
        self.frame(20000)?;
        assert!(self.app.menus.movie.is_none());
        assert!(capture(self, "finished")? == posters);
        self.click(635, 165)?;
        assert!(self.app.menus.movie.is_some());
        Ok(())
    }
}

#[test]
fn fullscreen_saves_skip_unconfirmed_balance_and_key_changes() {
    use super::tests::{click, menus, press};
    use winit::keyboard::KeyCode::*;
    let store = MemoryStore::default();
    let mut menu = menus();
    menu.open("setup/create/1/1/lan");
    let toggle = |menu: &mut super::Menus| {
        let mut input = Input::default();
        input.key(F11, true);
        assert!(menu.handle_display_shortcut(&mut input));
        crate::settings::save(&store, &menu.committed_settings());
        crate::settings::load(&store)
    };
    click(&mut menu, 666, 271);
    press(&mut menu, Minus);
    let saved = toggle(&mut menu);
    assert!(saved.fullscreen);
    assert_eq!((saved.music, saved.effects), (50, 50));
    assert_eq!(menu.settings.music, 51);
    press(&mut menu, Escape);
    click(&mut menu, 290, 230);
    click(&mut menu, 420, 310);
    press(&mut menu, KeyX);
    let saved = toggle(&mut menu);
    assert!(!saved.fullscreen);
    assert_eq!(saved.players(1)[0].keys[4], Space);
    assert_eq!(menu.settings.players(1)[0].keys[4], KeyX);
    click(&mut menu, 490, 366);
    crate::settings::save(&store, &menu.committed_settings());
    assert_eq!(crate::settings::load(&store).players(1)[0].keys[4], KeyX);
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn recovered_controls_show_cancelled_and_saved_bindings_after_restart() -> Result<()> {
    use KeyCode::*;
    let mut client = Client::rgb565(true, Client::REFERENCE_NOON_MS)?;
    let mut saved = serde_json::to_value(super::Settings::default())?;
    saved["profiles"][1]["name"] = "Žofie".into();
    saved["profiles"][1]["keys"][4] = "UnknownFireKey".into();
    saved["profiles"][2]["keys"][4] = "KeyA".into();
    client
        .app
        .preferences
        .set_bytes("GameSettings", &serde_json::to_vec(&saved)?);
    let reopen = |client: &mut Client, name: &str| -> Result<_> {
        client.reload_menu()?;
        client.click(288, 214)?;
        client.click(288, 332)?;
        client.click(294, 530)?;
        assert_eq!(client.app.menus.lobby().unwrap().local, 2);
        assert_eq!(client.app.menus.entries[0].name, "Žofie");
        assert_eq!(client.app.menus.settings.players(2)[1].keys[4], KeyA);
        client.click(290, 230)?;
        client.input.mouse = (170., 555.);
        client.frame(20)?;
        assert_eq!(client.app.menus.page(), Some(Page::Keys(0)));
        let frame = client.capture(name)?;
        let width = frame
            .view(510, 300, 104, 14)
            .pixels()
            .filter(|(_, _, p)| p[1] > 80)
            .map(|(x, _, _)| x + 1)
            .max()
            .unwrap_or_default();
        Ok(width)
    };
    let recovered = reopen(&mut client, "controls-recovered")?;
    assert_eq!(client.app.menus.settings.players(2)[0].keys[4], Numpad0);
    client.click(420, 310)?;
    client.key(KeyZ)?;
    client.key(Escape)?;
    assert_eq!(reopen(&mut client, "controls-cancelled")?, recovered);
    client.click(420, 310)?;
    client.key(KeyZ)?;
    client.click(490, 366)?;
    let rebound = reopen(&mut client, "controls-rebound")?;
    assert_eq!(client.app.menus.settings.players(2)[0].keys[4], KeyZ);
    assert!(rebound > 0 && rebound < recovered);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn saved_training_setup_reopens_in_the_mounted_menu() -> Result<()> {
    let mut client = Client::new(true)?;
    client.reload_menu()?;
    let initial = client.capture("setup-default")?;
    client.click(288, 198)?;
    client.input.mouse = (170., 555.);
    client.frame(16)?;
    let training = client.capture("setup-chosen")?;
    client.click(294, 530)?;
    assert_eq!(client.app.menus.lobby().unwrap().local, 1);
    client.reload_menu()?;
    let restored = client.capture("setup-restored")?;
    let options = |image: &RgbaImage| image.view(250, 278, 172, 87).to_image();
    assert!(options(&initial) != options(&training));
    assert!(options(&training) == options(&restored));
    client.key(KeyCode::Enter)?;
    let lobby = client.app.menus.lobby().unwrap();
    assert_eq!((lobby.total, lobby.local), (1, 1));
    client.reload_menu()?;
    client.click(288, 214)?;
    client.click(288, 332)?;
    client.key(KeyCode::KeyK)?;
    client.reload_menu()?;
    let pair = client.capture("setup-reopened-after-exit-tab")?;
    assert!(options(&pair) != options(&training));
    assert_eq!(client.app.menus.settings.lobby.local, 2);
    client.click(288, 198)?;
    client.click(68, 151)?;
    assert!(client.app.menus.showing_history());
    client.reload_menu()?;
    let after_history = client.capture("setup-reopened-after-history")?;
    assert!(options(&after_history) == options(&training));
    client.key(KeyCode::Enter)?;
    let lobby = client.app.menus.lobby().unwrap();
    assert_eq!((lobby.total, lobby.local), (1, 1));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn setup_tab_traverses_visible_groups_and_the_continue_button_in_both_directions() -> Result<()> {
    use KeyCode::*;
    let mut client = Client::rgb565(true, Client::REFERENCE_NOON_MS)?;
    let button = |frame: RgbaImage| frame.view(270, 516, 82, 25).to_image();
    for (route, groups, total, local) in [
        ("setup/create/1/1/lan", 2, 1, 1),
        ("setup/create/3/3/lan", 3, 3, 3),
        ("setup/create/4/2/lan", 4, 4, 2),
    ] {
        client.app.menus.settings.remember_lobby(route);
        client.app.save_preferences();
        client.reload_menu()?;
        let capture = |client: &mut Client, state: &str| -> Result<_> {
            Ok(button(
                client.capture(&format!("setup-tab-{total}-{state}"))?,
            ))
        };
        let initial = capture(&mut client, "initial")?;
        client.input.key(ShiftRight, true);
        client.key(Tab)?;
        client.input.key(ShiftRight, false);
        let backward = capture(&mut client, "reverse")?;
        assert_ne!(initial, backward);
        client.key(ArrowRight)?;
        assert_eq!(capture(&mut client, "wrapped")?, initial);
        for _ in 1..groups {
            client.key(Tab)?;
        }
        assert_eq!(capture(&mut client, "last-radio")?, initial);
        client.key(Tab)?;
        assert_eq!(capture(&mut client, "forward")?, backward);
        client.input.key(ControlLeft, true);
        client.key(NumpadEnter)?;
        client.input.key(ControlLeft, false);
        assert!(!client.app.menus.active());
        client.key(Enter)?;
        let lobby = client.app.menus.lobby().unwrap();
        assert_eq!((lobby.total, lobby.local), (total, local));
    }
    client.reload_menu()?;
    client.key(KeyK)?;
    let exit = button(client.capture("setup-tab-exit")?);
    client.input.key(ControlRight, true);
    client.key(Enter)?;
    client.input.key(ControlRight, false);
    client.input.key(AltLeft, true);
    client.key(Escape)?;
    client.input.key(AltLeft, false);
    assert!(client.app.exit_at_ms.is_none());
    assert_eq!(button(client.capture("setup-tab-still-exit")?), exit);
    client.key(NumpadEnter)?;
    assert!(client.app.exit_at_ms.is_some());
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn training_and_three_player_button_focus_matches_tab_on_screen() -> Result<()> {
    use super::Target;
    use KeyCode::*;
    let mut client = Client::rgb565(true, Client::REFERENCE_NOON_MS)?;
    for (count, next, x, y) in [(1, Target::Options, 630, 260), (3, Target::Rules, 261, 258)] {
        client
            .app
            .menus
            .open(&format!("setup/create/{count}/{count}/lan"));
        let level = client.app.menus.selected_round().level;
        client.click(290 + (count - 1) * 130, 230)?;
        client.input.mouse = (170., 555.);
        client.key(Escape)?;
        let button = |image: RgbaImage| image.view(x, y, 82, 25).to_image();
        let initial = button(client.capture(&format!("local-{count}-controls"))?);
        client.key(ArrowRight)?;
        let moved = button(client.capture(&format!("local-{count}-right"))?);
        assert_eq!(client.app.menus.focus, Some(next));
        assert_ne!(initial, moved);
        client.key(ArrowLeft)?;
        client.key(Tab)?;
        let tab = button(client.capture(&format!("local-{count}-tab"))?);
        assert_eq!(tab, moved);
        assert_eq!(client.app.menus.selected_round().level, level);
        client.key(Enter)?;
        assert_eq!(
            client.app.menus.page(),
            Some(if count == 1 {
                Page::Settings
            } else {
                Page::Rules
            })
        );
        client.key(Escape)?;
        client.key(Escape)?;
        assert!(!client.app.menus.active());
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn help_sound_shortcut_and_lobby_button_show_the_same_balance() -> Result<()> {
    let mut client = Client::new(true)?;
    client.app.menus.settings.music = 50;
    client.app.menus.settings.effects = 50;
    client.app.menus.open("setup/create/1/1/lan");
    client.input.mouse = (170., 555.);
    client.frame(16)?;
    client.key(KeyCode::F1)?;
    assert_eq!(client.app.menus.page(), Some(Page::Help));
    client.key(KeyCode::Escape)?;
    client.key(KeyCode::F2)?;
    assert_eq!(client.app.menus.page(), Some(Page::Settings));
    client.key(KeyCode::Minus)?;
    client.key(KeyCode::Tab)?;
    assert_eq!(client.app.menus.settings.effects, 49);
    let balance = |frame: &RgbaImage| frame.view(375, 277, 245, 15).to_image();
    let keyboard = balance(&client.capture("lobby-f2-balance")?);
    client.key(KeyCode::Enter)?;
    client.click(666, 271)?;
    let button = balance(&client.capture("lobby-button-balance")?);
    assert_eq!(button, keyboard);
    client.key(KeyCode::Minus)?;
    client.key(KeyCode::Minus)?;
    client.key(KeyCode::Minus)?;
    client.key(KeyCode::Tab)?;
    assert_eq!(client.app.menus.settings.effects, 46);
    assert!(balance(&client.capture("lobby-adjusted-balance")?) != keyboard);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn history_keeps_the_main_menu_dials_live() -> Result<()> {
    use winit::keyboard::KeyCode::*;
    let mut client = Client::new(true)?;
    client.app.night = Some(false);
    client.input.mouse = (170., 555.);
    client.frame(550)?;
    client.key(KeyH)?;
    assert!(client.app.menus.showing_history());
    let start = client.capture("history-switching")?;
    client.frame(550)?;
    let settled = client.capture("history-settled")?;
    assert!(start.view(35, 121, 64, 65).to_image() != settled.view(35, 121, 64, 65).to_image());
    client.click(302, 529)?;
    assert!(client.app.menus.showing_history());
    client.click(69, 66)?;
    assert!(!client.app.menus.active());
    client.frame(550)?;
    let returned = client.capture("history-to-start")?;
    assert!(
        returned.view(280, 105, 15, 32).to_image() != settled.view(280, 105, 15, 32).to_image()
    );
    client.click(68, 151)?;
    assert!(client.app.menus.showing_history());
    client.click(66, 236)?;
    assert!(!client.app.menus.active());
    client.frame(550)?;
    let quit = client.capture("history-to-quit")?;
    assert!(quit.view(270, 516, 82, 25).to_image() != returned.view(270, 516, 82, 25).to_image());
    client.key(Escape)?;
    client.key(KeyH)?;
    client.key(KeyS)?;
    assert!(!client.app.menus.active());
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn splash_keeps_window_keys_and_accepts_a_right_click_without_opening_history() -> Result<()> {
    let mut client = Client::new(false)?;
    client.frame(40)?;
    let initial = client.capture("splash-initial")?;
    for key in [KeyCode::Tab, KeyCode::Enter, KeyCode::NumpadEnter] {
        client.key(key)?;
        assert_eq!(client.app.phase, AppPhase::Intro);
        assert!(client.capture("splash-after-key")? == initial);
    }
    client.right_click(59, 145)?;
    assert_eq!(client.app.phase, AppPhase::Menu);
    assert!(client.capture("splash-skipped")? != initial);
    client.frame(120)?;
    assert!(!client.app.menus.active());
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn history_right_click_toggles_the_film_and_the_last_frame_holds_until_next_poll() -> Result<()> {
    use super::history::Item;
    let mut client = Client::new(true)?;
    client.key(KeyCode::KeyH)?;
    let (page, x, y) = client
        .app
        .menus
        .history
        .iter()
        .enumerate()
        .find_map(|(page, items)| {
            items.iter().find_map(|item| match item {
                Item::Movie(view) if view.movie == 0x13007 => Some((page, view.x, view.y)),
                _ => None,
            })
        })
        .unwrap();
    client.key(KeyCode::Home)?;
    for _ in 0..page {
        client.key(KeyCode::ArrowRight)?;
    }
    let picture = |client: &mut Client, name| -> Result<_> {
        Ok(client
            .capture(name)?
            .view(x as u32, y as u32, 166, 153)
            .to_image())
    };
    client.input.mouse = (170., 555.);
    client.frame(20)?;
    let poster = picture(&mut client, "film-poster")?;
    client.right_click(x + 5, y + 5)?;
    assert!(client.app.menus.movie_playing());
    assert!(picture(&mut client, "film-open")? != poster);
    client.right_click(x + 5, y + 5)?;
    assert!(!client.app.menus.movie_playing());
    assert!(picture(&mut client, "film-stopped")? == poster);
    let delay = 80 - (client.app.clock.elapsed_ms + 20) % 80;
    client.frame(delay)?;
    client.right_click(x + 5, y + 5)?;
    client.frame(13_200)?;
    let last = picture(&mut client, "film-last")?;
    assert!(last != poster);
    client.frame(79)?;
    assert!(picture(&mut client, "film-held")? == last);
    client.frame(1)?;
    assert!(picture(&mut client, "film-return")? == poster);
    assert!(!client.app.menus.movie_playing());
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn true_color_splash_and_start_panel_match_retail_180() -> Result<()> {
    use crate::generated::assets::menu::intro::INTRO_SPLASH;
    let mut client = Client::new(false)?;
    client.app.night = Some(false);
    client.frame(3999)?;
    let splash = client.capture("intro")?;
    assert!(splash.as_raw() == &client.app.texture(INTRO_SPLASH).0.rgba);
    client.input.mouse = (129., 508.);
    client.frame(1)?;
    client.frame(650)?;
    let menu = client.capture("true-color-setup")?;
    let mut crc = flate2::Crc::new();
    crc.update(menu.view(230, 35, 533, 426).to_image().as_raw());
    assert_eq!(crc.sum(), 0x6eee2938);
    client.click(288, 198)?;
    let training = client.capture("true-color-training")?;
    let mut crc = flate2::Crc::new();
    crc.update(training.view(365, 211, 398, 254).to_image().as_raw());
    assert_eq!(crc.sum(), 0x5269b950);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn splash_and_main_menu_controls() -> Result<()> {
    use crate::generated::assets::menu::intro::INTRO_SPLASH;
    let mut client = Client::rgb565(false, Client::REFERENCE_NOON_MS)?;
    client.app.night = Some(false);
    client.frame(3999)?;
    assert_eq!(client.app.phase, AppPhase::Intro);
    let splash = client.capture("intro-565")?;
    let source = client.app.texture(INTRO_SPLASH);
    assert_eq!(splash.as_raw().len(), source.0.rgba.len());
    for (pixel, rgba) in splash.pixels().zip(source.0.rgba.chunks_exact(4)) {
        assert_eq!(
            pixel.0,
            [rgba[0] & 248, rgba[1] & 252, rgba[2] & 248, rgba[3]]
        );
    }
    client.input.mouse = (275., 143.);
    client.frame(1)?;
    assert_eq!(client.app.phase, AppPhase::Menu);
    let initial = client.capture("first-menu")?;
    for frame in 0..12 {
        client.input.mouse = ((25 * frame) as f32, (13 * frame) as f32);
        client.frame(16)?;
    }
    let menu = client.capture("menu-12")?;
    assert!(initial.view(35, 37, 64, 65).to_image() != menu.view(35, 37, 64, 65).to_image());
    assert!(initial.view(35, 205, 64, 65).to_image() == menu.view(35, 205, 64, 65).to_image());
    client.input.mouse = (358., 205.);
    client.frame(16)?;
    let hover = client.capture("radio-hover")?;
    client.input.button(true);
    client.frame(16)?;
    let pressed = client.capture("radio-pressed")?;
    client.input.mouse = (719., 330.);
    client.frame(16)?;
    let drag = client.capture("radio-drag")?;
    client.input.button(false);
    client.frame(16)?;
    let released = client.capture("radio-released")?;
    client.input.mouse = (332., 523.);
    client.frame(16)?;
    let button = client.capture("button-hover")?;
    client.input.button(true);
    client.frame(16)?;
    let down = client.capture("button-pressed")?;
    if let Some(dir) = std::env::var_os("BULANCI_MENU_REFERENCE_DIR") {
        let sequence = [&menu, &hover, &pressed, &drag, &released, &button, &down];
        for (frame, image) in (12..).zip(sequence) {
            let reference = std::fs::read(Path::new(&dir).join(format!("menu-{frame:02}.raw")))?;
            assert_eq!(
                reference.len(),
                image.width() as usize * image.height() as usize * 2
            );
            for ((x, y, pixel), bytes) in image.enumerate_pixels().zip(reference.chunks_exact(2)) {
                let [r, g, b, _] = pixel.0.map(u16::from);
                let rgb565 = (r >> 3) << 11 | (g >> 2) << 5 | (b >> 3);
                assert_eq!(
                    rgb565,
                    u16::from_le_bytes([bytes[0], bytes[1]]),
                    "frame {frame}, ({x}, {y})"
                );
            }
        }
    }
    client.input.mouse = (723., 336.);
    client.input.button(false);
    client.frame(16)?;
    assert!(!client.app.menus.active());
    client.input.mouse = (348., 129.);
    client.frame(16)?;
    client.input.button(true);
    client.frame(16)?;
    client.input.button(false);
    client.frame(16)?;
    let join = client.capture("choose-connection")?;
    let checkbox = |frame: &RgbaImage| frame.view(280, 190, 15, 15).to_image();
    assert!(checkbox(&hover) != checkbox(&pressed));
    assert!(checkbox(&pressed) == checkbox(&drag));
    assert!(checkbox(&drag) != checkbox(&released));
    assert!(button.view(270, 516, 82, 25).to_image() != down.view(270, 516, 82, 25).to_image());
    assert!(initial.view(378, 520, 66, 15).to_image() == menu.view(378, 520, 66, 15).to_image());
    assert!(join.view(280, 308, 15, 15).to_image() == menu.view(280, 308, 15, 15).to_image());
    client.input.mouse = (728., 319.);
    let poem_rows = |client: &Client| {
        use bulanci_core::scene::{NodeKind, TextAnchor};
        client
            .app
            .surfaces
            .base()
            .unwrap()
            .draw_list()
            .into_iter()
            .filter(|item| {
                matches!(
                    item.kind,
                    NodeKind::Text {
                        anchor: TextAnchor::Poem,
                        ..
                    }
                )
            })
            .map(|item| item.world.y as i32)
            .collect::<Vec<_>>()
    };
    client.frame(7119 - client.app.clock.elapsed_ms)?;
    assert!(poem_rows(&client).is_empty());
    client.frame(1)?;
    assert_eq!(poem_rows(&client), [549]);
    client.frame(25 * 120)?;
    assert_eq!(poem_rows(&client), [524, 538]);
    let title_ink = |frame: &RgbaImage, top: u32| {
        let [r, g, b, _] = frame[(110, top + 2)].0;
        [r & 248, g & 252, b & 248]
    };
    let entering = client.capture("poem-enter")?;
    assert_eq!(title_ink(&entering, 524), [112, 112, 112]);
    client.frame(80 * 120)?;
    let middle = client.capture("poem-middle")?;
    assert_eq!(title_ink(&middle, 444), [176, 176, 176]);
    let title = middle.view(10, 444, 205, 13);
    assert_eq!(title.pixels().filter(|(_, _, p)| p[1] == 176).count(), 93);
    client.frame(50 * 120)?;
    let leaving = client.capture("poem-leave")?;
    assert_eq!(title_ink(&leaving, 394), [64, 68, 64]);
    client.app = ClientApp::isolated(&Options::reference([])?)?;
    client.input.mouse = (290., 529.);
    client.input.button(true);
    client.frame(20)?;
    client.frame(20)?;
    client.input.button(false);
    client.frame(20)?;
    assert_eq!(client.app.phase, AppPhase::Menu);
    assert!(!client.app.menus.active());
    client.input.button(true);
    client.input.button(false);
    client.frame(20)?;
    client.frame(20)?;
    assert_eq!(client.app.menus.lobby().unwrap().network, Network::Local);
    client.capture("quick-click")?;
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn native_lan_prompt_accepts_typing_and_opens_discovery_while_empty() -> Result<()> {
    use KeyCode::*;
    let mut client = Client::new(true)?;
    client.frame(0)?;
    client.click(287, 130)?;
    client.click(288, 315)?;
    client.click(304, 529)?;
    client.input.mouse = (226., 118.);
    client.frame(600)?;
    assert!(matches!(client.app.menus.page(), Some(Page::LanAddress(_))));
    assert_eq!(client.app.menus.text_input_mode(), Some("url"));
    let initial = client.capture("lan-address")?;
    client.frame(420)?;
    let hidden = client.capture("lan-address-blink")?;
    for y in 290..313 {
        for x in 320..592 {
            assert_eq!(
                initial[(x, y)] != hidden[(x, y)],
                (324..329).contains(&x) && (307..309).contains(&y),
                "LAN address caret at ({x}, {y})"
            );
        }
    }
    client.input.text = "127.0.0.1".into();
    client.frame(16)?;
    let filled = client.capture("lan-direct")?;
    assert!(initial.view(325, 293, 51, 13).to_image() != filled.view(325, 293, 51, 13).to_image());
    client.click(495, 345)?;
    assert!(!client.app.menus.active());
    client.click(304, 529)?;
    client.input.mouse = (226., 118.);
    client.frame(16)?;
    assert!(client.app.menus.lan_query.is_empty());
    let mut enter = Input::default();
    enter.key(Enter, true);
    client.app.menus.update(&enter);
    assert!(client.app.menus.browsing_lan());
    let empty = client.capture("lan-discovery")?;
    let mut room = super::LanGame {
        instance: [1; 16],
        address: ([127, 0, 0, 1], 4000).into(),
        name: "Aréna".into(),
        players: 2,
        capacity: 4,
    };
    client.app.menus.set_lan_games(vec![room.clone()]);
    let found = client.capture("lan-selected")?;
    let connect = |frame: &RgbaImage| frame.view(383, 378, 82, 25).to_image();
    assert!(connect(&empty) != connect(&found));
    assert!(empty.view(323, 231, 275, 15).to_image() != found.view(323, 231, 275, 15).to_image());
    client.app.menus.update(&enter);
    assert_eq!(client.app.menus.settings.lan_address, "127.0.0.1:4000");
    assert_eq!(client.app.menus.lobby().unwrap().local, 1);
    let player = client.capture("lan-player")?;
    assert!(player.view(264, 103, 76, 75).to_image() != found.view(264, 103, 76, 75).to_image());
    client.app.menus.set_lan_games(Vec::new());
    let unavailable = client.capture("lan-player-unavailable")?;
    let join = |frame: &RgbaImage| frame.view(270, 516, 82, 25).to_image();
    let notice = |frame: &RgbaImage| frame.view(270, 495, 460, 18).to_image();
    assert!(join(&player) != join(&unavailable));
    assert!(notice(&player) != notice(&unavailable));
    room.address = "[fe80::a%3]:4000".parse()?;
    client.app.menus.set_lan_games(vec![room]);
    let rebound = client.capture("lan-player-rebound")?;
    assert!(join(&player) == join(&rebound));
    assert!(notice(&player) == notice(&rebound));
    let address = |frame: &RgbaImage| frame.view(260, 323, 387, 24).to_image();
    assert!(address(&player) != address(&rebound));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn player_names_use_their_own_centered_caret_and_bitmap_width() -> Result<()> {
    use KeyCode::*;
    let mut client = Client::new(true)?;
    client.frame(0)?;
    client.click(304, 529)?;
    client.click(297, 201)?;
    client.input.mouse = (226., 118.);
    client.frame(600)?;
    let insert = client.capture("name-insert")?;
    client.frame(420)?;
    let hidden = client.capture("name-blink")?;
    client.key(ArrowLeft)?;
    client.key(Insert)?;
    let overwrite = client.capture("name-overwrite")?;
    for y in 188..211 {
        for x in 252..352 {
            assert_eq!(
                insert[(x, y)] != hidden[(x, y)],
                (313..318).contains(&x) && (205..207).contains(&y),
                "name insertion caret at ({x}, {y})"
            );
            assert_eq!(
                overwrite[(x, y)] != hidden[(x, y)],
                (307..314).contains(&x) && (192..207).contains(&y),
                "name overwrite caret at ({x}, {y})"
            );
        }
    }
    client.click(419, 199)?;
    client.input.text = "ABCDEFGHIJ".into();
    client.input.mouse = (226., 118.);
    client.frame(32)?;
    let full = client.capture("name-full")?;
    client.input.text = "KLMN".into();
    client.frame(16)?;
    let overflow = client.capture("name-overflow")?;
    assert_eq!(client.app.menus.entries[1].name, "UzlíkABCDEFGHIJ");
    let field = |frame: &RgbaImage| frame.view(382, 188, 100, 23).to_image();
    assert!(field(&full) == field(&overflow));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn numeric_limit_renders_insertion_and_overwrite_carets() -> Result<()> {
    use KeyCode::*;
    let mut client = Client::new(true)?;
    client.frame(0)?;
    client.click(304, 529)?;
    client.click(304, 270)?;
    client.click(586, 318)?;
    client.input.mouse = (225., 120.);
    client.frame(600)?;
    let insert = client.capture("limit-insert")?;
    client.frame(420)?;
    let hidden = client.capture("limit-blink")?;
    client.key(ArrowLeft)?;
    client.key(Insert)?;
    let overwrite = client.capture("limit-overwrite")?;
    for y in 311..334 {
        for x in 565..623 {
            assert_eq!(
                insert[(x, y)] != hidden[(x, y)],
                (585..590).contains(&x) && (328..330).contains(&y),
                "insertion caret at ({x}, {y})"
            );
            assert_eq!(
                overwrite[(x, y)] != hidden[(x, y)],
                (579..586).contains(&x) && (315..330).contains(&y),
                "overwrite caret at ({x}, {y})"
            );
        }
    }
    client.key(Home)?;
    client.key(Delete)?;
    client.key(Delete)?;
    let invalid = client.capture("limit-invalid")?;
    client.key(Enter)?;
    assert_eq!(client.app.menus.page(), Some(Page::Rules));
    client.input.text = "42".into();
    client.frame(16)?;
    let valid = client.capture("limit-valid")?;
    let ok = |frame: &RgbaImage| frame.view(390, 364, 82, 25).to_image();
    assert!(ok(&invalid) != ok(&valid));
    assert!(ok(&valid) == ok(&insert));
    client.key(Enter)?;
    assert_eq!(client.app.menus.selected_round().limit(), 42);
    assert_ne!(client.app.menus.page(), Some(Page::Rules));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn resuming_restores_the_portrait_before_the_next_timer_tick() -> Result<()> {
    use KeyCode::*;
    let mut client = Client::rgb565(true, Client::REFERENCE_NOON_MS)?;
    assert!(client.app.menus.open("setup/create/1/1/lan"));
    client.frame(20)?;
    client.key(Home)?;
    client.key(Enter)?;
    client.advance_until(|app| app.game.session.as_ref().unwrap().countdown().is_none())?;
    let elapsed = |app: &ClientApp| app.game.session.as_ref().unwrap().level().unwrap().now_ms;
    let right = client.app.menus.settings.players(1)[0].keys[1];
    client.input.key(right, true);
    for _ in 0..100 {
        if elapsed(&client.app) >= 983 {
            break;
        }
        client.frame(10)?;
    }
    assert_eq!(elapsed(&client.app), 983);
    let game = client.app.game.session.as_ref().unwrap();
    assert!(game.world().players[0].previous_input.right);
    let seconds = game.world().round.remaining_seconds;
    let panel = client
        .app
        .game
        .retail
        .as_ref()
        .unwrap()
        .texture(0x10075, 0)
        .unwrap();
    let top = 600 - panel.height();
    let timer = |image: &RgbaImage| image.view(358, top + 45, 86, 50).to_image();
    let portrait = |image: &RgbaImage| image.view(18, top + 41, 32, 32).to_image();
    let playing = client.capture("resume-playing")?;
    client.key(Escape)?;
    assert_eq!(client.app.menus.page(), Some(Page::Pause));
    client.frame(250)?;
    let paused = client.capture("resume-paused")?;
    assert!(portrait(&paused) != portrait(&playing));
    client.input.key(Escape, true);
    client.frame(20)?;
    assert!(!client.app.menus.active());
    let resumed = client.capture("resume-return")?;
    assert!(portrait(&resumed) == portrait(&playing));
    assert!(timer(&resumed) == timer(&playing));
    assert_eq!(elapsed(&client.app), 983);
    let game = client.app.game.session.as_ref().unwrap();
    assert!(game.world().players[0].previous_input.right);
    client.input.key(Escape, false);
    client.frame(17)?;
    let game = client.app.game.session.as_ref().unwrap();
    assert_eq!(game.world().round.remaining_seconds, seconds - 1);
    assert!(timer(&client.capture("resume-next-tick")?) != timer(&resumed));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn the_paused_portrait_shows_and_expires_a_bonus_completed_before_escape_in_one_frame() -> Result<()>
{
    use KeyCode::*;
    let mut client = Client::new(true)?;
    assert!(client.app.menus.open("setup/create/2/2/lan"));
    client.frame(20)?;
    client.key(Enter)?;
    client.advance_until(|app| app.game.session.as_ref().unwrap().countdown().is_none())?;
    let panel = client
        .app
        .game
        .retail
        .as_ref()
        .unwrap()
        .texture(0x10075, 0)
        .unwrap();
    let icon = |frame: &RgbaImage| {
        frame
            .view(12 + 6 + 25, frame.height() - panel.height() + 41, 11, 14)
            .to_image()
    };
    for key in [F5, F8, F8, F6, Escape, F7] {
        client.input.key(key, true);
        client.input.key(key, false);
    }
    client.frame(17)?;
    assert_eq!(client.app.menus.page(), Some(Page::Pause));
    let before = icon(&client.capture("pause-bonus-before")?);
    let frozen = client.app.game.session.as_ref().unwrap().world().tick;
    for _ in 0..2 {
        client.frame(200)?;
    }
    assert!(client.app.game.session.as_ref().unwrap().world().players[0].invisible);
    let active = icon(&client.capture("pause-bonus-active")?);
    assert!(before != active);
    client.advance_until(|app| !app.game.session.as_ref().unwrap().world().players[0].invisible)?;
    assert_eq!(client.app.menus.page(), Some(Page::Pause));
    assert_eq!(
        client.app.game.session.as_ref().unwrap().world().tick,
        frozen
    );
    assert!(before == icon(&client.capture("pause-bonus-expired")?));
    client.key(Escape)?;
    assert!(!client.app.menus.active());
    assert!(!client.app.game.session.as_ref().unwrap().world().players[0].invisible);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn ending_a_shared_keyboard_round_from_pause_still_records_the_score() -> Result<()> {
    for players in [2, 3] {
        let mut client = Client::new(true)?;
        assert!(client
            .app
            .menus
            .open(&format!("setup/create/{players}/{players}/lan")));
        client.frame(20)?;
        client.key(KeyCode::Enter)?;
        client.advance_until(|app| app.game.session.as_ref().unwrap().countdown().is_none())?;
        client.frame(155)?;
        client.finish_from_pause(players)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn first_load_dialog_and_progress_match_retail_180() -> Result<()> {
    use bulanci_core::levels::{preface, STOCK_LEVELS};
    let mut client = Client::new(true)?;
    let assets = client.app.game.retail.as_ref().unwrap();
    let mut observed = Vec::new();
    for (map, pixels, expected) in [
        (STOCK_LEVELS[0], 34, 0x8e060107u32),
        (STOCK_LEVELS[3], 7, 0xaef9aaf0),
        (STOCK_LEVELS[5], 23, 0x7c1ae055),
    ] {
        let mut canvas = Canvas::new();
        crate::arena::draw_loading(&mut canvas, assets, None, preface(map)?, 0);
        client
            .app
            .menus
            .draw_loading_progress(&mut canvas, &client.app.fonts, pixels, 208);
        client.renderer.draw(&canvas)?;
        let image = client.renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_MENU_CAPTURE_DIR") {
            std::fs::create_dir_all(&dir)?;
            image.save(Path::new(&dir).join(format!("client-loading-{map}.png")))?;
        }
        let mut crc = flate2::Crc::new();
        crc.update(image.as_raw());
        observed.push((crc.sum(), expected));
    }
    for (actual, expected) in observed {
        assert_eq!(actual, expected);
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn landscape_touch_can_pause_the_countdown_and_hold_controls_through_the_first_tick() -> Result<()>
{
    use crate::gfx::{Rect, HEIGHT, WIDTH};
    use bulanci_core::{FrameInputs, GameEvent};
    use winit::event::TouchPhase::*;

    let mut client = Client::rgb565(true, Client::REFERENCE_NOON_MS)?;
    assert!(client.app.menus.open("setup/create/1/1/lan"));
    client.frame(20)?;
    client.key(KeyCode::Home)?;
    client.key(KeyCode::Enter)?;
    let AppPhase::Starting { play_at } = client.app.phase else {
        anyhow::bail!("missing transition to training");
    };
    client.frame(play_at - client.app.clock.elapsed_ms)?;
    let viewport = Rect::viewport(2160, 1080);
    let touch = |client: &mut Client, id, phase, x: f32, y: f32| {
        let point = (
            viewport.x + x * viewport.width / WIDTH as f32,
            viewport.y + y * viewport.height / HEIGHT as f32,
        );
        client.input.touch(id, phase, point, viewport);
    };
    let tap = |client: &mut Client, x, y| -> Result<()> {
        touch(client, 3, Started, x, y);
        client.frame(0)?;
        touch(client, 3, Ended, x, y);
        client.frame(0)
    };
    tap(&mut client, 748., 48.)?;
    assert_eq!(client.app.menus.page(), Some(Page::Pause));
    client.capture("touch-countdown-paused")?;
    tap(&mut client, 305., 316.)?;
    assert!(!client.app.menus.active());
    for _ in 0..19 {
        client.frame(250)?;
    }
    let ready = client.capture("touch-countdown-ready")?;
    touch(&mut client, 1, Started, 155., 392.);
    touch(&mut client, 2, Started, 703., 393.);
    client.frame(234)?;
    let game = client.app.game.session.as_ref().unwrap();
    assert_eq!(game.countdown(), Some(4));
    assert_eq!(game.world().tick, 0);
    assert_eq!(
        game.world().players[0].previous_input,
        FrameInputs::default()
    );
    let held = client.capture("touch-countdown-held")?;
    for (x, y) in [(55, 342), (653, 343)] {
        assert!(held.view(x, y, 100, 100).to_image() != ready.view(x, y, 100, 100).to_image());
    }
    assert!(held.view(517, 537, 280, 60).to_image() == ready.view(517, 537, 280, 60).to_image());
    client.frame(17)?;
    let game = client.app.game.session.as_ref().unwrap();
    assert_eq!(game.world().tick, 1);
    let player = &game.world().players[0];
    assert!(player.walking && player.previous_input.right && player.previous_input.shoot);
    assert!(game
        .world()
        .events
        .iter()
        .any(|event| matches!(event, GameEvent::Fired { player: 0, .. })));
    client.capture("touch-first-tick")?;
    tap(&mut client, 748., 48.)?;
    touch(&mut client, 1, Ended, 155., 392.);
    touch(&mut client, 2, Ended, 703., 393.);
    client.frame(20)?;
    assert_eq!(client.app.menus.page(), Some(Page::Pause));
    tap(&mut client, 305., 316.)?;
    client.frame(17)?;
    let game = client.app.game.session.as_mut().unwrap();
    let player = &game.world().players[0];
    assert!(!player.walking);
    assert_eq!(player.previous_input, FrameInputs::default());
    let replay = game.take_recording().unwrap();
    assert_eq!(replay.verify()?.hash, game.confirmed().1);
    client.capture("touch-resumed")?;
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn training_countdown_matches_each_signal_in_retail_180() -> Result<()> {
    let mut client = Client::new(true)?;
    client.app.menus.open("setup/create/1/1/lan");
    client.frame(20)?;
    client.key(KeyCode::Home)?;
    client.key(KeyCode::Enter)?;
    let AppPhase::Starting { play_at } = client.app.phase else {
        anyhow::bail!("missing transition from lobby to training");
    };
    let duration = crate::audio::MenuCue::Play
        .duration_ms(client.app.game.retail.as_ref().unwrap())
        .unwrap();
    assert_eq!(
        Duration::from_millis(duration),
        bulanci_core::transport::MATCH_START_CUE
    );
    let initial = client.app.game.session.as_ref().unwrap().confirmed();
    client.key(KeyCode::F1)?;
    client.key(KeyCode::Escape)?;
    assert!(!client.app.menus.active());
    client.frame(play_at - 1 - client.app.clock.elapsed_ms)?;
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        initial
    );
    assert_eq!(client.app.phase, AppPhase::Starting { play_at });
    let background = client.capture("training-transition")?;
    client.frame(1)?;
    assert_eq!(client.app.phase, AppPhase::Playing);
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        initial
    );
    let preface = client.capture("training-preface")?;
    client.frame(0)?;
    let loading = client.capture("training-first-load")?;
    for _ in 0..client
        .app
        .game
        .session
        .as_ref()
        .unwrap()
        .level()
        .unwrap()
        .views
        .len()
    {
        client.frame(0)?;
    }
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        initial
    );
    let loaded = client.capture("training-prepared")?;
    assert!(preface == loaded);
    assert!(
        loading.view(275, 262, 250, 75).to_image() != loaded.view(275, 262, 250, 75).to_image()
    );
    let signals = [0x7961bed5, 0xb51279e2, 0x49509d12, 0x5b73c0b1, 0x259f2e58];
    for (lights, expected) in signals.into_iter().enumerate() {
        let shown = client.app.game.session.as_ref().unwrap().countdown();
        assert_eq!(shown, Some(lights as u8));
        let image = client.capture(&format!("training-signal-{lights}"))?;
        assert_ne!(background.get_pixel(5, 540), image.get_pixel(5, 540));
        let mut crc = flate2::Crc::new();
        crc.update(image.as_raw());
        assert_eq!(crc.sum(), expected);
        for _ in 0..4 {
            client.frame(250)?;
        }
    }
    assert!(client
        .app
        .game
        .session
        .as_ref()
        .unwrap()
        .countdown()
        .is_none());
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn play_pause_score_and_watch_the_recorded_match() -> Result<()> {
    use KeyCode::*;
    let mut client = Client::new(true)?;
    assert_eq!(client.app.phase, AppPhase::Menu);
    client.input.mouse = (150., 300.);
    client.frame(0)?;
    for _ in 0..58 {
        client.frame(5)?;
    }
    let has_trail = |image: &RgbaImage| {
        (285..320).any(|y| {
            (130..175).any(|x| {
                let [r, g, _, _] = image[(x, y)].0;
                r.saturating_sub(g) > 60
            })
        })
    };
    client.input.mouse = (721., 519.);
    client.frame(5)?;
    assert!(!has_trail(&client.capture("cursor-start")?));
    client.frame(5)?;
    assert!(has_trail(&client.capture("cursor-follow")?));
    client.frame(600)?;
    assert!(has_trail(&client.capture("cursor-slow-frame")?));
    for _ in 0..30 {
        client.frame(10)?;
    }
    client.app.night = Some(false);
    let main = client.capture("main")?;
    assert!(!has_trail(&main));
    client.app.night = Some(true);
    let night = client.capture("night")?;
    assert!(night[(690, 50)][0] > main[(690, 50)][0]);
    client.key(KeyH)?;
    assert_eq!(client.app.menus.page(), Some(Page::History));
    client.key(Home)?;
    let history = client.capture("history")?;
    assert!(night != history);
    assert_eq!(history[(690, 50)], night[(690, 50)]);
    client.app.night = Some(false);
    client.input.mouse = (170., 555.);
    client.frame(240)?;
    let daylight = client.capture("history-day")?;
    assert_eq!(daylight[(690, 50)], main[(690, 50)]);
    let rgb565 = |x, y| {
        let [r, g, b, _] = daylight[(x, y)].0;
        [r & 248, g & 252, b & 248]
    };
    assert_eq!(rgb565(281, 67), [128, 132, 128]);
    assert_eq!(rgb565(289, 67), [152, 152, 152]);
    client.watch_history_page(1)?;
    client.watch_history_page(2)?;
    client.key(Escape)?;
    assert!(client.app.menus.movie.is_none());
    client.key(F2)?;
    assert_eq!(client.app.menus.page(), Some(Page::Settings));
    client.capture("settings")?;
    client.key(Escape)?;
    client.key(F1)?;
    assert_eq!(client.app.menus.page(), Some(Page::Help));
    client.capture("help")?;
    client.key(Escape)?;

    client.click(290, 195)?;
    client.click(300, 526)?;
    assert_eq!(client.app.menus.lobby().unwrap().local, 1);
    client.key(Home)?;
    client.capture("training")?;
    client.key(Enter)?;
    client.advance_until(|app| app.phase == AppPhase::Playing)?;
    assert_eq!(client.app.phase, AppPhase::Playing);
    assert!(
        client
            .app
            .game
            .session
            .as_ref()
            .unwrap()
            .world()
            .round
            .rules
            .training
    );
    let loading = client.capture("loading")?;
    client.advance_until(|app| app.game.session.as_ref().unwrap().countdown().is_none())?;
    client.frame(150)?;
    assert!(client.capture("training-active")? != loading);
    client.finish_from_pause(1)?;

    client.click(290, 213)?;
    client.click(290, 331)?;
    client.click(300, 526)?;
    let lobby = client.app.menus.lobby().unwrap();
    assert_eq!((lobby.network, lobby.local), (Network::Local, 2));
    client.click(281, 266)?;
    client.click(383, 265)?;
    client.click(584, 322)?;
    client.key(Backspace)?;
    client.key(Backspace)?;
    client.input.text = "0".into();
    client.frame(20)?;
    client.key(Enter)?;
    assert_eq!(client.app.menus.selected_round().mode, Mode::Time);
    assert_eq!(client.app.menus.selected_round().limit(), 10);
    assert_eq!(
        client.app.menus.settings.limit(),
        bulanci_core::RoundRules::training().limit
    );
    client.capture("local")?;
    client.key(Enter)?;
    assert_eq!(client.app.menus.page(), Some(Page::Rules));
    client.key(Escape)?;
    client.click(300, 526)?;
    client.advance_until(|app| app.phase == AppPhase::Playing)?;
    assert_eq!(client.app.phase, AppPhase::Playing);
    assert_eq!(client.app.menus.settings.mode, Mode::Time);
    assert_eq!(client.app.menus.settings.limit(), 10);
    client.advance_until(|app| app.game.session.as_ref().unwrap().countdown().is_none())?;
    let shoot = client.app.menus.settings.players(2)[0].keys[4];
    client.key(shoot)?;
    let playing = client.capture("playing")?;
    client.key(Escape)?;
    let paused = client.app.game.session.as_ref().unwrap().confirmed();
    assert!(client.capture("paused")? != playing);
    client.frame(250)?;
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        paused
    );
    client.key(Enter)?;
    assert!(!client.app.menus.active());
    client.advance_until(|app| app.menus.page() == Some(Page::Scores))?;
    assert_eq!(client.app.menus.scores.len(), 2);
    assert!(client.app.game.replay_available());
    assert!(client
        .app
        .preferences
        .get_bytes(crate::gameplay::LAST_REPLAY)
        .is_some());
    let title = client.capture("result-title")?;
    client.frame(5000)?;
    assert!(title != client.capture("result")?);
    let level = client.app.menus.settings.level;
    client.key(Enter)?;
    assert_eq!(client.app.phase, AppPhase::Menu);
    let lobby = client.app.menus.lobby().unwrap();
    assert_eq!((lobby.network, lobby.local), (Network::Local, 2));
    assert_eq!(client.app.menus.settings.level, level);
    client.capture("local-return")?;
    client.key(Enter)?;
    client.advance_until(|app| app.menus.page() == Some(Page::Scores))?;
    let result = client.app.game.session.as_ref().unwrap().confirmed();
    client.click(489, 554)?;
    assert!(client.app.game.session.as_ref().unwrap().playback_active());
    client.key(Space)?;
    client.capture("replay-paused")?;
    client.key(ArrowRight)?;
    client.key(Space)?;
    client.advance_until(|app| app.game.session.as_ref().unwrap().complete())?;
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        result
    );
    client.capture("replay-ended")?;
    client.leave()?;
    client.capture("return")?;
    client.key(KeyR)?;
    assert_eq!(client.app.menus.page(), Some(Page::Replay));
    client.capture("replay-confirm")?;
    client.key(Enter)?;
    assert!(client.app.game.session.as_ref().unwrap().playback_active());
    client.leave()?;

    client.click(291, 247)?;
    client.click(291, 432)?;
    client.click(300, 526)?;
    let host = client.app.menus.lobby().unwrap();
    assert_eq!(
        (host.network, host.total, host.local),
        (Network::Internet, 4, 2)
    );
    assert!(!host.join);
    client.capture("host")?;
    client.key(Escape)?;
    client.click(291, 127)?;
    client.click(291, 432)?;
    client.click(300, 526)?;
    let join = client.app.menus.lobby().unwrap();
    assert_eq!(join.network, Network::Internet);
    assert!(join.join);
    client.capture("join")?;
    client.key(Escape)?;
    let opened = client.app.clock.elapsed_ms;
    client.key(Escape)?;
    assert!(!client.app.menus.active());
    client.input.mouse = (215., 491.);
    client.frame(16)?;
    let exit = client.capture("exit")?;
    let brightest = |frame: &RgbaImage, x, y, w, h| {
        frame
            .view(x, y, w, h)
            .pixels()
            .map(|(_, _, pixel)| pixel[1])
            .max()
            .unwrap()
    };
    let upper = |frame: &RgbaImage| brightest(frame, 415, 46, 122, 13);
    let lower = |frame: &RgbaImage| brightest(frame, 534, 306, 95, 11);
    client.frame(opened + 1700 - client.app.clock.elapsed_ms)?;
    let running = client.capture("exit-running")?;
    assert!(upper(&running) < upper(&exit));
    assert!(lower(&running) > lower(&exit));
    client.frame(2100)?;
    assert!(lower(&client.capture("exit-lower-loop")?) == lower(&exit));
    client.frame(673)?;
    assert!(upper(&client.capture("exit-upper-loop")?) == upper(&exit));
    client.click(400, 530)?;
    client.input.mouse = (215., 491.);
    let scratch_flash_ms = 100;
    client.frame(scratch_flash_ms + 20)?;
    let button = |frame: &RgbaImage| frame.view(270, 516, 82, 25).to_image();
    assert!(button(&exit) == button(&client.capture("exit-blank")?));
    client.click(67, 69)?;
    assert!(client.app.exit_at_ms.is_none());
    assert!(button(&exit) != button(&client.capture("cancel-exit")?));
    client.key(KeyK)?;
    let reopened = client.capture("exit-reopened")?;
    assert!(upper(&reopened) == upper(&exit));
    assert!(lower(&reopened) == lower(&exit));
    client.key(Tab)?;
    assert!(client.app.exit_at_ms.is_none());
    client.key(Enter)?;
    assert!(client.app.exit_at_ms.unwrap() > client.app.clock.elapsed_ms);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn quit_keeps_the_cursor_and_credits_live_until_the_sound_ends() -> Result<()> {
    let mut client = Client::new(true)?;
    client.frame(320)?;
    client.click(59, 235)?;
    client.frame(680)?;
    client.click(302, 528)?;
    let closing = client.app.clock.elapsed_ms;
    let deadline = client.app.exit_at_ms.unwrap();
    assert_eq!(deadline - closing, 2083);

    let rgb565 = |frame: &RgbaImage, x, y| {
        let [r, g, b, _] = frame[(x, y)].0.map(u16::from);
        (r >> 3) << 11 | (g >> 2) << 5 | (b >> 3)
    };
    let credits = |frame: &RgbaImage| [rgb565(frame, 416, 50), rgb565(frame, 534, 309)];
    let start = client.capture("quit-start")?;
    assert_eq!(credits(&start), [0xdefb, 0x8430]);
    let crosshair = rgb565(&start, 355, 528);
    for (dial, y) in [("start", 65), ("history", 145)] {
        client.click(59, y)?;
        let frame = client.capture(&format!("quit-over-{dial}"))?;
        assert_eq!(rgb565(&frame, 355, y as u32), crosshair);
        assert_ne!(rgb565(&frame, 355, 528), crosshair);
        assert!(!client.app.menus.active());
    }
    client.frame(closing + 970 - client.app.clock.elapsed_ms)?;
    assert_eq!(credits(&client.capture("quit-flash")?), [0xd69a, 0xc638]);
    client.input.mouse = (170., 555.);
    client.frame(deadline - client.app.clock.elapsed_ms)?;
    let end = client.capture("quit-finished")?;
    assert_eq!(credits(&end), [0xbdd7, 0x8430]);
    assert_eq!(rgb565(&end, 355, 555), crosshair);
    assert_eq!(client.app.exit_at_ms, Some(client.app.clock.elapsed_ms));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn alt_x_keeps_the_history_movie_running_until_the_quit_sound_ends() -> Result<()> {
    let mut client = Client::new(true)?;
    client.key(KeyCode::KeyH)?;
    client.key(KeyCode::ArrowRight)?;
    let picture = |client: &mut Client, name| -> Result<_> {
        Ok(client.capture(name)?.view(581, 126, 166, 153).to_image())
    };
    client.input.mouse = (170., 555.);
    client.frame(120)?;
    let poster = picture(&mut client, "quit-movie-poster")?;
    client.right_click(635, 165)?;
    client.frame(2000)?;
    client.key(KeyCode::KeyX)?;
    assert!(client.app.exit_at_ms.is_none());
    assert!(client.app.menus.showing_history());
    client.input.key(KeyCode::AltLeft, true);
    client.key(KeyCode::KeyX)?;
    let exit = client
        .app
        .exit_at_ms
        .expect("Alt+X requests a delayed exit");
    let start = picture(&mut client, "quit-movie-start")?;
    assert!(start != poster);
    client.frame(exit - client.app.clock.elapsed_ms)?;
    let end = picture(&mut client, "quit-movie-end")?;
    assert!(client.app.menus.movie_playing());
    assert!(end != start && end != poster);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn history_scratches_resume_over_the_page_when_the_music_recovers() -> Result<()> {
    let mut client = Client::new(true)?;
    client.app.night = Some(false);
    client.frame(320)?;
    client.click(59, 146)?;
    client.click(312, 526)?;
    client.click(635, 165)?;
    client.frame(6000)?;
    assert!(client.app.menus.movie.is_some());
    client.input.button(true);
    client.frame(120)?;
    assert!(client.app.menus.movie.is_none());
    client.input.button(false);
    client.input.mouse = (170., 555.);
    for _ in 1..35 {
        client.frame(120)?;
    }

    let sample = |frame: &RgbaImage| {
        [92, 580].map(|y| {
            let [r, g, b, _] = frame[(555, y)].0.map(u16::from);
            (r >> 3) << 11 | (g >> 2) << 5 | (b >> 3)
        })
    };
    let before = sample(&client.capture("history-before-scratch")?);
    assert_eq!(before[0], 0x7bef);
    client.frame(120)?;
    let flash = sample(&client.capture("history-scratch")?);
    assert_eq!(flash, [0x39e7; 2]);
    client.frame(120)?;
    assert_eq!(sample(&client.capture("history-after-scratch")?), before);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn training_preserves_the_shared_shotgun_setting_for_local_matches_and_rematches() -> Result<()> {
    use crate::menus::MenuAction;
    use bulanci_core::{Weapon, WeaponMode};

    let mut client = Client::new(true)?;
    client.app.menus.settings.weapon_mode = WeaponMode::BasicWeapons;
    client.app.menus.open("setup/create/1/1/lan");
    client.frame(20)?;
    client.key(KeyCode::Enter)?;
    let world = client.app.game.session.as_ref().unwrap().world();
    assert_eq!(world.round.rules.weapon_mode, WeaponMode::AllWeapons);
    assert!(world.pickups.is_empty());
    let saved = crate::settings::load(&*client.app.preferences);
    assert_eq!(saved.weapon_mode, WeaponMode::BasicWeapons);
    client.app.perform(MenuAction::LeaveMatch)?;
    client.app.menus.open("setup/create/2/2/lan");
    client.frame(20)?;
    client.key(KeyCode::Enter)?;
    let shared_shotgun = |client: &Client| {
        let world = client.app.game.session.as_ref().unwrap().world();
        assert_eq!(world.round.rules.weapon_mode, WeaponMode::BasicWeapons);
        assert_eq!(world.pickups.len(), 1);
        assert_eq!(world.pickups[0].weapon, Weapon::Shotgun);
        world.pickups[0].pos
    };
    let original = shared_shotgun(&client);
    client.app.perform(MenuAction::Restart)?;
    assert_eq!(shared_shotgun(&client), original);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn typed_ipv6_joins_the_menu_lan_host_with_both_split_teams() -> Result<()> {
    use super::{MenuAction, Target};
    use std::time::Instant;

    let Ok(probe) = std::net::UdpSocket::bind("[::1]:0") else {
        return Ok(());
    };
    let port = probe.local_addr()?.port();
    drop(probe);
    let mut host = Client::new(true)?;
    let mut guest = Client::new(true)?;
    for (client, names, first) in [
        (&mut host, ["Ada", "Karel"], 0),
        (&mut guest, ["Eva", "Jan"], 2),
    ] {
        client.frame(0)?;
        for (i, player) in client
            .app
            .menus
            .settings
            .players_mut(2)
            .iter_mut()
            .enumerate()
        {
            player.name = names[i].into();
            player.color = first + i as u8;
        }
    }
    assert!(host.app.menus.open("setup/create/4/2/lan"));
    let Some(MenuAction::Host(mut setup)) = host.app.menus.start() else {
        panic!("expected a LAN host")
    };
    assert_eq!(setup.network, Network::Lan);
    setup.address = format!("0.0.0.0:{port}");
    host.app.perform(MenuAction::Host(setup))?;
    host.advance_until(|app| app.menus.room.is_some())?;
    assert!(!host.app.menus.enabled(Target::Start));
    let waiting = host.capture("lan-v6-host-waiting")?;

    assert!(guest.app.menus.open("setup/join/4/2/lan"));
    let address = format!("[::1]:{port}");
    guest.input.text = address.clone();
    guest.frame(16)?;
    guest.key(KeyCode::Enter)?;
    assert_eq!(guest.app.menus.settings.lan_address, address);
    let setup = guest.capture("lan-v6-guest-setup")?;
    guest.key(KeyCode::Enter)?;
    let until = Instant::now() + Duration::from_secs(8);
    while !host.app.menus.enabled(Target::Start)
        || !guest
            .app
            .menus
            .room
            .as_ref()
            .is_some_and(|room| room.seats == (2..4))
    {
        anyhow::ensure!(Instant::now() < until, "IPv6 lobby did not fill");
        host.frame(16)?;
        guest.frame(16)?;
        std::thread::sleep(Duration::from_millis(4));
    }
    assert!(!guest.app.menus.enabled(Target::Start));
    for client in [&host, &guest] {
        let names = client
            .app
            .menus
            .entries
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, ["Ada", "Karel", "Eva", "Jan"]);
    }
    let ready = host.capture("lan-v6-host-ready")?;
    let joined = guest.capture("lan-v6-guest-joined")?;
    let start = |frame: &RgbaImage| frame.view(270, 516, 82, 25).to_image();
    assert!(start(&waiting) != start(&ready));
    for x in [512, 642] {
        let name = |frame: &RgbaImage| frame.view(x, 188, 100, 23).to_image();
        assert!(name(&waiting) != name(&ready));
        assert!(name(&setup) != name(&joined));
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn split_guest_scores_open_before_history_and_offer_only_a_matching_replay() -> Result<()> {
    use crate::gameplay::LAST_REPLAY;
    use crate::menus::{MatchSetup, MenuAction};
    use bulanci_core::levels::STOCK_LEVELS;
    use bulanci_core::lockstep::{Authority, Command, InputFrame, MatchConfig, RosterEntry};
    use bulanci_core::replay::Replay;
    use bulanci_core::transport::{send, Message, Packet, CHUNK_BYTES, DATAGRAM_LIMIT};
    use std::net::UdpSocket;

    let config = MatchConfig {
        capacity: 4,
        networked: true,
        seed: 280743,
        ..MatchConfig::for_map(STOCK_LEVELS[1])?
    };
    let roster = (0..config.capacity)
        .map(|id| RosterEntry {
            id,
            team: id,
            name: format!("P{id}"),
        })
        .collect();
    let mut host = Authority::new(config.clone(), config.simulation()?, roster)?;
    let mut replay = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for tick in 1..=105 {
        if tick == 60 {
            host.submit(InputFrame {
                tick,
                player: 0,
                inputs: bulanci_core::FrameInputs {
                    shoot: true,
                    ..Default::default()
                },
            })?;
        }
        replay.record(host.advance()?)?;
    }
    assert_eq!(host.simulation().player(0).unwrap().kills_by_victim[1], 1);
    for command in [Command::Leave(1), Command::End] {
        host.schedule(host.tick() + 1, command)?;
        replay.record(host.advance()?)?;
    }
    let tick = host.tick();
    let snapshot = host.snapshot().encode()?;
    for valid in [false, true] {
        let mut client = Client::new(true)?;
        client.frame(0)?;
        let socket = UdpSocket::bind("127.0.0.1:0")?;
        socket.set_read_timeout(Some(Duration::from_secs(2)))?;
        client.app.perform(MenuAction::Join(MatchSetup {
            level: config.map_key,
            players: client.app.menus.settings.players(2).to_owned(),
            total: config.capacity,
            mode: Mode::Time,
            weapon_mode: config.rules.weapon_mode,
            limit: config.rules.limit,
            network: Network::Lan,
            address: socket.local_addr()?.to_string(),
            room: String::new(),
        }))?;
        let mut bytes = [0; DATAGRAM_LIMIT + 1];
        let (n, to) = socket.recv_from(&mut bytes)?;
        let Some(Packet::Direct { ticket, round, .. }) = Packet::decode(&bytes[..n]) else {
            panic!("expected direct LAN join");
        };
        let deliver = |message| {
            send(
                &socket,
                to,
                &Packet::Direct {
                    ticket,
                    round,
                    message,
                },
            )
        };
        deliver(Message::Live { tick })?;
        for (index, data) in snapshot.chunks(CHUNK_BYTES).enumerate() {
            deliver(Message::SnapshotChunk {
                id: 1,
                slot: 2,
                tick,
                index: index as u32,
                count: snapshot.len().div_ceil(CHUNK_BYTES) as u32,
                data: data.to_vec(),
            })?;
        }
        client.advance_until(|app| app.menus.showing_scores())?;
        let game = client.app.game.session.as_ref().unwrap();
        assert_eq!(game.locals(), [2, 3]);
        assert!(game.needs_history());
        assert_eq!(client.app.menus.scores.len(), 3);
        assert!(client.app.preferences.get_bytes(LAST_REPLAY).is_none());
        client.frame(500)?;
        let before = client.capture("split-guest-waiting-for-history")?;
        let mut history = replay.clone();
        if !valid {
            history.frames.last_mut().unwrap().hash[0] ^= 1;
        }
        let bytes = history.encode()?;
        for (index, data) in bytes.chunks(CHUNK_BYTES).enumerate() {
            deliver(Message::ReplayChunk {
                id: 2,
                tick,
                index: index as u32,
                count: bytes.len().div_ceil(CHUNK_BYTES) as u32,
                data: data.to_vec(),
            })?;
        }
        client.app.poll_network()?;
        assert!(client.app.menus.showing_scores());
        assert!(client.app.game.session.as_ref().unwrap().complete());
        let after = client.capture("split-guest-after-history")?;
        let buttons = |frame: &RgbaImage| frame.view(259, 540, 300, 30).to_image();
        assert_eq!(buttons(&before) != buttons(&after), valid);
        let portraits = |frame: &RgbaImage| frame.view(136, 230, 550, 170).to_image();
        assert!(portraits(&before) == portraits(&after));
        let marker = |frame: &RgbaImage| {
            frame
                .view(172, 452, 16, 18)
                .pixels()
                .any(|(_, _, pixel)| pixel.0[..3] == crate::arena::player_color(1))
        };
        assert!(!marker(&before));
        assert_eq!(marker(&after), valid);
        let saved = client.app.preferences.get_bytes(LAST_REPLAY);
        if valid {
            assert_eq!(Replay::decode(&saved.unwrap())?.verify()?, host.snapshot());
            client.click(490, 556)?;
            assert!(client.app.game.session.as_ref().unwrap().playback_active());
        } else {
            assert!(saved.is_none());
            client.app.perform(MenuAction::Restart)?;
            client.app.poll_network()?;
            assert!(client.app.menus.rematch.is_some());
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn lan_players_edit_their_own_seats_and_enter_the_selected_arena_together() -> Result<()> {
    use crate::menus::{Field, MatchSetup, MenuAction, Target};
    use bulanci_core::levels::STOCK_LEVELS;
    use bulanci_core::WeaponMode;
    use std::time::Instant;

    let mut host = Client::new(true)?;
    let mut guest = Client::new(true)?;
    let address = std::net::UdpSocket::bind("127.0.0.1:0")?
        .local_addr()?
        .to_string();
    for (client, names, owner) in [
        (&mut host, &["Ada"][..], true),
        (&mut guest, &["Karel", "Klára"][..], false),
    ] {
        client.frame(0)?;
        client.click(304, 529)?;
        assert!(client.app.menus.showing_lobby());
        let mut players = client.app.menus.settings.players(names.len()).to_owned();
        for (i, (player, name)) in players.iter_mut().zip(names).enumerate() {
            player.name = name.to_string();
            player.color = i as u8 + u8::from(!owner);
        }
        let setup = MatchSetup {
            level: STOCK_LEVELS[0],
            players,
            total: 3,
            mode: Mode::Time,
            weapon_mode: if owner {
                WeaponMode::BasicWeapons
            } else {
                WeaponMode::AllWeapons
            },
            limit: 10,
            network: Network::Lan,
            address: address.clone(),
            room: String::new(),
        };
        client.app.perform(if owner {
            MenuAction::Host(setup)
        } else {
            MenuAction::Join(setup)
        })?;
    }
    let pump =
        |host: &mut Client, guest: &mut Client, done: fn(&Client, &Client) -> bool| -> Result<()> {
            let until = Instant::now() + Duration::from_secs(12);
            while !done(host, guest) {
                anyhow::ensure!(
                    Instant::now() < until,
                    "LAN readiness timed out {:#?}",
                    [&*host, &*guest].map(|client| {
                        let menus = &client.app.menus;
                        (
                            client.app.phase,
                            menus.page(),
                            menus.room.as_ref().map(|room| room.status),
                            menus.selected_round().level,
                            menus
                                .entries
                                .iter()
                                .map(|entry| (&entry.name, entry.color))
                                .collect::<Vec<_>>(),
                        )
                    })
                );
                host.frame(16)?;
                guest.frame(16)?;
                std::thread::sleep(Duration::from_millis(4));
            }
            Ok(())
        };
    pump(&mut host, &mut guest, |a, b| {
        a.app.menus.room.as_ref().is_some_and(|r| r.ready())
            && b.app
                .menus
                .room
                .as_ref()
                .is_some_and(|r| r.seats.start == 1)
    })?;
    assert!(!guest.app.menus.enabled(Target::Start));
    let before = guest.capture("room-before")?;
    guest.click(307, 85)?;
    assert_eq!(guest.app.menus.entries[0].color, 0);
    guest.click(561, 85)?;
    guest.click(428, 200)?;
    guest.key(KeyCode::End)?;
    for _ in "Karel".chars() {
        guest.key(KeyCode::Backspace)?;
    }
    guest.input.text = "Ada".to_owned();
    guest.frame(20)?;
    guest.key(KeyCode::Enter)?;
    assert_eq!(guest.app.menus.page(), Some(Page::InvalidName(1)));
    guest.key(KeyCode::Enter)?;
    assert_eq!(guest.app.menus.editing, Some(Field::Name(1)));
    for _ in "Ada".chars() {
        guest.key(KeyCode::Backspace)?;
    }
    guest.input.text = "Žofka".to_owned();
    guest.frame(20)?;
    assert_eq!(guest.app.menus.entries[0].name, "Ada");
    guest.key(KeyCode::Enter)?;
    guest.click(532, 477)?;
    assert_eq!(guest.app.menus.focus, Some(Target::Chat));
    assert!(guest.app.menus.editing.is_none());
    guest.input.text = "Vzhůru do boje!".to_owned();
    guest.frame(20)?;
    guest.key(KeyCode::Enter)?;
    let guest_before = guest.app.menus.settings.clone();
    let host_before = host.app.menus.settings.clone();
    guest.click(645, 272)?;
    assert_eq!(guest.app.menus.page(), Some(Page::Settings));
    guest.key(KeyCode::Equal)?;
    host.click(288, 270)?;
    host.click(383, 248)?;
    host.click(584, 322)?;
    for _ in 0..3 {
        host.key(KeyCode::Backspace)?;
    }
    host.input.text = "12".to_owned();
    host.frame(20)?;
    host.click(426, 376)?;
    host.click(336, 329)?;
    host.input.mouse = (222., 120.);
    guest.input.mouse = (222., 120.);
    pump(&mut host, &mut guest, |a, b| {
        let view = &a.app.menus;
        view.entries[1].name == "Žofka"
            && view.entries[2].color != 2
            && view.enabled(Target::Start)
            && b.app.menus.selected_round().level == STOCK_LEVELS[1]
            && b.app.menus.selected_round().mode == Mode::Kills
            && b.app.menus.selected_round().limit() == 12
            && view.chat.last_message().is_some()
            && b.app.menus.chat.last_message().is_some()
    })?;
    guest.key(KeyCode::Escape)?;
    let round = guest.app.menus.selected_round();
    assert_eq!(round.level, STOCK_LEVELS[1]);
    assert_eq!((round.mode, round.limit()), (Mode::Kills, 12));
    assert_eq!(round.weapon_mode, WeaponMode::BasicWeapons);
    assert_eq!(guest.app.menus.settings.effects, guest_before.effects);
    for (client, initial) in [(&host, &host_before), (&guest, &guest_before)] {
        assert_eq!(client.app.menus.settings.level, initial.level);
        assert_eq!(client.app.menus.settings.mode, initial.mode);
        assert_eq!(client.app.menus.settings.weapon_mode, initial.weapon_mode);
        assert_eq!(client.app.menus.settings.limits, initial.limits);
    }
    assert_eq!(
        guest.app.menus.chat.last_message(),
        Some("Žofka: Vzhůru do boje!")
    );
    for _ in 0..bulanci_core::engine::TICK_RATE {
        host.frame(16)?;
        guest.frame(16)?;
    }
    let after = guest.capture("room-edited")?;
    let a = host.capture("room-host")?;
    for (x, y, w, h) in [(388, 188, 82, 23), (524, 103, 78, 73), (263, 323, 193, 35)] {
        assert!(before.view(x, y, w, h).to_image() != after.view(x, y, w, h).to_image());
    }
    let guest_name = |image: &RgbaImage| image.view(390, 190, 80, 18).to_image();
    assert!(guest_name(&a) != guest_name(&after));
    let messages = |image: &RgbaImage| image.view(484, 322, 230, 18).to_image();
    assert!(messages(&after) != messages(&before));
    assert!(messages(&after) == messages(&a));
    guest.click(558, 200)?;
    guest.input.mouse = (222., 120.);
    guest.key(KeyCode::F1)?;
    assert_eq!(guest.app.menus.page(), Some(Page::Help));
    let help = guest.capture("room-help-before-start")?;
    assert!(help.view(200, 125, 400, 40).to_image() != after.view(200, 125, 400, 40).to_image());
    host.click(307, 528)?;
    pump(&mut host, &mut guest, |a, b| {
        !a.app.menus.enabled(Target::Start) && b.app.menus.enabled(Target::Start)
    })?;
    assert!(host.app.game.session.is_none());
    assert!(guest.app.game.session.is_none());
    host.key(KeyCode::End)?;
    assert_eq!(host.app.menus.selected_round().level, STOCK_LEVELS[1]);
    guest.key(KeyCode::Escape)?;
    assert_eq!(guest.app.menus.focus, Some(Target::Start));
    assert_eq!(guest.app.menus.text_input_mode(), None);
    let ready = guest.capture("room-ready")?;
    assert!(guest_name(&a) == guest_name(&ready));
    assert!(ready.view(270, 516, 82, 25).to_image() != after.view(270, 516, 82, 25).to_image());
    let prompt = |image: &RgbaImage| image.view(270, 545, 209, 18).to_image();
    guest.frame(500)?;
    let hidden = guest.capture("room-prompt-off")?;
    guest.frame(500)?;
    let again = guest.capture("room-prompt-on")?;
    assert!(prompt(&ready) != prompt(&hidden));
    assert!(prompt(&again) == prompt(&ready));
    guest.click(307, 528)?;
    pump(&mut host, &mut guest, |a, b| {
        [a, b].iter().all(|client| {
            client
                .app
                .game
                .session
                .as_ref()
                .is_some_and(|s| s.world().game_started)
        })
    })?;
    let stored = crate::settings::load(&*guest.app.preferences);
    assert_eq!(stored.players(2)[0].name, "Žofka");
    assert_eq!(stored.players(2)[1].color, 6);
    for (client, initial) in [(&host, host_before), (&guest, guest_before)] {
        let stored = crate::settings::load(&*client.app.preferences);
        assert_eq!(stored.level, STOCK_LEVELS[1]);
        assert_eq!((stored.mode, stored.limit()), (Mode::Kills, 12));
        assert_eq!(stored.weapon_mode, WeaponMode::BasicWeapons);
        let mut limits = initial.limits;
        limits[Mode::Kills as usize] = 12;
        assert_eq!(stored.limits, limits);
    }
    let countdown = host.capture("room-countdown")?;
    pump(&mut host, &mut guest, |a, b| {
        [a, b].iter().all(|client| {
            client.app.game.session.as_ref().is_some_and(|s| {
                s.countdown().is_none()
                    && s.world().tick >= 60
                    && s.world().players.iter().all(|p| p.is_alive)
            })
        })
    })?;
    for (client, label) in [(&mut host, "host"), (&mut guest, "guest")] {
        let session = client.app.game.session.as_ref().unwrap();
        assert_eq!(session.world().level_id, STOCK_LEVELS[1]);
        assert_eq!(
            session.world().round.rules.weapon_mode,
            WeaponMode::BasicWeapons
        );
        assert_eq!(session.world().players[1].name, "Žofka");
        assert_eq!(session.world().players[2].color, 6);
        assert!(!client.app.menus.active());
        let arena = client.capture(&format!("room-{label}-arena"))?;
        assert!(arena.view(0, 0, 800, 515).to_image() != countdown.view(0, 0, 800, 515).to_image());
    }
    Ok(())
}
