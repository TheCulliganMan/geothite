//! Two optional trips off Duluth's existing streets. Append only to the
//! verified Shores layout so a different harbor keeps its own navigation.
use anyhow::{Context, Result};
use crystal_core::state::{GameState, OverworldMemory};
use crystal_core::world::collision::PlayerTraversalState;
use crystal_core::world::encounters::{
    WildEncounter, WildEncounterData, WildEncounterTable, WildEncounterZone,
};
use crystal_core::world::map::TilePosition;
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
        stairs: &[((20, 2), GALLERY)],
        people: &[
            ((9, 16), "GRANNY", "RIGHT", "MnManorKeeper"),
            ((15, 5), "MITWIST", "DOWN", "MnManorHallSpirit"),
        ],
        fixtures: &[
            ((6, 3), "MnManorOrgan"),
            ((7, 3), "MnManorOrgan"),
            ((9, 2), "MnManorOrgan"),
            ((9, 3), "MnManorOrgan"),
        ],
    },
    Visit {
        name: "MnDuluthManorGallery",
        constant: GALLERY,
        back: (HALL, 5),
        stairs: &[((2, 2), ATTIC)],
        people: &[((15, 6), "MITWIST", "LEFT", "MnManorGallerySpirit")],
        fixtures: &[
            ((10, 3), "MnManorPortrait"),
            ((11, 3), "MnManorPortrait"),
            ((12, 3), "MnManorPortrait"),
            ((13, 3), "MnManorPortrait"),
            ((18, 7), "MnManorModel"),
            ((19, 7), "MnManorModel"),
            ((21, 6), "MnManorModel"),
        ],
    },
    Visit {
        name: "MnDuluthManorAttic",
        constant: ATTIC,
        back: (GALLERY, 5),
        stairs: &[],
        people: &[
            ((14, 10), "MITWIST", "LEFT", "MnManorAtticSpirit"),
            ((11, 8), "MITWIST", "RIGHT", "MnManorBoatSpirit"),
        ],
        fixtures: &[
            ((12, 9), "MnManorToy"),
            ((13, 9), "MnManorToy"),
            ((12, 8), "MnManorToy"),
            ((13, 8), "MnManorToy"),
        ],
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
        let mut rows = vec![command("db", &["0", "0"]), command("def_warp_events", &[])];
        // The numbered arrival slot stays 3. North-facing stair shafts
        // line up at x=20 (Hall/Gallery) and x=2 (Gallery/Attic).
        // Upstairs no south carpet warps: cross a real staircase to descend.
        if matches!(r.constant, GALLERY | ATTIC) {
            let sx = if r.constant == GALLERY { 20 } else { 2 };
            rows.extend([
                warp((sx, 2), map, slot),
                warp((sx + 2, 3), r.constant, 2),
                warp((sx, 3), r.constant, 3),
            ]);
        } else {
            rows.extend([
                warp((x, y), map, slot),
                warp((x + 1, y), map, slot),
                warp((x, y - 1), r.constant, 3),
            ]);
        }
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
        if matches!(r.constant, HALL | GALLERY | ATTIC) {
            let scene = match r.constant {
                HALL => "MnManorArrival",
                GALLERY => "MnManorGalleryArrival",
                _ => "MnManorAtticArrival",
            };
            let constant = format!("SCENE_{}_ARRIVAL", r.constant);
            data.story_event_script_constants
                .maps
                .entry(r.name.into())
                .or_default()
                .insert(constant.clone(), 0);
            data.map_scripts
                .get_mut(&format!("{}_MapScripts", r.name))
                .and_then(Value::as_array_mut)
                .context("Manor arrivals")?
                .insert(1, command("scene_script", &[scene, &constant]));
            let callback = match r.constant {
                HALL => "MnManorHallObjects",
                GALLERY => "MnManorGalleryObjects",
                _ => "MnManorAtticObjects",
            };
            data.map_scripts
                .get_mut(&format!("{}_MapScripts", r.name))
                .and_then(Value::as_array_mut)
                .context("Manor spirit callback")?
                .push(command("callback", &["MAPCALLBACK_OBJECTS", callback]));
        }
    }
    for r in ROOMS {
        let room = data.assemble_map_module_from_compiled_payloads(r.name)?;
        data.maps.insert(r.name.into(), room);
    }
    install_haunts(data)?;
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

