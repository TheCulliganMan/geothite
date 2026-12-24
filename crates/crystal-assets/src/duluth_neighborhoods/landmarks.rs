//! Two optional trips off Duluth's existing streets. Append only to the
//! verified Shores layout so a different harbor keeps its own navigation.
use anyhow::{Context, Result};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::collision::PlayerTraversalState;
use serde_json::Value;
use std::collections::BTreeMap;

use super::{CITY, GameDataSet, Resident, TOWN, Tile, command, talker, warp};
use crate::timber_interiors::{manor, ore_ship};

#[path = "visits.rs"]
mod visits;

const DECK: &str = "MN_DULUTH_ORE_DECK";
const MESS: &str = "MN_DULUTH_ORE_MESS";
const HOLD: &str = "MN_DULUTH_ORE_HOLD";
const BRIDGE: &str = "MN_DULUTH_ORE_BRIDGE";
const HALL: &str = "MN_DULUTH_MANOR_HALL";
const GALLERY: &str = "MN_DULUTH_MANOR_GALLERY";
const ATTIC: &str = "MN_DULUTH_MANOR_ATTIC";

struct Visit {
    name: &'static str,
    constant: &'static str,
    back: (&'static str, u16),
    stairs: &'static [(Tile, &'static str)],
    people: &'static [Resident],
    fixtures: &'static [(Tile, &'static str)],
}

// Slots 1 and 2 are the return carpet. 3 is the arrival square. Each
// stair then takes a pair: the ladder followed by its own safe landing.
const ROOMS: &[Visit] = &[
    Visit {
        name: "MnDuluthOreDeck",
        constant: DECK,
        back: (CITY, 98),
        stairs: &[((6, 6), MESS), ((18, 6), HOLD), ((28, 6), BRIDGE)],
        people: &[
            ((7, 9), "SAILOR", "LEFT", "MnBellDeckhand"),
            ((25, 9), "TEACHER", "UP", "MnBellMate"),
        ],
        fixtures: &[((13, 7), "MnBellHatch")],
    },
    Visit {
        name: "MnDuluthOreMess",
        constant: MESS,
        back: (DECK, 5),
        stairs: &[],
        people: &[
            ((4, 3), "POKEFAN_F", "DOWN", "MnBellCook"),
            ((9, 5), "FISHER", "LEFT", "MnBellGreaser"),
        ],
        fixtures: &[((2, 3), "MnBellShelf")],
    },
    Visit {
        name: "MnDuluthOreHold",
        constant: HOLD,
        back: (DECK, 7),
        stairs: &[],
        people: &[
            ((2, 7), "GRAMPS", "RIGHT", "MnBellLoader"),
            ((17, 7), "LASS", "LEFT", "MnBellCadet"),
        ],
        fixtures: &[
            ((4, 5), "MnBellRed"),
            ((10, 5), "MnBellGold"),
            ((16, 5), "MnBellGreen"),
        ],
    },
    Visit {
        name: "MnDuluthOreBridge",
        constant: BRIDGE,
        back: (DECK, 9),
        stairs: &[],
        people: &[
            ((5, 4), "COOLTRAINER_F", "LEFT", "MnBellCaptain"),
            ((9, 3), "SUPER_NERD", "LEFT", "MnBellLookout"),
        ],
        fixtures: &[((8, 5), "MnBellChart"), ((4, 3), "MnBellWheel")],
    },
    Visit {
        name: "MnDuluthManorHall",
        constant: HALL,
        back: (CITY, 100),
        stairs: &[((14, 2), GALLERY)],
        people: &[((6, 9), "GRANNY", "RIGHT", "MnManorKeeper")],
        fixtures: &[((8, 3), "MnManorOrgan")],
    },
    Visit {
        name: "MnDuluthManorGallery",
        constant: GALLERY,
        back: (HALL, 5),
        stairs: &[((2, 2), ATTIC)],
        people: &[],
        fixtures: &[((6, 3), "MnManorPortrait"), ((9, 7), "MnManorModel")],
    },
    Visit {
        name: "MnDuluthManorAttic",
        constant: ATTIC,
        back: (GALLERY, 5),
        stairs: &[],
        people: &[],
        fixtures: &[((6, 5), "MnManorToy")],
    },
];

