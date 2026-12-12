//! Base Winona and Rochester's directions on evidence the player has earned.

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::grand_marais_modpack::authoring::command as c;
use crate::{CompiledGamePack, MapModule};

const WINONA: &str = "MnWinonaFieldStation";
const CLINIC: &str = "MnRochesterPokecenter1F";
const DISPATCH: &str = "EVENT_MN_DISPATCH_NOTE";
const RESCUED: &str = "EVENT_MN_ICE_CAPTIVE_RESCUED";
const READING: &str = "EVENT_MN_HEADWATERS_READING";
const REPORT: &str = "EVENT_MN_HEADWATERS_REPORT";
const SIGNAL: &str = "EVENT_MN_LIGHTHOUSE_SIGNAL";
const OLD_HARBOR_FLAG: &str = "EVENT_MN_HARBOR_INSPECTED";
const TAMARACK: &str = "MnNSETamarackPostEgg";

/// Updates the returning player's instructions while retaining receipt and gift logic.
/// Rejects missing stage anchors or malformed native pages.
pub(crate) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let dialogue = &story["journey_reminder_dialogue"];
    let mut winona = pack.data.maps.get(WINONA).context(WINONA)?.clone();
    let mut clinic = pack.data.maps.get(CLINIC).context(CLINIC)?.clone();

    add_tamarack_reply(&mut winona, dialogue, "MnWTamarackGuideReading")?;
    add_tamarack_reply(&mut winona, dialogue, "MnWTamarackGuideDispatch")?;
    let stages = program(&mut winona, TAMARACK)?;
    let harbor = branch_index(stages, OLD_HARBOR_FLAG, "MnWTamarackGuideBoundary")?;
    stages[harbor] = c("checkevent", &[SIGNAL]);
    let report = branch_index(stages, REPORT, "MnWTamarackGuideMine")?;
    stages.splice(
        report + 2..report + 2,
        branch(READING, "MnWTamarackGuideReading"),
    );
    let rescue = branch_index(stages, RESCUED, "MnWTamarackGuideStPaul")?;
    stages[rescue + 1] = c("iftrue", &["MnWTamarackGuideDispatch"]);
    stages.splice(rescue..rescue, branch(DISPATCH, "MnWTamarackGuideStPaul"));

    // Return paths that predate the guide still have their milestone checks.
    for label in [
        "MnWReminder",
        "MnWTamarackDeliveryReturn",
        "MnWTamarackSurveyReturn",
    ] {
        let rows = program(&mut winona, label)?;
        let harbor = branch_index(rows, OLD_HARBOR_FLAG, TAMARACK)?;
        rows[harbor] = c("checkevent", &[SIGNAL]);
        let report = branch_index(rows, REPORT, TAMARACK)?;
        rows.splice(report + 2..report + 2, branch(READING, TAMARACK));
    }

    for label in ["MnJourneyIvyMarks", "MnJourneyIvyDispatch"] {
        let text = add_text(&mut clinic, dialogue, label)?;
        insert(&mut clinic, label, vec![c("jumptext", &[&text])])?;
    }
    let ivy = program(&mut clinic, "MnRCDeliveryAfter")?;
    let report = branch_index(ivy, REPORT, "MnOverhaulIvyMine")?;
    ivy.splice(report + 2..report + 2, branch(READING, "MnJourneyIvyMarks"));
    let rescue = branch_index(ivy, RESCUED, "MnOverhaulIvyEllisSafe")?;
    ivy[rescue + 1] = c("iftrue", &["MnJourneyIvyDispatch"]);
    ivy.splice(rescue..rescue, branch(DISPATCH, "MnOverhaulIvyEllisSafe"));

    for room in [winona, clinic] {
        crate::northstar_story_revision::publish(pack, room)?;
    }
    Ok(())
}

fn add_tamarack_reply(room: &mut MapModule, dialogue: &Value, label: &str) -> Result<()> {
    let text = add_text(room, dialogue, label)?;
    let mut reply = program(room, "MnWTamarackGuideNorth")?.clone();
    ensure!(
        reply.get(1) == Some(&c("writetext", &["MnWTamarackGuideNorthText"])),
        "expected Tamarack's next-trip stage program"
    );
    reply[1] = c("writetext", &[&text]);
    insert(room, label, reply)
}

fn add_text(room: &mut MapModule, dialogue: &Value, label: &str) -> Result<String> {
    let text = format!("{label}Text");
    let pages: Vec<AuthoredDialoguePage> =
        serde_json::from_value(dialogue[&room.id][&text].clone())
            .with_context(|| format!("authored directions {}/{text}", room.id))?;
    ensure!(
        !room.scripts.contains_key(&text),
        "existing direction label {}/{text}",
        room.id
    );
    room.scripts
        .insert(text.clone(), authored_dialogue::compile(&pages)?);
    Ok(text)
}

fn insert(room: &mut MapModule, label: &str, rows: Vec<Value>) -> Result<()> {
    ensure!(
        !room.scripts.contains_key(label),
        "existing direction program {}/{label}",
        room.id
    );
    room.scripts.insert(label.into(), Value::Array(rows));
    Ok(())
}

fn program<'a>(room: &'a mut MapModule, label: &str) -> Result<&'a mut Vec<Value>> {
    room.scripts
        .get_mut(label)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing reminder program {}/{label}", room.id))
}

fn branch(flag: &str, target: &str) -> [Value; 2] {
    [c("checkevent", &[flag]), c("iftrue", &[target])]
}

fn branch_index(rows: &[Value], flag: &str, target: &str) -> Result<usize> {
    let expected = branch(flag, target);
    rows.windows(2)
        .position(|pair| pair == expected)
        .with_context(|| format!("missing reminder branch {flag} -> {target}"))
}
