use super::Weapon;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opponent {
    pub color: Option<u8>,
    pub hits: u16,
    pub speed_percent: u16,
    pub weapon: Option<Weapon>,
}

impl Opponent {
    pub const WEAPONS: [Weapon; 4] = [
        Weapon::Pistol,
        Weapon::Shotgun,
        Weapon::MachineGun,
        Weapon::Rocket,
    ];
    pub const COLORS: u8 = 8;
    pub const LIMIT: usize = 4;
    pub const SPEED: std::ops::RangeInclusive<u16> = 40..=200;

    pub(super) fn valid(&self) -> bool {
        self.color.is_none_or(|value| value < Self::COLORS)
            && self.hits > 0
            && Self::SPEED.contains(&self.speed_percent)
            && self.weapon.is_none_or(|w| Self::WEAPONS.contains(&w))
    }
}
