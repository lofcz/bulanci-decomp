use super::super::{
    combat::{self, Combat, HEIGHT, RADIUS},
    destruction::{State, Terrain},
    Actor, Command, Frame, Phase, Point, Projectile, HZ,
};
use super::{
    interest::bit, packet::Receiver, peer, Feed, Snapshot, Sound, Stamp, HISTORY, INTERPOLATION,
    MAX_LEAD, SNAPSHOT_INTERVAL, SPECTATOR_DELAY,
};
use anyhow::{ensure, Result};
use std::collections::VecDeque;

const SMOOTH_TICKS: u32 = HZ / 10;
const MAX_CORRECTION: i64 = 64;
const MAX_INTERPOLATION: i64 = 192;

struct Received {
    stamp: Stamp,
    visible: u128,
    frame: Frame,
}

pub struct Client {
    seat: Option<u8>,
    feed: Feed,
    follow: Option<u8>,
    receiver: Receiver,
    frames: VecDeque<Received>,
    pending: VecDeque<(u32, Command)>,
    sounds: Vec<Sound>,
    missing: Option<u32>,
    restoring: bool,
    correction: Point,
    local_grenades: Vec<u32>,
}

impl Client {
    pub fn new(seat: Option<u8>) -> Self {
        Self {
            seat,
            feed: seat.map_or(Feed::Delayed, Feed::Playing),
            follow: None,
            receiver: Receiver::default(),
            frames: VecDeque::new(),
            pending: VecDeque::new(),
            sounds: Vec::new(),
            missing: None,
            restoring: false,
            correction: Point::default(),
            local_grenades: Vec::new(),
        }
    }

    pub(crate) fn reconnect(&mut self) {
        self.receiver = Receiver::default();
        self.pending.clear();
        self.local_grenades.clear();
        self.correction = Point::default();
        self.sounds.clear();
        self.missing = None;
        self.restoring = true;
        self.frames.drain(..self.frames.len().saturating_sub(1));
    }

    pub fn feed(&self) -> Feed {
        self.feed
    }

    pub fn follow(&mut self, preferred: Option<u8>) {
        self.follow = preferred
            .filter(|id| self.seat.is_some() && usize::from(*id) < super::super::MAX_PLAYERS);
    }

    pub fn latest(&self) -> Option<&Frame> {
        self.frames.back().map(|f| &f.frame)
    }

    pub fn sounds(&self) -> &[Sound] {
        &self.sounds
    }

    pub fn server_tick(&self) -> u32 {
        self.frames.back().map_or(0, |f| f.stamp.tick)
    }

    pub(crate) fn needs_ack(&self, last_ack: u32) -> bool {
        self.missing.is_some() || self.server_tick() != last_ack
    }

    pub fn input_lead(&self) -> u32 {
        self.frames
            .back()
            .map_or(peer::MIN_LEAD.into(), |f| f.stamp.lead.into())
    }

    pub fn latency_ticks(&self) -> u32 {
        self.frames.back().map_or(0, |f| f.stamp.latency.into())
    }

    pub fn jitter_ticks(&self) -> u32 {
        self.frames.back().map_or(0, |f| f.stamp.jitter.into())
    }

    pub fn command(&mut self, tick: u32, mut input: Command) -> Vec<u8> {
        let ack = if self.restoring {
            peer::Ack::Waiting
        } else if let Some(tick) = self.missing {
            peer::Ack::Missing(tick)
        } else if let Some(last) = self.frames.back() {
            peer::Ack::Received(last.stamp.tick)
        } else {
            peer::Ack::Waiting
        };
        if self.seat.is_none() {
            input = Command::default();
        } else {
            if !matches!(self.feed, Feed::Playing(_)) {
                input = peer::vote_only(input);
            }
            input.rewind = 0;
            if self.pending.back().is_none_or(|(t, _)| tick > *t) {
                self.pending.push_back((tick, input));
                while self.pending.len() > usize::from(MAX_LEAD) {
                    self.pending.pop_front();
                }
            } else if let Some((_, cmd)) = self.pending.iter().rev().find(|(t, _)| tick == *t) {
                input = *cmd;
            }
        }
        peer::transmit(ack, self.follow, tick, input, &self.pending)
    }

