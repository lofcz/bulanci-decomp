use super::State;
use crate::arena::{destruction, Point, HZ};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cues {
    pub bank: u32,
    pub hit: Option<u16>,
    pub broken: Option<u16>,
    pub shot: Option<u16>,
    pub centered: bool,
    pub markers: Vec<[u16; 2]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Animation {
    pub texture: String,
    pub anchor: Point,
    pub scale: u16,
    pub width: u16,
    pub height: u16,
    pub frames: Vec<Cel>,
    #[serde(default)]
    pub pauses_ms: Vec<u32>,
    #[serde(default)]
    pub variants: Vec<u16>,
    #[serde(default)]
    pub cues: Option<Cues>,
    #[serde(default)]
    pub part: Option<u16>,
    #[serde(default)]
    pub trigger: Option<[u16; 2]>,
    #[serde(default)]
    pub on_break: bool,
    #[serde(default)]
    pub hold_last: bool,
    #[serde(default)]
    pub stages: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reaction {
    pub part: u16,
    pub trigger: Option<[u16; 2]>,
    pub start: u32,
    #[serde(default)]
    pub detached: Option<u32>,
}

fn unsupported(map: &super::Map, damage: &destruction::State, part: u16) -> bool {
    let supports = map.parts[usize::from(part)].supports();
    !supports.is_empty() && supports.iter().all(|&id| damage.broken(usize::from(id)))
}

pub fn on_break(frame: &mut super::Frame, part: u16) {
    let map = frame.level();
    frame
        .interactions
        .react(&map, &frame.destruction, part, frame.tick);
}

impl State {
    pub fn preview_collapses(&mut self, map: &super::Map, damage: &destruction::State) {
        for clip in &map.interactions.animations {
            if let Some(part) = clip.part.filter(|_| clip.on_break) {
                if damage.broken(usize::from(part)) && unsupported(map, damage, part) {
                    self.react(map, damage, part, 0);
                }
            }
        }
    }

    fn react(&mut self, map: &super::Map, damage: &destruction::State, part: u16, tick: u32) {
        let Some(body) = map.parts.get(usize::from(part)) else {
            return;
        };
        for &load in body.loads() {
            if unsupported(map, damage, load) {
                if let Some(record) = self.reactions.iter_mut().find(|r| r.part == load) {
                    record.detached.get_or_insert(tick);
                }
            }
        }
        for animation in &map.interactions.animations {
            if !animation.on_break || animation.part != Some(part) {
                continue;
            }
            if let Some([id, lane]) = animation.trigger {
                if !self.watches.iter().any(|w| w.index == id && w.lane == lane) {
                    continue;
                }
            }
            let records = &mut self.reactions;
            if let Err(at) = records.binary_search_by_key(&part, |r| r.part) {
                records.insert(
                    at,
                    Reaction {
                        part,
                        trigger: animation.trigger,
                        start: tick,
                        detached: unsupported(map, damage, part).then_some(tick),
                    },
                );
            }
            return;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cel {
    pub end_ms: u32,
    pub left: u16,
    pub top: u16,
    pub offset: Point,
}

impl Animation {
    pub const MAX_VARIANTS: usize = 16;

    pub fn duration(&self) -> u32 {
        self.frames.last().map_or(0, |f| f.end_ms)
    }

    fn cycle(&self, elapsed: u64, seed: u64) -> Option<u64> {
        let duration = u64::from(self.duration());
        if self.pauses_ms.is_empty() {
            let local = elapsed.checked_rem(duration)?;
            if self.variants.is_empty() || elapsed < duration {
                return Some(local);
            }
            return self.variant(local, seed.wrapping_add(elapsed / duration));
        }
        let count = self.pauses_ms.len() as u64;
        let span = duration * count + self.pauses_ms.iter().map(|&n| u64::from(n)).sum::<u64>();
        let mut local = elapsed.checked_rem(span)?;
        let first = seed.wrapping_add(elapsed / span) % count;
        let (before, after) = self.pauses_ms.split_at(first as usize);
        for &pause in after.iter().chain(before) {
            local = local.checked_sub(u64::from(pause))?;
            if local < duration {
                return Some(local);
            }
            local -= duration;
        }
        None
    }

    fn variant(&self, mut local: u64, mut seed: u64) -> Option<u64> {
        let count = self.variants.len();
        let mut order = std::array::from_fn::<_, { Self::MAX_VARIANTS }, _>(|i| i);
        let order = order.get_mut(..count)?;
        seed ^= u64::from(self.duration()) << 32;
        for i in (1..count).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            order.swap(i, (seed >> 32) as usize % (i + 1));
        }
        let start = |i| {
            let first = *self.variants.get(i)?;
            Some(if first == 0 {
                0
            } else {
                self.frames.get(usize::from(first) - 1)?.end_ms
            })
        };
        for &i in order.iter() {
            let first = start(i)?;
            let end = if i + 1 == count {
                self.duration()
            } else {
                start(i + 1)?
            };
            let span = u64::from(end.checked_sub(first)?);
            if local < span {
                return Some(u64::from(first) + local);
            }
            local -= span;
        }
        None
    }

    pub fn sample(
        &self,
        tick: u32,
        seed: u64,
        state: &State,
        damage: &destruction::State,
    ) -> Option<&Cel> {
        let broken = self.part.is_some_and(|p| damage.broken(usize::from(p)));
        if !broken && !self.stages.is_empty() {
            let amount = damage.damage(usize::from(self.part?));
            let stage = self.stages.partition_point(|&s| s <= amount);
            return self.frames.get(stage.saturating_sub(1));
        }
        if self.on_break != broken {
            return None;
        }
        let start = if self.on_break {
            let id = self.part?;
            state
                .reactions
                .iter()
                .find(|r| r.part == id && r.trigger == self.trigger)?
                .start
        } else {
            match self.trigger {
                Some([index, lane]) => {
                    state
                        .watches
                        .iter()
                        .find(|w| w.index == index && w.lane == lane)?
                        .start
                }
                None => 0,
            }
        };
        let duration = u64::from(self.duration());
        let staged = self
            .stages
            .len()
            .checked_sub(1)
            .and_then(|i| self.frames.get(i));
        let elapsed = u64::from(tick.checked_sub(start)?) * 1000 / u64::from(HZ)
            + staged.map_or(0, |f| u64::from(f.end_ms));
        let local = if self.hold_last {
            elapsed.min(duration.saturating_sub(1))
        } else if self.trigger.is_some() || self.on_break {
            elapsed
        } else {
            self.cycle(elapsed, seed)?
        };
        self.frames.get(
            self.frames
                .partition_point(|f| u64::from(f.end_ms) <= local),
        )
    }

    pub fn placement(
        &self,
        map: &super::Map,
        tick: u32,
        seed: u64,
        state: &State,
        damage: &destruction::State,
    ) -> Option<(Point, &Cel)> {
        let cel = self.sample(tick, seed, state, damage)?;
        let mut anchor = self.anchor;
        if let Some(part) = self.part {
            let detached = state
                .reactions
                .iter()
                .find(|r| r.part == part)
                .and_then(|r| r.detached);
            if detached.is_some() || unsupported(map, damage, part) {
                if !self.on_break {
                    return None;
                }
                let terrain = destruction::Terrain::new(map, damage);
                let ground = terrain.floor(anchor);
                let drop = detached.map_or(anchor.z, |t| {
                    destruction::drop_distance(tick.saturating_sub(t))
                });
                anchor.z = (anchor.z - drop).max(ground);
            }
        }
        Some((anchor + cel.offset, cel))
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
                && (!self.hold_last || self.on_break)
                && (!self.on_break || self.part.is_some())
                && (self.pauses_ms.is_empty() || !self.on_break && self.trigger.is_none())
                && self.pauses_ms.len() <= 64
                && self.pauses_ms.iter().all(|&ms| ms <= 600_000),
            "invalid animation {}",
            self.texture
        );
        if !self.variants.is_empty() {
            ensure!(
                !self.on_break
                    && self.trigger.is_none()
                    && self.pauses_ms.is_empty()
                    && (2..=Self::MAX_VARIANTS).contains(&self.variants.len())
                    && self.variants[0] == 0
                    && self.variants.windows(2).all(|s| s[0] < s[1])
                    && self
                        .variants
                        .iter()
                        .all(|&i| usize::from(i) < self.frames.len()),
                "invalid animation variants {}",
                self.texture
            );
        }
        if let Some(cues) = &self.cues {
            ensure!(
                cues.bank != 0
                    && (cues.shot.is_none() || self.trigger.is_some())
                    && (cues.hit.is_none() && cues.broken.is_none() || self.part.is_some())
                    && cues.markers.len() <= 64
                    && cues
                        .markers
                        .iter()
                        .all(|&[index, _]| usize::from(index) < self.frames.len()),
                "invalid animation sounds {}",
                self.texture
            );
        }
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
        if !self.stages.is_empty() {
            ensure!(
                self.on_break
                    && self.trigger.is_none()
                    && self.stages[0] == 0
                    && self.stages.len() < self.frames.len()
                    && self.stages.windows(2).all(|s| s[0] < s[1])
                    && self.stages.last().is_some_and(|&s| self
                        .part
                        .is_some_and(|i| s < map.parts[usize::from(i)].hit_points(map))),
                "invalid damage track"
            );
        }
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
