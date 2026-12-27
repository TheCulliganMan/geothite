//! Compare reviewed dialogue with actual production pages and input ownership.
use crystal_core::input::GameButton;
use crystal_runtime::CrystalRuntime;
use serde_json::Value;

use super::super::{VisibleShellController, visible_field_dialog_pages};
use super::duluth_story::press;

pub(super) fn timely_evidence(runtime: &CrystalRuntime) -> bool {
    runtime.data().maps["MnLakeItasca"]
        .scripts
        .get("MN_ITASCA_MARKER")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|commands| {
            !commands.iter().any(|command| {
                command["command"] == "checkflag" && command["args"][0] == "ENGINE_GLACIERBADGE"
            })
        })
}

pub(super) fn evidence_opens_rescue(runtime: &CrystalRuntime) -> bool {
    runtime
        .data()
        .maps
        .get("MnBoundaryIntake")
        .is_some_and(|room| room.scripts.contains_key("MnFlowFinnRestored"))
}

pub(super) fn pre_badge_harbor_return(runtime: &CrystalRuntime) -> &'static str {
    if evidence_opens_rescue(runtime) {
        "MN_HARBOR_RECEIVERDoneText"
    } else {
        "MN_HARBOR_RECEIVERDeniedText"
    }
}

pub(super) const RESCUE_RADIO_EXCHANGE: &[&str] = &[
    "MN_HARBOR_RECEIVERText",
    "MnArcHarborIntakeText",
    "MnOverhaulHarborDirectionsText",
];

