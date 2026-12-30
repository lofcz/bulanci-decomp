use super::{AppPhase, Canvas, Client, KeyCode, Page, Result, RgbaImage};
use crate::arena::{self, Hud};
use crate::gameplay::ending::Ending;
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelIntro, LevelRole, LevelRuntime, LevelSource};
use bulanci_core::{FrameInputs, RoundRules, DOWN, LEFT, RIGHT, UP};
use flate2::Crc;
use image::GenericImageView;
use std::time::Duration;

const FIRE: u8 = 4;
const SEED: u32 = 7240;
const POLL_MS: u32 = 20;
const TRAINING_POLLS: u32 = 150_000 / POLL_MS;
const SCORE_BUTTONS_TOP: u32 = 540;

struct TrainingResult {
    map: u32,
    intro_ms: u32,
    closing_ms: u64,
    actions: &'static [u8],
    stats: (i32, i32),
    new_record: bool,
    portrait_roll: i32,
    last_frames: [u32; 2],
    scoreboard: &'static [(u64, u32)],
}

fn controls(poll: u32, actions: &[u8]) -> FrameInputs {
    let key = actions[(poll / 31) as usize % actions.len()];
    let held = poll % 31 < 15;
    FrameInputs {
        left: held && key == LEFT,
        right: held && key == RIGHT,
        up: held && key == UP,
        down: held && key == DOWN,
        shoot: held && key == FIRE,
        ..Default::default()
    }
}

fn rgb565_crc(image: &RgbaImage, rows: u32) -> u32 {
    let count = (image.width() * rows) as usize;
    let mut bytes = Vec::with_capacity(count * 2);
    for pixel in image.pixels().take(count) {
        let [r, g, b, _] = pixel.0.map(u16::from);
        let rgb565 = (r >> 3) << 11 | (g >> 2) << 5 | (b >> 3);
        bytes.extend_from_slice(&rgb565.to_le_bytes());
    }
    let mut crc = Crc::new();
    crc.update(&bytes);
    crc.sum()
}

