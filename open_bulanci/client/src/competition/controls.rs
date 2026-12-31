mod elevation;
mod recoil;
mod scope;
mod throws;
#[cfg(test)]
mod tests;

use super::world::Camera;
use crate::gfx::{HEIGHT as SCREEN_HEIGHT, WIDTH};
use crate::input::{Input, TouchMark};
use bulanci_core::arena::{
    combat::{aim_at, HEIGHT, RADIUS, SNIPER_RANGE},
    Actor, Command, Frame, Phase, Point, Radio, VoteCommand, Weapon,
};
use std::time::Duration;
use winit::keyboard::KeyCode::{self, *};

const WEAPON_KEYS: [KeyCode; 10] = [
    Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Digit0,
];
const BASE_ZOOM: f32 = 1.35;
const ZOOM_LIMITS: [f32; 2] = [0.6, 3.0];

pub(super) struct Controls {
    pub camera: Camera,
    pub reticle: [f32; 2],
    pub scoped: bool,
    sight: scope::Scope,
    steady: Option<[f32; 3]>,
    zoom: f32,
    life: Option<(u8, u8, u32)>,
    command: Command,
    pointing: bool,
    touch_pad: bool,
}

pub(super) fn available(actor: &Actor, weapon: Weapon) -> bool {
    weapon == Weapon::Pistol || actor.ammo[weapon as usize] > 0
}

pub(super) fn weapon_key(actor: &Actor, input: &Input) -> Option<Weapon> {
    WEAPON_KEYS
        .into_iter()
        .zip(Weapon::ALL)
        .rev()
        .find_map(|(key, w)| (input.just_pressed(key) && available(actor, w)).then_some(w))
}

fn select(actor: &Actor, cmd: &Command) -> Weapon {
    cmd.weapon.unwrap_or(actor.weapon)
}

fn next_weapon(actor: &Actor, cmd: &Command) -> Weapon {
    let current = select(actor, cmd) as usize;
    let all = Weapon::ALL;
    (1..=all.len())
        .map(|i| all[(current + i) % all.len()])
        .find(|&w| available(actor, w))
        .unwrap_or_default()
}

fn plane(camera: Camera, mouse: [f32; 2], z: i32) -> Point {
    let [x, y] = camera.unproject(mouse, z as f32);
    let at = |n: f32| n.round().clamp(-16384., 16384.) as i32;
    Point::new(at(x), at(y), z)
}

fn aim(frame: &Frame, actor: &Actor, camera: Camera, cursor: [f32; 2], weapon: Weapon) -> Point {
    let eye = aim_at(actor);
    let mut height = eye.z;
    let mut best = f32::MAX;
    let mut sample = |p: Point, r: f32| {
        let [x, y] = camera.project(p);
        let d = (cursor[0] - x).powi(2) + (cursor[1] - y).powi(2);
        if d <= (camera.zoom * r).powi(2)
            && d < best
            && actor.flash_until <= frame.tick
            && bulanci_core::arena::combat::visible(frame, eye, p)
        {
            best = d;
            height = p.z;
        }
    };
    for other in &frame.players {
        if !actor.allied(other) && other.visible && other.alive() {
            sample(aim_at(other), (HEIGHT / 2 + RADIUS / 3) as f32);
        }
    }
    for (i, lamp) in frame.map().lights.iter().enumerate() {
        if frame.broken_lights & (1 << i) == 0 {
            sample(lamp.pos, 10.);
        }
    }

    if best == f32::MAX && matches!(weapon, Weapon::Explosive | Weapon::Flash | Weapon::Smoke) {
        let start = plane(camera, cursor, actor.pos.z + 192);
        let end = plane(camera, cursor, 0);
        return frame.terrain().trace(start, end).map_or(end, |hit| hit.pos);
    }
    plane(camera, cursor, height)
}

impl Controls {
    pub fn new(zoom: Option<f32>) -> Self {
        let zoom = zoom.unwrap_or(BASE_ZOOM);
        Self {
            camera: Camera {
                zoom,
                ..Camera::default()
            },
            reticle: [400., 300.],
            scoped: false,
            sight: scope::Scope::default(),
            steady: None,
            zoom,
            life: None,
            command: Command::default(),
            pointing: false,
            touch_pad: false,
        }
    }

    pub fn focus(&mut self, frame: &Frame, actor: &Actor, dt: Duration) {
        if let Some(center) = self.steady.take() {
            self.camera.center = center;
        }
        self.track(frame, actor, dt);
        self.kick(frame, actor);
    }

