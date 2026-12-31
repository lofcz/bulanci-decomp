#![cfg(not(any(target_arch = "wasm32", target_os = "android")))]

use anyhow::{ensure, Context, Result};
use bulanci_core::arena::content;
use image::{imageops, GenericImage, RgbaImage};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;

fn flip_grid(bytes: &[u8], side: u32) -> Result<RgbaImage> {
    let source = image::load_from_memory(bytes)?.into_rgba8();
    let (width, height) = source.dimensions();
    let mut result = RgbaImage::new(width, height);
    for y in (0..height).step_by(side as usize) {
        for x in (0..width).step_by(side as usize) {
            let frame = imageops::crop_imm(&source, x, y, side, side);
            result.copy_from(&*frame, width - x - side, height - y - side)?;
        }
    }
    Ok(result)
}

fn rearrange(source: &Path) -> Result<()> {
    let studio = source.join("studio");
    fs::create_dir_all(&studio)?;
    let mut atlas: Value = serde_json::from_slice(content::read("studio/atlas.json").unwrap())?;
    let side = atlas["cell"].as_u64().unwrap() as u32;
    for key in ["actors", "gear", "jump", "weapons", "payload", "objectives"] {
        atlas[key].as_array_mut().unwrap().reverse();
        for suffix in ["", "_normals", "_depth", "_regions"] {
            let name = format!("{key}{suffix}.png");
            let bytes = content::read(&format!("studio/{name}")).context("missing sprite sheet")?;
            flip_grid(bytes, side)?.save(studio.join(name))?;
        }
    }
    for key in ["views", "motions"] {
        atlas[key].as_array_mut().unwrap().reverse();
    }
    for key in ["right_hand", "left_hand"] {
        let sockets = atlas[key].as_array_mut().unwrap();
        sockets.reverse();
        for row in sockets {
            row.as_array_mut().unwrap().reverse();
        }
    }
    fs::write(studio.join("atlas.json"), serde_json::to_vec(&atlas)?)?;
    Ok(())
}

fn render(out: &Path, mode: &str, map: &str, ticks: &str, custom: bool) -> Result<RgbaImage> {
    let name = format!("{map}-{mode}-{ticks}-{custom}.png");
    let path = out.join(name);
    let mut command = Command::new(env!("CARGO_BIN_EXE_bulanci_client"));
    command
        .env("BULANCI_MUTE", "1")
        .args([
            "--mute",
            "--headless",
            "--observer",
            "--arena",
            mode,
            "--map",
            map,
            "--ticks",
            ticks,
            "--data",
        ])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe"));
    if custom {
        command.arg("--pack").arg(out.join("reordered.pack"));
    }
    let output = command.arg("--capture").arg(&path).output()?;
    ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(image::open(path)?.into_rgba8())
}

#[test]
#[ignore = "requires a wgpu adapter and game data"]
fn shuffled_pack_matches_stock_actor_gear_payload_and_objective_pixels() -> Result<()> {
    let capture = std::env::var_os("BULANCI_CAPTURE_ATLAS");
    let out = capture
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("open-bulanci-atlas-{}", std::process::id()))
        });
    fs::create_dir(&out)?;
    let source = out.join("overrides");
    rearrange(&source)?;
    content::build(&source, &out.join("reordered.pack"))?;
    for (mode, map, tick) in [
        ("ctf", "castle", "12"),
        ("tdm", "mill", "540"),
        ("competitive", "rooftops", "1600"),
        ("royale", "grove", "1800"),
        ("lives", "fair", "1120"),
    ] {
        let baseline = render(&out, mode, map, tick, false)?;
        let packed = render(&out, mode, map, tick, true)?;
        let changed = baseline
            .pixels()
            .zip(packed.pixels())
            .filter(|(a, b)| a != b)
            .count();
        ensure!(
            changed == 0,
            "{map} at tick {tick} changed {changed} pixels, see {}",
            out.display()
        );
    }
    if capture.is_none() {
        fs::remove_dir_all(&out)?;
    }
    Ok(())
}
