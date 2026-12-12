//! Isolated save copies made from exact prior and current release archives.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
use crystal_core::save;
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::systems::field_moves::{CANOE_ACTIVE_MEMORY, CANOE_ITEM};
use crystal_core::systems::map_context::sync_state_object_overrides;
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::MovementMode;
use crystal_core::world::session::object_tile_position_checked;
use serde_json::json;

use crate::{CrystalRuntime, RuntimeGameShell};

const BASIN: &str = "MnInnerBasin";
const STRANDRAK: &str = "MN_BASIN_STRANDRAK";
const OUTLET: &str = "EVENT_MN_BASIN_INNER_OUTLET_ACKNOWLEDGED";

#[test]
fn cave_audit_rejects_unapproved_sources_targets_and_rooms() -> Result<()> {
    let source = "test+northstar-dex-order-v1";
    let target = format!("{source}{}", super::MARKER);
    let mut policy = json!({
        "schema_version": 12,
        "sources": [
            {"modpack_id": source, "modpack_hash": super::PARENT_HASHES[0], "content_hash": super::PARENT_CONTENT[0]},
            {"modpack_id": format!("{source}{}", super::SUFFIX), "modpack_hash": super::PARENT_HASHES[1], "content_hash": super::PARENT_CONTENT[1]},
        ],
        "inherited": {},
        "reentry": {"policy": super::POLICY, "maps": []},
    });
    let check = |policy: &serde_json::Value, target: &str| -> Result<String> {
        Ok(super::parse(&serde_json::to_vec(policy)?, target)
            .expect_err("unapproved release must be rejected")
            .to_string())
    };
    assert!(check(&policy, source)?.contains("invalid cave audit target"));
    assert!(check(&policy, &target)?.contains("incomplete room arrival list"));
    policy["sources"][0]["modpack_hash"] = json!("0".repeat(64));
    assert!(check(&policy, &target)?.contains("expected exact Pokédex ordering sources"));
    Ok(())
}

fn load(path: &Path) -> Result<(AssetRoot, CrystalRuntime)> {
    let assets = AssetRoot::new(path.parent().context("pack directory")?);
    let runtime = CrystalRuntime::from_loaded_compiled_pack(
        &assets,
        read_loaded_verified_compiled_game_pack(path)?,
    )?;
    Ok((assets, runtime))
}

fn checkpoint(
    parent: &CrystalRuntime,
    mut state: GameState,
    room: &str,
    mode: MovementMode,
) -> Result<GameState> {
    let data = parent.data();
    let module = data.map_module(room)?;
    let native = data.overworld_map(room)?;
    let bank = data.tileset_collision(&module.attributes.tileset_name)?;
    let (width, height) = native.checked_tile_bounds().context("map bounds")?;
    let permission = match mode {
        MovementMode::Surf => permissions::WATER,
        _ => permissions::FLOOR,
    };
    // Choose a real old floor or water tile towards the far corner of the
    // room, with no warp, coordinate event, or actor on the standing tile.
    let mut tile = None;
    'rows: for y in (0..i16::try_from(height)?).rev() {
        for x in (0..i16::try_from(width)?).rev() {
            let at = TilePosition::new(x, y);
            let event_tile = (u16::try_from(x)?, u16::try_from(y)?);
            if sample_collision(&native, &bank, at).is_some_and(|s| s.permission == permission)
                && module
                    .objects
                    .iter()
                    .all(|actor| object_tile_position_checked(actor) != Some(at))
                && module
                    .events
                    .warps
                    .iter()
                    .all(|warp| (warp.x, warp.y) != event_tile)
                && module
                    .events
                    .coord_events
                    .iter()
                    .all(|event| (event.x, event.y) != event_tile)
            {
                tile = Some(at);
                break 'rows;
            }
        }
    }
    let tile = tile.with_context(|| format!("old checkpoint tile in {room}"))?;
    state.overworld = OverworldMemory::Active {
        map_name: room.into(),
        tile,
        facing: Direction::Down,
        mode,
    };
    state.map_object_overrides.clear();
    state.map_block_overrides.clear();
    let mut session = data.overworld_session_for_traversal_with_state(
        room,
        tile,
        state.frame_counter,
        mode.traversal_state(),
        Some(&state),
    )?;
    session.player.facing = Direction::Down;
    session.player.mode = mode;
    session.set_time(state.time.registers.hours, state.time.time_of_day);
    session.sync_event_flag_memory(&state.flags);
    if room == BASIN {
        state.flags.set_event_flag(OUTLET, true)?;
        session.shown_object_identifiers.insert(STRANDRAK.into());
    }
    if room == "MnIronDrillCore" {
        state.flags.set_event_flag("EVENT_MN_DRILL_STOPPED", true)?;
    }
    session.begin_map_object_setup();
    session.finish_map_object_setup()?;
    sync_state_object_overrides(&mut state, &session)?;
    state
        .map_block_overrides
        .entry(room.into())
        .or_default()
        .insert(
            (module.attributes.width - 1, module.attributes.height - 1),
            *module.blocks.last().context("nonempty old map")?,
        );
    if mode == MovementMode::Surf {
        assert!(
            state
                .bag
                .add_item(data.item(CANOE_ITEM)?, 1)
                .map_err(anyhow::Error::msg)?
        );
        state
            .script_runtime
            .memory
            .insert(CANOE_ACTIVE_MEMORY.into(), "1".into());
    }
    parent.validate_save_state_for_runtime_pack(&state)?;
    Ok(state)
}

