//! The same field objects must occupy the same world squares on both sides
//! of the east exit, including the route with an object callback.

use bevy::prelude::{Assets, ChildOf, Entity, Image, Rect, Sprite, Transform, Vec2};
use crystal_core::systems::time::GameDate;
use crystal_runtime::RuntimeRtcSample;

use super::super::{
    BevyRuntimeShell, ExpandedField, NativeRtcSource, RenderedViewport, TILE_SIZE, TilePosition,
    VisibleObjectSprite, classic_seam_actors, overworld_sprite_position, runtime_event_view_tile,
};
use super::{badge_trails, interior_life, menu_render_test_app};

#[test]
#[ignore = "requires an installed Badge Trails archive in MN_BADGE_TRAILS_PACK"]
fn rochester_east_exit_keeps_both_rosters_in_the_scrolling_field() {
    const TOWN: &str = "MnRochester";
    const ROUTE: &str = "MnR01C00R00";
    let (root, runtime) = badge_trails::load();
    for (map, player) in [(TOWN, (39, 19)), (ROUTE, (0, 25))] {
        let shell = interior_life::fixture_at_tile(&root, &runtime, map, player).shell;
        let mut app = menu_render_test_app(shell);
        app.insert_resource(ExpandedField(true));
        app.insert_resource(NativeRtcSource::fixed(RuntimeRtcSample {
            date: GameDate::new(2026, 7, 1),
            hour: 12,
            minute: 0,
            second: 0,
        }));
        app.update();
        app.update();
        let world = app.world_mut();
        let shell = world.resource::<BevyRuntimeShell>();
        assert!(shell.last_error.is_none(), "{map}: {:?}", shell.last_error);
        let (left, top) = world
            .resource::<RenderedViewport>()
            .viewport_origin
            .expect("field");
        let mut actors = world.query::<(
            Entity,
            &Sprite,
            &Transform,
            Option<&VisibleObjectSprite>,
            Option<&classic_seam_actors::Projected>,
        )>();
        let mut overlays = world.query::<(&ChildOf, &Sprite, &Transform)>();
        for (owner, x, y) in [
            (TOWN, 23, 17),  // city guide
            (TOWN, 33, 13),  // flower bed
            (ROUTE, 14, 22), // trainer
            (ROUTE, 3, 20),  // berry trees
            (ROUTE, 8, 27),
        ] {
            // Rochester is 40 movement cells wide. Route 1 starts six cells north.
            let offset = i16::from(owner == ROUTE) - i16::from(map == ROUTE);
            let tile = TilePosition::new(x + 40 * offset, y - 6 * offset);
            let (u, v) = runtime_event_view_tile(tile, left, top).expect("field coordinates");
            let (cx, cy) = overworld_sprite_position(u, v, Vec2::splat(2. * TILE_SIZE));
            let mut matches = 0;
            for (entity, sprite, transform, live, projected) in actors.iter(world) {
                if live.is_none() && projected.is_none() {
                    continue;
                }
                let pos = transform.translation;
                let feet = pos.y - sprite.custom_size.expect("actor dimensions").y * 0.5;
                if pos.x != cx || feet != cy - TILE_SIZE {
                    continue;
                }
                assert_eq!(live.is_some(), owner == map);
                assert_eq!(projected.is_some(), owner != map);
                if owner == ROUTE && x == 14 && map == TOWN {
                    // An actor behind the complete grass layer is still
                    // present in the roster, but the player cannot see it.
                    assert!(
                        overlays.iter(world).any(|(parent, piece, local)| {
                            parent.parent() == entity
                                && piece.image == sprite.image
                                && piece.rect == Some(Rect::new(0., 0., 16., 13.))
                                && pos.z + local.translation.z > 2.4
                        }),
                        "the trainer's face must be above the grass"
                    );
                }
                let image = world
                    .resource::<Assets<Image>>()
                    .get(&sprite.image)
                    .expect("sprite");
                assert!(
                    image
                        .data
                        .as_ref()
                        .is_some_and(|rgba| rgba.chunks_exact(4).any(|p| p[3] != 0))
                );
                matches += 1;
            }
            assert_eq!(matches, 1, "{owner} ({x}, {y}) seen from {map}");
        }
    }
}
