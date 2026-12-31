use super::{inside, launch, Frame, Map, Point, Weapon, HZ, MAX_PLAYERS};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

const WORLD: u8 = MAX_PLAYERS as u8;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sentry {
    pub body: u16,
    #[serde(default)]
    pub shield: Option<u16>,
    pub weapon: Weapon,
    pub interval: u32,
    pub windup: u32,
    pub duration: u32,
    #[serde(default)]
    pub exposure: Option<[u32; 2]>,
    #[serde(default)]
    pub retreat_if_empty: bool,
    #[serde(default)]
    pub exclusions: Vec<Exclusion>,
    #[serde(default)]
    pub crossfire_lockout: bool,
    pub lanes: Vec<Lane>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exclusion {
    pub min: Point,
    pub max: Point,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lane {
    pub min: Point,
    pub max: Point,
    pub muzzle: Point,
    pub facing: Point,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watch {
    pub index: u16,
    pub lane: u16,
    pub start: u32,
}

impl Watch {
    pub fn warning<'a>(
        &self,
        map: &'a Map,
        damage: &crate::arena::destruction::State,
    ) -> Option<(&'a Lane, std::ops::Range<u32>)> {
        let sentry = map.interactions.sentries.get(usize::from(self.index))?;
        if !sentry.enabled(damage) {
            return None;
        }
        let lane = sentry.lanes.get(usize::from(self.lane))?;
        let fire = self.start.saturating_add(sentry.windup);
        let lock = self
            .start
            .saturating_add(sentry.windup.saturating_sub(HZ / 5));
        Some((lane, lock..fire))
    }
}

impl Sentry {
    pub const MAX_EXCLUSIONS: usize = 16;

    pub(in crate::arena) fn covers(&self, frame: &Frame, pos: Point) -> bool {
        self.enabled(&frame.destruction) && self.lanes.iter().any(|lane| lane.sees(frame, pos))
    }

    pub(super) fn validate(&self, map: &Map) -> Result<()> {
        ensure!(
            usize::from(self.body) < map.parts.len()
                && self
                    .shield
                    .is_none_or(|s| s != self.body && usize::from(s) < map.parts.len())
                && (1..=16).contains(&self.lanes.len())
                && self.windup > 0
                && self.windup < self.duration
                && self.duration <= self.interval
                && self.interval <= HZ * 60
                && self.exposure.is_none_or(|[start, end]| start <= self.windup
                    && self.windup < end
                    && end <= self.duration)
                && (self.shield.is_none() || self.exposure.is_some())
                && (!self.retreat_if_empty || self.exposure.is_some())
                && matches!(self.weapon, Weapon::Pistol | Weapon::Shotgun),
            "invalid sentry settings"
        );
        let corner = Point::new(map.width, map.height, 4096);
        ensure!(
            self.exclusions.len() <= Self::MAX_EXCLUSIONS
                && self.exclusions.iter().all(|zone| {
                    inside(zone.min, Point::default(), zone.max)
                        && inside(zone.max, zone.min, corner)
                }),
            "invalid sentry exclusion"
        );
        for lane in &self.lanes {
            let Point { x, y, z } = lane.facing;
            ensure!(
                inside(lane.min, Point::default(), lane.max)
                    && inside(lane.max, Point::default(), corner)
                    && inside(lane.muzzle, Point::default(), corner)
                    && matches!((x, y, z), (0, 1 | -1, 0) | (1 | -1, 0, 0)),
                "invalid sentry lane"
            );
        }
        Ok(())
    }

    fn enabled(&self, damage: &crate::arena::destruction::State) -> bool {
        !damage.broken(self.body.into()) && self.shield.is_none_or(|id| damage.broken(id.into()))
    }

    fn populated(&self, frame: &Frame, lane: &Lane) -> bool {
        frame
            .players
            .iter()
            .any(|actor| actor.alive() && lane.sees(frame, actor.pos))
    }

    fn held(&self, frame: &Frame) -> bool {
        let occupied = |min, max| {
            frame
                .players
                .iter()
                .any(|actor| actor.alive() && inside(actor.pos, min, max))
        };
        self.exclusions
            .iter()
            .any(|zone| occupied(zone.min, zone.max))
            || self.crossfire_lockout
                && self
                    .lanes
                    .iter()
                    .filter(|lane| occupied(lane.min, lane.max))
                    .nth(1)
                    .is_some()
    }
}

impl Lane {
    fn sees(&self, frame: &Frame, pos: Point) -> bool {
        inside(pos, self.min, self.max)
            && frame
                .terrain()
                .clear(self.muzzle, pos + Point::new(0, 0, super::HEIGHT / 2))
    }
}

pub fn can_damage(frame: &Frame, id: u16) -> bool {
    can_damage_at(frame.map(), &frame.interactions, id, frame.tick)
}

pub fn can_damage_at(map: &Map, state: &super::State, id: u16, tick: u32) -> bool {
    let Some((index, sentry)) = map
        .interactions
        .sentries
        .iter()
        .enumerate()
        .find(|(_, s)| s.body == id)
    else {
        return true;
    };
    sentry.exposure.is_none_or(|[start, end]| {
        state.watches.iter().any(|w| {
            usize::from(w.index) == index
                && tick
                    .checked_sub(w.start)
                    .is_some_and(|t| (start..end).contains(&t))
        })
    })
}

pub(super) fn tick(frame: &mut Frame, map: &Map, slot: &mut u32) {
    let sentries = &map.interactions.sentries;
    let now = frame.tick;
    let mut watches = std::mem::take(&mut frame.interactions.watches);
    watches.retain_mut(|watch| {
        let Some(sentry) = sentries.get(usize::from(watch.index)) else {
            return false;
        };
        let Some(lane) = sentry.lanes.get(usize::from(watch.lane)) else {
            return false;
        };
        let age = now.saturating_sub(watch.start);
        if !sentry.enabled(&frame.destruction) || age >= sentry.duration {
            return false;
        }
        if age == sentry.windup {
            if let Some([_, retract]) = sentry.exposure {
                if sentry.retreat_if_empty && !sentry.populated(frame, lane) {
                    watch.start = now.saturating_sub(retract);
                    return retract < sentry.duration;
                }
            }
            launch(frame, slot, WORLD, lane.muzzle, lane.facing, sentry.weapon);
        }
        true
    });
    for (i, sentry) in sentries.iter().enumerate() {
        if now == 0
            || !now.is_multiple_of(sentry.interval)
            || !sentry.enabled(&frame.destruction)
            || watches.iter().any(|w| usize::from(w.index) == i)
            || sentry.held(frame)
        {
            continue;
        }
        let offset =
            (frame.seed.wrapping_add(u64::from(now / sentry.interval))) % sentry.lanes.len() as u64;
        for j in 0..sentry.lanes.len() {
            let lane = (offset as usize + j) % sentry.lanes.len();
            if sentry.populated(frame, &sentry.lanes[lane]) {
                watches.push(Watch {
                    index: i as u16,
                    lane: lane as u16,
                    start: now,
                });
                break;
            }
        }
    }
    frame.interactions.watches = watches;
}
