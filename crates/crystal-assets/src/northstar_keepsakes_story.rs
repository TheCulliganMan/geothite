//! The Blue Slip. Two workers have one number on the rescue list.
//! New flags are appended in order. A missing decision retains the existing
//! response, including on saves already past the relevant part of the line.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule};

const SOURCE: &str = include_str!("../../../planning/minnesota/revisions/keepsakes-v01/story.json");
const SAT: &str = "EVENT_MN_SAT_WITH_CROOKIT";
const SLIP: &str = "EVENT_MN_SLIP_DECIDED";
const RETURNED: &str = "EVENT_MN_SLIP_RETURNED";
const ROLL: &str = "EVENT_MN_ROLL_DECIDED";
const NAMES: &str = "EVENT_MN_ROLL_NAMES";
const TAPE: &str = "EVENT_MN_TAPE_DECIDED";
const AIRED: &str = "EVENT_MN_TAPE_AIRED";
const RESCUED: &str = "EVENT_MN_SURVEY_RESTORED";

type PagesByMap = BTreeMap<String, BTreeMap<String, Vec<AuthoredDialoguePage>>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Story {
    dialogue: Value,
    extras: PagesByMap,
}

/// Install the choices, rescue count and tape playback on an Echoes pack.
///
/// Returns an error for an occupied name, invalid page, changed scene anchor
/// or a map that cannot be republished to the native script tables.
pub(crate) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let story: Story = serde_json::from_str(SOURCE)?;
    crate::northstar_journey_revision::install_dialogue_section(pack, &story.dialogue)?;
    for flag in [SAT, SLIP, RETURNED, ROLL, NAMES, TAPE, AIRED] {
        crate::northstar_lair_authoring::flag(pack, flag)?;
    }
    for (name, texts) in story.extras {
        let mut room = pack
            .data
            .maps
            .get(&name)
            .with_context(|| format!("Blue Slip map {name}"))?
            .clone();
        for (label, pages) in &texts {
            ensure!(
                label.starts_with("MnBlue")
                    && !pack.data.map_scripts.contains_key(label)
                    && !room.scripts.contains_key(label),
                "occupied story label {name}/{label}"
            );
            let body = authored_dialogue::compile(pages)
                .with_context(|| format!("native dialogue {name}/{label}"))?;
            room.scripts.insert(label.clone(), body);
        }
        match name.as_str() {
            "MnRochesterPokecenter1F" => clinic(&mut room)?,
            "MnIceRelayFloor" => relay(&mut room)?,
            "MnMinneapolisDispatcherHouse" => dispatchers(&mut room)?,
            "MnStPaulUnionDepot" => depot(&mut room)?,
            "MnBoundaryIntake" => rescue(&mut room)?,
            "MnWinonaHome1F" => supper(&mut room)?,
            "MnLeagueHallOfFame" => family(&mut room)?,
            "MnStCloud" => reactions(
                &mut room,
                "MnRefineSeraRestored",
                "MnRefineSeraRestoredText",
                &[(NAMES, "MnBlueSeraNames"), (ROLL, "MnBlueSeraNumbers")],
            )?,
            "MnIronDrillCore" => {
                reactions(
                    &mut room,
                    "MnNDrillReedAfter",
                    "MnNDrillReedAfterText",
                    &[(RETURNED, "MnBlueMineGive"), (SLIP, "MnBlueMineKeep")],
                )?;
                reactions(
                    &mut room,
                    "MnNDrillMeterAfter",
                    "MnNDrillMeterAfterText",
                    &[(NAMES, "MnBlueFinnNames"), (ROLL, "MnBlueFinnNumbers")],
                )?;
            }
            "MnDuluthHarborWorkshop" => reactions(
                &mut room,
                "MN_INTERIOR_DETAIL_HARBOR_SIGNAL_LOG",
                "MN_INTERIOR_DETAIL_HARBOR_SIGNAL_LOGText",
                &[
                    (AIRED, "MnBlueLogAir"),
                    (TAPE, "MnBlueLogPrivate"),
                    (NAMES, "MnBlueLogNames"),
                    (ROLL, "MnBlueLogNumbers"),
                ],
            )?,
            "MnStCloudStation" => {
                reactions(
                    &mut room,
                    "MnRefineReedBeforeChampion",
                    "MnArcAftermathText",
                    &[
                        (AIRED, "MnBluePlatformAir"),
                        (TAPE, "MnBluePlatformPrivate"),
                        (RETURNED, "MnBluePlatformGive"),
                        (SLIP, "MnBluePlatformKeep"),
                    ],
                )?;
                reactions(
                    &mut room,
                    "MnRefineReedAfter",
                    "MnRefineReedAfterText",
                    &[(SAT, "MnBluePillow")],
                )?;
            }
            _ => anyhow::bail!("unassigned Blue Slip location {name}"),
        }
        crate::northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

fn add(room: &mut MapModule, label: &str, body: Vec<Value>) -> Result<()> {
    ensure!(
        room.scripts
            .insert(label.into(), Value::Array(body))
            .is_none(),
        "occupied story branch {}/{label}",
        room.id
    );
    Ok(())
}

fn edit<'a>(room: &'a mut MapModule, label: &str) -> Result<&'a mut Vec<Value>> {
    room.scripts
        .get_mut(label)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing branch {label}"))
}

