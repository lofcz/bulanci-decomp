use crate::font::BitmapFontProvider;
use crate::gfx::{Canvas, Color};
use crate::input::Input;
use crate::network::NetworkClient;
use bulanci_core::transport::MAX_CHAT;
use std::collections::VecDeque;
use std::io;
use winit::keyboard::KeyCode;

const CHAT_LIFETIME_MS: u64 = 8_000;
const VISIBLE_MESSAGES: usize = 5;

#[derive(Default)]
pub struct Chat {
    editor: Option<String>,
    lines: VecDeque<(u64, String)>,
}

impl Chat {
    pub fn push(&mut self, sender: &str, message: String, now: u64) {
        if self.lines.len() == VISIBLE_MESSAGES {
            self.lines.pop_front();
        }
        self.lines.push_back((now, format!("{sender}  {message}")));
    }
    pub fn input(&mut self, input: &Input, network: &mut NetworkClient) -> io::Result<bool> {
        let enter = input.just_pressed(KeyCode::Enter) || input.just_pressed(KeyCode::NumpadEnter);
        let Some(text) = &mut self.editor else {
            if enter {
                self.editor = Some(String::new());
            }
            return Ok(enter);
        };
        if input.just_pressed(KeyCode::Escape) {
            self.editor = None;
        } else if enter {
            if !text.trim().is_empty() {
                network.send_chat(text.trim())?;
            }
            self.editor = None;
        } else {
            if input.just_pressed(KeyCode::Backspace) {
                text.pop();
            }
            for ch in input.text.chars().filter(|c| !c.is_control()) {
                if text.len() + ch.len_utf8() <= MAX_CHAT {
                    text.push(ch);
                }
            }
        }
        Ok(true)
    }
    pub fn draw(&self, canvas: &mut Canvas, fonts: &BitmapFontProvider, now: u64) {
        let mut y = 420;
        let mut line = |text: &str, color| {
            let mut shown = text;
            let font = fonts.pick(14);
            while font.measure(shown, 0) > 743. {
                let Some((idx, _)) = shown.char_indices().nth(1) else {
                    break;
                };
                shown = &shown[idx..];
            }
            canvas.draw_rectangle(
                18,
                y - 16,
                font.measure(shown, 0) as i32 + 12,
                21,
                Color::new(0, 0, 0, 165),
            );
            fonts.draw_text(canvas, shown, 24., y as f32, 14, color, 0);
            y -= 22;
        };
        if let Some(editor) = &self.editor {
            line(&format!("> {editor}_"), Color::new(255, 215, 100, 255));
        }
        for (start, message) in self.lines.iter().rev() {
            if self.editor.is_none() && now.saturating_sub(*start) > CHAT_LIFETIME_MS {
                break;
            }
            line(message, Color::WHITE);
        }
    }
}
