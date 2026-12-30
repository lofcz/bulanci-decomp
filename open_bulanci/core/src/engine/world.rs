use super::{EngineSimulation, SimTunables, MAX_ACTORS};
use crate::{
    Bonus, GameEvent, MapObstacle, Player, Position, RoundMode, RoundRules, RoundState, SceneOrder,
    ScriptObstacle, Timer, Weapon, WeaponMode, WorldState, RIGHT,
};

impl RoundState {
    pub(super) const VAMPIRE_INTERVAL_MS: u64 = 7_000;

    pub fn ranking_score(&self, player: &Player) -> i32 {
        if self.rules.mode == RoundMode::DeathLimit && player.score == 0 {
            if let Some(order) = self
                .elimination_order
                .iter()
                .position(|&id| id == player.id)
            {
                return order as i32 - 4;
            }
        }
        player.score
    }
}

impl EngineSimulation {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_tunables(tunables: SimTunables) -> Self {
        Self {
            tunables,
            ..Self::default()
        }
    }

    pub fn set_tunables(&mut self, tunables: SimTunables) {
        self.tunables = tunables;
    }

    pub fn reset(&mut self) {
        self.clear_round_runtime();
        self.state = WorldState::default();
        self.pending_spawn_points.clear();
    }

    fn clear_round_runtime(&mut self) {
        self.timers = Default::default();
        self.bonus_keys = Default::default();
        self.depth_sequence = 0;
        self.posted.clear();
        self.clock_ms = 0;
        self.preparing_level = false;
        self.animating_round_end = false;
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.clock_ms
    }

    pub(crate) fn next_depth_order(&mut self) -> i64 {
        self.depth_sequence = self.depth_sequence.saturating_add(1);
        self.depth_sequence
    }

    pub(crate) fn moved_depth_order(&mut self, order: i64, old: i32, new: i32) -> i64 {
        match new.cmp(&old) {
            std::cmp::Ordering::Greater => -self.next_depth_order(),
            std::cmp::Ordering::Less => self.next_depth_order(),
            std::cmp::Ordering::Equal => order,
        }
    }

    pub fn set_seed(&mut self, seed: u32) {
        self.state.rng_state = seed;
    }

    pub fn rand_range(&mut self, low: i32, high: i32) -> i32 {
        self.state.rng_state = self
            .state
            .rng_state
            .wrapping_mul(214013)
            .wrapping_add(2531011);
        let sample = ((self.state.rng_state >> 16) & 32767) as i32;
        let count = high.wrapping_sub(low).wrapping_add(1);
        low.wrapping_add(sample.wrapping_mul(count) / 32768)
    }

    pub fn player(&self, id: u8) -> Option<&Player> {
        self.state.players.iter().find(|p| p.id == id)
    }

    pub fn player_mut(&mut self, id: u8) -> Option<&mut Player> {
        self.state.players.iter_mut().find(|p| p.id == id)
    }

    pub(super) fn player_index(&self, id: u8) -> Option<usize> {
        self.state.players.iter().position(|p| p.id == id)
    }

    pub fn add_player(&mut self, id: u8, team: u8, x: i32, y: i32) {
        if !matches!(id, 0..=3 | 32..=39 | 125..=127) || self.player(id).is_some() {
            return;
        }
        let mut p = Player {
            id,
            team,
            color: team,
            pos: Position::new(x, y),
            depth_order: self.next_depth_order(),
            facing_dir: RIGHT,
            is_alive: true,
            speed_percent: 100,
            hits_remaining: 1,
            max_hits: 1,
            opacity: 100,
            ammo: [Weapon::Pistol.capacity(), 0, 0, 0, 0, 0],
            ..Player::default()
        };
        if p.is_bot() {
            p.unlimited_ammo = true;
            p.ammo[Weapon::Shotgun as usize] = Weapon::Shotgun.capacity();
        }
        if p.is_vampire() {
            p.color = 7;
            p.weapon = Weapon::MachineGun;
            p.speed_percent = 40;
        }
        let register = if self.preparing_level {
            p.is_roaming()
        } else {
            self.timers.active()
        };
        self.state.players.push(p);
        self.state.players.sort_by_key(|p| p.id);
        if register {
            self.timers.register_player(id);
        }
        if !self.preparing_level {
            self.arm_bot_timers(id);
        }
        self.update_scores();
    }

