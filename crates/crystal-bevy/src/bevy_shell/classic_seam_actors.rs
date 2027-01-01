//! Read-only 2D actors on the same connected acreage as the scrolling terrain.
//! The original map still owns every gameplay object, sight check and script.

use std::collections::HashMap;

use bevy::prelude::{
    Assets, ChildOf, Commands, Component, Entity, Image, Rect, Sprite, Transform, Vec2,
};

use super::{
    BevyRuntimeShell, CLASSIC_SCROLL_HALO_TILES, CLASSIC_SCROLL_TILES_X, CLASSIC_SCROLL_TILES_Y,
    Direction, RENDER_TILES_PER_RUNTIME_TILE, RenderedTilesetArt, ResolvedRenderSource,
    RuntimeShellSnapshot, SOURCE_TILE_SIZE, TILE_SIZE, TilePosition, field_life,
    minnesota_grass_priority, northstar_field, northstar_models, object_event_initial_facing,
    object_presentation, object_tile_position_checked, overworld_entity_depth,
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

#[derive(Clone, Copy)]
struct Pose {
    tile: TilePosition,
    facing: Direction,
}

/// Preserve walkers' last live positions and script visibility only while
/// their map still occupies the scroll buffer. No extra gameplay sessions run.
#[derive(Default)]
pub(super) struct History {
    maps: HashMap<String, HashMap<usize, Pose>>,
    frame: u64,
    hour: u8,
}

fn intersects(source: &ResolvedRenderSource<'_>, view: (i16, i16)) -> bool {
    let left = i32::from(view.0) - i32::from(CLASSIC_SCROLL_HALO_TILES);
    let top = i32::from(view.1) - i32::from(CLASSIC_SCROLL_HALO_TILES);
    source.origin_x < left + i32::from(CLASSIC_SCROLL_TILES_X)
        && source.origin_y < top + i32::from(CLASSIC_SCROLL_TILES_Y)
        && source.origin_x + source.width > left
        && source.origin_y + source.height > top
}

impl History {
    fn remember(
        &mut self,
        snapshot: &RuntimeShellSnapshot,
        sources: &[ResolvedRenderSource<'_>],
        view: (i16, i16),
        frame: u64,
    ) {
        let hour = snapshot.progression.time.registers.hours;
        if self.frame > frame || self.hour != hour {
            self.maps.clear();
        }
        self.frame = frame;
        self.hour = hour;
        self.maps.retain(|name, _| {
            sources
                .iter()
                .any(|source| source.map.map_name == *name && intersects(source, view))
        });
        let poses = self
            .maps
            .entry(snapshot.overworld.map_name.clone())
            .or_default();
        poses.clear();
        for (&slot, object) in snapshot
            .visible_object_slots
            .iter()
            .zip(&snapshot.visible_objects)
        {
            let id = object.object_identifier.as_ref();
            let tile = id
                .and_then(|id| snapshot.visible_object_runtime_tiles.get(id).copied())
                .or_else(|| object_tile_position_checked(object));
            let facing = id
                .and_then(|id| snapshot.visible_object_facings.get(id).copied())
                .or_else(|| object_event_initial_facing(&object.spritemovedata));
            if let (Some(tile), Some(facing)) = (tile, facing) {
                poses.insert(slot, Pose { tile, facing });
            }
        }
    }
}

pub(super) fn spawn(
    history: &mut History,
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
            Some("ROUTE" | "TOWN" | "FOREST" | "WATER")
        )
    };
    if !exterior(active) || sources.len() == 1 {
        history.maps.clear();
        return;
    }

    let state = runtime.shell.session().state();
    history.remember(snapshot, sources, view, state.frame_counter);
    for source in sources.iter().skip(1) {
        let map = &source.map.map_name;
        if !exterior(source)
            || map == &active.map.map_name
            || source.map.objects.is_empty()
            || !intersects(source, view)
        {
            continue;
        }
        let neighbor = match object_presentation::Neighbor::new(runtime, map) {
            Ok(neighbor) => neighbor,
            Err(error) => {
                bevy::log::warn!("cannot project actors on {map}: {error:#}");
                continue;
            }
        };
        let world = &neighbor.world;
        let previous = history
            .maps
            .get(map)
            .filter(|_| !state.map_object_overrides.contains_key(map));
        for (slot, object) in world.objects.iter().enumerate() {
            let id = object.object_identifier.as_deref();
            if object_presentation::hide_mankato_actor(map, id, snapshot, None)
                || crystal_assets::link_club::is_link_peer_proxy(map, object)
            {
                continue;
            }
            let pose = if let Some(poses) = previous {
                let Some(&pose) = poses.get(&slot) else {
                    continue;
                };
                if !world.is_object_visible(object) {
                    continue;
                }
                pose
            } else {
                if !neighbor.visible(object) {
                    continue;
                }
                let Ok(tile) = world.object_runtime_tile_checked(slot, object) else {
                    continue;
                };
                let Some(facing) = id
                    .and_then(|id| world.object_facings.get(id).copied())
                    .or_else(|| object_event_initial_facing(&object.spritemovedata))
                else {
                    continue;
                };
                Pose { tile, facing }
            };
            let Some(tile) = projected_tile(pose.tile, source.origin_x, source.origin_y) else {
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
            if !std::ptr::eq(owner, source)
                || !(0..source.width)
                    .contains(&(i32::from(pose.tile.x) * i32::from(RENDER_TILES_PER_RUNTIME_TILE)))
                || !(0..source.height)
                    .contains(&(i32::from(pose.tile.y) * i32::from(RENDER_TILES_PER_RUNTIME_TILE)))
            {
                continue;
            }
            let Some(sprite_source) = object_presentation::sprite_source(snapshot, &object.sprite)
            else {
                continue;
            };
            let sprite_id = resolve_visible_object_sprite_asset_id(
                &runtime.asset_root,
                sprite_source,
                &snapshot.script_events.variable_sprites,
                &snapshot.presentation.menu_icons,
            );
            let northstar_models::Field { design, .. } = northstar_models::field(
                runtime.shell.runtime(),
                &source.map.map_name,
                object,
                sprite_source,
                &sprite_id,
                &snapshot.script_events.variable_sprites,
                &snapshot.presentation.menu_icons,
            );
            let palette = resolve_visible_object_palette(
                &object.sprite,
                object.pal,
                &snapshot.presentation.sprite_palette_defaults,
            );
            let look = northstar_field::Look::in_world(
                design,
                object,
                map,
                snapshot,
                super::outdoor_weather_policy::Ground::at(map, &state.time)
                    == super::outdoor_weather_policy::Ground::Snow,
            );
            let Some(drawings) = northstar_field::art(
                art,
                &runtime.asset_root,
                &sprite_id,
                look,
                palette,
                &source.art_key.time_of_day,
                images,
            ) else {
                continue;
            };
            let sprite = drawings.views.direction(pose.facing).frame(false);
            let footprint = northstar_field::footprint(&source.map.map_name, object, sprite.size);
            let (px, py) = overworld_sprite_position(x, y, footprint);
            let depth = if super::object_uses_item_ball_priority(object)
                && super::map_tile_collision_token(source.map, source.tileset, pose.tile)
                    .is_some_and(|token| !super::grass_collision_token(token))
            {
                2.41
            } else {
                overworld_entity_depth(tile, Some(slot), view)
            };
            let actor = commands
                .spawn((
                    Sprite {
                        image: sprite.handle.clone(),
                        custom_size: Some(sprite.size),
                        ..Default::default()
                    },
                    Transform::from_xyz(px, py + (sprite.size.y - footprint.y) * 0.5, depth),
                    ChildOf(parent),
                    Projected,
                ))
                .id();
            let costume = match look {
                Some(
                    northstar_field::Look::Person { design, .. }
                    | northstar_field::Look::LinkStaff(design),
                ) if drawings.strides.is_some() => Some(field_life::NeighborPose {
                    standing: sprite.handle.clone(),
                    person: field_life::Person {
                        design,
                        direction: pose.facing,
                        slot,
                        street: field_life::street::Street::at(map, state),
                        script: object.script.clone(),
                        identifier: object.object_identifier.clone(),
                    },
                    by_water: field_life::facing_water(world, slot, object, pose.facing),
                }),
                _ => None,
            };
            // The live foreground pass samples only the active map. Projected
            // people stand on whole cells, so one clipped child can keep the
            // same head and jacket above the blades through the entire scroll.
            if map.starts_with("Mn")
                && (design.is_some() || sprite_id.starts_with("mn_var_"))
                && sprite.size == Vec2::splat(2. * TILE_SIZE)
                && minnesota_grass_priority::tall_grass(world, pose.tile.x, pose.tile.y)
            {
                let rows = f32::from(minnesota_grass_priority::HUMAN_ROWS);
                let height = rows * TILE_SIZE / SOURCE_TILE_SIZE as f32;
                let mut head = commands.spawn((
                    Sprite {
                        image: sprite.handle,
                        rect: Some(Rect::new(0., 0., 16., rows)),
                        custom_size: Some(Vec2::new(sprite.size.x, height)),
                        ..Default::default()
                    },
                    Transform::from_xyz(0., (sprite.size.y - height) * 0.5, 2.59 - depth),
                    ChildOf(actor),
                ));
                if let Some(costume) = &costume {
                    head.insert(costume.clone());
                }
            }
            if let Some(costume) = costume {
                commands.entity(actor).insert(costume);
            }
        }
    }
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
}