    pub fn receive(&mut self, bytes: &[u8]) -> Result<bool> {
        let previous = self.frames.back().map(|f| f.stamp.tick);
        let Some((stamp, data)) = self.receiver.accept(bytes, previous)? else {
            return Ok(false);
        };
        ensure!(
            (peer::MIN_LEAD..=MAX_LEAD).contains(&stamp.lead),
            "invalid lead"
        );
        let age = u32::from(stamp.baseline_age);
        ensure!(age <= HISTORY && age <= stamp.tick, "invalid baseline");
        ensure!(!self.restoring || age == 0, "missing resume baseline");
        let prior = if age > 0 {
            let Some(frame) = self
                .frames
                .iter()
                .rev()
                .find(|f| f.stamp.tick == stamp.tick - age)
            else {
                self.missing = Some(stamp.tick);
                return Ok(false);
            };
            Some(&frame.frame)
        } else {
            None
        };
        let Snapshot {
            feed,
            mut state,
            events,
            mut sounds,
        } = Snapshot::decode(&data, prior)?;
        ensure!(
            feed.valid(self.seat, &state, stamp.tick),
            "invalid arena feed"
        );
        let changed = self
            .latest()
            .is_some_and(|prev| prev.seed != state.seed || prev.mode != state.mode);
        let switched = feed != self.feed;
        ensure!(!(changed || switched) || age == 0, "missing feed baseline");
        let prior_tick = self.latest().map(|f| f.tick);
        if changed {
            self.pending.clear();
        } else if switched {
            self.pending.retain_mut(|(_, cmd)| {
                *cmd = peer::vote_only(*cmd);
                cmd.vote != super::super::VoteCommand::None
            });
        }
        if changed || switched {
            self.frames.clear();
            self.correction = Point::default();
        }
        if self
            .latest()
            .is_none_or(|f| f.map != state.map || f.round != state.round)
        {
            self.local_grenades.clear();
        } else {
            self.local_grenades
                .retain(|id| state.ordnance.iter().any(|p| *id == p.id));
        }
        self.feed = feed;
        let last = self
            .frames
            .back()
            .filter(|f| {
                self.seat.is_some() || f.stamp.tick >= f.frame.tick.saturating_add(SPECTATOR_DELAY)
            })
            .map(|f| f.frame.tick)
            .or_else(|| prior_tick.filter(|t| switched && !changed && *t <= state.tick));
        let fresh = |tick| last.is_none_or(|t| t < tick) && tick <= state.tick;
        state.events.extend(
            events
                .into_iter()
                .filter(|(t, _)| fresh(*t))
                .map(|(_, event)| event),
        );
        sounds.retain(|sound| fresh(sound.tick));
        self.sounds = sounds;
        self.correction = self.reconcile(&mut state);
        self.pending.retain(|(tick, _)| *tick > stamp.tick);
        self.frames.push_back(Received {
            stamp,
            visible: state
                .players
                .iter()
                .filter(|p| p.visible)
                .fold(0, |mask, p| mask | bit(p.id)),
            frame: state,
        });
        while self
            .frames
            .front()
            .is_some_and(|f| stamp.tick - f.stamp.tick > HISTORY)
        {
            self.frames.pop_front();
        }
        self.missing = None;
        self.restoring = false;
        Ok(true)
    }

