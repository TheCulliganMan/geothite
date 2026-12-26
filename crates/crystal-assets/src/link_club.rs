use anyhow::{Context, Result, ensure};
use crystal_core::map::{BackgroundEvent, MapEventSectionCommand};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::runtime_script_authoring::{command as c, put};
use crate::{GameDataSet, MapModule};

const LAYOUT: &str =
    include_str!("../../../planning/minnesota/revisions/link-club-v01/layout.json");
const STAFF: &str = include_str!("../../../planning/minnesota/revisions/link-club-v01/staff.json");
const LOBBY: [u16; 32] = [
    0x13, 0x31, 0x2b, 0x0b, 0x0a, 0x0b, 0x18, 0x19, 0x05, 0x32, 0x38, 0x28, 0x38, 0x0f, 0x15, 0x16,
    0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x10, 0x04, 0x04, 0x2d, 0x29, 0x2d, 0x29, 0x04,
];
const POD: [u16; 20] = [
    0x16, 0x16, 0x16, 0x16, 0x16, 0x17, 0x18, 0x22, 0x1a, 0x17, 0x17, 0x1c, 0x21, 0x1e, 0x17, 0x17,
    0x1f, 0x1b, 0x20, 0x17,
];

pub fn is_link_club_map(map: &str) -> bool {
    matches!(
        map,
        "Pokecenter2F" | "TradeCenter" | "Colosseum" | "TimeCapsule"
    )
}

#[derive(Deserialize)]
struct Plans {
    rooms: BTreeMap<String, Plan>,
}
#[derive(Deserialize)]
struct Plan {
    bank: String,
    width: u16,
    height: u16,
    blocks: Vec<u16>,
}
#[derive(Deserialize)]
struct Staff {
    palette: [u16; 4],
    poses: Value,
}

