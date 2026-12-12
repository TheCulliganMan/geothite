//! Earned routes and preparation inside the Northstar gym courses.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, authored_town_publication};

const AIRWORKS: &str = "MnStCloudGym";
const LAKE: &str = "MnBrainerdGym";
const ST_PAUL: &str = "MnStPaulGym";
const HALLEN: &str = "EVENT_MN_GYM_5_TRAINER_2_DEFEATED";
const WIND: &str = "EVENT_MN_GYM_5_DEFEATED";
const LORLA: &str = "EVENT_MN_GYM_6_TRAINER_1_DEFEATED";
const BRAVEL: &str = "EVENT_MN_GYM_6_TRAINER_2_DEFEATED";
const LAKE_BADGE: &str = "EVENT_MN_GYM_6_DEFEATED";

type RoomDialogue = BTreeMap<String, Vec<AuthoredDialoguePage>>;

/// Installs the earned Airworks catwalk, Brainerd's shore practice, and
/// directions for the already-open St. Paul center hall.
///
/// Rejects an unexpected room or missing course dialogue before publication.
pub(crate) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let dialogue: BTreeMap<String, RoomDialogue> =
        serde_json::from_value(story["gym_course_dialogue"].clone())
            .context("Gym course dialogue")?;
    ensure!(dialogue.len() == 3, "three gym course rooms");
    for id in [AIRWORKS, LAKE, ST_PAUL] {
        let mut room = pack
            .data
            .maps
            .get(id)
            .with_context(|| format!("gym course {id}"))?
            .clone();
        let labels: &[&str] = match id {
            AIRWORKS => {
                open_airworks_catwalk(&mut room)?;
                &["MnStCloudGymLeaderWonText", "MnStCloudGymProgressBadgeText"]
            }
            LAKE => {
                open_shore_practice(&mut room)?;
                &[
                    "MnBrainerdGymGuideText",
                    "MnBrainerdShoreWestText",
                    "MnBrainerdShoreEastText",
                    "MnBrainerdShoreCareText",
                    "MnBrainerdShoreRestedText",
                ]
            }
            _ => &[
                "MnStPaulGymProgressArchiveText",
                "MnStPaulGymProgressWorkshopText",
            ],
        };
        let texts = dialogue.get(id).context("gym course room dialogue")?;
        ensure!(
            texts.len() == labels.len() && labels.iter().all(|label| texts.contains_key(*label)),
            "unexpected gym course dialogue in {id}"
        );
        install_dialogue(&mut room, texts)?;
        room.script_text_bodies = crate::parse_script_text_bodies(id, &room.scripts)?;
        if id != ST_PAUL {
            room.script_flag_commands = crate::parse_script_flag_commands(id, &room.scripts)?;
            room.script_control_commands = crate::parse_script_control_commands(id, &room.scripts)?;
        }
        if id == LAKE {
            room.script_text_commands = crate::parse_script_text_commands(id, &room.scripts)?;
            room.script_runtime_commands = crate::parse_script_runtime_commands(id, &room.scripts)?;
        }
        authored_town_publication::replace(pack, room)?;
    }
    Ok(())
}

