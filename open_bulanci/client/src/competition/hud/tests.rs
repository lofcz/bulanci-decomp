use super::*;
use bulanci_core::arena::{Actor, Mode, Phase};
use KeyCode::*;

fn match_frame(seats: u8) -> Frame {
    let players = (0..seats)
        .map(|id| Actor {
            id,
            name: format!("P{id}"),
            connected: true,
            visible: true,
            team: id % 2,
            hp: 100,
            ..Default::default()
        })
        .collect();
    Frame {
        players,
        mode: Mode::Competitive,
        phase: Phase::Live,
        ..Default::default()
    }
}

fn key(hud: &mut Hud, f: &Frame, code: winit::keyboard::KeyCode) -> VoteCommand {
    let mut input = Input::default();
    input.key(code, true);
    hud.update(f, 0, &input)
}

#[test]
fn dismissing_an_overlay_never_casts_a_vote() {
    let mut hud = Hud::default();
    let f = match_frame(10);
    for panel in [Tab, KeyH, KeyB] {
        key(&mut hud, &f, panel);
        assert!(hud.dismiss());
        assert!(!hud.modal());
        assert_eq!(key(&mut hud, &f, Enter), VoteCommand::None);
        assert!(!hud.dismiss());
    }
}

#[test]
fn keyboard_proposals_skip_the_current_map_and_block_actions_only_while_open() {
    let mut hud = Hud::default();
    let f = match_frame(10);
    assert!(!hud.modal());
    assert_eq!(key(&mut hud, &f, KeyB), VoteCommand::None);
    assert!(hud.modal());
    key(&mut hud, &f, ArrowDown);
    assert_eq!(key(&mut hud, &f, Enter), VoteCommand::Map(2));
    assert!(!hud.modal());
    key(&mut hud, &f, KeyB);
    key(&mut hud, &f, KeyK);
    assert_eq!(key(&mut hud, &f, Enter), VoteCommand::Kick(2));
}

fn click(hud: &mut Hud, f: &Frame, x: f32, y: f32) -> VoteCommand {
    let mut input = Input::default();
    input.mouse = (x, y);
    input.button(true);
    input.mouse = (0., 0.);
    hud.update(f, 0, &input)
}

#[test]
fn single_tap_ballot_allows_yes_or_no_without_pausing_the_game() {
    use bulanci_core::arena::rules::Vote;
    let mut f = match_frame(10);
    f.objectives.vote = Vote::proposal(&f, 2, VoteCommand::Map(2));
    let mut hud = Hud::default();
    hud.observe(&f, 0);
    assert!(!hud.modal());
    assert_eq!(key(&mut hud, &f, KeyY), VoteCommand::Yes);
    assert!(!hud.modal());
    assert_eq!(key(&mut hud, &f, KeyN), VoteCommand::No);
    assert_eq!(click(&mut hud, &f, 300., 150.), VoteCommand::Yes);
    assert!(hud.modal());
    assert_eq!(hud.update(&f, 0, &Input::default()), VoteCommand::None);
    assert!(!hud.modal());
    assert_eq!(click(&mut hud, &f, 485., 150.), VoteCommand::No);
    let mut input = Input::default();
    input.key(KeyY, true);
    assert_eq!(hud.update(&f, 2, &input), VoteCommand::None);
    f.tick = f.objectives.vote.unwrap().expires_at;
    assert_eq!(hud.update(&f, 0, &input), VoteCommand::None);
    click(&mut hud, &f, 300., 150.);
    assert!(!hud.modal());
}

#[test]
fn ballot_filters_the_pack_without_activating_match_shortcuts_or_voting_on_blur() {
    let mut hud = Hud::default();
    let f = match_frame(4);
    let roofs = (0..bulanci_core::arena::map::Map::count())
        .find(|&id| bulanci_core::arena::content::info(id).slug == "rooftops")
        .unwrap();
    key(&mut hud, &f, KeyB);
    key(&mut hud, &f, KeyF);
    assert_eq!(hud.query(), Some(""));
    let mut input = Input::default();
    for code in [KeyB, KeyH, KeyK, KeyM, KeyF] {
        input.key(code, true);
    }
    input.text = "nad mestem".into();
    assert_eq!(hud.update(&f, 0, &input), VoteCommand::None);
    assert_eq!(hud.query(), Some("nad mestem"));
    assert_eq!(key(&mut hud, &f, Enter), VoteCommand::None);
    assert_eq!(hud.query(), None);
    assert_eq!(key(&mut hud, &f, Enter), VoteCommand::Map(roofs));
}

