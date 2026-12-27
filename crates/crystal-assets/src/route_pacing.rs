//! Route pressure pass based on the released bidirectional walking receipts.
//! Post changes are deliberately limited to ordinary numbered trainers: the
//! original positions, trainer programs, event IDs and rewards are unchanged.
use crate::minnesota_talk::street_homes::resident;
use crate::runtime_script_authoring::{command as c, refresh_event_section, text};
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::collections::BTreeSet;

struct Post(&'static str, &'static str, u16, u16, &'static str, u8);
const POSTS: &[Post] = &[
    Post("MnR03C00R00", "MN_R03_T04", 37, 37, "RIGHT", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 4
    Post("MnR03C00R00", "MN_R03_T09", 30, 34, "UP", 2), // was SPRITEMOVEDATA_SPINCOUNTERCLOCKWISE / 2
    Post("MnR03C00R00", "MN_R03_T10", 5, 14, "DOWN", 2), // was SPRITEMOVEDATA_SPINCLOCKWISE / 2
    Post("MnR03C00R00", "MN_R03_T12", 18, 11, "RIGHT", 2), // was SPRITEMOVEDATA_STANDING_UP / 3
    Post("MnR03C00R01", "MN_R03_T01", 37, 1, "UP", 2),  // was SPRITEMOVEDATA_STANDING_LEFT / 1
    Post("MnR03C00R01", "MN_R03_T06", 16, 6, "RIGHT", 0), // was SPRITEMOVEDATA_STANDING_DOWN / 1
    Post("MnR03C00R01", "MN_R03_T07", 7, 8, "UP", 2),   // was SPRITEMOVEDATA_WALK_LEFT_RIGHT / 2
    Post("MnR03C00R01", "MN_R03_T08", 24, 8, "RIGHT", 2), // was SPRITEMOVEDATA_STANDING_UP / 3
    Post("MnR04C00R00", "MN_R04_T02", 41, 25, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 3
    Post("MnR04C00R00", "MN_R04_T03", 14, 20, "LEFT", 2), // was SPRITEMOVEDATA_STANDING_UP / 2
    Post("MnR04C00R00", "MN_R04_T04", 8, 15, "UP", 2),  // was SPRITEMOVEDATA_WALK_UP_DOWN / 3
    Post("MnR04C00R00", "MN_R04_T05", 35, 11, "UP", 2), // was SPRITEMOVEDATA_SPINCOUNTERCLOCKWISE / 3
    Post("MnR04C00R00", "MN_R04_T06", 40, 16, "RIGHT", 2), // was SPRITEMOVEDATA_STANDING_DOWN / 2
    Post("MnR05C00R00", "MN_R05_T09", 24, 29, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 4
    Post("MnR05C00R01", "MN_R05_T01", 12, 36, "UP", 2), // was SPRITEMOVEDATA_STANDING_RIGHT / 1
    Post("MnR05C00R01", "MN_R05_T02", 31, 17, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 3
    Post("MnR05C00R01", "MN_R05_T07", 16, 23, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE / 3
    Post("MnR06C00R00", "MN_R06_T09", 33, 22, "UP", 2), // was SPRITEMOVEDATA_STANDING_RIGHT / 2
    Post("MnR06C00R01", "MN_R06_T02", 45, 7, "UP", 2),  // was SPRITEMOVEDATA_STANDING_RIGHT / 2
    Post("MnR06C00R01", "MN_R06_T06", 17, 27, "UP", 2), // was SPRITEMOVEDATA_WALK_UP_DOWN / 3
    Post("MnR06C00R01", "MN_R06_T08", 45, 16, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 3
    Post("MnR07C00R01", "MN_R07_T01", 13, 35, "UP", 2), // was SPRITEMOVEDATA_SPINCLOCKWISE / 3
    Post("MnR07C00R01", "MN_R07_T02", 19, 15, "UP", 2), // was SPRITEMOVEDATA_WALK_UP_DOWN / 3
    Post("MnR07C00R01", "MN_R07_T03", 55, 17, "RIGHT", 2), // was SPRITEMOVEDATA_WALK_LEFT_RIGHT / 4
    Post("MnR07C00R01", "MN_R07_T04", 51, 7, "LEFT", 2), // was SPRITEMOVEDATA_STANDING_LEFT / 3
    Post("MnR07C00R01", "MN_R07_T11", 17, 26, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 3
    Post("MnR09C01R00", "MN_R09_T05", 3, 45, "LEFT", 2), // was SPRITEMOVEDATA_STANDING_DOWN / 2
    Post("MnR09C01R00", "MN_R09_T06", 34, 37, "UP", 1), // was SPRITEMOVEDATA_STANDING_RIGHT / 3
    Post("MnR09C01R00", "MN_R09_T08", 49, 19, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE / 4
    Post("MnR10C00R00", "MN_R10_T01", 9, 11, "UP", 2),  // was SPRITEMOVEDATA_SPINCLOCKWISE / 3
    Post("MnR10C00R00", "MN_R10_T06", 39, 29, "UP", 2), // was SPRITEMOVEDATA_SPINCOUNTERCLOCKWISE / 4
    Post("MnR10C00R00", "MN_R10_T08", 18, 19, "RIGHT", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 3
    Post("MnR10C00R00", "MN_R10_T11", 14, 24, "RIGHT", 2), // was SPRITEMOVEDATA_SPINCLOCKWISE / 2
    Post("MnR10C00R00", "MN_R10_T13", 32, 20, "UP", 2),    // was SPRITEMOVEDATA_STANDING_DOWN / 2
    Post("MnR10C01R00", "MN_R10_T03", 11, 19, "UP", 2),    // was SPRITEMOVEDATA_STANDING_DOWN / 5
    Post("MnR10C01R00", "MN_R10_T14", 6, 26, "RIGHT", 2),  // was SPRITEMOVEDATA_STANDING_UP / 2
    Post("MnR10C01R00", "MN_R10_T16", 28, 23, "UP", 2),    // was SPRITEMOVEDATA_STANDING_DOWN / 2
    Post("MnR11C00R00", "MN_R11_T09", 45, 35, "UP", 2),    // was SPRITEMOVEDATA_SPINCLOCKWISE / 3
    Post("MnR11C00R00", "MN_R11_T10", 43, 13, "UP", 2), // was SPRITEMOVEDATA_SPINCOUNTERCLOCKWISE / 3
    Post("MnR11C00R00", "MN_R11_T15", 56, 9, "RIGHT", 2), // was SPRITEMOVEDATA_WALK_LEFT_RIGHT / 4
    Post("MnR11C00R01", "MN_R11_T05", 43, 17, "UP", 2), // was SPRITEMOVEDATA_STANDING_LEFT / 5
    Post("MnR11C00R01", "MN_R11_T06", 35, 35, "UP", 2), // was SPRITEMOVEDATA_STANDING_RIGHT / 4
    Post("MnR11C00R01", "MN_R11_T07", 32, 2, "UP", 2),  // was SPRITEMOVEDATA_STANDING_RIGHT / 3
    Post("MnR11C00R01", "MN_R11_T08", 45, 7, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 4
    Post("MnR11C00R02", "MN_R11_T02", 41, 25, "RIGHT", 1), // was SPRITEMOVEDATA_SPINCOUNTERCLOCKWISE / 3
    Post("MnR11C00R02", "MN_R11_T03", 49, 7, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 3
    Post("MnR11C00R02", "MN_R11_T13", 34, 26, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE / 3
    Post("MnR11C00R02", "MN_R11_T18", 41, 10, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE_SLOW / 3
    Post("MnR11C00R03", "MN_R11_T12", 41, 12, "UP", 2), // was SPRITEMOVEDATA_SPINCLOCKWISE / 4
    Post("MnR17C00R00", "MN_R17_T06", 39, 11, "UP", 2), // was SPRITEMOVEDATA_SPINCLOCKWISE / 4
    Post("MnR17C00R01", "MN_R17_T02", 21, 43, "RIGHT", 2), // was SPRITEMOVEDATA_STANDING_RIGHT / 4
    Post("MnR17C00R01", "MN_R17_T03", 22, 19, "RIGHT", 2), // was SPRITEMOVEDATA_STANDING_LEFT / 3
    Post("MnR20C00R00", "MN_R20_T01", 11, 43, "UP", 2), // was SPRITEMOVEDATA_SPINCLOCKWISE / 4
    Post("MnR20C00R00", "MN_R20_T02", 55, 31, "UP", 2), // was SPRITEMOVEDATA_PATROL_CLOCKWISE / 4
    Post("MnR20C00R00", "MN_R20_T13", 31, 45, "RIGHT", 2), // was SPRITEMOVEDATA_STANDING_UP / 3
    Post("MnR20C00R01", "MN_R20_T05", 37, 1, "UP", 2), // was SPRITEMOVEDATA_SPINCOUNTERCLOCKWISE / 4
    Post("MnR20C01R00", "MN_R20_T10", 57, 43, "UP", 2), // was SPRITEMOVEDATA_WALK_UP_DOWN / 4
];

/// Each opening is an existing continuous wooded shoulder, never a ledge,
/// river, story barrier, door or cliff. Copy the route's own dry path block.
struct Cut(&'static str, (u16, u16), &'static str, (u16, u16));
const CUTS: &[Cut] = &[
    Cut("MnR07C00R00", (3, 16), "MnR07C00R00", (8, 11)),
    Cut("MnR07C00R00", (2, 22), "MnR07C00R00", (8, 11)),
    Cut("MnR07C00R00", (2, 23), "MnR07C00R00", (8, 11)),
    Cut("MnR07C00R01", (2, 0), "MnR07C00R00", (8, 11)),
    Cut("MnR07C00R01", (2, 1), "MnR07C00R00", (8, 11)),
    // Inland footpath past the pie shop, retaining the old scenic loop.
    Cut("MnR11C00R01", (20, 18), "MnR11C00R01", (20, 15)),
    Cut("MnR11C00R01", (20, 19), "MnR11C00R01", (20, 15)),
    Cut("MnR11C00R01", (20, 20), "MnR11C00R01", (20, 15)),
    // Direct walking link over level ground beside the basalt overlook.
    Cut("MnR11C00R01", (19, 0), "MnR11C00R01", (20, 15)),
];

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
        "The bridge loop is a long walk. Sit a spell.",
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

const SIGNS: &[(&str, &str, &[&str])] = &[
    (
        "MnR07C00R00",
        "MN_R07_BIRDERText",
        &[
            "West: portage trail to Brainerd.",
            "East: the lake loop crosses both bridges.",
        ],
    ),
    (
        "MnR07C00R00",
        "MN_R07_NORTH_SIGNText",
        &[
            "LEECH LAKE NORTH",
            "BRAINERD SOUTH",
            "West bank: portage",
            "East: bridge loop",
        ],
    ),
    (
        "MnR07C00R01",
        "MN_R07_REST_SIGNText",
        &[
            "OUTLET REST",
            "West bank: portage",
            "East: lake loop",
            "Ask here for care.",
        ],
    ),
    (
        "MnR11C00R01",
        "MN_R11_SIGN_03Text",
        &[
            "BASALT OVERLOOK",
            "North: forest path",
            "South: shore road",
            "Trail aid nearby.",
        ],
    ),
    (
        "MnR11C00R01",
        "MN_R11_SIGN_05Text",
        &[
            "SPLIT ROCK LIGHT",
            "East: lighthouse",
            "North: forest path",
            "West: pie shop",
        ],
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
        let ids: BTreeSet<_> = POSTS
            .iter()
            .map(|p| p.0)
            .chain(CUTS.iter().map(|c| c.0))
            .chain(CARE.iter().map(|c| c.0))
            .chain(SIGNS.iter().map(|s| s.0))
            .collect();
        for id in ids {
            let mut m = self
                .maps
                .get(id)
                .with_context(|| format!("pacing map {id}"))?
                .clone();
            for &Post(_, script, x, y, facing, radius) in POSTS.iter().filter(|p| p.0 == id) {
                let a = m
                    .objects
                    .iter_mut()
                    .find(|a| a.script == script)
                    .with_context(|| format!("pacing post {script}"))?;
                ensure!(
                    (a.x, a.y, a.object_type.as_str()) == (x, y, "OBJECTTYPE_TRAINER"),
                    "pacing post preimage changed {script}"
                );
                a.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{facing}");
                a.move_range_x = 0;
                a.move_range_y = 0;
                a.radius = radius.into();
                a.sightline_direction_override = Some(facing.into());
            }
            for &Cut(_, at, source, from) in CUTS.iter().filter(|c| c.0 == id) {
                let src = self.maps.get(source).context("route path source")?;
                let old = m.blocks[block_index(&m, at)?];
                let new = src.blocks[block_index(src, from)?];
                ensure!(
                    src.attributes.tileset_name == m.attributes.tileset_name,
                    "route path tileset mismatch {id}"
                );
                ensure!(
                    collisions(self, &m, new)?
                        .iter()
                        .map(String::as_str)
                        .eq(["FLOOR"; 4]),
                    "{id} donor {from:?} not floor"
                );
                if old == new {
                    continue;
                }
                ensure!(
                    collisions(self, &m, old)?
                        .iter()
                        .map(String::as_str)
                        .eq(["WALL"; 4]),
                    "{id} cut {at:?} not an unbroken forest block"
                );
                for dx in 0..2 {
                    for dy in 0..2 {
                        ensure!(
                            clear(&m, 2 * at.0 + dx, 2 * at.1 + dy),
                            "{id} cut {at:?} occupied"
                        );
                    }
                }
                let i = block_index(&m, at)?;
                m.blocks[i] = new;
            }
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
            for &(_, label, lines) in SIGNS.iter().filter(|s| s.0 == id) {
                ensure!(m.scripts.contains_key(label), "{id} missing sign {label}");
                text(&mut m, label, lines);
            }
            publish(self, m)?;
        }
        Ok(())
    }
}

impl GameDataSet {
    /// A Continue can carry the old random-walk trainer's slot across an
    /// otherwise compatible release. Snap only idle, unoccupied changed posts.
    /// Newly added care posts never materialize on the player's saved tile.
    pub fn restore_route_pacing_posts(&self, state: &mut crystal_core::state::GameState) {
        use crystal_core::{
            state::BattleMemory,
            world::session::{object_event_initial_facing, raw_event_tile_to_runtime_tile_checked},
        };
        let Some((name, tile, _, _)) = state.overworld.snapshot_identity() else {
            return;
        };
        let Some(room) = self.maps.get(name) else {
            return;
        };
        let safe = matches!(state.battle, BattleMemory::Inactive)
            && state.script_runtime.call_stack.is_empty()
            && !state.script_runtime.text_window_open;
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
        if !safe {
            return;
        }
        let Some(memory) = state.map_object_overrides.get_mut(name) else {
            return;
        };
        if memory.following.is_some() || memory.object_structs.following_queued_step.is_some() {
            return;
        }
        for &Post(_, id, x, y, facing, _) in POSTS.iter().filter(|p| p.0 == name) {
            let Some(index) = room.objects.iter().position(|a| {
                a.script == id && a.sightline_direction_override.as_deref() == Some(facing)
            }) else {
                continue;
            };
            let Some(anchor) = raw_event_tile_to_runtime_tile_checked(x, y) else {
                continue;
            };
            if anchor == tile
                || memory.object_structs.structs.iter().any(|s| {
                    usize::from(s.map_object_index) != index + 1
                        && (s.live_tile == anchor || s.last_tile == Some(anchor))
                })
            {
                continue;
            }
            let Some(slot) = memory
                .object_structs
                .structs
                .iter_mut()
                .find(|s| usize::from(s.map_object_index) == index + 1)
            else {
                continue;
            };
            if slot.initial_tile != anchor
                || slot.step_duration.is_some()
                || slot.last_tile_occupied_remaining_frames != 0
                || slot.strength_moving
                || slot.sliding
                || slot.normal_following
                || slot.following_not_exact_leader_slot.is_some()
            {
                continue;
            }
            slot.live_tile = anchor;
            slot.last_tile = None;
            slot.facing = object_event_initial_facing(&room.objects[index].spritemovedata);
            if let Some(raw) = memory.objects.get_mut(id) {
                raw.x = x;
                raw.y = y;
            }
        }
    }
}
