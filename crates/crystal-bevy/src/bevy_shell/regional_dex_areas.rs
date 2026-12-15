//! Wild habitats on the Minnesota atlas, collected once when opening AREA.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result};
use crystal_assets::{GameDataSet, MapModule, SafariZone};
use crystal_core::state::RoamingPokemonState;
use crystal_core::world::collision::{
    Terrain, TilesetCollision, describe_collision, is_grass_encounter_permission, permissions,
};
use crystal_core::world::encounters::{
    EncounterSlotChance, EncounterSurface, TimeOfDay, WildEncounterData, WildEncounterTable,
};
use crystal_core::world::fishing::{FISHING_RODS, FishingCatalog, RodTable};
use crystal_core::world::map::TilePosition;

use super::minnesota_atlas_routes;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) struct Area {
    pub name: String,
    /// The shared atlas cursor distinguishes roads and places that occupy
    /// the same town-map tile, including the preserve and Boundary Waters.
    pub atlas_cursor: usize,
    pub method: String,
    pub time: &'static str,
    /// Percent of encounters at this site, conditional on an encounter.
    pub chance: Option<u8>,
}

impl Area {
    pub(super) fn availability(&self) -> &'static str {
        if self.time.is_empty() {
            "ALL DAY"
        } else {
            self.time
        }
    }
}

const TIMES: [TimeOfDay; 3] = [TimeOfDay::Morning, TimeOfDay::Day, TimeOfDay::Night];
const ALL: u8 = 7;

fn time_label(mask: u8) -> &'static str {
    match mask {
        1 => "MORNING",
        2 => "DAY",
        3 => "MORN/DAY",
        4 => "NIGHT",
        5 => "MORN/NIGHT",
        6 => "DAY/NIGHT",
        _ => "",
    }
}

type Sites = BTreeMap<(String, usize, String, Option<u8>), u8>;

// A species can occupy several slots. Keep periods with different odds
// separate, even when they use the same grass patch.
fn add_table(
    rows: &mut Sites,
    site: (&str, usize, &str),
    table: &WildEncounterTable,
    weights: &[EncounterSlotChance],
    species: &str,
    rate: impl Fn(&str) -> u8,
) {
    let (name, cursor, method) = site;
    for (index, time) in TIMES.iter().copied().enumerate() {
        if rate(time.as_key()) == 0 {
            continue;
        }
        let mut previous = 0;
        let mut chance = 0;
        for weight in weights {
            if table
                .slots(time)
                .get(weight.slot)
                .is_some_and(|s| s.species == species)
            {
                chance += weight.threshold - previous;
            }
            previous = weight.threshold;
        }
        if chance > 0 {
            *rows
                .entry((name.into(), cursor, method.into(), Some(chance)))
                .or_default() |= 1 << index;
        }
    }
}

fn patch_name(map: &str, route: Option<usize>, id: &str) -> String {
    let local = id
        .strip_prefix("MN_HABITAT_")
        .or_else(|| id.strip_prefix("MN_LEECH_"))
        .unwrap_or(id)
        .replace(['_', '-'], " ")
        .to_ascii_uppercase();
    let prefix = match (route, map) {
        (Some(_), "MnStateFairgrounds") => "FAIR".into(),
        (Some(n), _) => format!("R{n}"),
        (_, "MnLeechLake") => "LEECH".into(),
        (_, "MnMaraisCedarApproach") => "MARAIS".into(),
        _ => String::new(),
    };
    format!("{prefix} {local}")
        .trim()
        .chars()
        .take(24)
        .collect()
}

// MnR03C00R00 and the three Mississippi reaches use west-to-east columns
// and north-to-south rows. Measure the whole map, even where a species is
// absent, so the same patch has the same bearing in every Dex entry.
fn chunk(map: &str) -> Option<(&str, u8, u8)> {
    let (base, position) = map.rsplit_once('C')?;
    let (column, row) = position.split_once('R')?;
    Some((base, column.parse().ok()?, row.parse().ok()?))
}

fn bearing(column: u8, row: u8, last: (u8, u8)) -> String {
    let axis = |n, end, first, final_side| match (n, end) {
        (_, 0) | (1, 2) => "",
        (0, _) | (1, 3) => first,
        _ => final_side,
    };
    let vertical = axis(row, last.1, "NORTH", "SOUTH");
    let horizontal = axis(column, last.0, "WEST", "EAST");
    if last.0 > 3 || last.1 > 3 {
        return format!("C{} R{}", u16::from(column) + 1, u16::from(row) + 1);
    }
    if matches!((row, last.1), (1 | 2, 3)) || matches!((column, last.0), (1 | 2, 3)) {
        return format!("MID {vertical}{horizontal}");
    }
    if vertical.is_empty() && horizontal.is_empty() && last != (0, 0) {
        return "CENTER".into();
    }
    format!("{vertical}{horizontal}")
}

