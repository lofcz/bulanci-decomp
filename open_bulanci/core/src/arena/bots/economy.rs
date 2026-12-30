use super::*;
use crate::arena::combat::SPAWN_AMMO;
use crate::arena::rules::economy::{buy_time, can_buy, price};

const ORDER_INTERVAL: u32 = HZ / 3;
const PRIMARIES: [Weapon; 3] = [Weapon::Sniper, Weapon::MachineGun, Weapon::Shotgun];

fn primary(actor: &Actor) -> Option<Weapon> {
    PRIMARIES.into_iter().find(|&w| actor.ammo[w as usize] > 0)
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

fn purchase(frame: &Frame, actor: &Actor, gun: Option<Weapon>) -> Option<Weapon> {
    use Weapon::*;

    let role = actor.id / 2;
    let utility = if role.is_multiple_of(2) { Smoke } else { Flash };
    let affordable = |&w: &Weapon| can_buy(frame, actor, w);
    if frame.round == 1 || frame.round == frame.limit {
        return Some(utility).filter(affordable);
    }
    let force =
        frame.round + 1 == frame.limit || frame.scores[1 - actor.team as usize] + 1 >= frame.limit;
    let Some(gun) = gun else {
        if !force && !team_ready(frame, actor) {
            return None;
        }
        if role == 4
            && !frame
                .players
                .iter()
                .any(|p| actor.allied(p) && p.ammo[Sniper as usize] > 0)
            && affordable(&Sniper)
        {
            return Some(Sniper);
        }
        return [MachineGun, Shotgun, utility].into_iter().find(affordable);
    };
    let remaining = actor.ammo[gun as usize];
    if remaining <= SPAWN_AMMO[gun as usize] / 4 && affordable(&gun) {
        return Some(gun);
    }
    if role == 3 && actor.cash >= price(Rocket) + price(utility) && affordable(&Rocket) {
        return Some(Rocket);
    }
    if !force && actor.cash < price(MachineGun) && !team_ready(frame, actor) {
        return None;
    }
    [utility, Explosive]
        .into_iter()
        .find(|&w| actor.ammo[w as usize] == 0 && affordable(&w))
}

pub(super) fn order(frame: &Frame, actor: &Actor) -> Command {
    if !buy_time(frame)
        || !actor.alive()
        || !(frame.tick.saturating_sub(actor.spawned) + u32::from(actor.id))
            .is_multiple_of(ORDER_INTERVAL)
    {
        return Command::default();
    }
    let gun = primary(actor);
    let buy = purchase(frame, actor, gun);
    let equipped = buy
        .filter(|w| PRIMARIES.contains(w))
        .or(gun)
        .unwrap_or(Weapon::Pistol);
    Command {
        buy,
        weapon: (buy.is_some() || actor.weapon != equipped).then_some(equipped),
        ..Command::default()
    }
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
                assert_eq!(actor.ammo[expected as usize], SPAWN_AMMO[expected as usize]);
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
        game.frame.players[0].ammo[rifle] = SPAWN_AMMO[rifle] - 1;
        game.frame.players[1].ammo[rifle] = 1;
        shop(&mut game);
        let players = &game.frame.players;
        assert_eq!(players[0].ammo[rifle], SPAWN_AMMO[rifle] - 1);
        assert_eq!(players[1].ammo[rifle], SPAWN_AMMO[rifle]);
        assert_eq!(players[0].cash - players[1].cash, price(Weapon::MachineGun));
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