    fn reconcile(&mut self, state: &mut Frame) -> Point {
        let Some(id) = self.seat else {
            return Point::default();
        };
        let Some(&(target, _)) = self.pending.back() else {
            return Point::default();
        };
        let Some(prev) = self.frames.back_mut().map(|f| &mut f.frame) else {
            return Point::default();
        };
        if state.map != prev.map
            || state.seed != prev.seed
            || state.mode != prev.mode
            || state.round != prev.round
            || state.phase != Phase::Live
            || prev.phase != Phase::Live
            || state.tick.saturating_sub(prev.tick) > u32::from(MAX_LEAD)
            || state.tick > target
            || target.saturating_sub(prev.tick) > u32::from(MAX_LEAD)
        {
            return Point::default();
        }
        let Some(old) = predict(prev, id, &self.pending, target, &self.local_grenades) else {
            return Point::default();
        };
        for (_, shot) in old.grenades {
            if !self.local_grenades.contains(&shot.id)
                && state
                    .ordnance
                    .iter()
                    .any(|p| p.id == shot.id && p.velocity != Point::default())
            {
                self.local_grenades.push(shot.id);
            }
        }
        let old = old.actor;
        let corrected =
            predict(state, id, &self.pending, target, &self.local_grenades).map(|p| p.actor);
        let Some(next) = corrected
            .as_ref()
            .or_else(|| state.player(id))
            .filter(|p| p.alive())
        else {
            return Point::default();
        };
        if old.spawned != next.spawned || old.pos.distance_squared(next.pos) > MAX_CORRECTION.pow(2)
        {
            return Point::default();
        }
        let remaining = fade(self.correction, (state.tick - prev.tick) as f64);
        let offset = old.pos - next.pos + remaining;
        if offset.distance_squared(Point::default()) > MAX_CORRECTION.pow(2) {
            Point::default()
        } else {
            offset
        }
    }

    pub fn view(&self, render_tick: f64) -> Option<Frame> {
        let mut frame = self.latest()?.clone();
        let mut local_grenades = self.local_grenades.clone();
        if let (Some(id), Some(&(tick, _))) = (self.seat, self.pending.back()) {
            if let Some(predicted) = predict(&mut frame, id, &self.pending, tick, &local_grenades) {
                frame.players[usize::from(id)] = predicted.actor;
                for (i, p) in predicted.grenades {
                    frame.ordnance[i] = p;
                    if !local_grenades.contains(&p.id) {
                        local_grenades.push(p.id);
                    }
                }
                if let Some(state) = predicted.damage {
                    frame.destruction = state;
                }
            }
        }
        if let Some(id) = self.seat {
            let error = fade(self.correction, render_tick - f64::from(self.server_tick()));
            let player = &frame.players[usize::from(id)];
            let display = player.pos + error;
            if error != Point::default() && can_smooth(&frame, id, display) {
                frame.players[usize::from(id)].pos = display;
            }
        }
        if frame.phase != Phase::Live {
            return Some(frame);
        }
        let time = render_tick - f64::from(INTERPOLATION);
        let right = self
            .frames
            .partition_point(|f| f64::from(f.stamp.tick) < time);
        if right >= self.frames.len() {
            return Some(frame);
        }
        let a = &self.frames[right.saturating_sub(1)];
        let b = &self.frames[right];
        let span = b.stamp.tick - a.stamp.tick;
        let alpha = if span == 0 {
            0.0
        } else {
            ((time - f64::from(a.stamp.tick)) / f64::from(span)).clamp(0.0, 1.0)
        };
        if span <= 2 * SNAPSHOT_INTERVAL {
            let continuous = self
                .frames
                .range(right..)
                .fold(u128::MAX, |mask, f| mask & f.visible);
            blend(
                &mut frame,
                &a.frame,
                &b.frame,
                alpha,
                self.seat,
                continuous,
                &local_grenades,
            );
        }
        Some(frame)
    }
}

pub fn interpolate(frame: &mut Frame, a: &Frame, b: &Frame, alpha: f64, local: Option<u8>) {
    blend(frame, a, b, alpha, local, u128::MAX, &[]);
}

fn crosses_player(from: Point, to: Point, player: Point) -> bool {
    let diameter = 2 * RADIUS;
    if player.z + HEIGHT <= from.z.min(to.z)
        || player.z - HEIGHT >= from.z.max(to.z)
        || player.x + diameter <= from.x.min(to.x)
        || player.x - diameter >= from.x.max(to.x)
        || player.y + diameter <= from.y.min(to.y)
        || player.y - diameter >= from.y.max(to.y)
    {
        return false;
    }
    let origin = from - player;
    let path = to - from;
    let [x, y, z] = [origin.x, origin.y, origin.z].map(i64::from);
    let [dx, dy, dz] = [path.x, path.y, path.z].map(i64::from);
    let mut span = (dx * dx + dy * dy).max(1);
    let mut at = (-(x * dx + y * dy)).clamp(0, span);
    let height = z * span + dz * at;
    if height.abs() >= i64::from(HEIGHT) * span {
        at = (i64::from(HEIGHT) * height.signum() - z) * dz.signum();
        span = dz.abs();
    }
    let dx = x * span + dx * at;
    let dy = y * span + dy * at;
    dx * dx + dy * dy < (i64::from(diameter) * span).pow(2)
}

