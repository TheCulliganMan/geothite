//! Hand over the dispatch evidence in person and let museum hosts run their exhibits.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::grand_marais_modpack::authoring::command;
use crate::{CompiledGamePack, MapModule, gym_scripts, northstar_story_revision};

const NOTE: &str = "EVENT_MN_DISPATCH_NOTE";
const RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const POWER_OFF: &str = "EVENT_MN_ICE_HOLDING_POWER_OFF";
const VOSS_BEATEN: &str = "EVENT_MN_ICE_ENFORCER_DEFEATED";
const MILL_HOST: &str = "MN_MP_FOUNDRYMUSEUM_HOST";
const MILL_DONE: &str = "EVENT_MN_MILL_MODEL_COMPLETE";
const FLOOD_HOST: &str = "MN_SPX_RIVER_HOST";
const FLOOD_DONE: &str = "EVENT_MN_FLOOD_CHART_COMPLETE";

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    for name in [
        "MnMinneapolisDispatchOffice",
        "MnMinneapolisDispatcherHouse",
        "MnMinneapolisFoundryMuseum",
        "MnStPaulCivicMuseum",
    ] {
        let mut room = pack.data.maps.get(name).context(name)?.clone();
        match name {
            "MnMinneapolisDispatchOffice" => rescue(script(&mut room, "MnMPCellLatch")?)?,
            "MnMinneapolisDispatcherHouse" => {
                home(script(&mut room, "MN_MP_RESCUED_DISPATCHER")?)?;
            }
            _ => {
                exhibits(&mut room)?;
                gym_scripts::finish(pack, &mut room)?;
            }
        }
        northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

fn script<'a>(room: &'a mut MapModule, label: &str) -> Result<&'a mut Vec<Value>> {
    room.scripts
        .get_mut(label)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing metro script {label}"))
}

// Ellis hands over his sketch while he pauses at the desk. Commit the two
// flags together on the accepted branch, after his departure has finished.
fn rescue(rows: &mut Vec<Value>) -> Result<()> {
    ensure!(
        rows.contains(&command("checkevent", &[POWER_OFF]))
            && rows.contains(&command("checkevent", &[VOSS_BEATEN]))
            && rows.contains(&command("writetext", &["MnFlowEllisAtDeskText"]))
            && rows.ends_with(&[command("setevent", &[RESCUED]), command("end", &[])]),
        "expected Ellis's rescue and departure"
    );
    rows.insert(rows.len() - 1, command("setevent", &[NOTE]));
    Ok(())
}

// A returning player can already have rescued Ellis without visiting his desk.
fn home(rows: &mut Vec<Value>) -> Result<()> {
    let tail = [
        command("opentext", &[]),
        command("writetext", &["MnNICEEllisQuestText"]),
        command("promptbutton", &[]),
        command("closetext", &[]),
        command("end", &[]),
    ];
    ensure!(
        rows.contains(&command("checkevent", &[NOTE]))
            && rows.contains(&command("checkevent", &[RESCUED]))
            && rows.contains(&command("checkevent", &[POWER_OFF]))
            && rows.ends_with(&tail),
        "expected Ellis's pending sketch"
    );
    let start = rows.len() - tail.len();
    rows.insert(rows.len() - 2, command("setevent", &[NOTE]));
    rows.splice(
        start..start,
        [
            command("checkevent", &[VOSS_BEATEN]),
            command("iffalse", &["MnNICEHomeEnd"]),
        ],
    );
    Ok(())
}

fn exhibits(room: &mut MapModule) -> Result<()> {
    if room.id == "MnStPaulCivicMuseum" {
        reward_after_quiz(script(room, FLOOD_HOST)?, FLOOD_DONE, "MN_SPX_RIVERDone")?;
        continue_after_answer(script(room, "MnFloodSolved")?, FLOOD_HOST)?;
    } else {
        let resume = "MnMPExpansionMillTrailDone";
        reward_after_quiz(script(room, MILL_HOST)?, MILL_DONE, resume)?;
        // A display can still start either step. The host also offers every
        // unfinished step directly, including after a cancelled menu.
        *script(room, resume)? = vec![
            command("checkevent", &[MILL_DONE]),
            command("iftrue", &["MnMillDone"]),
            command("checkevent", &["EVENT_MN_MILL_MODEL_POWER"]),
            command("iffalse", &["MnMillWheel"]),
            command("checkevent", &["EVENT_MN_MILL_MODEL_GRAIN"]),
            command("iffalse", &["MnMillGrain"]),
            command("sjump", &["MnMillDoor"]),
        ];
        for label in ["MnMillWheelReady", "MnMillGrainReady"] {
            continue_after_answer(script(room, label)?, resume)?;
        }
        continue_after_answer(script(room, "MnMillSolved")?, MILL_HOST)?;
    }
    Ok(())
}

