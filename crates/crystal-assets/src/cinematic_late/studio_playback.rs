//! St Paul pirate broadcast: the headset is a true diagnostic monitor.
//! Existing deck flags and physical indicators remain the source of truth.
use super::{Context, GameDataSet, MapModule, Result, Value, c, ensure, floor, put, scene_text};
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
    for name in [
        "MnRadioHeadsetAfterText",
        "MnRadioHeadsetReadyText",
        "MnRadioHeadsetTwoText",
        "MnRadioHeadsetOneText",
        "MnRadioHeadsetLockedText",
    ] {
        scene_text(room, name)?;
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
