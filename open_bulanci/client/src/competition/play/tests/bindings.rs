use super::*;
use crate::competition::controls::bindings::{Action, Wheel};

#[test]
fn editor_swaps_assignments_and_applies_them_without_replaying_the_menu_click() -> Result<()> {
    let mut play = session(None)?;
    advance(&mut play, &Input::default(), 100)?;
    let frozen = play.source.frame().unwrap().clone();
    advance(&mut play, &key(F2), 50)?;
    assert!(play.menu.as_ref().unwrap().assigning());
    advance(&mut play, &key(Enter), 50)?;
    advance(&mut play, &key(KeyH), 50)?;
    advance(&mut play, &key(Space), 50)?;
    for x in [166., 340., 590.] {
        advance(&mut play, &tap(x, 402.), 50)?;
    }
    assert_eq!(play.source.frame().unwrap(), &frozen);
    assert_eq!(play.bindings(), Bindings::default());
    advance(&mut play, &tap(600., 504.), 50)?;
    let profile = play.bindings();
    assert_eq!(profile.name(Action::Jump), "Space");
    assert_eq!(profile.name(Action::Dash), "V");
    assert!(profile.toggle_walk && profile.hold_scope);
    assert_eq!(profile.wheel, Wheel::JumpDown);
    advance(&mut play, &key(Escape), 50)?;
    assert!(play.menu.is_none());
    advance(&mut play, &key(Space), 100)?;
    let actor = &play.source.frame().unwrap().players[0];
    assert!(actor.pos.z > frozen.players[0].pos.z);
    assert!(actor.dash_until <= frozen.tick);
    assert_eq!(actor.ammo, frozen.players[0].ammo);
    let at_end = play.source.frame().unwrap().clone();
    assert_eq!(play.finish()?.unwrap().verify()?, at_end);
    Ok(())
}

#[test]
fn canceling_a_binding_keeps_the_current_wheel_and_never_opens_game_panels() -> Result<()> {
    let mut keys = Bindings::default();
    keys.wheel = Wheel::JumpBoth;
    let mut play = session(None)?.with_bindings(keys);
    advance(&mut play, &Input::default(), 100)?;
    advance(&mut play, &key(Escape), 25)?;
    advance(&mut play, &tap(417., 184.), 25)?;
    advance(&mut play, &tap(180., 501.), 25)?;
    advance(&mut play, &tap(270., 313.), 25)?;
    for code in [F3, KeyB, Escape] {
        advance(&mut play, &key(code), 25)?;
    }
    assert!(play.menu.as_ref().unwrap().assigning());
    assert!(!play.stats);
    assert!(!play.feed.hud.modal());
    advance(&mut play, &key(Escape), 25)?;
    assert!(!play.menu.as_ref().unwrap().assigning());
    assert_eq!(play.bindings(), keys);
    advance(&mut play, &key(Escape), 25)?;
    let base = play.source.frame().unwrap().players[0].pos;
    let mut wheel = Input::default();
    wheel.wheel = 1.;
    advance(&mut play, &wheel, 2)?;
    assert!(play.feed.controls.pending().jump);
    advance(&mut play, &Input::default(), 120)?;
    assert!(play.source.frame().unwrap().players[0].pos.z > base.z);
    Ok(())
}
