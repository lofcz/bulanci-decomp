use super::{Map, Material, Point, RADIUS};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Acoustics {
    pub distance: i32,
    pub range: i32,
    pub muffled: bool,
}

impl Map {
    pub fn ground_material(&self, pos: Point) -> Option<Material> {
        if pos.z == 0 {
            return Some(self.ground);
        }
        self.nearby(pos)
            .find(|solid| {
                solid.overlaps(pos, RADIUS)
                    && solid.min.z <= pos.z
                    && solid.top(pos.x, pos.y) == pos.z
            })
            .map(|solid| solid.material)
    }

    pub fn acoustics(&self, ear: Point, source: Point, range: i32) -> Option<Acoustics> {
        let span = ear.distance_squared(source);
        if span >= i64::from(range).pow(2) || !self.potentially_audible(source, ear) {
            return None;
        }
        let distance = span.isqrt() as i32;
        let muffled = !self.potentially_visible(ear, source) || !self.clear(ear, source);
        let range = if muffled { range / 2 } else { range };
        (distance < range).then_some(Acoustics {
            distance,
            range,
            muffled,
        })
    }
}
