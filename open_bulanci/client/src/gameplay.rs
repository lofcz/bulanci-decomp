pub(crate) mod ending;
mod motion;
mod netgraph;
mod scrubber;
mod session;

use crate::app::ClientApp;
use crate::arena::{self, RetailAssets};
use crate::gfx::Canvas;
use crate::input::Input;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crate::library::find_game;
use crate::library::MapLibrary;
use crate::menus::{self, MatchSetup, MenuAction, Network};
use crate::network::{self, LanBrowser, NetworkClient, NetworkEvent, BROKER_PORT, DEFAULT_PORT};
use crate::options::Options;
use crate::state::{AppPhase, SLOT_AUDIO_FADE};
use crate::surface::{Surface, SurfaceLayer};
use anyhow::{bail, Context, Result};
use bulanci_core::levels::{LevelDescriptor, LevelRuntime};
use bulanci_core::lockstep::{HISTORY_TICKS, RECOVERY_TICKS};
use bulanci_core::replay::Replay;
use session::Session;
use std::collections::VecDeque;
#[cfg(not(target_arch = "wasm32"))]
use std::net::{SocketAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use winit::keyboard::KeyCode;

pub const LAST_REPLAY: &str = "LastMatch";

fn limit_confirmations(events: &mut Vec<NetworkEvent>, through: u64) {
    events.retain(|event| !matches!(event, NetworkEvent::Frame(frame) if frame.tick > through));
}

pub struct Game {
    pub retail: Option<RetailAssets>,
    pub maps: MapLibrary,
    #[cfg(target_arch = "wasm32")]
    exact_map: Option<u32>,
    #[cfg(target_arch = "wasm32")]
    pending_action: Option<MenuAction>,
    #[cfg(target_arch = "wasm32")]
    pending_events: Vec<NetworkEvent>,
    pack: Option<RetailAssets>,
    pub session: Option<Session>,
    setup: Option<MatchSetup>,
    host: bool,
    seed: Option<u32>,
    tick_limit: Option<u64>,
    client: Option<NetworkClient>,
    discovery: Option<LanBrowser>,
    last_replay: Option<Arc<Replay>>,
    replay_path: Option<PathBuf>,
    output: Option<PathBuf>,
    pending_replays: VecDeque<(Arc<Replay>, bool)>,
    #[cfg(not(target_arch = "wasm32"))]
    saved_rounds: usize,
    score_shown: bool,
    ending: Option<ending::Ending>,
    loading: Option<arena::Loading>,
    show_overlays: bool,
    net_graph: Option<netgraph::NetGraph>,
    audio_state: crate::audio::MatchAudio,
}

impl Game {
    pub fn load(options: &Options) -> Result<(Self, Vec<LevelDescriptor>)> {
        #[cfg(target_os = "android")]
        let (retail, (maps, descriptors), last_replay) = (
            Some(RetailAssets::from_shared(&options.archive)?),
            MapLibrary::load(options, None)?,
            None,
        );
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        let (retail, (maps, descriptors), last_replay) = {
            let path = find_game(options);
            let assets = path.as_deref().map(RetailAssets::load).transpose()?;
            (assets, MapLibrary::load(options, path.as_deref())?, None)
        };
        #[cfg(target_arch = "wasm32")]
        let (retail, (maps, descriptors), last_replay) = {
            let assets = if options.files.executable.is_empty() {
                None
            } else {
                Some(RetailAssets::from_shared(&options.files.executable)?)
            };
            let replay = if options.files.replay.is_empty() {
                options
                    .files
                    .previous_match
                    .as_deref()
                    .and_then(|bytes| Replay::decode(bytes).ok())
            } else {
                Some(Replay::decode(&options.files.replay)?)
            };
            (assets, MapLibrary::load(options, None)?, replay)
        };
        Ok((Self::new(options, retail, maps, last_replay), descriptors))
    }

    pub(crate) fn isolated(options: &Options) -> Result<(Self, Vec<LevelDescriptor>)> {
        let path = options.data.as_deref().context("missing game data")?;
        let retail = RetailAssets::load(path)?;
        let (maps, descriptors) = MapLibrary::load(options, None)?;
        Ok((Self::new(options, Some(retail), maps, None), descriptors))
    }

    fn new(
        options: &Options,
        retail: Option<RetailAssets>,
        maps: MapLibrary,
        last_replay: Option<Replay>,
    ) -> Self {
        Self {
            retail,
            #[cfg(target_arch = "wasm32")]
            exact_map: maps.custom.or_else(|| options.level_id()),
            maps,
            #[cfg(target_arch = "wasm32")]
            pending_action: None,
            #[cfg(target_arch = "wasm32")]
            pending_events: Vec::new(),
            pack: None,
            session: None,
            setup: None,
            host: false,
            seed: options.seed,
            tick_limit: options.ticks,
            client: None,
            discovery: None,
            last_replay: last_replay.map(Arc::new),
            replay_path: options.replay.clone(),
            output: options.record.clone(),
            pending_replays: VecDeque::new(),
            #[cfg(not(target_arch = "wasm32"))]
            saved_rounds: 0,
            score_shown: false,
            ending: None,
            loading: None,
            show_overlays: !options.headless,
            net_graph: None,
            audio_state: Default::default(),
        }
    }

    pub(crate) fn saved_replay(&self) -> Result<Arc<Replay>> {
        if let Some(path) = &self.replay_path {
            return Ok(Arc::new(Replay::load(path)?));
        }
        self.last_replay
            .clone()
            .context("Žádný záznam není k dispozici.")
    }

    pub(crate) fn network_interval(&self) -> Option<Duration> {
        self.client.as_ref()?;
        Some(if self.host && self.session.is_some() {
            Duration::from_secs(1) / bulanci_core::engine::TICK_RATE as u32
        } else {
            bulanci_core::transport::RETRY / 2
        })
    }

    pub fn replay_available(&self) -> bool {
        self.last_replay.is_some() || self.replay_path.as_ref().is_some_and(|p| p.is_file())
    }
    pub fn restore_last(&mut self, bytes: &[u8]) {
        if self.replay_path.is_none() && self.last_replay.is_none() {
            self.last_replay = Replay::decode(bytes).ok().map(Arc::new);
        }
    }
    fn prepare_playfield(&mut self) {
        let (Some(assets), Some(session)) = (&self.retail, &self.session) else {
            return;
        };
        if session.countdown().is_none() {
            self.loading = None;
            return;
        }
        let pack = self.pack.as_ref();
        if let Some(loading) = &mut self.loading {
            loading.advance(assets, pack);
        } else if let Some(level) = session.level() {
            self.loading = Some(arena::Loading::new(assets, pack, level));
        }
    }

    fn disconnect(&mut self) {
        self.net_graph = None;
        #[cfg(target_arch = "wasm32")]
        {
            self.pending_action = None;
            self.pending_events.clear();
        }
        if let Some(mut net) = self.client.take() {
            net.disconnect();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_round(bytes: &[u8], base: &std::path::Path, rounds: &mut usize) -> Result<PathBuf> {
    use std::fs::File;
    use std::io::{ErrorKind, Write};

    if *rounds == 0 {
        crate::settings::write_replay(base, bytes)
            .with_context(|| format!("saving {}", base.display()))?;
        *rounds = 1;
        return Ok(base.to_owned());
    }
    let mut next = *rounds;
    loop {
        next += 1;
        let mut filename = base
            .file_stem()
            .context("missing replay filename")?
            .to_owned();
        filename.push(format!("-{next}"));
        if let Some(ext) = base.extension() {
            filename.push(".");
            filename.push(ext);
        }
        let path = base.with_file_name(filename);
        let mut file = match File::create_new(&path) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            result => result.with_context(|| format!("creating {}", path.display()))?,
        };
        if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(error).with_context(|| format!("writing {}", path.display()));
        }
        *rounds = next;
        return Ok(path);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn resolve(address: &str, port: u16) -> Result<SocketAddr> {
    let address = address.trim();
    if let Some(socket) = network::socket_literal(address, port) {
        return Ok(socket);
    }
    let address = if address.contains(':') {
        address.to_owned()
    } else {
        format!("{address}:{port}")
    };
    let addresses = address
        .to_socket_addrs()
        .with_context(|| format!("resolving {address}"))?;
    addresses
        .min_by_key(|addr| addr.is_ipv6())
        .with_context(|| format!("no address for {address}"))
}

#[cfg(any(test, target_arch = "wasm32"))]
fn gateway_url(address: &str, default_port: u16, secure: bool) -> Result<String> {
    use std::net::{IpAddr, SocketAddr};
    let address = address.trim();
    if address.starts_with("wss://") || address.starts_with("ws://") {
        return Ok(address.to_owned());
    }
    let (host, port) = if let Ok(socket) = address.parse::<SocketAddr>() {
        let host = match socket {
            SocketAddr::V4(addr) => addr.ip().to_string(),
            SocketAddr::V6(addr) => format!("[{}]", addr.ip()),
        };
        (host, socket.port())
    } else if let Ok(ip) = address.parse::<IpAddr>() {
        let host = if ip.is_ipv6() {
            format!("[{ip}]")
        } else {
            ip.to_string()
        };
        (host, default_port)
    } else if let Some((host, port)) = address.rsplit_once(':') {
        (host.to_string(), port.parse()?)
    } else {
        (address.to_string(), default_port)
    };
    anyhow::ensure!(
        !host.is_empty() && port > 0,
        "A game server address is required"
    );
    let ws_port = port.checked_add(1).context("invalid websocket port")?;
    let scheme = if secure { "wss" } else { "ws" };
    Ok(format!("{scheme}://{host}:{ws_port}"))
}

#[test]
fn web_gateways_use_sibling_port_or_explicit_url() {
    assert_eq!(
        gateway_url("ws://localhost:5000/play", 34568, false).unwrap(),
        "ws://localhost:5000/play"
    );
    assert_eq!(
        gateway_url("server.local", 34568, true).unwrap(),
        "wss://server.local:34569"
    );
    assert_eq!(
        gateway_url("[::1]:4000", 34568, false).unwrap(),
        "ws://[::1]:4001"
    );
    assert!(gateway_url("demo:65535", 34568, true).is_err());
}

impl ClientApp {
    pub fn perform(&mut self, action: MenuAction) -> Result<()> {
        #[cfg(target_arch = "wasm32")]
        {
            let key = match &action {
                MenuAction::StartLocal(setup) | MenuAction::Host(setup) => Some(setup.level),
                MenuAction::Join(_) => self.game.maps.custom,
                MenuAction::StartRoom { map_key, .. } => Some(*map_key),
                MenuAction::Replay => self
                    .game
                    .last_replay
                    .as_ref()
                    .map(|r| r.initial.config.map_key),
                _ => None,
            };
            if let Some(key) = key {
                if !self.game.maps.ready(key)? {
                    self.game.pending_action = Some(action);
                    return Ok(());
                }
            }
        }
        match action {
            MenuAction::StartLocal(setup) | MenuAction::Host(setup) => {
                self.start_game(setup, false)?
            }
            MenuAction::Join(setup) => self.start_game(setup, true)?,
            MenuAction::StartRoom { map_key, revision } => {
                let Some(client) = self.game.client.as_mut() else {
                    return Ok(());
                };
                self.menus.send_room_edits(client)?;
                if !client.room_pending()
                    && client.room_status().is_some_and(|room| {
                        room.can_start
                            && room.choice.map_key == map_key
                            && room.revision == revision
                    })
                {
                    let (source, _) = self.game.maps.open(map_key)?;
                    client.start_room(source)?;
                }
            }
            MenuAction::EndRound => {
                let session = self.game.session.as_mut().context("missing game state")?;
                if session.playback_active() {
                    self.leave_match()?;
                } else {
                    session.end_round(self.game.client.as_mut())?;
                }
            }
            MenuAction::LeaveMatch => {
                let local_players = self
                    .game
                    .setup
                    .as_ref()
                    .filter(|setup| {
                        setup.network == Network::Local && !self.direct && self.game.score_shown
                    })
                    .filter(|_| {
                        self.game
                            .session
                            .as_ref()
                            .is_some_and(|session| !session.playback_active())
                    })
                    .map(|setup| setup.players.len());
                self.leave_match()?;
                if let Some(count) = local_players {
                    self.restore_local_lobby(count)?;
                }
            }
            MenuAction::NetworkPause(paused) => {
                self.set_match_pause(paused)?;
                if !paused && !self.direct {
                    self.save_preferences();
                }
            }
            MenuAction::Resume => {
                self.set_match_pause(false)?;
                self.menus.close();
            }
            MenuAction::Restart => {
                if self
                    .game
                    .session
                    .as_ref()
                    .is_some_and(Session::playback_active)
                {
                    self.watch_replay()?;
                } else if let Some(client) = &mut self.game.client {
                    client.rematch()?;
                } else if let Some(setup) = self.game.setup.clone() {
                    let join = !self.game.host && setup.network != Network::Local;
                    self.start_game(setup, join)?;
                }
            }
            MenuAction::Replay => self.watch_replay()?,
            MenuAction::SendChat { slot, text } => {
                if let Some(client) = &mut self.game.client {
                    client.send_chat_as(slot, &text)?;
                }
            }
            MenuAction::ApplySettings => self.save_preferences(),
            MenuAction::Quit => self.begin_retail_exit(),
        }
        Ok(())
    }

    fn start_game(&mut self, setup: MatchSetup, join: bool) -> Result<()> {
        self.game.retail.as_ref().context(
            "Chybí bulanci.dat nebo bulanci.exe. Zkopírujte soubor vedle hry nebo použijte --data.",
        )?;
        self.finish_recording()?;
        self.game.disconnect();
        self.menus.set_network_chat(None);
        self.game.ending = None;
        self.game.session = None;
        self.game.discovery = None;
        self.game.replay_path = None;
        self.game.score_shown = false;
        self.game.audio_state = Default::default();
        self.game.host = !join;
        let names: Vec<network::LocalPlayer> = setup
            .players
            .iter()
            .map(|p| network::LocalPlayer {
                name: p.name.clone(),
                color: p.color,
            })
            .collect();
        let seed = self.game.seed.unwrap_or_else(|| fastrand::u32(..));
        let countdown = !self.direct;
        #[cfg(not(target_arch = "wasm32"))]
        let endpoint = match setup.network {
            Network::Local => None,
            Network::Internet => Some(resolve(&setup.address, BROKER_PORT)?),
            Network::Lan => {
                let mut addr = resolve(&setup.address, DEFAULT_PORT)?;
                if !join && !self.direct {
                    addr.set_ip(if addr.is_ipv4() {
                        network::lan_host_ip()
                    } else {
                        std::net::Ipv6Addr::UNSPECIFIED.into()
                    });
                }
                Some(addr)
            }
        };
        #[cfg(target_arch = "wasm32")]
        let endpoint = match setup.network {
            Network::Local => None,
            mode => {
                let secure = web_sys::window()
                    .and_then(|w| w.location().protocol().ok())
                    .as_deref()
                    == Some("https:");
                let port = if mode == Network::Lan {
                    DEFAULT_PORT
                } else {
                    BROKER_PORT
                };
                Some(gateway_url(&setup.address, port, secure)?)
            }
        };
        if let Some(addr) = endpoint {
            let brokered = setup.network == Network::Internet;
            let mut client = if join {
                #[cfg(target_arch = "wasm32")]
                let mut client = NetworkClient::join_websocket_local(
                    &addr,
                    brokered.then_some(setup.room.as_str()),
                    &names,
                )?;
                #[cfg(not(target_arch = "wasm32"))]
                let mut client = if brokered {
                    NetworkClient::broker_join_local(addr, &setup.room, &names)?
                } else if let Some(instance) = self.menus.lan_session(addr) {
                    NetworkClient::join_lan_session(addr, instance, &names)?
                } else {
                    NetworkClient::join_local(addr, &names)?
                };
                if self.game.maps.custom.is_some() {
                    let (source, _) = self.game.maps.open(setup.level)?;
                    client.require_source(&source)?;
                }
                client
            } else {
                let (source, _) = self.game.maps.open(setup.level)?;
                let config = session::config(&setup, &source, seed, countdown)?;
                #[cfg(target_arch = "wasm32")]
                {
                    anyhow::ensure!(
                        brokered,
                        "V prohlížeči založte místnost přes internetový server"
                    );
                    NetworkClient::host_websocket_local(
                        &addr,
                        &setup.room,
                        &names,
                        config,
                        source,
                        !self.direct,
                    )?
                }
                #[cfg(not(target_arch = "wasm32"))]
                if brokered {
                    NetworkClient::broker_host_source(addr, &setup.room, &names, config, source)?
                } else if !self.direct {
                    NetworkClient::host_lan_source(addr, &names, config, source)?
                } else {
                    NetworkClient::host_source(addr, &names, config, source)?
                }
            };
            client.set_installed_maps(self.menus.installed_maps())?;
            if !self.direct {
                client.wait_for_start_button();
                #[cfg(not(target_arch = "wasm32"))]
                if !join {
                    client.open_lobby()?;
                }
            }
            eprintln!("Connecting to {addr} from {}", client.local_addr()?);
            self.game.client = Some(client);
            self.phase = AppPhase::Connecting;
            self.menus
                .waiting(names.into_iter().map(|p| p.name).collect(), setup.total);
        } else {
            let (source, pack) = self.game.maps.open(setup.level)?;
            let config = session::config(&setup, &source, seed, countdown)?;
            let session = Session::local(&setup, config, source)?;
            self.menus.remember_level(setup.level);
            if setup.total != 1 {
                self.menus.settings.weapon_mode = setup.weapon_mode;
            }
            self.enter_play(session, pack);
        }
        self.game.setup = Some(setup);
        if !self.direct {
            self.save_preferences();
        }
        Ok(())
    }

    fn enter_play(&mut self, mut session: Session, pack: Option<RetailAssets>) {
        session.tick_limit = self.game.tick_limit;
        if let Some(graph) = &mut self.game.net_graph {
            *graph = netgraph::NetGraph::default();
        }
        if let Some(assets) = &self.game.retail {
            session.hud.load_counter(assets);
        }
        self.game.ending = None;
        self.game.pack = pack;
        self.game.score_shown = false;
        self.game.audio_state = Default::default();
        self.game
            .audio_state
            .synchronize_frame(session.audio_source());
        let opening = matches!(self.phase, AppPhase::Menu | AppPhase::Connecting)
            && !self.direct
            && !session.playback_active()
            && match &self.game.client {
                Some(client) => {
                    session.confirmed().0 == 0
                        && client.config().is_some_and(|config| config.countdown)
                }
                None => session.countdown().is_some(),
            };
        self.menus.set_replay_available(session.playback_active());
        self.game.session = Some(session);
        self.menus.begin_round();
        if opening {
            let cue = crate::audio::MenuCue::Play;
            let duration = self
                .game
                .retail
                .as_ref()
                .and_then(|assets| cue.duration_ms(assets))
                .unwrap_or(bulanci_core::transport::MATCH_START_CUE.as_millis() as u64);
            self.play_menu_cue(cue);
            self.fade_menu();
            self.phase = AppPhase::Starting {
                play_at: self.clock.elapsed_ms.saturating_add(duration),
            };
            self.update_match_start(self.clock.elapsed_ms);
        } else {
            self.begin_countdown();
        }
    }

    pub(crate) fn update_match_start(&mut self, now_ms: u64) {
        let AppPhase::Starting { play_at } = self.phase else {
            return;
        };
        let ready = if self.game.client.is_some() {
            self.game
                .session
                .as_ref()
                .is_some_and(|session| session.confirmed().0 > 0)
        } else {
            now_ms >= play_at
        };
        if ready {
            self.begin_countdown();
        } else {
            self.mouse_left_down = false;
            self.update_surfaces(&Input::default(), now_ms);
        }
    }

    fn begin_countdown(&mut self) {
        self.phase = AppPhase::Playing;
        self.game.loading = None;
        self.scheduler.pause(SLOT_AUDIO_FADE);
        if let Some(audio) = self.audio.as_ref() {
            audio.stop_music();
        }
        self.update_game_audio();
    }

    fn watch_replay(&mut self) -> Result<()> {
        self.game
            .retail
            .as_ref()
            .context("Missing bulanci.dat or bulanci.exe, use --data")?;
        self.finish_recording()?;
        let replay = self.game.saved_replay()?;
        self.play_replay(replay)
    }

    pub(crate) fn play_replay(&mut self, replay: Arc<Replay>) -> Result<()> {
        let pack = self.game.maps.for_match(&replay.initial.config)?;
        let session = Session::playback(replay)?;
        if self
            .game
            .tick_limit
            .is_some_and(|tick| tick < session.first_tick)
        {
            bail!("Replay starts at tick {}", session.first_tick);
        }
        self.game.disconnect();
        self.menus.set_network_chat(None);
        self.enter_play(session, pack);
        Ok(())
    }

    fn save_finished_part(&mut self, finalizing: bool) -> Result<()> {
        if let Some(part) = self
            .game
            .session
            .as_mut()
            .and_then(Session::take_finished_part)
        {
            self.game.pending_replays.push_back((Arc::new(part), true));
        } else if !finalizing {
            return Ok(());
        }
        self.flush_recordings(finalizing)
    }

    fn finish_recording(&mut self) -> Result<()> {
        self.save_finished_part(true)?;
        let Some(session) = self.game.session.as_mut() else {
            return Ok(());
        };
        let Some(recording) = session.take_recording() else {
            if self.game.output.is_some() && session.needs_history() {
                bail!("Cannot save a replay before the missing history is restored");
            }
            return Ok(());
        };
        let recording = Arc::new(recording);
        self.game.last_replay = Some(recording.clone());
        self.menus.set_replay_available(true);
        self.game.pending_replays.push_back((recording, false));
        self.flush_recordings(true)
    }

    fn flush_recordings(&mut self, finalizing: bool) -> Result<()> {
        while let Some((replay, continues)) = self.game.pending_replays.front().cloned() {
            if let Err(error) = self.write_recording(&replay, continues) {
                if !finalizing || !continues || self.game.output.is_some() {
                    return Err(error);
                }
                eprintln!("Could not save this replay part: {error:#}");
            }
            self.game.pending_replays.pop_front();
        }
        Ok(())
    }

    fn write_recording(&mut self, replay: &Replay, continues: bool) -> Result<()> {
        if !cfg!(target_arch = "wasm32") && self.direct && self.game.output.is_none() {
            return Ok(());
        }
        let bytes = replay.encode()?;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(base) = &self.game.output {
            let path = save_round(&bytes, base, &mut self.game.saved_rounds)?;
            eprintln!("Replay saved to {}", path.display());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !self.direct {
            if continues && self.game.output.is_none() {
                let part = replay.last_tick() / bulanci_core::replay::REPLAY_PART_TICKS;
                crate::settings::save_replay_part(part, &bytes)?;
            } else if !continues {
                self.preferences.set_bytes(LAST_REPLAY, &bytes);
            }
        }
        #[cfg(target_arch = "wasm32")]
        crate::asset::web_bridge::publish_replay(bytes, continues);
        Ok(())
    }
    pub fn finish(&mut self) -> Result<()> {
        if let Some(s) = self.game.session.as_ref() {
            let (tick, hash) = s.confirmed();
            let hash = hash
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            eprintln!("Confirmed tick {tick}   {hash}");
        }
        self.game.disconnect();
        self.menus.set_network_chat(None);
        self.finish_recording()
    }
    fn restore_local_lobby(&mut self, count: usize) -> Result<()> {
        let menu = crate::scene_runtime::load_lobby_menu(self, count)
            .context("could not restore the main menu")?;
        self.surfaces
            .set_base(Surface::scene(menu, SurfaceLayer::Base));
        self.menus.open_at(
            &format!("setup/create/{count}/{count}/lan"),
            self.mouse_logical,
            self.last_frame_ms,
        );
        self.update_surfaces(&Input::default(), self.last_frame_ms);
        self.menus.update_portraits(
            self.game.retail.as_ref(),
            self.last_frame_ms,
            self.clock.elapsed_ms,
        );
        Ok(())
    }

    pub fn leave_match(&mut self) -> Result<()> {
        self.finish()?;
        self.game.ending = None;
        self.game.audio_state = Default::default();
        self.game.session = None;
        self.game.loading = None;
        self.game.pack = None;
        self.game.setup = None;
        self.game.discovery = None;
        self.menus.close();
        self.menus
            .set_replay_available(self.game.replay_available());
        self.phase = AppPhase::Menu;
        self.direct = false;
        self.night = None;
        if let Some(audio) = self.audio.as_ref() {
            audio.stop_music();
        }
        self.on_day_night_tick();
        Ok(())
    }

    pub fn update_browser(&mut self) -> Result<()> {
        if let Some(key) = self.menus.requested_preview() {
            #[cfg(target_arch = "wasm32")]
            match self.game.maps.ready(key) {
                Ok(true) => {}
                Ok(false) => return Ok(()),
                Err(error) => {
                    eprintln!("Map preview unavailable: {error:#}");
                    self.menus.set_level_preview(key, None);
                    return Ok(());
                }
            }
            let image = self.game.maps.open(key).ok().and_then(|(source, pack)| {
                let mut sim = bulanci_core::engine::EngineSimulation::new();
                let (_, level) = LevelRuntime::load_source(source, 0, &mut sim).ok()?;
                self.game
                    .retail
                    .as_ref()
                    .or(pack.as_ref())?
                    .level_owner(pack.as_ref(), level.preface)
                    .texture(level.preface, 0)
            });
            self.menus.set_level_preview(key, image);
        }
        Ok(())
    }

    pub fn poll_network(&mut self) -> Result<()> {
        if self.menus.discovering_lan() {
            if self.game.discovery.is_none() {
                self.game.discovery = Some(LanBrowser::new(DEFAULT_PORT)?);
            }
            if let Some(browser) = &mut self.game.discovery {
                let games = browser
                    .poll()?
                    .into_iter()
                    .map(|g| menus::LanGame {
                        instance: g.instance,
                        address: g.addr,
                        name: g.name,
                        players: g.players,
                        capacity: g.capacity,
                    })
                    .collect();
                self.menus.set_lan_games(games);
            }
        } else {
            self.game.discovery = None;
        }
        #[cfg(target_arch = "wasm32")]
        if !self.direct
            && self
                .game
                .pending_action
                .as_ref()
                .is_some_and(|action| !self.menus.action_still_selected(action))
        {
            self.game.pending_action = None;
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(change) = self.game.maps.take_change() {
            let pending = if self.direct && self.game.exact_map == Some(change.old) {
                None
            } else {
                self.game.pending_action.as_mut()
            };
            self.menus.replace_map(change, pending);
        }
        self.poll_room()?;
        #[cfg(target_arch = "wasm32")]
        if let Some(action) = self.game.pending_action.take() {
            return self.perform(action);
        }
        Ok(())
    }

    fn poll_room(&mut self) -> Result<()> {
        let Some(net) = &mut self.game.client else {
            return Ok(());
        };
        if self.phase == AppPhase::Connecting {
            self.menus.send_room_edits(net)?;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let events = net.poll()?;
        #[cfg(target_arch = "wasm32")]
        let events = {
            if self.game.pending_events.is_empty() {
                self.game.pending_events = net.poll()?;
            }
            for event in &self.game.pending_events {
                if let NetworkEvent::Started { config, .. } = event {
                    if !self.game.maps.ready(config.map_key)? {
                        return Ok(());
                    }
                }
            }
            std::mem::take(&mut self.game.pending_events)
        };
        let mut events = events;
        if let Some(limit) = self.game.tick_limit {
            limit_confirmations(&mut events, limit);
        }
        self.menus.set_network_chat(Some(net));
        let mut events = events.into_iter().peekable();
        while let Some(event) = events.next() {
            let Some(net) = &mut self.game.client else {
                break;
            };
            match event {
                NetworkEvent::Lobby { players, capacity } => {
                    if self.phase == AppPhase::Connecting && net.room_status().is_none() {
                        self.menus.waiting(players, capacity);
                    }
                }
                NetworkEvent::Started {
                    snapshot,
                    config,
                    slot,
                    ..
                } => {
                    let pack = self.game.maps.for_match(&config)?;
                    let setup = self.game.setup.as_mut().context("missing network setup")?;
                    self.menus.accept_room(net, setup);
                    setup.level = config.map_key;
                    setup.total = config.capacity;
                    let session = Session::online(snapshot, net.local_slots(), &setup.players)?;
                    if session.needs_history() {
                        net.request_replay()?;
                    }
                    eprintln!(
                        "Game started on {} as player {} via {:?}",
                        config.map_key,
                        slot + 1,
                        net.route()
                    );
                    self.enter_play(session, pack);
                    if !self.direct {
                        self.save_preferences();
                    }
                }
                NetworkEvent::Frame(frame) => {
                    if let Some(s) = self.game.session.as_mut() {
                        if matches!(self.phase, AppPhase::Starting { .. }) {
                            s.receive(frame, net)?;
                            self.update_match_start(self.clock.elapsed_ms);
                            continue;
                        }
                        let following = std::iter::from_fn(|| {
                            match events.next_if(|e| matches!(e, NetworkEvent::Frame(_))) {
                                Some(NetworkEvent::Frame(frame)) => Some(frame),
                                _ => None,
                            }
                        });
                        let frames = std::iter::once(frame)
                            .chain(following)
                            .take(RECOVERY_TICKS - HISTORY_TICKS);
                        let sound = self
                            .audio
                            .as_ref()
                            .zip(self.game.retail.as_ref())
                            .filter(|_| self.phase == AppPhase::Playing);
                        let pack = self.game.pack.as_ref();
                        let audio_state = &mut self.game.audio_state;
                        s.receive_frames(frames, net, |state| {
                            if let Some((audio, assets)) = sound {
                                audio_state.update_frame(
                                    audio,
                                    assets,
                                    pack,
                                    crate::audio::AudioFrame::confirmed(state),
                                );
                            }
                        })?;
                    }
                }
                NetworkEvent::Snapshot(snapshot) => {
                    if let Some(s) = self.game.session.as_mut() {
                        let previous = s.confirmed();
                        s.sync(snapshot)?;
                        if previous != s.confirmed() {
                            let frame = s.audio_source();
                            if let Some((audio, assets)) = self
                                .audio
                                .as_ref()
                                .zip(self.game.retail.as_ref())
                                .filter(|_| self.phase == AppPhase::Playing)
                            {
                                self.game.audio_state.recover_frame(
                                    audio,
                                    assets,
                                    self.game.pack.as_ref(),
                                    previous.0,
                                    frame,
                                );
                            } else {
                                self.game.audio_state.synchronize_frame(frame);
                            }
                        }
                        if s.needs_history() {
                            net.request_replay()?;
                        } else {
                            net.cancel_replay();
                        }
                    }
                }
                NetworkEvent::Replay(history) => {
                    if let Some(s) = self.game.session.as_mut() {
                        let before = s.seat_colors;
                        if let Err(error) = s.receive_history(history) {
                            eprintln!("Discarding inconsistent replay: {error:#}");
                            s.history_unavailable();
                        } else if s.needs_history() {
                            net.request_replay()?;
                        } else if self.game.score_shown {
                            if s.seat_colors != before {
                                self.menus.update_score_colors(s.seat_colors);
                            }
                            self.finish_recording()?;
                        }
                    }
                }
                NetworkEvent::ReplayUnavailable => {
                    if let Some(session) = self.game.session.as_mut() {
                        session.history_unavailable();
                    }
                }
                NetworkEvent::Chat { sender, text, .. } => {
                    self.menus.push_chat(&sender, text);
                }
                NetworkEvent::Disconnected(reason) => {
                    if let Some(session) = self.game.session.as_mut() {
                        session.history_unavailable();
                    }
                    if self
                        .game
                        .session
                        .as_ref()
                        .is_some_and(|s| s.complete() || s.at_tick_limit())
                    {
                        self.menus.set_rematch_status(0, 0, false);
                        if net.rematch_requested() {
                            self.menus.show_message(reason);
                        }
                        self.game.disconnect();
                        self.menus.set_network_chat(None);
                        break;
                    }
                    bail!("Disconnected: {reason}");
                }
            }
        }
        if let Some(session) = self.game.session.as_mut() {
            session.limit_checkpoint()?;
        }
        if let Some(client) = &self.game.client {
            if self.phase == AppPhase::Connecting && !self.direct {
                if let Some(setup) = self.game.setup.as_ref() {
                    self.menus
                        .sync_room(client, setup.network, self.clock.elapsed_ms);
                }
            }
            if let Some((ready, total)) = client.rematch_status() {
                self.menus
                    .set_rematch_status(ready, total, client.rematch_requested());
            }
        }
        Ok(())
    }

    fn set_match_pause(&mut self, paused: bool) -> Result<()> {
        let Some(session) = self.game.session.as_mut() else {
            return Ok(());
        };
        session.pause(self.game.client.as_mut(), paused)?;
        if let Some((_, _, held, _)) = session.replay_status() {
            if let Some(audio) = self.audio.as_ref() {
                self.game
                    .audio_state
                    .set_replay_transport(audio, paused || held, false);
            }
        } else if self.game.client.is_none() {
            self.update_game_audio();
        }
        Ok(())
    }

    pub fn open_pause(&mut self) -> Result<()> {
        if self.phase == AppPhase::Playing && !self.menus.active() && self.game.session.is_some() {
            self.set_match_pause(true)?;
            self.menus.pause();
        }
        Ok(())
    }
    pub fn update_game(&mut self, input: &Input, delta: Duration, blocked: bool) -> Result<()> {
        if self
            .game
            .session
            .as_ref()
            .is_some_and(Session::at_tick_limit)
        {
            return Ok(());
        }
        let controls = (!blocked && self.focused).then_some(input);
        let playback = self
            .game
            .session
            .as_ref()
            .is_some_and(Session::playback_active);
        if !playback {
            self.game.prepare_playfield();
        }
        if !playback && self.game.score_shown && self.game.ending.is_none() {
            return Ok(());
        }
        if !blocked
            && (self.game.ending.is_none() || playback)
            && (input.just_pressed(KeyCode::Escape) || input.just_pressed(KeyCode::Pause))
        {
            if let (Some(keys), Some(session)) = (controls, &mut self.game.session) {
                session.bonus_keys(keys, self.game.client.as_mut())?;
            }
            return self.open_pause();
        }
        if playback {
            let game = &mut self.game;
            let session = game.session.as_mut().unwrap();
            let seek = match controls {
                Some(input) => session.playback_keys(input)?,
                None => false,
            };
            if session.scrubber.active() {
                if let Some(audio) = &self.audio {
                    game.audio_state.set_replay_transport(audio, true, false);
                }
                if !session.complete() {
                    game.score_shown = false;
                    game.ending = None;
                }
                return Ok(());
            }
            if let Some(audio) = &self.audio {
                let (_, _, paused, _) = session.replay_status().unwrap();
                game.audio_state
                    .set_replay_transport(audio, blocked || paused, seek);
            }
            if seek && !session.complete() {
                game.score_shown = false;
                game.ending = None;
                self.update_game_audio();
                return Ok(());
            }
            if blocked || (game.score_shown && game.ending.is_none() && session.complete()) {
                return Ok(());
            }
        }
        if self.game.ending.is_some() {
            return self.update_ending(controls, delta);
        }
        let game = self.game.session.as_mut().context("missing game state")?;
        if game.network_peer().is_some()
            && controls.is_some_and(|keys| keys.just_pressed(KeyCode::F3))
        {
            self.game.net_graph = self
                .game
                .net_graph
                .is_none()
                .then(netgraph::NetGraph::default);
        }
        let audio = self.audio.as_ref().zip(self.game.retail.as_ref());
        let pack = self.game.pack.as_ref();
        let state = &mut self.game.audio_state;
        game.update(
            delta,
            self.focused.then_some(input),
            self.game.client.as_mut(),
            blocked,
            |tick| {
                if let Some((audio, assets)) = audio {
                    if let Some((command_tick, world)) = tick.predicted_audio() {
                        state.predict_fire(audio, assets, pack, command_tick, world, tick.locals());
                    } else {
                        state.update_frame(audio, assets, pack, tick.audio_source());
                    }
                }
            },
        )?;
        if let Some(graph) = &mut self.game.net_graph {
            if let (Some(client), Some(peer)) = (self.game.client.as_ref(), game.network_peer()) {
                graph.update(self.clock.elapsed_ms, client, peer, &self.fonts);
            }
        }
        self.update_game_audio();
        if let Err(error) = self.save_finished_part(false) {
            eprintln!("Could not save this replay part: {error:#}");
        }
        let session = self.game.session.as_ref().unwrap();
        if self.game.client.is_some() && !session.round_over() {
            self.menus
                .sync_network_pause(session.world().round.paused_slots, session.locals());
        }
        if session.round_over() && !self.game.score_shown {
            self.menus.close();
            self.game.score_shown = true;
            if !session.needs_history() {
                self.finish_recording()?;
            }
            let session = self.game.session.as_ref().unwrap();
            if let Some(level) = session.level().filter(|_| session.world().round.finished) {
                self.game.ending = Some(ending::Ending::new(session.simulation(), level)?);
            } else {
                self.show_result();
            }
        }
        Ok(())
    }

    fn update_ending(&mut self, input: Option<&Input>, mut delta: Duration) -> Result<()> {
        let game = &mut self.game;
        let session = game.session.as_mut().context("missing game state")?;
        let ending = game.ending.as_mut().unwrap();
        if let Some((_, _, paused, speed)) = session.replay_status() {
            delta = if !paused {
                delta.saturating_mul(speed as u32)
            } else if input.is_some_and(|keys| keys.just_pressed(KeyCode::Period)) {
                ending.next_step()
            } else {
                Duration::ZERO
            };
        }
        let audio = self.audio.as_ref().zip(game.retail.as_ref());
        let pack = game.pack.as_ref();
        let state = &mut game.audio_state;
        if ending.advance(delta, |world, level| {
            session.hud.record_scores(world, level.now_ms as u32);
            if let Some((audio, assets)) = audio {
                state.update_closing(audio, assets, pack, world, level);
            }
        })? {
            self.show_result();
        }
        Ok(())
    }

    fn show_result(&mut self) {
        let session = self.game.session.as_ref().unwrap();
        if session.playback_active() {
            if let Some(audio) = self.audio.as_ref() {
                self.game.audio_state.finish_playback(audio);
            }
            return;
        }
        if let Some((audio, assets)) = self.audio.as_ref().zip(self.game.retail.as_ref()) {
            self.game.audio_state.show_score(audio, assets);
        }
        let world = self
            .game
            .ending
            .as_ref()
            .map_or_else(|| session.world(), |ending| &ending.simulation.state);
        self.menus.set_random_source_state(world.rng_state);
        self.menus.score_match(world, session.seat_colors);
        self.game.ending = None;
        if !self.direct {
            self.save_preferences();
        }
    }
    fn update_game_audio(&mut self) {
        if let (Some(audio), Some(assets), Some(session)) =
            (&self.audio, &self.game.retail, &self.game.session)
        {
            self.game.audio_state.update_frame(
                audio,
                assets,
                self.game.pack.as_ref(),
                session.audio_source(),
            );
        }
    }

    pub fn draw_gameplay(&self, canvas: &mut Canvas) {
        if self.menus.showing_scores() {
            return;
        }
        let Some(session) = &self.game.session else {
            return;
        };
        if let (Some(assets), Some(level)) = (&self.game.retail, session.level()) {
            if let Some(lights) = session.countdown() {
                arena::draw_loading(
                    canvas,
                    assets,
                    self.game.pack.as_ref(),
                    level.preface,
                    lights,
                );
                if lights == 0 && level.music != 0 {
                    if let Some((loaded, total)) = self
                        .game
                        .loading
                        .as_ref()
                        .and_then(arena::Loading::progress)
                    {
                        self.menus
                            .draw_loading_progress(canvas, &self.fonts, loaded, total);
                    }
                }
            } else {
                let (world, level) = self
                    .game
                    .ending
                    .as_ref()
                    .map_or((session.world(), level), |ending| {
                        (&ending.simulation.state, &ending.level)
                    });
                let frames = if self.game.ending.is_none() {
                    session.player_frames()
                } else {
                    Default::default()
                };
                let size = self.game.ending.as_ref().map_or_else(
                    || session.world_size(),
                    |ending| {
                        let t = ending.simulation.tunables;
                        (t.arena_w, t.arena_h)
                    },
                );
                let views = session.camera_views(world, size, &frames, level.now_ms);
                arena::draw_with_views(
                    canvas,
                    assets,
                    self.game.pack.as_ref(),
                    &self.fonts,
                    world,
                    level,
                    level.now_ms as u32,
                    session.locals(),
                    &session.hud,
                    &frames,
                    size,
                    &views,
                );
            }
        }
        if !self.game.show_overlays || self.menus.active() {
            return;
        }
        if let Some(graph) = &self.game.net_graph {
            graph.draw(canvas, &self.fonts);
        }
        if let Some(status) = session.replay_status() {
            session
                .scrubber
                .draw(canvas, &self.fonts, session.first_tick, status);
        }
    }
}
