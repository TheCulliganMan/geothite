//! Bring the original Headwaters trainers into view on the through roads.
//! Keep their script IDs, defeat flags and optional detours intact.

use crystal_assets::GameDataSet;
use crystal_core::state::{BattleMemory, GameState, OverworldMemory};
use crystal_core::world::session::{
    object_event_initial_facing, raw_event_tile_to_runtime_tile_checked,
};

type Post = (u16, u16, &'static str, u16);

pub(super) fn apply(data: &mut GameDataSet) {
    visit_posts(|room, layout, blocks, edits| adjust(data, room, layout, blocks, edits));
}

// Continue restores both raw map objects and allocated object slots, even when
// only the client changed and the external pack identity stayed the same.
pub(crate) fn restore_posts(data: &GameDataSet, state: &mut GameState) {
    if !matches!(state.battle, BattleMemory::Inactive) {
        return;
    }
    let OverworldMemory::Active { map_name, tile, .. } = &state.overworld else {
        return;
    };
    let Some(memory) = state.map_object_overrides.get_mut(map_name) else {
        return;
    };
    let Some(map) = data.maps.get(map_name) else {
        return;
    };
    if memory.following.is_some() || memory.object_structs.following_queued_step.is_some() {
        return;
    }
    visit_posts(|room, _, _, edits| {
        if room != map_name {
            return;
        }
        for &(id, (x, y, _, _), (nx, ny, dir, radius)) in edits {
            if (x, y) == (nx, ny) {
                continue;
            }
            let Some(index) = map.objects.iter().position(|a| {
                a.object_identifier.as_deref() == Some(id)
                    && a.script == id
                    && a.object_type == "OBJECTTYPE_TRAINER"
                    && (a.x, a.y, a.radius) == (nx, ny, radius)
                    && a.sightline_direction_override.as_deref() == Some(dir)
            }) else {
                continue;
            };
            let Some(raw) = memory.objects.get(id) else {
                continue;
            };
            let (Some(old), Some(new)) = (
                raw_event_tile_to_runtime_tile_checked(x, y),
                raw_event_tile_to_runtime_tile_checked(nx, ny),
            ) else {
                continue;
            };
            // A player parked on the new post keeps this visit's placement.
            // Fresh entry discards the roster. Never displace another actor.
            if (raw.x, raw.y) != (x, y)
                || *tile == new
                || memory.objects.values().any(|o| (o.x, o.y) == (nx, ny))
                || memory
                    .object_structs
                    .structs
                    .iter()
                    .any(|a| a.live_tile == new || a.last_tile == Some(new))
            {
                continue;
            }
            if let Some(slot) = memory
                .object_structs
                .structs
                .iter_mut()
                .find(|a| usize::from(a.map_object_index) == index + 1)
            {
                if slot.initial_tile != old
                    || slot.live_tile != old
                    || slot.step_duration.is_some()
                    || slot.last_tile_occupied_remaining_frames != 0
                    || slot.strength_moving
                    || slot.sliding
                    || slot.normal_following
                    || slot.following_not_exact_leader_slot.is_some()
                {
                    continue;
                }
                slot.initial_tile = new;
                slot.live_tile = new;
                slot.last_tile = None;
                slot.facing = object_event_initial_facing(&map.objects[index].spritemovedata);
            }
            if let Some(raw) = memory.objects.get_mut(id) {
                raw.x = nx;
                raw.y = ny;
            }
        }
    });
}

fn visit_posts(
    mut post: impl FnMut(&str, (u16, u16, usize), &[(usize, u16)], &[(&str, Post, Post)]),
) {
    // Match the old actor and the blocks under the entire new sightline.
    // Leave a lane after the win. Fair and city invitations are separate.
    post(
        "MnR01C00R00",
        (32, 20, 3),
        &[(404, 2), (372, 186), (340, 2), (397, 2)],
        &[
            ("MN_R01_T01", (45, 27, "DOWN", 2), (40, 25, "UP", 5)),
            ("MN_R01_T02", (25, 29, "RIGHT", 2), (27, 25, "UP", 1)),
        ],
    );
    post(
        "MnR02C00R00",
        (30, 22, 3),
        &[(372, 157), (325, 128), (381, 49), (411, 155)],
        &[
            ("MN_R02_T02", (23, 19, "UP", 2), (24, 24, "DOWN", 1)),
            ("MN_R02_T01", (51, 21, "RIGHT", 1), (51, 21, "LEFT", 1)),
            ("MN_R02_T03", (47, 37, "UP", 2), (43, 24, "DOWN", 3)),
        ],
    );
    post(
        "MnR03C00R00",
        (24, 24, 3),
        &[
            (368, 2),
            (344, 243),
            (320, 235),
            (199, 2),
            (200, 233),
            (201, 2),
        ],
        &[
            ("MN_R03_T03", (15, 29, "UP", 2), (17, 30, "UP", 3)),
            ("MN_R03_T02", (15, 17, "RIGHT", 2), (15, 17, "RIGHT", 3)),
        ],
    );
    post(
        "MnR03C00R01",
        (21, 8, 1),
        &[(18, 2)],
        &[("MN_R03_T01", (37, 1, "RIGHT", 1), (37, 1, "LEFT", 1))],
    );
    // The garden is installed after outdoor mods. Move Cole in the
    // original two-trainer room before the four garden visitors arrive.
    post(
        "MnR04C00R00",
        (28, 18, 2),
        &[],
        &[("MN_R04_T01", (19, 18, "LEFT", 2), (25, 17, "DOWN", 2))],
    );
    post(
        "MnR05C00R01",
        (32, 24, 2),
        &[(582, 235)],
        &[("MN_R05_T01", (11, 37, "DOWN", 3), (12, 36, "RIGHT", 1))],
    );
    post(
        "MnR05C00R00",
        (32, 24, 3),
        &[(648, 114), (647, 134)],
        &[("MN_R05_T03", (19, 33, "RIGHT", 2), (16, 40, "LEFT", 1))],
    );
    post(
        "MnR06C00R01",
        (32, 20, 2),
        &[(332, 2), (300, 199), (268, 192)],
        &[("MN_R06_T01", (21, 21, "LEFT", 2), (25, 20, "UP", 3))],
    );
    post(
        "MnR07C00R00",
        (32, 24, 4),
        &[(456, 242)],
        &[("MN_R07_T06", (13, 31, "RIGHT", 4), (16, 28, "RIGHT", 1))],
    );
    post(
        "MnR08C00R01",
        (32, 24, 2),
        &[(554, 2), (553, 203)],
        &[("MN_R08_T01", (21, 37, "LEFT", 2), (20, 34, "LEFT", 2))],
    );
    post(
        "MnR08C00R00",
        (32, 24, 3),
        &[(77, 1)],
        &[
            ("MN_R08_T07", (27, 17, "RIGHT", 2), (27, 5, "UP", 1)),
            ("MN_R08_T05", (37, 35, "LEFT", 4), (41, 37, "RIGHT", 3)),
        ],
    );
    post(
        "MnR09C00R00",
        (32, 24, 3),
        &[(692, 1)],
        &[("MN_R09_T03", (41, 37, "RIGHT", 3), (41, 42, "DOWN", 1))],
    );
    post(
        "MnR10C00R00",
        (32, 20, 4),
        &[(308, 135), (340, 135), (372, 253)],
        &[("MN_R10_T02", (15, 25, "LEFT", 3), (40, 18, "DOWN", 4))],
    );
    post(
        "MnR11C00R02",
        (32, 24, 3),
        &[(593, 1), (594, 229)],
        &[("MN_R11_T01", (35, 23, "LEFT", 3), (34, 37, "RIGHT", 3))],
    );
    post(
        "MnR11C00R01",
        (32, 24, 5),
        &[(48, 229), (49, 2), (691, 2), (723, 2), (755, 230)],
        &[
            ("MN_R11_T07", (33, 3, "LEFT", 1), (32, 2, "RIGHT", 3)),
            ("MN_R11_T04", (33, 45, "RIGHT", 3), (39, 42, "DOWN", 5)),
        ],
    );
    post(
        "MnR12C00R01",
        (32, 8, 2),
        &[(61, 60), (93, 60), (125, 60)],
        &[("MN_R12_T01", (55, 1, "UP", 1), (59, 3, "DOWN", 3))],
    );
    post(
        "MnR13C00R00",
        (32, 24, 3),
        &[(649, 136), (650, 131)],
        &[("MN_R13_T02", (17, 39, "RIGHT", 3), (18, 41, "RIGHT", 3))],
    );
    // Guard the Moorhead approach, the south neck of the northwoods
    // trail and the open shore east of the cave. Keep side spurs optional.
    post(
        "MnR16C00R00",
        (32, 24, 6),
        &[],
        &[("MN_R16_T07", (29, 25, "UP", 2), (26, 25, "UP", 2))],
    );
    post(
        "MnR17C00R02",
        (32, 8, 1),
        &[],
        &[("MN_R17_T01", (35, 7, "LEFT", 4), (33, 5, "UP", 1))],
    );
    post(
        "MnR20C01R00",
        (32, 24, 4),
        &[],
        &[("MN_R20_T03", (1, 37, "RIGHT", 3), (3, 38, "UP", 4))],
    );
    post(
        "MnR07C00R01",
        (32, 24, 4),
        &[],
        &[("MN_R07_T04", (45, 3, "RIGHT", 2), (51, 7, "LEFT", 3))],
    );
    post(
        "MnR17C00R01",
        (32, 24, 2),
        &[],
        &[("MN_R17_T03", (29, 11, "RIGHT", 4), (22, 19, "LEFT", 3))],
    );
    post(
        "MnR13C00R01",
        (32, 24, 2),
        &[],
        &[("MN_R13_T04", (47, 37, "LEFT", 3), (36, 30, "DOWN", 2))],
    );
    post(
        "MnR14C01R00",
        (16, 24, 3),
        &[],
        &[("MN_R14_T01", (17, 31, "RIGHT", 2), (15, 34, "DOWN", 3))],
    );
    post(
        "MnR19C00R00",
        (32, 24, 6),
        &[],
        &[("MN_R19_T06", (39, 37, "RIGHT", 1), (28, 39, "UP", 3))],
    );
    post(
        "MnR17C00R00",
        (32, 24, 3),
        &[],
        &[("MN_R17_T04", (11, 45, "RIGHT", 3), (13, 45, "LEFT", 3))],
    );
}

fn adjust(
    data: &mut GameDataSet,
    room: &str,
    layout: (u16, u16, usize),
    blocks: &[(usize, u16)],
    edits: &[(&str, Post, Post)],
) {
    let Some(map) = data.maps.get_mut(room) else {
        return;
    };
    if (
        map.attributes.width,
        map.attributes.height,
        map.trainer_scripts.len(),
    ) != layout
        || blocks
            .iter()
            .any(|&(i, tile)| map.blocks.get(i) != Some(&tile))
    {
        return;
    }
    for &(script, (x, y, facing, radius), (nx, ny, direction, distance)) in edits {
        if !map.trainer_scripts.contains_key(script)
            || map
                .objects
                .iter()
                .any(|o| (o.x, o.y) == (nx, ny) && o.script != script)
        {
            continue;
        }
        let Some(actor) = map.objects.iter_mut().find(|o| {
            o.script == script
                && o.object_type == "OBJECTTYPE_TRAINER"
                && (o.x, o.y, o.radius) == (x, y, radius)
                && o.sightline_direction_override.as_deref() == Some(facing)
                && o.spritemovedata.strip_prefix("SPRITEMOVEDATA_STANDING_") == Some(facing)
        }) else {
            continue;
        };
        let Some(command) = map
            .map_event_section_commands
            .iter_mut()
            .find(|c| c.command == "object_event" && c.args.get(11).is_some_and(|id| id == script))
        else {
            continue;
        };
        actor.x = nx;
        actor.y = ny;
        actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{direction}");
        actor.sightline_direction_override = Some(direction.to_owned());
        actor.radius = distance;
        command.args[0] = nx.to_string();
        command.args[1] = ny.to_string();
        command.args[3].clone_from(&actor.spritemovedata);
        command.args[10] = distance.to_string();
    }
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};
    use crystal_core::world::map::TilePosition;

    #[test]
    #[ignore = "requires the original Headwaters MN_APPROACH_PACK"]
    fn direct_road_sight() -> Result<()> {
        let path = std::env::var_os("MN_APPROACH_PACK").context("Headwaters pack path")?;
        let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
        let mut data = pack.into_parts().1;
        super::apply(&mut data);
        for (room, road, outside, script) in [
            ("MnR07C00R01", (48, 7), (48, 8), "MN_R07_T04"),
            ("MnR08C00R00", (44, 37), (44, 36), "MN_R08_T05"),
            ("MnR17C00R01", (19, 19), (19, 20), "MN_R17_T03"),
            ("MnR11C00R01", (39, 47), (40, 47), "MN_R11_T04"),
            ("MnR13C00R01", (36, 32), (37, 32), "MN_R13_T04"),
            ("MnR14C01R00", (15, 37), (16, 37), "MN_R14_T01"),
            ("MnR19C00R00", (28, 36), (27, 36), "MN_R19_T06"),
            ("MnR17C00R00", (10, 45), (10, 46), "MN_R17_T04"),
            ("MnR01C00R00", (40, 20), (39, 20), "MN_R01_T01"),
            ("MnR01C00R00", (27, 24), (27, 23), "MN_R01_T02"),
            ("MnR02C00R00", (24, 25), (23, 25), "MN_R02_T02"),
            ("MnR02C00R00", (50, 21), (50, 22), "MN_R02_T01"),
            ("MnR02C00R00", (43, 26), (43, 28), "MN_R02_T03"),
            ("MnR03C00R01", (36, 1), (38, 1), "MN_R03_T01"),
            ("MnR03C00R00", (17, 17), (19, 17), "MN_R03_T02"),
            ("MnR03C00R00", (17, 27), (17, 26), "MN_R03_T03"),
            ("MnR05C00R01", (13, 36), (13, 35), "MN_R05_T01"),
            ("MnR05C00R00", (15, 40), (15, 39), "MN_R05_T03"),
            ("MnR06C00R01", (25, 17), (25, 16), "MN_R06_T01"),
            ("MnR07C00R00", (17, 28), (17, 27), "MN_R07_T06"),
            ("MnR08C00R01", (18, 34), (18, 33), "MN_R08_T01"),
            ("MnR08C00R00", (27, 4), (26, 4), "MN_R08_T07"),
            ("MnR09C00R00", (41, 43), (40, 43), "MN_R09_T03"),
            ("MnR10C00R00", (40, 22), (39, 22), "MN_R10_T02"),
            ("MnR11C00R02", (37, 37), (37, 36), "MN_R11_T01"),
            ("MnR11C00R01", (35, 2), (35, 1), "MN_R11_T07"),
            ("MnR12C00R01", (59, 6), (58, 6), "MN_R12_T01"),
            ("MnR13C00R00", (21, 41), (21, 40), "MN_R13_T02"),
        ] {
            for ((x, y), expected) in [(road, Some(script)), (outside, None)] {
                let session = data.overworld_session(room, TilePosition::new(x, y), 0)?;
                let seen = session.check_trainer_sight_checked()?;
                assert_eq!(
                    seen.as_ref().map(|t| t.script.as_str()),
                    expected,
                    "{room} ({x},{y})"
                );
            }
        }
        Ok(())
    }
    // Reconstruct the pre-relocation 268b09db placement on the same Headwaters pack.
    // Only the fixture owns the runtime while the previous post is installed.
    #[test]
    #[ignore = "requires the original Headwaters MN_APPROACH_PACK"]
    fn continue_keeps_road_progress_at_the_new_post() -> Result<()> {
        use crate::{CrystalRuntime, RuntimeGameShell};
        use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
        use crystal_core::input::GameButton;
        use crystal_core::systems::map_context::sync_state_object_overrides;
        use std::sync::Arc;

        const ROAD: &str = "MnR01C00R00";
        const ID: &str = "MN_R01_T01";
        let path = std::env::var_os("MN_APPROACH_PACK").context("Headwaters pack path")?;
        let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
        let mut runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(path)?,
        )?;
        for (room, id, x, y, distance) in [
            ("MnR04C00R00", "MN_R04_T01", 25, 17, 2),
            ("MnR16C00R00", "MN_R16_T07", 26, 25, -2),
            ("MnR17C00R02", "MN_R17_T01", 33, 5, -1),
            ("MnR20C01R00", "MN_R20_T03", 3, 38, -4),
        ] {
            let map = &runtime.data.maps[room];
            let actor = map.objects.iter().find(|o| o.script == id).context("post")?;
            assert_eq!((actor.x, actor.y), (x, y), "{id}");
            let end = TilePosition::new(x as i16, y as i16 + distance);
            let session = runtime.data.overworld_session(room, end, 0)?;
            let seen = session.check_trainer_sight_checked()?;
            assert_eq!(seen.as_ref().map(|s| s.script.as_str()), Some(id), "{room}");
        }
        let clinic = &runtime.data.maps["MnMinneapolisMillPokecenter1F"];
        assert_eq!(clinic.objects[1].script, "MN_MP_MILLWRIGHT");
        assert_eq!(clinic.objects[2].script, "MN_MP_MILL_LOOKOUT");
        let old = TilePosition::new(45, 27);
        let new = TilePosition::new(40, 25);
        let map = Arc::get_mut(&mut runtime.data)
            .context("fixture catalog shared")?
            .maps
            .get_mut(ROAD)
            .context("road")?;
        let index = map
            .objects
            .iter()
            .position(|a| a.script == ID)
            .context("trainer")?;
        let flag = map.trainer_scripts[ID].event_flag.clone();
        let actor = &mut map.objects[index];
        assert_eq!((actor.x, actor.y, actor.radius), (40, 25, 5));
        (actor.x, actor.y, actor.radius) = (45, 27, 4);
        let mut game = RuntimeGameShell::new_game_at_runtime_tile(
            root.clone(),
            runtime.clone(),
            runtime.title_new_game_spawn_identifier()?,
            ROAD,
            41,
            24,
        )?;
        game.drain_script_event_queue(crate::RuntimeScriptEventQueue::Control)?;
        let (state, world) = game.session_mut().state_and_overworld_mut();
        sync_state_object_overrides(state, world)?;
        let original = state.clone();
        drop(game);
        let actor = &mut Arc::get_mut(&mut runtime.data)
            .context("fixture catalog shared")?
            .maps
            .get_mut(ROAD)
            .context("road")?
            .objects[index];
        (actor.x, actor.y, actor.radius) = (40, 25, 5);

        // The uncorrected snapshot wins over the new map and misses the crossing.
        let mut stale = runtime.resume_overworld_session(&root, original.clone())?;
        // This negative control deliberately bypasses shell loading. Consume
        // the completed map callbacks as the visible shell does before input.
        let _callbacks = std::mem::take(&mut stale.state_mut().script_runtime.control_events);
        assert_eq!(stale.overworld().object_runtime_tile_by_id(ID)?, old);
        for _ in 0..24 {
            let frame = stale.apply_buttons(&runtime, &root, [GameButton::Left])?;
            assert!(frame.trainer_sight.is_none());
            if stale.overworld().player.tile.x == 40 {
                break;
            }
        }
        assert_eq!(stale.overworld().player.tile, TilePosition::new(40, 24));

        for defeated in [false, true] {
            let mut saved = original.clone();
            saved.flags.set_event_flag(&flag, defeated)?;
            let slot = root
                .repository_root
                .join(format!("road-{defeated}.crystalsave"));
            runtime.save_game(&slot, saved)?;
            let mut continued =
                RuntimeGameShell::resume_from_save(root.clone(), runtime.clone(), slot)?;
            continued.drain_script_event_queue(crate::RuntimeScriptEventQueue::Control)?;
            let session = continued.session_mut();
            let memory = &session.state().map_object_overrides[ROAD];
            let raw = &memory.objects[ID];
            assert_eq!((raw.x, raw.y), (40, 25));
            let actor = memory
                .object_structs
                .structs
                .iter()
                .find(|a| usize::from(a.map_object_index) == index + 1)
                .context("loaded road trainer")?;
            assert_eq!((actor.live_tile, actor.initial_tile), (new, new));
            let world = session.overworld();
            assert_eq!(world.object_runtime_tile_by_id(ID)?, new);
            let occupied = world.occupied_tiles_checked()?;
            assert!(!occupied.iter().any(|o| o.tile == old));
            assert!(occupied.iter().any(|o| o.tile == new));
            assert!(world.check_trainer_sight_checked()?.is_none());
            let end_x = if defeated { 39 } else { 40 };
            let mut seen = None;
            for _ in 0..48 {
                let frame = session.apply_buttons(&runtime, &root, [GameButton::Left])?;
                if let Some(hit) = frame.trainer_sight {
                    seen = Some(hit.script);
                    break;
                }
                if session.overworld().player.tile.x == end_x {
                    break;
                }
            }
            assert_eq!(
                session.overworld().player.tile,
                TilePosition::new(end_x, 24)
            );
            assert_eq!(seen.as_deref(), (!defeated).then_some(ID));
            assert_eq!(session.state().flags.is_event_flag_set(&flag)?, defeated);
        }
        Ok(())
    }
}
