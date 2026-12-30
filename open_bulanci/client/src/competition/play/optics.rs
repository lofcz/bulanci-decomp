use super::*;
use bulanci_core::arena::{combat, Actor, Weapon};

pub(super) fn sight(
    canvas: &mut Canvas,
    font: &Font,
    controls: &Controls,
    frame: &Frame,
    actor: &Actor,
) {
    if !controls.scoped || actor.weapon != Weapon::Sniper {
        return;
    }
    let from = aim_at(actor);
    let to = controls.target(frame, actor);
    let length = from.distance_squared(to).isqrt();
    let range = combat::SNIPER_RANGE as i64;
    let blocked = length > range || !combat::visible(frame, from, to);
    let ready = actor.fire_ready <= frame.tick;
    let steady = combat::accuracy(frame, actor).spread == 0;
    let color = if blocked {
        RED
    } else if ready && steady {
        AQUA
    } else {
        GOLD
    };
    let [x, y] = controls.reticle.map(|v| v.round() as i32);
    let edge = Color::new(8, 19, 23, 200);
    let gap = controls.gap(frame, actor);
    for sign in [-1, 1] {
        for step in 1..=4 {
            let at = sign * (gap + step * 10 + 12);
            let d = if step == 4 { 5 } else { 2 };
            canvas.draw_rectangle(x + at - 1, y - d - 1, 3, 2 * d + 3, edge);
            canvas.draw_rectangle(x - d - 1, y + at - 1, 2 * d + 3, 3, edge);
            canvas.draw_rectangle(x + at, y - d, 1, 2 * d + 1, color);
            canvas.draw_rectangle(x - d, y + at, 2 * d + 1, 1, color);
        }
    }
    let label = if length > range {
        "Out of range"
    } else if blocked {
        "Blocked"
    } else if !ready {
        "Cycling"
    } else if actor.motion.airborne() {
        "Airborne"
    } else if !steady {
        "Unsteady"
    } else {
        "Ready"
    };
    let data = format!(
        "{:.1}x    Range {}    {}",
        controls.magnification(),
        length,
        label
    );
    let mut d = Deck { canvas, font };
    let width = font.width(&data) + 28;
    d.panel(400 - width / 2, 478, width, 30, GLASS);
    d.center(400, 493, &data, color);
}
