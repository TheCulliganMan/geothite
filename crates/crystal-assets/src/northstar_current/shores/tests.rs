//! Cast from native banks using independent in-memory states. Dot tracks the
//! encounter when it starts, before any capture or battle result.

use std::env;

use anyhow::{Context, Result};
use crystal_core::random::ReplayDivider;
use crystal_core::state::GameState;
use crystal_core::systems::map_context::SpawnMemoryUpdate;
use crystal_core::world::encounters::TimeOfDay::{Day, Night};
use crystal_core::world::fishing::{ROD_GOOD, ROD_OLD, ROD_SUPER};
use crystal_core::world::map::{Direction, TilePosition};

use super::{CRAPPIE, DERBY, KEY, NIGHT, PRIZE, RESTORED, RIBBON};

const PIER: (&str, TilePosition) = ("MnMilleLacs", TilePosition::new(24, 23));
const ROUTE_18: (&str, TilePosition) = ("MnR18C01R00", TilePosition::new(10, 19));
const ROUTE_17: (&str, TilePosition) = ("MnR17C00R01", TilePosition::new(24, 19));

// From reset RNG registers, zero add samples prevent carry and the subtract
// samples yield the requested bite and slot rolls. Leave the following draws
// to normal wild encounter generation.
fn divider(slot: Option<u8>) -> ReplayDivider {
    let mut samples = [19; 512];
    samples[..4].copy_from_slice(&match slot {
        Some(roll) => [0, 0, 0, roll.wrapping_neg()],
        None => [0, 1, 0, 0], // 255 misses the bite threshold.
    });
    ReplayDivider::new(samples)
}

#[test]
#[ignore = "requires the built Returning Current pack in CRYSTAL_CURRENT_TARGET"]
fn only_registered_mille_lacs_bites_reach_dots_book() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_CURRENT_TARGET").context("Returning Current pack")?,
    )?;
    let data = pack.data();
    let joined: &[&str] = &[DERBY];
    let second: &[&str] = &[DERBY, KEY];
    let low: &[&str] = &[DERBY, KEY, CRAPPIE, PRIZE];
    let high: &[&str] = &[DERBY, KEY, CRAPPIE, PRIZE, RESTORED];
    let key = Some((0, "KEYPOUT"));
    let crappie = Some((200, "CRAPPELLER"));
    let latch = Some((128, "LATCHUSK"));

    for ((map, bank), rod, time, flags, hook, credit) in [
        (PIER, ROD_GOOD, Day, joined, None, None),
        (PIER, ROD_OLD, Night, joined, Some((0, "SCUTLET")), None),
        (PIER, ROD_GOOD, Day, &[][..], key, None),
        (PIER, ROD_GOOD, Day, joined, key, Some(KEY)),
        (
            PIER,
            ROD_GOOD,
            Night,
            joined,
            Some((255, "KEYPOUT")),
            Some(KEY),
        ),
        (PIER, ROD_SUPER, Day, joined, crappie, Some(CRAPPIE)),
        (PIER, ROD_SUPER, Day, second, crappie, Some(CRAPPIE)),
        (PIER, ROD_SUPER, Night, low, latch, None),
        (PIER, ROD_SUPER, Day, high, Some((128, "TROLLURE")), None),
        (PIER, ROD_SUPER, Night, high, latch, Some(NIGHT)),
        // The adjacent route uses a different table. A second control hooks
        // the very same species as Dot's first task outside the survey area.
        (ROUTE_18, ROD_GOOD, Day, joined, Some((0, "JIGLET")), None),
        (ROUTE_17, ROD_GOOD, Day, joined, key, None),
    ] {
        let (slot, species) = hook.unzip();
        let mut state = GameState::reset_wram_for_new_game();
        state.storage.party.pokemon[0] =
            Some(data.create_pokemon("GILLPUP", 20, Default::default())?);
        let mut session = data.overworld_session(map, bank, 0)?;
        session.player.facing = Direction::Down;
        data.commit_overworld_snapshot(&mut state, &session, SpawnMemoryUpdate::Preserve);
        state.time.time_of_day = time;
        state.random_state = Default::default();
        for flag in flags {
            state.flags.set_event_flag(flag, true)?;
        }
        let cast = data.cast_fishing_rod_in_session_with_divider(
            &mut state,
            &session,
            rod,
            &mut divider(slot),
        )?;
        assert_eq!(cast.checked_water_target, bank.moved(Direction::Down));
        assert_eq!(cast.bite, Some(species.is_some()));
        assert_eq!(
            cast.wild_battle
                .as_ref()
                .map(|b| b.enemy_pokemon.species.id.as_str()),
            species,
            "{map} {time:?} {rod} {slot:?}"
        );
        for flag in [DERBY, KEY, CRAPPIE, RESTORED, PRIZE, NIGHT, RIBBON] {
            assert_eq!(
                state.flags.is_event_flag_set(flag)?,
                flags.contains(&flag) || credit == Some(flag),
                "{map} {time:?} {rod} {slot:?} {species:?} {flag}"
            );
        }
    }
    Ok(())
}
