use bulanci_core::engine::{EngineSimulation, TICK_RATE};
use bulanci_core::{
    BonusKind, FrameInputs, GameEvent, Position, RoundMode, RoundRules, Weapon, DOWN, LEFT, RIGHT,
    UP,
};

fn game(mode: RoundMode, limit: u32) -> EngineSimulation {
    let mut s = EngineSimulation::new();
    s.add_player(0, 0, 100, 100);
    s.add_player(1, 1, 700, 400);
    s.start_round(
        RoundRules {
            mode,
            limit,
            ..Default::default()
        },
        45,
    );
    s
}
fn steps(s: &mut EngineSimulation, n: u64) {
    for _ in 0..n {
        s.tick(&[]);
    }
}

#[test]
fn each_player_keeps_the_match_paused_until_the_last_slot_resumes() {
    let mut sim = game(RoundMode::TimeLimit, 90);
    for mask in [1, 3, 2] {
        sim.set_paused_slots(mask);
        sim.tick(&[]);
        assert_eq!(sim.state.tick, 0);
        assert!(sim.state.round.paused);
        assert_eq!(sim.state.round.paused_slots, mask);
        sim.validate().unwrap();
    }
    let bytes = postcard::to_allocvec(&sim).unwrap();
    let mut resumed: EngineSimulation = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(resumed, sim);
    resumed.set_paused_slots(0);
    resumed.tick(&[]);
    assert_eq!(resumed.state.tick, 1);
    assert!(!resumed.state.round.paused);
    sim.set_paused(false);
    assert_eq!(sim.state.round.paused_slots, 0);
}

#[test]
fn clock_supports_recorded_frame_intervals_without_losing_fixed_tick_precision() {
    let mut fixed = game(RoundMode::TimeLimit, 2);
    let mut recorded = fixed.clone();
    steps(&mut fixed, 60);
    for _ in 0..50 {
        recorded.tick_with_elapsed(&[], 20);
    }
    assert_eq!(fixed.elapsed_ms(), 1000);
    assert_eq!(fixed.elapsed_ms(), recorded.elapsed_ms());
    assert_eq!(fixed.state.round, recorded.state.round);
    recorded.set_paused(true);
    recorded.tick_with_elapsed(&[], 1500);
    assert_eq!(recorded.elapsed_ms(), 1000);
    recorded.set_paused(false);
    recorded.tick_with_elapsed(&[], 999);
    assert!(!recorded.state.round.finished);
    recorded.tick_with_elapsed(&[], 1);
    assert!(recorded.state.round.finished);
}

#[test]
fn a_shot_in_flight_at_timeout_breaks_the_tie_in_the_closing_arena() {
    let mut sim = game(RoundMode::TimeLimit, 1);
    sim.tick_with_elapsed(&[], 983);
    sim.spawn_shot(600, 400, RIGHT, 0, 1);
    sim.tick_with_elapsed(&[], 17);
    assert!(sim.state.round.finished);
    assert_eq!(sim.state.round.winner, None);
    let mut closing = sim.closing_animation();
    steps(&mut closing, 10);
    assert_eq!(closing.state.round.winner, Some(0));
    assert_eq!(closing.player(0).unwrap().kills_by_victim, [0, 1, 0, 0]);
    assert_eq!(closing.player(0).unwrap().score, 1);
    assert_eq!(closing.player(1).unwrap().score, -1);
    assert_eq!(sim.player(0).unwrap().kills, 0);
    assert!(sim.player(1).unwrap().is_alive);
}

#[test]
fn closing_ignores_press_and_release_edges_but_keeps_walk_timers_running() {
    let mut sim = game(RoundMode::TimeLimit, 90);
    let right = [Some(FrameInputs {
        right: true,
        ..Default::default()
    })];
    sim.tick(&right);
    sim.end_round();
    let mut released = sim.closing_animation();
    let mut pressed = released.clone();
    let mut held = released.clone();
    let left_and_fire = [Some(FrameInputs {
        left: true,
        shoot: true,
        ..Default::default()
    })];
    for _ in 0..10 {
        released.tick(&[]);
        pressed.tick(&left_and_fire);
        held.tick(&right);
    }
    assert_eq!(released, held);
    assert_eq!(pressed, held);
    assert!(held.player(0).unwrap().pos.x > 100);
    assert_eq!(held.state.next_bullet_id, 0);
}