fn can_smooth(frame: &Frame, id: u8, pos: Point) -> bool {
    let origin = frame.players[usize::from(id)].pos;
    frame.terrain().clear_pose(origin, pos)
        && !frame.players.iter().any(|other| {
            other.id != id
                && other.visible
                && other.alive()
                && crosses_player(origin, pos, other.pos)
        })
}

fn sample_environment(frame: &mut Frame, sample: &Frame, tick: u32) {
    frame.broken_lights = sample.broken_lights;
    if frame.destruction != sample.destruction {
        frame.destruction.clone_from(&sample.destruction);
    }
    frame.interactions.clone_from(&sample.interactions);
    let elapsed = frame.tick.saturating_sub(tick);
    frame.destruction.rebase_falls(tick, frame.tick);
    if let Some(field) = &mut frame.interactions.minefield {
        field.start = field.start.saturating_add(elapsed);
    }
    for watch in &mut frame.interactions.watches {
        watch.start = watch.start.saturating_add(elapsed);
    }
    for reaction in &mut frame.interactions.reactions {
        reaction.start = reaction.start.saturating_add(elapsed);
        reaction.detached = reaction.detached.map(|start| start.saturating_add(elapsed));
    }
    for patrol in &mut frame.interactions.patrols {
        patrol.start = patrol.start.saturating_add(elapsed);
        for stamp in [
            &mut patrol.spawned,
            &mut patrol.shot_at,
            &mut patrol.hurt_at,
        ] {
            if *stamp != 0 {
                *stamp = stamp.saturating_add(elapsed);
            }
        }
    }
    for shot in &mut frame.interactions.shots {
        shot.due = shot.due.saturating_add(elapsed);
    }
}

fn blend(
    frame: &mut Frame,
    a: &Frame,
    b: &Frame,
    alpha: f64,
    local: Option<u8>,
    continuous: u128,
    local_grenades: &[u32],
) {
    if [a, b].iter().any(|f| {
        f.map != frame.map || f.round != frame.round || f.seed != frame.seed || f.mode != frame.mode
    }) {
        return;
    }
    let alpha = alpha.clamp(0.0, 1.0);
    let sample = if alpha < 1. { a } else { b };
    let local_pos = local
        .and_then(|id| frame.player(id))
        .filter(|player| player.alive())
        .map(|player| player.pos);
    let local_live = local_pos.is_some();
    if !local_live {
        let span = b.tick.saturating_sub(a.tick);
        let tick = a.tick + (f64::from(span) * alpha) as u32;
        sample_environment(frame, sample, tick);
    }
    let history = sample.terrain();
    let level = frame.level();
    let mut rendered = Terrain::new(&level, &frame.destruction);
    rendered.tick = frame.tick;
    let different_cover = frame.destruction != sample.destruction;
    for player in &mut frame.players {
        if Some(player.id) == local
            || !player.visible
            || !player.alive()
            || bit(player.id) & continuous == 0
        {
            continue;
        }
        let Some(left) = a.player(player.id) else {
            continue;
        };
        let Some(right) = b.player(player.id) else {
            continue;
        };
        let continuous = |p: &Actor| p.alive() && p.visible && p.spawned == player.spawned;
        if continuous(left)
            && continuous(right)
            && left.pos.distance_squared(right.pos) <= MAX_INTERPOLATION.pow(2)
        {
            let candidate = lerp(left.pos, right.pos, alpha);
            let pos = if alpha >= 1.
                || left.pos == candidate
                || history.clear_pose(left.pos, candidate)
            {
                candidate
            } else {
                left.pos
            };
            if (different_cover && !rendered.fits(pos))
                || local_pos.is_some_and(|origin| crosses_player(pos, pos, origin))
            {
                continue;
            }
            player.pos = pos;
            player.aim = lerp(left.aim, right.aim, alpha);
        }
    }
    for actor in &mut frame.interactions.patrols {
        if !actor.alive() {
            continue;
        }
        let current = |group: &Frame| {
            group
                .interactions
                .patrols
                .iter()
                .find(|v| v.id == actor.id && v.alive())
                .copied()
        };
        let (Some(left), Some(right)) = (current(a), current(b)) else {
            continue;
        };
        if left.spawned != right.spawned
            || (local_live && actor.spawned != right.spawned)
            || left.pos.distance_squared(right.pos) > MAX_INTERPOLATION.pow(2)
        {
            continue;
        }
        let next = lerp(left.pos, right.pos, alpha);
        if (alpha >= 1. || left.pos == next || history.clear_pose(left.pos, next))
            && (!different_cover || rendered.fits(next))
        {
            actor.pos = next;
        }
    }
    let mut before = a.ordnance.iter().peekable();
    let mut after = b.ordnance.iter().peekable();
    for shot in &mut frame.ordnance {
        if local_grenades.contains(&shot.id) {
            continue;
        }
        while before.next_if(|s| s.id < shot.id).is_some() {}
        while after.next_if(|s| s.id < shot.id).is_some() {}
        let Some(left) = before.peek().filter(|s| s.id == shot.id) else {
            continue;
        };
        let Some(right) = after.peek().filter(|s| s.id == shot.id) else {
            continue;
        };
        shot.pos = lerp(left.pos, right.pos, alpha);
    }
}

