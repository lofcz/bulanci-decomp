use super::world::{Camera, Scene};
use crate::gfx::{Color, Rect, Texture};
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::combat::{HEIGHT, RADIUS, SUBPIXEL};
use bulanci_core::arena::content;
use bulanci_core::arena::{Actor, Frame, Mode, Point, Weapon, HZ};

const CELL: f32 = 128.;
const VIEWS: usize = 8;
const VIEW_STEP: f32 = std::f32::consts::TAU / VIEWS as f32;
const ANCHOR: [f32; 2] = [64., 96.];
const ACTOR_SCALE: f32 = 78. / CELL;
const WALK_FRAME: u32 = HZ / 7;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Motion {
    Idle,
    Left,
    Right,
    Dash,
    Rise,
    Tuck,
    Brace,
}

impl Motion {
    fn select(frame: &Frame, actor: &Actor, ground: Point) -> Self {
        if actor.dash_until > frame.tick {
            return Self::Dash;
        }
        if actor.pos.z > ground.z {
            let standing_on_player = actor.velocity.z == 0
                && actor.pos.z - ground.z >= HEIGHT
                && frame.players.iter().any(|other| {
                    let top = other.pos + Point::new(0, 0, HEIGHT);
                    top.z == actor.pos.z
                        && other.visible
                        && other.alive()
                        && top.distance_squared(actor.pos) < i64::from(2 * RADIUS).pow(2)
                });
            if !standing_on_player {
                return if actor.velocity.z > SUBPIXEL {
                    Self::Rise
                } else if actor.velocity.z < -SUBPIXEL {
                    Self::Brace
                } else {
                    Self::Tuck
                };
            }
        }
        if actor.velocity.x == 0 && actor.velocity.y == 0 {
            Self::Idle
        } else if (frame.tick / WALK_FRAME + u32::from(actor.id)) & 1 == 0 {
            Self::Left
        } else {
            Self::Right
        }
    }
}

type HandSockets = [[[f32; 2]; VIEWS]; Motion::Brace as usize + 1];

#[derive(serde::Deserialize)]
struct Sockets {
    right_hand: HandSockets,
    left_hand: HandSockets,
    flag_socket: [f32; 2],
}

impl Sockets {
    fn load() -> Result<Self> {
        let sockets = content::read("studio/atlas.json").context("missing studio/atlas.json")?;
        serde_json::from_slice(sockets).context("invalid studio/atlas.json")
    }

    fn grip(&self, pose: Pose, motion: usize) -> Pose {
        let facing = pose.column;
        let hand = if pose.faces_left() {
            &self.left_hand
        } else {
            &self.right_hand
        };
        pose.align(self.right_hand[0][facing], hand[motion][facing])
    }
}

const TINT: [[u8; 3]; 12] = [
    [86, 171, 255],
    [255, 93, 78],
    [134, 242, 62],
    [253, 196, 41],
    [204, 118, 255],
    [34, 224, 193],
    [255, 129, 182],
    [255, 146, 49],
    [174, 200, 255],
    [233, 231, 211],
    [173, 207, 56],
    [207, 159, 98],
];

fn dye(index: usize) -> Color {
    let [r, g, b] = TINT[index % TINT.len()];
    Color::new(r, g, b, 255)
}

struct Sheet {
    color: Texture,
    normals: Texture,
    depth: Texture,
}

pub(super) fn sheet_texture(path: &str, rows: u32) -> Result<Texture> {
    let bytes = content::read(path).with_context(|| format!("missing {path}"))?;
    let texture = Texture::decode(bytes).with_context(|| format!("decode {path}"))?;
    ensure!(
        texture.width() == VIEWS as u32 * CELL as u32 && texture.height() == rows * CELL as u32,
        "bad studio sheet dimensions in {path}"
    );
    Ok(texture)
}

impl Sheet {
    fn load(name: &str, rows: u32) -> Result<Self> {
        let load = |suffix: &str| sheet_texture(&format!("studio/{name}{suffix}.png"), rows);
        Ok(Self {
            color: load("")?,
            normals: load("_normals")?,
            depth: load("_depth")?,
        })
    }

    fn silhouette(&self, row: usize, column: usize) -> Rect {
        let side = CELL as usize;
        let x = column * side;
        let y = row * side;
        let mut left = x + side;
        let mut top = y + side;
        let mut right = x;
        let mut bottom = y;
        for v in y..y + side {
            let start = (v * self.color.width() as usize + x) * 4;
            for (offset, px) in self.color.0.rgba[start..start + side * 4]
                .chunks_exact(4)
                .enumerate()
            {
                if px[3] != 0 {
                    left = left.min(x + offset);
                    right = right.max(x + offset + 1);
                    top = top.min(v);
                    bottom = v + 1;
                }
            }
        }
        Rect::new(
            left as f32,
            top as f32,
            right.saturating_sub(left) as f32,
            bottom.saturating_sub(top) as f32,
        )
    }

