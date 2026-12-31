use super::*;
use bulanci_core::arena::{Actor, Mode, Phase, Point, Projectile, Weapon, HZ, MAX_PLAYERS, SOLO};
use KeyCode::*;

fn match_frame(seats: usize) -> Frame {
    let players = (0..seats)
        .map(|id| {
            let pos = Point::new(340 + (id % 10) as i32 * 86, 450 + (id / 10) as i32 * 70, 0);
            let mut player = Actor {
                id: id as u8,
                name: format!("P{id}"),
                connected: true,
                team: (id % 2) as u8,
                ..Default::default()
            };
            player.spawn(pos, 0);
            player
        })
        .collect();
    Frame {
        mode: Mode::Tdm,
        players,
        phase: Phase::Live,
        ..Default::default()
    }
}

fn elimination(killer: u8, victim: u8) -> Event {
    Event::Kill {
        killer,
        victim,
        weapon: Weapon::Sniper,
    }
}

fn subject(o: &Observer) -> Option<u8> {
    o.director.subject(o.frame()?).map(|p| p.id)
}

fn tick(o: &Observer) -> u32 {
    o.frame().unwrap().tick
}

#[test]
fn dismiss_reveals_a_clean_feed_then_closes_panels_and_returns_to_live() {
    let mut o = Observer::default();
    let mut f = match_frame(2);
    o.push(&f);
    o.key(Space, true);
    o.key(KeyV, true);
    f.tick = HZ;
    o.push(&f);
    assert!(!o.exit_hit(768, 29));
    assert!(o.dismiss());
    assert!(o.exit_hit(768, 29));
    assert!(!o.exit_hit(737, 29));
    o.click(708, 29);
    assert!(o.panel == Panel::Help);
    assert!(o.dismiss());
    assert!(o.reviewing());
    assert_eq!(tick(&o), 0);
    assert!(o.dismiss());
    assert!(!o.reviewing());
    assert_eq!(tick(&o), HZ);
    assert!(!o.dismiss());
}

#[test]
fn slow_motion_interpolates_network_samples_without_crossing_visibility_or_spawn_boundaries() {
    let mut o = Observer::default();
    let mut left = match_frame(4);
    left.tick = 20;
    left.ordnance.push(Projectile {
        id: 3,
        pos: Point::new(0, 0, 45),
        ..Projectile::default()
    });
    o.push(&left);
    let mut right = left.clone();
    right.tick += 3;
    right.ordnance[0].pos.x = 120;
    for p in &mut right.players {
        p.pos.x += 60;
        p.aim.x += 30;
    }
    right.players[1].visible = false;
    right.players[2].spawned = right.tick;
    right.players[3].hp = 0;
    right.events.push(elimination(0, 3));
    o.push(&right);
    o.key(KeyR, true);
    o.update(Duration::from_millis(50));
    let view = o.frame().unwrap();
    assert_eq!(view.players[0].pos.x, left.players[0].pos.x + 30);
    assert_eq!(view.players[0].aim.x, left.players[0].aim.x + 15);
    assert_eq!(view.ordnance[0].pos.x, 60);
    assert_eq!(view.players[1..], left.players[1..]);
    assert!(view.events.is_empty());
    o.key(Space, true);
    o.update(Duration::from_secs(3));
    assert_eq!(o.frame().unwrap().ordnance[0].pos.x, 60);
    o.key(Period, true);
    assert_eq!(o.frame(), Some(&right));
    o.key(Comma, true);
    assert_eq!(o.frame(), Some(&left));
}

fn settle(o: &mut Observer) {
    for _ in 0..15 {
        o.update(Duration::from_millis(100));
    }
}

#[test]
fn rewinding_preserves_the_pinned_frame_as_live_packets_expire_and_replace_it() {
    let mut o = Observer::default();
    let mut f = match_frame(2);
    for now in [10, 52, 69, 76] {
        f.tick = now;
        f.players[0].hp = now as i16;
        o.push(&f);
    }
    o.key(Comma, true);
    assert_eq!(tick(&o), 69);
    o.key(Period, true);
    assert_eq!(tick(&o), 76);
    f.players[0].hp = 12;
    o.push(&f);
    f.tick += 21 * HZ;
    o.push(&f);
    o.update(Duration::from_secs(8));
    assert_eq!(o.frame().unwrap().players[0].hp, 76);
    o.click(184, 566);
    assert_eq!(tick(&o), 10);
    o.drag(372, 566);
    assert_eq!(tick(&o), 10);
    o.drag(900, 600);
    o.release();
    assert_eq!(tick(&o), 76);
    o.drag(184, 566);
    assert_eq!(tick(&o), 76);
    o.key(End, true);
    assert_eq!(o.frame().unwrap(), &f);
    o.key(Home, true);
    assert_eq!(o.frame().unwrap(), &f);
}

