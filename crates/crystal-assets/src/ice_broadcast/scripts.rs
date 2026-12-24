//! The broadcast uses ordinary map commands, so choices and unfinished
//! battles keep the same input and save rules as the rest of the journey.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{ALERT, BELL, CLEAR, FEED, FIRST, GUARD, SECOND, TECH, TUNED};
use crate::trainer_rematches::command as op;

mod studio;

type Scripts = BTreeMap<String, Value>;

fn put(s: &mut Scripts, label: &str, steps: impl IntoIterator<Item = Value>) {
    s.insert(label.into(), Value::Array(steps.into_iter().collect()));
}

fn say(text: &str) -> [Value; 4] {
    [
        op("opentext", &[]),
        op("writetext", &[text]),
        op("waitbutton", &[]),
        op("closetext", &[]),
    ]
}

fn unless(flag: &str, target: &str) -> [Value; 2] {
    [op("checkevent", &[flag]), op("iffalse", &[target])]
}

fn when(flag: &str, target: &str) -> [Value; 2] {
    [op("checkevent", &[flag]), op("iftrue", &[target])]
}

// Only the badge starts the emergency. The alert is a receipt for hearing
// the news, never a second prerequisite for somebody already in the city.
fn outside(target: &str) -> Vec<Value> {
    let mut steps = vec![
        op("checkflag", &["ENGINE_MINERALBADGE"]),
        op("iffalse", &[target]),
        op("checkflag", &["ENGINE_GLACIERBADGE"]),
        op("iftrue", &[target]),
    ];
    for proof in [
        "EVENT_MN_GYM_7_DEFEATED",
        "EVENT_MN_DEPOT_FOREMAN_DEFEATED",
        "EVENT_MN_SURVEY_RESTORED",
    ] {
        steps.extend(when(proof, target));
    }
    steps
}

fn during(name: &str, s: &mut Scripts, active: &str, after: Option<&str>) -> Result<()> {
    let original = s
        .remove(name)
        .with_context(|| format!("missing broadcast contact {name}"))?;
    let normal = format!("{name}OffAir");
    let mut steps = outside(&normal);
    steps.extend(when(CLEAR, after.unwrap_or(&normal)));
    steps.push(op("sjump", &[active]));
    s.insert(normal, original);
    put(s, name, steps);
    Ok(())
}

pub(super) fn install(s: &mut Scripts) -> Result<()> {
    // Let Sivren finish presenting the badge and the TM before the radio
    // interrupts. The full-pocket branch must still deliver the same alert.
    let reward = s
        .get_mut("MnBrainerdGymLeaderReward")
        .and_then(Value::as_array_mut)
        .and_then(|steps| steps.last_mut())
        .context("Sivren's award")?;
    ensure!(*reward == op("end", &[]), "unexpected Lake Gym award");
    *reward = op("sjump", &["MnRadioAlert"]);
    let mut full = say("MnBrainerdGymLeaderFullText").to_vec();
    full.push(op("sjump", &["MnRadioAlert"]));
    put(s, "MnBrainerdGymLeaderFull", full);
    let mut alert = outside("MnRadioEnd");
    alert.extend(when(CLEAR, "MnRadioEnd"));
    alert.extend(when(ALERT, "MnRadioEnd"));
    alert.extend(say("MnRadioAlarmText"));
    alert.extend([op("setevent", &[ALERT]), op("end", &[])]);
    put(s, "MnRadioAlert", alert);
    put(s, "MnRadioEnd", [op("end", &[])]);
    put(s, "MnRadioDone", [op("endcallback", &[])]);

    // Josie puts down the optional photo job until the warning is lifted.
    // The original callback will place her back by the pier if still due.
    let mut actor = outside("MnRadioNoPhoto");
    actor.extend(when(CLEAR, "MnRadioNoPhoto"));
    actor.extend([
        op("disappear", &["MN_FRIEND_LAKE"]),
        op("appear", &["MN_RADIO_JOSIE"]),
        op("endcallback", &[]),
    ]);
    put(s, "MnRadioPhotographer", actor);
    put(
        s,
        "MnRadioNoPhoto",
        [op("disappear", &["MN_RADIO_JOSIE"]), op("endcallback", &[])],
    );
    let mut josie = outside("MnRadioEnd");
    josie.extend(when(CLEAR, "MnRadioEnd"));
    josie.push(op("sjump", &["MnRadioFlightSouth"]));
    put(s, "MN_RADIO_JOSIE", josie);
    during(
        "MN_ST_PAUL_DEPOT_PASSENGER",
        s,
        "MnRadioFlightNorth",
        Some("MnRadioFlightNorth"),
    )?;
    for (id, text, map, x, y) in [
        (
            "MnRadioFlightSouth",
            "MnRadioPhotoText",
            "MN_ST_PAUL",
            "8",
            "9",
        ),
        (
            "MnRadioFlightNorth",
            "MnRadioPilotText",
            "MN_BRAINERD",
            "12",
            "37",
        ),
    ] {
        put(
            s,
            id,
            [
                op("faceplayer", &[]),
                op("opentext", &[]),
                op("writetext", &[text]),
                op("yesorno", &[]),
                op("iffalse", &["MnRadioStay"]),
                op("closetext", &[]),
                op("warp", &[map, x, y]),
                op("end", &[]),
            ],
        );
    }
    put(s, "MnRadioStay", [op("closetext", &[]), op("end", &[])]);
    station(s)?;
    battles(s);
    studio::install(s);
    Ok(())
}

