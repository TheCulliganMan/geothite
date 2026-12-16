//! Actual native banks and rod catalogs, without ordinary combat substitutes.

use std::collections::BTreeSet;

use crystal_core::random::ReplayDivider;
use crystal_core::state::BattleMemory;
use crystal_core::systems::map_context::SpawnMemoryUpdate;
use crystal_core::systems::safari::{
    self, SafariAction, SafariEncounterSource, SafariPhase, SafariResolution,
};
use crystal_core::world::encounters::TimeOfDay;
use crystal_core::world::fishing::{
    FISHING_RODS, FishingLanding, ROD_GOOD, resolve_fishing_slot, resolve_group_token,
};
use crystal_core::world::map::{Direction, TilePosition};

use super::{configured, ranger_fixture};
use crate::GameDataSet;
use crate::safari_zone::collision;

fn bank_fixture(
    data: &GameDataSet,
    preserve: bool,
) -> (String, TilePosition, Direction, TilePosition) {
    let zone = data.safari_zone.as_ref().expect("config");
    let places = if preserve {
        zone.maps.keys().map(String::as_str).collect::<Vec<_>>()
    } else {
        vec!["MnMilleLacs"]
    };
    places
        .into_iter()
        .find_map(|name| {
            let map = &data.maps[name];
            (0..map.attributes.height as i16 * 2)
                .flat_map(|y| {
                    (0..map.attributes.width as i16 * 2).map(move |x| TilePosition::new(x, y))
                })
                .find_map(|bank| {
                    if !collision(data, name, bank).is_ok_and(|c| c == "FLOOR") {
                        return None;
                    }
                    [
                        (Direction::Up, 0, -1),
                        (Direction::Down, 0, 1),
                        (Direction::Left, -1, 0),
                        (Direction::Right, 1, 0),
                    ]
                    .into_iter()
                    .find_map(|(facing, dx, dy)| {
                        let water = TilePosition::new(bank.x + dx, bank.y + dy);
                        (collision(data, name, water).is_ok_and(|c| c == "WATER")
                            && (!preserve
                                || zone.habitat_at(data, name, water).is_ok_and(|h| h.is_some())))
                        .then(|| (name.to_owned(), bank, facing, water))
                    })
                })
        })
        .expect("native floor bank adjoining fishable water")
}

