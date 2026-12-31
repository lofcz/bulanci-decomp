use super::super::super::play::{Media, Play, Source};
use super::*;
use crate::{gfx::Rect, input::TouchMode};
use bulanci_core::arena::{combat::spawn_ammo, rules::Vote, Mode, Point, Settings, VoteCommand};
use std::time::Duration;
use winit::{event::TouchPhase::*, keyboard::KeyCode::*};

const SILENT: Media<'static> = Media {
    audio: None,
    assets: None,
};

fn practice() -> anyhow::Result<Play> {
    let source = Source::play(Settings::new(Mode::Tdm), "Terry", false, None, None, None)?;
    Play::new(source, "Terry".into(), SILENT, None, None)
}

fn advance(play: &mut Play, input: &mut Input, ms: u64) -> anyhow::Result<()> {
    assert!(!play.update(SILENT, input, Duration::from_millis(ms), None)?);
    input.reset();
    input.set_touch_mode(play.touch_mode());
    Ok(())
}

fn ready() -> Frame {
    let players = (0..4)
        .map(|id| {
            let mut p = Actor {
                id,
                team: id % 2,
                connected: true,
                ..Default::default()
            };
            p.spawn(Point::new(360 + 70 * i32::from(id), 260, 0), 0);
            p
        })
        .collect();
    Frame {
        players,
        mode: Mode::Competitive,
        phase: Phase::Live,
        ..Default::default()
    }
}

fn click(x: f32, y: f32) -> Input {
    let mut input = Input::default();
    input.mouse = (x, y);
    input.inside = true;
    input.button(true);
    input.button(false);
    input
}

#[test]
fn scaled_touch_taps_between_ticks_equip_the_tapped_weapon_once_without_shooting(
) -> anyhow::Result<()> {
    let mut play = practice()?;
    let mut input = Input::default();
    let viewport = Rect::viewport(2000, 1200);
    advance(&mut play, &mut input, 0)?;
    assert_eq!(play.touch_mode(), TouchMode::Arena { team: true });
    for (n, (x, y)) in [(410., 566.), (256., 423.)].into_iter().enumerate() {
        let point = (viewport.x + 2. * x, viewport.y + 2. * y);
        input.touch(n as u64, Started, point, viewport);
        input.touch(n as u64, Ended, point, viewport);
        advance(&mut play, &mut input, 1)?;
        if n == 0 {
            assert_eq!(play.touch_mode(), TouchMode::Pointer);
        }
    }
    for _ in 0..4 {
        advance(&mut play, &mut input, 1)?;
    }
    assert_eq!(play.touch_mode(), TouchMode::Arena { team: true });
    advance(&mut play, &mut input, 12)?;
    let tape = play.finish()?.unwrap();
    let frame = tape.verify()?;
    assert_eq!(frame.tick, 1);
    assert_eq!(frame.players[0].weapon, Weapon::Sniper);
    assert_eq!(frame.players[0].ammo, spawn_ammo());
    Ok(())
}

mod armory;

#[test]
fn dragging_off_a_card_or_closing_while_held_never_fires_or_equips() -> anyhow::Result<()> {
    let mut play = practice()?;
    let mut input = Input::default();
    input.press_key(KeyI);
    advance(&mut play, &mut input, 18)?;
    assert_eq!(play.touch_mode(), TouchMode::Pointer);
    input.mouse = (256., 291.);
    input.button(true);
    advance(&mut play, &mut input, 18)?;
    input.mouse = (787., 420.);
    advance(&mut play, &mut input, 18)?;
    input.button(false);
    advance(&mut play, &mut input, 18)?;
    assert_eq!(play.touch_mode(), TouchMode::Pointer);
    input.mouse = (400., 291.);
    input.button(true);
    advance(&mut play, &mut input, 18)?;
    input.press_key(Escape);
    advance(&mut play, &mut input, 18)?;
    input.mouse = (521., 111.);
    advance(&mut play, &mut input, 30)?;
    input.button(false);
    advance(&mut play, &mut input, 20)?;
    assert_eq!(play.touch_mode(), TouchMode::Arena { team: true });
    let frame = play.finish()?.unwrap().verify()?;
    assert_eq!(frame.players[0].weapon, Weapon::Pistol);
    assert_eq!(frame.players[0].ammo, spawn_ammo());
    Ok(())
}

