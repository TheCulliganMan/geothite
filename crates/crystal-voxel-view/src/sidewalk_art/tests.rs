use std::collections::HashSet;

use bevy::prelude::{App, Assets, IVec2, Mesh, StandardMaterial, UVec2, Vec2, Visibility, With};
use crystal_render_api::{VisualSourceRegion, VisualTile, VisualTileSource, VisualWorldFrame};

use super::sites::{STREETS, Site};
use super::{Mural, pictures};
use crate::{TerrainCacheKey, TerrainRevisionCache, VoxelViewSettings, VoxelViewStatus};

fn block(site: &Site) -> VisualWorldFrame {
    let (metatile_id, tile_index) = site.paving.drawing();
    let tiles = (0..16)
        .map(|index| VisualTile {
            column: index % 4,
            row: index / 4,
            priority: false,
            texture: Default::default(),
            animation_frames: None,
            source: VisualTileSource {
                tileset_id: "johto".into(),
                metatile_id,
                subtile_column: (index % 4) as u8,
                subtile_row: (index / 4) as u8,
                tile_index,
            },
        })
        .collect();
    VisualWorldFrame {
        active: true,
        map_id: site.map.into(),
        grid_size: UVec2::splat(4),
        tile_size: Vec2::splat(8.),
        viewport_size: Vec2::new(160., 144.),
        source_map_size_core_tiles: Some(UVec2::splat(128)),
        grid_origin: site.center * 2 - IVec2::splat(2),
        tiles,
        ..Default::default()
    }
}

#[test]
fn every_street_gets_its_own_openwork_picture() {
    let mut designs = HashSet::new();
    let mut towns = HashSet::new();
    for site in STREETS {
        towns.insert(site.map);
        assert!(designs.insert(site.picture), "duplicate in {}", site.map);
        let mesh = pictures::mesh(site.picture);
        let chips = site.picture.bytes().filter(u8::is_ascii_uppercase).count();
        assert_eq!(mesh.quad_count(), chips, "unknown glaze in {}", site.map);
        assert!((40..250).contains(&chips), "{}", site.map);
        assert!(
            mesh.positions
                .iter()
                .all(|&[x, y, z]| { x.abs() < 2. && y == 0. && z.abs() < 2. })
        );
        let view = block(site);
        assert!(site.position(&view, &[0.; 16]).is_some(), "{}", site.map);
    }
    assert_eq!(towns.len(), 19);
    // Moorhead's native millwheel at (18,13) is the only centerpiece.
    // The removed extra wheat mural centered at (19,13) overlapped it.
    assert!(!STREETS.iter().any(|s| s.map == "MnMoorhead"));
}

#[test]
fn require_a_whole_owned_level_block_even_on_connected_streets() {
    let site = &STREETS[0];
    let mut view = block(site);
    let mut heights = [12.; 16];
    let point = site.position(&view, &heights).expect("flat elevated path");
    assert!((12.0..12.1).contains(&point.y));
    view.map_id = "MnRoute".into();
    assert!(site.position(&view, &heights).is_none());
    let origin = IVec2::new(128, 0);
    view.grid_origin += origin;
    view.source_regions = [
        VisualSourceRegion {
            map_id: view.map_id.clone(),
            origin: IVec2::ZERO,
            size: UVec2::splat(128),
        },
        VisualSourceRegion {
            map_id: site.map.into(),
            origin,
            size: UVec2::splat(64),
        },
    ]
    .into();
    view.tiles.reverse();
    assert_eq!(site.position(&view, &heights), Some(point));
    heights[3] += 1.;
    assert!(site.position(&view, &heights).is_none());
    heights[3] = 12.;
    view.tiles[4].priority = true;
    assert!(site.position(&view, &heights).is_none());
    view.tiles[4].priority = false;
    view.tiles[4].source.tile_index = 5;
    assert!(site.position(&view, &heights).is_none());
    view.tiles.remove(4);
    assert!(site.position(&view, &heights).is_none());
}

#[test]
fn switching_to_classic_hides_ceramics_and_preserves_the_frame() {
    let source = block(&STREETS[0]);
    let mut app = App::new();
    app.insert_resource(TerrainRevisionCache {
        key: Some(TerrainCacheKey::from_frame(&source)),
        built_frame: Some(source.clone()),
        built_footing_heights: vec![0.; 16],
        ..Default::default()
    })
    .insert_resource(source.clone())
    .insert_resource(VoxelViewSettings {
        enabled: true,
        allow_f3_toggle: true,
        camera: Default::default(),
    })
    .init_resource::<VoxelViewStatus>()
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>();
    super::register(&mut app);
    app.world_mut().resource_mut::<VoxelViewStatus>().active = true;
    for enabled in [true, false, true] {
        app.world_mut().resource_mut::<VoxelViewSettings>().enabled = enabled;
        app.update();
        let world = app.world_mut();
        let mut murals = world.query_filtered::<&Visibility, With<Mural>>();
        assert_eq!(
            murals
                .iter(world)
                .filter(|v| **v == Visibility::Visible)
                .count(),
            usize::from(enabled)
        );
        assert_eq!(world.resource::<VisualWorldFrame>().tiles, source.tiles);
    }
}