#[test]
fn manual_frame_and_speed_controls_do_not_depend_on_the_render_rate() {
    let mut a = Observer::default();
    let mut b = Observer::default();
    let mut f = match_frame(2);
    for now in 0..=8 * HZ {
        f.tick = now;
        a.push(&f);
        b.push(&f);
    }
    for o in [&mut a, &mut b] {
        o.key(ArrowLeft, true);
        assert!(o.timeline.paused());
        assert_eq!(tick(o), 5 * HZ);
        o.key(BracketLeft, true);
        o.key(Space, true);
    }
    a.update(Duration::from_secs(1));
    for _ in 0..1000 {
        b.update(Duration::from_millis(1));
    }
    assert_eq!(tick(&a), 5 * HZ + HZ / 2);
    assert_eq!(tick(&a), tick(&b));
    a.key(BracketRight, true);
    a.key(BracketRight, true);
    a.update(Duration::from_secs(1));
    assert_eq!(tick(&a), 7 * HZ + HZ / 2);
    a.update(Duration::from_secs(1));
    assert_eq!(tick(&a), 8 * HZ);
    assert_eq!(a.timeline.rate(), None);
}

#[test]
fn pre_roll_never_uses_a_future_target_that_is_currently_unseen() {
    let mut o = Observer::default();
    let mut f = match_frame(3);
    f.tick = 5;
    f.players[1].visible = false;
    o.push(&f);
    f.tick += HZ;
    f.players[1].visible = true;
    o.push(&f);
    f.tick += 2 * HZ;
    f.players[1].visible = false;
    f.players[2].hp = 0;
    f.events.push(elimination(1, 2));
    o.push(&f);
    assert!(o.death_cam(2));
    o.update(Duration::ZERO);
    assert_eq!(subject(&o), Some(2));
    o.update(Duration::from_secs(2));
    assert_eq!(subject(&o), Some(1));
    o.update(Duration::from_secs(4));
    assert_eq!(subject(&o), Some(2));
}

#[test]
fn controls_before_the_first_snapshot_do_not_pin_empty_history() {
    let mut o = Observer::default();
    o.key(Space, true);
    o.click(185, 566);
    o.key(KeyR, true);
    let f = match_frame(2);
    o.push(&f);
    assert_eq!(o.frame(), Some(&f));
    assert_eq!(o.timeline.rate(), None);
}

#[test]
fn a_replayed_kill_includes_both_players_and_returns_to_the_previous_view() {
    let mut o = Observer::default();
    let mut f = match_frame(3);
    for now in 0..=4 * HZ {
        f.tick = now;
        f.events.clear();
        if now == 4 * HZ {
            f.events.extend([elimination(2, 1), elimination(2, 0)]);
            f.players[1].hp = 0;
        }
        o.push(&f);
    }
    o.key(Digit3, true);
    o.update(Duration::ZERO);
    assert!(o.death_cam(1));
    assert!(!o.death_cam(0));
    o.update(Duration::ZERO);
    assert_eq!(tick(&o), HZ);
    assert_eq!(subject(&o), Some(2));
    for player in [1, 2] {
        let [x, y] = o.camera().project(f.players[player].pos);
        assert!((120.0..680.).contains(&x) && (100.0..500.).contains(&y));
    }
    f.tick += 3 * HZ;
    f.events.clear();
    o.push(&f);
    o.update(Duration::from_secs(6));
    assert_eq!(tick(&o), 4 * HZ);
    o.update(Duration::from_secs(1));
    assert_eq!(o.frame().unwrap(), &f);
    assert_eq!(o.director.view(), View::Overview);
    assert_eq!(o.timeline.rate(), None);
}

#[test]
fn jumping_to_events_handles_same_tick_replacement_and_tactical_objectives() {
    let mut o = Observer::default();
    let mut f = match_frame(3);
    f.tick = 60;
    f.events.push(elimination(2, 1));
    o.push(&f);
    f.events[0] = elimination(1, 2);
    o.push(&f);
    f.tick = 250;
    f.events[0] = Event::Objective(ObjectiveEvent::Captured { player: 0 });
    o.push(&f);
    assert_eq!(o.timeline.cues().len(), 2);
    o.key(KeyR, true);
    assert_eq!(o.timeline.highlight().unwrap().subject, 0);
    o.key(KeyJ, true);
    assert_eq!(o.timeline.highlight().unwrap().subject, 1);
    o.key(KeyK, true);
    assert_eq!(o.timeline.highlight().unwrap().subject, 0);
    f.map = 1;
    f.events.clear();
    o.push(&f);
    assert_eq!(o.frame().unwrap(), &f);
    assert!(o.timeline.cues().is_empty());
    assert_eq!(o.timeline.rate(), None);
}

