use super::{Map, Point};
use crate::arena::content::bake::visibility::MAX_SPAN;
use std::io::Read;

#[derive(Debug)]
struct Region {
    lo: Point,
    hi: Point,
}

impl Region {
    fn contains(&self, p: Point) -> bool {
        (self.lo.x..=self.hi.x).contains(&p.x)
            && (self.lo.y..=self.hi.y).contains(&p.y)
            && (self.lo.z..=self.hi.z).contains(&p.z)
    }
}

#[derive(Default, Debug)]
pub(super) struct Visibility {
    regions: Vec<Region>,
    stride: usize,
    masks: Vec<u8>,
}

impl Visibility {
    pub fn load(mut reader: &[u8], count: usize) -> anyhow::Result<Self> {
        let stride = count.div_ceil(64) * 8;
        anyhow::ensure!(
            reader.len() == count * (24 + 2 * stride),
            "bad map visibility length"
        );
        let mut point = || {
            let mut xyz = [0u8; 12];
            reader.read_exact(&mut xyz).expect("missing area bounds");
            let mut values = xyz
                .chunks_exact(4)
                .map(|p| i32::from_le_bytes(p.try_into().unwrap()));
            Point::new(
                values.next().unwrap(),
                values.next().unwrap(),
                values.next().unwrap(),
            )
        };
        let regions = (0..count)
            .map(|_| Region {
                lo: point(),
                hi: point(),
            })
            .collect();
        Ok(Self {
            regions,
            stride,
            masks: reader.to_vec(),
        })
    }

    fn includes(&self, source: usize, listener: usize, sound: bool) -> bool {
        let row = if sound {
            self.regions.len() + source
        } else {
            source
        };
        self.masks[row * self.stride + listener / 8] & (1 << (listener % 8)) != 0
    }
}

impl Map {
    pub(in crate::arena) fn cluster(&self, p: Point) -> Option<usize> {
        self.bin(p.x, p.y)
            .areas
            .iter()
            .map(|&id| usize::from(id))
            .find(|&id| self.visibility.regions[id].contains(p))
    }

    fn potential(&self, a: Point, b: Point, sound: bool) -> bool {
        if a.distance_squared(b) > i64::from(MAX_SPAN).pow(2) {
            return true;
        }
        self.reachable(self.cluster(a), self.cluster(b), sound)
    }

    pub(in crate::arena) fn visible_clusters(
        &self,
        from: Option<usize>,
        to: Option<usize>,
        distance_squared: i64,
    ) -> bool {
        distance_squared > i64::from(MAX_SPAN).pow(2) || self.reachable(from, to, false)
    }

    fn reachable(&self, from: Option<usize>, to: Option<usize>, sound: bool) -> bool {
        match (from, to) {
            (Some(source), Some(listener)) => self.visibility.includes(source, listener, sound),
            _ => true,
        }
    }

    pub fn potentially_visible(&self, from: Point, to: Point) -> bool {
        self.potential(from, to, false)
    }

    pub fn potentially_audible(&self, source: Point, listener: Point) -> bool {
        self.potential(source, listener, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{
        combat::{HEIGHT, SNIPER_RANGE},
        map::MAP_COUNT,
        net::SoundKind,
        Weapon,
    };
    fn sample(r: &Region, n: u64) -> Point {
        let between = |a: i32, b: i32, shift: usize| match (n >> shift) & 3 {
            0 => a,
            1 => b,
            _ => a + ((n >> (shift + 8)) % ((b - a + 1) as u64)) as i32,
        };
        Point::new(
            between(r.lo.x, r.hi.x, 0),
            between(r.lo.y, r.hi.y, 16),
            between(r.lo.z, r.hi.z, 32),
        )
    }
    #[test]
    fn visibility_culling_never_loses_a_clear_ray_on_either_layer() {
        assert!(MAX_SPAN >= SNIPER_RANGE);
        let blast = SoundKind::Blast(Weapon::Explosive).range();
        let mut denied = 0;
        let mut around_corners=0;
        for id in 0..MAP_COUNT {
            let map = Map::get(id);
            let mut rng = 7u64;
            let mut next = || {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                rng
            };
            let mut count = 0;
            let mut blocked = 0;
            let mut audible = 0;
            let mut denied_close = 0;
            let regions = &map.visibility.regions;
            for _ in 0..75000 {
                let mut point =
                    || sample(&regions[(next() >> 32) as usize % regions.len()], next());
                let (a, b) = (point(), point());
                if a.distance_squared(b) > i64::from(MAX_SPAN).pow(2) {
                    continue;
                }
                assert!(map.cluster(a).is_some());
                count += 1;
                if !map.potentially_visible(a, b) {
                    blocked += 1;
                    assert!(!map.clear(a, b), "{id} {a:?} -> {b:?}");
                    assert!(!map.clear(b, a), "{id} {b:?} -> {a:?}");
                    if map.potentially_audible(a, b) {
                        audible += 1;
                    } else if a.distance_squared(b) < i64::from(blast / 2).pow(2) {
                        assert!(map.acoustics(a, b, blast).is_none());
                        assert!(map.acoustics(b, a, blast).is_none());
                        denied_close += 1;
                    }
                } else {
                    assert!(map.potentially_audible(a, b));
                }
            }

            eprintln!(
                "{}   {} in range   {} occluded   {} with a sound path   {denied_close} filtered nearby",
                map.name, count, blocked, audible
            );
            assert!(count>0);
            around_corners+=audible;
            denied += denied_close;
            let above = Point::new(map.width / 2, map.height / 2, 512);
            assert!(map.potentially_visible(above, above + Point::new(0, 0, HEIGHT)));
        }
        assert!(denied > 0 && around_corners>0);
    }
}
