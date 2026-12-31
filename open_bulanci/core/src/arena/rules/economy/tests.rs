use super::*;
use crate::arena::{combat::aim_at, Arena, Settings};

const SEATS: usize = COMPETITIVE_SEATS as usize;

fn settings(limit: u16) -> Settings {
    Settings {
        economy: true,
        limit,
        ..Settings::new(Mode::Competitive)
    }
}

fn game() -> Arena {
    Arena::new(settings(5)).unwrap()
}

fn step(game: &mut Arena, id: u8, command: Command) {
    let mut inputs = [Command::default(); SEATS];
    inputs[id as usize] = command;
    game.step(&inputs);
}

fn advance(game: &mut Arena) {
    game.frame.tick = game.frame.phase_end - 1;
    step(game, 0, Command::default());
}

fn order(weapon: Weapon) -> Command {
    Command {
        buy: Some(weapon),
        ..Command::default()
    }
}

fn pistol_only(actor: &Actor) -> bool {
    actor.weapon == Weapon::Pistol
        && Weapon::ALL.into_iter().all(|w| {
            let expected = if w == Weapon::Pistol {
                spawn_ammo()[w as usize]
            } else {
                0
            };
            actor.ammo[w as usize] == expected
        })
}

#[test]
fn the_economy_is_optional_and_buy_time_ends_at_the_live_tick() {
    let mut full = Arena::new(Settings::new(Mode::Competitive)).unwrap();
    assert_eq!(full.frame.phase_end, super::super::FREEZE_TIME);
    assert!(!buy_time(&full.frame));
    assert!(full
        .frame
        .players
        .iter()
        .all(|p| p.ammo == spawn_ammo() && p.cash == 0));
    full.frame.players[0].ammo[Weapon::Sniper as usize] = 0;
    full.frame.players[0].cash = MAX_CASH;
    step(&mut full, 0, order(Weapon::Sniper));
    assert_eq!(full.frame.players[0].ammo[Weapon::Sniper as usize], 0);
    assert_eq!(full.frame.players[0].cash, MAX_CASH);
    let mut game = game();
    assert_eq!(game.frame.phase_end, BUY_TICKS);
    assert!(game
        .frame
        .players
        .iter()
        .all(|p| pistol_only(p) && p.cash == START_CASH));
    assert!(game.frame.objectives.bomb.kit.is_some());
    assert!(game.frame.objectives.bomb.carrier.is_some());
    game.frame.tick = game.frame.phase_end - 2;
    step(&mut game, 0, order(Weapon::Smoke));
    assert_eq!(game.frame.players[0].ammo[Weapon::Smoke as usize], 1);
    step(&mut game, 0, order(Weapon::Explosive));
    assert_eq!(game.frame.phase, Phase::Live);
    assert!(!buy_time(&game.frame));
    assert_eq!(
        game.frame.players[0].cash,
        START_CASH - price(Weapon::Smoke)
    );
    assert_eq!(game.frame.players[0].ammo[Weapon::Explosive as usize], 0);
}

#[test]
fn purchases_fill_one_pack_equip_it_and_charge_once_per_press() {
    for weapon in Weapon::ALL {
        let mut game = game();
        let cost = price(weapon);
        let slot = weapon as usize;
        let buy = order(weapon);
        if matches!(weapon, Weapon::Pistol | Weapon::Detonator) {
            assert_eq!(cost, 0);
            assert!(!can_buy(&game.frame, &game.frame.players[0], weapon));
            step(&mut game, 0, buy);
            assert!(pistol_only(&game.frame.players[0]));
            continue;
        }
        game.frame.players[0].cash = cost - 1;
        step(&mut game, 0, buy);
        assert!(pistol_only(&game.frame.players[0]));
        assert_eq!(game.frame.players[0].cash, cost - 1);
        step(&mut game, 0, Command::default());
        game.frame.players[0].cash = 2 * cost;
        assert!(can_buy(&game.frame, &game.frame.players[0], weapon));
        step(&mut game, 0, buy);
        let player = &game.frame.players[0];
        assert_eq!(player.weapon, weapon);
        assert_eq!(player.ammo[slot], spawn_ammo()[slot]);
        assert_eq!(player.cash, cost);
        assert!(!can_buy(&game.frame, player, weapon));
        assert_eq!(
            player.ammo[Weapon::Detonator as usize],
            u8::from(weapon == Weapon::Mine)
        );
        game.frame.players[0].ammo[slot] -= 1;
        step(&mut game, 0, buy);
        assert_eq!(game.frame.players[0].cash, cost);
        assert_eq!(game.frame.players[0].ammo[slot], spawn_ammo()[slot] - 1);
        step(&mut game, 0, Command::default());
        step(&mut game, 0, buy);
        assert_eq!(game.frame.players[0].cash, 0);
        assert_eq!(game.frame.players[0].ammo[slot], spawn_ammo()[slot]);
    }
}