#[test]
#[ignore = "requires CRYSTAL_CAVE_AUDIT_PARENT and CRYSTAL_CAVE_AUDIT_TARGET external archives"]
fn cave_audit_migrates_all_rebuilt_rooms_and_exact_outside_checkpoints() -> Result<()> {
    let parent_path =
        PathBuf::from(std::env::var_os("CRYSTAL_CAVE_AUDIT_PARENT").context("parent")?);
    let target_path =
        PathBuf::from(std::env::var_os("CRYSTAL_CAVE_AUDIT_TARGET").context("target")?);
    let (parent_assets, parent) = load(&parent_path)?;
    let (target_assets, target) = load(&target_path)?;
    let sources = crate::compatible_save_sources(&target)?;
    let prior = crate::compatible_save_sources(&parent)?;
    ensure!(
        sources.len() == 26 && prior.len() == 24,
        "incomplete migration history"
    );
    assert!(
        sources[..2]
            .iter()
            .any(|s| s.modpack_hash == parent.modpack().hash())
    );
    for (actual, expected) in sources[2..].iter().zip(&prior) {
        assert_eq!(actual.modpack_id, expected.modpack_id);
        assert_eq!(actual.modpack_hash, expected.modpack_hash);
        assert_eq!(actual.content_hash, expected.content_hash);
    }
    let policy = super::parse(
        target
            .runtime_file(crate::SAVE_COMPATIBILITY_FILE)
            .context("compatibility policy")?,
        target.modpack().id(),
    )?
    .cave_audit_reentry
    .context("cave arrival policy")?;
    super::validate_arrivals(&policy, target.data())?;
    let root = std::env::temp_dir().join(format!(
        "cave-audit-save-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos(),
    ));
    std::fs::create_dir(&root)?;
    let result = (|| -> Result<()> {
        let unchanged = "MnStateFairgrounds";
        let mut shell = RuntimeGameShell::new_game_at_runtime_tile(
            parent_assets,
            parent.clone(),
            parent.title_new_game_spawn_identifier()?,
            unchanged,
            36,
            28,
        )?;
        let initial = root.join("initial.crystalsave");
        shell.save(&initial)?;
        let mut base = parent.load_save(&initial)?;
        base.script_runtime = Default::default();
        base.money = 2923;
        base.coins = 291;
        base.flags
            .set_event_flag("EVENT_MN_GYM_2_TRAINER_2_DEFEATED", true)?;
        let pokemon = parent
            .data()
            .create_pokemon("POUCHID", 17, Default::default())?;
        base.pokedex.record_caught_pokemon(&pokemon);
        base.storage.party.add_pokemon(pokemon);
        base.sync_party_from_storage();
        assert!(
            base.bag
                .add_item(parent.data().item("POTION")?, 4)
                .map_err(anyhow::Error::msg)?
        );
        for (index, (room, mode)) in std::iter::once((unchanged, MovementMode::Normal))
            .chain(
                super::ROOMS
                    .into_iter()
                    .map(|room| (room, MovementMode::Normal)),
            )
            .chain(std::iter::once(("MnIronSump", MovementMode::Surf)))
            .enumerate()
        {
            let fixture = if room == unchanged {
                base.clone()
            } else {
                checkpoint(&parent, base.clone(), room, mode)?
            };
            let path = root.join(format!("source-{index}.crystalsave"));
            let backup = save::save_backup_path(&path);
            let destination = root.join(format!("target-{index}.crystalsave"));
            parent.save_game(&path, fixture.clone())?;
            let backup_bytes = std::fs::read(&backup)?;
            if room == BASIN {
                std::fs::write(&path, b"invalid primary")?;
            }
            let original_bytes = std::fs::read(&path)?;
            assert!(
                crate::prepare_runtime_save_slot(&target, &destination, |candidate| {
                    if candidate.modpack_hash == parent.modpack().hash() {
                        path.clone()
                    } else {
                        root.join("absent.crystalsave")
                    }
                })?,
                "failed migrating {room} {mode:?}"
            );
            assert_eq!(std::fs::read(&path)?, original_bytes);
            assert_eq!(std::fs::read(&backup)?, backup_bytes);
            let upgraded = target.load_save(&destination)?;
            if room == unchanged {
                assert_eq!(upgraded, fixture);
                continue;
            }
            let (tile, facing) = policy.arrival(room).context("tested room reentry")?;
            assert_eq!(
                upgraded.overworld.snapshot_identity(),
                Some((room, tile, facing, MovementMode::Normal))
            );
            assert_eq!(upgraded.money, fixture.money);
            assert_eq!(upgraded.coins, fixture.coins);
            assert_eq!(upgraded.pokedex, fixture.pokedex);
            assert_eq!(upgraded.storage, fixture.storage);
            assert_eq!(upgraded.bag, fixture.bag);
            assert_eq!(upgraded.flags, fixture.flags);
            assert_eq!(upgraded.scenes, fixture.scenes);
            assert!(!upgraded.map_block_overrides.contains_key(room));
            assert!(
                !upgraded
                    .script_runtime
                    .memory
                    .contains_key(CANOE_ACTIVE_MEMORY)
            );
            let resumed = RuntimeGameShell::resume_from_save(
                target_assets.clone(),
                target.clone(),
                &destination,
            )?;
            let state = resumed.session().state();
            assert_eq!(
                state.overworld.snapshot_identity(),
                Some((room, tile, facing, MovementMode::Normal))
            );
            if room == BASIN {
                let memory = &state.map_object_overrides[room];
                assert!(state.flags.is_event_flag_set(OUTLET)?);
                assert!(memory.shown_object_identifiers.contains(STRANDRAK));
                assert_eq!(state.map_block_overrides[room].get(&(10, 5)), Some(&18));
            }
            if room == "MnIronDrillCore" {
                let memory = &state.map_object_overrides[room];
                assert!(memory.shown_object_identifiers.contains("MN_NDRILL_FINN"));
                let finn = &memory.objects["MN_NDRILL_FINN"];
                assert_eq!((finn.x, finn.y), (8, 7));
            }
        }
        println!(
            "cave audit verified 19 room arrivals, canoe dismount, and exact outside save copy"
        );
        Ok(())
    })();
    std::fs::remove_dir_all(&root)?;
    result
}

