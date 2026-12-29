//! The Gunflint portage and Ely visitor center. Keep the old lake circuit,
//! dock, preserve check-in and survey shelter independent of the public road.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use crystal_core::map::MapConnection;
use crystal_core::state::{GameState, OverworldMemory};
use serde_json::{Value, json};

use super::street_homes::{blocks, warp};
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule};

#[path = "boundary_landing/visitor.rs"]
mod visitor;

const LAKE: &str = "MnR12C00R00";
const PORTAGE: &str = "MnR12C00R01";
const FORK: &str = "MnR13C00R00";
const CEDAR: &str = "MnR13C00R01";
const LANDING: &str = "MnR13C00R02";
const CENTER: &str = "MnBoundaryVisitorCenter";
const CENTER_ID: &str = "MN_BOUNDARY_VISITOR_CENTER";

// Shared by the compiled hall and its timber interior projection. Three
// counter bays face a cross aisle. Both exhibits are solid along row five.
pub(crate) const HALL: [[u16; 12]; 9] = [
    [0x49; 12],
    [0x49; 12],
    [
        0x49, 0x49, 0x4d, 0x4d, 0x49, 0x4d, 0x4d, 0x49, 0x4d, 0x4d, 0x4d, 0x49,
    ],
    [
        0x49, 0x49, 0x4f, 0x4f, 0x49, 0x4f, 0x4f, 0x49, 0x4f, 0x4f, 0x4f, 0x49,
    ],
    [0x4d; 12],
    [
        0x4d, 0x49, 0x49, 0x49, 0x4d, 0x4d, 0x4d, 0x4d, 0x49, 0x49, 0x49, 0x4d,
    ],
    [0x4d; 12],
    [0x4d; 12],
    [
        0x49, 0x49, 0x49, 0x49, 0x4d, 0x25, 0x26, 0x4d, 0x49, 0x49, 0x49, 0x49,
    ],
];

// Coordinates below are 32px blocks. Existing collision, including water,
// ice, cliffs and the Strength pocket, comes from the original route sheets.
const TRAIL: u16 = 0x01;
const CLEARING: u16 = 0x83;
const GUNFLINT_TRAIL: u16 = 0x36;

impl GameDataSet {
    /// Join the public Gunflint and Ely roads in the open-roads edition.
    ///
    /// # Errors
    /// Returns an error if the hall or its native scripts cannot be assembled.
    pub fn materialize_boundary_landing(&mut self) -> Result<()> {
        if !compatible(self) {
            return Ok(());
        }
        let text: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/boundary_landing.json"
        )))?;
        self.apply_minnesota_dialogue(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/boundary_directions.json"
        )))?;
        // The bank and saddle change terrain only. Retain their original
        // cave doors, optional obstacles and compiled encounter tables.
        for id in [LAKE, CEDAR] {
            let map = self.maps.get_mut(id).context("public trail map")?;
            if id == LAKE {
                lake_walk(map);
            } else {
                cedar(map);
            }
            let key = map
                .attributes
                .blocks_label
                .clone()
                .context("trail blocks")?;
            self.map_blocks.insert(key, blocks(&map.blocks)?);
        }
        for id in [PORTAGE, FORK, LANDING] {
            let mut map = self.maps[id].clone();
            let mut events: Vec<Value> = map
                .map_event_section_commands
                .iter()
                .map(|row| json!({"command":row.command, "args":row.args}))
                .collect();
            match id {
                PORTAGE => {
                    // These two edges already meet below the basecamp seam.
                    // Gunflint row 4 is the latitude of the fork's row 2.
                    join(&mut map, "west", FORK, 2, "NORTH | EAST | WEST");
                    portage(&mut map);
                    board(&mut map, &mut events, &text, "MnBoundaryPortage", 47, 7)?;
                }
                FORK => {
                    join(&mut map, "east", PORTAGE, -2, "SOUTH | NORTH | EAST");
                    fork(&mut map);
                    board(&mut map, &mut events, &text, "MnBoundaryFork", 34, 6)?;
                }
                _ => {
                    landing(&mut map);
                    // Each doorway targets the corresponding indoor floor.
                    // The other two slots receive the returning visitor.
                    let end = events
                        .iter()
                        .position(|e| e["command"] == "def_coord_events")
                        .context("Boundary visitor entrance")?;
                    events.splice(
                        end..end,
                        [
                            warp(27, 17, CENTER_ID, 3),
                            warp(28, 17, CENTER_ID, 4),
                            warp(27, 18, CENTER_ID, 3),
                            warp(28, 18, CENTER_ID, 4),
                        ],
                    );
                }
            }
            if matches!(id, PORTAGE | FORK) {
                self.map_attributes
                    .insert(id.to_owned(), map.attributes.clone());
            }
            self.publish_street(map, events)?;
        }
        visitor::install(self, &text)
    }

    /// A few old clearings lie underneath the new lodge. Move a returning
    /// hiker to the apron only when this exact pair of doors is installed.
    pub fn restore_boundary_landing(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        if map_name == LANDING
            && (22..34).contains(&tile.x)
            && (10..18).contains(&tile.y)
            && self.maps.get(LANDING).is_some_and(|map| {
                map.events
                    .warps
                    .first()
                    .is_some_and(|w| w.target_map_constant == CENTER_ID)
            })
        {
            tile.x = if tile.x < 28 { 27 } else { 28 };
            tile.y = 18;
        }
    }
}

