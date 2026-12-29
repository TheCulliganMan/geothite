//! The existing physical directories in the mail works name the actual lift
//! plates. Their advice follows earned door/breaker receipts rather than
//! sending a player with the pass back through the completed annex.
use super::{c, put, scene_text};
use crate::MapModule;
use anyhow::{Result, ensure};

const PASS: &str = "EVENT_MN_RADIO_ICE_PASS";
const ROOK: &str = "EVENT_MN_RADIO_ICE_ROOK";
const POWER: &str = "EVENT_MN_RADIO_ICE_POWER";

fn guard(
    room: &MapModule,
    bank: &str,
    tiles: &[(usize, usize, u16)],
    event: (u16, u16, &str),
) -> Result<()> {
    ensure!(
        room.attributes.tileset_name == bank
            && (room.attributes.width, room.attributes.height) == (17, 13)
            && tiles
                .iter()
                .all(|&(x, y, id)| room.blocks.get(y * 17 + x) == Some(&id))
            && room
                .events
                .bg_events
                .iter()
                .any(|e| (e.x, e.y, e.script.as_str()) == event),
        "mail directory no longer matches actual stair/desk addresses"
    );
    Ok(())
}
fn directory(room: &mut MapModule, base: &str, unlocked: &str, ready: &str, powered: &str) {
    put(
        room,
        base,
        vec![
            c("checkevent", &[POWER]),
            c("iftrue", &[powered]),
            c("checkevent", &[ROOK]),
            c("iftrue", &[ready]),
            c("checkevent", &[PASS]),
            c("iftrue", &[unlocked]),
            c("jumptext", &[&format!("{base}Text")]),
        ],
    );
    for branch in [unlocked, ready, powered] {
        put(
            room,
            branch,
            vec![c("jumptext", &[&format!("{branch}Text")])],
        );
    }
}
pub(super) fn sorting(room: &mut MapModule) -> Result<()> {
    // Actual B1 NW plate is '1' (B2), not 'A'. The A lift seen in the
    // upper sorting annex is the destination of B2's far northwest lift.
    guard(
        room,
        "mn_depot_sorting",
        &[
            (1, 1, 7),
            (11, 1, 11),
            (15, 3, 12),
            (14, 9, 13),
            (2, 9, 14),
            (3, 5, 17),
        ],
        (6, 11, "MnRadioDirectory"),
    )?;
    directory(
        room,
        "MnRadioDirectory",
        "MnQualityMailPass",
        "MnQualityMailRook",
        "MnQualityMailPower",
    );
    scene_text(room, "MnQualityMailPassText")?;
    scene_text(room, "MnQualityMailRookText")?;
    scene_text(room, "MnQualityMailPowerText")?;
    // The clerk is already in B1 Sorting, not in the vault. His retry
    // dialogue must describe the player's next step from this exact room.
    // The physical directory already handles the same three earned receipts.
    let clerk=room.scripts.get("MN_RADIO_SORTER").and_then(serde_json::Value::as_array);
    ensure!(clerk.is_some_and(|r|r==&vec![
        c("checkevent",&[POWER]),c("iftrue",&["MnRadioSorterReady"]),
        c("checkevent",&[PASS]),c("iftrue",&["MnRadioSorterPass"]),
        c("jumptextfaceplayer",&["MnRadioSorterText"]),
    ]),"actual Sorting clerk receipt order");
    put(room,"MN_RADIO_SORTER",vec![
        c("checkevent",&[POWER]),c("iftrue",&["MnRadioSorterReady"]),
        c("checkevent",&[ROOK]),c("iftrue",&["MnRadioSorterRook"]),
        c("checkevent",&[PASS]),c("iftrue",&["MnRadioSorterPass"]),
        c("jumptextfaceplayer",&["MnRadioSorterText"]),
    ]);
    put(room,"MnRadioSorterRook",vec![c("jumptextfaceplayer",&["MnRadioSorterRookText"])]);
    scene_text(room, "MnRadioSorterRookText")?;
    Ok(())
}
pub(super) fn exchange(room: &mut MapModule) -> Result<()> {
    guard(
        room,
        "mn_depot_exchange",
        &[(1, 1, 11), (7, 1, 8), (14, 1, 13), (2, 5, 17), (13, 6, 20)],
        (4, 11, "MnRadioTube"),
    )?;
    directory(
        room,
        "MnRadioTube",
        "MnQualityTubePass",
        "MnQualityTubeRook",
        "MnQualityTubePower",
    );
    scene_text(room, "MnQualityTubePassText")?;
    scene_text(room, "MnQualityTubeRookText")?;
    scene_text(room, "MnQualityTubePowerText")?;
    Ok(())
}