// Indoor encounters only in the dusty/dark side wings. The entrance,
// central runner, story fixtures and stair landings are safe.
fn install_haunts(data: &mut GameDataSet) -> Result<()> {
    type Slot = (&'static str, u8);
    fn table(slots: &[Slot; 7]) -> Vec<WildEncounter> {
        slots
            .iter()
            .map(|&(species, level)| WildEncounter {
                species: species.into(),
                level,
            })
            .collect()
    }
    fn zone(
        id: &str,
        [min_x, min_y, max_x, max_y]: [i16; 4],
        rates: [u8; 3],
        day: &[Slot; 7],
        night: &[Slot; 7],
    ) -> WildEncounterZone {
        WildEncounterZone {
            id: id.into(),
            min_x,
            min_y,
            max_x,
            max_y,
            grass_rates: ["morning", "day", "night"]
                .into_iter()
                .zip(rates)
                .map(|(t, r)| (t.into(), r))
                .collect(),
            grass: WildEncounterTable {
                morning: table(day),
                day: table(day),
                night: table(night),
            },
        }
    }
    // Seven native slots per period: 30/30/20/10/5/4/1%.
    // Common Mitwist and Owletch, stronger ghosts deeper in the house.
    const HALL_DAY: [Slot; 7] = [
        ("MITWIST", 29),
        ("OWLETCH", 28),
        ("MITWIST", 31),
        ("CROWSCARE", 32),
        ("OWLETCH", 30),
        ("DOUBLEHEX", 33),
        ("WRECKQUIEM", 34),
    ];
    const HALL_NIGHT: [Slot; 7] = [
        ("MITWIST", 30),
        ("OWLETCH", 29),
        ("CROWSCARE", 31),
        ("MITWIST", 32),
        ("DOUBLEHEX", 33),
        ("CROWSCARE", 34),
        ("WRECKQUIEM", 35),
    ];
    const GALLERY_DAY: [Slot; 7] = [
        ("MITWIST", 32),
        ("MISPAIR", 34),
        ("OWLETCH", 31),
        ("CROWSCARE", 34),
        ("HOLLOWL", 35),
        ("DOUBLEHEX", 35),
        ("WRECKQUIEM", 36),
    ];
    const GALLERY_NIGHT: [Slot; 7] = [
        ("MISPAIR", 34),
        ("CROWSCARE", 33),
        ("MITWIST", 32),
        ("HOLLOWL", 35),
        ("OWLETCH", 33),
        ("DOUBLEHEX", 36),
        ("WRECKQUIEM", 37),
    ];
    const ATTIC_DAY: [Slot; 7] = [
        ("MISPAIR", 35),
        ("MITWIST", 33),
        ("HOLLOWL", 36),
        ("CROWSCARE", 35),
        ("DOUBLEHEX", 37),
        ("WRECKQUIEM", 38),
        ("MISPAIR", 38),
    ];
    const ATTIC_NIGHT: [Slot; 7] = [
        ("MISPAIR", 36),
        ("HOLLOWL", 36),
        ("CROWSCARE", 35),
        ("DOUBLEHEX", 37),
        ("MITWIST", 34),
        ("WRECKQUIEM", 38),
        ("MISPAIR", 39),
    ];
    for (name, zones) in [
        (
            "MnDuluthManorHall",
            vec![
                zone(
                    "MN_HABITAT_MANOR_PARLOR",
                    [2, 10, 7, 17],
                    [10, 10, 16],
                    &HALL_DAY,
                    &HALL_NIGHT,
                ),
                zone(
                    "MN_HABITAT_MANOR_DINING",
                    [18, 10, 23, 17],
                    [10, 10, 16],
                    &HALL_DAY,
                    &HALL_NIGHT,
                ),
            ],
        ),
        (
            "MnDuluthManorGallery",
            vec![
                zone(
                    "MN_HABITAT_MANOR_WEST_BEDROOM",
                    [2, 10, 7, 17],
                    [14, 14, 20],
                    &GALLERY_DAY,
                    &GALLERY_NIGHT,
                ),
                zone(
                    "MN_HABITAT_MANOR_EAST_BEDROOM",
                    [18, 10, 23, 17],
                    [14, 14, 20],
                    &GALLERY_DAY,
                    &GALLERY_NIGHT,
                ),
                zone(
                    "MN_HABITAT_MANOR_PICTURE_GALLERY",
                    [16, 4, 23, 7],
                    [12, 12, 18],
                    &GALLERY_DAY,
                    &GALLERY_NIGHT,
                ),
            ],
        ),
        (
            "MnDuluthManorAttic",
            vec![
                zone(
                    "MN_HABITAT_MANOR_WEST_STORAGE",
                    [2, 8, 7, 17],
                    [16, 16, 22],
                    &ATTIC_DAY,
                    &ATTIC_NIGHT,
                ),
                zone(
                    "MN_HABITAT_MANOR_EAST_STORAGE",
                    [18, 8, 23, 17],
                    [16, 16, 22],
                    &ATTIC_DAY,
                    &ATTIC_NIGHT,
                ),
                zone(
                    "MN_HABITAT_MANOR_COLD_CORRIDOR",
                    [10, 4, 15, 7],
                    [14, 14, 20],
                    &ATTIC_DAY,
                    &ATTIC_NIGHT,
                ),
            ],
        ),
    ] {
        for z in &zones {
            for slot in z
                .grass
                .morning
                .iter()
                .chain(&z.grass.day)
                .chain(&z.grass.night)
            {
                let mon = data
                    .pokemon
                    .get(&slot.species)
                    .with_context(|| format!("Manor resident {}", slot.species))?;
                anyhow::ensure!(
                    mon.type1 == "GHOST" || mon.type2 == "GHOST",
                    "Manor resident is not a Ghost: {}",
                    slot.species
                );
            }
        }
        data.wild_encounters.insert(
            name.into(),
            WildEncounterData {
                map_name: name.into(),
                zones,
                ..Default::default()
            },
        );
    }
    Ok(())
}

impl GameDataSet {
    /// Old Continue positions inside the three rebuilt rooms can coincide
    /// with new furniture or moved objects. Preserve legal tiles and all
    /// flags/bag/party; relocate only a blocked tile to its safe landing.
    pub(crate) fn restore_duluth_manor(&self, state: &mut GameState) {
        let OverworldMemory::Active { map_name, tile, .. } = &mut state.overworld else {
            return;
        };
        let (landing, safe): ((i16, i16), &[(i16, i16)]) = match map_name.as_str() {
            "MnDuluthManorHall" => ((10, 18), &[(10, 18), (10, 19), (11, 19), (20, 3)]),
            "MnDuluthManorGallery" => ((20, 3), &[(20, 3), (2, 3)]),
            "MnDuluthManorAttic" => ((2, 3), &[(2, 3)]),
            _ => return,
        };
        let Some(room) = self.maps.get(map_name) else {
            return;
        };
        if room.attributes.width != 13 || room.attributes.height != 10 {
            return;
        }
        let legal = u16::try_from(tile.x)
            .ok()
            .zip(u16::try_from(tile.y).ok())
            .is_some_and(|p| {
                if super::vacant(self, room, p, "FLOOR") {
                    return true;
                }
                // Static source objects are not collision after their own
                // canonical departure receipt. Exempt only the EXACT
                // original apparition tile, never a furniture cell, warp,
                // another object or a still-unresolved ghost.
                let (id,local,callback)=match (map_name.as_str(),p) {
                    ("MnDuluthManorHall",(15,5))=>("MnManorHallSpirit","EVENT_MN_DULUTH_NELL_MITTEN","MnManorHallObjects"),
                    ("MnDuluthManorGallery",(15,6))=>("MnManorGallerySpirit","EVENT_MN_DULUTH_NELL_KEY","MnManorGalleryObjects"),
                    ("MnDuluthManorAttic",(14,10))=>("MnManorAtticSpirit","EVENT_MN_DULUTH_NELL_REUNITED","MnManorAtticObjects"),
                    ("MnDuluthManorAttic",(11,8))=>("MnManorBoatSpirit","EVENT_MN_DULUTH_NELL_REUNITED","MnManorAtticObjects"),
                    _=>return false,
                };
                let departed=["EVENT_MN_DULUTH_NELL_REUNITED","EVENT_MN_DULUTH_NELL_TAG"]
                    .iter().any(|flag|state.flags.is_event_flag_set(flag).unwrap_or(false))
                    || (state.flags.is_event_flag_set(local).unwrap_or(false)
                        && room.scripts.get(callback).and_then(Value::as_array).is_some_and(|rows|
                            rows.windows(2).any(|pair|pair[0]==command("checkevent",&[local])
                                && pair[1]==command("iftrue",&[&format!("{callback}Hide")]))));
                if !departed || !room.objects.iter().any(|o|o.script==id && (o.x,o.y)==p) {
                    return false;
                }
                let mut cleared=room.clone();
                cleared.objects.retain(|o|!(o.script==id && (o.x,o.y)==p));
                super::vacant(self,&cleared,p,"FLOOR")
            });
        if !legal && !safe.contains(&(tile.x, tile.y)) {
            *tile = TilePosition::new(landing.0, landing.1);
        }
        // Only the old keeper's saved live position can be obsolete.
        // New visits retain their real object overrides through Continue.
        if map_name == "MnDuluthManorHall"
            && state
                .map_object_overrides
                .get(map_name)
                .is_some_and(|saved| {
                    saved.object_structs.structs.iter().any(|slot| {
                        slot.map_object_index == 1 && slot.live_tile == TilePosition::new(6, 9)
                    })
                })
        {
            state.map_object_overrides.remove(map_name);
        }
    }
}
