use super::super::studio::kickback;
use super::{
    atlas, bearing, offset, scaled, tint, unit, Brush, Cue, Mark, View, ACTOR_SIDE, PIVOT,
    TRACER_TICKS,
};
use crate::gfx::Color;
use bulanci_core::arena::{Frame, Point, Weapon, HZ};

const AMBER: [u8; 3] = [255, 160, 50];
const WHITE_HOT: [u8; 3] = [255, 250, 195];
const COLD: [u8; 3] = [167, 220, 255];

impl View<'_> {
    pub(super) fn mark(&mut self, frame: &Frame, mark: Mark, age: u32) {
        let pos = mark.pos;
        let seed = mark.seed();
        if !matches!(mark.cue, Cue::Fired(Weapon::Sniper, ..)) && !self.near(pos, 220.) {
            return;
        }
        match mark.cue {
            Cue::Fired(..) => self.fired(frame, mark, age),
            Cue::Portal => self.portal(pos, age),
            Cue::Dash(direction) if (1..=12).contains(&age) => {
                let strength = 1. - unit(age, 13);
                let heading = bearing(self.camera, direction);
                self.scene.billboard(
                    &self.cast.ghost,
                    Some(atlas(0, heading)),
                    self.area(
                        pos,
                        ACTOR_SIDE,
                        ACTOR_SIDE,
                        super::content::atlas().feet[1] / super::content::atlas().cell as f32,
                    ),
                    tint([178, 228, 255], 0.42 * strength),
                    pos,
                );
                let dust = pos + Point::new(0, 0, 3);
                let size = 7. + age as f32 * 1.14;
                self.dab(
                    Brush::Dust,
                    dust,
                    size * 1.48,
                    size,
                    tint([251, 235, 216], 0.69 * strength),
                );
            }
            Cue::Shatter(index, color) => {
                if frame.broken_lights & (1u64 << index) == 0 {
                    return;
                }
                let flash = 1. - unit(age, 10);
                self.glow(pos, 53., color, flash);
                self.scene.light(pos, color, 120., 1.5 * flash * flash);
                self.sparks(pos, seed, age, 17, color);
                self.shards(pos, seed, age, color);
            }
            Cue::Blast(weapon, charge) => self.blast(frame, pos, weapon, charge, age, seed),
            Cue::Impact(hit) => self.impact(frame, hit, seed, age),
            Cue::Hurt(victim, damage, incoming) => {
                self.spray(frame, pos, incoming, seed, age, damage);
                let count = 2 + usize::from(damage) / 26;
                self.feathers(frame, pos, seed + f32::from(victim), age, count, false);
            }
            Cue::Death { victim, .. } => {
                let fade = 1. - unit(age, HZ);
                if let Some(texture) = self.art.fray.get(age as usize) {
                    let anchor = pos + Point::new(0, 0, 14);
                    let w = texture.width() as f32 * 0.68;
                    let h = texture.height() as f32 * 0.68;
                    self.scene.billboard(
                        texture,
                        None,
                        self.area(anchor, w, h, PIVOT),
                        tint([255, 251, 242], fade),
                        pos,
                    );
                }
                if age < 12 {
                    let fade = 1. - unit(age, 12);
                    let width = 54. - fade * 25.;
                    self.dab(
                        Brush::Dust,
                        pos + Point::new(0, 0, 20),
                        width,
                        width,
                        tint([246, 239, 222], 0.74 * fade),
                    );
                }
                self.feathers(
                    frame,
                    pos + Point::new(0, 0, 14),
                    seed + f32::from(victim),
                    age,
                    17,
                    true,
                );
            }
            _ => {}
        }
    }

    fn fired(&mut self, frame: &Frame, mark: Mark, age: u32) {
        let Cue::Fired(weapon, to, stop, player) = mark.cue else {
            return;
        };
        let origin = mark.pos;
        let seed = mark.seed();
        let mount = if usize::from(player) == bulanci_core::arena::MAX_PLAYERS {
            self.scene.sentry_muzzle(frame, mark.tick, origin)
        } else {
            None
        };
        let barrel = self.cast.barrel(weapon);
        let distance = (origin.distance_squared(stop) as f32).sqrt();
        let muzzle = if let Some(tip) = mount {
            tip
        } else if distance <= barrel {
            stop
        } else {
            origin + scaled(to - origin, barrel)
        };
        let jet = match weapon {
            Weapon::MachineGun => 18.,
            Weapon::Shotgun => 29.,
            Weapon::Rocket => 24.,
            Weapon::Sniper => 26.,
            _ => 16.,
        };
        let end = if mount.is_some() {
            muzzle + scaled(to - origin, distance.min(jet))
        } else if distance <= barrel + jet {
            stop
        } else {
            origin + scaled(to - origin, barrel + jet)
        };
        if weapon == Weapon::Sniper && age < TRACER_TICKS {
            let fade = 1. - unit(age, TRACER_TICKS);
            self.scene.streak(
                muzzle,
                to,
                2. + 4. * fade,
                tint([150, 211, 255], 0.48 * fade * fade),
            );
            self.scene
                .streak(muzzle, to, 1.7, tint([255, 252, 238], fade));
        }
        if !self.near(muzzle, 130.) {
            return;
        }
        let scale = match weapon {
            Weapon::Shotgun | Weapon::Rocket => 1.35,
            Weapon::Sniper => 1.24,
            _ => 1.,
        };
        let travel = end - muzzle;
        if (2..11).contains(&age) && self.camera.zoom > 0.6 && travel != Point::default() {
            let t = unit(age - 2, 9);
            let lift = 1. + t * 9.;
            let drift = seed.sin() * t * 3.;
            let center = offset(muzzle + scaled(travel, 3. + 5. * t), drift, -drift, lift);
            let size = (10. + t * 15.) * scale;
            self.dab(
                Brush::smoke(seed as usize),
                center,
                size,
                size * 0.86,
                tint([210, 207, 192], 0.46 * (1. - t)),
            );
        }
        if age >= 5 {
            return;
        }
        let alpha = 1. - unit(age, 5);
        let width = (11. + 18. * alpha) * scale;
        let color = if weapon == Weapon::Sniper {
            COLD
        } else {
            AMBER
        };
        if travel == Point::default() {
            self.plume(
                muzzle,
                Brush::Glint,
                muzzle,
                width,
                width,
                tint(WHITE_HOT, alpha),
            );
        } else {
            let impulse = kickback(weapon, age) * if weapon == Weapon::Sniper { 0.62 } else { 1. };
            let port = muzzle - scaled(travel, impulse)
                + Point::new(0, 0, (impulse * 0.42).round() as i32);
            let length = muzzle.distance_squared(end).isqrt() as f32;
            let tip = muzzle + scaled(travel, length * (0.39 + 0.61 * alpha));
            self.scene
                .flare(port, tip, width * 0.43, tint(color, alpha));
            self.glow(port, width * 1.35, color, 0.89 * alpha);
            self.dab(Brush::Glint, port, width, width, tint(WHITE_HOT, alpha));
        }
        self.scene
            .light(muzzle, color, 94. * scale, 1.8 * alpha * alpha);
    }
}

