//! Compose future world coverage without advancing the production controller.
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use bevy::prelude::{Assets, Image};

use super::{
    BevyRuntimeShell, PublishedDestination, RenderedTilesetArt, Request, RuntimeShellSnapshot, TilePosition,
    compose_source_frame,
};

// Once the predicted center crosses a connected edge, prepare it with
// the receiving map's actual elevation domain and neighbor ownership.
// At corners only accept a center inside a real connected rectangle.
fn receiving_map<'a>(
    snapshot: &'a RuntimeShellSnapshot,
    map: &'a crate::RuntimeMapCatalogSnapshot,
    tile: TilePosition,
) -> (&'a crate::RuntimeMapCatalogSnapshot, TilePosition) {
    if cfg!(target_arch = "wasm32") || !map.map_name.starts_with("Mn") {
        return (map, tile);
    }
    let x = i32::from(tile.x);
    let y = i32::from(tile.y);
    let width = i32::from(map.attributes.width) * 2;
    let height = i32::from(map.attributes.height) * 2;
    for edge in &map.attributes.connections {
        let Some(next) = snapshot.maps.iter().find(|m| m.map_name == edge.target_map) else {
            continue;
        };
        let w = i32::from(next.attributes.width) * 2;
        let h = i32::from(next.attributes.height) * 2;
        let offset = edge.offset * 2;
        let (u, v) = match edge.direction.to_ascii_lowercase().as_str() {
            "north" => (x - offset, y + h),
            "south" => (x - offset, y - height),
            "west" => (x + w, y - offset),
            "east" => (x - width, y - offset),
            _ => continue,
        };
        if (0..w).contains(&u) && (0..h).contains(&v) && super::is_outdoors(next)
            && let (Ok(u), Ok(v)) = (i16::try_from(u), i16::try_from(v))
        {
            return (next, TilePosition::new(u, v));
        }
    }
    (map, tile)
}

pub(super) fn publish(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    target: Option<&crystal_voxel_view::WorldStreamTarget>,
    previous: &mut PublishedDestination,
    request: &mut crystal_voxel_view::DestinationPreload,
    cache: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) {
    let Some((map, arrival)) = target.and_then(|target| {
        let map = snapshot
            .maps
            .iter()
            .find(|map| map.map_name == target.map_id.as_ref())?;
        let arrival = TilePosition::new(
            i16::try_from(target.tile.x).ok()?,
            i16::try_from(target.tile.y).ok()?,
        );
        Some((map, arrival))
    }) else {
        #[cfg(not(target_arch = "wasm32"))]
        cache.arrival_art.stream_job.clear();
        request.stream_frame = None;
        previous.stream_key = None;
        previous.stream_content = None;
        return;
    };
    let (map, arrival) = receiving_map(snapshot, map, arrival);
    let period = match snapshot.progression.time.time_of_day {
        crystal_core::world::encounters::TimeOfDay::Morning => "morn",
        crystal_core::world::encounters::TimeOfDay::Day => "day",
        crystal_core::world::encounters::TimeOfDay::Night => "nite",
    };
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    map.map_name.hash(&mut hash);
    period.hash(&mut hash);
    super::super::outdoor_weather_policy::Ground::at(&map.map_name,&runtime.shell.session().state().time).hash(&mut hash);
    snapshot.seasonal_water.hash(&mut hash);
    if snapshot.seasonal_water != crystal_core::northstar::winter_water::Phase::Native {
        snapshot.overworld.map_name.hash(&mut hash);
    }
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
    arrival.x.hash(&mut hash);
    arrival.y.hash(&mut hash);
    let key = hash.finish();
    if previous.stream_key == Some(key) {
        #[cfg(not(target_arch = "wasm32"))]
        cache.arrival_art.stream_job.clear();
        return;
    }
    // Only the new request may be paired with this key. The renderer keeps
    // compatible resident and in-flight coverage independently.
    let stream = Request::Stream {
        previous: &mut request.stream_frame,
        same_content: previous.stream_content == Some(content),
    };
    match compose_source_frame(snapshot, runtime, map, arrival, period, cache, images, stream) {
        Ok(None) => return,
        Ok(Some(frame)) => request.stream_frame = Some(Arc::new(frame)),
        Err(error) => {
            #[cfg(not(target_arch = "wasm32"))]
            cache.arrival_art.stream_job.clear();
            bevy::log::warn!("world coverage source unavailable: {error:#}");
            request.stream_frame = None;
        }
    }
    previous.stream_key = Some(key);
    previous.stream_content = Some(content);
}
