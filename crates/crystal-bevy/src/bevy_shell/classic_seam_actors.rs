//! Supplemental 2D scenery for stationary trainers and trees across a real map seam.
//! The original map still owns every gameplay object, sight check and script.

use bevy::prelude::{Assets, ChildOf, Commands, Component, Entity, Image, Sprite, Transform};

use super::{
    BevyRuntimeShell, RENDER_METATILE_WIDTH, RENDER_TILES_PER_RUNTIME_TILE, RenderedTilesetArt,
    ResolvedRenderSource, RuntimeShellSnapshot, TilePosition, northstar_field, northstar_models,
    object_event_initial_facing, object_tile_position_checked, overworld_entity_depth,
    overworld_object_in_scroll_region, overworld_sprite_position, resolve_visible_object_palette,
    resolve_visible_object_sprite_asset_id, resolved_render_source_at, runtime_event_view_tile,
};

#[derive(Component)]
pub(super) struct Projected;

fn projected_tile(tile: TilePosition, x: i32, y: i32) -> Option<TilePosition> {
    let scale = i32::from(RENDER_TILES_PER_RUNTIME_TILE);
    if x % scale != 0 || y % scale != 0 {
        return None;
    }
    Some(TilePosition::new(
        i16::try_from(x / scale + i32::from(tile.x)).ok()?,
        i16::try_from(y / scale + i32::from(tile.y)).ok()?,
    ))
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    runtime: &BevyRuntimeShell,
    snapshot: &RuntimeShellSnapshot,
    sources: &[ResolvedRenderSource<'_>],
    view: (i16, i16),
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) {
    let Some(active) = sources.first() else {
        return;
    };
    let exterior = |source: &ResolvedRenderSource<'_>| {
        matches!(
            source.map.attributes.environment.as_deref(),
            Some("ROUTE" | "TOWN")
        )
    };
    if !exterior(active) {
        return;
    }

    let state = runtime.shell.session().state();
    let data = runtime.shell.runtime().data();
    for source in sources.iter().skip(1) {
        // Restrict this to real one-hop connections, not a visual-only
        // terrain overlap, or a warped/callback-dependent interior.
        if !exterior(source)
            || !active.map.attributes.connections.iter().any(|link| {
                let offset = link.offset.saturating_mul(i32::from(RENDER_METATILE_WIDTH));
                let origin = match link.direction.to_ascii_lowercase().as_str() {
                    "north" => (offset, -source.height),
                    "south" => (offset, active.height),
                    "west" => (-source.width, offset),
                    "east" => (active.width, offset),
                    _ => return false,
                };
                link.target_map == source.map.map_name
                    && origin == (source.origin_x, source.origin_y)
            })
            || !source
                .map
                .attributes
                .connections
                .iter()
                .any(|link| link.target_map == active.map.map_name)
            || state
                .map_object_overrides
                .contains_key(&source.map.map_name)
        {
            continue;
        }
        let Ok(module) = data.map_module(&source.map.map_name) else {
            continue;
        };
        // We must not predict what a foreign MAPCALLBACK_OBJECTS would do.
        if module
            .map_script_section_commands
            .iter()
            .any(|command| command.args.iter().any(|arg| arg == "MAPCALLBACK_OBJECTS"))
        {
            continue;
        }
        for (slot, object) in source.map.objects.iter().enumerate() {
            let Some(id) = object.object_identifier.as_ref() else {
                continue;
            };
            let berry = object.sprite == "SPRITE_FRUIT_TREE" && object.script.starts_with("MnPick_");
            if snapshot.visible_object_runtime_tiles.contains_key(id) {
                continue;
            }
            if !berry
                && !stationary_trainer(
                    &object.object_type,
                    &object.spritemovedata,
                    object.move_range_x == 0 && object.move_range_y == 0,
                    (object.hram_x, object.hram_y),
                    snapshot
                        .progression
                        .active_event_flags
                        .contains(&object.event_flag),
                )
            {
                continue;
            }
            let Some(tile) = object_tile_position_checked(object)
                .and_then(|tile| projected_tile(tile, source.origin_x, source.origin_y))
            else {
                continue;
            };
            let Some((x, y)) = runtime_event_view_tile(tile, view.0, view.1) else {
                continue;
            };
            if !overworld_object_in_scroll_region(x, y) {
                continue;
            }
            let (owner, _, _) = resolved_render_source_at(
                sources,
                i32::from(tile.x) * i32::from(RENDER_TILES_PER_RUNTIME_TILE),
                i32::from(tile.y) * i32::from(RENDER_TILES_PER_RUNTIME_TILE),
            );
            if !std::ptr::eq(owner, source) {
                continue;
            }
            let Some(direction) = object_event_initial_facing(&object.spritemovedata) else {
                continue;
            };
            let sprite_id = resolve_visible_object_sprite_asset_id(
                &runtime.asset_root,
                &object.sprite,
                &snapshot.script_events.variable_sprites,
                &snapshot.presentation.menu_icons,
            );
            let northstar_models::Field { design, .. } = northstar_models::field(
                runtime.shell.runtime(),
                &source.map.map_name,
                object,
                &object.sprite,
                &sprite_id,
                &snapshot.script_events.variable_sprites,
                &snapshot.presentation.menu_icons,
            );
            let palette = resolve_visible_object_palette(
                &object.sprite,
                object.pal,
                &snapshot.presentation.sprite_palette_defaults,
            );
            let Some(drawings) = northstar_field::art(
                art,
                &runtime.asset_root,
                &sprite_id,
                northstar_field::Look::in_world(
                    design,
                    object,
                    &source.map.map_name,
                    snapshot,
                    super::outdoor_weather_policy::Ground::at(&source.map.map_name, &state.time)
                        == super::outdoor_weather_policy::Ground::Snow,
                ),
                palette,
                &source.art_key.time_of_day,
                images,
            ) else {
                continue;
            };
            let sprite = drawings.views.direction(direction).frame(false);
            let footprint = northstar_field::footprint(&source.map.map_name, object, sprite.size);
            let (px, py) = overworld_sprite_position(x, y, footprint);
            commands.spawn((
                Sprite {
                    image: sprite.handle,
                    custom_size: Some(sprite.size),
                    ..Default::default()
                },
                Transform::from_xyz(
                    px,
                    py + (sprite.size.y - footprint.y) * 0.5,
                    overworld_entity_depth(tile, Some(slot), view),
                ),
                ChildOf(parent),
                Projected,
            ));
        }
    }
}

