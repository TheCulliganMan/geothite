//! Compose future world coverage without advancing the production controller.
use std::hash::{Hash, Hasher};

use bevy::prelude::{Assets, Image};

use super::{
    BevyRuntimeShell, PublishedDestination, RenderedTilesetArt, RuntimeShellSnapshot, TilePosition,
    compose_source_frame,
};

pub(super) fn publish(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    target: Option<&crystal_voxel_view::WorldStreamTarget>,
    previous: &mut PublishedDestination,
    request: &mut crystal_voxel_view::DestinationPreload,
    cache: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) {
    let Some((target, map, arrival)) = target.and_then(|target| {
        let map = snapshot
            .maps
            .iter()
            .find(|map| map.map_name == target.map_id.as_ref())?;
        let arrival = TilePosition::new(
            i16::try_from(target.tile.x).ok()?,
            i16::try_from(target.tile.y).ok()?,
        );
        Some((target, map, arrival))
    }) else {
        request.stream_frame = None;
        previous.stream_key = None;
        previous.stream_content = None;
        return;
    };
    let period = match snapshot.progression.time.time_of_day {
        crystal_core::world::encounters::TimeOfDay::Morning => "morn",
        crystal_core::world::encounters::TimeOfDay::Day => "day",
        crystal_core::world::encounters::TimeOfDay::Night => "nite",
    };
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    target.map_id.hash(&mut hash);
    period.hash(&mut hash);
    super::super::outdoor_weather_policy::Ground::at(&map.map_name,&runtime.shell.session().state().time).hash(&mut hash);
    snapshot.seasonal_water.hash(&mut hash);
    snapshot
        .progression
        .active_engine_flags
        .contains("ENGINE_FOREST_IS_RESTLESS")
        .hash(&mut hash);
    previous
        .stream_blocks
        .get(&map.map_name, &snapshot.maps)
        .hash(&mut hash);
    // Movement changes the window, not the drawing of its overlapping cells.
    let content = hash.finish();
    target.tile.hash(&mut hash);
    let key = hash.finish();
    if previous.stream_key == Some(key) {
        return;
    }
    // Only the new request may be paired with this key. The renderer keeps
    // compatible resident and in-flight coverage independently.
    let overlap = request.stream_frame.as_ref().filter(|_| previous.stream_content == Some(content));
    request.stream_frame =
        match compose_source_frame(snapshot, runtime, map, arrival, period, cache, images, overlap) {
            Ok(frame) => Some(frame),
            Err(error) => {
                bevy::log::warn!("world coverage source unavailable: {error:#}");
                None
            }
        };
    previous.stream_key = Some(key);
    previous.stream_content = Some(content);
}
