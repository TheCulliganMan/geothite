//! Prepare nearby doors and outdoor connections without advancing game state.
use super::*;

mod projection;
#[cfg(all(feature = "location-tester", not(target_arch = "wasm32")))]
#[path = "compiled_levels.rs"]
pub(super) mod compiled_levels;
#[cfg(not(target_arch = "wasm32"))]
mod workers;

#[path = "world_stream_publish.rs"]
mod streaming;

#[derive(Resource, Default)]
pub(super) struct PublishedDestination {
    key: Option<u64>,
    destination_blocks: connected_world_sources::BlockIdentity,
    stream_blocks: connected_world_sources::BlockIdentity,
    actor_map: String,
    anchor: Option<(String, TilePosition)>,
    snapshot: Option<Arc<RuntimeShellSnapshot>>,
    snow_ground: Option<bool>,
    last_error: Option<String>,
    stream_key: Option<u64>,
    stream_content: Option<u64>,
    stream_target: Option<crystal_voxel_view::WorldStreamTarget>,
}

impl PublishedDestination {
    // A doorway request owns its actor warmup. Keep the independent outdoor
    // coverage request and already prepared scenes intact while a bridge waits.
    fn clear_destination(&mut self, request: &mut crystal_voxel_view::DestinationPreload) {
        request.frame = None;
        request.actor_sources.clear();
        self.actor_map.clear();
        self.anchor = None;
        self.last_error = None;
        self.key = None;
    }
}

fn is_outdoors(map: &crate::RuntimeMapCatalogSnapshot) -> bool {
    map.attributes
        .environment
        .as_deref()
        .or_else(|| {
            map.metadata
                .as_ref()
                .map(|metadata| metadata.environment.as_str())
        })
        .is_some_and(|environment| {
            environment.eq_ignore_ascii_case("town") || environment.eq_ignore_ascii_case("route")
        })
}

fn exterior_destination(
    snapshot: &RuntimeShellSnapshot,
) -> Option<(&crate::RuntimeMapCatalogSnapshot, TilePosition)> {
    let current = snapshot
        .maps
        .iter()
        .find(|m| m.map_name == snapshot.overworld.map_name)?;
    if is_outdoors(current) {
        return None;
    }
    let mut queue = VecDeque::from([(current.as_ref(), 0)]);
    let mut visited = HashSet::from([current.map_name.as_str()]);
    while let Some((map, depth)) = queue.pop_front() {
        if depth >= 3 {
            continue;
        }
        for warp in &map.events.warps {
            let Some(target) = snapshot.maps.iter().find(|m| {
                m.map_name == warp.target_map
                    || m.metadata
                        .as_ref()
                        .is_some_and(|metadata| metadata.constant == warp.target_map_constant)
            }) else {
                continue;
            };
            if warp.target_warp_id <= 0 {
                continue;
            }
            let Some(arrival) = target
                .events
                .warps
                .get(warp.target_warp_id as usize - 1)
                .and_then(warp_tile_position_checked)
            else {
                continue;
            };
            if is_outdoors(target) {
                return Some((target, arrival));
            }
            if visited.insert(target.map_name.as_str()) {
                queue.push_back((target, depth + 1));
            }
        }
    }
    None
}

fn approaching_connection(map: &str, distance: i32) -> bool {
    // Grade and build the far side before reaching the last visible
    // tiles. At walking speed 24 steps provide about three seconds.
    distance <= if map.starts_with("Mn") { 24 } else { 40 }
}

// A small room's next physical doorway/stair is a stronger prediction
// than a remote exterior reached only after several floors. Use one bounded
// request, favour the player's direction when two exits compete, and never
// follow a dynamic return warp or self warp speculatively.
fn nearby_room_destination<'a>(
    snapshot:&'a RuntimeShellSnapshot,
    current:&crate::RuntimeMapCatalogSnapshot,
)->Option<(&'a crate::RuntimeMapCatalogSnapshot,TilePosition)> {
    let facing=snapshot.overworld.facing.delta();
    current.events.warps.iter().filter_map(|warp| {
        if warp.target_warp_id<=0{return None;}
        let door=warp_tile_position_checked(warp)?;
        let dx=i32::from(door.x)-i32::from(snapshot.overworld.tile.x);
        let dy=i32::from(door.y)-i32::from(snapshot.overworld.tile.y);
        let distance=dx.abs()+dy.abs();
        if distance>7{return None;}
        let target=snapshot.maps.iter().find(|m|m.map_name==warp.target_map
            ||m.metadata.as_ref().is_some_and(|meta|meta.constant==warp.target_map_constant))?;
        if target.map_name==current.map_name{return None;}
        let arrival=target.events.warps.get(warp.target_warp_id as usize-1)
            .and_then(warp_tile_position_checked)?;
        let behind=dx*i32::from(facing.0)+dy*i32::from(facing.1)<0;
        // Distance dominates; facing breaks close alternatives so a town
        // entrance behind us does not monopolize preparation of a stair ahead.
        let rank=distance*2+if behind{3}else{0};
        Some((rank,distance,target.as_ref(),arrival))
    }).min_by_key(|(rank,distance,_,_)|(*rank,*distance))
        .map(|(_,_,map,arrival)|(map,arrival))
}

// Keep one nearby destination warm. Indoors, prepare the next physical room
// before falling back to an exterior lookahead; outdoors, keep existing rules.
fn connection_destination<'a>(
    snapshot: &'a RuntimeShellSnapshot,
    current: &crate::RuntimeMapCatalogSnapshot,
    tile: TilePosition,
    forward_only: bool,
) -> Option<(i32, &'a crate::RuntimeMapCatalogSnapshot, TilePosition)> {
    current
        .attributes
        .connections
        .iter()
        .filter_map(|connection| {
            let target = snapshot
                .maps
                .iter()
                .find(|map| map.map_name == connection.target_map)?;
            if !is_outdoors(target) {
                return None;
            }
            let width = i32::from(current.attributes.width) * 2;
            let height = i32::from(current.attributes.height) * 2;
            let tw = i32::from(target.attributes.width) * 2;
            let th = i32::from(target.attributes.height) * 2;
            let offset = connection.offset * 2;
            let x = i32::from(tile.x);
            let y = i32::from(tile.y);
            let (distance, ax, ay) = match connection.direction.to_ascii_lowercase().as_str() {
                "north" if (0..tw).contains(&(x - offset)) => (y + 1, x - offset, th - 1),
                "south" if (0..tw).contains(&(x - offset)) => (height - y, x - offset, 0),
                "west" if (0..th).contains(&(y - offset)) => (x + 1, tw - 1, y - offset),
                "east" if (0..th).contains(&(y - offset)) => (width - x, 0, y - offset),
                _ => return None,
            };
            if !approaching_connection(&current.map_name, distance) {
                return None;
            }
            // A short connector can be crossed in less time than it takes
            // to grade and build its far side. Prefer the exit ahead over
            // the one just crossed, while leaving nearby doors eligible.
            let facing = snapshot.overworld.facing.delta();
            let ahead = matches!(
                (connection.direction.to_ascii_lowercase().as_str(), facing),
                ("north", (0, -1)) | ("south", (0, 1))
                    | ("east", (1, 0)) | ("west", (-1, 0))
            );
            if forward_only && (!ahead || distance > 16) {
                return None;
            }
            let priority = current.map_name.starts_with("Mn") && ahead && distance <= 24;
            Some((!priority, distance, target, TilePosition::new(ax as i16, ay as i16)))
        })
        .min_by_key(|(ordinary, distance, _, _)| (*ordinary, *distance))
        .map(|(_, distance, map, position)| (distance, map.as_ref(), position))
}

fn render_sources<'a>(
    snapshot: &'a RuntimeShellSnapshot,
    map: &crate::RuntimeMapCatalogSnapshot,
    window: VisualWorldWindow,
    period: &str,
) -> Result<Vec<ResolvedRenderSource<'a>>> {
    catalog_sources(&snapshot.maps, &snapshot.tilesets, map, window, period)
}

pub(super) fn catalog_sources<'a>(
    maps: &'a [Arc<crate::RuntimeMapCatalogSnapshot>],
    tilesets: &'a [crate::RuntimeTilesetCatalogSnapshot],
    map: &crate::RuntimeMapCatalogSnapshot,
    window: VisualWorldWindow,
    period: &str,
) -> Result<Vec<ResolvedRenderSource<'a>>> {
    let mut sources = Vec::new();
    for (map, x, y) in connected_world_sources::placements(&map.map_name, maps, window)? {
        let tileset = tilesets
            .iter()
            .find(|t| t.tileset_id == map.attributes.tileset_name)
            .context("destination tileset")?;
        let key = TilesetArtKey {
            tileset_id: tileset.tileset_id.clone(),
            time_of_day: visible_effective_map_time_of_day(map, period, false).into(),
            palette_map: tileset.palette_map.clone(),
        };
        sources.push(ResolvedRenderSource {
            map,
            tileset,
            art_key: key,
            origin_x: x,
            origin_y: y,
            width: i32::from(map.attributes.width) * 4,
            height: i32::from(map.attributes.height) * 4,
        });
    }
    Ok(sources)
}

