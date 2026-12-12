//! Resolve the text layers already installed in Keepsakes, without replaying events.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_dialogue::AuthoredDialoguePage;
use crate::{CompiledGamePack, northstar_intro_polish, northstar_journey_revision};

type Rooms = BTreeMap<String, BTreeMap<String, Value>>;
type Welcome = BTreeMap<String, Vec<AuthoredDialoguePage>>;

fn pages() -> Result<(Rooms, Welcome)> {
    let mut story: Value =
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))?;
    let mut echoes: Value = serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/echoes-v01/story.json"
    ))?;
    let mut keepsakes: Value = serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/keepsakes-v01/story.json"
    ))?;
    let mut rooms = Rooms::new();

    // Only the four responses still use the original rematch keys. The newer
    // room-specific offers, prizes and full-pocket responses supersede the rest.
    for (room, replies) in story["postgame_gym_rematches"]["dialogue"]
        .as_object()
        .context("rematches")?
    {
        for suffix in ["Won", "Lost", "After", "Declined"] {
            rooms.entry(room.clone()).or_default().insert(
                format!("{room}Rematch{suffix}Text"),
                replies[suffix].clone(),
            );
        }
    }
    for (room, replies) in [
        (
            "MnStCloudStation",
            story["refinement_reed_challenge"]["dialogue"].take(),
        ),
        ("MnMothlightLodge", story["mothlight_battle_cafe"].take()),
        ("MnBoundaryIntake", story["intake_control_dialogue"].take()),
        ("MnStPaulUnionDepot", story["central_mina_dialogue"].take()),
        ("MnR01Farmhouse", story["fieldwork_farm_dialogue"].take()),
    ] {
        rooms
            .entry(room.into())
            .or_default()
            .extend(serde_json::from_value::<BTreeMap<String, Value>>(replies)?);
    }

    // Later versions own a page in full. In particular the clinic, relay and
    // intake have new questions whose answers are handled by existing scripts.
    for layer in [
        story["refinement_museums"]["dialogue"].take(),
        story["refinement_services"]["dialogue"].take(),
        story["refinement_aftermath"]["dialogue"].take(),
        story["gym_overhaul"]["dialogue"].take(),
        story["iron_workings_revision"]["dialogue"].take(),
        story["cave_overhaul"]["dialogue"].take(),
        story["league_return_dialogue"].take(),
        story["wayfinding_dialogue"].take(),
        story["fair_table_food_dialogue"].take(),
        story["dialogue_overhaul"]["texts"].take(),
        story["floorplan_revision"]["dialogue"].take(),
        story["floorplan_revision"]["cave_dialogue"].take(),
        story["story_flow_revision"]["dialogue"].take(),
        story["journey_revision_dialogue"].take(),
        story["gym_challenge_revision"]["dialogue"].take(),
        story["journey_aftermath_dialogue"].take(),
        story["fieldwork_route_dialogue"].take(),
        story["journey_reminder_dialogue"].take(),
        story["gym_course_dialogue"].take(),
        echoes["dialogue"].take(),
        echoes["extras"].take(),
        keepsakes["dialogue"].take(),
        keepsakes["extras"].take(),
    ] {
        for (room, labels) in serde_json::from_value::<Rooms>(layer)? {
            rooms.entry(room).or_default().extend(labels);
        }
    }
    for (room, residents) in
        serde_json::from_value::<Rooms>(story["journey_town_aftermath"].take())?
    {
        for (resident, mut reply) in residents {
            rooms.entry(room.clone()).or_default().insert(
                format!("{resident}JourneyAftermathText"),
                reply["pages"].take(),
            );
        }
    }

    // Fieldwork retired the conductor's boarding pages and the Brainerd
    // winches. Never recreate those scripts or silently drop other labels.
    for (room, labels) in &mut rooms {
        labels.retain(|label, _| {
            let old_train = label.starts_with("MnGlacier")
                && (label.contains("Board")
                    || label.ends_with("CancelText")
                    || label.ends_with("WelcomeText"));
            let old_course = room == "MnBrainerdGym"
                && (label.contains("_WINCHRouting") || label.contains("FLOAT_WALKRouting"));
            !old_train && !old_course
        });
    }
    rooms.retain(|_, labels| !labels.is_empty());
    let mut welcome: Welcome = serde_json::from_value(story["intro_revision"]["welcome"].take())?;
    welcome.extend(serde_json::from_value::<Welcome>(echoes["welcome"].take())?);
    Ok((rooms, welcome))
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let (rooms, welcome) = pages()?;
    northstar_journey_revision::install_dialogue_section(pack, &serde_json::to_value(rooms)?)?;
    crate::northstar_echoes_trail::refresh_text(pack)?;
    ensure!(welcome.len() == 7, "expected all seven welcome texts");
    for (label, pages) in welcome {
        let text = pack
            .data
            .runtime_title_screen
            .program
            .text
            .iter_mut()
            .find(|text| text.id == label)
            .with_context(|| format!("missing welcome {label}"))?;
        northstar_intro_polish::replace_welcome(text, &pages)?;
    }
    Ok(())
}

const ENCOUNTERS: &str =
    include_str!("../../../planning/minnesota/revisions/dialogue-encounters-v01/dialogue.json");