#[test]
fn a_new_round_restores_keyboard_polling_and_stops_at_timeout() {
    let mut previous = game(RoundMode::TimeLimit, 1);
    previous.end_round();
    for reset in [false, true] {
        let mut sim = previous.closing_animation();
        if reset {
            sim.reset();
            assert_eq!(sim, EngineSimulation::new());
            sim.add_player(0, 0, 100, 100);
            sim.add_player(1, 1, 700, 400);
        }
        sim.start_round(previous.state.round.rules, 45);
        assert_eq!(sim, game(RoundMode::TimeLimit, 1));
        sim.tick(&[Some(FrameInputs {
            shoot: true,
            ..Default::default()
        })]);
        assert_eq!(sim.state.next_bullet_id, 1);
        steps(&mut sim, TICK_RATE - 1);
        assert!(sim.state.round.finished);
        sim.tick(&[]);
        assert_eq!(sim.elapsed_ms(), 1000);
    }
}

#[test]
fn training_rematch_recreates_bot_placements_colors_and_timers_from_the_new_seed() {
    let mut lobby = EngineSimulation::new();
    lobby.add_player(0, 3, 300, 150);
    let mut rematch = lobby.clone();
    rematch.start_round(RoundRules::training(), 7240);
    assert!(rematch.hit(125, 0, RIGHT));
    rematch.end_round();
    lobby.start_round(RoundRules::training(), 6592);
    rematch.start_round(RoundRules::training(), 6592);
    assert_eq!(rematch.state.rng_state, lobby.state.rng_state);
    assert_eq!(rematch, lobby);
}

#[test]
fn death_limit_rematch_discards_eliminations_and_the_previous_scripted_arena() {
    let mut sim = game(RoundMode::DeathLimit, 1);
    sim.add_vampires();
    sim.add_opponent(3, 2, 100, -1).unwrap();
    sim.set_script_obstacle(1, 21, Some(Position::new(390, 240).rect(40, 50)), false);
    sim.pending_spawn_points.push(Position::new(200, 200));
    sim.add_timer(19, 2, 0);
    assert!(sim.hit(0, 1, LEFT));
    assert!(sim.hit(1, 0, RIGHT));
    sim.tick(&[]);
    assert_eq!(sim.state.round.elimination_order, [0, 1]);
    assert_eq!(sim.state.round.winner, Some(1));
    sim.start_round(sim.state.round.rules, 45);
    assert!(sim.tick(&[]).is_empty());
    let mut fresh = game(RoundMode::DeathLimit, 1);
    fresh.tick(&[]);
    assert_eq!(sim, fresh);
}

#[test]
fn closing_disarms_the_bonus_keyboard_but_keeps_timed_effects_running() {
    let mut sim = game(RoundMode::TimeLimit, 20);
    sim.give_bonus(0, BonusKind::Invulnerability);
    sim.tick_with_elapsed(&[], 19800);
    for key in [0, 3, 3, 1] {
        assert!(sim.press_bonus_key(0, key));
    }
    sim.end_round();
    let mut closing = sim.closing_animation();
    steps(&mut closing, 30);
    let player = closing.player(0).unwrap();
    assert!(!player.invisible);
    assert!(!player.invulnerable);
    assert!(sim.player(0).unwrap().invulnerable);
    closing.validate().unwrap();
}

#[test]
fn exitus_keeps_the_arena_respawn_timer_during_closing() {
    let mut sim = game(RoundMode::TimeLimit, 90);
    sim.state.level_id = 0x10144;
    sim.tick_with_elapsed(&[], 6800);
    sim.add_vampires();
    assert!(sim.hit(32, 0, RIGHT));
    sim.end_round();
    let mut closing = sim.closing_animation();
    closing.tick_with_elapsed(&[], 200);
    assert!(!closing.player(32).unwrap().is_alive);
    closing.tick(&[]);
    assert!(closing.player(32).unwrap().is_alive);
    assert!(!sim.player(32).unwrap().is_alive);
}