    pub fn remove_player(&mut self, id: u8) {
        let release_shotgun = self.player(id).is_some_and(|p| p.holds_shotgun);
        self.remove_aim_target(id);
        self.timers.remove_player(id);
        if let Some(keys) = self.bonus_keys.get_mut(id as usize) {
            *keys = Default::default();
        }
        self.posted.retain(|(slot, _)| *slot != id);
        self.state.players.retain(|p| p.id != id);
        self.state.deaths.retain(|d| d.player_id != id);
        self.state.teleports.retain(|p| p.player_id != id);
        self.state
            .round
            .elimination_order
            .retain(|&slot| slot != id);
        self.state.mines.retain(|m| m.owner_id != id);
        self.state.bullets.retain(|b| b.owner_id != id);
        if release_shotgun {
            self.spawn_pickup(Weapon::Shotgun);
        }
    }

    pub fn add_obstacle(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        self.state.obstacles.push(MapObstacle { x1, y1, x2, y2 });
    }

    pub fn set_obstacle_bounds(&mut self, index: usize, x1: i32, y1: i32, x2: i32, y2: i32) {
        if let Some(area) = self.state.obstacles.get_mut(index) {
            *area = MapObstacle { x1, y1, x2, y2 };
        }
    }

    pub fn set_script_obstacle(
        &mut self,
        id: u32,
        slot: u8,
        bounds: Option<MapObstacle>,
        fire_through: bool,
    ) {
        self.set_ordered_obstacle(
            id,
            slot,
            bounds,
            fire_through,
            (crate::layer::BACKGROUND, 0, 0),
        );
    }

    pub(crate) fn set_ordered_obstacle(
        &mut self,
        id: u32,
        slot: u8,
        bounds: Option<MapObstacle>,
        fire_through: bool,
        order: SceneOrder,
    ) {
        let objects = &mut self.state.script_obstacles;
        if let Some(bounds) = bounds {
            let item = ScriptObstacle {
                id,
                slot,
                bounds,
                fire_through,
                order,
            };
            if let Some(prev) = objects.iter_mut().find(|o| o.id == id) {
                *prev = item;
            } else {
                objects.push(item);
            }
        } else {
            objects.retain(|o| o.id != id);
        }
    }

    pub fn add_timer(&mut self, slot_id: i32, delay_ticks: i32, flags: i32) {
        let timer = Timer {
            slot_id,
            remaining_ticks: delay_ticks,
            flags,
        };
        if let Some(old) = self.state.timers.iter_mut().find(|t| t.slot_id == slot_id) {
            *old = timer;
        } else {
            self.state.timers.push(timer);
        }
    }

    pub fn stop_timer(&mut self, slot_id: i32) {
        self.state.timers.retain(|timer| timer.slot_id != slot_id);
    }

    pub fn set_paused(&mut self, paused: bool) {
        if self.state.round.paused && !paused {
            for player in &mut self.state.players {
                player.bonus_runs_during_pause.fill(false);
            }
        }
        self.state.round.paused = paused;
        self.state.round.paused_slots = 0;
    }

    pub fn set_paused_slots(&mut self, mask: u8) {
        let slots = mask & 0x0f;
        self.set_paused(slots != 0);
        self.state.round.paused_slots = slots;
    }

    pub fn begin_level_setup(&mut self, level_id: u32, seed: u32) {
        self.set_seed(seed);
        self.timers = Default::default();
        self.preparing_level = true;
        self.state.level_id = level_id;
        self.state.script_obstacles.clear();
        self.state.players.retain(|p| !p.is_roaming());
    }

    /// Extended Bulánci: sets the world size of a large map from the map editor
    /// and queues its spawn points for the players inserted by `Initialize`. The
    /// players take the points in order; when there are more players than
    /// points, the next round of them stands 70 px further right, as in the
    /// browser version. Returns the length of the queue before the points, to
    /// drop the points nobody took.
    pub fn prepare_large_world(&mut self, world: &crate::eap::extension::World) -> usize {
        self.tunables.arena_w = world.w;
        self.tunables.arena_h = world.h;
        let before = self.pending_spawn_points.len();
        if world.spawns.is_empty() {
            return before;
        }
        let count = self.state.players.iter().filter(|p| !p.is_roaming()).count();
        let points: Vec<_> = (0..count)
            .map(|i| {
                let [x, y] = world.spawns[i % world.spawns.len()];
                let round = (i / world.spawns.len()) as i32;
                // A spawn point is where the feet stand, 31 px below the anchor.
                Position::new(x + round * 70, y - 31)
            })
            .collect();
        self.pending_spawn_points.extend(points.into_iter().rev());
        before
    }

