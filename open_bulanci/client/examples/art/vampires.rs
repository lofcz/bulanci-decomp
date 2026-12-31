use anyhow::{ensure, Context, Result};
use bulanci_client::arena::RetailAssets;
use bulanci_client::gfx::Texture;
use bulanci_core::{
    arena::interactions::vampire::{tile, BURST, FALL, FOOT, HEIGHT, SIZE, WALK, WIDTH},
    engine::EngineSimulation,
    Position, DOWN, LEFT, NO_OWNER, RIGHT, UP,
};
use image::{Pixel, Rgba, RgbaImage};
use std::ops::Range;
use std::path::Path;

fn strip(
    sheet: &mut RgbaImage,
    image: &Texture,
    cell: [u32; 2],
    origin: Position,
    rows: Range<u32>,
) -> Result<()> {
    ensure!(
        origin.x >= 0
            && origin.y >= 0
            && origin.x as u32 + image.width() <= WIDTH
            && origin.y as u32 + rows.end <= HEIGHT,
        "actor sprite extends beyond its cell"
    );
    for y in rows {
        for x in 0..image.width() {
            let at = ((image.width() * y + x) * 4) as usize;
            let source = Rgba(image.rgba()[at..at + 4].try_into()?);
            if source.0[3] != 0 {
                sheet
                    .get_pixel_mut(cell[0] + origin.x as u32 + x, cell[1] + origin.y as u32 + y)
                    .blend(&source);
            }
        }
    }
    Ok(())
}

pub fn export(assets: &RetailAssets, dir: &Path) -> Result<()> {
    let mut sheet = RgbaImage::new(SIZE[0], SIZE[1]);
    for facing in [LEFT, RIGHT, UP, DOWN] {
        let mut sim = EngineSimulation::new();
        sim.add_player(32, 0, WIDTH as i32 / 2, FOOT as i32 - 31);
        let actor = sim.player_mut(32).context("missing vampire slot")?;
        actor.facing_dir = facing;
        ensure!(
            u32::from(actor.weapon.last_frame()) + 1 == BURST,
            "invalid firing track"
        );
        for i in 0..WALK + BURST {
            let cell = tile(facing, i);
            actor.walk_frame = if i < WALK { i as u8 } else { 0 };
            let gun_frame = if i < WALK { 0 } else { i - WALK };
            let gun = assets
                .texture(actor.weapon.track(facing), gun_frame as usize)
                .context("missing machine gun")?;
            let body = assets
                .tinted(actor.body_track(), actor.walk_frame as usize, actor.color)
                .context("missing vampire")?;
            let split = match facing {
                LEFT => gun.height() / 2 - 7,
                RIGHT => gun.height() / 2 + 5,
                UP => gun.height(),
                _ => 0,
            };
            strip(&mut sheet, &gun, cell, actor.weapon_origin(), 0..split)?;
            strip(
                &mut sheet,
                &body,
                cell,
                actor.body_origin(),
                0..body.height(),
            )?;
            strip(
                &mut sheet,
                &gun,
                cell,
                actor.weapon_origin(),
                split..gun.height(),
            )?;
        }
        ensure!(sim.hit(32, NO_OWNER, facing), "expected vampire death");
        for death in &sim.state.deaths {
            for i in 0..FALL {
                if u64::from(i) * 71 > death.duration_ms {
                    break;
                }
                let frame = assets.frame_once(death.track, i * 71);
                let image = assets
                    .tinted(death.track, frame, death.color)
                    .context("missing death or ghost")?;
                strip(
                    &mut sheet,
                    &image,
                    tile(facing, WALK + BURST + i),
                    death.pos,
                    0..image.height(),
                )?;
            }
        }
    }
    sheet.save(dir.join("vampires.png"))?;
    Ok(())
}