#[test]
fn cycling_and_death_camera_never_reveal_hidden_players() {
    let mut f = match_frame(5);
    f.players[0].visible = false;
    f.players[1].hp = 0;
    f.players[3].connected = false;
    let mut o = Observer::default();
    o.push(&f);
    o.key(KeyE, true);
    assert_eq!(subject(&o), Some(2));
    o.key(KeyQ, true);
    assert_eq!(subject(&o), Some(4));
    o.key(KeyE, true);
    assert_eq!(subject(&o), Some(2));
    for owner in [0, 1, SOLO] {
        f.tick += 1;
        f.events = vec![elimination(owner, 1)];
        o.push(&f);
        assert!(!o.death_cam(1));
    }
    f.players[2].visible = false;
    f.tick += 1;
    o.push(&f);
    o.update(Duration::ZERO);
    assert_eq!(subject(&o), Some(4));
}

#[test]
fn full_battle_royale_ranking_pages_cover_every_live_seat() {
    let mut o = Observer::default();
    let mut f = match_frame(MAX_PLAYERS);
    f.mode = Mode::BattleRoyale;
    f.map = 1;
    for p in &mut f.players {
        p.team = SOLO;
        p.score = i32::from(p.id);
    }
    f.players[99].hp = 0;
    o.push(&f);
    o.key(Tab, true);
    o.click(210, 160);
    assert_eq!(subject(&o), Some(98));
    assert!(o.panel == Panel::None);
    o.key(Tab, true);
    o.wheel(1.);
    assert_eq!(o.page, 4);
    o.click(540, 410);
    assert_eq!(subject(&o), Some(0));
    o.key(Tab, true);
    o.key(PageUp, true);
    o.click(540, 440);
    assert_eq!(subject(&o), Some(0));
    assert!(o.panel == Panel::Scores);
    o.key(PageDown, true);
    assert_eq!(o.page, 0);
}

#[test]
fn free_camera_drag_respects_rotation_and_key_release_while_paused() {
    let mut o = Observer::default();
    let mut f = match_frame(2);
    f.players[0].pos = Point::new(700, 580, 0);
    o.push(&f);
    o.key(KeyE, true);
    o.update(Duration::ZERO);
    o.key(Space, true);
    o.key(KeyX, true);
    o.update(Duration::from_millis(100));
    o.key(KeyX, false);
    settle(&mut o);
    let anchor = o.camera().unproject([247., 342.], o.camera().center[2]);
    o.click(247, 342);
    o.drag(306, 268);
    o.release();
    o.update(Duration::from_millis(33));
    let camera = o.camera();
    let [x, y] = camera.project_f32([anchor[0], anchor[1], camera.center[2]]);
    assert!((x - 306.).abs() < 0.1 && (y - 268.).abs() < 0.1);
    assert_eq!(o.director.view(), View::Free);
    o.key(KeyW, true);
    o.update(Duration::from_millis(100));
    o.key(KeyW, false);
    let stopped = o.camera().center;
    assert_ne!(camera.center, stopped);
    o.update(Duration::from_secs(3));
    assert_eq!(o.camera().center, stopped);
}

#[test]
fn overview_fits_entire_map_and_clicking_a_target_allows_macro_and_grenade_views() {
    let mut o = Observer::default();
    let mut f = match_frame(2);
    f.players[1].pos = Point::new(1280, 920, 0);
    o.push(&f);
    o.key(Digit3, true);
    o.update(Duration::ZERO);
    let camera = o.camera();
    for p in [
        Point::default(),
        Point::new(f.map().width, f.map().height, 0),
    ] {
        let [x, y] = camera.project(p);
        assert!((12.0..788.0).contains(&x) && (65.0..535.0).contains(&y));
    }
    let [x, y] = camera.project(f.players[1].pos);
    o.click(x.round() as i32, y.round() as i32);
    o.release();
    assert_eq!(subject(&o), Some(1));
    settle(&mut o);
    let medium = o.camera().zoom;
    o.key(Digit5, true);
    settle(&mut o);
    assert!(o.camera().zoom > medium * 1.6);
    o.wheel(-1.);
    settle(&mut o);
    assert!(o.camera().zoom < medium * 2.);
    f.ordnance.push(Projectile {
        id: 6,
        owner: 1,
        weapon: Weapon::Smoke,
        pos: Point::new(250, 300, 30),
        ..Default::default()
    });
    f.tick += 1;
    o.push(&f);
    o.key(KeyG, true);
    settle(&mut o);
    assert_eq!(o.director.label(), "Grenade cam");
    assert!((o.camera().center[0] - 250.).abs() < 0.1);
    f.ordnance.clear();
    f.tick += 1;
    o.push(&f);
    settle(&mut o);
    assert_eq!(o.director.label(), "Macro");
    assert_eq!(subject(&o), Some(1));
    assert!((o.camera().center[0] - 1280.).abs() < 15.);
}

