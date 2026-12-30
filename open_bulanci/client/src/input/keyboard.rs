use super::Input;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{prelude::wasm_bindgen, JsCast};
use winit::keyboard::KeyCode;

enum Edit {
    Insert(String),
    Press(KeyCode),
    SelectAll,
    ControlEnter,
    Previous,
}

thread_local! {
    static EDITS: RefCell<VecDeque<Edit>> = const { RefCell::new(VecDeque::new()) };
    static BLURRED: Cell<bool> = const { Cell::new(false) };
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn ob_window_blur() {
    clear();
    BLURRED.set(true);
}

pub(super) fn take_blur() -> bool {
    BLURRED.replace(false)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn ob_text_edit(action: &str, text: &str) {
    let edit = match action {
        "insert" if !text.is_empty() => Edit::Insert(text.to_owned()),
        "Backspace" => Edit::Press(KeyCode::Backspace),
        "Delete" => Edit::Press(KeyCode::Delete),
        "ArrowLeft" => Edit::Press(KeyCode::ArrowLeft),
        "ArrowRight" => Edit::Press(KeyCode::ArrowRight),
        "Home" => Edit::Press(KeyCode::Home),
        "End" => Edit::Press(KeyCode::End),
        "Insert" => Edit::Press(KeyCode::Insert),
        "Tab" => Edit::Press(KeyCode::Tab),
        "ShiftTab" => Edit::Previous,
        "SelectAll" => Edit::SelectAll,
        "Enter" => Edit::Press(KeyCode::Enter),
        "ControlEnter" => Edit::ControlEnter,
        "F1" => Edit::Press(KeyCode::F1),
        "F2" => Edit::Press(KeyCode::F2),
        "Escape" => Edit::Press(KeyCode::Escape),
        _ => return,
    };
    EDITS.with_borrow_mut(|edits| edits.push_back(edit));
}

pub(crate) fn next_edit() -> Option<Input> {
    let edit = EDITS.with_borrow_mut(VecDeque::pop_front)?;
    let mut input = Input::default();
    match edit {
        Edit::Insert(mut value) => {
            value.retain(|ch| !ch.is_control());
            input.text = value;
        }
        Edit::Press(key) => input.key(key, true),
        Edit::SelectAll => {
            input.key(KeyCode::ControlLeft, true);
            input.key(KeyCode::KeyA, true);
        }
        Edit::ControlEnter => {
            input.key(KeyCode::ControlLeft, true);
            input.key(KeyCode::Enter, true);
        }
        Edit::Previous => {
            input.key(KeyCode::ShiftLeft, true);
            input.key(KeyCode::Tab, true);
        }
    }
    Some(input)
}

pub(crate) fn clear() {
    EDITS.with_borrow_mut(VecDeque::clear);
}

#[test]
fn browser_blur_discards_old_edits_and_preserves_new_shortcuts() {
    let mut input = Input::default();
    input.key(KeyCode::Space, true);
    ob_text_edit("insert", "old");
    ob_text_edit("Enter", "");
    ob_window_blur();
    ob_text_edit("ControlEnter", "");
    ob_text_edit("F1", "");
    assert!(input.take_browser_blur());
    assert!(!input.down(KeyCode::Space) && input.focus_lost);
    input.key(KeyCode::KeyX, true);
    assert!(!input.take_browser_blur() && input.down(KeyCode::KeyX));
    let command = next_edit().unwrap();
    assert!(command.down(KeyCode::ControlLeft) && command.just_pressed(KeyCode::Enter));
    assert!(next_edit().unwrap().just_pressed(KeyCode::F1));
    assert!(next_edit().is_none());
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn focus(mode: Option<&str>, tapped: bool) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Some(editor) = document
        .get_element_by_id("typing")
        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };
    if let Some(mode) = mode {
        let _ = editor.set_attribute("inputmode", mode);
        if tapped {
            let _ = editor.focus();
        }
    } else {
        clear();
        let _ = editor.remove_attribute("inputmode");
        if document
            .active_element()
            .is_some_and(|active| active.id() == "typing")
        {
            if let Some(canvas) = document.get_element_by_id("canvas") {
                let _ = canvas.unchecked_into::<web_sys::HtmlElement>().focus();
            }
        }
    }
}
