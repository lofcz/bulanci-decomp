use crate::gfx::{Rect, Texture};
use anyhow::{ensure, Result};

pub(super) const RELIEF_MIPS: u32 = 3;
const ALIGN: u32 = 1 << RELIEF_MIPS;
const PADDING: u32 = ALIGN / 2;

pub(super) fn bounds(sheet: &Texture, source: Rect) -> Option<Rect> {
    trim(sheet, source, PADDING)
}

fn trim(sheet: &Texture, source: Rect, padding: u32) -> Option<Rect> {
    if [source.x, source.y, source.width, source.height]
        .iter()
        .any(|v| *v < 0. || v.fract() != 0.)
        || source.x + source.width > sheet.width() as f32
        || source.y + source.height > sheet.height() as f32
    {
        return Some(source);
    }
    let (left, top) = (source.x as u32, source.y as u32);
    let (w, h) = (source.width as u32, source.height as u32);
    let (mut x0, mut x1, mut y0, mut y1) = (w, 0, h, 0);
    for y in 0..h {
        let start = (((top + y) * sheet.width() + left) * 4) as usize;
        let row = sheet.0.rgba[start..start + w as usize * 4].chunks_exact(4);
        if let Some(first) = row.clone().position(|p| p[3] != 0) {
            let last = row.rev().position(|p| p[3] != 0).unwrap();
            x0 = x0.min(first as u32);
            x1 = x1.max(w - last as u32);
            y0 = y0.min(y);
            y1 = y + 1;
        }
    }
    if x0 >= x1 {
        return None;
    }
    x0 = x0.saturating_sub(padding);
    x1 = (x1 + padding).min(w);
    y0 = y0.saturating_sub(padding);
    y1 = (y1 + padding).min(h);
    Some(Rect::new(
        (left + x0) as f32,
        (top + y0) as f32,
        (x1 - x0) as f32,
        (y1 - y0) as f32,
    ))
}

pub(super) fn placement(screen: Rect, source: Rect, bounds: Rect) -> Rect {
    let a = screen.width / source.width;
    let b = screen.height / source.height;
    Rect::new(
        screen.x + (bounds.x - source.x) * a,
        screen.y + (bounds.y - source.y) * b,
        bounds.width * a,
        bounds.height * b,
    )
}

#[derive(Clone, Copy)]
struct Tile {
    original: Rect,
    ink: Rect,
    source: Rect,
    packed: [u32; 2],
}

impl Tile {
    fn new(sheet: &Texture, original: Rect) -> Option<Self> {
        let ink = trim(sheet, original, 0)?;
        let low = |a: f32| ((a as u32 / ALIGN).saturating_sub(1) * ALIGN) as f32;
        let high = |a: f32| (((a as u32).div_ceil(ALIGN) + 1) * ALIGN) as f32;
        let x = low(ink.x).max(original.x);
        let y = low(ink.y).max(original.y);
        let right = high(ink.x + ink.width).min(original.x + original.width);
        let bottom = high(ink.y + ink.height).min(original.y + original.height);
        Some(Self {
            original,
            ink,
            source: Rect::new(x, y, right - x, bottom - y),
            packed: [x as u32, y as u32],
        })
    }

    fn translated(&self, mut rect: Rect) -> Rect {
        rect.x += self.packed[0] as f32 - self.source.x;
        rect.y += self.packed[1] as f32 - self.source.y;
        rect
    }

    fn gutter(&self) -> [u32; 4] {
        let ink = self.ink;
        let area = self.source;
        [
            ink.x - area.x,
            ink.y - area.y,
            area.x + area.width - ink.x - ink.width,
            area.y + area.height - ink.y - ink.height,
        ]
        .map(|margin| if margin < ALIGN as f32 { ALIGN } else { 0 })
    }
}

#[derive(Clone)]
pub(super) struct Grid {
    size: [u32; 2],
    output: [u32; 2],
    tiles: Vec<Option<Tile>>,
}