#[test]
fn review_uses_pinned_audio_and_visual_snapshot_even_when_live_is_corrected() {
    use bulanci_core::arena::net::SoundKind;
    let mut observer = Observer::default();
    let mut frame = match_frame(2);
    let sound = Sound {
        tick: 12,
        kind: SoundKind::Dash,
        bearing: 2,
        strength: 14,
    };
    for tick in [3, 6, 9, 12] {
        frame.tick = tick;
        if tick == 12 {
            observer.push_with_sound(&frame, &[sound]);
        } else {
            observer.push(&frame);
        }
    }
    observer.key(Space, true);
    assert!(observer.review_paused());
    frame.players[0].visible = false;
    observer.push(&frame);
    frame.tick = 15;
    observer.push(&frame);
    let recorded: Vec<_> = observer.review_frames(6, 15).collect();
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[0].0.tick, 9);
    assert!(recorded[0].1.is_empty());
    assert_eq!(recorded[1].0.tick, 12);
    assert!(recorded[1].0.players[0].visible);
    assert_eq!(recorded[1].1, &[sound]);
    assert!(observer.review_frames(12, 9).next().is_none());
    observer.dismiss();
    assert!(!observer.review_paused());
    let latest = observer.review_frames(9, 12).next().unwrap();
    assert!(latest.1.is_empty());
    assert!(!latest.0.players[0].visible);
}

#[test]
fn recording_requests_absolute_seeks_outside_short_replay_history() {
    let mut o = Observer::default();
    let mut frame = match_frame(2);
    frame.tick = 1740;
    o.set_recording(6000);
    o.push(&frame);
    o.click(372, 566);
    assert_eq!(o.take_seek(), Some(3000));
    o.drag(800, 566);
    assert_eq!(o.take_seek(), Some(6000));
    o.release();
    o.key(ArrowLeft, true);
    assert_eq!(o.take_seek(), Some(1740 - 3 * HZ));
    o.click(754, 566);
    assert_eq!(o.take_seek(), Some(0));
    frame.tick = 0;
    o.push(&frame);
    o.key(End, true);
    assert_eq!(o.take_seek(), Some(6000));
    assert_eq!(o.take_seek(), None);
}

#[test]
fn macro_clicks_target_the_drawn_body_at_every_pitch() {
    let frame = match_frame(2);
    for mode in [Digit2, Digit5] {
        let mut observer = Observer::default();
        observer.push(&frame);
        observer.key(mode, true);
        settle(&mut observer);
        let camera = observer.camera();
        assert_eq!(subject(&observer), Some(0));
        let [x, y] = camera.project(frame.players[1].pos);
        observer.click(x.round() as i32, (y - 38. * camera.zoom).round() as i32);
        assert_eq!(subject(&observer), Some(1));
    }
}

#[test]
fn cycling_a_manual_view_preserves_the_lens_and_orbit() {
    for mode in [Digit2, Digit5] {
        let mut observer = Observer::default();
        let mut frame = match_frame(3);
        frame.tick = HZ;
        observer.push(&frame);
        observer.key(mode, true);
        observer.wheel(-2.);
        observer.key(KeyX, true);
        observer.update(Duration::from_millis(100));
        observer.key(KeyX, false);
        settle(&mut observer);
        let prior = observer.camera();
        for key in [KeyE, KeyE, KeyQ] {
            let first = subject(&observer);
            observer.key(key, true);
            settle(&mut observer);
            assert_ne!(first, subject(&observer));
            let view = observer.camera();
            assert!((view.zoom - prior.zoom).abs() < 0.001);
            assert!((view.yaw - prior.yaw).abs() < 0.001);
        }
    }
}

