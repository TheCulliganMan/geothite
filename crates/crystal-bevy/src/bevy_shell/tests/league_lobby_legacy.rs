//! Resume the former one-person gatehouse from a disposable checkpoint.

use std::time::{SystemTime, UNIX_EPOCH};

use crystal_assets::AssetRoot;
use crystal_core::save;
use crystal_core::state::OverworldMemory;
use crystal_core::systems::map_context;
use crystal_core::world::map::TilePosition;
use crystal_runtime::CrystalRuntime;

use super::super::authored_route_fixture;
use super::{LOBBY, fixture_at_tile};

pub(super) fn check(root: &AssetRoot, r: &CrystalRuntime) {
    let c = fixture_at_tile(root, r, LOBBY, (5, 4));
    let session = c.shell.shell.session();
    let mut old = session.state().clone();
    map_context::sync_state_object_overrides(&mut old, session.overworld()).expect("lobby roster");
    let memory = old.map_object_overrides.get_mut(LOBBY).expect("lobby");
    memory.objects.retain(|id, _| id == "MNLEAGUELOBBY_NPC1");
    memory
        .object_structs
        .structs
        .retain(|slot| slot.map_object_index == 1);
    let registrar = memory.object_structs.structs[0].clone();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    for (from, to) in [
        ((5, 4), (5, 4)), // the original registration approach
        ((0, 4), (0, 4)), // walkable former side exit
        ((9, 2), (5, 8)), // now behind the shop counter
        ((9, 6), (5, 8)), // the challenger's new position
    ] {
        let OverworldMemory::Active { tile, .. } = &mut old.overworld else {
            panic!("gatehouse checkpoint must be in the overworld");
        };
        *tile = TilePosition::new(from.0, from.1);
        let path = authored_route_fixture::reached_save_path(&format!(
            "league-gatehouse-{nonce}-{}-{}.crystalsave",
            from.0, from.1
        ));
        save::write_save_game_for_modpack(
            &path,
            old.clone(),
            r.modpack(),
            &r.pack_identity().content_hash,
        )
        .expect("former lobby save");
        let loaded = r.load_save(&path);
        authored_route_fixture::cleanup_reached_save(&path);
        let state = loaded.expect("load previous lobby");
        assert_eq!(state.flags, old.flags);
        let roster = &state.map_object_overrides[LOBBY];
        assert_eq!(roster.objects.len(), 4);
        assert_eq!(roster.object_structs.structs[0], registrar);
        let resumed = r.resume_overworld_session(root, state).expect("Continue");
        let room = resumed.overworld();
        assert_eq!(room.player.tile, TilePosition::new(to.0, to.1));
        if from == (5, 4) {
            for actor in &room.objects {
                let id = actor.object_identifier.as_deref().expect("lobby resident");
                assert!(
                    room.object_struct_slot(id).is_some(),
                    "{id} missing on Continue"
                );
            }
        }
    }
    println!("Continue kept both open positions and moved both blocked saves to the entrance.");
}
