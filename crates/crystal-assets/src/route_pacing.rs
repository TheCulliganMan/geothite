//! Optional recovery on long routes, without changing any encounter lanes.
//! All original trainer posts, range, facing, movement, native terrain and
//! progression gates are retained. Only off-road care actors are appended.
use crate::minnesota_talk::street_homes::resident;
use crate::runtime_script_authoring::{command as c, refresh_event_section, text};
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::collections::BTreeSet;

struct Care(
    &'static str,
    &'static str,
    (u16, u16),
    &'static str,
    &'static str,
    &'static str,
);
const CARE: &[Care] = &[
    Care(
        "MnR03C00R00",
        "MN_R03_RIVER_CARE",
        (27, 30),
        "SPRITE_MN_VAR_RIVER_WARDEN",
        "RIGHT",
        "River rest stop. The cave is worth a look.",
    ),
    Care(
        "MnR05C00R01",
        "MN_R05_VALLEY_CARE",
        (26, 8),
        "SPRITE_NURSE",
        "RIGHT",
        "Need a break before the climb?",
    ),
    Care(
        "MnR07C00R00",
        "MN_R07_LAKE_CARE",
        (49, 40),
        "SPRITE_MN_VAR_RIVER_WARDEN",
        "LEFT",
        "The two bridges are a long walk. Sit a spell.",
    ),
    Care(
        "MnR07C00R01",
        "MN_R07_OUTLET_CARE",
        (14, 30),
        "SPRITE_NURSE",
        "RIGHT",
        "Welcome to the outlet rest stop!",
    ),
    Care(
        "MnR09C01R00",
        "MN_R09_RIDGE_CARE",
        (7, 47),
        "SPRITE_NURSE",
        "UP",
        "A long way from town, isn't it?",
    ),
    Care(
        "MnR10C00R00",
        "MN_R10_MINE_CARE",
        (43, 23),
        "SPRITE_NURSE",
        "UP",
        "Welcome to our mine first-aid post.",
    ),
    Care(
        "MnR11C00R01",
        "MN_R11_OVERLOOK_CARE",
        (37, 12),
        "SPRITE_MN_VAR_RIVER_WARDEN",
        "RIGHT",
        "Rest here by the overlook. Split Rock Center is to the south.",
    ),
];

fn block_index(m: &MapModule, (x, y): (u16, u16)) -> Result<usize> {
    ensure!(
        x < m.attributes.width && y < m.attributes.height,
        "{}: pacing block outside map",
        m.id
    );
    Ok(usize::from(y) * usize::from(m.attributes.width) + usize::from(x))
}
fn clear(m: &MapModule, x: u16, y: u16) -> bool {
    !m.objects.iter().any(|o| (o.x, o.y) == (x, y))
        && !m.events.warps.iter().any(|o| (o.x, o.y) == (x, y))
        && !m.events.bg_events.iter().any(|o| (o.x, o.y) == (x, y))
        && !m.events.coord_events.iter().any(|o| (o.x, o.y) == (x, y))
}
fn collisions<'a>(data: &'a GameDataSet, m: &MapModule, b: u16) -> Result<&'a [String]> {
    Ok(data
        .tilesets
        .get(&m.attributes.tileset_name)
        .context("pacing tileset")?
        .collision
        .get(&format!("{b:02x}"))
        .context("pacing collision")?
        .as_slice())
}
fn publish(data: &mut GameDataSet, mut m: MapModule) -> Result<()> {
    refresh_event_section(&mut m);
    let id = m.id.clone();
    let bytes = m
        .blocks
        .iter()
        .copied()
        .map(u8::try_from)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    data.map_blocks.insert(
        m.attributes
            .blocks_label
            .clone()
            .context("route blocks label")?,
        encode_base64_bytes(&bytes),
    );
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        &id,
        m.attributes
            .map_scripts_label
            .as_deref()
            .context("route scripts label")?,
        m.attributes
            .map_events_label
            .as_deref()
            .context("route events label")?,
        &m,
    )?;
    data.maps.remove(&id);
    let mut rebuilt = data.assemble_map_module_from_compiled_payloads(&id)?;
    rebuilt.blocks = m.blocks;
    rebuilt.attributes = m.attributes;
    data.maps.insert(id, rebuilt);
    Ok(())
}
impl GameDataSet {
    pub fn materialize_route_pacing(&mut self) -> Result<()> {
        let ids: BTreeSet<_> = CARE.iter().map(|c| c.0).collect();
        for id in ids {
            let mut m = self
                .maps
                .get(id)
                .with_context(|| format!("pacing map {id}"))?
                .clone();
            for &Care(_, script, (x, y), sprite, facing, greeting) in
                CARE.iter().filter(|c| c.0 == id)
            {
                if m.objects.iter().any(|a| a.script == script) {
                    continue;
                }
                ensure!(clear(&m, x, y), "{id} aid post occupied at {x},{y}");
                let block = m.blocks[block_index(&m, (x / 2, y / 2))?];
                ensure!(
                    collisions(self, &m, block)?
                        .get(usize::from(2 * (y % 2) + x % 2))
                        .is_some_and(|v| v == "FLOOR"),
                    "{id} aid post not on floor"
                );
                let (mut a, _) = resident(script, sprite, (x, y), facing);
                a.hram_y = -1;
                m.objects.push(a);
                let offer = format!("{script}Text");
                let healed = format!("{script}Healed");
                let no = format!("{script}Decline");
                text(&mut m, &offer, &[greeting, "Shall I heal your team?"]);
                text(
                    &mut m,
                    &healed,
                    &["Your team is rested. Take care out there!"],
                );
                m.scripts.insert(
                    script.into(),
                    json!([
                        c("faceplayer", &[]),
                        c("opentext", &[]),
                        c("writetext", &[&offer]),
                        c("yesorno", &[]),
                        c("iffalse", &[&no]),
                        c("special", &["HealParty"]),
                        c("writetext", &[&healed]),
                        c("waitbutton", &[]),
                        c("closetext", &[]),
                        c("end", &[])
                    ]),
                );
                m.scripts
                    .insert(no, json!([c("closetext", &[]), c("end", &[])]));
            }
            publish(self, m)?;
        }
        Ok(())
    }
}

impl GameDataSet {
    /// New optional care actors never materialize on a saved player tile.
    /// Existing trainers, roaming slots and their facing are deliberately left alone.
    pub fn restore_route_pacing_posts(&self, state: &mut crystal_core::state::GameState) {
        use crystal_core::world::session::raw_event_tile_to_runtime_tile_checked;
        let Some((name, tile, _, _)) = state.overworld.snapshot_identity() else {
            return;
        };
        let Some(room) = self.maps.get(name) else {
            return;
        };
        for &Care(_, id, (x, y), _, _, _) in CARE.iter().filter(|c| c.0 == name) {
            let Some(anchor) = raw_event_tile_to_runtime_tile_checked(x, y) else {
                continue;
            };
            let Some(index) = room.objects.iter().position(|a| a.script == id) else {
                continue;
            };
            let blocked = anchor == tile
                || state.map_object_overrides.get(name).is_some_and(|m| {
                    m.object_structs.structs.iter().any(|s| {
                        usize::from(s.map_object_index) != index + 1
                            && (s.live_tile == anchor || s.last_tile == Some(anchor))
                    })
                });
            if blocked {
                state
                    .map_object_overrides
                    .entry(name.to_owned())
                    .or_default()
                    .hidden_object_identifiers
                    .insert(id.into());
            }
        }
    }
}
