use bulanci_core::engine::EngineSimulation;
use bulanci_core::{Position, Weapon, LEFT, RIGHT};

fn covered_target(bot: u8) -> EngineSimulation {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(bot, 1, 600, 100);
    sim.add_obstacle(260, 30, 270, 220);
    sim.set_seed(6592);
    sim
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
