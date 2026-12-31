mod community;
mod host;
mod model;
mod source;

#[cfg(test)]
mod tests;

use crate::engine::{EngineSimulation, LevelEvent, TICK_RATE};
use crate::luau_vm::Program;
use crate::{layer, FrameInputs, GameEvent, MapObstacle};
use anyhow::{anyhow, ensure, Context, Result};
pub use community::translate as translate_level_script;
pub(crate) use community::MAX_BYTES as MAX_LEVEL_SCRIPT_BYTES;
pub(crate) use host::{Host, HostNotification};
pub use model::*;
use serde::{Deserialize, Serialize};
pub use source::{content_hash, LevelSource, FIRST_LEVEL_RESOURCE, STOCK_LEVELS};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Deref, DerefMut};

const MAX_DISPATCHES: u32 = 65_536;
const MAX_STREAM_BYTES: usize = 4096;
const MAX_SCRIPT_PAYLOAD: usize = MAX_STREAM_BYTES - size_of::<u8>() - size_of::<u16>();

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct ZoneActor {
    bounds: MapObstacle,
    hitbox: MapObstacle,
    invisible: bool,
}

impl ZoneActor {
    fn at_slot(simulation: &EngineSimulation, slot: u8) -> Option<Self> {
        simulation.player(slot).map(|actor| Self {
            bounds: actor.bounds(),
            hitbox: if actor.is_alive {
                actor.hitbox_with(simulation.tunables)
            } else {
                MapObstacle::default()
            },
            invisible: actor.invisible,
        })
    }
}

