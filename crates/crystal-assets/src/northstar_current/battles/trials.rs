//! Each trial starts from a new, isolated party. No exploration, save files or
//! carryover. These use the same geographic catches and badge flags as the gym tests.

use std::env;

use anyhow::{Context, Result};

use super::badge_battle_parties;

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn current_boss_trials_with_three_starter_histories() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_CURRENT_TARGET").context("Returning Current pack")?,
    )?;
    let data = pack.data();
    assert!(data.competitive_battles);
    // Stages choose level and earned badges. The Minneapolis party is at
    // level 19–21, the mine party at 38–40, and the northern party at 45–47.
    let mut sweeps = Vec::new();
    for (stage, id) in [
        (3, "MN_REED_RELAY"),
        (3, "MN_ICE_ENFORCER"),
        (8, "MN_REED_MINE"),
        (9, "MN_LODE_CHIEF"),
        (9, "MN_REED_BOUNDARY"),
    ] {
        let mut wins = 0;
        for starter in 0..3 {
            for seed in [1701, 4242, 9001] {
                let result = if id == "MN_REED_MINE" {
                    // Just past the level-40 Pine Badge, still short of Duluth.
                    let mut party = badge_battle_parties::party(data, starter, 7);
                    for partner in &mut party {
                        let level = partner.level + 1;
                        badge_battle_parties::train(data, partner, level);
                    }
                    super::challenge_with_party(data, stage, id, party, seed, super::attack)
                } else {
                    super::challenge(data, stage, id, starter, seed)
                };
                assert_eq!(
                    if result.won {
                        result.enemy_left
                    } else {
                        result.player_left
                    },
                    0
                );
                wins += usize::from(result.won);
                println!(
                    "{id} starter={starter} seed={seed} turns={} remaining={}/{}",
                    result.turns, result.player_left, result.enemy_left
                );
            }
        }
        // This deliberately simple policy never heals or takes a free switch.
        // A sweep of every party signals that we should review the matchup.
        if wins == 0 {
            sweeps.push(id);
        }
    }
    assert!(sweeps.is_empty(), "no starter party won against {sweeps:?}");
    Ok(())
}
