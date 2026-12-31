use super::super::studio::ACTOR_SIDE;
use super::{Camera, Cue, Timeline};
use bulanci_core::arena::{
    rules::ObjectiveEvent, Actor, Event, Frame, Mode, Phase, Point, Projectile, Weapon, HZ,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::time::Duration;
use winit::keyboard::KeyCode;

const MIN_SHOT: u32 = 2 * HZ;
const MAX_SHOT: u32 = 6 * HZ;
const MIN_ZOOM: f32 = 0.02;
const MAX_ZOOM: f32 = 5.;
const EYE: Point = Point::new(0, 0, 16);

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum View {
    #[default]
    Auto,
    Follow,
    Overview,
    Free,
    Macro,
}

impl View {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Director",
            Self::Follow => "Follow",
            Self::Overview => "Overview",
            Self::Free => "Free camera",
            Self::Macro => "Macro",
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Shot {
    subject: Option<u8>,
    other: Option<u8>,
    start: u32,
}

impl Shot {
    fn event(cue: Cue, tick: u32) -> Self {
        Self {
            subject: Some(cue.subject),
            other: cue.other,
            start: tick,
        }
    }

    fn actor(self, frame: &Frame) -> Option<&Actor> {
        self.subject.and_then(|id| visible(frame, id))
    }
}

fn visible(frame: &Frame, id: u8) -> Option<&Actor> {
    frame.player(id).filter(|p| p.visible && p.connected)
}

fn watchable(player: &Actor) -> bool {
    player.visible && player.alive()
}

fn coords(p: Point) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

fn looking_at(actor: &Actor, target: &Actor) -> f32 {
    let [x, y, _] = coords(target.pos - actor.pos);
    let [ax, ay, _] = coords(actor.aim - actor.pos);
    ((x * ax + y * ay) / (x.hypot(y) * ax.hypot(ay)).max(1.)).max(0.)
}

fn objective(frame: &Frame, id: u8) -> bool {
    match frame.mode {
        Mode::Ctf => frame
            .objectives
            .flags
            .iter()
            .any(|flag| flag.carrier == Some(id)),
        Mode::Competitive => {
            let bomb = &frame.objectives.bomb;
            bomb.carrier == Some(id) || bomb.user == Some(id)
        }
        _ => false,
    }
}

fn contest(frame: &Frame, prior: Option<u8>) -> Shot {
    let mut best = Shot {
        start: frame.tick,
        ..Shot::default()
    };
    let mut highest = f32::NEG_INFINITY;
    for subject in frame.players.iter().filter(|p| watchable(p)) {
        let mut rank = if objective(frame, subject.id) { 5. } else { 0. };
        if subject.fire_ready > frame.tick {
            rank += 2.;
        }
        if subject.flash_until > frame.tick {
            rank -= 1.;
        }
        if Some(subject.id) == prior {
            rank -= 1.;
        }
        let mut other = None;
        let mut facing = 0.;
        let mut closest = 720 * 720;
        for player in &frame.players {
            if !watchable(player) || subject.allied(player) {
                continue;
            }
            let distance = subject.pos.distance_squared(player.pos);
            if distance >= closest {
                continue;
            }
            let mutual = looking_at(subject, player) + looking_at(player, subject);
            let weight = (1. + mutual) * (1. - (distance as f32).sqrt() / 720.);
            if weight <= facing
                || !bulanci_core::arena::combat::visible(frame, subject.pos + EYE, player.pos + EYE)
            {
                continue;
            }
            closest = distance;
            other = Some(player.id);
            facing = weight;
        }
        rank += 3. * facing;
        if rank > highest {
            highest = rank;
            best.subject = Some(subject.id);
            best.other = other;
        }
    }
    best
}

#[derive(Clone, Copy)]
struct Rig {
    view: View,
    shot: Shot,
    camera: Camera,
    zoom: f32,
    yaw: f32,
    anchor: Option<Point>,
    grenade: Option<u32>,
    armed: bool,
}

impl Default for Rig {
    fn default() -> Self {
        Self {
            view: View::Auto,
            shot: Shot::default(),
            camera: Camera::default(),
            zoom: 1.,
            yaw: 0.,
            anchor: None,
            grenade: None,
            armed: false,
        }
    }
}

#[derive(Default)]
pub(super) struct Director {
    rig: Rig,
    saved: Option<Rig>,
    movement: [bool; 6],
    last: Option<u32>,
    locked: bool,
    initialized: bool,
}

impl Director {
    pub fn camera(&self) -> Camera {
        self.rig.camera
    }

    pub fn view(&self) -> View {
        self.rig.view
    }

    pub fn subject<'a>(&self, frame: &'a Frame) -> Option<&'a Actor> {
        self.rig.shot.actor(frame)
    }

    pub fn label(&self) -> &'static str {
        if self.rig.grenade.is_some() {
            "Grenade cam"
        } else if self.rig.armed {
            "Next grenade"
        } else {
            self.rig.view.label()
        }
    }

    pub fn select(&mut self, view: View) {
        self.locked = false;
        self.rig.armed = false;
        self.rig.grenade = None;
        self.rig.anchor = None;
        self.rig.view = view;
        self.rig.zoom = if view == View::Free {
            self.rig.camera.zoom
        } else {
            1.
        };
        self.rig.yaw = if view == View::Free {
            self.rig.camera.yaw
        } else {
            0.
        };
        if view == View::Auto {
            self.rig.shot = Shot::default();
        }
    }

    pub fn replay(&mut self, cue: Option<Cue>) {
        self.saved.get_or_insert(self.rig);
        self.select(View::Auto);
        if let Some(cue) = cue {
            self.rig.shot = Shot::event(cue, cue.tick.saturating_sub(3 * u64::from(HZ)) as u32);
            self.locked = true;
        }
        self.last = None;
    }

    pub fn resume(&mut self) {
        if let Some(rig) = self.saved.take() {
            self.rig = rig;
        }
        self.locked = false;
        self.last = None;
    }

    pub fn movement(&mut self, key: KeyCode, pressed: bool) -> bool {
        use KeyCode::*;
        let Some(index) = [KeyA, KeyD, KeyW, KeyS, KeyZ, KeyX]
            .iter()
            .position(|k| *k == key)
        else {
            return false;
        };
        self.movement[index] = pressed;
        if pressed && (index < 4 || self.rig.view == View::Overview) {
            self.select(View::Free);
        }
        true
    }

    pub fn zoom(&mut self, lines: f32) {
        if self.rig.view == View::Overview {
            self.select(View::Free);
        }
        self.rig.zoom = (self.rig.zoom * 1.2_f32.powf(lines)).clamp(MIN_ZOOM, MAX_ZOOM);
    }

    pub fn cutaway(&self, frame: &Frame) -> Option<Point> {
        if self.rig.grenade.is_some() {
            return None;
        }
        match self.view() {
            View::Free => self.rig.anchor,
            View::Overview => None,
            View::Follow | View::Macro | View::Auto => {
                self.subject(frame).filter(|p| p.alive()).map(|p| p.pos)
            }
        }
    }

    pub fn relocate(&mut self, point: Point) {
        self.select(View::Free);
        self.rig.anchor = Some(point);
        self.rig.camera.center = coords(point + EYE);
        self.rig.camera.pitch = Camera::default().pitch;
        self.rig.zoom = self.rig.zoom.max(1.);
        self.rig.camera.zoom = self.rig.zoom;
        self.initialized = true;
        self.last = None;
    }

    pub fn pan(&mut self, dx: i32, dy: i32) {
        if dx == 0 && dy == 0 {
            return;
        }
        if self.rig.view != View::Free {
            self.select(View::Free);
        }
        self.shift(dx as f32, dy as f32);
    }

    fn shift(&mut self, dx: f32, dy: f32) {
        if dx == 0. && dy == 0. {
            return;
        }
        self.rig.anchor = None;
        let cam = &mut self.rig.camera;
        let [x, y] = cam.unproject([400. + dx, 300. + dy], cam.center[2]);
        cam.center[0] = x;
        cam.center[1] = y;
    }

    pub fn focus(&mut self, id: u8) {
        let start = if matches!(self.rig.view, View::Macro | View::Follow) {
            self.locked = false;
            self.rig.armed = false;
            self.rig.grenade = None;
            self.rig.shot.start
        } else {
            self.select(View::Follow);
            self.last.unwrap_or_default()
        };
        self.rig.shot = Shot {
            subject: Some(id),
            start,
            ..Shot::default()
        };
    }

    pub fn cycle(&mut self, timeline: &Timeline, reverse: bool) {
        let Some(frame) = timeline.frame() else {
            return;
        };
        let len = frame.players.len();
        let fallback = if reverse { 0 } else { len.saturating_sub(1) };
        let mut index = self.subject(frame).map_or(fallback, |p| p.id as usize);
        for _ in 0..len {
            index = if reverse { index + len - 1 } else { index + 1 } % len;
            let player = &frame.players[index];
            if watchable(player) {
                self.focus(player.id);
                return;
            }
        }
    }

    pub fn pick(&mut self, timeline: &Timeline, x: i32, y: i32) {
        let Some(frame) = timeline.frame() else {
            return;
        };
        let camera = self.camera();
        let half_width = (20. * camera.zoom).max(10.);
        let half_height = ((CROWN + HEEL) * 0.5 * camera.zoom).max(10.);
        let lift = (CROWN - HEEL) * 0.5 * camera.zoom;
        let closest = frame
            .players
            .iter()
            .filter(|p| watchable(p))
            .filter_map(|p| {
                let [px, py] = camera.project(p.pos);
                let dx = (px - x as f32) / half_width;
                let dy = (py - y as f32 - lift) / half_height;
                let distance = dx * dx + dy * dy;
                (distance <= 1.).then_some((p.id, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((id, _)) = closest {
            self.focus(id);
        }
    }

    pub fn grenade(&mut self, timeline: &Timeline) {
        if self.rig.armed || self.rig.grenade.is_some() {
            self.rig.armed = false;
            self.rig.grenade = None;
        } else {
            self.rig.armed = true;
            if let Some(frame) = timeline.frame() {
                self.acquire(frame);
            }
        }
    }

    fn acquire<'a>(&mut self, frame: &'a Frame) -> Option<&'a Projectile> {
        if self.rig.armed {
            if let Some(p) = frame
                .ordnance
                .iter()
                .filter(|p| {
                    matches!(
                        p.weapon,
                        Weapon::Flash | Weapon::Smoke | Weapon::Explosive | Weapon::Rocket
                    )
                })
                .max_by_key(|p| (Some(p.owner) == self.rig.shot.subject, p.id))
            {
                self.rig.grenade = Some(p.id);
                self.rig.armed = false;
            }
        }
        let id = self.rig.grenade?;
        let projectile = frame.ordnance.iter().find(|p| p.id == id);
        if projectile.is_none() {
            self.rig.grenade = None;
        }
        projectile
    }

    fn cut(&mut self, frame: &Frame, timeline: &Timeline, jump: bool) {
        let shot = self.rig.shot;
        let actor = shot.actor(frame);
        let alive = actor.is_some_and(watchable);
        let age = frame.tick.saturating_sub(shot.start);
        if self.rig.view != View::Auto {
            if !alive && matches!(self.rig.view, View::Follow | View::Macro) {
                self.cycle(timeline, false);
            }
            return;
        }
        if self.locked {
            if let Some(cue) = timeline.highlight() {
                self.rig.shot = Shot::event(cue, shot.start);
                if self.rig.shot.actor(frame).is_none() {
                    self.rig.shot.subject = cue.other;
                    self.rig.shot.other = None;
                }
                return;
            }
        }
        let now = u64::from(frame.tick);
        let decisive = timeline
            .cues()
            .iter()
            .rev()
            .take_while(|cue| cue.tick + u64::from(HZ) >= now)
            .find(|cue| {
                cue.tick <= now
                    && (jump || cue.tick > u64::from(shot.start))
                    && matches!(
                        cue.event,
                        Event::Objective(
                            ObjectiveEvent::Captured { .. }
                                | ObjectiveEvent::Planted { .. }
                                | ObjectiveEvent::Defused { .. }
                        )
                    )
                    && visible(frame, cue.subject).is_some_and(watchable)
            });
        if let Some(&cue) = decisive {
            self.rig.shot = Shot::event(cue, frame.tick);
            return;
        }
        if !jump && actor.is_some() && age < MIN_SHOT {
            let recent_hit = || {
                timeline
                    .cues()
                    .iter()
                    .rev()
                    .take_while(|cue| cue.tick + u64::from(HZ / 3) >= now)
                    .any(|cue| cue.tick <= now && cue.other == shot.subject)
            };
            if alive || recent_hit() {
                return;
            }
        }
        let event = timeline.cues().iter().rev().find(|cue| {
            cue.tick <= now + u64::from(MIN_SHOT)
                && cue.tick + u64::from(HZ) >= now
                && visible(frame, cue.subject).is_some_and(watchable)
        });
        if let Some(&cue) = event {
            self.rig.shot = Shot::event(cue, frame.tick);
        } else if jump || !alive || age >= MAX_SHOT {
            self.rig.shot = contest(frame, shot.subject);
        }
    }

    pub fn update(&mut self, timeline: &Timeline, dt: Duration) {
        let Some(frame) = timeline.frame() else {
            return;
        };
        if !self.initialized {
            self.initialized = true;
            if self.rig.view == View::Free {
                let map = frame.map();
                self.rig.camera.center = [map.width as f32 * 0.5, map.height as f32 * 0.5, 0.];
            }
        }
        let jump = self
            .last
            .is_none_or(|last| last > frame.tick || frame.tick - last > HZ);
        self.last = Some(frame.tick);
        let seconds = dt.as_secs_f32().min(0.1);
        let axis = |i: usize| (self.movement[i + 1] as i8 - self.movement[i] as i8) as f32;
        self.rig.yaw = (self.rig.yaw + axis(4) * 1.7 * seconds).rem_euclid(TAU);
        if self.rig.view == View::Free {
            let (dx, dy) = (axis(0), axis(2));
            let scale = 520. * seconds / dx.hypot(dy).max(1.);
            self.shift(dx * scale, dy * scale);
        }
        let prior = self.rig.shot;
        self.cut(frame, timeline, jump);
        let shot = self.rig.shot;
        let cut = self.rig.view == View::Auto
            && (shot.subject != prior.subject || shot.other != prior.other)
            && shot.actor(frame).is_some_and(|actor| {
                let [x, y] = self.rig.camera.project(actor.pos + EYE);
                !(100.0..700.).contains(&x) || !(90.0..460.).contains(&y)
            });
        let mut target = self.rig.target(frame);
        let projectile = self.acquire(frame);
        if let Some(projectile) = projectile {
            target.center = coords(projectile.pos);
            target.zoom = 2. * self.rig.zoom;
            target.pitch = 47_f32.to_radians();
        }
        target.zoom = target.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        let map = frame.map();
        target.center[0] = target.center[0].clamp(0., map.width as f32);
        target.center[1] = target.center[1].clamp(0., map.height as f32);
        transition(
            &mut self.rig.camera,
            target,
            jump || (cut && projectile.is_none()),
            seconds,
        );
        if let Some(p) = projectile {
            keep_in_view(&mut self.rig.camera, frame, p.pos, None);
        } else if matches!(self.rig.view, View::Auto | View::Follow | View::Macro) {
            if let Some(subject) = self.rig.shot.actor(frame) {
                let other = self
                    .rig
                    .shot
                    .other
                    .filter(|_| self.rig.view == View::Auto)
                    .and_then(|id| visible(frame, id));
                keep_in_view(
                    &mut self.rig.camera,
                    frame,
                    subject.pos,
                    other.map(|p| p.pos),
                );
            }
        }
    }
}

const CROWN: f32 = ACTOR_SIDE * 2. / 3.;
const HEEL: f32 = ACTOR_SIDE / 6.;
const FOOTER: f32 = 476.;

fn header(frame: &Frame) -> f32 {
    if matches!(frame.phase, Phase::RoundOver | Phase::Finished) {
        126.
    } else {
        96.
    }
}

fn keep_in_view(camera: &mut Camera, frame: &Frame, subject: Point, other: Option<Point>) {
    let map = frame.map();
    let mut lower = [f32::INFINITY; 2];
    let mut upper = [f32::NEG_INFINITY; 2];
    for corner in [[0., 0.], [800., 0.], [0., 600.], [800., 600.]] {
        let world = camera.unproject(corner, 0.);
        for i in 0..2 {
            lower[i] = lower[i].min(world[i]);
            upper[i] = upper[i].max(world[i]);
        }
    }
    let mut fit = camera.center;
    for (i, size) in [map.width, map.height].into_iter().enumerate() {
        let lo = -lower[i];
        let hi = size as f32 - upper[i];
        fit[i] += if lo <= hi {
            0f32.clamp(lo, hi)
        } else {
            (lo + hi) * 0.5
        };
    }
    let [x, y] = camera.project_f32(fit);
    let top = header(frame) + CROWN * camera.zoom;
    let bottom = FOOTER - HEEL * camera.zoom;
    let side = 100. + 20. * camera.zoom;
    let a = camera.project(subject);
    let b = camera.project(other.unwrap_or(subject));
    let aim = |center: f32, offset: f32, p: f32, q: f32, low: f32, high: f32| {
        let left = p.max(q) - high;
        let right = p.min(q) - low;
        center
            + if left <= right {
                (offset - center).clamp(left, right)
            } else {
                (offset - center).clamp(p - high, p - low)
            }
    };
    let x = aim(400., x, a[0], b[0], side, 800. - side);
    let y = aim(300., y, a[1], b[1], top, bottom);
    if x == 400. && y == 300. {
        return;
    }
    let [cx, cy] = camera.unproject([x, y], camera.center[2]);
    camera.center[0] = cx;
    camera.center[1] = cy;
}

impl Rig {
    fn target(&self, frame: &Frame) -> Camera {
        let map = frame.map();
        if self.view == View::Free {
            return Camera {
                yaw: self.yaw,
                zoom: self.zoom,
                ..self.camera
            };
        }
        let actor = self
            .shot
            .actor(frame)
            .filter(|_| self.view != View::Overview);
        let Some(actor) = actor else {
            let (w, h) = (map.width as f32, map.height as f32);
            return Camera {
                center: [w * 0.5, h * 0.5, 0.],
                zoom: (754. / w).min(454. / h),
                pitch: FRAC_PI_2,
                yaw: 0.,
            };
        };
        let mut pose = Camera {
            center: coords(actor.pos + EYE),
            yaw: self.yaw,
            ..Camera::default()
        };
        let elapsed = frame.tick.saturating_sub(self.shot.start) as f32 / HZ as f32;
        let [dx, dy, _] = coords(actor.aim - actor.pos);
        let lead = dx.hypot(dy).max(1.);
        let other = self.shot.other.and_then(|id| visible(frame, id));
        if self.view == View::Macro {
            let arc = (elapsed * 0.8).sin();
            pose.yaw += 0.30 * arc;
            let edge = actor
                .pos
                .x
                .min(map.width - actor.pos.x)
                .min(actor.pos.y)
                .min(map.height - actor.pos.y);
            let weight = ((158. - edge as f32) / 96.).clamp(0., 1.);
            let pitch = 41. + 5. * arc;
            pose.pitch =
                (pitch + (58. - pitch) * weight * weight * (3. - 2. * weight)).to_radians();
            pose.zoom = 3.25 + 0.35 * arc;
            pose.center[0] += 12. * dx / lead;
            pose.center[1] += 12. * dy / lead;
        } else if let Some(other) = other.filter(|_| self.view == View::Auto) {
            let target = coords(other.pos + EYE);
            let [x, y] = pose.project_f32(target);
            let space = FOOTER - header(frame);
            let fit =
                (600. / ((x - 400.).abs() + 40.)).min(space / ((y - 300.).abs() + CROWN + HEEL));
            for (p, q) in pose.center.iter_mut().zip(target) {
                *p = (*p + q) * 0.5;
            }
            pose.zoom = fit.min(2.35 + 0.2 * (elapsed * 1.5).sin());
        } else {
            pose.center[0] += 45. * dx / lead;
            pose.center[1] += 45. * dy / lead;
            pose.zoom = if self.view == View::Follow { 1.5 } else { 1.2 };
        }
        pose.zoom *= self.zoom;
        pose
    }
}

fn transition(current: &mut Camera, target: Camera, jump: bool, seconds: f32) {
    let [x, y] = current.project_f32(target.center);
    if jump || (x - 400.).hypot(y - 300.) > 750. {
        *current = target;
        return;
    }
    let track = 1. - (-16. * seconds).exp();
    let ease = 1. - (-7. * seconds).exp();
    for (p, q) in current.center.iter_mut().zip(target.center) {
        *p += (q - *p) * track;
    }
    current.zoom *= (target.zoom / current.zoom).powf(ease);
    current.yaw += ((target.yaw - current.yaw + PI).rem_euclid(TAU) - PI) * ease;
    current.pitch += (target.pitch - current.pitch) * ease;
}
