use super::{
    combat::{HEIGHT, RADIUS, SUBPIXEL},
    destruction::Terrain,
    map::Material,
    Actor, Point, HZ,
};
use serde::{Deserialize, Serialize};

const MIN_SPEED: i32 = 9 * SUBPIXEL / 4;
const LANDING_SPEED: i32 = 3 * SUBPIXEL;
const RUN_SPEED: i32 = 220 * SUBPIXEL / HZ as i32;
const RUN_INTERVAL: u32 = HZ * 3 / 10;
const WALK_INTERVAL: u32 = HZ * 4 / 10;
const FIRST_CONTACT: i32 = RADIUS * SUBPIXEL;
const STRIDE: i32 = 4 * RUN_INTERVAL as i32 * SUBPIXEL;
pub const RANGE: i32 = 10 * HEIGHT;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Surface {
    Stone,
    Wood,
    Metal,
    Fabric,
    Soil,
}

impl From<Material> for Surface {
    fn from(material: Material) -> Self {
        match material {
            Material::Brick | Material::Tile | Material::Stone => Self::Stone,
            Material::Timber => Self::Wood,
            Material::Glass | Material::Steel => Self::Metal,
            Material::Canvas | Material::Carpet => Self::Fabric,
            Material::Grass | Material::Sand => Self::Soil,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Step {
    pub surface: Surface,
    pub right: bool,
    pub light: bool,
}

impl Step {
    pub fn origin(actor: &Actor) -> Point {
        actor.pos + Point::new(0, 0, HEIGHT / 8)
    }

    pub fn range(self) -> i32 {
        if self.light {
            RANGE * 3 / 4
        } else {
            RANGE
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Stride {
    next: u32,
    remaining: i32,
    right: bool,
    spawned: u32,
}

impl Default for Stride {
    fn default() -> Self {
        Self {
            next: 0,
            remaining: FIRST_CONTACT,
            right: false,
            spawned: 0,
        }
    }
}

impl Stride {
    pub fn advance(
        &mut self,
        map: Terrain<'_>,
        tick: u32,
        start: Point,
        fraction: Point,
        vertical_speed: i32,
        actor: &Actor,
    ) -> Option<Step> {
        if self.spawned != actor.spawned {
            *self = Self {
                spawned: actor.spawned,
                ..Self::default()
            };
        }
        let travel = actor.pos - start;
        if vertical_speed <= -LANDING_SPEED && actor.velocity.z == 0 {
            self.remaining = STRIDE;
            self.next = tick + RUN_INTERVAL;
            self.right = !self.right;
            return Some(Step {
                surface: map.ground_material(actor.pos)?.into(),
                right: self.right,
                light: false,
            });
        }
        let remainder = actor.remainder - fraction;
        let speed2 = i64::from(actor.velocity.x).pow(2) + i64::from(actor.velocity.y).pow(2);
        if tick < actor.dash_until
            || speed2 < i64::from(MIN_SPEED).pow(2)
            || (travel.x == 0 && travel.y == 0)
            || actor.velocity.z != 0
        {
            self.remaining = FIRST_CONTACT;
            return None;
        }
        let Some(material) = map.ground_material(actor.pos) else {
            self.remaining = FIRST_CONTACT;
            return None;
        };
        let dx = i64::from(travel.x * SUBPIXEL + remainder.x);
        let dy = i64::from(travel.y * SUBPIXEL + remainder.y);
        self.remaining -= (dx * dx + dy * dy).isqrt() as i32;
        if self.remaining > 0 || tick < self.next {
            return None;
        }
        let light = speed2 < i64::from(RUN_SPEED).pow(2);
        self.next = tick + if light { WALK_INTERVAL } else { RUN_INTERVAL };
        self.remaining = (self.remaining + STRIDE).max(FIRST_CONTACT);
        self.right = !self.right;
        Some(Step {
            surface: material.into(),
            right: self.right,
            light,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{
        combat::{dash_ticks, Combat},
        Command, Event, Frame, Phase, Weapon,
    };

    fn runner(pos: Point, weapon: Weapon) -> Frame {
        let mut actor = Actor {
            connected: true,
            ..Actor::default()
        };
        actor.spawn(pos, 0);
        actor.weapon = weapon;
        Frame {
            players: vec![actor],
            phase: Phase::Live,
            ..Frame::default()
        }
    }

    fn move_for(
        combat: &mut Combat,
        frame: &mut Frame,
        command: Command,
        ticks: u32,
    ) -> Vec<(u32, Step)> {
        let mut heard = Vec::new();
        for _ in 0..ticks {
            frame.tick += 1;
            frame.events.clear();
            combat.step(frame, &[command]);
            for event in &frame.events {
                if let Event::Step { player: 0, step } = *event {
                    heard.push((frame.tick, step));
                }
            }
        }
        heard
    }

    #[test]
    fn distance_drives_alternating_contacts_at_both_speeds() {
        let lane = Point::new(80, 260, 0);
        for (weapon, interval) in [
            (Weapon::Pistol, RUN_INTERVAL),
            (Weapon::Sniper, WALK_INTERVAL),
        ] {
            let mut frame = runner(lane, weapon);
            let mut combat = Combat::default();
            let command = Command {
                my: 1,
                ..Command::default()
            };
            let heard = move_for(&mut combat, &mut frame, command, HZ);
            assert!(heard.len() >= 3, "{heard:?}");
            for adjacent in heard.windows(2) {
                let [(t0, a), (t1, b)] = adjacent else {
                    unreachable!()
                };
                assert_eq!(t1 - t0, interval);
                assert_ne!(a.right, b.right);
                assert_eq!(a.light, weapon == Weapon::Sniper);
                assert_eq!(a.surface, Surface::from(frame.map().ground));
            }
            let previous = frame.tick;
            frame.players[0].spawn(lane, previous);
            frame.players[0].weapon = weapon;
            let resumed = move_for(&mut combat, &mut frame, command, HZ / 4);
            assert_eq!(resumed, vec![(heard[0].0 + previous, heard[0].1)]);
        }
    }

    #[test]
    fn stationary_blocked_airborne_and_dashing_feet_make_no_contacts() {
        let start = Point::new(80, 260, 0);
        let mut frame = runner(start, Weapon::Pistol);
        let mut combat = Combat::default();
        assert!(move_for(&mut combat, &mut frame, Command::default(), HZ).is_empty());
        let run = Command {
            mx: 1,
            ..Command::default()
        };
        let dash = Command { dash: true, ..run };
        assert!(move_for(&mut combat, &mut frame, dash, dash_ticks()).is_empty());
        assert_ne!(frame.players[0].pos, start);
        frame.players[0].spawn(Point::new(192 - RADIUS, 260, 0), frame.tick);
        assert!(move_for(&mut combat, &mut frame, run, HZ).is_empty());
        assert_eq!(frame.players[0].pos.x, 192 - RADIUS);
        frame.players[0].spawn(start + Point::new(0, 0, 512), frame.tick);
        assert!(move_for(&mut combat, &mut frame, run, HZ / 3).is_empty());
        assert!(frame.players[0].pos.z > 0);
    }

    #[test]
    fn diagonal_walk_cannot_create_a_loud_stride() {
        let start = Point::new(80, 260, 0);
        let mut frame = runner(start, Weapon::Pistol);
        let mut combat = Combat::default();
        let walk = Command {
            mx: 1,
            my: 1,
            walk: true,
            ..Default::default()
        };
        assert!(move_for(&mut combat, &mut frame, walk, HZ).is_empty());
        let end = frame.players[0].pos;
        assert!(end.x > start.x && end.y > start.y);
    }

    #[test]
    fn the_same_point_under_and_on_a_bridge_uses_different_surfaces() {
        let floor = Point::new(1024, 768, 0);
        let bridge = Point::new(1024, 768, 96);
        let mut surfaces = Vec::new();
        for start in [floor, bridge] {
            let mut frame = runner(start, Weapon::Pistol);
            let material = frame.map().ground_material(start).unwrap();
            let command = Command {
                mx: 1,
                ..Default::default()
            };
            let heard = move_for(&mut Combat::default(), &mut frame, command, 8);
            assert_eq!(heard.len(), 1);
            assert_eq!(heard[0].1.surface, Surface::from(material));
            surfaces.push(heard[0].1.surface);
        }
        assert_ne!(surfaces[0], surfaces[1]);
    }
}