#[test]
#[ignore = "requires CRYSTAL_JOURNEY_PARENT and CRYSTAL_JOURNEY_TARGET external archives"]
fn journey_preserves_cave_checkpoints_except_the_repaired_drill_room() -> Result<()> {
    let parent_path = PathBuf::from(std::env::var_os("CRYSTAL_JOURNEY_PARENT").context("parent")?);
    let target_path = PathBuf::from(std::env::var_os("CRYSTAL_JOURNEY_TARGET").context("target")?);
    let (parent_assets, parent) = load(&parent_path)?;
    let (_, target) = load(&target_path)?;
    let sources = crate::compatible_save_sources(&target)?;
    let inherited = crate::compatible_save_sources(&parent)?;
    let successors = if target
        .modpack()
        .id()
        .split('+')
        .any(|part| part == "northstar-fieldwork-v1")
    {
        2
    } else {
        0
    };
    let sources = &sources[successors..];
    assert_eq!(sources.len(), inherited.len() + 2);
    assert!(
        sources[..2]
            .iter()
            .any(|source| source.modpack_hash == parent.modpack().hash())
    );
    assert!(
        sources[2..]
            .iter()
            .zip(&inherited)
            .all(|(a, b)| a.modpack_id == b.modpack_id
                && a.modpack_hash == b.modpack_hash
                && a.content_hash == b.content_hash)
    );

    let root = std::env::temp_dir().join(format!(
        "northstar-journey-save-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos(),
    ));
    std::fs::create_dir(&root)?;
    let result = (|| -> Result<()> {
        let mut shell = RuntimeGameShell::new_game_at_runtime_tile(
            parent_assets,
            parent.clone(),
            parent.title_new_game_spawn_identifier()?,
            "MnStateFairgrounds",
            36,
            28,
        )?;
        let initial = root.join("initial.crystalsave");
        shell.save(&initial)?;
        let mut base = parent.load_save(&initial)?;
        base.script_runtime = Default::default();
        base.money = 2923;
        for (index, room) in [BASIN, "MnIronDrillCore"].into_iter().enumerate() {
            let fixture = checkpoint(&parent, base.clone(), room, MovementMode::Normal)?;
            let path = root.join(format!("source-{index}.crystalsave"));
            let destination = root.join(format!("target-{index}.crystalsave"));
            parent.save_game(&path, fixture.clone())?;
            let original_bytes = std::fs::read(&path)?;
            assert!(crate::prepare_runtime_save_slot(
                &target,
                &destination,
                |source| {
                    if source.modpack_hash == parent.modpack().hash() {
                        path.clone()
                    } else {
                        root.join("absent.crystalsave")
                    }
                }
            )?);
            assert_eq!(std::fs::read(&path)?, original_bytes);
            let upgraded = target.load_save(&destination)?;
            if room == BASIN {
                assert_eq!(upgraded, fixture);
                continue;
            }
            assert_eq!(upgraded.flags, fixture.flags);
            assert_eq!(upgraded.money, fixture.money);
            assert_eq!(
                upgraded.overworld.snapshot_identity(),
                Some((
                    room,
                    TilePosition::new(12, 25),
                    Direction::Up,
                    MovementMode::Normal,
                ))
            );
            let finn = &upgraded.map_object_overrides[room].objects["MN_NDRILL_FINN"];
            assert_eq!((finn.x, finn.y), (17, 9));
        }
        Ok(())
    })();
    std::fs::remove_dir_all(root)?;
    result
}

