use crate::app::ClientApp;
use crate::gfx::Canvas;
use crate::gpu::Renderer;
use crate::input::{Input, TouchMode};
use crate::options::Options;
#[cfg(not(target_arch = "wasm32"))]
use anyhow::Context;
use anyhow::Result;
use std::time::Duration;
use web_time::Instant;
#[cfg(target_os = "android")]
pub(crate) mod mobile;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use winit::window::Fullscreen;
#[cfg(not(target_os = "android"))]
use {
    crate::gfx::{Rect, HEIGHT, WIDTH},
    std::sync::Arc,
    winit::{
        application::ApplicationHandler,
        dpi::PhysicalSize,
        event::WindowEvent,
        event_loop::{ActiveEventLoop, EventLoop},
        window::{Window, WindowId},
    },
};

#[cfg(target_arch = "wasm32")]
thread_local! {
    static BROWSER_FULLSCREEN: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    static WEBGL_CONTEXT: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ob_webgl_context_changed(restored: bool) {
    WEBGL_CONTEXT.set(Some(restored));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ob_fullscreen_changed(active: bool) {
    BROWSER_FULLSCREEN.set(Some(active));
}

#[cfg(target_arch = "wasm32")]
fn display_event(name: &str) {
    if let (Some(window), Ok(event)) = (web_sys::window(), web_sys::Event::new(name)) {
        let _ = window.dispatch_event(&event);
    }
}

#[derive(Default)]
struct NetworkWake {
    started: Option<Instant>,
    next: Option<Instant>,
}

impl NetworkWake {
    const MOBILE_LIMIT: Duration = bulanci_core::transport::SESSION_TIMEOUT;

    #[cfg(any(target_os = "android", test))]
    fn mobile_wait(now: Instant, next: Option<Instant>) -> Option<Duration> {
        next.map(|deadline| {
            let wait = deadline.saturating_duration_since(now);
            Duration::from_millis(wait.as_nanos().div_ceil(1_000_000) as u64)
        })
    }

    fn schedule(
        &mut self,
        now: Instant,
        interval: Option<Duration>,
        mobile: bool,
    ) -> (bool, Option<Instant>) {
        let Some(interval) = interval else {
            *self = Self::default();
            return (false, None);
        };
        let start = *self.started.get_or_insert(now);
        if mobile && now.duration_since(start) >= Self::MOBILE_LIMIT {
            return (false, None);
        }
        let due = self.next.is_none_or(|next| now >= next);
        if due {
            let base = self
                .next
                .filter(|&next| mobile && now.duration_since(next) < interval)
                .unwrap_or(now);
            self.next = Some(base + interval);
        }
        (due, self.next)
    }
}

#[test]
fn android_background_host_blocks_until_due_without_accumulating_rounding_drift() {
    let start = Instant::now();
    let interval = Duration::from_secs(1) / bulanci_core::engine::TICK_RATE as u32;
    let mut wake = NetworkWake::default();
    let mut now = start;
    for tick in 1..=120 {
        let (due, next) = wake.schedule(now, Some(interval), true);
        assert!(due);
        let wait = NetworkWake::mobile_wait(now, next).unwrap();
        let millis = wait.as_millis() as u64;
        assert!(millis > 0);
        now += Duration::from_millis(millis);
        let deadline = start + interval * tick;
        assert!(now >= deadline && now - deadline < Duration::from_millis(1));
    }
    let before = now - Duration::from_nanos(1);
    assert_eq!(
        NetworkWake::mobile_wait(before, Some(now)),
        Some(Duration::from_millis(1))
    );
    assert_eq!(
        NetworkWake::mobile_wait(now, Some(before)),
        Some(Duration::ZERO)
    );
    assert_eq!(NetworkWake::mobile_wait(now, None), None);
}

#[test]
fn background_network_wakes_ignore_extra_events_and_do_not_replay_missed_polls() {
    let mut wake = NetworkWake::default();
    let now = Instant::now();
    let interval = Duration::from_millis(50);
    let next = now + interval;
    assert_eq!(wake.schedule(now, None, true), (false, None));
    assert_eq!(wake.schedule(now, Some(interval), true), (true, Some(next)));
    assert_eq!(
        wake.schedule(now + interval / 2, Some(interval), true),
        (false, Some(next))
    );
    let late = now + interval * 20;
    assert_eq!(
        wake.schedule(late, Some(interval), true),
        (true, Some(late + interval))
    );
    let stopped = now + NetworkWake::MOBILE_LIMIT;
    assert_eq!(wake.schedule(stopped, Some(interval), true), (false, None));
    assert_eq!(wake.schedule(stopped, None, true), (false, None));
    assert!(wake.schedule(stopped, Some(interval), true).0);
    assert!(
        wake.schedule(stopped + NetworkWake::MOBILE_LIMIT, Some(interval), false)
            .0
    );
}

pub(crate) fn touch_mode(app: &ClientApp) -> TouchMode {
    if let Some(arena) = &app.competition {
        return arena.touch_mode();
    }
    let Some(game) = app
        .game
        .session
        .as_ref()
        .filter(|_| app.phase == crate::state::AppPhase::Playing && !app.menus.active())
    else {
        return TouchMode::Pointer;
    };
    if let Some((tick, end, paused, _)) = game.replay_status() {
        TouchMode::Replay {
            paused,
            finished: tick == end,
        }
    } else {
        TouchMode::Play {
            shared: game.locals().len() > 1,
        }
    }
}

struct Player {
    network_wake: NetworkWake,
    options: Options,
    app: ClientApp,
    input: Input,
    canvas: Canvas,
    frames: u64,
    start: Instant,
    stopped: bool,
}

fn render_this_frame(options: &Options, frame: u64, done: bool) -> bool {
    !options.headless || options.frames.is_some() || done || frame == 1
}

#[test]
fn headless_frame_limit_renders_every_requested_frame_even_with_a_tick_limit() -> Result<()> {
    let options = |args: &str| Options::parse(args.split_whitespace().map(str::to_owned));
    let frames = options("--headless --frames 3 --ticks 5")?;
    assert!((1..=3).all(|n| render_this_frame(&frames, n, n == 3)));
    let capture = options("--headless --ticks 5 --capture sample.png")?;
    assert!(render_this_frame(&capture, 1, false));
    assert!(!render_this_frame(&capture, 2, false));
    assert!(render_this_frame(&capture, 5, true));
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
fn headless_and_slow_display_capture_the_same_tick_limit() -> Result<()> {
    let depth = crate::gpu::ColorDepth::Rgb565;
    let mut renderer = futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
    let mut capture = |headless| -> Result<_> {
        let args = "--level 1 --players 2 --seed 7240 --rgb565 --ticks 11";
        let mut options = Options::reference(args.split_whitespace().map(str::to_owned))?;
        options.headless = headless;
        let app = ClientApp::isolated(&options)?;
        let mut input = Input::default();
        input.key(app.menus.settings.players(2)[0].keys[1], true);
        let mut player = Player {
            options,
            app,
            input,
            canvas: Canvas::new(),
            network_wake: NetworkWake::default(),
            frames: 0,
            start: Instant::now() - Duration::from_secs(1),
            stopped: false,
        };
        let mut first = None;
        while !player.frame(Some(&mut renderer))? {
            assert!(headless && player.frames < 11);
            if player.frames == 1 {
                first = Some(renderer.capture()?);
            }
        }
        let session = player.app.game.session.as_mut().unwrap();
        let (tick, hash) = session.confirmed();
        assert_eq!(tick, 11);
        let tape = session.take_recording().unwrap();
        assert_eq!(tape.verify()?.hash, hash);
        let image = renderer.capture()?;
        assert!(first.is_none_or(|frame| frame != image));
        let mut replay = ClientApp::isolated(&player.options)?;
        replay.play_replay(tape.into())?;
        replay.update(&Input::default(), Duration::from_secs(1))?;
        assert_eq!(
            replay.game.session.as_ref().unwrap().confirmed(),
            (tick, hash)
        );
        replay.draw(&mut player.canvas);
        renderer.draw(&player.canvas)?;
        let playback = renderer.capture()?;
        assert_eq!(playback == image, headless);
        Ok((hash, image))
    };
    let (hash, image) = capture(true)?;
    let (display_hash, display) = capture(false)?;
    assert_eq!(hash, display_hash);
    assert!(image == display);
    Ok(())
}

impl Player {
    fn new(options: Options) -> Result<Self> {
        let app = ClientApp::new(&options)?;
        #[cfg(target_arch = "wasm32")]
        let options = {
            let mut options = options;
            options.files = Default::default();
            options
        };
        Ok(Self {
            network_wake: NetworkWake::default(),
            options,
            app,
            input: Input::default(),
            canvas: Canvas::new(),
            frames: 0,
            start: Instant::now(),
            stopped: false,
        })
    }

    #[cfg(not(target_os = "android"))]
    fn system_cursor(&self) -> bool {
        if let Some(arena) = &self.app.competition {
            return arena.touch_mode() == TouchMode::Pointer;
        }
        self.app.menus.showing_scores()
            || (!self.app.menus.active()
                && self
                    .app
                    .game
                    .session
                    .as_ref()
                    .is_some_and(|session| session.playback_active()))
    }

    fn background(&mut self, hidden: bool) -> Result<(bool, Option<Instant>)> {
        let interval = if hidden {
            self.app
                .competition
                .as_ref()
                .and_then(|arena| arena.network_interval())
                .or_else(|| self.app.game.network_interval())
        } else {
            None
        };
        let (due, next) =
            self.network_wake
                .schedule(Instant::now(), interval, cfg!(target_os = "android"));
        Ok((due && self.frame(None)?, next))
    }

    fn elapsed(&self) -> Duration {
        if self.options.headless && !self.options.network() {
            use bulanci_core::engine::TICK_RATE;
            let tick = self.frames;
            Duration::from_secs(tick / TICK_RATE)
                + Duration::from_nanos(((tick % TICK_RATE) * 1_000_000_000).div_ceil(TICK_RATE))
        } else {
            self.start.elapsed()
        }
    }

    fn frame(&mut self, renderer: Option<&mut Renderer>) -> Result<bool> {
        let now = self.elapsed();
        self.input.command_time = now;
        self.app.update(&self.input, now)?;
        self.input.reset();
        self.input.set_touch_mode(touch_mode(&self.app));
        if renderer.is_some() || self.options.frames.is_none() {
            self.frames += 1;
        }
        let done = self.options.frames.is_some_and(|n| self.frames >= n)
            || self
                .app
                .exit_at_ms
                .is_some_and(|end| self.app.clock.elapsed_ms >= end)
            || self.app.game.session.as_ref().is_some_and(|session| {
                self.options.ticks.is_some_and(|n| {
                    !session.needs_history() && (session.confirmed().0 >= n || session.complete())
                }) || (self.options.headless && self.options.network() && session.complete())
            });
        let draw = render_this_frame(&self.options, self.frames, done);
        if let Some(renderer) = renderer.filter(|_| draw) {
            self.app.draw(&mut self.canvas);
            self.app
                .draw_arena_shortcut(&mut self.canvas, self.input.mouse);
            self.input.draw_touch(&mut self.canvas);
            renderer.set_arena_scale(self.options.arena_scale);
            renderer.draw(&self.canvas)?;
        }
        Ok(done)
    }

    fn stop(&mut self, renderer: Option<&Renderer>) -> Result<()> {
        #[cfg(target_arch = "wasm32")]
        let _ = renderer;
        if self.stopped {
            return Ok(());
        }
        self.stopped = true;
        self.app.finish()?;
        #[cfg(not(target_arch = "wasm32"))]
        if let (Some(renderer), Some(path)) = (renderer, &self.options.capture) {
            renderer
                .capture()?
                .save(path)
                .with_context(|| format!("writing {}", path.display()))?;
        }
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn headless(options: Options) -> Result<()> {
    let mut renderer = if options.render_frames() {
        Some(futures_lite::future::block_on(Renderer::with_color_depth(
            None,
            options.color_depth,
        ))?)
    } else {
        None
    };
    let mut player = Player::new(options)?;
    let result = loop {
        match player.frame(renderer.as_mut()) {
            Ok(false) => {}
            Ok(true) => break Ok(()),
            Err(e) => break Err(e),
        }
        if player.options.network() {
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    player.stop(renderer.as_ref())?;
    result
}

#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Default)]
struct PendingRenderer {
    result: Option<std::rc::Rc<std::cell::RefCell<Option<Result<Renderer>>>>>,
}

#[cfg(any(test, target_arch = "wasm32"))]
impl PendingRenderer {
    fn begin(&mut self) -> impl FnOnce(Result<Renderer>) -> bool + 'static {
        let slot = self.result.insert(Default::default());
        let weak = std::rc::Rc::downgrade(slot);
        move |result| {
            let Some(slot) = weak.upgrade() else {
                return false;
            };
            slot.replace(Some(result));
            true
        }
    }

    fn take(&mut self) -> Option<Result<Renderer>> {
        let ready = self.result.as_ref()?.take()?;
        self.result = None;
        Some(ready)
    }

    fn cancel(&mut self) {
        self.result = None;
    }
}

#[test]
fn suspending_drops_pending_graphics_results_even_after_resume() {
    let mut pending = PendingRenderer::default();
    let previous = pending.begin();
    pending.cancel();
    let current = pending.begin();
    assert!(!previous(Err(anyhow::anyhow!("previous surface"))));
    assert!(pending.take().is_none());
    assert!(current(Err(anyhow::anyhow!("current surface"))));
    let error = pending.take().unwrap().err().unwrap();
    assert_eq!(error.to_string(), "current surface");
    assert!(pending.take().is_none());
    let completed = pending.begin();
    assert!(completed(Err(anyhow::anyhow!("suspended surface"))));
    pending.cancel();
    assert!(pending.take().is_none());
}

#[cfg(not(target_os = "android"))]
struct Desktop {
    player: Player,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    suspended: bool,
    error: Option<anyhow::Error>,
    #[cfg(not(target_arch = "wasm32"))]
    fullscreen: bool,
    text_mode: Option<&'static str>,
    #[cfg(target_arch = "wasm32")]
    pending: PendingRenderer,
}

#[cfg(not(target_os = "android"))]
impl Desktop {
    fn release_renderer(&mut self) {
        self.renderer = None;
        #[cfg(target_arch = "wasm32")]
        self.pending.cancel();
    }

    fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let window = if let Some(window) = &self.window {
            window.clone()
        } else {
            let attr = Window::default_attributes()
                .with_title("Open Bulánci")
                .with_inner_size(PhysicalSize::new(WIDTH, HEIGHT))
                .with_resizable(true);
            #[cfg(not(target_arch = "wasm32"))]
            let attr = {
                let pixels = image::load_from_memory(include_bytes!("../resources/bulanci.png"))?
                    .into_rgba8();
                let (width, height) = pixels.dimensions();
                let icon = winit::window::Icon::from_rgba(pixels.into_raw(), width, height)?;
                #[cfg(target_os = "windows")]
                let attr = {
                    use winit::platform::windows::WindowAttributesExtWindows;
                    attr.with_taskbar_icon(Some(icon.clone()))
                };
                attr.with_window_icon(Some(icon))
                    .with_min_inner_size(PhysicalSize::new(WIDTH / 2, HEIGHT / 2))
            };
            #[cfg(target_arch = "wasm32")]
            let attr = {
                use wasm_bindgen::JsCast;
                use winit::platform::web::WindowAttributesExtWebSys;
                let canvas = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.get_element_by_id("canvas"))
                    .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok());
                attr.with_canvas(canvas)
                    .with_append(true)
                    .with_prevent_default(true)
            };
            let window = Arc::new(event_loop.create_window(attr)?);
            window.set_cursor_visible(self.player.system_cursor());
            self.window = Some(window.clone());
            window
        };
        let depth = self.player.options.color_depth;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.renderer = Some(futures_lite::future::block_on(Renderer::with_color_depth(
                Some(window.clone()),
                depth,
            ))?);
        }
        #[cfg(target_arch = "wasm32")]
        {
            if WEBGL_CONTEXT.get() == Some(false) {
                window.request_redraw();
                return Ok(());
            }
            WEBGL_CONTEXT.set(None);
            if self.player.frames == 0 && self.player.app.menus.settings.fullscreen {
                display_event("ob-restore-fullscreen");
            }
            let publish = self.pending.begin();
            let web_window = window.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = Renderer::with_color_depth(Some(web_window.clone()), depth).await;
                if publish(result) {
                    web_window.request_redraw();
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.adjust_screen();
        if self.player.frames == 0 {
            self.player.start = Instant::now();
        }
        window.request_redraw();
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn adjust_screen(&mut self) {
        let Some(window) = &self.window else { return };
        let fullscreen = self.player.app.menus.settings.fullscreen;
        if fullscreen != self.fullscreen {
            self.fullscreen = fullscreen;
            window.set_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
        }
    }

    fn handle(
        &mut self,
        event_loop: &ActiveEventLoop,
        window: &Window,
        event: WindowEvent,
    ) -> Result<bool> {
        if matches!(event, WindowEvent::CloseRequested | WindowEvent::Destroyed) {
            return Ok(true);
        }
        if self.suspended {
            if matches!(event, WindowEvent::Focused(_) | WindowEvent::Occluded(_)) {
                self.player.input.handle(&event, Rect::default());
            }
            return Ok(false);
        }
        #[cfg(target_arch = "wasm32")]
        if self.player.input.take_browser_blur() && !self.player.app.direct {
            self.player.app.open_pause()?;
        }
        let size = window.inner_size();
        let viewport = Rect::viewport(size.width, size.height);
        self.player.input.command_time = self.player.elapsed();
        self.player.input.handle(&event, viewport);
        match event {
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            WindowEvent::DroppedFile(path) => {
                self.player.app.dropped_pack(path);
                window.request_redraw();
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.player.input.remap(viewport);
                window.request_redraw();
            }
            WindowEvent::Focused(_) | WindowEvent::Occluded(_) => {
                if matches!(event, WindowEvent::Occluded(false)) {
                    window.request_redraw();
                }
                let focused = self.player.input.focused();
                self.player.app.focused = focused;
                if !focused && !self.player.app.direct {
                    self.player.app.open_pause()?;
                }
            }
            WindowEvent::RedrawRequested if self.player.input.occluded => {}
            WindowEvent::RedrawRequested => {
                #[cfg(target_arch = "wasm32")]
                if let Some(restored) = WEBGL_CONTEXT.get() {
                    self.release_renderer();
                    if restored {
                        self.start(event_loop)?;
                    }
                }
                #[cfg(target_arch = "wasm32")]
                if let Some(ready) = self.pending.take() {
                    self.renderer = Some(ready?);
                    if self.player.frames == 0 {
                        self.player.start = Instant::now();
                    }
                }
                if self.renderer.as_ref().is_some_and(Renderer::is_lost) {
                    self.release_renderer();
                    self.start(event_loop)?;
                }
                if self.renderer.is_none() && self.player.frames == 0 {
                    window.request_redraw();
                    return Ok(false);
                }
                #[cfg(target_arch = "wasm32")]
                if let Some(active) = BROWSER_FULLSCREEN.take() {
                    if self.player.app.menus.settings.fullscreen != active {
                        self.player.app.menus.settings.fullscreen = active;
                        self.player.app.save_preferences();
                    }
                }
                let input = &mut self.player.input;
                #[cfg(target_arch = "wasm32")]
                let tapped = input.tapped_field();
                if self.player.app.menus.handle_display_shortcut(input) {
                    #[cfg(not(target_arch = "wasm32"))]
                    self.player.app.save_preferences();
                    #[cfg(target_arch = "wasm32")]
                    display_event("ob-fullscreen");
                }
                let cursor_visible = self.player.system_cursor();
                if self.player.frame(self.renderer.as_mut())? {
                    return Ok(true);
                }
                if self.player.system_cursor() != cursor_visible {
                    window.set_cursor_visible(!cursor_visible);
                }
                let mode = match &self.player.app.competition {
                    Some(arena) => arena.text_input_mode(),
                    None => self.player.app.menus.text_input_mode(),
                };
                if self.text_mode.is_some() && mode.is_none() && !self.player.app.menus.active() {
                    self.player.input.release_keys();
                }
                #[cfg(not(target_arch = "wasm32"))]
                if mode != self.text_mode {
                    window.set_ime_allowed(mode.is_some());
                }
                #[cfg(target_arch = "wasm32")]
                if mode != self.text_mode || (tapped && mode.is_some()) {
                    crate::input::keyboard::focus(mode, tapped);
                }
                self.text_mode = mode;
                #[cfg(not(target_arch = "wasm32"))]
                self.adjust_screen();
                window.request_redraw();
            }
            _ => {}
        }
        Ok(false)
    }

    fn exit(&mut self, event_loop: &ActiveEventLoop, error: Option<anyhow::Error>) {
        self.error = error.or(self.player.stop(self.renderer.as_ref()).err());
        if let Some(e) = &self.error {
            eprintln!("Game stopped: {e:#}");
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(element) = doc.get_element_by_id("restart") {
                if let Some(error) = &self.error {
                    if let Some(status) = doc.get_element_by_id("reason") {
                        status.set_text_content(Some(&format!("{error:#}")));
                    }
                }
                let _ = element.remove_attribute("hidden");
            }
        }
        event_loop.exit();
    }
}

#[cfg(not(target_os = "android"))]
impl ApplicationHandler for Desktop {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !self.suspended {
            return;
        }
        self.suspended = false;
        self.player.app.focused = self.player.input.focused();
        if let Err(e) = self.start(event_loop) {
            self.exit(event_loop, Some(e));
        }
    }
    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        if self.suspended {
            return;
        }
        self.suspended = true;
        self.release_renderer();
        self.player.input.cancel_all();
        self.player.app.focused = false;
        if !self.player.app.direct {
            if let Err(e) = self.player.app.open_pause() {
                self.exit(event_loop, Some(e));
            }
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(window) = self.window.clone().filter(|w| w.id() == id) {
            match self.handle(event_loop, &window, event) {
                Ok(false) => {}
                Ok(true) => self.exit(event_loop, None),
                Err(e) => self.exit(event_loop, Some(e)),
            }
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        use winit::event_loop::ControlFlow;
        let hidden = self.suspended || self.player.input.occluded;
        match self.player.background(hidden) {
            Ok((true, _)) => self.exit(event_loop, None),
            Ok((false, next)) => {
                event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil))
            }
            Err(error) => self.exit(event_loop, Some(error)),
        }
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Err(e) = self.player.stop(self.renderer.as_ref()) {
            self.error = Some(e);
        }
    }
}

#[cfg(not(target_os = "android"))]
pub fn run(options: Options) -> Result<()> {
    let event_loop = EventLoop::new()?;
    let app = Desktop {
        player: Player::new(options)?,
        window: None,
        renderer: None,
        suspended: true,
        error: None,
        #[cfg(not(target_arch = "wasm32"))]
        fullscreen: false,
        text_mode: None,
        #[cfg(target_arch = "wasm32")]
        pending: Default::default(),
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut app = app;
        event_loop.run_app(&mut app)?;
        if let Some(e) = app.error {
            return Err(e);
        }
        if let Some(mut command) = app.player.app.pack_command(&app.player.options)? {
            drop(app);
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                return Err(command.exec().into());
            }
            #[cfg(not(unix))]
            command.spawn()?;
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        event_loop.spawn_app(app);
    }
    Ok(())
}
