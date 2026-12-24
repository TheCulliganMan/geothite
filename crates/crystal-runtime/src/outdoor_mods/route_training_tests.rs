//! Exercise the loaded client catalog, including the river park overlay.

use std::collections::BTreeSet;

use anyhow::{Context, Result};
use crystal_assets::{
    AssetRoot, RuntimeMapTrainerInteractionOutcome, read_loaded_verified_compiled_game_pack,
};
use crystal_core::battle::start::TrainerBattleStartStatus;
use crystal_core::models::Dv;
use crystal_core::state::GameState;
use crystal_core::world::map::TilePosition;

use crate::{CrystalRuntime, RuntimeGameShell, RuntimeScriptEventQueue};

#[test]
#[ignore = "requires the Headwaters MN_APPROACH_PACK"]
fn road_encounters_after_client_overlays() -> Result<()> {
    let path = std::env::var_os("MN_APPROACH_PACK").context("Headwaters pack path")?;
    let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(path)?,
    )?;
    let data = &runtime.data;
    let mut walkers = 0;
    let mut spinners = 0;
    let mut flags = BTreeSet::new();
    for (road, expected) in [
        4, 4, 12, 6, 9, 9, 11, 11, 10, 16, 18, 13, 10, 8, 4, 12, 8, 7, 7, 13,
    ]
    .into_iter()
    .enumerate()
    {
        let prefix = format!("MnR{:02}C", road + 1);
        let cave_prefix = format!("MnR{:02}Cave", road + 1);
        let mut count = 0;
        let mut underground = 0;
        for room in data.maps.values().filter(|m| m.id.starts_with(&prefix)) {
            let mut occupied = BTreeSet::new();
            for actor in &room.objects {
                if actor.object_type != "OBJECTTYPE_TRAINER" {
                    occupied.insert([actor.x, actor.y]);
                    continue;
                }
                if room.id.starts_with(&cave_prefix) {
                    underground += 1;
                } else {
                    count += 1;
                }
                let id = &actor.script;
                let request = &room.trainer_scripts[id];
                assert_eq!(&request.trainer_id, id);
                assert!(flags.insert(&request.event_flag), "{id}");
                assert!(actor.radius > 0, "{id}");
                let (w, h) = (actor.move_range_x, actor.move_range_y);
                if w + h > 0 {
                    walkers += 1;
                    assert!(actor.sightline_direction_override.is_none(), "{id}");
                } else if actor.spritemovedata.starts_with("SPRITEMOVEDATA_SPIN") {
                    spinners += 1;
                    assert!(actor.sightline_direction_override.is_none(), "{id}");
                }
            }
            for actor in room.objects.iter().filter(|o| o.object_type == "OBJECTTYPE_TRAINER") {
                let (w, h) = (actor.move_range_x, actor.move_range_y);
                for dx in 0..=w {
                    for dy in 0..=h {
                        if dx != 0 && dx != w && dy != 0 && dy != h {
                            continue;
                        }
                        let tile = [actor.x + dx, actor.y + dy];
                        assert!(occupied.insert(tile), "{} at {tile:?}", actor.script);
                        assert!(!room.events.warps.iter().any(|e| [e.x, e.y] == tile));
                        if w + h > 0 {
                            assert!(!room.events.coord_events.iter().any(|e| [e.x, e.y] == tile));
                            assert!(!room.events.bg_events.iter().any(|e| [e.x, e.y] == tile));
                        }
                    }
                }
            }
        }
        assert_eq!(count, expected, "{prefix}");
        let caves = match road + 1 {
            1 | 12 | 20 => 1,
            10 => 3,
            _ => 0,
        };
        assert_eq!(underground, caves, "{cave_prefix}");
    }
    assert_eq!((walkers, spinners), (73, 36));

    const SHORE: &str = "MnR11C00R03";
    const LEIF: &str = "MN_R11_T11";
    let world = data.overworld_session(SHORE, TilePosition::new(45, 28), 0)?;
    let hit = world.check_trainer_sight_checked()?.context("landing lane")?;
    assert_eq!(hit.script, LEIF);
    let mut state = GameState::reset_wram_for_new_game();
    assert!(state.storage.party.add_pokemon(data.create_pokemon("BIRCHIT", 39, Dv::default())?));
    state.sync_party_from_storage();
    let outcome = data.resolve_map_trainer_interaction(
        &mut state.clone(), SHORE, SHORE, LEIF, 0, false,
    )?;
    let RuntimeMapTrainerInteractionOutcome::BattleStarted(
        TrainerBattleStartStatus::Started(battle),
    ) = outcome else {
        anyhow::bail!("the landing trainer never started a battle");
    };
    assert_eq!(battle.trainer_id, LEIF);
    assert_eq!(battle.enemy_party.len(), 1);
    assert_eq!(battle.enemy_party[0].species.id, "LASSERP");
    assert_eq!(battle.enemy_party[0].level, 37);
    let request = &data.maps[SHORE].trainer_scripts[LEIF];
    assert_eq!(battle.event_flag, request.event_flag);
    state.flags.set_event_flag(&request.event_flag, true)?;
    assert!(matches!(
        data.resolve_map_trainer_interaction(&mut state, SHORE, SHORE, LEIF, 0, true)?,
        RuntimeMapTrainerInteractionOutcome::AlreadyDefeated { callback }
            if callback == request.callback
    ));

    // Asta looks down on the next turn. Una has to walk east and turn
    // south at the lighthouse. Neither needs a player step to see us.
    for (room, x, y, id) in [
        (SHORE, 41, 15, "MN_R11_T12"),
        ("MnR11C00R02", 43, 13, "MN_R11_T18"),
    ] {
        for won in [false, true] {
            let mut game = RuntimeGameShell::new_game_at_runtime_tile(
                root.clone(), runtime.clone(), runtime.title_new_game_spawn_identifier()?,
                room, x, y,
            )?;
            game.drain_script_event_queue(RuntimeScriptEventQueue::Control)?;
            let session = game.session_mut();
            let flag = &data.maps[room].trainer_scripts[id].event_flag;
            session.state_mut().flags.set_event_flag(flag, won)?;
            let mut seen = None;
            for _ in 0..80 {
                let frame = session.apply_buttons(&runtime, &root, [])?;
                if let Some(hit) = frame.trainer_sight {
                    seen = Some(hit.script);
                    break;
                }
            }
            assert_eq!(seen.as_deref(), (!won).then_some(id));
            assert_eq!(session.overworld().player.tile, TilePosition::new(x, y));
        }
    }
    Ok(())
}