#[test]
#[ignore = "requires CRYSTAL_FIELDWORK_PARENT and CRYSTAL_FIELDWORK_TARGET external archives"]
fn fieldwork_preserves_idle_journey_checkpoints_and_inherited_sources() -> Result<()> {
    let parent_path =
        PathBuf::from(std::env::var_os("CRYSTAL_FIELDWORK_PARENT").context("parent")?);
    let target_path =
        PathBuf::from(std::env::var_os("CRYSTAL_FIELDWORK_TARGET").context("target")?);
    preserves_successor_checkpoints(&parent_path, &target_path)
}

#[test]
#[ignore = "requires CRYSTAL_ECHOES_PARENT and CRYSTAL_ECHOES_PACK external archives"]
fn echoes_preserves_fieldwork_checkpoints_and_inherited_sources() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_ECHOES_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_ECHOES_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

#[test]
#[ignore = "requires CRYSTAL_KEEPSAKES_PARENT and CRYSTAL_KEEPSAKES_PACK external archives"]
fn keepsakes_preserves_echoes_checkpoints_and_inherited_sources() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_KEEPSAKES_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_KEEPSAKES_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

#[test]
#[ignore = "requires CRYSTAL_MOTHLIGHT_PARENT and CRYSTAL_MOTHLIGHT_PACK external archives"]
fn mothlight_preserves_lodge_checkpoints_and_unclaimed_cafe_prize() -> Result<()> {
    let parent_path =
        PathBuf::from(std::env::var_os("CRYSTAL_MOTHLIGHT_PARENT").context("parent")?);
    let target_path = PathBuf::from(std::env::var_os("CRYSTAL_MOTHLIGHT_PACK").context("target")?);
    let (assets, parent) = load(&parent_path)?;
    let (_, target) = load(&target_path)?;
    let sources = crate::compatible_save_sources(&target)?;
    assert_eq!(
        sources.len(),
        crate::compatible_save_sources(&parent)?.len() + 2
    );
    let root = std::env::temp_dir().join(format!(
        "mothlight-save-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos(),
    ));
    std::fs::create_dir(&root)?;
    let result = (|| -> Result<()> {
        for (room, x, y) in [("MnMothlightLodge", 13, 28), ("MnMothlightLoft", 13, 8)] {
            let mut shell = RuntimeGameShell::new_game_at_runtime_tile(
                assets.clone(),
                parent.clone(),
                parent.title_new_game_spawn_identifier()?,
                room,
                x,
                y,
            )?;
            let initial = root.join(format!("{room}-initial.crystalsave"));
            shell.save(&initial)?;
            let mut state = parent.load_save(&initial)?;
            // The fixture represents an idle save between visits to the cook.
            state.script_runtime = Default::default();
            for flag in [
                "EVENT_MN_MOTHLIGHT_CAKE_FOUND",
                "EVENT_MN_MOTHLIGHT_CAFE_PRIZE_PENDING",
            ] {
                state.flags.set_event_flag(flag, true)?;
            }
            let source = root.join(format!("{room}-source.crystalsave"));
            let destination = root.join(format!("{room}-target.crystalsave"));
            parent.save_game(&source, state.clone())?;
            let original = std::fs::read(&source)?;
            ensure!(
                crate::prepare_runtime_save_slot(&target, &destination, |candidate| {
                    if candidate.modpack_hash == parent.modpack().hash() {
                        source.clone()
                    } else {
                        root.join("absent.crystalsave")
                    }
                })?,
                "missing {room} checkpoint"
            );
            ensure!(std::fs::read(&source)? == original, "source was changed");
            ensure!(
                target.load_save(&destination)? == state,
                "{room} checkpoint changed"
            );
        }
        Ok(())
    })();
    std::fs::remove_dir_all(root)?;
    result
}

