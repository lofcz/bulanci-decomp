mod connection;
mod controls;
mod discovery;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod editor;
mod effects;
mod hud;
mod launcher;
mod lobby;
mod observer;
mod play;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod portal_tests;
mod rendezvous;
mod search;
mod studio;
mod tiles;
pub(crate) mod world;

use crate::app::ClientApp;
use crate::font::{BitmapFont, BitmapFontProvider};
use crate::gfx::{Canvas, Color};
use crate::input::{Input, TouchMode};
use crate::options::Options;
use crate::settings::SettingsStore;
use anyhow::{Context, Result};
use bulanci_core::arena::{tape::Tape, HZ};
use controls::bindings::Bindings;
use lobby::{Action, Lobby};
use play::{Media, Play, Source};
use std::time::Duration;
use studio::Cast;

pub(crate) const SAVED_GAME: &str = "LastArena";

pub(crate) struct Competition {
    bindings: Bindings,
    lobby: Lobby,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    editor: Option<editor::Editor>,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    editor_direct: bool,
    current: Option<Play>,
    last: Option<Tape>,
    cast: Cast,
    direct: bool,
    headless: bool,
    limit: Option<u64>,
    #[cfg(not(target_arch = "wasm32"))]
    output: Option<std::path::PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    saved: usize,
}

impl Competition {
    fn new(options: &Options, media: Media<'_>, storage: &dyn SettingsStore) -> Result<Self> {
        let direct = options.arena.is_some();
        let cast = Cast::load()?;
        let bindings = Bindings::load(storage);
        let current = if direct {
            let name = options.name.clone().unwrap_or_else(|| "Bulík".to_owned());
            #[cfg(not(target_arch = "wasm32"))]
            let tape = options.replay.as_deref().map(Tape::load).transpose()?;
            #[cfg(target_arch = "wasm32")]
            let tape = (!options.files.replay.is_empty())
                .then(|| Tape::decode(&options.files.replay))
                .transpose()?;
            let src = if let Some(tape) = tape {
                Source::replay(tape)?
            } else {
                Source::play(
                    options.arena_settings()?,
                    &name,
                    options.observer,
                    options.host.as_deref(),
                    options.join.as_deref(),
                    options.broker.as_deref().zip(options.room.as_deref()),
                )?
            };
            Some(Play::new(src, name, media, options.zoom, options.camera)?.with_bindings(bindings))
        } else {
            None
        };
        let last = if !direct {
            storage
                .get_bytes(SAVED_GAME)
                .and_then(|b| Tape::decode(&b).ok())
        } else {
            None
        };
        let mut lobby = Lobby::default();
        lobby.last_replay = last.is_some();
        lobby.configure(options)?;
        Ok(Self {
            bindings,
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            editor_direct: options.editor.is_some(),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            editor: options
                .editor
                .as_deref()
                .map(|path| {
                    editor::Editor::open(
                        path,
                        options
                            .level
                            .as_deref()
                            .map(bulanci_core::arena::map_id)
                            .transpose()?
                            .unwrap_or(0),
                    )
                })
                .transpose()?,
            current,
            cast,
            last,
            lobby,
            direct,
            limit: options.ticks,
            headless: options.headless,
            #[cfg(not(target_arch = "wasm32"))]
            output: options.record.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            saved: 0,
        })
    }

    pub(crate) fn draw(&self, canvas: &mut Canvas, fonts: &BitmapFontProvider) {
        let font = Font(&fonts.large);
        if let Some(game) = &self.current {
            game.draw(canvas, &font, &self.cast);
        } else {
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            if let Some(editor) = &self.editor {
                return editor.draw(canvas, &font, &self.cast);
            }
            self.lobby.draw(canvas, &font);
        }
    }

    pub(crate) fn touch_mode(&self) -> TouchMode {
        self.current
            .as_ref()
            .map_or(TouchMode::Pointer, Play::touch_mode)
    }

    #[cfg(target_os = "android")]
    pub(crate) fn text_edit(&self) -> Option<(&'static str, String)> {
        if let Some(play) = &self.current {
            play.text_query().map(|text| ("text", text.into()))
        } else {
            self.lobby.text_edit()
        }
    }

