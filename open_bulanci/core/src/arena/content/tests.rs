use super::*;
use crate::arena::{map::Map, net::LocalView, Match, Mode, Pilot, Settings};
use serde_json::json;

fn copy() -> serde_json::Value {
    let mut source = Map::source(0);
    source["id"] = json!(Map::count());
    source["slug"] = json!("workshop");
    source["name"] = json!("Paper Harbor");
    source
}

#[test]
fn playtest_uses_the_working_geometry_through_player_filtering_and_releases_it() -> Result<()> {
    let source = copy();
    let test = playtest(&source)?;
    assert_eq!(test.map().name, "Paper Harbor");
    let handle = std::sync::Arc::downgrade(&test.0);
    let mut game = Match::playtest(Settings::new(Mode::Tdm), test)?;
    game.assign(Pilot::human(0, "Editor"))?;
    let mut view = LocalView::default();
    for _ in 0..24 {
        let live = game.step()?;
        let (_, visible, _) = view.sample(live, 0, None);
        ensure!(visible.map().name == "Paper Harbor");
        assert!(std::ptr::eq(live.map(), visible.map()));
    }
    assert!(game.finish()?.is_none());
    drop(game);
    drop(view);
    assert!(handle.upgrade().is_none());
    assert!(find("workshop").is_none());
    Ok(())
}

#[test]
fn playtest_checks_part_models_and_every_frame_against_the_actual_sheet() -> Result<()> {
    let mut source = Map::source(find("retail_eight_bit").unwrap());
    playtest(&source)?;
    let cel = &mut source["interactions"]["animations"][0]["frames"][0];
    cel[1] = json!(3072);
    let err = playtest(&source).unwrap_err();
    assert!(err.to_string().contains("invalid animation atlas"), "{err}");

    let mut source = copy();
    source["parts"][0]["mesh"] = json!("lost-crate");
    let err = playtest(&source).unwrap_err();
    assert!(err.to_string().contains("lost-crate"), "{err}");
    Ok(())
}

#[test]
fn artwork_has_one_kind_of_owner_while_cutouts_may_span_several_solids() -> Result<()> {
    let mut source = copy();
    source["props"] = json!([[[16, 16, 0], "Pillow", 37]]);
    source["cutouts"] = json!([{"solid":0,"solids":[1,2]}]);
    let map = Map::preview(&source)?;
    assert!(map.cutouts[0].covered_solids().eq([0, 1, 2]));
    assert_eq!(
        map.scenery.len(),
        source["scenery"].as_array().unwrap().len()
    );
    for (field, item) in [
        ("scenery", json!({"mesh":"crate","solid":0,"part":0})),
        ("scenery", json!({"mesh":"crate","light":0,"part":0})),
        ("brushes", json!({"shape":"runner","solid":0,"light":0})),
        ("cutouts", json!({"solids":[2,1],"part":0})),
    ] {
        let mut bad = source.clone();
        bad[field] = json!([item]);
        let error = Map::preview(&bad).unwrap_err();
        assert!(error.to_string().contains("conflicting owners"), "{error}");
    }
    Ok(())
}

#[test]
fn invalid_authoring_data_fails_before_it_can_replace_the_current_map() -> Result<()> {
    let mut source = copy();
    source["solids"][0][1][0] = source["solids"][0][0][0].clone();
    assert!(playtest(&source).is_err());
    let mut source = copy();
    source["spawns"][0][0] = json!([-1, 12, 0]);
    assert!(playtest(&source).is_err());
    let mut source = copy();
    source["walkable"] = json!([9999]);
    assert!(playtest(&source).is_err());
    Ok(())
}