#[test]
fn tight_cameras_avoid_empty_ground_without_hiding_a_subject_near_the_edge() {
    let mut f = match_frame(1);
    let pos = Point::new(197, 81, 0);
    f.players[0].spawn(pos, 0);
    let mut o = Observer::default();
    o.push(&f);
    o.key(Digit5, true);
    o.update(Duration::ZERO);
    let cam = o.camera();
    let top = cam.unproject([400., 0.], 0.);
    assert!(top[1] > -24., "camera points past the wall: {top:?}");
    let [x, y] = cam.project(pos);
    assert!((140.0..660.).contains(&x) && (180.0..460.).contains(&y));
    f.players[0].spawn(Point::new(35, 35, 0), 0);
    f.tick = HZ * 2;
    o.push(&f);
    o.key(KeyX, true);
    for _ in 0..50 {
        o.update(Duration::from_millis(80));
        let [x, y] = o.camera().project(f.players[0].pos);
        assert!(
            (114.0..686.).contains(&x) && (168.0..480.).contains(&y),
            "{x},{y}"
        );
    }
}

#[test]
fn full_tape_pause_speed_scrub_and_step_survive_the_history_reset() {
    let mut observer = Observer::default();
    let mut f = match_frame(2);
    f.tick = 600;
    observer.set_recording(1200);
    observer.push(&f);
    observer.key(Digit5, true);
    observer.update(Duration::ZERO);
    let subject_before = subject(&observer);
    assert_eq!(observer.playback_speed(), 4);
    observer.key(BracketLeft, true);
    assert_eq!(observer.playback_speed(), 2);
    observer.key(Space, true);
    assert_eq!(observer.playback_speed(), 0);
    assert!(!observer.reviewing());
    observer.key(Period, true);
    observer.key(Period, true);
    assert_eq!(observer.take_seek(), Some(602));
    observer.click(278, 566);
    assert_eq!(observer.take_seek(), Some(300));
    observer.reset_timeline();
    assert!(observer.frame().is_none());
    f.tick = 300;
    observer.push(&f);
    observer.update(Duration::ZERO);
    assert_eq!(subject(&observer), subject_before);
    assert_eq!(observer.director.view(), View::Macro);
    assert_eq!(observer.playback_speed(), 0);
    observer.drag(466, 566);
    assert_eq!(observer.take_seek(), Some(900));
    observer.release();
    observer.key(Space, true);
    assert_eq!(observer.playback_speed(), 2);
    observer.key(Comma, true);
    assert_eq!(observer.take_seek(), Some(299));
    assert_eq!(observer.playback_speed(), 0);
    f.tick = 1200;
    observer.push(&f);
    assert!(observer.at_end());
    observer.click(30, 566);
    assert_eq!(observer.take_seek(), Some(0));
    observer.reset_timeline();
    f.tick = 0;
    observer.push(&f);
    assert_eq!(observer.playback_speed(), 2);
}

#[test]
fn replay_freezes_the_underlying_tape_and_absolute_seek_restores_the_original_camera() {
    let mut o = Observer::default();
    let mut f = match_frame(3);
    o.set_recording(600);
    o.push(&f);
    o.key(Digit3, true);
    o.key(BracketRight, true);
    f.tick = 4 * HZ;
    f.events.push(elimination(2, 1));
    o.push(&f);
    o.update(Duration::ZERO);
    assert_eq!(o.playback_speed(), 8);
    o.key(KeyR, true);
    assert_eq!(o.playback_speed(), 0);
    o.key(BracketRight, true);
    assert_eq!(o.timeline.rate(), Some(1.));
    o.key(Space, true);
    assert!(o.review_paused());
    o.key(Home, true);
    assert_eq!(o.take_seek(), Some(0));
    assert!(!o.reviewing());
    assert_eq!(o.director.view(), View::Overview);
    assert_eq!(o.playback_speed(), 8);
    assert!(!o.review_paused());
}

#[test]
fn director_cuts_away_from_an_empty_shot_after_the_elimination() {
    let mut o = Observer::default();
    let mut f = match_frame(2);
    f.players[1].spawn(Point::new(1620, 1040, 0), 0);
    o.push(&f);
    o.update(Duration::ZERO);
    let victim = subject(&o).unwrap();
    let winner = 1 - victim;
    f.players[victim as usize].hp = 0;
    for tick in 1..HZ {
        f.tick = tick;
        f.events.clear();
        if tick == 1 {
            f.events.push(elimination(winner, victim));
        }
        o.push(&f);
        o.update(Duration::from_secs_f64(1. / HZ as f64));
    }
    assert_eq!(subject(&o), Some(winner));
    let [x, y] = o.camera().project(f.players[winner as usize].pos);
    assert!((90.0..710.).contains(&x) && (110.0..480.).contains(&y));
}