pub(super) fn canonical_pages(runtime: &CrystalRuntime, id: &str, label: &str) -> Vec<String> {
    if runtime
        .modpack()
        .id()
        .split('+')
        .any(|part| part == "northstar-mille-lacs-basin-v1")
    {
        let reviewed: Value = serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/opening-quality/dialogue.json"
        ))
        .expect("reviewed first-hour pages");
        if let Some(pages) = reviewed
            .as_object()
            .and_then(|rooms| rooms.values().find_map(|texts| texts.get(label)))
            .and_then(Value::as_array)
        {
            return pages
                .iter()
                .map(|page| {
                    page.as_array()
                        .expect("reviewed lines")
                        .iter()
                        .map(|line| line.as_str().expect("reviewed text"))
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .collect();
        }
    }
    if label == "MnWHomeIntroText"
        && runtime
            .data()
            .story_event_script_constants
            .global
            .contains_key("EVENT_MN_N2_IVY_REPORT_SENT")
    {
        return [
            "MOM: Tamarack\nneeds help at the",
            "river! Go to her\nFIELD STATION. She",
            "says water POKEMON\nare stranded.",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
    }

    let path = std::env::var_os("CRYSTAL_NORTHSTAR_CANONICAL_STORY_SOURCE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../planning/minnesota/story.json")
        });
    let story: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("story source"))
        .expect("canonical JSON");
    fn pages_in<'a>(maps: &'a Value, label: &str) -> Option<&'a Vec<Value>> {
        maps.as_object()
            .and_then(|items| items.values().find_map(|texts| texts.get(label)))
            .and_then(Value::as_array)
    }
    let reed: Value = if runtime
        .modpack()
        .id()
        .split('+')
        .any(|part| part == "northstar-reed-v1")
    {
        serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/reed-v01/dialogue.json"
        ))
        .expect("Reed scene dialogue")
    } else {
        Value::Null
    };
    let boundary = runtime
        .modpack()
        .id()
        .split('+')
        .any(|part| part == crystal_assets::boundary_calls::MANIFEST)
        .then(|| pages_in(&story["boundary_calls_dialogue"], label))
        .flatten();
    let field_notes = runtime
        .modpack()
        .id()
        .split('+')
        .any(|part| part == "northstar-field-notes-v1");
    let encounters: Value = if field_notes {
        serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/dialogue-encounters-v01/dialogue.json"
        ))
        .expect("encounter dialogue")
    } else {
        Value::Null
    };
    let voices = runtime
        .modpack()
        .id()
        .split('+')
        .any(|part| part == "northstar-voices-v1")
        .then(|| pages_in(&story["voices"]["dialogue"], label))
        .flatten();
    let halls = runtime
        .modpack()
        .id()
        .split('+')
        .any(|part| part == "northstar-halls-v1")
        .then(|| pages_in(&story["gym_halls_dialogue"], label))
        .flatten();
    // Match the installed revision before looking up earlier lines that
    // reuse the same native text labels.
    let installed = |id: &str| runtime.modpack().id().split('+').any(|part| part == id);
    let starters = installed(crystal_assets::northstar_friend::HEADWATERS)
        .then(|| pages_in(&story["postgame_starter_dialogue"], label))
        .flatten();
    let polish = installed(crystal_assets::northstar_friend::POLISH)
        .then(|| {
            pages_in(&story["polish_world_dialogue"], label)
                .or_else(|| pages_in(&story["polish_battle_dialogue"], label))
        })
        .flatten();
    let beacon = installed(crystal_assets::northstar_friend::BEACON)
        .then(|| pages_in(&story["beacon_dialogue"], label))
        .flatten();
    let investigation = installed(crystal_assets::northstar_friend::CURRENT)
        .then(|| pages_in(&story["current_investigation"]["dialogue"], label))
        .flatten();
    // The external archive still carries the earlier scripts. Match the
    // reviewed runtime revision before falling back to pack authoring data.
    let edits: Value = if installed("northstar-echoes-v1") {
        serde_json::from_str(include_str!("../../../../../planning/minnesota/talk.json"))
            .expect("Minnesota dialogue edits")
    } else {
        Value::Null
    };
    let revised = edits.as_object().and_then(|rooms| {
        rooms
            .values()
            .chain(story["regional_talk"].as_object()?.values())
            .find_map(|room| room.get(label)?.get(1)?.as_array())
    });
    let reviewed = revised
        .or(starters)
        .or(polish)
        .or(beacon)
        .or(investigation)
        .or(halls)
        .or(voices)
        .or_else(|| {
            field_notes
                .then(|| {
                    pages_in(&story["field_notes_dialogue"], label)
                        .or_else(|| pages_in(&story["return_scenes"], label))
                        .or_else(|| pages_in(&encounters, label))
                })
                .flatten()
        })
        .or_else(|| pages_in(&reed, label))
        .or(boundary)
        .or_else(|| {
            if evidence_opens_rescue(runtime) {
                pages_in(&story["story_flow_revision"]["dialogue"], label)
            } else {
                None
            }
        });
    if let Some(pages) = reviewed.or_else(|| pages_in(&story["dialogue_overhaul"]["texts"], label))
    {
        return pages
            .iter()
            .map(|page| {
                page.as_array()
                    .expect("authored page")
                    .iter()
                    .map(|line| line.as_str().expect("native line"))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect();
    }
    let milestone = story["milestones"]
        .as_array()
        .expect("milestones")
        .iter()
        .find(|m| m["id"] == id)
        .expect("canonical scene");
    let lines = &milestone["native_texts"][label];
    if lines.is_null() {
        return milestone["dialogue_pages"]
            .as_array()
            .expect("canonical pages")
            .iter()
            .map(|p| {
                p.as_array()
                    .expect("native page")
                    .iter()
                    .map(|l| l.as_str().expect("line"))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect();
    }
    lines
        .as_array()
        .expect("canonical native lines")
        .chunks(2)
        .map(|page| {
            page.iter()
                .map(|l| l.as_str().expect("native line"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect()
}

/// Verifies each reviewed page in order in an interior conversation.
pub(super) fn assert_authored_pages(
    runtime: &CrystalRuntime,
    map: &str,
    transcript: &str,
    label: &str,
) {
    let mut rest = transcript;
    for page in canonical_pages(runtime, map, label) {
        let (_, after) = rest
            .split_once(&format!("{label}{page}\n"))
            .unwrap_or_else(|| panic!("missing {label} page {page:?}: {transcript}"));
        rest = after;
    }
}

pub(super) fn acknowledge(c: &mut VisibleShellController, id: &str, label: &str, event: &str) {
    let expected = canonical_pages(c.shell.shell.runtime(), id, label);
    let raw = c
        .shell
        .shell
        .presentation_snapshot()
        .expect("native stream");
    let Some(actual) = visible_field_dialog_pages(&raw, &c.shell) else {
        panic!(
            "missing native pages for {label}; nickname chooser: {}, text window: {}",
            c.shell.pending_name_choice.is_some(),
            raw.ui.text_window_open
        );
    };
    assert_eq!(actual, expected);
    for (page_index, page) in expected.into_iter().enumerate() {
        assert!(
            !c.shell
                .shell
                .session()
                .state()
                .flags
                .is_event_flag_set(event)
                .expect("unacknowledged event")
        );
        let s = c.snapshot().expect("visible page");
        let text = s.ui.text.expect("canonical native text");
        assert_eq!(text.label, label);
        assert_eq!(text.asm_text, Some(page));
        if let Some(directory) = std::env::var_os("CRYSTAL_NORTHSTAR_EVENTS_SAVE_DIR") {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).expect("actual dialogue capture directory");
            c.save(directory.join(format!("{label}-page-{page_index}.crystalsave")))
                .expect("save the actual reached native page");
        }
        let at = (s.overworld.map_name, s.overworld.tile);
        press(c, GameButton::Down);
        let blocked = c.snapshot().expect("dialogue owns input");
        assert_eq!((blocked.overworld.map_name, blocked.overworld.tile), at);
        assert!(
            !c.shell
                .shell
                .session()
                .state()
                .flags
                .is_event_flag_set(event)
                .expect("movement grants no progress")
        );
        press(c, GameButton::A);
    }
}
