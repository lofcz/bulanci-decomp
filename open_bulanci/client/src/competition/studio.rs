use super::world::{Camera, Scene};
use crate::gfx::{Color, Rect, Texture};
use anyhow::{ensure, Result};
use bulanci_core::arena::{Actor, Frame, Mode, Point, Weapon, HZ};

const CELL: f32 = 128.;
const ANCHOR: [f32; 2] = [64., 96.];
const ACTOR_SCALE: f32 = 78. / CELL;
const WALK_FRAME: u32 = HZ / 7;

const GRIP: [[[i8; 2]; 8]; 4] = [
    [[0; 2]; 8],
    [
        [7, -4],
        [5, -2],
        [1, 0],
        [-4, -1],
        [-7, -4],
        [-5, -6],
        [-1, -7],
        [4, -6],
    ],
    [
        [-7, -2],
        [-5, -4],
        [0, -5],
        [5, -5],
        [7, -2],
        [5, 0],
        [0, 2],
        [-5, 0],
    ],
    [
        [-9, -2],
        [-7, -6],
        [0, -7],
        [7, -6],
        [9, -3],
        [7, 1],
        [0, 3],
        [-7, 1],
    ],
];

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
                tex.width() == 8 * CELL as u32 && tex.height() == rows * CELL as u32,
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
        let step = std::f32::consts::FRAC_PI_4;
        let column = ((facing - camera.yaw) / step).round().rem_euclid(8.) as usize;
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

    fn grip(self, pose: usize) -> Self {
        let [dx, dy] = GRIP[pose][self.column];
        let unit = self.area.width / CELL;
        let mut shifted = self;
        shifted.area.x += f32::from(dx) * unit;
        shifted.area.y += f32::from(dy) * unit;
        shifted
    }
}

pub(super) struct Cast {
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
                    art.emit(scene, pose(home), 6, color);
                    let height = if let Some(carrier) = flag.carrier {
                        if !frame.player(carrier).is_some_and(|p| p.visible) {
                            continue;
                        }
                        20
                    } else if flag.home() {
                        5
                    } else {
                        0
                    };
                    let waving = [0, 1, 2, 1][(frame.tick / WALK_FRAME % 4) as usize];
                    let pole = flag.pos + Point::new(0, 0, height);
                    art.emit(scene, pose(pole), waving, color);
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
            self.body.emit(scene, pose, 4 + index, tint);
            return;
        }

        let (sheet, row) = if let Some(row) = special {
            (&self.gear, row)
        } else {
            (&self.weapons, primary)
        };
        let grip = pose.grip(motion);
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
