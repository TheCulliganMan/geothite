//! Read-only neighboring map actors inside the retained outdoor window.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Weak};

use anyhow::{Context, Result, ensure};
use bevy::prelude::{Assets, IVec2, Image, UVec2, Vec2};
use crystal_core::state::EventFlagMemory;
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::session::OverworldSession;
use crystal_render_api::{VisualActor, VisualActorId, VisualSourceRegion, VisualWorldFrame};
use crystal_runtime::{RuntimeMapCatalogSnapshot, RuntimePresentationCatalogSnapshot};

use super::{
    BevyRuntimeShell, Direction, RenderedTilesetArt, RuntimeShellSnapshot, TilePosition,
    northstar_field, northstar_models, object_event_initial_facing, resolve_visible_object_palette,
    resolve_visible_object_sprite_asset_id, visible_effective_map_time_of_day,
    visible_map_object_model_palette, visual_actor_intersects_grid, visual_facing,
};

/// Last presented source poses; these never become saved game objects.
#[derive(Default)]
pub(super) struct History {
    maps: VecDeque<(Arc<str>, Vec<VisualActor>)>,
    frame: Option<u64>,
    flags: Option<EventFlagMemory>,
    neighbors: Option<Neighbors>,
}

/// Only one connected window is retained. Camera motion does not change
/// the anchored coordinates, and only quarter turns change actor drawings.
struct Neighbors {
    snapshot: Weak<RuntimeShellSnapshot>,
    sources: Option<NeighborSources>,
    regions: Arc<[VisualSourceRegion]>,
    origin: IVec2,
    size: UVec2,
    center: Vec2,
    tile_size: Vec2,
    side: usize,
    hour: u8,
    period: TimeOfDay,
    actors: Vec<VisualActor>,
}

/// A step replaces the shell snapshot, but it shares the catalog entries
/// for unmodified neighboring maps. Keep only the inputs to their drawings.
/// The active map's live roster is still extracted on every publication.
struct NeighborSources {
    maps: Vec<(usize, Arc<RuntimeMapCatalogSnapshot>)>,
    presentation: Arc<RuntimePresentationCatalogSnapshot>,
    variable_sprites: BTreeMap<String, String>,
    day_care: [Option<String>; 2],
    period: TimeOfDay,
}

impl NeighborSources {
    fn capture(
        runtime: &BevyRuntimeShell,
        snapshot: &RuntimeShellSnapshot,
        regions: &[VisualSourceRegion],
    ) -> Option<Self> {
        let mut maps = Vec::new();
        for region in regions.iter().skip(1) {
            let (index, map) = snapshot
                .maps
                .iter()
                .enumerate()
                .find(|(_, map)| map.map_name == region.map_id.as_ref())?;
            if !unchanged_neighbor(runtime, &map.map_name) {
                return None;
            }
            maps.push((index, Arc::clone(map)));
        }
        Some(Self {
            maps,
            presentation: Arc::clone(&snapshot.presentation),
            variable_sprites: snapshot.script_events.variable_sprites.clone(),
            day_care: day_care_sources(snapshot).map(|id| id.map(str::to_owned)),
            period: snapshot.progression.time.time_of_day,
        })
    }

    fn matches(&self, runtime: &BevyRuntimeShell, snapshot: &RuntimeShellSnapshot) -> bool {
        self.period == snapshot.progression.time.time_of_day
            && Arc::ptr_eq(&self.presentation, &snapshot.presentation)
            && self.variable_sprites == snapshot.script_events.variable_sprites
            && self.day_care.each_ref().map(Option::as_deref) == day_care_sources(snapshot)
            && self.maps.iter().all(|(index, map)| {
                snapshot
                    .maps
                    .get(*index)
                    .is_some_and(|current| Arc::ptr_eq(map, current))
                    && unchanged_neighbor(runtime, &map.map_name)
            })
    }
}

