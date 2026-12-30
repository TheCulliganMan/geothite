//! Move the existing walking birch into a closed branch of the winter woods.
//! Both the release pack and its saves predate this room. Keep the original
//! battle body, object identity, observation flags and capture result.
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::street_homes;
use crate::GameDataSet;
use crate::trainer_rematches::command as op;

const ROAD: &str = "MnR08C00R00";
const GROVE: &str = "MnStillrootGrove";
const CONSTANT: &str = "MN_STILLROOT_GROVE";
const CHAMPION: &str = "EVENT_MN_LEAGUE_CHAMPION";
const CAUGHT: &str = "EVENT_MN_ANCIENT_MIRE_VERGLOOM_CAUGHT";
const READY: &str = "EVENT_MN_ANCIENT_MIRE_TRACKS_READ";
const ACTOR: &str = "MN_ANCIENT_MIRE_VERGLOOM";

// Two steps per block. The spring wraps around a dry, south-facing point.
// The three # blocks are fallen timber, tracks and the mossy stone. The
// southern notch is the sole way out and has no reciprocal warp index.
const WOODS: [&[u8; 16]; 17] = [
    b"pppppppppppppppp",
    b"ppppPPppPppppPpp",
    b"pppPpPppppPPpppp",
    b"ppPpPppPPppPpPpp",
    b"pppPP.~~~~.ppppp",
    b"ppp..~~~~~~..Ppp",
    b"ppP.~~P...P~.ppp",
    b"ppp.~~....#~.Ppp",
    b"ppP..#.....~..pp",
    b"pppPP.,..,..Pppp",
    b"ppppP..#...Ppppp",
    b"ppPppp..:..PpPpp",
    b"pppppPP.:.PPpppp",
    b"ppppppP.:.pppppp",
    b"pppppppp:ppppppp",
    b"pppppppppppppppp",
    b"pppppppppppppppp",
];

fn blocks() -> Vec<u8> {
    WOODS
        .iter()
        .flat_map(|row| row.iter())
        .enumerate()
        .map(|(i, tile)| {
            let variant = (i * 17 + i / 5 + i / 16 * 3) % 5;
            match tile {
                b'p' => [0x9b, 0x9c, 0x9d, 0x9b, 0x9c][variant],
                b'P' => [0x8e, 0x9c, 0xa0, 0x8f, 0xa6][variant],
                b'~' => 0x35,
                b'#' => 0x0a,
                b':' => 0x01,
                b',' => 0xa2,
                b'.' => 0x02,
                _ => unreachable!("unknown Stillroot block"),
            }
        })
        .collect()
}

impl GameDataSet {
    pub(super) fn materialize_stillroot_grove(&mut self) -> Result<()> {
        let Some(road) = self.maps.get(ROAD) else {
            return Ok(());
        };
        if self.maps.contains_key(GROVE)
            || road.attributes.tileset_name != "mn_winter_headwaters_stairs"
            || road.attributes.width != 32
            || road.blocks.get(10 * 32 + 29) != Some(&0xa4)
            || !road
                .objects
                .iter()
                .any(|a| a.script == ACTOR && (a.x, a.y) == (59, 23))
        {
            return Ok(());
        }
        let mut attrs = road.attributes.clone();
        attrs.map_constant = Some(CONSTANT.into());
        attrs.width = 16;
        attrs.height = WOODS.len() as u16;
        attrs.border_block = 0x9b;
        attrs.connections.clear();
        attrs.connection_flags = None;
        attrs.fishing_group = None;
        attrs.blocks_label = Some(format!("{GROVE}_Blocks"));
        attrs.map_scripts_label = Some(format!("{GROVE}_MapScripts"));
        attrs.map_events_label = Some(format!("{GROVE}_MapEvents"));
        let mut meta = self
            .runtime_map_metadata
            .get(ROAD)
            .context("Route 8 metadata")?
            .clone();
        meta.map_id = self
            .runtime_map_metadata
            .values()
            .filter(|m| m.group_id == meta.group_id)
            .map(|m| m.map_id)
            .max()
            .and_then(|id| id.checked_add(1))
            .context("Northern Lakes group full")?;
        meta.name = GROVE.into();
        meta.constant = CONSTANT.into();
        meta.width = attrs.width;
        meta.height = attrs.height;
        self.runtime_map_metadata.insert(CONSTANT.into(), meta);
        self.map_dimensions.insert(
            CONSTANT.into(),
            json!({"width":attrs.width, "height":attrs.height}),
        );
        self.map_attributes.insert(GROVE.into(), attrs);
        self.map_blocks.insert(
            format!("{GROVE}_Blocks"),
            crate::encode_base64_bytes(&blocks()),
        );
        if let Some(mark) = self.pokegear_landmarks.map_to_landmark.get(ROAD).cloned() {
            self.pokegear_landmarks
                .map_to_landmark
                .insert(GROVE.into(), mark);
        }
        self.move_birch_events()?;
        self.stillroot_scripts()?;
        // Reparse both script closures. Leaving even the old compiled callback
        // on Route 8 would allow a save with TRACKS_READ to summon its actor.
        self.maps.remove(ROAD);
        for name in [ROAD, GROVE] {
            let room = self.assemble_map_module_from_compiled_payloads(name)?;
            self.maps.insert(name.into(), room);
        }
        Ok(())
    }