// On a short connector the next crossing may precede completion of a
// single grade job. Queue its elevation only, without painting another atlas.
fn warm_forward_grade(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    connector: &crate::RuntimeMapCatalogSnapshot,
    tile: TilePosition,
    period: &str,
    cache: &mut RenderedTilesetArt,
) -> Result<()> {
    let Some((_, map, arrival)) = connection_destination(snapshot, connector, tile, true) else {
        return Ok(());
    };
    if map.map_name == snapshot.overworld.map_name || !map.map_name.starts_with("Mn") {
        return Ok(());
    }
    let (width, height) =
        render_tile_bounds_i16(&map.map_name, map.attributes.width, map.attributes.height)?;
    let (x, y) = connection_composite_viewport_origin(
        snapshot, map, arrival.x * 2, arrival.y * 2, width, height,
    )
    .context("forward viewport")?;
    let window = visual_world_map_window(true, IVec2::new(i32::from(x), i32::from(y)), map);
    let sources = render_sources(snapshot, map, window, period)?;
    // Reserve forward speculation for larger domains on short connectors.
    if sources.iter().map(|s| s.width * s.height).sum::<i32>() >= 4096 {
        let runtime = runtime.shell.runtime();
        let ledges = cache.terrace_cache.edges(&sources, runtime)?;
        cache.terrace_cache.resolve(snapshot, &sources, runtime, &ledges, None)?;
    }
    Ok(())
}

fn destination(
    snapshot: &RuntimeShellSnapshot,
) -> Option<(&crate::RuntimeMapCatalogSnapshot, TilePosition)> {
    let current = snapshot
        .maps
        .iter()
        .find(|m| m.map_name == snapshot.overworld.map_name)?;
    if !is_outdoors(current) {
        return nearby_room_destination(snapshot,current).or_else(||exterior_destination(snapshot));
    }
    let doorway = current
        .events
        .warps
        .iter()
        .filter_map(|warp| {
            if warp.target_warp_id <= 0 {
                return None;
            }
            let door = warp_tile_position_checked(warp)?;
            let distance = (i32::from(door.x) - i32::from(snapshot.overworld.tile.x)).abs()
                + (i32::from(door.y) - i32::from(snapshot.overworld.tile.y)).abs();
            if distance > 8 {
                return None;
            }
            let target = snapshot.maps.iter().find(|m| {
                m.map_name == warp.target_map
                    || m.metadata
                        .as_ref()
                        .is_some_and(|metadata| metadata.constant == warp.target_map_constant)
            })?;
            if target.map_name == current.map_name {
                return None;
            }
            let arrival = target
                .events
                .warps
                .get(warp.target_warp_id as usize - 1)
                .and_then(warp_tile_position_checked)?;
            Some((distance, target.as_ref(), arrival))
        })
        .min_by_key(|(distance, _, _)| *distance);
    let connection = connection_destination(snapshot, current, snapshot.overworld.tile, false);
    doorway
        .into_iter()
        .chain(connection)
        .min_by_key(|(distance, _, _)| *distance)
        .map(|(_, map, arrival)| (map, arrival))
}

// For the last two steps at a doorway, a short sideways approach is a
// poor predictor of onward outdoor travel. Keep the existing stream window.
fn approaching_room(snapshot: &RuntimeShellSnapshot, target: &crate::RuntimeMapCatalogSnapshot) -> bool {
    if is_outdoors(target) {
        return false;
    }
    let player = snapshot.overworld.tile;
    snapshot.maps.iter()
        .find(|map| map.map_name == snapshot.overworld.map_name)
        .is_some_and(|map| is_outdoors(map) && map.events.warps.iter().any(|warp| {
            warp.target_warp_id > 0
                && (warp.target_map == target.map_name
                    || target.metadata.as_ref().is_some_and(|m| m.constant == warp.target_map_constant))
                && warp_tile_position_checked(warp).is_some_and(|door| {
                    i32::from(door.x.abs_diff(player.x)) + i32::from(door.y.abs_diff(player.y)) <= 2
                })
        }))
}

pub(super) fn publish(
    current: Res<crystal_render_api::VisualWorldFrame>,
    status: Option<Res<crystal_voxel_view::VoxelViewStatus>>,
    mut yielded_map: Local<Option<Arc<str>>>,
    stream: Res<crystal_voxel_view::WorldStreamStatus>,
    runtime: Res<BevyRuntimeShell>,
    mut previous: ResMut<PublishedDestination>,
    mut cache: ResMut<RenderedTilesetArt>,
    mut images: ResMut<Assets<Image>>,
    mut request: ResMut<crystal_voxel_view::DestinationPreload>,
) {
    let _trace = crystal_voxel_view::loading_trace::span("world.prepare_sources", || {
        serde_json::json!({"map": current.map_id.as_ref()})
    });
    let mut resolved = false;
    let preload = request.bypass_change_detection();
    for frame in [&mut preload.frame, &mut preload.stream_frame].into_iter().flatten() {
        if let Some(result) = frame.pending_terrace.as_ref().and_then(|job| job.get()).cloned() {
            // Pending sources aren't submitted until this solve completes.
            let frame = Arc::make_mut(frame);
            frame.terrace_datum = result;
            frame.pending_terrace = None;
            resolved = true;
        }
    }
    if resolved {
        request.set_changed();
    }
    // Native workers can prepare the known destination while the initial room
    // settles. This reads the source catalog without advancing controller input.
    if !current.active || !crystal_voxel_view::destination_preload_supported() {
        *yielded_map = None;
        return;
    }
    // This system runs before render sync. Give the destination its first
    // frame before composing another atlas on the same thread. Leave the
    // previous request intact so an arriving preload can still be promoted.
    // Never gate recovery on a successful draw or wait for full detail.
    if cfg!(not(target_arch = "wasm32"))
        && yielded_map.as_ref() != Some(&current.map_id)
    {
        *yielded_map = Some(Arc::clone(&current.map_id));
        if status.as_ref().is_some_and(|view| {
            (view.progressive || !view.terrain_pending
                || (view.active && current.grid_size == UVec2::splat(80)
                    && current.map_id.starts_with("Mn"))) && view.terrain_map.as_deref() != Some(current.map_id.as_ref())
        }) {
            return;
        }
    }
    // Source publication must continue before the first scene and while a
    // late resident window lacks player support. Workers need the latest
    // coverage request to recover; visible 3D is not a prerequisite for it.
    let Some((_, snapshot)) = runtime.cached_snapshot.as_ref() else {
        return;
    };
    // The controller crosses the door before the presentation finishes the
    // outgoing step. Keep the exact arrival atlas through that gap. Looking
    // for the exit now would replace the room before its first visible scan.
    if cfg!(not(target_arch = "wasm32"))
        && current.map_id.starts_with("Mn")
        && current.map_id.as_ref() != snapshot.overworld.map_name
        && request.frame.as_ref().is_some_and(|room| {
            room.map_id.as_ref() == snapshot.overworld.map_name
        })
    {
        return;
    }
    // Animation/camera updates retain this immutable snapshot. Do not traverse
    // the map graph and hash every connected block again on display refreshes.
    let snapshot_changed = previous
        .snapshot
        .as_ref()
        .is_none_or(|old| !Arc::ptr_eq(old, snapshot));
    #[cfg(not(target_arch = "wasm32"))]
    let sheets_changed = cache.tileset_jobs.active()
        && tileset_images::preload::poll(&runtime.asset_root, &mut cache, &mut images);
    #[cfg(target_arch = "wasm32")]
    let sheets_changed = false;
    #[cfg(not(target_arch = "wasm32"))]
    let projection_ready = cache.arrival_art.stream_job.ready() || cache.arrival_art.door_job.ready();
    #[cfg(target_arch = "wasm32")]
    let projection_ready = false;
    let stream_changed = previous.stream_target != stream.target;
    let climate_changed=previous.snow_ground!=current.snow_ground;
    if !snapshot_changed && !stream_changed && !climate_changed && !sheets_changed && !projection_ready {
        return;
    }
    previous.snapshot = Some(Arc::clone(snapshot));
    previous.snow_ground=current.snow_ground;
    previous.stream_target.clone_from(&stream.target);
    let old_stream_key = previous.stream_key;
    let next = destination(snapshot);
    if cfg!(not(target_arch = "wasm32"))
        && current.grid_size == UVec2::splat(80)
        && current.map_id.starts_with("Mn")
        && stream.target.as_ref().is_some_and(|target| target.map_id == current.map_id)
        && status.as_ref().is_some_and(|view| {
            view.active && !view.progressive && !view.terrain_pending && !view.scene_held
                && view.terrain_map.as_deref() == Some(current.map_id.as_ref())
        })
        && next.is_some_and(|(room, _)| approaching_room(snapshot, room))
    {
        #[cfg(not(target_arch = "wasm32"))]
        cache.arrival_art.stream_job.clear();
    } else {
        streaming::publish(
            snapshot,
            &runtime,
            stream.target.as_ref(),
            &mut previous,
            &mut request,
            &mut cache,
            &mut images,
        );
    }
    // Compose only one speculative atlas per update. Revisit the door
    // even if the player stands still on the next frame.
    if cfg!(not(target_arch = "wasm32")) && current.grid_size == UVec2::splat(80)
        && current.map_id.starts_with("Mn") && previous.stream_key.is_some()
        && old_stream_key != previous.stream_key
    {
        previous.snapshot = None;
        return;
    }
    let Some((map, mut arrival)) = next else {
        #[cfg(not(target_arch = "wasm32"))]
        cache.arrival_art.door_job.clear();
        previous.clear_destination(&mut request);
        return;
    };
    // Preserve in-flight work across small movements parallel to a boundary.
    if let Some((name, old)) = &previous.anchor {
        let tolerance = if cfg!(not(target_arch = "wasm32"))
            && current.grid_size == UVec2::splat(80)
            && map.map_name.starts_with("Mn") && is_outdoors(map)
        {
            8
        } else {
            4
        };
        if name == &map.map_name
            && (i32::from(old.x) - i32::from(arrival.x)).abs() <= tolerance
            && (i32::from(old.y) - i32::from(arrival.y)).abs() <= tolerance
        {
            arrival = *old;
        }
    }
    let period = match snapshot.progression.time.time_of_day {
        crystal_core::world::encounters::TimeOfDay::Morning => "morn",
        crystal_core::world::encounters::TimeOfDay::Day => "day",
        crystal_core::world::encounters::TimeOfDay::Night => "nite",
    };
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    map.map_name.hash(&mut hash);
    arrival.x.hash(&mut hash);
    arrival.y.hash(&mut hash);
    period.hash(&mut hash);
    current.snow_ground.hash(&mut hash);
    snapshot.seasonal_water.hash(&mut hash);
    if snapshot.seasonal_water != crystal_core::northstar::winter_water::Phase::Native {
        snapshot.overworld.map_name.hash(&mut hash);
    }
    snapshot.progression.active_engine_flags.contains("ENGINE_FOREST_IS_RESTLESS")
        .hash(&mut hash);
    snapshot.trainer.player_gender.hash(&mut hash);
    snapshot.script_events.variable_sprites.hash(&mut hash);
    // Include all contributing map writes, including a connected neighbor.
    previous
        .destination_blocks
        .get(&map.map_name, &snapshot.maps)
        .hash(&mut hash);
    let key = hash.finish();
    if previous.key == Some(key) {
        #[cfg(not(target_arch = "wasm32"))]
        cache.arrival_art.door_job.clear();
        if request.frame.is_some() && previous.actor_map != snapshot.overworld.map_name {
            request.actor_sources = lookahead_actor_sources(snapshot, &runtime, map);
            previous.actor_map = snapshot.overworld.map_name.clone();
        }
        return;
    }
    // Center a connected arrival slightly inside the destination. The
    // boundary remains in the overlap guard, with eight more render cells
    // ahead if the player turns before the next stream window is ready.
    // Keep the real arrival for the cache key and onward prediction.
    let mut center = arrival;
    if cfg!(not(target_arch = "wasm32"))
        && current.grid_size == UVec2::splat(80)
        && map.map_name.starts_with("Mn")
        && is_outdoors(map)
        && let Some(connection) = snapshot.maps.iter()
            .find(|entry| entry.map_name == snapshot.overworld.map_name)
            .and_then(|entry| entry.attributes.connections.iter()
                .find(|edge| edge.target_map == map.map_name))
    {
        match connection.direction.to_ascii_lowercase().as_str() {
            "north" if map.attributes.height > 4 => center.y -= 4,
            "south" if map.attributes.height > 4 => center.y += 4,
            "west" if map.attributes.width > 4 => center.x -= 4,
            "east" if map.attributes.width > 4 => center.x += 4,
            _ => {}
        }
    }
    match compose_source_frame(
        snapshot,
        &runtime,
        map,
        center,
        period,
        &mut cache,
        &mut images,
        Request::Door,
    ) {
        Ok(None) => return,
        Ok(Some(frame)) => {
            if cfg!(not(any(test, target_arch = "wasm32")))
                && frame.grid_size == UVec2::splat(80)
                && map.map_name.starts_with("Mn")
                && is_outdoors(map)
                && let Err(error) = warm_forward_grade(
                    snapshot, &runtime, map, arrival, period, &mut cache,
                )
            {
                bevy::log::debug!("forward grade unavailable: {error:#}");
            }
            previous.last_error = None;
            request.actor_sources = lookahead_actor_sources(snapshot, &runtime, map);
            previous.actor_map = snapshot.overworld.map_name.clone();
            request.frame = Some(Arc::new(frame));
            previous.anchor = Some((map.map_name.clone(), arrival));
        }
        Err(error) => {
            #[cfg(not(target_arch = "wasm32"))]
            cache.arrival_art.door_job.clear();
            previous.clear_destination(&mut request);
            previous.last_error = Some(format!("{error:#}"));
            bevy::log::warn!("outdoor preload source unavailable: {error:#}");
        }
    }
    // Avoid retrying an unavailable source on every unchanged snapshot.
    previous.key = Some(key);
}

