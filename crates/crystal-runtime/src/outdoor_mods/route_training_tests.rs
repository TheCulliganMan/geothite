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
        4, 4, 5, 6, 9, 9, 11, 11, 10, 8, 18, 13, 10, 8, 4, 12, 8, 7, 7, 13,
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
    assert_eq!((walkers, spinners), (71, 33));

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
