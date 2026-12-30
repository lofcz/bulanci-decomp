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
    assert!(catalog::validate_assets(&assets, &catalog).is_err());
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