    fn emit(&self, scene: &mut Scene, pose: Pose, row: usize, tint: Color) {
        let source = Rect::new(pose.column as f32 * CELL, row as f32 * CELL, CELL, CELL);
        scene.relief(
            &self.color,
            &self.normals,
            &self.depth,
            Some(source),
            pose.area,
            tint,
            pose.feet,
        );
    }
}

#[derive(Clone, Copy)]
struct Pose {
    feet: Point,
    area: Rect,
    side: f32,
    column: usize,
}

pub(super) fn kickback(weapon: Weapon, age: u32) -> f32 {
    let duration = bulanci_core::arena::combat::fire_interval(weapon).min(HZ / 4);
    if age >= duration {
        return 0.;
    }
    let impulse = match weapon {
        Weapon::MachineGun => 2.5,
        Weapon::Pistol => 3.2,
        Weapon::Sniper => 5.,
        Weapon::Shotgun => 5.3,
        Weapon::Rocket => 6.,
        _ => return 0.,
    };
    let t = age as f32 / duration as f32;
    impulse * (1. - t).powi(2) * (t * 1.25 * std::f32::consts::PI).cos()
}

impl Pose {
    fn new(camera: Camera, feet: Point, facing: f32, scale: f32) -> Self {
        let [x, y] = camera.project(feet);
        let column = ((facing - camera.yaw) / VIEW_STEP)
            .round()
            .rem_euclid(VIEWS as f32) as usize;
        let unit = camera.zoom * scale;
        Self {
            feet,
            side: CELL * unit,
            area: Rect::new(
                x - ANCHOR[0] * unit,
                y - ANCHOR[1] * unit,
                CELL * unit,
                CELL * unit,
            ),
            column,
        }
    }

    fn faces_left(self) -> bool {
        (3..=5).contains(&self.column)
    }

    fn compress(mut self, remaining: u32) -> Self {
        let force = (remaining as f32 / (HZ / 4) as f32).min(1.).powi(2);
        let (w, h) = (self.side * force * 0.092, self.side * force * 0.205);
        self.area.width += w;
        self.area.height -= h;
        self.area.x -= w * ANCHOR[0] / CELL;
        self.area.y += h * ANCHOR[1] / CELL;
        self
    }

    fn recoil(mut self, camera: Camera, distance: f32) -> Self {
        if distance != 0. {
            let (down, right) = (self.column as f32 * VIEW_STEP).sin_cos();
            let (pitch, lift) = camera.pitch.sin_cos();
            let shift = distance * camera.zoom;
            self.area.x -= right * shift;
            self.area.y -= (down * pitch + 0.42 * lift) * shift;
        }
        self
    }

    fn mirror(mut self) -> Self {
        self.column = (VIEWS + VIEWS / 2 - self.column) % VIEWS;
        self.area.x += self.area.width;
        self.area.width = -self.area.width;
        self
    }

    fn align(self, from: [f32; 2], to: [f32; 2]) -> Self {
        let mut shifted = self;
        shifted.area.x += (to[0] * self.area.width - from[0] * self.side) / CELL;
        shifted.area.y += (to[1] * self.area.height - from[1] * self.side) / CELL;
        shifted.area.width = self.side;
        shifted.area.height = self.side;
        shifted
    }
}

pub(super) struct Cast {
    sockets: Sockets,
    body: Sheet,
    jump: Sheet,
    weapons: Sheet,
    gear: Sheet,
    icons: [Rect; Weapon::ALL.len()],
    objectives: Sheet,
}

fn site_boundary(scene: &mut Scene, frame: &Frame, site: Point) {
    use bulanci_core::arena::rules::SITE_RADIUS;
    const SEGMENTS: i32 = 48;
    let at = |index: i32| {
        let theta = std::f32::consts::TAU * index as f32 / SEGMENTS as f32;
        let (s, c) = theta.sin_cos();
        let delta = |axis: f32| (axis * SITE_RADIUS as f32).round() as i32;
        let mut p = site + Point::new(delta(c), delta(s), 18);
        p.z = frame.terrain().floor(p) + 2;
        p
    };
    for i in 0..SEGMENTS {
        if i % 4 == 3 {
            continue;
        }
        let (a, b) = (at(i), at(i + 1));
        if (a.z - b.z).abs() <= 12 {
            scene.streak(a, b, 1.8, Color::new(255, 201, 88, 176));
        }
    }
}