// Branches borrow a nearby atlas stop. Keep their own names on AREA instead
// of assigning their grass and water tables to the nearby town.
fn site_name(map: &str, stop: &minnesota_atlas_routes::Stop) -> String {
    let name = match map {
        "MnMississippiWinonaMouth" => "WINONA RIVER MOUTH",
        "MnMississippiLowerWoods" => "LOWER WOODS",
        "MnMississippiConfluence" => "CONFLUENCE",
        "MnMississippiUpstreamWoods" => "UPSTREAM WOODS",
        "MnBemidjiNorthwoods" => "BEMIDJI NORTHWOODS",
        "MnBoundaryIntake" => "BOUNDARY INTAKE",
        "MnDetroitLakesApproach" => "DETROIT LAKES APPROACH",
        "MnDevilsKettle" => "DEVIL'S KETTLE",
        "MnDriftlessLampGallery" => "DRIFTLESS LAMP GALLERY",
        "MnElyShorePass" => "ELY SHORE PASS",
        "MnFieldMargin" => "PRAIRIE FIELD MARGIN",
        "MnFormerShores" => "FORMER SHORES",
        "MnIronDrillApproach" => "IRON DRILL APPROACH",
        "MnIronSump" => "IRON SUMP",
        "MnLayeredFen" => "BEMIDJI LAYERED FEN",
        "MnMaraisCedarApproach" => "MARAIS CEDAR APPROACH",
        "MnPreservePineEntry" => "PRESERVE PINE ENTRY",
        "MnRainyRiverIcefields" => "RAINY RIVER ICEFIELDS",
        "MnStateFairgrounds" => "STATE FAIRGROUNDS",
        "MnTallTaleTrail" => "BEMIDJI TALL TALE TRAIL",
        "MnVoyageursIce1F" => "VOYAGEURS ICE 1F",
        "MnVoyageursIceB1F" => "VOYAGEURS ICE B1F",
        _ => {
            return match stop.route {
                Some(n) if map.ends_with("Cave1F") => format!("ROUTE {n} CAVE"),
                Some(n) => format!("ROUTE {n}"),
                None => stop.landmark.name.clone(),
            };
        }
    };
    name.to_owned()
}

#[derive(Default)]
struct Surfaces<'a> {
    grass: bool,
    water: bool,
    tree: bool,
    zones: BTreeSet<&'a str>,
}

fn surfaces<'a>(
    map: &MapModule,
    tiles: &TilesetCollision,
    wild: Option<&'a WildEncounterData>,
) -> Surfaces<'a> {
    let mut found = Surfaces::default();
    let width = usize::from(map.attributes.width);
    let indoors = matches!(
        map.attributes.environment.as_deref(),
        Some("CAVE" | "DUNGEON")
    );
    for (index, &block) in map.blocks.iter().enumerate() {
        let Some(tile) = tiles.metatiles.get(usize::from(block)) else {
            continue;
        };
        for (quadrant, &kind) in tile.collision.iter().enumerate() {
            let terrain = describe_collision(kind).terrain;
            found.water |= terrain == Terrain::Water;
            found.tree |= matches!(
                kind,
                permissions::HEADBUTT_TREE | permissions::HEADBUTT_TREE_1D
            );
            if terrain != Terrain::Land || matches!(kind, permissions::ICE | permissions::ICE_2B) {
                continue;
            }
            let x = (index % width * 2 + quadrant % 2) as i16;
            let y = (index / width * 2 + quadrant / 2) as i16;
            if let Some(zone) = wild.and_then(|w| w.zone_at(x, y)) {
                found.zones.insert(&zone.id);
            } else {
                found.grass |= indoors || is_grass_encounter_permission(kind);
            }
        }
    }
    found
}

