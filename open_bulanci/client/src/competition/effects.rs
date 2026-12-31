mod brushes;
mod clouds;
mod history;
mod impacts;
pub(super) mod mines;
mod particles;
mod portal;
mod residue;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

use super::studio::{sheet_texture, Cast, ACTOR_SIDE};
use super::world::{Camera, Scene};
use crate::arena::RetailAssets;
use crate::gfx::{Canvas, Color, Rect, Texture, HEIGHT, WIDTH};
use anyhow::Result;
use brushes::Brush;
use bulanci_core::arena::content::{self, atlas::Sheet};
use bulanci_core::arena::{combat, Frame, Phase, Point, Projectile, Weapon, HZ};
use history::{Cue, History, Mark};

const PIVOT: f32 = 0.5;
const EXPLOSION_TRACK: u32 = 0x100b2;
const FRAY_TRACK: u32 = 0x100cc;
const DEBRIS_START_FRAME: usize = 3;
const PULSE_TICKS: u32 = HZ / 10;
const TRACER_TICKS: u32 = HZ / 4;

pub(super) fn charge_lit(frame: &Frame) -> bool {
    frame.phase == Phase::Live
        && frame
            .objectives
            .bomb
            .last_pulse(frame.tick)
            .is_some_and(|pulse| frame.tick - pulse < PULSE_TICKS)
}

fn tint([r, g, b]: [u8; 3], alpha: f32) -> Color {
    Color::new(r, g, b, (alpha.clamp(0., 1.) * 255.).round() as u8)
}

fn unit(age: u32, duration: u32) -> f32 {
    (age as f32 / duration as f32).min(1.)
}

fn center(p: Point) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

fn atlas(row: usize, view: usize) -> Rect {
    let layout = content::atlas();
    let cell = layout.cell as f32;
    Rect::new(view as f32 * cell, row as f32 * cell, cell, cell)
}

fn bearing(camera: Camera, dir: Point) -> usize {
    let angle = (dir.y as f32).atan2(dir.x as f32) - camera.yaw;
    (angle / std::f32::consts::FRAC_PI_4).round().rem_euclid(8.) as usize
}

pub(super) struct Effects {
    payload: mines::Payload,
    portal: [Option<Texture>; portal::FRAMES],
    flames: Vec<Texture>,
    fray: Vec<Texture>,
    history: History,
}

impl Effects {
    pub fn new() -> Result<Self> {
        Ok(Self {
            payload: mines::Payload::load()?,
            portal: Default::default(),
            flames: Vec::new(),
            fray: Vec::new(),
            history: History::default(),
        })
    }

    pub fn attach(&mut self, assets: &RetailAssets) {
        let clip = |track, first| {
            let duration = assets.last_frame_ms(track).unwrap_or_default().min(2000);
            (0..=duration * u64::from(HZ) / 1000)
                .map(|t| assets.frame_once(track, (t * 1000 / u64::from(HZ)) as u32))
                .skip_while(|&frame| frame < first)
                .filter_map(|frame| assets.texture(track, frame))
                .collect()
        };
        self.flames = clip(EXPLOSION_TRACK, 0);
        self.portal = std::array::from_fn(|i| assets.texture(crate::arena::PORTAL, i));
        self.fray = clip(FRAY_TRACK, DEBRIS_START_FRAME);
    }

    pub fn reset(&mut self) {
        self.history = History::default();
    }

    pub fn observe(&mut self, frame: &Frame) {
        self.history.observe(frame);
    }
}

struct View<'a> {
    scene: &'a mut Scene,
    camera: Camera,
    art: &'a Effects,
    cast: &'a Cast,
}

impl View<'_> {
    fn near(&self, pos: Point, radius: f32) -> bool {
        let [x, y] = self.camera.project(pos);
        let pad = radius * self.camera.zoom;
        x >= -pad && y >= -pad && x <= WIDTH as f32 + pad && y <= HEIGHT as f32 + pad
    }

    fn area(&self, pos: Point, w: f32, h: f32, pivot: f32) -> Rect {
        let [x, y] = self.camera.project(pos);
        let w = w * self.camera.zoom;
        let h = h * self.camera.zoom;
        Rect::new(x - w * PIVOT, y - h * pivot, w, h)
    }

    fn dab(&mut self, brush: Brush, pos: Point, w: f32, h: f32, color: Color) {
        let area = self.area(pos, w, h, PIVOT);
        self.scene.billboard(
            &self.art.payload.atlas,
            Some(brush.rect()),
            area,
            color,
            pos,
        );
    }

    fn tumble(&mut self, brush: Brush, pos: Point, size: [f32; 2], color: Color, roll: f32) {
        self.scene.tumble(
            &self.art.payload.atlas,
            brush.rect(),
            size,
            color,
            pos,
            roll,
        );
    }

    fn glow(&mut self, pos: Point, reach: f32, color: [u8; 3], strength: f32) {
        self.dab(Brush::Haze, pos, reach, reach, tint(color, strength));
    }

    fn plume(&mut self, origin: Point, brush: Brush, pos: Point, w: f32, h: f32, color: Color) {
        let area = self.area(pos, w, h, PIVOT);
        self.scene.plume(
            &self.art.payload.atlas,
            Some(brush.rect()),
            area,
            color,
            pos,
            origin,
        );
    }
}

