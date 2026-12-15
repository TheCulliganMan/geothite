//! Verify what a player can learn without seeing the actors or hearing the show.

use anyhow::{Context, Result};
use serde_json::Value;

use super::{BARN, DAIRY, GROUNDS};
use crate::authored_dialogue::AuthoredDialoguePage;
use crate::grand_marais_modpack::authoring::command as c;
use crate::read_verified_compiled_game_pack;

#[test]
fn beacon_fair_prints_each_cue_and_the_ring_controls() -> Result<()> {
    let story: Value =
        serde_json::from_str(include_str!("../../../../../planning/minnesota/story.json"))?;
    let games = &story["beacon_fair"];
    let stage = &story["grandstand_dialogue"]["MnFairGrandstand"];
    for (room, label, cues) in [
        (&games[BARN], "MnFairBarnVolunteerText", ["OATLET", "neck"]),
        (
            &games[DAIRY],
            "MnFairDairyDemonstratorText",
            ["butter", "melts"],
        ),
        (
            &games[GROUNDS],
            "MnFairGameInviteText",
            ["the same peg", "Wind flips"],
        ),
        (
            &games[GROUNDS],
            "MnFairGameInviteText",
            ["A again to throw", "UP/DOWN set power"],
        ),
        (
            stage,
            "MnFairFolkPerformerText",
            ["Wait on tap one", "Nod on tap two"],
        ),
        (
            stage,
            "MnFairRangeChorusText",
            ["balloon", "open your hand"],
        ),
        (stage, "MnGrandFirstText", ["once", "Nod"]),
        (stage, "MnGrandSecondText", ["two", "Nod"]),
        (stage, "MnGrandHoldText", ["balloon", "Open your hand"]),
    ] {
        let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(room[label].clone())?;
        let words = pages
            .into_iter()
            .flat_map(|p| p.lines)
            .collect::<Vec<_>>()
            .join(" ");
        for cue in cues {
            assert!(words.contains(cue), "{label} lacks {cue}: {words}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_BEACON_TARGET"]
fn beacon_fair_choices_match_their_clues_and_retry_the_missed_step() -> Result<()> {
    let pack = read_verified_compiled_game_pack(
        std::env::var_os("CRYSTAL_BEACON_TARGET").context("Beacon pack")?,
    )?;
    for (id, label, answer, success, hint, stop) in [
        (
            BARN,
            "MnBrush",
            "BRUSH NECK",
            "MnBrushDone",
            "MnBrushHint",
            "MnBrushStop",
        ),
        (
            DAIRY,
            "MnTray",
            "CHILL TRAY",
            "MnTrayDone",
            "MnTrayHint",
            "MnTrayStop",
        ),
        (
            GROUNDS,
            "MnFairMaterial",
            "BUTTER",
            "MnFairWho",
            "MnFairQuizHint",
            "MnFairMaterialStop",
        ),
        (
            GROUNDS,
            "MnFairWho",
            "OATLET",
            "MnFairQuizDone",
            "MnFairWhoHint",
            "MnFairMaterialStop",
        ),
    ] {
        let map = &pack.data.maps[id];
        let menu = map
            .script_vertical_menus
            .values()
            .find(|m| m.source_script == label)
            .with_context(|| format!("native menu for {label}"))?;
        assert!(menu.options.iter().any(|o| o == answer), "{label}");
        let program = map.scripts[label].as_array().context("choice")?;
        for (index, option) in menu.options.iter().enumerate() {
            let branch = if option == answer { success } else { hint };
            assert!(
                program.contains(&c("ifequal", &[&(index + 1).to_string(), branch])),
                "{label}: {option}"
            );
        }
        assert_eq!(program.last(), Some(&c("sjump", &[stop])));
        let retry = map.scripts[hint].as_array().context("retry")?;
        assert_eq!(retry.last(), Some(&c("sjump", &[label])));
        for script in [hint, stop] {
            let rows = map.scripts[script].as_array().context("miss or cancel")?;
            assert!(
                rows.iter()
                    .all(|op| !matches!(op["command"].as_str(), Some("setevent" | "giveitem")))
            );
        }
    }
    let fair = &pack.data.maps[GROUNDS];
    assert!(pack.data.special_routines.contains_key("MnFairRingToss"));
    let play = fair.scripts["MnFairPlay"].as_array().context("ring toss")?;
    assert!(play.contains(&c("special", &["MnFairRingToss"])));
    assert!(play.iter().all(|op| op["command"] != "verticalmenu"));
    let host = fair.scripts["MnFairGameHost"].as_array().context("host")?;
    assert!(host.iter().all(|op| op["command"] != "random"));
    assert!(host.windows(2).any(|ops| ops
        == [
            c("checkevent", &["EVENT_MN_FAIR_GAME_PENDING"]),
            c("iftrue", &["MnFairGameAward"]),
        ]));
    Ok(())
}