#[test]
fn ballot_text_queue_respects_the_current_map_and_keyboard_confirmation() {
    use crate::input::keyboard::ob_text_edit;
    let mut hud = Hud::default();
    let f = match_frame(4);
    key(&mut hud, &f, KeyB);
    click(&mut hud, &f, 340., 103.);
    ob_text_edit("insert", "#0");
    ob_text_edit("Enter", "");
    assert_eq!(hud.update(&f, 0, &Input::default()), VoteCommand::None);
    assert_eq!(key(&mut hud, &f, Enter), VoteCommand::None);
    assert!(hud.modal());
    key(&mut hud, &f, Slash);
    ob_text_edit("SelectAll", "");
    ob_text_edit("insert", "#3");
    ob_text_edit("Backspace", "");
    ob_text_edit("insert", "2");
    ob_text_edit("Enter", "");
    assert_eq!(hud.update(&f, 0, &Input::default()), VoteCommand::None);
    assert_eq!(hud.query(), None);
    assert_eq!(click(&mut hud, &f, 480., 473.), VoteCommand::Map(2));
}

#[test]
fn teammate_filter_ignores_enemies_and_bots_and_keeps_a_disconnected_target_vacant() {
    let mut hud = Hud::default();
    let mut f = match_frame(10);
    for id in 1..=4 {
        f.players[id].name = "Křemen".into();
    }
    f.players[2].bot = true;
    key(&mut hud, &f, KeyB);
    key(&mut hud, &f, KeyK);
    key(&mut hud, &f, KeyF);
    let mut input = Input::default();
    input.text = "kremen".into();
    hud.update(&f, 0, &input);
    assert!(hud.back());
    assert_eq!(hud.query(), None);
    assert!(hud.modal());
    f.players[4].connected = false;
    assert_eq!(key(&mut hud, &f, Enter), VoteCommand::None);
    f.players[4].connected = true;
    key(&mut hud, &f, ArrowDown);
    assert_eq!(key(&mut hud, &f, Enter), VoteCommand::Kick(4));
}

#[test]
fn disconnected_kick_target_never_retargets_other_teammates() {
    let mut h = Hud::default();
    let mut frame = match_frame(10);
    frame.players[2].bot = true;
    key(&mut h, &frame, KeyB);
    key(&mut h, &frame, KeyK);
    frame.players[4].connected = false;
    assert_eq!(key(&mut h, &frame, Enter), VoteCommand::None);
    assert!(h.modal());
    key(&mut h, &frame, KeyK);
    assert_eq!(key(&mut h, &frame, Enter), VoteCommand::Kick(6));
}

#[test]
fn vote_panels_navigate_a_hundred_players_and_obey_the_server_cooldowns() {
    use bulanci_core::arena::{rules::Cooldown, SOLO};
    let mut f = match_frame(100);
    f.mode = Mode::BattleRoyale;
    f.players.iter_mut().for_each(|p| p.team = SOLO);
    let mut h = Hud::default();
    key(&mut h, &f, KeyB);
    key(&mut h, &f, KeyK);
    key(&mut h, &f, PageUp);
    assert_eq!(key(&mut h, &f, Enter), VoteCommand::Kick(99));
    f.objectives
        .vote_locks
        .push(Cooldown::Player { id: 0, until: 20 });
    key(&mut h, &f, KeyB);
    assert_eq!(key(&mut h, &f, Enter), VoteCommand::None);
    f.tick = 20;
    assert_eq!(key(&mut h, &f, Enter), VoteCommand::Map(1));
}

