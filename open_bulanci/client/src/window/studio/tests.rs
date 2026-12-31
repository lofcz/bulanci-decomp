use super::*;
use egui::{pos2, vec2, Key, PointerButton};
use winit::{
    event::{DeviceId, ElementState, MouseButton, MouseScrollDelta, TouchPhase},
    keyboard::{Key as Logical, KeyCode, PhysicalKey},
};

fn cursor(x: f64, y: f64) -> WindowEvent {
    WindowEvent::CursorMoved {
        device_id: DeviceId::dummy(),
        position: PhysicalPosition::new(x, y),
    }
}

fn button(state: ElementState) -> WindowEvent {
    WindowEvent::MouseInput {
        device_id: DeviceId::dummy(),
        state,
        button: MouseButton::Left,
    }
}

fn input(bridge: &mut Bridge) -> RawInput {
    RawInput {
        events: bridge.take_events(),
        ..Default::default()
    }
}

#[test]
fn rapid_native_drag_starts_moves_and_releases_at_the_right_scaled_coordinates() {
    let mut bridge = Bridge::default();
    let context = egui::Context::default();
    let frame = |bridge: &mut Bridge| {
        let mut state = Default::default();
        let mut output = context.run_ui(input(bridge), |ui| {
            let (_, response) =
                ui.allocate_exact_size(vec2(220., 120.), egui::Sense::click_and_drag());
            state = (
                ui.input(|i| i.pointer.interact_pos().unwrap_or_default()),
                response.clicked(),
                response.drag_started(),
                response.drag_stopped(),
            );
        });
        output.textures_delta.clear();
        state
    };
    frame(&mut bridge);
    bridge.receive(&cursor(60., 100.), 2.);
    bridge.receive(&button(ElementState::Pressed), 2.);
    bridge.receive(&cursor(80., 100.), 2.);
    bridge.receive(&cursor(300., 100.), 2.);
    bridge.receive(&button(ElementState::Released), 2.);
    bridge.receive(&cursor(400., 100.), 2.);
    assert_eq!(frame(&mut bridge), (pos2(30., 50.), false, false, false));
    assert_eq!(frame(&mut bridge), (pos2(150., 50.), false, true, false));
    assert_eq!(frame(&mut bridge), (pos2(150., 50.), false, false, true));
    assert_eq!(frame(&mut bridge), (pos2(200., 50.), false, false, false));
}

#[test]
fn layouts_deliver_local_text_and_logical_undo_without_losing_physical_keys() {
    let mut bridge = Bridge::default();
    let context = egui::Context::default();
    let mut label = String::new();
    let mut frame = |bridge: &mut Bridge| {
        let mut output = context.run_ui(input(bridge), |ui| {
            ui.text_edit_singleline(&mut label).request_focus();
        });
        output.textures_delta.clear();
        label.clone()
    };
    frame(&mut bridge);
    bridge.keystroke(
        &Logical::Character("ě".into()),
        PhysicalKey::Code(KeyCode::Digit2),
        Some("ě"),
        true,
        false,
    );
    assert!(matches!(
        bridge.events.first(),
        Some(Event::Key { key: Key::Num2, .. })
    ));
    assert_eq!(frame(&mut bridge), "ě");
    bridge.modify(Modifiers::COMMAND);
    bridge.local_text = Some("žluťoučký".into());
    bridge.keystroke(
        &Logical::Character("v".into()),
        PhysicalKey::Code(KeyCode::KeyV),
        Some("v"),
        true,
        false,
    );
    assert_eq!(frame(&mut bridge), "ěžluťoučký");
    bridge.keystroke(
        &Logical::Character("\u{1a}".into()),
        PhysicalKey::Code(KeyCode::KeyY),
        Some("\u{1a}"),
        true,
        false,
    );
    assert!(matches!(bridge.take_events().as_slice(),
        [Event::Key{key:Key::Z,physical_key:Some(Key::Y),modifiers,..}] if modifiers.command));
}

#[test]
fn losing_focus_releases_drag_buttons_and_does_not_repeat_a_drop() {
    let mut bridge = Bridge::default();
    bridge.receive(&cursor(16., 32.), 1.);
    bridge.receive(&button(ElementState::Pressed), 1.);
    bridge.modify(Modifiers::SHIFT);
    bridge.receive(&WindowEvent::Focused(false), 1.);
    assert_eq!(bridge.modifiers, Modifiers::NONE);
    assert_eq!(bridge.pointer, None);
    assert!(bridge.buttons.is_empty());
    assert!(bridge.take_events().iter().any(|e| matches!(
        e,
        Event::PointerButton {
            pressed: false,
            button: PointerButton::Primary,
            ..
        }
    )));
    let file = PathBuf::from("Polštářový háj.pack");
    bridge.receive(&WindowEvent::HoveredFile(file.clone()), 1.);
    bridge.receive(&WindowEvent::HoveredFile(file.clone()), 1.);
    assert_eq!(bridge.hovered.len(), 1);
    bridge.receive(&WindowEvent::DroppedFile(file.clone()), 1.);
    assert!(bridge.hovered.is_empty());
    assert_eq!(bridge.dropped.len(), 1);
    assert_eq!(bridge.dropped[0].path(), file);
}

#[test]
fn native_wheel_keeps_notches_distinct_from_scaled_pan_and_pinch() {
    let mut bridge = Bridge::default();
    let wheel = |delta| WindowEvent::MouseWheel {
        device_id: DeviceId::dummy(),
        delta,
        phase: TouchPhase::Moved,
    };
    bridge.receive(&wheel(MouseScrollDelta::LineDelta(0., 1.)), 2.);
    bridge.receive(
        &wheel(MouseScrollDelta::PixelDelta(PhysicalPosition::new(
            40., -16.,
        ))),
        2.,
    );
    bridge.receive(
        &WindowEvent::PinchGesture {
            device_id: DeviceId::dummy(),
            delta: 0.25,
            phase: TouchPhase::Moved,
        },
        2.,
    );
    assert!(matches!(bridge.take_events().as_slice(),[
        Event::MouseWheel {unit:egui::MouseWheelUnit::Line,delta:step,..},
        Event::MouseWheel {unit:egui::MouseWheelUnit::Point,delta:pan,..},
        Event::Zoom(1.25)
    ] if *step==vec2(0.,1.) && *pan==vec2(20.,-8.)));
}

#[test]
fn copy_then_paste_in_one_event_burst_uses_the_updated_selection() {
    let mut bridge = Bridge {
        local_text: Some("old".into()),
        ..Default::default()
    };
    bridge.modify(Modifiers::COMMAND);
    for (letter, code) in [("c", KeyCode::KeyC), ("v", KeyCode::KeyV)] {
        bridge.keystroke(
            &Logical::Character(letter.into()),
            PhysicalKey::Code(code),
            Some(letter),
            true,
            false,
        );
    }
    let first = bridge.take_events();
    assert!(first.contains(&Event::Copy));
    assert!(!first.iter().any(|e| matches!(e, Event::Paste(_))));
    bridge.local_text = Some("new\r\ntext".into());
    assert_eq!(bridge.take_events(), [Event::Paste("new\ntext".into())]);
}

#[test]
fn preedit_converts_byte_offsets_to_character_ranges() {
    let text = "Příliš".to_owned();
    assert_eq!(
        preedit(&text, Some((1, 5))),
        ImeEvent::Preedit {
            text,
            active_range_chars: Some(1..3)
        }
    );
}
