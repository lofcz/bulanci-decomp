use super::super::{
    combat,
    map::{Acoustics, Material},
    rules::{Bomb, ObjectiveEvent},
    steps::{self, Step},
    Actor, Event, Frame, Mode, Point, Weapon, MAX_PLAYERS,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const CELL: i32 = 512;
const ORDINARY_SHOT_RANGE: i32 = 896;
const LOUD_SHOT_RANGE: i32 = 1536;
const DASH_RANGE: i32 = 360;
const GLASS_RANGE: i32 = 448;
const BLAST_RANGE: i32 = 1664;
const NEAREST: usize = 8;
const EAR: Point = Point::new(0, 0, combat::HEIGHT / 2);
const _: () = assert!(MAX_PLAYERS <= u128::BITS as usize);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SoundKind {
    Shot(Weapon),
    Blast(Weapon),
    Dash,
    Light,
    Break(Material),
    Step,
    Portal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Sound {
    pub tick: u32,
    pub kind: SoundKind,
    pub bearing: u8,
    pub strength: u8,
}

impl Sound {
    pub const CENTER: u8 = 8;

    pub(crate) fn from_path(tick: u32, kind: SoundKind, offset: Point, path: Acoustics) -> Self {
        let band = (path.distance * 4 / path.range) as u8;
        Self {
            tick,
            kind,
            bearing: bearing(offset),
            strength: u8::MAX - band * 64,
        }
    }
}

impl SoundKind {
    pub const fn range(self) -> i32 {
        match self {
            Self::Shot(Weapon::Sniper | Weapon::Rocket) => LOUD_SHOT_RANGE,
            Self::Shot(_) => ORDINARY_SHOT_RANGE,
            Self::Blast(_) => BLAST_RANGE,
            Self::Dash | Self::Portal => DASH_RANGE,
            Self::Light => GLASS_RANGE,
            Self::Break(material) => match material {
                Material::Glass | Material::Steel => 640,
                Material::Canvas | Material::Carpet | Material::Grass | Material::Sand => 256,
                _ => 448,
            },
            Self::Step => steps::RANGE,
        }
    }
}

#[derive(Default)]
struct Nearby {
    visible: [(i32, usize); NEAREST],
    count: usize,
    hidden: [u8; Sound::CENTER as usize + 1],
}

impl Nearby {
    fn show(&mut self, out: &mut Vec<(u32, Event)>, event: (u32, Event), distance: i32) {
        if self.count < NEAREST {
            self.visible[self.count] = (distance, out.len());
            out.push(event);
            self.count += 1;
        } else if let Some((far, index)) = self.visible.iter_mut().max_by_key(|s| s.0) {
            if distance < *far {
                *far = distance;
                out[*index] = event;
            }
        }
    }

    fn hear(&mut self, cue: Sound) {
        let amplitude = &mut self.hidden[usize::from(cue.bearing)];
        *amplitude = (*amplitude).max(cue.strength);
    }

    fn finish(self, sounds: &mut Vec<Sound>, tick: u32, kind: SoundKind) {
        for (bearing, strength) in self.hidden.into_iter().enumerate() {
            if strength > 0 {
                sounds.push(Sound {
                    tick,
                    kind,
                    bearing: bearing as u8,
                    strength,
                });
            }
        }
    }
}

fn bearing(delta: Point) -> u8 {
    let x = u64::from(delta.x.unsigned_abs());
    let y = u64::from(delta.y.unsigned_abs());
    if x * x + y * y < (combat::HEIGHT as u64).pow(2) {
        return Sound::CENTER;
    }
    let minor = x.min(y);
    let major = x.max(y);
    let octant = if minor * (minor + 2 * major) > major * major {
        1
    } else if x > y {
        0
    } else {
        2
    };
    let octant = if delta.x < 0 { 4 - octant } else { octant };
    if delta.y < 0 {
        (8 - octant) % 8
    } else {
        octant
    }
}

pub(super) fn facing(actor: &Actor) -> Point {
    const DISTANCE: f64 = 128.;
    let eye = combat::aim_at(actor);
    let offset = actor.aim - eye;
    let x = f64::from(offset.x);
    let y = f64::from(offset.y);
    let length = (x * x + y * y).sqrt();
    if length == 0. {
        return eye;
    }
    let project = |value: f64| (DISTANCE * value / length).round() as i32;
    eye + Point::new(project(x), project(y), 0)
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum Access {
    Full,
    Teammate,
    Opponent,
}

impl Access {
    pub fn to(viewer: Option<&Actor>, subject: &Actor) -> Self {
        match viewer {
            Some(p) if !p.allied(subject) => Self::Opponent,
            Some(p) if p.id != subject.id => Self::Teammate,
            _ => Self::Full,
        }
    }

    pub fn aim(self, player: &Actor) -> Point {
        if self == Self::Full {
            player.aim
        } else {
            facing(player)
        }
    }

    pub fn loadout(self, player: &Actor) -> (Weapon, [u8; 10], u16) {
        if self == Self::Opponent {
            (player.weapon, [0; 10], 0)
        } else {
            (player.weapon, player.ammo, player.cash)
        }
    }

    pub fn timers(self, p: &Actor) -> (u32, u32, u32, u32, u32, combat::Motion) {
        if self == Self::Opponent {
            (
                p.dash_until,
                0,
                0,
                0,
                p.flash_until,
                combat::Motion::default(),
            )
        } else {
            (
                p.dash_until,
                p.dash_ready,
                p.fire_ready,
                p.reload_ready,
                p.flash_until,
                p.motion,
            )
        }
    }

    pub fn project(self, p: &Actor) -> Actor {
        let mut state = p.clone();
        state.aim = self.aim(p);
        (state.weapon, state.ammo, state.cash) = self.loadout(p);
        (
            state.dash_until,
            state.dash_ready,
            state.fire_ready,
            state.reload_ready,
            state.flash_until,
            state.motion,
        ) = self.timers(p);
        state
    }
}

pub(super) fn bit(id: u8) -> u128 {
    1u128.checked_shl(id.into()).unwrap_or_default()
}

fn within(from: Point, to: Point, radius: i32) -> bool {
    from.distance_squared(to) <= i64::from(radius).pow(2)
}

pub(super) struct Sample {
    pub frame: Frame,
    cells: Vec<u128>,
    columns: usize,
    teams: [u128; 2],
    killed: u128,
    visibility: Vec<OnceLock<u128>>,
    clusters: Vec<Option<usize>>,
}

impl Sample {
    pub fn new(frame: Frame) -> Self {
        let map = frame.map();
        let columns = (map.width / CELL + 1) as usize;
        let rows = (map.height / CELL + 1) as usize;
        let mut cells = vec![0; columns * rows];
        let mut teams = [0; 2];
        for actor in &frame.players {
            let x = actor.pos.x.clamp(0, map.width) / CELL;
            let y = actor.pos.y.clamp(0, map.height) / CELL;
            cells[y as usize * columns + x as usize] |= bit(actor.id);
            if let Some(team) = teams.get_mut(usize::from(actor.team)) {
                *team |= bit(actor.id);
            }
        }
        let killed = frame.events.iter().fold(0, |mask, event| match event {
            Event::Kill { victim, .. } => mask | bit(*victim),
            _ => mask,
        });
        let visibility = (0..frame.players.len()).map(|_| OnceLock::new()).collect();
        Self {
            frame,
            cells,
            columns,
            teams,
            killed,
            visibility,
            clusters: Vec::new(),
        }
    }

    pub fn index_sight(&mut self) {
        let map = self.frame.map();
        let eyes = self.frame.players.iter().map(combat::aim_at);
        let supplies = self.frame.objectives.supplies.iter().map(|s| s.pos + EAR);
        self.clusters = eyes.chain(supplies).map(|pos| map.cluster(pos)).collect();
    }

    fn nearby(&self, pos: Point, range: i32) -> u128 {
        let width = self.columns;
        let x = |p: i32| (p.max(0) as usize / CELL as usize).min(width - 1);
        let y = |p: i32| (p.max(0) as usize / CELL as usize).min(self.cells.len() / width - 1);
        let mut mask = 0;
        for row in y(pos.y - range)..=y(pos.y + range) {
            for col in x(pos.x - range)..=x(pos.x + range) {
                mask |= self.cells[row * width + col];
            }
        }
        mask
    }

    pub fn event_scope(&self, seat: Option<u8>, recipient: Option<u8>) -> Scope<'_> {
        let viewer = seat.and_then(|id| self.frame.player(id));
        let can_see = viewer.is_some_and(|p| p.alive() && p.flash_until <= self.frame.tick);
        let in_smoke = can_see
            && !self.frame.smokes.is_empty()
            && viewer.is_some_and(|p| {
                let eye = combat::aim_at(p);
                combat::obscured(&self.frame, eye, eye)
            });
        let cached = viewer.and_then(|p| self.visibility[usize::from(p.id)].get());
        let mask = cached.copied().unwrap_or_else(|| {
            viewer.map_or(u128::MAX, |p| {
                self.teams
                    .get(usize::from(p.team))
                    .copied()
                    .unwrap_or_default()
                    | bit(p.id)
            })
        });
        Scope {
            frame: &self.frame,
            clusters: &self.clusters,
            viewer,
            recipient,
            mask,
            killed: self.killed,
            can_see,
            in_smoke,
            check_contacts: can_see && !in_smoke && cached.is_none(),
        }
    }

    pub fn scope(&self, seat: Option<u8>, recipient: Option<u8>) -> Scope<'_> {
        let mut scope = self.event_scope(seat, recipient);
        if let Some(player) = scope.viewer.filter(|_| scope.check_contacts) {
            scope.mask = *self.visibility[usize::from(player.id)].get_or_init(|| {
                let mut mask = scope.mask;
                let mut candidates =
                    self.nearby(player.pos, combat::view_range(player.weapon)) & !mask;
                while candidates != 0 {
                    let id = candidates.trailing_zeros() as u8;
                    if scope.has(id) {
                        mask |= bit(id);
                    }
                    candidates &= candidates - 1;
                }
                mask
            });
            scope.check_contacts = false;
        }
        scope
    }
}

pub(super) struct Scope<'a> {
    frame: &'a Frame,
    clusters: &'a [Option<usize>],
    viewer: Option<&'a Actor>,
    recipient: Option<u8>,
    pub mask: u128,
    killed: u128,
    can_see: bool,
    in_smoke: bool,
    check_contacts: bool,
}

