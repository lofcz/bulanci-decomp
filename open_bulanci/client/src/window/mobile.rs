use super::{NetworkWake, Player, Renderer};
use crate::android::{Documents, Keyboard, Window};
use crate::gfx::Rect;
use crate::input::android::Controls;
use crate::options::Options;
use anyhow::{Context, Result};
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;
use winit::event::WindowEvent;
use winit::platform::android::activity::{AndroidApp, InputStatus, MainEvent, PollEvent};

struct Game {
    player: Player,
    screen: Option<(Arc<Window>, Renderer)>,
    resumed: bool,
    controls: Controls,
    keyboard: Keyboard,
    documents: Documents,
    editing: bool,
}

impl Game {
    fn init_window(&mut self, app: &AndroidApp) -> Result<()> {
        self.screen = None;
        let window = Arc::new(Window(app.native_window().context("missing game window")?));
        let renderer = futures_lite::future::block_on(Renderer::with_color_depth(
            Some(window.clone()),
            self.player.options.color_depth,
        ))?;
        self.screen = Some((window, renderer));
        if self.player.frames == 0 {
            self.player.start = Instant::now();
        }
        Ok(())
    }

    fn viewport(&self) -> Option<Rect> {
        let size = self.screen.as_ref()?.0.inner_size();
        (size.width > 0 && size.height > 0).then(|| Rect::viewport(size.width, size.height))
    }

    fn set_focus(&mut self, focused: bool) -> Result<()> {
        self.player.input.handle(
            &WindowEvent::Focused(focused),
            self.viewport().unwrap_or_default(),
        );
        self.player.app.focused = focused;
        if let Some(audio) = &self.player.app.audio {
            audio.set_focused(focused);
        }
        if !focused {
            self.controls = Controls::default();
            self.player.input.cancel_all();
            if !self.player.app.direct {
                self.player.app.open_pause()?;
            }
        }
        Ok(())
    }

    fn event(&mut self, app: &AndroidApp, event: MainEvent<'_>) -> Result<bool> {
        match event {
            MainEvent::InitWindow { .. } => self.init_window(app)?,
            MainEvent::TerminateWindow { .. } => {
                self.screen = None;
                self.player.input.cancel_all();
                self.controls = Controls::default();
            }
            MainEvent::GainedFocus => {
                self.set_focus(true)?;
                if !self.keyboard.active() {
                    crate::android::fullscreen(app, self.player.app.menus.settings.fullscreen)?;
                }
            }
            MainEvent::LostFocus => self.set_focus(false)?,
            MainEvent::Resume { .. } => {
                self.resumed = true;
                self.documents.resumed();
            }
            MainEvent::Pause => {
                self.resumed = false;
                self.set_focus(false)?;
            }
            MainEvent::WindowResized { .. } | MainEvent::ConfigChanged { .. } => {
                if let Some(viewport) = self.viewport() {
                    self.player.input.command_time = self.player.elapsed();
                    self.player.input.remap(viewport);
                }
            }
            MainEvent::InputAvailable => {
                let viewport = self
                    .viewport()
                    .filter(|_| self.resumed && self.player.input.focused());
                let mut inputs = app.input_events_iter()?;
                while inputs.next(|event| {
                    let Some(viewport) = viewport else {
                        return InputStatus::Unhandled;
                    };
                    self.player.input.command_time = self.player.elapsed();
                    self.controls
                        .handle(app, &mut self.player.input, viewport, event)
                }) {}
            }
            MainEvent::Destroy => return Ok(true),
            _ => {}
        }
        Ok(false)
    }

    fn draw(&mut self, app: &AndroidApp) -> Result<bool> {
        if self
            .screen
            .as_ref()
            .is_some_and(|(_, renderer)| renderer.is_lost())
        {
            self.init_window(app)?;
        }
        let Some((_, renderer)) = &mut self.screen else {
            return Ok(false);
        };
        if self.documents.busy() {
            self.player.input.cancel_all();
        }
        let tapped = self.player.input.tapped_field();
        if self
            .player
            .app
            .menus
            .handle_display_shortcut(&mut self.player.input)
        {
            self.player.app.save_preferences();
            crate::android::fullscreen(app, self.player.app.menus.settings.fullscreen)?;
        }
        if self.player.frame(Some(renderer))? {
            return Ok(true);
        }
        let editing = match &self.player.app.competition {
            Some(arena) => arena.text_input_mode(),
            None => self.player.app.menus.text_input_mode(),
        }
        .is_some();
        if self.editing && !editing && !self.player.app.menus.active() {
            self.player.input.release_keys();
        }
        self.editing = editing;
        self.documents.update(app, &mut self.player.app);
        let dialog = self.keyboard.active();
        self.keyboard
            .update(app, &mut self.player.app, tapped, &mut self.player.input)?;
        if dialog != self.keyboard.active() && self.player.app.menus.settings.fullscreen {
            crate::android::fullscreen(app, !self.keyboard.active())?;
        }
        Ok(false)
    }

    fn play(&mut self, app: &AndroidApp) -> Result<()> {
        loop {
            let redraw = self.resumed && self.viewport().is_some();
            let (done, next) = self.player.background(!redraw)?;
            if done {
                return Ok(());
            }
            let wait = if redraw {
                Some(Duration::ZERO)
            } else {
                NetworkWake::mobile_wait(Instant::now(), next)
            };
            let mut exiting = Ok(false);
            app.poll_events(wait, |event| {
                if let PollEvent::Main(event) = event {
                    exiting = self.event(app, event);
                }
            });
            if exiting? || (self.resumed && self.viewport().is_some() && self.draw(app)?) {
                return Ok(());
            }
        }
    }
}

pub(crate) fn run(app: AndroidApp, options: Options) -> Result<()> {
    let mut game = Game {
        player: Player::new(options)?,
        screen: None,
        resumed: false,
        controls: Controls::default(),
        keyboard: Keyboard::default(),
        documents: Documents::default(),
        editing: false,
    };
    let result = game.play(&app);
    let stopped = game
        .player
        .stop(game.screen.as_ref().map(|(_, renderer)| renderer));
    result.and(stopped)
}