#[test]
fn exitus_extra_vampire_finishes_its_own_interrupted_death() {
    for interrupted in [false, true] {
        let mut sim = game(RoundMode::TimeLimit, 90);
        sim.state.level_id = 0x10144;
        sim.tick_with_elapsed(&[], 6800);
        sim.add_player(32, 7, 200, 150);
        sim.add_player(33, 7, 560, 150);
        assert!(sim.hit(32, 0, RIGHT));
        if interrupted {
            assert!(sim.hit(33, 1, LEFT));
        } else {
            sim.player_mut(33).unwrap().is_alive = false;
        }
        sim.tick_with_elapsed(&[], 200);
        sim.pending_spawn_points = [600, 500, 400, 300].map(|x| Position::new(x, 250)).to_vec();
        sim.set_seed(45);
        sim.tick(&[]);
        let spawns: Vec<_> = sim
            .state
            .events
            .iter()
            .filter_map(|event| match event {
                GameEvent::Respawn { player } => Some(*player),
                _ => None,
            })
            .collect();
        let expected = [32, 33, 32, 33];
        assert_eq!(spawns.as_slice(), &expected[..3 + usize::from(interrupted)]);
        assert!(sim.state.deaths.is_empty());
        assert_eq!(sim.player(32).unwrap().pos, Position::new(500, 250));
        let extra = sim.player(33).unwrap();
        assert!(extra.is_alive);
        let extra_x = if interrupted { 600 } else { 400 };
        assert_eq!(extra.pos, Position::new(extra_x, 250));
        assert_eq!(extra.deaths, i32::from(interrupted));
        assert_eq!(sim.player(1).unwrap().kills, extra.deaths);
        steps(&mut sim, 6);
        assert_eq!(sim.player(33).unwrap().opacity, 10);
    }
}

#[test]
fn raw_kills_and_ranking_follow_the_round_mode() {
    for mode in [
        RoundMode::ScoreLimit,
        RoundMode::TimeLimit,
        RoundMode::DeathLimit,
    ] {
        let mut sim = game(mode, 1);
        assert!(sim.hit(1, 0, RIGHT));
        assert!(!sim.hit(1, 0, LEFT));
        assert_eq!(sim.player(0).unwrap().kills_by_victim, [0, 1, 0, 0]);
        assert_eq!(sim.player(0).unwrap().kills, 1);
        assert_eq!(sim.player(1).unwrap().deaths, 1);
        assert_eq!(
            sim.player(1).unwrap().score,
            if mode == RoundMode::TimeLimit { -1 } else { 0 }
        );
        sim.tick(&[]);
        if mode == RoundMode::TimeLimit {
            assert!(!sim.state.round.finished);
            steps(&mut sim, 59);
        }
        assert!(sim.state.round.finished);
        assert_eq!(sim.state.round.winner, Some(0));
        if mode == RoundMode::DeathLimit {
            assert_eq!(sim.state.round.elimination_order, [1]);
            assert!(!sim.respawn(1));
        }
    }
}

#[test]
fn reciprocal_kills_share_first_place_in_podium_order() {
    for mode in [RoundMode::ScoreLimit, RoundMode::TimeLimit] {
        let mut sim = game(mode, 1);
        assert!(sim.hit(0, 1, LEFT));
        assert!(sim.hit(1, 0, RIGHT));
        assert!(!sim.hit(0, 1, LEFT));
        sim.tick_with_elapsed(&[], 1000);
        assert!(sim.state.round.finished);
        assert_eq!(sim.state.round.winner, None);
        assert_eq!(sim.player(0).unwrap().kills_by_victim, [0, 1, 0, 0]);
        assert_eq!(sim.player(1).unwrap().kills_by_victim, [1, 0, 0, 0]);
        let score = i32::from(mode == RoundMode::ScoreLimit);
        let rows: Vec<_> = sim.standings().iter().map(|p| (p.id, p.score)).collect();
        assert_eq!(rows, [(1, score), (0, score)]);
    }
}

