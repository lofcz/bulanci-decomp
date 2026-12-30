use super::*;

use crate::arena::{combat::aim_at, map::MAP_COUNT, Arena, Settings, MAX_HEALTH, MAX_PLAYERS};

fn game(mode: Mode, limit: u16) -> Arena {
    let mut arena = Arena::new(Settings {
        mode,
        limit,
        ..Settings::new(mode)
    })
    .unwrap();
    for player in &mut arena.frame.players {
        player.bot = false;
    }
    arena
}

fn play(arena: &mut Arena, commands: &[(u8, Command)], ticks: u32) {
    let mut inputs = vec![Command::default(); arena.frame.players.len()];
    for &(slot, command) in commands {
        inputs[slot as usize] = command;
    }
    for _ in 0..ticks {
        arena.step(&inputs);
    }
}

fn next_phase(arena: &mut Arena) {
    arena.frame.tick = arena.frame.phase_end - 1;
    play(arena, &[], 1);
}

fn vote(arena: &mut Arena, inputs: &[(u8, VoteCommand)]) {
    let commands = inputs
        .iter()
        .map(|&(id, vote)| {
            (
                id,
                Command {
                    vote,
                    ..Command::default()
                },
            )
        })
        .collect::<Vec<_>>();
    play(arena, &commands, 1);
}

fn snipe(arena: &mut Arena, killer: u8, victim: u8) {
    let target = &arena.frame.players[victim as usize];
    let aim = aim_at(target);
    let pos = target.pos;
    let map = &*arena.frame.level();
    let delta = if pos.x < map.width / 2 { 32 } else { -32 };
    let shooter = &mut arena.frame.players[killer as usize];
    shooter.spawn(pos + Point::new(delta, 0, 0), arena.frame.tick);
    play(
        arena,
        &[(
            killer,
            Command {
                fire: true,
                weapon: Some(Weapon::Sniper),
                aim,
                ..Command::default()
            },
        )],
        1,
    );
    assert!(
        !arena.frame.players[victim as usize].alive(),
        "tick {} at {pos:?}, {:?}",
        arena.frame.tick,
        arena.frame.events
    );
}

#[test]
fn team_scoring_credits_real_weapon_kills_and_revives_the_victim() {
    let mut arena = game(Mode::Tdm, 2);
    snipe(&mut arena, 0, 1);
    assert_eq!(arena.frame.scores, [1, 0]);
    assert_eq!(arena.frame.players[0].kills, 1);
    assert_eq!(arena.frame.players[1].deaths, 1);
    play(&mut arena, &[], RESPAWN_DELAY - 1);
    assert!(!arena.frame.players[1].alive());
    play(&mut arena, &[], 1);
    assert_eq!(arena.frame.players[1].hp, MAX_HEALTH);
    snipe(&mut arena, 0, 1);
    assert_eq!(
        (arena.frame.phase, arena.frame.objectives.winner),
        (Phase::Finished, Some(0))
    );
    assert_eq!(arena.frame.objectives.reason, Some(EndReason::Kills));
}

#[test]
fn lives_waits_for_the_surviving_players_pending_respawn() {
    let mut arena = game(Mode::Lives, 2);
    for p in &mut arena.frame.players[2..] {
        p.hp = 0;
        p.lives = 0;
    }
    for p in &mut arena.frame.players[..2] {
        p.hp = 0;
    }
    for id in 0..2 {
        arena.frame.events.push(Event::Kill {
            killer: id,
            victim: id,
            weapon: Weapon::Explosive,
        });
    }
    Rules::default().after(&mut arena.frame);
    assert_eq!(arena.frame.phase, Phase::Live);
    play(&mut arena, &[], RESPAWN_DELAY);
    for p in &arena.frame.players[..2] {
        assert!(p.alive());
        assert_eq!((p.deaths, p.lives, p.score), (1, 1, -1));
    }
    arena.frame.players[1].pos = arena.frame.map().spawns[1][0];
    snipe(&mut arena, 0, 1);
    assert_eq!(arena.frame.players[1].lives, 0);
    assert_eq!(arena.frame.players[1].respawn_at, 0);
    assert_eq!(arena.frame.objectives.winner, Some(0));
}