// Route 3 and Route 10 use the hosted pack with the live road recruits.
#[test]
#[ignore = "requires the hosted Shores pack in MN_APPROACH_PACK"]
fn valley_and_descent_steps_and_rewards() -> anyhow::Result<()> {
    let valley: &[&[(&str, u8)]] = &[
        &[("LOOBIT", 12), ("CHORIP", 12)],
        &[("PODLET", 12), ("TAPDUCK", 12)],
        &[("POUCHID", 12), ("ZAPSAP", 12)],
        &[("SCUTLET", 12)],
        &[("AGATOT", 12), ("TAPDUCK", 12)],
        &[("VELVAWN", 10)],
        &[("TESSLARV", 10), ("MAYQUIP", 10)],
        &[("CLINKLAW", 10), ("RICELING", 11)],
        &[("MUDNIP", 11)],
        &[("HUSHBAT", 11), ("BURROWBILL", 11)],
        &[("SNUGSLUG", 11), ("HISSIP", 12)],
        &[("BURRBUD", 12)],
    ];
    let descent: &[&[(&str, u8)]] = &[
        &[("TALURSA", 33), ("CACHEEK", 34)],
        &[("KINDLIT", 32), ("SMOULDEN", 34)],
        &[("FLAPIP", 33), ("BANKWING", 34)],
        &[("TRAILPUP", 33), ("LASSERP", 35)],
        &[("HOLLOWL", 34), ("PATCHEBEE", 35)],
        &[("CROSSPOUT", 34), ("YODELOON", 35)],
        &[("PITCHWICK", 33), ("SMOULDEN", 34)],
        &[("BURROWBILL", 32), ("BANKWING", 33)],
        &[("CARTICK", 31), ("PELLETOR", 32)],
        &[("SINKNOOK", 32), ("BRACLAW", 32)],
        &[("LATCHQUILL", 33)],
        &[("SHEDSTAG", 33)],
        &[("RILLBOW", 33)],
        &[("BARBELISK", 34)],
        &[("SQUALLFIN", 34), ("INVERVEIL", 35)],
        &[("LATCHUSK", 34)],
    ];
    let path = std::env::var_os("MN_APPROACH_PACK").context("Shores pack path")?;
    let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(path)?,
    )?;
    // At level 14 the first four valley opponents have reached their cap.
    check_road_battles(
        &runtime,
        3,
        ["MnR03C00R01", "MnR03C00R00"],
        valley,
        6,
        14,
        (1_515, 2_989),
    )?;
    check_road_battles(
        &runtime,
        10,
        ["MnR10C00R00", "MnR10C01R00"],
        descent,
        9,
        33,
        (10_961, 21_538),
    )
}