fn fishing_times(catalog: &FishingCatalog, table: &RodTable, species: &str) -> u8 {
    let mut previous = None;
    let mut times = 0;
    for slot in &table.slots {
        if previous == Some(slot.threshold) {
            continue;
        }
        previous = Some(slot.threshold);
        if let Some(fish) = &slot.species {
            if fish == species {
                return ALL;
            }
        } else if let Some(entry) = slot
            .time_group
            .as_ref()
            .and_then(|id| catalog.time_groups.get(id))
        {
            if entry.day_species == species {
                times |= 3;
            }
            if entry.night_species == species {
                times |= 4;
            }
        }
    }
    times
}

fn safari_tiles<'a>(
    data: &GameDataSet,
    map: &MapModule,
    zone: &'a SafariZone,
    tiles: &TilesetCollision,
) -> Result<BTreeSet<(&'a str, u8)>> {
    let mut sites = BTreeSet::new();
    let width = usize::from(map.attributes.width);
    for (index, &block) in map.blocks.iter().enumerate() {
        let tile = tiles
            .metatiles
            .get(usize::from(block))
            .context("Safari metatile")?;
        for (quadrant, &kind) in tile.collision.iter().enumerate() {
            if !matches!(kind, permissions::TALL_GRASS | permissions::WATER) {
                continue;
            }
            let x = i16::try_from(index % width * 2 + quadrant % 2)?;
            let y = i16::try_from(index / width * 2 + quadrant / 2)?;
            // The encounter dispatcher uses this exact tile and excludes the free
            // entry court and indoor stops, even where the same tileset is used.
            if let Some(habitat) = zone.habitat_at(data, &map.id, TilePosition::new(x, y))? {
                sites.insert((habitat.id.as_str(), kind));
            }
        }
    }
    Ok(sites)
}

