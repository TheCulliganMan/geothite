//! Minneapolis admits visitors before Mankato. Only the challenge is locked.
//! Leave bridge callbacks, door warps and the one-way return ledge untouched
//! so an older save beyond a breaker can still walk back out.

use anyhow::Result;
use crystal_core::state::GameState;

const GYM: &str = "MnMinneapolisGym";
const PRAIRIE: &str = "ENGINE_HIVEBADGE";
const WON: &str = "EVENT_MN_GYM_3_DEFEATED";
const LENVI: &str = "MN_GYM_3_TRAINER_1";
const JOSSA: &str = "MN_GYM_3_TRAINER_2";
const WEST: &str = "MnMinneapolisGymWEST_FEEDERRouting";
const EAST: &str = "MnMinneapolisGymEAST_FEEDERRouting";
const GUIDE: &str = "MnMinneapolisGymGuide";
const AVRIN: &str = "MnMinneapolisGymLeader";
pub(super) const REQUIREMENTS: &str = "MnMinneapolisGymRequirements";

pub(super) fn locked(state: &GameState, map: &str, script: &str) -> Result<bool> {
    Ok(map == GYM
        && matches!(script, LENVI | JOSSA | WEST | EAST | GUIDE | AVRIN)
        && !state.flags.is_engine_flag_set(PRAIRIE)?
        && !state.flags.is_event_flag_set(WON)?)
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};
    use crystal_core::state::GameState;
    use crystal_core::world::map::{Direction, TilePosition};

    use super::{AVRIN, EAST, GUIDE, GYM, JOSSA, LENVI, PRAIRIE, REQUIREMENTS, WEST, WON};
    use crate::read_verified_compiled_game_pack;

    #[test]
    #[ignore = "requires a Northstar pack in CRYSTAL_WINONA_TEST_PACK"]
    fn prairie_badge_unlocks_manual_and_sight_challenges() -> Result<()> {
        use Direction::{Left, Right, Up};

        let pack = read_verified_compiled_game_pack(std::env::var("CRYSTAL_WINONA_TEST_PACK")?)?;
        let data = pack.data();
        let mut state = GameState::reset_wram_for_new_game();
        let gym = &data.maps[GYM];
        assert!(gym.scripts.contains_key(REQUIREMENTS));
        for (x, y, facing, label) in [
            (8, 19, Up, GUIDE),
            (3, 16, Left, LENVI),
            (9, 9, Right, JOSSA),
            (8, 3, Up, AVRIN),
            (4, 16, Up, WEST),
            (5, 16, Up, WEST),
            (3, 14, Right, WEST),
            (8, 8, Up, EAST),
            (9, 8, Up, EAST),
            (10, 6, Left, EAST),
        ] {
            let mut session = data.overworld_session(GYM, TilePosition::new(x, y), 0)?;
            session.set_player_facing(facing);
            let hit = session
                .check_interaction_checked(1)?
                .context("facing a gym control")?;
            assert_eq!(hit.script, label);
            let dispatch = |state: &GameState| -> Result<String> {
                Ok(data
                    .resolve_overworld_interaction_dispatch(state, &hit)?
                    .context("gym response")?
                    .script)
            };
            let sight = |state: &GameState| -> Result<Option<String>> {
                Ok(data
                    .check_trainer_sight_after_step(state, &session)?
                    .map(|hit| hit.script))
            };
            assert_eq!(dispatch(&state)?, REQUIREMENTS);
            assert!(sight(&state)?.is_none());

            state.flags.set_engine_flag(PRAIRIE, true)?;
            assert_eq!(dispatch(&state)?, label);
            if matches!(label, LENVI | JOSSA) {
                assert_eq!(sight(&state)?.as_deref(), Some(label));
            }
            state.flags.set_engine_flag(PRAIRIE, false)?;

            // A partial challenge from a previous build retains its progress.
            let mut legacy = state.clone();
            for event in [
                "EVENT_MN_GYM_3_TRAINER_1_DEFEATED",
                "EVENT_MN_GYM_3_V2_WEST_FEED_ON",
            ] {
                legacy.flags.set_event_flag(event, true)?;
            }
            assert_eq!(dispatch(&legacy)?, REQUIREMENTS);
            assert!(sight(&legacy)?.is_none());
            legacy.flags.set_engine_flag(PRAIRIE, true)?;
            assert_eq!(dispatch(&legacy)?, label);
            assert!(
                legacy
                    .flags
                    .is_event_flag_set("EVENT_MN_GYM_3_V2_WEST_FEED_ON")?
            );
            legacy.flags.set_engine_flag(PRAIRIE, false)?;
            legacy.flags.set_event_flag(WON, true)?;
            assert_eq!(dispatch(&legacy)?, label);
        }
        Ok(())
    }
}
