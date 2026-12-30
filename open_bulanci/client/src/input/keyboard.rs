use super::Input;
use std::cell::RefCell;
use std::collections::VecDeque;
use wasm_bindgen::{prelude::wasm_bindgen, JsCast};
use winit::keyboard::KeyCode;

enum Edit {
    Insert(String),
    Press(KeyCode),
}

thread_local! {
    static EDITS: RefCell<VecDeque<Edit>> = const { RefCell::new(VecDeque::new()) };
}

#[wasm_bindgen]
pub fn ob_text_edit(action: &str, text: &str) {
    let edit = match action {
        "insert" if !text.is_empty() => Edit::Insert(text.to_owned()),
        "Backspace" => Edit::Press(KeyCode::Backspace),
        "Enter" => Edit::Press(KeyCode::Enter),
        "Escape" => Edit::Press(KeyCode::Escape),
        _ => return,
    };
    EDITS.with_borrow_mut(|edits| edits.push_back(edit));
}

pub(crate) fn apply(input: &mut Input) {
    let edit = EDITS.with_borrow_mut(VecDeque::pop_front);
    match edit {
        Some(Edit::Insert(value)) => input
            .text
            .extend(value.chars().filter(|ch| !ch.is_control())),
        Some(Edit::Press(key)) => input.pressed.push(key),
        None => (),
    }
}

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
        EDITS.with_borrow_mut(VecDeque::clear);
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