    pub fn insert_players(&mut self) {
        let participants = self
            .state
            .players
            .iter_mut()
            .filter(|p| !p.is_roaming())
            .map(|p| {
                p.is_alive = false;
                p.id
            })
            .collect::<Vec<_>>();
        for id in participants {
            self.timers.register_player(id);
            let order = self.next_depth_order();
            self.player_mut(id).unwrap().depth_order = order;
            if id >= 125 {
                let color = self.rand_range(0, 7) as u8;
                if let Some(p) = self.player_mut(id) {
                    p.color = color;
                    p.team = color;
                }
            }
            let placed = self.place_player(id);
            if let Some(p) = self.player_mut(id) {
                p.is_alive = placed;
            }
        }
    }

    pub fn prepare_level_start(&mut self, cursor_track_ended: bool) {
        if !self.preparing_level {
            return;
        }
        let rules = self.state.round.rules;
        if rules.weapon_mode == WeaponMode::BasicWeapons && !rules.training {
            self.state.pickups.retain(|p| p.weapon != Weapon::Shotgun);
            self.spawn_pickup(Weapon::Shotgun);
        }
        if cursor_track_ended {
            self.next_cursor_track();
        }
        self.next_cursor_track();
    }

    fn next_cursor_track(&mut self) {
        self.state.round.cursor_track = self.rand_range(0, 2) as u8;
    }

    pub fn advance_level_intro(&mut self, elapsed_ms: u32) {
        let round = &mut self.state.round;
        if self.state.game_started && self.state.tick == 0 && round.rules.training {
            round.next_bonus_ms = round.next_bonus_ms.saturating_sub(u64::from(elapsed_ms));
        }
    }

    pub fn finish_level_setup(&mut self) {
        if !self.preparing_level {
            return;
        }
        self.preparing_level = false;
        self.prime_aim_zones();
        let mut bots: Vec<_> = self
            .state
            .players
            .iter()
            .filter(|p| p.is_bot())
            .map(|p| (p.hitbox_with(self.tunables).y2, p.depth_order, p.id))
            .collect();
        bots.sort_unstable();
        for (_, _, id) in bots {
            self.arm_bot_timers(id);
        }
    }

    pub fn start_round(&mut self, rules: RoundRules, seed: u32) {
        self.clear_round_runtime();
        let mut old = std::mem::take(&mut self.state);
        if old.game_started || old.round.finished {
            old.players.retain(|p| !p.is_bot());
            old.script_obstacles.clear();
            old.timers.clear();
            self.pending_spawn_points.clear();
        }
        self.depth_sequence = old
            .script_obstacles
            .iter()
            .map(|o| o.order.2.saturating_abs())
            .max()
            .unwrap_or_default();
        let rules = RoundRules {
            limit: rules.limit.max(1),
            ..rules
        };
        self.state = WorldState {
            game_started: true,
            level_id: old.level_id,
            obstacles: old.obstacles,
            script_obstacles: old.script_obstacles,
            timers: old.timers,
            rng_state: seed,
            round: RoundState {
                rules,
                remaining_seconds: rules.limit,
                next_pickup_ms: rules.weapon_interval_ms(),
                next_bonus_ms: Bonus::DELAY_MS,
                next_vampire_ms: RoundState::VAMPIRE_INTERVAL_MS,
                ..RoundState::default()
            },
            ..WorldState::default()
        };
        for player in old.players {
            if player.id >= 125 && !rules.training {
                continue;
            }
            self.add_player(player.id, player.team, player.pos.x, player.pos.y);
            if let Some(p) = self.player_mut(player.id) {
                p.name = player.name;
                p.color = player.color;
                p.facing_dir = player.facing_dir;
                if p.is_roaming() {
                    p.max_hits = player.max_hits;
                    p.hits_remaining = p.max_hits;
                    p.speed_percent = player.speed_percent;
                    p.weapon = player.weapon;
                    if p.is_vampire() && p.id != 32 {
                        p.is_alive = false;
                    }
                }
            }
        }
        if rules.training {
            self.add_training_bots();
        }
        if rules.weapon_mode == WeaponMode::BasicWeapons && !rules.training {
            self.spawn_pickup(Weapon::Shotgun);
        }
        self.update_scores();
        if rules.mode == RoundMode::TimeLimit {
            self.countdown();
        }
    }

