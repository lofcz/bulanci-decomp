use super::{ActorMessage, EngineSimulation, MAX_ACTORS, PLAYER_SPEED};
use crate::{
    layer, FrameInputs, GameEvent, MapObstacle, Player, Position, SceneOrder, Teleport, DOWN, LEFT,
    NO_OWNER, RIGHT, UP,
};

const PORTAL_WIDTH: i32 = 78;
const PORTAL_HEIGHT: i32 = 61;

#[derive(Clone, Copy)]
pub(super) enum Collider {
    Scenery,
    Player(u8),
    View { index: usize, id: u32, slot: u8 },
}

impl Collider {
    fn slot(self) -> u8 {
        match self {
            Self::Scenery => NO_OWNER,
            Self::Player(slot) | Self::View { slot, .. } => slot,
        }
    }
}

impl Teleport {
    pub fn draw_order(&self, top: i32, height: i32, destination: bool) -> (i32, i64) {
        const DEPTH_OFFSET: i32 = -11;
        let order = if destination && top > 0 {
            -self.depth_order
        } else {
            self.depth_order
        };
        (top + height + DEPTH_OFFSET, order)
    }
}

impl EngineSimulation {
    pub(super) fn scene_colliders(
        &self,
        shots: bool,
    ) -> impl Iterator<Item = (Collider, MapObstacle, SceneOrder)> + '_ {
        let t = self.tunables;
        let walls = self
            .state
            .obstacles
            .iter()
            .map(|&r| (Collider::Scenery, r, (layer::BACKGROUND, 0, 0)));
        let views = self
            .state
            .script_obstacles
            .iter()
            .enumerate()
            .filter(move |(_, o)| !shots || !o.fire_through)
            .map(|(index, o)| {
                (
                    Collider::View {
                        index,
                        id: o.id,
                        slot: o.slot,
                    },
                    o.bounds,
                    o.order,
                )
            });
        let players = self
            .state
            .players
            .iter()
            .filter(|p| p.is_alive)
            .map(move |p| {
                let bounds = p.hitbox_with(t);
                (
                    Collider::Player(p.id),
                    bounds,
                    (layer::BY_DEPTH, bounds.y2, p.depth_order),
                )
            });
        let deaths = self.state.deaths.iter().filter_map(|d| {
            let bounds = d.collision?;
            Some((
                Collider::Scenery,
                bounds,
                (layer::BY_DEPTH, bounds.y2, d.depth_order),
            ))
        });
        let portals = self
            .state
            .teleports
            .iter()
            .filter(|p| p.frame < 3)
            .map(move |p| {
                let bounds = p.destination.rect(t.player_w, t.player_h);
                let top = bounds.y1 - (PORTAL_HEIGHT - t.player_h) / 2;
                let (depth, order) = p.draw_order(top, PORTAL_HEIGHT, true);
                (Collider::Scenery, bounds, (layer::BY_DEPTH, depth, order))
            });
        walls
            .chain(views)
            .chain(players)
            .chain(deaths)
            .chain(portals)
    }

    pub(super) fn colliders(&self, shots: bool) -> impl Iterator<Item = (u8, MapObstacle)> + '_ {
        self.scene_colliders(shots)
            .map(|(collider, bounds, _)| (collider.slot(), bounds))
    }

    pub(super) fn first_collision(
        &self,
        proposed: MapObstacle,
        previous: Option<MapObstacle>,
        shots: bool,
    ) -> Option<(u8, MapObstacle)> {
        self.scene_colliders(shots)
            .filter(|(_, bounds, _)| {
                proposed.overlaps(*bounds) && previous.is_none_or(|old| !old.overlaps(*bounds))
            })
            .min_by_key(|&(_, _, order)| order)
            .map(|(collider, bounds, _)| (collider.slot(), bounds))
    }

    pub(super) fn safe_position(&mut self, w: i32, h: i32) -> Option<Position> {
        let max_x = self.tunables.arena_w - w;
        let max_y = self.tunables.arena_h - h;
        if max_x < 0 || max_y < 0 {
            return None;
        }
        let mut fallback = None;
        for attempt in 0..=i16::MAX {
            if attempt == 128 {
                fallback = Some(self.find_free_rectangle(w, h, max_x, max_y)?);
            }
            let y = self.rand_range(0, max_y);
            let x = self.rand_range(0, max_x);
            let p = Position::new(x, y);
            if !self.colliders(false).any(|(_, r)| r.overlaps(p.rect(w, h))) {
                return Some(p);
            }
        }
        fallback
    }

    fn find_free_rectangle(&self, w: i32, h: i32, max_x: i32, max_y: i32) -> Option<Position> {
        let mut rows = vec![0];
        rows.extend(
            self.colliders(false)
                .map(|(_, r)| r.y2)
                .filter(|y| (0..=max_y).contains(y)),
        );
        rows.sort_unstable();
        rows.dedup();
        for y in rows {
            let mut x = 0;
            while x <= max_x {
                let p = Position::new(x, y);
                let Some(next) = self
                    .colliders(false)
                    .filter(|(_, r)| r.overlaps(p.rect(w, h)))
                    .map(|(_, r)| r.x2)
                    .max()
                else {
                    return Some(p);
                };
                x = next;
            }
        }
        None
    }

    pub fn spawn_player(&mut self, id: u8, team: u8) -> bool {
        self.spawn_player_with(id, team, |_| {})
    }

    pub(super) fn spawn_player_with(
        &mut self,
        id: u8,
        team: u8,
        configure: impl FnOnce(&mut Player),
    ) -> bool {
        if self.player(id).is_some() {
            return false;
        }
        self.add_player(id, team, 0, 0);
        let Some(player) = self.player_mut(id) else {
            return false;
        };
        player.facing_dir = LEFT;
        configure(player);
        if self.place_player(id) {
            true
        } else {
            self.remove_player(id);
            false
        }
    }

    fn center_for_hitbox(&self, corner: Position) -> Position {
        corner.offset(self.tunables.player_w / 2, self.tunables.player_h - 31)
    }

    pub(super) fn move_player_to(&mut self, index: usize, pos: Position) {
        let player = &self.state.players[index];
        let order = self.moved_depth_order(player.depth_order, player.pos.y, pos.y);
        self.state.players[index].depth_order = order;
        self.state.players[index].pos = pos;
    }

    pub(super) fn check_actor_contacts(&mut self, index: usize) {
        self.collect_items(index);
        let player = &self.state.players[index];
        if player.is_alive && !self.state.mines.is_empty() {
            self.trigger_contact_mines(Some(player.hitbox_with(self.tunables)));
        }
    }

    fn refresh_movement_zones(&mut self, index: usize) {
        if self.state.players[index].is_bot() {
            self.refresh_aim_zones(index, [LEFT, RIGHT, UP, DOWN]);
        } else {
            self.retest_bot_targets();
        }
    }

    pub fn place_player(&mut self, id: u8) -> bool {
        let Some(index) = self.player_index(id) else {
            return false;
        };
        let previous = self.state.players[index].pos;
        self.state.players[index].pos = Position::new(27, 31);
        let Some(pos) = self.spawn_position(index) else {
            self.state.players[index].pos = previous;
            return false;
        };
        self.move_player_to(index, pos);
        let linked_opponent = !self.preparing_level && self.state.players[index].is_roaming();
        if linked_opponent {
            self.check_actor_contacts(index);
            self.refresh_movement_zones(index);
        }
        let facing = self.rand_range(0, 3) as u8;
        if linked_opponent {
            self.face(index, facing, false);
        } else {
            self.state.players[index].facing_dir = facing;
        }
        true
    }

    pub(super) fn spawn_position(&mut self, index: usize) -> Option<Position> {
        let prev = self.state.players[index].is_alive;
        self.state.players[index].is_alive = true;
        let t = self.tunables;
        let mut pos = None;
        while let Some(p) = self.pending_spawn_points.pop() {
            let hitbox = p
                .offset(-t.player_w / 2, 31 - t.player_h)
                .rect(t.player_w, t.player_h);
            if Position::default()
                .rect(t.arena_w, t.arena_h)
                .contains(hitbox)
                && !self.colliders(false).any(|(_, r)| r.overlaps(hitbox))
            {
                pos = Some(p);
                break;
            }
        }
        let pos = pos.or_else(|| {
            self.safe_position(t.player_w, t.player_h)
                .map(|p| self.center_for_hitbox(p))
        });
        self.state.players[index].is_alive = prev;
        pos
    }

    pub fn teleport(&mut self, id: u8, x: i32, y: i32, allow_occupied: bool) -> bool {
        let Some(index) = self.player_index(id) else {
            return false;
        };
        let p = &self.state.players[index];
        if !p.is_alive || self.state.teleports.iter().any(|t| t.player_id == id) {
            return false;
        }
        let t = self.tunables;
        let source = p.hitbox_with(t).origin();
        let destination = if x == -1 {
            Position::new(
                (PORTAL_WIDTH - t.player_w) / 2,
                (PORTAL_HEIGHT - t.player_h) / 2,
            )
        } else {
            Position::new(x, y)
        };
        if x != -1
            && !allow_occupied
            && self
                .colliders(false)
                .any(|(_, r)| r.overlaps(destination.rect(t.player_w, t.player_h)))
        {
            return false;
        }
        let depth_order = self.next_depth_order();
        self.state.teleports.push(Teleport {
            depth_order,
            player_id: id,
            source,
            destination,
            frame: 0,
            started_ms: self.elapsed_ms(),
        });
        if x == -1 {
            let Some(point) = self.safe_position(t.player_w, t.player_h) else {
                self.state.teleports.pop();
                return false;
            };
            self.state.teleports.last_mut().unwrap().destination = point;
        }
        if self.state.players[index].is_roaming() && self.state.players[index].walking {
            self.stop_walk(index);
        }
        self.state.events.push(GameEvent::Teleport { player: id });
        if id >= 125 {
            self.arm_bot_timers(id);
        }
        true
    }

    pub(super) fn advance_teleports<E>(
        &mut self,
        hits: &mut super::HitDispatch<'_, E>,
    ) -> Result<(), E> {
        if self.state.teleports.is_empty() {
            return Ok(());
        }
        let now = self.elapsed_ms();
        let mut arrivals = [None; MAX_ACTORS];
        for (next, point) in arrivals.iter_mut().zip(&mut self.state.teleports) {
            let frame = (now.saturating_sub(point.started_ms) / 71).min(7) as u8;
            if point.frame < 3 && frame >= 3 {
                *next = Some((point.depth_order, frame));
            } else {
                point.frame = frame;
            }
        }
        for (order, frame) in arrivals.into_iter().flatten() {
            let Some(active) = self
                .state
                .teleports
                .iter_mut()
                .find(|t| t.depth_order == order)
            else {
                continue;
            };
            active.frame = frame;
            let point = *active;
            if let Some(index) = self.player_index(point.player_id) {
                let pos = self.center_for_hitbox(point.destination);
                let player = &mut self.state.players[index];
                let sway = std::mem::take(&mut player.sway);
                let pos = if player.facing_dir < UP {
                    pos.offset(0, sway)
                } else {
                    pos.offset(sway, 0)
                };
                self.move_player_to(index, pos);
                self.check_actor_contacts(index);
                self.refresh_movement_zones(index);
                hits.trace_actor(self, point.player_id)?;
            }
        }
        self.state.teleports.retain(|t| t.frame < 6);
        Ok(())
    }

    fn stop_walk(&mut self, index: usize) {
        let actor = &mut self.state.players[index];
        if actor.sway != 0 {
            actor.sway = 0;
            self.check_actor_contacts(index);
        }
        let actor = &mut self.state.players[index];
        let before = actor.bounds();
        actor.stop_walking();
        if actor.bounds() != before {
            self.check_actor_contacts(index);
        }
    }

    pub(super) fn face(&mut self, index: usize, direction: u8, walk: bool) -> bool {
        let now = self.elapsed_ms();
        let p = &self.state.players[index];
        if self.state.teleports.iter().any(|t| t.player_id == p.id) {
            return false;
        }
        if p.walking {
            self.stop_walk(index);
        }
        let p = &self.state.players[index];
        let before = p.bounds();
        if p.facing_dir != direction {
            if p.firing_since_ms.is_some() {
                self.finish_weapon(index);
            }
            let p = &mut self.state.players[index];
            p.stop_walking();
            p.facing_dir = direction;
            p.bot.fire_ms = None;
            p.bot.target_dir = None;
            p.firing_since_ms = None;
            p.weapon_frame = 0;
        }
        let p = &mut self.state.players[index];
        if walk {
            p.walking = true;
            p.walk_started_ms = now;
        }
        if p.bounds() != before {
            self.check_actor_contacts(index);
        }
        true
    }

    pub(super) fn controls(&mut self, index: usize, input: FrameInputs) {
        let previous = std::mem::replace(&mut self.state.players[index].previous_input, input);
        if !self.state.players[index].is_alive {
            return;
        }
        for (dir, down, was_down) in [
            (LEFT, input.left, previous.left),
            (RIGHT, input.right, previous.right),
            (UP, input.up, previous.up),
            (DOWN, input.down, previous.down),
        ] {
            if down == was_down {
                continue;
            }
            if down {
                self.face(index, dir, true);
            } else if self.state.players[index].facing_dir == dir {
                self.stop_walk(index);
            }
        }
        let id = self.state.players[index].id;
        if input.shoot && !previous.shoot {
            self.fire_bullet(id);
        }
        if input.next_weapon && !previous.next_weapon {
            self.cycle_weapon(id);
        }
    }

    pub(super) fn advance_walk(&mut self, index: usize) -> bool {
        let now = self.elapsed_ms();
        let p = &mut self.state.players[index];
        p.velocity_x = 0;
        p.velocity_y = 0;
        if !p.is_alive || !p.walking {
            return false;
        }
        let step = p.steps.saturating_add(1);
        let delay = if p.speed_percent == 100 {
            step.saturating_mul(378) / 8
        } else {
            step.saturating_mul(37800 / (8 * p.speed_percent.clamp(40, 200) as u64))
        };
        if now.saturating_sub(p.walk_started_ms) < delay {
            return false;
        }
        let t = self.tunables;
        let (dx, dy) = p.walk_delta();
        let dir = p.facing_dir;
        let (mut dx, mut dy, sway) = if dir < UP {
            (dx * t.player_speed / PLAYER_SPEED, 0, dy)
        } else {
            (0, dy * t.player_speed / PLAYER_SPEED, dx)
        };
        let before = p.bounds();
        let prev = p.hitbox_with(t);
        let proposed = prev.origin().offset(dx, dy).rect(t.player_w, t.player_h);
        let wall = self
            .first_collision(proposed, Some(prev), false)
            .map(|(_, r)| r);
        let unclamped = (dx, dy);
        match dir {
            LEFT => dx = dx.max(wall.map_or(0, |r| r.x2) - prev.x1),
            RIGHT => dx = dx.min(wall.map_or(t.arena_w, |r| r.x1) - prev.x2),
            UP => dy = dy.max(wall.map_or(0, |r| r.y2) - prev.y1),
            DOWN => dy = dy.min(wall.map_or(t.arena_h, |r| r.y1) - prev.y2),
            _ => return false,
        }
        self.move_player_to(index, self.state.players[index].pos.offset(dx, dy));
        let p = &mut self.state.players[index];
        p.velocity_x = dx;
        p.velocity_y = dy;
        p.steps = step;
        p.walk_frame = (step % 8) as u8;
        p.sway += sway;
        let blocked = p.is_roaming() && (dx, dy) != unclamped;
        let moved = p.bounds() != before;
        if moved {
            self.check_actor_contacts(index);
            self.refresh_movement_zones(index);
        }
        if blocked {
            self.posted
                .push((self.state.players[index].id, ActorMessage::BotBlocked));
        }
        moved
    }
}

