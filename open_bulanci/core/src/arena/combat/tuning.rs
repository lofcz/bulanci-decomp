use super::Weapon;
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

pub(in crate::arena) struct Tuning {
    pub(in crate::arena) ammo: [u8; 10],
    pub(super) weapons: [Settings; 10],
    pub(super) aim: Aim,
    pub(in crate::arena) movement: Movement,
    pub(super) grenade: Grenade,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Weapons {
    aim: Aim,
    grenade: Grenade,
    pistol: Settings,
    shotgun: Settings,
    machine_gun: Settings,
    rocket: Settings,
    mine: Settings,
    detonator: Settings,
    sniper: Settings,
    flash: Settings,
    smoke: Settings,
    explosive: Settings,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Grenade {
    pub speed: i32,
    pub gravity: i32,
    pub carry_percent: i64,
    #[serde(default)]
    pub kick_percent: i64,
    #[serde(default)]
    pub kick_lift_percent: i64,
    pub min_flight_ticks: u32,
    pub max_flight_ticks: u32,
    pub fuse_ticks: u32,
    pub smoke_fuse_ticks: u32,
    pub elasticity: i64,
    pub body_elasticity: i64,
    pub breakthrough_percent: i64,
    pub sleep_speed: i32,
    pub impact_damage: i64,
    pub body_damage: i16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    ammo: u8,
    pub fire_ticks: u32,
    #[serde(default)]
    pub reload_ticks: u32,
    #[serde(default)]
    pub pellet_spread: i32,
    pub gun: Option<Gun>,
    pub blast: Option<Blast>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Gun {
    pub damage: u16,
    #[serde(default)]
    pub tagging_percent: i64,
    pub penetration: i32,
    pub spread: Spread,
    pub scoped: Option<Spread>,
    #[serde(default)]
    pub recoil: Box<[i32]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Blast {
    pub radius: i32,
    pub damage: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Spread {
    pub standing: i32,
    pub running: i32,
    pub air: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Aim {
    pub movement_start_percent: i32,
    pub movement_full_percent: i32,
    pub apex_percent: i32,
    pub landing_spread: i32,
    pub burst_recovery_ticks: u32,
    pub burst_spread: i32,
    pub burst_steps: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::arena) struct Movement {
    pub walk_speed: i32,
    pub run_speed: i32,
    pub sniper_speed: i32,
    pub stop_acceleration: i32,
    pub ground_acceleration: i32,
    pub air_acceleration: i32,
    pub air_strafe_speed: i32,
    pub jump_speed: i32,
    pub running_jump_speed: i32,
    pub jump_recovery_ticks: u32,
    pub jump_buffer_ticks: u32,
    pub gravity: i32,
    pub terminal_speed: i32,
    pub max_knockback: i32,
    pub max_lift: i32,
    pub dash_speed: i32,
    #[serde(default = "dash_mass")]
    pub dash_mass_grams: u32,
    #[serde(default = "dash_damage")]
    pub dash_impact_damage: u16,
    #[serde(default)]
    pub dash_transfer_percent: i64,
    pub dash_ticks: u32,
    pub dash_cooldown_ticks: u32,
}

fn dash_mass() -> u32 {
    48_000
}

fn dash_damage() -> u16 {
    40
}

impl Tuning {
    pub(in crate::arena) fn bullet_damage(&self, weapon: Weapon) -> Option<u16> {
        self.weapons[weapon as usize]
            .gun
            .as_ref()
            .map(|gun| gun.damage)
    }

    pub(in crate::arena) fn load(assets: &BTreeMap<String, bytes::Bytes>) -> Result<Self> {
        fn read<T: serde::de::DeserializeOwned>(
            assets: &BTreeMap<String, bytes::Bytes>,
            path: &str,
        ) -> Result<T> {
            let bytes = assets
                .get(path)
                .with_context(|| format!("missing {path}"))?;
            ensure!(bytes.len() <= 64 * 1024, "{path} exceeds 64 KiB");
            serde_json::from_slice(bytes).with_context(|| format!("invalid {path}"))
        }
        let movement: Movement = read(assets, "movement.json")?;
        let source: Weapons = read(assets, "weapons.json")?;
        let weapons = [
            source.pistol,
            source.shotgun,
            source.machine_gun,
            source.rocket,
            source.mine,
            source.detonator,
            source.sniper,
            source.flash,
            source.smoke,
            source.explosive,
        ];
        movement.validate().context("movement.json")?;
        source.aim.validate().context("weapons.json aim")?;
        source.grenade.validate().context("weapons.json grenade")?;
        for weapon in Weapon::ALL {
            weapons[weapon as usize]
                .validate(weapon)
                .with_context(|| format!("weapons.json {weapon:?}"))?;
        }
        let ammo = std::array::from_fn(|i| weapons[i].ammo);
        Ok(Self {
            ammo,
            weapons,
            aim: source.aim,
            grenade: source.grenade,
            movement,
        })
    }
}

impl Settings {
    fn validate(&self, weapon: Weapon) -> Result<()> {
        use Weapon::*;
        ensure!(self.ammo > 0, "ammo must be positive");
        ensure!((1..=3600).contains(&self.fire_ticks), "invalid fire_ticks");
        ensure!(
            if weapon == Pistol {
                (1..=3600).contains(&self.reload_ticks)
            } else {
                self.reload_ticks == 0
            },
            "only the pistol reloads and needs a positive reload_ticks"
        );
        ensure!(
            (0..=4096).contains(&self.pellet_spread)
                && (weapon == Shotgun || self.pellet_spread == 0),
            "invalid pellet_spread"
        );
        ensure!(
            self.gun.is_some() == matches!(weapon, Pistol | Shotgun | MachineGun | Sniper),
            "unexpected or missing gun"
        );
        ensure!(
            self.blast.is_some() == matches!(weapon, Mine | Rocket | Explosive),
            "unexpected or missing blast"
        );
        if let Some(blast) = &self.blast {
            ensure!(
                (1..=1024).contains(&blast.radius) && (1..=1000).contains(&blast.damage),
                "invalid blast radius or damage"
            );
        }
        if let Some(gun) = &self.gun {
            let maximum = if weapon == Sniper { 1000 } else { 64 };
            ensure!(
                (1..=maximum).contains(&gun.damage),
                "gun damage must be 1..={maximum}"
            );
            ensure!((0..=96).contains(&gun.penetration), "invalid penetration");
            ensure!(
                (0..=100).contains(&gun.tagging_percent),
                "invalid tagging percentage"
            );
            ensure!(
                gun.scoped.is_some() == (weapon == Sniper),
                "only the sniper needs scoped spread"
            );
            for spread in std::iter::once(&gun.spread).chain(&gun.scoped) {
                ensure!(
                    [spread.standing, spread.running, spread.air]
                        .into_iter()
                        .all(|v| (0..=1000).contains(&v)),
                    "invalid spread"
                );
            }
            ensure!(
                gun.recoil.len() <= 256 && gun.recoil.iter().all(|v| (-1000..=1000).contains(v)),
                "invalid recoil sequence"
            );
        }
        Ok(())
    }
}

impl Aim {
    fn validate(&self) -> Result<()> {
        ensure!(
            (0..self.movement_full_percent).contains(&self.movement_start_percent)
                && self.movement_full_percent <= 100,
            "invalid movement spread thresholds"
        );
        ensure!(
            (0..=100).contains(&self.apex_percent),
            "invalid apex_percent"
        );
        ensure!(
            (1..=3600).contains(&self.burst_recovery_ticks),
            "invalid burst_recovery_ticks"
        );
        ensure!(
            (0..=100).contains(&self.burst_spread) && (0..=100).contains(&self.landing_spread),
            "invalid burst or landing spread"
        );
        Ok(())
    }
}

impl Grenade {
    fn validate(&self) -> Result<()> {
        ensure!(
            (1..=8192).contains(&self.speed)
                && (1..=self.speed).contains(&self.sleep_speed)
                && (0..=200).contains(&self.carry_percent),
            "invalid throw speed, carry or sleep speed"
        );
        ensure!(
            (0..=100).contains(&self.kick_percent) && (0..=100).contains(&self.kick_lift_percent),
            "invalid kick speed or lift percentage"
        );
        ensure!(
            (2..=512).contains(&self.gravity) && self.gravity % 2 == 0,
            "grenade gravity must split evenly into half steps"
        );
        ensure!(
            self.min_flight_ticks > 0
                && self.min_flight_ticks <= self.max_flight_ticks
                && self.max_flight_ticks <= self.fuse_ticks
                && self.fuse_ticks <= self.smoke_fuse_ticks
                && self.smoke_fuse_ticks <= 600,
            "invalid grenade flight or fuse duration"
        );
        ensure!(
            (0..=90).contains(&self.elasticity)
                && (0..=100).contains(&self.body_elasticity)
                && (0..=100).contains(&self.breakthrough_percent),
            "invalid grenade elasticity or breakthrough speed"
        );
        ensure!(
            (0..=1000).contains(&self.impact_damage) && (0..=100).contains(&self.body_damage),
            "invalid grenade impact damage"
        );
        Ok(())
    }

    pub fn lifetime(&self, weapon: Weapon) -> u32 {
        if weapon == Weapon::Smoke {
            self.smoke_fuse_ticks
        } else {
            self.fuse_ticks
        }
    }
}

impl Movement {
    fn validate(&self) -> Result<()> {
        ensure!(
            (1..=4096).contains(&self.run_speed)
                && (1..=self.run_speed).contains(&self.walk_speed)
                && (1..=self.run_speed).contains(&self.sniper_speed),
            "invalid walk, run, or sniper speed"
        );
        ensure!(
            (self.run_speed..=8192).contains(&self.dash_speed)
                && (1..=60).contains(&self.dash_ticks)
                && (self.dash_ticks..=3600).contains(&self.dash_cooldown_ticks),
            "invalid dash speed, duration or cooldown"
        );
        ensure!(
            (0..=100).contains(&self.dash_transfer_percent),
            "invalid dash momentum transfer"
        );
        ensure!(
            self.dash_mass_grams > 0 && self.dash_impact_damage > 0,
            "dash mass and impact damage must be positive"
        );
        for rate in [
            self.stop_acceleration,
            self.ground_acceleration,
            self.air_acceleration,
            self.air_strafe_speed,
        ] {
            ensure!(
                (0..=4096).contains(&rate),
                "invalid acceleration or air strafe speed"
            );
        }
        ensure!(
            self.stop_acceleration >= 2 && self.ground_acceleration > 0,
            "invalid ground control"
        );
        ensure!(
            (2..=1024).contains(&self.gravity) && self.gravity % 2 == 0,
            "gravity must split evenly into half steps"
        );
        ensure!(
            (257..=4096).contains(&self.jump_speed)
                && (self.jump_speed..=4096).contains(&self.running_jump_speed),
            "invalid jump speeds"
        );
        ensure!(
            self.jump_recovery_ticks <= 3600 && self.jump_buffer_ticks <= 60,
            "invalid jump timing"
        );
        ensure!(
            (1..=8192).contains(&self.terminal_speed)
                && (0..=8192).contains(&self.max_knockback)
                && (0..=4096).contains(&self.max_lift),
            "invalid movement caps"
        );
        Ok(())
    }
}
