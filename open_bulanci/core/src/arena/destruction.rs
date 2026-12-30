mod debris;
mod impact;

pub(super) use impact::{blast, strike, MAX_PENETRATIONS};

pub use super::map::materials::Terrain;
pub use debris::{Debris, Fragment};

use super::{
    map::{Map, Material},
    Frame, Point,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Impact {
    pub pos: Point,
    pub normal: Point,
    pub material: Material,
    pub energy: u16,
    pub part: Option<u16>,
    pub broken: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct Damage {
    index: u16,
    amount: u16,
    broken: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    parts: Vec<Damage>,
}

impl State {
    fn locate(&self, index: usize) -> Result<usize, usize> {
        self.parts
            .binary_search_by_key(&index, |part| usize::from(part.index))
    }

    pub fn broken(&self, index: usize) -> bool {
        self.locate(index).is_ok_and(|at| self.parts[at].broken)
    }

    pub fn damage(&self, index: usize) -> u16 {
        self.locate(index).map_or(0, |at| self.parts[at].amount)
    }

    pub fn remaining(&self, map: &Map, index: usize) -> u16 {
        map.parts[index]
            .hit_points(map)
            .saturating_sub(self.damage(index))
    }

    pub fn visible(&self, mut retain: impl FnMut(usize) -> bool) -> Self {
        Self {
            parts: self
                .parts
                .iter()
                .copied()
                .filter(|p| retain(usize::from(p.index)))
                .collect(),
        }
    }

    pub fn fractures(&self) -> Self {
        Self {
            parts: self
                .parts
                .iter()
                .copied()
                .filter(|part| part.broken)
                .collect(),
        }
    }

    pub fn valid(&self, map: &Map) -> bool {
        self.parts.windows(2).all(|w| w[0].index < w[1].index)
            && self.parts.iter().all(|d| {
                map.parts.get(usize::from(d.index)).is_some_and(|p| {
                    let hp = p.hit_points(map);
                    d.amount != 0 && d.amount <= hp && d.broken == (d.amount == hp)
                })
            })
    }

    fn harm(&mut self, map: &Map, index: u16, energy: u16) -> bool {
        if energy == 0 {
            return false;
        }
        let i = usize::from(index);
        let at = self.locate(i).unwrap_or_else(|at| {
            self.parts.insert(
                at,
                Damage {
                    index,
                    amount: 0,
                    broken: false,
                },
            );
            at
        });
        let part = &mut self.parts[at];
        if part.broken {
            return false;
        }
        let hp = map.parts[i].hit_points(map);
        part.amount = part.amount.saturating_add(energy).min(hp);
        part.broken = part.amount == hp;
        part.broken
    }
}

impl Frame {
    pub fn terrain(&self) -> Terrain<'_> {
        Terrain::new(self.map(), &self.destruction)
    }
}

pub fn step(frame: &mut Frame) {
    if frame.tick == 0 {
        return;
    }
    let map = frame.map();
    for actor in &frame.players {
        if actor.dash_until <= frame.tick || !actor.alive() {
            continue;
        }
        let eye = super::combat::aim_at(actor);
        for id in map.parts_near(eye) {
            let part = &map.parts[usize::from(id)];
            if frame.destruction.broken(id.into()) {
                continue;
            }
            let pos = part.closest(eye);
            let dir = pos - eye;
            let reach = super::combat::RADIUS + 1;
            if dir.x.abs().max(dir.y.abs()) > reach || dir.z.abs() >= super::combat::HEIGHT / 2 {
                continue;
            }
            let energy = super::MAX_HEALTH as u16 / 4;
            if part.hit_points(map) > energy {
                continue;
            }
            let broken = frame.destruction.harm(map, id, energy);
            let normal = Point::new(-dir.x.signum(), -dir.y.signum(), -dir.z.signum());
            frame.events.push(super::Event::Impact(Impact {
                pos,
                normal,
                material: part.material,
                energy,
                part: Some(id),
                broken,
            }));
        }
    }
}
