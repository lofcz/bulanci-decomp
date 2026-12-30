use super::Input;
use std::cell::RefCell;
use std::collections::VecDeque;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{prelude::wasm_bindgen, JsCast};
use winit::keyboard::KeyCode;

enum Edit {
    Insert(String),
    Press(KeyCode),
    SelectAll,
    Previous,
}

thread_local! {
    static EDITS: RefCell<VecDeque<Edit>> = const { RefCell::new(VecDeque::new()) };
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
