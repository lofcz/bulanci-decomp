use super::combat::{launch_velocity, BULLET_LIFETIME, HEIGHT, PELLETS, RADIUS};
use super::map::Map;
use super::{Actor, Event, Frame, Point, Projectile, Weapon, HZ, MAX_PLAYERS};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

mod animation;
pub mod cues;
pub(in crate::arena) mod mines;
pub mod opponents;
pub use opponents::Opponent;
pub mod patrol;
mod sentry;
pub mod vampire;
pub use animation::{on_break, Animation, Cel, Cues, Reaction};
pub use sentry::{can_damage, can_damage_at, Exclusion, Lane, Sentry, Watch};

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub portals: Vec<Portal>,
    pub pipes: Vec<Pipe>,
    pub pulses: Vec<Pulse>,
    pub currents: Vec<Current>,
    pub music: Option<u32>,
    pub animations: Vec<Animation>,
    pub sentries: Vec<Sentry>,
    pub vampires: Option<vampire::Nest>,
    pub mines: Vec<Point>,
    #[serde(default)]
    pub opponents: Vec<Opponent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pulse {
    pub light: u8,
    pub period: u32,
    pub phase: u32,
    pub minimum: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Current {
    pub path: Vec<Point>,
    pub radius: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Portal {
    pub min: Point,
    pub max: Point,
    pub landing: Point,
    pub exits: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pipe {
    pub min: Point,
    pub max: Point,
    pub exit: Point,
    pub facing: Point,
    pub outlet: u16,
    pub delay: u32,
    #[serde(default)]
    pub cues: Option<Cues>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub shots: Vec<Delivery>,
    pub watches: Vec<Watch>,
    pub reactions: Vec<Reaction>,
    pub patrols: Vec<patrol::Patrol>,
    #[serde(default)]
    pub(in crate::arena) minefield: Option<mines::Minefield>,
}

impl State {
    pub(super) fn valid(&self, map: &Map, roster: usize, tick: u32) -> bool {
        let layout = &map.interactions;
        if !patrol::valid(&self.patrols, map, tick)
            || self
                .minefield
                .as_ref()
                .is_some_and(|field| !field.valid(map, tick))
            || self.reactions.len() > layout.animations.len()
            || self.reactions.windows(2).any(|w| w[0].part >= w[1].part)
            || self.reactions.iter().any(|r| {
                r.start > tick
                    || r.detached.is_some_and(|t| {
                        t < r.start
                            || t > tick
                            || map
                                .parts
                                .get(usize::from(r.part))
                                .is_none_or(|p| p.supports().is_empty())
                    })
                    || !layout.animations.iter().any(|clip| {
                        clip.on_break && clip.part == Some(r.part) && clip.trigger == r.trigger
                    })
            })
        {
            return false;
        }
        if self.shots.iter().any(|shot| {
            usize::from(shot.inlet) >= layout.pipes.len()
                || (usize::from(shot.owner) >= roster && usize::from(shot.owner) != MAX_PLAYERS)
        }) {
            return false;
        }
        let mut active = 0u32;
        for watch in &self.watches {
            let Some(sentry) = layout.sentries.get(usize::from(watch.index)) else {
                return false;
            };
            let bit = 1u32 << watch.index;
            if active & bit != 0
                || watch.start > tick
                || usize::from(watch.lane) >= sentry.lanes.len()
            {
                return false;
            }
            active |= bit;
        }
        true
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub due: u32,
    pub owner: u8,
    pub inlet: u16,
}

fn inside(p: Point, low: Point, high: Point) -> bool {
    p.x >= low.x && p.x <= high.x && p.y >= low.y && p.y <= high.y && p.z >= low.z && p.z <= high.z
}

impl Layout {
    pub fn validate(&self, map: &Map) -> Result<()> {
        let bounds = |low: Point, high: Point| {
            inside(low, Point::default(), high)
                && inside(high, low, Point::new(map.width, map.height, 4096))
        };
        ensure!(
            self.portals.len() <= 128 && self.pipes.len() <= 128,
            "too many portal mouths"
        );
        ensure!(
            self.pulses.len() <= map.lights.len() && self.currents.len() <= 32,
            "too many animated effects"
        );
        ensure!(
            self.animations.len() <= 256 && self.sentries.len() <= 32,
            "too many interactive landmarks"
        );
        for animation in &self.animations {
            animation.validate(map, self)?;
        }
        for sentry in &self.sentries {
            sentry.validate(map)?;
        }
        ensure!(
            self.opponents.len() <= Opponent::LIMIT && self.opponents.iter().all(Opponent::valid),
            "invalid training opponents"
        );
        if let Some(nest) = &self.vampires {
            nest.validate(map)?;
        }
        for pulse in &self.pulses {
            ensure!(
                usize::from(pulse.light) < map.lights.len()
                    && (1..=HZ * 60).contains(&pulse.period)
                    && pulse.phase < pulse.period
                    && pulse.minimum <= 100,
                "invalid light pulse"
            );
        }
        for current in &self.currents {
            ensure!(
                (1..=1024).contains(&current.radius)
                    && (2..=128).contains(&current.path.len())
                    && current.path.iter().all(|&p| bounds(p, p))
                    && current.path.windows(2).all(|p| p[0] != p[1]),
                "invalid stream path"
            );
        }
        for (i, portal) in self.portals.iter().enumerate() {
            ensure!(
                bounds(portal.min, portal.max) && inside(portal.landing, portal.min, portal.max),
                "invalid portal bounds {i}"
            );
            ensure!(
                portal.exits.len() <= self.portals.len()
                    && portal
                        .exits
                        .iter()
                        .all(|&exit| usize::from(exit) < self.portals.len()
                            && usize::from(exit) != i),
                "invalid portal exit {i}"
            );
        }
        for (i, pipe) in self.pipes.iter().enumerate() {
            let Point { x, y, z } = pipe.facing;
            ensure!(
                bounds(pipe.min, pipe.max)
                    && bounds(pipe.exit, pipe.exit)
                    && matches!((x, y, z), (0, 1 | -1, 0) | (1 | -1, 0, 0))
                    && (1..=HZ * 10).contains(&pipe.delay)
                    && pipe
                        .cues
                        .as_ref()
                        .is_none_or(|c| c.bank != 0 && c.markers.is_empty() && c.broken.is_none())
                    && usize::from(pipe.outlet) < self.pipes.len(),
                "invalid pipe {i}"
            );
        }
        Ok(())
    }
}

pub fn teleport(frame: &Frame, actor: &mut Actor, start: Point) -> bool {
    let portals = &frame.map().interactions.portals;
    let Some(source) = portals.iter().find(|p| {
        !p.exits.is_empty() && inside(actor.pos, p.min, p.max) && !inside(start, p.min, p.max)
    }) else {
        return false;
    };
    let roll = frame.seed ^ (u64::from(frame.tick) << 8) ^ u64::from(actor.id);
    let offset = (roll.wrapping_mul(0x9e3779b97f4a7c15) >> 32) as usize % source.exits.len();
    for &exit in source.exits[offset..].iter().chain(&source.exits[..offset]) {
        let landing = portals[usize::from(exit)].landing;
        let occupied = frame.players.iter().any(|other| {
            other.alive()
                && other.id != actor.id
                && (other.pos.z - landing.z).abs() < HEIGHT
                && (other.pos.x - landing.x).abs() < RADIUS * 2
                && (other.pos.y - landing.y).abs() < RADIUS * 2
        });
        if occupied || !frame.terrain().fits(landing) {
            continue;
        }
        actor.pos = landing;
        actor.velocity = Point::default();
        actor.remainder = Point::default();
        actor.dash_until = 0;
        return true;
    }
    false
}

pub fn pipe(frame: &mut Frame, owner: u8, from: Point, hit: Point) -> bool {
    let Some((inlet, pipe)) = frame
        .map()
        .interactions
        .pipes
        .iter()
        .enumerate()
        .find(|(_, p)| {
            let delta = hit - from;
            inside(hit, p.min, p.max) && delta.x * p.facing.x + delta.y * p.facing.y < 0
        })
    else {
        return false;
    };
    frame.interactions.shots.push(Delivery {
        due: frame.tick + pipe.delay,
        owner,
        inlet: inlet as u16,
    });
    true
}

const PROJECTILE_SLOTS: u32 = 1 << 10;
const PLAYER_SLOTS: u32 = MAX_PLAYERS as u32 * 8;

pub fn exposed(frame: &Frame, from: Point, part: u16) -> bool {
    let Some(body) = frame.map().parts.get(usize::from(part)) else {
        return false;
    };
    can_damage(frame, part)
        && frame
            .terrain()
            .contact(from, body.center())
            .is_some_and(|hit| {
                hit.part == Some(part) && !super::combat::obscured(frame, from, hit.hit.pos)
            })
}

fn launch(
    frame: &mut Frame,
    slot: &mut u32,
    owner: u8,
    from: Point,
    facing: Point,
    weapon: Weapon,
) {
    let count = if weapon == Weapon::Shotgun {
        PELLETS
    } else {
        1
    };
    let aim = Point::new(facing.x * 1024, facing.y * 1024, 0);
    for pellet in 0..count {
        frame.ordnance.push(Projectile {
            id: (frame.tick << 10) | *slot,
            owner,
            weapon,
            pos: from,
            velocity: launch_velocity(weapon, Point::default(), aim, pellet),
            expires: frame.tick + BULLET_LIFETIME,
            ..Projectile::default()
        });
        *slot += 1;
    }
    frame.events.push(Event::Shot {
        player: owner,
        weapon,
        from,
        to: from + aim,
    });
}

pub(super) fn tick(frame: &mut Frame) {
    let layout = &frame.map().interactions;
    if frame.interactions.shots.is_empty()
        && layout.sentries.is_empty()
        && layout.vampires.is_none()
        && layout.opponents.is_empty()
    {
        return;
    }
    let map = frame.level();
    let mut slot = PLAYER_SLOTS;
    sentry::tick(frame, &map, &mut slot);
    if map.interactions.vampires.is_some() || !map.interactions.opponents.is_empty() {
        patrol::tick(frame, &map, &mut slot);
    }
    let mut shots = std::mem::take(&mut frame.interactions.shots);
    shots.retain(|shot| {
        if shot.due > frame.tick || slot >= PROJECTILE_SLOTS {
            return true;
        }
        let pipes = &map.interactions.pipes;
        let Some(pipe) = pipes
            .get(usize::from(shot.inlet))
            .and_then(|inlet| pipes.get(usize::from(inlet.outlet)))
        else {
            return false;
        };
        launch(
            frame,
            &mut slot,
            shot.owner,
            pipe.exit,
            pipe.facing,
            Weapon::Pistol,
        );
        false
    });
    frame.interactions.shots = shots;
}