impl Player {
    pub(super) fn stop_walking(&mut self) {
        self.walking = false;
        self.sway = 0;
        self.walk_frame = 0;
        self.steps = 0;
        self.velocity_x = 0;
        self.velocity_y = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::LevelEvent;

    fn right() -> Option<FrameInputs> {
        Some(FrameInputs {
            right: true,
            ..Default::default()
        })
    }

    #[test]
    fn mine_arming_checks_humans_and_training_bots_but_roamers_trigger_on_their_own_move() {
        for id in [0, 3, 125, 127, 32, 36] {
            let mut sim = EngineSimulation::new();
            sim.add_player(id, 0, 100, 100);
            sim.player_mut(id).unwrap().bot.wander_ms = 5000;
            sim.place_mine(100, 115);
            sim.tick_with_elapsed(&[], 2000);
            if matches!(id, 32 | 36) {
                assert!(sim.state.mines[0].armed);
                sim.add_player(0, 1, 500, 300);
                sim.tick_with_elapsed(&[right()], 20);
                sim.tick_with_elapsed(&[right()], 47);
                assert_eq!(sim.player(0).unwrap().pos.x, 507);
                assert!(sim.state.explosions.is_empty());
                let index = sim.player_index(id).unwrap();
                assert!(sim.face(index, RIGHT, true));
                sim.tick_with_elapsed(&[right()], 120);
                assert_eq!(sim.player(id).unwrap().pos.x, 107);
            }
            assert!(sim.state.mines.is_empty());
            assert_eq!(sim.state.explosions.len(), 1);
            assert_eq!(sim.state.explosions[0].started_ms, sim.elapsed_ms());
        }
    }

    #[test]
    fn simultaneous_mine_contacts_follow_actor_steps_instead_of_planting_order() {
        for mines in [[154, 454], [454, 154]] {
            let mut sim = EngineSimulation::new();
            sim.add_player(0, 0, 100, 100);
            sim.add_player(1, 1, 400, 100);
            for x in mines {
                sim.place_mine(x, 115);
            }
            sim.tick_with_elapsed(&[], 2000);
            sim.tick_with_elapsed(&[right(), right()], 20);
            assert!(sim.state.explosions.is_empty());
            sim.tick_with_elapsed(&[right(), right()], 47);
            assert!(sim.state.mines.is_empty());
            assert_eq!(sim.state.explosions.len(), 2);
            assert_eq!(sim.state.explosions[0].pos.x, 104);
            assert_eq!(sim.state.explosions[1].pos.x, 404);
        }
    }

    #[test]
    fn landing_triggers_a_mine_before_a_walk_step_leaves_the_zone() {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.place_mine(327, 220);
        sim.tick_with_elapsed(&[], 2000);
        let zone = sim.state.mines[0].bounds().expand(10);
        for _ in 0..2 {
            sim.tick_with_elapsed(&[right()], 20);
        }
        assert!(sim.teleport(0, 350, 200, false));
        for _ in 0..10 {
            sim.tick_with_elapsed(&[right()], 20);
        }
        assert!(sim.state.explosions.is_empty());
        sim.tick_with_elapsed(&[right()], 20);
        let actor = sim.player(0).unwrap();
        assert_eq!(actor.hitbox().x1, 355);
        assert!(!zone.overlaps(actor.hitbox()));
        assert!(sim.state.mines.is_empty());
        assert_eq!(sim.state.explosions.len(), 1);
        assert_eq!(sim.state.explosions[0].started_ms, sim.elapsed_ms());
    }

    #[test]
    fn landing_releases_the_portal_collision_before_zone_callbacks() {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(1, 1, 500, 300);
        sim.tick_with_elapsed(&[right()], 20);
        assert!(sim.teleport(0, 350, 200, false));
        for _ in 0..10 {
            sim.tick_with_elapsed(&[right()], 20);
        }
        assert!(!sim.teleport(1, 350, 236, false));
        sim.tick_with_level(&[right()], 20, |sim, event| {
            if let LevelEvent::TraceActor(0) = event {
                let hitbox = sim.player(0).unwrap().hitbox();
                assert_eq!(hitbox.y2, 235);
                assert!(!sim.teleport(0, 600, 400, false));
                assert!(!sim.teleport(1, 350, 234, false));
                assert!(sim.teleport(1, 350, 236, false));
            }
            Ok::<_, ()>(true)
        })
        .unwrap();
        assert_eq!(sim.state.teleports.len(), 2);
        assert_eq!(sim.state.teleports[0].frame, 3);
        assert_eq!(sim.state.teleports[1].frame, 0);
    }
}