impl View<'_> {
    fn sparks(&mut self, pos: Point, seed: f32, age: u32, count: usize, color: [u8; 3]) {
        if age >= 18 || self.camera.zoom < 0.24 {
            return;
        }
        let t = age as f32;
        for i in 0..count {
            let angle = seed + i as f32 * 2.4;
            let (s, c) = angle.sin_cos();
            let speed = 2.1 + 1.6 * (angle * 3.1).sin();
            let launch = 1.36 + (angle * 1.7).sin();
            let at = |time: f32| {
                offset(
                    pos,
                    c * speed * time,
                    s * speed * time,
                    launch * time - time * time * 0.088,
                )
            };
            let end = at(t + 1.);
            let fade = 1. - unit(age, 11 + (i % 7) as u32);
            self.scene
                .spark(at((t - 1.6).max(0.)), end, 5.6, tint(color, fade));
        }
    }

    fn shards(&mut self, pos: Point, seed: f32, age: u32, color: [u8; 3]) {
        if age >= 35 || self.camera.zoom < 0.28 {
            return;
        }
        let t = age as f32;
        for i in 0..11 {
            let angle = seed + i as f32 * 2.4;
            let (s, c) = angle.sin_cos();
            let fall = t * t * 0.11;
            let reach = t * (1.55 + (angle * 2.2).sin());
            let shard = offset(pos, c * reach, s * reach, t * (angle * 2.7).cos() - fall);
            if shard.z <= 0 {
                continue;
            }
            let twinkle = (angle + t * 0.41).sin().abs();
            let ink = if twinkle > 0.8 {
                [250, 252, 255]
            } else {
                color
            };
            let size = 4. + twinkle * 4.;
            self.tumble(
                Brush::Shard,
                shard,
                [size * (0.39 + 0.61 * twinkle), size * 1.6],
                tint(ink, 1. - unit(age, 35)),
                angle + t * (0.13 + 0.22 * c),
            );
        }
    }

    fn feathers(
        &mut self,
        frame: &Frame,
        pos: Point,
        seed: f32,
        age: u32,
        count: usize,
        death: bool,
    ) {
        let lifespan = if death { 78 } else { 36 };
        if age >= lifespan || self.camera.zoom < 0.25 {
            return;
        }
        let t = unit(age, lifespan);
        let terrain = frame.terrain();
        let width = if death { 85. } else { 38. };
        let height = if death { 59. } else { 31. };
        for i in 0..count {
            let angle = seed + i as f32 * 2.4;
            let (s, c) = angle.sin_cos();
            let reach = (1. - (1. - t).powi(5)) * width * (0.66 + 0.27 * (angle * 1.37).sin());
            let wave = (angle + t * 21.).sin();
            let drift = wave * t * 10.;
            let hop = t * (1. - t) * 4. * height * (0.66 + 0.39 * (angle * 2.3).sin()) - t * 10.;
            let point = offset(pos, reach * c + drift, reach * s, hop + t * wave * 5.);
            let side = if i % 2 == 0 { 1. } else { -1. };
            let size = if death { 11.6 } else { 8. };
            let center = terrain
                .trace(pos, point)
                .map_or(point, |hit| hit.pos + scaled(hit.normal, 2.));
            let roll = angle - self.camera.yaw + side * (4.8 * t + 0.93 * wave);
            self.tumble(
                Brush::Feather,
                center,
                [size * side * (0.78 + 0.25 * wave), size],
                tint([255, 252, 237], 1. - t * t),
                roll,
            );
        }
    }
}

