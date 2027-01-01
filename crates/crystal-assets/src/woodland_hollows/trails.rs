//! A solved clue opens a short footpath at the back of a thicket.
//! Both lanes lead in. On return the player stands beyond either trigger.

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::{CEDAR, CLAY, FEN, Hollow, ROOT, TALE, WILLOW, WOODS};
use crate::GameDataSet;
use crate::runtime_script_authoring::{command as op, preserve_prompt, scene_pages};

fn rows<'a>(data: &'a mut GameDataSet, label: &str) -> Result<&'a mut Vec<Value>> {
    data.map_scripts
        .get_mut(label)
        .and_then(Value::as_array_mut)
        .with_context(|| format!("missing woodland script {label}"))
}

fn trail(data: &mut GameDataSet, hollow: &Hollow) -> Result<()> {
    let id = hollow.id;
    let enter = format!("{id}Enter");
    let open = format!("{id}Open");
    let stay = format!("{id}Stay");
    let [x, y] = hollow.entrance.map(|v| v.to_string());
    let label = data.maps[hollow.parent]
        .attributes
        .map_events_label
        .clone()
        .context("woodland event label")?;
    let events = rows(data, &label)?;
    let at = events
        .iter()
        .position(|row| row["command"] == "def_bg_events")
        .context("end of woodland step triggers")?;
    for lane in [hollow.entrance[0] + 1, hollow.entrance[0]] {
        events.insert(
            at,
            op("coord_event", &[&lane.to_string(), &y, "-1", &enter]),
        );
    }
    data.map_scripts
        .insert(stay.clone(), json!([op("end", &[])]));
    data.map_scripts.insert(
        enter,
        json!([
            op("checkevent", &[hollow.ready]),
            op("iffalse", &[&stay]),
            op("warp", &[hollow.constant, "12", "17"]),
            op("end", &[]),
        ]),
    );
    // A single native patch of short grass. No service door, warp carpet,
    // sign or marker appears on the trail before or after the discovery.
    data.map_scripts.insert(
        open.clone(),
        json!([
            op("checkevent", &[hollow.ready]),
            op("iffalse", &[&stay]),
            op("changeblock", &[&x, &y, "2"]),
            op("end", &[]),
        ]),
    );
    let restore = match hollow.parent {
        FEN => "MnFenRestoreTerrain",
        WOODS => "MnWillowLanding",
        _ => "MnTaleTerrain",
    };
    rows(data, restore)?.insert(0, op("scall", &[&open]));
    Ok(())
}

pub(super) fn openings(data: &mut GameDataSet) -> Result<()> {
    let callbacks = data.maps[WOODS]
        .attributes
        .map_scripts_label
        .clone()
        .context("lower river callbacks")?;
    rows(data, &callbacks)?.push(op("callback", &["MAPCALLBACK_TILES", "MnWillowLanding"]));
    data.map_scripts
        .insert("MnWillowLanding".into(), json!([op("endcallback", &[])]));
    for hollow in [&CLAY, &CEDAR, &ROOT, &WILLOW] {
        trail(data, hollow)?;
    }
    // Keep the trail terrain and survey callbacks. The former encounter
    // callbacks now run only in their respective side rooms.
    for (map, old) in [
        (TALE, ["MnTaleObjects", "MnTaleNewVisit"]),
        (FEN, ROOT.callbacks),
        (WOODS, WILLOW.callbacks),
    ] {
        let label = data.maps[map]
            .attributes
            .map_scripts_label
            .clone()
            .context("woodland script section")?;
        rows(data, &label)?.retain(|row| {
            row["command"] != "callback"
                || !row["args"][1].as_str().is_some_and(|s| old.contains(&s))
        });
    }
    for label in CLAY.callbacks {
        // The paired callbacks were chained. The ox's routines now finish
        // without manipulating a second actor in an unrelated clearing.
        for entry in [label.to_owned(), format!("{label}Hide")] {
            let commands = rows(data, &entry)?;
            let last = commands.last_mut().context("woodland visibility branch")?;
            *last = op("sjump", &["MnTaleCallbackEnd"]);
        }
    }
    // The visitor still sees the log roll and the hand save the seedling.
    // The creature itself stays out of sight behind the brush.
    rows(data, "MnTalePath")?.retain(|row| {
        !matches!(
            row["args"][0].as_str(),
            Some("MnTaleKeeperAtLog" | "MnTaleKeeperReturnsToCamp" | "MN_TALE_BUNJANT")
        )
    });
    for obsolete in [
        "MnTaleObjects",
        "MnTaleNewVisit",
        "MnTaleKeeperAtLog",
        "MnTaleKeeperReturnsToCamp",
    ] {
        data.map_scripts.remove(obsolete);
    }
    let reveal = rows(data, "MnTaleReveal")?;
    reveal.retain(|row| row["command"] != "appear");
    let at = reveal
        .iter()
        .position(|row| row["command"] == "end")
        .context("return from trail worker")?;
    reveal.splice(
        at..at,
        [
            op("scall", &["MnBlueClayHollowOpen"]),
            op("scall", &["MnCedarHollowOpen"]),
            op("refreshmap", &[]),
        ],
    );
    // MnFenOpenPath already refreshes the map after restoring its terrain.
    let fen = rows(data, "MnFenRecognizeLayers")?;
    let end = fen
        .iter()
        .position(|row| row["args"][0] == "MnFenOpenPath")
        .context("opening the pine gap")?;
    fen.truncate(end + 1);
    fen.push(op("sjump", &["MnFenTrailOpened"]));

    // Keep the original capture, retry and decline branches and their offsets.
    for row in rows(data, CLAY.actor)? {
        if row["command"] == "loadwildmon" && row["args"][0] == "BABEHEMOTH" {
            row["args"][1] = "50".into();
        }
    }
    for (label, text) in [
        ("MnTaleText_ox_reveal", "MnBellReunionText"),
        ("MnTaleText_ox_ask", "MnBellBattleText"),
        ("MnTaleText_worker_log_account", "MnHollowsWorkerText"),
        ("MnTaleText_worker_after", "MnHollowsPieText"),
        ("MnTaleText_retry", "MnHollowsRetryText"),
        ("MnFenText_hollow_open", "MnHollowsFenText"),
        ("MnFenText_retreat", "MnHollowsMittenText"),
        ("MnPepinText_operator_compare", "MnHollowsSkipperText"),
        ("MnPepinText_operator_complete", "MnHollowsLandingText"),
        ("MnPepinText_retreat", "MnHollowsWakeText"),
    ] {
        let original = data
            .map_scripts
            .get_mut(label)
            .context("woodland conversation")?;
        let mut revised = scene_pages(text)?;
        preserve_prompt(original, &mut revised)?;
        *original = revised;
    }
    Ok(())
}
