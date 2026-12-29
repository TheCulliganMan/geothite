//! Explicit native dialogue pages. Finished prose is never silently reflowed.
use std::sync::OnceLock;

use anyhow::{Context, Result};
use serde_json::Value;

use crate::MapModule;

mod pages;
pub(crate) use pages::{AuthoredDialoguePage, compile};

/// Installs a Minnesota conversation without reflowing its reviewed pages.
pub(crate) fn install_canonical(map: &mut MapModule, label: &str) -> Result<()> {
    static SOURCE: OnceLock<Value> = OnceLock::new();
    let source = SOURCE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))
            .expect("canonical Minnesota story must be valid JSON")
    });
    let pages: Vec<AuthoredDialoguePage> =
        serde_json::from_value(source["dialogue_overhaul"]["texts"][&map.id][label].clone())
            .with_context(|| format!("canonical dialogue {}/{label}", map.id))?;
    map.scripts.insert(label.into(), compile(&pages)?);
    Ok(())
}

/// Applies reviewed challenge and outcome text to a trainer already on the map.
pub(crate) fn install_canonical_trainer(map: &mut MapModule, trainer: &str) -> Result<()> {
    for suffix in ["Seen", "Won", "Lost"] {
        let label = format!("{trainer}{suffix}");
        if crate::northstar_story_revision::owns_text(&map.id, &label) {
            install_canonical(map, &label)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{AuthoredDialoguePage, compile};

    #[test]
    fn canonical_dialogue_fits_native_pages() {
        let source: serde_json::Value =
            serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))
                .expect("canonical story JSON");
        let request: Vec<AuthoredDialoguePage> =
            serde_json::from_value(source["field_notes_lighthouse"].clone())
                .expect("lighthouse request");
        compile(&request).expect("native lighthouse request");
        for dialogue in [
            &source["character_dialogue"],
            &source["dialogue_overhaul"]["texts"],
            &source["trail_discovery_dialogue"],
            &source["trail_ice_dialogue"],
            &source["voucher_dialogue"],
            &source["postgame_starter_dialogue"],
            &source["field_notes_dialogue"],
            &source["friend_dialogue"],
            &source["boundary_calls_dialogue"],
            &source["journey_revision_dialogue"],
            &source["gym_challenge_revision"]["dialogue"],
            &source["fieldwork_route_dialogue"],
            &source["journey_aftermath_dialogue"],
            &source["journey_reminder_dialogue"],
            &source["gym_course_dialogue"],
            &source["gym_halls_dialogue"],
            &source["grandstand_dialogue"],
            &source["afterglow_dialogue"],
            &source["current_investigation"]["dialogue"],
            &source["current_places"],
            &source["current_champion"],
            &source["current_shores"],
            &source["current_battles"],
            &source["polish_battle_dialogue"],
            &source["current_travel"],
            &source["current_calls"],
            &source["beacon_dialogue"],
            &source["beacon_ice_evidence"],
            &source["polish_world_dialogue"],
            &source["beacon_fair"],
            &source["beacon_places"],
            &source["beacon_trails"],
            &source["cabin_challenge"],
        ] {
            for (map, labels) in dialogue.as_object().expect("authored dialogue maps") {
                for (label, raw_pages) in labels.as_object().expect("dialogue labels") {
                    let pages: Vec<AuthoredDialoguePage> =
                        serde_json::from_value(raw_pages.clone())
                            .unwrap_or_else(|error| panic!("{map}/{label}: {error}"));
                    compile(&pages).unwrap_or_else(|error| panic!("{map}/{label}: {error}"));
                }
            }
        }
        for section in ["duluth_landmarks", "scene_dialogue", "ice_broadcast"] {
            for (label, raw_pages) in source[section].as_object().expect("authored dialogue") {
                let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(raw_pages.clone())
                    .unwrap_or_else(|e| panic!("{label}: {e}"));
                compile(&pages).unwrap_or_else(|e| panic!("{label}: {e}"));
            }
        }
        for (label, raw_pages) in source["fieldwork_farm_dialogue"]
            .as_object()
            .expect("farm replies")
        {
            let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(raw_pages.clone())
                .unwrap_or_else(|error| panic!("{label}: {error}"));
            compile(&pages).unwrap_or_else(|error| panic!("{label}: {error}"));
        }
        for (map, replies) in source["journey_town_aftermath"]
            .as_object()
            .expect("aftermath towns")
        {
            for (resident, reply) in replies.as_object().expect("aftermath residents") {
                let pages: Vec<AuthoredDialoguePage> =
                    serde_json::from_value(reply["pages"].clone())
                        .unwrap_or_else(|error| panic!("{map}/{resident}: {error}"));
                compile(&pages).unwrap_or_else(|error| panic!("{map}/{resident}: {error}"));
            }
        }
    }

    #[test]
    fn voucher_conversations_keep_private_names_out_of_public_directions() {
        let story: serde_json::Value =
            serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))
                .expect("canonical Minnesota story");
        let speech = |map: &str, label: &str| {
            let pages: Vec<Vec<String>> =
                serde_json::from_value(story["voucher_dialogue"][map][label].clone())
                    .unwrap_or_else(|error| panic!("{map}/{label}: {error}"));
            pages.concat().join(" ").to_ascii_uppercase()
        };
        for label in [
            "MnJosieGymTrailText",
            "MnJosieGymNelsonText",
            "MnJosieGymBluffText",
            "MnJosieGymPassedText",
        ] {
            for source in ["voucher_dialogue", "character_dialogue"] {
                let pages: Vec<Vec<String>> = serde_json::from_value(
                    story[source]["MnRochesterGym"][label].clone(),
                )
                .expect("Rochester voucher pages");
                let text = pages.concat().join(" ").to_ascii_uppercase();
                assert!(text.contains("GYM VOUCHER"), "{source}/{label}");
                assert!(!text.contains("JOSIE"), "{source}/{label}");
                if source == "character_dialogue" {
                    assert!(!text.contains("NELSON") && !text.contains("BLUFF"), "{label}");
                }
            }
        }
        for label in ["MnJosieSignText", "MnWayCareCourtText"] {
            assert!(!speech("MnRochester", label).contains("JOSIE"), "{label}");
        }
        let label = "MnWinonaCousinStPaulVisit1Text";
        let pages: Vec<Vec<String>> =
            serde_json::from_value(story["regional_talk"]["MnWinonaHome2F"][label][1].clone())
                .expect("the cousin's second page");
        for book in [speech("MnWinonaHome2F", label), pages.concat().join(" ")] {
            assert!(book.contains("12A") && book.contains("12B"));
            assert!(!book.contains("IVER") && !book.contains("REED"));
        }
    }

    #[test]
    fn roll_call_names_follow_the_players_choice_through_playback() {
        let story: serde_json::Value =
            serde_json::from_str(include_str!("../../../planning/minnesota/story.json"))
                .expect("canonical Minnesota story");
        let words = |map: &str, label: &str| {
            let pages = story["character_dialogue"][map]
                .get(label)
                .unwrap_or_else(|| &story["regional_talk"][map][label][1]);
            let lines: Vec<Vec<String>> = serde_json::from_value(pages.clone())
                .unwrap_or_else(|error| panic!("{map}/{label}: {error}"));
            lines.concat().join(" ").to_ascii_uppercase()
        };
        for (map, prefix) in [
            ("MnStPaulUnionDepot", "MnBlue"),
            ("MnBoundaryIntake", "MnBlueStairs"),
            ("MnMinneapolisDispatcherHouse", "MnBlueTape"),
        ] {
            let names = words(map, &format!("{prefix}NamesText"));
            assert!(names.contains("REED") && names.contains("IVER"), "{map}");
            let numbers = words(map, &format!("{prefix}NumbersText"));
            assert!(numbers.contains("12A") || numbers.contains("TWELVE A"), "{map}");
            assert!(numbers.contains("12B") || numbers.contains("TWELVE B"), "{map}");
            assert!(!numbers.contains("REED") && !numbers.contains("IVER"), "{map}");
        }
        for (map, label) in [
            ("MnIronDrillCore", "MnBlueFinnNumbersText"),
            ("MnStCloud", "MnBlueSeraNumbersText"),
            ("MnStCloud", "MnBlueSeraNumbersVisit0Text"),
            ("MnStCloud", "MnBlueSeraNumbersVisit0YesText"),
            ("MnStCloud", "MnBlueSeraNumbersVisit0NoText"),
            ("MnMinneapolisDispatcherHouse", "MnBlueTapeReedText"),
            ("MnWinonaHome1F", "MnBlueMomVisit0Text"),
            ("MnLeagueHallOfFame", "MnBlueHallVisit1Text"),
        ] {
            let reply = words(map, label);
            assert!(!reply.contains("REED") && !reply.contains("IVER"), "{label}");
        }
    }

    #[test]
    fn authored_dialogue_preserves_one_line_pages_and_rejects_overflow() {
        let pages = vec![
            AuthoredDialoguePage {
                lines: vec!["Take your time.".into()],
            },
            AuthoredDialoguePage {
                lines: vec!["I will wait here.".into(), "Come back anytime.".into()],
            },
        ];
        let body = compile(&pages).expect("valid native pages");
        let commands = body.as_array().expect("commands");
        assert_eq!(commands[1]["command"], "para");
        assert_eq!(commands[2]["command"], "line");
        assert!(
            compile(&[AuthoredDialoguePage {
                lines: vec!["This line is much too long.".into()]
            }])
            .is_err()
        );
        assert!(
            compile(&[AuthoredDialoguePage {
                lines: vec!["One".into(), "Two".into(), "Three".into()]
            }])
            .is_err()
        );
    }
}