#[test]
fn free_camera_before_the_first_feed_begins_at_the_arena_center() {
    for map in 0..bulanci_core::arena::map::MAP_COUNT {
        let mut o = Observer::default();
        o.key(Digit4, true);
        o.update(Duration::from_millis(100));
        let f = Frame {
            map,
            ..match_frame(4)
        };
        o.push(&f);
        o.update(Duration::ZERO);
        let [x, y] = o
            .camera()
            .project(Point::new(f.map().width / 2, f.map().height / 2, 0));
        assert!((390.0..410.).contains(&x) && (220.0..380.).contains(&y));
    }
}

#[test]
fn decisive_objectives_interrupt_a_distant_kill_shot_but_leave_manual_cameras_alone() {
    for event in [
        ObjectiveEvent::Captured { player: 2 },
        ObjectiveEvent::Planted { player: 2, site: 1 },
        ObjectiveEvent::Defused { player: 2 },
    ] {
        let mut o = Observer::default();
        let mut f = match_frame(4);
        f.mode = if matches!(event, ObjectiveEvent::Captured { .. }) {
            Mode::Ctf
        } else {
            Mode::Competitive
        };
        f.players[2].pos = Point::new(675, 450, 0);
        f.players[1].hp = 0;
        f.tick = HZ;
        f.events.push(elimination(0, 1));
        o.push(&f);
        o.update(Duration::ZERO);
        assert_eq!(subject(&o), Some(0));
        f.tick += HZ / 2;
        f.events = vec![Event::Objective(event), elimination(0, 3)];
        o.push(&f);
        o.update(Duration::from_millis(8));
        assert_eq!(subject(&o), Some(2));
        let [x, y] = o.camera().project(f.players[2].pos);
        assert!((120.0..680.).contains(&x) && (100.0..460.).contains(&y));
        o.director.focus(0);
        f.tick += 1;
        o.push(&f);
        o.update(Duration::from_millis(8));
        assert_eq!(subject(&o), Some(0));
    }
}

#[test]
fn a_delayed_broadcast_keeps_its_label_when_the_feed_changes_map() {
    let mut o = Observer::default();
    let mut f = match_frame(2);
    o.set_delay(3);
    o.push(&f);
    f.map = 1;
    o.push(&f);
    assert_eq!(o.delay, 3);
    o.set_delay(0);
    assert_eq!(o.delay, 0);
}

#[test]
fn saved_highlights_survive_rewinds_and_clicks_rebuild_their_preroll() {
    let mut o = Observer::default();
    let mut f = match_frame(4);
    let total = 80 * HZ;
    o.set_recording(total);
    f.tick = 20 * HZ;
    f.events = vec![elimination(2, 1)];
    o.index_recording(&f);
    f.tick = 60 * HZ;
    f.events = vec![
        Event::Objective(ObjectiveEvent::Captured { player: 3 }),
        elimination(2, 1),
    ];
    o.index_recording(&f);
    f.tick = total;
    f.events.clear();
    o.push(&f);
    assert!(o.timeline.cues().is_empty());
    assert_eq!(o.highlights.bar.len(), 2);
    o.key(KeyJ, true);
    assert_eq!(o.take_seek(), Some(61 * HZ));
    o.reset_timeline();
    for tick in 55 * HZ..=61 * HZ {
        f.tick = tick;
        f.events.clear();
        if tick == 60 * HZ {
            f.events = vec![
                Event::Objective(ObjectiveEvent::Captured { player: 3 }),
                elimination(2, 1),
            ];
        }
        o.push(&f);
    }
    o.update(Duration::ZERO);
    assert_eq!(o.playback_speed(), 0);
    assert_eq!(tick(&o), 57 * HZ);
    assert_eq!(subject(&o), Some(3));
    o.click(278, 556);
    assert_eq!(o.take_seek(), Some(21 * HZ));
    o.reset_timeline();
    for tick in 15 * HZ..=21 * HZ {
        f.tick = tick;
        f.events.clear();
        if tick == 20 * HZ {
            f.events.push(elimination(2, 1));
        }
        o.push(&f);
    }
    o.update(Duration::ZERO);
    assert_eq!(tick(&o), 17 * HZ);
    assert_eq!(subject(&o), Some(2));
    o.key(KeyK, true);
    assert_eq!(o.take_seek(), Some(61 * HZ));
    o.key(Home, true);
    assert!(o.highlights.pending.is_none());
    assert_eq!(o.take_seek(), Some(0));
    assert_eq!(o.highlights.bar.len(), 2);
}

