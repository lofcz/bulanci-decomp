use super::{movement::Collider, EngineSimulation, HitDispatch};
use crate::{
    Bullet, Explosion, GameEvent, MapObstacle, Mine, Position, ShotKind, ShotSprite, DOWN, LEFT,
    NO_OWNER, RIGHT, UP,
};

impl Bullet {
    const FLIGHT_STEP_MS: u64 = 50;
    const PELLET_COUNT: u8 = 5;
    const SPREAD_STEP: i32 = 5;

    pub fn bounds(self) -> MapObstacle {
        let (w, h) = if let Some(sprite) = self.sprite {
            (sprite.width, sprite.height)
        } else {
            self.kind.dimensions(self.facing_dir)
        };
        self.pos.rect(w, h)
    }

    fn pellet_offset(&self, step: u32) -> i32 {
        let half_width = Self::SPREAD_STEP * step as i32;
        2 * half_width * i32::from(self.pellet) / i32::from(Self::PELLET_COUNT - 1) - half_width
    }

    pub fn depth_offset(&self) -> i32 {
        const SHOT_DEPTH_OFFSET: i32 = 15;
        if self.kind == ShotKind::Buckshot && self.facing_dir < UP {
            SHOT_DEPTH_OFFSET - self.pellet_offset(self.step)
        } else {
            SHOT_DEPTH_OFFSET
        }
    }

    fn advance(&mut self) {
        self.pos = self.pos.offset(self.velocity_x, self.velocity_y);
        if self.kind == ShotKind::Buckshot {
            let delta = self.pellet_offset(self.step + 1) - self.pellet_offset(self.step);
            if self.facing_dir < UP {
                self.pos.y = self.pos.y.saturating_add(delta);
            } else {
                self.pos.x = self.pos.x.saturating_add(delta);
            }
        }
        self.step += 1;
        self.next_step_ms += Self::FLIGHT_STEP_MS;
    }
}

impl Mine {
    pub const TRACK: u32 = 0x100b1;
    pub const BURIAL_FRAMES: u8 = 16;
    pub const DEPTH_OFFSET: i32 = -14;
    pub(crate) const WIDTH: i32 = 31;
    pub(crate) const HEIGHT: i32 = 18;

    pub(crate) fn origin(x: i32, y: i32) -> Position {
        Position::new(x, y).offset(-Self::WIDTH / 2, -Self::HEIGHT - 2)
    }

    pub fn bounds(self) -> MapObstacle {
        self.pos.rect(Self::WIDTH, Self::HEIGHT)
    }

    pub fn burial_frame(elapsed_ms: u64) -> u8 {
        (elapsed_ms / 71).min(u64::from(Self::BURIAL_FRAMES - 1)) as u8
    }
}

impl Explosion {
    pub fn bounds(self) -> MapObstacle {
        self.pos.rect(101, 84)
    }
}

#[test]
fn distant_script_buckshot_expires_without_wrapping_its_spread() {
    let mut sim = EngineSimulation::new();
    let count = usize::from(Bullet::PELLET_COUNT);
    for (edge, pellet) in [(i32::MIN, 0), (i32::MAX, count - 1)] {
        let start = sim.state.bullets.len();
        sim.spawn_shot(100, edge, RIGHT, NO_OWNER, 2);
        sim.spawn_shot(edge, 100, UP, NO_OWNER, 2);
        let mut horizontal = sim.state.bullets[start + pellet];
        let mut vertical = sim.state.bullets[start + count + pellet];
        horizontal.advance();
        vertical.advance();
        assert_eq!((horizontal.pos.y, vertical.pos.x), (edge, edge));
    }
    sim.tick_with_elapsed(&[], 50);
    assert!(sim.state.bullets.is_empty());
}

impl EngineSimulation {
    pub fn spawn_shot(&mut self, x: i32, y: i32, direction: u8, slot: u8, flags: u8) {
        self.spawn_shot_ex(x, y, direction, slot, flags, None);
    }

    pub fn spawn_shot_ex(
        &mut self,
        x: i32,
        y: i32,
        direction: u8,
        slot: u8,
        flags: u8,
        sprite: Option<ShotSprite>,
    ) {
        let kind = match flags & 3 {
            1 => ShotKind::Bullet,
            2 => ShotKind::Buckshot,
            3 => ShotKind::Rocket,
            _ => return,
        };
        self.launch_sprite(Position::new(x, y), direction, slot, kind, sprite);
    }

