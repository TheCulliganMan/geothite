use std::collections::BTreeSet;
use std::env;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::source;
use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::{MapModule, read_verified_compiled_game_pack};

#[test]
fn voices_fit_native_pages_and_distinguish_speakers() -> Result<()> {
    let voices = source()?;
    let mut names = BTreeSet::new();
    for [old, new] in voices.trainer_names.values() {
        assert_ne!(old, new);
        assert!(names.insert(new));
    }
    for pages in voices
        .cards
        .values()
        .chain(voices.counters.values().flat_map(|m| m.values()))
    {
        authored_dialogue::compile(pages)?;
    }
    for (room, labels) in voices.dialogue.as_object().context("dialogue")? {
        for (label, pages) in labels.as_object().context("labels")? {
            let lines: Vec<AuthoredDialoguePage> = serde_json::from_value(pages.clone())?;
            authored_dialogue::compile(&lines).with_context(|| format!("{room}/{label}"))?;
            if label.starts_with("MnLastPost") && label.ends_with("QuestionText") {
                assert_eq!(lines.len(), 1, "question must fit above the menu in {room}");
                assert!(lines[0].lines.last().is_some_and(|s| s.ends_with('?')));
            }
        }
    }
    Ok(())
}

// Only the declared interactions may change their commands. All other
// conversations must still use the original branches and text terminators.
fn revised_interaction(room: &str, label: &str) -> bool {
    matches!(
        (room, label),
        ("MnWinonaStation", "MN_WINONA_STATION_PORTER")
            | ("MnMoorhead", "MN_MOORHEAD_LEVEE_HELPER")
            | ("MnMoorheadPokecenter1F", "MN_MOORHEAD_CLINIC_VOLUNTEER")
            | (
                "MnLakeItasca",
                "MN_ITASCA_OBSERVER" | "MN_ITASCA_TRAIL_WALKER"
            )
            | ("MnMinneapolisDispatchOffice", "MnMPCellLatch")
            | ("MnMinneapolisDispatcherHouse", "MN_MP_RESCUED_DISPATCHER")
            | (
                "MnMinneapolisFoundryMuseum",
                "MN_MP_FOUNDRYMUSEUM_HOST"
                    | "MnMPExpansionMillTrailDone"
                    | "MnMillWheelReady"
                    | "MnMillGrainReady"
                    | "MnMillSolved"
            )
            | ("MnStPaulCivicMuseum", "MN_SPX_RIVER_HOST" | "MnFloodSolved")
            | ("MnMothlightLodge", "MnMothlightBook")
            | ("MnR19C00R00", "MN_R19_OAK_READER" | "MN_R19_PRAIRIE_WALKER")
            | ("MnDuluthUnionHall2F", "MN_DULUTH_X_UNIONHALL_F2_HOST")
            | (
                "MnDriftlessLampGallery",
                "MN_LAMP_GALLERY_CACHE" | "MnLampObjects"
            )
            | (
                "MnR08C00R00",
                "MN_R08_BIRCH_WALKER" | "MnDiscoveryR08After" | "MnAncientCheckTracks"
            )
            | (
                "MnFieldMargin",
                "MnKensigardGroovesFirst" | "MnKensigardBoundary"
            )
            | ("MnR16C01R00", "MnKensigardCaretaker")
    )
}

fn prize_checks(room: &MapModule, speaker: &str, item: &str, required: &[&str]) -> Result<()> {
    let steps = room.scripts[speaker].as_array().context("actor")?;
    let award = command("giveitem", &[item, "1"]);
    let at = steps.iter().position(|op| op == &award).context("prize")?;
    let checks: Vec<_> = steps[..at]
        .iter()
        .filter(|op| op["command"] == "checkevent" || op["command"] == "checkflag")
        .map(|op| op["args"][0].as_str().expect("flag"))
        .collect();
    assert_eq!(checks, required, "{speaker}");
    assert_eq!(steps[at + 1]["command"], "iffalse", "full pocket");
    assert_eq!(
        steps[at + 2],
        command("setevent", &[required[0]]),
        "reward recorded once"
    );
    Ok(())
}

