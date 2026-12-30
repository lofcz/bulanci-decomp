use super::combat::{BULLET_LIFETIME, BULLET_SPEED, HEIGHT, RADIUS};
use super::map::Map;
use super::{Actor, Event, Frame, Point, Projectile, Weapon, HZ, MAX_PLAYERS};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};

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
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub shots: Vec<Delivery>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub due: u32,
    pub owner: u8,
    pub outlet: u16,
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
                !portal.exits.is_empty()
                    && portal.exits.len() <= self.portals.len()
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
                    && usize::from(pipe.outlet) < self.pipes.len(),
                "invalid pipe {i}"
            );
        }
        Ok(())
    }
}

pub fn teleport(frame: &Frame, actor: &mut Actor, start: Point) -> bool {
    let portals = &frame.map().interactions.portals;
    let Some(source) = portals
        .iter()
        .find(|p| inside(actor.pos, p.min, p.max) && !inside(start, p.min, p.max))
    else {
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
    let Some(pipe) = frame.map().interactions.pipes.iter().find(|p| {
        let delta = hit - from;
        inside(hit, p.min, p.max) && delta.x * p.facing.x + delta.y * p.facing.y < 0
    }) else {
        return false;
    };
    frame.interactions.shots.push(Delivery {
        due: frame.tick + pipe.delay,
        owner,
        outlet: pipe.outlet,
    });
    true
}

pub(super) fn tick(frame: &mut Frame) {
    if frame.interactions.shots.is_empty() {
        return;
    }
    let pipes = &frame.level().interactions.pipes;
    let mut slot = MAX_PLAYERS as u32 * 8;
    frame.interactions.shots.retain(|shot| {
        if shot.due > frame.tick || slot >= 1 << 10 {
            return true;
        }
        let Some(pipe) = pipes.get(usize::from(shot.outlet)) else {
            return false;
        };
        let Point { x, y, .. } = pipe.facing;
        let velocity = Point::new(x * BULLET_SPEED, y * BULLET_SPEED, 0);
        frame.ordnance.push(Projectile {
            id: (frame.tick << 10) | slot,
            owner: shot.owner,
            weapon: Weapon::Pistol,
            pos: pipe.exit,
            velocity,
            expires: frame.tick + BULLET_LIFETIME,
            ..Projectile::default()
        });
        frame.events.push(Event::Shot {
            player: shot.owner,
            weapon: Weapon::Pistol,
            from: pipe.exit,
            to: pipe.exit + pipe.facing,
        });
        slot += 1;
        false
    });
}
