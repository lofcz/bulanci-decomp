use crate::{layer, MapObstacle};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelDescriptor {
    pub key: u32,
    pub guid: String,
    pub version: i32,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LevelFrame {
    pub duration_ms: u32,
    pub markers: Vec<u16>,
    pub offset: (i32, i32),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LevelAsset {
    pub width: i32,
    pub height: i32,
    pub frames: Vec<LevelFrame>,
}

pub type LevelAssets = BTreeMap<u32, LevelAsset>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewKind {
    Image,
    Animation,
    Obstacle,
    Mine,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelView {
    pub id: u32,
    pub kind: ViewKind,
    pub slot: u8,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub depth_offset: i32,
    pub depth_order: i64,
    pub layer: u8,
    pub visible: bool,
    pub active: bool,
    pub inserted: bool,
    pub fire_through: bool,
    pub opacity: Option<u8>,
    pub mask: Option<u32>,
    pub resources: Vec<u32>,
    pub track: usize,
    pub frame: usize,
    pub playing: bool,
    pub collision: Option<MapObstacle>,
    pub(super) playback_flags: u8,
    pub(super) repeat: bool,
    pub(super) stop_frame: u32,
    pub(super) last_frame_ms: u64,
    pub(super) next_frame: usize,
}

impl LevelView {
    pub(super) const KEEP_FLAGS: i32 = -1;
    pub(super) const PLAY_ON_SHOW: u8 = 1;
    pub(super) const REPEAT: u8 = 2;

    pub(super) fn new(id: u32, kind: ViewKind, x: i32, y: i32) -> Self {
        Self {
            id,
            kind,
            slot: u8::MAX,
            x,
            y,
            width: 0,
            height: 0,
            depth_offset: 0,
            depth_order: 0,
            layer: layer::BACKGROUND,
            visible: true,
            active: kind == ViewKind::Obstacle,
            inserted: false,
            fire_through: false,
            opacity: None,
            mask: None,
            resources: Vec::new(),
            track: 0,
            frame: 0,
            playing: false,
            collision: None,
            playback_flags: 0,
            repeat: false,
            stop_frame: 0,
            last_frame_ms: 0,
            next_frame: 0,
        }
    }

    pub fn resource(&self) -> Option<u32> {
        self.resources.get(self.track).copied()
    }

    pub fn is_visible(&self) -> bool {
        self.inserted && self.visible
    }

    pub(super) fn notification_slot(&self, linked: bool) -> Option<u8> {
        (linked && self.inserted && self.slot != u8::MAX).then_some(self.slot)
    }

    pub(super) fn play_on_attach(&mut self, now_ms: u64) {
        if self.inserted && self.playback_flags & Self::PLAY_ON_SHOW != 0 {
            self.playing = true;
            self.repeat = self.playback_flags & Self::REPEAT != 0;
            self.last_frame_ms = now_ms;
        }
    }

    pub fn depth(&self) -> i32 {
        self.y
            .saturating_add(self.height)
            .saturating_add(self.depth_offset)
    }

    pub fn scene_order(&self) -> crate::SceneOrder {
        let depth = if self.layer == layer::BY_DEPTH {
            self.depth()
        } else {
            0
        };
        (self.layer, depth, self.depth_order)
    }

    pub fn world_collision(&self) -> Option<MapObstacle> {
        let local = self.collision.as_ref()?;
        (self.is_visible() && self.active).then(|| MapObstacle {
            x1: self.x.saturating_add(local.x1),
            y1: self.y.saturating_add(local.y1),
            x2: self.x.saturating_add(local.x2),
            y2: self.y.saturating_add(local.y2),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelZone {
    pub id: i32,
    pub bounds: MapObstacle,
    pub flags: u32,
    pub occupants: u32,
}

impl LevelZone {
    pub const SCRIPT: u32 = 1;
    pub const INCLUDE_INVISIBLE: u32 = 2;
    pub const CONTAIN: u32 = 4;
    pub const INCLUDE_BOTS: u32 = 8;

    pub(super) fn contains(&self, area: MapObstacle) -> bool {
        if self.flags & Self::CONTAIN != 0 {
            area.x1 >= area.x2 || area.y1 >= area.y2 || self.bounds.contains(area)
        } else {
            self.bounds.overlaps(area)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelTimer {
    pub last_fire_ms: i64,
    pub delay_ms: u32,
    pub flags: u32,
    pub suspend_depth: u32,
    pub data: i32,
}

impl LevelTimer {
    pub const SUSPENDED: u32 = 1;
    pub const TRACK_TIME: u32 = 2;
    pub const REPEAT: u32 = 4;

    pub fn suspended(&self) -> bool {
        self.suspend_depth > 0
    }

    pub fn next_fire_ms(&self) -> i64 {
        self.last_fire_ms.saturating_add(i64::from(self.delay_ms))
    }

    pub(super) fn new(now_ms: u64, delay_ms: u32, flags: u32) -> Self {
        Self {
            last_fire_ms: if flags & Self::TRACK_TIME != 0 {
                now_ms as i64
            } else {
                0
            },
            delay_ms,
            flags,
            suspend_depth: flags & Self::SUSPENDED,
            data: 0,
        }
    }

    pub(super) fn suspend(&mut self) {
        self.suspend_depth = self.suspend_depth.saturating_add(1);
        self.flags |= Self::SUSPENDED;
    }

    pub(super) fn resume(&mut self, now_ms: u64) {
        if self.suspended() {
            self.suspend_depth -= 1;
            if !self.suspended() {
                self.flags &= !Self::SUSPENDED;
                if self.flags & Self::TRACK_TIME != 0 {
                    self.last_fire_ms = now_ms as i64;
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LevelEffect {
    Sound {
        index: i32,
        slot: u8,
        #[serde(default)]
        bank: u32,
        #[serde(default)]
        source_x: Option<i32>,
    },
    Packet(Vec<u8>),
    Teleport {
        slot: u8,
        x: i32,
        y: i32,
        force: bool,
    },
    Shot {
        x: i32,
        y: i32,
        direction: u8,
        slot: u8,
        flags: u8,
        frames: Vec<u32>,
        #[serde(default)]
        source_x: Option<i32>,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LevelRole {
    #[default]
    Offline,
    Host,
    Client,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Stream {
    pub bytes: Vec<u8>,
    pub cursor: usize,
    pub growth: u32,
    pub capacity: u32,
    #[serde(default)]
    pub script_released: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlobalVarValue {
    Integer(i32),
    String(String),
}