#[test]
fn team_votes_automatically_reject_the_target_and_ignore_rivals_and_duplicate_votes() {
    use VoteCommand::*;
    let mut arena = game(Mode::Competitive, 0);
    vote(&mut arena, &[(0, Kick(2))]);
    assert!(arena.frame.objectives.vote.is_none());
    next_phase(&mut arena);
    vote(&mut arena, &[(0, Kick(1))]);
    assert!(arena.frame.objectives.vote.is_none());
    vote(&mut arena, &[(0, Kick(2))]);
    let poll = arena.frame.objectives.vote.unwrap();
    assert_eq!(
        (poll.required, poll.count(), poll.yes(), poll.no()),
        (4, 5, 1, 1)
    );
    assert!(poll.voted(2));
    assert!(!poll.eligible(1));
    vote(&mut arena, &[(4, Yes), (0, No), (1, Yes), (2, Yes)]);
    vote(&mut arena, &[(4, Yes), (6, Yes)]);
    assert_eq!(arena.frame.objectives.vote.unwrap().yes(), 3);
    vote(&mut arena, &[(8, Yes)]);
    assert!(arena.frame.objectives.vote.is_none());
    assert!(arena.frame.players[2].kicked);
    assert!(!arena.frame.players[2].connected);
    assert!(!arena.frame.players[2].alive());
    assert!(arena
        .frame
        .events
        .contains(&Event::Objective(ObjectiveEvent::VotePassed(Kick(2)))));
}

#[test]
fn hundred_player_ballot_preserves_high_bits_through_wire_roundtrip_and_changes_maps() {
    let mut arena = game(Mode::BattleRoyale, 0);
    let old_map = arena.frame.map;
    let new_map = (old_map + 1) % MAP_COUNT;
    vote(&mut arena, &[(99, VoteCommand::Map(new_map))]);
    let poll = arena.frame.objectives.vote.unwrap();
    assert_eq!((poll.required, poll.count()), (51, 100));
    assert!(poll.eligible(98) && poll.voted(99));
    assert!(!poll.eligible(255));
    let bytes = postcard::to_allocvec(&arena.frame).unwrap();
    let received: Frame = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(arena.frame, received);
    vote(
        &mut arena,
        &(50..99)
            .map(|id| (id, VoteCommand::Yes))
            .collect::<Vec<_>>(),
    );
    assert_eq!(arena.frame.objectives.vote.unwrap().yes(), 50);
    vote(&mut arena, &[(49, VoteCommand::Yes)]);
    assert_eq!(arena.frame.objectives.next_map, Some(new_map));
    assert_eq!(arena.frame.map, old_map);
    assert_eq!(arena.frame.phase, Phase::RoundOver);
    next_phase(&mut arena);
    assert_eq!(arena.frame.map, new_map);
    assert_eq!(arena.frame.objectives.next_map, None);
    assert_eq!(arena.frame.phase, Phase::Live);
    assert_eq!(
        arena.frame.players.iter().filter(|p| p.alive()).count(),
        MAX_PLAYERS
    );
    assert_eq!(
        arena.frame.objectives.supplies.len(),
        arena.frame.map().loot.len()
    );
}