// Saved overrides and Safari permits can affect the resolved roster even
// with identical catalog entries. Keep those on the per-snapshot path.
fn unchanged_neighbor(runtime: &BevyRuntimeShell, map: &str) -> bool {
    let state = runtime.shell.session().state();
    !state.map_object_overrides.contains_key(map)
        && !state.map_block_overrides.contains_key(map)
        && !runtime
            .shell
            .runtime()
            .data()
            .safari_zone
            .as_ref()
            .is_some_and(|zone| zone.gate_court.map_name == map)
}

fn day_care_sources(snapshot: &RuntimeShellSnapshot) -> [Option<&str>; 2] {
    ["SPRITE_DAY_CARE_MON_1", "SPRITE_DAY_CARE_MON_2"].map(|source| sprite_source(snapshot, source))
}

impl History {
    fn remember(&mut self, window: &VisualWorldFrame, actors: &[VisualActor], frame: u64) {
        if self.frame.is_some_and(|previous| frame < previous) {
            self.maps.clear();
            self.neighbors = None;
        }
        self.frame = Some(frame);
        let mut poses = self
            .maps
            .iter()
            .position(|(map, _)| *map == window.map_id)
            .and_then(|index| self.maps.remove(index))
            .map_or_else(Vec::new, |(_, poses)| poses);
        poses.clear();
        poses.extend(actors
            .iter()
            .filter(|actor| matches!(actor.id, VisualActorId::Object(slot) if slot <= u32::from(u16::MAX)))
            .map(|actor| {
                let mut actor = actor.clone();
                actor.center = (actor.center - window.center) * Vec2::new(1., -1.)
                    / window.tile_size
                    + window.grid_origin.as_vec2()
                    + window.grid_size.as_vec2() * 0.5;
                actor
            }));
        self.maps.push_back((Arc::clone(&window.map_id), poses));
        while self.maps.len() > 4 {
            self.maps.pop_front();
        }
    }
}

