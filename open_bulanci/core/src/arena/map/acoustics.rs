use super::{terrain::Terrain, Map, Material, Point, RADIUS};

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
        Terrain::base(self).acoustics(ear, source, range)
    }
}

impl Terrain<'_> {
    pub fn acoustics(&self, ear: Point, source: Point, range: i32) -> Option<Acoustics> {
        let span = ear.distance_squared(source);
        if span >= i64::from(range).pow(2) || !self.potentially_audible(source, ear) {
            return None;
        }
        let distance = span.isqrt() as i32;
        let effective = self.audible_range(ear, source, range);
        let muffled = effective < range;
        let range = effective;
        (distance < range).then_some(Acoustics {
            distance,
            range,
            muffled,
        })
    }

    fn audible_range(&self, a: Point, b: Point, range: i32) -> i32 {
        let (mut from, to) = if (a.x, a.y, a.z) < (b.x, b.y, b.z) {
            (a, b)
        } else {
            (b, a)
        };
        if !self.potentially_visible(from, to) {
            return range / 2;
        }
        let mut reach = range;
        for _ in 0..4 {
            let Some(hit) = self.contact(from, to) else {
                return reach;
            };
            let Some(index) = hit.part else {
                return reach / 2;
            };
            let part = &self.parts[usize::from(index)];
            let absorption = i32::from(self.surface(part.material).absorption.min(100));
            reach = reach * (180 - absorption) / 200;
            let Some(exit) = hit.exit(from, to).filter(|p| *p != from) else {
                return reach;
            };
            from = exit;
        }
        reach
    }
}

#[test]
fn sounds_pass_both_ways_through_the_gap_after_a_pane_shatters() {
    use crate::arena::{
        destruction::{record_impact, Impact},
        net::SoundKind,
        Frame,
    };

    let mut frame = Frame::default();
    let level = frame.level();
    let (index, pane) = level
        .parts
        .iter()
        .enumerate()
        .find(|(_, part)| part.material == Material::Glass && part.tag == "display pane")
        .unwrap();
    let center = pane.center();
    let offset = Point::new(0, 56, 0);
    let (from, to) = (center - offset, center + offset);
    let range = SoundKind::Break(pane.material).range();
    let clear = frame.map().acoustics(from, to, range).unwrap();
    let through = frame.terrain().acoustics(from, to, range).unwrap();
    assert!(through.muffled && through.range < clear.range);
    assert_eq!(frame.terrain().acoustics(to, from, range), Some(through));
    record_impact(
        &mut frame,
        Impact {
            pos: center,
            normal: Point::new(0, -1, 0),
            material: pane.material,
            energy: pane.hit_points(&level),
            part: Some(index as u16),
            broken: false,
        },
    );
    assert_eq!(frame.terrain().acoustics(from, to, range), Some(clear));
    assert_eq!(frame.terrain().acoustics(to, from, range), Some(clear));
}
