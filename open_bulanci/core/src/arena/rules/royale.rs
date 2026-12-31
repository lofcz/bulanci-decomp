use super::super::{combat::spawn_ammo, MAX_HEALTH};
use super::*;

const STAGES: u8 = 6;
const RESTOCK: u32 = 45 * HZ;
const HEAL: i16 = 20;
const MAGAZINES: u8 = 3;
const SUPPLY_WEAPONS: [Weapon; 8] = [
    Weapon::Shotgun,
    Weapon::MachineGun,
    Weapon::Rocket,
    Weapon::Mine,
    Weapon::Sniper,
    Weapon::Flash,
    Weapon::Smoke,
    Weapon::Explosive,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zone {
    pub center: Point,
    pub radius: i32,
    pub next_center: Point,
    pub next_radius: i32,
    pub closes_at: u32,
    pub starts_at: u32,
    pub stage: u8,
    pub deadline: u32,
    origin: Point,
    start_radius: i32,
    opened_at: u32,
}

impl Zone {
    pub fn contains(&self, pos: Point) -> bool {
        distance(self.center, pos) <= i64::from(self.radius).pow(2)
    }

    fn plan(&mut self, seed: u64, map: &Map) {
        let span = self.deadline - self.opened_at;
        let begin = self.opened_at + span * u32::from(self.stage) / u32::from(STAGES);
        self.closes_at = self.opened_at + span * u32::from(self.stage + 1) / u32::from(STAGES);
        self.starts_at = begin + (self.closes_at - begin) / 2;
        self.origin = self.center;
        self.start_radius = self.radius;
        self.next_radius = if self.stage + 1 == STAGES {
            0
        } else {
            self.radius * 3 / 5
        };
        let margin = i64::from(self.radius - self.next_radius);
        let mut rng = Random(seed.wrapping_add(u64::from(self.stage)));
        let mut count = 0;
        self.next_center = self.center;
        for &pos in &map.drops {
            if distance(self.center, pos) <= margin * margin {
                count += 1;
                if rng.below(count) == 0 {
                    self.next_center = pos;
                }
            }
        }
    }

    fn interpolate(&mut self, tick: u32) {
        if tick <= self.starts_at || self.stage == STAGES {
            return;
        }
        let length = i64::from(self.closes_at - self.starts_at);
        let elapsed = i64::from(tick - self.starts_at).min(length);
        let blend = |a: i32, b: i32| a + ((i64::from(b - a) * elapsed) / length) as i32;
        self.center = Point::new(
            blend(self.origin.x, self.next_center.x),
            blend(self.origin.y, self.next_center.y),
            blend(self.origin.z, self.next_center.z),
        );
        self.radius = blend(self.start_radius, self.next_radius);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Supply {
    pub pos: Point,
    pub weapon: Weapon,
    pub ready_at: u32,
}

pub(super) fn prepare(frame: &mut Frame) {
    let map = &*frame.level();
    let mut rng = Random(frame.seed);
    let center = Point::new(map.width / 2, map.height / 2, 0);
    let radius = distance(center, Point::default()).isqrt() as i32 + 2;
    let mut zone = Zone {
        center,
        radius,
        opened_at: frame.tick,
        deadline: frame.tick + HZ * u32::from(frame.limit),
        ..Zone::default()
    };
    zone.plan(frame.seed, map);
    frame.objectives.zone = zone;
    let supplies = &mut frame.objectives.supplies;
    supplies.extend(map.loot.iter().map(|pos| Supply {
        pos: *pos,
        weapon: SUPPLY_WEAPONS[rng.below(SUPPLY_WEAPONS.len())],
        ready_at: frame.tick,
    }));
    supplies.sort_unstable_by_key(|s| (s.pos.x, s.pos.y, s.pos.z));
}

pub(super) fn equip(p: &mut Actor) {
    p.ammo = [0; Weapon::ALL.len()];
    p.ammo[Weapon::Pistol as usize] = spawn_ammo()[Weapon::Pistol as usize];
}

fn stock(player: &mut Actor, supply: &mut Supply, tick: u32) -> bool {
    let slot = supply.weapon as usize;
    let clip = spawn_ammo()[slot];
    let capacity = clip.saturating_mul(MAGAZINES);
    if player.ammo[slot] >= capacity && player.hp == MAX_HEALTH {
        return false;
    }
    player.ammo[slot] = player.ammo[slot].saturating_add(clip).min(capacity);
    if supply.weapon == Weapon::Mine {
        player.ammo[Weapon::Detonator as usize] = spawn_ammo()[Weapon::Detonator as usize];
    }
    if player.weapon == Weapon::Pistol {
        player.weapon = supply.weapon;
    }
    player.hp = (player.hp + HEAL).min(MAX_HEALTH);
    supply.ready_at = tick + RESTOCK;
    true
}

fn collect(frame: &mut Frame) {
    let map = &*frame.level();
    let supplies = &mut frame.objectives.supplies;
    for player in frame.players.iter_mut().filter(|p| p.alive()) {
        let start = supplies.partition_point(|s| s.pos.x < player.pos.x - TOUCH_RADIUS);
        for supply in &mut supplies[start..] {
            if supply.pos.x > player.pos.x + TOUCH_RADIUS {
                break;
            }
            if supply.ready_at <= frame.tick
                && near(map, player.pos, supply.pos, TOUCH_RADIUS)
                && stock(player, supply, frame.tick)
            {
                frame
                    .events
                    .push(Event::Objective(ObjectiveEvent::SupplyTaken {
                        player: player.id,
                        weapon: supply.weapon,
                    }));
            }
        }
    }
}

pub(super) fn tick(frame: &mut Frame) {
    let map = &*frame.level();
    let zone = &mut frame.objectives.zone;
    zone.interpolate(frame.tick);
    if zone.stage < STAGES && frame.tick >= zone.closes_at {
        zone.stage += 1;
        frame
            .events
            .push(Event::Objective(ObjectiveEvent::ZoneClosed {
                stage: zone.stage,
            }));
        if zone.stage < STAGES {
            zone.plan(frame.seed, map);
        }
    }
    if (frame.tick - zone.opened_at).is_multiple_of(HZ) {
        let damage = if zone.stage == STAGES {
            MAX_HEALTH
        } else {
            2 + i16::from(zone.stage) * 2
        };
        for player in frame.players.iter_mut().filter(|p| p.alive()) {
            if zone.stage < STAGES && zone.contains(player.pos) {
                continue;
            }
            player.hp = (player.hp - damage).max(0);
            if !player.alive() {
                frame.events.push(Event::Kill {
                    killer: SOLO,
                    victim: player.id,
                    weapon: Weapon::Pistol,
                });
            }
        }
    }
    collect(frame);
}
