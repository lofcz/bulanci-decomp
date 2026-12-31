use super::*;
use bulanci_core::arena::rules::economy::{BUY_TICKS, START_CASH};

fn competitive() -> anyhow::Result<Play> {
    let settings = Settings {
        economy: true,
        ..Settings::new(Mode::Competitive)
    };
    let source = Source::play(settings, "Terry", false, None, None, None)?;
    Play::new(source, "Terry".into(), SILENT, None, None)
}

fn shopping() -> Frame {
    let mut frame = ready();
    frame.phase = Phase::Warmup;
    frame.phase_end = BUY_TICKS;
    frame.economy = true;
    let actor = &mut frame.players[0];
    actor.cash = START_CASH;
    actor.ammo[1..].fill(0);
    frame
}

#[test]
fn scaled_touch_buys_survive_between_ticks_and_number_keys_only_equip() -> anyhow::Result<()> {
    let mut play = competitive()?;
    let mut input = Input::default();
    let viewport = Rect::viewport(2000, 1200);
    advance(&mut play, &mut input, 0)?;
    for (i, (x, y)) in [(228., 553.), (400., 464.), (544., 464.)]
        .into_iter()
        .enumerate()
    {
        let point = (viewport.x + 2. * x, viewport.y + 2. * y);
        input.touch(i as u64, Started, point, viewport);
        input.touch(i as u64, Ended, point, viewport);
        advance(&mut play, &mut input, 1)?;
        assert_eq!(play.touch_mode(), TouchMode::Pointer);
        advance(&mut play, &mut input, 1)?;
        advance(&mut play, &mut input, 16)?;
    }
    input.press_key(Digit8);
    advance(&mut play, &mut input, 20)?;
    let frame = play.finish()?.unwrap().verify()?;
    let actor = &frame.players[0];
    assert_eq!(
        actor.cash,
        START_CASH - price(Weapon::Flash) - price(Weapon::Smoke)
    );
    assert_eq!(actor.weapon, Weapon::Flash);
    for w in [Weapon::Flash, Weapon::Smoke, Weapon::Pistol] {
        assert_eq!(actor.ammo[w as usize], spawn_ammo()[w as usize]);
    }
    assert_eq!(frame.phase, Phase::Warmup);
    assert!(frame.ordnance.is_empty());
    Ok(())
}

#[test]
fn keyboard_can_buy_a_bundle_but_numbers_never_purchase() -> anyhow::Result<()> {
    let mut play = competitive()?;
    let mut input = Input::default();
    advance(&mut play, &mut input, 0)?;
    for key in [KeyI, Digit8, ArrowLeft, Enter] {
        input.press_key(key);
        advance(&mut play, &mut input, 20)?;
    }
    let frame = play.finish()?.unwrap().verify()?;
    let actor = &frame.players[0];
    assert_eq!(actor.cash, START_CASH - price(Weapon::Mine));
    assert_eq!(actor.weapon, Weapon::Mine);
    for w in [Weapon::Mine, Weapon::Detonator] {
        assert_eq!(actor.ammo[w as usize], spawn_ammo()[w as usize]);
    }
    assert_eq!(actor.ammo[Weapon::Flash as usize], 0);
    Ok(())
}

#[test]
fn the_shop_closes_at_the_starting_bell_and_owns_any_press_in_progress() {
    let mut frame = shopping();
    let mut hud = Hud::default();
    hud.observe(&frame, 0);
    hud.update(&frame, 0, &click(244., 536.));
    let mut input = Input::default();
    input.mouse = (400., 465.);
    input.inside = true;
    input.button(true);
    hud.update(&frame, 0, &input);
    assert!(hud.panel == Panel::Weapons && hud.purchase().is_none());
    frame.tick = frame.phase_end;
    frame.phase = Phase::Live;
    hud.observe(&frame, 0);
    assert!(hud.panel == Panel::Play && hud.modal());
    input.reset();
    input.mouse = (560., 89.);
    hud.update(&frame, 0, &input);
    assert!(hud.modal());
    input.button(false);
    hud.update(&frame, 0, &input);
    assert!(!hud.modal() && hud.purchase().is_none() && hud.chosen_weapon().is_none());
}