// Combine repeated slots at each site, keeping the encounter method.
pub(super) fn collect(
    data: &GameDataSet,
    species: &str,
    roaming: &[RoamingPokemonState],
) -> Result<Vec<Area>> {
    let stops = minnesota_atlas_routes::stops(&data.pokegear_landmarks);
    let mut bounds = BTreeMap::<&str, (u8, u8)>::new();
    for (base, column, row) in data.maps.keys().filter_map(|map| chunk(map)) {
        let last = bounds.entry(base).or_default();
        last.0 = last.0.max(column);
        last.1 = last.1.max(row);
    }
    let mut collisions = BTreeMap::new();
    let mut rows = Sites::new();
    let grass = data
        .encounter_slot_tables
        .table_for_surface(EncounterSurface::Grass)?;
    let water = data
        .encounter_slot_tables
        .table_for_surface(EncounterSurface::Water)?;
    // Crystal's nest screen consults only the first two active slots. A newly
    // released roamer can have zero stored HP until its first encounter.
    let roaming_maps: BTreeSet<_> = roaming
        .iter()
        .take(2)
        .filter(|slot| slot.species.as_deref() == Some(species))
        .filter(|_| data.minnesota_dex_members().any(|member| member == species))
        .filter_map(|slot| {
            data.runtime_map_metadata.values().find(|map| {
                map.group_id == u16::from(slot.map_group)
                    && map.map_id == u16::from(slot.map_number)
            })
        })
        .map(|map| map.name.as_str())
        .collect();
    for (map_id, map) in &data.maps {
        if !map_id.starts_with("Mn") {
            continue;
        }
        let Some(place) = &map.attributes.location else {
            continue;
        };
        let Some(cursor) = minnesota_atlas_routes::player_cursor(&stops, map_id, place) else {
            continue;
        };
        let stop = stops
            .iter()
            .find(|s| s.cursor == cursor)
            .context("Minnesota atlas stop")?;
        let position = chunk(map_id);
        let name = site_name(position.map_or(map_id.as_str(), |(base, ..)| base), stop);
        let tiles = match collisions.entry(&map.attributes.tileset_name) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(data.tileset_collision(&map.attributes.tileset_name)?)
            }
        };
        let wild = data.wild_encounters.get(map_id);
        let surface = if let Some(safari) = data
            .safari_zone
            .as_ref()
            .filter(|z| z.maps.contains_key(map_id))
        {
            let sites = safari_tiles(data, map, safari, tiles)?;
            for habitat in &safari.habitats {
                for (kind, rate, table, method) in [
                    (
                        permissions::TALL_GRASS,
                        habitat.grass_rate,
                        &habitat.grass,
                        "SAFARI GRASS",
                    ),
                    (
                        permissions::WATER,
                        habitat.water_rate,
                        &habitat.water,
                        "SAFARI WATER",
                    ),
                ] {
                    if rate > 0
                        && sites.contains(&(habitat.id.as_str(), kind))
                        && table
                            .iter()
                            .any(|slot| slot.species == species && slot.weight > 0)
                    {
                        let name = match habitat.id.as_str() {
                            "PINE_PORTAGE_MIDDLE" => "MIDDLE PINE PORTAGE".into(),
                            "PINE_PORTAGE_SOUTH" => "SOUTH PINE PORTAGE".into(),
                            id => id.replace('_', " "),
                        };
                        rows.insert((name, cursor, method.to_owned(), None), ALL);
                    }
                }
            }
            // Rods still use native time and swarm tables inside the preserve.
            Surfaces {
                water: sites.iter().any(|(_, kind)| *kind == permissions::WATER),
                ..Default::default()
            }
        } else {
            surfaces(map, tiles, wild)
        };
        if let Some(wild) = wild {
            // Only the slot tables vary in percentage by chunk. Keep rod and
            // field methods grouped under the name of the road or reach.
            let site = position
                .map(|(base, column, row)| bearing(column, row, bounds[base]))
                .filter(|side| !side.is_empty())
                .map(|side| format!("{name} {side}"));
            let name = site.as_ref().unwrap_or(&name);
            let land = if matches!(
                map.attributes.environment.as_deref(),
                Some("CAVE" | "DUNGEON")
            ) {
                "CAVE"
            } else {
                "GRASS"
            };
            if surface.grass {
                if let Some(table) = &wild.grass {
                    add_table(
                        &mut rows,
                        (name, cursor, land),
                        table,
                        grass,
                        species,
                        |t| {
                            wild.grass_rates
                                .as_ref()
                                .and_then(|r| r.get(t))
                                .copied()
                                .unwrap_or(0)
                        },
                    );
                }
                for swarm in wild.swarm_overrides.values() {
                    add_table(
                        &mut rows,
                        (name, cursor, "GRASS SWARM"),
                        &swarm.grass,
                        grass,
                        species,
                        |t| swarm.grass_rates.get(t).copied().unwrap_or(0),
                    );
                }
            }
            for zone in wild
                .zones
                .iter()
                .filter(|z| surface.zones.contains(z.id.as_str()))
            {
                let patch = patch_name(map_id, stop.route, &zone.id);
                add_table(
                    &mut rows,
                    (&patch, cursor, land),
                    &zone.grass,
                    grass,
                    species,
                    |t| zone.grass_rates.get(t).copied().unwrap_or(0),
                );
            }
            if surface.water
                && let Some(table) = &wild.water
            {
                add_table(
                    &mut rows,
                    (name, cursor, "SURF"),
                    table,
                    water,
                    species,
                    |_| wild.water_rate.unwrap_or(0),
                );
            }
        }
        let mut add = |method: &str, time: u8| {
            if time != 0 {
                *rows
                    .entry((name.clone(), cursor, method.to_owned(), None))
                    .or_insert(0) |= time;
            }
        };
        if roaming_maps.contains(map_id.as_str()) {
            add("ROAMING", ALL);
        }
        if let Some(field) = data.field_encounters.get(map_id) {
            for (method, table) in &field.tables {
                let label = match method.as_str() {
                    "headbutt" if surface.tree => "HEADBUTT",
                    "rock_smash"
                        if map
                            .objects
                            .iter()
                            .any(|o| o.spritemovedata == "SPRITEMOVEDATA_SMASHABLE_ROCK") =>
                    {
                        "ROCK SMASH"
                    }
                    _ => continue,
                };
                if table
                    .common
                    .iter()
                    .chain(&table.rare)
                    .any(|entry| entry.species == species)
                {
                    add(label, ALL);
                }
            }
        }
        if surface.water {
            for (index, group) in data.fishing_encounter_groups_for_map(map_id).enumerate() {
                if group.bite_threshold == 0 {
                    continue;
                }
                for &rod in FISHING_RODS {
                    let Some(table) = group.rod_tables.get(rod) else {
                        continue;
                    };
                    let times = fishing_times(&data.fishing, table, species);
                    if times != 0 {
                        let mut label = rod.replace('_', " ");
                        if index > 0 {
                            label.push_str(" SWARM");
                        }
                        add(&label, times);
                    }
                }
            }
        }
    }
    Ok(rows
        .into_iter()
        .map(|((name, atlas_cursor, method, chance), times)| Area {
            name,
            atlas_cursor,
            method,
            time: time_label(times),
            chance,
        })
        .collect())
}
