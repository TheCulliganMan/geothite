//! Standard and hosted checkpoint compatibility across Wilds and its successors.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use crystal_assets::{AssetRoot, northstar_friend};
use crystal_core::save::{self, SaveModpackIdentity, write_save_game_for_modpack};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::systems::field_moves::{CANOE_ACTIVE_MEMORY, CANOE_ITEM};
use crystal_core::world::collision;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::MovementMode;
use crystal_core::world::session;
use crystal_runtime::{CrystalRuntime, RuntimeGameShell};

fn load(variable: &str) -> Result<(AssetRoot, CrystalRuntime)> {
    let path = PathBuf::from(env::var_os(variable).with_context(|| format!("missing {variable}"))?);
    let assets = AssetRoot::new(path.parent().context("pack directory")?);
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(path)?;
    let runtime = CrystalRuntime::from_loaded_compiled_pack(&assets, loaded)?;
    Ok((assets, runtime))
}

struct TemporarySlots(PathBuf);

impl Drop for TemporarySlots {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "requires matching CRYSTAL_HARBOR_PARENT and CRYSTAL_HARBOR_TARGET archives"]
fn harbor_copies_the_exact_wilds_checkpoint_once() -> Result<()> {
    check_wilds_copy(
        "CRYSTAL_HARBOR_PARENT",
        "CRYSTAL_HARBOR_TARGET",
        "+northstar-harbor-v1",
    )
}

#[test]
#[ignore = "requires matching CRYSTAL_ICE_OUT_PARENT and CRYSTAL_ICE_OUT_TARGET archives"]
fn ice_out_copies_the_exact_wilds_checkpoint_once() -> Result<()> {
    check_wilds_copy(
        "CRYSTAL_ICE_OUT_PARENT",
        "CRYSTAL_ICE_OUT_TARGET",
        "+northstar-ice-out-v1",
    )
}

#[test]
#[ignore = "requires matching CRYSTAL_HALLS_PARENT and CRYSTAL_HALLS_TARGET archives"]
fn halls_reenter_the_eight_gyms_and_preserve_other_checkpoints() -> Result<()> {
    let (_, parent) = load("CRYSTAL_HALLS_PARENT")?;
    let (_, target) = load("CRYSTAL_HALLS_TARGET")?;
    check_sources(&parent, &target)?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let slots =
        TemporarySlots(env::temp_dir().join(format!("halls-{}-{nonce}", std::process::id())));
    fs::create_dir(&slots.0)?;
    let gyms: Vec<_> = parent
        .data()
        .maps
        .keys()
        .map(String::as_str)
        .filter(|name| name.starts_with("Mn") && name.ends_with("Gym"))
        .collect();
    assert_eq!(gyms.len(), 8);
    const OUTSIDE: &str = "MnRochesterPokecenter1F";
    let dry = gyms
        .iter()
        .copied()
        .chain([OUTSIDE])
        .map(|name| (name, false));
    for (name, afloat) in dry.chain([("MnBrainerdGym", true)]) {
        let start = if name == OUTSIDE {
            TilePosition::new(4, 6)
        } else {
            // Each old lobby has a clear walking square east of the entrance.
            let door = &parent.data().maps[name].events.warps[2];
            TilePosition::new(i16::try_from(door.x)? + 1, i16::try_from(door.y)?)
        };
        let (mut fixture, _) = parent.data().start_overworld_session_at_runtime_tile(
            name,
            start,
            &parent.audio().music_ids(),
        )?;
        fixture.script_runtime = Default::default();
        if afloat {
            // The old south pool has a legal mid-paddle checkpoint.
            let OverworldMemory::Active { tile, mode, .. } = &mut fixture.overworld else {
                anyhow::bail!("missing Brainerd overworld");
            };
            *tile = TilePosition::new(11, 9);
            *mode = MovementMode::Surf;
            assert!(
                fixture
                    .bag
                    .add_item(parent.data().item(CANOE_ITEM)?, 1)
                    .map_err(anyhow::Error::msg)?
            );
            fixture
                .script_runtime
                .memory
                .insert(CANOE_ACTIVE_MEMORY.into(), "1".into());
        }
        fixture
            .flags
            .set_event_flag("EVENT_MN_GYM_1_DEFEATED", true)?;
        fixture
            .flags
            .set_event_flag("EVENT_MN_GYM_3_V2_WEST_FEED_ON", true)?;
        // Old block IDs are local to the original tileset. Even a save made
        // outside the gyms must forget those drawings and keep the cave's.
        for map in gyms.iter().copied().chain(["MnIronDrillCore"]) {
            fixture
                .map_block_overrides
                .entry(map.into())
                .or_default()
                .insert((0, 0), parent.data().maps[map].blocks[0]);
        }
        let slot = if afloat { "canoe" } else { name };
        let previous = slots.0.join(format!("{slot}.crystalsave"));
        let destination = slots.0.join(format!("{slot}-copy.crystalsave"));
        parent.save_game(&previous, fixture)?;
        let before = fs::read(&previous)?;
        let mut expected = parent.load_save(&previous)?;
        if name != OUTSIDE {
            let door = &target.data().maps[name].events.warps[2];
            assert_eq!(door.index, 3);
            let OverworldMemory::Active {
                tile, facing, mode, ..
            } = &mut expected.overworld
            else {
                anyhow::bail!("missing overworld for {name}");
            };
            *tile = TilePosition::new(i16::try_from(door.x)?, i16::try_from(door.y)?);
            *facing = Direction::Down;
            if afloat {
                assert_eq!(*mode, MovementMode::Surf);
                *mode = MovementMode::Normal;
                expected.script_runtime.memory.remove(CANOE_ACTIVE_MEMORY);
            }
            assert!(expected.map_object_overrides.contains_key(name));
        }
        for gym in &gyms {
            expected.map_block_overrides.remove(*gym);
            expected.map_object_overrides.remove(*gym);
        }
        assert!(
            crystal_runtime::prepare_runtime_save_slot(&target, &destination, |source| {
                assert_eq!(source.modpack_hash, parent.modpack().hash());
                previous.clone()
            })?,
            "{slot}"
        );
        assert_eq!(target.load_save(&destination)?, expected, "{slot}");
        assert_eq!(fs::read(&previous)?, before);
    }
    Ok(())
}