#[test]
fn self_kills_and_vampire_kills_use_distinct_tallies() {
    let mut sim = game(RoundMode::TimeLimit, 1);
    sim.add_vampires();
    assert!(sim.hit(0, 0, UP));
    assert!(sim.hit(32, 1, LEFT));
    assert!(sim.hit(1, 32, RIGHT));
    sim.tick_with_elapsed(&[], 1000);
    assert_eq!(sim.player(0).unwrap().kills_by_victim, [1, 0, 0, 0]);
    assert_eq!(sim.player(1).unwrap().kills_by_victim, [0; 4]);
    assert_eq!(sim.player(32).unwrap().kills_by_victim, [0, 1, 0, 0]);
    let rows: Vec<_> = sim
        .standings()
        .iter()
        .map(|p| (p.id, p.kills, p.deaths, p.score))
        .collect();
    assert_eq!(rows, [(1, 1, 1, 0), (0, 1, 1, 0)]);
    assert_eq!(sim.state.round.winner, None);
}

#[test]
fn death_limit_ranks_same_tick_eliminations_without_changing_lives() {
    let mut sim = game(RoundMode::DeathLimit, 1);
    sim.add_player(2, 2, 400, 200);
    for id in [1, 0, 2] {
        assert!(sim.hit(id, 0, UP));
    }
    sim.tick(&[]);
    let results = sim
        .standings()
        .iter()
        .map(|p| (p.id, p.score, sim.state.round.ranking_score(p)))
        .collect::<Vec<_>>();
    assert_eq!(results, [(2, 0, -2), (0, 0, -3), (1, 0, -4)]);
    assert_eq!(sim.state.round.winner, Some(2));
}

#[test]
fn losing_a_target_frees_the_lane_before_another_player_teleports_in() {
    for departure in [false, true] {
        let mut sim = game(RoundMode::TimeLimit, 90);
        sim.add_player(36, 2, 600, 100);
        sim.tick_with_elapsed(&[], 20);
        let aim = &sim.player(36).unwrap().bot;
        assert_eq!(aim.active_zone, Some(LEFT));
        assert_eq!(aim.aim_zones[LEFT as usize], 1);
        assert_eq!(aim.fire_ms, Some(220));
        if departure {
            sim.remove_player(0);
        } else {
            assert!(sim.hit(0, 1, RIGHT));
        }
        let aim = &sim.player(36).unwrap().bot;
        assert_eq!(aim.aim_zones[LEFT as usize], 0);
        assert_eq!(aim.active_zone, None);
        assert_eq!(aim.target_dir, None);
        assert_eq!(aim.fire_ms, None);
        assert!(sim.teleport(1, 260, 94, false));
        sim.tick_with_elapsed(&[], 213);
        let aim = &sim.player(36).unwrap().bot;
        assert_eq!(aim.aim_zones[LEFT as usize], 2);
        assert_eq!(aim.active_zone, Some(LEFT));
        assert_eq!(aim.fire_ms, Some(433));
        assert!(sim.state.bullets.is_empty());
        sim.tick_with_elapsed(&[], 200);
        assert_eq!(sim.state.bullets[0].owner_id, 36);
        steps(&mut sim, 24);
        assert!(!sim.player(1).unwrap().is_alive);
        assert_eq!(sim.player(36).unwrap().kills_by_victim, [0, 1, 0, 0]);
        sim.validate().unwrap();
    }
}

#[test]
fn dead_actor_blocks_briefly_and_respawns_when_the_animation_ends() {
    let mut sim = game(RoundMode::TimeLimit, 90);
    assert!(sim.hit(1, 0, DOWN));
    let death = sim.state.deaths[0];
    assert_eq!(death.track, 0x1012d);
    assert_eq!(death.duration_ms, 2975);
    assert_eq!(death.collision_end_frame, 27);
    steps(&mut sim, 137);
    assert!(sim.state.deaths[0].collision.is_some());
    sim.tick(&[]);
    assert!(sim.state.deaths[0].collision.is_none());
    steps(&mut sim, 40);
    assert!(!sim.player(1).unwrap().is_alive);
    sim.tick(&[]);
    assert!(sim.state.deaths.is_empty());
    assert!(!sim.player(1).unwrap().is_alive);
    sim.tick(&[]);
    assert!(sim.player(1).unwrap().is_alive);
    assert!(sim.state.events.contains(&GameEvent::Respawn { player: 1 }));
}