impl GameDataSet {
    /// Upgrade only the original Link Club's exact map preimages. The original
    /// coordinate envelope, its collision and every original warp index are
    /// part of the link protocol and deliberately kept unchanged.
    pub fn materialize_link_club(&mut self, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
        let plans: Plans = serde_json::from_str(LAYOUT)?;
        let crew: BTreeMap<String, Staff> = serde_json::from_str(STAFF)?;
        for (name, plan) in &plans.rooms {
            let Some(old) = self.maps.get(name) else {
                return Ok(());
            };
            let mut pod = POD;
            if name == "Colosseum" {
                pod[7] = 0x19;
                pod[12] = 0x1d;
            }
            let (w, expected): (usize, &[u16]) = if name == "Pokecenter2F" {
                (8, &LOBBY)
            } else {
                (5, &pod)
            };
            if old.attributes.width as usize != w
                || old.attributes.height != 4
                || old.attributes.tileset_name != plan.bank
                || old.blocks != expected
            {
                return Ok(());
            }
        }
        let mut rooms = Vec::new();
        for (name, plan) in plans.rooms {
            let Some(old) = self.maps.get(&name) else {
                return Ok(());
            };
            let mut pod = POD;
            if name == "Colosseum" {
                pod[7] = 0x19;
                pod[12] = 0x1d;
            }
            let (w, expected): (usize, &[u16]) = if name == "Pokecenter2F" {
                (8, &LOBBY)
            } else {
                (5, &pod)
            };
            if old.attributes.width as usize != w
                || old.attributes.height != 4
                || old.attributes.tileset_name != plan.bank
                || old.blocks != expected
            {
                return Ok(());
            }
            ensure!(
                plan.blocks.len() == usize::from(plan.width) * usize::from(plan.height),
                "Link Club layout dimensions"
            );
            for y in 0..4 {
                ensure!(
                    &plan.blocks[y * usize::from(plan.width)..y * usize::from(plan.width) + w]
                        == &expected[y * w..(y + 1) * w],
                    "Link Club native coordinate envelope"
                );
            }
            let mut room = old.clone();
            room.attributes.width = plan.width;
            room.attributes.height = plan.height;
            room.blocks = plan.blocks;
            match name.as_str() {
                "Pokecenter2F" => {
                    for (key, script, tile) in [
                        ("Trade", "LinkReceptionistScript_Trade", [5, 2]),
                        ("Battle", "LinkReceptionistScript_Battle", [9, 2]),
                        ("Time", "LinkReceptionistScript_TimeCapsule", [13, 3]),
                    ] {
                        let design = crew.get(key).context("original Link Club uniform")?;
                        let stem = format!("mn_link_{}", key.to_ascii_lowercase());
                        let sprite = format!("SPRITE_{}", stem.to_ascii_uppercase());
                        let actor = room
                            .objects
                            .iter_mut()
                            .find(|o| o.script == script && [o.x, o.y] == tile)
                            .context("native link receptionist")?;
                        ensure!(
                            actor.sprite == "SPRITE_LINK_RECEPTIONIST",
                            "changed link receptionist preimage"
                        );
                        actor.sprite = sprite.clone();
                        for row in &mut room.map_event_section_commands {
                            if row.command == "object_event"
                                && row.args.get(11).is_some_and(|s| s == script)
                            {
                                row.args[2] = sprite.clone();
                            }
                        }
                        let art = crate::minnesota_native_npc::compile_field(
                            &stem,
                            &design.palette,
                            &serde_json::to_string(&design.poses)?,
                        )?;
                        ensure!(
                            art.keys().all(|p| !files.contains_key(p)),
                            "duplicate link uniform"
                        );
                        files.extend(art);
                        self.sprite_palette_defaults.insert(sprite, 0);
                    }
                    sign(
                        &mut room,
                        20,
                        2,
                        "MnLinkDirections",
                        &[
                            "LINK CLUB",
                            "Red desk: trade.",
                            "Blue desk: battle.",
                            "Gold: Time Capsule",
                            "PC to your right.",
                        ],
                    )?;
                }
                "TradeCenter" => sign(
                    &mut room,
                    18,
                    5,
                    "MnLinkExchangeInfo",
                    &[
                        "TRADE EXCHANGE",
                        "Meet at the red",
                        "link console.",
                        "Choose a partner.",
                        "Both must agree",
                        "to the exchange.",
                    ],
                )?,
                "Colosseum" => {
                    put(
                        &mut room,
                        "MnLinkBattleRecord",
                        vec![
                            c("reanchormap", &[]),
                            c("special", &["DisplayLinkRecord"]),
                            c("closetext", &[]),
                            c("end", &[]),
                        ],
                    )?;
                    background(&mut room, 15, 3, "MnLinkBattleRecord")?;
                }
                "TimeCapsule" => sign(
                    &mut room,
                    18,
                    5,
                    "MnLinkArchiveInfo",
                    &[
                        "TIME ARCHIVE",
                        "The gold console",
                        "links compatible",
                        "older games.",
                        "Check with staff",
                        "before connecting.",
                    ],
                )?,
                _ => unreachable!(),
            }
            rooms.push(room);
        }
        for mut room in rooms {
            let attrs = &room.attributes;
            let id = room.id.clone();
            let label = attrs.blocks_label.as_ref().context("link layout label")?;
            let constant = attrs.map_constant.as_ref().context("link map constant")?;
            self.map_blocks.insert(
                label.clone(),
                crate::encode_base64_bytes(
                    &room
                        .blocks
                        .iter()
                        .copied()
                        .map(u8::try_from)
                        .collect::<Result<Vec<_>, _>>()?,
                ),
            );
            self.map_attributes.insert(id.clone(), attrs.clone());
            self.map_dimensions.insert(
                constant.clone(),
                json!({"width":attrs.width,"height":attrs.height}),
            );
            let metadata = self
                .runtime_map_metadata
                .get_mut(constant)
                .context("link metadata")?;
            metadata.width = attrs.width;
            metadata.height = attrs.height;
            // Keep the raw event mirror consistent with the existing typed
            // event rows, including the original native object identifiers.
            if let Some(label) = attrs.map_events_label.as_ref() {
                room.scripts.insert(
                    label.clone(),
                    Value::Array(
                        room.map_event_section_commands
                            .iter()
                            .map(|row| json!({"command":row.command,"args":row.args}))
                            .collect(),
                    ),
                );
            }
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                &id,
                attrs.map_scripts_label.as_deref().context("link scripts")?,
                attrs.map_events_label.as_deref().context("link events")?,
                &room,
            )?;
            self.maps.remove(&id);
            let revised = self.assemble_map_module_from_compiled_payloads(&id)?;
            ensure!(
                revised.events.warps == room.events.warps,
                "Link Club warp identity"
            );
            ensure!(
                revised
                    .objects
                    .iter()
                    .map(|obj| (&obj.object_identifier, obj.x, obj.y))
                    .eq(room
                        .objects
                        .iter()
                        .map(|obj| (&obj.object_identifier, obj.x, obj.y))),
                "Link Club actor identity"
            );
            self.maps.insert(id, revised);
        }
        Ok(())
    }
}