#[test]
#[ignore = "requires matching CRYSTAL_NIGHTFALL_PARENT and CRYSTAL_NIGHTFALL_TARGET archives"]
fn nightfall_preserves_the_voices_checkpoint_and_resumes_in_the_lodge() -> Result<()> {
    let (_, parent) = load("CRYSTAL_NIGHTFALL_PARENT")?;
    let (assets, target) = load("CRYSTAL_NIGHTFALL_TARGET")?;
    check_lodge_checkpoint(&parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_OVERTURE_PARENT and CRYSTAL_OVERTURE_TARGET archives"]
fn overture_preserves_the_halls_checkpoint_with_pending_audio() -> Result<()> {
    let (_, parent) = load("CRYSTAL_OVERTURE_PARENT")?;
    let (assets, target) = load("CRYSTAL_OVERTURE_TARGET")?;
    let id = target.modpack().id();
    let standard = id
        .strip_suffix("+realtime-clock+player-customization")
        .unwrap_or(id);
    assert!(standard.ends_with("+northstar-halls-v1+northstar-overture-v1"));
    check_lodge_checkpoint(&parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_ENCORE_PARENT and CRYSTAL_ENCORE_TARGET archives"]
fn encore_preserves_the_overture_checkpoint_with_pending_audio() -> Result<()> {
    let (_, parent) = load("CRYSTAL_ENCORE_PARENT")?;
    let (assets, target) = load("CRYSTAL_ENCORE_TARGET")?;
    let id = target.modpack().id();
    let standard = id
        .strip_suffix("+realtime-clock+player-customization")
        .unwrap_or(id);
    assert!(standard.ends_with("+northstar-overture-v1+northstar-encore-v1"));
    check_lodge_checkpoint(&parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_CRESCENDO_PARENT and CRYSTAL_CRESCENDO_TARGET archives"]
fn crescendo_preserves_the_encore_checkpoint_with_pending_audio() -> Result<()> {
    let (_, parent) = load("CRYSTAL_CRESCENDO_PARENT")?;
    let (assets, target) = load("CRYSTAL_CRESCENDO_TARGET")?;
    let id = target.modpack().id();
    let standard = id
        .strip_suffix("+realtime-clock+player-customization")
        .unwrap_or(id);
    assert!(standard.ends_with("+northstar-encore-v1+northstar-crescendo-v1"));
    check_lodge_checkpoint(&parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_FINALE_PARENT and CRYSTAL_FINALE_TARGET archives"]
fn finale_preserves_the_crescendo_checkpoint_with_pending_audio() -> Result<()> {
    let (_, parent) = load("CRYSTAL_FINALE_PARENT")?;
    let (assets, target) = load("CRYSTAL_FINALE_TARGET")?;
    let id = target.modpack().id();
    let standard = id
        .strip_suffix("+realtime-clock+player-customization")
        .unwrap_or(id);
    assert!(standard.ends_with("+northstar-crescendo-v1+northstar-finale-v1"));
    check_lodge_checkpoint(&parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_CADENCE_PARENT and CRYSTAL_CADENCE_TARGET archives"]
fn cadence_preserves_the_finale_checkpoint_with_pending_audio() -> Result<()> {
    let (_, parent) = load("CRYSTAL_CADENCE_PARENT")?;
    let (assets, target) = load("CRYSTAL_CADENCE_TARGET")?;
    let id = target.modpack().id();
    let standard = id
        .strip_suffix("+realtime-clock+player-customization")
        .unwrap_or(id);
    assert!(standard.ends_with("+northstar-finale-v1+northstar-cadence-v1"));
    check_lodge_checkpoint(&parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_CRESCENDO_TARGET and CRYSTAL_CADENCE_TARGET archives"]
fn cadence_preserves_the_crescendo_checkpoint_with_pending_audio() -> Result<()> {
    check_skipped_score_releases("CRYSTAL_CRESCENDO_TARGET", 1)
}

#[test]
#[ignore = "requires matching CRYSTAL_ENCORE_TARGET and CRYSTAL_CADENCE_TARGET archives"]
fn cadence_preserves_the_encore_checkpoint_with_pending_audio() -> Result<()> {
    check_skipped_score_releases("CRYSTAL_ENCORE_TARGET", 2)
}

#[test]
#[ignore = "requires matching CRYSTAL_DAYBREAK_PARENT and CRYSTAL_DAYBREAK_TARGET archives"]
fn daybreak_resumes_screen_door_morning_at_home_with_pending_audio() -> Result<()> {
    let (_, parent) = load("CRYSTAL_DAYBREAK_PARENT")?;
    let (assets, target) = load("CRYSTAL_DAYBREAK_TARGET")?;
    let id = target.modpack().id();
    let standard = id
        .strip_suffix("+realtime-clock+player-customization")
        .unwrap_or(id);
    assert!(standard.ends_with("+northstar-cadence-v1+northstar-daybreak-v1"));
    check_sources(&parent, &target)?;
    let home = "MnWinonaHome1F";
    let theme = "MUSIC_MN_SCREEN_DOOR";
    assert_eq!(parent.data().map_music(home)?, Some(theme));
    resume_music_checkpoint(
        &parent,
        assets,
        target,
        home,
        TilePosition::new(6, 5),
        theme,
    )
}

#[test]
#[ignore = "requires matching CRYSTAL_POLISH_TARGET and CRYSTAL_LAKECOUNTRY_PACK archives"]
fn lakecountry_imports_polish_party_without_reteaching_moves() -> Result<()> {
    lakecountry_checkpoint("CRYSTAL_POLISH_TARGET", 43, "BANK_SHOT")
}

#[test]
#[ignore = "requires matching CRYSTAL_LAKECOUNTRY_V1 and CRYSTAL_LAKECOUNTRY_PACK archives"]
fn lakecountry_keeps_first_edition_moves_and_spent_pp() -> Result<()> {
    lakecountry_checkpoint("CRYSTAL_LAKECOUNTRY_V1", 46, "ICE_ROAD")
}

fn lakecountry_checkpoint(source: &str, level: u8, learned: &str) -> Result<()> {
    let (_, parent) = load(source)?;
    let (assets, target) = load("CRYSTAL_LAKECOUNTRY_PACK")?;
    check_sources(&parent, &target)?;
    let mut state = desktop_checkpoint(&parent)?;
    let mut partner = parent
        .data()
        .create_pokemon("GOALOSSUS", level, Default::default())?;
    let old_move = partner
        .moves
        .iter_mut()
        .find(|slot| slot.name == learned)
        .context("missing prior lesson")?;
    old_move.current_pp -= 1;
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    let resumed =
        copy_music_checkpoint(&parent, assets, target, state, "MUSIC_MN_SCREEN_DOOR", None)?;
    check_desktop_resume(&resumed);
    Ok(())
}

#[test]
#[ignore = "requires matching NORTHSTAR_PREVIOUS_PACK and CRYSTAL_POLISH_TARGET archives"]
fn desktop_update_imports_previous_checkpoint() -> Result<()> {
    let (_, parent) = load("NORTHSTAR_PREVIOUS_PACK")?;
    let (assets, target) = load("CRYSTAL_POLISH_TARGET")?;
    let suffix = "+realtime-clock+player-customization";
    let id = parent.modpack().id();
    let standard = id.strip_suffix(suffix).unwrap_or(id);
    let hosted = standard != id;
    anyhow::ensure!(standard.ends_with("+northstar-shores-v1"), "unexpected prior campaign");
    let edition = if hosted { suffix } else { "" };
    assert_eq!(
        target.modpack().id(),
        format!("{standard}+northstar-mille-lacs-basin-v1{edition}")
    );
    // The target's validated schema 41 pins both exact parent hashes.
    check_sources(&parent, &target)?;

    let state = desktop_checkpoint(&parent)?;
    let fixtures = env::var_os("NORTHSTAR_UPGRADE_FIXTURES").map(PathBuf::from);
    let resumed = copy_music_checkpoint(
        &parent,
        assets,
        target,
        state,
        "MUSIC_MN_SCREEN_DOOR",
        fixtures,
    )?;
    check_desktop_resume(&resumed);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET and a fresh NORTHSTAR_UPGRADE_FIXTURES directory"]
fn desktop_code_update_keeps_the_existing_slot() -> Result<()> {
    let (assets, runtime) = load("CRYSTAL_POLISH_TARGET")?;
    let directory = PathBuf::from(
        env::var_os("NORTHSTAR_UPGRADE_FIXTURES").context("missing NORTHSTAR_UPGRADE_FIXTURES")?,
    );
    fs::create_dir(&directory)?;
    let slot = directory.join("current.crystalsave");
    runtime.save_game(&slot, desktop_checkpoint(&runtime)?)?;
    let checkpoint = fs::read(&slot)?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &runtime,
        &slot,
        |_| { panic!("a code-only update must use the existing slot") }
    )?);
    let resumed = RuntimeGameShell::resume_from_save(assets, runtime, &slot)?;
    check_desktop_resume(&resumed);
    assert_eq!(fs::read(&slot)?, checkpoint);
    assert_eq!(fs::read(save::save_backup_path(&slot))?, checkpoint);
    Ok(())
}

fn desktop_checkpoint(parent: &CrystalRuntime) -> Result<GameState> {
    // Keep the completed Gear callback and an earned badge with a real party.
    let (mut state, _) = parent.data().start_overworld_session_at_runtime_tile(
        "MnWinonaHome1F",
        TilePosition::new(6, 5),
        &parent.audio().music_ids(),
    )?;
    state.money = 605;
    for flag in [
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_WINONA_CYNDAQUIL",
        "EVENT_MN_GYM_1_DEFEATED",
    ] {
        state.flags.set_event_flag(flag, true)?;
    }
    state.badges.johto[0] = true;
    state.flags.set_engine_flag(
        crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[0],
        true,
    )?;
    let partner = parent
        .data()
        .create_pokemon("POUCHID", 12, Default::default())?;
    assert!(state.storage.party.add_pokemon(partner));
    state.sync_party_from_storage();
    Ok(state)
}

fn check_desktop_resume(resumed: &RuntimeGameShell) {
    let room = resumed.session().overworld();
    assert_eq!(room.map.name, "MnWinonaHome1F");
    assert_eq!(room.player.tile, TilePosition::new(6, 5));
    assert_eq!(resumed.session().state().money, 605);
    assert!(resumed.session().state().badges.johto[0]);
}

#[test]
#[ignore = "requires matching CRYSTAL_CURRENT_TARGET and CRYSTAL_BEACON_TARGET archives"]
fn beacon_preserves_current_checkpoints_and_pending_music() -> Result<()> {
    let (_, parent) = load("CRYSTAL_CURRENT_TARGET")?;
    let (assets, target) = load("CRYSTAL_BEACON_TARGET")?;
    let sources = crystal_runtime::compatible_save_sources(&target)?;
    assert_eq!(sources[12].modpack_hash, parent.modpack().hash());
    resume_lodge_checkpoint(&parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_V1 and CRYSTAL_BEACON_TARGET archives"]
fn beacon_prefers_original_beacon_checkpoints_over_returning_current() -> Result<()> {
    let (_, parent) = load("CRYSTAL_BEACON_V1")?;
    let (assets, target) = load("CRYSTAL_BEACON_TARGET")?;
    let sources = crystal_runtime::compatible_save_sources(&target)?;
    assert_eq!(sources[10].modpack_hash, parent.modpack().hash());
    resume_lodge_checkpoint(&parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_V2 and CRYSTAL_BEACON_TARGET archives"]
fn beacon_preserves_the_v2_international_falls_road_checkpoint() -> Result<()> {
    let (_, parent) = load("CRYSTAL_BEACON_V2")?;
    let (assets, target) = load("CRYSTAL_BEACON_TARGET")?;
    let sources = crystal_runtime::compatible_save_sources(&target)?;
    assert_eq!(sources[8].modpack_hash, parent.modpack().hash());
    let map = "MnInternationalFalls";
    let tile = TilePosition::new(20, 19);
    let old = &parent.data().maps[map];
    let index = usize::try_from(tile.y / 2)? * usize::from(old.attributes.width)
        + usize::try_from(tile.x / 2)?;
    assert_ne!(old.blocks[index], target.data().maps[map].blocks[index]);
    resume_music_checkpoint(&parent, assets, target, map, tile, "MUSIC_MN_RIVER_LIGHTS")
}

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_V3 and CRYSTAL_BEACON_TARGET archives"]
fn beacon_keeps_the_v3_ice_workshop_open_on_continue() -> Result<()> {
    let (_, parent) = load("CRYSTAL_BEACON_V3")?;
    let (assets, target) = load("CRYSTAL_BEACON_TARGET")?;
    let sources = crystal_runtime::compatible_save_sources(&target)?;
    assert_eq!(sources[6].modpack_hash, parent.modpack().hash());
    resume_open_workshop(parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_V4 and CRYSTAL_BEACON_TARGET archives"]
fn beacon_keeps_the_v4_ice_workshop_open_on_continue() -> Result<()> {
    let (_, parent) = load("CRYSTAL_BEACON_V4")?;
    let (assets, target) = load("CRYSTAL_BEACON_TARGET")?;
    let sources = crystal_runtime::compatible_save_sources(&target)?;
    assert_eq!(sources[4].modpack_hash, parent.modpack().hash());
    resume_open_workshop(parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_V5 and CRYSTAL_BEACON_TARGET archives"]
fn beacon_keeps_the_v5_ice_workshop_open_on_continue() -> Result<()> {
    let (_, parent) = load("CRYSTAL_BEACON_V5")?;
    let (assets, target) = load("CRYSTAL_BEACON_TARGET")?;
    let sources = crystal_runtime::compatible_save_sources(&target)?;
    assert_eq!(sources[2].modpack_hash, parent.modpack().hash());
    resume_open_workshop(parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_V6 and CRYSTAL_BEACON_TARGET archives"]
fn beacon_prefers_v6_and_preserves_pending_audio_in_the_workshop() -> Result<()> {
    let (_, parent) = load("CRYSTAL_BEACON_V6")?;
    let (assets, target) = load("CRYSTAL_BEACON_TARGET")?;
    check_sources(&parent, &target)?;
    resume_open_workshop(parent, assets, target)
}

#[test]
#[ignore = "requires matching CRYSTAL_BEACON_TARGET and CRYSTAL_POLISH_TARGET archives"]
fn polish_keeps_beacon_fieldwork_shutters_and_audio() -> Result<()> {
    let (_, parent) = load("CRYSTAL_BEACON_TARGET")?;
    let (assets, target) = load("CRYSTAL_POLISH_TARGET")?;
    check_sources(&parent, &target)?;
    resume_open_workshop(parent, assets, target)
}

fn resume_open_workshop(
    parent: CrystalRuntime,
    assets: AssetRoot,
    target: CrystalRuntime,
) -> Result<()> {
    let map = "MnIceMaintenance";
    let tile = TilePosition::new(13, 7);
    let (mut state, mut room) = parent.data().start_overworld_session_at_runtime_tile(
        map,
        tile,
        &parent.audio().music_ids(),
    )?;
    for flag in [
        "EVENT_MN_ICE_HQ_CARD_RECEIVED",
        "EVENT_MN_ICE_HQ_DOOR_WORKSHOP",
    ] {
        state.flags.set_event_flag(flag, true)?;
    }
    assert!(
        state
            .bag
            .add_item(parent.data().item("CARD_KEY")?, 1)
            .map_err(anyhow::Error::msg)?
    );
    // Save the actual open shutter after the tile callback finishes.
    parent
        .data()
        .apply_map_setup_callbacks(&mut state, &mut room, map, "MAPSETUP_CONTINUE")?;
    assert_eq!(state.map_block_overrides[map][&(7, 3)], 7);
    state.script_runtime.control_events.clear();
    let resumed = copy_music_checkpoint(
        &parent,
        assets,
        target,
        state,
        "MUSIC_MN_COLD_STORAGE",
        None,
    )?;
    let room = resumed.session().overworld();
    assert_eq!(room.map.name, map);
    assert_eq!(room.player.tile, tile);
    let shutter =
        collision::sample_collision(&room.map, &room.tileset, tile.moved(Direction::Right))
            .context("workshop threshold")?;
    assert_eq!(shutter.permission, collision::permissions::FLOOR);
    Ok(())
}

#[test]
#[ignore = "requires matching CRYSTAL_CURRENT_PARENT and CRYSTAL_CURRENT_TARGET archives"]
fn current_preserves_daybreak_progress_and_avoids_new_visitors() -> Result<()> {
    let (_, parent) = load("CRYSTAL_CURRENT_PARENT")?;
    let (assets, target) = load("CRYSTAL_CURRENT_TARGET")?;
    check_sources(&parent, &target)?;
    check_open_delivery(&parent, &target)?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let slots =
        TemporarySlots(env::temp_dir().join(format!("current-{}-{nonce}", std::process::id())));
    fs::create_dir(&slots.0)?;
    for (map, x, y, flag, occupied) in [
        ("MnMankato", 13, 14, None, true),
        ("MnMankato", 13, 14, Some("EVENT_MN_GYM_4_DEFEATED"), false),
        ("MnMilleLacs", 21, 22, None, true),
        ("MnEly", 23, 17, Some("EVENT_MN_LEAGUE_CHAMPION"), true),
        ("MnEly", 23, 17, Some("EVENT_MN_SURVEY_RESTORED"), false),
    ] {
        let before_tile = TilePosition::new(x, y);
        let previous = slots.0.join(format!("{map}-{occupied}-parent.crystalsave"));
        let destination = slots.0.join(format!("{map}-{occupied}.crystalsave"));
        let (mut state, _) = parent.data().start_overworld_session_at_runtime_tile(
            map,
            before_tile,
            &parent.audio().music_ids(),
        )?;
        state.script_runtime = Default::default();
        if let Some(flag) = flag {
            state.flags.set_event_flag(flag, true)?;
        }
        let flags = state.flags.clone();
        parent.save_game(&previous, state)?;
        let bytes = fs::read(&previous)?;
        assert!(crystal_runtime::prepare_runtime_save_slot(
            &target,
            &destination,
            |source| {
                if source.modpack_hash == parent.modpack().hash() {
                    previous.clone()
                } else {
                    slots.0.join("absent")
                }
            }
        )?);
        let saved = target.load_save(&destination)?;
        let (name, tile, _, _) = saved.overworld.snapshot_identity().context("overworld")?;
        assert_eq!(name, map);
        assert_eq!(
            tile.x.abs_diff(x) + tile.y.abs_diff(y),
            u16::from(occupied),
            "{map}"
        );
        assert_eq!(saved.flags, flags);
        assert_eq!(fs::read(previous)?, bytes);
    }
    resume_music_checkpoint(
        &parent,
        assets,
        target,
        "MnWinonaHome1F",
        TilePosition::new(6, 5),
        "MUSIC_MN_SCREEN_DOOR",
    )
}

fn check_skipped_score_releases(parent_var: &str, skipped: usize) -> Result<()> {
    let (_, parent) = load(parent_var)?;
    let (assets, target) = load("CRYSTAL_CADENCE_TARGET")?;
    let sources = crystal_runtime::compatible_save_sources(&target)?;
    // Check both slots for each newer score before moving to an older edition.
    let hosted = target
        .modpack()
        .id()
        .ends_with("+realtime-clock+player-customization");
    let mut expected = [
        northstar_friend::FINALE,
        northstar_friend::CRESCENDO,
        northstar_friend::ENCORE,
    ];
    if hosted {
        for pair in &mut expected {
            pair.reverse();
        }
    }
    for (index, (archive, content)) in expected.into_iter().flatten().enumerate() {
        assert_eq!(sources[index].modpack_hash, archive);
        assert_eq!(sources[index].content_hash, content);
    }
    assert_eq!(sources[2 * skipped].modpack_hash, parent.modpack().hash());
    resume_lodge_checkpoint(&parent, assets, target)
}

fn check_lodge_checkpoint(
    parent: &CrystalRuntime,
    assets: AssetRoot,
    target: CrystalRuntime,
) -> Result<()> {
    check_sources(parent, &target)?;
    resume_lodge_checkpoint(parent, assets, target)
}

fn resume_lodge_checkpoint(
    parent: &CrystalRuntime,
    assets: AssetRoot,
    target: CrystalRuntime,
) -> Result<()> {
    resume_music_checkpoint(
        parent,
        assets,
        target,
        "MnMothlightLodge",
        TilePosition::new(13, 28),
        "MUSIC_MN_MOTHLIGHT_LODGE",
    )
}

fn resume_music_checkpoint(
    parent: &CrystalRuntime,
    assets: AssetRoot,
    target: CrystalRuntime,
    map: &str,
    tile: TilePosition,
    music: &str,
) -> Result<()> {
    assert_eq!(target.data().map_music(map)?, Some(music));
    for name in parent
        .data()
        .maps
        .keys()
        .filter(|name| name.as_str() != map)
    {
        assert_eq!(
            target.data().map_music(name)?,
            parent.data().map_music(name)?,
            "{name}"
        );
    }

    let (mut state, _) = parent.data().start_overworld_session_at_runtime_tile(
        map,
        tile,
        &parent.audio().music_ids(),
    )?;
    assert_eq!(
        state.script_runtime.current_music.as_deref(),
        parent.data().map_music(map)?
    );
    if let Some(version) = parent.modpack().id().split('+').find(|&id| {
        matches!(
            id,
            northstar_friend::BEACON_V1 | northstar_friend::BEACON_V2
        )
    }) {
        // Start with an idle checkpoint after the town's Fly callback.
        if version == northstar_friend::BEACON_V2 {
            state.script_runtime.control_events.clear();
            state
                .script_runtime
                .named_buffers
                .insert("VAR_MN_PARTNER_CELL".into(), "FIREFLY".into());
        }
        // An original Beacon save can have earned credits without nicknames.
        for flag in [
            "EVENT_MN_PARTNER_CELL",
            "EVENT_MN_PARTNER_ROPE",
            "EVENT_MN_FAIR_GAME_PENDING",
            "EVENT_MN_FAIR_BARN_STAMP",
            "EVENT_MN_FAIR_MIDWAY_STAMP",
        ] {
            state.flags.set_event_flag(flag, true)?;
        }
    }
    copy_music_checkpoint(parent, assets, target, state, music, None)?;
    Ok(())
}

fn copy_music_checkpoint(
    parent: &CrystalRuntime,
    assets: AssetRoot,
    target: CrystalRuntime,
    mut state: GameState,
    music: &str,
    fixtures: Option<PathBuf>,
) -> Result<RuntimeGameShell> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = env::temp_dir().join(format!("music-{}-{nonce}", std::process::id()));
    fs::create_dir(&root)?;
    let slots = TemporarySlots(root);
    let previous = slots.0.join("parent.crystalsave");
    let destination = slots.0.join("target.crystalsave");
    state.script_runtime.waiting_for_sound_effect = true;
    parent.save_game(&previous, state)?;
    let before = fs::read(&previous)?;
    let expected = parent.load_save(&previous)?;
    assert!(expected.script_runtime.waiting_for_sound_effect);
    let imported = crystal_runtime::read_runtime_save_import(&target, &before)?;
    assert_eq!(imported, expected);
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |source| {
            if source.modpack_hash == parent.modpack().hash() {
                previous.clone()
            } else {
                slots.0.join(format!("{}.crystalsave", source.modpack_hash))
            }
        }
    )?);
    assert_eq!(target.load_save(&destination)?, expected);
    let current = fs::read(&destination)?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |_| panic!("the existing slot takes precedence")
    )?);
    assert_eq!(fs::read(&destination)?, current);
    let resumed = RuntimeGameShell::resume_from_save(assets, target, &destination)?;
    assert_eq!(resumed.current_music_id(), Some(music));
    assert_eq!(fs::read(&previous)?, before);
    assert_eq!(fs::read(save::save_backup_path(&previous))?, before);
    assert_eq!(fs::read(save::save_backup_path(&destination))?, current);
    if let Some(directory) = fixtures {
        // Installer smokes seed only the source. The relaunched desktop client
        // must produce the verified target bytes itself in the real new slot.
        fs::create_dir(&directory)?;
        fs::write(directory.join("previous.crystalsave"), before)?;
        fs::write(directory.join("current.crystalsave"), current)?;
    }
    Ok(resumed)
}

#[test]
#[ignore = "requires matching CRYSTAL_FIELD_NOTES_PARENT and CRYSTAL_FIELD_NOTES_PACK archives"]
fn field_notes_preserves_tamaracks_open_delivery() -> Result<()> {
    let (_, parent) = load("CRYSTAL_FIELD_NOTES_PARENT")?;
    let (_, target) = load("CRYSTAL_FIELD_NOTES_PACK")?;
    check_sources(&parent, &target)?;
    check_open_delivery(&parent, &target)
}

#[test]
#[ignore = "requires matching CRYSTAL_ICE_OUT_PARENT (Wilds) and CRYSTAL_FIELD_NOTES_PACK"]
fn field_notes_can_resume_wilds_during_the_delivery() -> Result<()> {
    let (_, parent) = load("CRYSTAL_ICE_OUT_PARENT")?;
    let (_, target) = load("CRYSTAL_FIELD_NOTES_PACK")?;
    check_open_delivery(&parent, &target)
}

fn check_open_delivery(parent: &CrystalRuntime, target: &CrystalRuntime) -> Result<()> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let slots =
        TemporarySlots(env::temp_dir().join(format!("field-notes-{}-{nonce}", std::process::id())));
    fs::create_dir(&slots.0)?;
    let previous = slots.0.join("first-light.crystalsave");
    let destination = slots.0.join("new.crystalsave");
    let (mut state, _) = parent.data().start_overworld_session_at_runtime_tile(
        "MnWinonaFieldStation",
        TilePosition::new(4, 2),
        &parent.audio().music_ids(),
    )?;
    state.script_runtime = Default::default();
    for event in [
        "EVENT_MN_HOME_INTRO",
        "EVENT_MN_TAMARACK_INTRO",
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_R01_PARCEL_RECEIVED",
    ] {
        state.flags.set_event_flag(event, true)?;
    }
    state.money = 729;
    let flags = state.flags.clone();
    parent.save_game(&previous, state)?;
    let before = fs::read(&previous)?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        target,
        &destination,
        |source| {
            if source.modpack_hash == parent.modpack().hash() {
                previous.clone()
            } else {
                slots.0.join("absent")
            }
        }
    )?);
    let resumed = target.load_save(&destination)?;
    assert_eq!(resumed.flags, flags);
    assert_eq!(resumed.money, 729);
    assert_eq!(fs::read(previous)?, before);
    Ok(())
}

#[test]
#[ignore = "requires matching CRYSTAL_ICE_OUT_PARENT (Wilds) and CRYSTAL_FIRST_LIGHT_TARGET"]
fn first_light_can_resume_wilds_without_an_intermediate_save() -> Result<()> {
    let (_, parent) = load("CRYSTAL_ICE_OUT_PARENT")?;
    let (assets, target) = load("CRYSTAL_FIRST_LIGHT_TARGET")?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let slots =
        TemporarySlots(env::temp_dir().join(format!("wilds-skip-{}-{nonce}", std::process::id())));
    fs::create_dir(&slots.0)?;
    let previous = slots.0.join("wilds.crystalsave");
    let destination = slots.0.join("new.crystalsave");
    let (mut state, _) = parent.data().start_overworld_session_at_runtime_tile(
        "MnR01C00R00",
        TilePosition::new(0, 24),
        &parent.audio().music_ids(),
    )?;
    state.money = 729;
    parent.save_game(&previous, state)?;
    let before = fs::read(&previous)?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |source| {
            if source.modpack_hash == parent.modpack().hash() {
                previous.clone()
            } else {
                slots.0.join("absent")
            }
        }
    )?);
    assert_eq!(target.load_save(&destination)?.money, 729);
    let resumed = RuntimeGameShell::resume_from_save(assets, target, &destination)?;
    assert_eq!(resumed.current_music_id(), Some("MUSIC_MN_KITE_STRING"));
    assert_eq!(fs::read(previous)?, before);
    Ok(())
}

#[test]
#[ignore = "requires matching CRYSTAL_LAKELIGHT_PARENT and CRYSTAL_FRIEND_TARGET archives"]
fn friend_preserves_live_lakelight_lessons_and_rejects_mixed_identities() -> Result<()> {
    check_lakelight_copy("CRYSTAL_FRIEND_TARGET", northstar_friend::MANIFEST)
}

#[test]
#[ignore = "requires matching CRYSTAL_LAKELIGHT_PARENT and CRYSTAL_FIRST_LIGHT_TARGET from Friend v02"]
fn first_light_preserves_live_lakelight_without_an_intermediate_friend_save() -> Result<()> {
    check_lakelight_copy("CRYSTAL_FIRST_LIGHT_TARGET", "northstar-first-light-v1")
}

fn check_lakelight_copy(target_variable: &str, manifest: &str) -> Result<()> {
    let (_, parent) = load("CRYSTAL_LAKELIGHT_PARENT")?;
    let (_, target) = load(target_variable)?;
    let suffix = "+realtime-clock+player-customization";
    let id = target.modpack().id();
    let base = id.strip_suffix(suffix).unwrap_or(id);
    assert_eq!(base.rsplit('+').next(), Some(manifest));
    assert_eq!(
        parent.modpack().id().ends_with(suffix),
        id.ends_with(suffix)
    );
    let hosted = usize::from(id.ends_with(suffix));
    let approved = crystal_runtime::compatible_save_sources(&target)?;
    let approved = if manifest == "northstar-first-light-v1" {
        // A save for the soundtrack's own Friend parent still wins. No such
        // save exists in this fixture, so try live Lakelight next.
        let (friend, inherited) = approved.split_at(2);
        for (index, source) in friend.iter().enumerate() {
            let (archive, content) = northstar_friend::FRIEND_V02[hosted ^ index];
            assert_eq!(source.modpack_hash, archive);
            assert_eq!(source.content_hash, content);
        }
        inherited
    } else {
        &approved[..]
    };
    assert_eq!(approved[0].modpack_id, parent.modpack().id());
    assert_eq!(approved[0].modpack_hash, parent.modpack().hash());
    assert_eq!(
        approved[0].content_hash,
        parent.pack_identity().content_hash
    );
    for (index, candidate) in approved[..2].iter().enumerate() {
        let (archive, content) = northstar_friend::LAKELIGHT[hosted ^ index];
        assert_eq!(candidate.modpack_hash, archive);
        assert_eq!(candidate.content_hash, content);
        assert!(
            candidate
                .modpack_id
                .contains("+northstar-harbor-v1+northstar-lakelight-v1")
        );
    }
    for (id, definition) in &parent.data().moves {
        assert_eq!(target.data().moves.get(id), Some(definition), "{id}");
    }

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = env::temp_dir().join(format!("lakelight-save-{}-{nonce}", std::process::id()));
    fs::create_dir(&root)?;
    let slots = TemporarySlots(root);
    let previous = slots.0.join("live.crystalsave");
    let destination = slots.0.join("target.crystalsave");
    let (mut fixture, _) = parent.data().start_overworld_session_at_runtime_tile(
        "MnRochesterPokecenter1F",
        TilePosition::new(4, 6),
        &parent.audio().music_ids(),
    )?;
    fixture.script_runtime = Default::default();
    fixture
        .flags
        .set_event_flag("EVENT_MN_WINONA_TOTODILE", true)?;
    fixture
        .flags
        .set_event_flag("EVENT_MN_STARTER_RECEIVED", true)?;
    let mut partner = parent
        .data()
        .create_pokemon("RIVETQUEEN", 38, Default::default())?;
    let attack = partner
        .moves
        .iter_mut()
        .find(|m| m.name == "HIVE_RIVET")
        .context("live signature move")?;
    attack.current_pp -= 3;
    assert!(fixture.storage.party.add_pokemon(partner));
    let turtle = parent
        .data()
        .create_pokemon("CROSSPOUT", 25, Default::default())?;
    assert_eq!(turtle.species.type2, "WATER");
    assert!(fixture.storage.party.add_pokemon(turtle));
    fixture.sync_party_from_storage();
    parent.save_game(&previous, fixture)?;
    let before = fs::read(&previous)?;
    let expected = parent.load_save(&previous)?;
    assert!(target.load_save(&previous).is_err());

    // An otherwise valid save carrying one field from the other edition is
    // never a valid checkpoint for either exact release.
    let other = &approved[1];
    let mixed = SaveModpackIdentity::new(parent.modpack().id(), &other.modpack_hash)?;
    let other_id = SaveModpackIdentity::new(&other.modpack_id, parent.modpack().hash())?;
    for (filename, identity, content) in [
        ("wrong-id", &other_id, &approved[0].content_hash),
        ("wrong-archive", &mixed, &approved[0].content_hash),
        ("wrong-content", parent.modpack(), &other.content_hash),
    ] {
        let invalid = slots.0.join(filename).with_extension("crystalsave");
        write_save_game_for_modpack(&invalid, expected.clone(), identity, content)?;
        assert!(!crystal_runtime::prepare_runtime_save_slot(
            &target,
            &destination,
            |_| invalid.clone()
        )?);
        assert!(!destination.exists());
    }
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |source| {
            if source.modpack_id == parent.modpack().id() {
                previous.clone()
            } else {
                slots.0.join("absent.crystalsave")
            }
        }
    )?);
    assert_eq!(target.load_save(&destination)?, expected);
    assert_eq!(fs::read(&previous)?, before);
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |_| { panic!("an existing {manifest} save must take precedence") }
    )?);
    Ok(())
}

#[test]
#[ignore = "requires matching CRYSTAL_FRIEND_PARENT and CRYSTAL_FRIEND_TARGET archives"]
fn friend_preserves_ice_out_starter_choice_and_earned_badges() -> Result<()> {
    let (_, parent) = load("CRYSTAL_FRIEND_PARENT")?;
    let (_, target) = load("CRYSTAL_FRIEND_TARGET")?;
    assert!(
        parent
            .modpack()
            .id()
            .split('+')
            .any(|id| id == "northstar-ice-out-v1")
    );
    assert!(
        target
            .modpack()
            .id()
            .split('+')
            .any(|id| id == northstar_friend::MANIFEST)
    );
    check_sources(&parent, &target)?;

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = env::temp_dir().join(format!("friend-save-{}-{nonce}", std::process::id()));
    fs::create_dir(&root)?;
    let slots = TemporarySlots(root);
    let previous = slots.0.join("ice-out.crystalsave");
    let destination = slots.0.join("friend.crystalsave");
    let (mut fixture, _) = parent.data().start_overworld_session_at_runtime_tile(
        "MnRochesterPokecenter1F",
        TilePosition::new(4, 6),
        &parent.audio().music_ids(),
    )?;
    fixture.script_runtime = Default::default();
    fixture.money = 605;
    for event in [
        "EVENT_MN_STARTER_RECEIVED",
        "EVENT_MN_WINONA_CYNDAQUIL",
        "EVENT_MN_DELIVERED_ROCHESTER_PARCEL",
        "EVENT_MN_GYM_1_DEFEATED",
    ] {
        fixture.flags.set_event_flag(event, true)?;
    }
    fixture.badges.johto[0] = true;
    fixture.flags.set_engine_flag(
        crystal_core::systems::script_flags::BADGE_ENGINE_FLAGS[0],
        true,
    )?;
    // The lead is a different partner. Original choice must survive independently.
    let partner = parent
        .data()
        .create_pokemon("POUCHID", 12, Default::default())?;
    assert!(fixture.storage.party.add_pokemon(partner));
    fixture.sync_party_from_storage();
    parent.save_game(&previous, fixture)?;
    let before = fs::read(&previous)?;
    let expected = parent.load_save(&previous)?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |source| {
            if source.modpack_hash == parent.modpack().hash() {
                previous.clone()
            } else {
                slots.0.join("absent.crystalsave")
            }
        }
    )?);
    assert_eq!(target.load_save(&destination)?, expected);
    assert_eq!(fs::read(&previous)?, before);

    // A player could previously save on Josie's exact Route 1 tile. Continue
    // must leave the player beside her and keep her later bluff visit hidden.
    let map = "MnR01C00R00";
    let first = northstar_friend::STOPS[0].actor;
    let actor = target
        .data()
        .map_module(map)?
        .objects
        .iter()
        .find(|actor| actor.object_identifier.as_deref() == Some(first))
        .context("Josie's Route 1 introduction")?;
    let at = session::object_tile_position_checked(actor).context("Josie's tile")?;
    let (mut route, _) = parent.data().start_overworld_session_at_runtime_tile(
        map,
        at,
        &parent.audio().music_ids(),
    )?;
    route.script_runtime = Default::default();
    route.flags = expected.flags;
    route.badges = expected.badges;
    route.storage = expected.storage;
    route.sync_party_from_storage();
    let previous = slots.0.join("route.crystalsave");
    let destination = slots.0.join("continue.crystalsave");
    parent.save_game(&previous, route)?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |_| previous.clone()
    )?);
    let migrated = target.load_save(&destination)?;
    let (_, room) = target
        .data()
        .resume_overworld_session_from_state(migrated, &target.audio().music_ids())?;
    assert_eq!(
        at.x.abs_diff(room.player.tile.x) + at.y.abs_diff(room.player.tile.y),
        1
    );
    assert_eq!(
        room.visible_object_at_checked(at)?
            .and_then(|(_, actor)| actor.object_identifier.as_deref()),
        Some(first)
    );
    assert!(
        room.hidden_object_identifiers
            .contains(northstar_friend::STOPS[2].actor)
    );
    Ok(())
}

#[test]
#[ignore = "requires matching CRYSTAL_FRIEND_PARENT, CRYSTAL_FIRST_LIGHT_PARENT and CRYSTAL_FIRST_LIGHT_TARGET archives"]
fn first_light_preserves_friend_and_inherits_josie_reconciliation() -> Result<()> {
    let (_, ice_out) = load("CRYSTAL_FRIEND_PARENT")?;
    let (_, friend) = load("CRYSTAL_FIRST_LIGHT_PARENT")?;
    let (_, target) = load("CRYSTAL_FIRST_LIGHT_TARGET")?;
    assert!(
        target
            .modpack()
            .id()
            .split('+')
            .any(|id| id == "northstar-first-light-v1")
    );
    check_sources(&friend, &target)?;

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = env::temp_dir().join(format!("first-light-{}-{nonce}", std::process::id()));
    fs::create_dir(&root)?;
    let slots = TemporarySlots(root);
    let previous = slots.0.join("ice-out.crystalsave");
    let parent = slots.0.join("friend.crystalsave");
    let inherited = slots.0.join("inherited.crystalsave");
    let destination = slots.0.join("first-light.crystalsave");

    // Skipping the Friend release must still move a player standing on
    // Josie's tile exactly as continuing into Friend would have done.
    let map = "MnR01C00R00";
    let actor = friend
        .data()
        .map_module(map)?
        .objects
        .iter()
        .find(|actor| actor.object_identifier.as_deref() == Some(northstar_friend::STOPS[0].actor))
        .context("Josie's Route 1 introduction")?;
    let at = session::object_tile_position_checked(actor).context("Josie's tile")?;
    let (mut route, _) = ice_out.data().start_overworld_session_at_runtime_tile(
        map,
        at,
        &ice_out.audio().music_ids(),
    )?;
    route.script_runtime = Default::default();
    ice_out.save_game(&previous, route)?;
    let original = fs::read(&previous)?;
    for (runtime, path) in [(&friend, &parent), (&target, &inherited)] {
        assert!(crystal_runtime::prepare_runtime_save_slot(
            runtime,
            path,
            |source| {
                if source.modpack_hash == ice_out.modpack().hash() {
                    previous.clone()
                } else {
                    slots.0.join("absent.crystalsave")
                }
            }
        )?);
    }
    let mut migrated = friend.load_save(&parent)?;
    assert_eq!(target.load_save(&inherited)?, migrated);
    let (_, tile, _, _) = migrated
        .overworld
        .snapshot_identity()
        .context("route position")?;
    assert_eq!(at.x.abs_diff(tile.x) + at.y.abs_diff(tile.y), 1);
    assert_eq!(fs::read(&previous)?, original);

    // Continuing from Friend must retain the already reconciled actor state,
    // including an in-flight sound wait that older story upgrades reject.
    migrated.money = 605;
    migrated.script_runtime.waiting_for_sound_effect = true;
    friend.save_game(&parent, migrated)?;
    let expected = friend.load_save(&parent)?;
    let before = fs::read(&parent)?;
    let backup = crystal_core::save::save_backup_path(&parent);
    let previous_backup = fs::read(&backup)?;
    let approved = crystal_runtime::compatible_save_sources(&target)?;
    let mixed = slots.0.join("mixed.crystalsave");
    write_save_game_for_modpack(
        &mixed,
        expected.clone(),
        friend.modpack(),
        &approved[1].content_hash,
    )?;
    assert!(!crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |_| mixed.clone()
    )?);
    assert!(!destination.exists());
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |source| {
            assert_eq!(source.modpack_hash, friend.modpack().hash());
            parent.clone()
        }
    )?);
    assert_eq!(target.load_save(&destination)?, expected);
    assert_eq!(fs::read(&parent)?, before);
    assert_eq!(fs::read(&backup)?, previous_backup);
    let mut updated = expected;
    updated.money += 1;
    target.save_game(&destination, updated.clone())?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |_| { panic!("an existing First Light save must take precedence") }
    )?);
    assert_eq!(target.load_save(&destination)?, updated);
    Ok(())
}

