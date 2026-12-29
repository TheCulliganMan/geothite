use std::collections::HashSet;
use std::time::Duration;

use bevy::prelude::{
    App, Assets, IVec2, Mesh, StandardMaterial, Time, Transform, UVec2, Vec2, Vec3, Visibility,
};
use crystal_render_api::{VisualSourceRegion, VisualTile, VisualTileSource, VisualWorldFrame};

use super::models::Form;
use super::sites::{self, EXHIBITS, Site};
use crate::{
    ReducedMotion, TerrainCacheKey, TerrainRevisionCache, VoxelViewSettings, VoxelViewStatus,
};

#[test]
fn each_street_has_its_own_work_and_no_board_is_claimed_twice() {
    let towns: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../planning/minnesota/revisions/streets-v01/sites.json"
    ))
    .expect("authored street locations");
    let mut boards = HashSet::new();
    let mut colors = HashSet::new();
    for exhibit in EXHIBITS {
        assert!(towns.get(exhibit.town).is_some(), "{}", exhibit.town);
        assert!(colors.insert(exhibit.design.colors));
        for address in exhibit.boards {
            assert!(boards.insert((exhibit.town, address)));
        }
    }
    for town in towns.as_object().expect("street index").keys() {
        assert!(boards.iter().any(|(name, _)| name == town), "{town}");
    }
}

#[test]
fn artwork_has_finite_faces_and_moving_parts_keep_their_pivots() {
    for (design, item) in EXHIBITS.iter().enumerate() {
        let form = item.design.form;
        let site = Site {
            design,
            base: Vec3::new(24., 18., 0.),
            phase: 1.1,
        };
        for model in [form.pedestal(), item.design.moving()] {
            let count = model.positions.len();
            assert_eq!(count, model.colors.len());
            assert_eq!(count, model.normals.len());
            assert_eq!(count, model.uvs.len());
            assert!(count > 0 && count < 4096);
            assert!(model.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                model.normals.iter().all(|&n| Vec3::from(n).is_normalized()),
                "{}",
                item.town
            );
            assert!(model.indices.iter().all(|&i| (i as usize) < count));
        }
        let base = site.pose(Vec3::X, 8., false, 0.);
        assert_eq!(base, site.pose(Vec3::X, 8., false, 0.8));
        let initial = site.pose(Vec3::X, 8., true, 0.);
        let later = site.pose(Vec3::X, 8., true, 0.8);
        assert_eq!(initial.translation, later.translation);
        assert_eq!(later.translation, base.transform_point(form.pivot()));
        assert_ne!(initial.rotation, later.rotation);
    }
}

#[test]
fn compact_winona_kites_keep_complete_art_lights_and_original_tether_while_uncluttering_plaza() {
    use super::models::Design;
    let item = EXHIBITS.iter().find(|e| e.town == "MnWinona").unwrap();
    assert!(matches!(item.design.form, Form::WinonaKite));
    assert_eq!(item.boards, &[[14, 6], [20, 8], [14, 16]]);
    let original = Design {
        form: Form::Kite,
        colors: item.design.colors,
    };
    for (big, small) in [
        (original.moving(), item.design.moving()),
        (original.lights(), item.design.lights()),
    ] {
        assert_eq!(big.positions.len(), small.positions.len());
        assert_eq!(big.indices, small.indices);
        assert_eq!(big.normals, small.normals);
        assert_eq!(big.colors, small.colors);
        for (&a, &b) in big.positions.iter().zip(&small.positions) {
            assert!((Vec3::from(a) * 0.55).abs_diff_eq(Vec3::from(b), 1e-6));
        }
    }
    let form = item.design.form;
    assert_eq!(form.pivot(), original.form.pivot());
    assert_eq!(
        form.pedestal().positions,
        original.form.pedestal().positions
    );
    for i in 0..96 {
        let t = i as f32 * 0.25;
        assert_eq!(form.rotation(t, 0.8), original.form.rotation(t, 0.8));
    }
    let grand = EXHIBITS.iter().find(|e| e.town == "MnGrandRapids").unwrap();
    assert!(matches!(grand.design.form, Form::Kite));
    let peak = item
        .design
        .moving()
        .positions
        .iter()
        .map(|p| form.pivot().y + p[1])
        .fold(0., f32::max);
    assert!((4.4..4.7).contains(&peak));
}
#[test]
fn mankato_four_curved_metal_vanes_keep_lights_joint_and_board_clearance() {
    let item = EXHIBITS.iter().find(|e| e.town == "MnMankato").unwrap();
    assert!(matches!(item.design.form, Form::Mill(4)));
    assert_eq!(item.boards, &[[26, 10], [38, 20]]);
    let mesh = item.design.moving();
    assert!((1000..4096).contains(&mesh.positions.len()));
    assert!(
        mesh.positions
            .iter()
            .all(|&p| p[0].hypot(p[1]) < 1.045 && p[2].abs() < 0.3)
    );
    assert!(mesh.normals.iter().all(|&n| Vec3::from(n).is_normalized()));
    let bulbs = item.design.lights();
    for bulb in bulbs.positions.as_chunks::<24>().0 {
        let center = bulb.iter().copied().map(Vec3::from).sum::<Vec3>() / 24.;
        assert!(
            mesh.positions
                .iter()
                .any(|&p| center.abs_diff_eq(Vec3::from(p), 1e-5))
        );
    }
    for step in 0..96 {
        let q = item.design.form.rotation(step as f32 * 0.25, 0.8);
        for &p in &mesh.positions {
            let pos = item.design.form.pivot() + q * Vec3::from(p);
            assert!(pos.y > 2.35 && pos.x.abs() < 1.045);
        }
    }
}