#[test]
fn shield_and_multi_hit_opponents_credit_only_lethal_hits() {
    let mut sim = game(RoundMode::TimeLimit, 180);
    let enemy = sim.add_opponent(3, 3, 400, 4).unwrap();
    let ai = sim.player(enemy).unwrap();
    assert_eq!(
        (ai.id, ai.color, ai.speed_percent, ai.weapon),
        (36, 3, 200, Weapon::MachineGun)
    );
    sim.give_bonus(enemy, BonusKind::Invulnerability);
    assert!(!sim.hit(enemy, 0, UP));
    assert_eq!(sim.player(enemy).unwrap().hits_remaining, 3);
    sim.player_mut(enemy).unwrap().invulnerable = false;
    assert!(!sim.hit(enemy, 0, UP));
    assert!(!sim.hit(enemy, 0, UP));
    assert!(sim.hit(enemy, 0, UP));
    assert_eq!(sim.player(0).unwrap().kills, 1);
    assert_eq!(sim.player(0).unwrap().kills_by_victim, [0; 4]);
    assert!(sim.respawn(enemy));
    assert_eq!(sim.player(enemy).unwrap().hits_remaining, 3);
}

#[test]
fn pause_freezes_timers_and_repeated_bonuses_refresh_their_duration() {
    let mut sim = game(RoundMode::TimeLimit, 120);
    sim.give_bonus(0, BonusKind::Invisibility);
    sim.give_bonus(0, BonusKind::UnlimitedAmmo);
    sim.give_bonus(0, BonusKind::Time);
    sim.fire_bullet(0);
    assert_eq!(sim.player(0).unwrap().ammo[0], 5);
    assert_eq!(sim.state.round.remaining_seconds, 135);
    steps(&mut sim, 60);
    sim.give_bonus(0, BonusKind::Invisibility);
    sim.add_timer(19, 1, 0);
    sim.set_paused(true);
    steps(&mut sim, 600);
    assert_eq!(sim.state.tick, 60);
    sim.set_paused(false);
    assert_eq!(sim.tick(&[]), [19]);
    steps(&mut sim, 1139);
    assert!(sim.player(0).unwrap().invisible);
    assert!(!sim.player(0).unwrap().unlimited_ammo);
    steps(&mut sim, 60);
    assert!(!sim.player(0).unwrap().invisible);
    assert_eq!(sim.state.round.remaining_seconds, 114);
}

#[test]
fn training_and_vampire_slots_follow_distinct_rules() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 300, 150);
    sim.start_round(RoundRules::training(), 123);
    assert_eq!(sim.state.round.remaining_seconds, 150);
    for id in 125..=127 {
        let bot = sim.player(id).unwrap();
        assert!(bot.unlimited_ammo);
        assert!((5000..=15000).contains(&bot.bot.teleport_ms));
        assert_eq!(bot.bot.wander_ms, 0);
    }
    sim.give_bonus(125, BonusKind::Time);
    assert_eq!(sim.state.round.remaining_seconds, 135);
    sim.add_vampires();
    assert_eq!(
        sim.state
            .players
            .iter()
            .filter(|p| p.is_vampire() && p.is_alive)
            .count(),
        1
    );
    let vampire = sim.player(32).unwrap();
    assert_eq!(
        (vampire.speed_percent, vampire.color, vampire.weapon),
        (40, 7, Weapon::MachineGun)
    );
    assert!(sim.hit(32, 0, LEFT));
    assert_eq!(sim.state.deaths[0].track, 0x100cf);
    assert_eq!(sim.state.deaths[1].track, 0x100da);
    assert!(sim.respawn(32));
    assert_eq!(sim.player(32).unwrap().opacity, 0);
    steps(&mut sim, 6);
    assert_eq!(sim.player(32).unwrap().opacity, 10);
}

#[test]
fn touching_hitboxes_still_intersect_the_corresponding_aim_zone() {
    for (x, y, dir) in [
        (249, 200, LEFT),
        (351, 200, RIGHT),
        (300, 163, UP),
        (300, 237, DOWN),
    ] {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, x, y);
        sim.add_player(125, 1, 300, 200);
        sim.set_seed(6592);
        sim.tick(&[]);
        let bot = sim.player(125).unwrap();
        assert_eq!(bot.bot.target_dir, Some(dir));
        assert_eq!(bot.facing_dir, dir);
    }
}

