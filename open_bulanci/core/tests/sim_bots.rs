use bulanci_core::engine::EngineSimulation;
use bulanci_core::{Position, Weapon, DOWN, LEFT, NO_OWNER, RIGHT, UP};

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
