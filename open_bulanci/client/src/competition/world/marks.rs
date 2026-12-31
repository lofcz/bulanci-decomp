use super::{dot, unit, vector, Scene};
use crate::gfx::Color;
use bulanci_core::arena::{destruction::Fragment, map::Material, Point};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Finish {
    Crater,
    Splinter,
    Dent,
    Fracture,
    Scorch,
    Blood,
    Scuff,
    Rip,
    Target,
    Leaves,
    Ceramic,
    Cloud,
}

impl Finish {
    pub(super) fn clip_to_volume(self) -> bool {
        matches!(self, Self::Scorch | Self::Cloud)
    }

    pub fn for_material(material: Material) -> (Self, [u8; 3]) {
        match material {
            Material::Brick => (Self::Crater, [191, 96, 63]),
            Material::Timber => (Self::Splinter, [198, 129, 75]),
            Material::Tile => (Self::Ceramic, [201, 140, 99]),
            Material::Steel => (Self::Dent, [156, 171, 192]),
            Material::Canvas => (Self::Rip, [235, 220, 170]),
            Material::Grass => (Self::Leaves, [83, 145, 47]),
            Material::Stone => (Self::Crater, [148, 139, 145]),
            Material::Glass => (Self::Fracture, [142, 222, 247]),
            Material::Sand => (Self::Scuff, [196, 150, 90]),
            Material::Carpet => (Self::Rip, [194, 124, 111]),
        }
    }
}

#[derive(Clone, Copy)]
pub(in super::super) struct Decal {
    pub pos: Point,
    pub normal: Point,
    pub radius: f32,
    pub rotation: f32,
    pub finish: Finish,
    pub tint: Color,
}

impl Scene {
    pub(in super::super) fn decal(&mut self, mark: Decal) {
        if mark.tint.a == 0 || mark.radius * self.camera.zoom < 1.3 {
            return;
        }
        let [_, _, eye] = self.camera.axes();
        if dot(eye, unit(vector(mark.normal))) > 0.04 {
            if mark.finish.clip_to_volume() {
                let origin = mark.pos + Point::new(0, 0, 1);
                if self.volumes.len() < super::VOLUMES && !self.volumes.contains(&origin) {
                    self.volumes.push(origin);
                }
            }
            self.decals.push(mark);
        }
    }

    pub(in super::super) fn fragment(&mut self, fragment: Fragment) {
        let span = fragment.half.into_iter().fold(0., f32::max);
        if fragment.life > 0. && self.camera.zoom * span >= 0.65 {
            self.fragments.push(fragment);
        }
    }
}
