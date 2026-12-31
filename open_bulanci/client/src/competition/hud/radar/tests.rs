use super::symbols::sight_end;
use super::*;
use bulanci_core::arena::{map_id, rules::Callout, Radio, Smoke, HZ};

fn castle() -> Frame {
    let a = Point::new(1456, 1200, 0);
    let b = Point::new(1456, 1472, 0);
    let mut players = vec![];
    for (id, pos) in [a, b].into_iter().enumerate() {
        let mut actor = Actor {
            id: id as u8,
            team: id as u8,
            connected: true,
            ..Default::default()
        };
        actor.spawn(pos, 0);
        players.push(actor);
    }
    players[0].aim = combat::aim_at(&players[1]);
    let mut f = Frame {
        mode: Mode::Competitive,
        map: map_id("castle").unwrap(),
        players,
        ..Frame::default()
    };
    f.objectives.bomb.attackers = 1;
    f.objectives.bomb.carrier = Some(1);
    f
}

fn player<'a>(radar: &'a Radar, f: &'a Frame) -> Chart<'a> {
    let p = &f.players[0];
    radar.gameplay(
        f,
        p,
        Camera {
            center: [p.pos.x as f32, p.pos.y as f32, p.pos.z as f32 + 16.],
            ..Default::default()
        },
    )
}

#[test]
fn three_crossing_routes_use_separate_charts_and_consistent_projection() {
    let f = castle();
    let map = f.map();
    let radar = Radar::default();
    assert_eq!(radar.levels(map), &[0, 64, 128]);
    let pos = f.players[0].pos;
    let colors = [0, 1, 2].map(|level| {
        let chart = radar.tactical(&f, Some(level));
        let [x, y] = chart.plot.pos(pos);
        let point = chart.point(x, y).unwrap();
        assert_eq!(point.z, radar.levels(map)[level]);
        assert!(point.x.abs_diff(pos.x) < 4 && point.y.abs_diff(pos.y) < 4);
        let [left, top, w, _] = chart.plot.bounds;
        let offset = ((y - top) * w + x - left) as usize * 4;
        let pixels = chart.atlas.render(map, Some(level));
        <[u8; 4]>::try_from(&pixels[offset..offset + 4]).unwrap()
    });
    assert!(colors[0] != colors[1] && colors[1] != colors[2] && colors[0] != colors[2]);
    assert!(radar.tactical(&f, None).point(0, 0).is_none());
}

#[test]
fn masked_and_occluded_bomb_carriers_have_no_marker_or_pick_target() {
    let mut f = castle();
    let radar = Radar::default();
    let spotted = |f: &Frame| {
        let chart = player(&radar, f);
        let enemy = &f.players[1];
        let [x, y] = chart.plot.pos(enemy.pos);
        assert_eq!(chart.contact(enemy), chart.pick(x, y) == Some(enemy.id));
        assert_eq!(chart.contact(enemy), chart.bomb() == Some(enemy.pos));
        chart.contact(enemy)
    };
    assert!(spotted(&f));
    f.players[1].visible = false;
    assert!(!spotted(&f));
    let chart = radar.tactical(&f, None);
    let [x, y] = chart.plot.pos(f.players[1].pos);
    assert_eq!(chart.pick(x, y), None);
    assert!(chart.bomb().is_none());
    f.players[1].visible = true;
    f.players[0].flash_until = 1;
    assert!(!spotted(&f));
    f.tick = 1;
    assert!(spotted(&f));
    f.players[1].pos = f.players[0].pos + Point::new(0, 0, 64);
    assert!(f.map().fits(f.players[1].pos));
    assert!(!f
        .map()
        .clear(combat::aim_at(&f.players[0]), combat::aim_at(&f.players[1])));
    assert!(!spotted(&f));
    f.players[1].team = 0;
    assert!(player(&radar, &f).contact(&f.players[1]));
    f.players[1].team = 1;
    f.players[1].pos.z = 0;
    f.players[1].pos.y = 1808;
    assert!(!spotted(&f));
    f.objectives.bomb.carrier = None;
    f.objectives.bomb.pos = Point::default();
    assert!(player(&radar, &f).bomb().is_none());
}