fn stationary_trainer(
    kind: &str,
    movement: &str,
    fixed: bool,
    hours: (i16, i16),
    hidden: bool,
) -> bool {
    kind == "OBJECTTYPE_TRAINER"
        && matches!(
            movement,
            "SPRITEMOVEDATA_STANDING_UP"
                | "SPRITEMOVEDATA_STANDING_DOWN"
                | "SPRITEMOVEDATA_STANDING_LEFT"
                | "SPRITEMOVEDATA_STANDING_RIGHT"
        )
        && fixed
        && hours == (-1, -1)
        && !hidden
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cal_has_one_continuous_world_position_on_the_route_three_seam() {
        // MnR03C00R00 is 24 metatile rows high. Cal is one runtime tile
        // inside MnR03C00R01, and the north/south connection has no offset.
        let anchor = TilePosition::new(37, 1);
        let north_view = projected_tile(anchor, 0, 96).unwrap();
        assert_eq!(north_view, TilePosition::new(37, 49));
        assert_eq!(projected_tile(north_view, 0, -96), Some(anchor));
        assert!(projected_tile(anchor, 0, 95).is_none());

        // Same +2-render-pixel-row relation to the camera on the actual
        // crossings, independent of which source owns the live game actor.
        assert_eq!(
            projected_tile(anchor, 0, 0).unwrap().y,
            projected_tile(north_view, 0, -96).unwrap().y
        );
        assert_eq!(
            (north_view.y - 47) - (anchor.y - 0),
            1,
            "Cal shifts by one player tile on the north step, never disappears"
        );
    }

    #[test]
    fn projection_never_reintroduces_hidden_timed_or_moving_actors() {
        let move_data = "SPRITEMOVEDATA_STANDING_RIGHT";
        assert!(stationary_trainer(
            "OBJECTTYPE_TRAINER",
            move_data,
            true,
            (-1, -1),
            false
        ));
        assert!(!stationary_trainer(
            "OBJECTTYPE_TRAINER",
            move_data,
            true,
            (-1, -1),
            true
        ));
        assert!(!stationary_trainer(
            "OBJECTTYPE_TRAINER",
            move_data,
            true,
            (6, 9),
            false
        ));
        assert!(!stationary_trainer(
            "OBJECTTYPE_TRAINER",
            move_data,
            false,
            (-1, -1),
            false
        ));
        assert!(!stationary_trainer(
            "OBJECTTYPE_TRAINER",
            "SPRITEMOVEDATA_WALK_UP_DOWN",
            true,
            (-1, -1),
            false
        ));
        assert!(!stationary_trainer(
            "OBJECTTYPE_SCRIPT",
            move_data,
            true,
            (-1, -1),
            false
        ));
    }
}
