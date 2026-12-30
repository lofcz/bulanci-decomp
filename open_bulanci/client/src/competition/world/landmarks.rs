use super::{Color, Rect, Scene, Texture, HEIGHT, WIDTH};
use bulanci_core::arena::{content, destruction, interactions::State};
use std::cell::RefCell;
use std::collections::VecDeque;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests_gpu;

const CACHE_BYTES: usize = 64 << 20;

#[derive(Default)]
struct Sheets {
    entries: VecDeque<(String, Texture)>,
    bytes: usize,
}

impl Sheets {
    fn get(&mut self, path: &str) -> Option<Texture> {
        if let Some(i) = self.entries.iter().position(|(key, _)| key == path) {
            let item = self.entries.remove(i)?;
            let texture = item.1.clone();
            self.entries.push_front(item);
            return Some(texture);
        }
        let texture = Texture::decode(content::read(path)?).ok()?;
        self.bytes += texture.rgba().len();
        while self.bytes > CACHE_BYTES && !self.entries.is_empty() {
            self.bytes -= self.entries.pop_back()?.1.rgba().len();
        }
        self.entries.push_front((path.to_owned(), texture.clone()));
        Some(texture)
    }
}

thread_local! {
    static SHEETS: RefCell<Sheets> = RefCell::default();
}

impl Scene {
    pub(super) fn landmarks(&mut self, seed: u64, state: &State, damage: &destruction::State) {
        for i in 0..self.scenery.level().interactions.animations.len() {
            let clip = &self.scenery.level().interactions.animations[i];
            let Some(frame) = clip.sample(self.tick, seed, state, damage) else {
                continue;
            };
            let feet = clip.anchor + frame.offset;
            let [x, y] = self.camera.project(feet);
            let scale = f32::from(clip.scale) * self.camera.zoom * 0.001;
            let src = Rect::new(
                f32::from(frame.left),
                f32::from(frame.top),
                f32::from(clip.width),
                f32::from(clip.height),
            );
            let w = src.width * scale;
            let h = src.height * scale;
            if x + w * 0.5 <= 0.0 || x - w * 0.5 >= WIDTH as f32 || y < 0.0 || y - h > HEIGHT as f32
            {
                continue;
            }
            if let Some(texture) = SHEETS.with_borrow_mut(|s| s.get(&clip.texture)) {
                let dst = Rect::new(x - w * 0.5, y - h, w, h);
                self.billboard(&texture, Some(src), dst, Color::WHITE, feet);
            }
        }
    }
}