#[test]
fn touch_voting_records_the_initial_press_and_honors_cancelled_contacts() {
    use crate::{gfx::Rect, input::TouchMode};
    use winit::event::TouchPhase::*;
    let mut h = Hud::default();
    let f = match_frame(4);
    let mut input = Input::default();
    let view = Rect::viewport(1600, 1200);
    input.set_touch_mode(TouchMode::Arena { team: true });
    input.touch(1, Started, (1200., 52.), view);
    input.touch(1, Cancelled, (1200., 52.), view);
    assert_eq!(h.update(&f, 0, &input), VoteCommand::None);
    assert!(!h.modal());
    input.reset();
    input.touch(2, Started, (1200., 52.), view);
    input.touch(2, Ended, (1200., 52.), view);
    assert_eq!(h.update(&f, 0, &input), VoteCommand::None);
    assert!(h.panel == Panel::Vote);
    input.reset();
    input.set_touch_mode(TouchMode::Pointer);
    input.touch(3, Started, (1050., 950.), view);
    input.touch(3, Ended, (1600., 1200.), view);
    assert_eq!(h.update(&f, 0, &input), VoteCommand::Map(1));
    assert!(h.modal());
    input.reset();
    h.update(&f, 0, &input);
    assert!(!h.modal());
}

#[test]
fn multiple_pellets_on_the_same_tick_preserve_the_kill_confirmation() {
    use bulanci_core::arena::Weapon;
    let mut h = Hud::default();
    let mut f = match_frame(10);
    f.events = vec![
        Event::Hit {
            player: 0,
            victim: 3,
            damage: 14,
        },
        Event::Kill {
            killer: 0,
            victim: 3,
            weapon: Weapon::Shotgun,
        },
        Event::Hit {
            player: 0,
            victim: 5,
            damage: 12,
        },
    ];
    h.observe(&f, 0);
    h.observe(&f, 0);
    assert_eq!(h.hit, Some((f.tick, 26, true)));
    assert_eq!(h.feed.len(), 1);
    f.tick += 5 * HZ;
    f.events.clear();
    h.observe(&f, 0);
    assert!(h.feed.is_empty());
}

#[test]
fn map_preview_selection_drives_the_vote_and_the_authoritative_map_change() {
    use bulanci_core::arena::{Command, Match, Pilot, Settings};
    let mut game = Match::new(Settings::new(Mode::Tdm), false).unwrap();
    game.assign(Pilot::human(0, "Blue")).unwrap();
    game.assign(Pilot::human(1, "Red")).unwrap();
    let mut h = Hud::default();
    let original = game.frame().map;
    key(&mut h, game.frame(), KeyB);
    let mut touch = Input::default();
    let rows = usize::from(bulanci_core::arena::map::MAP_COUNT) - 1;
    let row = h.ballot.row_height(rows);
    touch.mouse = (231., (ballot::START + row + row / 2) as f32);
    touch.button(true);
    touch.button(false);
    assert_eq!(h.update(game.frame(), 0, &touch), VoteCommand::None);
    let vote = key(&mut h, game.frame(), Enter);
    let expected = (0..bulanci_core::arena::map::MAP_COUNT)
        .filter(|id| *id != original)
        .nth(1)
        .unwrap();
    assert_eq!(vote, VoteCommand::Map(expected));
    game.set(
        0,
        Command {
            vote,
            ..Default::default()
        },
    )
    .unwrap();
    let proposal = game.step().unwrap();
    assert!(proposal.objectives.vote.is_some());
    let mut approve = Input::default();
    approve.key(KeyY, true);
    let vote = Hud::default().update(proposal, 1, &approve);
    assert_eq!(vote, VoteCommand::Yes);
    game.set(
        1,
        Command {
            vote,
            ..Default::default()
        },
    )
    .unwrap();
    let transition = game.step().unwrap();
    assert_eq!(transition.objectives.next_map, Some(expected));
    for _ in 0..4 * HZ {
        let frame = game.step().unwrap();
        h.observe(frame, 0);
        if frame.map == expected {
            break;
        }
    }
    assert_eq!(game.frame().map, expected);
    assert_eq!(game.frame().players[0].name, "Blue");
    assert!(!h.modal());
}

