use crate::engine::{EngineSimulation, TICK_RATE};
use crate::levels::{
    self, LevelData, LevelDescriptor, LevelIntro, LevelRole, LevelRuntime, LevelSource, LevelState,
};
use crate::{FrameInputs, RoundRules, WorldState};
use anyhow::{ensure, Context, Result};
use blake2::{Blake2s256, Digest};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

pub const PROTOCOL_VERSION: u16 = 5;
pub const SIMULATION_ID: [u8; 32] = *include_bytes!(concat!(env!("OUT_DIR"), "/simulation.id"));
pub const TICK_MS: u64 = (1000 + TICK_RATE / 2) / TICK_RATE;
pub const MAX_PLAYERS: u8 = crate::engine::PLAYER_SLOTS as u8;
pub const HISTORY_TICKS: usize = 4 * TICK_RATE as usize;
pub const RECOVERY_TICKS: usize = 16 * TICK_RATE as usize;
pub const MAX_INPUT_LEAD: u64 = 120;
pub const MAX_FRAME_GAP: u64 = 24;
pub const MAX_ADAPTIVE_DELAY: u64 = MAX_INPUT_LEAD - MAX_FRAME_GAP;
const PREDICTION_HEADROOM: u64 = 4;
pub const MAX_PREDICTION: u64 = MAX_ADAPTIVE_DELAY + PREDICTION_HEADROOM;
pub const MAX_SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;
const MAX_CONTROL_COMMANDS: usize = 16;
const COUNTDOWN_SECONDS: u32 = 5;
const COUNTDOWN_TICKS: u16 = (COUNTDOWN_SECONDS as u64 * TICK_RATE) as u16;
const SNAPSHOT_MAGIC: &[u8; 4] = b"OBSN";
pub type StateHash = [u8; 32];

fn check_protocol(protocol: u16) -> Result<()> {
    ensure!(
        protocol == PROTOCOL_VERSION,
        "incompatible simulation/engine version (protocol {protocol}, expected {PROTOCOL_VERSION}). Use the matching Open Bulánci build."
    );
    Ok(())
}