impl Effects {
    pub fn sniper_impact(&self, frame: &Frame, shooter: u8) -> Option<(Point, f32)> {
        self.history.active(frame).find_map(|(mark, age)| {
            let Cue::Death {
                victim,
                sniper: Some(owner),
            } = mark.cue
            else {
                return None;
            };
            if owner != shooter
                || age >= TRACER_TICKS
                || frame.player(victim).is_some_and(|p| p.alive())
            {
                return None;
            }
            let center = mark.pos + Point::new(0, 0, combat::HEIGHT / 2);
            Some((center, 1. - unit(age, TRACER_TICKS).powi(2)))
        })
    }

    pub fn scene(&self, scene: &mut Scene, frame: &Frame, camera: Camera, cast: &Cast) {
        let mut view = View {
            scene,
            camera,
            art: self,
            cast,
        };
        self.history.residue.draw(&mut view, frame);
        for piece in self.history.fragments(frame) {
            if !frame.destruction.shattered(piece.part()) {
                continue;
            }
            let [x, y, z] = piece.pos.map(|v| v.round() as i32);
            if view.near(
                Point::new(x, y, z),
                piece.half.into_iter().sum::<f32>() + 16.,
            ) {
                view.scene.fragment(*piece);
            }
        }
        if charge_lit(frame) {
            let beacon = frame.objectives.bomb.pos + Point::new(0, 0, 17);
            view.scene.light(beacon, [255, 10, 5], 60., 1.5);
            view.glow(beacon, 39., [255, 52, 15], 0.65);
        }
        for projectile in &frame.ordnance {
            if view.near(projectile.pos, 66.) {
                view.projectile(frame, projectile);
            }
        }
        for (mark, age) in self.history.active(frame) {
            view.mark(frame, mark, age);
        }
        for cloud in &frame.smokes {
            if view.near(cloud.pos, combat::SMOKE_RADIUS as f32 * 1.6) {
                view.cloud(frame, cloud);
            }
        }
    }

    pub fn overlay(&self, canvas: &mut Canvas, frame: &Frame, camera: Camera, local: Option<u8>) {
        let Some(player) = local.and_then(|id| frame.player(id)) else {
            return;
        };
        let screen = Rect::new(0., 0., WIDTH as f32, HEIGHT as f32);
        let shade = |canvas: &mut Canvas, ink| {
            canvas.sprite(&self.payload.atlas, Some(Brush::Edge.rect()), screen, ink)
        };
        if !player.alive() {
            if let Some((_, age)) = self.history.active(frame).find(|(mark, age)| {
                *age < HZ && matches!(mark.cue,Cue::Death { victim, .. } if victim==player.id)
            }) {
                let fade = 1. - unit(age, HZ);
                shade(canvas, tint([74, 12, 16], 0.7 * fade));
            }
            return;
        }
        if !frame.smokes.is_empty() {
            let eye = combat::aim_at(player);
            if combat::obscured(frame, eye, eye) {
                clouds::footing(canvas, camera, player.pos);
            }
        }
        let left = player.flash_until.saturating_sub(frame.tick);
        if left > 0 {
            let fade = unit(left, HZ * 2 / 3);
            let white = fade * fade * (3. - 2. * fade);
            canvas.draw_rectangle(
                0,
                0,
                WIDTH as i32,
                HEIGHT as i32,
                tint([255, 251, 232], white),
            );
            shade(canvas, tint([190, 217, 238], 0.48 * fade));
        }
    }
}

fn offset(point: Point, x: f32, y: f32, z: f32) -> Point {
    point + Point::new(x.round() as i32, y.round() as i32, z.round() as i32)
}