#[test]
#[ignore = "requires CRYSTAL_GRANDSTAND_PARENT and CRYSTAL_GRANDSTAND_PACK external archives"]
fn grandstand_preserves_fair_stamps_keepsakes_checkpoints_and_inherited_sources() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_GRANDSTAND_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_GRANDSTAND_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

#[test]
#[ignore = "requires CRYSTAL_AFTERGLOW_PARENT and CRYSTAL_AFTERGLOW_PACK external archives"]
fn afterglow_preserves_grandstand_duet_stamps_and_inherited_sources() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_AFTERGLOW_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_AFTERGLOW_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

#[test]
#[ignore = "requires CRYSTAL_GYMS_PARENT and MN_GYM_TACTICS_PACK external archives"]
fn gym_spotlight_restores_all_eight_halls_and_rechecks_the_old_open_shoal() -> Result<()> {
    let old = PathBuf::from(std::env::var_os("CRYSTAL_GYMS_PARENT").context("Battles pack")?);
    let new = PathBuf::from(std::env::var_os("MN_GYM_TACTICS_PACK").context("Gym pack")?);
    preserves_gym_checkpoints(&old, &new)
}

#[test]
#[ignore = "requires CRYSTAL_CAST_PARENT and CRYSTAL_CAST_PACK external archives"]
fn northstar_cast_preserves_all_eight_gym_checkpoints() -> Result<()> {
    let old = PathBuf::from(std::env::var_os("CRYSTAL_CAST_PARENT").context("Gyms pack")?);
    let new = PathBuf::from(std::env::var_os("CRYSTAL_CAST_PACK").context("Cast pack")?);
    preserves_gym_checkpoints(&old, &new)
}

#[test]
#[ignore = "requires MN_MASTERS_PARENT and MN_MASTERS_PACK external archives"]
fn northstar_masters_preserves_all_eight_gym_checkpoints() -> Result<()> {
    let old = PathBuf::from(std::env::var_os("MN_MASTERS_PARENT").context("Gyms pack")?);
    let new = PathBuf::from(std::env::var_os("MN_MASTERS_PACK").context("Masters pack")?);
    preserves_gym_checkpoints(&old, &new)
}

#[test]
#[ignore = "requires MN_PUZZLE_GYMS_PARENT and MN_PUZZLE_GYMS_PACK external archives"]
fn puzzle_gyms_reenter_each_foyer_and_keep_wins() -> Result<()> {
    let old = PathBuf::from(std::env::var_os("MN_PUZZLE_GYMS_PARENT").context("Masters pack")?);
    let new = PathBuf::from(std::env::var_os("MN_PUZZLE_GYMS_PACK").context("Puzzle Gyms pack")?);
    preserves_gym_checkpoints(&old, &new)
}

#[test]
#[ignore = "requires CRYSTAL_REED_PARENT and CRYSTAL_REED_PACK external archives"]
fn northstar_reed_preserves_all_eight_gym_checkpoints() -> Result<()> {
    let old = PathBuf::from(std::env::var_os("CRYSTAL_REED_PARENT").context("Gyms pack")?);
    let new = PathBuf::from(std::env::var_os("CRYSTAL_REED_PACK").context("Reed pack")?);
    preserves_gym_checkpoints(&old, &new)
}

