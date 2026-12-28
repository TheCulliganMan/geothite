//! The existing physical directories in the mail works name the actual lift
//! plates. Their advice follows earned door/breaker receipts rather than
//! sending a player with the pass back through the completed annex.
use super::{c, put, text};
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
    text(
        room,
        "MnRadioDirectoryText",
        &[
            "B1 SORTING: CREW PASS NEEDED.",
            "Northwest stair marked B2 leads to Exchange.",
            "Take its far north LIFT A to reach the upper sorting annex. LIFT B at the east wall enters the vault office.",
        ],
    );
    text(
        room,
        "MnQualityMailPassText",
        &[
            "B1 SORTING: PASS ACCEPTED.",
            "The red shutter is open. Take southeast LIFT C to the east Exchange bay. Find ROOK at the breaker.",
        ],
    );
    text(
        room,
        "MnQualityMailRookText",
        &[
            "B1 SORTING: BREAKER OFF.",
            "LIFT C leads to the east Exchange bay. Use the breaker beside ROOK to power the studio.",
        ],
    );
    text(
        room,
        "MnQualityMailPowerText",
        &[
            "B1 SORTING: STUDIO POWER ON.",
            "Use southwest LIFT D to the vault. Take the north B4 stair to the radio line room.",
        ],
    );
    text(
        room,
        "MnRadioSorterText",
        &[
            "Take the northwest stair marked B2. From Exchange, take the far northwest LIFT A.",
            "That leads to the upper sorting annex. LIFT B at its east wall takes you to PAX and the crew pass.",
        ],
    );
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
    text(room,"MnRadioSorterPassText",&[
        "You've got the pass! The southeast red shutter is open. Take LIFT C to the east Exchange bay. Battle ROOK beside the breaker.",
    ]);
    text(room,"MnRadioSorterRookText",&[
        "ROOK's gone, but the studio is still dark. Take southeast LIFT C. Stand where ROOK stood and face north to switch on the breaker.",
    ]);
    text(
        room,
        "MnRadioSorterReadyText",
        &[
            "The studio has power. Southwest LIFT D leads back to the vault. Take its north B4 stair.",
        ],
    );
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
    text(
        room,
        "MnRadioTubeText",
        &[
            "B2 EXCHANGE: CREW PASS NEEDED.",
            "Follow this west bank of sorting tubes to LIFT A in the northwest. It reaches the upper sorting annex on B1.",
        ],
    );
    text(
        room,
        "MnQualityTubePassText",
        &[
            "B2 EXCHANGE: PASS ACCEPTED.",
            "If the east bay is still cut off, take the south stair back to B1. The southeast LIFT C reaches ROOK and the breaker.",
        ],
    );
    text(
        room,
        "MnQualityTubeRookText",
        &[
            "B2 EXCHANGE: BREAKER OFF.",
            "The east bay breaker must be on. Use LIFT C from B1 if the dividing gate is shut.",
        ],
    );
    text(
        room,
        "MnQualityTubePowerText",
        &[
            "B2 EXCHANGE: STUDIO POWER ON.",
            "The dividing gate is open. Take the north-center stair marked B3. Follow B4 to the broadcast line room.",
        ],
    );
    text(
        room,
        "MnRadioPoweredText",
        &[
            "The gate slides up. The green B4 lamp comes on!",
            "Follow the open corridor to the north-center stair marked B3. Inside the vault, take the stair marked B4.",
        ],
    );
    Ok(())
}