fn background(room: &mut MapModule, x: u16, y: u16, script: &str) -> Result<()> {
    room.events.bg_events.push(BackgroundEvent {
        x,
        y,
        event_type: "BGEVENT_READ".into(),
        script: script.into(),
    });
    let index = room
        .map_event_section_commands
        .iter()
        .position(|r| r.command == "def_object_events")
        .context("link event section")?;
    room.map_event_section_commands.insert(
        index,
        MapEventSectionCommand {
            command: "bg_event".into(),
            args: vec![
                x.to_string(),
                y.to_string(),
                "BGEVENT_READ".into(),
                script.into(),
            ],
            command_index: index,
        },
    );
    for (index, row) in room.map_event_section_commands.iter_mut().enumerate() {
        row.command_index = index;
    }
    Ok(())
}
fn sign(room: &mut MapModule, x: u16, y: u16, script: &str, lines: &[&str]) -> Result<()> {
    let label = format!("{script}Text");
    let pages = lines
        .chunks(2)
        .map(|pair| AuthoredDialoguePage {
            lines: pair.iter().map(|s| s.to_string()).collect(),
        })
        .collect::<Vec<_>>();
    room.scripts.insert(label.clone(), compile(&pages)?);
    put(room, script, vec![c("jumptext", &[&label])])?;
    background(room, x, y, script)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_link_club_art_covers_every_native_cell() -> Result<()> {
        let plans: Plans = serde_json::from_str(LAYOUT)?;
        let staff: BTreeMap<String, Staff> = serde_json::from_str(STAFF)?;
        for (name, p) in plans.rooms {
            let room = crate::timber_interiors::resolve(
                &name,
                &p.bank,
                usize::from(p.width),
                &p.blocks,
                &[],
            )?
            .context("authored Link Club art must match every layout")?;
            assert_eq!(
                room.cells.len(),
                usize::from(p.width) * usize::from(p.height) * 4
            );
            assert!(room.cells.iter().all(Option::is_some));
            let mut pod = POD;
            if name == "Colosseum" {
                pod[7] = 0x19;
                pod[12] = 0x1d;
            }
            let (width, old): (usize, &[u16]) = if name == "Pokecenter2F" {
                (8, &LOBBY)
            } else {
                (5, &pod)
            };
            for y in 0..4 {
                assert_eq!(
                    &p.blocks[y * usize::from(p.width)..y * usize::from(p.width) + width],
                    &old[y * width..(y + 1) * width]
                );
            }
        }
        for (name, s) in staff {
            assert!(s.palette.windows(2).all(|p| p[0] > p[1]));
            let art = crate::minnesota_native_npc::compile_field(
                &format!("mn_link_{}", name.to_ascii_lowercase()),
                &s.palette,
                &serde_json::to_string(&s.poses)?,
            )?;
            assert_eq!(art.len(), 3);
        }
        Ok(())
    }
}
/// The tagged placeholders are script actors, not actual trainers on a static
/// map. Keep their object IDs, event flags, collision and callbacks intact;
/// presentation is supplied by an authenticated active link peer only.
pub fn is_link_peer_proxy(map: &str, actor: &crystal_core::map::ObjectEvent) -> bool {
    matches!(
        (map, actor.object_identifier.as_deref()),
        (
            "TradeCenter",
            Some("TRADECENTER_CHRIS1" | "TRADECENTER_CHRIS2")
        ) | ("Colosseum", Some("COLOSSEUM_CHRIS1" | "COLOSSEUM_CHRIS2"))
            | (
                "TimeCapsule",
                Some("TIMECAPSULE_CHRIS1" | "TIMECAPSULE_CHRIS2")
            )
    )
}
