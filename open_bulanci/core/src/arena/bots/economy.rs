use super::*;
use crate::arena::combat::spawn_ammo;
#[cfg(test)]
use crate::arena::rules::economy::can_buy;
use crate::arena::rules::economy::{buy_time, price};

const ORDER_INTERVAL: u32 = HZ / 3;
const PRIMARIES: [Weapon; 3] = [Weapon::Sniper, Weapon::MachineGun, Weapon::Shotgun];

pub(super) fn primary(actor: &Actor) -> Option<Weapon> {
    PRIMARIES.into_iter().find(|&w| actor.ammo[w as usize] > 0)
}

pub(super) fn depleted(actor: &Actor, gun: Option<Weapon>) -> bool {
    gun.is_some_and(|gun| actor.ammo[gun as usize] <= spawn_ammo()[gun as usize] / 4)
}

fn team_ready(frame: &Frame, actor: &Actor) -> bool {
    let mut ready = 0;
    let mut count = 0;
    for player in frame
        .players
        .iter()
        .filter(|p| actor.allied(p) && p.alive())
    {
        count += 1;
        if primary(player).is_some() || player.cash >= price(Weapon::MachineGun) {
            ready += 1;
        }
    }
    ready * 2 > count
}

pub(super) fn orders(frame: &Frame, commands: &mut [Command], minds: &[Mind]) -> mlua::Result<()> {
    for ((actor, cmd), mind) in frame.players.iter().zip(commands).zip(minds) {
        if actor.bot {
            *cmd = if let Some(agent) = &mind.agent {
                order(frame, actor, agent, minds)?
            } else {
                Command::default()
            };
        }
    }
    Ok(())
}