    fn countdown(&mut self) {
        let seconds = self.state.round.remaining_seconds;
        if (1..=5).contains(&seconds) {
            self.state.events.push(GameEvent::Countdown { seconds });
        }
    }

    pub fn standings(&self) -> Vec<&Player> {
        let mut players = self
            .state
            .players
            .iter()
            .filter(|p| !p.is_bot())
            .collect::<Vec<_>>();
        players.sort_unstable_by_key(|p| p.id);
        crate::rank_scores(
            &mut players,
            |p| self.state.round.ranking_score(p),
            |_, _| {},
        );
        players
    }

    pub fn end_round(&mut self) {
        if self.state.round.finished {
            return;
        }
        self.state.round.finished = true;
        self.state.game_started = false;
        self.update_scores();
        let winner = self.state.round.winner;
        self.state.events.push(GameEvent::RoundComplete { winner });
    }

    fn round_winner(&self) -> Option<u8> {
        match self.standings().as_slice() {
            [first, second, ..]
                if self.state.round.ranking_score(first)
                    == self.state.round.ranking_score(second) =>
            {
                None
            }
            [first, ..] => Some(first.id),
            _ => None,
        }
    }

    pub(super) fn update_scores(&mut self) {
        let rules = self.state.round.rules;
        let limit = rules.limit.min(i32::MAX as u32) as i32;
        for player in &mut self.state.players {
            player.score = match rules.mode {
                RoundMode::ScoreLimit => player.kills,
                RoundMode::TimeLimit => player.kills - player.deaths,
                RoundMode::DeathLimit => (limit - player.deaths).max(0),
            };
        }
        if self.state.round.finished {
            self.state.round.winner = self.round_winner();
        }
    }

