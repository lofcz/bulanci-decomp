use super::{aim_at, Actor, Controls, Frame, Weapon};
use crate::competition::hud::widgets::{GOLD, WHITE};
use crate::gfx::{Canvas, Color};
use bulanci_core::arena::combat::{accuracy, SLOPE_UNIT};
use bulanci_core::arena::HZ;

const KICK_TICKS: u32 = HZ / 8;
const EDGE: Color = Color::new(8, 19, 23, 220);

impl Controls {
    pub(super) fn kick(&mut self, frame: &Frame, actor: &Actor) {
        let Some(fired) = actor.motion.last_shot(actor.weapon) else {
            return;
        };
        let age = frame.tick.saturating_sub(fired);
        if !actor.alive() || age >= KICK_TICKS {
            return;
        }
        let power = match actor.weapon {
            Weapon::Pistol => 1.8,
            Weapon::MachineGun => 2.4,
            Weapon::Shotgun => 4.5,
            Weapon::Rocket => 5.,
            Weapon::Sniper => 5.5,
            _ => return,
        };
        let direction = actor.aim - aim_at(actor);
        let x = direction.x as f32;
        let y = direction.y as f32;
        let envelope = 1. - age as f32 / KICK_TICKS as f32;
        let shift = power * envelope.powi(2) / (self.camera.zoom * x.hypot(y).max(1.));
        self.steady = Some(self.camera.center);
        self.camera.center[0] -= shift * x;
        self.camera.center[1] -= shift * y;
    }

    pub fn gap(&self, frame: &Frame, actor: &Actor) -> i32 {
        let [x, y] = self.camera.project(aim_at(actor));
        let reach = (self.reticle[0] - x).hypot(self.reticle[1] - y);
        let cone = accuracy(frame, actor);
        let size = reach * cone.spread as f32 / SLOPE_UNIT as f32;
        4 + size.round().min(28.) as i32
    }

    fn impact_marker(&self, frame: &Frame, actor: &Actor) -> [i32; 2] {
        let cone = accuracy(frame, actor);
        let point = self.reticle.map(|v| v.round() as i32);
        if cone.recoil == 0 {
            return point;
        }
        let target = self.target(frame, actor);
        let [x, y] = self.camera.project(target);
        let [a, b] = self.camera.project(cone.center(actor, target));
        let [u, v] = self.camera.project(aim_at(actor));
        let scale = (self.reticle[0] - u).hypot(self.reticle[1] - v) / (x - u).hypot(y - v).max(1.);
        [
            point[0] + ((a - x) * scale).round() as i32,
            point[1] + ((b - y) * scale).round() as i32,
        ]
    }

    pub fn crosshair(&self, canvas: &mut Canvas, frame: &Frame, actor: &Actor) {
        self.trajectory(canvas, frame, actor);
        let [x, y] = self.reticle.map(|v| v.round() as i32);
        let gap = self.gap(frame, actor);
        let length = if self.scoped { 17 } else { 8 };
        for start in [gap, 1 - gap - length] {
            canvas.draw_rectangle(x + start - 1, y - 1, length + 2, 3, EDGE);
            canvas.draw_rectangle(x - 1, y + start - 1, 3, length + 2, EDGE);
            canvas.draw_rectangle(x + start, y, length, 1, WHITE);
            canvas.draw_rectangle(x, y + start, 1, length, WHITE);
        }
        let [a, b] = self.impact_marker(frame, actor);
        if (a - x).abs().max((b - y).abs()) >= 4 {
            canvas.draw_circle(x, y, 1.8, EDGE);
            canvas.draw_circle(x, y, 1., WHITE);
        }
        canvas.draw_circle(a, b, 2.4, EDGE);
        canvas.draw_circle(a, b, 1.5, GOLD);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tuning;

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::arena::{
        combat::{fire_interval, Combat},
        Command, Point,
    };
    use std::time::Duration;

    #[test]
    fn firing_moves_the_gold_marker_and_camera_once_then_returns_to_neutral() {
        let mut frame = Frame::default();
        let mut actor = Actor {
            connected: true,
            ..Actor::default()
        };
        actor.spawn(Point::new(80, 48, 0), 0);
        actor.weapon = Weapon::MachineGun;
        let target = aim_at(&actor) + Point::new(256, 0, 0);
        frame.players.push(actor);
        let mut combat = Combat::default();
        let mut controls = Controls::new(None);
        controls.focus(&frame, &frame.players[0], Duration::ZERO);
        let mut baseline = Controls::new(None);
        baseline.focus(&frame, &frame.players[0], Duration::ZERO);
        controls.command.aim = target;
        controls.reticle = controls.camera.project(target);
        let point = controls.impact_marker(&frame, &frame.players[0]);
        let idle = controls.gap(&frame, &frame.players[0]);
        for _ in 0..4 * fire_interval(Weapon::MachineGun) + 1 {
            frame.tick += 1;
            frame.events.clear();
            combat.step(
                &mut frame,
                &[Command {
                    fire: true,
                    aim: target,
                    ..Command::default()
                }],
            );
        }
        let actor = &frame.players[0];
        let dt = Duration::from_secs_f32(1. / HZ as f32);
        controls.focus(&frame, actor, dt);
        let kicked = controls.camera.center;
        baseline.track(&frame, actor, dt);
        assert!(kicked[0] < baseline.camera.center[0]);
        assert!(controls.impact_marker(&frame, actor)[1] > point[1] + 4);
        assert!(controls.gap(&frame, actor) > idle);
        controls.focus(&frame, actor, dt);
        baseline.track(&frame, actor, dt);
        assert_eq!(controls.camera.center, kicked);
        let mut canvas = Canvas::new();
        controls.crosshair(&mut canvas, &frame, actor);
        assert!(canvas.quads.len() > 10);

        frame.tick += HZ;
        controls.focus(&frame, actor, dt);
        baseline.track(&frame, actor, dt);
        assert_eq!(controls.camera.center, baseline.camera.center);
        assert_eq!(controls.impact_marker(&frame, actor), point);
        assert_eq!(controls.gap(&frame, actor), idle);
        canvas.clear();
        controls.crosshair(&mut canvas, &frame, actor);
        assert_eq!(canvas.quads.len(), 10);
    }
}