fn gear_row(weapon: Weapon) -> Option<usize> {
    match weapon {
        Weapon::Sniper => Some(0),
        Weapon::Explosive => Some(1),
        Weapon::Smoke => Some(2),
        Weapon::Flash => Some(3),
        _ => None,
    }
}

impl Cast {
    pub(super) fn barrel(&self, weapon: Weapon) -> f32 {
        let icon = self.icons[weapon as usize];
        (icon.x + icon.width - ANCHOR[0]) * ACTOR_SCALE
    }

    pub fn weapon_icon(&self, weapon: Weapon) -> (&Texture, Rect) {
        let sheet = if gear_row(weapon).is_some() {
            &self.gear
        } else {
            &self.weapons
        };
        (&sheet.color, self.icons[weapon as usize])
    }

    pub fn load() -> Result<Self> {
        let weapons = Sheet::load("weapons", 6)?;
        let gear = Sheet::load("gear", 4)?;
        let icons = Weapon::ALL.map(|weapon| {
            let (sheet, row) =
                gear_row(weapon).map_or((&weapons, weapon as usize), |row| (&gear, row));
            let column = usize::from(matches!(
                weapon,
                Weapon::Detonator | Weapon::Flash | Weapon::Smoke | Weapon::Explosive
            ));
            sheet.silhouette(row, column)
        });
        ensure!(
            icons.iter().all(|rect| rect.width > 0. && rect.height > 0.),
            "empty weapon sprite"
        );
        Ok(Self {
            sockets: Sockets::load()?,
            body: Sheet::load("actors", 8)?,
            jump: Sheet::load("jump", 3)?,
            weapons,
            gear,
            icons,
            objectives: Sheet::load("objectives", 9)?,
        })
    }

    fn objectives(&self, scene: &mut Scene, camera: Camera, frame: &Frame) {
        use std::f32::consts::FRAC_PI_2;
        let pose = |at| Pose::new(camera, at, FRAC_PI_2, ACTOR_SCALE);
        let art = &self.objectives;
        let goals = &frame.objectives;
        match frame.mode {
            Mode::Ctf => {
                for (id, flag) in goals.flags.iter().enumerate() {
                    let home = frame.map().flags[id];
                    let color = dye(id);
                    scene.shadow(home, 22.);
                    let pedestal = pose(home);
                    art.emit(scene, pedestal, 6, color);
                    let pole = if let Some(carrier) = flag.carrier {
                        if !frame.player(carrier).is_some_and(|p| p.visible) {
                            continue;
                        }
                        pose(flag.pos + Point::new(0, 0, 20))
                    } else if flag.home() {
                        pedestal.align(ANCHOR, self.sockets.flag_socket)
                    } else {
                        pose(flag.pos)
                    };
                    let waving = [0, 1, 2, 1][(frame.tick / WALK_FRAME % 4) as usize];
                    art.emit(scene, pole, waving, color);
                }
            }
            Mode::Competitive => {
                for (i, &site) in frame.map().sites.iter().enumerate() {
                    art.emit(scene, pose(site), 7, dye(i + 2));
                    site_boundary(scene, frame, site);
                }
                let bomb = goals.bomb;
                if bomb.carrier.is_none() && bomb.pos != Point::default() {
                    let model = if !bomb.planted() {
                        4
                    } else if super::effects::charge_lit(frame) {
                        5
                    } else {
                        8
                    };
                    scene.shadow(bomb.pos, 14.);
                    art.emit(scene, pose(bomb.pos), model, Color::WHITE);
                }
            }
            Mode::BattleRoyale => {
                for chest in &goals.supplies {
                    if chest.ready_at <= frame.tick {
                        scene.shadow(chest.pos, 19.);
                        art.emit(scene, pose(chest.pos), 3, Color::WHITE);
                    }
                }
            }
            Mode::Tdm | Mode::Lives => {}
        }
    }

    pub fn scene(&self, scene: &mut Scene, camera: Camera, frame: &Frame, local: Option<u8>) {
        self.objectives(scene, camera, frame);
        for actor in frame.players.iter().filter(|a| a.visible && a.alive()) {
            self.actor(scene, camera, frame, actor, local == Some(actor.id));
        }
    }

