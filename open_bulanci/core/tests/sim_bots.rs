use bulanci_core::engine::EngineSimulation;
use bulanci_core::{BonusKind, Position, Weapon, DOWN, LEFT, NO_OWNER, RIGHT, UP};

fn covered_target(bot: u8) -> EngineSimulation {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(bot, 1, 600, 100);
    sim.add_obstacle(260, 30, 270, 220);
    sim.set_seed(6592);
    sim
}

#[test]
fn opening_a_round_records_occupants_before_bots_can_react() {
    let mut sim = EngineSimulation::new();
    sim.begin_level_setup(0, 6592);
    sim.add_player(0, 0, 100, 100);
    sim.add_player(125, 1, 600, 100);
    sim.finish_level_setup();
    let seed = sim.state.rng_state;
    sim.tick(&[]);
    let bot = sim.player(125).unwrap();
    assert_eq!(bot.bot.aim_zones[LEFT as usize], 1);
    assert_eq!(bot.bot.active_zone, None);
    assert_eq!(bot.facing_dir, RIGHT);
    assert_eq!(sim.state.rng_state, seed);
    sim.player_mut(0).unwrap().pos.y = 250;
    sim.tick(&[]);
    sim.player_mut(0).unwrap().pos.y = 100;
    sim.tick(&[]);
    assert_eq!(sim.player(125).unwrap().bot.active_zone, Some(LEFT));
}

#[test]
fn respawn_faces_the_rolled_direction_after_retesting_new_aim_zones() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 205);
    sim.add_player(125, 1, 350, 240);
    assert!(sim.hit(125, NO_OWNER, UP));
    sim.set_seed(6592);
    assert!(sim.respawn(125));
    let bot = sim.player(125).unwrap();
    assert_eq!(bot.pos, Position::new(727, 205));
    assert_eq!(bot.bot.active_zone, Some(LEFT));
    assert_eq!(bot.facing_dir, UP);
    assert_eq!(bot.bot.fire_ms, None);
    assert_eq!(bot.bot.movement_interval_ms, 8000);
    assert_eq!(sim.state.rng_state, 0x2760a91e);
    sim.tick(&[]);
    assert_eq!(sim.player(125).unwrap().facing_dir, UP);
}

#[test]
fn opening_a_lane_is_not_another_zone_entry_for_a_stationary_training_bot() {
    let mut sim = covered_target(125);
    sim.tick(&[]);
    let rng = sim.state.rng_state;
    sim.state.obstacles.clear();
    for _ in 0..120 {
        sim.tick(&[]);
    }
    let actor = sim.player(125).unwrap();
    assert_eq!(actor.facing_dir, RIGHT);
    assert_eq!(sim.state.rng_state, rng);
    assert_eq!(sim.state.next_bullet_id, 0);
    sim.player_mut(0).unwrap().pos.y = 250;
    sim.tick(&[]);
    sim.player_mut(0).unwrap().pos.y = 100;
    sim.tick(&[]);
    let actor = sim.player(125).unwrap();
    assert_eq!(actor.facing_dir, LEFT);
    assert_eq!(actor.bot.fire_ms, Some(sim.elapsed_ms() + 1000));
}

#[test]
fn an_occupied_teleport_landing_leaves_no_gap_for_cover_to_block() {
    for (direction, x, y) in [
        (LEFT, 545, 294),
        (RIGHT, 618, 294),
        (UP, 575, 262),
        (DOWN, 575, 324),
    ] {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(125, 1, 600, 300);
        assert!(!sim.teleport(0, x, y, false));
        assert!(sim.teleport(0, x, y, true));
        sim.set_seed(6592);
        sim.tick_with_elapsed(&[], 213);
        let bot = sim.player(125).unwrap();
        assert!(bot.hitbox().overlaps(sim.player(0).unwrap().hitbox()));
        assert_eq!(bot.bot.active_zone, Some(direction));
        assert_eq!(bot.facing_dir, direction);
        assert_eq!(bot.bot.fire_ms, Some(1213));
        sim.tick_with_elapsed(&[], 1000);
        assert!(!sim.player(0).unwrap().is_alive);
        assert_eq!(sim.player(125).unwrap().kills, 1);
    }
}