#[test]
fn vote_restrictions_retain_the_original_quorum_and_lock_out_failed_issues() {
    let mut arena = game(Mode::Ctf, 0);
    arena.frame.players[0].bot = true;
    for (id, issue) in [
        (0, VoteCommand::Kick(2)),
        (2, VoteCommand::Kick(0)),
        (1, VoteCommand::Kick(1)),
        (1, VoteCommand::Map(arena.frame.map)),
        (1, VoteCommand::Map(MAP_COUNT)),
        (1, VoteCommand::Kick(SOLO)),
    ] {
        assert!(Vote::proposal(&arena.frame, id, issue).is_none());
    }
    let issue = VoteCommand::Map(1);
    vote(&mut arena, &[(1, issue)]);
    let poll = arena.frame.objectives.vote.unwrap();
    assert_eq!((poll.required, poll.count()), (6, 11));
    for p in &mut arena.frame.players[7..] {
        p.bot = true;
    }
    vote(
        &mut arena,
        &[
            (2, VoteCommand::Yes),
            (3, VoteCommand::Yes),
            (4, VoteCommand::Yes),
        ],
    );
    arena.frame.tick = poll.expires_at - 1;
    vote(&mut arena, &[(5, VoteCommand::Yes), (6, VoteCommand::Yes)]);
    assert!(arena
        .frame
        .events
        .contains(&Event::Objective(ObjectiveEvent::VoteFailed(issue))));
    assert!(Vote::proposal(&arena.frame, 2, issue).is_none());
    assert!(Vote::proposal(&arena.frame, 1, VoteCommand::Map(2)).is_none());
    assert!(Vote::proposal(&arena.frame, 2, VoteCommand::Map(2)).is_some());
}

fn hold(arena: &mut Arena, id: u8, ticks: u16) {
    play(
        arena,
        &[(
            id,
            Command {
                interact: true,
                ..Command::default()
            },
        )],
        u32::from(ticks),
    );
}

#[test]
fn charge_pulses_accelerate_and_leave_room_for_plant_and_blast_sounds() {
    let start = 17 * HZ;
    let end = start + BOMB_TIMER;
    let mut bomb = Bomb {
        site: Some(0),
        explodes_at: end,
        ..Bomb::default()
    };
    assert_eq!(bomb.last_pulse(start + HZ - 1), None);
    let pulses: Vec<_> = (start..end)
        .filter(|&t| bomb.last_pulse(t) == Some(t))
        .collect();
    assert_eq!(pulses[0], start + HZ);
    let intervals: Vec<_> = pulses.windows(2).map(|p| p[1] - p[0]).collect();
    assert!(intervals[0] > *intervals.last().unwrap());
    assert!(intervals.windows(2).all(|pair| pair[0] >= pair[1]));
    assert!(*intervals.last().unwrap() >= 15 * HZ / 100);
    assert_eq!(bomb.last_pulse(end - HZ), None);
    assert_eq!(bomb.last_pulse(end + HZ), None);
    bomb.site = None;
    assert_eq!(bomb.last_pulse(start + HZ), None);
}

#[test]
fn jumping_interrupts_both_planting_and_defusing() {
    for defusing in [false, true] {
        let mut arena = game(Mode::Competitive, 2);
        next_phase(&mut arena);
        let pos = arena.frame.map().sites[0];
        let carrier = arena.frame.objectives.bomb.carrier.unwrap();
        arena.frame.players[carrier as usize].spawn(pos, arena.frame.tick);
        let id = if defusing {
            hold(&mut arena, carrier, PLANT_TICKS);
            arena.frame.players[carrier as usize].pos = arena.frame.map().spawns[0][0];
            let defender = arena.frame.objectives.bomb.kit.unwrap();
            arena.frame.players[defender as usize].spawn(pos, arena.frame.tick);
            defender
        } else {
            carrier
        };
        hold(&mut arena, id, 3);
        assert_eq!(arena.frame.objectives.bomb.progress, 3);
        let jump = Command {
            jump: true,
            interact: true,
            ..Command::default()
        };
        play(&mut arena, &[(id, jump)], 1);
        assert_eq!(arena.frame.objectives.bomb.progress, 0);
        assert!(arena.frame.objectives.bomb.user.is_none());
        assert!(arena.frame.players[id as usize].pos.z > pos.z);
        hold(&mut arena, id, 1);
        assert!(arena.frame.objectives.bomb.user.is_none());
    }
}