fn replace_reply(room: &mut MapModule, label: &str, old: &str, rows: Vec<Value>) -> Result<()> {
    let commands = edit(room, label)?;
    ensure!(
        commands.as_slice() == [c("jumptext", &[old])],
        "changed reply {label}"
    );
    *commands = rows;
    Ok(())
}

// Specific replies come first. The decision flag alone means the second
// answer was chosen. No flags means the player hasn't had this conversation.
fn reactions(room: &mut MapModule, label: &str, old: &str, cases: &[(&str, &str)]) -> Result<()> {
    let mut rows = Vec::new();
    for &(flag, branch) in cases {
        rows.extend([c("checkevent", &[flag]), c("iftrue", &[branch])]);
        add(
            room,
            branch,
            vec![c("jumptext", &[&format!("{branch}Text")])],
        )?;
    }
    rows.push(c("jumptext", &[old]));
    replace_reply(room, label, old, rows)
}

fn finish(text: &str, flags: &[&str]) -> Vec<Value> {
    let mut rows = vec![c("writetext", &[text]), c("promptbutton", &[])];
    for &flag in flags {
        rows.push(c("setevent", &[flag]));
    }
    rows.extend([c("closetext", &[]), c("end", &[])]);
    rows
}

fn ask(text: &str, yes: &str, no: &str) -> Vec<Value> {
    vec![
        c("writetext", &[text]),
        c("yesorno", &[]),
        c("iffalse", &[no]),
        c("sjump", &[yes]),
    ]
}

fn passage(text: &str, next: &str) -> Vec<Value> {
    vec![
        c("writetext", &[text]),
        c("promptbutton", &[]),
        c("sjump", &[next]),
    ]
}

fn clinic(room: &mut MapModule) -> Result<()> {
    let mut rows = vec![
        c("checkevent", &[SAT]),
        c("iftrue", &["MnBlueSeatRest"]),
        c("opentext", &[]),
    ];
    rows.extend(ask("MnArcRCAfterText", "MnBlueSeatYes", "MnBlueSeatNo"));
    replace_reply(room, "MnArcRCAfter", "MnArcRCAfterText", rows)?;
    add(
        room,
        "MnBlueSeatRest",
        vec![c("jumptext", &["MnBlueSeatRestText"])],
    )?;
    add(room, "MnBlueSeatYes", finish("MnBlueSeatYesText", &[SAT]))?;
    add(room, "MnBlueSeatNo", finish("MnBlueSeatNoText", &[]))
}

fn relay(room: &mut MapModule) -> Result<()> {
    let mut rows = vec![
        c("checkevent", &[SLIP]),
        c("iftrue", &["MnBlueLock"]),
        c("checkevent", &["EVENT_MN_ICE_HOLDING_POWER_OFF"]),
        c("iftrue", &["MnBlueLock"]),
        c("opentext", &[]),
        c("checkevent", &[SAT]),
        c("iffalse", &["MnBlueSlipAsk"]),
    ];
    rows.extend(passage("MnBluePawText", "MnBlueSlipAsk"));
    replace_reply(room, "MnNICEReedAfter", "MnNICEReedAfterText", rows)?;
    add(
        room,
        "MnBlueLock",
        vec![c("jumptext", &["MnNICEReedAfterText"])],
    )?;
    add(
        room,
        "MnBlueSlipAsk",
        ask("MnBlueSlipAskText", "MnBlueGive", "MnBlueKeep"),
    )?;
    add(
        room,
        "MnBlueGive",
        finish("MnBlueGiveText", &[RETURNED, SLIP]),
    )?;
    add(room, "MnBlueKeep", finish("MnBlueKeepText", &[SLIP]))
}

