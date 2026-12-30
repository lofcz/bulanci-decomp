use serde::{Deserialize, Serialize};

pub use engine::model::*;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Player {
    pub id: u8,
    pub name: String,
    pub pos: Position,
    pub velocity_x: i32,
    pub velocity_y: i32,
    pub facing_dir: u8,
    pub team: u8,
    pub color: u8,
    pub is_alive: bool,
    pub score: i32,
    pub kills: i32,
    pub kills_by_victim: [u32; 4],
    pub deaths: i32,
    pub hits_remaining: i32,
    pub max_hits: i32,
    pub speed_percent: i32,
    pub walking: bool,
    pub walk_frame: u8,
    pub walk_started_ms: u64,
    pub steps: u64,
    pub sway: i32,
    pub previous_input: FrameInputs,
    pub weapon: Weapon,
    pub weapon_frame: u8,
    pub firing_since_ms: Option<u64>,
    pub ammo: [u8; 6],
    pub reload_progress: u8,
    pub reload_started_ms: Option<u64>,
    pub holds_shotgun: bool,
    pub opacity: u8,
    pub invisible: bool,
    pub invulnerable: bool,
    pub unlimited_ammo: bool,
    pub bonus_until_ms: [u64; 3],
    pub respawn_ms: Option<u64>,
    pub fade_started_ms: Option<u64>,
    pub bot: BotState,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Bullet {
    pub id: u32,
    pub owner_id: u8,
    pub pos: Position,
    pub velocity_x: i32,
    pub velocity_y: i32,
    pub is_active: bool,
    pub facing_dir: u8,
    pub kind: ShotKind,
    pub pellet: u8,
    pub step: u32,
    pub next_step_ms: u64,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MapObstacle {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Timer {
    pub slot_id: i32,
    pub remaining_ticks: i32,
    pub flags: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct WorldState {
    pub tick: u64,
    pub level_id: u32,
    pub rng_state: u32,
    pub next_bullet_id: u32,
    pub players: Vec<Player>,
    pub bullets: Vec<Bullet>,
    pub obstacles: Vec<MapObstacle>,
    pub script_obstacles: Vec<ScriptObstacle>,
    pub timers: Vec<Timer>,
    pub game_started: bool,
    pub round: RoundState,
    pub pickups: Vec<Pickup>,
    pub bonuses: Vec<Bonus>,
    pub mines: Vec<Mine>,
    pub explosions: Vec<Explosion>,
    pub deaths: Vec<Death>,
    pub teleports: Vec<Teleport>,
    pub events: Vec<GameEvent>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct FrameInputs {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub shoot: bool,
    pub next_weapon: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClientMessage {
    Connect { name: String },
    Input { tick: u64, inputs: FrameInputs },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ServerMessage {
    Welcome { assigned_id: u8, initial_state: WorldState },
    StateUpdate { state: WorldState },
    PlayerJoined { id: u8, name: String },
    PlayerLeft { id: u8 },
}

pub mod clock;
pub mod scheduler;
pub mod engine;
pub mod luau_vm;
pub mod assets;
pub mod scene;
pub mod level;
pub mod gameplay;

pub use clock::EngineClock;
pub use scheduler::Scheduler;