#[test]
fn buying_requires_a_price_press_and_release_in_the_same_enabled_slot() {
    let mut frame = shopping();
    frame.objectives.vote = Vote::proposal(&ready(), 2, VoteCommand::Map(2));
    let mut hud = Hud::default();
    hud.update(&frame, 0, &click(244., 536.));
    for (x, y) in [(400., 390.), (256., 333.), (256., 464.), (112., 465.)] {
        hud.update(&frame, 0, &click(x, y));
        assert!(hud.purchase().is_none() && hud.panel == Panel::Weapons);
    }
    let mut input = Input::default();
    input.inside = true;
    input.mouse = (400., 465.);
    input.button(true);
    hud.update(&frame, 0, &input);
    input.reset();
    input.mouse = (544., 465.);
    input.button(false);
    hud.update(&frame, 0, &input);
    assert!(hud.purchase().is_none() && hud.panel == Panel::Weapons);
    assert_eq!(hud.update(&frame, 0, &click(284., 150.)), VoteCommand::Yes);
    assert!(hud.purchase().is_none() && hud.panel == Panel::Weapons);
    hud.update(&frame, 0, &click(544., 465.));
    assert_eq!(hud.purchase(), Some(Weapon::Smoke));
    hud.update(&frame, 0, &Input::default());
    assert!(hud.purchase().is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires a wgpu adapter"]
fn touch_guides_and_armory_render_alongside_an_active_vote() -> anyhow::Result<()> {
    use crate::{
        competition::{controls::Controls, Font},
        gfx::Canvas,
        gpu::Renderer,
    };
    let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
    let cast = Cast::load()?;
    let large = crate::font::load_bitmap_font_from_bytes(
        include_bytes!("../../../../../../assets/fonts/bitmap/font_large.png"),
        include_bytes!("../../../../../../assets/fonts/bitmap/font_large.json"),
    )?;
    let font = Font(&large);
    for (mode, panel, point, name) in [
        (Mode::Tdm, Panel::Help, (392., 58.), "touch-team"),
        (Mode::BattleRoyale, Panel::Help, (392., 58.), "touch-solo"),
        (
            Mode::Competitive,
            Panel::Help,
            (392., 58.),
            "touch-competitive",
        ),
        (
            Mode::Competitive,
            Panel::Weapons,
            (820., 1132.),
            "touch-armory-vote",
        ),
    ] {
        let mut frame = if mode == Mode::Competitive {
            shopping()
        } else {
            ready()
        };
        frame.mode = mode;
        frame.objectives.vote = Vote::proposal(&ready(), 2, VoteCommand::Map(2));
        let mut hud = Hud::default();
        let mut input = Input::default();
        input.set_touch_mode(TouchMode::Arena {
            team: mode.team_play(),
        });
        let viewport = Rect::viewport(1600, 1200);
        input.touch(1, Started, point, viewport);
        input.touch(1, Ended, point, viewport);
        hud.update(&frame, 0, &input);
        assert!(hud.touch && hud.panel == panel);
        let mut canvas = Canvas::new();
        hud.draw(&mut canvas, &font, &frame, 0, &Controls::new(None), &cast);
        renderer.draw(&canvas)?;
        let image = renderer.capture()?;
        if let Some(dir) = std::env::var_os("BULANCI_HUD_CAPTURE_DIR") {
            image.save(std::path::PathBuf::from(dir).join(format!("{name}.png")))?;
        }
        let bright = |x: i32, y: i32, w: i32, h: i32| {
            (y..y + h).any(|row| {
                (x..x + w).any(|col| {
                    let [r, g, b, _] = image[(col as u32, row as u32)].0;
                    r.max(g).max(b) >= 120
                })
            })
        };
        if panel == Panel::Weapons {
            for weapon in Weapon::ALL {
                let (x, y) = origin(weapon);
                assert!(
                    bright(x + 4, y + 65, WIDTH - 8, 14),
                    "Missing {weapon:?} name"
                );
                assert!(
                    bright(x + 4, y + 91, WIDTH - 8, 17),
                    "Missing {weapon:?} offer"
                );
                let [r, g, b, _] = image[((x + 10) as u32, (y + 94) as u32)].0;
                let lit = g > r && g > b && g >= 160;
                assert_eq!(
                    lit,
                    can_buy(&frame, &frame.players[0], weapon),
                    "{weapon:?}"
                );
            }
            assert!(bright(266, 136, 64, 30), "Missing vote button");
        } else {
            assert!(bright(160, 140, 450, 312));
            assert!(
                !bright(648, 186, 16, 252),
                "Touch guide text escaped its column"
            );
        }
    }
    Ok(())
}

#[test]
fn a_drag_through_the_buy_deadline_neither_purchases_nor_shoots() -> anyhow::Result<()> {
    let mut play = competitive()?;
    let mut input = Input::default();
    advance(&mut play, &mut input, 0)?;
    input.press_key(KeyI);
    for _ in 0..(BUY_TICKS * 4 / HZ - 1) {
        advance(&mut play, &mut input, 250)?;
    }
    input.mouse = (400., 465.);
    input.inside = true;
    input.button(true);
    advance(&mut play, &mut input, 250)?;
    input.mouse = (744., 89.);
    advance(&mut play, &mut input, 100)?;
    input.button(false);
    advance(&mut play, &mut input, 50)?;
    assert_eq!(play.touch_mode(), TouchMode::Arena { team: true });
    let frame = play.finish()?.unwrap().verify()?;
    assert_eq!(frame.phase, Phase::Live);
    let actor = &frame.players[0];
    assert_eq!(actor.cash, START_CASH);
    assert_eq!(actor.weapon, Weapon::Pistol);
    assert_eq!(actor.ammo[0], spawn_ammo()[0]);
    assert_eq!(actor.ammo[Weapon::Flash as usize], 0);
    Ok(())
}