#[test]
fn planting_and_defusing_require_continuous_use_at_the_correct_elevation() {
    for site in 0..2 {
        let mut arena = game(Mode::Competitive, 2);
        next_phase(&mut arena);
        let id = arena.frame.objectives.bomb.carrier.unwrap();
        let pos = arena.frame.map().sites[site];
        arena.frame.players[id as usize].pos = pos + Point::new(0, 0, 64);
        hold(&mut arena, id, 1);
        assert!(arena.frame.objectives.bomb.user.is_none());
        arena.frame.players[id as usize].spawn(pos, arena.frame.tick);
        hold(&mut arena, id, PLANT_TICKS - 1);
        assert!(!arena.frame.objectives.bomb.planted());
        assert_eq!(arena.frame.objectives.bomb.progress, PLANT_TICKS - 1);
        play(&mut arena, &[], 1);
        assert_eq!(arena.frame.objectives.bomb.progress, 0);
        hold(&mut arena, id, PLANT_TICKS);
        let bomb = arena.frame.objectives.bomb;
        assert_eq!(bomb.site, Some(site as u8));
        assert_eq!(bomb.carrier, None);
        assert_eq!(arena.frame.phase_end, bomb.explodes_at);
        arena.frame.players[id as usize].pos = arena.frame.map().spawns[0][0];
        let kit = bomb.kit.unwrap();
        let regular = arena
            .frame
            .players
            .iter()
            .find(|p| p.team != bomb.attackers && p.id != kit)
            .unwrap()
            .id;
        arena.frame.players[regular as usize].pos = pos;
        hold(&mut arena, regular, 1);
        assert_eq!(arena.frame.objectives.bomb.duration, DEFUSE_TICKS);
        arena.frame.players[regular as usize].pos = arena.frame.map().spawns[1][1];
        arena.frame.players[kit as usize].pos = pos;
        hold(&mut arena, kit, KIT_TICKS - 1);
        assert_eq!(arena.frame.objectives.bomb.user, Some(kit));
        assert_eq!(arena.frame.objectives.bomb.progress, KIT_TICKS - 1);
        assert!(arena.frame.objectives.bomb.planted());
        hold(&mut arena, kit, 1);
        assert_eq!(arena.frame.scores, [0, 1]);
        assert_eq!(arena.frame.objectives.reason, Some(EndReason::Defused));
        assert_eq!(arena.frame.phase, Phase::RoundOver);
    }
}

#[test]
fn a_planted_bomb_survives_attacker_elimination_and_detonates_on_a_defuse_tie() {
    let mut arena = game(Mode::Competitive, 1);
    next_phase(&mut arena);
    let id = arena.frame.objectives.bomb.carrier.unwrap();
    let pos = arena.frame.map().sites[1];
    arena.frame.players[id as usize].pos = pos;
    arena.frame.tick = arena.frame.phase_end - u32::from(PLANT_TICKS);
    hold(&mut arena, id, PLANT_TICKS);
    let bomb = arena.frame.objectives.bomb;
    assert!(bomb.planted());
    for p in &mut arena.frame.players {
        if p.team == bomb.attackers {
            p.hp = 0;
        }
    }
    let kit = bomb.kit.unwrap();
    arena.frame.players[kit as usize].pos = pos;
    arena.frame.tick = bomb.explodes_at - u32::from(KIT_TICKS);
    hold(&mut arena, kit, KIT_TICKS - 1);
    assert_eq!(arena.frame.phase, Phase::Live);
    hold(&mut arena, kit, 1);
    assert_eq!(arena.frame.phase, Phase::Finished);
    assert_eq!(arena.frame.objectives.reason, Some(EndReason::Detonated));
    assert_eq!(arena.frame.objectives.winner, Some(bomb.attackers));
    assert_eq!(arena.frame.scores, [1, 0]);
    assert_eq!(arena.frame.players[kit as usize].hp, 0);
    assert_eq!(arena.frame.players[kit as usize].deaths, 1);
    assert!(arena.frame.events.iter().any(|e| matches!(e, Event::Blast {
        pos: center, weapon: Weapon::Explosive
    } if center.x == pos.x && center.y == pos.y)));
}

