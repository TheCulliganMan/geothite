//! Cedar Tackle doubles as the survey shelter. Its counter and medic stay
//! available while the rescue channel is jammed.
use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{CLEAR, Scripts, op, put, retired, say, when};
use crate::GameDataSet;

const LATCH: &str = "EVENT_MN_BASIN_LATCH";
const LINK: &str = "EVENT_MN_ARC_LINK_SENT";
const MART: &str = "MART_MN_CEDAR_TACKLE";
const COUNTER: &str = "MN_BOUNDARY_SURVEY_SUPPLIES";
const RADIO: &str = "MN_BOUNDARY_SURVEY_RECEIVER";
const RACK: &str = "MnCedarPaddles";
const KIT: &str = "MnCedarKit";

pub(in crate::ice_broadcast) fn stock(data: &mut GameDataSet) -> Result<()> {
    let supplies = [
        "GREAT_BALL",
        "ULTRA_BALL",
        "SUPER_REPEL",
        "FRESH_WATER",
        "SUPER_POTION",
        "FULL_HEAL",
        "REVIVE",
    ];
    for id in supplies {
        ensure!(
            data.items.get(id).is_some_and(|item| item.price > 0),
            "missing or unpriced Cedar Tackle supply {id}"
        );
    }
    ensure!(!data.marts.0.contains_key(MART), "occupied shop {MART}");
    data.marts.0.insert(
        MART.into(),
        supplies.into_iter().map(str::to_owned).collect(),
    );
    Ok(())
}

pub(super) fn install(s: &mut Scripts) -> Result<()> {
    let events = s
        .get_mut("MnBoundaryWatersSurveyShelter_MapEvents")
        .and_then(Value::as_array_mut)
        .context("Cedar Tackle fixtures")?;
    // The old supplies sign sat on the closed stair. Move it onto
    // the counter and cover the full faces of the radio and paddle rack.
    events.retain(|row| {
        row["command"] != "bg_event" || !matches!(row["args"][3].as_str(), Some(COUNTER | RADIO))
    });
    let end = events
        .iter()
        .position(|row| row["command"] == "def_object_events")
        .context("Cedar Tackle object section")?;
    let faces = [
        (12, 3, RADIO),
        (13, 3, RADIO),
        (12, 2, RADIO),
        (13, 2, RADIO),
        (2, 9, COUNTER),
        (3, 9, COUNTER),
        (4, 9, COUNTER),
        (5, 9, KIT),
        (12, 8, RACK),
        (13, 8, RACK),
        (12, 9, RACK),
        (13, 9, RACK),
    ];
    events.splice(
        end..end,
        faces.into_iter().map(|(x, y, id)| {
            op(
                "bg_event",
                &[&x.to_string(), &y.to_string(), "BGEVENT_READ", id],
            )
        }),
    );

    let mut shop = when("EVENT_MN_SURVEY_RESTORED", "MnCedarReopened").to_vec();
    shop.extend(say("MN_BOUNDARY_SURVEY_SUPPLIESText"));
    shop.push(op("sjump", &["MnCedarSales"]));
    put(s, COUNTER, shop);
    let mut reopened = say("MnCedarReopenedText").to_vec();
    reopened.push(op("sjump", &["MnCedarSales"]));
    put(s, "MnCedarReopened", reopened);
    put(
        s,
        "MnCedarSales",
        [
            op("opentext", &[]),
            op("pokemart", &["MARTTYPE_STANDARD", MART]),
            op("closetext", &[]),
            op("end", &[]),
        ],
    );
    put(s, KIT, [op("jumptext", &["MnCedarKitText"])]);

    // Keep the first distress call on both actors. Only the receiver
    // repeats Mina's instructions once the player has heard the warning.
    for (speaker, text) in [
        ("MN_SURVEY_CHIEF", "MnCedarHaleWaitingText"),
        ("MN_BOUNDARY_SURVEY_ASSISTANT", "MnCedarClerkWaitingText"),
    ] {
        let last = s
            .get_mut(speaker)
            .and_then(Value::as_array_mut)
            .and_then(|steps| steps.last_mut())
            .with_context(|| format!("missing radio contact {speaker}"))?;
        ensure!(
            *last == op("jumptext", &["MnRadioStandbyText"]),
            "unexpected radio contact {speaker}"
        );
        *last = op("jumptextfaceplayer", &[text]);
    }

    // The skipper can be reached through the original battle, clerk or
    // receiver handoff. The call identifies the catch. Leave the rack
    // in place until the player pulls it, in view of the stairs.
    let mut call = Vec::new();
    call.extend(when(LINK, "MnCedarSteps"));
    call.extend(when(LATCH, "MnCedarHint"));
    call.extend(say("MnArcLinkText"));
    call.push(op("setevent", &[LATCH]));
    call.push(op("end", &[]));
    put(s, "MnShelterBoatOnAir", call);
    put(s, "MnCedarHint", [op("jumptext", &["MnCedarHintText"])]);

    // Match MnArcShelterHatch even on a pre-broadcast save with LINK set.
    // A prior LINK still opens on entry, without a second puzzle.
    let mut rack = retired("MnCedarLatch");
    rack.extend(when(CLEAR, "MnCedarLatch"));
    rack.push(op("jumptext", &["MnCedarPaddlesText"]));
    put(s, RACK, rack);
    put(
        s,
        "MnCedarLatch",
        [
            op("checkevent", &[LINK]),
            op("iftrue", &["MnCedarSteps"]),
            op("checkevent", &[LATCH]),
            op("iftrue", &["MnCedarSlide"]),
            op("jumptext", &["MnCedarPaddlesText"]),
        ],
    );
    put(
        s,
        "MnCedarSlide",
        [
            op("opentext", &[]),
            op("writetext", &["MnCedarPullText"]),
            op("yesorno", &[]),
            op("iffalse", &["MnBasinDecline"]),
            op("closetext", &[]),
            op("setevent", &[LINK]),
            op("changeblock", &["12", "8", "10"]),
            op("refreshmap", &[]),
            op("jumptext", &["MnCedarOpenedText"]),
        ],
    );
    put(s, "MnCedarSteps", [op("jumptext", &["MnCedarStepsText"])]);
    Ok(())
}