fn check_sources(parent: &CrystalRuntime, target: &CrystalRuntime) -> Result<()> {
    let suffix = "+realtime-clock+player-customization";
    let id = parent.modpack().id();
    let counterpart = id
        .strip_suffix(suffix)
        .map_or_else(|| format!("{id}{suffix}"), str::to_owned);
    let inherited = crystal_runtime::compatible_save_sources(parent)?;
    let approved = crystal_runtime::compatible_save_sources(target)?;
    let target_id = target.modpack().id();
    let base = target_id.strip_suffix(suffix).unwrap_or(target_id);
    let target_marker = base.rsplit('+').next();
    let parent_marker = id.strip_suffix(suffix).unwrap_or(id).rsplit('+').next();
    // A closer sibling takes precedence over Ice-Out or Polish respectively.
    let approved = if (target_marker == Some(northstar_friend::MANIFEST)
        && target.data().moves.contains_key("HIVE_RIVET"))
        || (target_marker == Some(northstar_friend::LAKECOUNTRY)
            && parent_marker == Some(northstar_friend::POLISH))
    {
        &approved[2..]
    } else {
        &approved[..]
    };
    assert_eq!(approved.len(), inherited.len() + 2);
    let source = &approved[0];
    assert_eq!(source.modpack_id, id);
    assert_eq!(source.modpack_hash, parent.modpack().hash());
    assert_eq!(source.content_hash, parent.pack_identity().content_hash);
    assert_eq!(approved[1].modpack_id, counterpart);
    assert_ne!(approved[1].modpack_hash, source.modpack_hash);
    assert_ne!(approved[1].content_hash, source.content_hash);
    for (actual, expected) in approved[2..].iter().zip(&inherited) {
        assert_eq!(actual.modpack_id, expected.modpack_id);
        assert_eq!(actual.modpack_hash, expected.modpack_hash);
        assert_eq!(actual.content_hash, expected.content_hash);
    }
    Ok(())
}