#[test]
fn bomb_carrier_drops_on_death_and_only_allies_can_recover_the_bomb() {
    let mut arena = game(Mode::Competitive, 2);
    next_phase(&mut arena);
    let id = arena.frame.objectives.bomb.carrier.unwrap();
    let pos = arena.frame.map().flags[0];
    arena.frame.players[id as usize].pos = pos;
    arena.frame.players[id as usize].hp = 0;
    arena.frame.players[1].pos = pos;
    play(&mut arena, &[], 1);
    assert_eq!(arena.frame.objectives.bomb.pos, pos);
    assert!(arena.frame.objectives.bomb.carrier.is_none());
    arena.frame.players[1].pos = arena.frame.map().spawns[1][0];
    arena.frame.players[2].pos = pos;
    play(&mut arena, &[], 1);
    assert_eq!(arena.frame.objectives.bomb.carrier, Some(2));
}

#[test]
fn classic_halftime_swaps_attackers_and_spawns_without_moving_scores_between_teams() {
    let mut arena = game(Mode::Competitive, 0);
    for round in 1..=30 {
        assert_eq!(arena.frame.phase, Phase::Warmup);
        assert_eq!(arena.frame.round, round);
        let side = usize::from(round > 15);
        assert_eq!(arena.frame.objectives.bomb.attackers, side as u8);
        assert_eq!(
            arena.frame.players[0].pos,
            arena.frame.map().spawns[side][0]
        );
        assert_eq!(
            arena.frame.players[1].pos,
            arena.frame.map().spawns[1 - side][0]
        );
        next_phase(&mut arena);
        assert_eq!(arena.frame.phase, Phase::Live);
        next_phase(&mut arena);
        assert_eq!(
            arena.frame.scores,
            [round.saturating_sub(15), round.min(15)]
        );
        if round < 30 {
            assert_eq!(arena.frame.objectives.reason, Some(EndReason::Time));
            assert_eq!(arena.frame.phase, Phase::RoundOver);
            next_phase(&mut arena);
        }
    }
    assert_eq!(arena.frame.phase, Phase::Finished);
    assert_eq!(arena.frame.objectives.reason, Some(EndReason::Draw));
    assert_eq!(arena.frame.objectives.winner, None);
}

#[test]
fn capture_requires_the_own_flag_at_home_and_defenders_can_return_it() {
    let mut arena = game(Mode::Ctf, 1);
    let bases = arena.frame.map().flags;
    arena.frame.players[0].pos = bases[1];
    arena.frame.players[1].pos = bases[0];
    play(&mut arena, &[], 1);
    assert_eq!(arena.frame.objectives.flags[0].carrier, Some(1));
    assert_eq!(arena.frame.objectives.flags[1].carrier, Some(0));
    arena.frame.players[0].pos = bases[0];
    let drop = arena.frame.map().sites[0];
    arena.frame.players[1].pos = drop;
    arena.frame.players[1].hp = 0;
    play(&mut arena, &[], 1);
    assert_eq!(arena.frame.scores, [0, 0]);
    assert!(!arena.frame.objectives.flags[0].home());
    assert_eq!(arena.frame.objectives.flags[0].pos, drop);
    arena.frame.players[2].pos = drop;
    play(&mut arena, &[], 1);
    assert_eq!(arena.frame.scores, [1, 0]);
    assert!(arena.frame.objectives.flags.iter().all(Flag::home));
    assert_eq!(arena.frame.objectives.reason, Some(EndReason::Captures));
    assert_eq!(arena.frame.objectives.winner, Some(0));
}

#[test]
fn abandoned_flags_return_when_the_timer_expires() {
    let mut arena = game(Mode::Ctf, 1);
    arena.frame.players[0].pos = arena.frame.map().flags[1];
    play(&mut arena, &[], 1);
    arena.frame.players[0].pos = arena.frame.map().sites[1];
    arena.frame.players[0].connected = false;
    play(&mut arena, &[], 1);
    let flag = arena.frame.objectives.flags[1];
    assert!(flag.carrier.is_none() && !flag.home());
    arena.frame.tick = flag.return_at - 1;
    play(&mut arena, &[], 1);
    assert!(arena.frame.objectives.flags[1].home());
    assert_eq!(
        arena.frame.objectives.flags[1].pos,
        arena.frame.map().flags[1]
    );
}

