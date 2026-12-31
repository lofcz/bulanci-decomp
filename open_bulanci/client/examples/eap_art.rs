use anyhow::{ensure, Context, Result};
use bulanci_client::arena::RetailAssets;
use bulanci_client::gfx::Texture;
use bulanci_core::arena::{interactions::Opponent, Weapon};
use bulanci_core::engine::{
    EngineSimulation, ARENA_HEIGHT, ARENA_WIDTH, PLAYER_HEIGHT, PLAYER_WIDTH,
};
use bulanci_core::layer;
use bulanci_core::levels::OpponentRequest;
use bulanci_core::levels::{LevelRuntime, LevelView, ViewKind};
use image::{imageops, Rgba, RgbaImage};
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs};

#[path = "art/atlas.rs"]
mod atlas;
#[path = "art/ground.rs"]
mod ground;
#[path = "art/matte.rs"]
mod matte;
#[path = "art/routes.rs"]
mod routes;
#[path = "art/vampires.rs"]
mod vampires;

const MAX_PIXELS: u64 = 4096 * 4096;
const SPAWN_SAMPLES: usize = 512;

#[derive(Serialize)]
struct Picture {
    name: String,
    resource: u32,
    frame: usize,
    x: i32,
    y: i32,
    layer: u8,
    depth: i32,
    animated: bool,
}

fn visible(view: &LevelView) -> bool {
    view.is_visible()
        && view.kind != ViewKind::Mine
        && view.opacity != Some(0)
        && view.x < ARENA_WIDTH
        && view.y < ARENA_HEIGHT
        && view.x.saturating_add(view.width) > 0
        && view.y.saturating_add(view.height) > 0
        && view.resource().is_some()
}

fn samples(sim: &mut EngineSimulation) -> Result<Vec<[i32; 2]>> {
    ensure!(sim.spawn_player(0, 0), "no valid spawn in original level");
    let mut centers = Vec::with_capacity(SPAWN_SAMPLES);
    for i in 0..SPAWN_SAMPLES {
        ensure!(i == 0 || sim.place_player(0), "player placement failed");
        let p = sim.player(0).unwrap().hitbox();
        centers.push([(p.x1 + p.x2) / 2, (p.y1 + p.y2) / 2]);
    }
    Ok(centers)
}

fn opponent(request: OpponentRequest) -> Result<Opponent> {
    let weapon = match request.weapon {
        n if n < 0 => None,
        n => Some(match bulanci_core::Weapon::ALL.get(n as usize) {
            Some(bulanci_core::Weapon::Pistol) => Weapon::Pistol,
            Some(bulanci_core::Weapon::Shotgun) => Weapon::Shotgun,
            Some(bulanci_core::Weapon::MachineGun) => Weapon::MachineGun,
            Some(bulanci_core::Weapon::RocketLauncher) => Weapon::Rocket,
            _ => anyhow::bail!("unsupported roaming weapon {n}"),
        }),
    };
    Ok(Opponent {
        color: (0..8)
            .contains(&request.color)
            .then_some(request.color as u8),
        hits: request.hits.max(1).try_into()?,
        speed_percent: request.speed_percent.clamp(40, 200) as u16,
        weapon,
    })
}