#[test]
fn cards_and_number_keys_match_all_inventory_slots_and_allow_a_reloading_pistol() {
    let keys = [
        Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Digit0,
    ];
    let mut frame = ready();
    frame.players[0].ammo[0] = 0;
    frame.players[0].reload_ready = pistol_reload();
    for (key, weapon) in keys.into_iter().zip(Weapon::ALL) {
        let (x, y) = origin(weapon);
        let mut input = Input::default();
        input.press_key(key);
        for pick in [
            input,
            click((x + WIDTH / 2) as f32, (y + HEIGHT / 2) as f32),
        ] {
            let mut hud = Hud::default();
            hud.update(&frame, 0, &click(397., 566.));
            assert!(hud.panel == Panel::Weapons);
            hud.update(&frame, 0, &pick);
            assert_eq!(hud.chosen_weapon(), Some(weapon));
            assert!(hud.panel == Panel::Play);
            hud.update(&frame, 0, &Input::default());
            assert!(hud.chosen_weapon().is_none() && !hud.modal());
        }
    }
}

#[test]
fn unavailable_cancelled_and_vote_inputs_cannot_select_or_fire() {
    let mut frame = ready();
    frame.players[0].ammo[Weapon::Shotgun as usize] = 0;
    frame.objectives.vote = Vote::proposal(&frame, 2, VoteCommand::Map(2));
    let mut hud = Hud::default();
    hud.update(&frame, 0, &click(397., 566.));
    let mut invalid = Input::default();
    invalid.press_key(Digit2);
    let mut cancelled = click(256., 423.);
    cancelled.pointer_cancelled = true;
    for input in [invalid, cancelled, click(256., 291.)] {
        assert_eq!(hud.update(&frame, 0, &input), VoteCommand::None);
        assert!(hud.panel == Panel::Weapons && hud.chosen_weapon().is_none());
    }
    assert_eq!(hud.update(&frame, 0, &click(284., 150.)), VoteCommand::Yes);
    assert!(hud.panel == Panel::Weapons && hud.chosen_weapon().is_none());
    hud.update(&frame, 0, &click(702., 205.));
    assert!(hud.panel == Panel::Play && hud.chosen_weapon().is_none());
    hud.update(&frame, 0, &click(397., 566.));
    frame.players[0].hp = 0;
    hud.follow(0, Some(2));
    hud.update(&frame, 0, &click(397., 566.));
    assert!(hud.panel == Panel::Play && hud.chosen_weapon().is_none());
}

#[test]
fn weapon_sprite_crops_stay_on_their_own_rows_with_visible_pixels() -> anyhow::Result<()> {
    let cast = Cast::load()?;
    for weapon in Weapon::ALL {
        let (sheet, rect) = cast.weapon_icon(weapon);
        assert!(rect.x >= 0. && rect.x + rect.width <= sheet.width() as f32);
        assert!(rect.y >= 0. && rect.y + rect.height <= sheet.height() as f32);
        assert!(rect.width > 1. && rect.height > 1.);
    }
    Ok(())
}

#[test]
fn release_outside_the_window_cannot_equip_the_previous_hover_target() {
    let frame = ready();
    let mut hud = Hud::default();
    hud.update(&frame, 0, &click(397., 566.));
    let mut input = Input::default();
    input.mouse = (256., 423.);
    input.inside = true;
    input.button(true);
    hud.update(&frame, 0, &input);
    input.reset();
    input.inside = false;
    input.button(false);
    hud.update(&frame, 0, &input);
    assert!(hud.panel == Panel::Weapons && hud.chosen_weapon().is_none());
}

#[test]
fn selecting_by_keyboard_while_dragging_survives_until_the_command_tick() -> anyhow::Result<()> {
    let mut play = practice()?;
    let mut input = Input::default();
    input.press_key(KeyI);
    advance(&mut play, &mut input, 1)?;
    input.mouse = (400., 291.);
    input.inside = true;
    input.button(true);
    advance(&mut play, &mut input, 1)?;
    input.press_key(Digit7);
    advance(&mut play, &mut input, 1)?;
    input.mouse = (510., 152.);
    advance(&mut play, &mut input, 17)?;
    input.button(false);
    advance(&mut play, &mut input, 20)?;
    let frame = play.finish()?.unwrap().verify()?;
    assert_eq!(frame.players[0].weapon, Weapon::Sniper);
    assert_eq!(frame.players[0].ammo, spawn_ammo());
    Ok(())
}