// Require the authored Shores roads, their public exits and their native
// wall/door quadrants. Leave replacements and custom crossings alone.
fn compatible(data: &GameDataSet) -> bool {
    if data.maps.contains_key(CENTER)
        || data.runtime_map_metadata.contains_key(CENTER_ID)
        || !data.runtime_map_metadata.contains_key(LANDING)
        || !data.marts.0.contains_key("MART_MN_ELY")
        || !data
            .maps
            .get("MnLeagueLobby")
            .is_some_and(|m| m.attributes.tileset_name == "mn_echo_league")
        || ![
            "MnEly",
            "MnGrandMarais",
            "MnMaraisCedarApproach",
            "MnBoundaryWaters",
        ]
        .iter()
        .all(|id| data.maps.contains_key(*id))
    {
        return false;
    }
    for (id, bank, height, start) in [
        (LAKE, "mn_winter_gunflint", 24, [0x5a, 0x70, 0x71, 0x70]),
        (PORTAGE, "mn_winter_gunflint", 8, [0x6d, 0x72, 0x72, 0x5a]),
        (
            FORK,
            "mn_outdoor_winter_stairs",
            24,
            [0x9b, 0x9b, 0x9f, 0x90],
        ),
        (CEDAR, "mn_winter_north_shore", 24, [0xa3, 0xa4, 0xa3, 0x68]),
        (
            LANDING,
            "mn_winter_north_shore",
            16,
            [0x8f, 0xa7, 0x8f, 0x8f],
        ),
    ] {
        let Some(map) = data.maps.get(id) else {
            return false;
        };
        let a = &map.attributes;
        if a.tileset_name != bank
            || a.width != 32
            || a.height != height
            || map.blocks.len() != 32 * usize::from(height)
            || !map.blocks.starts_with(&start)
            || a.connections.len() != 2
            || !map.script_block_changes.is_empty()
        {
            return false;
        }
        let Some(sheet) = data.tilesets.get(bank) else {
            return false;
        };
        let cells = |block: &str, expected: [&str; 4]| {
            sheet
                .collision
                .get(block)
                .is_some_and(|c| c.as_slice() == expected)
        };
        if !cells(
            if matches!(id, LAKE | PORTAGE) {
                "36"
            } else {
                "01"
            },
            ["FLOOR"; 4],
        ) {
            return false;
        }
        if id == LANDING
            && (!map.events.warps.is_empty()
                || !cells("1a", ["WALL", "WALL", "WALL", "DOOR"])
                || !cells("1d", ["WALL", "WALL", "DOOR", "WALL"])
                || map
                    .objects
                    .iter()
                    .any(|o| (22..34).contains(&o.x) && (10..18).contains(&o.y)))
        {
            return false;
        }
    }
    [
        (LAKE, "west", "MnBoundaryWaters", 2),
        (LAKE, "south", PORTAGE, 0),
        (PORTAGE, "north", LAKE, 0),
        (PORTAGE, "east", "MnMaraisCedarApproach", -4),
        (FORK, "north", "MnBoundaryWaters", 0),
        (FORK, "south", CEDAR, 0),
        (CEDAR, "north", FORK, 0),
        (CEDAR, "south", LANDING, 0),
        (LANDING, "north", CEDAR, 0),
        (LANDING, "south", "MnEly", 5),
    ]
    .into_iter()
    .all(|(id, dir, target, offset)| {
        data.maps[id]
            .attributes
            .connections
            .iter()
            .any(|edge| edge.direction == dir && edge.target_map == target && edge.offset == offset)
    })
}

fn join(map: &mut MapModule, direction: &str, to: &str, offset: i32, flags: &str) {
    map.attributes.connections.push(MapConnection {
        direction: direction.to_owned(),
        target_map: to.to_owned(),
        offset,
    });
    map.attributes.connection_flags = Some(flags.to_owned());
}

fn board(
    map: &mut MapModule,
    events: &mut Vec<Value>,
    text: &BTreeMap<String, Value>,
    name: &str,
    x: u16,
    y: u16,
) -> Result<()> {
    let label = format!("{name}Text");
    map.scripts
        .insert(name.into(), json!([command("jumptext", &[&label])]));
    map.scripts.insert(label.clone(), text[&label].clone());
    let end = events
        .iter()
        .position(|e| e["command"] == "def_object_events")
        .context("portage message board")?;
    events.insert(
        end,
        command(
            "bg_event",
            &[&x.to_string(), &y.to_string(), "BGEVENT_READ", name],
        ),
    );
    Ok(())
}