    fn move_birch_events(&mut self) -> Result<()> {
        let events = self
            .map_scripts
            .get_mut("MnR08C00R00_MapEvents")
            .and_then(Value::as_array_mut)
            .context("Route 8 events")?;
        events.retain(|op| {
            op["args"][11] != ACTOR
                && !matches!(
                    op["args"][3].as_str(),
                    Some("MnAncientClue0" | "MnAncientClue1" | "MnAncientClue2")
                )
        });
        let index = events
            .iter()
            .position(|op| op["command"] == "def_bg_events")
            .context("end of Route 8 step triggers")?;
        for lane in ["59", "58"] {
            events.insert(index, op("coord_event", &[lane, "20", "-1", "MnStillrootTrail"]));
        }
        self.npcs
            .get_mut(ROAD)
            .and_then(Value::as_array_mut)
            .context("Route 8 cast")?
            .retain(|npc| npc["script"] != ACTOR);
        let callbacks = self.map_scripts
            .get_mut("MnR08C00R00_MapScripts")
            .and_then(Value::as_array_mut)
            .context("Route 8 callbacks")?;
        callbacks.retain(|op| op["args"][1] != "MnAncientRestore");
        callbacks.push(op("callback", &["MAPCALLBACK_TILES", "MnStillrootThaw"]));

        let (actor, object) = street_homes::resident(ACTOR, "SPRITE_VERGLOOM", (16, 12), "DOWN");
        self.npcs.insert(GROVE.into(), json!([actor]));
        self.map_scripts.insert(
            format!("{GROVE}_MapScripts"),
            json!([
                op("def_scene_scripts", &[]),
                op("def_callbacks", &[]),
                op("callback", &["MAPCALLBACK_OBJECTS", "MnAncientRestore"]),
            ]),
        );
        self.map_scripts.insert(
            format!("{GROVE}_MapEvents"),
            json!([
                op("db", &["0", "0"]),
                op("def_warp_events", &[]),
                op("def_coord_events", &[]),
                op("coord_event", &["16", "29", "-1", "MnStillrootExit"]),
                op("coord_event", &["17", "29", "-1", "MnStillrootExit"]),
                op("def_bg_events", &[]),
                op("bg_event", &["11", "17", "BGEVENT_READ", "MnAncientClue0"]),
                op("bg_event", &["15", "21", "BGEVENT_READ", "MnAncientClue1"]),
                op("bg_event", &["20", "15", "BGEVENT_READ", "MnAncientClue2"]),
                op("def_object_events", &[]),
                object,
            ]),
        );
        Ok(())
    }

    fn stillroot_scripts(&mut self) -> Result<()> {
        let scripts = &mut self.map_scripts;
        scripts.extend(serde_json::from_slice::<BTreeMap<String, Value>>(
            include_bytes!(concat!(env!("OUT_DIR"), "/stillroot.json")),
        )?);
        // The walker keeps the original southern cache hint. Neither version
        // of the conversation counts as an observation in the grove.
        for label in ["MN_R08_BIRCH_WALKER", "MnDiscoveryR08After"] {
            let body = scripts
                .get_mut(label)
                .and_then(Value::as_array_mut)
                .context("birch walker")?;
            let reveal = body
                .iter_mut()
                .find(|op| op["args"][0] == "MnAncientCheckTracks")
                .context("walker track jump")?;
            *reveal = op("sjump", &["MnStillrootWalker"]);
        }
        for (name, body) in [
            (
                "MnStillrootWalker",
                vec![
                    op("checkevent", &[CHAMPION]),
                    op("iffalse", &["MnStillrootRumor"]),
                    op("checkevent", &[CAUGHT]),
                    op("iftrue", &["MnStillrootThanks"]),
                    op("jumptext", &["MnStillrootTipText"]),
                ],
            ),
            (
                "MnStillrootThanks",
                vec![op("jumptext", &["MnStillrootThanksText"])],
            ),
            (
                "MnStillrootRumor",
                vec![op("jumptext", &["MnStillrootRumorText"])],
            ),
            (
                "MnStillrootTrail",
                vec![
                    op("checkevent", &[CHAMPION]),
                    op("iffalse", &["MnStillrootClosed"]),
                    op("warp", &[CONSTANT, "16", "28"]),
                    op("end", &[]),
                ],
            ),
            ("MnStillrootClosed", vec![op("end", &[])]),
            (
                "MnStillrootThaw",
                vec![
                    op("checkevent", &[CHAMPION]),
                    op("iffalse", &["MnStillrootThawEnd"]),
                    op("changeblock", &["58", "20", "2"]),
                    op("endcallback", &[]),
                ],
            ),
            ("MnStillrootThawEnd", vec![op("endcallback", &[])]),
            (
                "MnStillrootExit",
                vec![op("warp", &[ROAD, "58", "22"]), op("end", &[])],
            ),
        ] {
            scripts.insert(name.into(), Value::Array(body));
        }
        for (label, stop) in [
            ("MnAncientRestore", "MnAncientHide"),
            ("MnAncientCheckTracks", "MnAncientEnd"),
            (ACTOR, "MnAncientEnd"),
        ] {
            let body = scripts
                .get_mut(label)
                .and_then(Value::as_array_mut)
                .context("Vergloom script")?;
            let mut guard = vec![op("checkevent", &[CHAMPION]), op("iffalse", &[stop])];
            if label != "MnAncientRestore" {
                guard.extend([op("checkevent", &[CAUGHT]), op("iftrue", &[stop])]);
            }
            if label == ACTOR {
                guard.extend([op("checkevent", &[READY]), op("iffalse", &[stop])]);
            }
            body.splice(0..0, guard);
        }
        Ok(())
    }
}
