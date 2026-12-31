use super::*;
use crate::{MapObstacle, Mine, Position, NO_OWNER};
use mlua::{Error, FromLua, Lua, MultiValue, Result, Value};

pub(crate) enum HostNotification {
    Image(u32, u16),
    ResumeAnimation {
        id: u32,
        repeat: bool,
    },
    ContinueSeek {
        id: u32,
        target: usize,
        remaining: usize,
    },
    EnterZone(i32, u8),
    LeaveZone(i32, u8),
    Hit {
        victim: u8,
        attacker: u8,
        flags: u8,
    },
    HitSuccess {
        attacker: u8,
        victim: u8,
    },
    FinishShot(LevelEffect),
}

pub(crate) struct Host<'a> {
    state: &'a mut LevelState,
    sim: &'a mut EngineSimulation,
    pub(super) spawns: Option<&'a mut SpawnRequests>,
    pub(super) linked: bool,
    pub notifications: Vec<HostNotification>,
}

fn invalid(message: &str) -> Error {
    Error::runtime(message)
}

pub(super) fn view_asset(source: &LevelSource, id: u32, kind: ViewKind) -> Result<&LevelAsset> {
    let asset = source
        .asset(id)
        .ok_or_else(|| invalid("missing level image"))?;
    if (kind == ViewKind::Animation) == asset.frames.is_empty() {
        return Err(invalid("wrong view resource type"));
    }
    Ok(asset)
}

fn update_depth_order(sim: &mut EngineSimulation, view: &mut LevelView, previous: i32) {
    if !view.inserted {
        return;
    }
    let order = view.depth_order;
    if view.layer == layer::BY_DEPTH {
        view.depth_order = sim.moved_depth_order(order, previous, view.depth());
    }
    if view.kind == ViewKind::Mine {
        if let Some(mine) = sim
            .state
            .mines
            .iter_mut()
            .find(|mine| mine.owner_id == NO_OWNER && mine.depth_order == order)
        {
            let pos = Position::new(view.x, view.y);
            if !mine.armed {
                mine.pos = pos;
            }
            if sim.mine_views.remove(&order).is_some() {
                sim.mine_views
                    .insert(view.depth_order, (pos, view.scene_order()));
            }
            mine.depth_order = view.depth_order;
        }
    }
}

fn owned_objects(items: &[u32]) -> impl Iterator<Item = i32> + '_ {
    let tail = items.rsplit(|&item| item == 0).next().unwrap_or_default();
    tail.iter().map(|&item| item as i32)
}

impl<'a> Host<'a> {
    pub fn new(state: &'a mut LevelState, sim: &'a mut EngineSimulation) -> Self {
        Self {
            linked: !state.stopped,
            spawns: None,
            state,
            sim,
            notifications: Vec::new(),
        }
    }

    pub(crate) fn image_slot(&self, id: u32) -> Option<u8> {
        self.state.views[self.state.view_index(id)?].notification_slot(self.linked)
    }

    pub(crate) fn script_target(&self, slot: u8) -> bool {
        self.sim.player(slot).is_none() && self.state.view_at_slot(slot).is_some()
    }