#[test]
fn lake_vanes_keep_their_lights_on_the_rig_and_clear_the_sign() {
    for (town, address) in [("MnGrandMarais", [12, 14]), ("MnLeechLake", [16, 14])] {
        let item = EXHIBITS
            .iter()
            .find(|exhibit| exhibit.town == town && exhibit.boards.contains(&address))
            .expect("lake board should retain its weather vane");
        assert!(matches!(item.design.form, Form::Sloop));
        let boat = item.design.moving();
        let bulbs = item.design.lights();
        // Each bulb has eight triangular facets about one attachment point.
        assert_eq!(bulbs.positions.len(), 5 * 8 * 3);
        for bulb in bulbs.positions.as_chunks::<24>().0 {
            let center = bulb.iter().copied().map(Vec3::from).sum::<Vec3>() / 24.;
            assert!(
                boat.positions
                    .iter()
                    .any(|&point| { center.abs_diff_eq(Vec3::from(point), 1e-5) }),
                "detached light on {town} vane"
            );
        }
        let form = item.design.form;
        for step in 0..96 {
            let rotation = form.rotation(step as f32 * 0.25, 0.8);
            for &point in boat.positions.iter().chain(&bulbs.positions) {
                let p = form.pivot() + rotation * Vec3::from(point);
                assert!(p.y > 3.1 && p.x.abs() < 1.55, "{town} at {p:?}");
            }
        }
    }
}

fn sign() -> VisualWorldFrame {
    let tiles = [0x4e, 0x4f, 0x5e, 0x5f]
        .into_iter()
        .enumerate()
        .map(|(i, tile_index)| VisualTile {
            column: (i % 2) as u32,
            row: (i / 2) as u32,
            priority: false,
            texture: Default::default(),
            animation_frames: None,
            source: VisualTileSource {
                tileset_id: "johto".into(),
                metatile_id: 0x45,
                subtile_column: (i % 2) as u8,
                subtile_row: (i / 2) as u8,
                tile_index,
            },
        })
        .collect();
    VisualWorldFrame {
        active: true,
        map_id: "MnWinona".into(),
        grid_size: UVec2::splat(2),
        tile_size: Vec2::splat(8.),
        source_map_size_core_tiles: Some(UVec2::new(32, 28)),
        grid_origin: IVec2::new(28, 12),
        tiles,
        ..Default::default()
    }
}

#[test]
fn a_real_complete_board_is_required_even_in_a_connected_view() {
    let mut view = sign();
    let mut sites = Vec::new();
    let collect = |frame: &VisualWorldFrame, result: &mut Vec<Site>| {
        sites::collect(frame, &[15.; 4], result);
    };
    collect(&view, &mut sites);
    assert_eq!(sites.len(), 1);
    let base = sites[0].base;
    assert_eq!(base.y, 15.);
    view.map_id = "MnRoute".into();
    collect(&view, &mut sites);
    assert!(sites.is_empty());
    let offset = IVec2::new(80, 0);
    view.grid_origin += offset;
    view.source_regions = [VisualSourceRegion {
        map_id: "MnWinona".into(),
        origin: offset,
        size: UVec2::new(64, 56),
    }]
    .into();
    view.tiles.reverse();
    collect(&view, &mut sites);
    assert_eq!(sites[0].base, base);
    view.tiles[1].source.tile_index += 1;
    collect(&view, &mut sites);
    assert!(sites.is_empty());
    view.tiles.remove(1);
    collect(&view, &mut sites);
    assert!(sites.is_empty());
}

