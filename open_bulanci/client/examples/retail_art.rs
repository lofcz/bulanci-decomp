use anyhow::{ensure, Context, Result};
use bulanci_client::arena::RetailAssets;
use bulanci_client::gfx::Texture;
use image::{ColorType, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::{env, fs};

#[path = "art/atlas.rs"]
mod atlas;
#[path = "art/vampires.rs"]
mod vampires;
use atlas::{copy_sprite, GUTTER};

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
    #[serde(default)]
    clips: BTreeMap<String, Vec<u32>>,
    #[serde(default)]
    vampires: bool,
}

#[derive(Deserialize)]
struct Track {
    #[serde(default)]
    frames: u32,
    #[serde(default)]
    duration_ms: u32,
    #[serde(default)]
    moves: Vec<[i32; 3]>,
}

#[derive(Serialize)]
struct Clip {
    width: u32,
    height: u32,
    frames: Vec<[i32; 5]>,
}

fn clip(
    assets: &RetailAssets,
    output: &Path,
    resources: &[u32],
    stock: &BTreeMap<u32, Track>,
) -> Result<Clip> {
    let mut images: Vec<Texture> = Vec::new();
    let mut sequence = Vec::new();
    let (mut dx, mut dy, mut start) = (0, 0, 0);
    for &id in resources {
        let track = stock
            .get(&id)
            .with_context(|| format!("unknown animation {id}"))?;
        for i in 0..track.frames {
            let frame = assets
                .texture(id, i as usize)
                .context("invalid animation frame")?;
            let index = images
                .iter()
                .position(|a| a.rgba() == frame.rgba())
                .unwrap_or_else(|| {
                    images.push(frame);
                    images.len() - 1
                });
            let end = start + (i + 1) * track.duration_ms / track.frames;
            sequence.push((index, end, dx, dy));
            for &[step, x, y] in &track.moves {
                if step == i as i32 + 1 {
                    dx += x;
                    dy += y;
                }
            }
        }
        start += track.duration_ms;
    }
    let first = images.first().context("empty animation")?;
    let (w, h) = (first.width(), first.height());
    let stride = w + GUTTER * 2;
    let pitch = h + GUTTER * 2;
    let count = images.len() as u32;
    let cols = count.min(2048 / stride);
    ensure!(
        cols > 0 && count.div_ceil(cols) * pitch <= 4096,
        "{} frames exceed atlas limits",
        count
    );
    let mut sheet = RgbaImage::new(stride * cols, pitch * count.div_ceil(cols));
    let origin = |index: usize| {
        let i = index as u32;
        (i % cols * stride + GUTTER, i / cols * pitch + GUTTER)
    };
    for (index, image) in images.iter().enumerate() {
        ensure!(
            (w, h) == (image.width(), image.height()),
            "animation changes dimensions"
        );
        copy_sprite(&mut sheet, image, origin(index), [0, 0, w, h]);
    }
    sheet.save(output)?;
    let frames = sequence
        .into_iter()
        .map(|(index, end, dx, dy)| {
            let (x, y) = origin(index);
            [end as i32, x as i32, y as i32, dx, dy]
        })
        .collect();
    Ok(Clip {
        width: w,
        height: h,
        frames,
    })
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
    if source.vampires {
        vampires::export(assets, dir)?;
    }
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
    if !source.clips.is_empty() {
        let stock = serde_json::from_str(include_str!("../../core/src/levels/stock.json"))?;
        let mut clips = BTreeMap::new();
        for (name, ids) in source.clips {
            ensure!(
                !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "invalid animation name"
            );
            let output = dir.join(format!("{name}.png"));
            let track =
                clip(assets, &output, &ids, &stock).with_context(|| format!("exporting {name}"))?;
            clips.insert(name, track);
        }
        fs::write(
            dir.join("clips.json"),
            format!("{}\n", serde_json::to_string_pretty(&clips)?),
        )?;
    }
    atlas::pack(dir, sprites)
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
