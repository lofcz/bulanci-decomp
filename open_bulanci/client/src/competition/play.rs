mod optics;
mod pause;
mod results;
#[cfg(test)]
mod tests;
mod waiting;
mod watch;

use super::connection::Connection;
use super::controls::{bindings::Bindings, Controls};
use super::effects::Effects;
use super::hud::{widgets::*, Hud};
use super::observer::Observer;
use super::studio::Cast;
use super::world::{Camera, Scene};
use super::Font;
use crate::arena::RetailAssets;
use crate::audio::AudioManager;
use crate::gfx::{Canvas, Color};
use crate::input::{Input, TouchMode};
use anyhow::Result;
#[cfg(not(target_arch = "wasm32"))]
use bulanci_core::arena::host::Host;
use bulanci_core::arena::{
    combat::aim_at,
    net::{self, Feed as Perspective, LocalView, Sound},
    tape::{self, IndexedPlayback, Tape},
    Command, Frame, Match, Phase, Pilot, Point, Settings, HZ,
};
use std::time::Duration;
use winit::keyboard::KeyCode::*;

const TICK_UNITS: u128 = Duration::from_secs(1).as_nanos();
const MAX_ADVANCE: Duration = Duration::from_millis(250);
const VIEW_KEYS: [winit::keyboard::KeyCode; 5] = [Digit1, Digit2, Digit3, Digit4, Digit5];

pub(super) enum Source {
    Local(Match),
    #[cfg(not(target_arch = "wasm32"))]
    Host(Box<Host>),
    Remote(Box<Connection>),
    Replay(Box<IndexedPlayback>),
}

impl Source {
    pub fn play(
        settings: Settings,
        name: &str,
        watch: bool,
        host: Option<&str>,
        join: Option<&str>,
        broker: Option<(&str, &str)>,
    ) -> Result<Self> {
        if let Some(address) = join {
            let (address, room) =
                broker.map_or((address, None), |(server, room)| (server, Some(room)));
            return Ok(Self::Remote(Box::new(Connection::new(
                address, name, watch, room,
            )?)));
        }
        let seat = (!watch).then_some(name);
        if let Some(_address) = host {
            #[cfg(target_arch = "wasm32")]
            {
                let Some((server, room)) = broker else {
                    anyhow::bail!("Choose a room code and broker to host an arena");
                };
                return Ok(Self::Remote(Box::new(Connection::hosted(
                    server, room, name, watch, settings,
                )?)));
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let mut host = Host::bind(_address.parse()?, settings, seat, true)?;
                if let Some((server, room)) = broker {
                    let broker =
                        crate::gameplay::resolve(server, bulanci_core::transport::BROKER_PORT)?;
                    host.register(broker, room)?;
                } else {
                    host.advertise(name, 0)?;
                }
                eprintln!("Arena host listening on {}", host.local_addr()?);
                return Ok(Self::Host(Box::new(host)));
            }
        }
        let mut game = Match::new(settings, true)?;
        if let Some(name) = seat {
            game.assign(Pilot::human(0, name))?;
        }
        Ok(Self::Local(game))
    }

    pub fn replay(tape: Tape) -> Result<Self> {
        Ok(Self::Replay(Box::new(IndexedPlayback::new(tape)?)))
    }

