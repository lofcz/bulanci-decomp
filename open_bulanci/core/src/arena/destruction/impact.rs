use super::{record_impact, Impact, Map, Material, State, Terrain};
use crate::arena::{
    content::tuning,
    map::{materials::Surface, Solid},
    Frame, Point, Weapon,
};

pub(in crate::arena) const MAX_PENETRATIONS: usize = 4;
const MAX_THICKNESS: i32 = 96;
const BLAST_POWER: i32 = 24;

fn power(weapon: Weapon) -> i32 {
    tuning().penetration(weapon)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShotTrace {
    pub energy: u16,
    pub remaining: u16,
    pub impacts: Vec<TraceImpact>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceImpact {
    pub entry: Point,
    pub exit: Option<Point>,
    pub material: Material,
    pub part: Option<u16>,
    pub solid: Option<u16>,
    pub energy: u16,
    pub remaining: u16,
    pub broken: bool,
}

pub fn ballistic(weapon: Weapon) -> bool {
    tuning().bullet_damage(weapon).is_some()
}

struct Crossing {
    impact: Option<Impact>,
    solid: Option<Solid>,
    through: Option<(Point, u16)>,
}

pub fn preview_shot(map: &Map, mut from: Point, to: Point, weapon: Weapon) -> Option<ShotTrace> {
    let energy = tuning().bullet_damage(weapon)?;
    if !map.contains_point(from) || !map.contains_point(to) {
        return None;
    }
    let mut trace = ShotTrace {
        energy,
        remaining: energy,
        impacts: Vec::new(),
    };
    let mut state = State::default();
    for layer in 0..=MAX_PENETRATIONS {
        if from == to {
            break;
        }
        let terrain = Terrain::new(map, &state);
        let Some(crossing) = crossing(terrain, from, to, weapon, trace.remaining, false) else {
            break;
        };
        let hit = crossing.impact?;
        let solid = crossing
            .solid
            .filter(|_| hit.part.is_none())
            .and_then(|wall| map.solids.iter().position(|&s| s == wall))
            .map(|i| i as u16);
        let broken = hit
            .part
            .is_some_and(|id| state.harm_at(map, id, hit.energy, 0).is_some());
        let through = crossing.through.filter(|(exit, _)| {
            layer < MAX_PENETRATIONS && exit.distance_squared(from) <= to.distance_squared(from)
        });
        trace.remaining = through.map_or(0, |(_, energy)| energy);
        trace.impacts.push(TraceImpact {
            entry: hit.pos,
            exit: through.map(|(pos, _)| pos),
            material: hit.material,
            part: hit.part,
            solid,
            energy: hit.energy,
            remaining: trace.remaining,
            broken,
        });
        let Some((exit, _)) = through else {
            break;
        };
        from = exit;
    }
    Some(trace)
}

impl Surface {
    fn residual(&self, energy: u16, power: i32, thickness2: i64) -> Option<u16> {
        let reach = (power * i32::from(self.penetration) / 100).min(MAX_THICKNESS);
        if reach <= 0 || thickness2 > i64::from(reach).pow(2) {
            return None;
        }
        let resistance = i64::from(self.penetration);
        let resistance_loss = (3600 / i64::from(power) + thickness2 * 100 / 24) / resistance;
        let absorption = i64::from(energy) * i64::from(self.absorption) / 200;
        let remaining = i64::from(energy) - (resistance_loss + absorption).max(1);
        (remaining > 0).then_some(remaining as u16)
    }
}

fn probe(from: Point, to: Point) -> Point {
    let dir = to - from;
    let stride = dir.x.abs().max(dir.y.abs()).max(dir.z.abs()).max(1);
    let steps = 1 + MAX_THICKNESS / stride;
    to + Point::new(dir.x * steps, dir.y * steps, dir.z * steps)
}

pub(in crate::arena) fn strike(
    frame: &mut Frame,
    from: Point,
    to: Point,
    weapon: Weapon,
    energy: u16,
    continuing: bool,
) -> Option<(Point, u16)> {
    let step = crossing(frame.terrain(), from, to, weapon, energy, continuing)?;
    if let Some(hit) = step.impact {
        record_impact(frame, hit);
    }
    let (exit, remaining) = step.through?;
    let within_step = exit.distance_squared(from) < to.distance_squared(from);
    Some((if within_step { exit } else { to }, remaining))
}

fn crossing(
    terrain: Terrain<'_>,
    from: Point,
    to: Point,
    weapon: Weapon,
    energy: u16,
    continuing: bool,
) -> Option<Crossing> {
    let contact = terrain.contact(from, to)?;
    let material = contact.solid.map_or(terrain.ground, |wall| wall.material);
    let pos = contact.hit.pos;
    let shielded = contact.part.is_some_and(|id| !terrain.damageable(id));
    if continuing
        && !shielded
        && contact.solid.is_some_and(|s| {
            from.x > s.min.x
                && from.x < s.max.x
                && from.y > s.min.y
                && from.y < s.max.y
                && from.z > s.min.z
                && from.z < s.top(from.x, from.y)
        })
    {
        return Some(Crossing {
            impact: None,
            solid: contact.solid,
            through: Some((contact.exit(from, to).unwrap_or(to), energy)),
        });
    }
    let impact = Impact {
        pos,
        normal: contact.hit.normal,
        material,
        energy,
        part: contact.part,
        broken: false,
    };
    let through = contact
        .exit(from, probe(from, to))
        .filter(|&exit| !shielded && exit != from)
        .and_then(|exit| {
            terrain
                .surface(material)
                .residual(energy, power(weapon), pos.distance_squared(exit))
                .map(|remaining| (exit, remaining))
        });
    Some(Crossing {
        impact: Some(impact),
        solid: contact.solid,
        through,
    })
}

impl Terrain<'_> {
    pub(in crate::arena) fn transmission(
        &self,
        mut from: Point,
        to: Point,
        receiving: Option<u16>,
    ) -> u16 {
        let mut energy = 100;
        for _ in 0..=MAX_PENETRATIONS {
            let Some(contact) = self.contact(from, to) else {
                return energy;
            };
            if contact.part.is_some_and(|id| !self.damageable(id)) {
                return 0;
            }
            if receiving.is_some() && contact.part == receiving {
                return energy;
            }
            let (Some(solid), Some(exit)) = (contact.solid, contact.exit(from, to)) else {
                return 0;
            };
            if exit == from {
                return 0;
            }
            let surface = self.surface(solid.material);
            let thickness2 = contact.hit.pos.distance_squared(exit);
            let Some(remaining) = surface.residual(energy, BLAST_POWER, thickness2) else {
                return 0;
            };
            let carried =
                u32::from(remaining) * u32::from(100u16.saturating_sub(surface.absorption)) / 100;
            energy = carried as u16;
            if energy == 0 {
                return 0;
            }
            from = exit;
        }
        0
    }
}

pub(in crate::arena) fn blast(frame: &mut Frame, origin: Point, radius: i32, peak: i64) {
    let terrain = frame.terrain();
    let radius2 = i64::from(radius).pow(2);
    let mut hits = Vec::new();
    for id in terrain.parts_within(origin, radius) {
        let index = usize::from(id);
        if frame.destruction.broken(index) {
            continue;
        }
        let part = &terrain.parts[index];
        let pos = part.closest(origin);
        let distance2 = pos.distance_squared(origin);
        if distance2 >= radius2 {
            continue;
        }
        let transmission = i64::from(terrain.transmission(origin, pos, Some(id)));
        let energy = peak * (radius2 - distance2) * transmission / (radius2 * 100);
        if energy <= 0 {
            continue;
        }
        let offset = origin - pos;
        let normal = Point::new(offset.x.signum(), offset.y.signum(), offset.z.signum());
        hits.push(Impact {
            pos,
            normal,
            material: part.material,
            energy: energy as u16,
            part: Some(id),
            broken: false,
        });
    }
    for hit in hits {
        record_impact(frame, hit);
    }
}