fn check_road_battles(
    runtime: &CrystalRuntime,
    road: u8,
    maps: [&str; 2],
    teams: &[&[(&str, u8)]],
    first_new: usize,
    level: u8,
    experience: (i32, i32),
) -> anyhow::Result<()> {
    use anyhow::Context;
    use crystal_assets::RuntimeMapTrainerInteractionOutcome;
    use crystal_core::battle::start::{self, TrainerBattleStartStatus};
    use crystal_core::random::ReplayDivider;
    use crystal_core::state::BattleMemory;

    let data = runtime.data();
    let music = runtime.music_ids();
    let rooms = maps.map(|name| &data.maps[name]);
    assert_eq!(
        rooms
            .iter()
            .map(|room| room.trainer_scripts.len())
            .sum::<usize>(),
        teams.len()
    );
    let mut total = 0;
    let mut added = 0;
    for (index, &team) in teams.iter().enumerate() {
        let number = index + 1;
        let id = format!("MN_R{road:02}_T{number:02}");
        let flag = format!("EVENT_MN_R{road:02}_TRAINER_{number:02}");
        let room = rooms
            .iter()
            .find(|room| room.trainer_scripts.contains_key(&id))
            .with_context(|| format!("missing {id}"))?;
        let map = room.id.as_str();
        let mut state = road_sighting_step(data, room, &id, &music, level)?;
        let event = data.resolve_map_trainer_interaction(&mut state, map, map, &id, 0, false)?;
        let RuntimeMapTrainerInteractionOutcome::BattleStarted(TrainerBattleStartStatus::Started(
            battle,
        )) = event
        else {
            anyhow::bail!("{id} did not start");
        };
        assert_eq!(battle.trainer_id, id);
        assert_eq!(battle.event_flag, flag);
        assert_eq!(battle.enemy_party.len(), team.len(), "{id}");
        for &(species, level) in team {
            let BattleMemory::Trainer { enemy_pokemon, .. } = &mut state.battle else {
                anyhow::bail!("{id} ended before {species}");
            };
            assert_eq!(
                (enemy_pokemon.species.id.as_str(), enemy_pokemon.level),
                (species, level),
                "{id}"
            );
            enemy_pokemon.hp = 0;
            let award = data.claim_active_trainer_battle_rewards_now(&mut state)?;
            let reserve = award
                .recipient_outcomes
                .iter()
                .find(|outcome| outcome.party_index == 1)
                .context("automatic reserve experience")?;
            assert_eq!(
                reserve.experience_awarded,
                award.experience_awarded / 2,
                "{id}"
            );
            total += award.experience_awarded;
            if number >= first_new {
                added += award.experience_awarded;
            }
            start::advance_active_trainer_battle(&mut state)?;
        }
        data.complete_scripted_trainer_battle(
            &mut state,
            map,
            map,
            &id,
            0,
            true,
            false,
            &mut ReplayDivider::new([1; 64]),
        )?;
        assert!(state.flags.is_event_flag_set(&flag)?, "{id}");
        let repeat = data.resolve_map_trainer_interaction(&mut state, map, map, &id, 0, true)?;
        assert!(
            matches!(repeat, RuntimeMapTrainerInteractionOutcome::AlreadyDefeated { callback }
            if callback == battle.callback && room.scripts.contains_key(&callback)),
            "{id}"
        );
    }
    assert_eq!((added, total), experience);
    Ok(())
}