#[test]
fn tactical_map_focus_selects_the_tapped_floor_of_stacked_players() {
    let mut f = match_frame(3);
    f.map = bulanci_core::arena::map_id("castle").unwrap();
    for (i, p) in f.players.iter_mut().enumerate() {
        p.spawn(Point::new(1456, 1200, 64 * i as i32), 0);
    }
    let mut o = Observer::default();
    o.push(&f);
    o.update(Duration::ZERO);
    let at = (282, 293);
    for (y, id) in [(183, 0), (227, 1), (270, 2)] {
        assert!(o.click(75, 72));
        assert!(o.panel == Panel::Tactics);
        o.click(661, y);
        o.click(at.0, at.1);
        assert!(o.panel == Panel::None);
        assert_eq!(o.director.view(), View::Follow);
        assert_eq!(subject(&o), Some(id));
    }
    f.tick += 1;
    f.players[2].visible = false;
    o.push(&f);
    o.update(Duration::ZERO);
    o.key(KeyM, true);
    o.click(661, 270);
    o.click(at.0, at.1);
    assert_eq!(o.director.view(), View::Free);
    assert_eq!(o.camera().center[2], 144.);
    assert_ne!(subject(&o), Some(2));
}

#[test]
fn tactical_controls_change_floor_jump_to_objectives_and_do_not_seek() {
    let mut f = match_frame(4);
    f.mode = Mode::Competitive;
    f.map = bulanci_core::arena::map_id("castle").unwrap();
    let mut o = Observer::default();
    o.push(&f);
    o.update(Duration::ZERO);
    assert!(o.key(Digit3, true));
    assert!(o.key(KeyM, true));
    o.wheel(-1.);
    o.key(ArrowDown, true);
    o.click(282, 293);
    assert_eq!(o.director.view(), View::Free);
    assert_eq!(o.camera().center[2], 80.);
    assert!(o.key(KeyM, true));
    o.click(608, 382);
    let target = f.map().sites[0];
    assert_eq!(
        o.camera().center,
        [target.x as f32, target.y as f32, target.z as f32 + 16.]
    );
    let zoom = o.camera().zoom;
    o.click(210, 69);
    o.update(Duration::from_secs(1));
    assert!(o.camera().zoom > zoom);
    o.key(KeyM, true);
    assert!(o.dismiss());
    assert!(o.panel == Panel::None);
    assert!(!o.reviewing());
}

#[test]
fn overhead_cutaway_uses_the_selected_deck_or_the_visible_player_until_panning() {
    let mut frame = match_frame(2);
    frame.map = bulanci_core::arena::map_id("castle").unwrap();
    let mut o = Observer::default();
    o.push(&frame);
    o.key(Digit3, true);
    o.update(Duration::ZERO);
    assert_eq!(o.director.cutaway(&frame), None);
    for (y, z) in [(183, 0), (227, 64), (270, 128)] {
        o.key(KeyM, true);
        o.click(661, y);
        o.click(282, 293);
        o.update(Duration::ZERO);
        let point = o.director.cutaway(&frame).unwrap();
        assert_eq!(point.z, z);
        assert!(frame.map().fits(point));
        let above = point + Point::new(0, 0, 320);
        assert_eq!(
            frame.map().clear(point + Point::new(0, 0, 16), above),
            z == 128
        );
    }
    o.director.pan(16, 0);
    assert_eq!(o.director.cutaway(&frame), None);
    o.director.focus(1);
    assert_eq!(o.director.cutaway(&frame), Some(frame.players[1].pos));
    frame.players[1].visible = false;
    assert_eq!(o.director.cutaway(&frame), None);
}

#[test]
fn browser_keeps_simultaneous_events_and_seeks_to_future_recorded_rounds() {
    use bulanci_core::arena::rules::ObjectiveEvent;
    let mut observer = Observer::default();
    let mut f = match_frame(5);
    f.mode = Mode::Competitive;
    observer.set_recording(120 * HZ);
    observer.push(&f);
    f.tick = 42 * HZ;
    f.round = 2;
    f.events = vec![
        elimination(1, 2),
        elimination(3, 4),
        Event::Objective(ObjectiveEvent::Planted { player: 1, site: 0 }),
    ];
    observer.scan(&f);
    observer.scan(&f);
    f.tick = 61 * HZ;
    f.events = vec![Event::Objective(ObjectiveEvent::RoundStarted { round: 3 })];
    observer.scan(&f);
    assert_eq!(tick(&observer), 0);
    observer.click(276, 71);
    assert!(observer.browsing());
    observer.key(ArrowRight, true);
    observer.key(End, true);
    observer.key(Enter, true);
    assert!(!observer.browsing());
    assert_eq!(observer.take_seek(), Some(43 * HZ));
    assert_eq!(observer.highlights.pending.unwrap().1.subject, 3);
    observer.key(KeyB, true);
    observer.click(395, 158);
    observer.key(Enter, true);
    assert_eq!(observer.take_seek(), Some(62 * HZ));
    assert!(matches!(
        observer.highlights.pending.unwrap().1.event,
        Event::Objective(ObjectiveEvent::RoundStarted { round: 3 })
    ));
}