#[test]
fn wind_respects_motion_preferences_and_the_view_toggle() {
    let mut frame = sign();
    frame.viewport_size = Vec2::new(160., 144.);
    let mut app = App::new();
    app.insert_resource(TerrainRevisionCache {
        key: Some(TerrainCacheKey::from_frame(&frame)),
        built_frame: Some(frame.clone()),
        built_footing_heights: vec![0.; 4],
        ..Default::default()
    })
    .insert_resource(frame)
    .insert_resource(VoxelViewSettings {
        enabled: true,
        allow_f3_toggle: true,
        camera: Default::default(),
    })
    .init_resource::<VoxelViewStatus>()
    .init_resource::<Time>()
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>()
    .insert_resource(ReducedMotion(true));
    super::register(&mut app);
    app.world_mut().resource_mut::<VoxelViewStatus>().active = true;
    app.update();
    let mut pieces = app
        .world_mut()
        .query::<(&super::Part, &Visibility, &Transform)>();
    let mut visible = |app: &App| {
        let mut transforms = [None; 3];
        for (piece, visibility, transform) in pieces.iter(app.world()) {
            if *visibility == Visibility::Visible {
                assert_eq!(piece.slot, 0);
                transforms[usize::from(piece.moving) + usize::from(piece.lights)] =
                    Some(*transform);
            }
        }
        transforms
    };
    let still = visible(&app);
    assert!(still[0].is_some() && still[1].is_some());
    assert!(still[2].is_none());
    app.insert_resource(crystal_render_api::VisualWorldClock {
        minute_of_day: Some(0),
        second_of_minute: 0,
    });
    app.update();
    assert_eq!(visible(&app), [still[0], still[1], still[1]]);
    app.world_mut()
        .resource_mut::<crystal_render_api::VisualWorldClock>()
        .minute_of_day = Some(720);
    app.update();
    assert_eq!(visible(&app), still);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(1));
    app.update();
    assert_eq!(visible(&app), still);
    app.world_mut().resource_mut::<ReducedMotion>().0 = false;
    app.update();
    assert_eq!(visible(&app)[0], still[0]);
    assert_ne!(visible(&app)[1], still[1]);
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = false;
    app.update();
    assert_eq!(visible(&app), [None; 3]);
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
    app.update();
    assert_eq!(visible(&app)[0], still[0]);
}

#[test]
fn mille_lacs_compact_gliders_keep_native_board_scale_tether_and_lights() {
    use super::models::Design;
    let item = EXHIBITS.iter().find(|e| e.town == "MnMilleLacs").unwrap();
    assert!(matches!(item.design.form, Form::MilleLacsGlider));
    assert_eq!(item.boards, &[[2, 10], [24, 6]]);
    let original = Design {
        form: Form::Glider,
        colors: item.design.colors,
    };
    let form = item.design.form;
    for (big, small) in [
        (original.moving(), item.design.moving()),
        (original.lights(), item.design.lights()),
    ] {
        assert_eq!(big.indices, small.indices);
        assert_eq!(big.normals, small.normals);
        assert_eq!(big.colors, small.colors);
        assert!(
            big.positions
                .iter()
                .zip(&small.positions)
                .all(|(&a, &b)| (Vec3::from(a) * 0.48).abs_diff_eq(Vec3::from(b), 1e-6))
        );
    }
    assert_eq!(form.pivot(), original.form.pivot());
    assert_eq!(
        form.pedestal().positions,
        original.form.pedestal().positions
    );
    for i in 0..96 {
        let t = i as f32 * 0.25;
        assert_eq!(form.rotation(t, 0.8), original.form.rotation(t, 0.8));
    }
    let peak = item
        .design
        .moving()
        .positions
        .iter()
        .map(|p| p[1] + form.pivot().y)
        .fold(0., f32::max);
    assert!((3.9..4.2).contains(&peak));
    let ely = EXHIBITS.iter().find(|e| e.town == "MnEly").unwrap();
    assert!(matches!(ely.design.form, Form::Glider));
    assert_eq!(ely.boards, &[[15, 21], [21, 3]]);
    let grand = EXHIBITS.iter().find(|e| e.town == "MnGrandRapids").unwrap();
    assert!(matches!(grand.design.form, Form::Kite));
}
