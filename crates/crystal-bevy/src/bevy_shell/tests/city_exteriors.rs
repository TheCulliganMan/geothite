//! Production source preparation must retain native city architecture and banks.
use bevy::prelude::{Assets, Image, IntoScheduleConfigs, Update};
use crystal_render_api::VisualWorldFrame;

use super::super::{BevyRuntimeShell, publish_visual_world_frame, render_playfield};
use super::interior_life::{fixture, load};
use super::menu_render_test_app;

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK containing the First Light shore maps"]
fn live_shore_drawings_have_raised_decking_on_each_dry_panel() {
    use bevy::prelude::{IVec2, UVec2, Vec2};

    let (root, runtime, _) = load();
    for (map, at, first, panels) in [
        ("MnLakeItasca", (19, 22), IVec2::new(22, 25), 1),
        ("MnBoundaryWaters", (43, 22), IVec2::new(42, 24), 3),
    ] {
        let controller = fixture(&root, &runtime, map, at);
        let mut app = menu_render_test_app(controller.shell);
        app.init_resource::<VisualWorldFrame>()
            .add_systems(Update, publish_visual_world_frame.after(render_playfield));
        app.update();
        app.update();
        let mut frame = app.world().resource::<VisualWorldFrame>().clone();
        assert!(frame.active);
        // The audit builds a complete mesh synchronously. Limit it to
        // whole metatiles around the crossing and its two approaches,
        // retaining the compositor's source regions and terrace datum.
        let origin = first / 2 * 4 - IVec2::splat(4);
        let size = UVec2::new((panels as u32 + 2) * 4, 16);
        let offset = origin - frame.grid_origin;
        frame.tiles.retain_mut(|tile| {
            let p = IVec2::new(tile.column as i32, tile.row as i32) - offset;
            if p.min_element() < 0 || p.cmpge(size.as_ivec2()).any() {
                return false;
            }
            tile.column = p.x as u32;
            tile.row = p.y as u32;
            true
        });
        frame.grid_origin = origin;
        frame.grid_size = size;
        frame.viewport_size = frame.tile_size * size.as_vec2();
        assert_eq!(frame.tiles.len(), (size.x * size.y) as usize);
        let mesh = crystal_voxel_view::audit_terrain_mesh_with_images(
            &frame,
            app.world().resource::<Assets<Image>>(),
        )
        .expect("shore geometry from the live compositor");
        for panel in 0..panels {
            let corner = first * 2 + IVec2::X * (4 * panel) - frame.grid_origin;
            let width = frame.grid_size.x as usize;
            let start = corner.y as usize * width + corner.x as usize;
            let base = (0..16)
                .map(|i| mesh.footing_heights[start + i / 4 * width + i % 4])
                .reduce(f32::max)
                .expect("complete panel");
            let origin = corner.as_vec2() - frame.grid_size.as_vec2() * 0.5;
            // Sample the interior of the six boards. Railings, water,
            // ground paint and submerged supports cannot satisfy this.
            let mut boards = [false; 6];
            for &[x, y, z] in &mesh.solid.positions {
                let lift = (y - base) / frame.tile_size.y;
                if !(0.05..0.15).contains(&lift) {
                    continue;
                }
                let local = Vec2::new(x, z) / frame.tile_size - origin;
                if (0.5..3.5).contains(&local.y) && (0.0..4.).contains(&local.x) {
                    boards[(local.x * 1.5) as usize] = true;
                }
            }
            assert_eq!(boards, [true; 6], "{map} missing planks at {corner}");
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_INTERIOR_PACK containing the Minnesota cities"]
fn city_service_facades_and_rocky_banks_use_their_real_source_without_state_changes() {
    let (root, runtime, _) = load();
    let mut services = 0;
    let mut banks = 0;
    for at in [(15, 46), (55, 32), (21, 34)] {
        let name = "MnStPaul";
        let controller = fixture(&root, &runtime, name, at);
        // Bridges require the actual live three-layer compositor. No preload
        // substitute or altered bridge snapshot is used in this regression.
        let mut app = menu_render_test_app(controller.shell);
        app.init_resource::<VisualWorldFrame>()
            .add_systems(Update, publish_visual_world_frame.after(render_playfield));
        app.update();
        app.update();
        let frame = app.world().resource::<VisualWorldFrame>();
        assert!(frame.active);
        let before = app
            .world()
            .resource::<BevyRuntimeShell>()
            .shell
            .snapshot()
            .expect("before mesh")
            .state_checksum;
        let mesh = crystal_voxel_view::audit_terrain_mesh_with_images(
            frame,
            app.world().resource::<Assets<Image>>(),
        )
        .expect("city models from live source layers");
        let width = frame.grid_size.x as usize;
        for tile in &frame.tiles {
            let source = &tile.source;
            let index = tile.row as usize * width + tile.column as usize;
            if source.tileset_id.as_ref() != "kanto" {
                continue;
            }
            if matches!(source.metatile_id, 0x72 | 0x73)
                && source.subtile_column == 0
                && source.subtile_row == 0
            {
                let origin = index - width * 4 - 4;
                if frame.tiles[origin].source.metatile_id == 0x20 {
                    services += 1;
                    assert_eq!(
                        mesh.authored_cells[index],
                        Some("outdoor/kanto_brick_office"),
                        "{name}: the native flat-roof service must retain its masonry grammar"
                    );
                }
            }
            if matches!(
                source.metatile_id,
                0x1d | 0x1e | 0x1f | 0x2d | 0x2e | 0x64 | 0x65
            ) && matches!(source.tile_index, 0x33 | 0x54)
            {
                banks += 1;
                assert_eq!(
                    mesh.authored_cells[index],
                    Some("outdoor/kanto-shore"),
                    "{name}: native bank cap must retain rock ownership"
                );
                assert_eq!(mesh.footing_heights[index], 0., "bank support stays fixed");
            }
        }
        assert_eq!(
            app.world()
                .resource::<BevyRuntimeShell>()
                .shell
                .snapshot()
                .expect("after mesh")
                .state_checksum,
            before
        );
    }
    assert!(
        services >= 3,
        "exercise real service facades across the city"
    );
    assert!(banks >= 20, "exercise river bends and complete bank strips");
}
