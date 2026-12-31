use super::*;
use crate::gfx::{Rect, Texture};
use anyhow::{Context, Result};
use bulanci_core::arena::content;

#[derive(Clone, Copy)]
pub(in crate::competition::editor) struct Stamp {
    pub atlas: &'static str,
    pub uv: [f32; 4],
    pub size: Pixel,
    pub origin: [i32; 2],
}

pub(in crate::competition::editor) struct Sheet {
    pub path: &'static str,
    texture: Texture,
    preview: Rect,
    start: Option<Pixel>,
    area: Rect,
}

impl Sheet {
    pub fn open(path: &'static str) -> Result<Self> {
        let texture = Texture::decode(content::read(path).context("No such image")?)?;
        let (w, h) = (texture.width() as f32, texture.height() as f32);
        let zoom = (652. / w).min(348. / h);
        let (width, height) = (w * zoom, h * zoom);
        let preview = Rect::new(400. - width * 0.5, 271. - height * 0.5, width, height);
        Ok(Self {
            path,
            texture,
            preview,
            start: None,
            area: Rect::new(0., 0., w, h),
        })
    }

    fn width(&self) -> f32 {
        self.texture.width() as f32
    }
    fn height(&self) -> f32 {
        self.texture.height() as f32
    }

    fn local(&self, at: Pixel) -> Pixel {
        let r = self.preview;
        [
            ((at[0] - r.x) / r.width * self.width())
                .round()
                .clamp(0., self.width()),
            ((at[1] - r.y) / r.height * self.height())
                .round()
                .clamp(0., self.height()),
        ]
    }

    pub fn select(&mut self, press: Option<Pixel>, mouse: Pixel, down: bool) {
        let r = self.preview;
        if let Some([x, y]) = press {
            if (r.x..=r.x + r.width).contains(&x) && (r.y..=r.y + r.height).contains(&y) {
                self.start = Some(self.local([x, y]));
            }
        }
        if let Some([x, y]) = self.start {
            let [u, v] = self.local(mouse);
            let (w, h) = ((u - x).abs(), (v - y).abs());
            if w > 0. && h > 0. {
                self.area = Rect::new(x.min(u), y.min(v), w, h);
            } else if !down {
                self.clear();
            }
            if !down {
                self.start = None;
            }
        }
    }

    pub fn clear(&mut self) {
        self.area = Rect::new(0., 0., self.width(), self.height());
        self.start = None;
    }

    pub fn stamp(&self) -> Stamp {
        let a = self.area;
        Stamp {
            atlas: self.path,
            uv: [
                a.x / self.width(),
                a.y / self.height(),
                (a.x + a.width) / self.width(),
                (a.y + a.height) / self.height(),
            ],
            size: [a.width, a.height],
            origin: [a.x as i32, a.y as i32],
        }
    }

    fn can_add(&self, editor: &Editor) -> bool {
        Kind::Cutout.list(&editor.doc.source).is_empty() || editor.doc.map.atlas == self.path
    }

    pub(super) fn buttons(&self, editor: &Editor, b: &mut Vec<Button>) {
        b.push(Button::new([74, 508, 100, 30], "Close", Cmd::Cancel, ""));
        b.push(Button::new(
            [176, 508, 92, 30],
            "Full image",
            Cmd::FullImage,
            "Reset the selected region",
        ));
        b.push(Button::new(
            [274, 508, 86, 30],
            "Animate",
            Cmd::AnimateImage,
            "Drag a path for a moving sprite",
        ));
        b.push(Button::new(
            [365, 508, 117, 30],
            "Use floor",
            Cmd::FloorArt,
            "Use this image as the floor",
        ));
        b.push(Button::new(
            [489, 508, 110, 30],
            "Use atlas",
            Cmd::Atlas,
            "Keep the UVs and change their texture",
        ));
        b.push(
            Button::new(
                [606, 508, 120, 30],
                "Place sprite",
                Cmd::Sprite,
                "Place this region on the map",
            )
            .on(self.can_add(editor)),
        );
    }

    pub(super) fn draw(&self, editor: &Editor, c: &mut Canvas, f: &Font) {
        panel(c, [50, 37, 700, 524]);
        let label = format!("{}   x   {}", self.texture.width(), self.texture.height());
        f.text(c, 74, 60, &trim(f, self.path, 486), ACCENT);
        f.text(c, 726 - f.width(&label), 60, &label, MUTED);
        fill(c, [73, 96, 654, 350], INK);
        for y in 0..15 {
            for x in 0..28 {
                if (x + y) % 2 == 0 {
                    fill(
                        c,
                        [
                            74 + x * 24,
                            97 + y * 24,
                            24.min(652 - x * 24),
                            24.min(348 - y * 24),
                        ],
                        PLATE,
                    );
                }
            }
        }
        c.sprite(&self.texture, None, self.preview, Color::WHITE);
        let a = self.area;
        let r = self.preview;
        let s = r.width / self.width();
        c.draw_rectangle_lines(
            (r.x + a.x * s).round() as i32,
            (r.y + a.y * s).round() as i32,
            (a.width * s).round().max(1.) as i32,
            (a.height * s).round().max(1.) as i32,
            GOLD,
        );
        let stamp = format!("{} x {} px", a.width, a.height);
        let tip = if self.can_add(editor) {
            "Drag a region for a sprite. Floors use the whole image."
        } else {
            "Changing the atlas will affect every existing sprite."
        };
        f.text(
            c,
            74,
            467,
            &trim(f, tip, 491),
            if self.can_add(editor) { PAPER } else { GOLD },
        );
        f.text(c, 726 - f.width(&stamp), 467, &stamp, GOLD);
    }
}