#[test]
#[ignore = "requires CRYSTAL_SAFARI_TEST_PACK with expanded Minnesota preserve"]
fn landed_outing_stores_the_same_fish_in_both_capture_modes() -> anyhow::Result<()> {
    let data = configured();
    let rod_item = data.fishing.rod_items.iter()
        .find_map(|(item, rod)| (rod == ROD_GOOD).then_some(item))
        .expect("native Good Rod item");
    for preserve in [false, true] {
        let (name, bank, facing, water) = bank_fixture(&data, preserve);
        let (mut state, mut map) = ranger_fixture(&data);
        if preserve {
            data.admit_safari(&mut state, &mut map, true, &BTreeSet::new())?;
        } else {
            assert!(state.bag.add_item(data.capture_ball_item("MASTER_BALL")?, 1).expect("Ball"));
        }
        data.transition_overworld_session(
            &mut state,
            &mut map,
            &name,
            bank,
            SpawnMemoryUpdate::Preserve,
            &BTreeSet::new(),
        )?;
        map.player.facing = facing;
        data.commit_overworld_snapshot(&mut state, &map, SpawnMemoryUpdate::Preserve);
        assert!(state.bag.add_item(data.item(rod_item)?, 1).expect("rod"));
        let group = resolve_group_token(
            data.map_fishing_group(&name)?,
            Some(&state),
            Some(&data.fishing),
        ).expect("native fishing group");
        let slots = &data.fishing.groups[&group].rod_tables[ROD_GOOD].slots;
        let slot_roll = slots.last().expect("last slot").threshold;
        let time = TimeOfDay::Day;
        let fish = resolve_fishing_slot(&data.fishing, &group, ROD_GOOD, time, slot_roll)?;
        let level = data.outing_fishing_level(&state, &name, fish.level, slot_roll);
        let hook = FishingLanding { group, time, slot_roll, species: fish.species, level };

        // The catch card can remain open past a time boundary. A forged
        // level must fail atomically while a valid day catch remains valid.
        state.time.time_of_day = TimeOfDay::Night;
        let before = state.clone();
        let mut divider = ReplayDivider::new([0; 512]);
        let wrong = FishingLanding { level: 0, ..hook.clone() };
        assert!(data.resolve_bag_rod_with_divider(
            &mut state, &map, rod_item, Some(&wrong), &mut divider
        ).is_err());
        assert_eq!(state, before);
        assert_eq!(divider.consumed(), 0);
        let cast = data.resolve_bag_rod_with_divider(
            &mut state, &map, rod_item, Some(&hook), &mut divider
        )?.cast;
        assert_eq!(cast.checked_water_target, water);
        assert_eq!(state.time.time_of_day, TimeOfDay::Night);
        assert_eq!(state.storage, before.storage);
        let stored = if preserve {
            assert!(cast.wild_battle.is_none());
            let wild = cast.safari_encounter.expect("native Safari command");
            assert_eq!(wild.source, SafariEncounterSource::Fishing {
                water_tile: water,
                rod: ROD_GOOD.to_owned(),
                group: hook.group.clone(),
                time_of_day: time,
                slot_roll,
            });
            data.validate_saved_safari_references(&state)?;
            // A zero capture roll exercises the real Safari Ball success path.
            state.random_state = Default::default();
            let result = data.resolve_safari_action(&mut state, SafariAction::Ball, &mut divider)?;
            let SafariResolution::Caught(catch) = result.resolution else {
                panic!("a zero Safari roll must catch the landed Pokémon");
            };
            assert_eq!(safari::session(&state)?.expect("permit").balls_remaining, 29);
            *catch
        } else {
            assert!(cast.safari_encounter.is_none());
            let battle = cast.wild_battle.expect("wild command");
            assert_eq!(battle.battle_type, "BATTLETYPE_FISH");
            assert_eq!(battle.encounter.slot_percent_roll, Some(slot_roll));
            assert_eq!(battle.encounter.time, time);
            let slot = battle.encounter.resolved.expect("resolved wild encounter").slot;
            assert_eq!(slot, slots.iter().position(|s| slot_roll <= s.threshold).expect("slot"));
            let outcome = data.throw_ball_at_active_battle_with_divider(
                &mut state, "MASTER_BALL", &mut divider,
            )?;
            assert!(outcome.caught && !outcome.blocked);
            data.complete_active_wild_capture(&mut state, &outcome, None, &mut divider)?
                .stored.expect("real party storage")
        };
        assert_eq!(stored.pokemon.species.id, hook.species);
        assert_eq!(stored.pokemon.level, hook.level);
        assert!(state.pokedex.has_caught(&hook.species));
        let partner = state.storage.party.pokemon[1].as_ref().expect("new partner");
        assert_eq!(partner.species.id, hook.species);
        assert_eq!(partner.level, hook.level);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_SAFARI_TEST_PACK with expanded native preserve"]
fn safari_native_rods_keep_real_bank_water_tables_and_capture_ownership() {
    let data = configured();
    let (name, bank, facing, water) = bank_fixture(&data, true);
    for rod in FISHING_RODS {
        for time in [TimeOfDay::Day, TimeOfDay::Night] {
            let (mut state, mut map) = ranger_fixture(&data);
            data.admit_safari(&mut state, &mut map, true, &BTreeSet::new())
                .expect("real permit");
            // Explicit bank/time fixture; all following wildlife comes from the
            // ordinary native rod roll, held-item/DV draws and saved source.
            data.transition_overworld_session(
                &mut state,
                &mut map,
                &name,
                bank,
                SpawnMemoryUpdate::Preserve,
                &BTreeSet::new(),
            )
            .expect("native shore fixture");
            map.player.facing = facing;
            data.commit_overworld_snapshot(&mut state, &map, SpawnMemoryUpdate::Preserve);
            state.time.time_of_day = time;
            let storage = state.storage.clone();
            let steps = safari::session(&state)
                .expect("valid")
                .expect("permit")
                .steps_remaining;
            let mut divider =
                ReplayDivider::new((0u32..16384).map(|n| ((n * 73 + 19) % 256) as u8));
            let cast = (0..128)
                .find_map(|_| {
                    let cast = data
                        .cast_fishing_rod_in_session_with_divider(
                            &mut state,
                            &map,
                            rod,
                            &mut divider,
                        )
                        .expect("native rod transaction");
                    assert!(cast.wild_battle.is_none());
                    cast.safari_encounter.is_some().then_some(cast)
                })
                .expect("native fishing bite");
            assert_eq!(cast.checked_water_target, water);
            let wild = cast.safari_encounter.expect("actual native fish");
            assert_eq!(wild.origin_tile, bank);
            assert_eq!(wild.origin_map_name, name);
            let SafariEncounterSource::Fishing {
                water_tile,
                rod: saved_rod,
                group,
                time_of_day,
                slot_roll,
            } = &wild.source
            else {
                panic!("saved rod source");
            };
            assert_eq!(*water_tile, water);
            assert_eq!(saved_rod, rod);
            assert_eq!(*time_of_day, time);
            let expected = resolve_fishing_slot(&data.fishing, group, rod, time, *slot_roll)
                .expect("same native table");
            assert_eq!(wild.pokemon.species.id, expected.species);
            assert_eq!(wild.pokemon.level, expected.level);
            assert!(
                wild.pokemon.species.id != "QWILFISH",
                "Minnesota table must not become its Johto namesake"
            );
            assert_eq!(state.storage, storage);
            assert_eq!(state.battle, BattleMemory::Inactive);
            let active = safari::session(&state).expect("valid").expect("permit");
            assert_eq!(
                active.steps_remaining, steps,
                "casting is not a movement commit"
            );
            assert_eq!(active.balls_remaining, 30);
            assert_eq!(active.phase, SafariPhase::Encounter(wild.clone()));
            data.validate_saved_safari_references(&state)
                .expect("real bank source");
            let before = state.clone();
            assert!(
                data.cast_fishing_rod_in_session_with_divider(&mut state, &map, rod, &mut divider)
                    .is_err()
            );
            assert_eq!(state, before, "capture owner prevents a second cast");
            let mut bad = active;
            let SafariPhase::Encounter(fish) = &mut bad.phase else {
                panic!("fish");
            };
            let SafariEncounterSource::Fishing { group, .. } = &mut fish.source else {
                panic!("source");
            };
            *group = "FISHGROUP_NONE".into();
            safari::set_session(&mut state, &bad).expect("structural bad-source fixture");
            assert!(
                data.validate_saved_safari_references(&state).is_err(),
                "another group's table cannot validate this bank"
            );
        }
    }
}