#[test]
#[ignore = "requires matching CRYSTAL_VOICES_PARENT and CRYSTAL_VOICES_PACK"]
fn voices_preserve_actor_contracts_and_remove_scenery_requirements() -> Result<()> {
    let old =
        read_verified_compiled_game_pack(env::var_os("CRYSTAL_VOICES_PARENT").context("parent")?)?;
    let new =
        read_verified_compiled_game_pack(env::var_os("CRYSTAL_VOICES_PACK").context("voices")?)?;
    let voices = source()?;
    let mut count = 0;
    for (map, before) in &old.data().maps {
        let after = &new.data().maps[map];
        ensure!(
            before.objects == after.objects && before.trainer_scripts == after.trainer_scripts,
            "{map}"
        );
        if map.starts_with("Mn") {
            count += before.objects.len();
        }
        for (label, original) in &before.scripts {
            let revised = &after.scripts[label];
            if original == revised {
                continue;
            }
            if let Some(welcome) = voices.counters.get(map).and_then(|room| room.get(label)) {
                let name = format!("{label}WelcomeText");
                let mut expected = original.as_array().context("counter")?.clone();
                let at = expected
                    .iter()
                    .position(|c| c["command"] == "pokemart")
                    .context("shop")?;
                expected.splice(
                    at..at,
                    [command("writetext", &[&name]), command("promptbutton", &[])],
                );
                assert_eq!(revised, &Value::Array(expected));
                assert_eq!(after.scripts[&name], authored_dialogue::compile(welcome)?);
            } else if label.starts_with("MnLastPost") && label.ends_with("Ask") {
                let card = &voices.cards[map];
                let label = format!("{label}StoryText");
                assert_eq!(after.scripts[&label], authored_dialogue::compile(card)?);
                let mut expected = vec![
                    command("writetext", &[&label]),
                    command("promptbutton", &[]),
                ];
                expected.extend_from_slice(original.as_array().context("question")?);
                assert_eq!(revised, &Value::Array(expected));
                assert_eq!(
                    after.script_vertical_menus,
                    crate::parse_script_vertical_menus(
                        map,
                        &after.scripts,
                        &after.script_menu_definitions,
                    )?,
                    "station menu command indices in {map}"
                );
            } else if !revised_interaction(map, label) {
                let pages: Vec<AuthoredDialoguePage> =
                    serde_json::from_value(voices.dialogue[map][label].clone())
                        .with_context(|| format!("undeclared change {map}/{label}"))?;
                let expected = authored_dialogue::compile(&pages)?;
                let (end, body) = revised
                    .as_array()
                    .and_then(|a| a.split_last())
                    .context("native text")?;
                assert_eq!(Some(end), original.as_array().and_then(|a| a.last()));
                let (_, expected_body) = expected
                    .as_array()
                    .and_then(|a| a.split_last())
                    .context("expected text")?;
                assert_eq!(body, expected_body, "{label}");
            }
        }
    }
    assert_eq!(count, 1419);
    let maps = &new.data().maps;
    prize_checks(
        &maps["MnWinonaStation"],
        "MN_WINONA_STATION_PORTER",
        "ICE_HEAL",
        &[crate::winona_station_story::GIVEN],
    )?;
    prize_checks(
        &maps["MnMoorheadPokecenter1F"],
        "MN_MOORHEAD_CLINIC_VOLUNTEER",
        "FULL_HEAL",
        &[crate::moorhead_story::GIVEN],
    )?;
    prize_checks(
        &maps["MnMoorhead"],
        "MN_MOORHEAD_LEVEE_HELPER",
        "NUGGET",
        &[
            "EVENT_MN_PRAIRIE_CIRCUIT_REWARDED",
            "EVENT_MN_R16_TRAINER_01",
            "EVENT_MN_R16_TRAINER_04",
            "EVENT_MN_R16_TRAINER_09",
        ],
    )?;
    for (id, trainer) in &old.data().trainers.trainers {
        let mut expected = trainer.clone();
        if let Some([_, new_name]) = voices.trainer_names.get(id) {
            expected.name.clone_from(new_name);
        }
        assert_eq!(new.data().trainers.trainers[id], expected, "{id}");
    }
    Ok(())
}
