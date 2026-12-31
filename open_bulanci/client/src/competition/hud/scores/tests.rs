use super::super::{Hud, Panel};
use super::*;
use crate::{
    gfx::Rect,
    input::{Input, TouchMode},
};
use bulanci_core::arena::{Phase, MAX_PLAYERS, SOLO};
use winit::{event::TouchPhase::*, keyboard::KeyCode::*};

fn game(mode: Mode, seats: usize) -> Frame {
    Frame {
        mode,
        players: (0..seats)
            .map(|id| Actor {
                id: id as u8,
                connected: true,
                visible: true,
                team: if mode.team_play() {
                    (id % 2) as u8
                } else {
                    SOLO
                },
                hp: 100,
                ..Actor::default()
            })
            .collect(),
        ..Frame::default()
    }
}

#[test]
fn locations_follow_visible_living_teammates_and_separate_stacked_floors() {
    use bulanci_core::arena::{map_id, Point};
    let mut f = game(Mode::Competitive, 10);
    f.map = map_id("castle").unwrap();
    let player = Viewer::Player(0);
    let broadcast = Viewer::Broadcast(Some(1));
    for (z, zone) in [(0, "Low Crossing"), (64, "Gallery"), (128, "High Bridge")] {
        let pos = Point::new(1456, 1200, z);
        f.players[1].pos = pos;
        f.players[2].pos = pos;
        assert_eq!(player.location(&f, &f.players[2]), Some(zone));
        assert_eq!(player.location(&f, &f.players[1]), None);
        assert_eq!(broadcast.location(&f, &f.players[1]), Some(zone));
    }
    f.players[2].visible = false;
    f.players[1].hp = 0;
    assert_eq!(player.location(&f, &f.players[2]), None);
    assert_eq!(broadcast.location(&f, &f.players[1]), None);
}

#[test]
fn a_buy_period_does_not_count_as_an_extra_round_of_damage() {
    let mut f = game(Mode::Competitive, 10);
    f.players[0].damage = 293;
    f.round = 2;
    f.phase = Phase::RoundOver;
    assert_eq!(draw::damage(&f, &f.players[0]), 147);
    f.round += 1;
    f.phase = Phase::Warmup;
    assert_eq!(draw::damage(&f, &f.players[0]), 147);
    f.phase = Phase::Live;
    assert_eq!(draw::damage(&f, &f.players[0]), 98);
    f.mode = Mode::Tdm;
    assert_eq!(draw::damage(&f, &f.players[0]), 293);
}

#[test]
fn all_solo_players_are_reachable_in_five_pages() {
    let f = game(Mode::BattleRoyale, MAX_PLAYERS);
    assert_eq!(pages(&f), 5);
    for (id, p) in f.players.iter().enumerate() {
        let expected = id / 20;
        let x = if id % 20 < 10 { 211 } else { 580 };
        let y = 144 + (id % 10) as i32 * 33;
        let seat = Viewer::Player(p.id);
        assert_eq!(click(&f, 0, seat, (620, 79)), Action::Page(expected));
        assert_eq!(click(&f, expected, seat, (x, y)), Action::None);
        assert_eq!(
            click(&f, expected, Viewer::Broadcast(None), (x, y)),
            Action::Follow(p.id)
        );
    }
    let view = Viewer::Broadcast(Some(18));
    for point in [(400, 250), (200, 116), (690, 462)] {
        assert_eq!(click(&f, 0, view, point), Action::None);
    }
}

#[test]
fn every_seat_count_fits_above_navigation_and_each_player_appears_exactly_once() {
    for mode in Mode::ALL {
        for seats in 0..=MAX_PLAYERS {
            let mut f = game(mode, seats);
            for player in &mut f.players {
                player.score = 33 - i32::from(player.id);
                player.connected = player.id % 7 != 3;
                if mode.team_play() && player.id % 3 != 0 {
                    player.team = 0;
                }
            }
            let board = Standings::new(&f);
            let mut seen = [false; MAX_PLAYERS];
            for page in 0..board.pages {
                for block in board.sections(page) {
                    let bottom = block.y + HEADER + block.players.len() as i32 * block.row;
                    assert!(bottom <= FOOTER && block.x + block.w <= LEFT + WIDTH);
                    for (i, p) in block.players.iter().enumerate() {
                        assert!(!seen[p.id as usize]);
                        seen[p.id as usize] = true;
                        assert!(block.team.is_none_or(|t| t == p.team));
                        let (_, rank, shown) = board.locate(Viewer::Player(p.id)).unwrap();
                        assert_eq!((rank, shown), (block.offset + i + 1, page));
                    }
                }
            }
            assert!(f.players.iter().all(|p| seen[p.id as usize] == p.connected));
        }
    }
}