pub(super) fn install(data: &mut GameDataSet, blocks: &mut [u8]) -> Result<Vec<Value>> {
    let words: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/duluth_visits.json"
    )))?;
    if ROOMS.iter().any(|r| {
        data.map_attributes.contains_key(r.name)
            || data.runtime_map_metadata.contains_key(r.constant)
    }) || words.keys().any(|s| {
        data.map_scripts.contains_key(s)
            || s.strip_suffix("Text")
                .is_some_and(|key| data.map_scripts.contains_key(key))
    }) {
        return Ok(Vec::new());
    }
    let at = |x: usize, y: usize| y / 2 * 64 + x / 2;
    // All of this berth was open water. Keep both fishing pontoons,
    // the lift channel, the public pier and all shoreline squares.
    for y in (78..=84).step_by(2) {
        blocks[at(30, y)..=at(58, y)].fill(0x05);
    }
    blocks[at(32, 84)] = 0x1a;
    blocks[at(22, 86)..=at(32, 86)].fill(0x9a);
    blocks[at(82, 28)] = 0x1a;
    // Prepare every destination before resolving multi-floor references.
    data.map_scripts.extend(words);
    visits::install(&mut data.map_scripts);
    for (id, r) in (59_u16..).zip(ROOMS) {
        let plan = ore_ship::plan(r.name)
            .or_else(|| manor::plan(r.name))
            .context("Duluth visit plan")?;
        let label = data.register_duluth_room(r.name, r.constant, id, &plan)?;
        let (x, y) = plan.exit;
        let (map, slot) = r.back;
        let mut rows = vec![
            command("db", &["0", "0"]),
            command("def_warp_events", &[]),
            warp((x, y), map, slot),
            warp((x + 1, y), map, slot),
            warp((x, y - 1), r.constant, 3),
        ];
        for (anchor, &((sx, sy), to)) in (5_u16..).step_by(2).zip(r.stairs) {
            rows.push(warp((sx, sy), to, 3));
            rows.push(warp((sx, sy + 1), r.constant, anchor));
        }
        rows.push(command("def_coord_events", &[]));
        rows.push(command("def_bg_events", &[]));
        for &((fx, fy), script) in r.fixtures {
            rows.push(command(
                "bg_event",
                &[&fx.to_string(), &fy.to_string(), "BGEVENT_READ", script],
            ));
        }
        rows.push(command("def_object_events", &[]));
        let people = r
            .people
            .iter()
            .map(|&p| talker(p, &mut rows))
            .collect::<Vec<_>>();
        data.npcs
            .insert(r.name.into(), serde_json::to_value(people)?);
        data.map_scripts.insert(label, Value::Array(rows));
    }
    for r in ROOMS {
        let room = data.assemble_map_module_from_compiled_payloads(r.name)?;
        data.maps.insert(r.name.into(), room);
    }
    Ok(vec![
        warp((33, 85), DECK, 3),
        warp((33, 86), CITY, 98),
        warp((83, 29), HALL, 3),
        warp((83, 30), CITY, 100),
    ])
}

impl GameDataSet {
    /// Old Surf saves under the freighter or gangway resume alongside it.
    /// Retain the boat, heading, progression and every other legal square.
    pub(crate) fn restore_duluth_berth(&self, state: &mut GameState) {
        let OverworldMemory::Active {
            map_name,
            tile,
            mode,
            ..
        } = &mut state.overworld
        else {
            return;
        };
        if map_name != TOWN
            || mode.traversal_state() != PlayerTraversalState::Surf
            || !self.maps.get(TOWN).is_some_and(|map| {
                map.events
                    .warps
                    .iter()
                    .any(|w| w.target_map == DECK && (w.x, w.y) == (33, 85))
            })
        {
            return;
        }
        match (tile.x, tile.y) {
            (30..=59, 78..=85) | (22..=33, 86..=87) => tile.y = 88,
            _ => {}
        }
    }
}