// All five parent sheets are 32 blocks across. Draw short orthogonal
// segments so the track can turn without clipping an adjoining pond.
fn path(map: &mut MapModule, ink: u16, points: &[(usize, usize)]) {
    for edge in points.windows(2) {
        let [(x, y), (u, v)] = [edge[0], edge[1]];
        for row in y.min(v)..=y.max(v) {
            map.blocks[row * 32 + x.min(u)..=row * 32 + x.max(u)].fill(ink);
        }
    }
}

fn lake_walk(map: &mut MapModule) {
    // The short way to the survey shelter stays on the south bank. Keep
    // Loobit Lake, the northern ice, Raven Rock and the hidden trail intact.
    path(
        map,
        GUNFLINT_TRAIL,
        &[(24, 23), (23, 23), (23, 18), (10, 18), (10, 14), (0, 14)],
    );
    // Move the sedges to both shoulders of the narrowest bank.
    path(map, 0x3d, &[(12, 17), (14, 17)]);
    path(map, 0x3d, &[(18, 17), (20, 17)]);
    path(map, 0x3d, &[(7, 18), (8, 18)]);
    map.blocks[21 * 32 + 22] = 0x73;
}

fn portage(map: &mut MapModule) {
    // Turn below the ranger and hiker. Players taking the hut spur can
    // still challenge the lookout, without him catching both lanes.
    path(
        map,
        GUNFLINT_TRAIL,
        &[
            (31, 3),
            (30, 3),
            (30, 4),
            (21, 4),
            (21, 5),
            (18, 5),
            (18, 4),
            (0, 4),
        ],
    );
    path(map, GUNFLINT_TRAIL, &[(24, 4), (24, 0)]);
    map.blocks[3 * 32 + 23] = 0x41;
    path(map, 0x3d, &[(25, 5), (27, 5)]);
    path(map, 0x3d, &[(6, 3), (7, 3)]);
    // Keep a way round the patrolling trainer through the meadow.
    path(map, 0x3c, &[(10, 5), (10, 6), (15, 6), (15, 5)]);
    map.blocks[5 * 32 + 14] = 0x43;
}

fn fork(map: &mut MapModule) {
    // The portage skirts the upper rim of Wind Tor. A short north arm
    // reaches the public dock. Keep the ice run and both cliff faces.
    path(map, TRAIL, &[(31, 2), (16, 2), (16, 0)]);
    map.blocks[3 * 32 + 17] = 0x88;
    path(
        map,
        TRAIL,
        &[
            (16, 2),
            (16, 6),
            (15, 6),
            (15, 13),
            (13, 13),
            (13, 17),
            (11, 17),
            (11, 23),
        ],
    );
    path(map, CLEARING, &[(26, 1), (29, 1)]);
    path(map, CLEARING, &[(16, 7), (16, 11)]);
    path(map, CLEARING, &[(12, 15), (12, 17)]);
    // Pass the lake-side spur on the far side of the grass saddle.
    path(map, CLEARING, &[(10, 21), (10, 23)]);
}

fn cedar(map: &mut MapModule) {
    // West of the boulder pocket the road bends past Harper's shelter
    // and follows the saddle between two outcrops. Both overlooks remain.
    path(
        map,
        TRAIL,
        &[
            (11, 0),
            (11, 3),
            (10, 3),
            (10, 10),
            (13, 10),
            (13, 16),
            (15, 16),
            (15, 22),
            (17, 22),
            (17, 23),
        ],
    );
    path(map, CLEARING, &[(14, 19), (14, 21)]);
}

fn landing(map: &mut MapModule) {
    // Lead past the east wall to a broad forecourt with the two existing
    // ponds still framing the lodge. No exit is hidden behind a building.
    path(
        map,
        TRAIL,
        &[
            (17, 0),
            (17, 9),
            (13, 9),
            (13, 10),
            (15, 10),
            (15, 14),
            (17, 14),
            (17, 15),
        ],
    );
    path(map, CLEARING, &[(11, 9), (12, 9), (12, 10), (11, 10)]);
    path(map, CLEARING, &[(14, 11), (14, 13)]);
    // A rear clearing keeps the lower roof in view as you come down
    // from the north and joins the west pond without a hidden passage.
    path(map, CLEARING, &[(11, 4), (15, 4)]);
    // Keep the grass that flanked the old clearing on the east shoulder.
    path(map, 0x84, &[(18, 4), (18, 7)]);
    map.blocks[4 * 32 + 16] = 0xa9;
    // Transplant the pair of headbutt pines to the west edge of the apron.
    map.blocks[11 * 32 + 13] = 0x8e;
    for (row, course) in [
        [0x18, 0x1f, 0x1f, 0x1f, 0x1f, 0x19],
        [0x13, 0x0f, 0x13, 0x0f, 0x13, 0x0f],
        [0x13, 0x0f, 0x13, 0x0f, 0x13, 0x0f],
        [0x1c, 0x1e, 0x1a, 0x1d, 0x1e, 0x11],
    ]
    .into_iter()
    .enumerate()
    {
        let start = 32 * (5 + row) + 11;
        map.blocks[start..start + 6].copy_from_slice(&course);
    }
}