    pub(crate) fn text_input_mode(&self) -> Option<&'static str> {
        if let Some(play) = &self.current {
            play.text_query().map(|_| "text")
        } else {
            self.lobby.text_input_mode()
        }
    }

    pub(crate) fn network_interval(&self) -> Option<Duration> {
        self.current
            .as_ref()
            .filter(|p| p.online())
            .map(|_| Duration::from_secs_f64(1. / f64::from(HZ)))
    }

    pub(crate) fn finish(&mut self, storage: &dyn SettingsStore) -> Result<()> {
        let Some(play) = self.current.take() else {
            return Ok(());
        };
        let Some(tape) = play.close()? else {
            return Ok(());
        };
        if tape.ticks == 0 {
            return Ok(());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.direct && self.output.is_none() {
            return Ok(());
        }
        let bytes = tape.encode()?;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &self.output {
            let path = crate::gameplay::save_round(&bytes, path, &mut self.saved)?;
            eprintln!("Arena recording saved to {}", path.display());
        }
        if !self.direct {
            storage.set_bytes(SAVED_GAME, &bytes);
            self.last = Some(tape);
            self.lobby.last_replay = true;
        }
        #[cfg(target_arch = "wasm32")]
        crate::asset::web_bridge::publish_replay(bytes, false);
        Ok(())
    }

    fn start(&self, action: Action, media: Media<'_>) -> Result<Play> {
        let (source, name) = match action {
            Action::Back => unreachable!(),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            Action::EditMap(_) => unreachable!(),
            Action::Start {
                settings,
                name,
                watch,
                host,
                join,
                room,
            } => (
                Source::play(
                    settings,
                    &name,
                    watch,
                    host.as_deref()
                        .map(|bind| if room.is_some() { "0.0.0.0:0" } else { bind }),
                    join.as_deref(),
                    host.as_deref().or(join.as_deref()).zip(room.as_deref()),
                )?,
                name,
            ),
            Action::Replay => (
                Source::replay(self.last.clone().context("No replay yet")?)?,
                String::new(),
            ),
        };
        Ok(Play::new(source, name, media, None, None)?.with_bindings(self.bindings))
    }

    fn update(
        &mut self,
        media: Media<'_>,
        storage: &dyn SettingsStore,
        input: &Input,
        dt: Duration,
    ) -> Result<bool> {
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        if self.current.is_none() {
            if let Some(editor) = &mut self.editor {
                match editor.update(input, dt) {
                    editor::Action::Play(settings, level) => {
                        use bulanci_core::arena::{Match, Pilot};
                        let mut game = Match::playtest(settings, level)?;
                        let name = "Playtest";
                        game.assign(Pilot::human(0, name))?;
                        self.current = Some(
                            Play::new(Source::Local(game), name.to_owned(), media, None, None)?
                                .with_bindings(self.bindings),
                        );
                    }
                    editor::Action::Exit => {
                        if self.editor_direct {
                            self.direct = true;
                            return Ok(true);
                        }
                        self.editor = None;
                    }
                    editor::Action::None => {}
                }
                return Ok(false);
            }
        }
        if let Some(game) = &mut self.current {
            let result = game.update(media, input, dt, self.limit);
            if self.bindings != game.bindings() {
                self.bindings = game.bindings();
                self.bindings.save(storage);
            }
            match result {
                Ok(false) => {
                    return Ok((self.limit.is_some() || self.headless) && game.at_limit(self.limit))
                }
                Ok(true) if self.direct => return Ok(true),
                Err(e) if self.direct => return Err(e),
                Err(e) => self.lobby.error = Some(e.to_string()),
                Ok(true) => {}
            }
            self.finish(storage)?;
        } else if let Some(action) = self.lobby.update(input, dt) {
            if matches!(action, Action::Back) {
                #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
                if self.lobby.switch.is_some() {
                    self.direct = true;
                }
                return Ok(true);
            }
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            if let Action::EditMap(id) = action {
                match editor::Editor::open(std::path::Path::new(""), id) {
                    Ok(editor) => self.editor = Some(editor),
                    Err(err) => self.lobby.error = Some(err.to_string()),
                }
                return Ok(false);
            }
            match self.start(action, media) {
                Ok(game) => {
                    self.current = Some(game);
                    self.lobby.error = None;
                }
                Err(e) => self.lobby.error = Some(e.to_string()),
            }
        }
        Ok(false)
    }
}