pub(super) fn append(
    runtime: &BevyRuntimeShell,
    window: &VisualWorldFrame,
    orbit: f32,
    art: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
    actors: &mut Vec<VisualActor>,
    history: &mut History,
) -> Result<()> {
    let Some((_, snapshot)) = runtime.cached_snapshot.as_ref() else {
        return Ok(());
    };
    if snapshot.overworld.map_name != window.map_id.as_ref() {
        return Ok(());
    }
    let data = runtime.shell.runtime().data();
    let state = runtime.shell.session().state();
    // Entering a town can update its Fly and scene flags. Invalidate only
    // rosters whose own resident eligibility changed; unrelated flags must
    // not remove people on the outgoing side of the seam.
    if history.flags.as_ref() != Some(&state.flags) {
        if let Some(previous) = &history.flags {
            history.maps.retain(|(id, _)| {
                // Mankato's entry script clears the convoy independently of
                // the actors' own event flags. Drop pre-gym poses on victory.
                if id.as_ref() == "MnMankato"
                    && (previous.engine_flags.get("ENGINE_HIVEBADGE")
                        != state.flags.engine_flags.get("ENGINE_HIVEBADGE")
                        || ["EVENT_MN_GYM_2_DEFEATED", "EVENT_MN_N2_CONVOY_LEFT"]
                            .iter()
                            .any(|flag| {
                                previous.event_flags.get(*flag) != state.flags.event_flags.get(*flag)
                            }))
                {
                    return false;
                }
                snapshot
                    .maps
                    .iter()
                    .find(|map| map.map_name == id.as_ref())
                    .is_some_and(|map| {
                        map.objects.iter().all(|object| {
                            if object.sprite == "SPRITE_FRUIT_TREE"
                                && let Some(id) = &object.object_identifier
                            {
                                let flag = crystal_core::systems::field_items::fruit_tree_collected_flag(id);
                                if previous.event_flags.get(&flag) != state.flags.event_flags.get(&flag) {
                                    return false;
                                }
                            }
                            previous.event_flags.get(&object.event_flag)
                                == state.flags.event_flags.get(&object.event_flag)
                        })
                    })
            });
        }
        history.flags = Some(state.flags.clone());
        history.neighbors = None;
    }
    // Use the saved global cursor to invalidate poses after a save rollback.
    history.remember(window, actors, state.frame_counter);
    if window.source_regions.len() <= 1 {
        history.neighbors = None;
        return Ok(());
    }
    let side = (orbit / 2.).round().rem_euclid(4.) as usize;
    let snapshot_id = Arc::downgrade(snapshot);
    if let Some(cache) = &mut history.neighbors
        && cache.hour == state.time.registers.hours
        && cache.period == state.time.time_of_day
        && cache.side == side
        && cache.origin == window.grid_origin
        && cache.size == window.grid_size
        && cache.center == window.center
        && cache.tile_size == window.tile_size
        && cache.regions == window.source_regions
        && (cache.snapshot.ptr_eq(&snapshot_id)
            || cache
                .sources
                .as_ref()
                .is_some_and(|sources| sources.matches(runtime, snapshot)))
    {
        cache.snapshot = snapshot_id;
        actors.extend_from_slice(&cache.actors);
        return Ok(());
    }
    let start_index = actors.len();
    for region in window.source_regions.iter().skip(1) {
        let start = window.grid_origin - IVec2::splat(4);
        let end = window.grid_origin + window.grid_size.as_ivec2() + IVec2::splat(4);
        if (region.origin + region.size.as_ivec2()).cmple(start).any()
            || region.origin.cmpge(end).any()
        {
            continue;
        }
        let Some((map_index, map)) = snapshot
            .maps
            .iter()
            .enumerate()
            .find(|(_, map)| map.map_name == region.map_id.as_ref())
        else {
            continue;
        };
        if map.objects.is_empty() {
            continue;
        }
        if let Some((_, poses)) = history
            .maps
            .iter()
            .find(|(id, _)| id.as_ref() == region.map_id.as_ref())
        {
            // Keep the actual loaded-roster outcome when leaving a map. Core
            // saves one object image, so reinitializing this view would lose
            // its callback visibility and last presented movement pose.
            for pose in poses {
                let VisualActorId::Object(slot) = pose.id else {
                    continue;
                };
                let mut actor = pose.clone();
                actor.id = identifier(map_index, slot as usize)?;
                actor.center = window.center
                    + (region.origin.as_vec2() + pose.center
                        - window.grid_origin.as_vec2()
                        - window.grid_size.as_vec2() * 0.5)
                        * window.tile_size
                        * Vec2::new(1., -1.);
                if visual_actor_intersects_grid(&actor, window.center, window.grid_size) {
                    actors.push(actor);
                }
            }
            continue;
        }
        let module = data.map_module(&map.map_name)?;
        // An unvisited object callback has no presented outcome yet. Never
        // speculate its script execution, visibility changes or random input.
        if !state.map_object_overrides.contains_key(&map.map_name)
            && module
                .map_script_section_commands
                .iter()
                .any(|command| command.args.iter().any(|arg| arg == "MAPCALLBACK_OBJECTS"))
        {
            continue;
        }
        let mut roster = OverworldSession::with_events_and_objects(
            data.overworld_map(&map.map_name)?,
            module.events.clone(),
            module.objects.clone(),
            data.tileset_collision(&module.attributes.tileset_name)?,
            TilePosition::new(0, 0),
        );
        roster.frame = runtime.shell.session().overworld().frame;
        roster.set_time(state.time.registers.hours, state.time.time_of_day);
        roster.sync_event_flag_memory(&state.flags);
        data.apply_saved_overworld_overrides(&mut roster, state)?;
        let period = match snapshot.progression.time.time_of_day {
            crystal_core::world::encounters::TimeOfDay::Morning => "morn",
            crystal_core::world::encounters::TimeOfDay::Day => "day",
            crystal_core::world::encounters::TimeOfDay::Night => "nite",
        };
        let period = visible_effective_map_time_of_day(map, period, false);
        for (index, object) in roster.objects.iter().enumerate() {
            if !roster.is_object_visible(object)
                || super::object_presentation::hide_mankato_actor(
                    &map.map_name,
                    object.object_identifier.as_deref(),
                    snapshot,
                    None,
                )
            {
                continue;
            }
            let tile = roster
                .object_runtime_tile_checked(index, object)
                .context("neighbor actor coordinates")?;
            let point = region.origin + IVec2::new(i32::from(tile.x) * 2, i32::from(tile.y) * 2);
            let local = point - window.grid_origin;
            if local.cmplt(IVec2::splat(-4)).any()
                || local
                    .cmpge(window.grid_size.as_ivec2() + IVec2::splat(4))
                    .any()
            {
                continue;
            }
            let Some(sprite) = sprite_source(snapshot, &object.sprite) else {
                continue;
            };
            let sprite_id = resolve_visible_object_sprite_asset_id(
                &runtime.asset_root,
                sprite,
                &snapshot.script_events.variable_sprites,
                &snapshot.presentation.menu_icons,
            );
            let direction = object
                .object_identifier
                .as_ref()
                .and_then(|id| roster.object_facings.get(id).copied())
                .or_else(|| object_event_initial_facing(&object.spritemovedata))
                .context("neighbor actor facing")?;
            let facing = match direction {
                Direction::Down => 0,
                Direction::Left => 1,
                Direction::Up => 2,
                Direction::Right => 3,
            };
            let view = match (facing + side) % 4 {
                0 => Direction::Down,
                1 => Direction::Left,
                2 => Direction::Up,
                _ => Direction::Right,
            };
            let palette = resolve_visible_object_palette(
                &object.sprite,
                object.pal,
                &snapshot.presentation.sprite_palette_defaults,
            );
            let northstar_models::Field {
                model: source,
                design,
            } = northstar_models::field(
                runtime.shell.runtime(),
                &map.map_name,
                object,
                sprite,
                &sprite_id,
                &snapshot.script_events.variable_sprites,
                &snapshot.presentation.menu_icons,
            );
            let snow = super::outdoor_weather_policy::Ground::at(&map.map_name, &state.time)
                == super::outdoor_weather_policy::Ground::Snow;
            let look = northstar_field::Look::in_world(design, object, &map.map_name, snapshot, snow);
            let source = match look {
                Some(northstar_field::Look::Berry(tree)) => tree.source(),
                _ => source,
            };
            let picture_art = northstar_field::art(
                art,
                &runtime.asset_root,
                &sprite_id,
                look,
                palette,
                period,
                images,
            ).context("neighbor actor source artwork")?;
            // The active map uses this same exact model identity. Entering a
            // connected town must not change a resident's skin or costume.
            let visual_source = northstar_models::story_actor(&map.map_name, object, sprite, &sprite_id, if picture_art.strides.is_some() {
                look.and_then(northstar_field::Look::model_source).unwrap_or(source.as_str())
            } else { source.as_str() });
            let picture = picture_art.views.direction(view).frame(false);
            let model_palette = visible_map_object_model_palette(
                &runtime.asset_root,
                &map.map_name,
                object,
                sprite,
                &source,
                &snapshot.script_events.variable_sprites,
            )?;
            let corner = window.center
                + (local.as_vec2() - window.grid_size.as_vec2() * 0.5)
                    * window.tile_size
                    * Vec2::new(1., -1.);
            let footprint = northstar_field::footprint(&map.map_name, object, picture.size);
            let foot = corner + footprint * Vec2::new(0.5, -1.);
            let actor = VisualActor {
                id: identifier(map_index, index)?,
                source_id: visual_source.into(),
                model_palette,
                texture: picture.handle,
                size: picture.size,
                center: foot + Vec2::Y * (picture.size.y * 0.5),
                flip_x: false,
                above_priority: false,
                facing: Some(visual_facing(direction)),
            };
            if visual_actor_intersects_grid(&actor, window.center, window.grid_size) {
                actors.push(actor);
            }
        }
    }
    history.neighbors = Some(Neighbors {
        snapshot: snapshot_id,
        sources: NeighborSources::capture(runtime, snapshot, &window.source_regions),
        regions: Arc::clone(&window.source_regions),
        origin: window.grid_origin,
        size: window.grid_size,
        center: window.center,
        tile_size: window.tile_size,
        side,
        hour: state.time.registers.hours,
        period: state.time.time_of_day,
        actors: actors[start_index..].to_vec(),
    });
    Ok(())
}

