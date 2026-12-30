use super::*;
use crate::asset::AssetServer;
use crate::generated::assets::menu::cursor::*;
use crate::gfx::Canvas;
use bulanci_core::assets::AssetFileSystem;
use std::sync::Arc;

#[test]
fn cursor_samples_one_position_per_draw_and_resets_on_deactivation() -> Result<()> {
    let server = AssetServer::new(Arc::new(AssetFileSystem::load()?));
    let tracks = Cursor::load_tracks(&server)?;
    let reticle = Texture::decode(&server.bytes(CURSOR_RETICLE))?;
    let cursor = Cursor::new(&tracks, 1);
    let mut canvas = Canvas::new();
    for sample in 0..30 {
        cursor.update(true, sample * 10, (100. + sample as f32, 80.));
    }
    cursor.draw(&mut canvas, &tracks, &reticle);
    assert_eq!(canvas.quads.len(), 5);
    canvas.clear();
    cursor.update(true, 300, (130., 80.));
    cursor.draw(&mut canvas, &tracks, &reticle);
    assert_eq!(canvas.quads.len(), 6);
    assert_eq!(canvas.quads[0].origin, [96., 77.]);
    assert_eq!(canvas.quads[5].origin, [93., 43.]);
    canvas.clear();
    cursor.update(true, 310, (131., 80.));
    cursor.draw(&mut canvas, &tracks, &reticle);
    assert_eq!(canvas.quads[0].origin, [104., 80.]);

    canvas.clear();
    cursor.update(false, 310, (130., 80.));
    cursor.draw(&mut canvas, &tracks, &reticle);
    assert!(canvas.quads.is_empty());
    cursor.update(true, 320, (0., 0.));
    cursor.update(true, 1000, (0., 0.));
    cursor.draw(&mut canvas, &tracks, &reticle);
    assert_eq!(canvas.quads.len(), 3);
    assert_eq!(canvas.quads[2].origin, [-37., -37.]);
    Ok(())
}

#[test]
fn menu_and_overlay_cursors_follow_the_same_motion_and_frame_schedule() -> Result<()> {
    use crate::app::ClientApp;
    use crate::options::Options;
    use crate::scene_runtime::{build_services, draw_items};
    use bulanci_core::scene::{FrameInput, SceneHost};

    let app = ClientApp::isolated(&Options::reference([])?)?;
    let host = SceneHost::new().unwrap();
    host.set_services(build_services(&app));
    host.preload_module(
        "cursor",
        include_bytes!("../../../paks/base_ui/lib/cursor.luau"),
    )
    .unwrap();
    host.load_module(br#"require("@cursor").mount()"#).unwrap();
    let mut menu = Canvas::new();
    let mut overlay = Canvas::new();
    for now in (4000..14000).step_by(16) {
        let x = (now % 900) as f32 - 50.;
        let y = (now % 700) as f32 - 50.;
        host.tick(
            now,
            FrameInput {
                x,
                y,
                ..Default::default()
            },
        )
        .unwrap();
        app.cursor.update(true, now, (x, y));
        menu.clear();
        overlay.clear();
        draw_items(&app, &host.draw_list(), &mut menu);
        app.cursor
            .draw(&mut overlay, &app.cursor_atlas, app.texture(CURSOR_RETICLE));
        assert_eq!(menu.quads.len(), overlay.quads.len(), "at {now}ms");
        for (a, b) in menu.quads.iter().zip(&overlay.quads) {
            assert_eq!(bytemuck::bytes_of(a), bytemuck::bytes_of(b), "at {now}ms");
        }
        assert_eq!(menu.batches.len(), overlay.batches.len());
        for (a, b) in menu.batches.iter().zip(&overlay.batches) {
            assert_eq!(a.range, b.range, "at {now}ms");
            if a.texture.width() > 1 {
                assert_eq!(a.texture.key(), b.texture.key(), "at {now}ms");
            }
        }
    }
    Ok(())
}

fn asset_directory() -> Result<std::path::PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|dir| dir.join("orig"))
        .find(|path| path.join("bulanci.exe").is_file())
        .context("missing original Bulánci assets")
}

pub(super) fn supplied_game() -> Result<RetailAssets> {
    RetailAssets::load(&asset_directory()?)
}

#[test]
fn rejects_broken_archives() {
    for bytes in [&b"MZ"[..], b"GZIP", b"GZIP\xff\xff\xff\xff\xff\xff\xff\xff"] {
        assert!(RetailAssets::from_bytes(bytes).is_err());
    }
}

#[test]
fn large_level_frames_evict_cold_tiles_and_keep_one_queue_entry_per_texture() -> Result<()> {
    let mut cache = TextureCache::new(64 * 1024 * 1024);
    let tile = Texture::from_rgba(64, 64, vec![255; 64 * 64 * 4])?;
    let key = |id| ImageKey {
        id,
        frame: 0,
        options: SpriteOptions::default(),
    };
    for id in 0..4096 {
        cache.get_or_load(key(id), || Some(tile.clone())).unwrap();
    }
    for _ in 0..8192 {
        cache.get_or_load(key(0), || None).unwrap();
    }
    assert_eq!(cache.eviction.len(), cache.entries.len());
    let background = Texture::from_rgba(800, 515, vec![255; 800 * 515 * 4])?;
    cache.get_or_load(key(4096), || Some(background)).unwrap();
    assert!(cache.entries.contains_key(&key(0)));
    assert!((1..=101).all(|id| !cache.entries.contains_key(&key(id))));
    assert!(cache.entries.contains_key(&key(102)));
    assert_eq!(cache.entries.len(), 3996);
    assert_eq!(cache.eviction.len(), cache.entries.len());
    assert_eq!(cache.bytes, 3995 * 64 * 64 * 4 + 800 * 515 * 4);
    Ok(())
}