#[test]
fn scripted_weapon_and_color_rolls_precede_placement_and_timer_activation() {
    for (requested_color, actual_color) in [(-1, 4), (1, 1)] {
        let mut sim = EngineSimulation::new();
        sim.begin_level_setup(31, 6592);
        let first = sim.add_opponent(requested_color, 2, 100, -1).unwrap();
        let second = sim.add_opponent(3, 2, 100, Weapon::Pistol as i32).unwrap();
        let p = sim.player(first).unwrap();
        assert_eq!(p.color, actual_color);
        assert_eq!(p.weapon, Weapon::MachineGun);
        assert_eq!(p.pos, Position::new(727, 205));
        assert_eq!(p.facing_dir, RIGHT);
        assert_eq!(p.bot.wander_ms, 0);
        let p = sim.player(second).unwrap();
        assert_eq!(p.pos, Position::new(99, 194));
        assert_eq!(p.facing_dir, DOWN);
        sim.prepare_level_start(false);
        sim.finish_level_setup();
        assert_eq!(sim.state.round.cursor_track, 0);
        assert_eq!(sim.player(first).unwrap().bot.wander_ms, 8000);
        assert_eq!(sim.player(second).unwrap().bot.wander_ms, 5000);
        let after_setup = sim.clone();
        sim.finish_level_setup();
        assert_eq!(sim, after_setup);
        sim.begin_level_setup(32, 12);
        assert!(sim.state.players.is_empty());
        assert!(sim.validate().is_err());
        sim.reset();
        sim.validate().unwrap();
        sim.add_player(125, 1, 200, 200);
        assert!(sim.player(125).unwrap().bot.teleport_ms >= 5000);
    }
}

#[test]
fn training_bot_waits_for_a_visible_clear_line_of_fire() {
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 100, 100);
    sim.add_player(125, 1, 600, 100);
    sim.add_obstacle(260, 30, 270, 220);
    steps(&mut sim, 120);
    assert!(sim.player(125).unwrap().bot.target_dir.is_none());
    sim.state.obstacles.clear();
    sim.give_bonus(0, BonusKind::Invisibility);
    steps(&mut sim, 60);
    assert!(sim.player(125).unwrap().bot.target_dir.is_none());
    sim.player_mut(0).unwrap().invisible = false;
    steps(&mut sim, 92);
    assert_eq!(sim.player(125).unwrap().facing_dir, LEFT);
    assert!(sim.state.next_bullet_id >= 1);
}

#[test]
fn long_match_survives_snapshot_restore_and_replays_identically() {
    let mut sim = game(RoundMode::TimeLimit, 300);
    sim.add_obstacle(316, 190, 396, 270);
    sim.add_opponent(2, 2, 70, -1);
    sim.add_opponent(3, 4, 125, 4);
    sim.place_mine(412, 385);
    sim.give_weapon(1, Weapon::RocketLauncher);
    let mut replay = sim.clone();
    for frame in 0..(300 * TICK_RATE) {
        let input = |phase: u64| FrameInputs {
            left: phase % 400 < 100,
            right: phase % 400 >= 200 && phase % 400 < 300,
            up: phase % 400 >= 100 && phase % 400 < 200,
            down: phase % 400 >= 300,
            shoot: phase.is_multiple_of(19),
            next_weapon: phase.is_multiple_of(133),
        };
        let inputs = [Some(input(frame)), Some(input(frame + 221))];
        sim.tick(&inputs);
        replay.tick(&inputs);
        assert_eq!(sim, replay, "tick {frame}");
        if frame % 311 == 0 {
            sim.validate().unwrap();
            let bytes = postcard::to_allocvec(&sim).unwrap();
            replay = postcard::from_bytes(&bytes).unwrap();
        }
    }
    assert!(sim.state.round.finished);
    assert_eq!(sim.state.tick, 18000);
    assert_eq!(sim.state.round.remaining_seconds, 0);
    assert!(sim.state.next_bullet_id > 20);
    assert!(sim.state.players.iter().any(|p| p.deaths > 0));
    assert!(sim
        .state
        .players
        .iter()
        .all(|p| p.pos != Position::default()));
}