    fn track(&mut self, frame: &Frame, actor: &Actor, dt: Duration) {
        let life = Some((frame.map, actor.id, actor.spawned));
        let changed = life != self.life;
        self.life = life;
        if changed {
            self.scoped = false;
            self.command = Command::default();
        }
        let origin = aim_at(actor);
        let mut center = [origin.x as f32, origin.y as f32, origin.z as f32];
        let blend = if changed {
            1.
        } else {
            1. - (-dt.as_secs_f32() * 14.).exp()
        };
        let mut zoom = self.zoom;
        if self.scoped {
            let sniper = select(actor, &self.command) == Weapon::Sniper;
            zoom = (zoom * if sniper { 2.35 } else { 1.45 }).min(4.5);
            if sniper && self.pointing {
                let zoom = self.camera.zoom + (zoom - self.camera.zoom) * blend;
                self.sight
                    .pan(frame, &mut self.camera, origin, zoom, self.reticle, dt);
                return;
            }
            let dir = self.command.aim - origin;
            let (x, y) = (dir.x as f32, dir.y as f32);
            let dist = x.hypot(y).max(1.);
            let offset = if sniper { 128. } else { 72. };
            center[0] += x / dist * offset;
            center[1] += y / dist * offset;
        }
        self.sight.reset();
        self.camera.zoom += (zoom - self.camera.zoom) * blend;
        for (value, target) in self.camera.center.iter_mut().zip(center) {
            *value += (target - *value) * blend;
        }
        self.keep_in_view(frame, origin);
    }

    fn keep_in_view(&mut self, frame: &Frame, origin: Point) {
        let camera = &mut self.camera;
        let map = frame.map();
        let w = WIDTH as f32;
        let h = SCREEN_HEIGHT as f32;
        let top = camera.unproject([0., 0.], 0.);
        let bottom = camera.unproject([w, h], 0.);
        let eye = camera.project(origin);
        let sides = if self.touch_pad {
            238. + (RADIUS as f32 + 7.) * camera.zoom
        } else {
            184.
        };
        let safe_area = [(map.width, w, sides.min(w / 2.)), (map.height, h, 134.)];
        for (i, (limit, axis, pad)) in safe_area.into_iter().enumerate() {
            let span = bottom[i] - top[i];
            let edge = (limit as f32 - span).max(0.);
            let fit = top[i].clamp(0., edge) - top[i];
            let scale = span / axis;
            camera.center[i] += fit.clamp((eye[i] + pad - axis) * scale, (eye[i] - pad) * scale);
        }
    }