#[test]
#[ignore = "requires CRYSTAL_BOUNDARY_PARENT and CRYSTAL_BOUNDARY_PACK external archives"]
fn northstar_boundary_preserves_gyms_and_inherited_sources() -> Result<()> {
    let old = PathBuf::from(std::env::var_os("CRYSTAL_BOUNDARY_PARENT").context("Gyms pack")?);
    let new = PathBuf::from(std::env::var_os("CRYSTAL_BOUNDARY_PACK").context("Boundary pack")?);
    preserves_gym_checkpoints(&old, &new)
}

fn preserves_gym_checkpoints(old: &Path, new: &Path) -> Result<()> {
    let (assets, parent) = load(old)?;
    let (updated_assets, updated) = load(new)?;
    let approved = crate::compatible_save_sources(&updated)?;
    assert_eq!(
        approved.len(),
        crate::compatible_save_sources(&parent)?.len() + 2
    );
    let root = std::env::temp_dir().join(format!(
        "northstar-gym-save-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos(),
    ));
    std::fs::create_dir(&root)?;
    let result = (|| -> Result<()> {
        let mut shell = RuntimeGameShell::new_game_at_runtime_tile(
            assets,
            parent.clone(),
            parent.title_new_game_spawn_identifier()?,
            "MnBrainerdGym",
            8,
            4,
        )?;
        let initial = root.join("initial.crystalsave");
        shell.save(&initial)?;
        let mut base = parent.load_save(&initial)?;
        base.script_runtime = Default::default();
        for (slot, city) in [
            "Rochester",
            "Mankato",
            "Minneapolis",
            "StPaul",
            "StCloud",
            "Brainerd",
            "Bemidji",
            "Duluth",
        ]
        .into_iter()
        .enumerate()
        {
            let room = format!("Mn{city}Gym");
            let mut fixture = checkpoint(&parent, base.clone(), &room, MovementMode::Normal)?;
            let won = format!("EVENT_MN_GYM_{}_DEFEATED", slot + 1);
            if city == "Brainerd" {
                fixture
                    .flags
                    .set_event_flag("EVENT_MN_GYM_6_COURT_OPEN", true)?;
            } else {
                fixture.flags.set_event_flag(&won, true)?;
            }
            let path = root.join(format!("{city}.crystalsave"));
            let dest = root.join(format!("{city}-copy.crystalsave"));
            parent.save_game(&path, fixture.clone())?;
            let before = std::fs::read(&path)?;
            assert!(
                crate::prepare_runtime_save_slot(&updated, &dest, |source| {
                    if source.modpack_hash == parent.modpack().hash() {
                        path.clone()
                    } else {
                        root.join("absent.crystalsave")
                    }
                })?,
                "{city} checkpoint"
            );
            assert_eq!(before, std::fs::read(&path)?);
            if updated
                .modpack()
                .id()
                .split('+')
                .any(|part| part == "northstar-puzzle-gyms-v1")
            {
                let arrival = &updated.data().maps[&room].events.warps[2];
                fixture.overworld = OverworldMemory::Active {
                    map_name: room.clone(),
                    tile: TilePosition::new(i16::try_from(arrival.x)?, i16::try_from(arrival.y)?),
                    facing: Direction::Down,
                    mode: MovementMode::Normal,
                };
                fixture.map_block_overrides.remove(&room);
                fixture.map_object_overrides.remove(&room);
            }
            assert_eq!(updated.load_save(&dest)?, fixture);
            let resumed =
                RuntimeGameShell::resume_from_save(updated_assets.clone(), updated.clone(), &dest)?;
            let state = resumed.session().state();
            assert_eq!(state.overworld, fixture.overworld);
            if city == "Brainerd" {
                assert!(!state.flags.is_event_flag_set("EVENT_MN_GYM_6_COURT_OPEN")?);
            } else {
                assert!(state.flags.is_event_flag_set(&won)?);
                let map = &updated.data().maps[&room];
                let check = map
                    .script_flag_commands
                    .iter()
                    .find(|f| {
                        // Puzzle switches also check the badge, then branch
                        // to a trial lamp. Only the crest lights on victory.
                        f.flag_id == won
                            && f.source_script.starts_with(&format!("{room}Signal"))
                            && map.scripts[&f.source_script][1]["args"][0]
                                == format!("{}Lit", f.source_script)
                    })
                    .context("badge callback")?;
                let crest = map
                    .script_block_changes
                    .iter()
                    .find(|b| b.source_script == format!("{}Lit", check.source_script))
                    .context("victory crest")?;
                assert_eq!(
                    state.map_block_overrides[&room].get(&(crest.x / 2, crest.y / 2)),
                    Some(&crest.block_id),
                    "{room}"
                );
            }
        }
        Ok(())
    })();
    std::fs::remove_dir_all(root)?;
    result
}

