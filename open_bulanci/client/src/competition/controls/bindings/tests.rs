use super::super::*;
use super::*;
use crate::settings::MemoryStore;

#[test]
fn profiles_swap_conflicts_and_reject_invalid_or_duplicate_keys() {
    let store = MemoryStore::default();
    let mut keys = Bindings::default();
    for (index, (action, _, code)) in Action::ROWS.iter().enumerate() {
        assert_eq!(*action as usize, index);
        assert!(label(*code).is_some());
    }
    assert!(keys.assign(Action::Jump, Space));
    assert_eq!(keys.name(Action::Jump), "Space");
    assert_eq!(keys.name(Action::Dash), "V");
    assert!(keys.assign(Action::Fire, ShiftRight));
    assert_eq!(keys.name(Action::Walk), "Ctrl");
    assert!(!keys.assign(Action::Jump, KeyB));
    assert!(!keys.assign(Action::Fire, Digit1));
    keys.wheel = Wheel::JumpUp;
    keys.toggle_walk = true;
    keys.hold_scope = true;
    keys.save(&store);
    assert_eq!(Bindings::load(&store), keys);
    for invalid in [Escape, keys.keys[1]] {
        keys.keys[0] = invalid;
        keys.save(&store);
        assert_eq!(Bindings::load(&store), Bindings::default());
    }
    store.set_bytes(STORE_KEY, b"{");
    assert_eq!(Bindings::load(&store), Bindings::default());
}

fn tick(c: &mut Controls, f: &Frame, input: &Input) -> Command {
    c.sample(f, &f.players[0], input, false, VoteCommand::None);
    let next = c.pending();
    c.consume();
    next
}

#[test]
fn bound_inputs_share_tap_latching_and_release_for_scope_and_walk() -> anyhow::Result<()> {
    use bulanci_core::arena::{Arena, Mode, Settings};
    let mut frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    frame.players[0].weapon = Weapon::Sniper;
    let mut keys = Bindings::default();
    keys.assign(Action::Jump, Space);
    keys.assign(Action::Right, KeyT);
    keys.assign(Action::Forward, KeyR);
    keys.assign(Action::Interact, KeyJ);
    keys.assign(Action::Mark, KeyL);
    keys.assign(Action::Fire, KeyO);
    keys.hold_scope = true;
    keys.toggle_walk = true;
    let mut c = Controls::new(None);
    c.bindings = keys;
    let mut input = Input::default();
    for code in [Space, ShiftRight, KeyT, KeyR, KeyJ, KeyO, KeyL] {
        input.key(code, true);
        input.key(code, false);
    }
    input.right_pressed_at = Some((410., 320.));
    input.right_down = true;
    let press = tick(&mut c, &frame, &input);
    assert!(
        press.jump && !press.dash && press.fire && press.walk && press.interact && press.scoped
    );
    assert!(press.radio.is_some());
    assert_eq!((press.mx, press.my), (1, -1));
    input.reset();
    let held = tick(&mut c, &frame, &input);
    assert!(held.scoped && held.walk);
    assert!(!held.jump && !held.fire && !held.interact && held.radio.is_none());
    input.right_down = false;
    input.key(KeyV, true);
    input.key(ShiftLeft, true);
    let release = tick(&mut c, &frame, &input);
    assert!(!release.walk && !release.scoped && !release.jump && release.dash);
    input.reset();
    assert!(!tick(&mut c, &frame, &input).walk);
    input.key(ShiftRight, true);
    assert!(tick(&mut c, &frame, &input).walk);
    input.cancel_all();
    let interrupted = tick(&mut c, &frame, &input);
    assert!(!interrupted.walk && !interrupted.scoped);
    Ok(())
}

#[test]
fn wheel_direction_and_alt_zoom_never_consume_the_same_notch() -> anyhow::Result<()> {
    use bulanci_core::arena::{Arena, Mode, Settings};
    let frame = Arena::new(Settings::new(Mode::Tdm))?.frame;
    for (wheel, expected) in [
        (Wheel::Zoom, [false, false]),
        (Wheel::JumpUp, [false, true]),
        (Wheel::JumpDown, [true, false]),
        (Wheel::JumpBoth, [true, true]),
    ] {
        let mut c = Controls::new(None);
        c.bindings.wheel = wheel;
        for (dir, jump) in [-1., 1.].into_iter().zip(expected) {
            let mut input = Input::default();
            input.wheel = dir;
            let before = c.zoom;
            assert_eq!(tick(&mut c, &frame, &input).jump, jump);
            assert_eq!(c.zoom == before, jump);
            let before = c.zoom;
            input.key(AltLeft, true);
            assert!(!tick(&mut c, &frame, &input).jump);
            assert_ne!(before, c.zoom);
        }
    }
    Ok(())
}
