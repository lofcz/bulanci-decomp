use super::{combat, tint, unit, Brush, Color, Point, View, HZ, PIVOT};

pub(super) const FRAMES: usize = 6;
pub(super) const FRAME_MS: u32 = 71;
pub(super) const TICKS: u32 = (FRAMES as u32 * FRAME_MS * HZ).div_ceil(1000);

impl View<'_> {
    pub(super) fn portal(&mut self, pos: Point, age: u32) {
        let phase = unit(age, TICKS);
        let pulse = (phase * std::f32::consts::PI).sin();
        let index = (age * 1000 / (FRAME_MS * HZ)) as usize;
        let center = pos + Point::new(0, 0, combat::HEIGHT / 2);
        let diameter = combat::RADIUS as f32 * 2.;
        let ring = diameter * (1. + 2. * pulse);
        let tint_color = [124, 224, 255];
        self.scene
            .light(center, tint_color, ring * 1.5, 1.4 * pulse);
        self.glow(center, ring, tint_color, 0.6 * pulse);
        if let Some(texture) = self.art.portal.get(index).and_then(Option::as_ref) {
            let frame = self.area(
                center,
                texture.width() as f32,
                texture.height() as f32,
                PIVOT,
            );
            self.scene
                .billboard(texture, None, frame, Color::WHITE, pos);
        } else {
            for sign in [-1., 1.] {
                let at = center + Point::new(0, 0, (sign * (phase - 0.5) * diameter) as i32);
                self.dab(
                    Brush::Ring,
                    at,
                    ring,
                    ring * 0.58,
                    tint(tint_color, (pulse + 0.3).min(1.)),
                );
            }
        }
    }
}
