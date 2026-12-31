use crate::menus::{MatchSetup, MenuAction, Mode, Network, Settings};
use crate::network::{BROKER_PORT, DEFAULT_PORT};
use anyhow::{bail, ensure, Context, Result};
use bulanci_core::levels::{LevelDescriptor, STOCK_LEVELS};
use bulanci_core::lockstep::MAX_PLAYERS;
use bulanci_core::WeaponMode;
use bulanci_core::{arena, engine::MAX_LOCAL_PLAYERS};
use std::path::{Path, PathBuf};

pub const HELP: &str = "Open Bulánci

  --data FILE|DIR             bulanci.dat, original bulanci.exe or their directory
  --maps DIR                  include community EAPs in level selection
  --level 1..6|ID|TITLE|EAP   start a match on this level
  --arena MODE                tdm, ctf, competitive, lives or royale
  --arenas                    open the arena lobby (F4 from the menu)
  --map NAME                   select an arena by slug, number or title
  --pack FILE.pack             load a compiled arena pack
  --editor [MAP.json]          open the desktop map editor
  --bot-skill 100..500         set bot strength or use 0 for mixed skill
  --economy                   buy and save gear between competitive rounds
  --observer                  join the delayed spectator feed or watch bots
  --camera MODE               auto, follow, overview, free or macro
  --zoom SCALE                player view scale
  --arena-scale 1..3          arena render resolution, default fits the window
  --total 2..100              arena seats, empty slots use bots
  --players 1..3              local players, one for training
  --mode kills|time|lives     victory condition
  --weapons basic|all         pistol and shotgun or all weapons in multiplayer
  --limit N                   points, seconds, or lives
  --seed N                    choose the deterministic match seed
  --host [ADDRESS:PORT]       host a UDP game on all interfaces by default
  --join ADDRESS[:PORT]       join by address or connect to a broker
  --broker ADDRESS[:PORT]     use a rendezvous server with --host or --join
  --room CODE                 peer-to-peer room on the broker
  --total 2..4                network game capacity including local players
  --name NAME                 first local player
  --record FILE               save confirmed play to this replay
  --replay FILE               play back a match
  --verify-replay FILE        verify every recorded tick and quit
  --skip-intro                open the menu directly
  --mute                      never open an audio device
  --no-main-menu-bg           disable menu music
  --windowed | --fullscreen   override the saved display mode
  --rgb565                    use the original 16-bit display mode
  --capture FILE.png          save the last rendered frame
  --frames N                  quit after N rendered frames
  --ticks N                   quit at a confirmed match tick
  --headless                  run muted without a window, --ticks alone needs no GPU";

#[derive(Default, Debug)]
pub struct Options {
    pub(crate) arena: Option<arena::Mode>,
    pub(crate) arenas: bool,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub(crate) editor: Option<PathBuf>,
    pub(crate) bot_skill: u16,
    pub(crate) economy: bool,
    pub(crate) observer: bool,
    pub(crate) camera: Option<u8>,
    pub(crate) zoom: Option<f32>,
    pub(crate) arena_scale: Option<f32>,
    #[cfg(target_os = "android")]
    pub(crate) archive: std::sync::Arc<Vec<u8>>,
    #[cfg(target_arch = "wasm32")]
    pub files: BrowserFiles,
    pub data: Option<PathBuf>,
    pub maps: Option<PathBuf>,
    pub level: Option<String>,
    players: Option<usize>,
    mode: Option<Mode>,
    weapons: Option<WeaponMode>,
    limit: Option<u32>,
    total: Option<u8>,
    pub seed: Option<u32>,
    pub host: Option<String>,
    pub join: Option<String>,
    pub(crate) broker: Option<String>,
    pub(crate) room: Option<String>,
    pub(crate) name: Option<String>,
    pub record: Option<PathBuf>,
    pub replay: Option<PathBuf>,
    pub verify: Option<PathBuf>,
    pub skip_intro: bool,
    pub muted: bool,
    pub no_music: bool,
    pub fullscreen: Option<bool>,
    pub color_depth: crate::gpu::ColorDepth,
    pub capture: Option<PathBuf>,
    pub frames: Option<u64>,
    pub ticks: Option<u64>,
    pub headless: bool,
    pub help: bool,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default)]