    pub(super) fn launch(&mut self, pos: Position, dir: u8, owner: u8, kind: ShotKind) {
        self.launch_sprite(pos, dir, owner, kind, None);
    }

    fn launch_sprite(
        &mut self,
        pos: Position,
        dir: u8,
        owner: u8,
        kind: ShotKind,
        sprite: Option<ShotSprite>,
    ) {
        let Ok(()) = self.launch_with_impact(pos, dir, owner, kind, sprite, |_| {
            Ok::<_, std::convert::Infallible>(())
        });
    }

    pub(super) fn launch_burst<E>(
        &mut self,
        pos: Position,
        dir: u8,
        owner: u8,
        hits: &mut HitDispatch<'_, E>,
    ) -> Result<(), E> {
        self.launch_with_impact(pos, dir, owner, ShotKind::Burst, None, |sim| {
            hits.dispatch(sim).map(drop)
        })
    }

    fn launch_with_impact<E>(
        &mut self,
        pos: Position,
        dir: u8,
        owner: u8,
        kind: ShotKind,
        sprite: Option<ShotSprite>,
        on_hit: impl FnOnce(&mut Self) -> Result<(), E>,
    ) -> Result<(), E> {
        if dir > DOWN || sprite.is_some_and(|s| !s.valid()) {
            return Ok(());
        }
        let mut shot = Bullet {
            pos,
            owner_id: owner,
            is_active: true,
            facing_dir: dir,
            kind,
            sprite,
            next_step_ms: self.elapsed_ms() + Bullet::FLIGHT_STEP_MS,
            ..Bullet::default()
        };
        let blocked = self.impact(shot, shot.bounds());
        if blocked {
            on_hit(self)?;
        }
        let drift = if kind == ShotKind::Burst {
            self.rand_range(-4, 4)
        } else {
            0
        };
        if blocked {
            return Ok(());
        }
        let speed = self.tunables.bullet_speed;
        (shot.velocity_x, shot.velocity_y) = match dir {
            LEFT => (-speed, -drift),
            RIGHT => (speed, drift),
            UP => (-drift, -speed),
            _ => (drift, speed),
        };
        shot.depth_order = self.next_depth_order();
        let count = if kind == ShotKind::Buckshot {
            Bullet::PELLET_COUNT
        } else {
            1
        };
        for pellet in 0..count {
            self.state.next_bullet_id = self.state.next_bullet_id.wrapping_add(1).max(1);
            shot.id = self.state.next_bullet_id;
            shot.pellet = pellet;
            self.state.bullets.push(shot);
        }
        Ok(())
    }

    fn impact(&mut self, shot: Bullet, sweep: MapObstacle) -> bool {
        let Some((victim, _)) = self.first_collision(sweep, None, true) else {
            return false;
        };
        if shot.kind == ShotKind::Rocket {
            self.explode(shot.bounds(), shot.owner_id);
        } else {
            self.hit(victim, shot.owner_id, shot.facing_dir);
        }
        true
    }

    fn trace_shot<E>(
        &mut self,
        shot: Bullet,
        before: MapObstacle,
        hits: &mut HitDispatch<'_, E>,
    ) -> Result<bool, E> {
        let delta_x = shot.pos.x - before.x1;
        let delta_y = shot.pos.y - before.y1;
        let (w, h) = (before.x2 - before.x1, before.y2 - before.y1);
        for step in 1..=4 {
            let intermediate = before
                .origin()
                .offset(delta_x * step / 4, delta_y * step / 4);
            if self.impact(shot, before.union(intermediate.rect(w, h))) {
                hits.dispatch(self)?;
                return Ok(false);
            }
        }
        let arena = Position::default().rect(self.tunables.arena_w - 1, self.tunables.arena_h);
        Ok(arena.contains(shot.bounds()))
    }

