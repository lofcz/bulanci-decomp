use super::*;
use bulanci_core::arena::combat::HEIGHT;

#[test]
fn clip_brush_keeps_a_painted_barrier_solid_without_drawing_a_second_wall() {
    use bulanci_core::arena::Point;
    use serde_json::json;
    let mut source = Map::source(0);
    for field in ["cutouts", "scenery", "parts", "lights", "solids", "brushes"] {
        source[field] = json!([]);
    }
    let build = |source: &serde_json::Value| {
        let map = Map::preview(source).unwrap();
        let open = map.fits(Point::new(192, 192, 0));
        let geometry = Geometry::new(&Scenery {
            preview: Some(std::sync::Arc::new(map)),
            ..Scenery::default()
        });
        (geometry.indices.len(), open)
    };
    let floor = build(&source);
    source["solids"] = json!([[[128, 128, 0], [256, 256, 64], "Flat", "Brick"]]);
    let visible = build(&source);
    source["brushes"] = json!([{"shape":"clip","solid":0,"replace":true}]);
    let painted = build(&source);
    assert!(floor.1 && !visible.1 && !painted.1);
    assert!(floor.0 < visible.0);
    assert_eq!(floor.0, painted.0);
}

#[test]
fn gate_windows_never_shine_through_neighboring_masonry() {
    let map = map_by_slug("castle");
    let mut mesh = Builder::default();
    for item in map.scenery.iter().filter(|item| item.solid.is_some()) {
        models::model(&item.mesh).unwrap().instance(&mut mesh, item);
    }
    let geometry = mesh.finish();
    let mut panes = 0;
    for batch in geometry.models {
        if !batch
            .indices
            .clone()
            .any(|i| geometry.vertices[geometry.indices[i as usize] as usize].surface == 23)
        {
            continue;
        }
        for index in batch.instances {
            let [x, y, z] = geometry.instances[index as usize]
                .transform([0., 0.105, 0.5])
                .map(|v| v.round() as i32);
            assert!(
                !map.solids
                    .iter()
                    .any(|wall| (wall.min.x..wall.max.x).contains(&x)
                        && (wall.min.y..wall.max.y).contains(&y)
                        && (wall.min.z..wall.top(x, y)).contains(&z)),
                "buried window at {x},{y},{z}"
            );
            panes += 1;
        }
    }
    assert!(panes > 0);
}

#[test]
fn castle_runners_span_the_walkable_surface_in_all_four_directions() {
    let mut directions = std::collections::HashSet::new();
    let map = map_by_slug("castle");
    for (i, solid) in map.solids.iter().enumerate() {
        if solid.ramp == Ramp::Flat {
            continue;
        }
        directions.insert(solid.ramp);
        let mut mesh = Builder::default();
        for brush in map.brushes.iter().filter(|b| b.solid == Some(i as u16)) {
            mesh.brush(brush, map);
        }
        let mut edges = [0; 2];
        for v in mesh
            .vertices
            .iter()
            .filter(|v| v.surface == super::runner::RUNNER)
        {
            let [x, y, z] = v.pos;
            assert!(v.normal[2] > 0.9);
            assert_eq!(z, solid.top(x as i32, y as i32) as f32);
            assert!(matches!(v.uv[0], 0. | 1.));
            edges[v.uv[0] as usize] += 1;
        }
        assert_eq!(edges, [2, 2]);
    }
    assert_eq!(directions.len(), 4);
}

#[test]
fn market_arch_stones_clear_players_and_stay_under_the_walkway() {
    let map = map_by_slug("fair");
    let mut spans = 0;
    for (index, deck) in map
        .solids
        .iter()
        .enumerate()
        .filter(|(_, s)| s.material == Material::Stone && s.min.z > 0)
    {
        let mut mesh = Builder::default();
        for item in map
            .scenery
            .iter()
            .filter(|item| item.solid == Some(index as u16) && item.mesh == "portal")
        {
            models::model(&item.mesh).unwrap().instance(&mut mesh, item);
        }
        let geometry = mesh.finish();
        for batch in geometry.models {
            for i in batch.instances {
                for j in batch.indices.clone() {
                    let vertex = &geometry.vertices[geometry.indices[j as usize] as usize];
                    let z = geometry.instances[i as usize].transform(vertex.pos)[2];
                    assert!(
                        z > HEIGHT as f32 && z < deck.max.z as f32,
                        "arch block at {z} outside the opening under {deck:?}"
                    );
                }
                spans += 1;
            }
        }
    }
    assert!(spans > 0);
}

#[test]
fn warehouse_markings_stay_below_feet_and_contact_shadows() {
    let map = map_by_slug("mill");
    let mut center = false;
    for (i, deck) in map
        .solids
        .iter()
        .enumerate()
        .filter(|(_, s)| s.material == Material::Steel && s.ramp == Ramp::Flat && s.min.z > 0)
    {
        let mut mesh = Builder::default();
        for brush in map.brushes.iter().filter(|b| b.solid == Some(i as u16)) {
            mesh.brush(brush, map);
        }
        for vertex in mesh.vertices {
            let offset = vertex.pos[2] - deck.max.z as f32;
            assert!(
                offset > 0. && offset < 1.,
                "paint at {offset} above the deck"
            );
            center = true;
        }
    }
    assert!(center);
}