#[test]
fn roaming_opponents_recheck_occupied_zones_only_on_the_periodic_aim_timer() {
    let mut sim = covered_target(36);
    let p = sim.player_mut(36).unwrap();
    p.weapon = Weapon::MachineGun;
    p.bot.wander_ms = 9000;
    sim.tick(&[]);
    sim.state.obstacles.clear();
    for _ in 1..119 {
        sim.tick(&[]);
    }
    assert_eq!(sim.player(36).unwrap().facing_dir, RIGHT);
    assert_eq!(sim.state.next_bullet_id, 0);
    sim.tick(&[]);
    let p = sim.player(36).unwrap();
    assert_eq!(p.facing_dir, LEFT);
    assert_eq!(p.bot.fire_ms, Some(2200));
    sim.player_mut(0).unwrap().pos = Position::new(100, 200);
    sim.tick(&[]);
    assert!(sim.player(36).unwrap().bot.fire_ms.is_none());
}

#[test]
fn roaming_zone_swaps_dispatch_each_target_in_descending_slot_order() {
    for entering in [0, 1] {
        let mut sim = EngineSimulation::new();
        sim.add_player(1 - entering, 0, 100, 170);
        sim.add_player(entering, 1, 100, 245);
        sim.add_player(36, 2, 600, 200);
        sim.add_obstacle(260, 100, 270, 300);
        sim.tick(&[]);
        let bot = sim.player_mut(36).unwrap();
        assert_eq!(bot.bot.active_zone, Some(LEFT));
        assert_eq!(bot.bot.fire_ms, None);
        bot.facing_dir = DOWN;
        bot.walking = true;
        sim.state.obstacles.clear();
        sim.tick_with_elapsed(&[], 48);
        let bot = sim.player(36).unwrap();
        assert_eq!(bot.pos, Position::new(600, 211));
        assert_eq!(bot.bot.aim_zones[LEFT as usize], 1 << entering);
        if entering == 1 {
            assert_eq!(bot.bot.active_zone, None);
            assert_eq!(bot.bot.fire_ms, None);
            assert_eq!(bot.facing_dir, DOWN);
            assert!(bot.walking);
        } else {
            assert_eq!(bot.bot.active_zone, Some(LEFT));
            assert_eq!(bot.bot.fire_ms, Some(sim.elapsed_ms() + 200));
            assert_eq!(bot.facing_dir, LEFT);
            assert!(!bot.walking);
        }
    }
}

#[test]
fn a_wandering_bot_collects_a_bonus_when_stopping_restores_its_bounds() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 400);
    sim.add_player(36, 1, 400, 200);
    let bot = sim.player_mut(36).unwrap();
    bot.walking = true;
    bot.bot.wander_ms = 1000;
    for _ in 0..49 {
        sim.tick_with_elapsed(&[], 20);
    }
    let bonus = Position::new(581, 229);
    sim.place_bonus(BonusKind::Invulnerability, bonus);
    let bot = sim.player(36).unwrap();
    let before_stop = bot.pos;
    assert_eq!(bot.bounds().y2, bonus.y);
    assert!(bot.hitbox().x2 < bonus.x);
    sim.set_seed(1);
    sim.tick_with_elapsed(&[], 20);
    let bot = sim.player(36).unwrap();
    assert_eq!(bot.pos, before_stop);
    assert!(!bot.walking);
    assert_eq!(bot.bounds().y2, 231);
    assert!(sim.state.bonuses.is_empty());
    assert!(bot.invulnerable);
    assert!(!sim.hit(36, 0, RIGHT));
}

fn walking_opponent() -> EngineSimulation {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 400);
    sim.add_player(36, 1, 400, 200);
    sim.player_mut(36).unwrap().walking = true;
    sim
}