    pub(super) fn advance_bullets<E>(&mut self, hits: &mut HitDispatch<'_, E>) -> Result<(), E> {
        let now = self.elapsed_ms();
        let count = self.state.bullets.len();
        let mut next = 0;
        while next < count {
            let start = next;
            let first = self.state.bullets[start];
            next += 1;
            if !first.is_active || first.next_step_ms > now {
                continue;
            }
            if first.kind == ShotKind::Buckshot {
                while next < count
                    && self.state.bullets[next].kind == ShotKind::Buckshot
                    && self.state.bullets[next].depth_order == first.depth_order
                {
                    next += 1;
                }
            }
            let due = 1 + (now - first.next_step_ms) / Bullet::FLIGHT_STEP_MS;
            let max_travel = if first.facing_dir < UP {
                self.tunables.arena_w
            } else {
                self.tunables.arena_h
            };
            for _ in 0..due.min(max_travel as u64 + 1) {
                let mut active = false;
                let volley_order = (first.kind == ShotKind::Buckshot).then(|| {
                    let order = self.next_depth_order();
                    if first.facing_dir == UP {
                        order
                    } else {
                        -order
                    }
                });
                for i in start..next {
                    let mut shot = self.state.bullets[i];
                    if !shot.is_active {
                        continue;
                    }
                    let before = shot.bounds();
                    shot.advance();
                    shot.depth_order = volley_order.unwrap_or_else(|| {
                        self.moved_depth_order(shot.depth_order, before.y1, shot.pos.y)
                    });
                    shot.is_active = self.trace_shot(shot, before, hits)?;
                    active |= shot.is_active;
                    self.state.bullets[i] = shot;
                }
                if !active {
                    break;
                }
            }
        }
        self.state.bullets.retain(|b| b.is_active);
        Ok(())
    }

    pub fn place_mine(&mut self, x: i32, y: i32) {
        self.plant_mine(Mine::origin(x, y), NO_OWNER);
    }

    pub(crate) fn plant_mine(&mut self, pos: Position, owner_id: u8) -> i64 {
        let depth_order = self.next_depth_order();
        self.state.mines.push(Mine {
            pos,
            depth_order,
            owner_id,
            placed_ms: self.elapsed_ms(),
            armed: false,
            frame: 0,
        });
        depth_order
    }

    pub fn explode(&mut self, source: MapObstacle, owner_id: u8) {
        let pos = source.origin().offset(
            (source.x2 - source.x1 - 101) / 2,
            (source.y2 - source.y1 - 84) / 2,
        );
        let depth_order = self.next_depth_order();
        self.state.explosions.push(Explosion {
            depth_order,
            owner_id,
            pos,
            started_ms: self.elapsed_ms(),
            track: 0x100b2,
            frame: 0,
        });
        self.state.events.push(GameEvent::Explosion { pos });
    }

    fn trigger_mine(&mut self, i: usize) {
        let mut mine = self.state.mines.remove(i);
        if let Some((pos, _)) = self.mine_views.remove(&mine.depth_order) {
            mine.pos = pos;
        }
        self.explode(mine.bounds(), mine.owner_id);
    }

    fn take_mines_by_depth(&mut self, mut selected: impl FnMut(&Mine) -> bool) -> Vec<Mine> {
        let mut mines = Vec::new();
        self.state.mines.retain(|&mine| {
            let mut view = mine;
            if let Some((pos, _)) = self.mine_views.get(&mine.depth_order) {
                view.pos = *pos;
            }
            if selected(&view) {
                mines.push(view);
                false
            } else {
                true
            }
        });
        mines.sort_unstable_by_key(|mine| {
            self.mine_views.get(&mine.depth_order).map_or_else(
                || {
                    (
                        crate::layer::BY_DEPTH,
                        mine.bounds().y2.saturating_add(Mine::DEPTH_OFFSET),
                        mine.depth_order,
                    )
                },
                |&(_, order)| order,
            )
        });
        mines
    }

    pub(super) fn detonate_mines(&mut self, owner: u8) -> (usize, usize) {
        let mut total = 0;
        let mines = self.take_mines_by_depth(|mine| {
            if mine.owner_id != owner {
                return false;
            }
            total += 1;
            mine.armed
        });
        let fired = mines.len();
        for mine in mines {
            self.explode(mine.bounds(), mine.owner_id);
        }
        (fired, total)
    }

    pub(super) fn advance_mines(&mut self) {
        let now = self.elapsed_ms();
        for m in &mut self.state.mines {
            let elapsed = now.saturating_sub(m.placed_ms);
            m.frame = Mine::burial_frame(elapsed);
            m.armed = elapsed >= 2000;
        }
        self.trigger_contact_mines(None);
    }