fn station(s: &mut Scripts) -> Result<()> {
    // The floor on the ordinary platform never activates the ladder warp.
    // A cleared player can revisit until the next badge without a second raid.
    let mut hatch = outside("MnRadioDone");
    hatch.push(op("changeblock", &["4", "10", "115"]));
    hatch.extend(when(CLEAR, "MnRadioDone"));
    hatch.extend([
        op("changeblock", &["14", "12", "116"]),
        op("changeblock", &["16", "12", "117"]),
        op("changeblock", &["14", "14", "118"]),
        op("changeblock", &["16", "14", "118"]),
        op("changeblock", &["12", "18", "119"]),
        op("changeblock", &["18", "18", "119"]),
        op("endcallback", &[]),
    ]);
    put(s, "MnRadioHatch", hatch);
    let mut staff = outside("MnRadioDone");
    staff.extend(when(CLEAR, "MnRadioDone"));
    // The courier watches the east bench while the clerk holds the crowd
    // back. The middle aisle and both approaches to the conductor stay open.
    for (person, x, y, facing) in [
        ("MN_NSTP_MINA", "5", "13", "DOWN"),
        ("MN_ARC_SP_REED", "16", "16", "DOWN"),
        ("MN_ST_PAUL_DEPOT_COURIER", "17", "18", "DOWN"),
        ("MN_ST_PAUL_DEPOT_CLERK", "14", "17", "RIGHT"),
        ("MN_ST_PAUL_DEPOT_WAITING_PASSENGER", "13", "16", "RIGHT"),
        ("MN_ST_PAUL_DEPOT_GARDENER", "12", "17", "RIGHT"),
    ] {
        staff.extend([
            op("disappear", &[person]),
            op("moveobject", &[person, x, y]),
            op("appear", &[person]),
            op("turnobject", &[person, facing]),
        ]);
    }
    staff.push(op("endcallback", &[]));
    put(s, "MnRadioStaff", staff);
    for (npc, active, normal) in [
        ("MN_NSTP_MINA", "MnRadioMina", Some("MnRadioMinaSafe")),
        ("MN_ARC_SP_REED", "MnRadioLookout", None),
        ("MN_ST_PAUL_DEPOT_CLERK", "MnRadioClerk", None),
        ("MN_ST_PAUL_DEPOT_COURIER", "MnRadioGuardDuty", None),
        ("MN_ST_PAUL_DEPOT_GARDENER", "MnRadioGardener", None),
        (
            "MN_ST_PAUL_DEPOT_WAITING_PASSENGER",
            "MnRadioWaiting",
            Some("MnRadioQuiet"),
        ),
    ] {
        during(npc, s, active, normal)?;
        for script in [Some(active), normal].into_iter().flatten() {
            put(
                s,
                script,
                [op("jumptextfaceplayer", &[&format!("{script}Text")])],
            );
        }
    }
    // A visitor with a pending witness statement can still collect it from
    // Mina after the emergency, even on an older save with missing evidence.
    put(
        s,
        "MnRadioMinaSafe",
        [
            op("checkevent", &["EVENT_MN_DEEP_BORE_MANIFEST_READ"]),
            op("iffalse", &["MN_NSTP_MINAOffAir"]),
            op("jumptextfaceplayer", &["MnRadioMinaSafeText"]),
        ],
    );
    Ok(())
}

fn battles(s: &mut Scripts) {
    for (name, won, after) in [
        ("DAX", GUARD, "MnRadioDaxDone"),
        ("TOVA", TECH, "MnRadioTovaDone"),
        ("BELL", BELL, "MnRadioBellDone"),
    ] {
        let trainer = format!("MN_RADIO_{name}");
        let mut fight = vec![op("faceplayer", &[])];
        fight.extend(when(won, after));
        if name == "TOVA" {
            fight.extend(unless(GUARD, "MnRadioGuardFirst"));
        }
        if name == "BELL" {
            fight.extend(unless(FEED, "MnRadioFeedFirst"));
        }
        fight.extend(say(&format!("MnRadio{name}SeenText")));
        fight.extend([
            op(
                "winlosstext",
                &[
                    &format!("MnRadio{name}WonText"),
                    &format!("MnRadio{name}LostText"),
                ],
            ),
            op("loadtrainer", &[&format!("MN_ICE_{name}"), &trainer]),
            op("startbattle", &[]),
            op("reloadmapafterbattle", &[]),
            op("setevent", &[won]),
            op("sjump", &[after]),
        ]);
        put(s, &trainer, fight);
    }
    put(
        s,
        "MnRadioDaxDone",
        [
            op("disappear", &["MN_RADIO_DAX"]),
            op("jumptext", &["MnRadioDaxText"]),
        ],
    );
    put(
        s,
        "MnRadioTovaDone",
        [
            op("checkevent", &[FEED]),
            op("iftrue", &["MnRadioTovaQuiet"]),
            op("jumptext", &["MnRadioTovaText"]),
        ],
    );
    put(
        s,
        "MnRadioTovaQuiet",
        [op("jumptext", &["MnRadioTovaQuietText"])],
    );
    put(
        s,
        "MnRadioBellDone",
        [
            op("disappear", &["MN_RADIO_BELL"]),
            op("jumptext", &["MnRadioBellText"]),
        ],
    );
    put(
        s,
        "MnRadioGuardFirst",
        [op("jumptext", &["MnRadioGuardText"])],
    );
    put(
        s,
        "MnRadioFeedFirst",
        [op("jumptext", &["MnRadioPanelText"])],
    );
    for (name, actor, won) in [
        ("MnRadioGuardPost", "MN_RADIO_DAX", GUARD),
        ("MnRadioBossPost", "MN_RADIO_BELL", BELL),
    ] {
        put(
            s,
            name,
            [
                op("checkevent", &[won]),
                op("iffalse", &["MnRadioDone"]),
                op("disappear", &[actor]),
                op("endcallback", &[]),
            ],
        );
    }
}
