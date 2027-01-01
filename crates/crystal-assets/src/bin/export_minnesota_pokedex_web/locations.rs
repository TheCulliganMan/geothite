//! Add locations from an installed pack to a preserved Pokédex release.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::northstar_friend::HEADWATERS;
use crystal_assets::superior_ice_cave as superior;
use crystal_assets::{CompiledGamePack, GameDataSet, StarterHabitats};
use crystal_core::systems::gift_pokemon::GiftPokemonScript;
use crystal_core::northstar::winter_water::{self,Phase};
use crystal_core::world::fishing::{FishingCatalog,FISHGROUP_NONE};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const CSS: &str = include_str!("../../../../../web-client/pokedex/locations.css");

#[derive(Clone, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct Location {
    map: String,
    place: String,
    method: String,
    area: String,
    times: BTreeSet<String>,
    levels: BTreeSet<u8>,
    note: String,
    #[serde(default)]
    minimum_badges: Option<u8>,
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn words(token: &str) -> String {
    token
        .split('_')
        .filter(|s| !s.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|c| c.to_uppercase().to_string() + &chars.as_str().to_lowercase())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn place(world: &GameDataSet, map: &str) -> String {
    match map {
        "MnMoorhead" => return "Moorhead · Red River".into(),
        "MnStCloud" => return "St Cloud · Riverfront".into(),
        "MnStPaul" => return "St Paul · Mississippi River".into(),
        "MnDetroitLakes" => return "Detroit Lakes".into(),
        "MnDriftlessLampGallery" => return "Driftless Fossil Gallery".into(),
        "MnRochesterPatientHouse" => return "Rochester · Resting House".into(),
        "MnIronDrillApproach" => return "Iron Range Drill Approach".into(),
        "MnIronSump" => return "Iron Range Pump Sump".into(),
        "MnBoundaryIntake" => return "Boundary Intake Channel".into(),
        "MnDevilsKettle" => return "Devil's Kettle".into(),
        "MnStillrootGrove" => return "Stillroot Grove".into(),
        "MnTallTaleTrail" => return "Bemidji · Tall Tale Trail".into(),
        "MnBlueClayHollow" => return "Bemidji · Blue Clay Hollow".into(),
        "MnCedarHollow" => return "Bemidji · Cedar Hollow".into(),
        "MnRootHollow" => return "Bemidji · Root Hollow".into(),
        "MnWillowInlet" => return "Lower Mississippi Woods · Willow Inlet".into(),
        "MnFieldMargin" => return "Prairie Field Margin".into(),
        "MnInnerBasin" => return "Former Shores · Inner Basin".into(),
        "MnLayeredFen" => return "Bemidji · Layered Fen".into(),
        superior::ONE => return "Superior Ice Cave · 1F".into(),
        superior::TWO => return "Superior Ice Cave · B1F".into(),
        "MnElyShorePass" => return "Ely Shore Pass".into(),
        "MnVoyageursIce1F" => return "Voyageurs Ice Cavern · 1F".into(),
        "MnVoyageursIceB1F" => return "Voyageurs Ice Cavern · B1F".into(),
        _ => {}
    }
    if map == "MnRochesterFossilLab" {
        return "Rochester Fossil Lab".into();
    }
    if map == "MnStateFairgrounds" {
        return "Northstar State Fair".into();
    }
    if map == "MnWinonaFieldStation" {
        return "Winona Field Station".into();
    }
    if map == "MnGrandMaraisFieldStation" {
        return "Grand Marais Field Station".into();
    }
    let location = world.maps[map]
        .attributes
        .location
        .as_deref()
        .unwrap_or(map);
    let name = words(
        location
            .trim_start_matches("LANDMARK_MN_")
            .trim_start_matches("LANDMARK_"),
    );
    if let Some(route) = map
        .strip_prefix("MnR")
        .and_then(|rest| rest.get(..2))
        .filter(|route| route.bytes().all(|b| b.is_ascii_digit()))
    {
        let cave = if world.maps[map].attributes.environment.as_deref() == Some("CAVE") {
            " · Cave"
        } else {
            ""
        };
        format!("Route {} · {name}{cave}", route.parse::<u8>().unwrap_or(0))
    } else {
        name
    }
}

// The new floors inherit the actual entry map's journey gate, not a
// guessed badge threshold. Snowfall gates the mouth, not encounters or exits
// for a trainer who is already inside when the weather clears.
fn progression_map(map: &str) -> &str {
    match map {
        superior::ONE | superior::TWO => superior::EXTERIOR,
        _ => map,
    }
}

fn wild_note(map: &str, method: &str) -> &'static str {
    match (map, method) {
        (superior::ONE | superior::TWO, "Cave") => {
            "Enter at Split Rock only while snow is falling. The return passage stays open if the weather clears."
        }
        ("MnElyShorePass", "Surf") => {
            "Surf in the thawed shore pools; use the marked fishing holes when the water freezes."
        }
        ("MnMoorhead", "Surf") => "Use the signed brick opening in the Red River levee.",
        ("MnR03Cave1F", "Surf") => "The seep lies beyond the existing Strength passage.",
        ("MnDriftlessLampGallery", "Cave") => {
            "The lower gallery is reached from Driftless Hollow. Bring a partner that can use Flash."
        }
        ("MnR12Cave1F" | "MnR13Cave1F", "Surf") => {
            "Surf in the refuge spring. The dry floor remains peaceful."
        }
        _ => "",
    }
}

// Two independent discoveries on Route 16 feature the same species.
fn discovery_note(species: &str, map: &str) -> String {
    let lead = match (species, map) {
        ("CASTOROCK", "MnR03Cave1F") => {
            "Listen for the mill in River Pocket Cave on Route 3. Bring Strength and follow the \
             paired grooves from the pool to the pillar and the branch on the dry bank."
        }
        ("VERGLOOM", "MnStillrootGrove") => {
            "After becoming Champion in Ely, walk between the saplings northeast of Birch Bank on \
             Route 8. Inspect the fallen log, footprint and hanging moss. Answer the deduction about \
             what moved, then approach Vergloom along the raised path by the pool."
        }
        ("BABEHEMOTH", "MnBlueClayHollow") | ("BUNJANT", "MnCedarHollow") => {
            let spot = if species == "BABEHEMOTH" {
                "pool"
            } else {
                "old camp"
            };
            return format!(
                "Ask the road crew on Tall Tale Trail in the Bemidji Northwoods about the flooded \
                 road. Check the pipe, hoofprint and log pile. Report back, move the loose log and \
                 tell the worker about the marks at camp. Walk through the trees north of the \
                 {spot}. Either encounter can come first. Leave the hollow and return if it retreats."
            );
        }
        ("BARBELISK", "MnWillowInlet") => {
            "One boat left two wakes in the Lower Mississippi Woods. Check the artist's sketch \
             and the foam. Look under the low pines from a canoe or while surfing, then tell the \
             skipper. Paddle north, then west around the bend. Land in the gap on the north bank and walk in."
        }
        ("KENSIGARD", "MnFieldMargin") => {
            "Who spared the seedlings? At the seed plots on eastern Route 16, inspect the bare \
             soil, two stones and moving grooves. Tell the caretaker, then look north of the bare \
             patch."
        }
        ("KENSIGARD", "MnInnerBasin") => {
            "On western Route 16, take the south path to Former Shores. Compare all three shell \
             rows with the surveyor. Turn each dial at least once to match the old waterlines, \
             then pull the outlet lever."
        }
        ("MITWIST", "MnRootHollow") => {
            "Follow a lost mitten west from the Bemidji Northwoods into Layered Fen. Check the \
             root, pool edge and low fir branch in any order. Take the gap between the firs \
             at the northeast edge of the fen."
        }
        ("KETTLURK", "MnDevilsKettle") => {
            "After Kettlurk is free and the survey is restored, take the stairs on the cedar \
             approach north of Grand Marais. Ask the ranger at Devil's Kettle about the returning \
             leaves. Look in the pool by the twin falls."
        }
        ("VERDIGRIM", "MnBoundaryIntake") => {
            "Ask the Boundary Waters dockhand about the howl. Help Verdigrim protect the lake \
             at the intake. Stop the drill, close the sump outlet and open the clean bypass. \
             Once the crew is clear, you can meet him in the northeast cut."
        }
        _ => return "Requires the local discovery conditions.".into(),
    };
    format!("{lead} Leave the area and return if it retreats.")
}