impl ClientApp {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub(crate) fn dropped_pack(&mut self, path: std::path::PathBuf) {
        if let Some(arena) = &mut self.competition {
            if arena.current.is_none()
                && arena.editor.is_none()
                && path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("pack"))
            {
                arena.lobby.show_packs(Some(path));
            }
        }
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub(crate) fn pack_command(&self, options: &Options) -> Result<Option<std::process::Command>> {
        self.competition
            .as_ref()
            .and_then(|arena| arena.lobby.switch.as_ref())
            .map(|switch| switch.command(options))
            .transpose()
    }

    #[cfg(target_os = "android")]
    pub(crate) fn can_open_recording(&self) -> bool {
        self.exit_at_ms.is_none()
            && self.game.session.is_none()
            && matches!(
                self.phase,
                crate::state::AppPhase::Menu | crate::state::AppPhase::Intro
            )
            && self
                .competition
                .as_ref()
                .is_none_or(|arena| arena.current.is_none())
    }

    #[cfg(target_os = "android")]
    pub(crate) fn play_arena_recording(&mut self, tape: Tape) -> Result<()> {
        let media = Media {
            audio: self.audio.as_ref(),
            assets: self.game.retail.as_ref(),
        };
        let game = Play::new(Source::replay(tape)?, String::new(), media, None, None)?;
        if self.competition.is_none() {
            self.enter_competition(&Options::default())?;
        }
        let arena = self.competition.as_mut().unwrap();
        arena.current = Some(game);
        arena.lobby.error = None;
        Ok(())
    }

    #[cfg(target_os = "android")]
    pub(crate) fn document_error(&mut self, message: String) {
        if let Some(arena) = self.competition.as_mut() {
            arena.lobby.error = Some(message);
        } else {
            if !self.menu_started {
                self.enter_menu_from_intro(self.clock.elapsed_ms);
            }
            self.menus.show_message(message);
        }
    }

    pub(crate) fn enter_competition(&mut self, options: &Options) -> Result<()> {
        let media = Media {
            audio: self.audio.as_ref(),
            assets: self.game.retail.as_ref(),
        };
        let competition = Competition::new(options, media, &*self.preferences)?;
        if let Some(audio) = media.audio {
            audio.stop_music();
        }
        self.competition = Some(Box::new(competition));
        Ok(())
    }

    pub(crate) fn arena_input(&mut self, input: &Input, dt: Duration, now_ms: u64) -> Result<bool> {
        if let Some(arena) = &mut self.competition {
            let media = Media {
                audio: self.audio.as_ref(),
                assets: self.game.retail.as_ref(),
            };
            let leaving = arena.update(media, &*self.preferences, input, dt)?;
            #[cfg(target_os = "android")]
            if std::mem::take(&mut arena.lobby.open_replay) {
                self.menus.document = Some(crate::android::Document::OpenReplay);
            }
            if leaving {
                if arena.direct || arena.current.is_some() {
                    self.exit_at_ms = Some(now_ms);
                } else {
                    self.competition = None;
                    if !self.menu_started {
                        self.enter_menu_from_intro(now_ms);
                    } else {
                        self.night = None;
                        self.on_day_night_tick();
                    }
                }
            }
            return Ok(true);
        }
        if self.arena_requested(input) {
            self.enter_competition(&Options::default())?;
            return Ok(true);
        }
        Ok(false)
    }
}

struct Font<'a>(&'a BitmapFont);

impl Font<'_> {
    fn text(&self, canvas: &mut Canvas, x: i32, y: i32, label: &str, color: Color) {
        self.0
            .draw_cell_top(canvas, label, x as f32, y as f32, color, 0);
    }
    fn height(&self) -> i32 {
        self.0.line_height as i32
    }
    fn width(&self, label: &str) -> i32 {
        self.0.measure(label, 0) as i32
    }
    fn center(&self, canvas: &mut Canvas, x: i32, y: i32, label: &str, color: Color) {
        self.text(canvas, x - self.width(label) / 2, y, label, color);
    }
}
