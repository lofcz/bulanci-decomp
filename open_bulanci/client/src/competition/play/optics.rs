use super::*;
use bulanci_core::arena::{combat, Actor, Weapon};

fn label_x(width: i32, player: [i32; 2], target: [i32; 2]) -> i32 {
    let edge = 24 + width / 2;
    [400, 800 - edge, edge]
        .into_iter()
        .find(|&x| {
            [player, target]
                .into_iter()
                .all(|[u, v]| (u - x).abs() > width / 2 + 88 || (v - 493).abs() > 104)
        })
        .unwrap_or(400)
}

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
    let cover = controls.scope_cover();
    let to = cover.unwrap_or_else(|| controls.target(frame, actor));
    let length = from.distance_squared(to).isqrt();
    let range = combat::SNIPER_RANGE as i64;
    let blocked = cover.is_some() || length > range || !combat::visible(frame, from, to);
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
    let eye = controls.camera.project(from).map(|v| v.round() as i32);
    let label = label_x(width, eye, [x, y]);
    d.panel(label - width / 2, 478, width, 30, GLASS);
    d.center(label, 493, &data, color);
}

#[test]
fn magnification_label_keeps_the_shooter_and_scope_clear() {
    let width = 186;
    let center = [400, 490];
    let right = [680, 460];
    assert_eq!(label_x(width, [400, 300], [400, 110]), 400);
    for (actor, target) in [(center, right), (right, center)] {
        let x = label_x(width, actor, target);
        assert!(x > width / 2 && x + width / 2 < 800);
        for [u, _] in [actor, target] {
            assert!((x - u).abs() > width / 2 + 88);
        }
    }
}