// Keep the once-only check, the original prize, and the full-PACK branch.
// Old saves which already collected the prize can still play the quiz.
fn reward_after_quiz(rows: &mut Vec<Value>, complete: &str, resume: &str) -> Result<()> {
    let start = rows
        .iter()
        .position(|row| row == &command("iftrue", &[resume]))
        .context("museum reward guard")?
        + 1;
    let end = rows
        .iter()
        .position(|row| row["command"] == "giveitem")
        .context("museum prize")?;
    ensure!(
        end == start + 6
            && rows[start..end]
                .as_chunks::<2>()
                .0
                .iter()
                .all(|[check, branch]| {
                    check["command"] == "checkevent" && branch["command"] == "iffalse"
                }),
        "expected three outdoor readings"
    );
    rows.splice(
        start..end,
        [
            command("checkevent", &[complete]),
            command("iffalse", &[resume]),
        ],
    );
    Ok(())
}

fn continue_after_answer(rows: &mut [Value], next: &str) -> Result<()> {
    ensure!(
        rows.ends_with(&[command("closetext", &[]), command("end", &[])]),
        "expected museum answer"
    );
    rows[rows.len() - 1] = command("sjump", &[next]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use crate::grand_marais_modpack::authoring::command;

    #[test]
    fn ellis_gives_the_sketch_only_on_release_or_the_pending_home_visit() -> Result<()> {
        let mut office = vec![
            command("checkevent", &[super::POWER_OFF]),
            command("iffalse", &["MnNICEPowerLocked"]),
            command("checkevent", &[super::VOSS_BEATEN]),
            command("iffalse", &["MnMPCellLocked"]),
            command("yesorno", &[]),
            command("iffalse", &["MnMPCellDeclined"]),
            command("writetext", &["MnFlowEllisAtDeskText"]),
            command("setevent", &[super::RESCUED]),
            command("end", &[]),
        ];
        let accepted = office[..office.len() - 1].to_vec();
        super::rescue(&mut office)?;
        assert!(office.starts_with(&accepted));
        assert!(office.ends_with(&[command("setevent", &[super::NOTE]), command("end", &[])]));

        let mut home = vec![
            command("checkevent", &[super::NOTE]),
            command("iftrue", &["MnNICEEllisAfter"]),
            command("checkevent", &[super::RESCUED]),
            command("iffalse", &["MnNICEHomeEnd"]),
            command("checkevent", &[super::POWER_OFF]),
            command("iffalse", &["MnNICEHomeEnd"]),
            command("opentext", &[]),
            command("writetext", &["MnNICEEllisQuestText"]),
            command("promptbutton", &[]),
            command("closetext", &[]),
            command("end", &[]),
        ];
        let pending = home[..6].to_vec();
        super::home(&mut home)?;
        assert!(home.starts_with(&pending));
        assert_eq!(home[6], command("checkevent", &[super::VOSS_BEATEN]));
        assert_eq!(home[7], command("iffalse", &["MnNICEHomeEnd"]));
        assert!(home.ends_with(&[
            command("promptbutton", &[]),
            command("setevent", &[super::NOTE]),
            command("closetext", &[]),
            command("end", &[]),
        ]));
        Ok(())
    }

    #[test]
    fn museum_claim_requires_completion_and_retains_failed_inventory_retry() -> Result<()> {
        let mut rows = vec![
            command("checkevent", &["PAID"]),
            command("iftrue", &["Resume"]),
        ];
        for label in ["First", "Second", "Third"] {
            rows.extend([
                command("checkevent", &[label]),
                command("iffalse", &["Need"]),
            ]);
        }
        let prize = [
            command("giveitem", &["MAGNET", "1"]),
            command("iffalse", &["Full"]),
            command("setevent", &["PAID"]),
        ];
        rows.extend_from_slice(&prize);
        super::reward_after_quiz(&mut rows, super::MILL_DONE, "Resume")?;
        assert_eq!(
            rows[..4],
            [
                command("checkevent", &["PAID"]),
                command("iftrue", &["Resume"]),
                command("checkevent", &[super::MILL_DONE]),
                command("iffalse", &["Resume"]),
            ]
        );
        assert_eq!(rows[4..], prize);
        Ok(())
    }
}