    pub fn sample(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        input: &Input,
        blocked: bool,
        vote: VoteCommand,
    ) {
        if vote != VoteCommand::None {
            self.command.vote = vote;
        }
        let active = input.focused() && actor.alive();
        if blocked || !active {
            self.command = Command {
                vote: self.command.vote,
                drop_bomb: active && self.command.drop_bomb,
                weapon: self.command.weapon.filter(|_| active),
                buy: self.command.buy.filter(|_| active),
                ..Command::default()
            };
            self.scoped = false;
            return;
        }
        let touch = input.arena_touch();
        self.touch_pad = touch.is_some();
        let touch = touch.unwrap_or_default();
        let pressed = |key| input.just_pressed(key);
        let held = |key| input.down(key) || pressed(key);
        let walk = |a, b| i8::from(held(a) || held(b));
        let horizontal = walk(KeyD, ArrowRight) - walk(KeyA, ArrowLeft);
        let vertical = walk(KeyS, ArrowDown) - walk(KeyW, ArrowUp);
        let axis = |key: i8, stick: i8| if stick == 0 { key } else { stick };
        let cmd = &mut self.command;
        let mx = axis(horizontal, touch.mx);
        let my = axis(vertical, touch.my);
        if mx != 0 {
            cmd.mx = mx;
        }
        if my != 0 {
            cmd.my = my;
        }
        cmd.dash |= pressed(Space) || touch.dash;
        cmd.jump |= pressed(KeyV) || touch.jump;
        cmd.walk |= held(ShiftLeft) || held(ShiftRight) || touch.walk;
        cmd.fire |= input.left_down || input.left_pressed || held(ControlLeft) || touch.fire;
        cmd.interact |= held(KeyE) || touch.interact;
        cmd.drop_bomb |= pressed(KeyG) && frame.objectives.bomb.carrier == Some(actor.id);
        let can_mark = cmd.radio.is_none()
            && frame.mode.team_play()
            && matches!(frame.phase, Phase::Live | Phase::Warmup);
        if can_mark {
            if pressed(KeyX) {
                cmd.radio = Some(Radio::Danger);
            } else if pressed(KeyF) {
                cmd.radio = Some(Radio::Mark);
            }
        }
        if input.right_pressed_at.is_some() || touch.scope {
            self.scoped = !self.scoped;
        }
        if input.wheel != 0. && input.wheel.is_finite() {
            self.zoom =
                (self.zoom * 1.14_f32.powf(input.wheel)).clamp(ZOOM_LIMITS[0], ZOOM_LIMITS[1]);
        }
        if pressed(KeyQ) || pressed(KeyC) || touch.cycle {
            cmd.weapon = Some(next_weapon(actor, cmd));
        }
        if let Some(weapon) = weapon_key(actor, input) {
            cmd.weapon = Some(weapon);
        }
        if let Some(mark) = touch.mark.filter(|_| can_mark) {
            let eye = aim_at(actor);
            let (at, danger) = match mark {
                TouchMark::Here => (eye, false),
                TouchMark::Location(x, y) => {
                    let at = aim(frame, actor, self.camera, [x, y], Weapon::Pistol);
                    let near = i64::from(HEIGHT / 2 + RADIUS / 3).pow(2);
                    let danger = frame.players.iter().any(|other| {
                        other.alive()
                            && other.visible
                            && !actor.allied(other)
                            && aim_at(other).distance_squared(at) <= near
                            && bulanci_core::arena::combat::visible(frame, eye, aim_at(other))
                    });
                    (at, danger)
                }
            };
            cmd.radio_at = Some(at);
            cmd.radio = Some(if danger { Radio::Danger } else { Radio::Mark });
        }
        self.pointing = input.inside
            && (self.pointing
                || input.pointer_moved
                || (cmd.radio.is_some() && cmd.radio_at.is_none())
                || input.left_pressed
                || input.right_pressed_at.is_some());
        let eye = aim_at(actor);
        let weapon = select(actor, cmd);
        cmd.scoped = self.scoped && weapon == Weapon::Sniper;
        if let Some((x, y)) = touch.aim {
            self.pointing = false;
            let range = if weapon == Weapon::Sniper {
                SNIPER_RANGE as f32
            } else {
                260.
            };
            let dir = Point::new((x * range) as i32, (y * range) as i32, 0);
            cmd.aim = elevation::along(frame, actor, dir, weapon);
            let to = cmd.aim - eye;
            let reach = (to.x as f32).hypot(to.y as f32).max(1.);
            let along = |axis: i32| (104. * axis as f32 / reach) as i32;
            self.reticle = self
                .camera
                .project(eye + Point::new(along(to.x), along(to.y), along(to.z)));
        } else if self.pointing && input.inside {
            let at = input.pressed_at.unwrap_or(input.mouse);
            self.reticle = [at.0, at.1];
            cmd.aim = aim(frame, actor, self.camera, self.reticle, weapon);
        } else {
            cmd.aim = if mx != 0 || my != 0 {
                let dir = Point::new(i32::from(mx) * 180, i32::from(my) * 180, 0);
                elevation::along(frame, actor, dir, weapon)
            } else {
                actor.aim
            };
            self.reticle = self.camera.project(cmd.aim);
        }
        if cmd.radio.is_some() && cmd.radio_at.is_none() {
            cmd.radio_at = Some(cmd.aim);
        }
    }

    pub fn target(&self, frame: &Frame, actor: &Actor) -> Point {
        if self.pointing {
            aim(frame, actor, self.camera, self.reticle, actor.weapon)
        } else {
            self.command.aim
        }
    }

    pub fn magnification(&self) -> f32 {
        self.camera.zoom / self.zoom
    }

    pub fn equip(&mut self, weapon: Weapon) {
        self.command.weapon = Some(weapon);
    }

    pub fn buy(&mut self, weapon: Weapon) {
        self.command.buy = Some(weapon);
        self.command.weapon = None;
    }

    pub fn drop_bomb(&mut self) {
        self.command.drop_bomb = true;
    }

    pub fn watch(&mut self, vote: VoteCommand) {
        let previous = self.command.vote;
        self.clear();
        self.command.vote = if vote != VoteCommand::None {
            vote
        } else {
            previous
        };
    }

    pub fn pending(&self) -> Command {
        self.command
    }

    pub fn consume(&mut self) {
        self.command = Command {
            aim: self.command.aim,
            scoped: self.command.scoped,
            ..Command::default()
        };
    }

    pub fn clear(&mut self) {
        self.command = Command::default();
        self.scoped = false;
    }
}
