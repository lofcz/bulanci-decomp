use anyhow::{ensure, Result};
use bulanci_client::gfx::Texture;
use image::RgbaImage;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const GUTTER: u32 = 2;
const WIDTH: u32 = 1024;

pub fn copy_sprite(
    sheet: &mut RgbaImage,
    image: &Texture,
    (left, top): (u32, u32),
    [source_x, source_y, w, h]: [u32; 4],
) {
    for v in top - GUTTER..top + h + GUTTER {
        let row = source_y + v.saturating_sub(top).min(h - 1);
        for u in left - GUTTER..left + w + GUTTER {
            let col = source_x + u.saturating_sub(left).min(w - 1);
            let start = ((row * image.width() + col) * 4) as usize;
            let rgba = &image.rgba()[start..start + 4];
            sheet.get_pixel_mut(u, v).0.copy_from_slice(rgba);
        }
    }
}

#[derive(Serialize)]
struct Atlas {
    width: u32,
    height: u32,
    sprites: BTreeMap<String, [u32; 4]>,
}

pub fn pack(dir: &Path, mut sprites: Vec<(String, Texture, [u32; 4])>) -> Result<()> {
    sprites.sort_by_key(|(_, _, rect)| std::cmp::Reverse(rect[3]));
    let mut atlas = Atlas {
        width: WIDTH,
        height: 0,
        sprites: BTreeMap::new(),
    };
    let (mut x, mut y, mut row_height) = (0, 0, 0);
    for (name, _, [_, _, w, h]) in &sprites {
        let (w, h) = (*w, *h);
        ensure!(w + GUTTER * 2 <= WIDTH, "sprite {name} too wide");
        if x + w + GUTTER * 2 > WIDTH {
            x = 0;
            y += row_height;
            row_height = 0;
        }
        atlas
            .sprites
            .insert(name.clone(), [x + GUTTER, y + GUTTER, w, h]);
        row_height = row_height.max(h + GUTTER * 2);
        x += w + GUTTER * 2;
    }
    atlas.height = y + row_height;
    ensure!(
        (1..=4096).contains(&atlas.height),
        "invalid spritesheet height"
    );
    let mut sheet = RgbaImage::new(atlas.width, atlas.height);
    for (name, image, rect) in sprites {
        let [left, top, _, _] = atlas.sprites[&name];
        copy_sprite(&mut sheet, &image, (left, top), rect);
    }
    sheet.save(dir.join("sprites.png"))?;
    let text = serde_json::to_string_pretty(&atlas)?;
    fs::write(dir.join("atlas.json"), format!("{text}\n"))?;
    println!(
        "{}  {} sprites on {} × {}",
        dir.display(),
        atlas.sprites.len(),
        WIDTH,
        atlas.height
    );
    Ok(())
}