impl View<'_> {
    fn blast(
        &mut self,
        frame: &Frame,
        origin: Point,
        weapon: Weapon,
        charge: bool,
        age: u32,
        seed: f32,
    ) {
        if weapon == Weapon::Smoke {
            return;
        }
        if weapon == Weapon::Flash {
            if age >= 16 {
                return;
            }
            let fade = 1. - unit(age, 16);
            let scale = 0.55 + 0.45 * fade;
            self.scene
                .light(origin, [250, 251, 255], 290., 5.2 * fade * fade);
            self.plume(
                origin,
                Brush::Haze,
                origin,
                194. * scale,
                194. * scale,
                tint([228, 243, 255], fade),
            );
            self.plume(
                origin,
                Brush::Glint,
                origin,
                158. * scale,
                158. * scale,
                tint([255, 254, 233], fade),
            );
            self.sparks(origin, seed, age, 11, COLD);
            return;
        }
        let floor = Point {
            z: frame.terrain().floor(origin) + 1,
            ..origin
        };
        let scale = if charge {
            2.3
        } else {
            match weapon {
                Weapon::Mine => 0.88,
                Weapon::Rocket => 1.15,
                _ => 1.33,
            }
        };
        let fade = 1. - unit(age, 24);
        if fade > 0. {
            self.scene.light(
                origin + Point::new(0, 0, 14),
                AMBER,
                167. * scale,
                3.8 * fade * fade,
            );
            let span = scale * (45. + 105. * (1. - fade * fade));
            self.plume(
                floor,
                Brush::Ring,
                floor,
                span,
                span * self.camera.pitch.sin(),
                tint(AMBER, 0.42 * fade * fade),
            );
        }
        if age < 2 * HZ {
            let width = 78. * scale;
            self.plume(
                floor,
                Brush::Cinder,
                floor,
                width,
                width * self.camera.pitch.sin(),
                tint([53, 34, 32], 0.65 * (1. - unit(age, 2 * HZ))),
            );
        }
        if age >= HZ {
            return;
        }
        let rise = unit(age, HZ);
        let shade = 1. - rise;
        for i in 0..5 {
            let angle = seed + i as f32 * 2.4;
            let (s, c) = angle.sin_cos();
            let reach = scale * (13. + rise * 18.);
            let height = rise * 57. * scale * (0.75 + 0.25 * (angle * 2.1).cos());
            let smoke = offset(origin, c * reach, s * reach, height);
            let size = scale * (32. + rise * 42.);
            self.plume(
                origin,
                Brush::smoke(i),
                smoke,
                size,
                size,
                tint([77, 66, 74], 0.73 * shade * shade),
            );
        }
        if fade > 0. {
            for i in 0..7 {
                let angle = seed + i as f32 * 2.4;
                let (s, c) = angle.sin_cos();
                let reach = scale * (24. - 19. * fade * fade);
                let height = scale * (8. + (1. - fade) * 20.);
                let center = offset(origin, c * reach, s * reach, height);
                let size = scale * (32. + 16. * fade);
                let ink = if i % 3 == 0 {
                    [255, 212, 59]
                } else {
                    [250, 75, 19]
                };
                let plume = if self.art.flames.is_empty() {
                    0.83
                } else {
                    0.52
                };
                self.plume(
                    origin,
                    Brush::smoke(i),
                    center,
                    size,
                    size,
                    tint(ink, fade * plume),
                );
            }
        }
        if let Some(texture) = self.art.flames.get(age as usize) {
            let size = texture.width() as f32 * scale;
            let h = texture.height() as f32 * scale;
            let anchor = origin + Point::new(0, 0, 24);
            self.scene.plume(
                texture,
                None,
                self.area(anchor, size, h, PIVOT),
                Color::WHITE,
                anchor,
                origin,
            );
        }
        if fade > 0. {
            let hot = origin + Point::new(0, 0, 18);
            self.sparks(hot, seed, age, 20, AMBER);
            self.plume(
                origin,
                Brush::Haze,
                hot,
                108. * scale,
                108. * scale,
                tint(WHITE_HOT, fade),
            );
            self.plume(
                origin,
                Brush::Glint,
                hot,
                42. * scale,
                42. * scale,
                tint(WHITE_HOT, fade * fade),
            );
        }
    }
}