#[test]
fn custom_packs_validate_new_meshes_routes_and_network_identity() -> Result<()> {
    let mut source = copy();
    source["scenery"][0]["mesh"] = json!("workshop/packing-case");
    let mut assets = active().assets.clone();
    compiler::replace(&mut assets, &source)?;
    let catalog = catalog::catalog(&assets)?;
    assert!(catalog::validate_assets(&assets, &catalog, tuning()).is_err());
    let mesh = assets["studio/props/crate.obms"].clone();
    assets.insert("meshes/workshop/packing-case.obms".into(), mesh);
    let mut bytes = format::encode(&assets)?;
    let packed = Bytes::copy_from_slice(&bytes);
    let extent = packed.as_ptr_range();
    let new = Library::open(packed, true)?;
    for item in new.assets.values().filter(|v| !v.is_empty()) {
        assert!(extent.contains(&item.as_ptr()));
    }
    let overlay = new.assets.clone();
    for (name, data) in &overlay {
        assert_eq!(data.as_ptr(), new.assets[name].as_ptr());
    }
    let added = new.maps.last().unwrap().level(&new.assets)?;
    assert_eq!(added.id, Map::count());
    assert_eq!(added.slug, "workshop");
    assert_eq!(added.name, "Paper Harbor");
    assert_eq!(
        added.route(added.flags[0], added.flags[1]),
        Map::get(0).route(added.flags[0], added.flags[1])
    );
    assert_ne!(new.wire, wire_id());
    assert_ne!(new.simulation, simulation_id());
    *bytes.last_mut().unwrap() ^= 1;
    assert!(Library::open(bytes.into(), true).is_err());
    Ok(())
}

#[test]
fn pack_mesh_ids_are_unambiguous_on_case_insensitive_filesystems() -> Result<()> {
    let model = active().assets["studio/props/crate.obms"].clone();
    let mut assets = Entries::new();
    assets.insert("studio/props/crate.obms".into(), model.clone());
    assets.insert("meshes/harbor/crate.obms".into(), model.clone());
    assets.insert("meshes/crate.obms".into(), model.clone());
    format::encode(&assets)?;
    let invalid = [
        ("meshes/harbor/Crate.obms", model.clone()),
        ("meshes/loose crate.obms", model),
        (
            "meshes/crate.obms",
            active().assets["studio/props/sign.obms"].clone(),
        ),
    ];
    for (name, data) in invalid {
        let mut sources = assets.clone();
        sources.insert(name.into(), data);
        let error = format::encode(&sources).unwrap_err();
        assert!(error.to_string().contains(name), "{error}");
    }
    Ok(())
}