#[test]
fn standings_follow_mode_priorities_and_hide_opponent_loadouts_and_health() {
    let mut f = game(Mode::Competitive, 10);
    f.players[4].score = 4;
    f.players[7].score = 8;
    f.players[2].assists = 3;
    let blue = Viewer::Player(0);
    let view = Viewer::Broadcast(Some(7));
    let board = Standings::new(&f);
    let ids = board.players.iter().map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(ids, [4, 2, 0, 6, 8, 7, 1, 3, 5, 9]);
    assert_eq!(board.locate(blue).unwrap().1, 3);
    assert_eq!(board.locate(view).unwrap().1, 1);
    assert!(blue.detail(&f, &f.players[4]));
    assert!(!blue.detail(&f, &f.players[7]));
    assert!(view.detail(&f, &f.players[7]));
    assert_eq!(click(&f, 0, view, (123, 146)), Action::Follow(4));
    assert_eq!(click(&f, 0, view, (123, 329)), Action::Follow(7));
    f.players[7].visible = false;
    assert!(!view.detail(&f, &f.players[7]));
    assert_eq!(click(&f, 0, view, (123, 329)), Action::None);
    f.players[4].hp = 0;
    assert_eq!(click(&f, 0, view, (123, 146)), Action::None);
    let mut f = game(Mode::BattleRoyale, 20);
    f.players[18].score = 20;
    f.players[18].hp = 0;
    assert_eq!(Standings::new(&f).players.last().unwrap().id, 18);
    f.mode = Mode::Lives;
    f.players[2].lives = 4;
    assert_eq!(Standings::new(&f).players[0].id, 2);
}

#[test]
fn keyboard_finds_your_current_rank_after_a_live_change_and_clamps_the_last_page() {
    let mut f = game(Mode::BattleRoyale, MAX_PLAYERS);
    let mut h = Hud::default();
    let mut press = |f: &Frame, code| {
        let mut input = Input::default();
        input.key(code, true);
        h.update(f, 82, &input);
        h.page
    };
    assert_eq!(press(&f, Tab), 4);
    assert_eq!(press(&f, ArrowRight), 0);
    assert_eq!(press(&f, PageUp), 4);
    assert_eq!(press(&f, Home), 0);
    assert_eq!(press(&f, PageDown), 1);
    f.players[82].score = 1;
    assert_eq!(press(&f, Enter), 0);
    assert_eq!(press(&f, End), 4);
    f.players
        .iter_mut()
        .take(78)
        .for_each(|p| p.connected = false);
    assert_eq!(press(&f, ArrowLeft), 0);
    press(&f, Tab);
    assert!(!h.modal());
}