fn check_wilds_copy(parent_var: &str, target_var: &str, marker: &str) -> Result<()> {
    let (_, parent) = load(parent_var)?;
    let (assets, target) = load(target_var)?;
    let suffix = "+realtime-clock+player-customization";
    let id = parent.modpack().id();
    let raw = id.strip_suffix(suffix).unwrap_or(id);
    assert!(raw.ends_with("+northstar-mothlight-v1"));
    let edition = if raw == id { "" } else { suffix };
    assert_eq!(target.modpack().id(), format!("{raw}{marker}{edition}"));
    assert_ne!(parent.modpack().hash(), target.modpack().hash());
    assert_ne!(
        parent.pack_identity().content_hash,
        target.pack_identity().content_hash
    );
    assert_eq!(target.title_music_id()?, "MUSIC_MN_HEADWATERS");
    assert_eq!(
        target.data().map_music("MnGrandMarais")?,
        Some("MUSIC_MN_ARTIST_POINT")
    );

    check_sources(&parent, &target)?;

    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = env::temp_dir().join(format!("wilds{marker}-{}-{nonce}", std::process::id()));
    fs::create_dir(&root)?;
    let slots = TemporarySlots(root);
    let previous = slots.0.join("wilds.crystalsave");
    let destination = slots.0.join("target.crystalsave");
    let (mut fixture, _) = parent.data().start_overworld_session_at_runtime_tile(
        "MnR01C00R00",
        TilePosition::new(0, 24),
        &parent.audio().music_ids(),
    )?;
    fixture.money = 605;
    // An audio update must keep an outstanding sound wait and its original cue.
    fixture.script_runtime.waiting_for_sound_effect = true;
    assert_eq!(
        fixture.script_runtime.current_music.as_deref(),
        Some("MUSIC_ROUTE_29")
    );
    parent.save_game(&previous, fixture)?;
    let before = fs::read(&previous)?;
    let expected = parent.load_save(&previous)?;
    assert!(expected.script_runtime.waiting_for_sound_effect);
    assert!(target.load_save(&previous).is_err());
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |candidate| {
            assert_eq!(candidate.modpack_hash, parent.modpack().hash());
            previous.clone()
        }
    )?);
    let mut migrated = target.load_save(&destination)?;
    assert!(migrated == expected, "migration changed the saved state");
    assert!(parent.load_save(&destination).is_err());

    migrated.money += 1;
    target.save_game(&destination, migrated)?;
    let updated = fs::read(&destination)?;
    assert!(crystal_runtime::prepare_runtime_save_slot(
        &target,
        &destination,
        |_| { panic!("an existing {marker} save must take precedence") }
    )?);
    assert_eq!(target.load_save(&destination)?.money, expected.money + 1);
    // Continue resolves the new map theme without rewriting the old save or taking input.
    let resumed = RuntimeGameShell::resume_from_save(assets, target, &destination)?;
    assert_eq!(resumed.current_music_id(), Some("MUSIC_MN_KITE_STRING"));
    assert_eq!(fs::read(&destination)?, updated);
    assert_eq!(fs::read(&previous)?, before);
    Ok(())
}

