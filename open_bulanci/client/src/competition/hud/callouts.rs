use super::{widgets::*, Camera};
use crate::gfx::{Color, HEIGHT, WIDTH};
use bulanci_core::arena::{combat::aim_at, rules::RADIO_LIFETIME, Frame, Radio};

const TAG_HEIGHT: i32 = 26;
const TOP: i32 = 82;
const BOTTOM: i32 = HEIGHT as i32 - 86;
const MARGIN: i32 = 18;

#[derive(Clone, Copy)]
struct Tag {
    left: i32,
    top: i32,
    width: i32,
}

impl Tag {
    fn overlaps(&self, x: i32, y: i32, radius: i32) -> bool {
        x + radius > self.left
            && x - radius < self.left + self.width
            && y + radius > self.top
            && y - radius < self.top + TAG_HEIGHT
    }

    fn place(
        [x, y]: [i32; 2],
        width: i32,
        occupied: &[Tag],
        f: &Frame,
        camera: Camera,
    ) -> Option<Self> {
        let left = (x - width / 2).clamp(6, WIDTH as i32 - 6 - width);
        let mut fallback = None;
        for top in [y - 58, y + 32, y - 90, y + 64] {
            if top < TOP || top + TAG_HEIGHT > BOTTOM || left < 166 && top < 165 {
                continue;
            }
            if occupied.iter().any(|old| {
                old.left < left + width + 4
                    && old.left + old.width + 4 > left
                    && old.top.abs_diff(top) < (TAG_HEIGHT + 4) as u32
            }) {
                continue;
            }
            let candidate = Self { left, top, width };
            fallback.get_or_insert(candidate);
            if !f.players.iter().any(|p| {
                if !p.visible || !p.alive() {
                    return false;
                }
                let [x, y] = camera.project(aim_at(p));
                candidate.overlaps(x as i32, y as i32, (camera.zoom * 24.).ceil() as i32)
            }) {
                return Some(candidate);
            }
        }
        fallback
    }
}

fn project([x, y]: [f32; 2]) -> ([i32; 2], Option<[f32; 2]>) {
    let cx = WIDTH as f32 * 0.5;
    let cy = HEIGHT as f32 * 0.5;
    let (dx, dy) = (x - cx, y - cy);
    let extent = if dy > 0. {
        BOTTOM as f32 - cy
    } else {
        cy - TOP as f32
    };
    let scale = (dx.abs() / (cx - MARGIN as f32)).max(dy.abs() / extent);
    if scale <= 1. {
        return ([x.round() as i32, y.round() as i32], None);
    }
    let distance = dx.hypot(dy);
    let x = (cx + dx / scale).round() as i32;
    let mut y = (cy + dy / scale).round() as i32;
    if x < 166 && y < 165 {
        y = 165;
    }
    ([x, y], Some([dx / distance, dy / distance]))
}

fn pin(d: &mut Deck, [x, y]: [i32; 2], dir: Option<[f32; 2]>, color: Color) {
    if let Some([dx, dy]) = dir {
        for (width, color) in [(7., INK), (3., color)] {
            for sign in [-1., 1.] {
                d.canvas.line(
                    x as f32,
                    y as f32,
                    -dx * 10. + sign * dy * 8.,
                    -dy * 10. - sign * dx * 8.,
                    width,
                    color,
                );
            }
        }
    } else {
        d.canvas.draw_circle(x, y, 7., INK);
        d.canvas.draw_circle(x, y, 4., color);
    }
}

pub(crate) fn callouts(d: &mut Deck, f: &Frame, camera: Camera, local: Option<u8>) {
    let listener = local.and_then(|id| f.player(id));
    if local.is_some() && listener.is_none() {
        return;
    }
    let mut occupied = Vec::new();
    for call in f.objectives.radio.iter().rev() {
        let Some(sender) = f.player(call.player) else {
            continue;
        };
        if listener.is_some_and(|p| p.team != call.team) || call.expires <= f.tick {
            continue;
        }
        let (label, color) = match call.kind {
            Radio::Mark => ("Mark", AQUA),
            Radio::Danger => ("Danger", RED),
        };
        let ([x, y], dir) = project(camera.project(call.pos));
        let player = if Some(call.player) == local {
            "You"
        } else {
            &sender.name
        };
        let name = d.fit(player, 90);
        let location = f.map().callout(call.pos).map(|zone| d.fit(zone, 106));
        let extra = location.as_ref().map_or(0, |zone| d.font.width(zone) + 18);
        let width = d.font.width(label) + extra + d.font.width(&name) + 36;
        if let Some(tag) = Tag::place([x, y], width, &occupied, f, camera) {
            occupied.push(tag);
            let Tag { left, top, .. } = tag;
            if dir.is_none() {
                let stem = if top < y {
                    top + TAG_HEIGHT - y
                } else {
                    top - y
                } as f32;
                d.canvas.line(x as f32, y as f32, 0., stem, 4., INK);
                d.canvas.line(x as f32, y as f32, 0., stem, 2., color);
            }
            d.panel(left, top, width, TAG_HEIGHT, INK);
            let split = left + d.font.width(label) + 18;
            d.text(left + 9, top + 13, label, color);
            d.fill(split, top + 6, 1, 14, LINE);
            let name_color = if listener.is_some() {
                WHITE
            } else {
                team(call.team)
            };
            if let Some(zone) = location {
                d.text(split + 9, top + 13, &zone, WHITE);
                d.fill(split + extra, top + 6, 1, 14, LINE);
            }
            d.text(split + extra + 9, top + 13, &name, name_color);
            let remaining = (call.expires - f.tick).min(RADIO_LIFETIME);
            let bar = (width - 4) * remaining as i32 / RADIO_LIFETIME as i32;
            d.fill(left + 2, top + TAG_HEIGHT - 2, bar.max(1), 2, color);
        }
        pin(d, [x, y], dir, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::arena::{Actor, Point};

    #[test]
    fn labels_clear_the_player_and_each_other_at_a_shared_target() {
        let mut actor = Actor {
            connected: true,
            ..Default::default()
        };
        actor.spawn(Point::new(220, 400, 0), 0);
        let eye = aim_at(&actor);
        let frame = Frame {
            players: vec![actor],
            ..Default::default()
        };
        let camera = Camera {
            center: [eye.x as f32, eye.y as f32, eye.z as f32],
            ..Camera::default()
        };
        let [x, y] = camera.project(eye).map(|p| p as i32);
        let near = [x + 25, y + 46];
        let first = Tag::place(near, 105, &[], &frame, camera).unwrap();
        let second = Tag::place(near, 135, &[first], &frame, camera).unwrap();
        for tag in [first, second] {
            assert!(!tag.overlaps(x, y, 24));
        }
        assert!(first.top.abs_diff(second.top) > TAG_HEIGHT as u32);
    }

    #[test]
    fn distant_calls_point_out_of_frame_and_clear_the_radar_and_vitals() {
        for target in [[-400., -900.], [400., -900.], [400., 900.], [1800., 500.]] {
            let ([x, y], direction) = project(target);
            assert!((TOP..=BOTTOM).contains(&y));
            assert!(x >= 166 || y >= 165);
            let [dx, dy] = direction.unwrap();
            assert!((dx.hypot(dy) - 1.).abs() < 0.0001);
            assert!(dx * (target[0] - x as f32) + dy * (target[1] - y as f32) > 0.);
        }
    }
}
