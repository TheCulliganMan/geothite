//! East banks between the portage, Wind Tor and Ely. The pack keeps its
//! map IDs, encounters, door indices and original west-side coordinates.
use super::{BANK, MAP, dry, kind, occupied};
use crate::minnesota_talk::street_homes::resident;
use crate::runtime_script_authoring::{command, refresh_event_section};
use crate::{GameDataSet, MapModule, encode_base64_bytes};
use anyhow::{Context, Result, ensure};
use crystal_core::map::BackgroundEvent;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const WATERS: &str = "MnBoundaryWaters";
const TOR: &str = "MnR13C00R00";
const CEDAR: &str = "MnR13C00R01";
const LANDING: &str = "MnR13C00R02";

// A single authored row is 64 movement tiles. The array types reject a
// changed width, height or missing tile at compile time.
const ISLANDS: [[u8; 32]; 24] =
    include!("../../../../planning/minnesota/regions/arrowhead/waters.rs");
const RIDGE: [[u8; 32]; 24] = include!("../../../../planning/minnesota/regions/arrowhead/tor.rs");
const LONG_LAKE: [[u8; 32]; 24] =
    include!("../../../../planning/minnesota/regions/arrowhead/cedar.rs");
const PONDS: [[u8; 32]; 16] =
    include!("../../../../planning/minnesota/regions/arrowhead/landing.rs");

const BOARDS: &[(&str, u16, u16, &str)] = &[
    (MAP, 10, 16, "MnPassFork"),
    (MAP, 12, 50, "MnPassGranite"),
    (MAP, 44, 48, "MnPassDivide"),
    (MAP, 64, 16, "MnPassEast"),
    (WATERS, 74, 28, "MnIslandPortage"),
    (WATERS, 102, 18, "MnIslandSlip"),
    (WATERS, 120, 22, "MnIslandEast"),
    (TOR, 94, 12, "MnTorEast"),
    (TOR, 96, 26, "MnTorLoop"),
    (TOR, 120, 8, "MnTorGunflint"),
    (CEDAR, 88, 26, "MnLongLakePortage"),
    (LANDING, 80, 20, "MnEastPondTrail"),
];

// Append new stationary people at overlooks and off the two travel lanes.
const PEOPLE: &[(&str, u16, u16, &str, &str, &str)] = &[
    (MAP, 39, 41, "MnPassSketcher", "SPRITE_LASS", "LEFT"),
    (WATERS, 91, 12, "MnSlipPaddler", "SPRITE_FISHER", "LEFT"),
    (TOR, 71, 17, "MnTorSurveyor", "SPRITE_POKEFAN_M", "DOWN"),
    (
        CEDAR,
        102,
        16,
        "MnLongLakeWatcher",
        "SPRITE_COOLTRAINER_M",
        "LEFT",
    ),
    (
        LANDING,
        102,
        24,
        "MnTwinPondsScout",
        "SPRITE_YOUNGSTER",
        "UP",
    ),
];

fn install_text(
    room: &mut MapModule,
    pages: &BTreeMap<String, Value>,
    label: &str,
    op: &str,
) -> Result<()> {
    let text = format!("{label}Text");
    let page = pages
        .get(&text)
        .with_context(|| format!("missing trail text {text}"))?;
    ensure!(
        !room.scripts.contains_key(label) && !room.scripts.contains_key(&text),
        "duplicate trail script {label}"
    );
    room.scripts
        .insert(label.into(), json!([command(op, &[&text])]));
    room.scripts.insert(text, page.clone());
    Ok(())
}

/// The old Long Lake clearing and the pond trail end behind a line of
/// conifers. Only remove trees where the two new return paths meet them.
fn open_return(data: &GameDataSet, room: &mut MapModule, x: u16, y: u16) -> Result<()> {
    let index = usize::from(y * room.attributes.width + x);
    ensure!(
        matches!(room.blocks[index], 0x8f | 0x90 | 0xa2..=0xa7),
        "unexpected {} return trail block ({x},{y})",
        room.id
    );
    for tile in [
        [2 * x, 2 * y],
        [2 * x + 1, 2 * y],
        [2 * x, 2 * y + 1],
        [2 * x + 1, 2 * y + 1],
    ] {
        ensure!(
            kind(data, room, tile) == Some("WALL") && !occupied(room, tile),
            "protected {} return trail tile {tile:?}",
            room.id
        );
    }
    room.blocks[index] = 0x01;
    Ok(())
}

