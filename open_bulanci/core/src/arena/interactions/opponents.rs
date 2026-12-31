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
    pub(super) fn valid(&self) -> bool {
        self.color.is_none_or(|value| value < 8)
            && self.hits > 0
            && (40..=200).contains(&self.speed_percent)
            && matches!(
                self.weapon,
                None | Some(Weapon::Pistol | Weapon::Shotgun | Weapon::MachineGun | Weapon::Rocket)
            )
    }
}
