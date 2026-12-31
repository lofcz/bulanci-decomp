use super::super::world::{Decal, Finish, VolumePaint};
use super::{offset, tint, unit, Brush, Camera, Canvas, View, PIVOT};
use crate::gfx::Color;
use bulanci_core::arena::{
    combat::{smoke_radius, SMOKE_RADIUS, SMOKE_TICKS},
    Frame, Point, Smoke, HZ,
};

pub(super) fn footing(canvas: &mut Canvas, camera: Camera, feet: Point) {
    let [x, y] = camera.project(feet);
    let span = (7. * camera.zoom).clamp(6., 12.);
    for (width, color) in [
        (4., Color::new(8, 18, 30, 218)),
        (2., Color::new(133, 255, 232, 248)),
    ] {
        for side in [-span, span] {
            canvas.line(x, y + 4., side, span * 0.6, width, color);
        }
    }
}

impl View<'_> {
    fn mist(&mut self, origin: Point, brush: Brush, pos: Point, w: f32, h: f32, color: Color) {
        let area = self.area(pos, w, h, PIVOT);
        self.scene.plume(
            &self.art.payload.atlas,
            VolumePaint::Cloud {
                flat: brush.rect(),
                detail: brush.detail(),
            },
            area,
            color,
            pos,
            origin,
        );
    }

    pub(super) fn cloud(&mut self, frame: &Frame, cloud: &Smoke) {
        let left = cloud.expires.saturating_sub(frame.tick);
        if left == 0 {
            return;
        }
        let age = SMOKE_TICKS.saturating_sub(left);
        let radius = smoke_radius(cloud, frame.tick) as f32;
        let spread = radius / SMOKE_RADIUS as f32;
        let opacity = unit(left, HZ);
        let origin = cloud.pos;
        let map = frame.terrain();
        let floor = Point {
            z: map.floor(origin),
            ..origin
        };
        let rise = (origin.z - floor.z).max(0) as f32;
        if rise < radius {
            let vertical = Point::new(0, 0, 1);
            let slope = map
                .trace(origin + vertical, floor - vertical)
                .map_or(vertical, |hit| hit.normal);
            let density = opacity * (1. - rise / radius) * 0.69;
            self.scene.decal(Decal {
                pos: floor,
                normal: slope,
                radius: radius * 1.52,
                rotation: 0.,
                finish: Finish::Cloud,
                tint: tint([23, 23, 36], density),
            });
        }
        let lift = map
            .trace(origin, origin + Point::new(0, 0, 96))
            .map_or(96., |h| (h.pos.z - origin.z).max(0) as f32);
        let core = offset(origin, 0., 0., (lift * 0.39).min(36.) * spread);
        let size = radius * 2.15;
        self.mist(
            origin,
            Brush::Billow,
            core,
            size,
            size * 0.94,
            tint([134, 139, 145], opacity),
        );
        let detail = radius * self.camera.zoom;
        if detail < 9. {
            return;
        }
        let count = if detail < 26. { 6 } else { 12 };
        let phase = age as f32 / HZ as f32;
        for i in 0..count {
            let outer = i < 8;
            let turn =
                origin.x as f32 * 0.73 + i as f32 * 2.4 + phase * if outer { 0.11 } else { -0.17 };
            let (s, c) = turn.sin_cos();
            let breath = (phase * 1.6 + i as f32 * 5.7).sin();
            let shift = radius * (if outer { 0.59 } else { 0.24 } + breath * 0.063);
            let altitude = if outer { 0.25 } else { 0.56 };
            let height = lift * (altitude + 0.055 * breath) * spread;
            let pos = offset(origin, c * shift, s * shift, height);
            let center = if let Some(hit) = map.trace(origin, pos) {
                let retreat = origin - hit.pos;
                offset(
                    hit.pos,
                    retreat.x as f32 * 0.3,
                    retreat.y as f32 * 0.3,
                    retreat.z as f32 * 0.2,
                )
            } else {
                pos
            };
            let ink = if outer {
                [158, 163, 166]
            } else {
                [180, 185, 183]
            };
            let width = radius * (1.15 + 0.17 * breath);
            self.mist(
                origin,
                Brush::smoke(i),
                center,
                width,
                width * 0.91,
                tint(ink, opacity * 0.94),
            );
        }
    }
}
