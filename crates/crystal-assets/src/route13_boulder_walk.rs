//! Long Lake's lone glacial boulder is an existing native hidden TM, but the
//! old clear meadow gives no physical direction or player-readable clue.
//! Give it an identifiable bluff-foot trail and signs, without changing
//! any collision, trainer ray, native reward, story gate or actor placement.
use crate::runtime_script_authoring::command as c;
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};

const MAP: &str = "MnR13C00R01";
pub const CACHE: &str = "MN_OFFSHOOT_NORTH_GLACIAL_BOULDER";
pub const RECEIPT: &str = "EVENT_MN_OFFSHOOT_NORTH_GLACIAL_BOULDER";
// Native 32px metatiles; begin on the existing main trail at (11,3),
// follow the granite toe east, then bend around the boulder's south face.
// The cliff, water, lone boulder, Strength pocket and tall grass remain.
const TRAIL: &[(u16, u16)] = &[
    (12, 3),
    (13, 3),
    (14, 3),
    (15, 3),
    (16, 3),
    (17, 3),
    (18, 3),
    (19, 3),
    (19, 4),
    (20, 4),
];

fn append(room: &mut MapModule, label: &str, pages: &[(&str, &str)]) -> Result<()> {
    let body = room
        .scripts
        .get_mut(label)
        .and_then(|v| v.as_array_mut())
        .context("existing native lookout text")?;
    let done = body.pop().context("empty lookout text")?;
    ensure!(
        done["command"] == "done",
        "native lookout text terminal {label}"
    );
    for &(first, second) in pages {
        for (name, line) in [("para", first), ("line", second)] {
            ensure!(
                line.is_ascii() && line.len() <= 18,
                "native lookout line width"
            );
            body.push(c(name, &[&format!("\"{line}\"")]));
        }
    }
    body.push(done);
    Ok(())
}

impl GameDataSet {
    pub fn materialize_route13_boulder_walk(&mut self) -> Result<()> {
        let prior = self
            .maps
            .get(MAP)
            .context("Long Lake native shore")?
            .clone();
        let mut room = prior.clone();
        ensure!(
            room.attributes.tileset_name == "mn_winter_north_shore"
                && (room.attributes.width, room.attributes.height) == (32, 24),
            "Long Lake original native map"
        );
        ensure!(
            room.events
                .bg_events
                .iter()
                .any(|e| e.script == CACHE && (e.x, e.y) == (41, 7))
                && room
                    .script_field_pickups
                    .iter()
                    .filter(|p| p.source_script == CACHE
                        && p.item_id.as_deref() == Some("TM_DRAGONBREATH")
                        && p.event_flag.as_deref() == Some(RECEIPT))
                    .count()
                    == 1,
            "retain the original lone glacial boulder TM"
        );
        let collision = &self.tilesets[&room.attributes.tileset_name].collision;
        ensure!(
            collision["83"] == collision["01"] && collision["83"].iter().all(|s| s == "FLOOR"),
            "Long Lake trail donors must have identical ordinary floor collision"
        );
        for &(x, y) in TRAIL {
            let idx = usize::from(y) * 32 + usize::from(x);
            ensure!(
                matches!(room.blocks[idx], 0x83 | 0x01),
                "Long Lake exact lawn/trail preimage {x},{y}: {:02x}",
                room.blocks[idx]
            );
            // Original native floor only. No movement or line-of-sight mask
            // changes and no actor/event on the trail itself.
            for dx in 0..2 {
                for dy in 0..2 {
                    let p = (x * 2 + dx, y * 2 + dy);
                    ensure!(
                        !room.objects.iter().any(|a| (a.x, a.y) == p)
                            && !room.events.warps.iter().any(|a| (a.x, a.y) == p)
                            && !room.events.bg_events.iter().any(|a| (a.x, a.y) == p)
                            && !room.events.coord_events.iter().any(|a| (a.x, a.y) == p),
                        "protected Long Lake native event {p:?}"
                    );
                }
            }
            room.blocks[idx] = 0x01;
        }
        // The Geologist already has a distinct Strength/ice treasure rumor.
        // Keep that real side adventure's words unaltered; the existing
        // shelter and public shore signs point at this independent boulder.
        let shelter = "MN_R13_SIGN_04Text";
        let shore = "MN_R13_SIGN_05Text";
        let watcher = "MN_R13_BIRD_WATCHERText";
        if !room.scripts[shelter]
            .as_array()
            .context("shelter native text")?
            .iter()
            .any(|row| {
                row["args"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v.as_str() == Some("\"BOULDER WALK\"")))
            })
        {
            append(&mut room, shelter, &[("BOULDER WALK", "East below bluff.")])?;
            append(
                &mut room,
                shore,
                &[
                    ("LONE BOULDER", "North along shore."),
                    ("Search its south", "face."),
                ],
            )?;
            append(
                &mut room,
                watcher,
                &[
                    ("A student hid a", "TM by that rock."),
                    ("Search its south", "face."),
                ],
            )?;
        }
        let label = room
            .attributes
            .blocks_label
            .clone()
            .context("Long Lake block label")?;
        self.map_blocks.insert(
            label,
            encode_base64_bytes(
                &room
                    .blocks
                    .iter()
                    .copied()
                    .map(u8::try_from)
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
        );
        self.map_scripts.extend(room.scripts.clone());
        crate::insert_compiled_map_split_payloads(
            &mut self.map_scripts,
            &mut self.npcs,
            MAP,
            room.attributes
                .map_scripts_label
                .as_deref()
                .context("Long Lake script table")?,
            room.attributes
                .map_events_label
                .as_deref()
                .context("Long Lake event table")?,
            &room,
        )?;
        self.maps.remove(MAP);
        let mut revised = self.assemble_map_module_from_compiled_payloads(MAP)?;
        revised.attributes = room.attributes;
        revised.blocks = room.blocks;
        ensure!(
            revised.attributes == prior.attributes
                && revised.objects == prior.objects
                && revised.events == prior.events
                && revised.trainer_scripts == prior.trainer_scripts
                && revised.script_field_pickups == prior.script_field_pickups,
            "Long Lake original traversal/actor/reward changed"
        );
        ensure!(
            revised.scripts.get("MN_R13_GEOLOGISTText")
                == prior.scripts.get("MN_R13_GEOLOGISTText"),
            "existing geologist story must remain independent"
        );
        self.maps.insert(MAP.into(), revised);
        Ok(())
    }
}
