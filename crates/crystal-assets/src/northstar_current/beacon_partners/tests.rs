//! Check instructions and the identity of helpers without starting a journey.

use std::collections::BTreeSet;
use std::env;

use anyhow::{Context, Result};
use crystal_core::state::GameState;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::minnesota_runtime_policy::field_partner;

fn beacon_dialogue() -> Result<Value> {
    let mut story: Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))?;
    Ok(story["beacon_dialogue"].take())
}

fn printed_text(room: &Value, label: &str) -> Result<String> {
    let pages: Vec<AuthoredDialoguePage> =
        serde_json::from_value(room[label].clone()).with_context(|| format!("missing {label}"))?;
    let script = authored_dialogue::compile(&pages)?;
    let mut lines = Vec::new();
    for op in script.as_array().context("native text commands")? {
        if let Some(line) = op["args"][0].as_str() {
            lines.push(line.trim_matches('"'));
        }
    }
    Ok(lines.join(" "))
}

#[test]
fn witnesses_explain_the_rescue_before_the_player_has_to_choose() -> Result<()> {
    let dialogue = beacon_dialogue()?;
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
            ["Two knocks", "steady tick"],
        ),
        ("MnIronDrillCore", "MnFindPumpText", ["pump", "Knock twice"]),
        (
            "MnGrandRapidsSurveyDepot",
            "MnMeterAskText",
            ["B asks", "tech"],
        ),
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
        let words = printed_text(&dialogue[map], label)?;
        for clue in clues {
            assert!(words.contains(clue), "{label} needs {clue}: {words}");
        }
    }
    Ok(())
}

#[test]
fn roll_call_respects_privacy_and_waits_for_both_workers() -> Result<()> {
    let dialogue = beacon_dialogue()?;
    let depot = &dialogue["MnStPaulUnionDepot"];
    let numbered = printed_text(depot, "MnBlueNumbersText")?;
    let named = printed_text(depot, "MnBlueNamesText")?;
    for (name, number) in [("REED", "12A"), ("IVER", "12B")] {
        assert!(named.contains(name), "missing worker in {named}");
        assert!(numbered.contains(number), "missing number in {numbered}");
        assert!(!numbered.contains(name), "name on the air in {numbered}");
    }
    let intake = &dialogue["MnBoundaryIntake"];
    for label in ["MnBlueStairsNamesText", "MnBlueStairsNumbersText"] {
        let words = printed_text(intake, label)?;
        assert!(
            words.contains("REED:") && words.contains("IVER:"),
            "{label} needs two voices"
        );
    }
    Ok(())
}

#[test]
fn intake_identifies_iver_at_the_rope_even_without_the_clinic_call() -> Result<()> {
    let dialogue = beacon_dialogue()?;
    let intake = &dialogue["MnBoundaryIntake"];
    for label in ["MnIvyCrossingText", "MnLifeRopeText"] {
        assert!(
            !printed_text(intake, label)?.contains("IVER"),
            "early identification in {label}"
        );
    }
    let fallback = printed_text(intake, "MnLifeOldText")?;
    assert!(
        fallback.contains("IVER:") && fallback.contains("coat") && fallback.contains("step"),
        "{fallback}"
    );
    let after = printed_text(intake, "MnArcIntakeAfterText")?;
    assert!(
        !after.contains("clinic"),
        "the clinic call can be skipped: {after}"
    );
    Ok(())
}

#[test]
fn survey_hints_preserve_the_puzzle_and_the_next_action() -> Result<()> {
    let dialogue = beacon_dialogue()?;
    for (map, label, answer) in [
        ("MnBemidji", "MnSurveyDateText", "same ink blot"),
        ("MnBemidji", "MnSurveySixText", "seven"),
        ("MnGrandRapidsSurveyDepot", "MnMeterTryText", "noon"),
    ] {
        let hint = printed_text(&dialogue[map], label)?;
        assert!(
            !hint.to_ascii_lowercase().contains(answer),
            "{label} gives away {answer}"
        );
    }
    for label in [
        "MnNDrillReedAfterText",
        "MnBlueMineKeepText",
        "MnBlueMineGiveText",
    ] {
        let words = printed_text(&dialogue["MnIronDrillCore"], label)?;
        let (_, hint) = words
            .split_once("FINN:")
            .with_context(|| format!("missing call in {label}"))?;
        assert!(
            hint.contains("DRILL MOTOR") && hint.contains("Northeast"),
            "{label}: {hint}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn beacon_investigation_pages_reach_the_compiled_maps() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon archive")?,
    )?;
    let dialogue = beacon_dialogue()?;
    for map in [
        "MnStPaulUnionDepot",
        "MnBemidji",
        "MnIronDrillCore",
        "MnGrandRapidsSurveyDepot",
        "MnBoundaryIntake",
    ] {
        let room = &pack.data.maps[map];
        let labels = dialogue[map]
            .as_object()
            .context("investigation dialogue")?;
        for (label, raw) in labels {
            let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(raw.clone())?;
            // Named helper lines become text_ram commands at installation.
            if pages
                .iter()
                .flat_map(|page| &page.lines)
                .any(|line| line.contains("{name}"))
            {
                continue;
            }
            let script = authored_dialogue::compile(&pages)?;
            let expected = script.as_array().context("compiled pages")?;
            let actual = &room.script_text_bodies[label].commands;
            // A parent may end in prompt instead of done. Compare every
            // printed line and page break, independent of who closes the box.
            assert_eq!(actual.len(), expected.len(), "{map}/{label}");
            for (op, source) in actual.iter().zip(expected) {
                if source["command"] != "done" {
                    assert_eq!(source["command"], op.command, "{map}/{label}");
                    assert_eq!(source["args"][0], op.args[0], "{map}/{label}");
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn beacon_direct_yes_no_prompts_end_on_the_question() -> Result<()> {
    let pack = crate::read_verified_compiled_game_pack(
        env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon archive")?,
    )?;
    let mut found_meter = false;
    for (id, room) in &pack.data.maps {
        if !id.starts_with("Mn") {
            continue;
        }
        for script in room.scripts.values().filter_map(Value::as_array) {
            for pair in script.windows(2) {
                if pair[0]["command"] == "writetext" && pair[1]["command"] == "yesorno" {
                    let label = pair[0]["args"][0].as_str().context("question label")?;
                    let body = &room.script_text_bodies[label];
                    let last = body.commands.iter().rev().find_map(|op| op.args.first());
                    assert!(
                        last.is_some_and(|line| line.trim_matches('"').ends_with('?')),
                        "{id}/{label} ends with {last:?}"
                    );
                    found_meter |= label == "MnGrandRapidsDepotOfferText";
                }
            }
        }
    }
    assert!(found_meter, "missing meter handoff");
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