#[test]
fn waterfront_roofs_and_banners_never_intrude_on_the_play_area() {
    for slug in ["castle", "mill", "fair"] {
        let map = map_by_slug(slug);
        let mut scenery = Builder::default();
        for item in map
            .scenery
            .iter()
            .filter(|m| m.solid.is_none() && m.light.is_none() && m.canopy == 0)
        {
            models::model(&item.mesh)
                .unwrap()
                .instance(&mut scenery, item);
        }
        for brush in map
            .brushes
            .iter()
            .filter(|b| b.solid.is_none() && b.light.is_none())
        {
            scenery.brush(brush, map);
        }
        let mut sides = [false; 4];
        let mut check = |p: Vec3| {
            let [x, y, z] = p;
            if z < 32. {
                return;
            }
            let exterior = [x < 0., x > map.width as f32, y < 0., y > map.height as f32];
            assert!(
                exterior.into_iter().any(|side| side),
                "{} {:?}",
                map.name,
                p
            );
            for (active, on_side) in sides.iter_mut().zip(exterior) {
                *active |= on_side;
            }
        };
        let geometry = scenery.finish();
        for i in geometry.terrain {
            check(geometry.vertices[geometry.indices[i as usize] as usize].pos);
        }
        for model in geometry.models {
            for i in model.instances {
                for j in model.indices.clone() {
                    let point = geometry.vertices[geometry.indices[j as usize] as usize].pos;
                    check(geometry.instances[i as usize].transform(point));
                }
            }
        }
        assert!(sides.into_iter().all(|side| side));
    }
}

#[test]
fn atlas_cutouts_keep_shared_normals_uvs_and_weighted_wind_edges() {
    use bulanci_core::arena::scenery::{Cutout, CutoutFx};
    let mut image = Cutout {
        fx: CutoutFx::Wind,
        origin: [32., 38., 2.],
        size: [16., 32.],
        uv: [0.5, 0.25, 1., 0.75],
        ..Cutout::default()
    };
    let mut quad = Builder::default();
    quad.cutout(&image);
    image.vertices = quad
        .vertices
        .iter()
        .map(|v| [v.pos[0], v.pos[1], v.pos[2], v.uv[0], v.uv[1]])
        .collect();
    image.indices = quad.indices.clone();
    let mut indexed = Builder::default();
    indexed.cutout(&image);
    assert_eq!(quad.indices, indexed.indices);
    for (i, (q, v)) in quad.vertices.iter().zip(&indexed.vertices).enumerate() {
        assert_eq!(
            (q.pos, q.normal, q.uv, q.tint, q.surface),
            (v.pos, v.normal, v.uv, v.tint, v.surface)
        );
        assert_eq!(v.tint[3], if i < 2 { 255 } else { 0 });
        assert_eq!(v.normal, [0., 1., 0.]);
    }
}

#[test]
fn grounded_patch_normals_meet_the_floor_without_flattening_the_crest() {
    use bulanci_core::arena::scenery::Cutout;
    let slope = |cast_shadow| {
        let mut mesh = Builder::default();
        mesh.cutout(&Cutout {
            cast_shadow,
            vertices: vec![
                [0., 0., 0., 0., 0.],
                [24., 0., 0., 1., 0.],
                [0., 24., 12., 0., 1.],
            ],
            indices: vec![0, 1, 2],
            ..Default::default()
        });
        mesh.vertices
    };
    let patch = slope(false);
    let separate = slope(true);
    assert_eq!(patch[0].normal, UP);
    assert_eq!(patch[1].normal, UP);
    assert_ne!(patch[2].normal, UP);
    assert!(separate.iter().all(|v| v.normal == patch[2].normal));
}

#[test]
fn translucent_images_keep_painted_order_across_cells_and_culled_gaps() {
    use bulanci_core::arena::scenery::Cutout;
    let mut scene = Builder::default();
    for (layer, x) in [315., 0., 980., -290., -261.].into_iter().enumerate() {
        scene.image(&Cutout {
            roof: layer != 1,
            origin: [x, 0., 42.],
            size: [45., 32.],
            tint: [layer as u8, 0, 0],
            ..Cutout::default()
        });
    }
    let geometry = scene.finish();
    let mut ranges = Vec::new();
    Chunk::overlays(
        &geometry.chunks[..geometry.overlays],
        Camera::default(),
        &Scenery::default(),
        |r| ranges.push(r),
    );
    assert_eq!(ranges.len(), 2);
    let order = ranges
        .into_iter()
        .flatten()
        .step_by(6)
        .map(|index| {
            let vertex = geometry.indices[index as usize];
            geometry.vertices[vertex as usize].tint[0]
        })
        .collect::<Vec<_>>();
    assert_eq!(order, [0, 3, 4]);
}

#[test]
fn projected_images_can_skip_shadows_without_disappearing_from_the_color_pass() {
    let chunks = [true, false, true]
        .into_iter()
        .enumerate()
        .map(|(i, cast)| {
            let at = i as u32 * 3;
            Chunk::new([0.; 3], [8.; 3], at..at + 3, None, cast)
        })
        .collect::<Vec<_>>();
    let scene = Scenery::default();
    let mut ranges = Vec::new();
    Chunk::visible(&chunks, Camera::default(), &scene, |r| ranges.push(r));
    assert_eq!(ranges, [0..9]);
    ranges.clear();
    Chunk::intact(&chunks, &scene, |r| ranges.push(r));
    assert_eq!(ranges, [6..9, 0..3]);
}
