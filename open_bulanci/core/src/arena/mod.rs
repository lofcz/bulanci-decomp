use serde::{Deserialize, Serialize};
use std::ops::{Add, Sub};

pub mod bots;
pub mod combat;
pub mod content;
pub mod destruction;
mod game;
#[cfg(not(target_arch = "wasm32"))]
pub mod host;
pub mod interactions;
pub mod lan;
mod live;
pub use live::Match;
pub mod map;
pub mod net;
pub mod rules;
pub mod scenery;
pub mod steps;
pub mod tape;
pub mod wire;
pub use game::{map_id, Arena, Pilot, Settings, COMPETITIVE_SEATS, DEFAULT_PORT, MAX_LIMIT};
pub use rules::{Radio, VoteCommand};

pub fn wire_id() -> [u8; 32] {
    content::wire_id()
}

pub fn simulation_id() -> [u8; 32] {
    content::simulation_id()
}
pub const HZ: u32 = 60;
pub const MAX_PLAYERS: usize = 100;
pub const SOLO: u8 = u8::MAX;
pub const MAX_HEALTH: i16 = 100;
pub const NAME_LIMIT: usize = 24;

#[derive(Clone, Copy, Default, Hash, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mode {
    BattleRoyale,
    Competitive,
    Ctf,
    #[default]
    Tdm,
    Lives,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Phase {
    #[default]
    Warmup,
    Live,
    RoundOver,
    Finished,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum Weapon {
    #[default]
    Pistol,
    Shotgun,
    MachineGun,
    Rocket,
    Mine,
    Detonator,
    Sniper,
    Flash,
    Smoke,
    Explosive,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Command {
    pub mx: i8,
    pub my: i8,
    pub aim: Point,
    pub fire: bool,
    pub dash: bool,
    pub jump: bool,
    pub walk: bool,
    pub scoped: bool,
    pub interact: bool,
    pub drop_bomb: bool,
    pub weapon: Option<Weapon>,
    pub buy: Option<Weapon>,
    pub vote: VoteCommand,
    pub radio: Option<Radio>,
    pub radio_at: Option<Point>,
    pub rewind: u8,
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Actor {
    pub id: u8,
    pub name: String,
    pub team: u8,
    pub bot: bool,
    pub connected: bool,
    pub visible: bool,
    pub kicked: bool,
    pub hp: i16,
    pub cash: u16,
    pub kills: u16,
    pub assists: u16,
    pub deaths: u16,
    pub damage: u32,
    pub mvps: u16,
    pub round_mvp: bool,
    pub score: i32,
    pub lives: u16,
    pub respawn_at: u32,
    pub spawned: u32,
    pub pos: Point,
    pub aim: Point,
    pub weapon: Weapon,
    pub velocity: Point,
    pub remainder: Point,
    pub motion: combat::Motion,
    pub dash_until: u32,
    pub dash_ready: u32,
    pub fire_ready: u32,
    pub reload_ready: u32,
    pub flash_until: u32,
    pub ammo: [u8; 10],
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Projectile {
    pub id: u32,
    pub penetration: u8,
    pub owner: u8,
    pub weapon: Weapon,
    pub pos: Point,
    pub velocity: Point,
    pub remainder: Point,
    pub expires: u32,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Smoke {
    pub pos: Point,
    pub expires: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Event {
    Impact(destruction::Impact),
    Kill {
        killer: u8,
        victim: u8,
        weapon: Weapon,
    },
    Shot {
        player: u8,
        weapon: Weapon,
        from: Point,
        to: Point,
    },
    Blast {
        pos: Point,
        weapon: Weapon,
    },
    Dash {
        player: u8,
    },
    Light {
        index: u8,
    },
    Hit {
        player: u8,
        victim: u8,
        damage: u8,
    },
    Objective(rules::ObjectiveEvent),
    Step {
        player: u8,
        step: steps::Step,
    },
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Frame {
    #[serde(skip)]
    pub playtest: Option<content::Playtest>,
    pub tick: u32,
    pub bot_skill: u16,
    pub seed: u64,
    pub mode: Mode,
    pub economy: bool,
    pub map: u8,
    pub phase: Phase,
    pub phase_end: u32,
    pub round: u16,
    pub scores: [u16; 2],
    pub limit: u16,
    pub players: Vec<Actor>,
    pub ordnance: Vec<Projectile>,
    pub smokes: Vec<Smoke>,
    pub broken_lights: u64,
    pub destruction: destruction::State,
    #[serde(default)]
    pub interactions: interactions::State,
    pub events: Vec<Event>,
    pub objectives: rules::Objectives,
}

impl Command {
    pub fn valid(self) -> bool {
        let edge = i32::from(i16::MAX);
        let valid_point = |p: Point| {
            [p.x, p.y, p.z]
                .into_iter()
                .all(|n| (-edge..=edge).contains(&n))
        };
        (-1..=1).contains(&self.mx)
            && (-1..=1).contains(&self.my)
            && valid_point(self.aim)
            && self
                .radio_at
                .is_none_or(|p| self.radio.is_some() && valid_point(p))
            && self.rewind <= combat::MAX_REWIND
            && self.vote.valid()
    }
}

impl Point {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub fn distance_squared(self, other: Self) -> i64 {
        let dx = i64::from(self.x) - i64::from(other.x);
        let dy = i64::from(self.y) - i64::from(other.y);
        let dz = i64::from(self.z) - i64::from(other.z);
        dx * dx + dy * dy + dz * dz
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl Actor {
    pub fn alive(&self) -> bool {
        self.connected && self.hp > 0
    }

    pub fn allied(&self, other: &Self) -> bool {
        self.id == other.id || (self.team != SOLO && self.team == other.team)
    }

    pub fn spawn(&mut self, pos: Point, tick: u32) {
        self.hp = MAX_HEALTH;
        self.pos = pos;
        self.aim = pos + Point::new(if self.team == 1 { -128 } else { 128 }, 0, 16);
        self.velocity = Point::default();
        self.motion = combat::Motion::default();
        self.remainder = Point::default();
        self.weapon = Weapon::Pistol;
        self.ammo = combat::SPAWN_AMMO;
        self.dash_until = 0;
        self.dash_ready = 0;
        self.fire_ready = 0;
        self.flash_until = 0;
        self.reload_ready = 0;
        self.respawn_at = 0;
        self.visible = true;
        self.spawned = tick;
    }
}

impl Frame {
    pub fn working_map(&self) -> Option<&std::sync::Arc<map::Map>> {
        self.playtest
            .as_ref()
            .map(|test| &test.0)
            .filter(|map| map.id == self.map)
    }

    pub fn level(&self) -> std::sync::Arc<map::Map> {
        self.working_map()
            .unwrap_or_else(|| content::map(self.map))
            .clone()
    }

    pub fn map(&self) -> &map::Map {
        self.working_map()
            .map_or_else(|| map::Map::get(self.map), |m| m.as_ref())
    }

    pub fn player(&self, id: u8) -> Option<&Actor> {
        self.players
            .get(usize::from(id))
            .filter(|player| player.id == id)
    }
}

impl Mode {
    pub const ALL: [Self; 5] = [
        Self::Tdm,
        Self::Ctf,
        Self::Competitive,
        Self::Lives,
        Self::BattleRoyale,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::BattleRoyale => "Battle Royale",
            Self::Competitive => "Competitive 5v5",
            Self::Ctf => "Capture the Flag",
            Self::Tdm => "Team Deathmatch",
            Self::Lives => "Lives",
        }
    }

    pub const fn team_play(self) -> bool {
        matches!(self, Self::Tdm | Self::Ctf | Self::Competitive)
    }

    pub const fn seats(self) -> u8 {
        match self {
            Self::BattleRoyale => MAX_PLAYERS as u8,
            Self::Competitive => 10,
            Self::Lives => 8,
            Self::Ctf | Self::Tdm => 12,
        }
    }

    pub const fn default_map(self) -> u8 {
        match self {
            Self::BattleRoyale => 1,
            Self::Tdm | Self::Lives => 2,
            Self::Ctf | Self::Competitive => 0,
        }
    }
}

impl Weapon {
    pub const ALL: [Self; 10] = [
        Self::Pistol,
        Self::Shotgun,
        Self::MachineGun,
        Self::Rocket,
        Self::Mine,
        Self::Detonator,
        Self::Sniper,
        Self::Flash,
        Self::Smoke,
        Self::Explosive,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Pistol => "Pistol",
            Self::Shotgun => "Shotgun",
            Self::MachineGun => "Machine gun",
            Self::Rocket => "Rocket",
            Self::Mine => "Mine",
            Self::Detonator => "Detonator",
            Self::Sniper => "Sniper rifle",
            Self::Flash => "Flashbang",
            Self::Smoke => "Smoke",
            Self::Explosive => "HE grenade",
        }
    }
}
