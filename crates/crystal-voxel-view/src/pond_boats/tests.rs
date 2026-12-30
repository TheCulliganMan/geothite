use std::time::Duration;

use bevy::prelude::{
    App, Assets, IVec2, Mesh, StandardMaterial, Time, Transform, UVec2, Vec2, Vec3, Visibility,
};
use crystal_render_api::{
    VisualActor, VisualActorId, VisualSourceRegion, VisualTile, VisualTileSource, VisualWorldFrame,
};

use super::{Craft, Harbor, Hull, model};
use crate::{ReducedMotion, TerrainCacheKey, TerrainRevisionCache, VoxelViewSettings, VoxelViewStatus};

fn river() -> VisualWorldFrame {
    VisualWorldFrame {
        active: true,
        map_id: "MnWinona".into(),
        grid_origin: IVec2::new(52, 14),
        source_map_size_core_tiles: Some(UVec2::new(32, 28)),
        grid_size: UVec2::splat(6),
        tile_size: Vec2::splat(8.),
        tiles: (0..36)
            .map(|i| VisualTile {
                column: i % 6,
                row: i / 6,
                texture: Default::default(),
                animation_frames: Some(vec![Default::default(); 2].into()),
                source: VisualTileSource {
                    tileset_id: "johto".into(),
                    metatile_id: 0x35,
                    subtile_column: (i % 6 % 4) as u8,
                    subtile_row: (i / 6 % 4) as u8,
                    tile_index: 0x14,
                },
                priority: false,
            })
            .collect(),
        ..Default::default()
    }
}

#[test]
fn connected_mooring_needs_clear_water_across_the_entire_swing() {
    let mut frame = river();
    let mut harbor = Harbor::default();
    let heights = [-1.5; 36];
    harbor.collect(&frame, &heights);
    assert_eq!(harbor.sites.len(), 1);
    let site = harbor.sites[0];
    assert_eq!(site.position, Vec3::new(0., -2., 0.));
    harbor.collect(&frame, &[8.; 36]);
    assert_eq!(harbor.sites[0].position.y, 7.5);
    frame.map_id = "MnR01C00R00".into();
    harbor.collect(&frame, &heights);
    assert!(harbor.sites.is_empty());
    let origin = IVec2::new(80, 0);
    frame.grid_origin += origin;
    frame.source_regions = [
        VisualSourceRegion {
            map_id: frame.map_id.clone(),
            origin: IVec2::ZERO,
            size: UVec2::splat(80),
        },
        VisualSourceRegion {
            map_id: "MnWinona".into(),
            origin,
            size: UVec2::new(64, 56),
        },
    ]
    .into();
    frame.tiles.reverse();
    harbor.collect(&frame, &heights);
    assert_eq!(harbor.sites[0].position, site.position);
    assert_eq!(harbor.sites[0].phase, site.phase);
    frame.tiles[0].source.tile_index = 0x05;
    harbor.collect(&frame, &heights);
    assert!(
        harbor.sites.is_empty(),
        "one bank cell invalidates the berth"
    );
    frame.tiles[0].source.tile_index = 0x14;
    frame.tiles[35].animation_frames = None;
    harbor.collect(&frame, &heights);
    assert!(
        harbor.sites.is_empty(),
        "the outermost tile must be live water too"
    );
}

#[test]
fn fleet_is_bounded_reduced_motion_is_still_and_swimmers_win() {
    let frame = river();
    let mut app = App::new();
    app.insert_resource(TerrainRevisionCache {
        key: Some(TerrainCacheKey::from_frame(&frame)),
        built_frame: Some(frame.clone()),
        built_footing_heights: vec![-1.5; 36],
        ..Default::default()
    })
    .insert_resource(frame)
    .init_resource::<VoxelViewSettings>()
    .init_resource::<VoxelViewStatus>()
    .init_resource::<Time>()
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>()
    .insert_resource(ReducedMotion(true));
    super::register(&mut app);
    app.update();
    assert!(app.world().resource::<Assets<Mesh>>().is_empty());
    app.world_mut().resource_mut::<VoxelViewSettings>().enabled = true;
    app.world_mut().resource_mut::<VoxelViewStatus>().active = true;
    app.update();
    let mut fleet = app.world_mut().query::<(&Craft, &Transform, &Visibility)>();
    let mut visible = |app: &App| {
        fleet
            .iter(app.world())
            .filter(|(_, _, v)| **v == Visibility::Visible)
            .map(|(_, t, _)| *t)
            .collect::<Vec<_>>()
    };
    let initial = visible(&app);
    assert_eq!(initial.len(), 2);
    for enabled in [false, true] {
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = enabled;
        app.world_mut().resource_mut::<VoxelViewStatus>().active = enabled;
        app.update();
    }
    assert_eq!(visible(&app), initial);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(1));
    app.update();
    assert_eq!(visible(&app), initial);
    app.world_mut().resource_mut::<ReducedMotion>().0 = false;
    app.update();
    assert_ne!(visible(&app), initial);
    app.world_mut()
        .resource_mut::<VisualWorldFrame>()
        .actors
        .push(VisualActor {
            id: VisualActorId::Player,
            source_id: "player".into(),
            model_palette: None,
            texture: Default::default(),
            center: Vec2::ZERO,
            size: Vec2::splat(16.),
            flip_x: false,
            above_priority: false,
            facing: None,
        });
    app.update();
    assert!(visible(&app).is_empty());
    assert_eq!(fleet.iter(app.world()).count(), Hull::ALL.len() * 2);
}

#[test]
fn boats_and_ripples_fit_in_the_clear_patch_at_full_swing() {
    for hull in Hull::ALL {
        for surface in [hull.model(), model::wake()] {
            assert!(surface.normals.iter().flatten().all(|c| c.is_finite()));
            assert!(!surface.indices.is_empty());
            for p in surface.positions {
                let drift = if hull == Hull::Canoe { 1.1 } else { 5. };
                assert!(Vec3::from_array(p).length() * 1.073 + drift < 24.);
            }
        }
    }
}
