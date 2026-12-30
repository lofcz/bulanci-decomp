use super::world::{Camera, Scene};
use crate::gfx::{Color, Rect, Texture};
use anyhow::{ensure, Result};
use bulanci_core::arena::{Actor, Frame, Mode, Point, Weapon, HZ};

const CELL: f32 = 128.;
const VIEWS: usize = 8;
const VIEW_STEP: f32 = std::f32::consts::TAU / VIEWS as f32;
const ANCHOR: [f32; 2] = [64., 96.];
const ACTOR_SCALE: f32 = 78. / CELL;
const WALK_FRAME: u32 = HZ / 7;

type HandSockets = [[[f32; 2]; VIEWS]; 4];

#[derive(serde::Deserialize)]
struct Sockets {
    right_hand: HandSockets,
    left_hand: HandSockets,
    flag_socket: [f32; 2],
}

impl Sockets {
    fn load() -> Result<Self> {
        Ok(serde_json::from_slice(include_bytes!(
            "../../../assets/studio/atlas.json"
        ))?)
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

macro_rules! sheet {
    ($name:literal,$rows:expr) => {{
        Sheet::load(
            [
                include_bytes!(concat!("../../../assets/studio/", $name, ".png")),
                include_bytes!(concat!("../../../assets/studio/", $name, "_normals.png")),
                include_bytes!(concat!("../../../assets/studio/", $name, "_depth.png")),
            ],
            $rows,
        )?
    }};
}

impl Sheet {
    fn load(files: [&[u8]; 3], rows: u32) -> Result<Self> {
        let [color, normals, depth] = files.map(Texture::decode);
        let sheet = Self {
            color: color?,
            normals: normals?,
            depth: depth?,
        };
        for tex in [&sheet.color, &sheet.normals, &sheet.depth] {
            ensure!(
                tex.width() == VIEWS as u32 * CELL as u32 && tex.height() == rows * CELL as u32,
                "bad studio sheet dimensions"
            );
        }
        Ok(sheet)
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
    column: usize,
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

    fn mirror(mut self) -> Self {
        self.column = (VIEWS + VIEWS / 2 - self.column) % VIEWS;
        self.area.x += self.area.width;
        self.area.width = -self.area.width;
        self
    }

    fn align(self, from: [f32; 2], to: [f32; 2]) -> Self {
        let unit = self.area.width / CELL;
        let mut shifted = self;
        shifted.area.x += (to[0] - from[0]) * unit;
        shifted.area.y += (to[1] - from[1]) * unit;
        shifted
    }
}

pub(super) struct Cast {
    sockets: Sockets,
    body: Sheet,
    weapons: Sheet,
    gear: Sheet,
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
        p.z = frame.map().floor(p) + 2;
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

impl Cast {
    pub fn load() -> Result<Self> {
        Ok(Self {
            sockets: Sockets::load()?,
            body: sheet!("actors", 8),
            weapons: sheet!("weapons", 6),
            gear: sheet!("gear", 4),
            objectives: sheet!("objectives", 9),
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
        let motion = if actor.dash_until > frame.tick {
            3
        } else if actor.velocity.x != 0 || actor.velocity.y != 0 {
            1 + ((frame.tick / WALK_FRAME + u32::from(actor.id)) & 1) as usize
        } else {
            0
        };
        let primary = actor.weapon as usize;
        let special = match actor.weapon {
            Weapon::Sniper => Some(0),
            Weapon::Explosive => Some(1),
            Weapon::Smoke => Some(2),
            Weapon::Flash => Some(3),
            _ => None,
        };
        let tint = dye(if frame.mode.team_play() {
            usize::from(actor.team)
        } else {
            usize::from(actor.id)
        });
        let mut floor = actor.pos;
        floor.z = frame.map().support(floor);
        scene.shadow(floor, 21.);
        if local {
            scene.light(actor.pos + Point::new(0, 0, 26), [255, 236, 176], 52., 0.22);
        }
        if let (0, Some(index)) = (motion, special) {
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
        let grip = self.sockets.grip(pose, motion);
        let behind = (5..=7).contains(&pose.column);
        if behind {
            sheet.emit(scene, grip, row, Color::WHITE);
        }
        self.body.emit(scene, pose, motion, tint);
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
}