#[test]
fn no_orders_for_dead_or_disconnected_players_and_no_free_switch_to_an_unbought_weapon() {
    let mut game = game();
    game.frame.players[0].hp = 0;
    game.frame.players[1].connected = false;
    game.frame.players[2].kicked = true;
    game.step(&[order(Weapon::Smoke); SEATS]);
    for actor in &game.frame.players[..3] {
        assert_eq!(actor.cash, START_CASH);
        assert!(pistol_only(actor));
    }
    let switch = Command {
        weapon: Some(Weapon::Sniper),
        ..Default::default()
    };
    step(&mut game, 3, switch);
    assert_eq!(game.frame.players[3].weapon, Weapon::Smoke);
}

fn eliminate(game: &mut Arena, team: u8) {
    for actor in &mut game.frame.players {
        if actor.team == team {
            actor.hp = 0;
        }
    }
    step(game, 0, Command::default());
    assert_eq!(game.frame.objectives.reason, Some(EndReason::Eliminated));
}

#[test]
fn survival_keeps_unspent_ammo_death_discards_it_and_halftime_resets_both_accounts() {
    let mut game = Arena::new(settings(3)).unwrap();
    let gun = Weapon::MachineGun;
    for id in 0..=1 {
        game.frame.players[id].cash = price(gun);
        step(&mut game, id as u8, order(gun));
    }
    advance(&mut game);
    step(
        &mut game,
        0,
        Command {
            fire: true,
            ..Command::default()
        },
    );
    let left = spawn_ammo()[gun as usize] - 1;
    assert_eq!(game.frame.players[0].ammo[gun as usize], left);
    eliminate(&mut game, 1);
    advance(&mut game);
    assert_eq!(game.frame.phase, Phase::Warmup);
    assert_eq!(game.frame.phase_end - game.frame.tick, BUY_TICKS);
    let winner = &game.frame.players[0];
    assert_eq!(winner.ammo[gun as usize], left);
    assert_eq!(winner.weapon, gun);
    assert_eq!(winner.cash, ROUND_WIN);
    assert!(pistol_only(&game.frame.players[1]));
    assert_eq!(game.frame.players[1].cash, LOSS_BASE);
    advance(&mut game);
    eliminate(&mut game, 1);
    assert_eq!(game.frame.players[1].cash, 2 * LOSS_BASE + LOSS_STEP);
    advance(&mut game);
    assert_eq!(game.frame.objectives.bomb.attackers, 1);
    assert!(game
        .frame
        .players
        .iter()
        .all(|p| p.cash == START_CASH && pistol_only(p)));
    advance(&mut game);
    eliminate(&mut game, 1);
    assert_eq!(game.frame.players[1].cash, START_CASH + LOSS_BASE);
}