#[test]
#[ignore = "requires CRYSTAL_BATTLES_PARENT and CRYSTAL_BATTLES_PACK external archives"]
fn battles_preserves_keepsakes_checkpoints_and_inherited_sources() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_BATTLES_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_BATTLES_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

#[test]
#[ignore = "requires CRYSTAL_LAKELIGHT_PARENT and CRYSTAL_LAKELIGHT_PACK archives"]
fn lakelight_preserves_learned_moves_spent_pp_and_prior_checkpoints() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_LAKELIGHT_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_LAKELIGHT_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

#[test]
#[ignore = "requires CRYSTAL_TRAINERS_PARENT and CRYSTAL_TRAINERS_PACK external archives"]
fn trainers_preserves_keepsakes_checkpoints_and_inherited_sources() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_TRAINERS_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_TRAINERS_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

#[test]
#[ignore = "requires CRYSTAL_DIALOGUE_PARENT and CRYSTAL_DIALOGUE_PACK external archives"]
fn dialogue_preserves_keepsakes_checkpoints_and_inherited_sources() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_DIALOGUE_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_DIALOGUE_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

#[test]
#[ignore = "requires CRYSTAL_ROLL_CALL_PARENT and CRYSTAL_ROLL_CALL_PACK external archives"]
fn roll_call_preserves_battles_checkpoints_and_inherited_sources() -> Result<()> {
    let parent = PathBuf::from(std::env::var_os("CRYSTAL_ROLL_CALL_PARENT").context("parent")?);
    let target = PathBuf::from(std::env::var_os("CRYSTAL_ROLL_CALL_PACK").context("target")?);
    preserves_successor_checkpoints(&parent, &target)
}