pub fn check_simulation_id(id: &[u8; 32]) -> Result<()> {
    let revision = |bytes: &[u8; 32]| u64::from_be_bytes(bytes[..8].try_into().unwrap());
    ensure!(
        id == &SIMULATION_ID,
        "incompatible simulation/engine version (required {:016x}, installed {:016x}). Use the matching Open Bulánci build.",
        revision(id), revision(&SIMULATION_ID)
    );
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MatchConfig {
    pub protocol: u16,
    pub simulation_id: [u8; 32],
    pub capacity: u8,
    pub tick_ms: u64,
    pub input_delay: u8,
    pub seed: u32,
    pub rules: RoundRules,
    pub map_key: u32,
    pub content_hash: StateHash,
    pub community: bool,
    pub networked: bool,
    pub countdown: bool,
}

impl Default for MatchConfig {
    fn default() -> Self {
        Self {
            protocol: PROTOCOL_VERSION,
            simulation_id: SIMULATION_ID,
            capacity: 2,
            tick_ms: TICK_MS,
            input_delay: 3,
            seed: 1,
            rules: RoundRules::default(),
            map_key: 0,
            content_hash: [0; 32],
            community: false,
            networked: false,
            countdown: false,
        }
    }
}

impl MatchConfig {
    pub fn tick_duration(&self) -> Duration {
        self.tick_duration_after(0)
    }

    pub fn tick_duration_after(&self, completed_ticks: u64) -> Duration {
        let tick = completed_ticks % TICK_RATE;
        let nanos = |ticks: u64| (ticks * 1_000_000_000).div_ceil(TICK_RATE);
        Duration::from_nanos(nanos(tick + 1) - nanos(tick))
    }

    fn level_role(&self) -> LevelRole {
        if self.networked {
            LevelRole::Host
        } else {
            LevelRole::Offline
        }
    }

    pub fn for_map(map_key: u32) -> Result<Self> {
        if map_key == 0 {
            return Ok(Self::default());
        }
        Ok(Self {
            map_key,
            content_hash: levels::content_hash(map_key)?,
            ..Self::default()
        })
    }

    pub fn for_source(source: &LevelSource) -> Result<Self> {
        source.validate()?;
        Ok(Self {
            map_key: source.map_key(),
            content_hash: source.content_hash()?,
            community: !source.is_stock(),
            ..Self::default()
        })
    }

    pub fn compatible(&self, other: &Self) -> bool {
        self.protocol == PROTOCOL_VERSION
            && self.protocol == other.protocol
            && self.simulation_id == SIMULATION_ID
            && self.simulation_id == other.simulation_id
            && self.tick_ms == other.tick_ms
            && self.map_key == other.map_key
            && self.community == other.community
            && self.content_hash == other.content_hash
    }

    pub fn validate(&self) -> Result<()> {
        check_protocol(self.protocol)?;
        check_simulation_id(&self.simulation_id)?;
        ensure!(
            (1..=MAX_PLAYERS).contains(&self.capacity),
            "invalid room capacity"
        );
        ensure!(self.tick_ms == TICK_MS, "incompatible tick cadence");
        ensure!(
            u64::from(self.input_delay) < TICK_RATE,
            "configured input delay must be below one second"
        );
        ensure!(
            (1..=9999).contains(&self.rules.limit),
            "invalid round limit"
        );
        if self.community {
            ensure!(
                self.map_key != 0 && self.content_hash != [0; 32],
                "missing community level identity"
            );
        } else {
            let installed = Self::for_map(self.map_key)?;
            ensure!(
                installed.content_hash == self.content_hash,
                "level content mismatch"
            );
        }
        Ok(())
    }

    pub fn simulation(&self) -> Result<EngineSimulation> {
        self.validate()?;
        let mut simulation = EngineSimulation::new();
        simulation.set_seed(self.seed);
        simulation.state.level_id = self.map_key;
        Ok(simulation)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RosterEntry {
    pub id: u8,
    pub name: String,
    pub team: u8,
}

impl RosterEntry {
    fn validate(&self, capacity: u8) -> Result<()> {
        ensure!(
            self.id < capacity && self.team < 8,
            "invalid player slot or color"
        );
        ensure!(
            !self.name.trim().is_empty()
                && self.name.len() <= 96
                && !self.name.chars().any(char::is_control),
            "invalid player name"
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Phase {
    Lobby,
    Playing,
    Paused,
    Ended,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Command {
    Join(RosterEntry),
    Leave(u8),
    Start,
    Pause(bool),
    End,
    PauseSlots(u8),
    BonusKey { source: u8, key: u8 },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InputFrame {
    pub tick: u64,
    pub player: u8,
    #[serde(with = "buttons")]
    pub inputs: FrameInputs,
}

impl FrameInputs {
    pub fn held_with(self, next: Self) -> Self {
        Self {
            up: self.up && next.up,
            down: self.down && next.down,
            left: self.left && next.left,
            right: self.right && next.right,
            shoot: self.shoot && next.shoot,
            next_weapon: self.next_weapon && next.next_weapon,
        }
    }
}

pub(crate) mod buttons {
    use crate::FrameInputs;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    const UP: u8 = 1 << 0;
    const DOWN: u8 = 1 << 1;
    const LEFT: u8 = 1 << 2;
    const RIGHT: u8 = 1 << 3;
    const SHOOT: u8 = 1 << 4;
    const NEXT_WEAPON: u8 = 1 << 5;
    const ALL: u8 = UP | DOWN | LEFT | RIGHT | SHOOT | NEXT_WEAPON;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(try_from = "u8", into = "u8")]
    pub(crate) struct Buttons(u8);

    impl TryFrom<u8> for Buttons {
        type Error = &'static str;

        fn try_from(mask: u8) -> Result<Self, Self::Error> {
            if mask & !ALL == 0 {
                Ok(Self(mask))
            } else {
                Err("invalid input buttons")
            }
        }
    }

    impl From<Buttons> for u8 {
        fn from(keys: Buttons) -> Self {
            keys.0
        }
    }

    impl From<FrameInputs> for Buttons {
        fn from(keys: FrameInputs) -> Self {
            let held = |pressed, button| if pressed { button } else { 0 };
            Self(
                held(keys.up, UP)
                    | held(keys.down, DOWN)
                    | held(keys.left, LEFT)
                    | held(keys.right, RIGHT)
                    | held(keys.shoot, SHOOT)
                    | held(keys.next_weapon, NEXT_WEAPON),
            )
        }
    }

    impl From<Buttons> for FrameInputs {
        fn from(Buttons(mask): Buttons) -> Self {
            Self {
                up: mask & UP != 0,
                down: mask & DOWN != 0,
                left: mask & LEFT != 0,
                right: mask & RIGHT != 0,
                shoot: mask & SHOOT != 0,
                next_weapon: mask & NEXT_WEAPON != 0,
            }
        }
    }

    pub fn serialize<S: Serializer>(keys: &FrameInputs, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            return keys.serialize(serializer);
        }
        Buttons::from(*keys).serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<FrameInputs, D::Error> {
        if deserializer.is_human_readable() {
            return FrameInputs::deserialize(deserializer);
        }
        Buttons::deserialize(deserializer).map(Into::into)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuthoritativeFrame {
    pub tick: u64,
    pub inputs: Vec<InputFrame>,
    pub commands: Vec<Command>,
    pub hash: StateHash,
}

impl AuthoritativeFrame {
    pub(crate) fn validate(&self, capacity: u8) -> Result<()> {
        ensure!(
            self.tick > 0 && self.inputs.len() <= capacity as usize,
            "invalid input frame"
        );
        Command::validate_batch(&self.commands, capacity)?;
        for input in &self.inputs {
            ensure!(
                input.tick == self.tick && input.player < capacity,
                "invalid input slot or tick"
            );
        }
        ensure!(
            self.inputs
                .windows(2)
                .all(|pair| pair[0].player < pair[1].player),
            "unsorted or duplicate player inputs"
        );
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snapshot {
    pub config: MatchConfig,
    pub tick: u64,
    pub roster: Vec<RosterEntry>,
    pub phase: Phase,
    pub simulation: EngineSimulation,
    pub level: Option<LevelState>,
    pub hash: StateHash,
    source: Option<LevelSource>,
    recent: VecDeque<AuthoritativeFrame>,
    countdown_ticks: u16,
}

#[derive(Serialize, Deserialize)]
struct TickState<Roster, Simulation, Level> {
    tick: u64,
    roster: Roster,
    phase: Phase,
    countdown_ticks: u16,
    simulation: Simulation,
    level: Option<Level>,
}

type RecordedTick = TickState<Vec<RosterEntry>, EngineSimulation, (LevelDescriptor, LevelData)>;
type CurrentTick<'a> =
    TickState<&'a [RosterEntry], &'a EngineSimulation, (&'a LevelDescriptor, &'a LevelData)>;

impl Snapshot {
    pub fn pause_mask(&self) -> u8 {
        self.simulation.state.round.paused_slots
    }

    pub fn countdown(&self) -> Option<u8> {
        (self.countdown_ticks != 0)
            .then(|| ((COUNTDOWN_TICKS - self.countdown_ticks) as u64 / TICK_RATE) as u8)
    }

    fn current_tick(&self) -> CurrentTick<'_> {
        TickState {
            tick: self.tick,
            roster: &self.roster,
            phase: self.phase,
            countdown_ticks: self.countdown_ticks,
            simulation: &self.simulation,
            level: self.level.as_ref().map(LevelState::hash_fields),
        }
    }

    pub(crate) fn checkpoint(&self) -> Result<Box<[u8]>> {
        Ok(postcard::to_allocvec(&self.current_tick())?.into_boxed_slice())
    }

    fn resume(&self, bytes: &[u8], hash: StateHash) -> Result<Self> {
        let tick: RecordedTick = postcard::from_bytes(bytes)?;
        let level = match tick.level {
            Some((descriptor, data)) => {
                let source = if let Some(level) = &self.level {
                    level.source.clone()
                } else if let Some(source) = &self.source {
                    source.clone()
                } else {
                    LevelSource::stock(self.config.map_key)?
                };
                Some(LevelState::from_checkpoint(source, descriptor, data))
            }
            None => None,
        };
        let restored = Self {
            config: self.config.clone(),
            tick: tick.tick,
            roster: tick.roster,
            phase: tick.phase,
            simulation: tick.simulation,
            level,
            hash,
            source: if tick.phase == Phase::Lobby {
                self.source.clone()
            } else {
                None
            },
            recent: VecDeque::new(),
            countdown_ticks: tick.countdown_ticks,
        };
        ensure!(
            restored.state_hash()? == hash,
            "replay checkpoint hash mismatch"
        );
        Ok(restored)
    }

    pub fn state_hash(&self) -> Result<StateHash> {
        const INLINE_STATE_BYTES: usize = 4096;
        let state = (&self.config, self.current_tick());
        let mut buffer = [0; INLINE_STATE_BYTES];
        let hash = match postcard::to_slice(&state, &mut buffer) {
            Ok(bytes) => Blake2s256::digest(bytes),
            Err(postcard::Error::SerializeBufferFull) => {
                Blake2s256::digest(postcard::to_allocvec(&state)?)
            }
            Err(error) => return Err(error.into()),
        };
        Ok(hash.into())
    }

    pub fn validate(&self) -> Result<()> {
        self.config.validate()?;
        self.simulation.validate().map_err(anyhow::Error::msg)?;
        let world = &self.simulation.state;
        if self.countdown_ticks != 0 {
            ensure!(
                self.config.countdown
                    && self.countdown_ticks <= COUNTDOWN_TICKS
                    && matches!(self.phase, Phase::Playing | Phase::Paused)
                    && world.tick == 0,
                "inconsistent round countdown"
            );
        }
        ensure!(
            world.level_id == self.config.map_key,
            "simulation level mismatch"
        );
        ensure!(
            world.round.finished == (self.phase == Phase::Ended),
            "invalid round completion"
        );
        ensure!(
            world.round.paused == (self.phase == Phase::Paused),
            "invalid pause state"
        );
        if self.phase != Phase::Lobby {
            ensure!(
                world.round.rules == self.config.rules,
                "round rules mismatch"
            );
        }
        ensure!(
            self.roster.len() <= self.config.capacity as usize,
            "oversized roster"
        );
        ensure!(
            self.roster.windows(2).all(|p| p[0].id < p[1].id),
            "noncanonical roster"
        );
        for entry in &self.roster {
            entry.validate(self.config.capacity)?;
            ensure!(
                self.simulation
                    .state
                    .players
                    .iter()
                    .any(|p| p.id == entry.id && p.team == entry.team && p.name == entry.name),
                "roster does not match simulation"
            );
        }
        validate_pause_slots(self.pause_mask(), &self.roster)?;
        for player in &self.simulation.state.players {
            ensure!(
                player.id >= MAX_PLAYERS || self.roster.iter().any(|entry| entry.id == player.id),
                "unowned player in simulation"
            );
        }
        let expects_level = self.config.community || self.config.map_key != 0;
        ensure!(
            self.level.is_some() == (expects_level && self.phase != Phase::Lobby),
            "missing or unexpected level"
        );
        ensure!(
            self.source.is_some() == (self.config.community && self.phase == Phase::Lobby),
            "invalid level source"
        );
        if let Some(level) = &self.level {
            level.validate()?;
            ensure!(
                level.map_key() == self.config.map_key
                    && level.role == self.config.level_role()
                    && level.source.is_stock() != self.config.community
                    && level.content_hash()? == self.config.content_hash,
                "level identity mismatch"
            );
        }
        if let Some(source) = &self.source {
            source.validate()?;
            ensure!(
                !source.is_stock()
                    && source.map_key() == self.config.map_key
                    && source.content_hash()? == self.config.content_hash,
                "source identity mismatch"
            );
        }
        ensure!(
            self.hash == self.state_hash()?,
            "invalid snapshot state hash"
        );
        ensure!(
            self.recent.len() <= RECOVERY_TICKS,
            "oversized snapshot history"
        );
        if let Some(last) = self.recent.back() {
            ensure!(last.hash == self.hash, "history does not match checkpoint");
        }
        let mut tick = self.tick;
        for frame in self.recent.iter().rev() {
            frame.validate(self.config.capacity)?;
            ensure!(tick == frame.tick, "incomplete snapshot history");
            tick -= 1;
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        encode(SNAPSHOT_MAGIC, self, MAX_SNAPSHOT_BYTES)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let snapshot: Self = decode(SNAPSHOT_MAGIC, bytes, MAX_SNAPSHOT_BYTES)?;
        snapshot.validate()?;
        Ok(snapshot)
    }
}

pub(crate) fn encode<T: Serialize>(magic: &[u8; 4], item: &T, limit: usize) -> Result<Vec<u8>> {
    encode_payload(magic, &postcard::to_allocvec(item)?, limit)
}

pub(crate) fn encode_payload(magic: &[u8; 4], raw: &[u8], limit: usize) -> Result<Vec<u8>> {
    ensure!(raw.len() <= limit, "serialized data exceeds size limit");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(magic);
    bytes.extend_from_slice(&PROTOCOL_VERSION.to_le_bytes());
    bytes.extend_from_slice(&SIMULATION_ID);
    bytes.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&Blake2s256::digest(raw));
    bytes.extend_from_slice(&zstd::bulk::compress(raw, 1)?);
    Ok(bytes)
}

pub(crate) fn decode<T: DeserializeOwned>(
    magic: &[u8; 4],
    bytes: &[u8],
    limit: usize,
) -> Result<T> {
    let raw = decode_payload(magic, bytes, limit)?;
    let (value, tail) = postcard::take_from_bytes(&raw)?;
    ensure!(tail.is_empty(), "trailing bytes in payload");
    Ok(value)
}

pub(crate) fn decode_payload(magic: &[u8; 4], bytes: &[u8], limit: usize) -> Result<Vec<u8>> {
    const SIZE: usize = 6 + SIMULATION_ID.len();
    const CHECKSUM: usize = SIZE + size_of::<u32>();
    const HEADER: usize = CHECKSUM + size_of::<StateHash>();
    ensure!(
        bytes.len() >= 6 && &bytes[..4] == magic,
        "invalid file format"
    );
    check_protocol(u16::from_le_bytes(bytes[4..6].try_into()?))?;
    ensure!(
        bytes.len() > HEADER && bytes.len() <= limit + limit / 128 + 1024,
        "invalid compressed length"
    );
    check_simulation_id(bytes[6..SIZE].try_into()?)?;
    let size = u32::from_le_bytes(bytes[SIZE..CHECKSUM].try_into()?) as usize;
    ensure!(size <= limit, "decoded length exceeds size limit");
    let raw = zstd::bulk::decompress(&bytes[HEADER..], size)?;
    ensure!(
        raw.len() == size && Blake2s256::digest(&raw)[..] == bytes[CHECKSUM..HEADER],
        "corrupt payload"
    );
    Ok(raw)
}

type InputSlots = [Option<FrameInputs>; MAX_PLAYERS as usize];

fn validate_pause_slots(mask: u8, roster: &[RosterEntry]) -> Result<()> {
    let active = roster
        .iter()
        .fold(0u8, |slots, entry| slots | (1 << entry.id));
    ensure!(mask & !active == 0, "pause owner is not in the roster");
    Ok(())
}

impl Command {
    pub(crate) fn validate_batch(commands: &[Self], capacity: u8) -> Result<()> {
        ensure!(capacity <= MAX_PLAYERS, "invalid room capacity");
        let mut keys = [0; MAX_PLAYERS as usize];
        let mut controls = 0;
        for command in commands {
            match command {
                Self::Join(player) => player.validate(capacity)?,
                Self::Leave(id) => ensure!(*id < capacity, "invalid departure"),
                Self::PauseSlots(mask) => ensure!(*mask < 1 << capacity, "invalid pause slots"),
                Self::BonusKey { source, key } => {
                    ensure!(*source < capacity, "invalid bonus key source");
                    ensure!(*key < 4, "invalid bonus key");
                    let count = &mut keys[*source as usize];
                    *count += 1;
                    ensure!(
                        *count <= EngineSimulation::BONUS_KEY_CAPACITY,
                        "too many bonus keys"
                    );
                    continue;
                }
                _ => {}
            }
            controls += 1;
            ensure!(
                controls <= MAX_CONTROL_COMMANDS,
                "too many control commands"
            );
        }
        Ok(())
    }

    fn apply(&self, phase: &mut Phase, roster: &mut Vec<RosterEntry>) -> Result<()> {
        ensure!(*phase != Phase::Ended, "match has already ended");
        match self {
            Self::Join(player) => {
                let slot = roster
                    .binary_search_by_key(&player.id, |p| p.id)
                    .err()
                    .context("player slot already occupied")?;
                roster.insert(slot, player.clone());
            }
            Self::Leave(id) => {
                let slot = roster
                    .binary_search_by_key(id, |p| p.id)
                    .ok()
                    .context("player slot is empty")?;
                roster.remove(slot);
            }
            Self::Start => {
                ensure!(
                    *phase == Phase::Lobby && !roster.is_empty(),
                    "cannot start this match"
                );
                *phase = Phase::Playing;
            }
            Self::Pause(_) | Self::PauseSlots(_) => {
                ensure!(*phase != Phase::Lobby, "cannot pause in the lobby");
                if let Self::PauseSlots(mask) = self {
                    validate_pause_slots(*mask, roster)?;
                }
                *phase = if matches!(self, Self::Pause(false) | Self::PauseSlots(0)) {
                    Phase::Playing
                } else {
                    Phase::Paused
                };
            }
            Self::End => {
                ensure!(*phase != Phase::Lobby, "cannot end an unstarted match");
                *phase = Phase::Ended;
            }
            Self::BonusKey { source, .. } => {
                ensure!(
                    roster.iter().any(|entry| entry.id == *source),
                    "bonus key from inactive player"
                );
            }
        }
        Ok(())
    }
}

fn attach_player(sim: &mut EngineSimulation, entry: &RosterEntry) -> Result<()> {
    let width = sim.tunables.arena_w;
    let height = sim.tunables.arena_h;
    let x = if entry.id % 2 == 0 {
        width / 4
    } else {
        width - width / 4
    };
    let y = if entry.id < 2 {
        height / 3
    } else {
        height - height / 3
    };
    sim.add_player(entry.id, entry.team, x, y);
    let player = sim
        .state
        .players
        .iter_mut()
        .find(|p| p.id == entry.id)
        .context("simulation rejected a player")?;
    player.name.clone_from(&entry.name);
    player.team = entry.team;
    player.color = entry.team;
    Ok(())
}

pub(crate) struct Timeline {
    pub(crate) snapshot: Snapshot,
    runtime: Option<LevelRuntime>,
}

impl Timeline {
    pub(crate) fn new(snapshot: Snapshot) -> Result<Self> {
        Self::with_history(snapshot).map(|(game, _)| game)
    }

    fn with_history(mut snapshot: Snapshot) -> Result<(Self, VecDeque<AuthoritativeFrame>)> {
        snapshot.validate()?;
        let recent = std::mem::take(&mut snapshot.recent);
        Ok((Self::restore(snapshot)?, recent))
    }

    fn restore(snapshot: Snapshot) -> Result<Self> {
        let runtime = snapshot
            .level
            .as_ref()
            .map(LevelRuntime::restore)
            .transpose()?;
        Ok(Self { snapshot, runtime })
    }

    pub(crate) fn replay_from(
        &mut self,
        initial: &Snapshot,
        checkpoint: Option<(&[u8], StateHash)>,
    ) -> Result<()> {
        let state = match checkpoint {
            Some((bytes, hash)) => initial.resume(bytes, hash)?,
            None => {
                let mut initial = initial.clone();
                initial.recent.clear();
                initial
            }
        };
        match (&self.snapshot.level, &state.level) {
            (Some(current), Some(saved)) if current.source == saved.source => self.snapshot = state,
            _ => *self = Self::restore(state)?,
        }
        Ok(())
    }

    fn command(&mut self, command: &Command) -> Result<()> {
        let state = &mut self.snapshot;
        command.apply(&mut state.phase, &mut state.roster)?;
        let sim = &mut state.simulation;
        match command {
            Command::Join(player) => attach_player(sim, player)?,
            Command::Leave(id) => {
                sim.remove_player(*id);
                let owners = sim.state.round.paused_slots;
                if owners & (1 << id) != 0 {
                    sim.set_paused_slots(owners & !(1 << id));
                    if !sim.state.round.paused {
                        state.phase = Phase::Playing;
                    }
                }
            }
            Command::Start => {
                let config = &state.config;
                if config.countdown {
                    state.countdown_ticks = COUNTDOWN_TICKS;
                }
                sim.start_round(config.rules, config.seed);
                sim.state.level_id = config.map_key;
                if config.community || config.map_key != 0 {
                    let source = match state.source.take() {
                        Some(source) => source,
                        None => LevelSource::stock(config.map_key)?,
                    };
                    let (runtime, level) = LevelRuntime::load_with_intro(
                        source,
                        config.seed,
                        sim,
                        config.level_role(),
                        LevelIntro {
                            elapsed_ms: if config.countdown {
                                COUNTDOWN_SECONDS * 1000
                            } else {
                                0
                            },
                            ..LevelIntro::default()
                        },
                    )?;
                    self.runtime = Some(runtime);
                    state.level = Some(level);
                }
            }
            Command::Pause(paused) => sim.set_paused(*paused),
            Command::PauseSlots(mask) => sim.set_paused_slots(*mask),
            Command::BonusKey { source, key } => {
                if state.phase == Phase::Playing && state.countdown_ticks == 0 {
                    sim.press_bonus_key(*source, *key);
                }
            }
            Command::End => {
                state.countdown_ticks = 0;
                sim.set_paused(false);
                sim.end_round();
            }
        }
        Ok(())
    }

    fn step(&mut self, commands: &[Command], inputs: &InputSlots) -> Result<()> {
        self.simulate(commands, inputs)?;
        self.snapshot.hash = self.snapshot.state_hash()?;
        Ok(())
    }

    fn simulate(&mut self, commands: &[Command], inputs: &InputSlots) -> Result<()> {
        ensure!(
            self.snapshot.phase != Phase::Ended,
            "match has already ended"
        );
        let next = self
            .snapshot
            .tick
            .checked_add(1)
            .context("match tick overflow")?;
        self.snapshot.simulation.state.events.clear();
        let counting_down = self.snapshot.countdown_ticks != 0;
        let local_pause = self.snapshot.phase == Phase::Paused && !self.snapshot.config.networked;
        for command in commands {
            self.command(command)?;
        }
        let state = &mut self.snapshot;
        let playing = state.phase == Phase::Playing && !local_pause;
        if counting_down && playing {
            state.countdown_ticks -= 1;
            if state.countdown_ticks == 0 {
                state
                    .simulation
                    .advance_level_intro(COUNTDOWN_SECONDS * 1000);
            }
        }
        if playing && state.countdown_ticks == 0 {
            if let (Some(runtime), Some(level)) = (&mut self.runtime, &mut state.level) {
                let delta_ms = state.simulation.next_tick_ms();
                runtime.step(level, &mut state.simulation, inputs, delta_ms)?;
            } else {
                state.simulation.tick(inputs);
            }
            if state.simulation.state.round.finished {
                state.phase = Phase::Ended;
            }
        } else if state.phase == Phase::Paused
            && !state.config.networked
            && state.simulation.pause_timers_pending()
        {
            state
                .simulation
                .tick_with_elapsed(&[], EngineSimulation::tick_ms_after(state.tick));
        }
        state.tick = next;
        Ok(())
    }

    fn advance(
        &mut self,
        commands: Vec<Command>,
        inputs: InputSlots,
    ) -> Result<AuthoritativeFrame> {
        self.step(&commands, &inputs)?;
        let state = &self.snapshot;
        let inputs = state
            .roster
            .iter()
            .map(|entry| InputFrame {
                tick: state.tick,
                player: entry.id,
                inputs: inputs[entry.id as usize].unwrap_or_default(),
            })
            .collect();
        Ok(AuthoritativeFrame {
            tick: state.tick,
            inputs,
            commands,
            hash: state.hash,
        })
    }

    fn apply(&mut self, frame: &AuthoritativeFrame) -> Result<()> {
        let before = self.snapshot.clone();
        let result = self.play_recorded(frame);
        if result.is_err() {
            *self = Self::restore(before)?;
        }
        result
    }

    pub(crate) fn play_recorded(&mut self, frame: &AuthoritativeFrame) -> Result<()> {
        frame.validate(self.snapshot.config.capacity)?;
        ensure!(
            self.snapshot.tick.checked_add(1) == Some(frame.tick),
            "nonconsecutive frame"
        );
        let mut inputs = [None; MAX_PLAYERS as usize];
        for input in &frame.inputs {
            inputs[input.player as usize] = Some(input.inputs);
        }
        self.play_controls(&frame.commands, &inputs, &frame.hash)
    }

    pub(crate) fn play_controls(
        &mut self,
        commands: &[Command],
        inputs: &InputSlots,
        hash: &StateHash,
    ) -> Result<()> {
        self.step(commands, inputs)?;
        ensure!(
            self.snapshot.roster.iter().map(|p| p.id).eq(inputs
                .iter()
                .enumerate()
                .filter_map(|(id, keys)| keys.as_ref().map(|_| id as u8))),
            "frame input roster mismatch at tick {}",
            self.snapshot.tick
        );
        ensure!(
            self.snapshot.hash == *hash,
            "state hash mismatch at tick {}",
            self.snapshot.tick
        );
        Ok(())
    }
}

#[derive(Default)]
struct Inputs(BTreeMap<u64, InputSlots>);

impl Inputs {
    fn submit(&mut self, after: u64, capacity: u8, input: InputFrame) -> Result<bool> {
        ensure!(input.player < capacity, "player outside room");
        if input.tick <= after {
            return Ok(false);
        }
        ensure!(input.tick - after <= MAX_INPUT_LEAD, "input too far ahead");
        let queued = &mut self.0.entry(input.tick).or_default()[input.player as usize];
        if queued.is_some() {
            return Ok(false);
        }
        *queued = Some(input.inputs);
        Ok(true)
    }

    fn at(&self, tick: u64) -> InputSlots {
        self.0.get(&tick).copied().unwrap_or_default()
    }

    fn remove_player_from(&mut self, player: u8, tick: u64) {
        self.0.retain(|&t, slots| {
            if t < tick {
                return true;
            }
            slots[player as usize] = None;
            slots.iter().any(Option::is_some)
        });
    }
}

fn remember(history: &mut VecDeque<AuthoritativeFrame>, frame: AuthoritativeFrame) {
    if history.len() >= RECOVERY_TICKS {
        history.pop_front();
    }
    history.push_back(frame);
}

fn after(
    history: &VecDeque<AuthoritativeFrame>,
    tick: u64,
) -> impl Iterator<Item = &AuthoritativeFrame> {
    let remaining = history
        .back()
        .map_or(0, |frame| frame.tick.saturating_sub(tick));
    let count = remaining.min(history.len() as u64) as usize;
    history.iter().skip(history.len() - count)
}

pub struct Authority {
    game: Timeline,
    inputs: Inputs,
    commands: BTreeMap<u64, Vec<Command>>,
    history: VecDeque<AuthoritativeFrame>,
}

impl Authority {
    pub fn new(
        config: MatchConfig,
        simulation: EngineSimulation,
        roster: Vec<RosterEntry>,
    ) -> Result<Self> {
        Self::initialize(config, simulation, roster, None)
    }

    pub fn with_source(
        config: MatchConfig,
        simulation: EngineSimulation,
        roster: Vec<RosterEntry>,
        source: LevelSource,
    ) -> Result<Self> {
        ensure!(
            config.compatible(&MatchConfig::for_source(&source)?),
            "incompatible level source"
        );
        Self::initialize(
            config,
            simulation,
            roster,
            (!source.is_stock()).then_some(source),
        )
    }

    fn initialize(
        config: MatchConfig,
        mut simulation: EngineSimulation,
        mut roster: Vec<RosterEntry>,
        source: Option<LevelSource>,
    ) -> Result<Self> {
        config.validate()?;
        simulation.validate().map_err(anyhow::Error::msg)?;
        simulation.state.level_id = config.map_key;
        ensure!(roster.len() <= config.capacity as usize, "oversized room");
        roster.sort_by_key(|entry| entry.id);
        for entry in &roster {
            entry.validate(config.capacity)?;
            attach_player(&mut simulation, entry)?;
        }
        let mut snapshot = Snapshot {
            config,
            simulation,
            roster,
            phase: Phase::Lobby,
            source,
            hash: [0; 32],
            tick: 0,
            level: None,
            recent: VecDeque::new(),
            countdown_ticks: 0,
        };
        snapshot.hash = snapshot.state_hash()?;
        Self::from_snapshot(snapshot)
    }

    pub fn from_snapshot(snapshot: Snapshot) -> Result<Self> {
        let (game, history) = Timeline::with_history(snapshot)?;
        Ok(Self {
            game,
            inputs: Inputs::default(),
            history,
            commands: BTreeMap::new(),
        })
    }

    pub fn tick(&self) -> u64 {
        self.game.snapshot.tick
    }
    pub fn phase(&self) -> Phase {
        self.game.snapshot.phase
    }
    pub fn pause_mask(&self) -> u8 {
        self.game.snapshot.pause_mask()
    }
    pub fn countdown(&self) -> Option<u8> {
        self.game.snapshot.countdown()
    }
    pub fn snapshot(&self) -> Snapshot {
        self.game.snapshot.clone()
    }

    pub fn sync_snapshot(&self) -> Snapshot {
        self.sync_snapshot_since(0)
    }

    pub fn sync_snapshot_since(&self, through: u64) -> Snapshot {
        let mut snapshot = self.snapshot();
        snapshot.recent = self
            .frames_since(through.saturating_sub(1))
            .cloned()
            .collect();
        snapshot
    }

    pub fn hash(&self) -> StateHash {
        self.game.snapshot.hash
    }
    pub fn simulation(&self) -> &EngineSimulation {
        &self.game.snapshot.simulation
    }
    pub fn world(&self) -> &WorldState {
        &self.simulation().state
    }
    pub fn roster(&self) -> &[RosterEntry] {
        &self.game.snapshot.roster
    }
    pub fn level(&self) -> Option<&LevelState> {
        self.game.snapshot.level.as_ref()
    }
    pub fn config(&self) -> &MatchConfig {
        &self.game.snapshot.config
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn queued_input_mask(&self, tick: u64) -> u8 {
        self.inputs
            .at(tick)
            .iter()
            .enumerate()
            .fold(0, |mask, (slot, input)| {
                mask | (u8::from(input.is_some()) << slot)
            })
    }

    pub fn frame(&self, tick: u64) -> Option<&AuthoritativeFrame> {
        if self.tick().saturating_sub(tick) >= HISTORY_TICKS as u64 {
            return None;
        }
        let first = self.history.front()?.tick;
        self.history.get(tick.checked_sub(first)?.try_into().ok()?)
    }

    pub fn frames_since(&self, tick: u64) -> impl Iterator<Item = &AuthoritativeFrame> {
        after(&self.history, tick)
    }

    pub fn schedule(&mut self, tick: u64, command: Command) -> Result<()> {
        ensure!(
            tick > self.tick() && tick - self.tick() <= MAX_INPUT_LEAD,
            "command outside scheduling window"
        );
        let mut schedule = self.commands.clone();
        if let Command::Leave(id) = &command {
            for (_, commands) in schedule.range_mut(tick..) {
                commands
                    .retain(|cmd| !matches!(cmd, Command::BonusKey { source, .. } if source == id));
            }
        }
        let batch = schedule.entry(tick).or_default();
        let departing = if let Command::Leave(id) = &command {
            Some(*id)
        } else {
            None
        };
        batch.push(command);
        Command::validate_batch(batch, self.config().capacity)?;
        let mut phase = self.phase();
        let mut roster = self.roster().to_vec();
        for commands in schedule.values() {
            for command in commands {
                command.apply(&mut phase, &mut roster)?;
            }
        }
        if let Some(id) = departing {
            self.inputs.remove_player_from(id, tick);
        }
        self.commands = schedule;
        Ok(())
    }

    pub fn submit(&mut self, input: InputFrame) -> Result<bool> {
        if input.tick <= self.tick() || self.phase() == Phase::Ended {
            return Ok(false);
        }
        let mut present = self.roster().iter().any(|entry| entry.id == input.player);
        for (_, commands) in self.commands.range(..=input.tick) {
            for command in commands {
                match command {
                    Command::Join(entry) if entry.id == input.player => present = true,
                    Command::Leave(id) if *id == input.player => present = false,
                    _ => {}
                }
            }
        }
        ensure!(present, "input for inactive player");
        self.inputs
            .submit(self.tick(), self.config().capacity, input)
    }

    fn inputs_for_tick(&self, tick: u64) -> InputSlots {
        let mut inputs = self.inputs.at(tick);
        if !self.config().networked || self.phase() != Phase::Playing || self.countdown().is_some()
        {
            return inputs;
        }
        let Some(previous) = self.history.back() else {
            return inputs;
        };
        let through = tick.saturating_add(crate::transport::INPUT_BACKUP_TICKS);
        for last in &previous.inputs {
            let slot = last.player as usize;
            if inputs[slot].is_some() || last.inputs == FrameInputs::default() {
                continue;
            }
            let Some(actor) = self.simulation().player(last.player) else {
                continue;
            };
            if (!actor.is_alive && actor.respawn_ms.is_none())
                || actor.previous_input != last.inputs
            {
                continue;
            }
            let Some((resume, next)) = self
                .inputs
                .0
                .range(tick..=through)
                .find_map(|(&at, slots)| slots[slot].map(|buttons| (at, buttons)))
            else {
                continue;
            };
            let interrupted = self.commands.range(tick..=resume).any(|(_, commands)| {
                commands.iter().any(|command| match command {
                    Command::Leave(id) => *id == last.player,
                    Command::Join(seat) => seat.id == last.player,
                    Command::BonusKey { .. } => false,
                    Command::Start | Command::Pause(_) | Command::PauseSlots(_) | Command::End => {
                        true
                    }
                })
            });
            if !interrupted {
                inputs[slot] = Some(last.inputs.held_with(next));
            }
        }
        inputs
    }

    pub fn advance(&mut self) -> Result<AuthoritativeFrame> {
        let tick = self.tick().checked_add(1).context("match tick overflow")?;
        let commands = self.commands.get(&tick).cloned().unwrap_or_default();
        let inputs = self.inputs_for_tick(tick);
        let before = self.snapshot();
        let frame = match self.game.advance(commands, inputs) {
            Ok(frame) => frame,
            Err(error) => {
                self.game = Timeline::restore(before)?;
                return Err(error);
            }
        };
        self.commands.remove(&tick);
        self.inputs.0.remove(&tick);
        remember(&mut self.history, frame.clone());
        Ok(frame)
    }
}

pub struct PredictedScores {
    tick: u64,
    pub elapsed_ms: u32,
    pub values: [Option<i32>; MAX_PLAYERS as usize],
}

struct PredictedTick {
    hash: Option<StateHash>,
    inputs: InputSlots,
    teleport_mask: u8,
}

impl PredictedTick {
    fn matches(&self, frame: &AuthoritativeFrame) -> bool {
        if let Some(hash) = self.hash {
            return hash == frame.hash;
        }
        frame.commands.is_empty()
            && frame
                .inputs
                .iter()
                .all(|input| self.inputs[input.player as usize] == Some(input.inputs))
    }
}

pub struct Predictor {
    confirmed: Timeline,
    prediction: Option<Timeline>,
    checkpoints: BTreeMap<u64, PredictedTick>,
    predicted_scores: VecDeque<PredictedScores>,
    inputs: Inputs,
    buffered: BTreeMap<u64, AuthoritativeFrame>,
    history: VecDeque<AuthoritativeFrame>,
    local_player: Option<u8>,
    rollbacks: u64,
}

impl Predictor {
    pub fn new(snapshot: Snapshot) -> Result<Self> {
        let (confirmed, history) = Timeline::with_history(snapshot)?;
        Ok(Self {
            confirmed,
            prediction: None,
            checkpoints: BTreeMap::new(),
            predicted_scores: VecDeque::new(),
            inputs: Inputs::default(),
            buffered: BTreeMap::new(),
            history,
            local_player: None,
            rollbacks: 0,
        })
    }

    fn live(&self) -> &Snapshot {
        &self.prediction.as_ref().unwrap_or(&self.confirmed).snapshot
    }

    pub fn tick(&self) -> u64 {
        self.live().tick
    }
    pub fn hash(&self) -> StateHash {
        self.live().hash
    }
    pub fn phase(&self) -> Phase {
        self.live().phase
    }
    pub fn pause_mask(&self) -> u8 {
        self.live().pause_mask()
    }
    pub fn countdown(&self) -> Option<u8> {
        self.live().countdown()
    }
    pub fn config(&self) -> &MatchConfig {
        &self.live().config
    }
    pub fn snapshot(&self) -> Snapshot {
        self.live().clone()
    }
    pub fn simulation(&self) -> &EngineSimulation {
        &self.live().simulation
    }
    pub fn world(&self) -> &WorldState {
        &self.simulation().state
    }
    pub fn roster(&self) -> &[RosterEntry] {
        &self.live().roster
    }
    pub fn level(&self) -> Option<&LevelState> {
        self.live().level.as_ref()
    }
    pub fn local_player(&self) -> Option<u8> {
        self.local_player
    }
    pub fn confirmed_tick(&self) -> u64 {
        self.confirmed.snapshot.tick
    }
    pub fn confirmed_hash(&self) -> StateHash {
        self.confirmed.snapshot.hash
    }
    pub fn confirmed_snapshot(&self) -> &Snapshot {
        &self.confirmed.snapshot
    }
    pub fn predicted_scores(&self) -> impl Iterator<Item = &PredictedScores> {
        self.predicted_scores.iter()
    }
    pub fn predicted_teleport_mask(&self) -> u8 {
        self.checkpoints
            .values()
            .fold(0, |mask, tick| mask | tick.teleport_mask)
    }
    pub fn rollbacks(&self) -> u64 {
        self.rollbacks
    }

    pub fn next_input_tick(&self) -> u64 {
        self.inputs
            .0
            .keys()
            .next_back()
            .copied()
            .unwrap_or_default()
            .max(self.tick())
            .saturating_add(1)
            .max(
                self.confirmed_tick()
                    .saturating_add(u64::from(self.config().input_delay)),
            )
    }

    pub fn set_local_player(&mut self, id: u8) -> Result<()> {
        ensure!(
            self.roster().iter().any(|entry| entry.id == id),
            "player not on roster"
        );
        self.local_player = Some(id);
        Ok(())
    }

    pub fn confirmed_frames_since(&self, tick: u64) -> impl Iterator<Item = &AuthoritativeFrame> {
        after(&self.history, tick)
    }

    pub fn predict(&mut self, input: InputFrame) -> Result<()> {
        if self.confirmed.snapshot.phase == Phase::Ended {
            return Ok(());
        }
        ensure!(
            self.roster().iter().any(|entry| entry.id == input.player),
            "input for inactive player"
        );
        let tick = input.tick;
        let player = input.player as usize;
        let controls = input.inputs;
        if self
            .inputs
            .submit(self.confirmed_tick(), self.config().capacity, input)?
            && tick <= self.tick()
            && self
                .checkpoints
                .get(&tick)
                .is_none_or(|step| step.inputs[player] != Some(controls))
        {
            self.rewind(self.tick())?;
        }
        Ok(())
    }

    pub fn advance(&mut self) -> Result<()> {
        self.advance_one(true)
    }

    fn advance_one(&mut self, visible: bool) -> Result<()> {
        if self.tick() - self.confirmed_tick() >= MAX_PREDICTION || self.phase() == Phase::Ended {
            return Ok(());
        }
        if self.prediction.is_none() {
            self.prediction = Some(Timeline::restore(self.confirmed.snapshot.clone())?);
        }
        let tick = self.tick().checked_add(1).context("match tick overflow")?;
        let mut inputs = self.inputs.at(tick);
        for player in &self.world().players {
            if let Some(slot) = inputs.get_mut(player.id as usize) {
                slot.get_or_insert(player.previous_input);
            }
        }
        let prediction = self.prediction.as_mut().context("missing prediction")?;
        let step = prediction.simulate(&[], &inputs).and_then(|()| {
            if visible
                || prediction.snapshot.phase != Phase::Playing
                || prediction.snapshot.countdown_ticks != 0
            {
                prediction.snapshot.hash = prediction.snapshot.state_hash()?;
                Ok(Some(prediction.snapshot.hash))
            } else {
                Ok(None)
            }
        });
        match step {
            Ok(hash) => {
                let sim = &prediction.snapshot.simulation;
                let teleport_mask = sim
                    .state
                    .teleports
                    .iter()
                    .filter(|portal| portal.player_id < MAX_PLAYERS)
                    .fold(0, |mask, portal| mask | (1 << portal.player_id));
                self.checkpoints.insert(
                    tick,
                    PredictedTick {
                        hash,
                        inputs,
                        teleport_mask,
                    },
                );
                if sim
                    .state
                    .events
                    .iter()
                    .any(|e| matches!(e, crate::GameEvent::Death { .. }))
                {
                    let mut values = [None; MAX_PLAYERS as usize];
                    for player in &sim.state.players {
                        if let Some(value) = values.get_mut(player.id as usize) {
                            *value = Some(player.score);
                        }
                    }
                    self.predicted_scores.push_back(PredictedScores {
                        tick,
                        elapsed_ms: sim.elapsed_ms() as u32,
                        values,
                    });
                }
                Ok(())
            }
            Err(error) => {
                self.prediction = None;
                self.checkpoints.clear();
                self.predicted_scores.clear();
                Err(error)
            }
        }
    }

    pub fn advance_target(&self, input_tick: u64) -> u64 {
        let lead = self
            .confirmed_tick()
            .saturating_add(MAX_PREDICTION - PREDICTION_HEADROOM);
        input_tick
            .min(lead.max(self.tick().saturating_add(1)))
            .min(self.confirmed_tick().saturating_add(MAX_PREDICTION))
    }

    pub fn advance_to(&mut self, input_tick: u64) -> Result<()> {
        self.advance_until(self.advance_target(input_tick), false)
    }

    fn advance_until(&mut self, target: u64, rewinding: bool) -> Result<()> {
        let target = target.min(self.confirmed_tick().saturating_add(MAX_PREDICTION));
        while self.tick() < target && self.phase() != Phase::Ended {
            self.advance_one(!rewinding || self.tick() + 1 == target)?;
        }
        Ok(())
    }

    fn reset_prediction(&mut self) {
        self.checkpoints.clear();
        self.predicted_scores.clear();
        if let Some(prediction) = self.prediction.as_mut() {
            let confirmed = &self.confirmed.snapshot;
            match (&prediction.snapshot.level, &confirmed.level) {
                (Some(previous), Some(current)) if previous.source == current.source => {
                    prediction.snapshot.clone_from(confirmed);
                }
                _ => self.prediction = None,
            }
        }
    }

    fn rewind(&mut self, target: u64) -> Result<()> {
        self.reset_prediction();
        self.rollbacks += 1;
        self.advance_until(target, true)
    }

    pub fn receive(&mut self, frame: AuthoritativeFrame) -> Result<()> {
        self.receive_with(frame, |_, _| {})
    }

    pub fn receive_with(
        &mut self,
        frame: AuthoritativeFrame,
        on_confirmed: impl FnMut(&Snapshot, &AuthoritativeFrame),
    ) -> Result<()> {
        self.receive_batch_with([frame], on_confirmed)
    }

    pub fn receive_batch_with(
        &mut self,
        frames: impl IntoIterator<Item = AuthoritativeFrame>,
        mut on_confirmed: impl FnMut(&Snapshot, &AuthoritativeFrame),
    ) -> Result<()> {
        self.confirm_frames(
            self.tick(),
            false,
            &mut frames.into_iter(),
            &mut on_confirmed,
        )
    }

    fn next_confirmation(
        &mut self,
        frames: &mut dyn Iterator<Item = AuthoritativeFrame>,
    ) -> Result<Option<AuthoritativeFrame>> {
        let through = self.confirmed_tick();
        let ended = self.confirmed.snapshot.phase == Phase::Ended;
        if !ended && !self.buffered.is_empty() {
            if let Some(frame) = through
                .checked_add(1)
                .and_then(|t| self.buffered.remove(&t))
            {
                return Ok(Some(frame));
            }
        }
        for frame in frames {
            frame.validate(self.config().capacity)?;
            if frame.tick <= through {
                if let Some(previous) = self.history.iter().rev().find(|f| f.tick == frame.tick) {
                    ensure!(*previous == frame, "conflicting confirmed frame");
                }
                continue;
            }
            if ended {
                continue;
            }
            let ahead = frame.tick - through;
            if ahead == 1 {
                return Ok(Some(frame));
            }
            ensure!(
                ahead <= HISTORY_TICKS as u64,
                "frame beyond history, snapshot required"
            );
            if let Some(previous) = self.buffered.get(&frame.tick) {
                ensure!(*previous == frame, "conflicting pending frame");
            } else {
                self.buffered.insert(frame.tick, frame);
            }
        }
        Ok(None)
    }

    fn release_player(&mut self, id: u8) {
        if self.local_player == Some(id) {
            self.local_player = None;
        }
        self.inputs.remove_player_from(id, self.confirmed_tick());
    }

    fn confirm_frames(
        &mut self,
        target: u64,
        mut diverged: bool,
        frames: &mut dyn Iterator<Item = AuthoritativeFrame>,
        on_confirmed: &mut dyn FnMut(&Snapshot, &AuthoritativeFrame),
    ) -> Result<()> {
        let result = loop {
            let frame = match self.next_confirmation(frames) {
                Ok(Some(frame)) => frame,
                Ok(None) => break Ok(()),
                Err(error) => break Err(error),
            };
            if let Err(error) = self.confirmed.apply(&frame) {
                diverged = true;
                break Err(error);
            }
            let tick = frame.tick;
            self.inputs.0.remove(&tick);
            if self
                .predicted_scores
                .front()
                .is_some_and(|sample| sample.tick == tick)
            {
                self.predicted_scores.pop_front();
            }
            diverged |= self
                .checkpoints
                .remove(&tick)
                .is_some_and(|step| !step.matches(&frame));
            for command in &frame.commands {
                if let Command::Leave(id) = command {
                    self.release_player(*id);
                    diverged |= tick < target;
                }
            }
            on_confirmed(&self.confirmed.snapshot, &frame);
            remember(&mut self.history, frame);
        };
        if self.confirmed.snapshot.phase == Phase::Ended {
            self.buffered.clear();
            self.inputs.0.clear();
            self.checkpoints.clear();
            self.predicted_scores.clear();
            self.prediction = None;
        } else if diverged {
            self.rewind(target)?;
        } else if self.confirmed_tick() > target {
            self.reset_prediction();
        }
        result
    }

    pub fn sync(&mut self, snapshot: Snapshot) -> Result<()> {
        self.replace_snapshot(snapshot).map(drop)
    }

    pub fn replace_snapshot(&mut self, snapshot: Snapshot) -> Result<Snapshot> {
        check_protocol(snapshot.config.protocol)?;
        check_simulation_id(&snapshot.config.simulation_id)?;
        ensure!(
            snapshot.config == *self.config(),
            "snapshot from different match"
        );
        ensure!(snapshot.tick >= self.confirmed_tick(), "stale snapshot");
        let tick = snapshot.tick;
        let target = self.tick();
        let (confirmed, history) = Timeline::with_history(snapshot)?;
        let through = self.confirmed_tick();
        let unchanged = tick == through && confirmed.snapshot.hash == self.confirmed_hash();
        let mut diverged = !unchanged
            && tick <= target
            && self
                .checkpoints
                .get(&tick)
                .is_none_or(|step| step.hash != Some(confirmed.snapshot.hash));
        if unchanged {
            if history.len() > self.history.len() {
                self.history = history;
            }
        } else {
            let overlaps = history.iter().find(|frame| frame.tick == through);
            if history
                .front()
                .is_some_and(|frame| Some(frame.tick) == through.checked_add(1))
                || overlaps.is_some_and(|frame| frame.hash == self.confirmed_hash())
            {
                for frame in history.into_iter().filter(|frame| frame.tick > through) {
                    remember(&mut self.history, frame);
                }
            } else {
                self.history = history;
            }
        }
        let previous = std::mem::replace(&mut self.confirmed, confirmed);
        self.buffered.retain(|&t, _| t > tick);
        self.inputs.0.retain(|&t, _| t > tick);
        self.checkpoints.retain(|&t, _| t > tick);
        self.predicted_scores.retain(|sample| sample.tick > tick);
        for owner in &previous.snapshot.roster {
            let rejoined = after(&self.history, through)
                .flat_map(|frame| &frame.commands)
                .any(|command| matches!(command, Command::Join(player) if player.id == owner.id));
            if rejoined || !self.confirmed.snapshot.roster.contains(owner) {
                self.release_player(owner.id);
                diverged |= tick < target;
            }
        }
        self.confirm_frames(target, diverged, &mut std::iter::empty(), &mut |_, _| {})?;
        Ok(previous.snapshot)
    }
}