    pub(super) fn check_round(&mut self, before_ms: u64) {
        if !self.state.game_started {
            return;
        }
        let rules = self.state.round.rules;
        let players = self.state.players.iter().filter(|p| !p.is_bot());
        match rules.mode {
            RoundMode::TimeLimit => {
                let elapsed = self.elapsed_ms() / 1000 - before_ms / 1000;
                if elapsed > 0 {
                    self.state.round.remaining_seconds = self
                        .state
                        .round
                        .remaining_seconds
                        .saturating_sub(elapsed as u32);
                    self.countdown();
                    if self.state.round.remaining_seconds == 0 {
                        self.end_round();
                    }
                }
            }
            RoundMode::ScoreLimit => {
                if players.into_iter().any(|p| p.kills as u32 >= rules.limit) {
                    self.end_round();
                }
            }
            RoundMode::DeathLimit => {
                if !self.state.round.elimination_order.is_empty()
                    && players.filter(|p| (p.deaths as u32) < rules.limit).count() <= 1
                {
                    self.end_round();
                }
            }
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        let t = self.tunables;
        if !(1..=16384).contains(&t.arena_w)
            || !(1..=16384).contains(&t.arena_h)
            || !(1..=t.arena_w).contains(&t.player_w)
            || !(1..=t.arena_h).contains(&t.player_h)
            || !(1..=256).contains(&t.player_speed)
            || !(1..=1024).contains(&t.bullet_speed)
        {
            return Err("invalid gameplay dimensions or speed".into());
        }
        let world = &self.state;
        let valid_pos = |p: Position| p.x.unsigned_abs() <= 65536 && p.y.unsigned_abs() <= 65536;
        let valid_rect =
            |r: &MapObstacle| valid_pos(r.origin()) && valid_pos(Position::new(r.x2, r.y2));
        if self.preparing_level
            || self.clock_ms > u64::MAX / 2
            || self
                .bonus_keys
                .iter()
                .any(|keys| !keys.valid(self.clock_ms))
            || !(0..=i64::MAX / 2).contains(&self.depth_sequence)
            || world.tick > u64::MAX / 2000
            || world
                .round
                .bonus_last_y
                .iter()
                .any(|y| y.unsigned_abs() > 65536)
            || !(1..=i32::MAX as u32).contains(&world.round.rules.limit)
            || world
                .round
                .bonus_frames
                .iter()
                .zip(Bonus::FRAME_COUNTS)
                .any(|(&frame, count)| frame >= count)
            || world.round.cursor_track >= 3
            || world.round.paused_slots > 0x0f
            || (world.round.paused_slots != 0 && !world.round.paused)
            || world.players.len() > MAX_ACTORS
            || !self.timers.valid_for(&world.players)
            || world.bullets.len() > 8192
            || world.mines.len() > 8192
            || world.obstacles.iter().any(|r| !valid_rect(r))
            || world.script_obstacles.iter().any(|o| {
                let (layer, depth, order) = o.order;
                !valid_rect(&o.bounds)
                    || layer > 2
                    || (layer != 1 && depth != 0)
                    || order.unsigned_abs() > self.depth_sequence as u64
            })
        {
            return Err("invalid world limits".into());
        }
        let valid_object =
            |pos, order: i64| valid_pos(pos) && (0..=self.depth_sequence).contains(&order);
        let valid_moving =
            |pos, order: i64| valid_pos(pos) && order.unsigned_abs() <= self.depth_sequence as u64;
        let mut seen = [false; 128];
        for p in &world.players {
            if !matches!(p.id, 0..=3 | 32..=39 | 125..=127)
                || seen[p.id as usize]
                || !valid_moving(p.pos, p.depth_order)
                || p.facing_dir > 3
                || p.walk_frame > 7
                || p.weapon_frame > p.weapon.last_frame()
                || p.opacity > 100
                || p.sway.unsigned_abs() > 256
                || !(40..=200).contains(&p.speed_percent)
                || p.steps > world.tick
                || p.max_hits < 1
                || p.hits_remaining < 1
                || p.hits_remaining > p.max_hits
                || p.deaths < 0
                || p.kills < 0
                || p.reload_progress > 16
                || p.bot.aim_zones.iter().any(|&mask| mask > 0x0f)
                || p.bot.active_zone.is_some_and(|dir| dir > 3)
                || p.bot.target_dir.is_some_and(|dir| dir > 3)
                || p.bot.movement_interval_ms > 15000
                || p.color > 7
                || p.bonus_runs_during_pause.iter().zip(p.bonus_until_ms).any(
                    |(&running, until)| running && (!world.round.paused || until <= self.clock_ms),
                )
                || p.ammo.iter().zip(Weapon::MAX_AMMO).any(|(&n, max)| n > max)
            {
                return Err("invalid actor".into());
            }
            seen[p.id as usize] = true;
        }
        if world.bullets.iter().any(|b| {
            !valid_moving(b.pos, b.depth_order)
                || b.facing_dir > 3
                || b.pellet > 4
                || (b.velocity_x == 0 && b.velocity_y == 0)
                || b.sprite.is_some_and(|s| !s.valid())
                || b.step > 65536
                || b.velocity_x.unsigned_abs() > 1024
                || b.velocity_y.unsigned_abs() > 1024
        }) || world.mines.iter().any(|m| {
            if m.owner_id == crate::NO_OWNER {
                !valid_moving(m.pos, m.depth_order)
            } else {
                !valid_object(m.pos, m.depth_order)
            }
        }) || world
            .pickups
            .iter()
            .any(|p| !valid_moving(p.pos, p.depth_order))
            || world
                .bonuses
                .iter()
                .any(|b| !valid_moving(b.pos, b.depth_order))
            || world
                .explosions
                .iter()
                .any(|e| !valid_object(e.pos, e.depth_order))
            || world.deaths.iter().any(|d| {
                !valid_object(d.pos, d.depth_order)
                    || d.duration_ms == 0
                    || d.collision.iter().any(|r| !valid_rect(r))
            })
            || world
                .teleports
                .iter()
                .any(|t| !valid_object(t.source, t.depth_order) || !valid_pos(t.destination))
            || self.pending_spawn_points.iter().any(|p| !valid_pos(*p))
        {
            return Err("invalid object or projectile".into());
        }
        Ok(())
    }
}

#[test]
fn snapshots_preserve_and_hash_the_shared_object_order() -> anyhow::Result<()> {
    use crate::lockstep::{Authority, MatchConfig, RosterEntry, Snapshot};
    use crate::{BonusKind, DOWN};

    let players = (0..2)
        .map(|id| RosterEntry {
            id,
            team: id,
            name: format!("Player {id}"),
        })
        .collect();
    let mut snapshot =
        Authority::new(MatchConfig::default(), EngineSimulation::new(), players)?.snapshot();
    let sim = &mut snapshot.simulation;
    let pos = Position::new(300, 0);
    sim.place_mine(310, 50);
    assert!(sim.place_pickup(Weapon::MachineGun, pos));
    assert!(sim.place_pickup(Weapon::Shotgun, pos));
    sim.place_bonus(BonusKind::Time, pos);
    sim.explode(pos.rect(101, 84), 0);
    assert!(sim.teleport(0, 100, 100, true));
    assert!(sim.hit(1, 0, RIGHT));
    sim.spawn_shot(400, 300, DOWN, 0, 1);
    let world = &sim.state;
    let orders = [
        world.players[1].depth_order,
        world.mines[0].depth_order,
        world.pickups[1].depth_order,
        world.pickups[0].depth_order,
        world.bonuses[0].depth_order,
        world.explosions[0].depth_order,
        world.teleports[0].depth_order,
        world.deaths[0].depth_order,
        world.bullets[0].depth_order,
    ];
    assert!(orders.windows(2).all(|pair| pair[0] < pair[1]));
    snapshot.hash = snapshot.state_hash()?;
    let mut restored = Snapshot::decode(&snapshot.encode()?)?;
    assert_eq!(snapshot, restored);
    restored.simulation.state.bullets[0].depth_order *= -1;
    assert_ne!(restored.state_hash()?, snapshot.hash);
    restored.simulation.state.bullets[0].depth_order = i64::MIN;
    assert!(restored.simulation.validate().is_err());
    Ok(())
}

#[test]
fn horizontal_shots_keep_their_order_and_vertical_shots_rejoin_from_each_side() {
    use crate::{DOWN, NO_OWNER, UP};

    let mut sim = EngineSimulation::new();
    sim.spawn_shot(160, 200, RIGHT, NO_OWNER, 1);
    sim.spawn_shot(200, 160, DOWN, NO_OWNER, 1);
    sim.spawn_shot(200, 240, UP, NO_OWNER, 1);
    let original = sim.state.bullets[0].depth_order;
    sim.tick_with_elapsed(&[], 50);
    let shots = &sim.state.bullets;
    assert!(shots.iter().all(|shot| shot.pos == Position::new(200, 200)));
    assert_eq!(shots[0].depth_order, original);
    assert!(shots[1].depth_order < original);
    assert!(shots[2].depth_order > original);
}

#[test]
fn spawned_pickups_rejoin_the_depth_list_when_placed_below_the_top() -> anyhow::Result<()> {
    let mut sim = EngineSimulation::new();
    sim.set_seed(0);
    assert!(sim.spawn_pickup(Weapon::MachineGun));
    sim.set_seed(991);
    assert!(sim.spawn_pickup(Weapon::MachineGun));
    let top = sim.state.pickups[0];
    let moved = sim.state.pickups[1];
    assert_eq!(top.pos.y, 0);
    assert!(top.depth_order > 0);
    assert!(moved.pos.y > 0);
    assert!(moved.depth_order < 0);
    assert!(sim.place_pickup(Weapon::MachineGun, moved.pos));
    assert!(sim.state.pickups[2].depth_order > top.depth_order);
    let mut restored: EngineSimulation = postcard::from_bytes(&postcard::to_allocvec(&sim)?)?;
    assert!(restored.validate().is_ok());
    assert_eq!(restored.state.pickups[1], moved);
    restored.state.pickups[1].depth_order = i64::MIN;
    assert!(restored.validate().is_err());
    Ok(())
}

#[test]
fn each_reused_bonus_returns_from_its_previous_position() -> anyhow::Result<()> {
    use crate::BonusKind;

    let mut sim = EngineSimulation::new();
    sim.place_bonus(BonusKind::Time, Position::new(20, 200));
    assert!(sim.state.bonuses[0].depth_order < 0);
    sim.tick_with_elapsed(&[], 10_000);
    assert!(sim.state.bonuses.is_empty());
    let mut restored: EngineSimulation = postcard::from_bytes(&postcard::to_allocvec(&sim)?)?;
    restored.place_bonus(BonusKind::Time, Position::new(20, 100));
    restored.place_bonus(BonusKind::Invisibility, Position::new(20, 100));
    assert!(restored.state.bonuses[0].depth_order > 0);
    assert!(restored.state.bonuses[1].depth_order < 0);
    Ok(())
}