#[test]
fn seeded_battle_royale_places_one_hundred_distinct_players_and_shrinks_inside_the_previous_zone() {
    for map in 0..MAP_COUNT {
        let settings = Settings {
            map,
            limit: 30,
            ..Settings::new(Mode::BattleRoyale)
        };
        let mut frame = Arena::new(settings).unwrap().frame;
        assert_eq!(frame, Arena::new(settings).unwrap().frame);
        assert_eq!(frame.players.len(), MAX_PLAYERS);
        let mut positions = std::collections::HashSet::new();
        for p in &frame.players {
            assert!(positions.insert(p.pos));
            assert!(frame.map().fits(p.pos));
            assert!(frame.objectives.zone.contains(p.pos));
            assert_eq!(p.team, SOLO);
            assert!(p.ammo[Weapon::Pistol as usize] > 0);
            assert_eq!(p.ammo[Weapon::Sniper as usize], 0);
        }
        let mut stage = frame.objectives.zone;
        while frame.tick < frame.phase_end {
            frame.tick += 1;
            royale::tick(&mut frame);
            let current = frame.objectives.zone;
            assert!(current.radius <= stage.radius);
            if current.stage != stage.stage {
                assert_eq!(current.center, stage.next_center);
                assert_eq!(current.radius, stage.next_radius);
                assert!(
                    distance(current.center, stage.center)
                        <= i64::from(stage.radius - current.radius).pow(2)
                );
                assert!(frame.map().fits(current.center));
                stage = current;
            }
        }
        assert_eq!(stage.radius, 0);
        assert!(frame.players.iter().all(|p| !p.alive()));
    }
}

#[test]
fn supplies_move_from_ready_to_empty_then_restock_on_the_exact_tick() {
    let mut arena = game(Mode::BattleRoyale, 0);
    let crate_index = 0;
    let supply = arena.frame.objectives.supplies[crate_index];
    assert!(supply.weapon != Weapon::Pistol);
    arena.frame.players[0].pos = supply.pos;
    arena.frame.players[0].hp = 10;
    play(&mut arena, &[], 1);
    let quantity = arena.frame.players[0].ammo[supply.weapon as usize];
    assert!(quantity > 0);
    assert_eq!(arena.frame.players[0].weapon, supply.weapon);
    assert!(arena.frame.players[0].hp > 10);
    let ready_at = arena.frame.objectives.supplies[crate_index].ready_at;
    assert!(ready_at > arena.frame.tick);
    arena.frame.tick = ready_at - 2;
    play(&mut arena, &[], 1);
    assert_eq!(
        arena.frame.players[0].ammo[supply.weapon as usize],
        quantity
    );
    play(&mut arena, &[], 1);
    assert_eq!(
        arena.frame.players[0].ammo[supply.weapon as usize],
        2 * quantity
    );
}

#[test]
fn one_hundred_player_storm_elimination_counts_environment_deaths_and_leaves_one_winner() {
    let mut arena = game(Mode::BattleRoyale, 60);
    let champion = 99;
    let center = arena.frame.players[champion].pos;
    let zone = &mut arena.frame.objectives.zone;
    zone.center = center;
    zone.radius = 1;
    for p in &mut arena.frame.players[..champion] {
        p.hp = 1;
    }
    arena.frame.tick = HZ - 1;
    play(&mut arena, &[], 1);
    assert_eq!(arena.frame.objectives.winner, Some(champion as u8));
    assert_eq!(arena.frame.phase, Phase::Finished);
    assert!(arena.frame.players[..champion]
        .iter()
        .all(|p| p.deaths == 1 && !p.alive() && p.kills == 0));
    assert_eq!(arena.frame.players[champion].deaths, 0);
}