#[test]
fn a_carrier_exposing_only_their_feet_does_not_expose_a_dropped_bomb() {
    let mut f = castle();
    f.players[0].pos = Point::new(1664, 1314, 0);
    f.players[1].pos = Point::new(1664, 1056, 64);
    let radar = Radar::default();
    let enemy = &f.players[1];
    let chart = player(&radar, &f);
    assert!(chart.contact(enemy));
    assert_eq!(chart.bomb(), Some(enemy.pos));
    f.objectives.bomb.carrier = None;
    f.objectives.bomb.pos = enemy.pos;
    assert_eq!(player(&radar, &f).bomb(), None);
}

#[test]
fn sight_stops_at_walls_smoke_and_flash_without_affecting_authoritative_contacts() {
    let mut f = castle();
    let radar = Radar::default();
    let actor = &f.players[0];
    let end = sight_end(&f, actor).unwrap();
    assert!(end.y > f.players[1].pos.y);
    f.smokes.push(Smoke {
        pos: Point::new(1456, 1336, 0),
        expires: combat::SMOKE_TICKS - HZ,
    });
    let blocked = sight_end(&f, actor).unwrap();
    assert!(blocked.y < f.players[1].pos.y && blocked.y >= actor.pos.y);
    assert!(!player(&radar, &f).contact(&f.players[1]));
    assert!(radar.tactical(&f, None).contact(&f.players[1]));
    f.smokes.clear();
    f.players[0].aim = f.players[0].pos + Point::new(20, 0, 120);
    let actor = &f.players[0];
    assert_eq!(
        sight_end(&f, actor),
        f.map()
            .trace(combat::aim_at(actor), actor.aim)
            .map(|h| h.pos)
    );
    f.players[0].flash_until = 1;
    assert!(sight_end(&f, &f.players[0]).is_none());
}

#[test]
fn radio_uses_recipient_team_and_replay_time() {
    let mut f = castle();
    let radar = Radar::default();
    let mut ping = Callout {
        player: 1,
        team: 1,
        pos: f.players[1].pos,
        kind: Radio::Danger,
        expires: HZ,
    };
    assert!(!player(&radar, &f).callout_visible(&ping));
    assert!(radar.tactical(&f, None).callout_visible(&ping));
    ping.player = 0;
    ping.team = 0;
    assert!(player(&radar, &f).callout_visible(&ping));
    f.tick = HZ;
    assert!(!player(&radar, &f).callout_visible(&ping));
    assert!(!radar.tactical(&f, None).callout_visible(&ping));
}

#[test]
fn long_ramps_connect_their_landings_and_skip_the_unconnected_middle_deck() {
    let f = castle();
    let map = f.map();
    let radar = Radar::default();
    let levels = radar.levels(map);
    let ramps: Vec<_> = map
        .solids
        .iter()
        .filter(|s| s.ramp != Ramp::Flat && s.min.z == levels[0] && s.max.z == levels[2])
        .collect();
    assert!(!ramps.is_empty());
    let chart = radar.tactical(&f, Some(1));
    let [left, top, w, _] = chart.plot.bounds;
    let middle = chart.atlas.texture(map, Some(1), false);
    for ramp in ramps {
        let x = (ramp.min.x + ramp.max.x) / 2;
        let y = (ramp.min.y + ramp.max.y) / 2;
        let p = Point::new(x, y, ramp.top(x, y));
        assert_eq!(p.z, levels[1]);
        assert!(!chart.on_level(p));
        let [x, y] = chart.plot.pos(p);
        let offset = ((y - top) * w + x - left) as usize * 4;
        let color = &middle.0.rgba[offset..offset + 3];
        assert!(color[0] < color[2]);
    }
    let all = radar.tactical(&f, None);
    let [x, y] = all.plot.pos(f.players[0].pos);
    assert_eq!(all.point(x, y).unwrap().z, levels[2]);
}
