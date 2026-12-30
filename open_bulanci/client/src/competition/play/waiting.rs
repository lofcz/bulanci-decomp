use super::*;

pub(super) fn draw(canvas: &mut Canvas, font: &Font, link: &Connection, elapsed: Duration) {
    let settings = link.link.settings;
    let title = if let Some(settings) = settings {
        let map = bulanci_core::arena::map::Map::get(settings.map);
        let camera = Camera {
            center: [map.width as f32 * 0.5, map.height as f32 * 0.5, 0.],
            zoom: 0.87,
            yaw: 0.17,
            ..Camera::default()
        };
        let frame = Frame {
            map: settings.map,
            mode: settings.mode,
            ..Frame::default()
        };
        canvas.world = Some(Scene::new(camera, &frame));
        format!("{}     {}", settings.mode.name(), map.name)
    } else {
        "Open Bulánci".to_owned()
    };
    let mut d = Deck { canvas, font };
    d.fill(0, 0, 800, 600, Color::new(9, 15, 23, 125));
    d.panel(202, 189, 396, 201, INK);
    d.fill(222, 189, 356, 3, GOLD);
    d.center(400, 220, &title, WHITE);
    let status = if link.reconnecting() {
        "Reconnecting to arena".to_owned()
    } else if let Some((players, required)) = link.waiting {
        format!("Waiting for players     {players} / {required}")
    } else if settings.is_some() {
        "Waiting for the first frame".to_owned()
    } else {
        "Connecting to arena".to_owned()
    };
    d.center(400, 256, &status, AQUA);
    d.fill(246, 279, 308, 3, LINE);
    if let Some((n, min)) = link.waiting {
        d.fill(246, 279, 308 * i32::from(n) / i32::from(min), 3, AQUA);
    } else {
        let fraction = (elapsed.as_millis() % 1600) as f32 / 800.;
        let left = (240. * (1. - (fraction - 1.).abs())) as i32;
        d.fill(246 + left, 279, 68, 3, AQUA);
    }
    d.panel(308, 301, 184, 46, LINE);
    d.center(400, 324, "Cancel    Esc", GOLD);
    if settings.is_some() {
        let seat = if let Some(id) = link.link.seat {
            format!("Player {}    /    {:?}", id + 1, link.route())
        } else {
            format!("Observer    /    {:?}", link.route())
        };
        d.center(400, 370, &seat, PALE);
    }
}