#[test]
fn round_and_match_results_distinguish_teams_players_and_map_changes() {
    use bulanci_core::arena::{map::Map, rules::EndReason};
    let mut f = match_frame(4);
    assert_eq!(outcome(&f), None);
    f.phase = Phase::RoundOver;
    f.objectives.winner = Some(1);
    f.objectives.reason = Some(EndReason::Defused);
    assert_eq!(
        outcome(&f).as_deref(),
        Some("Red wins the round   /   Bomb defused")
    );
    f.phase = Phase::Finished;
    f.objectives.winner = Some(0);
    f.objectives.reason = Some(EndReason::Detonated);
    assert_eq!(
        outcome(&f).as_deref(),
        Some("Blue wins the match   /   Bomb detonated")
    );
    f.mode = Mode::BattleRoyale;
    f.objectives.winner = Some(3);
    f.objectives.reason = Some(EndReason::Eliminated);
    assert_eq!(outcome(&f).as_deref(), Some("P3 wins"));
    f.objectives.winner = None;
    assert_eq!(outcome(&f).as_deref(), Some("Draw"));
    f.phase = Phase::RoundOver;
    f.objectives.next_map = Some(1);
    assert_eq!(
        outcome(&f),
        Some(format!("Next map   {}", Map::get(1).name))
    );
}

#[test]
fn following_a_living_ally_redirects_feedback_without_transferring_the_vote() {
    use bulanci_core::arena::rules::Vote;
    let mut f = match_frame(10);
    f.players[0].hp = 0;
    f.objectives.vote = Vote::proposal(&f, 2, VoteCommand::Map(2));
    f.events = vec![
        Event::Hit {
            player: 2,
            victim: 1,
            damage: 23,
        },
        Event::Hit {
            player: 3,
            victim: 2,
            damage: 8,
        },
    ];
    let mut hud = Hud::default();
    hud.follow(0, Some(2));
    hud.observe(&f, 0);
    assert_eq!(hud.pov(&f, 0), 2);
    assert_eq!(hud.hit, Some((f.tick, 23, false)));
    assert_eq!(hud.hurt, Some(f.tick));
    assert_eq!(key(&mut hud, &f, KeyY), VoteCommand::Yes);
    assert_eq!(click(&mut hud, &f, 483., 150.), VoteCommand::No);
    hud.follow(0, Some(4));
    assert_eq!(hud.pov(&f, 0), 4);
    assert_eq!(hud.pov(&f, 6), 6);
    assert_eq!(hud.hit, None);
    assert_eq!(hud.hurt, None);
    f.players[4].visible = false;
    assert_eq!(hud.pov(&f, 0), 0);
    hud.follow(0, Some(1));
    assert_eq!(hud.pov(&f, 0), 0);
    hud.follow(0, Some(2));
    f.players[0].hp = 100;
    assert_eq!(hud.pov(&f, 0), 0);
    hud.follow(0, None);
    assert_eq!(hud.pov(&f, 0), 0);
}

#[test]
fn carrier_drop_is_a_single_pulse_and_consumes_fire_until_release() {
    let mut hud = Hud::default();
    let mut f = match_frame(4);
    f.objectives.bomb.carrier = Some(0);
    assert!(hud.drop_button(&f, 0));
    let mut input = Input::default();
    input.mouse = (639., 65.);
    input.button(true);
    input.mouse = (170., 260.);
    assert_eq!(hud.update(&f, 0, &input), VoteCommand::None);
    assert!(hud.dropped() && hud.modal());
    f.objectives.bomb.carrier = None;
    input.reset();
    hud.update(&f, 0, &input);
    assert!(!hud.dropped() && hud.modal());
    input.button(false);
    hud.update(&f, 0, &input);
    assert!(!hud.dropped() && !hud.modal());
    f.objectives.bomb.carrier = Some(2);
    f.players[0].hp = 0;
    hud.follow(0, Some(2));
    click(&mut hud, &f, 639., 65.);
    assert!(!hud.dropped() && !hud.modal());
}

