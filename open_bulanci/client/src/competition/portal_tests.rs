use super::{controls::Controls, studio::Cast, world::Scene};
use crate::{gfx::Canvas, gpu::Renderer};
use anyhow::Result;
use bulanci_core::arena::{
    combat::{self, Combat},
    map_id,
    net::{perspective, Client, Peer, Replicator, SNAPSHOT_INTERVAL},
    Actor, Command, Frame, Phase, Point, HZ,
};
use std::time::Duration;

#[test]
#[ignore = "requires a wgpu adapter"]
fn a_hidden_portal_blocker_changes_only_the_confirmed_landing() -> Result<()> {
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut canvas = Canvas::new();
    let cast = Cast::load()?;
    let output = std::env::var_os("BULANCI_CAPTURE_PORTALS").map(std::path::PathBuf::from);
    if let Some(dir) = &output {
        std::fs::create_dir_all(dir)?;
    }
    let mut render = |frame: &Frame, controls: &Controls| {
        let camera = controls.camera;
        let mut scene = Scene::new(camera, frame);
        scene.focus(frame.players[0].pos);
        cast.scene(&mut scene, camera, frame, Some(0));
        canvas.clear();
        canvas.world = Some(scene);
        renderer.draw(&canvas)?;
        renderer.capture()
    };
    let dt = Duration::from_secs_f64(1. / f64::from(HZ));
    let mut views = Vec::new();
    for occupied in [false, true] {
        let mut frame = Frame {
            map: map_id("retail_eight_bit")?,
            phase: Phase::Live,
            tick: 99,
            seed: 414,
            ..Frame::default()
        };
        let level = frame.level();
        let portals = &level.interactions.portals;
        let entry = &portals[2];
        let start = Point::new(entry.min.x - 1, entry.landing.y, 0);
        let mut runner = Actor {
            connected: true,
            ..Actor::default()
        };
        runner.spawn(start, 0);
        runner.velocity.x = 4 * combat::SUBPIXEL;
        let mut blocker = Actor {
            id: 1,
            team: 1,
            connected: true,
            ..Actor::default()
        };
        let destination = portals[0].landing;
        blocker.spawn(
            if occupied {
                destination
            } else {
                destination + Point::new(80, 0, 0)
            },
            0,
        );
        frame.players = vec![runner, blocker];
        let mut host = Replicator::default();
        let mut peer = Peer::new(Some(0));
        let mut client = Client::new(Some(0));
        let mut controls = Controls::new(None);
        let mut combat = Combat::default();
        host.begin_tick(&frame);
        for packet in host.try_packets(&mut peer)? {
            client.receive(&packet)?;
        }
        let initial = client.latest().unwrap();
        assert!(!initial.players[1].visible);
        controls.focus(initial, &initial.players[0], dt);
        for step in 1..=SNAPSHOT_INTERVAL {
            let cmd = Command {
                mx: i8::from(step == 1),
                aim: start + Point::new(240, 0, combat::HEIGHT / 2),
                ..Command::default()
            };
            let tick = frame.tick + 1;
            peer.accept(&client.command(tick, cmd), frame.tick)?;
            let predicted = client.view(f64::from(tick)).unwrap();
            controls.focus(&predicted, &predicted.players[0], dt);
            assert!((entry.min.x..=entry.max.x).contains(&predicted.players[0].pos.x));
            frame.tick = tick;
            combat.step(&mut frame, &[peer.command(tick), Command::default()]);
            host.begin_tick(&frame);
        }
        let pending = client.view(f64::from(frame.tick)).unwrap();
        let waiting = render(&pending, &controls)?;
        for packet in host.try_packets(&mut peer)? {
            client.receive(&packet)?;
        }
        let settled = client.view(f64::from(frame.tick)).unwrap();
        controls.focus(&settled, &settled.players[0], dt);
        let landing = render(&settled, &controls)?;
        let (mut reference, _) = perspective(&frame, 0);
        assert!(
            landing == render(&reference, &controls)?,
            "incorrect confirmed scene"
        );
        reference.players[0].visible = false;
        let backdrop = render(&reference, &controls)?;
        let [x, y] = controls.camera.project(combat::aim_at(&settled.players[0]));
        let visible = landing
            .enumerate_pixels()
            .filter(|(u, v, color)| {
                (*u as f32 - x).abs() < 42.
                    && (*v as f32 - y).abs() < 42.
                    && **color != *backdrop.get_pixel(*u, *v)
            })
            .count();
        assert!(visible > 200, "local actor missing at {x}, {y}");
        if let Some(dir) = &output {
            let case = if occupied { "occupied" } else { "free" };
            waiting.save(dir.join(format!("{case}-waiting.png")))?;
            landing.save(dir.join(format!("{case}-landing.png")))?;
        }
        views.push((waiting, landing));
    }
    assert!(
        views[0].0 == views[1].0,
        "unconfirmed frames disclosed occupancy"
    );
    assert!(
        views[0].1 != views[1].1,
        "both clients landed at the same exit"
    );
    Ok(())
}