#[test]
#[ignore = "requires a verified Headwaters parent and Shores candidate"]
fn continue_from_former_exhibit_aisles() -> Result<()> {
    use crystal_core::input::GameButton;
    let (_, old) = load("NORTHSTAR_PREVIOUS_PACK")?;
    let (root, new) = load("CRYSTAL_POLISH_TARGET")?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = TemporarySlots(env::temp_dir().join(format!("aisles-{nonce}")));
    fs::create_dir(&dir.0)?;
    for (room, start) in [("MnMinneapolisGrainExchange", 12), ("MnMinneapolisFoundryMuseum", 10)] {
        for x in start..=start + 1 {
            for (y, landing) in [(1, 2), (6, 5), (7, 8), (2, 2)] {
                let (mut prior, _) = old.data().start_overworld_session_at_runtime_tile(
                    room, TilePosition::new(2, 2), &old.audio().music_ids(),
                )?;
                let crystal_core::state::OverworldMemory::Active { tile, .. } = &mut prior.overworld else {
                    anyhow::bail!("no active hall");
                };
                *tile = TilePosition::new(x, y);
                let source = dir.0.join(format!("{room}-{x}-{y}.crystalsave"));
                save::write_save_game_for_modpack(&source, prior, old.modpack(), &old.pack_identity().content_hash)?;
                let original = fs::read(&source)?;
                let state = crystal_runtime::read_runtime_save_import(&new, &original)?;
                let mut session = new.resume_overworld_session(&root, state)?;
                let at = TilePosition::new(x, landing);
                assert_eq!(session.overworld().player.tile, at);
                let direction = if landing == 5 { GameButton::Up } else { GameButton::Down };
                for _ in 0..12 {
                    session.apply_buttons(&new, &root, [direction])?;
                    if session.overworld().player.tile != at {
                        break;
                    }
                }
                assert_ne!(session.overworld().player.tile, at);
                assert_eq!(fs::read(source)?, original);
            }
        }
    }
    Ok(())
}

