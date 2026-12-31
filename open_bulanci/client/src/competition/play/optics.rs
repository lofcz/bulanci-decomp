use super::*;
use bulanci_core::arena::{combat, Actor, Weapon};

#[derive(Debug, PartialEq)]
pub(super) struct Exposure {
    pub target: Point,
    pub radius: f32,
    pub impact: bool,
}

pub(super) fn exposure(
    controls: &Controls,
    frame: &Frame,
    actor: &Actor,
    effects: &Effects,
) -> Option<Exposure> {
    if !controls.scoped
        || actor.weapon != Weapon::Sniper
        || !actor.alive()
        || actor.flash_until > frame.tick
    {
        return None;
    }
    let eye = aim_at(actor);
    let camera = controls.camera;
    let radius = (combat::HEIGHT / 2 + combat::RADIUS) as f32 * camera.zoom;
    let mut best = (radius * 1.5).powi(2);
    let mut opening = None;
    let mut reveal = |center: Point, strength: f32, impact: bool| {
        let [x, y] = camera.project(center);
        let distance = (x - controls.reticle[0]).powi(2) + (y - controls.reticle[1]).powi(2);
        if distance >= best || eye.distance_squared(center) > i64::from(combat::SNIPER_RANGE).pow(2)
        {
            return;
        }
        if let Some(target) = combat::body_target(frame, eye, center) {
            if combat::friendly_blocker(frame, actor, target) {
                return;
            }
            best = distance;
            opening = Some(Exposure {
                target,
                radius: radius * strength,
                impact,
            });
        }
    };
    for other in &frame.players {
        if other.visible && other.alive() && !actor.allied(other) {
            reveal(aim_at(other), 1., false);
        }
    }
    if let Some((at, strength)) = effects.sniper_impact(frame, actor.id) {
        reveal(at, strength, true);
    }
    opening
}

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
    impact: Option<Point>,
) {
    if !controls.scoped || actor.weapon != Weapon::Sniper {
        return;
    }
    let from = aim_at(actor);
    let ready = actor.fire_ready <= frame.tick;
    let impact = impact.filter(|&target| {
        let [x, y] = controls.camera.project(target);
        let [u, v] = controls.reticle;
        !ready && (x - u).hypot(y - v) <= controls.camera.zoom * combat::RADIUS as f32
    });
    let cover = controls.scope_cover().filter(|_| impact.is_none());
    let to = impact
        .or(cover)
        .unwrap_or_else(|| controls.target(frame, actor));
    let length = from.distance_squared(to).isqrt();
    let range = combat::SNIPER_RANGE as i64;
    let blocked = cover.is_some() || length > range || !combat::visible(frame, from, to);
    let friendly = !blocked && combat::friendly_blocker(frame, actor, to);
    let steady = combat::accuracy(frame, actor).spread == 0;
    let color = if blocked || friendly {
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
    } else if friendly {
        "Ally in line"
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

#[test]
fn scoped_foreground_only_opens_near_an_exposed_opponent() -> Result<()> {
    use bulanci_core::arena::{map_id, Smoke, SOLO};
    let mut scene = Frame {
        map: map_id("rooftops")?,
        tick: HZ,
        phase: Phase::Live,
        ..Default::default()
    };
    for pos in [Point::new(1996, 1560, 106), Point::new(1996, 1302, 0)] {
        let mut actor = Actor {
            connected: true,
            visible: true,
            team: SOLO,
            id: scene.players.len() as u8,
            ..Default::default()
        };
        actor.spawn(pos, 0);
        actor.weapon = Weapon::Sniper;
        scene.players.push(actor);
    }
    let center = aim_at(&scene.players[1]);
    let feet = scene.players[1].pos;
    let mut scope = Controls::new(None);
    scope.camera.center = [center.x as f32, center.y as f32, center.z as f32];
    let effects = Effects::new()?;
    let opening =
        |view: &Controls, frame: &Frame| exposure(view, frame, &frame.players[0], &effects);
    assert_eq!(opening(&scope, &scene), None);
    scope.scoped = true;
    assert_eq!(
        opening(&scope, &scene).unwrap().target,
        feet + Point::new(0, 0, 2)
    );
    scope.reticle = [40., 200.];
    assert_eq!(opening(&scope, &scene), None);
    scope.reticle = scope.camera.project(center);
    scene.players[1].visible = false;
    assert_eq!(opening(&scope, &scene), None);
    scene.players[1].visible = true;
    scene.players[0].flash_until = scene.tick + 1;
    assert_eq!(opening(&scope, &scene), None);
    scene.players[0].flash_until = scene.tick;
    scene.smokes.push(Smoke {
        pos: feet,
        expires: scene.tick + combat::SMOKE_TICKS / 2,
    });
    assert_eq!(opening(&scope, &scene), None);
    Ok(())
}