fn identifier(map: usize, slot: usize) -> Result<VisualActorId> {
    // Current-map slot IDs remain unchanged: encounter proofs consume them.
    // Neighbor identities occupy a separate, checked presentation namespace.
    // Authored regional cities exceed the original sixteen visible slots.
    // These are presentation identities, so reserve a full u16 for their
    // source index without changing the current map's authoritative slot IDs.
    ensure!(
        slot <= usize::from(u16::MAX),
        "neighbor object index exceeds presentation identity range"
    );
    let map = u32::try_from(map).context("neighbor map index")?;
    ensure!(
        map < 1 << 15,
        "neighbor map index exceeds presentation identity range"
    );
    let slot = u32::try_from(slot).context("neighbor object index")?;
    Ok(VisualActorId::Object(0x8000_0000 | map << 16 | slot))
}

fn sprite_source<'a>(snapshot: &'a RuntimeShellSnapshot, source: &'a str) -> Option<&'a str> {
    let resident = match source {
        "SPRITE_DAY_CARE_MON_1" => &snapshot.day_care.man,
        "SPRITE_DAY_CARE_MON_2" => &snapshot.day_care.lady,
        _ => return Some(source),
    };
    resident
        .pokemon
        .as_ref()
        .filter(|_| resident.active)
        .map(|pokemon| pokemon.species.id.as_str())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_runtime::CrystalRuntime;

    use super::super::{BevyShellConfig, BevyShellStart, initialize_bevy_runtime_shell};
    use super::*;

    #[test]
    #[ignore = "requires CRYSTAL_RENDER_TEST_PACK pointing to an external Minnesota pack"]
    fn minnesota_neighbors_keep_their_poses_until_a_view_change() {
        use super::super::{
            RENDER_METATILE_WIDTH, TILE_SIZE, connected_world_sources,
            connection_composite_viewport_origin, render_tile_bounds_i16, visual_world_map_window,
        };

        let pack = PathBuf::from(std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("pack"));
        let root = AssetRoot::new(pack.parent().expect("pack directory").to_path_buf());
        let loaded = read_loaded_verified_compiled_game_pack(pack).expect("verified external pack");
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).expect("runtime");
        let spawn_identifier = runtime
            .title_new_game_spawn_identifier()
            .expect("title spawn");
        let mut shell = initialize_bevy_runtime_shell(
            root,
            runtime,
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier,
                map_name: "MnWinona".into(),
                tile_x: 7,
                tile_y: 8,
            },
            BevyShellConfig {
                render_test_hour: Some(12),
                ..Default::default()
            },
        )
        .expect("disposable Winona fixture");
        let snapshot = Arc::new(shell.shell.snapshot().expect("Winona snapshot"));
        let city = snapshot
            .maps
            .iter()
            .find(|map| map.map_name == "MnWinona")
            .expect("city");
        let mut art = RenderedTilesetArt::default();
        let mut images = Assets::<Image>::default();
        // Use the live placement graph and camera bounds. Actor publication
        // needs no terrain atlas, including the connected bridge layers.
        let (width, height) = render_tile_bounds_i16(
            &city.map_name,
            city.attributes.width,
            city.attributes.height,
        )
        .expect("Winona dimensions");
        let (x, y) = connection_composite_viewport_origin(
            &snapshot,
            city,
            snapshot.overworld.tile.x * 2,
            snapshot.overworld.tile.y * 2,
            width,
            height,
        )
        .expect("Winona viewport");
        let bounds = visual_world_map_window(true, IVec2::new(i32::from(x), i32::from(y)), city);
        let placements =
            connected_world_sources::placements(&city.map_name, &snapshot.maps, bounds)
                .expect("connected Winona field");
        let mut window = VisualWorldFrame {
            active: true,
            map_id: city.map_name.as_str().into(),
            grid_origin: bounds.origin,
            grid_size: bounds.size,
            tile_size: Vec2::splat(TILE_SIZE),
            source_regions: placements
                .into_iter()
                .map(|(map, x, y)| VisualSourceRegion {
                    map_id: map.map_name.as_str().into(),
                    origin: IVec2::new(x, y),
                    size: UVec2::new(
                        u32::from(map.attributes.width),
                        u32::from(map.attributes.height),
                    ) * RENDER_METATILE_WIDTH as u32,
                })
                .collect(),
            ..Default::default()
        };
        window.anchor_to_map();
        assert!(window.source_regions.len() > 1);
        shell.cached_snapshot = Some((0, Arc::clone(&snapshot)));
        let before = shell.shell.state_checksum().expect("checksum");
        let mut actors = Vec::new();
        let mut history = History::default();
        let mut publish = |shell: &BevyRuntimeShell,
                           orbit,
                           history: &mut History,
                           actors: &mut Vec<VisualActor>| {
            actors.clear();
            append(
                shell,
                &window,
                orbit,
                &mut art,
                &mut images,
                actors,
                history,
            )
            .expect("publish connected people");
        };
        publish(&shell, 0., &mut history, &mut actors);
        assert!(
            !actors.is_empty(),
            "expected at least one neighboring resident"
        );
        let first = history
            .neighbors
            .as_ref()
            .expect("neighbors")
            .actors
            .as_ptr();
        let expected = actors.clone();
        let started = std::time::Instant::now();
        for _ in 0..240 {
            publish(&shell, 0.25, &mut history, &mut actors);
            assert_eq!(
                history.neighbors.as_ref().expect("cache").actors.as_ptr(),
                first
            );
            assert_eq!(actors.len(), expected.len());
            for (new, old) in actors.iter().zip(&expected) {
                assert_eq!(new.id, old.id);
                assert_eq!(new.center, old.center);
                assert_eq!(new.texture, old.texture);
            }
        }
        eprintln!(
            "240 Winona publications with {} neighbors in {:?}",
            actors.len(),
            started.elapsed()
        );
        // A new movement snapshot keeps the immutable neighbor catalogs.
        // Change only the isolated presentation sample, never the session.
        let mut moved = (*snapshot).clone();
        moved.overworld.tile.x += 1;
        shell.cached_snapshot = Some((1, Arc::new(moved)));
        publish(&shell, 0.25, &mut history, &mut actors);
        let cached = history
            .neighbors
            .as_ref()
            .expect("neighbors after movement");
        assert_eq!(cached.actors.as_ptr(), first);
        assert_eq!(actors, expected);

        let sources = cached.sources.as_ref().expect("shared Winona sources");
        let mut changed = (*snapshot).clone();
        changed
            .script_events
            .variable_sprites
            .insert("SPRITE_FIXTURE".into(), "SPRITE_TEACHER".into());
        assert!(!sources.matches(&shell, &changed));
        changed.script_events = snapshot.script_events.clone();
        let slot = sources.maps[0].0;
        changed.maps[slot] = Arc::new((*snapshot.maps[slot]).clone());
        assert!(!sources.matches(&shell, &changed));

        publish(&shell, 2., &mut history, &mut actors);
        assert_eq!(
            history.neighbors.as_ref().expect("rotated neighbors").side,
            1
        );
        assert_eq!(
            shell.shell.state_checksum().expect("unchanged authority"),
            before
        );
    }

    #[test]
    fn expanded_neighbor_cities_keep_distinct_ids_beyond_sixteen_slots() {
        let mut ids = std::collections::HashSet::new();
        for map in [0, 1, 32767] {
            for slot in [0, 15, 16, 31, 255, 65535] {
                let id = identifier(map, slot).expect("authored city presentation identity");
                assert!(
                    ids.insert(id),
                    "neighbor objects must never share a rig identity"
                );
                assert_ne!(
                    id,
                    VisualActorId::Object(slot as u32),
                    "active-map IDs stay separate"
                );
            }
        }
        assert!(identifier(32768, 0).is_err());
        assert!(identifier(0, 65536).is_err());
    }

    #[test]
    fn connected_people_are_present_before_the_seam_and_respect_event_flags() {
        let root = AssetRoot::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let pack = std::env::var_os("CRYSTAL_RENDER_TEST_PACK")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                root.repository_root
                    .join("content-packs/text-tui.crystalpack")
            });
        let loaded = read_loaded_verified_compiled_game_pack(pack).expect("verified external pack");
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded).expect("runtime");
        let mut shell = initialize_bevy_runtime_shell(
            root,
            runtime,
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier: 14,
                map_name: "Route29".into(),
                tile_x: 2,
                tile_y: 8,
            },
            BevyShellConfig {
                render_test_hour: Some(12),
                ..Default::default()
            },
        )
        .expect("source-side controller");
        let snapshot = Arc::new(shell.shell.snapshot().expect("source snapshot"));
        let (map_index, town) = snapshot
            .maps
            .iter()
            .enumerate()
            .find(|(_, map)| map.map_name == "CherrygroveCity")
            .expect("connected town");
        let (slot, _) = town
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.sprite == "SPRITE_TEACHER")
            .expect("town teacher");
        let id = identifier(map_index, slot).expect("presentation identity");
        let (conditional_slot, conditional) = town
            .objects
            .iter()
            .enumerate()
            .find(|(_, object)| object.event_flag != "-1")
            .expect("conditional town resident");
        let conditional_id = identifier(map_index, conditional_slot).expect("conditional identity");
        let flag = conditional.event_flag.clone();
        let route = snapshot
            .maps
            .iter()
            .find(|map| map.map_name == "Route29")
            .expect("route");
        let mut art = RenderedTilesetArt::default();
        let mut images = Assets::<Image>::default();
        let window = super::super::destination_preload::source_frame(
            &snapshot,
            &shell,
            route,
            TilePosition::new(2, 8),
            "day",
            &mut art,
            &mut images,
        )
        .expect("connected source window");
        shell.cached_snapshot = Some((0, Arc::clone(&snapshot)));
        let before = shell
            .shell
            .state_checksum()
            .expect("authoritative checksum");
        let mut actors = Vec::new();
        let mut history = History::default();
        append(
            &shell,
            &window,
            0.,
            &mut art,
            &mut images,
            &mut actors,
            &mut history,
        )
        .expect("neighbor presentation");
        assert!(
            actors.iter().any(|actor| actor.id == id),
            "the teacher must be visible from Route 29 before map ownership changes"
        );
        assert_eq!(
            shell.shell.state_checksum().expect("unchanged authority"),
            before
        );
        assert!(
            actors.iter().all(
                |actor| matches!(actor.id, VisualActorId::Object(id) if id & 0x8000_0000 != 0)
            ),
            "neighbor IDs must not replace authoritative current-map object slots"
        );
        shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag(&flag, false)
            .expect("visible resident event flag");
        actors.clear();
        append(
            &shell,
            &window,
            0.,
            &mut art,
            &mut images,
            &mut actors,
            &mut history,
        )
        .expect("visible conditional resident");
        assert!(actors.iter().any(|actor| actor.id == conditional_id));
        shell
            .shell
            .session_mut()
            .state_mut()
            .flags
            .set_event_flag(&flag, true)
            .expect("hidden resident event flag");
        let hidden = shell
            .shell
            .state_checksum()
            .expect("hidden-object flag state");
        actors.clear();
        append(
            &shell,
            &window,
            0.,
            &mut art,
            &mut images,
            &mut actors,
            &mut history,
        )
        .expect("updated neighbor presentation");
        assert!(!actors.iter().any(|actor| actor.id == conditional_id));
        assert_eq!(
            shell
                .shell
                .state_checksum()
                .expect("unchanged hidden state"),
            hidden
        );

        // Arrival flags must not erase the outgoing presented roster.
        let source = shell.shell.session().overworld();
        let slot = 5;
        let tile = source
            .object_runtime_tile_checked(slot, &source.objects[slot])
            .expect("source resident position");
        let source_center = Vec2::new(f32::from(tile.x) * 2. + 1., f32::from(tile.y) * 2. + 1.);
        let pose = VisualActor {
            id: VisualActorId::Object(slot as u32),
            source_id: "cooltrainer_m".into(),
            model_palette: None,
            texture: Default::default(),
            center: window.center
                + (source_center - window.grid_origin.as_vec2() - window.grid_size.as_vec2() * 0.5)
                    * window.tile_size
                    * Vec2::new(1., -1.),
            size: Vec2::splat(64.),
            flip_x: false,
            above_priority: false,
            facing: Some(-Vec2::Y),
        };
        actors = vec![pose];
        append(
            &shell,
            &window,
            0.,
            &mut art,
            &mut images,
            &mut actors,
            &mut history,
        )
        .expect("remember outgoing presentation");
        let mut controller = super::super::VisibleShellController { shell };
        // The west entrance is at y=6/7; y=8 is a source tree border.
        for _ in 0..64 {
            if controller.shell.shell.session().overworld().player.tile.y <= 6 {
                break;
            }
            controller
                .press(super::super::GameButton::Up)
                .expect("reach west entrance");
        }
        for _ in 0..128 {
            controller
                .press(super::super::GameButton::Left)
                .expect("walk across seam");
            if controller.shell.shell.current_map_name() == "CherrygroveCity" {
                break;
            }
        }
        let after = Arc::new(controller.snapshot().expect("town snapshot"));
        assert_eq!(after.overworld.map_name, "CherrygroveCity");
        let town = after
            .maps
            .iter()
            .find(|map| map.map_name == "CherrygroveCity")
            .expect("town source map");
        let town_window = super::super::destination_preload::source_frame(
            &after,
            &controller.shell,
            town,
            after.overworld.tile,
            "day",
            &mut art,
            &mut images,
        )
        .expect("town window");
        controller.shell.cached_snapshot = Some((0, Arc::clone(&after)));
        actors.clear();
        append(
            &controller.shell,
            &town_window,
            0.,
            &mut art,
            &mut images,
            &mut actors,
            &mut history,
        )
        .expect("outgoing resident after crossing");
        let route_index = after
            .maps
            .iter()
            .position(|map| map.map_name == "Route29")
            .expect("route source identity");
        let id = identifier(route_index, slot).expect("outgoing presentation identity");
        let actor = actors
            .iter()
            .find(|actor| actor.id == id)
            .expect("the outgoing person must remain presented after the map changes");
        let region = town_window
            .source_regions
            .iter()
            .find(|region| region.map_id.as_ref() == "Route29")
            .expect("connected outgoing region");
        let expected = town_window.center
            + (region.origin.as_vec2() + source_center
                - town_window.grid_origin.as_vec2()
                - town_window.grid_size.as_vec2() * 0.5)
                * town_window.tile_size
                * Vec2::new(1., -1.);
        assert!(actor.center.abs_diff_eq(expected, 0.01));
    }
}
