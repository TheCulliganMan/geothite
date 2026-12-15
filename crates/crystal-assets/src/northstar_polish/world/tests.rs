//! Inspect compiled collisions and field actions independently of any save.

use std::collections::BTreeSet;
use std::env;

use anyhow::{Context, Result};
use crystal_core::state::GameState;

use super::clues;
use crate::authored_route_surface::walking_map_distances;
use crate::{minnesota_runtime_policy, read_verified_compiled_game_pack};

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn the_manual_keeps_four_moves_and_still_needs_the_prairie_badge() -> Result<()> {
    let mut pack = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_POLISH_TARGET").context("Polish pack")?,
    )?;
    let data = pack.data();
    let gym = "MnBemidjiGym";
    let mut map = data.overworld_map(gym)?;
    let collision = data.tileset_collision(&data.maps[gym].attributes.tileset_name)?;
    let mut state = GameState::reset_wram_for_new_game();
    state.bag.tm_hm = crate::initial_tmhm_flags(&data.items);
    let partner = data.create_pokemon("POUCHID", 40, Default::default())?;
    assert_eq!(partner.moves.len(), 4);
    assert!(partner.moves.iter().all(|m| m.name != "CUT"));
    state.storage.party.pokemon[0] = Some(partner.clone());
    let storage = state.storage.clone();
    assert_eq!(data.cut_manual_helper(&state, gym), None);
    let manual = data.item("HM_CUT")?;
    assert!(state.bag.add_item(manual, 1).map_err(anyhow::Error::msg)?);
    assert_eq!(data.cut_manual_helper(&state, gym), Some(0));
    assert_eq!(data.cut_manual_helper(&state, "Route29"), None);
    assert!(
        data.apply_cut_field_move(&mut state, &storage, &mut map, &collision, 0, 1, 6)
            .is_err()
    );
    assert!(state.map_block_overrides.is_empty());
    state.badges.johto[1] = true;
    for (x, y) in [(1, 6), (3, 3)] {
        let result =
            data.apply_cut_field_move(&mut state, &storage, &mut map, &collision, 0, x, y)?;
        assert_eq!(result.replacement_block_id, 8);
        assert_eq!(state.map_block_overrides[gym][&(x, y)], 8);
    }
    assert_eq!(state.storage, storage);
    assert_eq!(state.bag.quantity(manual), 1);
    let helper = state.storage.party.pokemon[0].as_mut().context("helper")?;
    helper.hp = 0;
    assert_eq!(data.cut_manual_helper(&state, gym), None);
    let mut egg = partner;
    egg.is_egg = true;
    state.storage.party.pokemon[0] = Some(egg);
    assert_eq!(data.cut_manual_helper(&state, gym), None);
    state.storage = storage;
    pack.data
        .story_event_script_constants
        .global
        .remove(minnesota_runtime_policy::CUT_MANUAL);
    assert_eq!(pack.data.cut_manual_helper(&state, gym), None);
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_POLISH_TARGET"]
fn optional_lessons_reach_real_fixtures_outside_trainer_sight() -> Result<()> {
    let pack = read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_POLISH_TARGET").context("Polish pack")?,
    )?;
    for (gym, start, approach, fixture, label) in [
        ("MnStPaulGym", [3, 6], [4, 5], [4, 4], "MnStPaulGymMoon"),
        ("MnStPaulGym", [27, 6], [28, 6], [29, 6], "MnStPaulGymStar"),
        ("MnBrainerdGym", [8, 12], [4, 4], [5, 4], "MnFloatWest"),
        ("MnBrainerdGym", [8, 12], [11, 5], [10, 5], "MnFloatEast"),
        ("MnBemidjiGym", [4, 17], [2, 15], [1, 15], "MnBemidjiGymSun"),
    ] {
        let room = &pack.data.maps[gym];
        let mut occupied = BTreeSet::new();
        for person in &room.objects {
            occupied.insert([person.x, person.y]);
            if !room.trainer_scripts.contains_key(&person.script) {
                continue;
            }
            for offset in 1..=person.radius {
                occupied.insert(match person.spritemovedata.as_str() {
                    "SPRITEMOVEDATA_STANDING_UP" => [person.x, person.y - offset],
                    "SPRITEMOVEDATA_STANDING_DOWN" => [person.x, person.y + offset],
                    "SPRITEMOVEDATA_STANDING_LEFT" => [person.x - offset, person.y],
                    "SPRITEMOVEDATA_STANDING_RIGHT" => [person.x + offset, person.y],
                    other => anyhow::bail!("unexpected sight {other}"),
                });
            }
        }
        let reachable = walking_map_distances(&pack, room, start, &occupied)?;
        assert!(reachable.contains_key(&approach), "blocked {label}");
        assert!(
            room.events
                .bg_events
                .iter()
                .any(|e| [e.x, e.y] == fixture && e.script == label)
        );
    }
    for (id, place) in clues::ROOMS {
        let room = &pack.data.maps[id];
        let script = format!("MnIceEvidence{place}");
        assert_eq!(
            room.events
                .bg_events
                .iter()
                .filter(|e| e.script == script)
                .count(),
            2
        );
        assert_eq!(room.scripts[&script], pack.data.map_scripts[&script]);
    }
    Ok(())
}