fn replay_training(expected: TrainingResult) -> Result<()> {
    let map = expected.map;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 124, 235);
    sim.player_mut(0).unwrap().name = "Bulík".to_owned();
    sim.start_round(RoundRules::training(), SEED);
    let (mut runtime, mut level) = LevelRuntime::load_with_intro(
        LevelSource::stock(map)?,
        SEED,
        &mut sim,
        LevelRole::Offline,
        LevelIntro {
            elapsed_ms: expected.intro_ms,
            frame_interval_ms: Some(POLL_MS),
            ..LevelIntro::default()
        },
    )?;
    sim.advance_level_intro(expected.intro_ms);
    let mut client = Client::rgb565(true, Client::REFERENCE_NOON_MS)?;
    let mut canvas = Canvas::new();
    let hud = Hud::default();
    for poll in 0..TRAINING_POLLS {
        runtime.step(
            &mut level,
            &mut sim,
            &[Some(controls(poll, expected.actions))],
            POLL_MS,
        )?;
        canvas.clear();
        arena::draw(
            &mut canvas,
            client.app.game.retail.as_ref().unwrap(),
            None,
            &client.app.fonts,
            &sim.state,
            &level,
            level.now_ms as u32,
            &[0],
            &hud,
        );
        let remaining = (TRAINING_POLLS - poll - 1) as usize;
        if remaining < expected.last_frames.len() {
            client.renderer.draw(&canvas)?;
            let frame = client.renderer.capture()?;
            let crc = expected.last_frames[expected.last_frames.len() - remaining - 1];
            assert_eq!(
                rgb565_crc(&frame, frame.height()),
                crc,
                "map {map}, poll {}",
                poll + 1
            );
        }
    }
    assert!(sim.state.round.finished);
    let mut ending = Ending::with_duration(&sim, &level, expected.closing_ms)?;
    assert!(ending.advance(Duration::from_millis(expected.closing_ms), |_, _| {})?);
    let random_state = ending.simulation.state.rng_state;
    assert_eq!(
        ending.simulation.rand_range(0, i16::MAX as i32),
        expected.portrait_roll
    );
    let player = ending.simulation.player(0).unwrap();
    assert_eq!((player.kills, player.deaths), expected.stats);
    client.app.menus.settings.records.clear();
    client.app.menus.settings.level = map;
    client.input.mouse = (304.0, 529.0);
    client.frame(0)?;
    client.app.menus.set_random_source_state(random_state);
    client
        .app
        .menus
        .score_match(&ending.simulation.state, Default::default());
    client.frame(0)?;
    client.capture(&format!("score-{map}-start"))?;
    assert_eq!(client.app.menus.record_index.is_some(), expected.new_record);
    let key = client.app.menus.score_level.as_ref().unwrap();
    let board = &client.app.menus.settings.records[key];
    assert_eq!(board.len(), 6);
    assert_eq!(
        board.iter().any(|row| row.name == player.name),
        expected.new_record
    );
    let mut elapsed = 0;
    for &(target, crc) in expected.scoreboard {
        while elapsed < target {
            let step = (target - elapsed).min(u64::from(POLL_MS));
            client.frame(step)?;
            elapsed += step;
        }
        let image = client.capture(&format!("score-{map}-{target}"))?;
        assert_eq!(
            rgb565_crc(&image, SCORE_BUTTONS_TOP),
            crc,
            "map {map}, {target}ms"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn training_score_below_the_record_table() -> Result<()> {
    replay_training(TrainingResult {
        map: 65856,
        intro_ms: 7380,
        closing_ms: 4620,
        actions: &[
            UP, UP, LEFT, FIRE, UP, FIRE, RIGHT, FIRE, DOWN, FIRE, LEFT, FIRE, FIRE, FIRE, UP,
        ],
        stats: (3, 10),
        new_record: false,
        portrait_roll: 15797,
        last_frames: [0x4b4ffce2, 0xf9932688],
        scoreboard: &[
            (20, 0x8f310390),
            (80, 0xf2fdd85f),
            (440, 0xbec24dda),
            (1020, 0x42dd000d),
            (1360, 0x57d6e66f),
            (1920, 0x785d048a),
            (2220, 0x9c5b0e41),
            (2500, 0x6abd8866),
            (3080, 0xd7e4b267),
        ],
    })
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn training_score_enters_the_record_table() -> Result<()> {
    replay_training(TrainingResult {
        map: 65857,
        intro_ms: 11300,
        closing_ms: 1740,
        actions: &[UP, UP, UP, UP, UP, UP, RIGHT, RIGHT, UP, FIRE, FIRE, FIRE],
        stats: (1, 4),
        new_record: true,
        portrait_roll: 3688,
        last_frames: [0x9b935146, 0x7358d856],
        scoreboard: &[
            (20, 0x8c25b4b7),
            (80, 0xf1e96f78),
            (440, 0x22730ca7),
            (1080, 0xcbed3dc5),
            (1360, 0x1e64fa1e),
            (1920, 0xfe23efb4),
            (2220, 0xd299b52a),
            (4020, 0x1b112f58),
            (4280, 0xdb3d9006),
        ],
    })
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn network_survivor_keeps_first_place_without_a_training_board() -> Result<()> {
    let mut client = Client::new(true)?;
    client.frame(0)?;
    client.app.menus.settings.records.clear();
    let (tied, survivor) = crate::menus::tests::network_departure()?;
    let mut training = survivor.clone();
    training.round.rules = RoundRules::training();
    training.level_id = client.app.menus.settings.level;
    training.players[0].id = 0;
    training.players[0].deaths = 99;
    training.players[0].score = -99;
    let mut result = |world: &bulanci_core::WorldState, name: &str| -> Result<_> {
        client.app.menus.close();
        client.app.menus.set_random_source_state(SEED);
        client.app.menus.score_match(world, Default::default());
        for _ in 0..4 {
            client.frame(250)?;
        }
        client.capture(name)
    };
    let pair = result(&tied, "network-pair")?;
    let missed = result(&training, "training-no-record")?;
    let winner = result(&survivor, "network-survivor")?;
    let board = |frame: &RgbaImage| frame.view(440, 210, 230, 160).to_image();
    let actor = |frame: &RgbaImage| frame.view(145, 240, 100, 92).to_image();
    assert!(board(&pair) != board(&missed));
    assert!(board(&pair) == board(&winner));
    assert!(actor(&pair) != actor(&missed));
    assert!(actor(&pair) == actor(&winner));
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn departed_victim_marker_keeps_the_original_tint_and_count() -> Result<()> {
    let mut client = Client::new(true)?;
    client.frame(0)?;
    let (mut pair, mut survivor) = crate::menus::tests::network_departure()?;
    for world in [&mut pair, &mut survivor] {
        let player = world.players.iter_mut().find(|p| p.id == 1).unwrap();
        player.score = 3;
        player.kills = 3;
        player.kills_by_victim[0] = 3;
    }
    let mut tally = |world: &bulanci_core::WorldState, seat_colors, name| -> Result<_> {
        client.app.menus.close();
        client.app.menus.set_random_source_state(SEED);
        client.app.menus.score_match(world, seat_colors);
        client.frame(20)?;
        Ok(client.capture(name)?.view(168, 452, 49, 18).to_image())
    };
    let empty = tally(&survivor, Default::default(), "missing-victim")?;
    for (team, tint) in [(1, arena::player_color(1)), (7, [47, 47, 47])] {
        pair.players[0].color = team;
        let before = tally(&pair, Default::default(), "present-victim")?;
        let after = tally(&survivor, [Some(team), None, None, None], "departed-victim")?;
        assert_ne!(after, empty);
        assert_eq!(before, after);
        assert!(after.pixels().any(|pixel| pixel.0[..3] == tint));
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn long_score_names_clip_full_glyph_runs_to_their_podium_and_record_cells() -> Result<()> {
    use crate::gfx::Color;
    use crate::menus::ScoreRow;

    let mut client = Client::new(true)?;
    client.frame(0)?;
    let name = "Široký_WWW_bulančí_žampion_WWW";
    let menus = &mut client.app.menus;
    menus.settings.records.clear();
    menus.score(vec![ScoreRow::record(name.into(), 42, 0)]);
    assert_eq!(menus.record_index, Some(0));
    client.frame(20)?;
    let actual = client.capture("score-long-name")?;
    let menus = &mut client.app.menus;
    menus.scores[0].name.clear();
    let guid = menus.score_level.as_ref().unwrap();
    menus.settings.records.get_mut(guid).unwrap()[0]
        .name
        .clear();
    let empty = client.capture("score-empty-name")?;
    let mut canvas = Canvas::new();
    client.app.draw(&mut canvas);
    let font = client.app.fonts.pick(14);
    let width = font.measure(name, 1) as i32 - 1;
    assert!(width > 118);
    let bounds = [(136, 212, 118, 18), (387, 217, 93, 23)];
    for (x, y, w, h) in bounds {
        let left = if x == 136 { x + (w - width) / 2 } else { x };
        let top = y + (h - font.line_height as i32) / 2;
        font.draw_cell_top(
            &mut canvas,
            name,
            left as f32,
            top as f32,
            Color::new(206, 206, 206, 255),
            1,
        );
    }
    client.renderer.draw(&canvas)?;
    let full = client.renderer.capture()?;
    for (x, y, w, h) in bounds {
        let cell = |frame: &RgbaImage| {
            frame
                .view(x as u32, y as u32, w as u32, h as u32)
                .to_image()
        };
        assert_ne!(cell(&empty), cell(&full));
        assert_eq!(cell(&actual), cell(&full));
        for col in [x - 1, x + w] {
            for row in y..y + h {
                let pixel = (col as u32, row as u32);
                assert_eq!(actual[pixel], empty[pixel]);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn migrated_training_board_renders_like_three_consecutive_runs() -> Result<()> {
    use crate::menus::{ScoreRow, Settings};
    use crate::settings;

    let mut client = Client::new(true)?;
    client.frame(0)?;
    let level = client.app.menus.levels[0].clone();
    let first = ScoreRow::record("Emil".into(), 18, 10);
    let second = ScoreRow::record("Jiří".into(), 17, 10);
    let third = ScoreRow::record("Jana".into(), 16, 10);
    let mut split = Settings::default();
    split.select_level(&level);
    split.record(&level.key.to_string(), &first);
    split.record(&level.guid, &second);
    settings::save(&*client.app.preferences, &split);
    let restored = settings::load_with_levels(&*client.app.preferences, &client.app.menus.levels);
    let mut sequential = Settings::default();
    sequential.select_level(&level);
    sequential.record(&level.guid, &first);
    sequential.record(&level.guid, &second);
    let mut render = |settings, name| -> Result<_> {
        client.app.menus.settings = settings;
        client.app.menus.score(vec![third.clone()]);
        assert_eq!(client.app.menus.record_index, Some(5));
        client.frame(20)?;
        Ok(client.capture(name)?.view(330, 190, 350, 184).to_image())
    };
    let expected = render(sequential, "records-sequential")?;
    let actual = render(restored, "records-migrated")?;
    assert!(expected == actual);
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn training_highlights_the_first_matching_entry_when_identical_scores_survive() -> Result<()> {
    let mut client = Client::new(true)?;
    client.frame(0)?;
    crate::menus::tests::repeated_training_score(&mut client.app.menus);
    client.frame(20)?;
    let highlighted = client.capture("training-repeat")?;
    assert_eq!(client.app.menus.record_index.take(), Some(3));
    let plain = client.capture("training-repeat-unhighlighted")?;
    for row in 0..6 {
        let name = |frame: &RgbaImage| frame.view(387, 217 + row * 26, 94, 23).to_image();
        assert_eq!(name(&highlighted) != name(&plain), row == 2);
    }
    Ok(())
}

#[test]
#[ignore = "requires a wgpu adapter and the supplied game resources"]
fn training_saves_the_result_and_returns_to_the_same_lobby() -> Result<()> {
    let mut client = Client::new(true)?;
    client.app.menus.settings.records.clear();
    client.app.menus.settings.level = 65856;
    client.app.menus.open("setup/create/1/1/lan");
    client.frame(20)?;
    client.key(KeyCode::Home)?;
    let lobby = client.capture("training-start")?;
    let level = client.app.menus.selected_round().level;
    client.key(KeyCode::Enter)?;
    client.advance_until(|app| app.phase == AppPhase::Playing)?;
    assert_eq!(client.app.phase, AppPhase::Playing);
    for _ in 0..700 {
        if client.app.menus.page() == Some(Page::Scores) {
            break;
        }
        client.frame(250)?;
    }
    assert_eq!(client.app.menus.page(), Some(Page::Scores));
    let game = client.app.game.session.as_ref().unwrap();
    assert!(game.complete());
    let world = game.world();
    assert!(world.round.rules.training);
    assert_eq!(world.round.remaining_seconds, 0);
    let key = client.app.menus.score_level.as_ref().unwrap();
    let board = &client.app.menus.settings.records[key];
    let saved =
        crate::settings::load_with_levels(&*client.app.preferences, &client.app.menus.levels);
    assert_eq!(saved.level, level);
    assert_eq!(saved.mode, super::Mode::Time);
    assert_eq!(saved.limit(), world.round.rules.limit);
    assert_eq!(
        key,
        &client
            .app
            .menus
            .levels
            .iter()
            .find(|map| map.key == level)
            .unwrap()
            .guid
    );
    assert_eq!(
        serde_json::to_value(board)?,
        serde_json::to_value(&saved.records[key])?
    );
    let bytes = client
        .app
        .preferences
        .get_bytes(crate::gameplay::LAST_REPLAY)
        .unwrap();
    let replay = bulanci_core::replay::Replay::decode(&bytes)?;
    let mut playback = replay.into_player()?;
    while playback.advance()? {}
    let result = playback.snapshot();
    assert_eq!((result.tick, result.hash), game.confirmed());
    let mut ending = Ending::new(&result.simulation, result.level.as_ref().unwrap())?;
    assert!(ending.advance(Duration::from_secs(1), |_, _| {})?);
    let player = ending.simulation.player(0).unwrap();
    let row = &client.app.menus.scores[0];
    assert_eq!((row.kills, row.deaths), (player.kills, player.deaths));
    let score = client.capture("training-score")?;
    assert_ne!(score, lobby);
    client.frame(1500)?;
    let settled = client.capture("training-totals")?;
    assert_ne!(score, settled);
    client.input.mouse = (409.0, 552.0);
    client.frame(20)?;
    let hover = client.capture("training-back-hover")?;
    client.input.button(true);
    client.frame(20)?;
    let pressed = client.capture("training-back-down")?;
    let button = |image: &RgbaImage| image::imageops::crop_imm(image, 359, 540, 82, 28).to_image();
    assert_ne!(button(&hover), button(&pressed));
    client.input.mouse = (700.0, 500.0);
    client.input.button(false);
    client.frame(20)?;
    assert_eq!(client.app.menus.page(), Some(Page::Scores));
    client.key(KeyCode::Escape)?;
    assert_eq!(client.app.phase, AppPhase::Menu);
    assert_eq!(client.app.menus.lobby().unwrap().local, 1);
    assert_eq!(client.app.menus.settings.level, level);
    let returned = client.capture("training-return")?;
    assert_ne!(score, returned);
    Ok(())
}

fn tied_round(players: usize) -> Result<Client> {
    let mut client = Client::rgb565(true, SEED)?;
    client.app.menus.settings.level = 65856;
    client.app.menus.settings.mode = super::Mode::Time;
    client.app.menus.settings.limits[super::Mode::Time as usize] = 10;
    client.input.mouse = (304.0, 529.0);
    client
        .app
        .menus
        .open(&format!("setup/create/{players}/{players}/lan"));
    client.frame(20)?;
    client.key(KeyCode::Enter)?;
    client.advance_until(|app| app.phase == AppPhase::Playing)?;
    assert_eq!(client.app.phase, AppPhase::Playing);
    for _ in 0..1200 {
        if client.app.menus.showing_scores() {
            break;
        }
        client.frame(20)?;
    }
    assert!(client.app.menus.showing_scores());
    assert_eq!(client.app.menus.scores.len(), players);
    client.capture(&format!("tie-{players}-start"))?;
    Ok(client)
}

fn timed_round_with_shot(limit: u32) -> Result<(Client, u8)> {
    use crate::menus::{MatchSetup, MenuAction, Mode, Network};
    let mut client = Client::with_seed(true, 280743)?;
    let players = client.app.menus.settings.players(2).to_vec();
    let shoot = players[0].keys[4];
    let victim = players[1].color;
    client.app.direct = true;
    client.app.perform(MenuAction::StartLocal(MatchSetup {
        level: 65856,
        players,
        total: 2,
        mode: Mode::Time,
        weapon_mode: bulanci_core::WeaponMode::AllWeapons,
        limit,
        network: Network::Local,
        address: String::new(),
        room: String::new(),
    }))?;
    client.advance_until(|app| app.phase == AppPhase::Playing)?;
    for ms in [250, 250, 250, 216] {
        client.frame(ms)?;
    }
    client.input.key(shoot, true);
    client.frame(20)?;
    client.input.key(shoot, false);
    Ok((client, victim))
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn touch_replay_speed_buttons_switch_to_frame_steps_while_paused() -> Result<()> {
    use crate::gfx::Rect;
    use winit::event::TouchPhase::{Ended, Started};

    let (mut client, _) = timed_round_with_shot(10)?;
    client.advance_until(|app| app.menus.showing_scores())?;
    client.app.perform(crate::menus::MenuAction::Replay)?;
    client.frame(0)?;
    let status = |client: &Client| {
        let session = client.app.game.session.as_ref().unwrap();
        let (_, _, paused, speed) = session.replay_status().unwrap();
        (session.confirmed(), paused, speed)
    };
    let tap = |client: &mut Client, x| -> Result<()> {
        for phase in [Started, Ended] {
            client
                .input
                .touch(1, phase, (x, 437.), Rect::viewport(800, 600));
        }
        client.frame(0)
    };
    let (start, _, _) = status(&client);
    for (x, speed) in [
        (212., 1),
        (588., 2),
        (588., 4),
        (588., 8),
        (588., 8),
        (212., 4),
        (212., 2),
    ] {
        tap(&mut client, x)?;
        assert_eq!(status(&client), (start, false, speed));
    }
    client.frame(100)?;
    let (running, _, _) = status(&client);
    assert_eq!(running.0, start.0 + bulanci_core::engine::TICK_RATE / 5);
    let playing = client.capture("touch-replay-speed")?;
    tap(&mut client, 400.)?;
    assert_eq!(status(&client), (running, true, 2));
    let paused = client.capture("touch-replay-steps")?;
    for x in [212, 306, 400, 494, 588] {
        let icon = |image: &RgbaImage| image.view(x - 20, 417, 40, 40).to_image();
        assert_eq!(
            icon(&playing) != icon(&paused),
            matches!(x, 212 | 400 | 588)
        );
    }
    tap(&mut client, 212.)?;
    client
        .advance_until(|app| app.game.session.as_ref().unwrap().confirmed().0 == running.0 - 1)?;
    let (previous, _, _) = status(&client);
    assert_eq!(previous.0 + 1, running.0);
    client.frame(100)?;
    assert_eq!(status(&client), (previous, true, 2));
    tap(&mut client, 588.)?;
    assert_eq!(status(&client), (running, true, 2));
    let restored = client.capture("touch-replay-restored")?;
    assert!(paused == restored);
    tap(&mut client, 400.)?;
    tap(&mut client, 212.)?;
    assert_eq!(status(&client), (running, false, 1));
    Ok(())
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn seeking_across_a_kill_restores_the_live_hud_including_rolling_digits() -> Result<()> {
    let (mut client, _) = timed_round_with_shot(10)?;
    let panel = |client: &mut Client, name| -> Result<_> {
        Ok(client.capture(name)?.view(0, 495, 800, 105).to_image())
    };
    let confirmed = |client: &Client| client.app.game.session.as_ref().unwrap().confirmed();
    let seek = |client: &mut Client,
                key,
                expected: (u64, bulanci_core::lockstep::StateHash)|
     -> Result<()> {
        client.input.key(key, true);
        client.frame(0)?;
        client.input.key(key, false);
        client.frame(0)?;
        while confirmed(client).0 != expected.0 {
            let previous = confirmed(client).0;
            client.frame(0)?;
            assert!(confirmed(client).0 > previous && confirmed(client).0 <= expected.0);
        }
        assert_eq!(confirmed(client), expected);
        Ok(())
    };
    client.frame(14)?;
    for _ in 0..3 {
        client.frame(250)?;
    }
    let world = client.app.game.session.as_ref().unwrap().world();
    let score = |slot| world.players.iter().find(|p| p.id == slot).unwrap().score;
    assert_eq!((score(0), score(1)), (1, -1));
    let rolling_state = confirmed(&client);
    let rolling = panel(&mut client, "score-live-1750")?;
    client.frame(250)?;
    let moving = panel(&mut client, "score-live-2000")?;
    let digits = |frame: &RgbaImage| frame.view(71, 41, 31, 13).to_image();
    assert_ne!(digits(&rolling), digits(&moving));
    for _ in 0..12 {
        client.frame(250)?;
    }
    let settled_state = confirmed(&client);
    let settled = panel(&mut client, "score-live-5000")?;
    client.advance_until(|app| app.menus.showing_scores())?;
    client.app.perform(crate::menus::MenuAction::Replay)?;
    let start_state = confirmed(&client);
    let start = panel(&mut client, "score-replay-start")?;
    seek(&mut client, KeyCode::ArrowRight, settled_state)?;
    assert!(settled == panel(&mut client, "score-replay-5000")?);
    for _ in 0..7 {
        client.frame(250)?;
    }
    seek(&mut client, KeyCode::ArrowLeft, rolling_state)?;
    assert!(rolling == panel(&mut client, "score-replay-1750")?);
    client.frame(250)?;
    assert!(moving == panel(&mut client, "score-replay-2000")?);
    seek(&mut client, KeyCode::Home, start_state)?;
    assert!(start == panel(&mut client, "score-replay-home")?);
    seek(&mut client, KeyCode::ArrowRight, settled_state)?;
    assert!(settled == panel(&mut client, "score-replay-revisited")?);
    seek(&mut client, KeyCode::Home, start_state)?;
    for _ in 0..7 {
        client.frame(250)?;
    }
    assert!(rolling == panel(&mut client, "score-replay-rewound")?);
    Ok(())
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn last_second_shot_reaches_the_scoreboard_and_the_replay() -> Result<()> {
    use crate::menus::MenuAction;
    let (mut client, victim) = timed_round_with_shot(1)?;
    let game = client.app.game.session.as_ref().unwrap();
    assert!(game.complete());
    assert_eq!(game.world().round.winner, None);
    assert_eq!(game.world().bullets.len(), 1);
    let confirmed = game.confirmed();
    let impact_ms = 250;
    client.frame(impact_ms)?;
    let hit = client.capture("closing-hit")?;
    client.frame(bulanci_core::engine::ROUND_END_SOUND_MS - impact_ms - 1)?;
    assert!(!client.app.menus.showing_scores());
    client.frame(1)?;
    assert!(client.app.menus.showing_scores());
    let rows = &client.app.menus.scores;
    assert_eq!((rows[0].kills, rows[1].deaths), (1, 1));
    assert_eq!((rows[0].score, rows[1].score), (1, -1));
    assert_eq!(rows[0].tallies, [(victim, 1)]);
    let mut hidden_arena = Canvas::new();
    client.app.draw_gameplay(&mut hidden_arena);
    assert!(hidden_arena.quads.is_empty());
    let podium = client.capture("closing-score")?;
    let tally = image::imageops::crop_imm(&podium, 172, 452, 16, 18);
    let marker = arena::player_color(victim);
    assert!(tally.pixels().any(|(_, _, pixel)| pixel.0[..3] == marker));
    client.app.perform(MenuAction::Replay)?;
    for _ in 0..4 {
        client.frame(250)?;
    }
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        confirmed
    );
    client.frame(impact_ms)?;
    let replay = client.capture("closing-hit-replay")?;
    let status = 32 * replay.width() as usize * 4;
    assert!(hit.as_raw()[status..] == replay.as_raw()[status..]);
    client.frame(500)?;
    let frozen = client.capture("replay-after-closing")?;
    client.frame(300)?;
    assert!(frozen == client.capture("replay-final-frame")?);
    assert!(!client.app.menus.showing_scores());
    client.key(KeyCode::Escape)?;
    assert_eq!(client.app.menus.page(), Some(Page::Pause));
    client.key(KeyCode::Enter)?;
    client.key(KeyCode::Space)?;
    assert!(!client.app.game.session.as_ref().unwrap().complete());
    for _ in 0..4 {
        client.frame(250)?;
    }
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        confirmed
    );
    client.frame(impact_ms)?;
    client.frame(500)?;
    assert!(frozen == client.capture("replay-restarted-after-closing")?);
    Ok(())
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn simultaneous_podium_tracks_and_a_three_player_rematch() -> Result<()> {
    let mut client = tied_round(3)?;
    let result = client.app.game.session.as_ref().unwrap().confirmed();
    let mut elapsed = 0;
    for (time, crc) in [(1360, 0x2fde7be6), (2060, 0x9e7589f4), (3080, 0x6173c5f7)] {
        while elapsed < time {
            client.frame(20)?;
            elapsed += 20;
        }
        let image = client.capture(&format!("tie-three-{time}"))?;
        assert_eq!(
            rgb565_crc(&image, SCORE_BUTTONS_TOP),
            crc,
            "tie at {time}ms"
        );
    }
    client.click(299, 554)?;
    let game = client.app.game.session.as_ref().unwrap();
    assert_eq!(game.locals(), [0, 1, 2]);
    assert!(game.countdown().is_some() && !game.complete());
    client.advance_until(|app| app.menus.showing_scores())?;
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        result
    );
    Ok(())
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn tied_round_returns_to_the_lobby_and_the_next_round_replays_as_a_spectator() -> Result<()> {
    let mut client = tied_round(2)?;
    let mut elapsed = 0;
    for (time, crc) in [
        (20, 0x1ce026f1),
        (80, 0x612cfd3e),
        (100, 0xa28d1d2f),
        (440, 0xbe6cff93),
        (1220, 0xc3143e2c),
        (1360, 0x80496e5f),
        (1920, 0xac771813),
        (2480, 0x6da2ae10),
        (3080, 0xbb9b2e09),
    ] {
        while elapsed < time {
            elapsed += 20;
            match elapsed {
                240 => client.input.key(KeyCode::Space, true),
                260 => client.input.key(KeyCode::Space, false),
                _ => {}
            }
            client.frame(20)?;
        }
        assert!(client.app.menus.showing_scores());
        let image = client.capture(&format!("tie-{time}"))?;
        assert_eq!(
            rgb565_crc(&image, SCORE_BUTTONS_TOP),
            crc,
            "tie at {time}ms"
        );
    }
    elapsed = 0;
    client.input.key(KeyCode::Enter, true);
    for (time, crc) in [
        (20, 0x5ef2f189),
        (80, 0x5ca03085),
        (100, 0x69a56f97),
        (180, 0x80ae8f18),
    ] {
        while elapsed < time {
            client.frame(20)?;
            client.input.key(KeyCode::Enter, false);
            elapsed += 20;
        }
        assert_eq!(client.app.phase, AppPhase::Menu);
        assert_eq!(client.app.menus.lobby().unwrap().local, 2);
        let image = client.capture(&format!("tie-lobby-{time}"))?;
        assert_eq!(rgb565_crc(&image, 516), crc, "return at {time}ms");
        let buttons = image::imageops::crop_imm(&image, 270, 516, 180, 25).to_image();
        assert_eq!(rgb565_crc(&buttons, 25), 0xe18b37df);
    }

    let sample_round = |client: &mut Client, name: &str| -> Result<Vec<_>> {
        let mut frames = Vec::new();
        for quarter in 0..=60 {
            if quarter != 0 {
                client.frame(250)?;
            }
            if [0, 20, 32, 48, 59, 60].contains(&quarter) {
                let confirmed = client.app.game.session.as_ref().unwrap().confirmed();
                frames.push((confirmed, client.capture(&format!("{name}-{quarter}"))?));
            }
        }
        assert!(client.app.game.session.as_ref().unwrap().complete());
        Ok(frames)
    };
    client.input.key(KeyCode::Enter, true);
    client.frame(20)?;
    client.input.key(KeyCode::Enter, false);
    assert_eq!(client.app.game.session.as_ref().unwrap().locals(), [0, 1]);
    client.advance_until(|app| app.phase == AppPhase::Playing)?;
    let live = sample_round(&mut client, "rematch")?;
    client.advance_until(|app| app.menus.showing_scores())?;
    client.click(489, 554)?;
    let game = client.app.game.session.as_ref().unwrap();
    assert!(game.playback_active() && game.locals().is_empty());
    let playback = sample_round(&mut client, "spectator")?;
    const STATUS_BOTTOM: usize = 32;
    for ((confirmed, live), (played, replay)) in live.iter().zip(&playback) {
        assert_eq!(confirmed, played);
        let offset = STATUS_BOTTOM * live.width() as usize * 4;
        assert!(live.as_raw()[..offset] != replay.as_raw()[..offset]);
        assert!(
            live.as_raw()[offset..] == replay.as_raw()[offset..],
            "replay tick {}",
            played.0
        );
    }
    client.key(KeyCode::Space)?;
    assert!(!client.app.game.session.as_ref().unwrap().complete());
    let restarted = client.capture("spectator-restarted")?;
    assert!(restarted == playback[0].1);
    client.key(KeyCode::Space)?;
    client.click(441, 20)?;
    let middle = client.app.game.session.as_ref().unwrap().confirmed();
    let frame = client.capture("spectator-middle")?;
    client.key(KeyCode::Comma)?;
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed().0,
        middle.0 - 1
    );
    client.key(KeyCode::Period)?;
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        middle
    );
    assert!(frame == client.capture("spectator-forward")?);
    client.key(KeyCode::End)?;
    client.advance_until(|app| app.game.session.as_ref().unwrap().complete())?;
    assert_eq!(
        client.app.game.session.as_ref().unwrap().confirmed(),
        playback.last().unwrap().0
    );
    client.click(441, 20)?;
    assert!(frame == client.capture("spectator-from-end")?);
    client.leave()?;
    Ok(())
}
