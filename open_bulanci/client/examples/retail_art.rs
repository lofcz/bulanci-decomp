use anyhow::{ensure, Context, Result};
use bulanci_client::arena::RetailAssets;
use bulanci_client::gfx::Texture;
use image::{ColorType, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::{env, fs};

const GUTTER: u32 = 2;
const WIDTH: u32 = 1024;

#[derive(Deserialize)]
struct Source {
    resource: u32,
    #[serde(default)]
    frame: usize,
    rect: Option<[u32; 4]>,
}

#[derive(Deserialize)]
struct Recipe {
    ground: u32,
    sprites: BTreeMap<String, Source>,
}

#[derive(Serialize)]
struct Atlas {
    width: u32,
    height: u32,
    sprites: BTreeMap<String, [u32; 4]>,
}

fn ground(dir: &Path, image: &Texture) -> Result<()> {
    image::save_buffer(
        dir.join("ground.png"),
        image.rgba(),
        image.width(),
        image.height(),
        ColorType::Rgba8,
    )?;
    Ok(())
}

fn export(assets: &RetailAssets, dir: &Path) -> Result<()> {
    let source: Recipe = serde_json::from_slice(&fs::read(dir.join("art.json"))?)?;
    let floor = assets
        .texture(source.ground, 0)
        .context("missing ground texture")?;
    ground(dir, &floor)?;
    let mut sprites = Vec::new();
    for (name, data) in source.sprites {
        let image = assets
            .texture(data.resource, data.frame)
            .with_context(|| format!("cannot decode {name} resource {}", data.resource))?;
        let [left, top, width, height] = data.rect.unwrap_or([0, 0, image.width(), image.height()]);
        ensure!(
            width > 0
                && height > 0
                && left <= image.width()
                && top <= image.height()
                && width <= image.width() - left
                && height <= image.height() - top,
            "invalid source rectangle for {name}"
        );
        sprites.push((name, image, [left, top, width, height]));
    }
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
    for (name, image, [source_x, source_y, _, _]) in sprites {
        let [left, top, w, h] = atlas.sprites[&name];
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

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let game = args
        .next()
        .context("supply the path to bulanci.exe or bulanci.dat")?;
    let root = args.next().unwrap_or_else(|| "content/maps".into());
    ensure!(
        args.next().is_none(),
        "expected a game file and an optional map directory"
    );
    let assets = RetailAssets::load(Path::new(&game))?;
    let mut packs = Vec::new();
    for dir in fs::read_dir(&root)? {
        let path = dir?.path();
        if path.join("art.json").is_file() {
            packs.push(path);
        }
    }
    ensure!(
        !packs.is_empty(),
        "no art.json files found under {}",
        Path::new(&root).display()
    );
    packs.sort();
    for dir in packs {
        export(&assets, &dir).with_context(|| format!("exporting {}", dir.display()))?;
    }
    Ok(())
}