fn open_airworks_catwalk(room: &mut MapModule) -> Result<()> {
    const REFRESH: &str = "MnStCloudGymRefreshGates";
    let refresh = room
        .scripts
        .get(REFRESH)
        .and_then(Value::as_array)
        .context("Airworks refresh")?;
    let leader = room
        .scripts
        .get("MnStCloudGymLeader")
        .and_then(Value::as_array)
        .context("Saven's battle")?;
    ensure!(
        room.map_script_section_commands
            .iter()
            .any(|row| { row.command == "callback" && row.args == ["MAPCALLBACK_TILES", REFRESH] })
            && leader
                .windows(2)
                .any(|rows| rows == [command("setevent", &[WIND]), command("scall", &[REFRESH]),]),
        "the catwalk must open on a win and on map resume"
    );
    let gates = [4, 5, 6, 7].map(|index| format!("{AIRWORKS}V2Gate{index}"));
    ensure!(
        gates
            .iter()
            .all(|gate| refresh.contains(&command("scall", &[gate]))),
        "Airworks refresh must visit all four catwalk gates"
    );
    for gate in gates {
        let open = format!("{gate}Open");
        let closed = format!("{gate}Closed");
        let rows = room
            .scripts
            .get_mut(&gate)
            .and_then(Value::as_array_mut)
            .with_context(|| format!("Airworks gate {gate}"))?;
        ensure!(
            rows.as_slice()
                == [
                    command("checkevent", &[HALLEN]),
                    command("iffalse", &[&closed]),
                    command("sjump", &[&open]),
                ],
            "unexpected Airworks gate {gate}"
        );
        rows.splice(
            0..0,
            [command("checkevent", &[WIND]), command("iftrue", &[&open])],
        );
    }
    Ok(())
}

fn open_shore_practice(room: &mut MapModule) -> Result<()> {
    const GUIDE: &str = "MnBrainerdGymCircuitBeforeChampion";
    const WEST_WON: &str = "MnBrainerdShoreWestWon";
    const CARE: &str = "MnBrainerdShoreCare";
    const END: &str = "MnBrainerdShoreEnd";
    let body = room
        .scripts
        .get_mut(GUIDE)
        .and_then(Value::as_array_mut)
        .context("Brainerd guide")?;
    let normal = command("jumptextfaceplayer", &["MnBrainerdGymGuideText"]);
    ensure!(
        body.as_slice()
            == [
                command("checkevent", &[LAKE_BADGE]),
                command("iftrue", &["MnBadgeBattleGuideBadge"]),
                normal.clone(),
            ],
        "unexpected before-badge Brainerd guide"
    );
    body.truncate(2);
    body.extend([
        command("checkevent", &[LORLA]),
        command("iftrue", &[WEST_WON]),
        command("checkevent", &[BRAVEL]),
        command("iffalse", &["MnBrainerdShoreStart"]),
        command("jumptextfaceplayer", &["MnBrainerdShoreWestText"]),
    ]);
    for (label, rows) in [
        ("MnBrainerdShoreStart", json!([normal])),
        (
            WEST_WON,
            json!([
                command("checkevent", &[BRAVEL]),
                command("iftrue", &[CARE]),
                command("jumptextfaceplayer", &["MnBrainerdShoreEastText"]),
            ]),
        ),
        (
            CARE,
            json!([
                command("opentext", &[]),
                command("writetext", &["MnBrainerdShoreCareText"]),
                command("yesorno", &[]),
                command("iffalse", &[END]),
                command("special", &["HealParty"]),
                command("writetext", &["MnBrainerdShoreRestedText"]),
                command("waitbutton", &[]),
                command("sjump", &[END]),
            ]),
        ),
        (END, json!([command("closetext", &[]), command("end", &[])])),
    ] {
        ensure!(
            room.scripts.insert(label.into(), rows).is_none(),
            "occupied shore program {label}"
        );
    }
    Ok(())
}

fn install_dialogue(room: &mut MapModule, dialogue: &RoomDialogue) -> Result<()> {
    for (label, pages) in dialogue {
        let mut body = authored_dialogue::compile(pages)
            .with_context(|| format!("course text {}/{label}", room.id))?;
        if let Some(previous) = room.scripts.get(label) {
            let (ending, lines) = previous
                .as_array()
                .and_then(|rows| rows.split_last())
                .context("existing gym course text")?;
            ensure!(
                matches!(ending["command"].as_str(), Some("done" | "prompt"))
                    && lines.iter().all(|row| matches!(
                        row["command"].as_str(),
                        Some("text" | "line" | "para" | "cont")
                    )),
                "gym course text would replace a script: {label}"
            );
            *body
                .as_array_mut()
                .and_then(|rows| rows.last_mut())
                .expect("compiler emits a terminator") = ending.clone();
        }
        room.scripts.insert(label.clone(), body);
    }
    Ok(())
}
