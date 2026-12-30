//! The two public service windows on the Prairie Forest Link.
//! All six original warp anchors and both through lanes stay free.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::super::street_homes::resident;
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

pub(super) const DATE: &str = "EVENT_MN_R19_PIE_DATE";

pub(super) fn vacant(data: &GameDataSet) -> Option<MapModule> {
    let hall = data.maps.get("MnR19DetroitGate")?;
    if hall.attributes.tileset_name != "gate"
        || (hall.attributes.width, hall.attributes.height) != (5, 4)
        || !hall.objects.is_empty()
        || !hall.events.bg_events.is_empty()
        || !hall.events.coord_events.is_empty()
        || !hall.events.warps.iter().map(|w| (w.x, w.y)).eq([
            (4, 0), (5, 0), (4, 7), (5, 7), (4, 1), (4, 6),
        ])
        || hall.blocks.as_slice() != [
            0x62, 0x02, 0x04, 0x63, 0x64,
            0x09, 0x65, 0x65, 0x65, 0x08,
            0x66, 0x65, 0x65, 0x65, 0x0c,
            0x67, 0x65, 0x68, 0x65, 0x67,
        ]
    {
        return None;
    }
    Some(hall.clone())
}

pub(super) fn staff(data: &mut GameDataSet, mut hall: MapModule) -> Result<()> {
    let mut events: Vec<Value> = hall.map_event_section_commands.iter()
        .map(|row| json!({"command":row.command,"args":row.args}))
        .collect();
    let end = events.iter().position(|row| row["command"] == "def_object_events")
        .context("Route 19 gate service windows")?;
    for (x, y, label) in [
        ("1", "2", "MnGateSlip"),
        ("8", "2", "MnGateSlip"),
        ("1", "5", "MnGatePing"),
        ("8", "5", "MnGateAnswer"),
    ] {
        events.insert(end, command("bg_event", &[x, y, "BGEVENT_READ", label]));
    }
    // The counter lets the player talk from (2,3) and (7,4).
    for (label, sprite, at, facing) in [
        ("MnGateVic", "SPRITE_GENTLEMAN", (0, 3), "RIGHT"),
        ("MnGateJoan", "SPRITE_GRANNY", (9, 4), "LEFT"),
    ] {
        let (actor, event) = resident(label, sprite, at, facing);
        hall.objects.push(actor);
        events.push(event);
    }
    data.publish_street(hall, events)
}

pub(super) fn script(pages: &mut BTreeMap<String, Value>) {
    for label in ["MnGateSlip", "MnGateEarly", "MnGateVicPie", "MnGateJoanPie"] {
        pages.insert(label.into(), json!([command("jumptext", &[&format!("{label}Text")])]));
    }
    for label in ["MnGateVic", "MnGateJoan"] {
        pages.insert(label.into(), json!([
            command("faceplayer", &[]),
            command("checkevent", &[DATE]),
            command("iftrue", &[&format!("{label}Pie")]),
            command("jumptext", &[&format!("{label}Text")]),
        ]));
    }
    pages.insert("MnGateAnswer".into(), json!([
        command("checkevent", &[DATE]),
        command("iffalse", &["MnGateEarly"]),
        command("jumptext", &["MnGateSecondText"]),
    ]));
    pages.insert("MnGatePing".into(), json!([
        command("playsound", &["SFX_GLASS_TING"]),
        command("opentext", &[]),
        command("writetext", &["MnGatePingText"]),
        command("waitbutton", &[]),
        command("playsound", &["SFX_GLASS_TING"]),
        command("waitsfx", &[]),
        command("playsound", &["SFX_GLASS_TING"]),
        command("writetext", &["MnGateAnswerText"]),
        command("waitbutton", &[]),
        command("closetext", &[]),
        command("setevent", &[DATE]),
        command("end", &[]),
    ]));
}