    fn shot_impacts(&mut self, first: usize) {
        for &event in &self.sim.state.events[first..] {
            match event {
                GameEvent::Hit {
                    victim,
                    attacker,
                    flags,
                } if self.script_target(victim) => {
                    self.notifications.push(HostNotification::Hit {
                        victim,
                        attacker,
                        flags,
                    });
                }
                GameEvent::HitSuccess { attacker, victim }
                    if self.sim.player(attacker).is_none() =>
                {
                    self.notifications
                        .push(HostNotification::HitSuccess { attacker, victim });
                }
                GameEvent::Death { victim, .. } => {
                    self.state.layer = layer::BY_DEPTH;
                    if self.state.zones.is_empty() {
                        continue;
                    }
                    let actor = ZoneActor::at_slot(self.sim, victim);
                    if !self.state.update_zone_actor(victim, actor) {
                        continue;
                    }
                    for zone in self.state.zones.iter_mut().rev() {
                        match zone.update_actor(victim, actor) {
                            Some(true) => self
                                .notifications
                                .push(HostNotification::EnterZone(zone.id, victim)),
                            Some(false) => self
                                .notifications
                                .push(HostNotification::LeaveZone(zone.id, victim)),
                            None => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }

    pub(crate) fn finish_shot(&mut self, effect: LevelEffect) {
        self.state.layer = layer::BY_DEPTH;
        self.state.effects.push(effect);
    }

    fn sound_source_x(&self, slot: u8, collision: bool) -> Option<i32> {
        if let Some(view) = self.state.view_at_slot(slot) {
            if collision && view.kind == ViewKind::Obstacle {
                let center = view
                    .collision
                    .filter(|_| view.is_visible())
                    .map_or(0, |bounds| {
                        let left = view.x.saturating_add(bounds.x1);
                        let right = view.x.saturating_add(bounds.x2);
                        left.midpoint(right)
                    });
                return Some(center);
            }
            return Some(view.x.saturating_add(view.width / 2));
        }
        self.sim
            .player(slot)
            .map(|player| player.bounds().center().x)
            .or_else(|| {
                self.sim
                    .state
                    .pickups
                    .iter()
                    .find(|item| item.slot == slot)
                    .map(|item| item.bounds().center().x)
            })
    }

    fn sync_obstacle(&mut self, index: usize) {
        let view = &self.state.views[index];
        if view.collision.is_some() {
            self.sim.set_ordered_obstacle(
                view.id,
                view.slot,
                view.world_collision(),
                view.fire_through,
                view.scene_order(),
            );
        }
    }

    fn pause(&mut self, index: usize) {
        let view = &mut self.state.views[index];
        if view.playing {
            view.playing = false;
            if view.slot != u8::MAX {
                self.notifications
                    .push(HostNotification::Image(view.id, u16::MAX));
            }
        }
    }

    fn play(&mut self, index: usize, repeat: bool) {
        let now = self.state.now_ms;
        let view = &mut self.state.views[index];
        view.playing = true;
        view.repeat = repeat;
        view.last_frame_ms = now;
    }

    pub(crate) fn resume_animation(&mut self, id: u32, repeat: bool) {
        if let Some(index) = self.state.view_index(id) {
            self.play(index, repeat);
        }
    }

    fn attach_animation(&mut self, index: usize) {
        let view = &mut self.state.data.views[index];
        if view.playing && view.playback_flags & LevelView::PLAY_ON_SHOW != 0 {
            let id = view.id;
            let repeat = view.playback_flags & LevelView::REPEAT != 0;
            self.pause(index);
            self.notifications
                .push(HostNotification::ResumeAnimation { id, repeat });
        } else {
            view.play_on_attach(self.state.data.now_ms);
        }
    }

    fn track(&mut self, index: usize, track: usize, flags: i32) -> Result<()> {
        let view = &mut self.state.data.views[index];
        let key = view
            .resources
            .get(track)
            .ok_or_else(|| invalid("invalid animation track"))?;
        let asset = self
            .state
            .source
            .asset(*key)
            .ok_or_else(|| invalid("missing level image"))?;
        let previous = view.depth();
        if (view.width, view.height) != (asset.width, asset.height) {
            view.width = asset.width;
            view.height = asset.height;
            view.opacity = None;
            view.mask = None;
        }
        update_depth_order(self.sim, view, previous);
        view.track = track;
        view.frame = 0;
        view.next_frame = usize::from(asset.frames.len() > 1);
        if flags != LevelView::KEEP_FLAGS {
            view.playback_flags = flags as u8;
        }
        if !self.state.data.stopped {
            view.play_on_attach(self.state.data.now_ms);
        }
        Ok(())
    }

    pub fn advance_frame(&mut self, index: usize, now: u64) -> Result<(Vec<u16>, bool)> {
        let view = &mut self.state.data.views[index];
        let key = view
            .resource()
            .ok_or_else(|| invalid("missing animation"))?;
        let frames = &self
            .state
            .source
            .asset(key)
            .ok_or_else(|| invalid("missing animation resource"))?
            .frames;
        let frame = &frames[view.next_frame];
        view.frame = view.next_frame;
        view.next_frame = (view.frame + 1) % frames.len();
        view.last_frame_ms = now;
        let previous = view.depth();
        view.x = view.x.saturating_add(frame.offset.0);
        view.y = view.y.saturating_add(frame.offset.1);
        update_depth_order(self.sim, view, previous);
        let result = (
            frame.markers.clone(),
            !view.repeat && view.stop_frame == view.next_frame as u32,
        );
        self.sync_obstacle(index);
        Ok(result)
    }

    pub(crate) fn seek_frames(
        &mut self,
        id: u32,
        target: usize,
        mut remaining: usize,
    ) -> Result<()> {
        let Some(index) = self.state.view_index(id) else {
            return Ok(());
        };
        let last_frame_ms = self.state.views[index].last_frame_ms;
        while self.state.views[index].next_frame != target {
            if remaining == 0 {
                return Err(invalid("animation seek did not reach its target"));
            }
            remaining -= 1;
            let (markers, _) = self.advance_frame(index, last_frame_ms)?;
            if markers.is_empty() || self.image_slot(id).is_none() {
                continue;
            }
            self.notifications.extend(
                markers
                    .into_iter()
                    .map(|marker| HostNotification::Image(id, marker)),
            );
            if self.state.views[index].next_frame != target {
                self.notifications.push(HostNotification::ContinueSeek {
                    id,
                    target,
                    remaining,
                });
            }
            break;
        }
        Ok(())
    }

    fn handle(&mut self) -> Result<i32> {
        loop {
            let id = self
                .state
                .next_object
                .checked_sub(1)
                .filter(|&id| id != i32::MIN)
                .ok_or_else(|| invalid("level handle overflow"))?;
            self.state.next_object = id;
            if !self.state.source.has_resource(id as u32)
                && !self.state.source.has_resource(id.unsigned_abs())
            {
                return Ok(id);
            }
        }
    }

    fn detach_view(&mut self, index: usize) {
        let data = &mut self.state.data;
        let view = &mut data.views[index];
        if view.slot != u8::MAX {
            data.slots.remove(&view.slot);
            view.slot = u8::MAX;
        }
        if view.inserted && view.kind == ViewKind::Mine {
            self.sim.mine_views.remove(&view.depth_order);
            self.sim.state.mines.retain(|mine| {
                mine.owner_id != crate::NO_OWNER || mine.depth_order != view.depth_order
            });
        }
        view.inserted = false;
        if !data.stopped {
            view.playing = false;
        }
        view.depth_order = 0;
        self.sync_obstacle(index);
    }

    fn release_view(&mut self, index: usize) {
        self.detach_view(index);
        self.state.views.remove(index);
    }

    fn release_stream(&mut self, id: i32) {
        if self.state.comm_stream == id {
            if let Some(stream) = self.state.streams.get_mut(&id) {
                stream.script_released = true;
            }
        } else {
            self.state.streams.remove(&id);
        }
    }

    fn release_objects(&mut self, mut pending: Vec<i32>) {
        while let Some(id) = pending.pop() {
            if id > 0 {
                if let Some(index) = self.state.view_index(id as u32) {
                    self.release_view(index);
                }
            } else if let Some(items) = self.state.collections.remove(&id) {
                pending.extend(owned_objects(&items));
            } else if id < 0 {
                self.release_stream(id);
            }
        }
    }

    pub fn dispatch(&mut self, lua: &Lua, op: &str, args: &MultiValue) -> Result<Value> {
        let arg = |i: usize| {
            args.get(i)
                .cloned()
                .ok_or_else(|| Error::runtime(format!("missing argument {i} to {op}")))
        };
        let int = |i| i32::from_lua(arg(i)?, lua);
        let rect = |i: usize| -> Result<_> {
            Ok(MapObstacle {
                x1: int(i)?,
                y1: int(i + 1)?,
                x2: int(i + 2)?,
                y2: int(i + 3)?,
            })
        };
        let result = match op {
            "get_global" => {
                return match self.state.globals.get(&(int(0)? as u8)) {
                    Some(GlobalVarValue::String(text)) => {
                        Ok(Value::String(lua.create_string(text)?))
                    }
                    Some(GlobalVarValue::Integer(value)) => Ok(Value::Integer((*value).into())),
                    None => Ok(Value::Integer(0)),
                }
            }
            "set_global" => {
                let value = match arg(1)? {
                    Value::String(value) => GlobalVarValue::String(value.to_str()?.to_owned()),
                    _ => GlobalVarValue::Integer(int(1)?),
                };
                self.state.globals.insert(int(0)? as u8, value);
                return arg(1);
            }
            "rand" => self.sim.rand_range(int(0)?, int(1)?),
            "get_tunable" | "set_tunable" => {
                let name = String::from_lua(arg(0)?, lua)?;
                let tunables = &mut self.sim.tunables;
                if op == "set_tunable" {
                    return Ok(Value::Boolean(crate::gameplay::set_tunable_field(
                        tunables,
                        &name,
                        int(1)?,
                    )));
                }
                match name.as_str() {
                    "player_speed" => tunables.player_speed,
                    "player_w" => tunables.player_w,
                    "player_h" => tunables.player_h,
                    "arena_w" => tunables.arena_w,
                    "arena_h" => tunables.arena_h,
                    "bullet_speed" => tunables.bullet_speed,
                    _ => return Ok(Value::Nil),
                }
            }
            "is_server" => i32::from(self.state.role != LevelRole::Client),
            "is_net" => self.state.role as i32,
            "load_preface" => {
                let resource = int(0)? as u32;
                view_asset(&self.state.source, resource, ViewKind::Image)?;
                self.state.preface = resource;
                0
            }
            "set_music" => {
                self.state.music = int(0)? as u32;
                let bank = int(1)? as u32;
                if bank != 0 {
                    self.state.sound_bank = bank;
                }
                0
            }
            "play_slot_sound" => {
                let index = int(0)?;
                let slot = int(1)? as u8;
                let bank = self.state.sound_bank;
                let source_x = self.sound_source_x(slot, true);
                self.state.effects.push(LevelEffect::Sound {
                    index,
                    slot,
                    bank,
                    source_x,
                });
                0
            }
            "set_insert_mode" => {
                let layer = int(0)? as u8;
                if layer > layer::FOREGROUND {
                    return Err(invalid("invalid layer"));
                }
                self.state.layer = layer;
                i32::from(layer)
            }
            "create_image" | "create_anim" | "create_mine" | "create_obstacle" => {
                let index = self.state.views.len();
                if index >= 65536 {
                    return Err(invalid("too many level entities"));
                }
                let kind = match op {
                    "create_image" => ViewKind::Image,
                    "create_anim" => ViewKind::Animation,
                    "create_mine" => ViewKind::Mine,
                    _ => ViewKind::Obstacle,
                };
                let mut view = if kind == ViewKind::Obstacle {
                    let mut view = LevelView::new(0, kind, 0, 0);
                    view.collision = Some(rect(0)?);
                    view
                } else if kind == ViewKind::Mine {
                    let origin = Mine::origin(int(0)?, int(1)?);
                    let mut view = LevelView::new(0, kind, origin.x, origin.y);
                    view.width = Mine::WIDTH;
                    view.height = Mine::HEIGHT;
                    view.depth_offset = Mine::DEPTH_OFFSET;
                    view
                } else {
                    LevelView::new(0, kind, int(0)?, int(1)?)
                };
                if kind == ViewKind::Image {
                    view.resources.push(int(2)? as u32);
                }
                if kind == ViewKind::Animation {
                    view.resources = Vec::<u32>::from_lua(arg(3)?, lua)?;
                    if view.resources.is_empty() {
                        return Err(invalid("animation has no tracks"));
                    }
                }
                for &resource in &view.resources {
                    view_asset(&self.state.source, resource, kind)?;
                }
                let flags = if kind == ViewKind::Animation {
                    int(2)?
                } else {
                    0
                };
                let id = self.handle()?.unsigned_abs();
                view.id = id;
                self.state.views.push(view);
                if matches!(kind, ViewKind::Image | ViewKind::Animation) {
                    self.track(index, 0, flags)?;
                }
                if kind == ViewKind::Animation {
                    self.sim.register_animation_timer();
                }
                id as i32
            }
            "get_slot" => self.state.slots.get(&(int(0)? as u8)).copied().unwrap_or(0) as i32,
            "insert_view"
            | "remove_view"
            | "bind_to_slot"
            | "set_obstacle_bounds"
            | "set_position"
            | "set_order_axis"
            | "enable_fire_through"
            | "set_opacity"
            | "set_image_mask"
            | "set_active"
            | "show_view"
            | "hide_view"
            | "resort_depth"
            | "set_anim"
            | "play_anim"
            | "pause_anim"
            | "set_anim_stop_frame"
            | "seek_anim"
            | "is_animation_playing" => {
                let id = int(0)?;
                if id == 0 {
                    return Ok(Value::Integer(0));
                }
                let index = self
                    .state
                    .view_index(id as u32)
                    .ok_or_else(|| invalid("invalid level view handle"))?;
                let data = &mut self.state.data;
                let view = &mut data.views[index];
                if view.kind != ViewKind::Animation {
                    match op {
                        "seek_anim" | "is_animation_playing" => return Ok(Value::Integer(0)),
                        "play_anim" | "set_anim" | "pause_anim" | "set_anim_stop_frame" => {
                            return Err(invalid("expected a level animation"));
                        }
                        _ => {}
                    }
                }
                match op {
                    "insert_view" => {
                        let attach = !view.inserted && !data.stopped;
                        view.layer = data.layer;
                        view.inserted = true;
                        if view.kind != ViewKind::Mine {
                            view.depth_order = self.sim.next_depth_order();
                        } else if view.depth_order == 0 {
                            view.depth_order =
                                self.sim.plant_mine(Position::new(view.x, view.y), NO_OWNER);
                        }
                        if attach {
                            self.attach_animation(index);
                        }
                    }
                    "remove_view" => {
                        let release = int(1)? != 0;
                        if release {
                            self.release_view(index);
                            return Ok(Value::Integer(0));
                        }
                        if view.inserted {
                            self.detach_view(index);
                        }
                        return Ok(Value::Integer(id.into()));
                    }
                    "bind_to_slot" => {
                        let slot = int(1)? as u8;
                        data.slots.remove(&view.slot);
                        view.slot = if slot < 128 { slot } else { u8::MAX };
                        if slot < 128 {
                            if let Some(old) = data.slots.insert(slot, view.id) {
                                let old_index = data
                                    .view_index(old)
                                    .ok_or_else(|| invalid("invalid level slot"))?;
                                data.views[old_index].slot = u8::MAX;
                                self.sync_obstacle(old_index);
                            }
                        }
                    }
                    "set_obstacle_bounds" => {
                        view.collision = Some(rect(1)?);
                        view.active = true;
                    }
                    "set_position" => {
                        let previous = view.depth();
                        view.x = int(1)?;
                        view.y = int(2)?;
                        update_depth_order(self.sim, view, previous);
                    }
                    "set_order_axis" => {
                        let previous = view.depth();
                        view.depth_offset = int(1)?;
                        update_depth_order(self.sim, view, previous);
                    }
                    "resort_depth" => {
                        view.layer = layer::BY_DEPTH;
                        if let Some((_, order)) = self.sim.mine_views.get_mut(&view.depth_order) {
                            *order = view.scene_order();
                        }
                    }
                    "enable_fire_through" => view.fire_through = int(1)? != 0,
                    "set_opacity" => view.opacity = Some(int(1)? as u8),
                    "set_image_mask" => {
                        let resource = int(1)? as u32;
                        view_asset(&self.state.source, resource, ViewKind::Image)?;
                        view.mask = Some(resource);
                    }
                    "set_active" => view.active = int(1)? > 0,
                    "show_view" => view.visible = true,
                    "hide_view" => view.visible = false,
                    "set_anim" => self.track(index, int(1)? as usize, int(2)?)?,
                    "is_animation_playing" => return Ok(Value::Integer(view.playing.into())),
                    "pause_anim" => self.pause(index),
                    "play_anim" => {
                        let repeat = int(1)? != 0;
                        view.playback_flags &= LevelView::REPEAT;
                        view.playback_flags |= LevelView::PLAY_ON_SHOW;
                        if repeat {
                            view.playback_flags |= LevelView::REPEAT;
                        }
                        self.play(index, repeat);
                    }
                    "set_anim_stop_frame" => view.stop_frame = int(1)? as u32,
                    "seek_anim" => {
                        let key = view.resource().ok_or_else(|| invalid("no track to seek"))?;
                        let count = self
                            .state
                            .source
                            .asset(key)
                            .ok_or_else(|| invalid("missing animation resource"))?
                            .frames
                            .len();
                        let next = usize::try_from(i64::from(int(1)?) + 1)
                            .map_err(|_| invalid("frame outside animation"))?;
                        let target = if next < count { next } else { 0 };
                        self.seek_frames(id as u32, target, count)?;
                    }
                    _ => unreachable!(),
                }
                self.sync_obstacle(index);
                id
            }
            "define_trace_area" | "define_simple_trace_area" => {
                let flags = if op == "define_trace_area" {
                    int(5)? as u32
                } else {
                    0
                };
                let mut zone = LevelZone {
                    id: int(0)?,
                    bounds: rect(1)?,
                    flags: flags | LevelZone::SCRIPT,
                    occupants: 0,
                };
                if self.linked {
                    for slot in (0u8..4).rev().chain((125..128).rev()) {
                        let actor = ZoneActor::at_slot(self.sim, slot);
                        if zone.update_actor(slot, actor) == Some(true) {
                            self.notifications
                                .push(HostNotification::EnterZone(zone.id, slot));
                        }
                    }
                }
                self.state.zones.push(zone);
                0
            }
            "insert_bulanci" => {
                self.state.layer = layer::BY_DEPTH;
                self.sim.insert_players();
                0
            }
            "insert_vampires" => {
                if let Some(spawns) = self.spawns.as_deref_mut() {
                    spawns.vampires = true;
                }
                self.sim.add_vampires();
                0
            }
            "insert_opponent" => {
                let (color, hits, speed_percent, weapon) = (int(0)?, int(1)?, int(2)?, int(3)?);
                if let Some(spawns) = self.spawns.as_deref_mut() {
                    spawns.opponents.push(OpponentRequest {
                        color,
                        hits,
                        speed_percent,
                        weapon,
                    });
                }
                if let Some(slot) = self.sim.add_opponent(color, hits, speed_percent, weapon) {
                    self.state.layer = layer::BY_DEPTH;
                    if self.linked && !self.state.zones.is_empty() {
                        if let Some(actor) = ZoneActor::at_slot(self.sim, slot) {
                            self.state.zone_actors.insert(slot, actor);
                            for zone in self.state.zones.iter_mut().rev() {
                                if zone.update_actor(slot, Some(actor)) == Some(true) {
                                    self.notifications
                                        .push(HostNotification::EnterZone(zone.id, slot));
                                }
                            }
                        }
                    }
                }
                0
            }
            "teleport_player" | "teleport_player_to" => {
                let slot = int(0)? as u8;
                let (x, y, force) = if op == "teleport_player" {
                    (-1, -1, false)
                } else {
                    (int(1)?, int(2)?, int(3)? != 0)
                };
                let ok = !self.state.stopped && self.sim.teleport(slot, x, y, force);
                if ok {
                    self.state.layer = layer::BY_DEPTH;
                    self.state
                        .effects
                        .push(LevelEffect::Teleport { slot, x, y, force });
                }
                ok.into()
            }
            "fire_shot" | "fire_shot_ex" => {
                let (x, y, direction, slot, flags) = (
                    int(0)?,
                    int(1)?,
                    int(2)? as u8,
                    int(3)? as u8,
                    int(4)? as u8,
                );
                let has_projectile = flags & 3 != 0;
                let collection = if op == "fire_shot_ex" { int(5)? } else { 0 };
                let (frames, sprite) = if has_projectile && collection != 0 {
                    let frames = self
                        .state
                        .collections
                        .get(&collection)
                        .ok_or_else(|| invalid("unknown shot collection"))?;
                    let resource = *frames
                        .get(direction as usize)
                        .ok_or_else(|| invalid("missing shot direction"))?;
                    let asset = view_asset(&self.state.source, resource, ViewKind::Image)?;
                    let sprite = crate::ShotSprite {
                        resource,
                        width: asset.width,
                        height: asset.height,
                    };
                    (frames.clone(), Some(sprite))
                } else {
                    (Vec::new(), None)
                };
                let effect = LevelEffect::Shot {
                    x,
                    y,
                    direction,
                    slot,
                    flags,
                    frames,
                    source_x: match flags & 0xf0 {
                        0x10 | 0x20 | 0x40 => self.sound_source_x(slot, false),
                        _ => None,
                    },
                };
                if has_projectile {
                    let first = self.sim.state.events.len();
                    self.sim.spawn_shot_ex(x, y, direction, slot, flags, sprite);
                    self.shot_impacts(first);
                    if self.notifications.is_empty() {
                        self.finish_shot(effect);
                    } else {
                        self.notifications
                            .push(HostNotification::FinishShot(effect));
                    }
                } else {
                    self.state.effects.push(effect);
                }
                0
            }
            "register_timer" => {
                let id = int(0)?;
                let index = if id == -1 {
                    self.state.timers.len()
                } else {
                    id as usize
                };
                if index >= 65536 {
                    return Err(invalid("timer slot out of range"));
                }
                if index >= self.state.timers.len() {
                    self.state.timers.resize(index + 1, None);
                }
                self.state.timers[index] = Some(LevelTimer::new(
                    self.state.now_ms,
                    int(1)? as u32,
                    int(2)? as u32,
                ));
                index as i32
            }
            "release_timer" => {
                if let Some(entry) = self.state.timers.get_mut(int(0)? as usize) {
                    *entry = None;
                }
                0
            }
            "set_timer_delay" | "resume_timer" | "suspend_timer" | "get_timer_data"
            | "set_timer_data" => {
                let id = int(0)?;
                let now = self.state.now_ms;
                if let Some(Some(timer)) = self.state.timers.get_mut(id as usize) {
                    match op {
                        "set_timer_delay" => timer.delay_ms = int(1)? as u32,
                        "resume_timer" => timer.resume(now),
                        "suspend_timer" => timer.suspend(),
                        "set_timer_data" => timer.data = int(1)?,
                        "get_timer_data" => return Ok(Value::Integer(timer.data.into())),
                        _ => unreachable!(),
                    }
                }
                id
            }
            "new_collection" => {
                let handle = self.handle()?;
                self.state.collections.insert(handle, Vec::new());
                handle
            }
            "get_resource" => {
                let id = int(0)?;
                if self.state.source.has_resource(id as u32) {
                    id
                } else {
                    0
                }
            }
            "free_object" => {
                self.release_objects(vec![int(0)?]);
                0
            }
            "collection_insert" | "collection_remove" | "collection_get" | "collection_set"
            | "collection_count" | "collection_resize" => {
                let id = int(0)?;
                if id == 0 {
                    return Ok(Value::Integer(0));
                }
                let mut release = Vec::new();
                let list = self
                    .state
                    .collections
                    .get_mut(&id)
                    .ok_or_else(|| invalid("unknown script collection"))?;
                if op == "collection_count" {
                    return Ok(Value::Integer(list.len() as _));
                }
                let index = int(1)?;
                let at = if index < 0 {
                    list.len()
                } else {
                    index as usize
                };
                if at > 65536 || (op != "collection_resize" && at > list.len()) {
                    return Err(invalid("invalid collection index"));
                }
                match op {
                    "collection_insert" => list.insert(at, int(2)? as u32),
                    "collection_remove" => {
                        let end = at.saturating_add(int(2)? as usize);
                        if end > list.len() {
                            return Err(invalid("invalid collection range"));
                        }
                        if int(3)? != 0 {
                            release.extend(owned_objects(&list[at..end]));
                        }
                        list.drain(at..end);
                    }
                    "collection_resize" => {
                        if at < list.len() && int(2)? != 0 {
                            release.extend(owned_objects(&list[at..]));
                        }
                        list.truncate(at);
                    }
                    "collection_get" => {
                        let value = *list.get(at).ok_or_else(|| invalid("invalid item"))? as i32;
                        return Ok(Value::Integer(value.into()));
                    }
                    "collection_set" => {
                        *list.get_mut(at).ok_or_else(|| invalid("invalid item"))? = int(2)? as u32
                    }
                    _ => unreachable!(),
                }
                self.release_objects(release);
                id
            }
            "strm_create_mem" => {
                let id = self.handle()?;
                self.state.streams.insert(
                    id,
                    Stream {
                        capacity: int(0)? as u32,
                        growth: int(1)? as u32,
                        ..Stream::default()
                    },
                );
                id
            }
            "set_comm_strm" => {
                let id = int(0)?;
                if !self.state.streams.contains_key(&id) {
                    return Err(invalid("unknown level stream"));
                }
                let previous = std::mem::replace(&mut self.state.comm_stream, id);
                if previous != id
                    && self
                        .state
                        .streams
                        .get(&previous)
                        .is_some_and(|stream| stream.script_released)
                {
                    self.state.streams.remove(&previous);
                }
                id
            }
            "strm_destroy" => {
                self.release_stream(int(0)?);
                0
            }
            "strm_send" | "strm_read" | "strm_write" | "strm_set_size" | "strm_get_size"
            | "strm_seek" | "strm_get_pos" => {
                let id = int(0)?;
                let stream = self
                    .state
                    .data
                    .streams
                    .get_mut(&id)
                    .ok_or_else(|| invalid("unknown level stream"))?;
                match op {
                    "strm_send" => {
                        if self.state.data.role != LevelRole::Offline {
                            if stream.bytes.len() > MAX_SCRIPT_PAYLOAD {
                                return Err(invalid("script payload exceeds message size"));
                            }
                            stream.cursor = stream.bytes.len();
                            self.state
                                .data
                                .effects
                                .push(LevelEffect::Packet(stream.bytes.clone()));
                        }
                    }
                    "strm_read" => {
                        let bytes = int(1)? as usize;
                        if bytes > 4 || stream.cursor + bytes > stream.bytes.len() {
                            return Err(invalid("short level message"));
                        }
                        let mut raw = [0; 4];
                        raw[..bytes]
                            .copy_from_slice(&stream.bytes[stream.cursor..stream.cursor + bytes]);
                        stream.cursor += bytes;
                        return Ok(Value::Integer(i32::from_le_bytes(raw).into()));
                    }
                    "strm_write" => {
                        let bytes = int(2)? as usize;
                        if bytes > 4 {
                            return Err(invalid("invalid level integer width"));
                        }
                        let end = stream.cursor + bytes;
                        stream.resize(end.max(stream.bytes.len()))?;
                        stream.bytes[stream.cursor..end]
                            .copy_from_slice(&int(1)?.to_le_bytes()[..bytes]);
                        stream.cursor = end;
                    }
                    "strm_set_size" => stream.resize(int(1)? as usize)?,
                    "strm_get_size" => return Ok(Value::Integer(stream.bytes.len() as _)),
                    "strm_get_pos" => return Ok(Value::Integer(stream.cursor as _)),
                    "strm_seek" => {
                        let offset = int(1)? as usize;
                        if offset > stream.bytes.len() {
                            return Err(invalid("seek outside level message"));
                        }
                        stream.cursor = offset;
                    }
                    _ => unreachable!(),
                }
                id
            }
            "evaluate_and_return_first" => return arg(0),
            _ => return Err(Error::runtime(format!("unknown level operation {op}"))),
        };
        Ok(Value::Integer(result.into()))
    }
}

impl Stream {
    fn resize(&mut self, size: usize) -> Result<()> {
        if size > MAX_STREAM_BYTES || (size > self.capacity as usize && self.growth == 0) {
            return Err(invalid("level stream exceeds capacity"));
        }
        self.bytes.resize(size, 0);
        self.cursor = self.cursor.min(size);
        Ok(())
    }
}