fn order(frame: &Frame, actor: &Actor, agent: &Agent, minds: &[Mind]) -> mlua::Result<Command> {
    if !buy_time(frame)
        || !actor.alive()
        || !(frame.tick.saturating_sub(actor.spawned) + u32::from(actor.id))
            .is_multiple_of(ORDER_INTERVAL)
    {
        return Ok(Command::default());
    }
    let gun = primary(actor);
    let buy = agent.buy(frame, actor, gun, team_ready(frame, actor), minds)?;
    let equipped = buy
        .filter(|w| PRIMARIES.contains(w))
        .or(gun)
        .unwrap_or(Weapon::Pistol);
    Ok(Command {
        buy,
        weapon: (buy.is_some() || actor.weapon != equipped).then_some(equipped),
        ..Command::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{
        map::MAP_COUNT,
        rules::economy::{MAX_CASH, START_CASH},
        tape::Tape,
        Arena, Event, Match, Settings, COMPETITIVE_SEATS,
    };

    fn game() -> Arena {
        Arena::new(Settings {
            economy: true,
            ..Settings::new(Mode::Competitive)
        })
        .unwrap()
    }

    fn shop(game: &mut Arena) {
        let mut squad = Squad::default();
        let mut commands = [Command::default(); COMPETITIVE_SEATS as usize];
        for _ in 0..2 * HZ {
            squad.command(&game.frame, &mut commands);
            for (p, cmd) in game.frame.players.iter().zip(&commands) {
                if let Some(weapon) = cmd.buy {
                    assert!(can_buy(&game.frame, p, weapon));
                }
            }
            game.step(&commands);
        }
    }

    #[test]
    fn bots_open_with_team_utility_and_leave_the_human_order_alone() {
        let mut game = game();
        game.frame.players[0].bot = false;
        shop(&mut game);
        for actor in &game.frame.players {
            assert_eq!(actor.weapon, Weapon::Pistol);
            if actor.bot {
                let expected = if (actor.id / 2).is_multiple_of(2) {
                    Weapon::Smoke
                } else {
                    Weapon::Flash
                };
                assert_eq!(
                    actor.ammo[expected as usize],
                    spawn_ammo()[expected as usize]
                );
                assert_eq!(actor.cash, START_CASH - price(expected));
            } else {
                assert_eq!(actor.cash, START_CASH);
            }
        }
    }

    #[test]
    fn squad_saves_for_rifles_unless_a_loss_would_end_the_match() {
        let mut game = game();
        game.frame.round = 2;
        for p in &mut game.frame.players {
            p.cash = 1_900;
        }
        shop(&mut game);
        assert!(game
            .frame
            .players
            .iter()
            .all(|p| p.cash == 1_900 && primary(p).is_none()));
        game.frame.scores[1] = game.frame.limit - 1;
        shop(&mut game);
        for p in &game.frame.players {
            assert_eq!(primary(p), (p.team == 0).then_some(Weapon::Shotgun));
        }
    }

    #[test]
    fn armed_team_balances_loadouts_and_only_replenishes_depleted_guns() {
        let mut game = game();
        game.frame.round = 2;
        for p in &mut game.frame.players {
            p.cash = 6_000;
        }
        let rifle = Weapon::MachineGun as usize;
        game.frame.players[0].ammo[rifle] = spawn_ammo()[rifle] - 1;
        game.frame.players[1].ammo[rifle] = 1;
        shop(&mut game);
        let players = &game.frame.players;
        assert_eq!(players[0].ammo[rifle], spawn_ammo()[rifle] - 1);
        assert_eq!(players[1].ammo[rifle], spawn_ammo()[rifle]);
        let rifle_budget = |player: &Actor| {
            let other_purchases = Weapon::ALL
                .into_iter()
                .filter(|&w| w != Weapon::MachineGun && player.ammo[w as usize] != 0)
                .map(price)
                .sum::<u16>();
            player.cash + other_purchases
        };
        assert_eq!(rifle_budget(&players[0]), 6_000);
        assert_eq!(rifle_budget(&players[1]), 6_000 - price(Weapon::MachineGun));
        for team in 0..2 {
            let squad = players.iter().filter(|p| p.team == team);
            assert_eq!(
                squad.clone().filter(|p| p.weapon == Weapon::Sniper).count(),
                1
            );
            for p in squad {
                assert_eq!(Some(p.weapon), primary(p));
                assert!(p.ammo[Weapon::Flash as usize] + p.ammo[Weapon::Smoke as usize] > 0);
            }
        }
    }

    #[test]
    fn teammates_reserve_specialist_weapons_for_equipped_roles_and_cover_human_purchases() {
        for (sniper, launcher) in [(0u8, 2u8), (6u8, 4u8)] {
            let mut game = game();
            let mut squad = Squad::new(Program::load().unwrap(), 400);
            game.frame.round = 2;
            for actor in &mut game.frame.players {
                actor.cash = MAX_CASH;
            }
            game.frame.players[1].bot = false;
            game.frame.players[1].ammo[Weapon::Sniper as usize] =
                spawn_ammo()[Weapon::Sniper as usize];
            game.frame.players[1].ammo[Weapon::Rocket as usize] =
                spawn_ammo()[Weapon::Rocket as usize];
            for actor in &game.frame.players {
                if actor.bot {
                    let role = if actor.id == sniper {
                        "sharpshooter"
                    } else if actor.id == launcher {
                        "grenadier"
                    } else {
                        "support"
                    };
                    squad.configure(&game.frame, actor.id, role, 400).unwrap();
                }
            }
            let mut commands = [Command::default(); COMPETITIVE_SEATS as usize];
            for _ in 0..2 * HZ {
                squad.command(&game.frame, &mut commands);
                game.step(&commands);
            }
            for actor in &game.frame.players {
                assert_eq!(
                    actor.ammo[Weapon::Sniper as usize] != 0,
                    actor.id == sniper || actor.id == 1
                );
                assert_eq!(
                    actor.ammo[Weapon::Rocket as usize] != 0,
                    actor.id == launcher || actor.id == 1
                );
            }
        }
    }

    #[test]
    #[ignore = "plays and verifies regulation 5v5 matches on every map"]
    fn competitive_economy_matches_replay_through_both_halves() {
        for map in 0..MAP_COUNT {
            let mut game = Match::new(
                Settings {
                    map,
                    seed: u64::from(map) + 1,
                    economy: true,
                    ..Settings::new(Mode::Competitive)
                },
                true,
            )
            .unwrap();
            let limit = game.frame().limit;
            let mut last_round = 0;
            let mut bought = 0;
            let mut frags = 0;
            while game.frame().phase != Phase::Finished {
                let frame = game.frame();
                assert!(frame.tick < 2 * u32::from(limit) * 180 * HZ);
                assert!(frame.players.iter().all(|p| p.cash <= MAX_CASH));
                if last_round != frame.round {
                    last_round = frame.round;
                    if last_round == 1 || last_round == limit {
                        assert!(frame
                            .players
                            .iter()
                            .all(|p| p.cash == START_CASH && primary(p).is_none()));
                    }
                }
                let purchases = frame
                    .players
                    .iter()
                    .filter(|p| primary(p).is_none())
                    .count();
                let frame = game.step().unwrap();
                if buy_time(frame) {
                    bought += purchases.saturating_sub(
                        frame
                            .players
                            .iter()
                            .filter(|p| primary(p).is_none())
                            .count(),
                    );
                }
                frags += frame
                    .events
                    .iter()
                    .filter(
                        |e| matches!(e, Event::Kill { weapon, .. } if PRIMARIES.contains(weapon)),
                    )
                    .count();
            }
            let final_frame = game.frame().clone();
            assert!(last_round >= limit && bought > 0 && frags > 0);
            let bytes = game.finish().unwrap().unwrap().encode().unwrap();
            let tape = Tape::decode(&bytes).unwrap();
            assert_eq!(tape.verify().unwrap(), final_frame);
            eprintln!("Map {map}, score {:?}, {bought} guns bought, {frags} primary kills, {} replayed ticks", final_frame.scores, final_frame.tick);
        }
    }
}