#[test]
fn touch_drop_accepts_a_stationary_tap_and_ignores_cancelled_or_covered_buttons() {
    use crate::{gfx::Rect, input::TouchMode};
    use winit::event::TouchPhase::*;
    let mut hud = Hud::default();
    let mut f = match_frame(4);
    f.objectives.bomb.carrier = Some(0);
    let viewport = Rect::viewport(1600, 1200);
    let mut input = Input::default();
    input.set_touch_mode(TouchMode::Arena { team: true });
    let tap = (1280., 130.);
    input.touch(1, Started, tap, viewport);
    input.touch(1, Cancelled, tap, viewport);
    hud.update(&f, 0, &input);
    assert!(!hud.dropped() && !hud.modal());
    input.reset();
    input.touch(2, Started, tap, viewport);
    input.touch(2, Ended, tap, viewport);
    hud.update(&f, 0, &input);
    assert!(hud.dropped() && hud.modal());
    input.reset();
    hud.update(&f, 0, &input);
    assert!(!hud.dropped() && !hud.modal());
    key(&mut hud, &f, Tab);
    click(&mut hud, &f, 640., 65.);
    assert!(!hud.dropped());
    f.phase = Phase::Warmup;
    click(&mut hud, &f, 640., 65.);
    assert!(!hud.dropped());
}

#[test]
fn marker_and_jump_taps_survive_render_frames_and_release_at_the_command_tick() {
    use super::super::controls::Controls;
    use bulanci_core::arena::{Point, Radio};
    let mut frame = match_frame(4);
    frame.players[0].spawn(Point::new(80, 260, 0), 0);
    let actor = &frame.players[0];
    let mut controls = Controls::new(None);
    controls.focus(&frame, actor, std::time::Duration::ZERO);
    let mut input = Input::default();
    input.mouse = (496., 272.);
    input.inside = true;
    for (key, kind) in [(KeyF, Radio::Mark), (KeyX, Radio::Danger)] {
        input.key(key, true);
        input.key(KeyV, true);
        for sample in 0..4 {
            if sample == 3 {
                controls.consume();
            }
            controls.sample(&frame, actor, &input, false, VoteCommand::None);
            let cmd = controls.pending();
            assert_eq!(cmd.radio, (sample < 3).then_some(kind));
            assert_eq!(cmd.jump, sample < 3);
            assert!(!cmd.fire && !cmd.dash);
            let [x, y] = controls.camera.project(cmd.aim);
            assert!((x - input.mouse.0).abs() <= 1. && (y - input.mouse.1).abs() <= 1.);
            input.reset();
            input.key(key, true);
        }
        input.key(key, false);
        input.key(KeyV, false);
    }
    input.key(KeyX, true);
    controls.sample(&frame, actor, &input, true, VoteCommand::None);
    assert!(controls.pending().radio.is_none());
    frame.mode = Mode::BattleRoyale;
    controls.sample(&frame, actor, &input, false, VoteCommand::None);
    assert!(controls.pending().radio.is_none());
    frame.mode = Mode::Competitive;
    controls.sample(&frame, actor, &input, false, VoteCommand::None);
    assert_eq!(controls.pending().radio, Some(Radio::Danger));
    controls.watch(VoteCommand::Yes);
    assert!(controls.pending().radio.is_none());
}

#[test]
fn pending_drop_survives_render_frames_until_a_single_command_consumes_it() {
    use super::super::controls::Controls;
    use crate::gfx::Rect;
    use winit::event::WindowEvent;
    let mut hud = Hud::default();
    let mut controls = Controls::new(None);
    let mut f = match_frame(4);
    f.objectives.bomb.carrier = Some(0);
    let mut input = Input::default();
    input.mouse = (639., 65.);
    input.button(true);
    for sample in 0..4 {
        if sample == 3 {
            controls.consume();
        }
        let vote = hud.update(&f, 0, &input);
        controls.sample(&f, &f.players[0], &input, hud.modal(), vote);
        if hud.dropped() {
            controls.drop_bomb();
        }
        assert_eq!(controls.pending().drop_bomb, sample < 3);
        assert!(!controls.pending().fire);
        input.reset();
        input.mouse = (420., 340.);
    }
    controls.drop_bomb();
    input.handle(&WindowEvent::Focused(false), Rect::default());
    controls.sample(&f, &f.players[0], &input, true, VoteCommand::None);
    assert!(!controls.pending().drop_bomb);
}