impl LevelZone {
    fn update_actor(&mut self, slot: u8, actor: Option<ZoneActor>) -> Option<bool> {
        if slot >= 4 && self.flags & Self::INCLUDE_BOTS == 0 {
            return None;
        }
        let bit = if slot < 4 { slot } else { 9 + (127 - slot) };
        let mask = 1u32.wrapping_shl(bit.into());
        let inside = actor.is_some_and(|active| {
            (!active.invisible || self.flags & Self::INCLUDE_INVISIBLE != 0)
                && self.contains(active.hitbox)
        });
        if (self.occupants & mask != 0) == inside {
            return None;
        }
        self.occupants ^= mask;
        Some(inside)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelData {
    pub views: Vec<LevelView>,
    pub zones: Vec<LevelZone>,
    pub timers: Vec<Option<LevelTimer>>,
    pub effects: Vec<LevelEffect>,
    pub globals: BTreeMap<u8, GlobalVarValue>,
    pub preface: u32,
    pub music: u32,
    pub sound_bank: u32,
    pub role: LevelRole,
    pub now_ms: u64,
    pub stopped: bool,
    zone_actors: BTreeMap<u8, ZoneActor>,
    slots: BTreeMap<u8, u32>,
    layer: u8,
    streams: BTreeMap<i32, Stream>,
    comm_stream: i32,
    collections: BTreeMap<i32, Vec<u32>>,
    next_object: i32,
}

impl LevelData {
    fn view_index(&self, id: u32) -> Option<usize> {
        self.views.binary_search_by_key(&id, |view| view.id).ok()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelState {
    pub source: LevelSource,
    pub descriptor: LevelDescriptor,
    data: LevelData,
}

impl Deref for LevelState {
    type Target = LevelData;

    fn deref(&self) -> &LevelData {
        &self.data
    }
}

impl DerefMut for LevelState {
    fn deref_mut(&mut self) -> &mut LevelData {
        &mut self.data
    }
}

impl LevelState {
    pub(crate) fn from_checkpoint(
        source: LevelSource,
        descriptor: LevelDescriptor,
        data: LevelData,
    ) -> Self {
        Self {
            source,
            descriptor,
            data,
        }
    }

    fn new(source: LevelSource, role: LevelRole) -> Self {
        Self {
            descriptor: LevelDescriptor {
                key: source.map_key(),
                title: String::new(),
                version: 0,
                guid: String::new(),
            },
            source,
            data: LevelData {
                role,
                ..LevelData::default()
            },
        }
    }

    pub(crate) fn standalone() -> Self {
        Self::new(
            LevelSource::stock(STOCK_LEVELS[0]).unwrap(),
            LevelRole::Offline,
        )
    }

    pub fn map_key(&self) -> u32 {
        self.source.map_key()
    }
    pub fn content_hash(&self) -> Result<[u8; 32]> {
        self.source.content_hash()
    }
    pub(crate) fn hash_fields(&self) -> (&LevelDescriptor, &LevelData) {
        (&self.descriptor, &self.data)
    }

    pub fn view_at_slot(&self, slot: u8) -> Option<&LevelView> {
        let id = self.slots.get(&slot)?;
        self.views.get(self.view_index(*id)?)
    }

    fn sync_item_layer(&mut self, sim: &EngineSimulation, previous: &mut i64) {
        let current = sim.depth_sequence();
        if self.layer != layer::BY_DEPTH
            && current != *previous
            && sim
                .item_placements()
                .any(|(order, _)| order.unsigned_abs() > *previous as u64)
        {
            self.layer = layer::BY_DEPTH;
        }
        *previous = current;
    }

    fn update_zone_actor(&mut self, slot: u8, actor: Option<ZoneActor>) -> bool {
        let previous = match actor {
            Some(active) => self.zone_actors.insert(slot, active),
            None => self.zone_actors.remove(&slot),
        };
        previous != actor && !(self.stopped && (32..40).contains(&slot))
    }

    pub fn validate(&self) -> Result<()> {
        self.source.validate()?;
        ensure!(
            self.descriptor.key == self.map_key(),
            "inconsistent level key"
        );
        ensure!(
            self.views.len() <= 65536 && self.timers.len() <= 65536 && self.zones.len() <= 65536,
            "level capacity exceeded"
        );
        ensure!(self.layer <= layer::FOREGROUND, "invalid scene layer");
        ensure!(
            self.zone_actors
                .keys()
                .all(|slot| matches!(slot, 0..=3 | 32..=39 | 125..=127)),
            "invalid trace area actor"
        );
        ensure!(self.next_object <= 0, "invalid script handle counter");
        if self.preface != 0 {
            host::view_asset(&self.source, self.preface, ViewKind::Image).map_err(script_error)?;
        }
        let mut previous_id = 0;
        for view in &self.views {
            ensure!(
                view.id > previous_id
                    && view.id <= self.next_object.unsigned_abs()
                    && view.id <= i32::MAX as u32
                    && !self.source.has_resource(view.id)
                    && view.layer <= layer::FOREGROUND,
                "invalid level view"
            );
            previous_id = view.id;
            if view.slot != u8::MAX {
                ensure!(
                    self.slots.get(&view.slot) == Some(&view.id),
                    "invalid view binding"
                );
            }
            let animated = view.kind == ViewKind::Animation;
            ensure!(!view.playing || animated, "animation on a static view");
            if let Some(mask) = view.mask {
                host::view_asset(&self.source, mask, ViewKind::Image).map_err(script_error)?;
            }
            if matches!(view.kind, ViewKind::Image | ViewKind::Animation) {
                for resource in &view.resources {
                    host::view_asset(&self.source, *resource, view.kind).map_err(script_error)?;
                }
                let key = view.resource().context("invalid view track")?;
                let asset = self.source.asset(key).context("missing view asset")?;
                ensure!(
                    view.width == asset.width && view.height == asset.height,
                    "view dimensions disagree with its resource"
                );
                if animated {
                    ensure!(
                        view.frame < asset.frames.len()
                            && view.next_frame == (view.frame + 1) % asset.frames.len()
                            && view.last_frame_ms <= self.now_ms,
                        "invalid animation frame"
                    );
                }
            } else {
                ensure!(view.resources.is_empty(), "resource on a nonvisual view");
            }
        }
        for &slot in self.slots.keys() {
            ensure!(
                slot < 128
                    && self
                        .view_at_slot(slot)
                        .is_some_and(|view| view.slot == slot),
                "invalid level slot"
            );
        }
        for timer in self.timers.iter().flatten() {
            ensure!(
                timer.last_fire_ms >= -i64::from(u32::MAX)
                    && timer.last_fire_ms <= self.now_ms as i64,
                "invalid timer anchor"
            );
            ensure!(
                timer.suspended() == (timer.flags & LevelTimer::SUSPENDED != 0),
                "invalid timer suspension"
            );
        }
        for &id in self.streams.keys().chain(self.collections.keys()) {
            ensure!(
                id < 0 && id >= self.next_object && !self.source.has_resource(id as u32),
                "invalid script object handle"
            );
        }
        for (&id, stream) in &self.streams {
            ensure!(
                !self.collections.contains_key(&id)
                    && (!stream.script_released || self.comm_stream == id)
                    && stream.cursor <= stream.bytes.len()
                    && stream.bytes.len() <= MAX_STREAM_BYTES,
                "invalid level stream"
            );
        }
        ensure!(
            self.comm_stream == 0 || self.streams.contains_key(&self.comm_stream),
            "invalid receive stream"
        );
        Ok(())
    }

    pub(crate) fn invoke(
        &mut self,
        vm: &Program,
        simulation: &mut EngineSimulation,
        name: &str,
        args: &[i32],
    ) -> mlua::Result<i32> {
        self.invoke_with_spawns(vm, simulation, name, args, None)
    }

    fn invoke_with_spawns(
        &mut self,
        vm: &Program,
        simulation: &mut EngineSimulation,
        name: &str,
        args: &[i32],
        spawns: Option<&mut SpawnRequests>,
    ) -> mlua::Result<i32> {
        let mut host = Host::new(self, simulation);
        host.spawns = spawns;
        match name {
            "Start" | "EnterZone" | "LeaveZone" => host.linked = true,
            "Shutdown" => host.linked = false,
            _ => {}
        }
        vm.call(&mut host, name, args)
    }
}

pub struct LevelRuntime {
    program: Program,
    source: LevelSource,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SpawnRequests {
    pub vampires: bool,
    pub opponents: Vec<OpponentRequest>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct OpponentRequest {
    pub color: i32,
    pub hits: i32,
    pub speed_percent: i32,
    pub weapon: i32,
}

#[derive(Clone, Copy, Default)]
pub struct LevelIntro {
    pub elapsed_ms: u32,
    pub frame_interval_ms: Option<u32>,
    pub cursor_track_ended: bool,
}

fn script_error(error: mlua::Error) -> anyhow::Error {
    anyhow!(error.to_string())
}

impl LevelRuntime {
    fn open(source: &LevelSource) -> Result<Self> {
        let program = Program::new().map_err(script_error)?;
        program
            .load(source.script()?, &format!("level-{}", source.map_key()))
            .map_err(script_error)?;
        Ok(Self {
            program,
            source: source.clone(),
        })
    }

    fn call(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
        name: &str,
        arguments: &[i32],
    ) -> Result<i32> {
        self.call_with_spawns(state, simulation, name, arguments, None)
    }

    fn call_with_spawns(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
        name: &str,
        arguments: &[i32],
        spawns: Option<&mut SpawnRequests>,
    ) -> Result<i32> {
        ensure!(
            state.source == self.source,
            "level state belongs to another program"
        );
        state
            .invoke_with_spawns(&self.program, simulation, name, arguments, spawns)
            .map_err(script_error)
            .with_context(|| format!("level {} {name}", self.source.map_key()))
    }

    fn describe_into(&self, state: &mut LevelState, language: i32) -> Result<()> {
        self.call(state, &mut EngineSimulation::new(), "Describe", &[language])?;
        let text = |slot| match state.globals.get(&slot) {
            Some(GlobalVarValue::String(value)) => Ok(value.clone()),
            _ => Err(anyhow!("missing level description field {slot}")),
        };
        let version = match state.globals.get(&1) {
            Some(GlobalVarValue::Integer(version)) => *version,
            _ => return Err(anyhow!("missing level version")),
        };
        state.descriptor = LevelDescriptor {
            key: state.map_key(),
            title: text(0)?,
            version,
            guid: text(2)?,
        };
        Ok(())
    }

    pub fn describe(source: &LevelSource, language: i32) -> Result<LevelDescriptor> {
        let runtime = Self::open(source)?;
        let mut state = LevelState::new(source.clone(), LevelRole::Offline);
        runtime.describe_into(&mut state, language)?;
        Ok(state.descriptor)
    }

    pub fn catalog(language: i32) -> Result<Vec<LevelDescriptor>> {
        STOCK_LEVELS
            .into_iter()
            .map(|key| Self::describe(&LevelSource::stock(key)?, language))
            .collect()
    }

    pub fn load(
        map_key: u32,
        seed: u32,
        simulation: &mut EngineSimulation,
    ) -> Result<(Self, LevelState)> {
        Self::load_source(LevelSource::stock(map_key)?, seed, simulation)
    }

    pub fn load_source(
        source: LevelSource,
        seed: u32,
        simulation: &mut EngineSimulation,
    ) -> Result<(Self, LevelState)> {
        Self::load_with_role(source, seed, simulation, LevelRole::Offline)
    }

    pub fn load_with_role(
        source: LevelSource,
        seed: u32,
        simulation: &mut EngineSimulation,
        role: LevelRole,
    ) -> Result<(Self, LevelState)> {
        Self::load_with_intro(source, seed, simulation, role, LevelIntro::default())
    }

    pub fn load_with_intro(
        source: LevelSource,
        seed: u32,
        simulation: &mut EngineSimulation,
        role: LevelRole,
        intro: LevelIntro,
    ) -> Result<(Self, LevelState)> {
        Self::start(source, seed, simulation, role, intro, None)
    }

    pub fn load_for_editor(
        source: LevelSource,
        seed: u32,
        simulation: &mut EngineSimulation,
    ) -> Result<(Self, LevelState, SpawnRequests)> {
        let mut spawns = SpawnRequests::default();
        let (runtime, state) = Self::start(
            source,
            seed,
            simulation,
            LevelRole::Offline,
            LevelIntro::default(),
            Some(&mut spawns),
        )?;
        Ok((runtime, state, spawns))
    }

    fn start(
        source: LevelSource,
        seed: u32,
        simulation: &mut EngineSimulation,
        role: LevelRole,
        intro: LevelIntro,
        mut spawns: Option<&mut SpawnRequests>,
    ) -> Result<(Self, LevelState)> {
        let runtime = Self::open(&source)?;
        let mut state = LevelState::new(source, role);
        state.stopped = true;
        runtime.describe_into(&mut state, 0)?;
        simulation.begin_level_setup(state.map_key(), seed);
        state.now_ms = simulation.elapsed_ms();
        runtime.call_with_spawns(
            &mut state,
            simulation,
            "Initialize",
            &[],
            spawns.as_deref_mut(),
        )?;
        let mut depth = simulation.depth_sequence();
        simulation.prepare_level_start(intro.cursor_track_ended);
        state.sync_item_layer(simulation, &mut depth);
        runtime.advance_intro(&mut state, simulation, intro)?;
        runtime.call_with_spawns(&mut state, simulation, "Start", &[], spawns)?;
        runtime.update_zones(&mut state, simulation)?;
        simulation.finish_level_setup();
        state.stopped = false;
        let now = state.now_ms;
        for view in &mut state.views {
            view.play_on_attach(now);
        }
        Ok((runtime, state))
    }

    fn advance_intro(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
        intro: LevelIntro,
    ) -> Result<()> {
        if intro.elapsed_ms == 0
            || (!state.timers.iter().flatten().any(|t| !t.suspended())
                && !state.views.iter().any(|view| view.playing))
        {
            return Ok(());
        }
        ensure!(
            intro.frame_interval_ms != Some(0),
            "invalid intro frame interval"
        );
        let start = state.now_ms;
        let end = start + u64::from(intro.elapsed_ms);
        let mut frame = 0;
        while state.now_ms < end {
            frame += 1;
            ensure!(frame <= MAX_DISPATCHES, "too many level intro frames");
            let elapsed = match intro.frame_interval_ms {
                Some(interval) => u64::from(frame) * u64::from(interval),
                None => u64::from(frame) * 1000 / TICK_RATE,
            };
            state.now_ms = end.min(start + elapsed);
            self.advance_scene_timers(state, simulation)?;
        }
        state.now_ms = start;
        for timer in state.timers.iter_mut().flatten() {
            timer.last_fire_ms -= i64::from(intro.elapsed_ms);
        }
        for view in &mut state.views {
            view.last_frame_ms = start;
        }
        Ok(())
    }

    pub fn restore(state: &LevelState) -> Result<Self> {
        state.validate()?;
        Self::open(&state.source)
    }

    pub fn shutdown(
        &mut self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
    ) -> Result<()> {
        if !state.stopped {
            self.call(state, simulation, "Shutdown", &[])?;
            state.stopped = true;
            state.timers.clear();
            state.zones.clear();
            state.zone_actors.clear();
            let mines: BTreeSet<_> = state
                .views
                .iter()
                .filter(|view| view.inserted && view.kind == ViewKind::Mine)
                .map(|view| view.depth_order)
                .collect();
            simulation.state.mines.retain(|mine| {
                mine.owner_id != crate::NO_OWNER || !mines.contains(&mine.depth_order)
            });
            state.views.clear();
            state.slots.clear();
            state.streams.clear();
            state.comm_stream = 0;
            state.collections.clear();
            simulation.state.script_obstacles.clear();
        }
        Ok(())
    }

    pub fn hit(
        &self,
        state: &mut LevelState,
        sim: &mut EngineSimulation,
        victim: u8,
        attacker: u8,
        flags: u8,
    ) -> Result<i32> {
        if sim.player(victim).is_some() || state.view_at_slot(victim).is_none() {
            return Ok(0);
        }
        let credit = self.call(
            state,
            sim,
            "Hit",
            &[victim.into(), attacker.into(), (flags & 3).into()],
        )?;
        if credit != 0 {
            self.hit_success(state, sim, attacker, victim)?;
        }
        Ok(credit)
    }

    fn hit_success(
        &self,
        state: &mut LevelState,
        sim: &mut EngineSimulation,
        attacker: u8,
        victim: u8,
    ) -> Result<()> {
        if sim.player(attacker).is_none() && state.view_at_slot(attacker).is_some() {
            self.call(state, sim, "HitSuccess", &[attacker.into(), victim.into()])?;
        }
        Ok(())
    }

    pub fn receive(
        &self,
        state: &mut LevelState,
        sim: &mut EngineSimulation,
        payload: &[u8],
    ) -> Result<()> {
        ensure!(
            payload.len() <= MAX_SCRIPT_PAYLOAD,
            "script payload exceeds message size"
        );
        let handle = state.comm_stream;
        if let Some(stream) = state.streams.get_mut(&handle) {
            stream.bytes.clear();
            stream.bytes.extend_from_slice(payload);
            stream.cursor = 0;
            self.call(state, sim, "Receive", &[handle])?;
        }
        Ok(())
    }

    fn begin_tick(&self, state: &mut LevelState, simulation: &EngineSimulation) -> Result<bool> {
        ensure!(
            state.source == self.source,
            "level state belongs to another program"
        );
        state.effects.clear();
        Ok(!state.stopped && !simulation.state.round.paused)
    }

    fn dispatch_hit(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
        event: GameEvent,
    ) -> Result<bool> {
        match event {
            GameEvent::Hit {
                victim,
                attacker,
                flags,
            } => {
                self.hit(state, simulation, victim, attacker, flags)?;
                Ok(state.view_at_slot(victim).is_some())
            }
            GameEvent::HitSuccess { attacker, victim } => {
                self.hit_success(state, simulation, attacker, victim)?;
                Ok(true)
            }
            GameEvent::Death { victim, .. } => {
                state.layer = layer::BY_DEPTH;
                self.retest_actor(state, simulation, victim)?;
                Ok(true)
            }
            _ => Ok(true),
        }
    }

    pub fn step(
        &mut self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
        inputs: &[Option<FrameInputs>],
        delta_ms: u32,
    ) -> Result<()> {
        if !self.begin_tick(state, simulation)? {
            simulation.tick_with_elapsed(inputs, delta_ms);
            return Ok(());
        }
        let mut inline_events = Vec::new();
        let mut depth = simulation.depth_sequence();
        if simulation
            .state
            .mines
            .iter()
            .any(|mine| mine.armed && mine.owner_id == crate::NO_OWNER)
        {
            for view in state
                .views
                .iter()
                .filter(|view| view.inserted && view.kind == ViewKind::Mine && view.width > 0)
            {
                let pos = crate::Position::new(view.x, view.y);
                simulation
                    .mine_views
                    .insert(view.depth_order, (pos, view.scene_order()));
            }
        }
        let tick = simulation.tick_with_level(inputs, delta_ms, |sim, event| {
            state.sync_item_layer(sim, &mut depth);
            state.now_ms = sim.elapsed_ms();
            let first = sim.state.events.len();
            let result = match event {
                LevelEvent::Animate => {
                    self.advance_scene_timers(state, sim)?;
                    Ok(true)
                }
                LevelEvent::TraceActor(slot) => {
                    self.retest_actor(state, sim, slot)?;
                    Ok(true)
                }
                LevelEvent::Impact(index, _) | LevelEvent::InsertByDepth(index)
                    if inline_events.binary_search(&index).is_ok() =>
                {
                    Ok(true)
                }
                LevelEvent::InsertByDepth(_) => {
                    state.layer = layer::BY_DEPTH;
                    Ok(true)
                }
                LevelEvent::Impact(_, hit) => self.dispatch_hit(state, sim, hit),
            };
            inline_events.extend(first..sim.state.events.len());
            result
        });
        simulation.mine_views.clear();
        tick?;
        state.sync_item_layer(simulation, &mut depth);
        state.now_ms = simulation.elapsed_ms();
        self.finish_tick(state, simulation)
    }

    pub fn tick(
        &mut self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
        _expired: &[i32],
    ) -> Result<()> {
        if !self.begin_tick(state, simulation)? {
            return Ok(());
        }
        if state.layer != layer::BY_DEPTH
            && simulation
                .item_placements()
                .any(|(_, time)| time > state.now_ms)
        {
            state.layer = layer::BY_DEPTH;
        }
        state.now_ms = simulation.elapsed_ms();
        let simulated = simulation.state.events.len();
        let mut timers_pending = true;
        for index in 0..simulated {
            let event = simulation.state.events[index];
            if timers_pending && matches!(event, GameEvent::BonusEnded { .. }) {
                self.advance_scene_timers(state, simulation)?;
                timers_pending = false;
            }
            if let Some(slot) = event.zone_actor() {
                let mut actor = ZoneActor::at_slot(simulation, slot);
                if let Some(actor) = &mut actor {
                    match event {
                        GameEvent::Bonus { .. } => actor.invisible = true,
                        GameEvent::BonusEnded { .. } => actor.invisible = false,
                        _ => {}
                    }
                }
                self.trace_actor(state, simulation, slot, actor)?;
            }
        }
        if timers_pending {
            self.advance_scene_timers(state, simulation)?;
        }
        let mut muzzle_shot = false;
        for index in 0..simulated {
            let event = simulation.state.events[index];
            muzzle_shot |= event.fires_at_muzzle();
            if event.adds_entity() {
                state.layer = layer::BY_DEPTH;
            }
            self.dispatch_hit(state, simulation, event)?;
        }
        if muzzle_shot {
            state.layer = layer::BY_DEPTH;
        }
        self.finish_tick(state, simulation)
    }

    fn finish_tick(&self, state: &mut LevelState, simulation: &mut EngineSimulation) -> Result<()> {
        self.update_zones(state, simulation)?;
        if simulation
            .state
            .events
            .iter()
            .any(|event| matches!(event, GameEvent::Explosion { .. }))
        {
            let live: BTreeSet<_> = simulation
                .state
                .mines
                .iter()
                .filter(|mine| mine.owner_id == crate::NO_OWNER)
                .map(|mine| mine.depth_order)
                .collect();
            let data = &mut state.data;
            data.views.retain(|view| {
                if view.kind != ViewKind::Mine || !view.inserted || live.contains(&view.depth_order)
                {
                    return true;
                }
                data.slots.remove(&view.slot);
                if view.collision.is_some() {
                    simulation.set_script_obstacle(view.id, view.slot, None, false);
                }
                false
            });
        }
        Ok(())
    }

    fn advance_scene_timers(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
    ) -> Result<()> {
        self.advance_timers(state, simulation)?;
        self.advance_animations(state, simulation)
    }

    fn update_zones(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
    ) -> Result<()> {
        if state.zones.is_empty() {
            return Ok(());
        }
        for slot in (0u8..4).rev().chain(32..40).chain(125..128) {
            if simulation.player(slot).is_some_and(|actor| !actor.is_alive) {
                continue;
            }
            self.retest_actor(state, simulation, slot)?;
        }
        Ok(())
    }

    fn retest_actor(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
        slot: u8,
    ) -> Result<()> {
        if state.zones.is_empty() {
            return Ok(());
        }
        let actor = ZoneActor::at_slot(simulation, slot);
        self.trace_actor(state, simulation, slot, actor)
    }

    fn trace_actor(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
        slot: u8,
        actor: Option<ZoneActor>,
    ) -> Result<()> {
        if state.zones.is_empty() || !state.update_zone_actor(slot, actor) {
            return Ok(());
        }
        for i in (0..state.zones.len()).rev() {
            let zone = &mut state.zones[i];
            if let Some(inside) = zone.update_actor(slot, actor) {
                let id = zone.id;
                let event = if inside { "EnterZone" } else { "LeaveZone" };
                self.call(state, simulation, event, &[id, slot.into()])?;
            }
        }
        Ok(())
    }

    fn advance_timers(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
    ) -> Result<()> {
        let now = state.now_ms;
        for index in (0..state.timers.len()).rev() {
            let mut fired = 0;
            while let Some(timer) = state.timers[index].as_mut() {
                let next = timer.next_fire_ms();
                if timer.suspended() || next > now as i64 {
                    break;
                }
                fired += 1;
                ensure!(
                    fired <= MAX_DISPATCHES,
                    "level timer {index} did not advance"
                );
                timer.last_fire_ms = next;
                self.call(state, simulation, "Timer", &[index as i32])?;
                let Some(timer) = state.timers[index].as_ref() else {
                    break;
                };
                if timer.flags & LevelTimer::REPEAT == 0 {
                    state.timers[index] = None;
                    break;
                }
            }
        }
        Ok(())
    }

    fn advance_animations(
        &self,
        state: &mut LevelState,
        simulation: &mut EngineSimulation,
    ) -> Result<()> {
        let last_id = state.views.last().map_or(0, |view| view.id);
        let mut index = 0;
        'views: while let Some(view) = state.views.get(index) {
            let id = view.id;
            if id > last_id {
                break;
            }
            let mut advances = 0;
            loop {
                let view = &state.views[index];
                if !view.playing {
                    break;
                }
                let track = state
                    .source
                    .asset(view.resource().context("animation has no track")?)
                    .context("missing animation resource")?;
                let delay = track.frames[view.frame].duration_ms.max(1);
                let next = view.last_frame_ms.saturating_add(delay.into());
                if next > state.now_ms {
                    break;
                }
                advances += 1;
                ensure!(advances <= MAX_DISPATCHES, "animation did not advance");
                let (markers, finished) = {
                    let mut host = Host::new(state, simulation);
                    host.advance_frame(index, next).map_err(script_error)?
                };
                for marker in markers {
                    let Some(slot) = state.views[index].notification_slot(!state.stopped) else {
                        break;
                    };
                    self.call(
                        state,
                        simulation,
                        "ImageNotify",
                        &[slot.into(), marker.into()],
                    )?;
                    index = state.views.partition_point(|view| view.id < id);
                    if state.views.get(index).is_none_or(|view| view.id != id) {
                        continue 'views;
                    }
                }
                if finished
                    && state.views[index].playing
                    && state.views[index].last_frame_ms == next
                {
                    state.views[index].playing = false;
                    if let Some(slot) = state.views[index].notification_slot(!state.stopped) {
                        self.call(
                            state,
                            simulation,
                            "ImageNotify",
                            &[slot.into(), u16::MAX.into()],
                        )?;
                        index = state.views.partition_point(|view| view.id <= id);
                        continue 'views;
                    }
                }
            }
            index += 1;
        }
        Ok(())
    }
}

pub fn preface(key: u32) -> Result<u32> {
    let (_, state) = LevelRuntime::load(key, 0, &mut EngineSimulation::new())?;
    Ok(state.preface)
}