#[test]
fn flag_reinforcements_join_the_next_wave_after_waiting_the_minimum_delay() {
    let mut arena = game(Mode::Ctf, 0);
    arena.frame.tick = HZ + 7;
    Rules::default().init(&mut arena.frame);
    let wave = arena.frame.tick + FLAG_REINFORCEMENTS;
    let die = |frame: &mut Frame, victim: u8| {
        frame.players[victim as usize].hp = 0;
        frame.events = vec![Event::Kill {
            killer: 1,
            victim,
            weapon: Weapon::Shotgun,
        }];
        Rules::default().after(frame);
    };
    die(&mut arena.frame, 0);
    arena.frame.tick = wave - RESPAWN_DELAY;
    die(&mut arena.frame, 2);
    arena.frame.tick += 1;
    die(&mut arena.frame, 4);
    assert_eq!(arena.frame.players[0].respawn_at, wave);
    assert_eq!(arena.frame.players[2].respawn_at, wave);
    assert_eq!(
        arena.frame.players[4].respawn_at,
        wave + FLAG_REINFORCEMENTS
    );
    arena.frame.tick = wave - 1;
    play(&mut arena, &[], 1);
    assert!(arena.frame.players[0].alive() && arena.frame.players[2].alive());
    assert_ne!(arena.frame.players[0].pos, arena.frame.players[2].pos);
    assert!(!arena.frame.players[4].alive());
}

#[test]
fn flag_carriers_intercept_each_other_when_no_teammates_can_recover_the_flag() {
    let mut arena = Arena::new(Settings {
        seats: 2,
        ..Settings::new(Mode::Ctf)
    })
    .unwrap();
    let mut inputs = [Command::default(); 2];
    let mut bots = crate::arena::bots::Squad::default();
    for team in 0..2 {
        let home = arena.frame.map().flags[team];
        arena.frame.players[team].pos = home;
        arena.frame.objectives.flags[1 - team].carrier = Some(team as u8);
        arena.frame.objectives.flags[1 - team].pos = home;
    }
    let bases = arena.frame.map().flags;
    for _ in 0..HZ {
        bots.command(&arena.frame, &mut inputs);
        arena.step(&inputs);
    }
    for (actor, home) in arena.frame.players.iter().zip(bases) {
        assert!(actor.pos.distance_squared(home) > i64::from(TOUCH_RADIUS).pow(2));
    }
}

#[test]
fn a_bot_can_reach_and_bring_back_a_flag_on_every_baked_map() {
    for map in 0..MAP_COUNT {
        let mut arena = Arena::new(Settings {
            seats: 2,
            map,
            limit: 1,
            ..Settings::new(Mode::Ctf)
        })
        .unwrap();
        arena.frame.players[1].bot = false;
        let mut inputs = [Command::default(); 2];
        let mut bots = crate::arena::bots::Squad::default();
        for _ in 0..TEAM_TIME_LIMIT {
            bots.command(&arena.frame, &mut inputs);
            arena.step(&inputs);
            if arena.frame.phase == Phase::Finished {
                break;
            }
        }
        assert_eq!(
            arena.frame.objectives.reason,
            Some(EndReason::Captures),
            "{}",
            arena.frame.map().name
        );
        assert_eq!(arena.frame.scores, [1, 0]);
    }
}

#[test]
fn replacing_a_kick_target_never_kicks_the_new_occupant() {
    use crate::arena::Pilot;
    let mut arena = game(Mode::Tdm, 0);
    vote(&mut arena, &[(0, VoteCommand::Kick(2))]);
    assert!(arena.frame.objectives.vote.is_some());
    arena.assign(&Pilot::bot(2)).unwrap();
    arena.assign(&Pilot::human(2, "Next player")).unwrap();
    vote(
        &mut arena,
        &[
            (4, VoteCommand::Yes),
            (6, VoteCommand::Yes),
            (8, VoteCommand::Yes),
        ],
    );
    let player = &arena.frame.players[2];
    assert!(player.connected && !player.kicked);
    assert!(arena.frame.objectives.vote.is_none());
}