fn extract(game: Option<&RetailAssets>, input: &Path, work: &Path) -> Result<()> {
    let level = RetailAssets::load(input)?;
    let mut sim = EngineSimulation::new();
    let (mut runtime, mut state, spawns) =
        LevelRuntime::load_for_editor(level.level_source()?, 1, &mut sim)?;
    let portals = routes::portals(&mut runtime, &state)?;
    let mines: Vec<_> = sim
        .state
        .mines
        .iter()
        .map(|m| routes::center(m.bounds()))
        .collect();
    let vampires: Vec<_> = sim
        .state
        .players
        .iter()
        .filter(|p| p.is_vampire())
        .map(|p| routes::center(p.hitbox()))
        .collect();
    let opponents: Vec<_> = spawns
        .opponents
        .into_iter()
        .map(opponent)
        .collect::<Result<_>>()?;
    let swarm = spawns.vampires;
    let Some(game) = game else {
        fs::create_dir_all(work)?;
        let metadata = json!({"portals":portals, "mines":mines, "vampires":vampires, "swarm":swarm, "opponents":opponents});
        fs::write(
            work.join("encounters.json"),
            serde_json::to_vec_pretty(&metadata)?,
        )?;
        return Ok(());
    };
    let title = state.descriptor.title.clone();
    state.views.sort_by_key(LevelView::scene_order);

    fs::create_dir_all(work)?;
    let mut ground = RgbaImage::from_pixel(
        ARENA_WIDTH as u32,
        ARENA_HEIGHT as u32,
        Rgba([0, 0, 0, 255]),
    );
    let mut reference = ground.clone();
    let mut layers = Vec::new();
    let mut tiles = Vec::new();
    let mut pixels = 0;
    let mut variants = BTreeMap::new();
    for (i, view) in state.views.iter().filter(|v| visible(v)).enumerate() {
        let resource = view.resource().unwrap();
        let texture = game
            .view_texture(Some(&level), view)
            .with_context(|| format!("unreadable sprite {} ({resource})", view.id))?;
        let (w, h) = (texture.width(), texture.height());
        let mut image =
            RgbaImage::from_raw(w, h, texture.rgba().to_vec()).context("invalid RGBA image")?;
        if let Some(alpha) = view.opacity {
            for rgba in image.pixels_mut() {
                rgba[3] = ((u16::from(rgba[3]) * u16::from(alpha) + 127) / 255) as u8;
            }
        }
        let x = view.x;
        let y = view.y;
        let left = (-x).max(0) as u32;
        let top = (-y).max(0) as u32;
        let width = w.min((ARENA_WIDTH - x) as u32).saturating_sub(left);
        let height = h.min((ARENA_HEIGHT - y) as u32).saturating_sub(top);
        ensure!(
            width > 0 && height > 0,
            "sprite size disagrees with its view"
        );
        imageops::overlay(&mut reference, &image, i64::from(x), i64::from(y));
        if i == 0 && view.layer == layer::BACKGROUND && (width, height) == ground.dimensions() {
            ground.clone_from(&reference);
            continue;
        }
        let rect = [left, top, width, height];
        let key = (resource, view.frame, view.mask, view.opacity, rect);
        let name = match variants.entry(key) {
            std::collections::btree_map::Entry::Occupied(slot) => slot.into_mut(),
            std::collections::btree_map::Entry::Vacant(slot) => {
                pixels += u64::from(width) * u64::from(height);
                ensure!(pixels <= MAX_PIXELS, "too much artwork for one map");
                let name = format!("image_{}", view.id);
                let mut crop = imageops::crop_imm(&image, left, top, width, height).to_image();
                if matte::remove_matte(&mut crop) {
                    println!("{name}  Removed opaque sprite matte");
                }
                let tile = Texture::from_rgba(width, height, crop.into_raw())?;
                tiles.push((name.clone(), tile, [0, 0, width, height]));
                slot.insert(name)
            }
        };
        layers.push(Picture {
            name: name.clone(),
            resource,
            frame: view.frame,
            x: x.max(0),
            y: y.max(0),
            layer: view.layer,
            depth: view.depth(),
            animated: view.playing,
        });
    }
    ground.save(work.join("ground.png"))?;
    reference.save(work.join("reference.png"))?;
    if !tiles.is_empty() {
        atlas::pack(work, tiles)?;
    }
    let mut disabled = Vec::new();
    sim.state.script_obstacles.retain(|wall| {
        let b = wall.bounds;
        if b.x1 <= 0 && b.y1 <= 0 && b.x2 >= ARENA_WIDTH && b.y2 >= ARENA_HEIGHT {
            disabled.push(*wall);
            return false;
        }
        true
    });
    if !disabled.is_empty() {
        eprintln!(
            "{} could never spawn a player. Disabled {} full-playfield obstacle(s).",
            input.display(),
            disabled.len()
        );
    }
    let starts = samples(&mut sim)?;
    let report = json!({
        "title": title,
        "materials": { "ground": ground::ground(&ground) },
        "key": state.map_key(),
        "frame": [ARENA_WIDTH, ARENA_HEIGHT],
        "player": [PLAYER_WIDTH, PLAYER_HEIGHT],
        "layers": layers,
        "obstacles": sim.state.script_obstacles,
        "disabled": disabled,
        "walls": sim.state.obstacles,
        "spawns": starts,
        "portals": portals,
        "mines": mines,
        "vampires": vampires,
        "swarm": swarm,
        "opponents": opponents,
    });
    fs::write(
        work.join("layout.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    println!(
        "{title}: {} layers and {} colliders",
        layers.len(),
        sim.state.script_obstacles.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    ensure!(
        args.len() >= 3,
        "eap_art <bulanci.dat|bulanci.exe> <output> [--vampires | <maps.eap>...]\neap_art --encounters <output> <maps.eap>..."
    );
    if args[0] == Path::new("--encounters") {
        for (index, input) in args[2..].iter().enumerate() {
            extract(None, input, &args[1].join(index.to_string()))
                .with_context(|| input.display().to_string())?;
        }
        return Ok(());
    }
    let game = RetailAssets::load(&args[0])?;
    if args[2..] == [Path::new("--vampires")] {
        fs::create_dir_all(&args[1])?;
        return vampires::export(&game, &args[1]);
    }
    for (i, input) in args[2..].iter().enumerate() {
        let work = args[1].join(i.to_string());
        extract(Some(&game), input, &work).with_context(|| input.display().to_string())?;
    }
    Ok(())
}