struct Prediction {
    actor: Actor,
    damage: Option<State>,
    grenades: Vec<(usize, Projectile)>,
}

fn can_block_warp(frame: &Frame, player: &Actor, ticks: u32, entry: Point, landing: Point) -> bool {
    let pos = player.pos;
    let speed = player
        .velocity
        .x
        .unsigned_abs()
        .max(player.velocity.y.unsigned_abs())
        .max(combat::run_speed() as u32);
    let travel = speed
        .saturating_mul(ticks)
        .div_ceil(combat::SUBPIXEL as u32);
    let vertical = player
        .velocity
        .z
        .unsigned_abs()
        .saturating_mul(ticks)
        .saturating_add(combat::gravity() as u32 * ticks * ticks / 2)
        .div_ceil(combat::SUBPIXEL as u32);
    let span = travel + (2 * RADIUS) as u32;
    let reaches = |point: Point| {
        pos.x.abs_diff(point.x) < span
            && pos.y.abs_diff(point.y) < span
            && pos.z.abs_diff(point.z) < vertical + HEIGHT as u32
    };
    if reaches(entry) || reaches(landing) {
        return true;
    }
    let portals = &frame.map().interactions.portals;
    portals.iter().any(|portal| {
        let edge = Point::new(
            pos.x.clamp(portal.min.x, portal.max.x),
            pos.y.clamp(portal.min.y, portal.max.y),
            pos.z.clamp(portal.min.z, portal.max.z),
        );
        edge != pos
            && pos.x.abs_diff(edge.x) <= travel
            && pos.y.abs_diff(edge.y) <= travel
            && pos.z.abs_diff(edge.z) <= vertical
            && portal
                .exits
                .iter()
                .any(|&i| portals[usize::from(i)].landing == landing)
    })
}

fn known_exit(frame: &Frame, actor: &Actor, baseline: u32, entry: Point, landing: Point) -> bool {
    let mut hidden = false;
    for other in frame
        .players
        .iter()
        .filter(|p| p.id != actor.id && p.alive())
    {
        if !other.visible {
            hidden = true;
        } else if can_block_warp(frame, other, frame.tick - baseline, entry, landing) {
            return false;
        }
    }
    if !hidden {
        return true;
    }
    let eye = combat::aim_at(actor);
    let target = landing + Point::new(0, 0, HEIGHT / 2);
    actor.flash_until <= baseline
        && eye.distance_squared(target) <= i64::from(combat::view_range(actor.weapon)).pow(2)
        && combat::visible(frame, eye, target)
}