#[test]
fn a_roamer_snaps_to_its_old_axis_before_aiming_at_a_new_target() {
    let mut sim = walking_opponent();
    sim.tick_with_elapsed(&[], 40);
    assert!(sim.teleport(0, 411, 100, false));
    for _ in 0..10 {
        sim.tick_with_elapsed(&[], 20);
    }
    let bot = sim.player(36).unwrap();
    assert_eq!((bot.bounds().x2, bot.bounds().y2), (475, 227));
    sim.place_bonus(BonusKind::Invulnerability, Position::new(474, 229));
    sim.tick_with_elapsed(&[], 20);
    let bot = sim.player(36).unwrap();
    assert_eq!(bot.facing_dir, UP);
    assert!(!bot.walking);
    assert!(bot.invulnerable);
    assert_eq!(bot.bot.fire_ms, Some(460));
    for _ in 0..13 {
        sim.tick_with_elapsed(&[], 20);
    }
    assert!(!sim.player(0).unwrap().is_alive);
    assert_eq!(sim.player(36).unwrap().kills, 1);
}

#[test]
fn only_a_successful_roaming_teleport_stops_and_collects_at_the_source() {
    let mut sim = walking_opponent();
    for _ in 0..12 {
        sim.tick_with_elapsed(&[], 20);
    }
    let bot = sim.player(36).unwrap();
    assert_eq!(bot.pos, Position::new(436, 200));
    assert_eq!(bot.bounds().y2, 227);
    sim.place_bonus(BonusKind::Invulnerability, Position::new(463, 229));
    assert!(!sim.teleport(36, 75, 394, false));
    assert!(sim.player(36).unwrap().walking);
    assert_eq!(sim.state.bonuses.len(), 1);
    assert!(sim.teleport(36, 120, 120, false));
    let bot = sim.player(36).unwrap();
    assert!(!bot.walking);
    assert_eq!(bot.bounds().y2, 231);
    assert!(bot.invulnerable);
    assert!(sim.state.bonuses.is_empty());
    assert!(!sim.hit(36, 0, RIGHT));
    sim.tick_with_elapsed(&[], 213);
    let bot = sim.player(36).unwrap();
    assert_eq!(bot.hitbox().origin(), Position::new(120, 120));
    assert!(bot.invulnerable);
}

#[test]
fn a_blocked_walk_posts_a_turn_for_the_following_poll() {
    let mut sim = EngineSimulation::new();
    sim.add_player(36, 1, 774, 100);
    sim.player_mut(36).unwrap().walking = true;
    sim.set_seed(6592);
    sim.tick_with_elapsed(&[], 48);
    let actor = sim.player(36).unwrap();
    assert_eq!(actor.hitbox().x2, 800);
    assert_eq!(actor.facing_dir, RIGHT);
    assert_eq!(sim.state.rng_state, 6592);
    sim.tick(&[]);
    let actor = sim.player(36).unwrap();
    assert_eq!(actor.facing_dir, UP);
    assert_eq!(actor.walk_frame, 0);
    assert_eq!(sim.state.rng_state, 0x419e763a);
}

#[test]
fn a_busy_training_bot_skips_its_periodic_teleport_attempt() {
    let mut sim = EngineSimulation::new();
    sim.add_player(125, 1, 500, 300);
    let period = sim.player(125).unwrap().bot.teleport_ms;
    sim.player_mut(125).unwrap().bot.teleport_ms = 80;
    sim.set_seed(6592);
    sim.fire_bullet(125);
    for _ in 0..15 {
        sim.tick(&[]);
    }
    let actor = sim.player(125).unwrap();
    assert!(actor.firing_since_ms.is_none());
    assert!(sim.state.teleports.is_empty());
    assert_eq!(actor.bot.teleport_ms, 80 + period);
}