impl Grid {
    pub fn new(sheet: &Texture, cell: u32) -> Self {
        let size = [sheet.width(), sheet.height()];
        let cols = size[0] / cell;
        let rows = size[1] / cell;
        let mut tiles = Vec::with_capacity((cols * rows) as usize);
        for y in 0..rows {
            for x in 0..cols {
                let area = Rect::new(
                    (x * cell) as f32,
                    (y * cell) as f32,
                    cell as f32,
                    cell as f32,
                );
                tiles.push(Tile::new(sheet, area));
            }
        }
        let mut result = Self {
            size,
            output: size,
            tiles,
        };
        if cell.is_multiple_of(ALIGN) {
            result.repack();
        }
        result
    }

    fn repack(&mut self) {
        let mut pieces: Vec<_> = self
            .tiles
            .iter()
            .enumerate()
            .filter_map(|(i, tile)| {
                let tile = tile.as_ref()?;
                let from = tile.source;
                let [left, top, right, bottom] = tile.gutter();
                Some((
                    i,
                    left + from.width as u32 + right,
                    top + from.height as u32 + bottom,
                ))
            })
            .collect();
        let Some(widest) = pieces.iter().map(|(_, w, _)| *w).max() else {
            return;
        };
        pieces.sort_by_key(|&(_, w, h)| std::cmp::Reverse((h, w)));
        let mut origins = vec![[0, 0]; self.tiles.len()];
        let mut best = self.size[0] * self.size[1];
        for width in (widest..=self.size[0]).step_by((ALIGN * 4) as usize) {
            let (mut x, mut y, mut h) = (0, 0, 0);
            let mut used = 0;
            for &(i, w, height) in &pieces {
                if x + w > width {
                    y += h;
                    x = 0;
                    h = 0;
                }
                origins[i] = [x, y];
                h = h.max(height);
                x += w;
                used = used.max(x);
            }
            let height = y + h;
            let area = used * height;
            if area < best && height <= self.size[0].max(self.size[1]) {
                best = area;
                self.output = [used, height];
                for (tile, pos) in self.tiles.iter_mut().zip(&origins) {
                    if let Some(tile) = tile {
                        let [left, top, ..] = tile.gutter();
                        tile.packed = [pos[0] + left, pos[1] + top];
                    }
                }
            }
        }
    }

    pub fn pack(&self, image: Texture) -> Result<Texture> {
        ensure!(
            [image.width(), image.height()] == self.size,
            "mismatched relief dimensions"
        );
        if self.size == self.output {
            return Ok(image);
        }
        let [w, h] = self.output;
        let mut pixels = vec![0; (w * h * 4) as usize];
        for tile in self.tiles.iter().flatten() {
            let from = tile.source;
            let [x, y] = tile.packed;
            let count = from.width as usize * 4;
            for dy in 0..from.height as u32 {
                let src = ((from.y as u32 + dy) * image.width() + from.x as u32) as usize * 4;
                let dst = ((y + dy) * w + x) as usize * 4;
                pixels[dst..dst + count].copy_from_slice(&image.0.rgba[src..src + count]);
            }
        }
        Texture::from_rgba(w, h, pixels)
    }

    pub fn silhouette(&self, id: usize) -> (Rect, f32) {
        let Some(tile) = self.tiles[id] else {
            return (Rect::new(0., 0., 0., 0.), 0.);
        };
        (
            tile.translated(tile.ink),
            tile.ink.x - tile.original.x + tile.ink.width,
        )
    }

    pub fn place(&self, id: usize, target: Rect) -> Option<(Rect, Rect)> {
        let tile = self.tiles[id]?;
        if self.size == self.output {
            return Some((tile.original, target));
        }
        let source = tile.source;
        Some((
            tile.translated(source),
            placement(target, tile.original, source),
        ))
    }
}

#[cfg(test)]
mod tests;