    fn actor(&self, scene: &mut Scene, camera: Camera, frame: &Frame, actor: &Actor, local: bool) {
        let v = actor.aim - actor.pos;
        let pose = Pose::new(
            camera,
            actor.pos,
            (v.y as f32).atan2(v.x as f32),
            ACTOR_SCALE,
        );
        let mut floor = actor.pos;
        floor.z = frame.terrain().support(floor);
        let motion = Motion::select(frame, actor, floor);
        let impulse = actor
            .motion
            .last_shot(actor.weapon)
            .and_then(|fired| frame.tick.checked_sub(fired))
            .map_or(0., |age| kickback(actor.weapon, age));
        let pose = pose
            .compress(actor.motion.landing_ticks(frame.tick))
            .recoil(camera, impulse * 0.62);
        let primary = actor.weapon as usize;
        let special = gear_row(actor.weapon);
        let tint = dye(if frame.mode.team_play() {
            usize::from(actor.team)
        } else {
            usize::from(actor.id)
        });
        scene.shadow(floor, 21.);
        if local {
            scene.light(actor.pos + Point::new(0, 0, 26), [255, 236, 176], 52., 0.22);
        }
        if let (Motion::Idle, Some(index)) = (motion, special) {
            let pose = if pose.faces_left() {
                pose.mirror()
            } else {
                pose
            };
            self.body.emit(scene, pose, 4 + index, tint);
            return;
        }

        let (sheet, row) = if let Some(row) = special {
            (&self.gear, row)
        } else {
            (&self.weapons, primary)
        };
        let grip = self
            .sockets
            .grip(pose, motion as usize)
            .recoil(camera, impulse * 0.38);
        let behind = (5..=7).contains(&pose.column);
        if behind {
            sheet.emit(scene, grip, row, Color::WHITE);
        }
        match motion {
            Motion::Rise | Motion::Tuck | Motion::Brace => {
                self.jump
                    .emit(scene, pose, motion as usize - Motion::Rise as usize, tint)
            }
            _ => self.body.emit(scene, pose, motion as usize, tint),
        }
        if !behind {
            sheet.emit(scene, grip, row, Color::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(pose: Pose, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            pose.area.x + x * pose.area.width / CELL,
            pose.area.y + y * pose.area.height / CELL,
        ]
    }

    fn check_socket(a: [f32; 2], b: [f32; 2]) {
        assert!(
            (a[0] - b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001,
            "{a:?} vs {b:?}"
        );
    }

    #[test]
    fn jump_motion_tracks_ascent_apex_and_impact_on_each_storey() {
        use bulanci_core::arena::{combat::Combat, Command, Phase};
        for z in [0, 64, 128] {
            let feet = Point::new(1456, 1200, z);
            let mut actor = Actor {
                connected: true,
                ..Default::default()
            };
            actor.spawn(feet, 0);
            let mut frame = Frame {
                map: 3,
                mode: Mode::Tdm,
                phase: Phase::Live,
                players: vec![actor],
                ..Default::default()
            };
            let mut combat = Combat::default();
            let mut poses = vec![Motion::Idle];
            for tick in 1..HZ {
                frame.tick = tick;
                combat.step(
                    &mut frame,
                    &[Command {
                        jump: tick == 1,
                        ..Default::default()
                    }],
                );
                let player = &frame.players[0];
                let pose = Motion::select(&frame, player, feet);
                if poses.last() != Some(&pose) {
                    poses.push(pose);
                }
                if player.pos == feet {
                    break;
                }
            }
            assert_eq!(
                poses,
                [
                    Motion::Idle,
                    Motion::Rise,
                    Motion::Tuck,
                    Motion::Brace,
                    Motion::Idle
                ]
            );
        }
    }

    #[test]
    fn standing_on_a_teammate_is_not_the_apex_of_a_jump() {
        let feet = Point::new(1456, 1200, 0);
        let mut support = Actor {
            connected: true,
            ..Default::default()
        };
        support.spawn(feet, 0);
        let mut actor = Actor {
            id: 1,
            connected: true,
            ..Default::default()
        };
        actor.spawn(feet + Point::new(0, 0, HEIGHT), 0);
        let mut frame = Frame {
            map: 3,
            players: vec![support],
            ..Default::default()
        };
        assert_eq!(Motion::select(&frame, &actor, feet), Motion::Idle);
        frame.players[0].visible = false;
        assert_eq!(Motion::select(&frame, &actor, feet), Motion::Tuck);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn jumping_actor_leaves_its_shadow_on_the_bridge() -> anyhow::Result<()> {
        use crate::{gfx::Canvas, gpu::Renderer};
        use bulanci_core::arena::Phase;
        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let mut canvas = Canvas::new();
        let mut capture = |scene: Scene| {
            canvas.clear();
            canvas.world = Some(scene);
            renderer.draw(&canvas)?;
            renderer.capture()
        };
        let floor = Point::new(1456, 1200, 128);
        let mut hero = Actor {
            connected: true,
            ..Default::default()
        };
        hero.spawn(floor + Point::new(0, 0, 25), 0);
        hero.aim = hero.pos + Point::new(80, 80, 12);
        hero.weapon = Weapon::Sniper;
        let frame = Frame {
            map: 3,
            phase: Phase::Live,
            mode: Mode::Tdm,
            tick: HZ,
            players: vec![hero],
            ..Default::default()
        };
        let camera = Camera {
            center: [floor.x as f32, floor.y as f32, floor.z as f32],
            zoom: 3.,
            pitch: 40_f32.to_radians(),
            yaw: 0.11,
        };
        let stage = || Scene::new(camera, &frame);
        let clean = capture(stage())?;
        let mut shadow = stage();
        shadow.shadow(floor, 21.);
        let reference = capture(shadow)?;
        let mut jumping = stage();
        Cast::load()?.scene(&mut jumping, camera, &frame, None);
        let jump = capture(jumping)?;
        assert_ne!(clean.get_pixel(400, 300), reference.get_pixel(400, 300));
        for x in 380..420 {
            for y in 292..308 {
                assert_eq!(jump.get_pixel(x, y), reference.get_pixel(x, y));
            }
        }
        assert_ne!(jump.get_pixel(400, 220), reference.get_pixel(400, 220));
        Ok(())
    }

    #[test]
    fn weapons_follow_the_near_glove_across_motion_and_camera_rotation() {
        let sockets = Sockets::load().unwrap();
        let camera = Camera {
            yaw: 1.7,
            zoom: 2.45,
            ..Camera::default()
        };
        for column in 0..VIEWS {
            let heading = column as f32 * VIEW_STEP;
            let pose = Pose::new(camera, Point::default(), camera.yaw + heading, ACTOR_SCALE);
            assert_eq!(pose.column, column);
            for motion in 0..sockets.right_hand.len() {
                let hand = if heading.cos() < -0.5 {
                    sockets.left_hand[motion][column]
                } else {
                    sockets.right_hand[motion][column]
                };
                let held = sockets.grip(pose, motion);
                check_socket(
                    screen(pose, hand),
                    screen(held, sockets.right_hand[0][column]),
                );
            }
            if pose.faces_left() {
                let idle = pose.mirror();
                check_socket(
                    screen(pose, sockets.left_hand[0][column]),
                    screen(idle, sockets.right_hand[0][idle.column]),
                );
            }
        }
    }

    #[test]
    fn flagpole_stays_seated_at_each_camera_elevation() {
        let sockets = Sockets::load().unwrap();
        for pitch in [0.42, 0.93, 1.46] {
            let camera = Camera {
                pitch,
                zoom: 3.2,
                ..Camera::default()
            };
            let base = Pose::new(camera, Point::new(23, 50, 16), 0., ACTOR_SCALE);
            let flag = base.align(ANCHOR, sockets.flag_socket);
            check_socket(screen(base, sockets.flag_socket), screen(flag, ANCHOR));
        }
    }

    #[test]
    fn a_landing_compresses_the_cloth_without_lifting_feet_or_bending_the_barrel() {
        let sockets = Sockets::load().unwrap();
        let camera = Camera {
            zoom: 2.,
            yaw: 0.31,
            ..Default::default()
        };
        for i in 0..VIEWS {
            let pose = Pose::new(
                camera,
                Point::new(54, 34, 11),
                camera.yaw + i as f32 * VIEW_STEP,
                ACTOR_SCALE,
            );
            let landing = pose.compress(HZ / 4);
            check_socket(screen(pose, ANCHOR), screen(landing, ANCHOR));
            assert!(landing.area.width > pose.area.width && landing.area.height < pose.area.height);
            let gun = sockets.grip(landing, Motion::Idle as usize);
            let hand = if landing.faces_left() {
                sockets.left_hand[0][i]
            } else {
                sockets.right_hand[0][i]
            };
            check_socket(screen(landing, hand), screen(gun, sockets.right_hand[0][i]));
            assert_eq!(gun.area.height, pose.area.height);
            assert_eq!(gun.area.width, pose.area.width);
            let back = landing.recoil(camera, 4.);
            let [x, y] = screen(landing, ANCHOR);
            let [u, v] = screen(back, ANCHOR);
            let target = camera.project_f32([
                54. - 4. * (camera.yaw + i as f32 * VIEW_STEP).cos(),
                34. - 4. * (camera.yaw + i as f32 * VIEW_STEP).sin(),
                11. + 4. * 0.42,
            ]);
            check_socket([u, v], target);
            assert!((u - x).abs() + (v - y).abs() > 1.);
        }
    }
}