// Find one legal step from outside the sightline. A rotating trainer may be
// facing any open side, while fixed posts retain their authored direction.
fn road_sighting_step(
    data: &crystal_assets::GameDataSet,
    room: &crystal_assets::MapModule,
    id: &str,
    music: &std::collections::BTreeSet<String>,
    level: u8,
) -> anyhow::Result<crystal_core::state::GameState> {
    use anyhow::Context;
    use crystal_core::input::GameButton;
    use crystal_core::models::Dv;
    use crystal_core::random::ReplayDivider;
    use crystal_core::state::GameState;
    use crystal_core::world::map::{Direction, TilePosition};
    use crystal_core::world::session::object_tile_position_checked;

    let actor = room
        .objects
        .iter()
        .find(|actor| actor.script == id)
        .context("road trainer")?;
    let directions = [
        (Direction::Right, GameButton::Right),
        (Direction::Left, GameButton::Left),
        (Direction::Up, GameButton::Up),
        (Direction::Down, GameButton::Down),
    ];
    for (facing, _) in directions {
        let mut target = object_tile_position_checked(actor).context("trainer position")?;
        for _ in 0..actor.radius {
            target = target.moved(facing);
            let Ok(mut probe) = data.overworld_session(&room.id, target, 0) else {
                continue;
            };
            if actor.spritemovedata.starts_with("SPRITEMOVEDATA_SPIN") {
                probe.set_object_runtime_facing(id, facing)?;
            }
            if !probe
                .check_trainer_sight_checked()?
                .is_some_and(|hit| hit.script == id)
            {
                continue;
            }
            for (direction, button) in directions {
                let (dx, dy) = direction.delta();
                let from = TilePosition::new(target.x - dx, target.y - dy);
                let Ok(mut world) = data.overworld_session(&room.id, from, 0) else {
                    continue;
                };
                if actor.spritemovedata.starts_with("SPRITEMOVEDATA_SPIN") {
                    world.set_object_runtime_facing(id, facing)?;
                }
                if world.visible_object_at_checked(from)?.is_some()
                    || world.check_trainer_sight_checked()?.is_some()
                {
                    continue;
                }
                world.set_player_facing(direction);
                let mut state = GameState::reset_wram_for_new_game();
                let mut lead = data.create_pokemon("KINDLIT", level, Dv::default())?;
                lead.original_trainer_id = state.player_id;
                state.storage.party.pokemon[0] = Some(lead);
                let mut reserve = data.create_pokemon("BIRCHIT", level, Dv::default())?;
                reserve.original_trainer_id = state.player_id;
                state.storage.party.pokemon[1] = Some(reserve);
                state.sync_party_from_storage();
                state.scenes.current_map_name.clone_from(&room.id);
                let step = data.apply_overworld_input(
                    &mut state,
                    &mut world,
                    [button],
                    music,
                    &mut ReplayDivider::new([1; 256]),
                )?;
                if world.player.tile == target
                    && step.trainer_sight.is_some_and(|hit| hit.script == id)
                {
                    data.commit_overworld_snapshot(
                        &mut state,
                        &world,
                        crystal_core::systems::map_context::SpawnMemoryUpdate::Preserve,
                    );
                    return Ok(state);
                }
            }
        }
    }
    anyhow::bail!("no first step into {id} sight on {}", room.id)
}