fn add(
    rows: &mut BTreeMap<String, Vec<Location>>,
    species: &str,
    mut row: Location,
    level: u8,
    time: &str,
) {
    let entries = rows.entry(species.into()).or_default();
    if let Some(existing) = entries.iter_mut().find(|e| {
        e.map == row.map && e.method == row.method && e.area == row.area && e.note == row.note
    }) {
        existing.levels.insert(level);
        existing.times.insert(time.into());
    } else {
        row.levels.insert(level);
        row.times.insert(time.into());
        entries.push(row);
    }
}

fn gift_location(manifests: &[String], base: &Location, gift: &GiftPokemonScript) -> Location {
    let species = gift.species_id.as_str();
    let map = base.map.as_str();
    let script = gift.source_script.as_str();
    let headwaters = manifests.iter().any(|id| id == HEADWATERS);
    let early = manifests
        .iter()
        .any(|id| id == "minnesota-early-research-access-v1");
    let mut row = Location {
        method: if gift.egg { "Egg" } else { "Gift / research" }.into(),
        ..base.clone()
    };
    if (headwaters || early)
        && map == "MnWinonaFieldStation"
        && script.starts_with("MnEarlyPartner")
    {
        if headwaters {
            row.minimum_badges = Some(8);
            row.note = "After becoming Champion at Ely, visit the Winona research aide for \
                        the two starters you did not choose. Both are free. Leave a party slot \
                        open and talk to the aide once for each partner. You can come back later."
                .into();
        } else {
            row.note = "Free level-5 starter partner from the Winona research aide after delivering Tamarack's first parcel to Ivy at the Pokémon Center in Rochester. Return for each of the two starters you did not choose. Leave one party slot open. You can return for any partner you leave behind.".into();
        }
        return row;
    }
    if early && map == "MnRochesterFossilLab" && matches!(species, "TRILUME" | "SIPHLET") {
        let fossil = if species == "TRILUME" {
            "LENS FOSSIL"
        } else {
            "SPIRE FOSSIL"
        };
        row.note = format!(
            "Choose a free specimen from the Route 1 bluff researcher. Bring the {fossil} to the Fossil Lab beside Rochester's clinic with the Care Badge and one free party slot. After restoring either fossil, the lab assistant gives you the other specimen for free. Both fossil lines are available in the same journey."
        );
        return row;
    }
    row.note = match (species, map, script) {
        ("PIPULSE", "MnRochesterPatientHouse", "MN_SMALL_INTERIOR_ROCHESTER_PATIENT_FRIEND") => "Free level-8 companion from the friend at Rochester's resting house after delivering the first parcel to the clinic. Leave one party slot. Refusal or a full party preserves the offer; no badge or payment is required.".into(),
        ("TRILUME", "MnRochesterFossilLab", _) => "Bring the LENS FOSSIL from the Route 1 bluff researcher to the Fossil Lab beside Rochester's clinic. Requires the Care Badge and a free party slot. The other fossil is offered after becoming Champion.".into(),
        ("SIPHLET", "MnRochesterFossilLab", _) => "Bring the SPIRE FOSSIL from the Route 1 bluff researcher to the Fossil Lab beside Rochester's clinic. Requires the Care Badge and a free party slot. The other fossil is offered after becoming Champion.".into(),
        ("TRILUME", "MnRochester", _) => "Bring the LENS FOSSIL from the Route 1 bluff researcher to the scientist in Rochester's clinic courtyard. Requires the Care Badge and a free party slot. The other fossil is offered after becoming Champion.".into(),
        ("SIPHLET", "MnRochester", _) => "Bring the SPIRE FOSSIL from the Route 1 bluff researcher to the scientist in Rochester's clinic courtyard. Requires the Care Badge and a free party slot. The other fossil is offered after becoming Champion.".into(),
        (_, "MnWinonaFieldStation", "MN_W_CHIKORITA" | "MN_W_CYNDAQUIL" | "MN_W_TOTODILE") => "Choose one of the three starter partners at the field station.".into(),
        (_, _, "MnKindlitResearchAide") => "Research partner offered after becoming the regional Champion. Delivery requires space in your party or PC.".into(),
        ("BIRCHIT", "MnGrandMaraisFieldStation", _) if headwaters => {
            "Gale offers this partner before the League if you chose Birchit in Winona. \
             Otherwise, return after becoming Champion at Ely. Leave space in your party or the \
             selected PC box."
                .into()
        }
        ("BIRCHIT", "MnGrandMaraisFieldStation", _) => "A partner offered by the Grand Marais Field Station. Leave space in your party or the selected PC box.".into(),
        ("GILLPUP", "MnWinonaFieldStation", _) => "Receive the research egg at the Winona Field Station. Carry it in your party and walk to hatch it.".into(),
        _ => "Requires the local story or research conditions. Speak to the residents for the handoff.".into(),
    };
    row
}

fn terrain<'a>(world: &'a GameDataSet, map: &str, x: usize, y: usize) -> Option<&'a str> {
    let room = &world.maps[map];
    let block = room.blocks[y / 2 * usize::from(room.attributes.width) + x / 2];
    world.tilesets[&room.attributes.tileset_name]
        .collision
        .get(&format!("{block:02x}"))
        .map(|c| c[y % 2 * 2 + x % 2].as_str())
}

