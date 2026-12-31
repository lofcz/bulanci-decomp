use super::Map;
use anyhow::{ensure, Result};
use std::collections::HashSet;

impl Map {
    pub(super) fn check_shape(&mut self) -> Result<()> {
        if let Some(view) = self.preview {
            ensure!(
                (0.05..=6.).contains(&view.zoom)
                    && (10.0..=90.0).contains(&view.pitch)
                    && view.orbit.abs() <= 180.
                    && view.yaw.is_finite()
                    && view.center.iter().all(|c| c.abs() < 65536.),
                "invalid lobby camera"
            );
        }
        ensure!(
            [self.width, self.height]
                .iter()
                .all(|n| (128..=16384).contains(n) && n % 128 == 0),
            "map dimensions must be multiples of 128"
        );
        ensure!(
            self.interactions.mines.len() <= 8192
                && self.interactions.mines.iter().all(|p| {
                    (0..self.width).contains(&p.x)
                        && (0..self.height).contains(&p.y)
                        && (0..=4096).contains(&p.z)
                }),
            "invalid minefield"
        );
        ensure!(
            self.solids.len() < u16::MAX as usize
                && self.parts.len() < u16::MAX as usize
                && self.lights.len() <= 64,
            "too many solids, fixtures or lights"
        );
        let bounds = |a: super::Point, b: super::Point| {
            a.x >= 0
                && a.y >= 0
                && a.z >= 0
                && a.x < b.x
                && a.y < b.y
                && a.z < b.z
                && b.x <= self.width
                && b.y <= self.height
                && b.z <= 4096
        };
        for (i, s) in self.solids.iter().enumerate() {
            ensure!(bounds(s.min, s.max), "invalid bounds of solid {i}");
        }
        for (i, p) in self.parts.iter().enumerate() {
            ensure!(bounds(p.min, p.max), "invalid bounds of breakable {i}");
        }
        for (i, z) in self.zones.iter().enumerate() {
            ensure!(bounds(z.min, z.max), "invalid bounds of callout {i}");
            ensure!(
                !z.name.trim().is_empty() && !z.name.chars().any(char::is_control),
                "invalid callout name {i}"
            );
        }
        for light in &self.lights {
            ensure!(
                (0..=self.width).contains(&light.pos.x)
                    && (0..=self.height).contains(&light.pos.y)
                    && (0..=4096).contains(&light.pos.z)
                    && (1..=4096).contains(&light.radius),
                "invalid light"
            );
        }
        self.validate_artwork()?;
        self.index_supports();
        Ok(())
    }

    pub(super) fn validate(&self) -> Result<()> {
        self.interactions.validate(self)?;
        ensure!(
            self.spawns.iter().all(|s| !s.is_empty()),
            "both teams need starts"
        );
        ensure!(
            self.drops.len() == super::super::MAX_PLAYERS
                && self.drops.iter().collect::<HashSet<_>>().len() == self.drops.len(),
            "provide {} distinct landing positions",
            super::super::MAX_PLAYERS
        );
        ensure!(self.loot.len() <= u8::MAX as usize, "too many supplies");
        for &p in self
            .spawns
            .iter()
            .flatten()
            .chain(&self.sites)
            .chain(&self.flags)
            .chain(&self.drops)
            .chain(&self.loot)
        {
            ensure!(
                (0..self.width).contains(&p.x)
                    && (0..self.height).contains(&p.y)
                    && (0..=4096).contains(&p.z)
                    && self.fits(p)
                    && self.floor(p) == p.z,
                "marker does not fit at {p:?}"
            );
        }
        Ok(())
    }

    fn validate_artwork(&self) -> Result<()> {
        let mut materials = HashSet::new();
        for surface in &self.surfaces {
            ensure!(
                materials.insert(surface.material)
                    && !surface.tag.trim().is_empty()
                    && surface.density > 0
                    && surface.friction <= 100
                    && surface.restitution <= 100
                    && surface.absorption <= 100
                    && surface.penetration <= 300
                    && surface.toughness > 0,
                "invalid material {:?}",
                surface.material
            );
        }
        for material in std::iter::once(self.ground)
            .chain(self.solids.iter().map(|m| m.material))
            .chain(self.parts.iter().map(|m| m.material))
        {
            ensure!(
                materials.contains(&material),
                "missing profile for {material:?}"
            );
        }
        for part in &self.parts {
            ensure!(
                !part.tag.trim().is_empty(),
                "breakable fixtures require tags"
            );
        }
        let links = |solid: Option<u16>, part: Option<u16>, light: Option<u8>| -> Result<()> {
            ensure!(
                solid.is_none_or(|i| usize::from(i) < self.solids.len()),
                "unknown solid"
            );
            ensure!(
                part.is_none_or(|i| usize::from(i) < self.parts.len()),
                "unknown breakable"
            );
            ensure!(
                light.is_none_or(|i| usize::from(i) < self.lights.len()),
                "unknown light"
            );
            Ok(())
        };
        for s in &self.scenery {
            s.validate()?;
            links(s.solid, s.part, s.light)?;
        }
        for b in &self.brushes {
            b.validate()?;
            links(b.solid, b.part, b.light)?;
        }

        for c in &self.cutouts {
            c.validate()?;
            links(c.solid, c.part, None)?;
            ensure!(
                c.covered_solids().all(|i| i < self.solids.len()),
                "unknown cutout owner"
            );
        }
        Ok(())
    }
}