// Keep characters on the immediate indoor waypoint warm as well as the
// exterior. This does not allocate another terrain scene or advance a script.
fn lookahead_actor_sources(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    target: &crate::RuntimeMapCatalogSnapshot,
) -> Vec<Arc<str>> {
    let mut sources = actor_sources(snapshot, runtime, target);
    if let Some(current) = snapshot
        .maps
        .iter()
        .find(|m| m.map_name == snapshot.overworld.map_name)
        .filter(|current| !is_outdoors(current) && is_outdoors(target))
    {
        sources.extend(actor_sources(snapshot, runtime, current));
        let mut visited = HashSet::from([current.map_name.as_str()]);
        for warp in current
            .events
            .warps
            .iter()
            .filter(|warp| warp.target_warp_id > 0)
            .take(4)
        {
            let Some(room) = snapshot
                .maps
                .iter()
                .find(|m| {
                    m.map_name == warp.target_map
                        || m.metadata
                            .as_ref()
                            .is_some_and(|metadata| metadata.constant == warp.target_map_constant)
                })
                .filter(|room| !is_outdoors(room))
            else {
                continue;
            };
            if visited.insert(room.map_name.as_str()) {
                sources.extend(actor_sources(snapshot, runtime, room));
            }
        }
    }
    sources.sort_unstable();
    sources.dedup();
    sources
}

fn actor_sources(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    map: &crate::RuntimeMapCatalogSnapshot,
) -> Vec<Arc<str>> {
    let player = if snapshot.trainer.player_gender == PLAYER_GENDER_FEMALE {
        "kris"
    } else {
        "chris"
    };
    let mut sources = vec![Arc::from(northstar_models::player(&runtime.runtime, player))];
    let snow = super::outdoor_weather_policy::Ground::at(
        &map.map_name,
        &runtime.shell.session().state().time,
    ) == super::outdoor_weather_policy::Ground::Snow;
    for object in &map.objects {
        if let Some(tree) = northstar_field::route_tree(snapshot, object, snow) {
            sources.push(Arc::from(tree.source()));
            continue;
        }
        let bitmap = resolve_visible_object_sprite_asset_id(
            &runtime.asset_root,
            &object.sprite,
            &snapshot.script_events.variable_sprites,
            &snapshot.presentation.menu_icons,
        );
        let actor = northstar_models::field(
            runtime.shell.runtime(),
            &map.map_name,
            object,
            &object.sprite,
            &bitmap,
            &snapshot.script_events.variable_sprites,
            &snapshot.presentation.menu_icons,
        );
        sources.push(Arc::from(actor.model));
    }
    sources.sort_unstable();
    sources.dedup();
    sources
}

#[cfg(test)]
pub(super) fn source_frame(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    map: &crate::RuntimeMapCatalogSnapshot,
    arrival: TilePosition,
    period: &str,
    cache: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<crystal_render_api::VisualWorldFrame> {
    compose_source_frame(snapshot, runtime, map, arrival, period, cache, images, Request::Door)
        .and_then(|frame| frame.context("test destination should be synchronous"))
}

enum Request<'a> {
    Door,
    Stream {
        previous: &'a mut Option<Arc<crystal_render_api::VisualWorldFrame>>,
        same_content: bool,
    },
}

type Drawing = (bevy::asset::AssetId<Image>, u64);

/// Only identify the two active requests. Never keep an old atlas alive.
#[derive(Default)]
pub(super) struct ArrivalArt {
    door: Option<Drawing>,
    stream: Option<Drawing>,
    stream_usage: marais_atlas::Usage,
    #[cfg(not(target_arch = "wasm32"))]
    door_job: workers::Slot,
    #[cfg(not(target_arch = "wasm32"))]
    stream_job: workers::Slot,
}