pub(super) fn install_encounters(pack: &mut CompiledGamePack) -> Result<()> {
    let pages: Value = serde_json::from_str(ENCOUNTERS)?;
    northstar_journey_revision::install_dialogue_section(pack, &pages)
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result, ensure};

    use crate::authored_dialogue::{self, AuthoredDialoguePage};

    #[test]
    fn resolved_dialogue_keeps_the_active_questions_and_return_visits() -> Result<()> {
        let (rooms, welcome) = super::pages()?;
        assert_eq!(welcome.len(), 7);
        for (room, labels) in &rooms {
            for (label, pages) in labels {
                let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(pages.clone())?;
                authored_dialogue::compile(&pages).with_context(|| format!("{room}/{label}"))?;
            }
        }

        // These labels had ordinary statements in editions before their choices existed.
        for (room, label) in [
            ("MnRochesterPokecenter1F", "MnArcRCAfterText"),
            ("MnBoundaryIntake", "MnArcIntakeSeenText"),
            ("MnIceRelayFloor", "MnBlueSlipAskText"),
            ("MnStPaulUnionDepot", "MnBlueRollAskText"),
            ("MnMinneapolisDispatcherHouse", "MnBlueTapeAskAirText"),
        ] {
            let pages: Vec<AuthoredDialoguePage> =
                serde_json::from_value(rooms[room][label].clone())?;
            let last = pages.last().and_then(|page| page.lines.last());
            ensure!(
                last.is_some_and(|line| line.ends_with('?')),
                "missing question at {room}/{label}"
            );
        }
        let road = &rooms["MnR06C00R00"];
        assert_ne!(road["MN_R06_T03Won"], road["MN_R06_T03ReturnText"]);
        assert!(!rooms["MnWinonaStation"].contains_key("MnGlacierWINONAWelcomeText"));
        Ok(())
    }

    #[test]
    #[ignore = "requires the Keepsakes pack in CRYSTAL_DIALOGUE_PARENT"]
    fn dialogue_refresh_preserves_game_data_and_prompt_controls() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_DIALOGUE_PARENT").context("Keepsakes archive")?;
        assert_text_only(path, super::install)
    }

    #[test]
    fn encounter_dialogue_fits_native_pages() -> Result<()> {
        let maps: super::Rooms = serde_json::from_str(super::ENCOUNTERS)?;
        ensure!(!maps.is_empty(), "missing encounters");
        for (map, entries) in maps {
            ensure!(
                map.starts_with("Mn") && !entries.is_empty(),
                "invalid map {map}"
            );
            for (label, value) in entries {
                let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(value)?;
                authored_dialogue::compile(&pages).with_context(|| format!("{map}/{label}"))?;
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires the dialogue parent in CRYSTAL_ENCOUNTERS_PARENT"]
    fn encounter_dialogue_preserves_choices_and_game_data() -> Result<()> {
        let path = std::env::var_os("CRYSTAL_ENCOUNTERS_PARENT").context("dialogue archive")?;
        assert_text_only(path, super::install_encounters)
    }

    fn assert_text_only(
        path: std::ffi::OsString,
        install: fn(&mut crate::CompiledGamePack) -> Result<()>,
    ) -> Result<()> {
        let original = crate::read_verified_compiled_game_pack(path)?;
        let mut revised = original.clone();
        install(&mut revised)?;

        // Undo just the text and its parsed mirrors, then compare the entire pack.
        let mut questions = 0;
        let mut mirrors = std::collections::BTreeSet::new();
        for (id, room) in &mut revised.data.maps {
            if !id.starts_with("Mn") {
                continue;
            }
            let before = &original.data.maps[id];
            for body in room
                .scripts
                .values()
                .filter_map(serde_json::Value::as_array)
            {
                for pair in body.windows(2) {
                    if pair[0]["command"] == "writetext" && pair[1]["command"] == "yesorno" {
                        let label = pair[0]["args"][0].as_str().context("question label")?;
                        let rows = room.scripts[label].as_array().context("question text")?;
                        let last = rows.iter().nth_back(1).context("last line")?;
                        ensure!(
                            last["args"][0]
                                .as_str()
                                .is_some_and(|line| line.trim_matches('"').ends_with('?')),
                            "missing question at {id}/{label}"
                        );
                        questions += 1;
                    }
                }
            }
            for (label, body) in &mut room.scripts {
                let old = &before.scripts[label];
                if body == old {
                    continue;
                }
                let (end, lines) = body
                    .as_array()
                    .and_then(|rows| rows.split_last())
                    .context("dialogue body")?;
                ensure!(
                    old.as_array().and_then(|rows| rows.last()) == Some(end)
                        && lines.iter().all(|row| matches!(
                            row["command"].as_str(),
                            Some("text" | "line" | "para" | "cont")
                        )),
                    "changed controls in {id}/{label}"
                );
                if let Some(mirror) = revised.data.map_scripts.get(label) {
                    ensure!(mirror == body, "mismatched split script {label}");
                    mirrors.insert(label);
                }
                body.clone_from(old);
            }
            room.script_text_bodies
                .clone_from(&before.script_text_bodies);
        }
        // A single split script can belong to more than one map.
        for label in mirrors {
            revised
                .data
                .map_scripts
                .insert(label.clone(), original.data.map_scripts[label].clone());
        }
        assert_eq!(questions, 102);
        let intro = &original.data.runtime_title_screen.program.text;
        for (old, text) in intro
            .iter()
            .zip(&mut revised.data.runtime_title_screen.program.text)
        {
            if old != text {
                ensure!(text.id.starts_with("OakText"), "unexpected title text");
                text.commands.clone_from(&old.commands);
            }
        }
        ensure!(revised == original, "non-dialogue content changed");
        Ok(())
    }
}