fn depot(room: &mut MapModule) -> Result<()> {
    // MINA still offers the date from either direction. Declining the date
    // skips the question, and both answers leave the manifest in hand.
    for label in ["MnFlowMinaOfferDate", "MnCentralMinaCompare"] {
        let rows = edit(room, label)?;
        ensure!(
            rows.ends_with(&[
                c("setevent", &["EVENT_MN_DEEP_BORE_MANIFEST_READ"]),
                c("closetext", &[]),
                c("end", &[])
            ]),
            "changed date acceptance {label}"
        );
        rows.pop();
        rows.push(c("sjump", &["MnBlueRoll"]));
    }
    let mut roll = vec![
        c("checkevent", &[ROLL]),
        c("iftrue", &["MnArcSPEnd"]),
        c("checkevent", &[RESCUED]),
        c("iftrue", &["MnArcSPEnd"]),
        c("opentext", &[]),
        c("checkevent", &[RETURNED]),
        c("iftrue", &["MnBlueRollGive"]),
        c("checkevent", &[SLIP]),
        c("iftrue", &["MnBlueRollKeep"]),
    ];
    roll.extend(passage("MnBlueRollOldText", "MnBlueRollAsk"));
    add(room, "MnBlueRoll", roll)?;
    for label in ["MnBlueRollGive", "MnBlueRollKeep"] {
        add(
            room,
            label,
            passage(&format!("{label}Text"), "MnBlueRollAsk"),
        )?;
    }
    add(
        room,
        "MnBlueRollAsk",
        ask("MnBlueRollAskText", "MnBlueNames", "MnBlueNumbers"),
    )?;
    add(
        room,
        "MnBlueNames",
        finish("MnBlueNamesText", &[NAMES, ROLL]),
    )?;
    add(room, "MnBlueNumbers", finish("MnBlueNumbersText", &[ROLL]))?;
    reactions(
        room,
        "MN_NSTP_MINAArcReturn",
        "MnArcMinaAfterText",
        &[
            (AIRED, "MnBlueMinaAir"),
            (TAPE, "MnBlueMinaPrivate"),
            (NAMES, "MnBlueMinaNames"),
            (ROLL, "MnBlueMinaNumbers"),
        ],
    )
}

fn rescue(room: &mut MapModule) -> Result<()> {
    let rows = edit(room, "MnVerdigrimBypass")?;
    let before = rows
        .windows(4)
        .position(|part| {
            part == [
                c("opentext", &[]),
                c("writetext", &["MnArcIntakeCrewText"]),
                c("waitbutton", &[]),
                c("closetext", &[]),
            ]
        })
        .context("intake crew count")?;
    rows.insert(before, c("scall", &["MnBlueStairs"]));
    add(
        room,
        "MnBlueStairs",
        vec![
            c("checkevent", &[NAMES]),
            c("iftrue", &["MnBlueStairsNames"]),
            c("checkevent", &[ROLL]),
            c("iftrue", &["MnBlueStairsNumbers"]),
            c("end", &[]),
        ],
    )?;
    for label in ["MnBlueStairsNames", "MnBlueStairsNumbers"] {
        let mut rows = vec![c("opentext", &[])];
        rows.extend(finish(&format!("{label}Text"), &[]));
        add(room, label, rows)?;
    }
    reactions(
        room,
        "MnFlowFinnRestored",
        "MnFlowFinnRestoredText",
        &[(ROLL, "MnBlueIver")],
    )
}

