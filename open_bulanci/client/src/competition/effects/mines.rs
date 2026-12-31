use super::{
    atlas, brushes, sheet_texture, Brush, Camera, Color, Point, Projectile, Rect, Result, Scene,
    Sheet, Texture, HEIGHT, HZ, WIDTH,
};
use crate::competition::tiles::Grid;
use bulanci_core::arena::{destruction::Terrain, interactions::State};
use std::cell::OnceCell;

mod burial;
use burial::Burial;

#[derive(Clone)]
pub(super) struct Payload {
    pub(super) grid: Grid,
    pub(super) color: Texture,
    pub(super) normals: Texture,
    pub(super) relief: Texture,
    pub(super) atlas: Texture,
    burial: Burial,
}

thread_local! {
    static SHEETS:OnceCell<Payload>=const{OnceCell::new()};
}

impl Payload {
    pub(super) fn load() -> Result<Self> {
        SHEETS.with(|cache| {
            if let Some(sheets) = cache.get() {
                return Ok(sheets.clone());
            }
            let color = sheet_texture(Sheet::Payload, "")?;
            let normals = sheet_texture(Sheet::Payload, "_normals")?;
            let relief = sheet_texture(Sheet::Payload, "_depth")?;
            let grid = Grid::new(&color, super::content::atlas().cell);
            let sheets = Self {
                burial: Burial::from_payload(&color, &normals, &relief)?,
                color: grid.pack(color)?,
                normals: grid.pack(normals)?,
                relief: grid.pack(relief)?,
                grid,
                atlas: brushes::brushes()?,
            };
            let _ = cache.set(sheets.clone());
            Ok(sheets)
        })
    }

    pub(super) fn mine(
        &self,
        scene: &mut Scene,
        camera: Camera,
        terrain: Terrain<'_>,
        mine: &Projectile,
        tick: u32,
    ) {
        use super::super::world::{Decal, Finish};
        use bulanci_core::arena::map::Material;
        use bulanci_core::Mine;

        let size = 48.;
        let floor = Point {
            z: terrain.floor(mine.pos),
            ..mine.pos
        };
        let age = mine.mine_age_ticks(tick);
        let cel = Mine::burial_frame(u64::from(age) * 1000 / u64::from(HZ));
        let progress = f32::from(cel) / f32::from(Mine::BURIAL_FRAMES - 1);
        let surface = terrain.ground_material(floor).unwrap_or(terrain.ground);
        let settled = mine.pos.z <= floor.z + 1;
        let cover = if !settled {
            0.
        } else {
            progress
                * match surface {
                    Material::Grass | Material::Sand => 1.,
                    Material::Canvas | Material::Carpet => 0.6,
                    _ => 0.3,
                }
        };
        if terrain.clear(mine.pos, floor + Point::new(0, 0, 1)) {
            scene.raised_shadow(mine.pos, floor, size * (0.24 - cover * 0.11));
        }
        let (finish, [r, g, b]) = Finish::for_material(surface);
        if cover > 0. {
            scene.decal(Decal {
                pos: floor,
                normal: Point::new(0, 0, 1),
                radius: 11. + 8. * progress,
                rotation: (mine.pos.x ^ mine.pos.y) as f32,
                finish,
                tint: Color::new(r, g, b, (cover * 212.) as u8),
            });
        }
        let area = |at: Point, span: f32| {
            let [x, y] = camera.project(at);
            let side = span * camera.zoom;
            Rect::new(x - side * 0.5, y - side * 0.5, side, side)
        };
        let anchor = mine.pos + Point::new(0, 0, (3. * (1. - cover)).round() as i32);
        let mut dst = area(anchor, size);
        dst.y += size * camera.zoom * 0.06 * cover;
        let cel = (cover * f32::from(Mine::BURIAL_FRAMES - 1)).round() as u8;
        scene.relief(
            &self.burial.color,
            &self.burial.normals,
            &self.burial.relief,
            Some(self.burial.cell(cel)),
            dst,
            Color::new(r, g, b, 255),
            anchor,
        );
        let remaining = mine.mine_arm_ticks_left(tick);
        let lamp = anchor + Point::new(0, 0, (7. - 4. * cover).round() as i32);
        let (pin, glow) = if remaining == 0 {
            let beat = (age % HZ + mine.id % HZ * 17) % HZ;
            (
                Color::new(255, 230, 177, 255),
                (beat < HZ / 4).then_some(Color::new(255, 42, 18, 255)),
            )
        } else if remaining <= HZ {
            (
                Color::new(255, 180, 48, 255),
                (remaining % (HZ / 3) < HZ / 7).then_some(Color::new(255, 167, 42, 200)),
            )
        } else {
            (Color::new(102, 219, 245, 255), None)
        };
        if let Some(color) = glow {
            scene.billboard(
                &self.atlas,
                Some(Brush::Haze.rect()),
                area(lamp, 20.),
                color,
                lamp,
            );
        }
        scene.billboard(
            &self.atlas,
            Some(Brush::Chip.rect()),
            area(lamp, 3.8),
            pin,
            lamp,
        );
    }
}

pub(in crate::competition) fn field(
    scene: &mut Scene,
    camera: Camera,
    terrain: Terrain<'_>,
    state: &State,
    tick: u32,
) {
    let Ok(payload) = Payload::load() else { return };
    let pad = 66. * camera.zoom;
    for mine in state.mines(&terrain) {
        let [x, y] = camera.project(mine.pos);
        if x >= -pad && y >= -pad && x <= WIDTH as f32 + pad && y <= HEIGHT as f32 + pad {
            payload.mine(scene, camera, terrain, &mine, tick);
        }
    }
}
