//! Resume disposable checkpoints from both earlier lobbies and the current hall.

use std::time::{SystemTime, UNIX_EPOCH};

use crystal_assets::AssetRoot;
use crystal_core::save;
use crystal_core::systems::map_context;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::session::OverworldSession;
use crystal_runtime::CrystalRuntime;

use super::super::authored_route_fixture;
use super::{LOBBY, RESTORED, fixture_at_tile};

const GATEHOUSE: &[(u16, u16)] = &[(5, 2)];
const SMALL: &[(u16, u16)] = &[(5, 2), (3, 2), (8, 2), (9, 6)];
const HALL: &[(u16, u16)] = &[(15, 4), (4, 6), (19, 6), (20, 13)];

pub(super) fn check(root: &AssetRoot, r: &CrystalRuntime) {
    let c = fixture_at_tile(root, r, LOBBY, (9, 5));
    let session = c.shell.shell.session();
    let hall = session.overworld();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    for (posts, from, to) in [
        (GATEHOUSE, (5, 4), (11, 16)), // now behind the nurse
        (GATEHOUSE, (9, 5), (9, 5)),
        (SMALL, (0, 3), (11, 16)), // former alcove
        (SMALL, (3, 6), (11, 16)), // staff floor
        (SMALL, (9, 5), (9, 5)),
        (SMALL, (5, 8), (5, 8)), // old entrance
        (HALL, (9, 5), (9, 5)),  // same IDs and player tile, different posts
    ] {
        let mut old = session.state().clone();
        old.flags.set_event_flag(RESTORED, true).expect("survey");
        let mut actors = hall.objects[..posts.len()].to_vec();
        for (actor, &post) in actors.iter_mut().zip(posts) {
            (actor.x, actor.y) = post;
        }
        let mut prior = OverworldSession::with_events_and_objects(
            hall.map.clone(),
            hall.map_events.clone(),
            actors,
            hall.tileset.clone(),
            TilePosition::new(from.0, from.1),
        );
        prior.player.facing = Direction::Left;
        prior
            .finish_map_object_setup()
            .expect("prior staff in view");
        prior.last_talked_object_identifier = Some("MNLEAGUELOBBY_NPC1".into());
        map_context::sync_state_object_overrides(&mut old, &prior).expect("prior lobby roster");
        let path = authored_route_fixture::reached_save_path(&format!(
            "league-lobby-{nonce}-{}-{}-{}.crystalsave",
            posts[0].0,
            posts.len(),
            from.0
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
        if posts == HALL {
            assert_eq!(roster, &old.map_object_overrides[LOBBY]);
        }
        assert_eq!(
            roster.last_talked_object_identifier.as_deref(),
            Some("MNLEAGUELOBBY_NPC1")
        );
        assert_eq!(roster.objects.len(), HALL.len());
        for (actor, &post) in hall.objects.iter().zip(HALL) {
            let saved = &roster.objects[actor.object_identifier.as_ref().expect("lobby ID")];
            assert_eq!((saved.x, saved.y), post);
        }
        for slot in &roster.object_structs.structs {
            let (x, y) = HALL[usize::from(slot.map_object_index - 1)];
            assert_eq!(slot.initial_tile, TilePosition::new(x as i16, y as i16));
            assert_eq!(slot.live_tile, slot.initial_tile);
        }
        let resumed = r.resume_overworld_session(root, state).expect("Continue");
        let room = resumed.overworld();
        assert_eq!(room.player.tile, TilePosition::new(to.0, to.1));
        assert_eq!(
            room.player.facing,
            if from == to {
                Direction::Left
            } else {
                Direction::Up
            }
        );
        if to == (9, 5) {
            assert!(room.object_struct_slot("MNLEAGUELOBBY_NPC1").is_some());
            assert!(room.object_struct_slot("MNLEAGUELOBBY_NPC2").is_some());
        }
    }
    println!("Continued both prior lobbies, preserving open tiles, flags and the new hall save.");
}