fn dispatchers(room: &mut MapModule) -> Result<()> {
    reactions(
        room,
        "MnNICEEllisAfter",
        "MnNICEEllisAfterText",
        &[(RETURNED, "MnBlueEllisGive"), (SLIP, "MnBlueEllisKeep")],
    )?;
    reactions(
        room,
        "MN_MP_DISPATCHER_PARTNERArcReturn",
        "MnArcJoAfterText",
        &[(AIRED, "MnBlueJoAir"), (TAPE, "MnBlueJoPrivate")],
    )?;

    // Anybody can listen after the rescue, including earlier saves. The
    // broadcast decision is offered once and never changes on replay.
    let mut intro = vec![
        c("faceplayer", &[]),
        c("opentext", &[]),
        c("checkevent", &[TAPE]),
        c("iftrue", &["MnBlueReplay"]),
    ];
    intro.extend(ask("MnBlueTapeAskText", "MnBluePlay", "MnBlueSkip"));
    replace_reply(
        room,
        "MN_MP_RESCUED_DISPATCHERArcReturn",
        "MnArcEllisAfterText",
        intro,
    )?;
    add(
        room,
        "MnBlueReplay",
        ask("MnBlueReplayText", "MnBluePlay", "MnBlueSkip"),
    )?;
    add(room, "MnBlueSkip", finish("MnArcEllisAfterText", &[]))?;
    let mut rows = vec![
        c("checkevent", &[NAMES]),
        c("iftrue", &["MnBlueTapeNames"]),
        c("checkevent", &[ROLL]),
        c("iftrue", &["MnBlueTapeNumbers"]),
    ];
    rows.extend(passage("MnBlueTapeLegacyText", "MnBlueInterview"));
    add(room, "MnBluePlay", rows)?;
    for label in ["MnBlueTapeNames", "MnBlueTapeNumbers"] {
        add(
            room,
            label,
            passage(&format!("{label}Text"), "MnBlueInterview"),
        )?;
    }
    let mut interview = vec![
        c("writetext", &["MnBlueTapeReedText"]),
        c("promptbutton", &[]),
        c("checkevent", &[TAPE]),
        c("iftrue", &["MnBlueFinal"]),
    ];
    interview.extend(ask("MnBlueTapeAskAirText", "MnBlueAir", "MnBluePrivate"));
    add(room, "MnBlueInterview", interview)?;
    add(room, "MnBlueAir", finish("MnBlueAirText", &[AIRED, TAPE]))?;
    add(room, "MnBluePrivate", finish("MnBluePrivateText", &[TAPE]))?;
    add(room, "MnBlueFinal", finish("MnBlueFinalText", &[]))
}

fn supper(room: &mut MapModule) -> Result<()> {
    let rows = edit(room, "MnWinonaReturnForSupper")?;
    ensure!(
        *rows == passage("MnWinonaChampionRestText", "MnWinonaRestAtHome"),
        "changed supper"
    );
    rows.splice(
        0..0,
        [c("checkevent", &[AIRED]), c("iftrue", &["MnBlueMom"])],
    );
    add(
        room,
        "MnBlueMom",
        passage("MnBlueMomText", "MnWinonaRestAtHome"),
    )
}

fn family(room: &mut MapModule) -> Result<()> {
    let rows = edit(room, "MN_INTERIOR_ELY_FAMILY_PHOTO")?;
    ensure!(
        rows.starts_with(&[
            c("faceplayer", &[]),
            c("opentext", &[]),
            c("writetext", &["MN_INTERIOR_ELY_FAMILY_PHOTOInteriorText"])
        ]),
        "changed Ely family"
    );
    rows.splice(
        1..1,
        [c("checkevent", &[AIRED]), c("iftrue", &["MnBlueHall"])],
    );
    add(room, "MnBlueHall", vec![c("jumptext", &["MnBlueHallText"])])
}

#[cfg(test)]
mod tests {
    use super::{PagesByMap, SOURCE, Story};
    use crate::authored_dialogue;

    #[test]
    fn keepsakes_story_pages_fit_the_text_box() {
        let story: Story = serde_json::from_str(SOURCE).expect("Blue Slip story");
        let dialogue: PagesByMap = serde_json::from_value(story.dialogue).expect("dialogue");
        for (map, labels) in dialogue.into_iter().chain(story.extras) {
            for (label, pages) in labels {
                authored_dialogue::compile(&pages).unwrap_or_else(|e| panic!("{map}/{label}: {e}"));
            }
        }
    }
}