// The visible shell consumes completed map callbacks before Save becomes
// available. These low-level fixtures start directly on the prior map.
fn finish_flypoint_callback(state: &mut GameState, map: &str) {
    let queue = &mut state.script_runtime.control_events;
    if let [event] = queue.as_slice() {
        if event.source_script == format!("{map}UnlockFlypoint")
            && event.kind == crystal_core::state::ScriptControlRuntimeKind::End
        {
            queue.pop();
        }
    }
    assert!(queue.is_empty(), "unsettled callback on {map}: {queue:?}");
}

#[test]
#[ignore = "requires the current open-roads pack via CRYSTAL_CURRENT_TARGET"]
fn continue_on_either_side_of_the_retired_fair_crossing() -> Result<()> {
    use crystal_core::input::GameButton::{Down, Left, Right, Up};
    use crystal_core::systems::fair_food::FAIR_MAP;
    use crystal_core::systems::map_context;

    const ROAD: &str = "MnR05C00R02";
    const CITY: &str = "MnStPaul";
    const STAMP: &str = "EVENT_MN_FAIR_BARN_STAMP";
    let (root, runtime) = load("CRYSTAL_CURRENT_TARGET")?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let slots = TemporarySlots(env::temp_dir().join(format!("fair-crossing-{nonce}")));
    fs::create_dir(&slots.0)?;
    let music = runtime.audio().music_ids();
    // Former boundary, last closed square, retained path, both lanes of
    // Gate 5, and the three indoor returns using the original warp numbers.
    for (map, x, y, resume_x, button, destination, next) in [
        (ROAD, 0, 8, 18, Right, ROAD, (19, 8)),
        (ROAD, 0, 9, 18, Right, ROAD, (19, 9)),
        (ROAD, 15, 8, 18, Right, ROAD, (19, 8)),
        (ROAD, 15, 9, 18, Right, ROAD, (19, 9)),
        (ROAD, 16, 8, 16, Right, ROAD, (17, 8)),
        (ROAD, 17, 9, 17, Right, ROAD, (18, 9)),
        (FAIR_MAP, 95, 64, 93, Left, FAIR_MAP, (92, 64)),
        (FAIR_MAP, 95, 65, 93, Left, FAIR_MAP, (92, 65)),
        (FAIR_MAP, 94, 64, 93, Left, FAIR_MAP, (92, 64)),
        (FAIR_MAP, 94, 65, 93, Left, FAIR_MAP, (92, 65)),
        (FAIR_MAP, 93, 64, 93, Left, FAIR_MAP, (92, 64)),
        (CITY, 28, 2, 28, Up, FAIR_MAP, (92, 69)),
        (CITY, 29, 2, 29, Up, FAIR_MAP, (93, 69)),
        (FAIR_MAP, 92, 69, 92, Down, CITY, (28, 2)),
        (FAIR_MAP, 93, 69, 93, Down, CITY, (29, 2)),
        ("MnFairGrandstand", 5, 13, 5, Down, FAIR_MAP, (11, 18)),
        ("MnFairGrandstand", 6, 13, 6, Down, FAIR_MAP, (11, 18)),
        ("MnFairBarn", 3, 7, 3, Down, FAIR_MAP, (7, 52)),
        ("MnFairBarn", 4, 7, 4, Down, FAIR_MAP, (7, 52)),
        ("MnFairDairy", 2, 7, 2, Down, FAIR_MAP, (75, 52)),
        ("MnFairDairy", 4, 7, 4, Down, FAIR_MAP, (75, 52)),
    ] {
        let landing = TilePosition::new(resume_x, y);
        let (mut state, mut world) = runtime
            .data()
            .start_overworld_session_at_runtime_tile(map, landing, &music)?;
        finish_flypoint_callback(&mut state, map);
        state.flags.set_event_flag(STAMP, true)?;
        // Recreate the saved viewport at the old tile, including offscreen
        // actors. The external pack and save identity have not changed.
        world.player.tile = TilePosition::new(x, y);
        let facing = if map == ROAD { Direction::Left } else { Direction::Right };
        world.player.facing = facing;
        if x != resume_x {
            let from = if map == ROAD { x + 1 } else { x - 1 };
            world.player_last_runtime_tile = Some(TilePosition::new(from, y));
            world.last_step_direction = Some(facing);
        }
        world.sync_event_flag_memory(&state.flags);
        world.begin_map_object_setup();
        world.finish_map_object_setup()?;
        map_context::sync_state_object_overrides(&mut state, &world)?;
        let path = slots.0.join(format!("{map}-{x}-{y}.crystalsave"));
        write_save_game_for_modpack(
            &path,
            state,
            runtime.modpack(),
            &runtime.pack_identity().content_hash,
        )?;
        let bytes = fs::read(&path)?;
        let saved = runtime.load_save(&path)?;
        let imported = crystal_runtime::read_runtime_save_import(&runtime, &bytes)?;
        assert_eq!(imported.overworld, saved.overworld);
        assert_eq!(
            saved.overworld.snapshot_identity(),
            Some((map, landing, facing, world.player.mode))
        );
        let roster = &saved.map_object_overrides[map].object_structs;
        assert_eq!(roster.player_last_tile, None);
        assert_eq!(roster.last_step_direction, None);
        let mut session = runtime.resume_overworld_session(&root, saved)?;
        assert_eq!(session.overworld().player.tile, landing);
        for _ in 0..12 {
            session.apply_buttons(&runtime, &root, [button])?;
            if session.overworld().player.tile != landing {
                break;
            }
        }
        assert_eq!(session.overworld().map.name, destination, "{map} at {x},{y}");
        assert_eq!(session.overworld().player.tile, TilePosition::new(next.0, next.1));
        assert!(session.state().flags.is_event_flag_set(STAMP)?);
        assert_eq!(fs::read(&path)?, bytes);
    }
    Ok(())
}