#[test]
fn death_turn_ends_a_training_shot_before_respawn_rolls() {
    let mut firing = EngineSimulation::new();
    firing.add_player(125, 1, 200, 200);
    firing.set_seed(1);
    let mut idle = firing.clone();
    assert!(idle.rand_range(0, 99) < 40);
    firing.fire_bullet(125);
    for sim in [&mut idle, &mut firing] {
        assert!(sim.hit(125, NO_OWNER, DOWN));
        let bot = sim.player(125).unwrap();
        assert_eq!(bot.facing_dir, UP);
        assert!(bot.firing_since_ms.is_none());
        assert!(sim.state.teleports.is_empty());
    }
    assert_eq!(firing.state.rng_state, idle.state.rng_state);
    for sim in [&mut idle, &mut firing] {
        let end = sim.player(125).unwrap().respawn_ms.unwrap();
        sim.tick_with_elapsed(&[], end as u32);
        sim.tick(&[]);
        assert!(sim.player(125).unwrap().is_alive);
    }
    let actual = firing.player(125).unwrap();
    let expected = idle.player(125).unwrap();
    assert_eq!(actual.pos, expected.pos);
    assert_eq!(actual.weapon, expected.weapon);
    assert_eq!(actual.facing_dir, expected.facing_dir);
    assert_eq!(actual.bot.teleport_ms, expected.bot.teleport_ms);
    assert_eq!(firing.state.rng_state, idle.state.rng_state);
}

#[test]
fn an_unchanged_or_teleporting_death_pose_keeps_the_weapon_clock() {
    for teleporting in [false, true] {
        let mut sim = EngineSimulation::new();
        sim.add_player(125, 1, 200, 200);
        if teleporting {
            assert!(sim.teleport(125, 550, 100, false));
        }
        sim.set_seed(1);
        sim.fire_bullet(125);
        assert!(sim.hit(125, NO_OWNER, if teleporting { UP } else { LEFT }));
        assert_eq!(sim.player(125).unwrap().facing_dir, RIGHT);
        let pistol = Weapon::Pistol;
        let end = pistol.frame_ms() * u64::from(pistol.last_frame());
        sim.tick_with_elapsed(&[], (end - 1) as u32);
        assert!(sim.player(125).unwrap().firing_since_ms.is_some());
        assert_eq!(sim.state.rng_state, 1);
        sim.tick_with_elapsed(&[], 1);
        assert!(sim.player(125).unwrap().firing_since_ms.is_none());
        assert_ne!(sim.state.rng_state, 1);
        assert!(sim.state.teleports.is_empty());
    }
}

#[test]
fn a_roamers_interrupted_shot_rolls_a_wander_without_moving_the_corpse() {
    for id in [32, 36] {
        let mut sim = EngineSimulation::new();
        sim.add_player(id, 1, 200, 200);
        sim.set_seed(1);
        let mut expected = sim.clone();
        expected.rand_range(0, 12);
        expected.rand_range(0, 3);
        sim.fire_bullet(id);
        assert!(sim.hit(id, NO_OWNER, UP));
        let actor = sim.player(id).unwrap();
        assert!(!actor.is_alive);
        assert!(!actor.walking);
        assert_eq!(actor.facing_dir, UP);
        assert_eq!(sim.state.rng_state, expected.state.rng_state);
        let corpse = sim.state.deaths[0].pos;
        sim.tick_with_elapsed(&[], 100);
        assert_eq!(sim.state.deaths[0].pos, corpse);
        assert_eq!(sim.state.rng_state, expected.state.rng_state);
    }
}

#[test]
fn a_death_turn_cancels_the_pending_reaction_but_keeps_the_occupied_zone() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(125, 1, 600, 100);
    sim.set_seed(6592);
    sim.tick_with_elapsed(&[], 20);
    assert_eq!(sim.player(125).unwrap().bot.fire_ms, Some(1020));
    assert!(sim.hit(125, NO_OWNER, UP));
    let bot = &sim.player(125).unwrap().bot;
    assert_eq!(bot.active_zone, Some(LEFT));
    assert_eq!(bot.fire_ms, None);
    assert_eq!(bot.target_dir, None);
}

