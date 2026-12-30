use crate::{MapObstacle, Position};
use serde::{Deserialize, Serialize};

pub const LEFT: u8 = 0;
pub const RIGHT: u8 = 1;
pub const UP: u8 = 2;
pub const DOWN: u8 = 3;
pub const NO_OWNER: u8 = 255;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[repr(u8)]
pub enum Weapon {
    #[default]
    Pistol,
    Shotgun,
    Mine,
    Detonator,
    MachineGun,
    RocketLauncher,
}

impl Weapon {
    pub const ALL: [Self; 6] = [
        Self::Pistol,
        Self::Shotgun,
        Self::Mine,
        Self::Detonator,
        Self::MachineGun,
        Self::RocketLauncher,
    ];
    pub const MAX_AMMO: [u8; 6] = [5, 4, 4, 1, 4, 2];
    pub fn capacity(self) -> u8 {
        Self::MAX_AMMO[self as usize]
    }
    pub fn duration_ms(self) -> u64 {
        [210, 781, 355, 355, 639, 355][self as usize]
    }

    pub fn frame_ms(self) -> u64 {
        if self == Self::Pistol {
            42
        } else {
            71
        }
    }

    pub fn last_frame(self) -> u8 {
        (self.duration_ms() / self.frame_ms() - 1) as u8
    }
    pub fn track(self, facing: u8) -> u32 {
        0x1010d + self as u32 * 4 + ((facing as u32 + 1) & 3)
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum ShotKind {
    #[default]
    Bullet,
    Buckshot,
    Rocket,
    Burst,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShotSprite {
    pub resource: u32,
    pub width: i32,
    pub height: i32,
}

impl ShotSprite {
    pub(super) fn valid(self) -> bool {
        (1..=65536).contains(&self.width) && (1..=65536).contains(&self.height)
    }
}

impl ShotKind {
    pub fn track(self, facing: u8) -> u32 {
        [0x1006d, 0x10017, 0x10031, 0x1004f][self as usize] + ((facing as u32 + 1) & 3)
    }

    pub fn dimensions(self, facing: u8) -> (i32, i32) {
        let (w, h) = [(9, 5), (9, 6), (24, 9), (9, 4)][self as usize];
        if facing < UP {
            (w, h)
        } else {
            (h, w)
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BonusKind {
    Invisibility,
    Invulnerability,
    UnlimitedAmmo,
    Time,
}

impl BonusKind {
    pub const TIMED: [Self; 3] = [
        Self::Invisibility,
        Self::Invulnerability,
        Self::UnlimitedAmmo,
    ];
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RoundMode {
    ScoreLimit,
    TimeLimit,
    DeathLimit,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum WeaponMode {
    BasicWeapons,
    AllWeapons,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct RoundRules {
    pub mode: RoundMode,
    pub limit: u32,
    pub weapon_mode: WeaponMode,
    pub training: bool,
}

impl Default for RoundRules {
    fn default() -> Self {
        Self {
            mode: RoundMode::TimeLimit,
            limit: 180,
            weapon_mode: WeaponMode::AllWeapons,
            training: false,
        }
    }
}

impl RoundRules {
    pub fn training() -> Self {
        Self {
            limit: 150,
            training: true,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct RoundState {
    pub rules: RoundRules,
    pub cursor_track: u8,
    pub remaining_seconds: u32,
    pub paused: bool,
    pub paused_slots: u8,
    pub finished: bool,
    pub winner: Option<u8>,
    pub elimination_order: Vec<u8>,
    pub next_bonus_ms: u64,
    pub bonus_last_y: [i32; 4],
    pub bonus_frames: [u8; 4],
    pub next_pickup_ms: u64,
    pub next_vampire_ms: u64,
}

pub fn rank_scores<T>(
    rows: &mut [T],
    score: impl Fn(&T) -> i32,
    mut swapped: impl FnMut(usize, usize),
) {
    for last in (1..rows.len()).rev() {
        let lowest = (0..=last).min_by_key(|&i| score(&rows[i])).unwrap();
        rows.swap(lowest, last);
        swapped(lowest, last);
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Pickup {
    pub slot: u8,
    pub weapon: Weapon,
    pub depth_order: i64,
    pub pos: Position,
    pub spawned_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bonus {
    pub kind: BonusKind,
    pub depth_order: i64,
    pub pos: Position,
    pub spawned_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Mine {
    pub owner_id: u8,
    pub pos: Position,
    pub depth_order: i64,
    pub armed: bool,
    pub placed_ms: u64,
    pub frame: u8,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Explosion {
    pub owner_id: u8,
    pub depth_order: i64,
    pub pos: Position,
    pub track: u32,
    pub frame: u8,
    pub started_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Teleport {
    pub player_id: u8,
    pub depth_order: i64,
    pub source: Position,
    pub destination: Position,
    pub frame: u8,
    pub started_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Death {
    pub player_id: u8,
    pub depth_order: i64,
    pub color: u8,
    pub pos: Position,
    pub track: u32,
    pub frame: u8,
    pub started_ms: u64,
    pub duration_ms: u64,
    pub collision: Option<MapObstacle>,
    pub collision_end_frame: u8,
}

pub mod layer {
    pub const BACKGROUND: u8 = 0;
    pub const BY_DEPTH: u8 = 1;
    pub const FOREGROUND: u8 = 2;
}

pub type SceneOrder = (u8, i32, i64);

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScriptObstacle {
    pub id: u32,
    pub slot: u8,
    pub bounds: MapObstacle,
    pub fire_through: bool,
    pub order: SceneOrder,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct BotState {
    pub aim_zones: [u8; 4],
    pub active_zone: Option<u8>,
    pub target_dir: Option<u8>,
    pub fire_ms: Option<u64>,
    pub movement_interval_ms: u64,
    pub wander_ms: u64,
    pub aim_ms: u64,
    pub teleport_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum GameEvent {
    Fired {
        player: u8,
        weapon: Weapon,
    },
    Empty {
        player: u8,
    },
    Reloaded {
        player: u8,
    },
    WeaponChanged {
        player: u8,
        weapon: Weapon,
    },
    Pickup {
        player: u8,
        weapon: Weapon,
    },
    Bonus {
        player: u8,
        kind: BonusKind,
    },
    Explosion {
        pos: Position,
    },
    Teleport {
        player: u8,
    },
    Hit {
        victim: u8,
        attacker: u8,
        flags: u8,
    },
    HitSuccess {
        attacker: u8,
        victim: u8,
    },
    Death {
        victim: u8,
        attacker: u8,
        flags: u8,
        weapon: Option<Weapon>,
    },
    Respawn {
        player: u8,
    },
    RoundComplete {
        winner: Option<u8>,
    },
    WeaponMarker {
        player: u8,
        weapon: Weapon,
        marker: u8,
    },
    BonusEnded {
        player: u8,
        kind: BonusKind,
    },
    Countdown {
        seconds: u32,
    },
    BonusPickup {
        player: u8,
        kind: BonusKind,
    },
}
