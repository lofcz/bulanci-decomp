use super::*;
use crate::arena::combat::spawn_ammo;
use crate::arena::COMPETITIVE_SEATS;

#[cfg(test)]
mod tests;

pub const BUY_TICKS: u32 = 12 * HZ;
pub const START_CASH: u16 = 800;
pub const MAX_CASH: u16 = 16_000;
const ROUND_WIN: u16 = 3_250;
const DETONATION_WIN: u16 = 3_500;
const PLANTED_BUT_DEFUSED: u16 = 800;
const LOSS_BASE: u16 = 1_400;
const LOSS_STEP: u16 = 500;
const MAX_LOSS_STEPS: u8 = 4;
const OBJECTIVE_AWARD: u16 = 300;
const TEAM_KILL_FINE: u16 = 300;

#[derive(Clone, Debug, Default)]
pub(super) struct Ledger {
    losses: [u8; 2],
    held: [Option<Weapon>; COMPETITIVE_SEATS as usize],
}

pub const fn price(weapon: Weapon) -> u16 {
    match weapon {
        Weapon::Pistol | Weapon::Detonator => 0,
        Weapon::Shotgun => 1_200,
        Weapon::MachineGun => 2_400,
        Weapon::Rocket => 3_300,
        Weapon::Mine => 800,
        Weapon::Sniper => 4_750,
        Weapon::Flash => 400,
        Weapon::Smoke | Weapon::Explosive => 300,
    }
}

pub fn enabled(frame: &Frame) -> bool {
    frame.mode == Mode::Competitive && frame.economy
}

pub fn buy_time(frame: &Frame) -> bool {
    enabled(frame) && frame.phase == Phase::Warmup && frame.tick < frame.phase_end
}

pub fn can_buy(frame: &Frame, actor: &Actor, weapon: Weapon) -> bool {
    let cost = price(weapon);
    buy_time(frame)
        && actor.alive()
        && !actor.kicked
        && actor.team < 2
        && cost > 0
        && actor.cash >= cost
        && actor.ammo[weapon as usize] < spawn_ammo()[weapon as usize]
}

fn kill_reward(weapon: Weapon) -> u16 {
    match weapon {
        Weapon::Shotgun => 900,
        Weapon::Sniper => 100,
        _ => 300,
    }
}

fn credit(actor: &mut Actor, amount: u16) {
    if actor.connected && !actor.kicked {
        actor.cash = actor.cash.saturating_add(amount).min(MAX_CASH);
    }
}

pub(super) fn spawn(actor: &mut Actor, pos: Point, tick: u32) {
    let weapon = actor.weapon;
    let mut ammo = if actor.alive() {
        actor.ammo
    } else {
        [0; Weapon::ALL.len()]
    };
    ammo[Weapon::Pistol as usize] = spawn_ammo()[Weapon::Pistol as usize];
    ammo[Weapon::Detonator as usize] = u8::from(ammo[Weapon::Mine as usize] != 0);
    actor.spawn(pos, tick);
    actor.ammo = ammo;
    if actor.ammo[weapon as usize] != 0 {
        actor.weapon = weapon;
    }
}

impl Ledger {
    pub fn new_half(&mut self, frame: &mut Frame) {
        self.losses = [0; 2];
        for actor in &mut frame.players {
            actor.cash = START_CASH;
            actor.ammo.fill(0);
            actor.weapon = Weapon::Pistol;
        }
    }

    pub fn shop(&mut self, frame: &mut Frame, commands: &[Command]) {
        for (seat, (previous, command)) in self.held.iter_mut().zip(commands).enumerate() {
            if *previous == command.buy {
                continue;
            }
            *previous = command.buy;
            let Some(weapon) = command.buy else { continue };
            if !can_buy(frame, &frame.players[seat], weapon) {
                continue;
            }
            let actor = &mut frame.players[seat];
            actor.cash -= price(weapon);
            actor.ammo[weapon as usize] = spawn_ammo()[weapon as usize];
            if weapon == Weapon::Mine {
                actor.ammo[Weapon::Detonator as usize] = spawn_ammo()[Weapon::Detonator as usize];
            }
            actor.weapon = weapon;
        }
    }

    pub fn settle(&mut self, frame: &mut Frame) {
        for &event in &frame.events {
            match event {
                Event::Kill {
                    killer,
                    victim,
                    weapon,
                } if killer != victim => {
                    let team = frame.players[victim as usize].team;
                    if let Some(player) = frame.players.get_mut(killer as usize) {
                        if player.team == team {
                            player.cash = player.cash.saturating_sub(TEAM_KILL_FINE);
                        } else {
                            credit(player, kill_reward(weapon));
                        }
                    }
                }
                Event::Objective(
                    ObjectiveEvent::Planted { player, .. } | ObjectiveEvent::Defused { player },
                ) => {
                    credit(&mut frame.players[player as usize], OBJECTIVE_AWARD);
                }
                Event::Objective(ObjectiveEvent::RoundEnded {
                    winner: Some(team),
                    reason,
                }) => {
                    self.payout(&mut frame.players, team, reason);
                }
                _ => {}
            }
        }
    }

    fn payout(&mut self, players: &mut [Actor], winner: u8, reason: EndReason) {
        let win = match reason {
            EndReason::Detonated => DETONATION_WIN,
            EndReason::Defused | EndReason::Time | EndReason::Eliminated => ROUND_WIN,
            _ => return,
        };
        self.losses[winner as usize] = 0;
        let streak = &mut self.losses[1 - winner as usize];
        let mut loss = LOSS_BASE + LOSS_STEP * u16::from(*streak);
        *streak = (*streak + 1).min(MAX_LOSS_STEPS);
        if reason == EndReason::Defused {
            loss += PLANTED_BUT_DEFUSED;
        }
        for actor in players {
            if actor.team == winner {
                credit(actor, win);
            } else if reason != EndReason::Time || !actor.alive() {
                credit(actor, loss);
            }
        }
    }
}