#[test]
fn a_training_bot_cannot_carry_an_expired_shot_through_a_same_lane_respawn() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(125, 1, 600, 100);
    sim.set_seed(6592);
    sim.tick_with_elapsed(&[], 20);
    assert_eq!(sim.player(125).unwrap().bot.fire_ms, Some(1020));
    assert!(sim.hit(125, NO_OWNER, LEFT));
    let respawn = sim.player(125).unwrap().respawn_ms.unwrap();
    while sim.elapsed_ms() < respawn {
        sim.tick_with_elapsed(&[], 20);
    }
    assert_eq!(sim.state.next_bullet_id, 0);
    sim.set_seed(67);
    sim.tick_with_elapsed(&[], 20);
    let bot = sim.player(125).unwrap();
    assert!(bot.is_alive);
    assert_eq!(bot.pos, Position::new(232, 89));
    assert_eq!(bot.facing_dir, LEFT);
    assert_eq!(bot.bot.active_zone, Some(LEFT));
    assert!(bot.firing_since_ms.is_none());
    assert_eq!(sim.state.next_bullet_id, 0);
    sim.player_mut(0).unwrap().pos.y = 220;
    sim.tick_with_elapsed(&[], 20);
    sim.set_seed(6592);
    sim.player_mut(0).unwrap().pos.y = 100;
    sim.tick_with_elapsed(&[], 20);
    assert_eq!(
        sim.player(125).unwrap().bot.fire_ms,
        Some(sim.elapsed_ms() + 1000)
    );
    sim.tick_with_elapsed(&[], 1000);
    assert_eq!(sim.state.next_bullet_id, 1);
}

#[test]
fn hidden_roaming_opponents_aim_on_the_timer_but_cannot_fire() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(36, 1, 600, 100);
    sim.player_mut(36).unwrap().bot.wander_ms = 9000;
    assert!(sim.hit(36, NO_OWNER, RIGHT));
    sim.tick_with_elapsed(&[], 1999);
    let bot = sim.player(36).unwrap();
    assert_eq!(bot.bot.aim_zones[LEFT as usize], 1);
    assert_eq!(bot.bot.active_zone, None);
    assert_eq!(bot.facing_dir, RIGHT);
    assert_eq!(bot.bot.fire_ms, None);
    sim.tick_with_elapsed(&[], 1);
    let bot = sim.player(36).unwrap();
    assert_eq!(bot.facing_dir, LEFT);
    assert_eq!(bot.bot.fire_ms, Some(2200));
    sim.tick_with_elapsed(&[], 200);
    let bot = sim.player(36).unwrap();
    assert!(!bot.is_alive);
    assert_eq!(bot.bot.fire_ms, None);
    assert_eq!(sim.state.next_bullet_id, 0);
}

#[test]
fn hidden_vampires_keep_wander_timers_running_without_moving() {
    let mut sim = EngineSimulation::new();
    sim.add_player(33, 1, 400, 200);
    let p = sim.player_mut(33).unwrap();
    p.is_alive = false;
    p.bot.wander_ms = 16;
    sim.set_seed(6592);
    sim.tick(&[]);
    let p = sim.player(33).unwrap();
    assert!(!p.walking);
    assert_eq!(p.pos, Position::new(400, 200));
    assert_eq!(p.bot.wander_ms, 5016);
    assert_eq!(p.bot.aim_ms, 2016);
    assert_eq!(sim.state.rng_state, 0xb560a415);
}

#[test]
fn roaming_respawn_rolls_before_placement_but_keeps_weapon_and_timer() {
    for id in [32, 36] {
        let mut sim = EngineSimulation::new();
        sim.add_player(id, 1, 350, 240);
        sim.player_mut(id).unwrap().weapon = Weapon::MachineGun;
        let timer = sim.player(id).unwrap().bot.wander_ms;
        assert!(sim.hit(id, NO_OWNER, UP));
        sim.set_seed(6592);
        assert!(sim.respawn(id));
        let p = sim.player(id).unwrap();
        assert_eq!(p.weapon, Weapon::MachineGun);
        assert_eq!(p.pos, Position::new(727, 205));
        assert_eq!(p.bot.wander_ms, timer);
        assert_eq!(sim.state.rng_state, 0x77d94684);
    }
}