#[test]
fn rotations_follow_replaced_slots_and_reject_bad_defaults() -> Result<()> {
    let mut assets = active().assets.clone();
    let mut source = copy();
    let slot = Mode::Ctf.default_map();
    source["id"] = json!(slot);
    compiler::replace(&mut assets, &source)?;
    let maps = catalog::catalog(&assets)?;
    let picks = rotation(&assets, &maps)?;
    assert_eq!(maps[picks[Mode::Ctf as usize] as usize].slug, "workshop");
    assert_eq!(
        picks[Mode::BattleRoyale as usize],
        Mode::BattleRoyale.default_map()
    );
    assets.insert(
        "rotation.json".into(),
        Bytes::from_static(br#"{"tdm":"workshop"}"#),
    );
    assert_eq!(rotation(&assets, &maps)?[Mode::Tdm as usize], slot);
    for invalid in [
        r#"{"tdm":"missing"}"#,
        r#"{"ctf":"workshop","cft":"workshop"}"#,
        r#"{"other":"workshop"}"#,
    ] {
        assets.insert("rotation.json".into(), Bytes::from(invalid));
        assert!(rotation(&assets, &maps).is_err());
    }
    Ok(())
}

#[test]
fn standalone_sources_round_trip_without_stock_maps_or_navigation_sidecars() -> Result<()> {
    use std::fs;
    let root = std::env::temp_dir().join(format!(
        "arena-export-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    fs::create_dir(&root)?;
    let source = root.join("workshop.json");
    let first = root.join("first.pack");
    let unpacked = root.join("export");
    let second = root.join("second.pack");
    let mut value = copy();
    value["id"] = json!(0);
    fs::write(&source, serde_json::to_vec_pretty(&value)?)?;
    standalone(&source, &first)?;
    let before = id();
    let preview = describe(&first)?;
    assert_eq!(
        preview.maps,
        vec![(0, "workshop".into(), "Paper Harbor".into())]
    );
    assert_ne!(preview.id, before);
    assert_eq!(id(), before);
    assert!(mounted_path().is_none());
    export(Some(&first), &unpacked)?;
    assert!(export(Some(&first), &unpacked).is_err());
    assert!(!unpacked.join("navigation").exists());
    assert!(!unpacked.join("maps/mill.json").exists());
    assert!(unpacked.join("maps/workshop.json").is_file());
    standalone(&unpacked, &second)?;
    assert!(fs::read(&first)? == fs::read(&second)?);
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn the_map_browser_reads_custom_badges_and_rejects_out_of_bounds_art() -> Result<()> {
    let mut files = active().assets.clone();
    compiler::replace(&mut files, &copy())?;
    let path = "maps/workshop/badge.json";
    let levels = catalog::catalog(&files)?;
    assert!(levels.last().unwrap().badge.is_none());
    let icon = json!({"color":[200,100,50],"strokes":[[[-10,0],[10,0]]],"dots":[[1,2,2.5]]});
    files.insert(path.into(), serde_json::to_vec(&icon)?.into());
    let levels = catalog::catalog(&files)?;
    let workshop = levels.last().unwrap();
    let badge = workshop.badge.as_ref().unwrap();
    assert_eq!(badge.dots, vec![(1, 2, 2.5)]);
    assert_eq!(badge.strokes[0][1], (10, 0));
    let mut broken = icon;
    broken["strokes"][0][1][1] = json!(12);
    files.insert(path.into(), serde_json::to_vec(&broken)?.into());
    assert!(catalog::catalog(&files).is_err());
    Ok(())
}

#[test]
fn malformed_tuning_fails_both_compilation_and_mount() -> Result<()> {
    use std::fs;
    let root = std::env::temp_dir().join(format!("arena-tuning-{}", std::process::id()));
    fs::create_dir(&root)?;
    let source = root.join("source");
    fs::create_dir(&source)?;
    let output = root.join("match.pack");
    fs::write(&output, b"preserve")?;
    for (name, field, value, reason) in [
        ("movement.json", "/gravity", json!(129), "gravity"),
        ("weapons.json", "/grenade/gravity", json!(63), "gravity"),
        (
            "weapons.json",
            "/machine_gun/gun/recoil",
            json!([0, 1001]),
            "recoil",
        ),
    ] {
        let mut files = active().assets.clone();
        let mut config: serde_json::Value = serde_json::from_slice(&files[name])?;
        *config.pointer_mut(field).unwrap() = value;
        let data = serde_json::to_vec(&config)?;
        let path = source.join(name);
        fs::write(&path, &data)?;
        let error = build(&source, &output).unwrap_err();
        assert!(format!("{error:#}").contains(reason), "{error:#}");
        assert_eq!(fs::read(&output)?, b"preserve");
        fs::remove_file(path)?;
        files.insert(name.into(), data.into());
        let error = mount_bytes(format::encode(&files)?).unwrap_err();
        assert!(format!("{error:#}").contains(reason), "{error:#}");
    }
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn tuning_respects_the_limits_used_by_prediction_and_ballistics() -> Result<()> {
    use crate::arena::combat::Tuning;
    for (name, field, value) in [
        ("movement.json", "/run_speed", 0),
        ("movement.json", "/dash_cooldown_ticks", 1),
        ("movement.json", "/dash_transfer_percent", 101),
        ("movement.json", "/dash_mass_grams", 0),
        ("movement.json", "/dash_impact_damage", 0),
        ("weapons.json", "/aim/movement_start_percent", 95),
        ("weapons.json", "/pistol/fire_ticks", 0),
        ("weapons.json", "/machine_gun/gun/damage", 65),
        ("weapons.json", "/shotgun/gun/tagging_percent", -1),
        ("weapons.json", "/rocket/blast/radius", 0),
        ("weapons.json", "/grenade/speed", 0),
        ("weapons.json", "/grenade/sleep_speed", 3000),
        ("weapons.json", "/grenade/elasticity", 91),
        ("weapons.json", "/grenade/breakthrough_percent", 101),
        ("weapons.json", "/grenade/carry_percent", 201),
        ("weapons.json", "/grenade/kick_percent", 101),
        ("weapons.json", "/grenade/kick_lift_percent", -1),
        ("weapons.json", "/grenade/max_flight_ticks", 100),
        ("weapons.json", "/grenade/min_flight_ticks", 0),
        ("weapons.json", "/grenade/smoke_fuse_ticks", 75),
        ("weapons.json", "/grenade/body_damage", 101),
    ] {
        let mut files = active().assets.clone();
        let mut config: serde_json::Value = serde_json::from_slice(&files[name])?;
        *config.pointer_mut(field).unwrap() = json!(value);
        files.insert(name.into(), serde_json::to_vec(&config)?.into());
        assert!(Tuning::load(&files).is_err(), "{name} {field}");
    }
    Ok(())
}

#[test]
fn shared_surfaces_follow_the_pack_and_only_edited_materials_stay_local() -> Result<()> {
    use crate::arena::map::Material;
    let mut files = active().assets.clone();
    let path = "materials/surfaces.json";
    let mut profiles: Vec<crate::arena::map::materials::Surface> =
        serde_json::from_slice(&files[path])?;
    let wood = profiles
        .iter_mut()
        .find(|s| s.material == Material::Timber)
        .unwrap();
    wood.penetration = 0;
    wood.toughness = 211;
    files.insert(path.into(), serde_json::to_vec(&profiles)?.into());
    let mut source = copy();
    let local = source["surfaces"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["material"] == "Steel")
        .unwrap();
    local["penetration"] = json!(189);
    let source = Map::source_for_export(source)?;
    assert_eq!(source["surfaces"].as_array().unwrap().len(), 1);
    compiler::replace(&mut files, &source)?;
    for level in catalog::catalog(&files)? {
        let map = level.level(&files)?;
        let wood = map.surface(Material::Timber);
        assert_eq!((wood.penetration, wood.toughness), (0, 211), "{}", map.slug);
        assert_eq!(
            map.surface(Material::Steel).penetration == 189,
            map.slug == "workshop"
        );
    }
    assert_ne!(Map::get(0).surface(Material::Timber).penetration, 0);
    let mut invalid = source;
    let profile = invalid["surfaces"][0].clone();
    invalid["surfaces"].as_array_mut().unwrap().push(profile);
    assert!(Map::preview(&invalid).is_err());
    assert!(playtest(&invalid).is_err());
    assert!(Map::source_for_export(invalid).is_err());
    profiles
        .iter_mut()
        .find(|p| p.material == Material::Steel)
        .unwrap()
        .friction = 101;
    files.insert(path.into(), serde_json::to_vec(&profiles)?.into());
    let maps = catalog::catalog(&files)?;
    assert!(maps.last().unwrap().level(&files).is_err());
    Ok(())
}

#[test]
fn lighting_comes_from_the_candidate_pack_before_mount() -> Result<()> {
    let mut files = active().assets.clone();
    let mut source = copy();
    source["theme"] = json!("BlueHour");
    compiler::replace(&mut files, &source)?;
    let levels = catalog::catalog(&files)?;
    let entry = levels.last().unwrap();
    assert!(entry.level(&files).is_err());
    let path = "lighting/BlueHour.json";
    let mut rig: serde_json::Value = serde_json::from_slice(&files["lighting/Mill.json"])?;
    rig["lamps"] = json!(-0.2);
    files.insert(path.into(), serde_json::to_vec(&rig)?.into());
    assert!(entry.level(&files).is_err());
    rig["lamps"] = json!(2.5);
    rig["sun"] = json!([0.24, 0.85]);
    files.insert(path.into(), serde_json::to_vec(&rig)?.into());
    let map = entry.level(&files)?;
    assert_eq!(map.lighting.lamps, 2.5);
    assert_eq!(map.lighting.sun, [0.24, 0.85]);
    assert!(Map::preview(&source).is_err());
    Ok(())
}
