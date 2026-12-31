use super::{
    atlas, brushes, sheet_texture, Brush, Camera, Color, Point, Projectile, Rect, Result, Scene,
    Sheet, Texture, HEIGHT, HZ, WIDTH,
};
use bulanci_core::arena::{combat, destruction::Terrain, interactions::State};
use std::cell::OnceCell;

#[derive(Clone)]
pub(super) struct Payload {
    pub(super) color: Texture,
    pub(super) normals: Texture,
    pub(super) relief: Texture,
    pub(super) atlas: Texture,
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
            let sheets = Self {
                color: sheet_texture(Sheet::Payload, "")?,
                normals: sheet_texture(Sheet::Payload, "_normals")?,
                relief: sheet_texture(Sheet::Payload, "_depth")?,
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
        let size = 48.;
        let floor = Point {
            z: terrain.floor(mine.pos),
            ..mine.pos
        };
        let height = (mine.pos.z - floor.z) as f32;
        if terrain.clear(mine.pos, floor + Point::new(0, 0, 1)) {
            scene.raised_shadow(mine.pos, floor, size * 0.24 / (1. + height * 0.02));
        }
        let area = |at: Point, span: f32| {
            let [x, y] = camera.project(at);
            let side = span * camera.zoom;
            Rect::new(x - side * 0.5, y - side * 0.5, side, side)
        };
        let anchor = mine.pos + Point::new(0, 0, 3);
        scene.relief(
            &self.color,
            &self.normals,
            &self.relief,
            Some(atlas(4, 0)),
            area(anchor, size),
            Color::WHITE,
            anchor,
        );
        if combat::armed(mine, tick) && tick % HZ < HZ / 4 {
            let lamp = anchor + Point::new(0, 0, 4);
            for (brush, side, color) in [
                (Brush::Haze, 18., Color::new(255, 47, 18, 255)),
                (Brush::Chip, 3., Color::new(255, 210, 166, 255)),
            ] {
                scene.billboard(
                    &self.atlas,
                    Some(brush.rect()),
                    area(lamp, side),
                    color,
                    lamp,
                );
            }
        }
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