fn extend(data: &GameDataSet, room: &mut MapModule, east: &[[u8; 32]]) -> Result<()> {
    ensure!(
        room.attributes.width == 32
            && usize::from(room.attributes.height) == east.len()
            && room.blocks.len() == east.len() * 32,
        "unexpected western extent for {}",
        room.id
    );
    match room.id.as_str() {
        CEDAR => {
            // Follow the narrow strip between the lake and the granite face.
            for x in 25..32 {
                open_return(data, room, x, 13)?;
            }
            open_return(data, room, 25, 14)?;
        }
        LANDING => open_return(data, room, 31, 9)?,
        _ => {}
    }
    let mut blocks = Vec::with_capacity(room.blocks.len() * 2);
    for (west, bank) in room.blocks.chunks_exact(32).zip(east) {
        blocks.extend_from_slice(west);
        blocks.extend(bank.iter().copied().map(u16::from));
    }
    room.attributes.width = 64;
    room.blocks = blocks;

    // The old and new columns meet at one two-lane path. Every additional
    // outer edge must be solid except the two Gunflint connections and the
    // two continuations of the north-to-south ridge trail.
    let entry = match room.id.as_str() {
        WATERS => 24,
        TOR => 4,
        CEDAR => 26,
        _ => 18,
    };
    let south = room.attributes.height * 2 - 1;
    for y in 0..=south {
        for x in 64..128 {
            let tile = [x, y];
            if x == 64 || x == 127 || y == 0 || y == south {
                let lane = (x == 64 && y / 2 == entry / 2)
                    || (x == 127 && matches!(room.id.as_str(), WATERS | TOR) && y / 2 == entry / 2)
                    || (y == 0 && matches!((room.id.as_str(), x / 2), (CEDAR, 46) | (LANDING, 44)))
                    || (y == south && matches!((room.id.as_str(), x / 2), (TOR, 46) | (CEDAR, 44)));
                let expected = if lane { "FLOOR" } else { "WALL" };
                ensure!(
                    kind(data, room, tile) == Some(expected),
                    "invalid {} edge {tile:?}",
                    room.id
                );
                if x == 64 && lane {
                    ensure!(
                        dry(data, room, [63, y]),
                        "blocked {} west approach",
                        room.id
                    );
                }
            }
        }
    }
    Ok(())
}

pub(super) fn publish(data: &mut GameDataSet, room: &MapModule) -> Result<()> {
    let id = room.id.as_str();
    let a = &room.attributes;
    let constant = a.map_constant.as_ref().context("trail map constant")?;
    let metadata = data
        .runtime_map_metadata
        .get_mut(constant)
        .context("trail metadata")?;
    metadata.width = a.width;
    metadata.height = a.height;
    data.map_dimensions.insert(
        constant.clone(),
        json!({"width":a.width, "height":a.height}),
    );
    data.map_attributes.insert(id.into(), a.clone());
    let bytes = room
        .blocks
        .iter()
        .copied()
        .map(u8::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    data.map_blocks.insert(
        a.blocks_label.clone().context("trail blocks")?,
        encode_base64_bytes(&bytes),
    );
    data.map_scripts.extend(room.scripts.clone());
    crate::insert_compiled_map_split_payloads(
        &mut data.map_scripts,
        &mut data.npcs,
        id,
        a.map_scripts_label.as_deref().context("trail scripts")?,
        a.map_events_label.as_deref().context("trail events")?,
        room,
    )?;
    data.maps.remove(id);
    let revised = data.assemble_map_module_from_compiled_payloads(id)?;
    ensure!(
        revised.blocks == room.blocks
            && revised.objects == room.objects
            && revised.attributes.connections == a.connections
            && revised.events.warps == room.events.warps
            && revised.events.coord_events == room.events.coord_events
            && revised.events.bg_events == room.events.bg_events,
        "trail geometry or events changed on reassembly: {id}"
    );
    data.maps.insert(id.into(), revised);
    Ok(())
}

impl GameDataSet {
    /// Add the continuous eastern trail and its signposts after installing
    /// the original portage, shelter, visitor center and historical pickups.
    ///
    /// # Errors
    /// Returns an error if terrain, native signs or save receipts do not match.
    pub fn materialize_arrowhead_trails(&mut self) -> Result<()> {
        let pages: BTreeMap<String, Value> = serde_json::from_slice(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/boundary_landing.json"
        )))?;
        for (id, bank, east) in [
            (WATERS, "mn_boundary_safari", &ISLANDS[..]),
            (TOR, "mn_outdoor_winter_stairs", &RIDGE[..]),
            (CEDAR, BANK, &LONG_LAKE[..]),
            (LANDING, BANK, &PONDS[..]),
            (MAP, BANK, &[]),
        ] {
            let mut room = self
                .maps
                .get(id)
                .with_context(|| format!("trail {id}"))?
                .clone();
            ensure!(
                room.attributes.tileset_name == bank,
                "wrong trail tileset for {id}"
            );
            if !east.is_empty() && room.attributes.width != 64 {
                extend(self, &mut room, east)?;
            }
            for &(_, x, y, label) in BOARDS.iter().filter(|b| b.0 == id) {
                if room
                    .events
                    .bg_events
                    .iter()
                    .any(|e| e.script == label && (e.x, e.y) == (x, y))
                {
                    continue;
                }
                ensure!(
                    kind(self, &room, [x, y]) == Some("WALL")
                        && !occupied(&room, [x, y])
                        && dry(self, &room, [x, y + 1]),
                    "invalid trail sign {label}"
                );
                install_text(&mut room, &pages, label, "jumptext")?;
                room.events.bg_events.push(BackgroundEvent {
                    x,
                    y,
                    event_type: "BGEVENT_READ".into(),
                    script: label.into(),
                });
            }
            for &(_, x, y, label, sprite, facing) in PEOPLE.iter().filter(|p| p.0 == id) {
                if room
                    .objects
                    .iter()
                    .any(|o| o.script == label && (o.x, o.y) == (x, y))
                {
                    continue;
                }
                ensure!(
                    kind(self, &room, [x, y]) == Some("FLOOR") && !occupied(&room, [x, y]),
                    "invalid trail footing for {label}"
                );
                install_text(&mut room, &pages, label, "jumptextfaceplayer")?;
                let (visitor, _) = resident(label, sprite, (x, y), facing);
                room.objects.push(visitor);
            }
            refresh_event_section(&mut room);
            publish(self, &room)?;
        }
        self.install_arrowhead_caches()?;
        super::black_beach::open(self)?;
        // The basecamp tent sits on the newly appended eastern island.
        self.materialize_boundary_tents()
    }
}