#[test]
fn repeated_losses_cap_at_five_and_a_win_breaks_the_streak() {
    let mut ledger = Ledger::default();
    let mut players = game().frame.players;
    players[1].cash = 0;
    for amount in [1400, 1900, 2400, 2900, 3400, 3400] {
        let cash = players[1].cash;
        ledger.payout(&mut players, 0, EndReason::Eliminated);
        assert_eq!(players[1].cash, cash + amount);
    }
    assert_eq!(players[0].cash, MAX_CASH);
    players[0].cash = 0;
    players[1].cash = 0;
    ledger.payout(&mut players, 1, EndReason::Defused);
    assert_eq!(players[0].cash, LOSS_BASE + PLANTED_BUT_DEFUSED);
    ledger.payout(&mut players, 0, EndReason::Eliminated);
    assert_eq!(players[1].cash, ROUND_WIN + LOSS_BASE);
}

#[test]
fn living_attackers_save_their_gear_but_miss_the_timeout_payout() {
    let mut game = game();
    step(&mut game, 0, order(Weapon::Explosive));
    advance(&mut game);
    game.frame.players[2].hp = 0;
    advance(&mut game);
    assert_eq!(game.frame.objectives.reason, Some(EndReason::Time));
    assert_eq!(
        game.frame.players[0].cash,
        START_CASH - price(Weapon::Explosive)
    );
    assert_eq!(game.frame.players[2].cash, START_CASH + LOSS_BASE);
    assert_eq!(game.frame.players[1].cash, START_CASH + ROUND_WIN);
    advance(&mut game);
    assert_eq!(game.frame.players[0].weapon, Weapon::Explosive);
}

#[test]
fn planting_defusing_and_detonating_split_individual_and_team_awards() {
    let use_bomb = Command {
        interact: true,
        ..Command::default()
    };
    for defuse in [false, true] {
        let mut game = game();
        advance(&mut game);
        let carrier = game.frame.objectives.bomb.carrier.unwrap();
        let kit = game.frame.objectives.bomb.kit.unwrap();
        let site = game.frame.map().sites[0];
        game.frame.players[carrier as usize].spawn(site, game.frame.tick);
        for _ in 0..PLANT_TICKS {
            step(&mut game, carrier, use_bomb);
        }
        assert!(game.frame.objectives.bomb.planted());
        assert_eq!(
            game.frame.players[carrier as usize].cash,
            START_CASH + OBJECTIVE_AWARD
        );
        if defuse {
            game.frame.players[carrier as usize].pos = game.frame.map().spawns[0][0];
            game.frame.players[kit as usize].spawn(site, game.frame.tick);
            for _ in 0..KIT_TICKS {
                step(&mut game, kit, use_bomb);
            }
            assert_eq!(game.frame.objectives.reason, Some(EndReason::Defused));
        } else {
            advance(&mut game);
            assert_eq!(game.frame.objectives.reason, Some(EndReason::Detonated));
        }
        let rewards = if defuse {
            [LOSS_BASE + PLANTED_BUT_DEFUSED, ROUND_WIN]
        } else {
            [DETONATION_WIN, LOSS_BASE]
        };
        for player in &game.frame.players {
            let bonus = if player.id == carrier || defuse && player.id == kit {
                OBJECTIVE_AWARD
            } else {
                0
            };
            assert_eq!(
                player.cash,
                START_CASH + rewards[player.team as usize] + bonus
            );
        }
    }
}

#[test]
fn a_confirmed_kill_pays_once_and_a_bought_sniper_has_a_smaller_reward() {
    let mut game = game();
    game.frame.players[0].cash = price(Weapon::Sniper);
    step(&mut game, 0, order(Weapon::Sniper));
    advance(&mut game);
    let pos = game.frame.players[1].pos;
    game.frame.players[0].pos = pos + Point::new(-38, 0, 0);
    let aim = aim_at(&game.frame.players[1]);
    step(
        &mut game,
        0,
        Command {
            fire: true,
            aim,
            ..Command::default()
        },
    );
    assert_eq!(game.frame.players[0].kills, 1);
    step(&mut game, 0, Command::default());
    assert_eq!(game.frame.players[0].cash, 100);
    assert_eq!(kill_reward(Weapon::Shotgun), 900);
    assert_eq!(kill_reward(Weapon::Pistol), 300);
}
