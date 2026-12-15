//! A player can prove the forgery on the first visit, then finish the report
//! in either city if the officer was still waiting for a witness.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{DATE, PROVEN, READING, REED, REPORT, RESCUED, RESTORED, SERA, SKETCH};
use crate::grand_marais_modpack::authoring::command as c;
use crate::northstar_current::{choice, put, script};
use crate::{CompiledGamePack, MapModule};

const NOTEBOOK: &str = "EVENT_MN_PRAIRIE_NOTEBOOK";
const WITNESSES: [(&str, &str); 6] = [
    (RESCUED, "MnSurveyEllis"),
    (SKETCH, "MnSurveySketch"),
    ("EVENT_MN_COURIER_DEFEATED", "MnSurveyCourier"),
    (REED, "MnSurveyReed"),
    (DATE, "MnSurveyMina"),
    (SERA, "MnSurveySera"),
];

pub(super) fn install(
    pack: &mut CompiledGamePack,
    menus: &BTreeMap<String, [String; 3]>,
) -> Result<()> {
    let maps = &mut pack.data.maps;
    let bridge = maps.get_mut("MnLakeItasca").context("Itasca bridge")?;
    gauge(
        bridge,
        menus.get("MnSurveyGauge").context("Itasca choices")?,
    )?;
    let room = maps.get_mut("MnBemidji").context("Bemidji field office")?;
    officer(room)?;
    for (label, targets) in [
        (
            "MnSurveyCompare",
            ["MnSurveyDate", "MnSurveyInk", "MnSurveyHelp"],
        ),
        (
            "MnSurveyNumber",
            ["MnSurveySeven", "MnSurveySix", "MnSurveyHelp"],
        ),
    ] {
        let options = menus.get(label).context("comparison menu")?;
        let options = std::array::from_fn::<_, 3, _>(|i| (options[i].as_str(), targets[i]));
        choice(
            room,
            label,
            &format!("{label}Text"),
            &options,
            "MnSurveyLeave",
        )?;
    }
    for (label, next) in [
        ("MnSurveyDate", "MnSurveyCompare"),
        ("MnSurveyInk", "MnSurveyUnder"),
        ("MnSurveyUnder", "MnSurveyNumber"),
        ("MnSurveySix", "MnSurveyNumber"),
        ("MnSurveyHelp", "MnSurveyProof"),
        ("MnSurveySeven", "MnSurveyProof"),
    ] {
        put(room, label, reply(label, next))?;
    }
    put(
        room,
        "MnSurveyLeave",
        vec![
            c("writetext", &["MnSurveyLeaveText"]),
            c("waitbutton", &[]),
            c("closetext", &[]),
            c("end", &[]),
        ],
    )?;
    signatures(room)?;
    let depot = maps
        .get_mut("MnStPaulUnionDepot")
        .context("Mina at Union Depot")?;
    let fax = "MnSurveyMinaSigns";
    // Both the ordinary offer and a comparison with the Brainerd date
    // finish the existing roll call before checking for a waiting report.
    for label in ["MnFlowMinaOfferDate", "MnCentralMinaCompare"] {
        let rows = script(depot, label)?;
        ensure!(
            rows.pop() == Some(c("sjump", &["MnBlueRoll"])),
            "missing {label} roll call"
        );
        rows.extend([c("scall", &["MnBlueRoll"]), c("sjump", &[fax])]);
    }
    fax_report(depot, fax, "MnArcSPEnd")?;
    let town = maps.get_mut("MnStCloud").context("Sera at St Cloud")?;
    let rows = script(town, "MnArcSCScene")?;
    ensure!(
        rows.ends_with(&[c("setevent", &[SERA]), c("end", &[])]),
        "missing Sera's departure"
    );
    let fax = "MnSurveySeraSigns";
    rows.pop();
    rows.push(c("sjump", &[fax]));
    fax_report(town, fax, "MnArcSCEnd")
}

