//! Check instructions and the identity of helpers without starting a journey.

use std::collections::BTreeSet;
use std::env;

use anyhow::{Context, Result};
use crystal_core::state::GameState;
use serde_json::Value;

use crate::minnesota_runtime_policy::field_partner;

#[test]
fn witnesses_explain_the_rescue_before_the_player_has_to_choose() -> Result<()> {
    let story: Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))?;
    for (map, label, clues) in [
        (
            "MnStCloud",
            "MnRefineSeraHeardText",
            ["two knocks", "Knock twice back"],
        ),
        (
            "MnStCloudStation",
            "MnSurveyClerkDoneText",
            ["FINN", "two knocks back"],
        ),
        (
            "MnIronDrillCore",
            "MnFindFinnText",
            ["TWO KNOCKS", "ASK PARTNER"],
        ),
        ("MnIronDrillCore", "MnFindPumpText", ["pump", "Knock twice"]),
        (
            "MnMinneapolisDispatchOffice",
            "MnFlowEllisAtDeskText",
            ["ROUTE 4", "UNION DEPOT"],
        ),
        (
            "MnDuluthHarborWorkshop",
            "MnOverhaulHarborDirectionsText",
            ["ROUTE 11", "ROUTE 12"],
        ),
    ] {
        let pages: Vec<Vec<String>> =
            serde_json::from_value(story["beacon_dialogue"][map][label].clone())?;
        let words = pages.concat().join(" ");
        for clue in clues {
            assert!(words.contains(clue), "{label} needs {clue}: {words}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn every_regional_partner_gets_a_named_role_and_an_original_beacon_fallback() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon archive")?,
    )?;
    let data = &pack.data;
    let mut roles = BTreeSet::new();
    for species in data.minnesota_dex_members() {
        let partner = data.create_pokemon(species, 50, Default::default())?;
        let mut state = GameState::reset_wram_for_new_game();
        assert!(state.storage.party.add_pokemon(partner));
        let key = "VAR_MN_PARTNER_BANK";
        field_partner::read(&mut state, key);
        let role = state.script_runtime.variables[key].parse::<usize>()?;
        assert!((1..=field_partner::ROLES.len()).contains(&role));
        let (kind, _) = field_partner::ROLES[role - 1];
        assert_eq!(kind, data.pokemon[species].type1, "{species}");
        assert_eq!(state.script_runtime.named_buffers[key], species);
        roles.insert(kind);
        field_partner::read(&mut state, "VAR_MN_FIELD_PARTNER");
        assert_eq!(
            state.script_runtime.variables["VAR_MN_FIELD_PARTNER"],
            role.min(4).to_string()
        );
        assert_eq!(state.script_runtime.named_buffers.len(), 1);
    }
    assert_eq!(roles.len(), field_partner::ROLES.len());
    Ok(())
}
