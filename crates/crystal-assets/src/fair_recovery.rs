//! The fair is one recovery area, including its separate indoor maps.

use crystal_core::systems::fair_food::FAIR_MAP;
use crystal_core::world::map::TilePosition;

use crate::GameDataSet;

fn inside(map: &str) -> bool {
    matches!(
        map,
        FAIR_MAP | "MnFairBarn" | "MnFairDairy" | "MnFairGrandstand" | "MnFairArtGallery"
    )
}

pub(super) fn entering(from: &str, to: &str) -> bool {
    inside(to) && !inside(from)
}

/// Both published layouts have a validated two-lane floor entrance. Keep
/// the clinic in spawn memory so losses outside the fair still use it.
pub(super) fn entrance(data: &GameDataSet, from: &str) -> Option<(String, TilePosition)> {
    if !inside(from) {
        return None;
    }
    let grounds = data.maps.get(FAIR_MAP)?;
    for edge in &grounds.attributes.connections {
        let tile = match (edge.direction.as_str(), edge.target_map.as_str()) {
            ("east", "MnR05C00R02") => TilePosition::new(95, 64),
            ("south", "MnStPaul") => TilePosition::new(16, 71),
            _ => continue,
        };
        return Some((FAIR_MAP.to_owned(), tile));
    }
    None
}

#[cfg(test)]
mod tests {
    use std::env;

    use anyhow::Result;
    use crystal_core::systems::fair_food::FAIR_MAP;
    use crystal_core::systems::map_context::SpawnMemoryUpdate;
    use crystal_core::world::map::TilePosition;

    use crate::{RuntimeMutationCommand, RuntimeMutationResult, read_verified_compiled_game_pack};

    #[test]
    #[ignore = "requires CRYSTAL_FAIR_TEST_PACK with the eastern Fair approach"]
    fn fair_boundary_and_recovery() -> Result<()> {
        let pack = read_verified_compiled_game_pack(env::var("CRYSTAL_FAIR_TEST_PACK")?)?;
        let data = &pack.data;
        let ids = data.audio_ids().into_iter().map(str::to_owned).collect();
        let road = "MnR05C00R02";
        let entrance = TilePosition::new(95, 64);
        let (mut state, mut session) = data.start_overworld_session_at_runtime_tile(
            road, TilePosition::new(0, 8), &ids,
        )?;
        let home = data.runtime_spawn_point(data.home_spawn_identifier()?)?;
        state.last_spawn_map_constant = Some(home.map_constant.clone());
        let flags = ["EVENT_MN_FAIR_RING_DEFEATED", "EVENT_MN_FAIR_BARN_STAMP"];
        for flag in flags {
            state.flags.set_event_flag(flag, true).expect("valid Fair flag");
        }
        let mut partner = data.create_pokemon("KINDLIT", 15, Default::default())?;
        let original = partner.clone();
        partner.hp = 1;
        partner.moves[0].current_pp = 0;
        state.storage.party.pokemon[0] = Some(partner);
        state.sync_party_from_storage();
        data.transition_overworld_session(
            &mut state, &mut session, FAIR_MAP, entrance, SpawnMemoryUpdate::Preserve, &ids,
        )?;
        assert_eq!(state.storage.party.pokemon[0].as_ref(), Some(&original));

        // An indoor door in either direction must not be a recovery point.
        state.storage.party.pokemon[0].as_mut().expect("partner").hp = 1;
        state.sync_party_from_storage();
        for (map, tile) in [("MnFairBarn", TilePosition::new(5, 4)), (FAIR_MAP, entrance)] {
            data.transition_overworld_session(
                &mut state, &mut session, map, tile, SpawnMemoryUpdate::Preserve, &ids,
            )?;
            assert_eq!(state.storage.party.pokemon[0].as_ref().expect("partner").hp, 1);
        }

        // Start after the normal loss cleanup. Exercise both whiteout commands.
        for command in [
            RuntimeMutationCommand::ResolveBlackoutToLastSpawn,
            RuntimeMutationCommand::ResolvePoisonBlackoutToLastSpawn,
        ] {
            state.storage.party.pokemon[0].as_mut().expect("partner").hp = 0;
            state.sync_party_from_storage();
            state.battle_result = 1;
            let outcome = data.apply_runtime_mutation_command(
                &mut state, &mut session, command, &ids, &ids, &ids,
            )?;
            assert!(matches!(outcome.result, RuntimeMutationResult::BlackoutResolved(_)));
            assert_eq!(session.map.name, FAIR_MAP);
            assert_eq!(session.player.tile, entrance);
            assert_eq!(state.storage.party.pokemon[0].as_ref(), Some(&original));
            assert_eq!(state.last_spawn_map_constant.as_ref(), Some(&home.map_constant));
            for flag in flags {
                assert!(state.flags.is_event_flag_set(flag).expect("valid Fair flag"));
            }
        }
        assert!(super::entrance(data, road).is_none());
        Ok(())
    }
}