impl ArrivalArt {
    pub(super) fn best<'a>(
        &self,
        preload: &'a crystal_voxel_view::DestinationPreload,
        map: &str,
        window: VisualWorldWindow,
        drawing: impl FnOnce() -> u64,
    ) -> Option<&'a crystal_render_api::VisualWorldFrame> {
        // At a connection both jobs may have the right map and different
        // crops. Authenticate against live inputs once, then prefer the
        // window with the most usable cells.
        let drawing = std::cell::LazyCell::new(drawing);
        [
            (preload.frame.as_deref(), self.door),
            (preload.stream_frame.as_deref(), self.stream),
        ]
        .into_iter()
        .filter_map(|(frame, receipt)| {
            let frame = frame?;
            let (atlas, key) = receipt?;
            if frame.map_id.as_ref() != map || frame.grid_size != window.size
                || frame.map_texture.id() != atlas
                || frame.tiles.len() != window.size.element_product() as usize
            {
                return None;
            }
            let overlap = window.size.as_ivec2() - (window.origin - frame.grid_origin).abs();
            (overlap.min_element() > 0 && key == *drawing)
                .then_some((overlap.element_product(), frame))
        })
        .max_by_key(|(area, _)| *area)
        .map(|(_, frame)| frame)
    }
}

/// Only share the whole image after matching the crop and the final live
/// textures. The caller has already checked region ownership and palette.
pub(super) fn exact_atlas(
    arrival: Option<&crystal_render_api::VisualWorldFrame>,
    window: VisualWorldWindow,
    tiles: &[crystal_render_api::VisualTile],
    images: &Assets<Image>,
) -> Option<Handle<Image>> {
    let frame = arrival?;
    if frame.grid_origin != window.origin || frame.grid_size != window.size
        || frame.tiles.len() != tiles.len()
        || !frame.tiles.iter().zip(tiles).all(|(prior, live)| prior.texture == live.texture)
    {
        return None;
    }
    let image = images.get(&frame.map_texture)?;
    (image.size() == window.size * 8
        && image.data.as_ref()?.len() == tiles.len() * 256)
        .then(|| frame.map_texture.clone())
}

pub(super) fn water_phase(
    source: &ResolvedRenderSource<'_>,
    snapshot: &RuntimeShellSnapshot,
    ground: outdoor_weather_policy::Ground,
) -> crystal_core::northstar::winter_water::Phase {
    use crystal_core::northstar::winter_water::Phase;

    if source.map.map_name == snapshot.overworld.map_name && snapshot.seasonal_water != Phase::Native {
        snapshot.seasonal_water
    } else if ground == outdoor_weather_policy::Ground::Snow {
        Phase::Frozen
    } else {
        Phase::Open
    }
}

// Key the actual drawing inputs, including the effective water phase for
// each owner. Crossing a seam can change which owner has a seasonal override.
pub(super) fn drawing_key(
    sources: &[ResolvedRenderSource<'_>],
    snapshot: &RuntimeShellSnapshot,
    ground: outdoor_weather_policy::Ground,
) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    ground.hash(&mut hash);
    snapshot.progression.active_engine_flags.contains("ENGINE_FOREST_IS_RESTLESS")
        .hash(&mut hash);
    for source in sources {
        source.map.map_name.hash(&mut hash);
        source.art_key.hash(&mut hash);
        source.map.blocks.hash(&mut hash);
        source.map.attributes.border_block.hash(&mut hash);
        (source.origin_x, source.origin_y, source.width, source.height).hash(&mut hash);
        water_phase(source, snapshot, ground).hash(&mut hash);
    }
    hash.finish()
}

fn compose_source_frame(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    map: &crate::RuntimeMapCatalogSnapshot,
    arrival: TilePosition,
    period: &str,
    cache: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    request: Request<'_>,
) -> Result<Option<crystal_render_api::VisualWorldFrame>> {
    let (width, height) =
        render_tile_bounds_i16(&map.map_name, map.attributes.width, map.attributes.height)?;
    let (x, y) = connection_composite_viewport_origin(
        snapshot,
        map,
        arrival.x * 2,
        arrival.y * 2,
        width,
        height,
    )
    .context("destination viewport")?;
    let window = visual_world_map_window(true, IVec2::new(i32::from(x), i32::from(y)), map);
    compose_window(snapshot, runtime, map, period, cache, images, request, window, (x, y))
}

fn compose_window(
    snapshot: &RuntimeShellSnapshot,
    runtime: &BevyRuntimeShell,
    map: &crate::RuntimeMapCatalogSnapshot,
    period: &str,
    cache: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    request: Request<'_>,
    window: VisualWorldWindow,
    (x, y): (i16, i16),
) -> Result<Option<crystal_render_api::VisualWorldFrame>> {
    let (width, height) =
        render_tile_bounds_i16(&map.map_name, map.attributes.width, map.attributes.height)?;
    let streaming = matches!(&request, Request::Stream { .. });
    #[cfg(not(target_arch = "wasm32"))]
    let slot = if streaming {
        &mut cache.arrival_art.stream_job
    } else {
        &mut cache.arrival_art.door_job
    };
    #[cfg(not(target_arch = "wasm32"))]
    if slot.active() && !slot.ready() {
        return Ok(None);
    }
    let sources = render_sources(snapshot, map, window, period)?;
    #[cfg(not(target_arch = "wasm32"))]
    if tileset_images::preload::pending(&runtime.asset_root, &map.map_name, &sources, cache, images)? {
        if streaming {
            cache.arrival_art.stream_job.clear();
        } else {
            cache.arrival_art.door_job.clear();
        }
        // Leave the previous frame and its receipt together until a replacement
        // can be composed. A job completion wakes prediction without new input.
        return Ok(None);
    }
    let _trace = crystal_voxel_view::loading_trace::span("world.compose_preload", || {
        serde_json::json!({"map": map.map_name.as_str()})
    });
    for source in &sources {
        let key = &source.art_key;
        if !cache.cache.contains_key(key) {
            let art = load_tileset_art(
                &runtime.asset_root,
                &key.tileset_id,
                &key.time_of_day,
                &key.palette_map,
                images,
            )?;
            cache.cache.insert(key.clone(), art.into());
        }
    }
    timber_rooms::prepare(&sources, cache, images)?;
    // Match the live visual atlas. Bridge OAM is composited separately on
    // the classic LCD and must not veto a whole connected 3D terrain window.
    let (w, h) = (window.size.x as i16, window.size.y as i16);
    let source_regions = visual_source_regions(&sources);
    let ground = outdoor_weather_policy::Ground::at(&map.map_name, &runtime.shell.session().state().time);
    let drawing = (cfg!(not(target_arch = "wasm32")) && map.map_name.starts_with("Mn"))
        .then(|| drawing_key(&sources, snapshot, ground));
    // Use the old frame only for the exact same contributors and drawing.
    // Keep it installed until the replacement has finished on the worker.
    let overlap = match &request {
        Request::Door => None,
        Request::Stream { previous, same_content } => (**previous).as_ref().filter(|old| {
            *same_content && old.source_regions == source_regions
                && drawing.is_none_or(|key| {
                    cache.arrival_art.stream == Some((old.map_texture.id(), key))
                })
        }),
    };
    let ledges = cache.terrace_cache.edges(&sources, runtime.shell.runtime())?;
    let datum = cache.terrace_cache.resolve(
        snapshot, &sources, runtime.shell.runtime(), &ledges, None,
    )?;
    let sheets: Vec<_> = sources
        .iter()
        .map(|source| projection::Sheet {
            art: Arc::clone(&cache.cache[&source.art_key]),
            water: water_phase(source, snapshot, ground),
        })
        .collect();
    let view = projection::View {
        drawings: Arc::clone(&cache.terrace_cache.drawings),
        window,
        ground,
        frame: runtime.lcd_animation_frame,
        sparse: drawing.is_some() && overlap.is_some_and(|old| Arc::strong_count(old) == 1),
        restless: snapshot.progression.active_engine_flags.contains("ENGINE_FOREST_IS_RESTLESS"),
    };
    let immediate = |view: projection::View, sheets: &[projection::Sheet]| {
        projection::build(
            view, &runtime.asset_root, runtime.shell.runtime(), &sources, sheets,
            overlap.map(Arc::as_ref),
        )
    };
    let kind = if streaming { "stream" } else { "door" };
    #[cfg(not(target_arch = "wasm32"))]
    let grid = if !cfg!(test)
        && let Some(key) = drawing
        && let Some(pool) = bevy::tasks::AsyncComputeTaskPool::try_get()
    {
        let job = if streaming {
            &mut cache.arrival_art.stream_job
        } else {
            &mut cache.arrival_art.door_job
        };
        let Some(grid) = job.project(
            pool, runtime, snapshot, view, &sources, sheets, overlap, key, kind,
        )? else {
            return Ok(None);
        };
        grid
    } else {
        immediate(view, &sheets)?
    };
    #[cfg(target_arch = "wasm32")]
    let grid = immediate(view, &sheets)?;
    let mut overlap = match request {
        Request::Door => None,
        Request::Stream { previous, .. } => previous.take(),
    };
    let (tiles, slide) = {
        let _bind = crystal_voxel_view::loading_trace::span("world.bind_preload", || {
            serde_json::json!({"map": map.map_name, "kind": kind, "cells": window.size.element_product()})
        });
        grid.publish(
            overlap.as_mut(), &mut cache.visual_seasonal, images, &runtime.asset_root,
            runtime.lcd_animation_frame,
        )?
    };
    let snow = ground == outdoor_weather_policy::Ground::Snow;
    let ready = datum.get().cloned();
    let mut identity = std::collections::hash_map::DefaultHasher::new();
    period.hash(&mut identity);
    for tile in &tiles {
        tile.texture.id().hash(&mut identity);
    }
    let revision = visual_terrain_revision(identity.finish(), (x, y), &tiles);
    let pixels = slide.as_ref().zip(overlap.as_ref()).and_then(|(slide, old)| {
        (cache.arrival_art.stream_usage == marais_atlas::Usage::Plain(old.grid_origin))
            .then_some(marais_atlas::Reuse::ReadOnly { handle: &old.map_texture, slide })
    });
    let (map_texture, usage) = marais_atlas::compose(&tiles, &sources, window, snow, pixels, images);
    let mut frame = crystal_render_api::VisualWorldFrame {
        canopy_stage: if map.map_name.starts_with("Mn") {
            let date = runtime.shell.session().state().time.landscape_date();
            crystal_render_api::CanopySeason::at(date.month, date.day).stage
        } else {
            Default::default()
        },
        snow_ground: map.map_name.starts_with("Mn").then(|| outdoor_weather_policy::snow_cover(&runtime.shell.session().state().time)),
        active: true,
        map_id: map.map_name.as_str().into(),
        source_regions,
        source_map_size_core_tiles: Some(UVec2::new(width as u32 / 2, height as u32 / 2)),
        boundary_warps: map
            .events
            .warps
            .iter()
            .filter_map(warp_tile_position_checked)
            .map(|tile| IVec2::new(i32::from(tile.x), i32::from(tile.y)))
            .collect(),
        jump_ledges: ledges,
        pending_terrace: ready.is_none().then_some(datum),
        terrace_datum: ready.flatten(),
        terrain_revision: revision,
        grid_origin: window.origin,
        map_texture,
        center: Vec2::ZERO,
        view_center: Vec2::ZERO,
        viewport_size: Vec2::new(PLAYFIELD_WIDTH, PLAYFIELD_HEIGHT),
        tile_size: Vec2::splat(TILE_SIZE),
        grid_size: UVec2::new(w as u32, h as u32),
        tiles,
        actors: Vec::new(),
    };
    if let Some(mut image) = images.get_mut(&frame.map_texture) {
        crystal_voxel_view::stage_source_atlas(&mut image);
    }
    frame.anchor_to_map();
    // Room and cave windows use different sizes from outdoor routes. The
    // consumer checks the actual size, crop, contributors and palette.
    let receipt = drawing.map(|key| (frame.map_texture.id(), key));
    if streaming {
        cache.arrival_art.stream = receipt;
        cache.arrival_art.stream_usage = usage;
    } else {
        cache.arrival_art.door = receipt;
    }
    Ok(Some(frame))
}