// Pokédex location rows must not advertise the former raw summer table
// after the native seasonal projection hides or redistributes residents.
// Use the same shared snapshot as the map Guide; retain the original rates,
// story visibility and exact source zone instead of duplicating ecology.
fn seasonal_location_slots(
    world: &GameDataSet,
    source: &crystal_core::world::encounters::WildEncounterData,
    time: &str,
    weather_eligible: bool,
    fallback: &[crystal_core::world::encounters::WildEncounter],
) -> Vec<(String, Vec<crystal_core::world::encounters::WildEncounter>)> {
    use crystal_core::{state::GameState,systems::time::GameDate,world::encounters::{TimeOfDay,EncounterSurface}};
    if !weather_eligible {return vec![(String::new(),fallback.to_vec())];}
    let (time,hour)=match time {"morning"=>(TimeOfDay::Morning,7),"day"=>(TimeOfDay::Day,12),_=>(TimeOfDay::Night,22)};
    let mut scenarios=Vec::new();
    for (name,date) in [("Green ground",GameDate::new(2026,7,1)),("Snow cover",GameDate::new(2026,1,3))] {
        let mut state=GameState::reset_wram_for_new_game();
        state.time.update_server_datetime(date,hour,0,0);
        // The Dex includes all legitimate post-League habitats. Its
        // existing journey-access note still explains starter restrictions.
        state.flags.event_flags.insert("EVENT_MN_LEAGUE_CHAMPION".into(),true);
        if let Some(table)=world.guide_encounter_snapshot(&state,source,EncounterSurface::Grass,true)
            .and_then(|d|d.grass) {
            scenarios.push((name.to_owned(),table.slots(time).to_vec()));
        }
    }
    scenarios
}
/// Same native movement/collision projection used by World Guide. A frozen
/// hole is fishable WATER, never a Surf surface; mixed rivers can still have
/// real open channels while their standing basins freeze.
#[derive(Clone, Copy, Default)]
struct WaterSites {
    surf: bool,
    open_rod: bool,
    ice_rod: bool,
}

fn water_sites(world: &GameDataSet, name: &str) -> Result<Vec<(Phase, WaterSites)>> {
    use crystal_core::world::{bridge, collision::{Terrain, describe_collision, sample_collision, sample_raw_collision}, map::TilePosition, movement::MovementMode, session::OverworldSession, encounters::EncounterSurface};
    let module = &world.maps[name];
    let map = world.overworld_map(name)?;
    let tileset = world.tileset_collision(&module.attributes.tileset_name)?;
    let width = i16::try_from(module.attributes.width * 2)?;
    let height = i16::try_from(module.attributes.height * 2)?;
    let mut session = OverworldSession::with_events_and_objects(map, module.events.clone(), module.objects.clone(), tileset, TilePosition::new(0, 0));
    let phases = if winter_water::seasonal_water_map(name) { vec![Phase::Open, Phase::Frozen] } else { vec![Phase::Native] };
    let mut sites = Vec::new();
    for phase in phases {
        let mut site = WaterSites::default();
        session.map.seasonal_water = phase;
        for y in 0..height { for x in 0..width {
            let tile = TilePosition::new(x,y);
            session.player.tile = tile;
            let sample = sample_collision(&session.map,&session.tileset,tile).context("Dex water collision")?;
            let raw = sample_raw_collision(&session.map,&session.tileset,tile).context("Dex raw water collision")?.permission;
            let kind = describe_collision(sample.permission).terrain;
            let frozen_surface = phase == Phase::Frozen && winter_water::seasonal_raw_at(name,tile,raw);
            let hole = frozen_surface && sample.permission == crystal_core::world::collision::permissions::WATER && winter_water::ice_hole(name,tile,width as u16,height as u16);
            session.player.mode = MovementMode::Surf;
            site.surf |= !frozen_surface && session.current_encounter_surface_checked_with_land_encounters(false)? == Some(EncounterSurface::Water)
                && (kind == Terrain::Water || bridge::is_bridge(sample.permission));
            site.open_rod |= kind == Terrain::Water && !frozen_surface;
            site.ice_rod |= kind == Terrain::Water && hole;
        }}
        sites.push((phase,site));
    }
    Ok(sites)
}

