//! B3's paired hydraulic interlock is readable from its actual gauges and
//! bank notices. Both tributaries still have to be restored independently.
use super::{c, put, scene_text};
use crate::MapModule;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

const WEST: &str = "EVENT_MN_BASIN_WEST";
const EAST: &str = "EVENT_MN_BASIN_EAST";

pub(super) fn install(room: &mut MapModule) -> Result<()> {
    ensure!(
        room.id == "MnBoundaryCrossing"
            && room.attributes.width == 50
            && room.attributes.height == 40,
        "paired hydraulic interlock belongs to the actual B3 crossing"
    );
    for (side, own, other, x) in [
        ("West", WEST, EAST, 24),
        ("East", EAST, WEST, 72),
    ] {
        let control = format!("MnBasin{side}");
        let done = format!("{control}DoneText");
        let dispatch = format!("MnQualityBasin{side}Receipt");
        ensure!(
            room.events.bg_events.iter().any(|e| {
                e.x == x && e.y == (if side == "West" { 39 } else { 37 }) && e.script == control
            }),
            "paired interlock actual {side} control missing"
        );
        let steps = room
            .scripts
            .get_mut(&control)
            .and_then(Value::as_array_mut)
            .context("tributary control")?;
        ensure!(
            steps.iter().any(|row| *row == c("setevent", &[own]))
                && steps.iter().any(|row| *row == c("refreshmap", &[])),
            "tributary must physically open its own span first"
        );
        let last = steps.last_mut().context("tributary receipt")?;
        ensure!(
            *last == c("jumptext", &[&done]) || *last == c("sjump", &[&dispatch]),
            "tributary completion preimage changed"
        );
        // Same saved program counter; the new receipt only runs after the
        // original flag, bridge/gauge changes and map refresh.
        *last = c("sjump", &[&dispatch]);
        put(
            room,
            &dispatch,
            vec![
                c("checkevent", &[other]),
                c("iftrue", &["MnQualityBasinPairEngaged"]),
                c("jumptext", &[&done]),
            ],
        );
        // Actual individual gauges and repeat operation of a completed
        // control agree on the interlock status. No new flag or third lever.
        let high = format!("{control}High");
        let high_text = format!("{high}Text");
        put(
            room,
            &high,
            vec![
                c("checkevent", &[other]),
                c("iftrue", &["MnBasinForkPlan"]),
                c("jumptext", &[&high_text]),
            ],
        );
        // The physical bank notices are also useful after that branch is
        // completed, rather than directing the player around it repeatedly.
        let notice = format!("{control}Notice");
        let notice_text = format!("{notice}Text");
        ensure!(
            room.scripts.contains_key(&notice) && room.scripts.contains_key(&notice_text),
            "missing existing bank notice"
        );
        put(
            room,
            &notice,
            vec![
                c("checkevent", &[own]),
                c("iftrue", &[&high]),
                c("jumptext", &[&notice_text]),
            ],
        );
    }
    put(
        room,
        "MnQualityBasinPairEngaged",
        vec![
            c("playsound", &["SFX_HEAL_BELL"]),
            c("waitsfx", &[]),
            c("jumptext", &["MnQualityBasinPairEngagedText"]),
        ],
    );
    scene_text(room, "MnQualityBasinPairEngagedText")?;
    Ok(())
}