// The first sight test covers ordinary steps. These posts can also
// catch a stationary player when they turn or walk into range.
#[test]
#[ignore = "requires the hosted Shores pack in MN_APPROACH_PACK"]
fn river_valley_turns_and_continue() -> anyhow::Result<()> {
    use crate::{CrystalRuntime, RuntimeGameShell, RuntimeScriptEventQueue};
    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_core::state::{GameState, OverworldMemory};
    use crystal_core::world::map::{Direction, TilePosition};
    use crystal_core::world::movement::MovementMode;

    let root = AssetRoot::new_temporary_in(std::env::temp_dir())?;
    let path = std::env::var_os("MN_APPROACH_PACK").expect("Shores pack");
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &root,
        read_loaded_verified_compiled_game_pack(path)?,
    )?;
    let data = runtime.data();
    let south = "MnR03C00R01";
    let north = "MnR03C00R00";
    for (map, x, y, id) in [
        (south, 11, 8, "MN_R03_T07"),
        (north, 32, 34, "MN_R03_T09"),
        (north, 4, 14, "MN_R03_T10"),
        ("MnR10C00R00", 14, 22, "MN_R10_T11"),
        ("MnR10C01R00", 23, 8, "MN_R10_T15"),
    ] {
        let mut game = RuntimeGameShell::new_game_at_runtime_tile(
            root.clone(),
            runtime.clone(),
            runtime.title_new_game_spawn_identifier()?,
            map,
            x,
            y,
        )?;
        game.drain_script_event_queue(RuntimeScriptEventQueue::Control)?;
        let session = game.session_mut();
        let mut seen = None;
        for _ in 0..120 {
            if let Some(hit) = session.apply_buttons(&runtime, &root, [])?.trainer_sight {
                seen = Some(hit.script);
                break;
            }
        }
        assert_eq!(seen.as_deref(), Some(id));
        assert_eq!(session.overworld().player.tile, TilePosition::new(x, y));
    }
    let mut state = GameState::reset_wram_for_new_game();
    for (map, x, y, width, height) in [
        (south, 14, 8, 8, 2),
        (south, 16, 10, 10, 2),
        (north, 8, 6, 4, 4),
        (north, 14, 12, 4, 2),
        (north, 16, 14, 4, 2),
        (north, 12, 16, 2, 2),
        (north, 16, 20, 2, 2),
    ] {
        for col in x..x + width {
            for row in y..y + height {
                let old = TilePosition::new(col, row);
                state.overworld = OverworldMemory::Active {
                    map_name: map.to_owned(),
                    tile: old,
                    facing: Direction::Up,
                    mode: MovementMode::Normal,
                };
                data.restore_river_valley_landing(&mut state);
                let at = state.overworld.snapshot_identity().expect("checkpoint").1;
                assert_ne!(old, at);
                let world = data.overworld_session(map, at, 0)?;
                assert!(world.visible_object_at_checked(at)?.is_none());
                data.restore_river_valley_landing(&mut state);
                assert_eq!(
                    state.overworld.snapshot_identity().expect("checkpoint").1,
                    at
                );
            }
        }
    }
    for (map, x, y, id) in [
        (south, 16, 6, "MN_R03_T06"),
        (north, 18, 11, "MN_R03_T12"),
        ("MnR10C00R00", 14, 24, "MN_R10_T11"),
        ("MnR10C01R00", 19, 8, "MN_R10_T15"),
    ] {
        let tile = TilePosition::new(x, y);
        state.overworld = OverworldMemory::Active {
            map_name: map.to_owned(),
            tile,
            facing: Direction::Up,
            mode: MovementMode::Normal,
        };
        data.restore_river_valley_landing(&mut state);
        data.restore_town_neighbors(&mut state);
        assert_eq!(
            state.overworld.snapshot_identity().expect("checkpoint").1,
            tile
        );
        assert!(
            state.map_object_overrides[map]
                .hidden_object_identifiers
                .contains(id)
        );
    }
    Ok(())
}