fn water_note(phase: Phase, ice_hole: bool) -> &'static str {
    if ice_hole { return "Snow cover: use a marked ice fishing hole. Some center holes require the Surf badge to reach."; }
    match phase {
        Phase::Open => "Open-water conditions, before freezing.",
        Phase::Frozen | Phase::FrozenLocked => "Snow cover: only the unfrozen water.",
        Phase::Native => "Open water; not seasonally frozen.",
    }
}
fn join_notes(parts: &[&str]) -> String {
    parts.iter().copied().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

fn rod_locations(rows: &mut BTreeMap<String,Vec<Location>>, base: &Location, catalog: &FishingCatalog, group: &str, sites: &[(Phase, WaterSites)]) -> Result<()> {
    use crystal_core::world::{encounters::TimeOfDay, fishing::{FISHING_RODS,resolve_fishing_slot}};
    let mut groups=vec![(group,"Ordinary fishing.".to_owned())];
    groups.extend(catalog.swarm_rules.values().filter(|rule|rule.base_group==group)
        .map(|rule|(rule.swarm_group.as_str(),format!("Fishing swarm {} active.",rule.swarm))));
    for (group,condition) in groups {
        let table=catalog.groups.get(group).context("native Dex fishing group")?;
        if table.bite_threshold==0 {continue;}
        for &rod in FISHING_RODS {
            if !table.rod_tables.contains_key(rod) {continue;}
            for time in [TimeOfDay::Morning,TimeOfDay::Day,TimeOfDay::Night] {
                // Exact inclusive resolver, including timed final slots and
                // threshold-zero rolls. Same source as Guide fishing_methods.
                let mut found=BTreeSet::new();
                for roll in 0..=u8::MAX {
                    let mon=resolve_fishing_slot(catalog,group,rod,time,roll)?;
                    found.insert((mon.species,mon.level));
                }
                for &(phase,site) in sites {
                    for (active,area,hole) in [(site.open_rod,"Open water",false),(site.ice_rod,"Ice fishing hole",true)] {
                        if !active {continue;}
                        let location=Location{method:words(rod),area:area.into(),note:join_notes(&[wild_note(&base.map,words(rod).as_str()),water_note(phase,hole),&condition]),..base.clone()};
                        for (species,level) in &found {add(rows,species,location.clone(),*level,time.as_key());}
                    }
                }
            }
        }
    }
    Ok(())
}

fn collect(world: &GameDataSet, manifests: &[String]) -> Result<BTreeMap<String, Vec<Location>>> {
    let mut rows = BTreeMap::new();
    let pier = manifests
        .iter()
        .any(|id| id == crystal_assets::northstar_friend::SHORES)
        .then(|| world.detroit_lakes_fishing())
        .transpose()?;
    let mut fishing=world.fishing.clone();
    const DETROIT_PIER:&str="FISHGROUP_MN_DETROIT_PIER";
    if let Some(pier)=pier { fishing.groups.insert(DETROIT_PIER.into(),pier); }
    for (map, room) in &world.maps {
        if !map.starts_with("Mn") {
            continue;
        }
        let base = Location {
            map: map.clone(),
            place: place(world, map),
            ..Default::default()
        };
        let group = if map=="MnDetroitLakes" && fishing.groups.contains_key(DETROIT_PIER) { Some(DETROIT_PIER) }
            else { world.map_fishing_group(map)?.filter(|id| !id.is_empty() && *id!=FISHGROUP_NONE) };
        let has_surf = world.wild_encounters.get(map).is_some_and(|d|d.water.is_some() && d.water_rate.unwrap_or(0)>0);
        let sites=if group.is_some()||has_surf {water_sites(world,map)?} else {Vec::new()};
        if let Some(data) = world.wild_encounters.get(map) {
            let cave = room.attributes.environment.as_deref() == Some("CAVE");
            let outdoor = world.runtime_map_metadata_for_name(map).is_ok_and(|m|matches!(m.environment.as_str(),"ROUTE"|"TOWN"));
            for (method, table) in [
                (if cave { "Cave" } else { "Grass" }, data.grass.as_ref()),
                ("Surf", data.water.as_ref()),
            ] {
                let Some(table) = table else {
                    continue;
                };
                let has_surface = (0..usize::from(room.attributes.height) * 2).any(|y| {
                    (0..usize::from(room.attributes.width) * 2).any(|x| {
                        let kind = terrain(world, map, x, y).unwrap_or("");
                        if method == "Surf" {
                            sites.iter().any(|(_, site)|site.surf)
                        } else {
                            (kind == "TALL_GRASS" || cave && kind == "FLOOR")
                                && data.zone_at(x as i16, y as i16).is_none()
                        }
                    })
                });
                if !has_surface {
                    continue;
                }
                for (time, slots) in [
                    ("morning", &table.morning),
                    ("day", &table.day),
                    ("night", &table.night),
                ] {
                    let active = if method == "Surf" {
                        data.water_rate.unwrap_or(0)
                    } else {
                        data.grass_rates
                            .as_ref()
                            .and_then(|r| r.get(time))
                            .copied()
                            .unwrap_or(0)
                    };
                    if active == 0 {
                        continue;
                    }
                    let projected=if method=="Surf" {sites.iter().filter(|(_,site)|site.surf)
                        .map(|(phase,_)|(water_note(*phase,false).to_owned(),slots.to_vec())).collect()}
                        else {seasonal_location_slots(world,data,time,outdoor,slots)};
                    for (weather,projected) in projected {
                        for slot in &projected {
                            add(
                                &mut rows,
                                &slot.species,
                                Location {
                                    method: method.into(),
                                    note: if method == "Surf" { join_notes(&[wild_note(map,method),weather.as_str()]) } else { [wild_note(map,method),weather.as_str()].into_iter().filter(|s|!s.is_empty()).collect::<Vec<_>>().join(". ") },
                                    area: if method == "Surf" {
                                        "Open water"
                                    } else if cave {
                                        "Cave floor"
                                    } else {
                                        "Route grass"
                                    }
                                    .into(),
                                    ..base.clone()
                                },
                                slot.level,
                                time,
                            );
                        }
                    }
                }
            }
            for zone in &data.zones {
                let label = if zone.id == "MN_LEECH_PINE_ISLAND" {
                    "Pine Island".into()
                } else {
                    words(zone.id.trim_start_matches("MN_HABITAT_"))
                };
                let mut source=data.clone(); source.grass=Some(zone.grass.clone()); source.grass_rates=Some(zone.grass_rates.clone()); source.zones.clear();
                for (time, slots) in [
                    ("morning", &zone.grass.morning),
                    ("day", &zone.grass.day),
                    ("night", &zone.grass.night),
                ] {
                    if zone.grass_rates.get(time).copied().unwrap_or(0) == 0 {
                        continue;
                    }
                    let surface_exists = (zone.min_y..=zone.max_y).any(|y| {
                        (zone.min_x..=zone.max_x).any(|x| {
                            x >= 0
                                && y >= 0
                                && x < room.attributes.width as i16 * 2
                                && y < room.attributes.height as i16 * 2
                                && terrain(world, map, x as usize, y as usize) == Some("TALL_GRASS")
                        })
                    });
                    if !surface_exists {
                        continue;
                    }
                    for (weather,projected) in seasonal_location_slots(world,&source,time,outdoor,slots) {
                        for slot in &projected {
                            add(
                                &mut rows,
                                &slot.species,
                                Location {
                                    method: "Grass".into(),
                                    area: label.clone(),
                                    note: weather.clone(),
                                    ..base.clone()
                                },
                                slot.level,
                                time,
                            );
                        }
                    }
                }
            }
        }
        if let Some(group)=group {rod_locations(&mut rows,&base,&fishing,group,&sites)?;}
        if let Some(field) = world.field_encounters.get(map) {
            let has_tree = (0..usize::from(room.attributes.height) * 2).any(|y| {
                (0..usize::from(room.attributes.width) * 2).any(|x| {
                    terrain(world, map, x, y).is_some_and(|kind| kind.starts_with("HEADBUTT_TREE"))
                })
            });
            if has_tree && let Some(table) = field.tables.get("headbutt") {
                for slot in table.common.iter().chain(&table.rare) {
                    add(&mut rows, &slot.species, Location {
                            method: "Headbutt".into(), area: "Headbutt trees".into(),
                            note: "Use Headbutt on a tree. Different trees can attract different Pokémon.".into(),
                            ..base.clone()
                        }, slot.level, "all day");
                }
            }
        }
        for gift in &room.gift_pokemon_scripts {
            add(
                &mut rows,
                &gift.species_id,
                gift_location(manifests, &base, gift),
                gift.level,
                "story conditions",
            );
        }
        // Scripted battles are conditional encounters, not ordinary grass rolls.
        let battles = serde_json::to_value(&room.scripted_wild_battles)?;
        for battle in battles.as_array().context("scripted battles")? {
            if let (Some(species), Some(level)) = (
                battle["request"]["species"].as_str(),
                battle["request"]["level"].as_u64(),
            ) {
                add(
                    &mut rows,
                    species,
                    Location {
                        method: "Discovery".into(),
                        note: discovery_note(species, map),
                        ..base.clone()
                    },
                    u8::try_from(level)?,
                    "story conditions",
                );
            }
        }
    }
    if manifests.iter().any(|id| id == HEADWATERS) {
        for (species, sources) in &mut rows {
            let Some(starter) = StarterHabitats::starter(species) else {
                continue;
            };
            for source in sources {
                if matches!(source.method.as_str(), "Grass" | "Cave") {
                    source.note = format!(
                        "If you chose {starter} in Winona, look here during your journey. \
                         Otherwise, return after becoming Champion at Ely. {}",
                        source.note
                    )
                    .trim_end()
                    .to_owned();
                }
            }
        }
    }
    if manifests
        .iter()
        .any(|id| id == "minnesota-encounter-progression-v1")
    {
        let plan: Value = serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/pokemon/acquisition-v01/encounter-progression-v01/progression.json"
        ))?;
        let mut access = BTreeMap::new();
        let mut badges = BTreeMap::new();
        for group in plan["groups"]
            .as_array()
            .context("authored journey groups")?
        {
            let note = group["access"].as_str().context("journey access")?;
            for map in group["maps"].as_array().context("journey maps")? {
                access.insert(map.as_str().context("journey map")?, note);
                badges.insert(
                    map.as_str().context("journey map")?,
                    u8::try_from(
                        group["minimum_badges"]
                            .as_u64()
                            .context("journey badge count")?,
                    )?,
                );
            }
        }
        for source in rows.values_mut().flatten() {
            source.minimum_badges = source
                .minimum_badges
                .or_else(|| badges.get(progression_map(&source.map)).copied())
                .or(match source.map.as_str() {
                    "MnWinonaFieldStation" | "MnRochesterPatientHouse" => Some(0),
                    "MnRochesterFossilLab" => Some(1),
                    "MnGrandMaraisFieldStation" | "MnStillrootGrove" => Some(8),
                    _ => None,
                });
            if source.method == "Surf" {
                source.minimum_badges = source.minimum_badges.map(|n| n.max(4));
            }
            if source.method == "Good Rod" {
                source.minimum_badges = source.minimum_badges.map(|n| n.max(2));
            }
            if source.method == "Super Rod" {
                source.minimum_badges = source.minimum_badges.map(|n| n.max(5));
            }
            if matches!(
                source.method.as_str(),
                "Gift / research" | "Egg" | "Discovery"
            ) {
                continue;
            }
            if let Some(note) = access.get(progression_map(&source.map)) {
                if !source.note.is_empty() {
                    source.note.push(' ');
                }
                source.note.push_str(note);
            }
        }
    }
    for locations in rows.values_mut() {
        locations.sort();
        locations.dedup();
    }
    Ok(rows)
}