#[cfg(test)]
mod tests {
    use super::*;
    include!("world_stream_support_tests.rs");

    #[test]
    fn inside_stairs_preload_the_actual_next_room_not_the_town_through_it() {
        let root=AssetRoot::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap());
        let pack=std::env::var_os("CRYSTAL_RENDER_TEST_PACK").map(PathBuf::from)
            .unwrap_or_else(||root.repository_root.join("content-packs/core-modular.crystalpack"));
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,
            crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap()).unwrap();
        let shell=initialize_bevy_runtime_shell(root.clone(),runtime.clone(),BevyShellStart::NewGameAtRuntimeTile{
            spawn_identifier:runtime.title_new_game_spawn_identifier().unwrap(),map_name:"PlayersHouse2F".into(),
            tile_x:7,tile_y:3},BevyShellConfig{smoke_player_name:Some("CHRIS".into()),..default()}).unwrap();
        let mut snapshot=shell.shell.snapshot().unwrap();
        snapshot.overworld.facing=Direction::Up;
        let before=snapshot.state_checksum.clone();
        let (target,arrival)=destination(&snapshot).expect("nearby interior stairs");
        assert_eq!(target.map_name,"PlayersHouse1F");
        assert_eq!(arrival,TilePosition::new(9,0));
        let (outside,_)=exterior_destination(&snapshot).expect("remote fallback");
        assert_eq!(outside.map_name,"NewBarkTown");
        assert_eq!(snapshot.state_checksum,before);
        // The actual Northstar pack uses the same route for the Link Club.
        if snapshot.maps.iter().any(|m|m.map_name=="MnRochesterPokecenter1F") {
            snapshot.overworld.map_name="MnRochesterPokecenter1F".into();
            snapshot.overworld.tile=TilePosition::new(1,7);
            snapshot.overworld.facing=Direction::Left;
            let (target,arrival)=destination(&snapshot).expect("nearby Northstar Link Club stairs");
            assert_eq!(target.map_name,"Pokecenter2F");
            assert_eq!(arrival,TilePosition::new(0,7));
            assert_eq!(snapshot.state_checksum,before);
        }
    }

    #[test]
    fn minnesota_connections_prefetch_only_on_the_near_approach() {
        for map in ["MnWinona", "MnR01C00R00"] {
            assert!(approaching_connection(map, 24));
            assert!(!approaching_connection(map, 25));
        }
        assert!(approaching_connection("Route29", 40));
        assert!(!approaching_connection("Route29", 41));
    }

    #[test]
    fn arriving_window_prefers_more_overlap_and_rejects_stale_art() {
        use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};

        let mut images = Assets::<Image>::default();
        let mut make = |x| Arc::new(VisualWorldFrame {
            map_id: "MnWinona".into(),
            grid_origin: IVec2::new(x, 0),
            grid_size: UVec2::new(4, 1),
            map_texture: images.add(Image::new(
                Extent3d { width: 32, height: 8, depth_or_array_layers: 1 },
                TextureDimension::D2,
                vec![0; 32 * 8 * 4],
                TextureFormat::Rgba8UnormSrgb,
                bevy::asset::RenderAssetUsages::MAIN_WORLD,
            )),
            tiles: (0..4).map(|column| VisualTile {
                column,
                row: 0,
                texture: Handle::default(),
                priority: false,
                animation_frames: None,
                source: VisualTileSource {
                    tileset_id: "fixture".into(),
                    metatile_id: 1,
                    subtile_column: column as u8,
                    subtile_row: 0,
                    tile_index: 1,
                },
            }).collect(),
            ..default()
        });
        let door = make(2);
        let stream = make(0);
        let request = crystal_voxel_view::DestinationPreload {
            frame: Some(door.clone()),
            stream_frame: Some(stream.clone()),
            ..default()
        };
        let mut art = ArrivalArt {
            door: Some((door.map_texture.id(), 7)),
            stream: Some((stream.map_texture.id(), 7)),
            ..default()
        };
        let window = VisualWorldWindow { origin: IVec2::ZERO, size: stream.grid_size };
        let picked = art.best(&request, "MnWinona", window, || 7).expect("stream overlap");
        assert_eq!(picked.grid_origin, stream.grid_origin);
        assert_eq!(
            exact_atlas(Some(picked), window, &stream.tiles, &images),
            Some(stream.map_texture.clone()),
        );
        let mut live = stream.tiles.clone();
        live[1].texture = images.add(Image::default());
        assert!(exact_atlas(Some(picked), window, &live, &images).is_none());
        art.stream = Some((stream.map_texture.id(), 8));
        let picked = art.best(&request, "MnWinona", window, || 7).expect("remaining door overlap");
        assert_eq!(picked.grid_origin, door.grid_origin);
        assert!(exact_atlas(Some(picked), window, &stream.tiles, &images).is_none());
        assert!(art.best(&request, "MnWinona", window, || 9).is_none());
    }

    #[test]
    fn clearing_a_stale_doorway_keeps_streamed_coverage() {
        let mut previous = PublishedDestination {
            key: Some(4),
            stream_key: Some(9),
            actor_map: "MnWinona".into(),
            anchor: Some(("MnWinonaHome1F".into(), TilePosition::new(7, 6))),
            ..default()
        };
        let mut request = crystal_voxel_view::DestinationPreload {
            frame: Some(default()),
            actor_sources: vec!["mom".into()],
            stream_frame: Some(Arc::new(crystal_render_api::VisualWorldFrame {
                map_id: "MnWinona".into(),
                ..default()
            })),
            ..default()
        };
        previous.clear_destination(&mut request);
        assert!(request.frame.is_none() && request.actor_sources.is_empty());
        assert!(previous.key.is_none() && previous.anchor.is_none());
        assert!(previous.actor_map.is_empty());
        assert_eq!(previous.stream_key, Some(9));
        assert_eq!(
            request
                .stream_frame
                .as_ref()
                .expect("outdoor window")
                .map_id
                .as_ref(),
            "MnWinona"
        );
    }

    #[test]
    fn routes_preload_connected_arrivals_in_source_coordinates() {
        let root = AssetRoot::new(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .unwrap(),
        );
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                root.repository_root
                    .join("content-packs/text-tui.crystalpack")
            });
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap();
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).unwrap();
        let initial = initialize_bevy_runtime_shell(
            root.clone(),
            runtime.clone(),
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier: runtime.title_new_game_spawn_identifier().unwrap(),
                map_name: "Route29".into(),
                tile_x: 50,
                tile_y: 9,
            },
            BevyShellConfig::default(),
        )
        .unwrap();
        let mut catalog = initial.shell.snapshot().unwrap();
        for name in ["Route26", "Route29"] {
            let (w, h) = runtime.data().saved_map_tile_bounds(name).unwrap();
            catalog.overworld.map_name = name.into();
            let connections = catalog
                .maps
                .iter()
                .find(|map| map.map_name == name)
                .unwrap()
                .attributes
                .connections
                .clone();
            let mut fixture = None;
            for connection in &connections {
                let (button, direction, mut candidates): (_, _, Vec<_>) =
                    match connection.direction.to_ascii_lowercase().as_str() {
                        "north" => (
                            GameButton::Up,
                            Direction::Up,
                            (0..w).map(|x| TilePosition::new(x as i16, 0)).collect(),
                        ),
                        "south" => (
                            GameButton::Down,
                            Direction::Down,
                            (0..w)
                                .map(|x| TilePosition::new(x as i16, h as i16 - 1))
                                .collect(),
                        ),
                        "west" => (
                            GameButton::Left,
                            Direction::Left,
                            (0..h).map(|y| TilePosition::new(0, y as i16)).collect(),
                        ),
                        "east" => (
                            GameButton::Right,
                            Direction::Right,
                            (0..h)
                                .map(|y| TilePosition::new(w as i16 - 1, y as i16))
                                .collect(),
                        ),
                        _ => continue,
                    };
                candidates.sort_by_key(|tile| {
                    (i32::from(tile.x) - i32::from(w / 2)).abs()
                        + (i32::from(tile.y) - i32::from(h / 2)).abs()
                });
                // Saved connection sources can occupy blocked border cells;
                // select a real walking path using the core collision rules.
                let tile = candidates.into_iter().find(|&tile| {
                    let Ok(source) = runtime.data().overworld_session(name, tile, 0) else {
                        return false;
                    };
                    if !crate::core::world::collision::can_enter_tile(
                        &source.map,
                        &source.tileset,
                        tile,
                        direction,
                        crate::core::world::collision::PlayerTraversalState::Walk,
                    ) {
                        return false;
                    }
                    catalog.overworld.tile = tile;
                    let Some((target, arrival)) = destination(&catalog) else {
                        return false;
                    };
                    if target.map_name != connection.target_map || !is_outdoors(target) {
                        return false;
                    }
                    let Ok(target) = runtime
                        .data()
                        .overworld_session(&target.map_name, arrival, 0)
                    else {
                        return false;
                    };
                    crate::core::world::collision::can_enter_tile(
                        &target.map,
                        &target.tileset,
                        arrival,
                        direction,
                        crate::core::world::collision::PlayerTraversalState::Walk,
                    )
                });
                if let Some(tile) = tile {
                    fixture = Some((tile, button));
                    break;
                }
            }
            let (tile, button) = fixture.unwrap_or_else(|| {
                panic!("{name} needs a walkable connection fixture: {connections:?}")
            });
            let shell = initialize_bevy_runtime_shell(
                root.clone(),
                runtime.clone(),
                BevyShellStart::NewGameAtRuntimeTile {
                    spawn_identifier: runtime.title_new_game_spawn_identifier().unwrap(),
                    map_name: name.into(),
                    tile_x: tile.x,
                    tile_y: tile.y,
                },
                BevyShellConfig {
                    smoke_player_name: Some("CHRIS".into()),
                    ..default()
                },
            )
            .unwrap();
            let mut controller = VisibleShellController { shell };
            let before = controller.snapshot().unwrap();
            let (selected, arrival) = destination(&before).expect("nearby route connection");
            assert!(is_outdoors(selected));
            let predicted = (selected.map_name.clone(), arrival);
            println!("connection fixture: {name} {tile:?} {button:?} -> {predicted:?}");
            assert_eq!(
                controller.snapshot().unwrap().state_checksum,
                before.state_checksum,
                "lookahead must not advance gameplay"
            );
            // Compare against production controller movement, rather than
            // reimplementing the connection-offset formula in the test.
            let mut crossed = None;
            for _ in 0..16 {
                controller.press(button).unwrap();
                let after = controller.snapshot().unwrap();
                if after.overworld.map_name != name {
                    crossed = Some(after);
                    break;
                }
            }
            let after = crossed.unwrap_or_else(|| {
                let after = controller.snapshot().unwrap();
                panic!(
                    "{name} connection did not execute: {:?} -> {} {:?}; phase {:?}; error {:?}",
                    tile,
                    after.overworld.map_name,
                    after.overworld.tile,
                    after.phase,
                    controller.shell.last_error
                )
            });
            assert_eq!(
                (after.overworld.map_name, after.overworld.tile),
                predicted,
                "{name} must preload the authoritative arrival"
            );
        }
    }

    #[test]
    #[ignore = "requires installed Minnesota pack via CRYSTAL_RENDER_TEST_PACK"]
    fn live_3d_native_lake_projection_thaws_and_freezes_without_relocating_player() {
        use crystal_core::systems::time::{GameDate, TimeState};
        let root = AssetRoot::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap());
        let pack = PathBuf::from(std::env::var_os("CRYSTAL_RENDER_TEST_PACK").unwrap());
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap()).unwrap();
        let name="MnRainyRiverIcefields";
        let mut shell=initialize_bevy_runtime_shell(root,runtime.clone(),BevyShellStart::NewGameAtRuntimeTile{
            spawn_identifier:runtime.title_new_game_spawn_identifier().unwrap(),map_name:name.into(),tile_x:9,tile_y:29,
        },BevyShellConfig{render_test_hour:Some(12),smoke_player_name:Some("FROST".into()),..default()}).unwrap();
        let mut art=RenderedTilesetArt::default();let mut images=Assets::<Image>::default();
        let mut time=TimeState::default();
        let original_tile=shell.shell.session().overworld().player.tile;
        assert_eq!(original_tile,TilePosition::new(9,29));
        for desired in [false,true] {
            let chosen=(1..=12).flat_map(|month|(1..=27).map(move |day|(month,day))).find_map(|(month,day)|{
                let date=GameDate::new(2026,month,day);time.update_server_datetime(date,12,0,0);
                (outdoor_weather_policy::snow_cover(&time)==desired).then_some(date)
            }).expect("actual native season");
            // The public controller samples civil time at every observation.
            // A direct prior mutation is overwritten by the actual host date
            // before rendering. Inject this disposable fixture's RTC sample
            // so the normal production clock-update and seasonal-water sync
            // really run on the requested date at the snapshot boundary.
            shell.test_controller_rtc_sample=Some(RuntimeRtcSample{date:chosen,hour:12,minute:0,second:0});
            let mut controller=VisibleShellController{shell};
            let before=controller.snapshot().unwrap();
            let clock=&controller.shell.shell.session().state().time;
            assert_eq!(clock.current_date,chosen,"controller must consume the chosen civil date");
            assert_eq!(clock.registers.hours,12);
            assert_eq!(outdoor_weather_policy::snow_cover(clock),desired);
            assert_ne!(before.seasonal_water,crystal_core::northstar::winter_water::Phase::Native);
            assert_eq!(before.seasonal_water.frozen(),desired,"authoritative water must follow the same clock");
            assert_eq!(before.overworld.map_name,name);
            assert_eq!(before.overworld.tile,original_tile,"actual seasonal clock update may not relocate player");
            let map=before.maps.iter().find(|m|m.map_name==name).unwrap();
            let frame=source_frame(&before,&controller.shell,map,before.overworld.tile,"day",&mut art,&mut images).unwrap();
            assert_eq!(frame.snow_ground,Some(desired));
            let count=|kind:&str|frame.tiles.iter().filter(|t|t.source.tileset_id.as_ref()==kind).count();
            if desired {assert!(count("mn_live_ice")>100);assert!(count("mn_live_ice_hole")>=4);}
            else {assert!(count("mn_live_water")>100);assert_eq!(count("mn_live_ice"),0);assert_eq!(count("mn_live_ice_hole"),0);
                assert!(frame.tiles.iter().filter(|t|t.source.tileset_id.as_ref()=="mn_live_water").all(|t|t.animation_frames.as_ref().is_some_and(|f|f.len()==4&&f.contains(&t.texture))),"each thawed water cell has a genuine local ripple phase");}
            let after=controller.snapshot().unwrap();
            assert_eq!(after.overworld.tile,original_tile);
            assert_eq!(after.seasonal_water,before.seasonal_water);
            shell=controller.shell;
        }
    }
    #[test]
    #[ignore="requires installed Minnesota pack via CRYSTAL_RENDER_TEST_PACK"]
    fn itasca_native_3d_bridge_ends_project_as_live_ice_but_deck_identity_is_fixed() {
        use crystal_core::systems::time::{GameDate,TimeState};
        use crystal_core::northstar::winter_water as winter;
        let root=AssetRoot::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap());
        let pack=PathBuf::from(std::env::var_os("CRYSTAL_RENDER_TEST_PACK").unwrap());
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap()).unwrap();
        let name="MnLakeItasca";
        let mut shell=initialize_bevy_runtime_shell(root,runtime.clone(),BevyShellStart::NewGameAtRuntimeTile{
            spawn_identifier:runtime.title_new_game_spawn_identifier().unwrap(),map_name:name.into(),tile_x:21,tile_y:25,
        },BevyShellConfig{render_test_hour:Some(12),smoke_player_name:Some("FROST".into()),..default()}).unwrap();
        let mut time=TimeState::default();
        let mut first=None;
        for desired in [false,true,false] {
            let chosen=(1..=12).flat_map(|month|(1..=27).map(move|day|(month,day))).find_map(|(month,day)|{
                let date=GameDate::new(2026,month,day);time.update_server_datetime(date,12,0,0);
                (outdoor_weather_policy::snow_cover(&time)==desired).then_some(date)
            }).expect("real native calendar");
            shell.test_controller_rtc_sample=Some(RuntimeRtcSample{date:chosen,hour:12,minute:0,second:0});
            let old_phase=shell.shell.session().overworld().map.seasonal_water;
            let old_revision=shell.snapshot_revision;
            let had_cache=shell.cached_snapshot.is_some();
            let mut controller=VisibleShellController{shell};let snapshot=controller.snapshot().unwrap();
            assert_eq!(snapshot.overworld.tile,TilePosition::new(21,25));assert_eq!(snapshot.seasonal_water.frozen(),desired);
            if had_cache&&old_phase!=snapshot.seasonal_water{
                assert_ne!(controller.shell.snapshot_revision,old_revision);
                assert!(controller.shell.cached_snapshot.is_none(),"semantic RTC transition invalidates cached source");
            }
            // Explicit bridge surfaces intentionally reject speculative
            // source_frame; exercise the actual live three-layer renderer.
            let mut app=App::new();
            app.insert_resource(controller.shell)
                .insert_resource(bevy::prelude::Time::<()>::default())
                .init_resource::<RenderedViewport>()
                .init_resource::<RenderedTilesetArt>()
                .init_resource::<Assets<Image>>()
                .init_resource::<crystal_render_api::VisualWorldFrame>()
                .init_resource::<crystal_render_api::VisualTileAnimationFrame>()
                .insert_resource(crystal_voxel_view::VoxelViewSettings{enabled:true,..Default::default()})
                .add_systems(Update,(render_playfield,sync_visible_player_sprite,publish_visual_world_frame).chain());
            for _ in 0..3{app.update();}
            assert!(app.world().resource::<RenderedViewport>().bridge_scene);
            // The real renderer consumes the refreshed semantic phase, not
            // only the live snow-ground clock or a fresh controller read.
            let rendered_shell=app.world().resource::<BevyRuntimeShell>();
            let (revision,rendered_snapshot)=rendered_shell.cached_snapshot.as_ref().expect("live source snapshot");
            assert_eq!(*revision,rendered_shell.snapshot_revision);
            assert_eq!(rendered_snapshot.seasonal_water,snapshot.seasonal_water);
            let frame=app.world().resource::<crystal_render_api::VisualWorldFrame>();
            assert!(frame.active&&frame.validate().is_ok(),"live bridge world frame");
            assert_eq!(frame.snow_ground,Some(desired));let mut deck=Vec::new();let mut water=0;
            for y in 48..56{for x in 44..48 {
                let tile=frame.tiles.iter().find(|t|frame.grid_origin.x+t.column as i32==x&&frame.grid_origin.y+t.row as i32==y).expect("native projected Itasca crossing glyph");
                assert_eq!(frame.source_map_at(tile.column,tile.row),name);
                if y<50||y>=54 {
                    let p=TilePosition::new((x/2)as i16,(y/2)as i16);assert!(!winter::ice_hole(name,p,48,48));
                    assert_eq!(tile.source.tileset_id.as_ref()=="mn_live_ice",desired,"exact exposed bridge end {x},{y}: {:?}",tile.source);
                    assert_ne!(tile.source.tileset_id.as_ref(),"mn_live_ice_hole");water+=1;
                } else {
                    assert_ne!(tile.source.tileset_id.as_ref(),"mn_live_ice");
                    assert_ne!(tile.source.tileset_id.as_ref(),"mn_live_ice_hole");
                    deck.push((tile.source.tileset_id.clone(),tile.source.metatile_id,tile.source.subtile_column,tile.source.subtile_row,tile.source.tile_index));
                }
            }}assert_eq!((water,deck.len()),(16,16));
            if let Some(old)=&first{assert_eq!(&deck,old,"season must not replace native bridge deck source");}else{first=Some(deck);}
            shell=app.world_mut().remove_resource::<BevyRuntimeShell>().expect("same live controller");
            let after=shell.shell.snapshot().unwrap();
            assert_eq!(after.overworld.tile,snapshot.overworld.tile);
            assert_eq!(after.seasonal_water,snapshot.seasonal_water);
            // A second-only clock tick in the same actual phase must not
            // rebuild semantic snapshots or their source atlas needlessly.
            let (revision,cached)=shell.cached_snapshot.as_ref().unwrap();
            let revision=*revision;let cached=Arc::clone(cached);
            shell.test_controller_rtc_sample=Some(RuntimeRtcSample{date:chosen,hour:12,minute:0,second:1});
            sync_visible_controller_host_clock(&mut shell).unwrap();
            assert_eq!(shell.snapshot_revision,revision);
            assert!(Arc::ptr_eq(&cached,&shell.cached_snapshot.as_ref().unwrap().1));
            assert_eq!(shell.shell.session().overworld().map.seasonal_water,after.seasonal_water);
        }
    }
    #[test]
    fn connected_route_views_retain_the_same_pack_cells_across_controller_crossings() {
        let root = AssetRoot::new(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .unwrap(),
        );
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                root.repository_root
                    .join("content-packs/text-tui.crystalpack")
            });
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap();
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).unwrap();
        for (name, x, y, button) in [
            ("Route29", 58, 9, GameButton::Right),
            ("Route26", 1, 94, GameButton::Left),
        ] {
            let shell = initialize_bevy_runtime_shell(
                root.clone(),
                runtime.clone(),
                BevyShellStart::NewGameAtRuntimeTile {
                    spawn_identifier: runtime.title_new_game_spawn_identifier().unwrap(),
                    map_name: name.into(),
                    tile_x: x,
                    tile_y: y,
                },
                BevyShellConfig {
                    render_test_hour: Some(12),
                    smoke_player_name: Some("CHRIS".into()),
                    ..default()
                },
            )
            .unwrap();
            let mut controller = VisibleShellController { shell };
            let before = controller.snapshot().unwrap();
            let mut art = RenderedTilesetArt::default();
            let mut images = Assets::<Image>::default();
            let map = before.maps.iter().find(|m| m.map_name == name).unwrap();
            let built = source_frame(
                &before,
                &controller.shell,
                map,
                before.overworld.tile,
                "day",
                &mut art,
                &mut images,
            )
            .unwrap();
            let after = (0..8)
                .find_map(|_| {
                    controller.press(button).unwrap();
                    let next = controller.snapshot().unwrap();
                    (next.overworld.map_name != name).then_some(next)
                })
                .expect("production connection must execute");
            let map = after
                .maps
                .iter()
                .find(|m| m.map_name == after.overworld.map_name)
                .unwrap();
            let live = source_frame(
                &after,
                &controller.shell,
                map,
                after.overworld.tile,
                "day",
                &mut art,
                &mut images,
            )
            .unwrap();
            let shift = crystal_voxel_view::connected_frame_shift(&built, &live);
            assert!(
                shift.is_ok(),
                "{name} -> {}: {shift:?}; grids {:?}/{:?}; origins {:?}/{:?}; placements {:?}/{:?}",
                live.map_id,
                built.grid_size,
                live.grid_size,
                built.grid_origin,
                live.grid_origin,
                built.source_regions,
                live.source_regions
            );
            let mut changed = live.clone();
            let player_cell = IVec2::new(
                i32::from(after.overworld.tile.x) * 2,
                i32::from(after.overworld.tile.y) * 2,
            );
            let index = changed
                .tiles
                .iter()
                .position(|tile| {
                    let p = changed.grid_origin + IVec2::new(tile.column as i32, tile.row as i32);
                    p == player_cell
                        && changed.source_regions.iter().any(|r| {
                            let q = p - r.origin;
                            q.cmpge(IVec2::ZERO).all() && q.cmplt(r.size.as_ivec2()).all()
                        })
                })
                .expect("crossing retains actual authored acreage near the player");
            changed.tiles[index].priority = !changed.tiles[index].priority;
            assert!(
                crystal_voxel_view::connected_frame_shift(&built, &changed).is_err(),
                "a changed authored cell must reject retention"
            );
            let mut changed = live.clone();
            let tile = &changed.tiles[index];
            let point = changed.grid_origin + IVec2::new(tile.column as i32, tile.row as i32);
            let datum = Arc::make_mut(changed.terrace_datum.as_mut().expect("outdoor elevation"));
            let local = point - datum.origin;
            Arc::make_mut(&mut datum.levels)
                [(local.y as u32 * datum.size.x + local.x as u32) as usize][0] += 1.;
            assert!(
                crystal_voxel_view::connected_frame_shift(&built, &changed).is_err(),
                "a changed authored elevation must reject retention"
            );
        }
    }

    #[test]
    fn both_house_floors_preload_the_real_new_bark_exit_without_advancing_gameplay() {
        let root = AssetRoot::new(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .unwrap(),
        );
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                root.repository_root
                    .join("content-packs/core-modular.crystalpack")
            });
        let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap();
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).unwrap();
        for room in ["PlayersHouse2F", "PlayersHouse1F"] {
            let mut shell = initialize_bevy_runtime_shell(
                root.clone(),
                runtime.clone(),
                BevyShellStart::NewGameAtRuntimeTile {
                    spawn_identifier: runtime.title_new_game_spawn_identifier().unwrap(),
                    map_name: room.into(),
                    tile_x: if room == "PlayersHouse1F" { 6 } else { 3 },
                    tile_y: if room == "PlayersHouse1F" { 6 } else { 3 },
                },
                BevyShellConfig {
                    render_test_hour: Some(12),
                    smoke_player_name: Some("CHRIS".into()),
                    ..default()
                },
            )
            .unwrap();
            let snapshot = shell.shell.snapshot().unwrap();
            let before = snapshot.state_checksum.clone();
            let (map, arrival) = exterior_destination(&snapshot).unwrap_or_else(|| {
                panic!(
                    "house exterior: {:?}",
                    snapshot
                        .maps
                        .iter()
                        .filter(|m| matches!(
                            m.map_name.as_str(),
                            "PlayersHouse2F" | "PlayersHouse1F" | "NewBarkTown"
                        ))
                        .map(|m| (&m.map_name, &m.attributes.environment, &m.events.warps))
                        .collect::<Vec<_>>()
                )
            });
            assert_eq!(map.map_name, "NewBarkTown");
            let sources = lookahead_actor_sources(&snapshot, &shell, map);
            assert!(
                sources.iter().any(|source| source.as_ref() == "mom"),
                "the route through the ground floor must prepare Mom while preserving exterior terrain"
            );
            let mut cache = RenderedTilesetArt::default();
            let mut images = Assets::<Image>::default();
            let frame = source_frame(
                &snapshot,
                &shell,
                map,
                arrival,
                "day",
                &mut cache,
                &mut images,
            )
            .unwrap();
            frame.validate().unwrap();
            assert_eq!(frame.map_id.as_ref(), "NewBarkTown");
            assert!(
                frame
                    .tiles
                    .iter()
                    .any(|tile| tile.source.tileset_id.as_ref() == map.attributes.tileset_name)
            );
            assert!(!frame.jump_ledges.is_empty());
            assert!(frame.terrace_datum.is_some());
            assert_eq!(shell.shell.snapshot().unwrap().state_checksum, before);
            #[cfg(not(target_arch = "wasm32"))]
            let shell = {
                cached_runtime_snapshot(&mut shell).unwrap();
                let mut app = App::new();
                app.insert_resource(shell)
                    .insert_resource(crystal_render_api::VisualWorldFrame {
                        active: true,
                        map_id: room.into(),
                        ..default()
                    })
                    .insert_resource(crystal_voxel_view::VoxelViewStatus {
                        active: false,
                        terrain_pending: true,
                        ..default()
                    })
                    .init_resource::<PublishedDestination>()
                    .init_resource::<crystal_voxel_view::WorldStreamStatus>()
                    .init_resource::<RenderedTilesetArt>()
                    .init_resource::<Assets<Image>>()
                    .init_resource::<crystal_voxel_view::DestinationPreload>()
                    .add_systems(Update, publish);
                app.update();
                let request = app
                    .world()
                    .resource::<crystal_voxel_view::DestinationPreload>();
                let early = request.frame.as_ref().unwrap_or_else(|| {
                    panic!(
                        "publish exterior before the room is playable: {:?}",
                        app.world().resource::<PublishedDestination>().last_error
                    )
                });
                early.validate().unwrap();
                assert_eq!(early.map_id.as_ref(), "NewBarkTown");
                assert!(request.actor_sources.iter().any(|id| id.as_ref() == "mom"));
                assert!(
                    !app.world()
                        .resource::<crystal_voxel_view::VoxelViewStatus>()
                        .active
                );
                let mut shell = app
                    .world_mut()
                    .remove_resource::<BevyRuntimeShell>()
                    .unwrap();
                assert_eq!(
                    shell.shell.snapshot().unwrap().state_checksum,
                    before,
                    "early publication cannot advance gameplay"
                );
                shell
            };
            if room == "PlayersHouse1F" {
                let mut exterior = initialize_bevy_runtime_shell(
                    root.clone(),
                    runtime.clone(),
                    BevyShellStart::NewGameAtRuntimeTile {
                        spawn_identifier: runtime.title_new_game_spawn_identifier().unwrap(),
                        map_name: map.map_name.clone(),
                        tile_x: arrival.x,
                        tile_y: arrival.y,
                    },
                    BevyShellConfig {
                        render_test_hour: Some(12),
                        smoke_player_name: Some("CHRIS".into()),
                        ..default()
                    },
                )
                .unwrap();
                exterior.lcd_animation_frame = shell.lcd_animation_frame;
                let mut app = App::new();
                app.insert_resource(exterior)
                    .insert_resource(cache)
                    .insert_resource(images)
                    .init_resource::<RenderedViewport>()
                    .insert_resource(crystal_voxel_view::VoxelViewSettings {
                        enabled: true,
                        ..default()
                    })
                    .add_systems(Update, render_playfield);
                app.update();
                let rendered = app.world().resource::<RenderedViewport>();
                assert_eq!(app.world().resource::<BevyRuntimeShell>().last_error, None);
                assert_eq!(
                    rendered.visual_tiles, frame.tiles,
                    "speculation must use exactly the production source grid, art and priorities"
                );
                assert_eq!(rendered.visual_jump_ledges, frame.jump_ledges);
                assert_eq!(rendered.visual_terrace_datum, frame.terrace_datum);
                let images = app.world().resource::<Assets<Image>>();
                assert_eq!(
                    images
                        .get(rendered.visual_world_texture.as_ref().unwrap())
                        .unwrap()
                        .data,
                    images.get(&frame.map_texture).unwrap().data,
                    "preloaded and normal destination pixels must be identical"
                );
            }
        }
    }
    #[test]
    fn outdoor_approach_preloads_the_nearest_real_building() {
        let root = AssetRoot::new(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .unwrap(),
        );
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                root.repository_root
                    .join("content-packs/core-modular.crystalpack")
            });
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            crystal_assets::read_loaded_verified_compiled_game_pack(&pack).unwrap(),
        )
        .unwrap();
        let shell = initialize_bevy_runtime_shell(
            root,
            runtime.clone(),
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier: runtime.title_new_game_spawn_identifier().unwrap(),
                map_name: "NewBarkTown".into(),
                tile_x: 6,
                tile_y: 5,
            },
            BevyShellConfig {
                render_test_hour: Some(12),
                smoke_player_name: Some("CHRIS".into()),
                ..default()
            },
        )
        .unwrap();
        let mut snapshot = shell.shell.snapshot().unwrap();
        for (tile, expected) in [
            (TilePosition::new(6, 5), "ElmsLab"),
            (TilePosition::new(13, 6), "PlayersHouse1F"),
            (TilePosition::new(3, 12), "PlayersNeighborsHouse"),
        ] {
            snapshot.overworld.tile = tile;
            let (map, arrival) = destination(&snapshot).expect("nearby authored door");
            assert_eq!(map.map_name, expected);
            if expected == "ElmsLab" {
                let sources = actor_sources(&snapshot, &shell, map);
                for expected_source in ["chris", "elm", "scientist"] {
                    assert!(
                        sources
                            .iter()
                            .any(|source| source.as_ref() == expected_source),
                        "destination must prepare {expected_source}: {sources:?}"
                    );
                }
            }
            assert!(
                map.events
                    .warps
                    .iter()
                    .filter_map(warp_tile_position_checked)
                    .any(|p| p == arrival)
            );
        }
        snapshot.overworld.tile = TilePosition::new(0, 0);
        let current = snapshot
            .maps
            .iter()
            .find(|map| map.map_name == "NewBarkTown")
            .unwrap();
        let (selected, _) = destination(&snapshot).expect("nearby authored route connection");
        assert!(
            current
                .attributes
                .connections
                .iter()
                .any(|connection| connection.target_map == selected.map_name),
            "a nearby route may be prepared even when every door is distant"
        );
        // Isolate the distant-door contract from the independent connection
        // lookahead. Clearing this disposable catalog cannot change gameplay.
        let current = snapshot
            .maps
            .iter_mut()
            .find(|map| map.map_name == "NewBarkTown")
            .unwrap();
        Arc::make_mut(current).attributes.connections.clear();
        assert!(
            destination(&snapshot).is_none(),
            "distant doors must not displace the spare scene"
        );
    }
}