fn preserves_successor_checkpoints(
    parent_path: &std::path::Path,
    target_path: &std::path::Path,
) -> Result<()> {
    const BARN: &str = "EVENT_MN_FAIR_BARN_STAMP";
    const DAIRY: &str = "EVENT_MN_FAIR_DAIRY_STAMP";
    const MIDWAY: &str = "EVENT_MN_FAIR_MIDWAY_STAMP";

    let (parent_assets, parent) = load(parent_path)?;
    let (target_assets, target) = load(target_path)?;
    let sources = crate::compatible_save_sources(&target)?;
    let inherited = crate::compatible_save_sources(&parent)?;
    assert_eq!(sources.len(), inherited.len() + 2);
    let identity = parent.modpack();
    assert!(
        sources[..2]
            .iter()
            .any(|source| source.modpack_hash == identity.hash())
    );
    assert!(
        sources[2..]
            .iter()
            .zip(&inherited)
            .all(|(a, b)| a.modpack_id == b.modpack_id
                && a.modpack_hash == b.modpack_hash
                && a.content_hash == b.content_hash)
    );

    let root = std::env::temp_dir().join(format!(
        "northstar-fieldwork-save-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos(),
    ));
    std::fs::create_dir(&root)?;
    let result = (|| -> Result<()> {
        let mut shell = RuntimeGameShell::new_game_at_runtime_tile(
            parent_assets,
            parent.clone(),
            parent.title_new_game_spawn_identifier()?,
            "MnStateFairgrounds",
            36,
            28,
        )?;
        let initial = root.join("initial.crystalsave");
        shell.save(&initial)?;
        let mut base = parent.load_save(&initial)?;
        base.script_runtime = Default::default();
        base.money = 605;
        let lakelight = target.modpack().id().contains("+northstar-lakelight-v1");
        let battles = lakelight || target.modpack().id().contains("+northstar-battles-v1");
        if battles {
            for (index, species) in ["HISSIP", "CROSSPOUT", "CONTRAKETT"].iter().enumerate() {
                let mut member = parent
                    .data()
                    .create_pokemon(
                        species,
                        50,
                        crystal_core::models::Dv::from_non_hp(9, 10, 10, 10),
                    )
                    .context("parent turtle")?;
                member.moves[0].current_pp -= 1;
                base.storage.party.pokemon[index] = Some(member);
            }
            if lakelight {
                let mut member = parent.data().create_pokemon(
                    "REVERLOON",
                    44,
                    crystal_core::models::Dv::default(),
                )?;
                member.moves[0].current_pp -= 1;
                assert!(member.moves.iter().all(|m| m.name != "LOON_ECHO"));
                assert!(
                    crystal_core::systems::move_reminder::relearnable_moves(
                        &target.data().learnsets,
                        &member,
                    )?
                    .iter()
                    .any(|id| id == "LOON_ECHO")
                );
                base.storage.party.pokemon[3] = Some(member);
            }
            base.sync_party_from_storage();
        }
        let rooms = [
            "MnIronDrillCore",
            "MnStCloudGym",
            "MnStCloudStation",
            "MnStateFairgrounds",
        ];
        for (index, room) in rooms.into_iter().enumerate() {
            let mut fixture = if room == "MnStateFairgrounds" {
                // Keep the original position and the player's partially stamped card.
                let mut fair = base.clone();
                fair.flags.set_event_flag(BARN, true)?;
                fair.flags.set_event_flag(DAIRY, true)?;
                if identity
                    .id()
                    .split('+')
                    .any(|part| part == "northstar-grandstand-v1")
                {
                    for flag in [
                        "EVENT_MN_FAIR_FIDDLE",
                        "EVENT_MN_FAIR_CHORUS",
                        "EVENT_MN_FAIR_DUET",
                        "EVENT_MN_FAIR_ENCORE",
                    ] {
                        fair.flags.set_event_flag(flag, true)?;
                    }
                }
                fair
            } else {
                checkpoint(&parent, base.clone(), room, MovementMode::Normal)?
            };
            let catwalk = [(2, 3), (3, 3), (4, 3), (5, 3)];
            if room == "MnStCloudGym" {
                // The previous edition could save all four gates closed after Saven.
                fixture
                    .flags
                    .set_event_flag("EVENT_MN_GYM_5_DEFEATED", true)?;
                fixture
                    .map_block_overrides
                    .entry(room.into())
                    .or_default()
                    .extend(catwalk.map(|tile| (tile, 5)));
            }
            let path = root.join(format!("source-{index}.crystalsave"));
            let destination = root.join(format!("target-{index}.crystalsave"));
            parent.save_game(&path, fixture.clone())?;
            let original = std::fs::read(&path)?;
            assert!(
                crate::prepare_runtime_save_slot(&target, &destination, |source| {
                    if source.modpack_hash == identity.hash() {
                        path.clone()
                    } else {
                        root.join("absent.crystalsave")
                    }
                })?,
                "failed to preserve the {room} checkpoint"
            );
            assert_eq!(std::fs::read(&path)?, original);
            if battles {
                let already_migrated = identity
                    .id()
                    .split('+')
                    .any(|part| part == "northstar-battles-v1");
                for member in fixture.storage.party.pokemon.iter_mut().flatten().take(3) {
                    // Direct Battles checkpoints already have the new typing.
                    // A later story update must leave their party unchanged.
                    if already_migrated {
                        assert_eq!(member.species.type2, "WATER");
                    } else {
                        assert_ne!(member.species.type2, "WATER");
                        member.species.type2 = "WATER".into();
                    }
                }
            }
            assert_eq!(target.load_save(&destination)?, fixture);
            if matches!(room, "MnStCloudGym" | "MnStateFairgrounds") {
                let shell = RuntimeGameShell::resume_from_save(
                    target_assets.clone(),
                    target.clone(),
                    &destination,
                )?;
                let resumed = shell.session().state();
                assert_eq!(resumed.overworld, fixture.overworld);
                if room == "MnStateFairgrounds" {
                    assert!(resumed.flags.is_event_flag_set(BARN)?);
                    assert!(resumed.flags.is_event_flag_set(DAIRY)?);
                    assert!(!resumed.flags.is_event_flag_set(MIDWAY)?);
                } else {
                    for tile in catwalk {
                        assert_eq!(resumed.map_block_overrides[room].get(&tile), Some(&15));
                    }
                }
            }
        }
        Ok(())
    })();
    std::fs::remove_dir_all(root)?;
    result
}
