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
    input.set_touch_mode(TouchMode::Arena);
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