impl Scope<'_> {
    fn has(&self, id: u8) -> bool {
        self.mask & bit(id) != 0
            || self.check_contacts
                && self.frame.player(id).is_some_and(|p| {
                    p.connected
                        && p.visible
                        && self.sees_at(
                            combat::aim_at(p),
                            Some(usize::from(id)),
                            p.alive() || self.killed & bit(id) != 0,
                        )
                })
    }

    fn owns(&self, id: u8) -> bool {
        self.can_see
            && self.recipient == Some(id)
            && self.viewer.is_some_and(|viewer| viewer.id == id)
    }

    fn sees(&self, pos: Point) -> bool {
        self.sees_at(pos, None, false)
    }

    fn sees_at(&self, pos: Point, slot: Option<usize>, body: bool) -> bool {
        if self.mask == u128::MAX {
            return true;
        }
        let Some(viewer) = self.viewer else {
            return false;
        };
        if !self.can_see || self.in_smoke {
            return false;
        }
        let eye = combat::aim_at(viewer);
        let distance = eye.distance_squared(pos);
        if distance > i64::from(combat::view_range(viewer.weapon)).pow(2) {
            return false;
        }
        let possible = if let Some(&target) = slot.and_then(|index| self.clusters.get(index)) {
            let from = self.clusters[usize::from(viewer.id)];
            self.frame.map().visible_clusters(from, target, distance)
        } else {
            self.frame.map().potentially_visible(eye, pos)
        };
        if !possible {
            return false;
        }
        if body {
            combat::exposed_body(self.frame, eye, pos).is_some()
        } else {
            combat::unoccluded(self.frame, eye, pos)
        }
    }

    fn bomb(&self, mut bomb: Bomb) -> Bomb {
        if self.frame.mode != Mode::Competitive || self.mask == u128::MAX {
            return bomb;
        }
        if self.recipient != bomb.pickup_lock {
            bomb.pickup_lock = None;
        }
        if !bomb.planted()
            && !self
                .viewer
                .is_some_and(|viewer| viewer.team == bomb.attackers)
            && !bomb
                .carrier
                .map_or_else(|| self.sees(bomb.pos + EAR), |id| self.has(id))
        {
            bomb.pos = Point::default();
            bomb.carrier = None;
        }
        if bomb.kit.is_some_and(|id| !self.has(id)) {
            bomb.kit = None;
        }
        if bomb.user.is_some_and(|id| !self.has(id)) {
            bomb.user = None;
            bomb.progress = 0;
            bomb.duration = 0;
        }
        bomb
    }

    fn broken_lights(&self) -> u64 {
        let mut remaining = self.frame.broken_lights;
        let Some(viewer) = self.viewer else {
            return remaining;
        };
        if !self.can_see || remaining == 0 {
            return 0;
        }
        let eye = combat::aim_at(viewer);
        let range = combat::view_range(viewer.weapon);
        let map = self.frame.map();
        let mut visible = 0;
        while remaining != 0 {
            let index = remaining.trailing_zeros();
            if let Some(light) = map.lights.get(index as usize) {
                if within(eye, light.pos, range + light.radius)
                    && (within(eye, light.pos, light.radius)
                        || map.potentially_visible(eye, light.pos))
                {
                    visible |= 1 << index;
                }
            }
            remaining &= remaining - 1;
        }
        visible
    }

    fn part_known(&self, id: usize) -> bool {
        let Some(viewer) = self.viewer else {
            return true;
        };
        let Some(part) = self.frame.map().parts.get(id) else {
            return false;
        };
        let eye = combat::aim_at(viewer);
        let drop = self
            .frame
            .destruction
            .fall_at(self.frame.map(), id as u16, self.frame.tick)
            .map_or(0, |fall| fall.drop);
        let offset = Point::new(0, 0, drop);
        let near = part.closest(eye + offset) - offset;
        if viewer.alive() && within(eye, near, 8 * combat::RADIUS) {
            return true;
        }
        let d = eye - near;
        self.sees(near + Point::new(d.x.signum(), d.y.signum(), d.z.signum()))
    }

    pub fn state(&self) -> Frame {
        let frame = self.frame;
        let mut state = Frame {
            tick: frame.tick,
            playtest: frame.playtest.clone(),
            map: frame.map,
            phase: frame.phase,
            phase_end: frame.phase_end,
            mode: frame.mode,
            economy: frame.economy,
            bot_skill: frame.bot_skill,
            seed: frame.seed,
            round: frame.round,
            scores: frame.scores,
            limit: frame.limit,
            broken_lights: self.broken_lights(),
            interactions: frame.interactions.clone(),
            destruction: frame.destruction.visible(|index| self.part_known(index)),
            objectives: frame.objectives.clone(),
            ..Frame::default()
        };
        state.objectives.bomb = self.bomb(frame.objectives.bomb);
        if self.mask != u128::MAX {
            state
                .interactions
                .restrict_mines(frame, self.viewer.filter(|_| self.can_see));
            state
                .interactions
                .shots
                .retain(|shot| self.owns(shot.owner));
            state.interactions.patrols.retain(|v| self.sees(v.center()));
            state.interactions.watches.retain(|watch| {
                frame
                    .map()
                    .interactions
                    .sentries
                    .get(usize::from(watch.index))
                    .is_some_and(|s| self.part_known(usize::from(s.body)))
            });
            state
                .interactions
                .reactions
                .retain(|r| state.destruction.broken(usize::from(r.part)));
            state.objectives.radio.retain(|call| {
                self.viewer
                    .is_some_and(|viewer| viewer.connected && viewer.team == call.team)
            });
        }
        let mut slot = frame.players.len();
        state.objectives.supplies.retain(|supply| {
            let visible = self.sees_at(supply.pos + EAR, Some(slot), false);
            slot += 1;
            visible
        });
        state.ordnance.extend(
            frame
                .ordnance
                .iter()
                .filter(|shot| self.owns(shot.owner) || self.sees(shot.pos)),
        );
        state.smokes.extend(frame.smokes.iter().filter(|cloud| {
            self.mask == u128::MAX
                || self.can_see
                    && self.viewer.is_some_and(|viewer| {
                        let eye = combat::aim_at(viewer);
                        within(eye, cloud.pos, combat::SMOKE_RADIUS)
                            || (within(
                                eye,
                                cloud.pos,
                                combat::view_range(viewer.weapon) + combat::SMOKE_RADIUS,
                            ) && frame.map().clear(eye, cloud.pos + EAR))
                    })
        }));
        state
    }

    fn visible_ray(&self, player: u8, from: Point) -> Point {
        let Some(actor) = self.frame.player(player) else {
            return from;
        };
        let direction = actor.aim - from;
        let length = actor.aim.distance_squared(from).isqrt().max(1);
        let point = |distance: i32| {
            let scale = |v: i32| (i64::from(v) * i64::from(distance) / length) as i32;
            from + Point::new(scale(direction.x), scale(direction.y), scale(direction.z))
        };
        let mut start = 0;
        let mut end = combat::SNIPER_RANGE;
        while end - start > 1 {
            let middle = (start + end) / 2;
            if self.sees(point(middle)) {
                start = middle;
            } else {
                end = middle;
            }
        }
        point(start)
    }

    pub fn events(&self, out: &mut Vec<(u32, Event)>, sounds: &mut Vec<Sound>) {
        if self.frame.events.is_empty() {
            return;
        }
        let tick = self.frame.tick;
        if self.mask == u128::MAX {
            out.extend(self.frame.events.iter().map(|event| (tick, *event)));
            return;
        }
        let Some(viewer) = self.viewer else { return };
        let ear = combat::aim_at(viewer);
        let mut steps = Nearby::default();
        let mut portals = Nearby::default();
        for &event in &self.frame.events {
            let sound = match event {
                Event::Step { player, step } => {
                    if !viewer.alive() {
                        continue;
                    }
                    let Some(actor) = self.frame.player(player) else {
                        continue;
                    };
                    let pos = Step::origin(actor);
                    let Some(path) = self.frame.terrain().acoustics(ear, pos, step.range()) else {
                        continue;
                    };
                    if !self.has(player) {
                        steps.hear(Sound::from_path(tick, SoundKind::Step, pos - ear, path));
                    } else {
                        steps.show(out, (tick, event), path.distance);
                    }
                    continue;
                }
                Event::Portal { pos } => {
                    let center = pos + EAR;
                    if self.sees(center) {
                        let distance = ear.distance_squared(center).isqrt() as i32;
                        portals.show(out, (tick, event), distance);
                    } else if let Some(cue) = self.audible(viewer, center, SoundKind::Portal) {
                        portals.hear(cue);
                    }
                    continue;
                }
                Event::Shot {
                    player,
                    weapon,
                    from,
                    to,
                } if self.has(player)
                    || (usize::from(player) == MAX_PLAYERS && self.sees(from)) =>
                {
                    let end = if (self.owns(player) && weapon != Weapon::Sniper) || self.sees(to) {
                        to
                    } else if self.owns(player) && weapon == Weapon::Sniper {
                        self.visible_ray(player, from)
                    } else {
                        from
                    };
                    out.push((
                        tick,
                        Event::Shot {
                            player,
                            weapon,
                            from,
                            to: end,
                        },
                    ));
                    continue;
                }
                Event::Shot { weapon, from, .. } => Some((from, SoundKind::Shot(weapon))),
                Event::Dash { player } if !self.has(player) => {
                    let Some(actor) = self.frame.player(player) else {
                        continue;
                    };
                    Some((combat::aim_at(actor), SoundKind::Dash))
                }
                Event::Blast { pos, weapon } if !self.sees(pos) => {
                    Some((pos, SoundKind::Blast(weapon)))
                }
                Event::Impact(hit) if !self.sees(hit.pos + hit.normal) => {
                    if !hit.broken {
                        continue;
                    }
                    Some((hit.pos, SoundKind::Break(hit.material)))
                }
                Event::Light { index } => {
                    let Some(light) = self.frame.map().lights.get(usize::from(index)) else {
                        continue;
                    };
                    (!self.sees(light.pos)).then_some((light.pos, SoundKind::Light))
                }
                Event::Hit { player, victim, .. }
                    if !self.has(victim)
                        || (player != crate::arena::destruction::COLLAPSE && !self.has(player)) =>
                {
                    continue
                }
                Event::Objective(
                    ObjectiveEvent::SupplyTaken { player, .. }
                    | ObjectiveEvent::BombTaken { player }
                    | ObjectiveEvent::BombDropped { player },
                ) if !self.has(player) => continue,
                _ => None,
            };
            if let Some((pos, kind)) = sound {
                if let Some(cue) = self.audible(viewer, pos, kind) {
                    sounds.push(cue);
                }
            } else {
                out.push((tick, event));
            }
        }
        steps.finish(sounds, tick, SoundKind::Step);
        portals.finish(sounds, tick, SoundKind::Portal);
    }

    fn audible(&self, listener: &Actor, pos: Point, kind: SoundKind) -> Option<Sound> {
        let ear = combat::aim_at(listener);
        if !listener.alive() {
            return None;
        }
        let path = self.frame.terrain().acoustics(ear, pos, kind.range())?;
        Some(Sound::from_path(self.frame.tick, kind, pos - ear, path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{
        net::{perspective, Peer, Replicator},
        steps::Surface,
        Arena, Settings, SOLO,
    };

    #[test]
    fn sound_octants_follow_the_nearest_compass_direction_in_every_quadrant() {
        for x in -170..=170 {
            for y in -170..=170 {
                let expected = if x * x + y * y < combat::HEIGHT.pow(2) {
                    Sound::CENTER
                } else {
                    let angle = f64::from(y).atan2(f64::from(x));
                    ((angle / std::f64::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as u8
                };
                assert_eq!(bearing(Point::new(x, y, 0)), expected, "{x}, {y}");
            }
        }
    }

    fn crowd() -> Frame {
        let mut settings = Settings::new(Mode::Lives);
        settings.seats = MAX_PLAYERS as u8;
        settings.map = 0;
        let mut frame = Arena::new(settings).unwrap().frame;
        frame.tick = 6;
        for actor in &mut frame.players {
            actor.spawn(Point::new(80, 260 + 2 * i32::from(actor.id), 0), 0);
        }
        frame
    }

    #[test]
    fn smoke_at_the_eye_hides_contacts_without_suppressing_the_owners_effects() {
        let mut frame = crowd();
        frame.players.truncate(2);
        frame.players[1].pos.y += combat::SMOKE_RADIUS * 2;
        let active = Sample::new(frame.clone());
        assert!(active.scope(Some(0), Some(0)).has(1));
        frame.smokes.push(crate::arena::Smoke {
            pos: frame.players[0].pos,
            expires: frame.tick + combat::SMOKE_TICKS / 2,
        });
        let sample = Sample::new(frame);
        for scope in [
            sample.event_scope(Some(0), Some(0)),
            sample.scope(Some(0), Some(0)),
        ] {
            assert!(!scope.has(1));
            assert!(scope.owns(0));
            assert!(!scope.owns(1));
            assert_eq!(scope.state().smokes, sample.frame.smokes);
        }
        assert!(sample.scope(None, None).has(1));
    }

    #[test]
    fn a_partial_peek_keeps_its_hit_visible_for_the_death_tick_only() {
        let mut frame = crowd();
        frame.players.truncate(2);
        frame.map = crate::arena::map_id("rooftops").unwrap();
        frame.players[0].spawn(Point::new(1996, 1560, 106), 0);
        frame.players[1].spawn(Point::new(1996, 1302, 0), 0);
        frame.players[0].weapon = Weapon::Sniper;
        let eye = combat::aim_at(&frame.players[0]);
        let center = combat::aim_at(&frame.players[1]);
        assert!(!combat::visible(&frame, eye, center));
        let target = combat::body_target(&frame, eye, center).unwrap();
        combat::Combat::default().step(
            &mut frame,
            &[crate::arena::Command {
                aim: target,
                fire: true,
                scoped: true,
                ..Default::default()
            }],
        );
        assert!(!frame.players[1].alive());
        let sees_hit = |f: &Frame| {
            let view = perspective(f, 0).0;
            assert!(view
                .events
                .iter()
                .any(|e| matches!(e, Event::Kill { victim: 1, .. })));
            let hit = view
                .events
                .iter()
                .any(|e| matches!(e, Event::Hit { victim: 1, .. }));
            assert_eq!(view.players[1].visible, hit);
            hit
        };
        assert!(sees_hit(&frame));
        frame.players[0].flash_until = frame.tick + 1;
        assert!(!sees_hit(&frame));
        frame.players[0].flash_until = 0;
        frame.smokes.push(crate::arena::Smoke {
            pos: frame.players[1].pos,
            expires: frame.tick + combat::SMOKE_TICKS / 2,
        });
        assert!(!sees_hit(&frame));
        frame.smokes.clear();
        frame.tick += 1;
        frame.events.clear();
        assert!(!perspective(&frame, 0).0.players[1].visible);
    }

    #[test]
    fn roaming_vampires_follow_the_viewer_and_observer_scope() {
        let mut frame = crowd();
        frame.players.truncate(2);
        frame.map = crate::arena::map_id("retail_exitus").unwrap();
        crate::arena::interactions::tick(&mut frame);
        frame.interactions.patrols[0].pos = Point::new(768, 672, 0);
        frame.players[0].pos = Point::new(608, 672, 0);
        frame.players[1].pos = Point::new(1720, 1350, 0);
        let sample = Sample::new(frame);
        for (seat, recipient, expected) in [
            (None, None, 1),
            (Some(0), Some(0), 1),
            (Some(1), Some(1), 0),
            (Some(1), Some(0), 0),
            (Some(0), Some(1), 1),
        ] {
            let state = sample.scope(seat, recipient).state();
            assert_eq!(
                state.interactions.patrols.len(),
                expected,
                "{seat:?} {recipient:?}"
            );
        }
    }

    #[test]
    fn sentry_watches_and_pipe_timers_only_reach_their_observers() {
        use crate::arena::{
            interactions::{on_break, Delivery, Watch},
            map_id,
        };

        let mut frame = crowd();
        frame.players.truncate(2);
        frame.map = map_id("retail_bedtime_story").unwrap();
        let map = frame.level();
        let sentry = &map.interactions.sentries[0];
        let lane = &sentry.lanes[0];
        frame.players[0].pos = Point::new(lane.muzzle.x + 32, lane.muzzle.y, 0);
        frame.players[1].pos = Point::new(map.width - 80, map.height - 80, 0);
        frame.interactions.watches.push(Watch {
            index: 0,
            lane: 0,
            start: frame.tick,
        });
        frame.events.push(Event::Shot {
            player: MAX_PLAYERS as u8,
            weapon: sentry.weapon,
            from: lane.muzzle,
            to: lane.muzzle + Point::new(280, 0, 0),
        });
        let sample = Sample::new(frame.clone());
        let near = sample.scope(Some(0), Some(0));
        let far = sample.scope(Some(1), Some(1));
        assert_eq!(near.state().interactions.watches.len(), 1);
        assert!(far.state().interactions.watches.is_empty());
        let mut events = Vec::new();
        near.events(&mut events, &mut Vec::new());
        assert_eq!(events.len(), 1);
        events.clear();
        far.events(&mut events, &mut Vec::new());
        assert!(events.is_empty());
        frame.destruction.harm(&map, sentry.body, u16::MAX);
        on_break(&mut frame, sentry.body);
        frame.interactions.watches.clear();
        let sample = Sample::new(frame.clone());
        assert_eq!(
            sample
                .scope(Some(0), Some(0))
                .state()
                .interactions
                .reactions
                .len(),
            1
        );
        assert!(sample
            .scope(Some(1), Some(1))
            .state()
            .interactions
            .reactions
            .is_empty());

        frame.map = map_id("retail_steel_works").unwrap();
        frame.destruction = Default::default();
        frame.interactions = Default::default();
        frame.events.clear();
        frame.interactions.shots.push(Delivery {
            owner: 0,
            inlet: 1,
            due: frame.tick + 120,
        });
        let sample = Sample::new(frame);
        assert!(sample
            .scope(Some(1), Some(1))
            .state()
            .interactions
            .shots
            .is_empty());
        for seat in [None, Some(0)] {
            let mine = sample.scope(seat, seat).state();
            assert_eq!(mine.interactions.shots.len(), 1);
        }
    }

    fn contact(player: u8, surface: Surface) -> Event {
        Event::Step {
            player,
            step: Step {
                surface,
                right: player % 2 == 0,
                light: false,
            },
        }
    }

    #[test]
    fn footfalls_and_hits_between_snapshots_only_check_their_participants() {
        let mut frame = crowd();
        frame.players[3].flash_until = frame.tick + crate::arena::HZ;
        frame.players[23].pos = Point::new(1024, 700, 0);
        frame.players[24].pos = Point::new(1450, 900, 0);
        frame.events = vec![
            contact(1, Surface::Stone),
            contact(24, Surface::Stone),
            Event::Dash { player: 23 },
            Event::Hit {
                player: 0,
                victim: 1,
                damage: 12,
            },
            Event::Hit {
                player: 0,
                victim: 24,
                damage: 12,
            },
        ];
        let sample = Sample::new(frame);
        let collect = |scope: Scope<'_>| {
            let mut events = Vec::new();
            let mut sounds = Vec::new();
            scope.events(&mut events, &mut sounds);
            (events, sounds)
        };
        for seat in [0, 1, 3, 23, 24] {
            let id = Some(seat);
            let before = collect(sample.event_scope(id, id));
            assert!(sample.visibility[usize::from(seat)].get().is_none());
            let full = collect(sample.scope(id, id));
            assert_eq!(before, full);
            assert_eq!(collect(sample.event_scope(id, id)), full);
        }
    }

    #[test]
    fn hidden_footfalls_do_not_disclose_a_surface_side_identity_or_precise_origin() {
        let mut frame = crowd();
        frame.players[0].flash_until = frame.tick + 1;
        let packets = |f: &Frame| {
            let mut host = Replicator::default();
            host.begin_tick(f);
            host.try_packets(&mut Peer::new(Some(0))).unwrap()
        };
        frame.events.push(contact(24, Surface::Stone));
        let old = packets(&frame);
        let (screen, sounds) = perspective(&frame, 0);
        assert!(screen.events.is_empty());
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0].kind, SoundKind::Step);
        assert!(!screen.players[24].visible);
        frame.events[0] = contact(25, Surface::Metal);
        assert_eq!(packets(&frame), old);
        frame.events.push(contact(23, Surface::Wood));
        assert_eq!(packets(&frame), old);
        frame.players[25].pos.y += steps::RANGE;
        frame.events.truncate(1);
        let (screen, sounds) = perspective(&frame, 0);
        assert!(screen.events.is_empty() && sounds.is_empty());
    }

    #[test]
    fn simultaneous_portals_are_bounded_anonymous_and_independent_at_each_end() {
        use crate::arena::net::{Client, DATAGRAM_LIMIT};
        let packets = |f: &Frame| {
            let mut host = Replicator::default();
            host.begin_tick(f);
            host.try_packets(&mut Peer::new(Some(0))).unwrap()
        };
        let mut frame = crowd();
        let baseline = packets(&frame);
        let event = |offset| Event::Portal {
            pos: Point::new(80, 260 + offset, 0),
        };
        frame.events = (0..2 * MAX_PLAYERS as i32).rev().map(event).collect();
        let (screen, _) = perspective(&frame, 0);
        assert_eq!(screen.events.len(), NEAREST);
        for i in 0..NEAREST as i32 {
            assert!(screen.events.contains(&event(i)));
        }
        let published = packets(&frame);
        assert!(published.len() <= baseline.len() + 1);
        let mut client = Client::new(Some(0));
        for part in published.iter().rev() {
            assert!(part.len() <= DATAGRAM_LIMIT);
            client.receive(part).unwrap();
        }
        assert_eq!(client.latest().unwrap().events, screen.events);
        let sample = Sample::new(frame.clone());
        let (mut out, mut sounds) = (Vec::new(), Vec::new());
        sample.scope(None, None).events(&mut out, &mut sounds);
        assert_eq!(out.len(), MAX_PLAYERS * 2);
        assert!(sounds.is_empty());

        frame.players[0].flash_until = frame.tick + 1;
        let (screen, sounds) = perspective(&frame, 0);
        assert!(screen.events.is_empty());
        assert!(sounds.len() <= usize::from(Sound::CENTER) + 1);
        assert!(sounds.iter().all(|s| s.kind == SoundKind::Portal));
        assert!(sounds.iter().any(|s| s.bearing == Sound::CENTER));
        frame.events = vec![event(60)];
        let (_, one) = perspective(&frame, 0);
        let masked = packets(&frame);
        frame.events = vec![event(59), event(58)];
        let (_, two) = perspective(&frame, 0);
        assert_eq!(one, two);
        assert_eq!(packets(&frame), masked);
    }

    #[test]
    fn dense_running_is_bounded_per_listener_and_unfiltered_for_broadcasts() {
        let mut frame = crowd();
        frame.events = frame
            .players
            .iter()
            .rev()
            .map(|p| contact(p.id, Surface::Wood))
            .collect();
        let (screen, sounds) = perspective(&frame, 0);
        assert!(sounds.is_empty());
        assert_eq!(screen.events.len(), NEAREST);
        for player in 0..NEAREST as u8 {
            assert!(screen.events.contains(&contact(player, Surface::Wood)));
        }
        frame.players[0].flash_until = frame.tick + 1;
        let (screen, sounds) = perspective(&frame, 0);
        assert_eq!(screen.events, [contact(0, Surface::Wood)]);
        assert_eq!(sounds.len(), 2);
        assert!(sounds.iter().all(|s| s.kind == SoundKind::Step));
        assert_eq!(frame.players[0].team, SOLO);
        let sample = Sample::new(frame);
        let mut events = Vec::new();
        let mut cues = Vec::new();
        sample.scope(None, None).events(&mut events, &mut cues);
        assert!(cues.is_empty());
        assert_eq!(events.len(), MAX_PLAYERS);
    }

    #[test]
    fn radio_is_identical_to_silence_on_the_opposing_wire_and_delayed_for_casters(
    ) -> anyhow::Result<()> {
        use crate::arena::{
            net::{Client, SPECTATOR_DELAY},
            Command, Radio,
        };
        let mut game = Arena::new(Settings::new(Mode::Competitive))?;
        let mut commands = vec![Command::default(); game.frame.players.len()];
        let mut host = Replicator::default();
        host.begin_tick(&game.frame);
        let mut peer = Peer::new(Some(2));
        let mut client = Client::new(Some(2));
        let update =
            |host: &Replicator, peer: &mut Peer, client: &mut Client| -> anyhow::Result<()> {
                let packets = host.try_packets(peer)?;
                for bytes in packets {
                    client.receive(&bytes)?;
                }
                let at = client.server_tick();
                peer.accept(&client.command(at + 1, Command::default()), at)?;
                Ok(())
            };
        game.step(&commands);
        host.begin_tick(&game.frame);
        update(&host, &mut peer, &mut client)?;
        commands[0] = Command {
            radio: Some(Radio::Mark),
            aim: Point::new(200, 400, 16),
            ..Command::default()
        };
        commands[1] = Command {
            radio: Some(Radio::Danger),
            aim: Point::new(1000, 400, 16),
            ..Command::default()
        };
        game.step(&commands);
        let sent = game.frame.tick;
        host.begin_tick(&game.frame);
        assert_eq!(game.frame.objectives.radio.len(), 2);
        let published = game.frame.objectives.radio.clone();
        let mut silent = game.frame.clone();
        silent.objectives.radio.retain(|call| call.team == 0);
        let mut alternate = Replicator::default();
        alternate.begin_tick(&silent);

        assert_eq!(
            host.try_packets(&mut Peer::new(Some(2)))?,
            alternate.try_packets(&mut Peer::new(Some(2)))?
        );
        for id in 0..4 {
            let (screen, cues) = perspective(&game.frame, id);
            assert!(cues.is_empty());
            assert_eq!(screen.objectives.radio, [published[id as usize % 2]]);
        }
        let watch = |host: &Replicator| -> anyhow::Result<Frame> {
            let mut observer = Client::new(None);
            for packet in host.try_packets(&mut Peer::new(None))? {
                observer.receive(&packet)?;
            }
            Ok(observer.latest().unwrap().clone())
        };
        assert!(watch(&host)?.objectives.radio.is_empty());
        commands.fill(Command::default());
        for _ in 0..4 {
            game.step(&commands);
            host.begin_tick(&game.frame);
        }
        update(&host, &mut peer, &mut client)?;
        assert_eq!(
            client.latest().unwrap().objectives.radio,
            silent.objectives.radio
        );
        while game.frame.tick < published[0].expires {
            game.step(&commands);
            host.begin_tick(&game.frame);
            if game.frame.tick == sent + SPECTATOR_DELAY - 1 {
                assert!(watch(&host)?.objectives.radio.is_empty());
            }
            if game.frame.tick == sent + SPECTATOR_DELAY {
                assert_eq!(watch(&host)?.objectives.radio, published);
            }
            if game.frame.tick.is_multiple_of(3) {
                update(&host, &mut peer, &mut client)?;
            }
        }
        update(&host, &mut peer, &mut client)?;
        assert!(client.latest().unwrap().objectives.radio.is_empty());
        Ok(())
    }
}
