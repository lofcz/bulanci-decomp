use super::{Camera, Uniforms, COLUMNS, HEIGHT, LAMPS, ROWS, WIDTH};

const TILE_W: u32 = WIDTH / COLUMNS as u32;
const TILE_H: u32 = HEIGHT / ROWS as u32;
const MAX_WIND_SWAY: f32 = 8.;

pub(in super::super) struct Region {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

impl Region {
    pub const FULL: Self = Self {
        left: 0,
        top: 0,
        width: WIDTH,
        height: HEIGHT,
    };

    pub fn camera(&self, camera: Camera) -> Camera {
        if self.width == WIDTH && self.height == HEIGHT {
            return camera;
        }
        let [right, down, _] = camera.axes();
        let x = (self.left as f32 + 0.5 * (self.width as f32 - WIDTH as f32)) / camera.zoom;
        let y = (self.top as f32 + 0.5 * (self.height as f32 - HEIGHT as f32)) / camera.zoom;
        let margin = 2. * (MAX_WIND_SWAY * camera.zoom + 1.);
        let scale = ((self.width as f32 + margin) / WIDTH as f32)
            .max((self.height as f32 + margin) / HEIGHT as f32);
        Camera {
            center: std::array::from_fn(|i| camera.center[i] + right[i] * x + down[i] * y),
            zoom: camera.zoom / scale,
            ..camera
        }
    }
}

impl Uniforms {
    pub(in super::super) fn zoom(&self) -> f32 {
        self.center[3]
    }

    pub(in super::super) fn changed_lights(
        &self,
        previous: &Self,
        changed: u128,
    ) -> Option<Region> {
        if self.center != previous.center
            || self.right != previous.right
            || self.down != previous.down
            || self.focus != previous.focus
            || self.exposure != previous.exposure
            || self.passage != previous.passage
            || self.zone != previous.zone
            || self.next_zone != previous.next_zone
            || self.motion != previous.motion
            || self.raster != previous.raster
            || self.clearings != previous.clearings
            || self.lights[..LAMPS] != previous.lights[..LAMPS]
        {
            return None;
        }
        let (mut left, mut top) = (WIDTH, HEIGHT);
        let (mut right, mut bottom) = (0, 0);
        for (i, tile) in self.tiles.iter().enumerate() {
            if tile == &previous.tiles[i]
                && tile.iter().all(|&id| {
                    if id == 0 {
                        return true;
                    }
                    let slot = (id - 1) as usize;
                    changed & (1_u128 << slot) == 0 && self.lights[slot] == previous.lights[slot]
                })
            {
                continue;
            }
            let x = (i % COLUMNS) as u32 * TILE_W;
            let y = (i / COLUMNS) as u32 * TILE_H;
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + TILE_W);
            bottom = bottom.max(y + TILE_H);
        }
        Some(Region {
            left,
            top,
            width: right.saturating_sub(left),
            height: bottom.saturating_sub(top),
        })
    }
}
