use super::*;

const PAN_SPEED: f32 = 920.;
const EDGE: f32 = 86.;

#[derive(Default)]
pub(super) struct Scope {
    eye: Option<Point>,
    pub(super) cover: Option<Point>,
}

fn edge_speed(cursor: f32, span: f32) -> f32 {
    let dir = cursor - span * 0.5;
    let deep = ((dir.abs() + EDGE - span * 0.5) / EDGE).clamp(0., 1.);
    dir.signum() * deep * deep
}

impl Scope {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn pan(
        &mut self,
        frame: &Frame,
        camera: &mut Camera,
        eye: Point,
        zoom: f32,
        cursor: [f32; 2],
        dt: Duration,
    ) {
        self.cover = None;
        let previous = self.eye.replace(eye).unwrap_or(eye);
        let width = WIDTH as f32;
        let height = SCREEN_HEIGHT as f32;
        let old = camera.unproject(cursor, previous.z as f32);
        camera.zoom = zoom;
        camera.center[2] = eye.z as f32;
        let drift = [edge_speed(cursor[0], width), edge_speed(cursor[1], height)];
        let dt = dt.as_secs_f32();
        let pan = PAN_SPEED * dt / drift[0].hypot(drift[1]).max(1.);
        let at = camera.unproject(cursor, eye.z as f32);
        let mut dx = old[0] - previous.x as f32 + drift[0] * pan;
        let mut dy = old[1] - previous.y as f32 + drift[1] * pan;
        let scale = (dx.hypot(dy) / SNIPER_RANGE as f32).max(1.);
        dx /= scale;
        dy /= scale;
        camera.center[0] += eye.x as f32 + dx - at[0];
        camera.center[1] += eye.y as f32 + dy - at[1];
        Self::constrain(frame, camera);
    }

    pub fn pan_along(
        &mut self,
        frame: &Frame,
        camera: &mut Camera,
        eye: Point,
        target: Point,
        dt: Duration,
    ) -> bool {
        let previous = self.eye.replace(eye).unwrap_or(eye);
        self.cover = frame.terrain().trace(eye, target).map(|hit| hit.pos);
        let target = self.cover.unwrap_or(target);
        let offset = target - eye;
        let (x, y) = (offset.x as f32, offset.y as f32);
        let distance = x.hypot(y).max(1.);
        let dx = camera.center[0] - previous.x as f32;
        let dy = camera.center[1] - previous.y as f32;
        let along = ((x * dx + y * dy) / distance).max(0.);
        let [a, b] = camera.project(target);
        let [u, v] = camera.project(eye);
        let span = (a - u).hypot(b - v);
        let clear = WIDTH as f32 - 2. * Controls::touch_margins(camera.zoom)[0];
        let focus = 0.5 + ((span - clear) / clear).clamp(0., 0.5);
        let travel = ((along + PAN_SPEED * dt.as_secs_f32()) / distance).min(focus);
        camera.center = [
            eye.x as f32 + x * travel,
            eye.y as f32 + y * travel,
            eye.z as f32 + offset.z as f32 * travel,
        ];
        Self::constrain(frame, camera);
        span <= clear
    }

    fn constrain(frame: &Frame, camera: &mut Camera) {
        let map = frame.map();
        let lower = camera.unproject([0., 0.], 0.);
        let upper = camera.unproject([WIDTH as f32, SCREEN_HEIGHT as f32], 0.);
        for (i, bound) in [map.width, map.height].into_iter().enumerate() {
            let slack = bound as f32 - (upper[i] - lower[i]);
            let start = if slack >= 0. {
                lower[i].clamp(0., slack)
            } else {
                slack * 0.5
            };
            camera.center[i] += start - lower[i];
        }
    }
}