fn scaled(vector: Point, distance: f32) -> Point {
    let [x, y, z] = center(vector);
    let scale = distance / (x * x + y * y + z * z).sqrt().max(1.);
    offset(Point::default(), x * scale, y * scale, z * scale)
}

impl View<'_> {
    fn clearance(&self, frame: &Frame, shot: &Projectile) -> f32 {
        let Some(actor) = frame.player(shot.owner).filter(|a| a.visible && a.alive()) else {
            return f32::INFINITY;
        };
        let Some(age) = actor
            .motion
            .last_shot(shot.weapon)
            .and_then(|fired| frame.tick.checked_sub(fired))
            .filter(|&age| age < HZ / 5)
        else {
            return f32::INFINITY;
        };
        let distance = (combat::aim_at(actor).distance_squared(shot.pos) as f32).sqrt();
        distance - self.cast.barrel(shot.weapon) + super::studio::kickback(shot.weapon, age)
    }

    fn projectile(&mut self, frame: &Frame, p: &Projectile) {
        let clearance = match p.weapon {
            Weapon::Pistol | Weapon::MachineGun | Weapon::Shotgun | Weapon::Rocket => {
                self.clearance(frame, p)
            }
            _ => f32::INFINITY,
        };
        if clearance <= 0. {
            return;
        }
        let (row, side) = match p.weapon {
            Weapon::Explosive => (0, 24.),
            Weapon::Smoke => (1, 26.),
            Weapon::Flash => (2, 26.),
            Weapon::Rocket => (3, 46.),
            Weapon::Mine => {
                return self.art.payload.mine(
                    self.scene,
                    self.camera,
                    frame.terrain(),
                    p,
                    frame.tick,
                )
            }
            _ => {
                let length = match p.weapon {
                    Weapon::Shotgun => 9.,
                    Weapon::MachineGun => 18.,
                    _ => 14.,
                };
                let start = p.pos - scaled(p.velocity, clearance.min(length));
                self.scene.tracer(
                    start,
                    p.pos,
                    if p.weapon == Weapon::Shotgun {
                        3.8
                    } else {
                        5.4
                    },
                    Color::new(255, 126, 22, 255),
                );
                return;
            }
        };
        let mut heading = bearing(self.camera, p.velocity);
        let terrain = frame.terrain();
        let floor = Point {
            z: terrain.floor(p.pos),
            ..p.pos
        };
        let ground = terrain.clear(p.pos, floor + Point::new(0, 0, 1));
        let radius = side * 0.24;
        if ground {
            self.scene.raised_shadow(p.pos, floor, radius);
        }
        let mut anchor = p.pos;
        match p.weapon {
            Weapon::Rocket => {
                let tail = p.pos - scaled(p.velocity, clearance.min(12.));
                let trail = 23. + (frame.tick % 3) as f32;
                let end = p.pos - scaled(p.velocity, clearance.min(trail));
                self.scene
                    .streak(end, tail, 6., Color::new(252, 153, 34, 217));
                self.scene.streak(end, tail, 2., Color::WHITE);
                self.glow(tail, 38., [255, 139, 16], 1.);
                self.scene.light(tail, [255, 146, 52], 66., 0.9);
                for i in 1..=4 {
                    if trail + i as f32 * 8. > clearance {
                        break;
                    }
                    let puff = end - scaled(p.velocity, i as f32 * 8.);
                    let size = 7. + i as f32 * 2.7;
                    self.dab(
                        Brush::smoke(i),
                        puff,
                        size,
                        size,
                        tint([202, 194, 176], 0.39 - 0.06 * i as f32),
                    );
                }
            }
            _ => {
                if p.velocity != Point::default() {
                    heading = (heading + frame.tick as usize / 3) % 8;
                }
                anchor.z += 4;
                let top = anchor + Point::new(0, 0, radius.ceil() as i32);
                if let Some(cover) = terrain.trace(p.pos, top) {
                    let clearance = (cover.pos.z - floor.z) / 2;
                    anchor.z = cover.pos.z - clearance.min(radius.ceil() as i32);
                }
            }
        }
        let payload = &self.art.payload;
        let cell = row * content::atlas::VIEWS + heading;
        let area = self.area(anchor, side, side, PIVOT);
        let Some((source, screen)) = payload.grid.place(cell, area) else {
            return;
        };
        self.scene.relief(
            &payload.color,
            &payload.normals,
            &payload.relief,
            Some(source),
            screen,
            Color::WHITE,
            anchor,
        );
    }
}
