use super::super::Point;
use super::Map;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

pub const WIDTH: u32 = 160;
pub const HEIGHT: u32 = 224;
pub const FOOT: u32 = 174;
pub const WALK: u32 = 8;
pub const BURST: u32 = 9;
pub const FALL: u32 = 31;
pub const STRIDE: u32 = WALK + BURST + FALL;
pub const COLUMNS: u32 = 16;
pub const SIZE: [u32; 2] = [COLUMNS * WIDTH, (4 * STRIDE).div_ceil(COLUMNS) * HEIGHT];

pub fn tile(direction: u8, frame: u32) -> [u32; 2] {
    let index = u32::from(direction) * STRIDE + frame;
    [index % COLUMNS * WIDTH, index / COLUMNS * HEIGHT]
}

pub(super) const MAX_COUNT: u8 = 4;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nest {
    pub texture: String,
    pub spawns: Vec<Point>,
    pub speed: u32,
    pub limit: u8,
}

impl Nest {
    pub(super) fn validate(&self, map: &Map) -> Result<()> {
        ensure!(
            (1..=MAX_COUNT).contains(&self.limit)
                && (usize::from(self.limit)..=128).contains(&self.spawns.len())
                && (1..=512).contains(&self.speed)
                && self.texture.ends_with(".png")
                && !self
                    .texture
                    .split('/')
                    .any(|p| matches!(p, "" | "." | "..")),
            "invalid vampire nest"
        );
        for (i, &p) in self.spawns.iter().enumerate() {
            ensure!(
                (0..map.width).contains(&p.x)
                    && (0..map.height).contains(&p.y)
                    && (0..=4096).contains(&p.z)
                    && !self.spawns[..i].contains(&p)
                    && map.fits(p)
                    && map.support(p) == p.z,
                "invalid vampire spawn {i}"
            );
        }
        Ok(())
    }
}