fn copy_release(source: &Path, output: &Path, old: &str, new: &str) -> Result<()> {
    fs::create_dir(output)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        ensure!(
            !entry.file_type()?.is_symlink(),
            "release may not contain symlinks"
        );
        let path = entry.path();
        let target = output.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_release(&path, &target, old, new)?;
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("html" | "json" | "js" | "css" | "svg")
        ) {
            fs::write(target, fs::read_to_string(path)?.replace(old, new))?;
        } else {
            fs::copy(path, target)?;
        }
    }
    Ok(())
}

fn panel(sources: &[Location], evolution: &[Value], available: bool) -> String {
    // Keep exact map/zone records in the download, but present one readable
    // entry for contiguous beds or multiple chunks of the same named route.
    let mut grouped = BTreeMap::new();
    for source in sources {
        let mut row = source.clone();
        if row.area.starts_with("Smokehouse ") {
            row.area = "Behind and beside the North Shore Smokehouse".into();
        } else if row.area.starts_with("Harvest Oats ") {
            row.area = "Eastern harvest fields".into();
        }
        let key = (
            row.place.clone(),
            row.method.clone(),
            row.area.clone(),
            row.note.clone(),
        );
        let combined: &mut Location = grouped.entry(key).or_insert_with(|| row.clone());
        combined.times.extend(row.times);
        combined.levels.extend(row.levels);
    }
    let mut sources: Vec<_> = grouped.into_values().collect();
    sources.sort_by(|a, b| {
        (
            a.minimum_badges.unwrap_or(9),
            a.levels.first().copied().unwrap_or(100),
            &a.place,
            &a.area,
        )
            .cmp(&(
                b.minimum_badges.unwrap_or(9),
                b.levels.first().copied().unwrap_or(100),
                &b.place,
                &b.area,
            ))
    });
    let mut html = String::from(
        "<section class=\"locations-panel\" aria-labelledby=\"locations-title\"><span class=\"eyebrow\">FIELD GUIDE</span><h2 id=\"locations-title\">Where to find</h2>",
    );
    if !available {
        html.push_str("<p class=\"location-pending\">This Pokémon's acquisition route has not yet been added to the current map.</p>");
    }
    if !sources.is_empty() {
        html.push_str("<ul class=\"location-list\">");
        for (index, source) in sources.iter().enumerate() {
            if index == 4 {
                html.push_str("</ul><details class=\"more-locations\"><summary>More locations</summary><ul class=\"location-list\">");
            }
            let level = match (source.levels.first(), source.levels.last()) {
                (Some(a), Some(b)) if a == b => format!("Lv. {a}"),
                (Some(a), Some(b)) => format!("Lv. {a}–{b}"),
                _ => String::new(),
            };
            let times = if source.times.contains("all day")
                || source.times == BTreeSet::from(["morning".into(), "day".into(), "night".into()])
                || (source.times.contains("morning / day") && source.times.contains("night"))
            {
                "All day".into()
            } else {
                source
                    .times
                    .iter()
                    .map(|s| words(s))
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            html.push_str(&format!("<li><strong>{}</strong><span class=\"location-method\">{} · {level} · {}</span><span>{}</span><p>{}</p></li>",
                escape(&source.place), escape(&source.method), escape(&times), escape(&source.area), escape(&source.note)));
        }
        html.push_str("</ul>");
        if sources.len() > 4 {
            html.push_str("</details>");
        }
    }
    for edge in evolution {
        let from = edge["from"].as_str().unwrap_or("");
        html.push_str(&format!("<p class=\"location-evolution\">Evolve <a href=\"/pokedex/species/{}.html\">{}</a> at level {}.</p>",
            escape(&from.to_ascii_lowercase()), escape(&words(from)), edge["level"]));
    }
    html.push_str("<p class=\"location-caption\">Locations follow the current local Minnesota map. Levels shown are base levels; wild Pokémon may scale with your team. Story and field-move requirements still apply. This guide is updated as more habitats are added.</p></section>");
    html
}

fn evolution_locations(
    world: &GameDataSet,
    sources: &BTreeMap<String, Vec<Location>>,
    species: &str,
) -> Vec<Location> {
    let mut pending = vec![(species.to_owned(), Vec::<(String, u8)>::new())];
    let mut visited = BTreeSet::new();
    let mut locations = Vec::new();
    while let Some((current, steps)) = pending.pop() {
        if !visited.insert(current.clone()) {
            continue;
        }
        for (parent, edges) in &world.evolutions.0 {
            for edge in edges
                .iter()
                .filter(|e| e.species == current && e.method == "LEVEL")
            {
                let Some(level) = edge.level else {
                    continue;
                };
                let mut path = vec![(current.clone(), level)];
                path.extend(steps.clone());
                if let Some(rows) = sources.get(parent) {
                    let instructions = path
                        .iter()
                        .enumerate()
                        .map(|(i, (target, level))| {
                            format!(
                                "{} {} at level {level}",
                                if i == 0 { "Evolve to" } else { "then to" },
                                words(target)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    for row in rows {
                        let mut row = row.clone();
                        let action = if row.method == "Gift / research" {
                            "Receive"
                        } else {
                            "Catch"
                        };
                        row.method = format!("Raise {}", words(parent));
                        row.note = format!(
                            "{action} {} here. {instructions}. {}",
                            words(parent),
                            row.note
                        );
                        locations.push(row);
                    }
                } else {
                    pending.push((parent.clone(), path));
                }
            }
        }
    }
    locations.sort();
    locations.dedup();
    locations
}

/// Publishes an incremental location guide while preserving the reviewed media.
///
/// # Errors
/// Rejects occupied outputs, malformed releases, catalog/roster mismatch and
/// invalid installed game content. This never modifies the supplied game pack.
// Reuse the same native map materializers called from CrystalRuntime. Their
// guarded preimages, exact collision tiles, and encounter declarations are the
// authoritative location source. Keep the relative order of runtime's shore,
// progression/habitat, and new cave stages; do not hand-copy room tables here.
fn materialize_location_world(
    world: &mut GameDataSet,
    runtime_files: &mut BTreeMap<String, Vec<u8>>,
    runtime_modpack_id: &str,
) -> Result<()> {
    if runtime_modpack_id.split('+').any(|id| id == "northstar-echoes-v1") {
        world.materialize_minnesota_talk()?;
    }
    if runtime_modpack_id.split('+').any(|id| id == "northstar-mille-lacs-basin-v1") {
        world.materialize_late_routes(runtime_files)?;
        world.materialize_rainy_river_ecology();
        world.materialize_ely_long_shore()?;
        world.materialize_ely_clinic_verge()?;
        world.materialize_quality_creature_progression()?;
        world.materialize_local_habitat_variety()?;
        world.materialize_superior_ice_cave()?;
        world.materialize_woodland_hollows()?;
    }
    Ok(())
}

pub(crate) fn publish(pack: CompiledGamePack, baseline: &Path, output: &Path) -> Result<()> {
    ensure!(!output.exists(), "location release must be fresh");
    let baseline = baseline.canonicalize()?;
    let output = output
        .parent()
        .context("output parent")?
        .canonicalize()?
        .join(output.file_name().context("release name")?);
    ensure!(
        !output.starts_with(&baseline),
        "output cannot be inside baseline"
    );
    let asset_base = |path: &Path| -> Result<String> {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .context("release name")?;
        ensure!(
            name.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
            "unsafe release id"
        );
        Ok(format!("/pokedex/releases/{name}"))
    };
    let old = asset_base(&baseline)?;
    let new = asset_base(&output)?;
    let mut catalog: Value = serde_json::from_str(
        &fs::read_to_string(baseline.join("pokedex.json"))?.replace(&old, &new),
    )?;
    // Runtime overlays can move an encounter into a new map without changing
    // the installed pack. Use those maps and retain the verified pack identity.
    let (_, mut world, _, _, _, mut runtime_files, report, identity) = pack.into_parts();
    materialize_location_world(&mut world, &mut runtime_files, &identity.runtime_modpack_id)?;
    let sources = collect(&world, &report.manifests)?;
    let active: BTreeSet<_> = catalog["species"]
        .as_array()
        .context("active species")?
        .iter()
        .map(|s| {
            s["identity"]["name"]
                .as_str()
                .unwrap_or("")
                .to_ascii_uppercase()
        })
        .collect();
    ensure!(
        active.len() == catalog["species_count"].as_u64().context("species count")? as usize,
        "unique active catalog required"
    );
    let roster: Value = serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/pokemon/roster.json"
    ))?;
    let curation: Value = serde_json::from_str(include_str!(
        "../../../../../planning/minnesota/pokemon/roster-curation.json"
    ))?;
    let retired: BTreeSet<_> = curation["retired_families"]
        .as_array()
        .context("retired families")?
        .iter()
        .filter_map(|f| f["id"].as_str())
        .collect();
    let roster_names: BTreeSet<_> = roster["families"]
        .as_array()
        .context("roster families")?
        .iter()
        .filter(|f| !retired.contains(f["id"].as_str().unwrap_or("")))
        .flat_map(|f| f["members"].as_array().into_iter().flatten())
        .filter_map(|m| m["name"].as_str())
        .map(str::to_ascii_uppercase)
        .collect();
    ensure!(
        active == roster_names,
        "baseline differs from the active roster; export the new catalog before adding locations"
    );
    let mut available: BTreeSet<_> = sources
        .keys()
        .filter(|s| active.contains(*s))
        .cloned()
        .collect();
    loop {
        let more: BTreeSet<_> = available
            .iter()
            .flat_map(|s| world.evolutions.0.get(s).into_iter().flatten())
            .filter(|e| active.contains(&e.species))
            .map(|e| e.species.clone())
            .collect();
        let size = available.len();
        available.extend(more);
        if size == available.len() {
            break;
        }
    }
    copy_release(&baseline, &output, &old, &new)?;
    let mut index = fs::read_to_string(output.join("index.html"))?;
    for entry in catalog["species"].as_array_mut().context("species array")? {
        let species = entry["identity"]["name"]
            .as_str()
            .context("species name")?
            .to_ascii_uppercase();
        let locations = sources.get(&species).cloned().unwrap_or_default();
        let evolution_sources = if locations.is_empty() {
            evolution_locations(&world, &sources, &species)
        } else {
            Vec::new()
        };
        let evolution: Vec<_> = world
            .evolutions
            .0
            .iter()
            .filter(|(from, _)| active.contains(*from))
            .flat_map(|(from, edges)| {
                edges
                    .iter()
                    .filter(|e| e.species == species && e.method == "LEVEL")
                    .map(move |e| json!({"from":from,"level":e.level}))
            })
            .collect();
        entry["acquisition"] = json!({"status":if available.contains(&species) {"installed"} else {"pending"},
            "direct_sources":locations,"evolution_sources":evolution_sources,"evolutions":evolution});
        let path = output.join(format!("species/{}.html", species.to_ascii_lowercase()));
        let mut html = fs::read_to_string(&path)?;
        if world.maps.contains_key("MnRochesterFossilLab")
            && matches!(
                species.as_str(),
                "TRILUME" | "PANOPLITE" | "SIPHLET" | "OBELURK"
            )
        {
            let start = html
                .find("<div class=\"habitat-note\">")
                .context("fossil habitat section")?;
            let paragraph = start
                + html[start..]
                    .find("<p>")
                    .context("fossil habitat paragraph")?
                + 3;
            let end = paragraph
                + html[paragraph..]
                    .find("</p>")
                    .context("fossil habitat end")?;
            html.replace_range(paragraph..end, "Fossil-bearing bluff layers along the Driftless Trail. Revived specimens are studied at Rochester Fossil Lab.");
        }
        html = html.replace(
            "<span class=\"eyebrow\">HABITAT NOTES</span>",
            "<span class=\"eyebrow\">NATURAL HABITAT</span>",
        );
        html = html.replace("<small>Encounter locations are design concepts for the Minnesota region; this guide does not imply they are currently catchable in the live game.</small>",
            "<small>See Where to find for locations in the current map.</small>");
        // Do not display old proposed route labels beside installed locations.
        if let Some(start) = html.find("<p class=\"planned-location\"") {
            let end = start
                + html[start..]
                    .find("</p>")
                    .context("planned paragraph end")?
                + 4;
            html.replace_range(start..end, "");
        }
        if let Some(start) = html.find("<section class=\"locations-panel\"") {
            let end = start
                + html[start..]
                    .find("</section>")
                    .context("location panel end")?
                + "</section>".len();
            html.replace_range(start..end, "");
        }
        let start = html
            .find("<section class=\"move-animation-entry\"")
            .or_else(|| html.find("<section class=\"move-panel\""))
            .context("entry insertion point")?;
        html.insert_str(
            start,
            &panel(
                if locations.is_empty() {
                    &evolution_sources
                } else {
                    &locations
                },
                &evolution,
                available.contains(&species),
            ),
        );
        if !html.contains("/locations.css") {
            html = html.replace(
                "</head>",
                &format!("<link rel=\"stylesheet\" href=\"{new}/locations.css\"></head>"),
            );
        }
        fs::write(&path, html)?;
        let card = format!(
            "<article class=\"pokemon-card\" data-id=\"{}\"",
            entry["identity"]["id"].as_str().context("species id")?
        );
        let card_start = index.find(&card).context("index card")?;
        let extra = locations
            .iter()
            .chain(&evolution_sources)
            .map(|s| format!(" {} {} {}", s.place, s.area, s.method))
            .collect::<String>();
        let tag_end = card_start + index[card_start..].find('>').context("card tag end")?;
        let attribute = "data-location-search=\"";
        if let Some(offset) = index[card_start..tag_end].find(attribute) {
            let start = card_start + offset + attribute.len();
            let end = start + index[start..].find('"').context("location search end")?;
            index.replace_range(start..end, &escape(&extra));
        } else {
            index.insert_str(tag_end, &format!(" {attribute}{}\"", escape(&extra)));
        }
    }
    catalog["acquisition_source"] = json!({"pack_content_hash":identity.content_hash,
        "description":"Installed local Minnesota habitats and conditional gifts; earned access is not inferred from tables.",
        "available_species":available.len(),"pending_species":active.difference(&available).collect::<Vec<_>>()});
    fs::write(
        output.join("pokedex.json"),
        serde_json::to_vec_pretty(&catalog)?,
    )?;
    fs::write(output.join("locations.css"), CSS)?;
    fs::write(output.join("index.html"), index)?;
    let script_path = output.join("app.js");
    let script = fs::read_to_string(&script_path)?.replace(
        "normalize(data.search).includes(term)",
        "normalize(`${data.search} ${data.locationSearch || ''}`).includes(term)",
    );
    ensure!(
        script.contains("data.locationSearch"),
        "baseline search integration differs"
    );
    fs::write(script_path, script)?;
    println!(
        "Published locations for {} species; {} pending",
        active.len(),
        active.len() - available.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Location, add, panel};
    use std::collections::BTreeMap;

    #[test]
    fn stillroot_dex_names_all_three_native_clues_and_deduction() {
        let note=super::discovery_note("VERGLOOM","MnStillrootGrove");
        for phrase in ["Champion","fallen log","footprint","hanging moss","deduction","raised path"] {
            assert!(note.contains(phrase),"missing {phrase}: {note}");
        }
        assert!(!note.contains("one clue"));
    }

    #[test]
    fn same_habitat_merges_times_and_levels_but_keeps_methods() {
        let mut rows = BTreeMap::new();
        let grass = Location {
            method: "Grass".into(),
            map: "MnTest".into(),
            ..Default::default()
        };
        add(&mut rows, "OATLET", grass.clone(), 7, "day");
        add(&mut rows, "OATLET", grass, 8, "night");
        add(
            &mut rows,
            "OATLET",
            Location {
                method: "Surf".into(),
                map: "MnTest".into(),
                ..Default::default()
            },
            9,
            "day",
        );
        assert_eq!(rows["OATLET"].len(), 2);
        assert_eq!(rows["OATLET"][0].levels.len(), 2);
        let html = panel(&rows["OATLET"], &[], true);
        assert!(html.contains("Lv. 7–8"));
        assert!(!html.contains("location-pending"));
    }

    #[test]
    #[ignore = "requires exact external hosted Northstar pack in CRYSTAL_CINEMATIC_STORY_PACK"]
    fn superior_cave_and_ely_locations_match_native_projection_and_access() -> anyhow::Result<()> {
        use super::{collect, materialize_location_world, progression_map, superior, terrain};
        use crystal_core::{
            state::GameState,
            systems::time::GameDate,
            world::encounters::{EncounterSurface, TimeOfDay},
        };
        use std::collections::BTreeSet;

        let path = std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK")
            .expect("exact hosted candidate");
        let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
        let (_, mut world, _, _, _, mut files, report, identity) = pack.into_parts();
        materialize_location_world(&mut world, &mut files, &identity.runtime_modpack_id)?;
        let rows = collect(&world, &report.manifests)?;
        assert_eq!(progression_map(superior::ONE), superior::EXTERIOR);
        assert_eq!(progression_map(superior::TWO), superior::EXTERIOR);
        let exterior = &world.maps[superior::EXTERIOR];
        assert!(superior::gate_index(
            superior::EXTERIOR, exterior.attributes.width, exterior.attributes.height,
            &exterior.events.warps,
        ).is_some());
        let mut state = GameState::reset_wram_for_new_game();
        state.flags.event_flags.insert("EVENT_MN_LEAGUE_CHAMPION".into(), true);
        let mut gates = BTreeSet::new();
        for month in [1, 7] {
            for day in 1..=28 {
                state.time.update_server_datetime(GameDate::new(2026, month, day), 12, 0, 0);
                gates.insert(superior::gate_block(&state.time));
            }
        }
        assert_eq!(gates, BTreeSet::from([superior::OPEN, superior::CLOSED]));

        // Both names and all timed species/levels must match the same shared
        // native encounter resolver used by the Guide; no all-weather entrance
        // claim and no earlier-than-Split-Rock progression row.
        for (map, label, first) in [
            (superior::ONE, "Superior Ice Cave · 1F", 39u8),
            (superior::TWO, "Superior Ice Cave · B1F", 41u8),
        ] {
            let source = &world.wild_encounters[map];
            let mut expected = BTreeSet::new();
            for (when, hour, time) in [
                ("morning", 7, TimeOfDay::Morning),
                ("day", 12, TimeOfDay::Day),
                ("night", 22, TimeOfDay::Night),
            ] {
                state.time.update_server_datetime(GameDate::new(2026, 1, 3), hour, 0, 0);
                let snapshot = world.guide_encounter_snapshot(
                    &state, source, EncounterSurface::Grass, false,
                ).expect("real cave lookup");
                let table = snapshot.grass.expect("real cave floor encounters");
                let slots = table.slots(time);
                assert_eq!(slots.len(), 7);
                assert_eq!(slots.iter().map(|s| s.level).min(), Some(first));
                for slot in slots {
                    expected.insert((slot.species.clone(), slot.level, when.to_owned()));
                }
            }
            let mut actual = BTreeSet::new();
            for (species, locations) in &rows {
                for location in locations.iter().filter(|r| r.map == map && r.method == "Cave") {
                    assert_eq!(location.place, label);
                    assert_eq!(location.minimum_badges, Some(8));
                    assert!(location.note.contains("only while snow is falling"));
                    assert!(location.note.contains("return passage stays open"));
                    assert!(location.note.contains("completed Harbor signal"));
                    for &level in &location.levels {
                        for time in &location.times {
                            actual.insert((species.clone(), level, time.clone()));
                        }
                    }
                }
            }
            assert_eq!(actual, expected, "{map} exact native timed cave tables");
        }

        let ely = "MnElyShorePass";
        let shore = &world.maps[ely];
        assert_eq!((shore.attributes.width, shore.attributes.height), (39, 38));
        let water_tiles = (0..usize::from(shore.attributes.height) * 2)
            .flat_map(|y| (0..usize::from(shore.attributes.width) * 2).map(move |x| (x, y)))
            .filter(|&(x, y)| terrain(&world, ely, x, y) == Some("WATER"))
            .count();
        assert_eq!(water_tiles, 723);
        for (x, y) in [(6, 26), (7, 35), (44, 30), (51, 9), (15, 60)] {
            assert_eq!(terrain(&world, ely, x, y), Some("WATER"));
            assert!(crystal_core::northstar::winter_water::ice_hole(
                ely, crystal_core::world::map::TilePosition::new(x as i16, y as i16),
                shore.attributes.width * 2, shore.attributes.height * 2,
            ));
        }
        let source = &world.wild_encounters[ely];
        // Verify both climate variants against the actual shared runtime
        // projector, including local encounter levels and journey badge gate.
        for (weather, date) in [
            ("Green ground", GameDate::new(2026, 7, 1)),
            ("Snow cover", GameDate::new(2026, 1, 3)),
        ] {
            for (when, hour, time) in [
                ("morning", 7, TimeOfDay::Morning),
                ("day", 12, TimeOfDay::Day),
                ("night", 22, TimeOfDay::Night),
            ] {
                state.time.update_server_datetime(date, hour, 0, 0);
                let snapshot = world.guide_encounter_snapshot(
                    &state, source, EncounterSurface::Grass, true,
                ).expect("native Ely grass lookup");
                let slots = snapshot.grass.expect("native Ely grass");
                for slot in slots.slots(time) {
                    assert!(rows[&slot.species].iter().any(|r|
                        r.map == ely && r.method == "Grass" && r.place == "Ely Shore Pass"
                            && r.minimum_badges == Some(8) && r.note.contains(weather)
                            && r.levels.contains(&slot.level) && r.times.contains(when)
                    ), "Ely {weather}/{when} missing {} Lv{}", slot.species, slot.level);
                }
            }
        }
        let surf = source.water.as_ref().expect("Ely native water table");
        assert!(source.water_rate.unwrap_or(0) > 0);
        for slot in &surf.day {
            assert!(rows[&slot.species].iter().any(|r| r.map == ely && r.method == "Surf"
                && r.minimum_badges == Some(8) && r.note.contains("thawed shore pools")
                && r.levels.contains(&slot.level) && r.times.contains("day")));
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires exact external hosted Northstar pack in CRYSTAL_CINEMATIC_STORY_PACK"]
    fn dex_native_rod_swarm_and_frozen_water_sites_match_guide_conditions() -> anyhow::Result<()> {
        use super::{collect, materialize_location_world, water_sites, Phase};
        let path = std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK")
            .expect("exact hosted candidate");
        let pack = crystal_assets::read_verified_compiled_game_pack(path)?;
        let (_, mut world, _, _, _, mut files, report, identity) = pack.into_parts();
        materialize_location_world(&mut world, &mut files, &identity.runtime_modpack_id)?;
        let rows = collect(&world, &report.manifests)?;
        // Route 8 Mara's local native water: a small standing pool, never
        // Surf in winter, but with authored holes and real timed swarm fish.
        let map = "MnR08C01R00";
        let sites = water_sites(&world, map)?;
        let open = sites.iter().find(|(p,_)| *p == Phase::Open).unwrap().1;
        let frozen = sites.iter().find(|(p,_)| *p == Phase::Frozen).unwrap().1;
        assert!(open.open_rod && !open.ice_rod);
        assert!(frozen.ice_rod && !frozen.open_rod && !frozen.surf);
        let rondive = rows["RONDIVE"].iter().filter(|r| r.map == map && r.method == "Good Rod").collect::<Vec<_>>();
        assert_eq!(rondive.len(), 2, "night-only timed swarm in two actual habitats");
        for row in rondive {
            assert!(row.note.contains("Fishing swarm 1 active"), "{:?}", row.note);
            assert_eq!(row.times, std::collections::BTreeSet::from(["night".into()]));
            assert_eq!(row.levels, std::collections::BTreeSet::from([20]));
            if row.area == "Ice fishing hole" {
                assert!(row.note.contains("Snow cover"));
            } else {
                assert_eq!(row.area, "Open water");
                assert!(row.note.contains("before freezing"));
            }
        }
        assert!(rows["HISSIP"].iter().any(|r| r.map == map && r.method == "Good Rod"
            && r.note.contains("Ordinary fishing") && r.area == "Open water"
            && r.times == std::collections::BTreeSet::from(["morning".into(),"day".into(),"night".into()])
            && r.levels == std::collections::BTreeSet::from([20])));
        // Superior descent never acquires a frozen site; native terrain decides
        // its true open-water habitats even when other maps are snow covered.
        for map in ["MnR10C00R00","MnR10C01R00"] {
            let sites = water_sites(&world,map)?;
            assert_eq!(sites.len(), 1);
            assert_eq!(sites[0].0, Phase::Native);
            assert!(sites[0].1.open_rod);
            assert!(!sites[0].1.ice_rod);
        }
        // Rainy River's pre-existing runtime donor must be visible in the Dex.
        let rainy = "MnRainyRiverIcefields";
        assert_eq!(world.map_fishing_group(rainy)?, world.map_fishing_group("MnR20C00R00")?);
        let donor = &world.wild_encounters["MnR20C00R00"];
        let now = &world.wild_encounters[rainy];
        assert_eq!(now.water_rate, donor.water_rate);
        assert_eq!(now.water, donor.water);
        let sites = water_sites(&world,rainy)?;
        assert!(sites.iter().any(|(p,s)| *p == Phase::Open && s.open_rod));
        assert!(sites.iter().any(|(p,s)| *p == Phase::Frozen && s.ice_rod && !s.surf));
        assert!(rows.values().flatten().any(|r| r.map == rainy && r.area == "Ice fishing hole" && r.method.ends_with("Rod")));
        assert!(!rows.values().flatten().any(|r| r.map == rainy && r.method == "Surf" && r.note.contains("Snow cover")));
        Ok(())
    }

    #[test]
    fn unplaced_species_and_untrusted_labels_are_visible_and_safe() {
        assert!(panel(&[], &[], false).contains("not yet been added"));
        let row = Location {
            place: "<script>bad</script>".into(),
            ..Default::default()
        };
        assert!(!panel(&[row], &[], true).contains("<script>"));
    }
}
