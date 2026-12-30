use super::*;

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
    let green = sprite.rgba(0, Some(0), None)?;
    let red = sprite.rgba(0, Some(3), None)?;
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
            image.rgba(image.frames.len() - 1, None, None)?.len(),
            image.width * image.height * 4
        );
    }
    Ok(())
}