// A player can still take either walker's readings. At the gauge itself
// each inspection supports the same conclusion by a different observation.
fn gauge(room: &mut MapModule, options: &[String; 3]) -> Result<()> {
    for label in ["MN_ITASCA_MARKER", "MnFlowItascaRangerDate"] {
        let rows = script(room, label)?;
        ensure!(rows.pop() == Some(c("sjump", &["MnFlowItascaCopy"])));
        rows.extend([c("promptbutton", &[]), c("sjump", &["MnSurveyGauge"])]);
    }
    let targets = ["MnSurveyPost", "MnSurveyBank", "MnSurveyLog"];
    let pairs = std::array::from_fn::<_, 3, _>(|i| (options[i].as_str(), targets[i]));
    choice(
        room,
        "MnSurveyGauge",
        "MnSurveyGaugeText",
        &pairs,
        "MnSurveyLeaveGauge",
    )?;
    for label in targets {
        put(
            room,
            label,
            vec![
                c("writetext", &[&format!("{label}Text")]),
                c("sjump", &["MnFlowItascaCopy"]),
            ],
        )?;
    }
    put(
        room,
        "MnSurveyLeaveGauge",
        vec![c("closetext", &[]), c("end", &[])],
    )
}

fn officer(room: &mut MapModule) -> Result<()> {
    let rows = script(room, "MN_BEMIDJI_OFFICER")?;
    let guards = [
        c("faceplayer", &[]),
        c("checkevent", &[REPORT]),
        c("iftrue", &["MnBemidjiReportAfter"]),
        c("checkevent", &[READING]),
        c("iffalse", &["MnBemidjiNeedReading"]),
    ];
    ensure!(
        rows.starts_with(&guards) && rows.contains(&c("setevent", &[REPORT])),
        "changed Bemidji report prerequisites"
    );
    rows.truncate(guards.len());
    rows.extend([
        c("checkevent", &[PROVEN]),
        c("iftrue", &["MnSurveyWitnesses"]),
        c("showemote", &["EMOTE_QUESTION", "MN_BEMIDJI_OFFICER", "15"]),
        c("pause", &["15"]),
        c("opentext", &[]),
        c("writetext", &["MnBemidjiComparisonText"]),
        c("promptbutton", &[]),
        c("checkevent", &[NOTEBOOK]),
        c("iffalse", &["MnSurveyCompare"]),
        c("writetext", &["MnSurveyTraceText"]),
        c("yesorno", &[]),
        c("iffalse", &["MnSurveyCompare"]),
        c("sjump", &["MnBemidjiNotebookMatch"]),
    ]);
    *script(room, "MnBemidjiNotebookMatch")? = reply("MnBemidjiNotebookMatch", "MnSurveyUnder");
    put(
        room,
        "MnSurveyProof",
        vec![
            c("writetext", &["MnSurveyProofText"]),
            c("promptbutton", &[]),
            c("closetext", &[]),
            c("showemote", &["EMOTE_SHOCK", "MN_BEMIDJI_OFFICER", "15"]),
            c("pause", &["15"]),
            c("setevent", &[PROVEN]),
            c("sjump", &["MnSurveyWitnesses"]),
        ],
    )
}

fn reply(label: &str, next: &str) -> Vec<Value> {
    vec![
        c("writetext", &[&format!("{label}Text")]),
        c("promptbutton", &[]),
        c("sjump", &[next]),
    ]
}

fn sign(text: &str) -> Vec<Value> {
    vec![
        c("opentext", &[]),
        c("writetext", &[text]),
        c("promptbutton", &[]),
        c("closetext", &[]),
        c("setevent", &[REPORT]),
    ]
}

fn signatures(room: &mut MapModule) -> Result<()> {
    let mut rows = Vec::new();
    for (flag, label) in WITNESSES {
        rows.extend([c("checkevent", &[flag]), c("iffalse", &[label])]);
        put(room, label, vec![c("jumptext", &[&format!("{label}Text")])])?;
    }
    rows.extend(sign("MnSurveySignedText"));
    rows.push(c("sjump", &["MnBemidjiReportAfter"]));
    put(room, "MnSurveyWitnesses", rows)
}

fn fax_report(room: &mut MapModule, label: &str, end: &str) -> Result<()> {
    let mut fax = vec![
        c("checkevent", &[PROVEN]),
        c("iffalse", &[end]),
        c("checkevent", &[REPORT]),
        c("iftrue", &[end]),
        c("checkevent", &[RESTORED]),
        c("iftrue", &[end]),
    ];
    for (flag, _) in WITNESSES {
        fax.extend([c("checkevent", &[flag]), c("iffalse", &[end])]);
    }
    fax.extend(sign(&format!("{label}Text")));
    fax.push(c("end", &[]));
    put(room, label, fax)
}