#[test]
fn a_new_occupant_cannot_inherit_a_ballot_or_a_voting_cooldown() {
    use crate::arena::Pilot;
    let mut arena = game(Mode::Tdm, 0);
    vote(&mut arena, &[(0, VoteCommand::Map(1))]);
    arena.assign(&Pilot::human(2, "Reserve")).unwrap();
    vote(&mut arena, &[(2, VoteCommand::Yes)]);
    let poll = arena.frame.objectives.vote.unwrap();
    assert_eq!(poll.count(), arena.frame.players.len() as u8);
    assert!(!poll.eligible(2));
    assert_eq!(poll.yes(), 1);
    arena.assign(&Pilot::human(0, "New captain")).unwrap();
    arena.frame.tick = poll.expires_at;
    play(&mut arena, &[], 1);
    assert!(Vote::proposal(&arena.frame, 0, VoteCommand::Map(0)).is_some());
}

#[test]
fn passing_the_charge_cancels_the_plant_and_only_attackers_can_recover_it() {
    let mut arena = game(Mode::Competitive, 2);
    next_phase(&mut arena);
    let bomb = arena.frame.objectives.bomb;
    let id = bomb.carrier.unwrap();
    let teammate = arena
        .frame
        .players
        .iter()
        .find(|p| p.id != id && p.team == bomb.attackers)
        .unwrap()
        .id;
    let defender = arena
        .frame
        .players
        .iter()
        .find(|p| p.team != bomb.attackers)
        .unwrap()
        .id;
    let site = arena.frame.map().sites[0];
    arena.frame.players[id as usize].pos = site;
    let interact = Command {
        interact: true,
        ..Command::default()
    };
    play(&mut arena, &[(id, interact)], 8);
    assert_eq!(arena.frame.objectives.bomb.user, Some(id));
    let give = Command {
        drop_bomb: true,
        aim: site + Point::new(0, 120, 0),
        ..interact
    };
    play(&mut arena, &[(id, give)], 1);
    let dropped = arena.frame.objectives.bomb;
    assert_eq!(dropped.carrier, None);
    assert_eq!(dropped.user, None);
    assert_eq!(dropped.progress, 0);
    assert!(dropped.pos.y > site.y);
    assert!(arena.frame.map().fits(dropped.pos));
    assert!(arena
        .frame
        .events
        .contains(&Event::Objective(ObjectiveEvent::BombDropped {
            player: id
        })));
    let previous = arena.frame.players[defender as usize].pos;
    arena.frame.players[defender as usize].pos = dropped.pos;
    play(&mut arena, &[(defender, interact)], 1);
    assert_eq!(arena.frame.objectives.bomb.carrier, None);
    arena.frame.players[defender as usize].pos = previous;
    arena.frame.players[teammate as usize].pos = dropped.pos;
    play(&mut arena, &[(defender, give)], 1);
    assert_eq!(arena.frame.objectives.bomb.carrier, Some(teammate));
}

#[test]
fn the_charge_stays_on_the_throwers_side_of_a_wall_until_recovered() {
    let mut arena = game(Mode::Competitive, 2);
    next_phase(&mut arena);
    let id = arena.frame.objectives.bomb.carrier.unwrap();
    let map = &*arena.frame.level();
    let player = &mut arena.frame.players[id as usize];
    let against_wall = map.walk(player.pos, map.width, 0);
    player.pos = against_wall;
    let toss = Command {
        drop_bomb: true,
        aim: against_wall + Point::new(220, 0, 0),
        ..Command::default()
    };
    play(&mut arena, &[(id, toss)], 1);
    play(&mut arena, &[], HZ);
    let charge = arena.frame.objectives.bomb;
    assert!(near(map, against_wall, charge.pos, TOUCH_RADIUS));
    assert_eq!(charge.carrier, None);
    play(
        &mut arena,
        &[(
            id,
            Command {
                interact: true,
                ..Command::default()
            },
        )],
        1,
    );
    assert_eq!(arena.frame.objectives.bomb.carrier, Some(id));
    assert_eq!(arena.frame.objectives.bomb.pickup_lock, None);
}