#[test]
#[ignore = "requires the current hosted pack via CRYSTAL_CURRENT_TARGET"]
fn continue_from_itasca_bypass_and_gatehouse() -> Result<()> {
    use crystal_core::input::GameButton;
    use crystal_core::systems::map_context;

    const LAKE: &str = "MnLakeItasca";
    const ROAD: &str = "MnR14C00R00";
    const GATE: &str = "MnItascaGatehouse";
    const READING: &str = "EVENT_MN_HEADWATERS_READING";
    let path = PathBuf::from(env::var_os("CRYSTAL_CURRENT_TARGET").context("hosted pack")?);
    let root = AssetRoot::new(path.parent().context("pack directory")?);
    let loaded = crystal_assets::read_loaded_verified_compiled_game_pack(path)?;
    let old = loaded.pack().data();
    let music = old.audio_ids().into_iter().map(str::to_owned).collect();
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let slots = TemporarySlots(env::temp_dir().join(format!("itasca-{nonce}")));
    fs::create_dir(&slots.0)?;

    // Take snapshots from the original external maps before the client
    // closes the bypass. No player slot or alternate archive is needed.
    let mut fixtures = Vec::new();
    for (map, x, y, blocked) in [
        (LAKE, 47, 20, true),
        (LAKE, 47, 21, true),
        (ROAD, 0, 38, true),
        (ROAD, 0, 39, true),
        (LAKE, 18, 14, true), // new cove
        (LAKE, 19, 22, false), // gauge
        (LAKE, 22, 25, false), // bridge deck
        (LAKE, 23, 25, false), // canoe under the bridge
        (LAKE, 42, 24, false), // Fly and upper return
        (LAKE, 42, 25, false),
        (ROAD, 5, 42, false),
        (ROAD, 5, 43, false),
        (GATE, 0, 4, false),
        (GATE, 0, 5, false),
        (GATE, 9, 4, false),
        (GATE, 9, 5, false),
    ] {
        let origin = TilePosition::new(x, y);
        let (mut state, mut world) =
            old.start_overworld_session_at_runtime_tile(map, origin, &music)?;
        finish_flypoint_callback(&mut state, map);
        state.flags.set_event_flag(READING, y % 2 == 1)?;
        if (map, x, y) == (LAKE, 23, 25) {
            world.player.mode = MovementMode::Surf;
            assert!(state.bag.add_item(old.item(CANOE_ITEM)?, 1).map_err(anyhow::Error::msg)?);
            state.script_runtime.memory.insert(CANOE_ACTIVE_MEMORY.into(), "1".into());
        } else if blocked && y % 2 == 1 {
            world.player.mode = MovementMode::Bike;
        }
        world.player.facing = if x == 0 {
            Direction::Left
        } else {
            Direction::Right
        };
        map_context::sync_state_object_overrides(&mut state, &world)?;
        fixtures.push((map, origin, world.player, blocked, state));
    }

    let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, loaded)?;
    for (map, origin, player, blocked, state) in fixtures {
        let path = slots.0.join(format!("{map}-{}-{}.crystalsave", origin.x, origin.y));
        write_save_game_for_modpack(
            &path,
            state,
            runtime.modpack(),
            &runtime.pack_identity().content_hash,
        )?;
        let bytes = fs::read(&path)?;
        let saved = runtime.load_save(&path)?;
        let imported = crystal_runtime::read_runtime_save_import(&runtime, &bytes)?;
        assert_eq!(imported.overworld, saved.overworld);
        let (room, tile, facing, mode) = saved.overworld.snapshot_identity().context("active")?;
        assert_eq!((room, facing, mode), (map, player.facing, player.mode));
        assert_eq!(tile != origin, blocked, "{map} {origin:?}");
        let mut resumed = runtime.resume_overworld_session(&root, saved)?;
        let world = resumed.overworld();
        assert_eq!(world.player.tile, tile);
        if blocked {
            let occupied = world.occupied_tiles_checked()?;
            assert!(!occupied.iter().any(|o| o.tile == tile));
            assert!(!world
                .map_events
                .warps
                .iter()
                .any(|warp| session::warp_tile_position_checked(warp) == Some(tile)));
            let exits = [
                (Direction::Left, GameButton::Left),
                (Direction::Right, GameButton::Right),
                (Direction::Up, GameButton::Up),
                (Direction::Down, GameButton::Down),
            ];
            let (_, step) = exits
                .into_iter()
                .find(|&(direction, _)| {
                    let next = tile.moved(direction);
                    collision::can_enter_tile(
                        &world.map,
                        &world.tileset,
                        next,
                        direction,
                        mode.traversal_state(),
                    ) && !occupied.iter().any(|o| o.tile == next)
                })
                .context("no free step from restored trail")?;
            for _ in 0..12 {
                resumed.apply_buttons(&runtime, &root, [step])?;
                if resumed.overworld().player.tile != tile {
                    break;
                }
            }
            assert_eq!(resumed.overworld().map.name, map);
            assert_ne!(resumed.overworld().player.tile, tile);
        } else if map == GATE {
            let (step, outside, x, y) = if tile.x == 0 {
                (GameButton::Left, LAKE, 42, 24)
            } else {
                (GameButton::Right, ROAD, 5, 42)
            };
            resumed.apply_buttons(&runtime, &root, [step])?;
            assert_eq!(resumed.overworld().map.name, outside);
            assert_eq!(
                resumed.overworld().player.tile,
                TilePosition::new(x, y + tile.y - 4)
            );
        }
        assert_eq!(
            resumed.state().flags.is_event_flag_set(READING)?,
            origin.y % 2 == 1
        );
        assert_eq!(fs::read(&path)?, bytes);
    }
    Ok(())
}

