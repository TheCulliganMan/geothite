//! St Paul pirate broadcast: the headset is a true diagnostic monitor.
//! Existing deck flags and physical indicators remain the source of truth.
use super::{Context, GameDataSet, MapModule, Result, Value, c, ensure, floor, put, text};
use crystal_core::map::BackgroundEvent;

const GUARD: &str = "EVENT_MN_RADIO_ICE_GUARD";
const TECH: &str = "EVENT_MN_RADIO_ICE_TECH";
const FIRST: &str = "EVENT_MN_RADIO_ICE_FIRST";
const SECOND: &str = "EVENT_MN_RADIO_ICE_SECOND";
const TUNED: &str = "EVENT_MN_RADIO_ICE_TUNED";
const FEED: &str = "EVENT_MN_RADIO_ICE_FEED";

pub(super) fn install(data: &GameDataSet, room: &mut MapModule) -> Result<()> {
    // Exact original headphones on the accessible north edge of the desk, not an
    // invented extra door, marker or clue hidden in a menu.
    let headphone = 45u16; // ice_broadcast/art::SYMBOLS ('h')
    ensure!(
        room.id == "MnIceStudio"
            && room.attributes.width == 9
            && room.attributes.height == 7
            && room.attributes.tileset_name == "mn_ice_studio"
            && room.blocks.get(4 * 9 + 5) == Some(&headphone),
        "studio headset source changed"
    );
    // The south apron (y10) has FLOOR permission but is isolated by the
    // foreground chair and speaker. The actual relay gallery runs directly
    // north of the desk at y7, with an open approach from the studio stair.
    // Attach the read event to the physical headset's north edge.
    let mut faces = 0;
    for x in [10, 11] {
        if floor(data, room, x, 7) && !room.events.bg_events.iter().any(|e| e.x == x && e.y == 8) {
            room.events.bg_events.push(BackgroundEvent {
                x,
                y: 8,
                event_type: "BGEVENT_READ".into(),
                script: "MnRadioHeadset".into(),
            });
            faces += 1;
        }
    }
    ensure!(faces == 2, "both reachable studio headset faces required");
    for (name, lines) in [
        (
            "MnRadioOrderText",
            &[
                "The recorder's patch diagram reads: 2 STOP TAPE. 3 LAKE LINE. 1 PREVIEW.",
                "The decks are numbered from the left. Use MIDDLE, RIGHT, LEFT. Then record.",
            ][..],
        ),
        (
            "MnRadioMiddleText",
            &[
                "The tape winds to a stop. A voice breaks off: 'This is a DRILL-'",
                "TOVA cut that word out. The warning was only a rehearsal.",
                "Deck 2 is lit. Patch the RIGHT deck, number 3.",
            ][..],
        ),
        (
            "MnRadioRightText",
            &[
                "The lake line crackles. KEEPER: The dam is safe! We have been trying to get through to the patrol.",
                "Deck 3 is lit. Now use the LEFT deck, number 1, to check the live feed.",
            ][..],
        ),
        (
            "MnRadioLeftText",
            &[
                "JOSIE: I hear the keeper clearly! Keep the line open.",
                "All three decks are lit. Use the REC button on the MASTER recorder in the northeast.",
            ][..],
        ),
        (
            "MnRadioResetText",
            &[
                "The relay buzzes. Wrong input. All three lamps go out.",
                "Start again at MIDDLE 2, then RIGHT 3, then LEFT 1.",
            ][..],
        ),
        (
            "MnRadioMasterText",
            &[
                "JOSIE: The keeper is on the live line. The original drill tape is ready.",
                "Patch the recording and keeper's voice to B8?",
            ][..],
        ),
        (
            "MnRadioPatchText",
            &[
                "The master light turns green. The two shutters in the line room rise.",
                "JOSIE: Bell is still on air. Take the studio stair at the southwest corner back to the line room, B4. Find the northeast MAIL YARD stair through the open shutters.",
            ][..],
        ),
        (
            "MnRadioRecordedText",
            &[
                "The lake line is patched through.",
                "Take the southwest studio stair back to B4. Find the northeast MAIL YARD stair through the open shutters.",
            ][..],
        ),
        (
            "MnRadioHeadsetAfterText",
            &[
                "HEADSET: The keeper is waiting on the patched line. The green REC light means it is saved.",
                "Take the southwest studio stair back to B4. Find the northeast MAIL YARD stair through the open shutters.",
            ][..],
        ),
        (
            "MnRadioHeadsetReadyText",
            &[
                "HEADSET: JOSIE: Both recordings are clear. All three deck lamps are lit.",
                "Press REC on the northeast master recorder.",
            ][..],
        ),
        (
            "MnRadioHeadsetTwoText",
            &[
                "HEADSET: The real lake keeper is connected. Decks 2 and 3 are lit.",
                "Preview the live signal on LEFT deck 1.",
            ][..],
        ),
        (
            "MnRadioHeadsetOneText",
            &[
                "HEADSET: The clipped drill tape has stopped. Only deck 2 is lit.",
                "Connect the keeper on RIGHT deck 3.",
            ][..],
        ),
        (
            "MnRadioHeadsetLockedText",
            &[
                "HEADSET: A guard has locked the signal controls.",
                "Challenge TOVA before tuning the desks.",
            ][..],
        ),
    ] {
        text(room, name, lines);
    }
    // Inspect the monitor as often as necessary, including after Continue.
    // No hidden receipt, item, or mandatory fourth switch.
    put(
        room,
        "MnRadioHeadset",
        vec![
            c("checkevent", &[TECH]),
            c("iffalse", &["MnRadioHeadsetLocked"]),
            c("checkevent", &[FEED]),
            c("iftrue", &["MnRadioHeadsetAfter"]),
            c("checkevent", &[TUNED]),
            c("iftrue", &["MnRadioHeadsetReady"]),
            c("checkevent", &[SECOND]),
            c("iftrue", &["MnRadioHeadsetTwo"]),
            c("checkevent", &[FIRST]),
            c("iftrue", &["MnRadioHeadsetOne"]),
            c("jumptext", &["MnRadioOrderText"]),
        ],
    );
    for name in [
        "MnRadioHeadsetLocked",
        "MnRadioHeadsetAfter",
        "MnRadioHeadsetReady",
        "MnRadioHeadsetTwo",
        "MnRadioHeadsetOne",
    ] {
        put(room, name, vec![c("jumptext", &[&format!("{name}Text")])]);
    }
    // Master refuses incomplete signal chains, and presents the very
    // same diagnostic as the physical headset. Keep its original cutout,
    // yes/no, FEED flag, and stable persistent green recorder block.
    let master = room
        .scripts
        .get_mut("MnRadioMaster")
        .and_then(Value::as_array_mut)
        .context("studio master")?;
    let guard = master
        .iter()
        .position(|r| r == &c("iffalse", &["MnRadioOrder"]))
        .context("original master deck gate")?;
    master[guard] = c("iffalse", &["MnRadioHeadset"]);
    // Legacy saves may contain only the old terminal TUNED receipt. Do
    // not add new gating conditions; live progression still runs the
    // exact original FIRST/SECOND chain and validates all three lamps.
    ensure!(
        master.iter().any(|r| r == &c("checkevent", &[GUARD]))
            && master.iter().any(|r| r == &c("checkevent", &[TECH]))
            && master.iter().any(|r| r == &c("setevent", &[FEED])),
        "master gate identity"
    );
    // The native LED/relay is already a meaningful physical obstacle.
    // Add distinct audible relay responses, without changing transitions.
    for (label, sound) in [
        ("MnRadioMiddle", "SFX_READ_TEXT_2"),
        ("MnRadioRight", "SFX_READ_TEXT_2"),
        ("MnRadioLeft", "SFX_GLASS_TING"),
        ("MnRadioReset", "SFX_READ_TEXT_2"),
        ("MnRadioMaster", "SFX_GLASS_TING"),
    ] {
        let rows = room
            .scripts
            .get_mut(label)
            .and_then(Value::as_array_mut)
            .with_context(|| format!("studio relay {label}"))?;
        let at = rows
            .iter()
            .position(|r| r == &c("refreshmap", &[]))
            .with_context(|| format!("stable native relay light {label}"))?
            + 1;
        rows.splice(at..at, [c("playsound", &[sound]), c("waitsfx", &[])]);
    }
    Ok(())
}
