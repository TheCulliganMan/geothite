//! Check the pages that actually made it through the story overlays.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

type Pages = BTreeMap<String, BTreeMap<String, Vec<Vec<String>>>>;

fn story() -> Result<BTreeMap<String, Pages>> {
    Ok(serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/roll-call-v01/story.json"
    ))?)
}

#[test]
fn roll_call_pages_fit_the_native_window_and_offer_both_choices() -> Result<()> {
    let story = story()?;
    for rooms in story.values() {
        for (room, labels) in rooms {
            for (label, pages) in labels {
                ensure!(!pages.is_empty(), "{room}/{label} is empty");
                for lines in pages {
                    ensure!((1..=2).contains(&lines.len()), "{room}/{label} page height");
                    for line in lines {
                        ensure!(
                            (1..=18).contains(&line.len())
                                && line.trim() == line
                                && line.bytes().all(|b| b == b' ' || b.is_ascii_graphic())
                                && !line.contains(['<', '>', '"']),
                            "{room}/{label} invalid line {line:?}"
                        );
                    }
                }
            }
        }
    }
    for (room, ask, yes, no) in [
        (
            "MnBemidji",
            "MnRollCompareAskText",
            "MnRollLightText",
            "MnRollTraceText",
        ),
        (
            "MnBoundaryIntake",
            "MnRollGuideAskText",
            "MnRollTapText",
            "MnRollHandText",
        ),
    ] {
        let texts = &story["extras"][room];
        ensure!(
            texts[ask]
                .iter()
                .flatten()
                .next_back()
                .is_some_and(|s| s.ends_with('?'))
        );
        assert_ne!(texts[yes], texts[no]);
    }
    Ok(())
}

#[test]
#[ignore = "requires CRYSTAL_ROLL_CALL_PACK"]
fn roll_call_installed_pages_match_the_script_and_preserve_questions() -> Result<()> {
    let path = std::env::var_os("CRYSTAL_ROLL_CALL_PACK").context("Roll Call archive")?;
    let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
    for rooms in story()?.values() {
        for (room, labels) in rooms {
            let map = &pack.data().maps[room];
            for (label, pages) in labels {
                let mut rows = map.scripts[label].as_array().context("text rows")?.iter();
                for (i, page) in pages.iter().enumerate() {
                    for (j, line) in page.iter().enumerate() {
                        let opcode = if j == 1 {
                            "line"
                        } else if i == 0 {
                            "text"
                        } else {
                            "para"
                        };
                        let row = rows.next().context("native line")?;
                        assert_eq!(row["command"], opcode, "{room}/{label}");
                        assert_eq!(row["args"][0], format!("\"{line}\""), "{room}/{label}");
                    }
                }
                assert_eq!(rows.len(), 1, "terminator {room}/{label}");
                if let Some(mirror) = pack.data().map_scripts.get(label) {
                    assert_eq!(mirror, &map.scripts[label], "split script {room}/{label}");
                }
            }
        }
    }
    let mut prompts = 0;
    for (room, map) in &pack.data().maps {
        if !room.starts_with("Mn") {
            continue;
        }
        for program in map.scripts.values().filter_map(Value::as_array) {
            for pair in program.windows(2) {
                if pair[0]["command"] == "writetext" && pair[1]["command"] == "yesorno" {
                    let label = pair[0]["args"][0].as_str().context("prompt label")?;
                    let rows = map.scripts[label].as_array().context("prompt")?;
                    let last = rows.iter().nth_back(1).context("last prompt line")?;
                    ensure!(
                        last["args"][0]
                            .as_str()
                            .is_some_and(|s| s.trim_matches('"').ends_with('?')),
                        "expected a question in {room}/{label}"
                    );
                    prompts += 1;
                }
            }
        }
    }
    // The 102 Keepsakes questions plus the two new decisions.
    assert_eq!(prompts, 104);
    Ok(())
}