fn predict(
    frame: &mut Frame,
    id: u8,
    pending: &VecDeque<(u32, Command)>,
    through: u32,
    local_grenades: &[u32],
) -> Option<Prediction> {
    let mut actor = frame.player(id)?.clone();
    if frame.phase != Phase::Live || !actor.alive() || through <= frame.tick {
        return None;
    }
    let start = frame.tick;
    let end = through.min(start.saturating_add(u32::from(MAX_LEAD)));
    let mut inputs = pending
        .iter()
        .copied()
        .filter(|(tick, _)| *tick > start)
        .peekable();
    let mut held = Command::default();
    let mut baseline = None;
    let mut grenades = Vec::new();
    if !local_grenades.is_empty() {
        for (i, p) in frame.ordnance.iter().enumerate() {
            if local_grenades.contains(&p.id) {
                grenades.push((i, *p));
            }
        }
    }
    for tick in start + 1..=end {
        let cmd = if let Some((_, cmd)) = inputs.next_if(|(t, _)| *t == tick) {
            held = cmd;
            cmd
        } else {
            peer::hold(held, inputs.peek().map(|(_, cmd)| cmd))
        };
        frame.tick = tick;
        let movement = Combat::predict_contacts(frame, &mut actor, cmd);
        for hit in movement.impacts {
            if let Some(part) = hit.part {
                baseline.get_or_insert_with(|| frame.destruction.clone());
                let map = frame.level();
                frame
                    .destruction
                    .harm_at(&map, part, hit.energy, frame.tick);
            }
        }
        for (index, velocity) in movement.kicks {
            if !grenades.iter().any(|(i, _)| *i == index) {
                grenades.push((index, frame.ordnance[index]));
            }
            frame.ordnance[index].velocity = velocity;
        }
        if frame.destruction.has_falls() {
            baseline.get_or_insert_with(|| frame.destruction.clone());
            let events = frame.events.len();
            std::mem::swap(&mut actor, &mut frame.players[usize::from(id)]);
            crate::arena::destruction::settle(frame, Some(id));
            std::mem::swap(&mut actor, &mut frame.players[usize::from(id)]);
            frame.events.truncate(events);
        }
        if !grenades.is_empty() {
            std::mem::swap(&mut actor, &mut frame.players[usize::from(id)]);
            for &(index, _) in &grenades {
                let mut flight = frame.ordnance[index];
                if let Some(damage) = flight.predict_kick(frame) {
                    let before = std::mem::replace(&mut frame.destruction, damage);
                    baseline.get_or_insert(before);
                }
                frame.ordnance[index] = flight;
            }
            std::mem::swap(&mut actor, &mut frame.players[usize::from(id)]);
        }
        if let Some(entry) = movement.portal_entry {
            if !known_exit(
                frame,
                &frame.players[usize::from(id)],
                start,
                entry,
                actor.pos,
            ) {
                actor.aim = actor.aim + (entry - actor.pos);
                actor.pos = entry;
                break;
            }
        }
    }
    if baseline.is_some() {
        frame.destruction.rebase_falls(frame.tick, start);
    }
    frame.tick = start;
    let damage = baseline.map(|original| std::mem::replace(&mut frame.destruction, original));
    for (index, shot) in &mut grenades {
        std::mem::swap(shot, &mut frame.ordnance[*index]);
    }
    Some(Prediction {
        actor,
        damage,
        grenades,
    })
}

fn fade(correction: Point, elapsed: f64) -> Point {
    lerp(
        correction,
        Point::default(),
        (elapsed / f64::from(SMOOTH_TICKS)).clamp(0.0, 1.0),
    )
}

fn lerp(from: Point, to: Point, alpha: f64) -> Point {
    let mix = |a: i32, b: i32| (f64::from(a) * (1.0 - alpha) + f64::from(b) * alpha).round() as i32;
    Point::new(mix(from.x, to.x), mix(from.y, to.y), mix(from.z, to.z))
}