    pub(super) fn trigger_contact_mines(&mut self, moved: Option<MapObstacle>) {
        for i in (0..self.state.mines.len()).rev() {
            let m = &self.state.mines[i];
            if m.armed {
                let zone = m.bounds().expand(10);
                let occupied = match moved {
                    Some(hitbox) => zone.overlaps(hitbox),
                    None => self.state.players.iter().any(|p| {
                        p.is_alive && !p.is_roaming() && zone.overlaps(p.hitbox_with(self.tunables))
                    }),
                };
                if occupied {
                    self.trigger_mine(i);
                }
            }
        }
    }

    pub(super) fn advance_explosions<E>(&mut self, hits: &mut HitDispatch<'_, E>) -> Result<(), E> {
        let now = self.elapsed_ms();
        self.state.explosions.retain(|e| e.frame < 10);
        for i in 0..self.state.explosions.len() {
            let e = self.state.explosions[i];
            let frame = (now.saturating_sub(e.started_ms) / 71).min(10) as u8;
            self.state.explosions[i].frame = frame;
            if e.frame < 2 && frame >= 2 {
                self.apply_blast(e, hits)?;
            }
        }
        Ok(())
    }

    fn blast_target(&self, collider: &mut Collider, rect: MapObstacle) -> Option<u8> {
        let (slot, bounds) = match collider {
            Collider::Scenery => return None,
            Collider::Player(slot) => (*slot, self.player(*slot)?.hitbox_with(self.tunables)),
            Collider::View { index, id, .. } => {
                let views = &self.state.script_obstacles;
                if views.get(*index).is_none_or(|o| o.id != *id) {
                    *index = views.iter().position(|o| o.id == *id)?;
                }
                let view = &views[*index];
                (view.slot, view.bounds)
            }
        };
        (slot != NO_OWNER && bounds.overlaps(rect)).then_some(slot)
    }

    fn apply_blast<E>(&mut self, e: Explosion, hits: &mut HitDispatch<'_, E>) -> Result<(), E> {
        let area = e.bounds().expand(60);
        let mut candidates = self
            .scene_colliders(true)
            .filter(|(_, r, _)| area.overlaps(*r))
            .map(|(collider, _, order)| (collider, order))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return Ok(());
        }
        candidates.sort_by_key(|&(_, order)| order);
        let center = Position::new((area.x1 + area.x2 - 4) / 2, (area.y1 + area.y2 - 4) / 2);
        let mut probe = |pos: Position, flags: u8| -> Result<bool, E> {
            let rect = pos.rect(4, 4);
            let Some((index, slot)) =
                candidates
                    .iter_mut()
                    .enumerate()
                    .rev()
                    .find_map(|(i, (collider, _))| {
                        self.blast_target(collider, rect).map(|slot| (i, slot))
                    })
            else {
                return Ok(false);
            };
            for attempt in 1..=4 {
                self.hit(slot, e.owner_id, flags);
                if !hits.dispatch(self)? {
                    candidates.remove(index);
                    return Ok(attempt == 4);
                }
            }
            if matches!(candidates[index].0, Collider::View { .. }) {
                if let Some((offset, view)) = self
                    .state
                    .script_obstacles
                    .iter()
                    .enumerate()
                    .find(|(_, o)| o.slot == slot)
                {
                    candidates[index].0 = Collider::View {
                        index: offset,
                        id: view.id,
                        slot,
                    };
                }
            }
            Ok(true)
        };
        probe(center, 0x80)?;
        let rays = [
            (-6, 0),
            (6, 0),
            (0, -6),
            (0, 6),
            (-4, -4),
            (4, 4),
            (4, -4),
            (-4, 4),
        ];
        for (dir, (dx, dy)) in rays.into_iter().enumerate().rev() {
            for step in 1..=15 {
                let flags = (dir as u8 & 3) | if step <= 11 { 0x80 } else { 0 };
                if probe(center.offset(step * dx, step * dy), flags)? {
                    break;
                }
            }
        }
        let mines = self.take_mines_by_depth(|mine| mine.armed && area.overlaps(mine.bounds()));
        for mine in mines.into_iter().rev() {
            self.explode(mine.bounds(), mine.owner_id);
        }
        Ok(())
    }
}