pub struct BrowserFiles {
    pub executable: std::sync::Arc<Vec<u8>>,
    pub maps: Vec<(web_sys::File, LevelDescriptor)>,
    pub replay: Vec<u8>,
    pub previous_match: Option<Vec<u8>>,
}

impl Options {
    #[cfg(target_arch = "wasm32")]
    pub fn use_arena_replay(&mut self) {
        self.arena = Some(arena::Mode::default());
        self.observer = true;
    }

    #[cfg(test)]
    pub(crate) fn reference(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut options = Self::parse(args)?;
        options.data =
            Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe"));
        options.muted = true;
        Ok(options)
    }

    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self> {
        Self::parse_in(args, None)
    }

    pub(crate) fn parse_in(
        args: impl IntoIterator<Item = String>,
        root: Option<&Path>,
    ) -> Result<Self> {
        let mut opts = Self::default();
        let mut pack: Option<PathBuf> = None;
        let mut args = args.into_iter().peekable();
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next_if(|v| !v.starts_with("--"))
                    .with_context(|| format!("{flag} needs a value"))
            };
            match flag.as_str() {
                "-h" | "--help" => opts.help = true,
                "--data" => opts.data = Some(value()?.into()),
                "--arena" => opts.arena = Some(value()?.parse()?),
                "--arenas" => opts.arenas = true,
                "--pack" => {
                    ensure!(pack.is_none(), "choose one pack");
                    pack = Some(value()?.into());
                }
                "--bot-skill" => opts.bot_skill = value()?.parse()?,
                #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
                "--editor" => {
                    opts.arenas = true;
                    opts.editor = Some(
                        args.next_if(|v| !v.starts_with("--"))
                            .unwrap_or_default()
                            .into(),
                    );
                }
                "--economy" => opts.economy = true,
                "--observer" | "--spectate" => opts.observer = true,
                "--camera" => {
                    opts.camera = Some(match value()?.as_str() {
                        "auto" => 1,
                        "follow" => 2,
                        "overview" => 3,
                        "free" => 4,
                        "macro" => 5,
                        _ => bail!("choose auto, follow, overview, free or macro"),
                    });
                    opts.observer = true;
                }
                "--zoom" => opts.zoom = Some(value()?.parse()?),
                "--arena-scale" => {
                    let scale = value()?.parse::<f32>()?;
                    ensure!(
                        (1.0..=3.0).contains(&scale),
                        "choose an arena render scale from 1 to 3"
                    );
                    opts.arena_scale = Some(scale);
                }
                "--maps" => opts.maps = Some(value()?.into()),
                "--level" | "--map" => opts.level = Some(value()?),
                "--players" => opts.players = Some(value()?.parse()?),
                "--total" => opts.total = Some(value()?.parse()?),
                "--name" => opts.name = Some(value()?),
                "--limit" => opts.limit = Some(value()?.parse()?),
                "--mode" => {
                    opts.mode = Some(match value()?.as_str() {
                        "kills" => Mode::Kills,
                        "time" => Mode::Time,
                        "lives" => Mode::Lives,
                        _ => bail!("choose kills, time or lives"),
                    })
                }
                "--weapons" => {
                    opts.weapons = Some(match value()?.as_str() {
                        "basic" => WeaponMode::BasicWeapons,
                        "all" => WeaponMode::AllWeapons,
                        _ => bail!("choose basic or all"),
                    })
                }
                "--seed" => opts.seed = Some(value()?.parse()?),
                "--host" => opts.host = Some(value().unwrap_or_default()),
                "--join" => opts.join = Some(value().unwrap_or_default()),
                "--broker" => opts.broker = Some(value()?),
                "--room" => opts.room = Some(value()?),
                "--replay" => opts.replay = Some(value()?.into()),
                "--record" => opts.record = Some(value()?.into()),
                "--verify-replay" => opts.verify = Some(value()?.into()),
                "--skip-intro" => opts.skip_intro = true,
                "--no-main-menu-bg" => opts.no_music = true,
                "--mute" => opts.muted = true,
                "--fullscreen" => opts.fullscreen = Some(true),
                "--windowed" => opts.fullscreen = Some(false),
                "--rgb565" => opts.color_depth = crate::gpu::ColorDepth::Rgb565,
                "--headless" => opts.headless = true,
                "--capture" => opts.capture = Some(value()?.into()),
                "--frames" => opts.frames = Some(value()?.parse()?),
                "--ticks" => opts.ticks = Some(value()?.parse()?),
                other => bail!("unknown option {other}, run with --help for usage"),
            }
        }
        if let Some(path) = pack {
            let path = root.map_or_else(|| path.clone(), |root| root.join(&path));
            arena::content::mount(&path)?;
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        ensure!(
            opts.editor.is_none()
                || opts.arena.is_none()
                    && !opts.network()
                    && opts.replay.is_none()
                    && opts.record.is_none()
                    && !opts.observer,
            "run the editor separately from a match"
        );
        if let Some(root) = root {
            opts.resolve_files(root);
        }
        ensure!(
            opts.host.is_none() || opts.join.is_none(),
            "choose host or join"
        );
        #[cfg(not(target_arch = "wasm32"))]
        if opts.replay.as_deref().is_some_and(Self::is_arena_file) {
            opts.observer = true;
        }
        ensure!(
            !opts.economy || opts.arena == Some(arena::Mode::Competitive),
            "--economy requires --arena competitive"
        );
        let arena_play =
            opts.arena.is_some() || opts.arenas || opts.observer || opts.zoom.is_some();
        if opts.host.as_deref() == Some("") {
            let port = if arena_play && opts.broker.is_some() {
                0
            } else if arena_play {
                arena::DEFAULT_PORT
            } else {
                DEFAULT_PORT
            };
            opts.host = Some(format!("0.0.0.0:{port}"));
        }
        if arena_play {
            if opts.arena.is_none() && !opts.arenas {
                opts.arena = Some(arena::Mode::default());
            }
            ensure!(
                opts.players.is_none() || opts.total.is_none(),
                "choose --players or --total for arena seats"
            );
            ensure!(
                opts.weapons.is_none() && opts.mode.is_none(),
                "use --arena to select the mode and loadout"
            );
            ensure!(
                opts.join.is_none() || opts.record.is_none(),
                "arena recordings are saved by the host or server"
            );
            ensure!(
                opts.zoom.is_none_or(|z| (0.6..=3.0).contains(&z)),
                "zoom must be 0.6 to 3"
            );
            opts.arena_settings()?;
        } else {
            ensure!(
                opts.players
                    .is_none_or(|n| (1..=MAX_LOCAL_PLAYERS).contains(&n)),
                "one to three players can share a keyboard"
            );
            ensure!(
                opts.total.is_none_or(|n| (2..=MAX_PLAYERS).contains(&n)),
                "room size must be 2..4"
            );
        }
        ensure!(
            opts.limit.is_none_or(|n| (1..=9999).contains(&n)),
            "round limit must be 1..9999"
        );
        ensure!(
            opts.join.as_deref() != Some("") || opts.broker.is_some(),
            "--join needs an address"
        );
        ensure!(
            opts.broker.is_none()
                || (opts.network() && opts.room.as_ref().is_some_and(|s| !s.trim().is_empty())),
            "--broker requires --host or --join and --room"
        );
        ensure!(
            opts.room.is_none() || opts.broker.is_some(),
            "--room requires --broker"
        );
        ensure!(
            opts.replay.is_none() || (!opts.network() && opts.record.is_none()),
            "replay playback cannot join or record a game"
        );
        ensure!(
            opts.frames != Some(0) && opts.ticks != Some(0),
            "frame and tick limits must be positive"
        );
        if opts.headless && opts.ticks.is_none() && opts.frames.is_none() && !opts.network() {
            opts.frames = Some(1);
        }
        opts.muted |= opts.headless || std::env::var("BULANCI_MUTE").is_ok_and(|v| v == "1");
        Ok(opts)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn render_frames(&self) -> bool {
        !self.headless || self.capture.is_some() || self.frames.is_some()
    }

    fn resolve_files(&mut self, root: &Path) {
        for path in [
            &mut self.data,
            &mut self.maps,
            &mut self.record,
            &mut self.replay,
            &mut self.verify,
            &mut self.capture,
        ]
        .into_iter()
        .flatten()
        {
            if path.is_relative() {
                *path = root.join(&*path);
            }
        }
        if let Some(path) = self.level_file().filter(|path| path.is_relative()) {
            let file = root.join(path);
            if file.is_file() {
                self.level = Some(file.to_string_lossy().into_owned());
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn print_report(&self) -> Result<bool> {
        if self.help {
            println!("{}", HELP);
            return Ok(true);
        }
        if let Some(path) = &self.verify {
            if Self::is_arena_file(path) {
                let tape = arena::tape::Tape::load(path)?;
                let state = tape.verify()?;
                let hash = arena::tape::digest(&state)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>();
                println!("Verified {} arena frames   {hash}", state.tick);
                return Ok(true);
            }
            let replay = bulanci_core::replay::Replay::load(path)?;
            let snapshot = replay.verify()?;
            let hash = snapshot
                .hash
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            println!(
                "Verified {} frames through tick {}   {hash}",
                replay.len(),
                snapshot.tick
            );
            return Ok(true);
        }
        Ok(false)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn is_arena_file(path: &Path) -> bool {
        use std::io::Read;
        let mut bytes = [0u8; 4];
        std::fs::File::open(path)
            .and_then(|mut file| file.read_exact(&mut bytes))
            .is_ok()
            && &bytes == arena::tape::MAGIC
    }

    pub(crate) fn arena_settings(&self) -> Result<arena::Settings> {
        let mut settings = arena::Settings::new(self.arena.unwrap_or_default());
        settings.economy = self.economy;
        settings.bot_skill = self.bot_skill;
        if let Some(total) = self.total {
            settings.seats = total;
        }
        if let Some(total) = self.players {
            settings.seats = total.try_into()?;
        }
        if let Some(label) = &self.level {
            settings.map = arena::map_id(label)?;
        }
        if let Some(seed) = self.seed {
            settings.seed = seed.into();
        }
        if let Some(limit) = self.limit {
            settings.limit = limit.try_into()?;
        }
        settings.validate()?;
        Ok(settings)
    }

    pub fn network(&self) -> bool {
        self.host.is_some() || self.join.is_some()
    }

    pub(crate) fn level_id(&self) -> Option<u32> {
        let name = self.level.as_deref()?;
        match name.strip_prefix("0x").or_else(|| name.strip_prefix("0X")) {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => name.parse().ok(),
        }
    }

    fn level_file(&self) -> Option<&Path> {
        let path = Path::new(self.level.as_deref()?);
        path.extension()?
            .eq_ignore_ascii_case("eap")
            .then_some(path)
    }

    pub fn map_path(&self) -> Option<PathBuf> {
        let path = self.level_file()?.to_owned();
        if path.is_relative() && !path.exists() {
            if let Some(maps) = &self.maps {
                return Some(maps.join(path));
            }
        }
        Some(path)
    }

    pub fn launch(
        &self,
        settings: &Settings,
        levels: &[LevelDescriptor],
        custom: Option<u32>,
    ) -> Result<Option<MenuAction>> {
        if self.arena.is_some() || self.arenas {
            return Ok(None);
        }
        #[cfg(target_arch = "wasm32")]
        if !self.files.replay.is_empty() {
            return Ok(Some(MenuAction::Replay));
        }
        if self.replay.is_some() {
            return Ok(Some(MenuAction::Replay));
        }
        if self.level.is_none() && self.players.is_none() && !self.network() && self.ticks.is_none()
        {
            return Ok(None);
        }
        let level = match (custom, self.level.as_deref()) {
            (Some(key), _) => key,
            (_, None) => settings
                .installed_level(levels)
                .map_or(settings.level, |level| level.key),
            (_, Some(name)) => {
                let title = name.to_lowercase();
                let id = self.level_id();
                if let Some(key) = id
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|i| STOCK_LEVELS.get(i as usize))
                {
                    *key
                } else {
                    levels
                        .iter()
                        .find(|l| Some(l.key) == id)
                        .or_else(|| {
                            levels
                                .iter()
                                .find(|l| l.title.to_lowercase() == title)
                                .map(|level| crate::library::current_revision(levels, level))
                        })
                        .with_context(|| format!("level {name} isn't installed"))?
                        .key
                }
            }
        };
        let local = self.players.unwrap_or(1);
        let mut players = settings.players(local).to_vec();
        if let Some(name) = &self.name {
            players[0].name.clone_from(name);
        }
        let total = if self.network() {
            self.total.unwrap_or(local as u8 + 1)
        } else {
            local as u8
        };
        ensure!(
            self.host.is_none() || total > local as u8,
            "the host must leave a slot for a peer"
        );
        let (network, address) = if let Some(broker) = &self.broker {
            (
                Network::Internet,
                if broker.contains(':') {
                    broker.clone()
                } else {
                    format!("{broker}:{BROKER_PORT}")
                },
            )
        } else if let Some(addr) = self.join.as_ref().or(self.host.as_ref()) {
            (Network::Lan, addr.clone())
        } else {
            (Network::Local, String::new())
        };
        let mode = self.mode.unwrap_or(settings.mode);
        let setup = MatchSetup {
            level,
            players,
            total,
            mode,
            weapon_mode: self.weapons.unwrap_or(settings.weapon_mode),
            limit: self.limit.unwrap_or(settings.limits[mode as usize]),
            network,
            address,
            room: self.room.clone().unwrap_or_default(),
        };
        Ok(Some(if self.host.is_some() {
            MenuAction::Host(setup)
        } else if self.join.is_some() {
            MenuAction::Join(setup)
        } else {
            MenuAction::StartLocal(setup)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_launch_paths_use_the_game_files_directory() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut game =
            parse("--maps extras --level Arena.eap --record score.obr --capture final.png")?;
        game.resolve_files(root);
        assert_eq!(game.map_path(), Some(root.join("extras/Arena.eap")));
        assert_eq!(game.record, Some(root.join("score.obr")));
        assert_eq!(game.capture, Some(root.join("final.png")));

        let mut replay = parse("--replay score.obr --level 2")?;
        let absolute = root.parent().unwrap().join("other.obr");
        replay.verify = Some(absolute.clone());
        replay.resolve_files(root);
        assert_eq!(replay.replay, Some(root.join("score.obr")));
        assert_eq!(replay.verify, Some(absolute));
        assert_eq!(replay.level_id(), Some(2));
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn android_detects_arena_recordings_in_the_game_directory_before_validation() -> Result<()> {
        let root = std::env::temp_dir();
        let name = format!("bulanci-{}.obr", fastrand::u64(..));
        let path = root.join(&name);
        let settings = arena::Settings::new(arena::Mode::default());
        let tape = arena::tape::Recorder::new(settings).finish()?;
        std::fs::write(&path, tape.encode()?)?;
        let args = ["--replay".into(), name, "--total".into(), "100".into()];
        let parsed = Options::parse_in(args, Some(&root));
        std::fs::remove_file(&path)?;
        let replay = parsed?;
        assert_eq!(replay.replay, Some(path));
        assert!(replay.observer);
        assert!(replay.arena.is_some());
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn headless_recordings_only_need_an_adapter_for_requested_frames() -> Result<()> {
        for args in [
            "--headless --ticks 5 --record sample.obr",
            "--headless --join localhost",
        ] {
            let options = parse(args)?;
            assert!(!options.render_frames());
            assert!(options.muted);
        }
        for args in [
            "--ticks 5",
            "--headless --ticks 5 --capture sample.png",
            "--headless --frames 5",
            "--headless",
        ] {
            assert!(parse(args)?.render_frames());
        }
        Ok(())
    }

    fn parse(cmd: &str) -> Result<Options> {
        Options::parse(cmd.split_ascii_whitespace().map(str::to_owned))
    }

    #[test]
    fn only_competitive_matches_accept_economy() -> Result<()> {
        assert!(parse("--economy").is_err());
        assert!(parse("--arena tdm --economy").is_err());
        assert!(!parse("--arena competitive")?.arena_settings()?.economy);
        assert!(
            parse("--arena competitive --economy")?
                .arena_settings()?
                .economy
        );
        Ok(())
    }

    #[test]
    fn local_and_hosted_matches_inherit_the_weapon_setting_or_override_it() -> Result<()> {
        let settings = Settings {
            weapon_mode: WeaponMode::BasicWeapons,
            ..Settings::default()
        };
        for (command, expected) in [
            ("--players 2", WeaponMode::BasicWeapons),
            ("--players 2 --weapons all", WeaponMode::AllWeapons),
            ("--host --weapons basic", WeaponMode::BasicWeapons),
            ("--host --weapons all", WeaponMode::AllWeapons),
        ] {
            let Some(MenuAction::StartLocal(setup) | MenuAction::Host(setup)) =
                parse(command)?.launch(&settings, &[], None)?
            else {
                panic!("{command}");
            };
            assert_eq!(setup.weapon_mode, expected, "{command}");
        }
        assert_eq!(settings.weapon_mode, WeaponMode::BasicWeapons);
        Ok(())
    }

    #[test]
    fn community_updates_follow_the_guid_unless_a_specific_file_or_key_is_requested() -> Result<()>
    {
        let old = LevelDescriptor {
            key: 0x80000010,
            title: "Aréna".into(),
            guid: "level-a".into(),
            version: 1,
        };
        let newer = LevelDescriptor {
            key: 0x80000011,
            version: 2,
            ..old.clone()
        };
        let unrelated = LevelDescriptor {
            key: 0x80000012,
            guid: "level-b".into(),
            version: 30,
            ..old.clone()
        };
        let mut settings = Settings::default();
        settings.select_level(&old);
        let levels = [old, unrelated, newer];
        for (command, file, expected) in [
            ("--players 1", None, levels[2].key),
            ("--level ARÉNA", None, levels[2].key),
            ("--level 0x80000010", None, levels[0].key),
            ("--level old.eap", Some(levels[0].key), levels[0].key),
        ] {
            let Some(MenuAction::StartLocal(setup)) =
                parse(command)?.launch(&settings, &levels, file)?
            else {
                panic!("{command}");
            };
            assert_eq!(setup.level, expected, "{command}");
        }
        Ok(())
    }

    #[test]
    fn a_map_id_takes_precedence_over_a_numeric_title() -> Result<()> {
        let mut levels = bulanci_core::levels::LevelRuntime::catalog(1)?;
        let key = 0xd9d1ee1b_u32;
        levels[0].title = key.to_string();
        levels.push(LevelDescriptor {
            key,
            title: "Aréna".into(),
            guid: "level-a".into(),
            version: 1,
        });
        for id in [key.to_string(), format!("{key:#x}"), "ARÉNA".into()] {
            let launch = parse(&format!("--level {id}"))?;
            let Some(MenuAction::StartLocal(setup)) =
                launch.launch(&Settings::default(), &levels, None)?
            else {
                unreachable!()
            };
            assert_eq!(setup.level, key);
        }
        Ok(())
    }

    #[test]
    fn room_roles_and_invalid_options() {
        let host =
            parse("--host --players 2 --total 4 --room pool --broker localhost --level 3").unwrap();
        let Some(MenuAction::Host(s)) = host.launch(&Settings::default(), &[], None).unwrap()
        else {
            panic!()
        };
        assert_eq!((s.level, s.players.len(), s.total), (65857, 2, 4));
        for cmd in [
            "--players 0",
            "--players 4",
            "--join",
            "--host --join x",
            "--host --broker x",
            "--limit 0",
            "--weapons",
            "--weapons invalid",
            "--record",
        ] {
            assert!(parse(cmd).is_err(), "{cmd}");
        }
    }
}