#[test]
fn browser_commits_the_same_touch_row_only_and_preserves_filters_by_player() {
    let mut observer = Observer::default();
    let mut f = match_frame(5);
    for i in 1..=16 {
        f.tick = i * HZ;
        f.events = vec![elimination(if i == 1 { 3 } else { 0 }, 1)];
        observer.push(&f);
    }
    observer.key(KeyB, true);
    observer.key(Home, true);
    observer.click(251, 218);
    observer.drag(250, 398);
    observer.release_at(250, 218);
    assert!(observer.browsing());
    assert!(!observer.reviewing());
    observer.key(KeyP, true);
    observer.key(End, true);
    observer.key(Enter, true);
    observer.click(515, 219);
    observer.release_at(515, 219);
    let highlighted = observer.timeline.highlight().unwrap();
    assert_eq!(highlighted.subject, 3);
    assert_eq!(highlighted.tick, u64::from(HZ));
    assert!(!observer.browsing());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires a wgpu adapter"]
fn framing_leaves_room_for_the_entire_subject_between_round_awards_and_transport(
) -> anyhow::Result<()> {
    use crate::competition::{studio::Cast, world::Scene};
    use crate::gpu::Renderer;
    let cast = Cast::load()?;
    let big = crate::font::load_bitmap_font_from_bytes(
        include_bytes!("../../../../assets/fonts/bitmap/font_large.png"),
        include_bytes!("../../../../assets/fonts/bitmap/font_large.json"),
    )?;
    let font = Font(&big);
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let mut frame = match_frame(3);
    frame.mode = Mode::Competitive;
    frame.phase = Phase::RoundOver;
    frame.objectives.winner = Some(0);
    frame.players[0].round_mvp = true;
    for (actor, feet) in frame.players.iter_mut().zip([
        Point::new(197, 72, 0),
        Point::new(1720, 1480, 0),
        Point::new(1040, 750, 96),
    ]) {
        actor.spawn(feet, 0);
        actor.aim = feet + Point::new(105, 0, 15);
    }
    let mut observer = Observer::default();
    observer.push(&frame);
    observer.key(Digit2, true);
    observer.update(Duration::ZERO);
    let mut inspect = |observer: &Observer, label: &str| -> anyhow::Result<()> {
        let frame = observer.frame().unwrap();
        let id = subject(observer).unwrap();
        let camera = observer.camera();
        let mut compare = |visible: bool| -> anyhow::Result<_> {
            let mut active = frame.clone();
            active.players[id as usize].visible = visible;
            let mut canvas = Canvas::new();
            let mut scene = Scene::new(camera, &active);
            cast.scene(&mut scene, camera, &active, None);
            canvas.world = Some(scene);
            observer.draw(&mut canvas, &font);
            renderer.draw(&canvas)?;
            renderer.capture()
        };

        let bare = compare(false)?;
        let view = compare(true)?;
        if let Some(dir) = std::env::var_os("BULANCI_EFFECTS_CAPTURE_DIR") {
            view.save(std::path::PathBuf::from(dir).join(format!("camera_{label}.png")))?;
        }
        let mut pixels = 0;
        for (x, y, px) in view.enumerate_pixels() {
            let bg = bare.get_pixel(x, y);
            if px[0] > bg[0].saturating_add(32) || px[2] > bg[2].saturating_add(32) {
                pixels += 1;
                assert!((121..482).contains(&y), "{label}: actor at {x},{y}");
            }
        }
        assert!(
            pixels as f32 > 85. * camera.zoom.powi(2),
            "{label}: missing actor"
        );
        Ok(())
    };
    inspect(&observer, "award")?;
    observer.key(Digit5, true);
    settle(&mut observer);
    inspect(&observer, "macro")?;
    observer.wheel(4.);
    settle(&mut observer);
    inspect(&observer, "zoom")?;
    for (name, key) in [("edge", KeyE), ("span", KeyE), ("return", KeyQ)] {
        observer.key(key, true);
        observer.update(Duration::from_millis(16));
        inspect(&observer, name)?;
    }
    Ok(())
}
