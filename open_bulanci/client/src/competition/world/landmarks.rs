use super::{Color, Rect, Scene, Texture, HEIGHT, WIDTH};
use bulanci_core::arena::{
    combat, content, destruction,
    interactions::{vampire, State},
    Point,
};
use bulanci_core::{DOWN, LEFT, RIGHT, UP};
use std::cell::RefCell;
use std::collections::VecDeque;

mod barrel;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests_gpu;

const CACHE_BYTES: usize = 64 << 20;

#[derive(Default)]
struct Sheets {
    entries: VecDeque<(String, Texture)>,
    bytes: usize,
}

impl Sheets {
    fn get(&mut self, path: &str) -> Option<Texture> {
        if let Some(i) = self.entries.iter().position(|(key, _)| key == path) {
            let item = self.entries.remove(i)?;
            let texture = item.1.clone();
            self.entries.push_front(item);
            return Some(texture);
        }
        let texture = Texture::decode(content::read(path)?).ok()?;
        self.bytes += texture.rgba().len();
        while self.bytes > CACHE_BYTES && !self.entries.is_empty() {
            self.bytes -= self.entries.pop_back()?.1.rgba().len();
        }
        self.entries.push_front((path.to_owned(), texture.clone()));
        Some(texture)
    }
}

thread_local! {
    static SHEETS: RefCell<Sheets> = RefCell::default();
}

impl Scene {
    pub(super) fn landmarks(&mut self, seed: u64, state: &State, damage: &destruction::State) {
        if !self.scenery.level().interactions.mines.is_empty() {
            let preview = self.scenery.preview.clone();
            let map = preview
                .as_deref()
                .unwrap_or_else(|| super::Map::get(self.scenery.map));
            let terrain = destruction::Terrain::new(map, damage);
            super::super::effects::mines::field(self, self.camera, terrain, state, self.tick);
        }
        if !state.patrols.is_empty() {
            self.vampires(state);
            self.clearings.extend(
                state
                    .patrols
                    .iter()
                    .filter(|v| !v.is_vampire() && v.alive())
                    .map(|v| v.pos),
            );
        }
        for i in 0..self.scenery.level().interactions.animations.len() {
            let map = self.scenery.level();
            let clip = &map.interactions.animations[i];
            let Some((feet, frame)) = clip.placement(map, self.tick, seed, state, damage) else {
                continue;
            };
            let feet = barrel::anchor(self.camera, map, clip, feet);
            let [x, y] = self.camera.project(feet);
            let scale = f32::from(clip.scale) * self.camera.zoom * 0.001;
            let src = Rect::new(
                f32::from(frame.left),
                f32::from(frame.top),
                f32::from(clip.width),
                f32::from(clip.height),
            );
            let w = src.width * scale;
            let h = src.height * scale;
            if x + w * 0.5 <= 0.0 || x - w * 0.5 >= WIDTH as f32 || y < 0.0 || y - h > HEIGHT as f32
            {
                continue;
            }
            if let Some(texture) = SHEETS.with_borrow_mut(|s| s.get(&clip.texture)) {
                let mirror = clip.trigger.is_some_and(|[id, lane]| {
                    map.interactions
                        .sentries
                        .get(usize::from(id))
                        .and_then(|s| s.lanes.get(usize::from(lane)))
                        .is_some_and(|l| barrel::flip(self.camera, l.facing))
                });
                let w = if mirror { -w } else { w };
                let dst = Rect::new(x - w * 0.5, y - h, w, h);
                if let Some(id) = clip.part.filter(|id| {
                    clip.on_break
                        && state
                            .reactions
                            .iter()
                            .any(|r| r.part == *id && r.detached.is_some())
                }) {
                    let part = &map.parts[usize::from(id)];
                    let size = part.max - part.min;
                    let mut contact = feet;
                    contact.z = self.scenery.terrain().floor(feet);
                    let radius = size.x.min(size.y) as f32 * 0.5;
                    self.raised_shadow(feet, contact, radius);
                }
                self.billboard(&texture, Some(src), dst, Color::WHITE, feet);
            }
        }
        for watch in &state.watches {
            let map = self.scenery.level();
            let Some((lane, warning)) = watch.warning(map, damage) else {
                continue;
            };
            if !warning.contains(&self.tick) {
                continue;
            }
            let pulse = (self.tick - warning.start + 1) as f32 / warning.len() as f32;
            let muzzle = self
                .barrel_tip(watch, seed, state, damage, self.tick)
                .unwrap_or(lane.muzzle);
            let lead = lane.facing;
            let span = (12. + 24. * pulse) as i32;
            let end = muzzle + Point::new(lead.x * span, lead.y * span, 0);
            let end = destruction::Terrain::new(map, damage)
                .trace(muzzle, end)
                .map_or(end, |hit| hit.pos);
            let heat = Color::new(255, 164, 47, (80. + pulse * 160.) as u8);
            self.flare(muzzle, end, 2. + pulse * 2.5, heat);
            let glint = (3. + pulse * 5.) as i32;
            for axis in [
                Point::new(-lead.y * glint, lead.x * glint, 0),
                Point::new(0, 0, glint),
            ] {
                self.flare(muzzle - axis, muzzle + axis, 1.8, heat);
            }
            self.light(muzzle, [255, 152, 55], 56., pulse * pulse * 1.15);
        }
    }

    fn vampires(&mut self, state: &State) {
        let Some(nest) = self.scenery.level().interactions.vampires.as_ref() else {
            return;
        };
        let Some(texture) = SHEETS.with_borrow_mut(|s| s.get(&nest.texture)) else {
            return;
        };
        let (s, c) = self.camera.yaw.sin_cos();
        let hitbox = bulanci_core::Player::default().hitbox();
        let scale = self.camera.zoom * (2 * combat::RADIUS) as f32 / (hitbox.x2 - hitbox.x1) as f32;
        let w = vampire::WIDTH as f32;
        let h = vampire::HEIGHT as f32;
        for actor in state.patrols.iter().filter(|v| v.is_vampire()) {
            let opacity = actor.opacity(self.tick);
            if opacity == 0 {
                continue;
            }
            let (dx, dy) = match actor.facing {
                LEFT => (-c, s),
                RIGHT => (c, -s),
                UP => (-s, -c),
                _ => (s, c),
            };
            let facing = if dx.abs() > dy.abs() {
                if dx < 0. {
                    LEFT
                } else {
                    RIGHT
                }
            } else if dy < 0. {
                UP
            } else {
                DOWN
            };
            let [u, v] = vampire::tile(facing, actor.frame(self.tick));
            let source = Rect::new(u as f32, v as f32, w, h);
            let [x, y] = self.camera.project(actor.pos);
            let dst = Rect::new(
                x - scale * w * 0.5,
                y - scale * vampire::FOOT as f32,
                scale * w,
                scale * h,
            );
            if actor.alive() {
                let floor = Point {
                    z: self.scenery.terrain().support(actor.pos),
                    ..actor.pos
                };
                self.raised_shadow(actor.pos, floor, combat::RADIUS as f32);
                self.clearings.push(actor.pos);
            }
            self.billboard(
                &texture,
                Some(source),
                dst,
                Color::new(255, 255, 255, opacity),
                actor.pos,
            );
        }
    }
}