#[test]
fn letterboxed_touch_buttons_select_rows_and_consume_the_closing_tap() {
    let f = game(Mode::BattleRoyale, MAX_PLAYERS);
    let mut hud = Hud::default();
    let mut input = Input::default();
    let view = Rect::viewport(2000, 1200);
    input.set_touch_mode(TouchMode::Arena { team: false });
    let tap = |hud: &mut Hud, input: &mut Input, x: f32, y: f32, cancel: bool| {
        input.reset();
        let at = (view.x + 2. * x, view.y + 2. * y);
        input.touch(1, Started, at, view);
        input.touch(1, if cancel { Cancelled } else { Ended }, at, view);
        hud.update(&f, 63, input);
    };
    tap(&mut hud, &mut input, 676., 25., false);
    assert!(hud.panel == Panel::Scores);
    assert_eq!(hud.page, 3);
    input.set_touch_mode(TouchMode::Pointer);
    tap(&mut hud, &mut input, 200., 490., true);
    assert_eq!(hud.page, 3);
    tap(&mut hud, &mut input, 200., 490., false);
    assert_eq!(hud.page, 0);
    tap(&mut hud, &mut input, 68., 490., false);
    assert_eq!(hud.page, 4);
    tap(&mut hud, &mut input, 578., 490., false);
    assert_eq!(hud.page, 0);
    tap(&mut hud, &mut input, 620., 80., false);
    assert_eq!(hud.page, 3);
    tap(&mut hud, &mut input, 700., 490., false);
    assert!(hud.panel == Panel::Play && hud.modal());
    input.reset();
    hud.update(&f, 63, &input);
    assert!(!hud.modal());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires a wgpu adapter"]
fn rendered_rosters_keep_private_values_off_the_other_teams_screen() -> anyhow::Result<()> {
    use super::super::widgets::Deck;
    use crate::{competition::Font, gfx::Canvas, gpu::Renderer};
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let large = crate::font::load_bitmap_font_from_bytes(
        include_bytes!("../../../../../assets/fonts/bitmap/font_large.png"),
        include_bytes!("../../../../../assets/fonts/bitmap/font_large.json"),
    )?;
    let font = Font(&large);
    let mut render = |f: &Frame, view, page, label: &str| -> anyhow::Result<image::RgbaImage> {
        let mut canvas = Canvas::new();
        Deck {
            canvas: &mut canvas,
            font: &font,
        }
        .scores(f, page, view);
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_HUD_CAPTURE_DIR") {
            image.save(std::path::PathBuf::from(dir).join(format!("scores-{label}.png")))?;
        }
        Ok(image)
    };
    let mut f = game(Mode::Competitive, 10);
    f.economy = true;
    f.map = bulanci_core::arena::map_id("castle")?;
    f.phase = Phase::Live;
    f.scores = [8, 6];
    f.round = 15;
    f.limit = 16;
    f.objectives.bomb.carrier = Some(0);
    for p in &mut f.players {
        p.name = format!("Žluťoučký kůň číslo {}", p.id);
        p.cash = 16000;
        p.kills = 27 - u16::from(p.id);
        p.deaths = 23;
        p.assists = 12;
        p.mvps = u16::from(p.id);
        p.damage = 1428;
        p.score = i32::from(p.kills) * 2;
    }
    let player = Viewer::Player(0);
    let broadcast = Viewer::Broadcast(Some(1));
    let public = render(&f, player, 0, "allies")?;
    let full = render(&f, broadcast, 0, "broadcast")?;
    let (enemy, ally) = (f.players[1].pos, f.players[2].pos);
    f.players[1].pos = bulanci_core::arena::Point::new(1456, 1200, 128);
    assert!(public == render(&f, player, 0, "enemy-moved")?);
    assert!(full != render(&f, broadcast, 0, "high-bridge")?);
    f.players[2].pos = f.players[1].pos;
    assert!(public != render(&f, player, 0, "ally-moved")?);
    f.players[1].pos = enemy;
    f.players[2].pos = ally;
    f.players[1].hp = 11;
    f.players[1].cash = 392;
    f.objectives.bomb.kit = Some(1);
    assert!(public == render(&f, player, 0, "hidden")?);
    assert!(full != render(&f, broadcast, 0, "kit")?);
    f.players[2].hp = 13;
    assert!(public != render(&f, player, 0, "wounded")?);
    f.economy = false;
    f.objectives.bomb.attackers = 1;
    f.objectives.bomb.carrier = Some(1);
    f.objectives.bomb.kit = Some(0);
    assert!(public != render(&f, player, 0, "halftime")?);
    for (mode, count, label) in [
        (Mode::Lives, 8, "lives"),
        (Mode::Tdm, 12, "teams"),
        (Mode::Ctf, 12, "flags"),
    ] {
        let mut frame = game(mode, count);
        frame.limit = bulanci_core::arena::rules::default_limit(mode);
        for p in &mut frame.players {
            p.name = format!("Hráč {}", p.id + 1);
            p.lives = frame.limit;
            p.kills = 14;
            p.assists = 4;
            p.deaths = 8;
            p.score = 18;
            p.damage = 1008;
        }
        frame.objectives.flags[1].carrier = Some(0);
        let img = render(&frame, player, 0, label)?;
        assert!(img != public);
    }
    let mut solo = game(Mode::BattleRoyale, MAX_PLAYERS);
    for p in &mut solo.players {
        p.name = format!("Příliš dlouhé jméno {}", p.id);
        p.kills = 5;
        p.hp = if p.id > 88 { 0 } else { 40 };
        p.damage = 640;
        p.score = 24;
    }
    let last = render(&solo, Viewer::Player(99), 4, "century")?;
    let leader = render(&solo, Viewer::Player(99), 0, "leaders")?;
    assert!(last != leader);
    for col in [LEFT, LEFT + (WIDTH + GUTTER) / 2] {
        for i in 0..SOLO_ROWS as i32 {
            let y = TABLE + HEADER + i * 33 + 16;
            assert!((y - 7..=y + 7).any(|line| (col + 53..col + 180).any(|x| {
                let [r, g, b, _] = last[(x as u32, line as u32)].0;
                r.max(g).max(b) >= 120
            })));
        }
    }
    Ok(())
}
