use super::State;
use crate::arena::{destruction, Point, HZ};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Animation {
    pub texture: String,
    pub anchor: Point,
    pub scale: u16,
    pub width: u16,
    pub height: u16,
    pub frames: Vec<Cel>,
    #[serde(default)]
    pub delay_ms: u32,
    #[serde(default)]
    pub part: Option<u16>,
    #[serde(default)]
    pub trigger: Option<[u16; 2]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cel {
    pub end_ms: u32,
    pub left: u16,
    pub top: u16,
    pub offset: Point,
}

impl Animation {
    pub fn duration(&self) -> u32 {
        self.frames.last().map_or(0, |f| f.end_ms)
    }

    pub fn sample(&self, tick: u32, state: &State, damage: &destruction::State) -> Option<&Cel> {
        if self.part.is_some_and(|p| damage.broken(usize::from(p))) {
            return None;
        }
        let start = match self.trigger {
            Some([index, lane]) => {
                state
                    .watches
                    .iter()
                    .find(|w| w.index == index && w.lane == lane)?
                    .start
            }
            None => 0,
        };
        let duration = u64::from(self.duration());
        let elapsed = u64::from(tick.checked_sub(start)?) * 1000 / u64::from(HZ);
        let local = if self.trigger.is_some() {
            elapsed
        } else {
            let period = duration + u64::from(self.delay_ms);
            (elapsed.checked_rem(period)?).checked_sub(u64::from(self.delay_ms))?
        };
        self.frames.get(
            self.frames
                .partition_point(|f| u64::from(f.end_ms) <= local),
        )
    }

    pub(super) fn validate(&self, map: &super::Map, layout: &super::Layout) -> Result<()> {
        ensure!(
            self.texture.ends_with(".png")
                && !self
                    .texture
                    .split('/')
                    .any(|p| matches!(p, "" | "." | ".."))
                && (1..=16_384).contains(&self.scale)
                && (1..=4096).contains(&self.width)
                && (1..=4096).contains(&self.height)
                && (1..=4096).contains(&self.frames.len())
                && self.duration() <= 600_000
                && self.delay_ms <= 600_000,
            "invalid animation {}",
            self.texture
        );
        if let Some([index, lane]) = self.trigger {
            ensure!(
                layout
                    .sentries
                    .get(usize::from(index))
                    .is_some_and(|s| usize::from(lane) < s.lanes.len()),
                "invalid sentry animation"
            );
        }
        let world_pos = |p: Point| {
            [p.x, p.y, p.z]
                .into_iter()
                .all(|n| (-32768..=32768).contains(&n))
        };
        ensure!(
            world_pos(self.anchor) && self.part.is_none_or(|i| usize::from(i) < map.parts.len()),
            "invalid animation anchor"
        );
        let mut previous = 0;
        for frame in &self.frames {
            ensure!(
                frame.end_ms > previous
                    && world_pos(frame.offset)
                    && u32::from(frame.left) + u32::from(self.width) <= 4096
                    && u32::from(frame.top) + u32::from(self.height) <= 4096,
                "invalid animation keyframe"
            );
            previous = frame.end_ms;
        }
        Ok(())
    }
}