    fn frame(&self) -> Option<&Frame> {
        Some(match self {
            Self::Local(game) => game.frame(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Host(host) => host.frame(),
            Self::Remote(link) => return link.link.client.latest(),
            Self::Replay(player) => player.frame(),
        })
    }

    fn seat(&self) -> Option<u8> {
        match self {
            Self::Remote(link) => link.link.seat,
            Self::Replay(_) => None,
            _ => self.frame()?.player(0).filter(|p| !p.bot).map(|p| p.id),
        }
    }

    fn recorded(&self) -> bool {
        match self {
            Self::Local(game) => game.recording(),
            Self::Remote(_) => false,
            _ => true,
        }
    }

    fn step(&mut self, local: Option<u8>, command: Command) -> Result<&Frame> {
        Ok(match self {
            Self::Local(game) => {
                if let Some(id) = local {
                    game.set(id, command)?;
                }
                game.step()?
            }
            #[cfg(not(target_arch = "wasm32"))]
            Self::Host(host) => host.step(command)?,
            Self::Replay(player) => player.advance()?,
            Self::Remote(_) => unreachable!(),
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Media<'a> {
    pub assets: Option<&'a RetailAssets>,
    pub audio: Option<&'a AudioManager>,
}

struct Feed {
    route: Perspective,
    preferred: Option<u8>,
    offline: LocalView,
    director: Observer,
    effects: Effects,
    hud: Hud,
    controls: Controls,
    local: Option<u8>,
    alive: bool,
    death_cam: bool,
    review_tick: Option<u32>,
    camera: Option<u8>,
    screen: Option<Frame>,
    result: Option<Box<Frame>>,
}

impl Feed {
    fn new(media: Media<'_>, zoom: Option<f32>, camera: Option<u8>) -> Result<Self> {
        let mut effects = Effects::new()?;
        if let Some(assets) = media.assets {
            effects.attach(assets);
        }
        Ok(Self {
            route: Perspective::Delayed,
            preferred: None,
            offline: LocalView::default(),
            director: Observer::default(),
            effects,
            hud: Hud::default(),
            controls: Controls::new(zoom),
            local: None,
            alive: false,
            death_cam: false,
            review_tick: None,
            camera,
            screen: None,
            result: None,
        })
    }

    fn listen(&mut self, media: Media<'_>, frame: &Frame, extra: &[Sound]) {
        let (Some(audio), Some(assets)) = (media.audio, media.assets) else {
            return;
        };
        if self.director.reviewing() && self.observing() {
            return;
        }
        if self.review_tick.take().is_some() {
            audio.stop_arena();
        }
        let (ear, yaw) = if let Some(actor) = self.route.target().and_then(|id| frame.player(id)) {
            (aim_at(actor), self.controls.camera.yaw)
        } else {
            let camera = self.director.camera();
            let [x, y, z] = camera.center.map(|v| v.round() as i32);
            (Point::new(x, y, z), camera.yaw)
        };
        audio.arena_frame(assets, frame, extra, ear, yaw);
    }

    fn observe(
        &mut self,
        media: Media<'_>,
        frame: &Frame,
        extra: &[Sound],
        seat: Option<u8>,
        route: Perspective,
    ) {
        if self.local != seat || self.route != route {
            if let Some(audio) = media.audio {
                audio.stop_arena();
            }
            self.review_tick = None;
            self.effects.reset();
            self.preferred = route.target().filter(|&id| Some(id) != seat);
            self.route = route;
            self.director = Observer::default();
            self.alive = false;
            self.death_cam = false;
            self.hud = Hud::default();
            self.controls.clear();
            self.local = seat;
            self.result = None;
        }
        self.capture_result(frame);
        self.director.push_with_sound(frame, extra);
        if self.route == Perspective::Delayed && seat.is_some() {
            self.director.set_delay(net::SPECTATOR_DELAY / HZ);
        }
        self.effects.observe(frame);
        if let Some(actor) = seat.and_then(|id| frame.player(id)) {
            self.hud.follow(actor.id, self.route.target());
            self.hud.observe(frame, actor.id);
            if actor.alive() && self.death_cam {
                self.director.key(KeyL, true);
                self.death_cam = false;
            }
            if self.alive && !actor.alive() && frame.phase != Phase::Finished {
                self.death_cam = self.director.death_cam(actor.id);
            }
            self.alive = actor.alive();
        } else if self.camera.is_some() && frame.players.iter().any(|actor| actor.visible) {
            if let Some(view) = self.camera.take() {
                self.director.key(VIEW_KEYS[usize::from(view - 1)], true);
            }
        }
        self.listen(media, frame, extra);
    }

    fn capture_result(&mut self, frame: &Frame) {
        if frame.phase != Phase::Finished {
            self.result = None;
        } else if self.result.is_none() {
            self.result = Some(Box::new(frame.clone()));
        }
    }

    fn from_game(&mut self, media: Media<'_>, frame: &Frame, seat: Option<u8>) {
        if let Some(id) = seat {
            let (route, personal, sounds) = self.offline.sample(frame, id, self.preferred);
            self.observe(media, &personal, &sounds, seat, route);
            self.screen = Some(personal);
        } else {
            self.offline = LocalView::default();
            self.observe(media, frame, &[], None, Perspective::Delayed);
            self.screen = None;
        }
    }

    fn observing(&self) -> bool {
        self.route == Perspective::Delayed || self.death_cam
    }

    fn focus(&mut self, media: Media<'_>, dt: Duration) {
        if self.observing() {
            let before = self.director.frame().map(|frame| frame.tick);
            self.director.update(dt);
            self.listen_review(media, before);
        } else if let Some(frame) = &self.screen {
            if let Some(player) = self.route.target().and_then(|id| frame.player(id)) {
                self.controls.focus(frame, player, dt);
            }
        }
    }

    fn listen_review(&mut self, media: Media<'_>, before: Option<u32>) {
        let (Some(audio), Some(assets)) = (media.audio, media.assets) else {
            return;
        };
        if !self.director.reviewing() {
            if self.review_tick.take().is_some() {
                audio.stop_arena();
            }
            return;
        }
        let (Some(from), Some(frame)) = (before, self.director.frame()) else {
            return;
        };
        let through = frame.tick;
        let jumped = self.review_tick.replace(through) != Some(from);
        let paused = self.director.review_paused();
        if jumped || paused {
            audio.stop_arena();
        }
        if paused {
            return;
        }
        let after = if jumped { from.saturating_sub(1) } else { from };
        let camera = self.director.camera();
        let [x, y, z] = camera.center.map(|v| v.round() as i32);
        let ear = Point::new(x, y, z);
        for (frame, sounds) in self.director.review_frames(after, through) {
            audio.arena_frame(assets, frame, sounds, ear, camera.yaw);
        }
    }

    fn sample(&mut self, input: &Input) -> bool {
        let back = input.just_pressed(Escape);
        if self.observing() {
            if let (Some(frame), Some(local)) = (&self.screen, self.local) {
                let vote = watch::vote(frame, local, input);
                self.controls.watch(vote);
                if vote != bulanci_core::arena::VoteCommand::None {
                    return false;
                }
            } else {
                self.controls.clear();
            }
            let director = &mut self.director;
            if back && director.dismiss() {
                return false;
            }
            let (x, y) = input.pressed_at.unwrap_or(input.mouse);
            let click = input.left_pressed && !input.pointer_cancelled;
            if back || click && director.exit_hit(x as i32, y as i32) {
                if self.death_cam {
                    self.death_cam = false;
                    director.key(KeyL, true);
                    return false;
                }
                return true;
            }
            if input.focused() {
                for &key in &input.pressed {
                    director.key(key, true);
                }
                if input.wheel != 0. {
                    director.wheel(input.wheel);
                }
                if click {
                    director.click(x as i32, y as i32);
                }
                if input.pointer_moved && input.left_down {
                    director.drag(input.mouse.0 as i32, input.mouse.1 as i32);
                } else if input.pointer_moved && input.inside {
                    director.hover(input.mouse.0 as i32, input.mouse.1 as i32);
                }
            }
            if input.pointer_cancelled || input.focus_lost {
                director.release();
            } else if input.left_released {
                director.release_at(input.mouse.0 as i32, input.mouse.1 as i32);
            } else if !input.left_down {
                director.release();
            }
            for key in [KeyW, KeyA, KeyS, KeyD, KeyZ, KeyX] {
                if !input.down(key) || !input.focused() {
                    director.key(key, false);
                }
            }
        } else if let (Some(frame), Some(id)) = (&self.screen, self.local) {
            if back {
                self.controls.clear();
                return !self.hud.back();
            }
            if let Some(player) = frame.player(id) {
                let vote = self.hud.update(frame, id, input);
                if let Perspective::Following(target) = self.route {
                    if !self.hud.modal() {
                        if let Some(next) = watch::select(frame, id, target, input) {
                            self.preferred = Some(next);
                        }
                    }
                }
                self.controls
                    .sample(frame, player, input, self.hud.modal(), vote);
                if let Some(weapon) = self.hud.purchase() {
                    self.controls.buy(weapon);
                }
                if let Some(weapon) = self.hud.chosen_weapon() {
                    self.controls.equip(weapon);
                }
                if self.hud.dropped() {
                    self.controls.drop_bomb();
                }
            }
        } else {
            return back;
        }
        false
    }

    fn view(&self) -> Option<(&Frame, Camera, Option<u8>)> {
        if self.observing() {
            let frame = if self.route == Perspective::Delayed && !self.director.reviewing() {
                self.screen.as_ref().or_else(|| self.director.frame())
            } else {
                self.director.frame()
            };
            Some((frame?, self.director.camera(), None))
        } else {
            Some((
                self.screen.as_ref()?,
                self.controls.camera,
                self.route.target(),
            ))
        }
    }

    fn scene(
        &self,
        canvas: &mut Canvas,
        cast: &Cast,
        frame: &Frame,
        camera: Camera,
        seat: Option<u8>,
    ) -> Option<Point> {
        let mut scene = Scene::new(camera, frame);
        let mut impact = None;
        if let Some(actor) = seat.and_then(|id| frame.player(id)) {
            scene.focus(actor.pos);
            if self.local == seat {
                if let Some(view) = optics::exposure(&self.controls, frame, actor, &self.effects) {
                    scene.exposure = Some((view.target, view.radius));
                    impact = view.impact.then_some(view.target);
                }
            }
        }
        cast.scene(&mut scene, camera, frame, seat);
        self.effects.scene(&mut scene, frame, camera, cast);
        canvas.world = Some(scene);
        impact
    }

    fn draw(&self, canvas: &mut Canvas, font: &Font, cast: &Cast) {
        let Some((frame, camera, seat)) = self.view() else {
            canvas.draw_rectangle(0, 0, 800, 600, INK);
            font.center(canvas, 400, 270, "Connecting to arena", WHITE);
            return;
        };
        let impact = self.scene(canvas, cast, frame, camera, seat);
        self.effects.overlay(canvas, frame, camera, seat);
        if let Some(id) = self.local.filter(|_| seat.is_some()) {
            if self.alive && !self.hud.modal() {
                if let Some(actor) = frame.player(id) {
                    optics::sight(canvas, font, &self.controls, frame, actor, impact);
                    self.controls.crosshair(canvas, frame, actor);
                }
            }
            self.hud.draw(canvas, font, frame, id, &self.controls, cast);
            if let Perspective::Following(target) = self.route {
                if !self.hud.modal() && frame.phase == Phase::Live {
                    watch::ribbon(canvas, font, frame, target);
                }
            }
        } else {
            self.director.draw(canvas, font);
            if let (Some(screen), Some(local)) = (&self.screen, self.local) {
                watch::prompt(canvas, font, screen, local);
            }
        }
    }
}

pub(super) struct Play {
    source: Source,
    feed: Feed,
    menu: Option<pause::Menu>,
    capture_click: bool,
    touch_pad: bool,
    elapsed: Duration,
    budget: u128,
    seek: Option<u32>,
    finished: Option<u32>,
    results: results::Summary,
    name: String,
    stats: bool,
    frame_time: f32,
}

impl Play {
    pub fn new(
        source: Source,
        name: String,
        media: Media<'_>,
        zoom: Option<f32>,
        camera: Option<u8>,
    ) -> Result<Self> {
        let mut feed = Feed::new(media, zoom, camera)?;
        if let Source::Replay(archive) = &source {
            feed.director.set_recording(archive.duration());
        }
        if let Some(frame) = source.frame() {
            feed.from_game(media, frame, source.seat());
            feed.focus(media, Duration::ZERO);
        }
        Ok(Self {
            source,
            feed,
            menu: None,
            capture_click: false,
            touch_pad: false,
            elapsed: Duration::ZERO,
            budget: 0,
            seek: None,
            finished: None,
            results: results::Summary::default(),
            name,
            stats: false,
            frame_time: 0.,
        })
    }

    pub fn with_bindings(mut self, bindings: Bindings) -> Self {
        self.feed.controls.bindings = bindings;
        self
    }

    pub fn bindings(&self) -> Bindings {
        self.feed.controls.bindings
    }

    pub fn text_query(&self) -> Option<&str> {
        if self.show_results() || self.menu.is_some() || self.feed.observing() {
            return None;
        }
        self.feed.hud.query()
    }

    pub fn touch_mode(&self) -> TouchMode {
        if self.show_results()
            || self.menu.is_some()
            || self.feed.observing()
            || self.feed.hud.modal()
            || !self.feed.alive
        {
            TouchMode::Pointer
        } else {
            TouchMode::Arena {
                team: self
                    .feed
                    .screen
                    .as_ref()
                    .is_some_and(|f| f.mode.team_play()),
            }
        }
    }

    pub fn online(&self) -> bool {
        match self.source {
            Source::Remote(_) => true,
            #[cfg(not(target_arch = "wasm32"))]
            Source::Host(_) => true,
            _ => false,
        }
    }

    fn set_role(&mut self, media: Media<'_>) -> Result<()> {
        if let Source::Local(game) = &mut self.source {
            let seat = self.feed.local.is_none().then_some(0);
            let pilot = if seat.is_some() {
                Pilot::human(0, &self.name)
            } else {
                Pilot::bot(0)
            };
            game.assign(pilot)?;
            self.feed.from_game(media, game.frame(), seat);
            self.feed.focus(media, Duration::ZERO);
        }
        Ok(())
    }

    fn ended(&self) -> bool {
        match &self.source {
            Source::Replay(archive) => archive.frame().tick == archive.duration(),
            Source::Local(_)
                if self.feed.local.is_some() && self.feed.route == Perspective::Delayed =>
            {
                self.feed
                    .screen
                    .as_ref()
                    .is_some_and(|f| f.phase == Phase::Finished)
            }
            #[cfg(not(target_arch = "wasm32"))]
            Source::Host(host) => self.finished.is_some_and(|end| {
                host.frame().tick >= end + net::SPECTATOR_DELAY + net::SNAPSHOT_INTERVAL
            }),
            _ => self
                .source
                .frame()
                .is_some_and(|f| f.phase == Phase::Finished),
        }
    }

    pub fn at_limit(&self, limit: Option<u64>) -> bool {
        self.ended()
            || self
                .source
                .frame()
                .is_some_and(|f| limit.is_some_and(|n| u64::from(f.tick) >= n))
    }

    fn seek_recording(&mut self, media: Media<'_>) -> Result<bool> {
        let Source::Replay(archive) = &mut self.source else {
            return Ok(false);
        };
        const PREVIEW: u32 = HZ * 6;
        const SLICE: Duration = Duration::from_millis(6);
        if let Some(target) = self.feed.director.take_seek() {
            let now = archive.frame().tick;
            let nearby = (now..=now + PREVIEW).contains(&target);
            if !nearby || self.seek.is_some() {
                let restored = archive.restore(target.saturating_sub(PREVIEW))?;
                self.feed.capture_result(restored);
                self.feed.director.reset_timeline();
                self.feed.director.push_with_sound(restored, &[]);
                self.feed.effects.observe(restored);
            }
            self.seek = Some(target);
            self.feed.review_tick = None;
            self.budget = 0;
            if let Some(audio) = media.audio {
                audio.stop_arena();
            }
        }
        let Some(target) = self.seek else {
            return Ok(false);
        };
        let started = web_time::Instant::now();

        while archive.frame().tick < target {
            let frame = archive.advance()?;
            self.feed.capture_result(frame);
            if frame.tick + PREVIEW >= target {
                self.feed.director.push_with_sound(frame, &[]);
                self.feed.effects.observe(frame);
            } else {
                self.feed.director.index_recording(frame);
            }
            if frame.tick.is_multiple_of(8) && started.elapsed() >= SLICE {
                break;
            }
        }
        if archive.frame().tick == target {
            self.seek = None;
            if std::mem::take(&mut self.results.events) {
                self.feed.director.key(KeyB, true);
            }
            self.feed.focus(media, Duration::ZERO);
        }
        Ok(true)
    }

    fn sample(&mut self, media: Media<'_>, input: &Input) -> Result<bool> {
        self.touch_pad = input.arena_touch().is_some();
        if let Some(menu) = &mut self.menu {
            if let Some(action) = menu.input(input, &mut self.feed.controls.bindings) {
                self.menu = None;
                self.capture_click = input.left_down;
                match action {
                    pause::Action::Resume => (),
                    pause::Action::Switch => self.set_role(media)?,
                    pause::Action::Leave => return Ok(true),
                }
            }
            return Ok(false);
        }
        let click = input.left_pressed && !input.pointer_cancelled;
        let (x, y) = input.pressed_at.unwrap_or(input.mouse);
        if self.source.frame().is_none() {
            return Ok(input.just_pressed(Escape)
                || (click && (308.0..492.0).contains(&x) && (301.0..347.0).contains(&y)));
        }
        if self.capture_click {
            self.capture_click = input.left_down;
            if self.capture_click {
                return Ok(false);
            }
        }
        if self.show_results() {
            return self.result_input(media, input);
        }
        if input.just_pressed(F9) && matches!(self.source, Source::Local(_)) && !self.ended() {
            self.set_role(media)?;
            return Ok(false);
        }
        let button = !self.feed.observing()
            && click
            && (720.0..788.0).contains(&x)
            && (12.0..46.0).contains(&y);
        let configure = input.just_pressed(F2) && !self.feed.observing() && !self.ended();
        if !button && !configure && !self.feed.sample(input) {
            return Ok(false);
        }
        if self.ended()
            || matches!(self.source, Source::Replay(_))
            || matches!(self.source, Source::Remote(_)) && self.feed.local.is_none()
        {
            return Ok(true);
        }

        self.feed.hud.dismiss();
        self.feed.controls.clear();
        self.feed.director.release();
        for key in [KeyW, KeyA, KeyS, KeyD, KeyZ, KeyX] {
            self.feed.director.key(key, false);
        }
        let mut menu = pause::Menu::new(&self.source);
        if configure {
            menu.configure(self.bindings());
        }
        self.menu = Some(menu);
        if let Some(audio) = media.audio {
            audio.stop_arena();
        }
        Ok(false)
    }

    pub fn update(
        &mut self,
        media: Media<'_>,
        input: &Input,
        dt: Duration,
        limit: Option<u64>,
    ) -> Result<bool> {
        self.elapsed += dt;
        if dt != Duration::ZERO {
            let time = dt.as_secs_f32();
            self.frame_time = if self.frame_time == 0. {
                time
            } else {
                self.frame_time + (time - self.frame_time) * 0.1
            };
        }
        if input.just_pressed(F3) && !self.menu.as_ref().is_some_and(pause::Menu::assigning) {
            self.stats = !self.stats;
        }
        if !self.ended() {
            match &mut self.source {
                Source::Remote(link) => {
                    link.poll(self.elapsed, |frame, sounds, id, view| {
                        self.feed.observe(media, frame, sounds, id, view);
                        if view == Perspective::Delayed {
                            self.feed.director.set_delay(net::SPECTATOR_DELAY / HZ);
                        }
                    })?;
                    self.feed.screen = link.view(self.elapsed);
                }
                #[cfg(not(target_arch = "wasm32"))]
                Source::Host(host) => host.poll()?,
                _ => {}
            }
        }
        let paused = self.menu.is_some();
        if self.sample(media, input)? {
            if let Some(audio) = media.audio {
                audio.stop_arena();
            }
            return Ok(true);
        }
        if self.show_results() || (paused || self.menu.is_some()) && !self.online() {
            return Ok(false);
        }
        if let Source::Replay(archive) = &mut self.source {
            if self.seek.is_none() && archive.indexed_tick() < archive.duration() {
                let started = web_time::Instant::now();
                let budget =
                    Duration::from_millis(if self.feed.director.browsing() { 3 } else { 1 });
                while let Some(frame) = archive.index_next()? {
                    self.feed.director.scan(frame);
                    if started.elapsed() >= budget {
                        break;
                    }
                }
            }
        }
        if self.seek_recording(media)? {
            return Ok(false);
        }
        let mut command = self.feed.controls.pending();
        let ended = self.ended();
        if let Source::Remote(link) = &mut self.source {
            link.link.client.follow(self.feed.preferred);
            if !ended && link.send(self.elapsed, command)? {
                self.feed.controls.consume();
                self.feed.screen = link.view(self.elapsed);
            }
        } else if !ended {
            let speed = if matches!(self.source, Source::Replay(_)) {
                self.feed.director.playback_speed()
            } else {
                4
            };
            self.budget += dt.min(MAX_ADVANCE).as_nanos() * u128::from(HZ) * u128::from(speed) / 4;
            while self.budget >= TICK_UNITS && !self.at_limit(limit) {
                let seat = self.feed.local;
                let frame = self.source.step(seat, command)?;
                if frame.phase == Phase::Finished && self.finished.is_none() {
                    self.finished = Some(frame.tick);
                }
                self.feed.from_game(media, frame, seat);
                self.feed.controls.consume();
                command = Command {
                    mx: command.mx,
                    my: command.my,
                    walk: command.walk,
                    scoped: command.scoped,
                    aim: command.aim,
                    fire: command.fire,
                    interact: command.interact,
                    ..Command::default()
                };
                self.budget -= TICK_UNITS;
                if self.ended() {
                    self.budget = 0;
                    break;
                }
            }
        }
        self.feed.focus(media, dt.min(MAX_ADVANCE));
        Ok(false)
    }

    pub fn close(mut self) -> Result<Option<Tape>> {
        if self.results.save {
            if let Source::Replay(archive) = self.source {
                return Ok(Some(archive.into_tape()));
            }
        }
        self.finish()
    }

    pub fn finish(&mut self) -> Result<Option<Tape>> {
        if let Some(frame) = self.source.frame() {
            let hash = tape::digest(frame)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            let kind = if matches!(self.source, Source::Remote(_)) {
                "Received"
            } else {
                "Confirmed"
            };
            eprintln!("{kind} arena tick {}   {hash}", frame.tick);
        }
        match &mut self.source {
            Source::Local(game) => game.finish(),
            #[cfg(not(target_arch = "wasm32"))]
            Source::Host(host) => host.finish(),
            _ => Ok(None),
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, font: &Font, cast: &Cast) {
        if let Source::Remote(link) = &self.source {
            if self.source.frame().is_none() {
                waiting::draw(canvas, font, link, self.elapsed);
                return;
            }
        }
        if self.show_results() {
            self.draw_results(canvas, font, cast);
            return;
        }
        self.feed.draw(canvas, font, cast);
        if !self.feed.observing() && (!self.touch_pad || self.touch_mode() == TouchMode::Pointer) {
            let mut d = Deck { canvas, font };
            d.panel(720, 12, 68, 34, INK);
            d.center(754, 29, if self.ended() { "Leave" } else { "Menu" }, WHITE);
        }
        if let Some(menu) = &self.menu {
            menu.draw(canvas, font, self);
            return;
        }
        if matches!(&self.source, Source::Remote(link) if link.reconnecting()) {
            let mut d = Deck { canvas, font };
            d.panel(262, 118, 276, 42, INK);
            d.fill(262, 118, 3, 42, GOLD);
            d.center(400, 139, "Reconnecting to arena", GOLD);
        }
        if let Some(target) = self.seek {
            canvas.draw_rectangle(264, 258, 272, 74, INK);
            font.center(canvas, 400, 274, "Finding replay frame", WHITE);
            font.center(
                canvas,
                400,
                299,
                &format!(
                    "{}   /   {}",
                    stamp(self.source.frame().unwrap().tick / HZ),
                    stamp(target / HZ)
                ),
                GOLD,
            );
            return;
        }
        if !self.stats {
            return;
        }
        let Some(frame) = self.source.frame() else {
            return;
        };
        let rate = if self.frame_time > 0. {
            self.frame_time.recip().round() as u32
        } else {
            0
        };
        let mut lines = vec![
            format!("{rate} fps    {HZ} Hz"),
            format!("Tick  {}", frame.tick),
        ];
        match &self.source {
            Source::Local(_) => lines.push("Local".into()),
            Source::Replay(archive) => lines.push(format!("Tape   {} s", archive.duration() / HZ)),
            #[cfg(not(target_arch = "wasm32"))]
            Source::Host(host) => {
                lines.push(format!("Host    {} online", host.active()));
                lines.push(format!("{} watching", host.observers()));
            }

            Source::Remote(link) => {
                let client = &link.link.client;
                lines.push(format!("{:?}", link.route()));
                let ms = |ticks| ticks * 1000u32 / HZ;
                lines.push(format!("Delay   {} ms", ms(client.latency_ticks())));
                lines.push(format!("Jitter   {} ms", ms(client.jitter_ticks())));
                lines.push(format!("Lead   {} ticks", client.input_lead()));
                lines.push(format!(
                    "Gaps   {:.1}%",
                    link.gaps as f32 * 100. / link.steps.max(1) as f32
                ));
            }
        }
        let line_height = font.height() + 2;
        let width = lines.iter().map(|s| font.width(s)).max().unwrap_or(0) + 18;
        canvas.draw_rectangle(12, 168, width, line_height * lines.len() as i32 + 12, GLASS);
        for (i, s) in lines.iter().enumerate() {
            font.text(
                canvas,
                21,
                174 + line_height * i as i32,
                s,
                if i == 0 { AQUA } else { WHITE },
            );
        }
    }
}

#[cfg(test)]
#[test]
fn selected_camera_waits_until_the_spectator_delay_reveals_players() -> Result<()> {
    use bulanci_core::arena::{Arena, Mode};
    let media = Media {
        assets: None,
        audio: None,
    };
    let mut feed = Feed::new(media, None, Some(2))?;
    let mut live = Arena::new(Settings::new(Mode::Tdm))?.frame;
    let mut standby = live.clone();
    for player in &mut standby.players {
        player.visible = false;
    }
    feed.observe(media, &standby, &[], None, Perspective::Delayed);
    assert_eq!(feed.camera, Some(2));
    live.tick += net::SPECTATOR_DELAY;
    feed.observe(media, &live, &[], None, Perspective::Delayed);
    assert_eq!(feed.camera, None);
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
#[ignore = "requires the supplied executable in orig"]
fn observer_audio_replays_only_recorded_cues_and_discards_seeked_frames() -> Result<()> {
    use bulanci_core::arena::{net::SoundKind, Arena, Mode, Weapon};
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    let assets = RetailAssets::load(&path)?;
    let audio = AudioManager::idle_arena();
    let media = Media {
        assets: Some(&assets),
        audio: Some(&audio),
    };
    let mut feed = Feed::new(media, None, None)?;
    let mut frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    frame.phase = Phase::Live;
    let present = |feed: &mut Feed, frame: &mut Frame, tick, kind: Option<SoundKind>| {
        frame.tick = tick;
        let sound = kind.map(|kind| Sound {
            tick,
            kind,
            bearing: 0,
            strength: 255,
        });
        feed.observe(media, frame, sound.as_slice(), None, Perspective::Delayed);
    };
    let mut original = Vec::new();
    for tick in 1..=4 * HZ {
        let kind = match tick {
            2 => Some(SoundKind::Dash),
            5 => Some(SoundKind::Shot(Weapon::Sniper)),
            HZ => Some(SoundKind::Blast(Weapon::Rocket)),
            _ => None,
        };
        present(&mut feed, &mut frame, tick, kind);
        if tick == 5 {
            original = audio.arena_mix().1;
            assert!(original.iter().any(|&v| v != 0));
        }
    }
    feed.director.key(Home, true);
    feed.focus(media, Duration::ZERO);
    assert_eq!(audio.arena_mix(), (0, vec![]));
    present(&mut feed, &mut frame, 4 * HZ + 1, Some(SoundKind::Light));
    assert_eq!(audio.arena_mix(), (0, vec![]));
    feed.director.key(Space, true);
    feed.focus(media, Duration::from_millis(100));
    let (active, replayed) = audio.arena_mix();
    assert_eq!(active, 2);
    assert!(replayed == original);
    feed.focus(media, Duration::ZERO);
    assert_eq!(audio.arena_mix().0, 2);
    feed.director.key(ArrowRight, true);
    feed.focus(media, Duration::ZERO);
    assert_eq!(audio.arena_mix(), (0, vec![]));
    feed.director.key(KeyL, true);
    feed.focus(media, Duration::ZERO);
    present(&mut feed, &mut frame, 4 * HZ + 2, Some(SoundKind::Dash));
    assert_eq!(audio.arena_mix().0, 1);
    Ok(())
}