#[test]
#[ignore = "requires the integrated CRYSTAL_CURRENT_TARGET"]
fn gunflint_crossings_and_visitor_hall_continue() -> Result<()> {
    use crystal_core::input::GameButton::{Down, Left, Right, Up};
    use crystal_core::systems::map_context;

    const PORTAGE: &str = "MnR12C00R01";
    const FORK: &str = "MnR13C00R00";
    const APPROACH: &str = "MnR13C00R02";
    const HALL: &str = "MnBoundaryVisitorCenter";
    const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
    let (root, runtime) = load("CRYSTAL_CURRENT_TARGET")?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let slots = TemporarySlots(env::temp_dir().join(format!("gunflint-{nonce}")));
    fs::create_dir(&slots.0)?;
    let music = runtime.audio().music_ids();
    for lane in 0..2 {
        for (map, x, y, button, destination, dx, dy) in [
            (PORTAGE, 0, 8 + lane, Left, FORK, 63, 4 + lane),
            (FORK, 63, 4 + lane, Right, PORTAGE, 0, 8 + lane),
            (APPROACH, 27 + lane, 18, Up, HALL, 11 + lane, 17),
            (HALL, 11 + lane, 16, Down, APPROACH, 27 + lane, 18),
        ] {
            let origin = TilePosition::new(x, y);
            let (mut state, mut world) = runtime.data()
                .start_overworld_session_at_runtime_tile(map, origin, &music)?;
            state.flags.set_event_flag(SIGNAL, true)?;
            world.sync_event_flag_memory(&state.flags);
            world.begin_map_object_setup();
            world.finish_map_object_setup()?;
            map_context::sync_state_object_overrides(&mut state, &world)?;
            let path = slots.0.join(format!("{map}-{lane}.crystalsave"));
            runtime.save_game(&path, state)?;
            let bytes = fs::read(&path)?;
            let mut session = runtime.resume_overworld_session(&root, runtime.load_save(&path)?)?;
            assert_eq!(session.overworld().player.tile, origin);
            for _ in 0..12 {
                session.apply_buttons(&runtime, &root, [button])?;
                if session.overworld().map.name != map {
                    break;
                }
            }
            let world = session.overworld();
            assert_eq!(world.map.name, destination, "{map} {origin:?}");
            assert_eq!(world.player.tile, TilePosition::new(dx, dy), "{map} {origin:?}");
            assert!(session.state().flags.is_event_flag_set(SIGNAL)?);
            assert!(!session.state().flags.is_event_flag_set("EVENT_MN_SURVEY_RESTORED")?);
            assert_eq!(fs::read(&path)?, bytes);
            println!("{map} ({x},{y}) -> {destination} ({dx},{dy})");
        }
    }
    Ok(())
}