#[test]
fn frame_cache_retains_hot_textures_and_rebuilds_evicted_frames() -> Result<()> {
    let assets = supplied_game()?;
    let track = 0x100c6;
    let frame_bytes = 55 * 62 * 4;
    assets.textures.replace(TextureCache::new(frame_bytes * 2));
    let first = assets.texture(track, 0).unwrap();
    let second = assets.texture(track, 1).unwrap();
    assert_eq!(assets.texture(track, 0).unwrap().key(), first.key());
    let red = assets.tinted(track, 0, 3).unwrap();
    assert_ne!(red.0.rgba, first.0.rgba);
    assert_eq!(assets.texture(track, 0).unwrap().key(), first.key());
    let rebuilt = assets.texture(track, 1).unwrap();
    assert_ne!(rebuilt.key(), second.key());
    assert_eq!(rebuilt.0.rgba, second.0.rgba);
    assert_eq!(assets.textures.borrow().bytes, frame_bytes * 2);
    Ok(())
}

#[test]
fn jpeg_uses_the_games_fast_integer_transform() -> Result<()> {
    let map = RetailAssets::load(&asset_directory()?.join("myLevel.eap"))?;
    let raw = map.resource(100001).context("missing level preface")?;
    let image = decode_jpeg(raw)?;
    assert_eq!((image.width(), image.height()), (800, 600));
    let rgba = &image.0.rgba;
    assert_eq!(rgba[..4], [119, 147, 186, 255]);
    assert_eq!(rgba[rgba.len() - 4..], [55, 76, 33, 255]);
    assert!(decode_jpeg(&raw[..raw.len() / 2]).is_err());
    Ok(())
}

#[test]
fn retail_animation_timing_and_palette() -> Result<()> {
    let assets = supplied_game()?;
    let metadata = assets.level_assets()?;
    let left = &metadata[&0x100c6];
    assert_eq!((left.width, left.height), (55, 62));
    assert_eq!(left.frames.len(), 8);
    assert_eq!(left.frames.iter().map(|f| f.duration_ms).sum::<u32>(), 378);
    assert_eq!(left.frames[1].offset, (-6, 0));
    assert_eq!(assets.frame_at(0x100c6, 46), 0);
    assert_eq!(assets.frame_at(0x100c6, 47), 1);
    assert_eq!(assets.frame_at(0x100c6, 377), 7);
    assert_eq!(assets.frame_at(0x100c6, 378), 0);
    assert_eq!(assets.frame_once(0x100c6, 378), 7);
    assert_eq!(assets.frame_once(0x100c6, u32::MAX), 7);
    let sprite = assets.sprite(0x100c6).unwrap();
    assert_eq!(sprite.frames[0].anchor, Some((28, 49)));
    let tinted = |color| SpriteOptions {
        color: Some(color),
        ..Default::default()
    };
    let green = sprite.rgba(0, tinted(0), None)?;
    let red = sprite.rgba(0, tinted(3), None)?;
    assert_ne!(green, red);
    assert!(green.chunks_exact(4).any(|p| p[3] == 0));
    assert!(green.chunks_exact(4).any(|p| p[3] > 0 && p[3] < 255));
    assert!(green
        .chunks_exact(4)
        .zip(red.chunks_exact(4))
        .all(|(g, r)| g[3] == r[3]));
    Ok(())
}

#[test]
fn retail_images_decode_at_their_declared_sizes() -> Result<()> {
    let assets = supplied_game()?;
    check_images(&assets)
}

#[test]
fn supplied_levels_decode_independently() -> Result<()> {
    for file in std::fs::read_dir(asset_directory()?)? {
        let path = file?.path();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("eap"))
        {
            let bytes = std::fs::read(&path)?;
            let assets = RetailAssets::from_bytes(&bytes)?;
            check_images(&assets).with_context(|| format!("checking {}", path.display()))?;
            assert_eq!(assets.level_source()?, LevelSource::from_eap(&bytes)?);
        }
    }
    Ok(())
}

fn check_images(assets: &RetailAssets) -> Result<()> {
    for (id, info) in assets.level_assets()? {
        let (class, raw) = assets.archive.get(id).unwrap();
        let image = Sprite::decode(class, raw, &assets.palette)
            .with_context(|| format!("decoding {id:#x}"))?;
        assert_eq!(
            (image.width as i32, image.height as i32),
            (info.width, info.height)
        );
        assert_eq!(image.frames.len(), info.frames.len().max(1));
        assert_eq!(
            image
                .rgba(image.frames.len() - 1, SpriteOptions::default(), None)?
                .len(),
            image.width * image.height * 4
        );
    }
    Ok(())
}
