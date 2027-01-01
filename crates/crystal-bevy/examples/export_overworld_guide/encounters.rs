//! Wild-habitat inspector generated from the same installed runtime as the
//! map and actor pixels. Every clickable location is sampled from collision
//! permissions, never inferred from artwork alone.
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::{GameDataSet, SafariHabitat, SafariSurface};
use crystal_core::northstar::weather::Sky;
use crystal_core::northstar::winter_water::{self, Phase};
use crystal_core::state::GameState;
use crystal_core::systems::time::GameDate;
use crystal_core::world::bridge;
use crystal_core::world::collision::{
    PlayerTraversalState, Terrain, can_enter_tile, describe_collision, permissions, sample_collision,
    sample_raw_collision,
};
use crystal_core::world::encounters::{
    EncounterSurface, FieldEncounterData, FieldEncounterKind, TimeOfDay, WildEncounterData,
    encounter_threshold, select_headbutt_encounter, select_rock_smash_encounter,
    select_wild_encounter,
};
use crystal_core::world::fishing::{FISHGROUP_NONE, FISHING_RODS, resolve_fishing_slot};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::MovementMode;
use crystal_core::world::session::OverworldSession;
use serde_json::{Value, json};

const TIMES: [(TimeOfDay, u8); 3] = [
    (TimeOfDay::Morning, 7),
    (TimeOfDay::Day, 12),
    (TimeOfDay::Night, 22),
];

type Entries = BTreeMap<String, (u16, u8, u8)>;

fn count(entries: &mut Entries, id: &str, low: u8, high: u8) {
    let row = entries.entry(id.to_owned()).or_insert((0, low, high));
    row.0 += 1;
    row.1 = row.1.min(low);
    row.2 = row.2.max(high);
}

fn entries_json(entries: Entries, names: &BTreeMap<String, String>) -> Vec<Value> {
    let mut rows: Vec<_> = entries.into_iter().collect();
    rows.sort_by(|a, b| b.1.0.cmp(&a.1.0).then_with(|| a.0.cmp(&b.0)));
    rows.into_iter().map(|(id, (weight, low, high))|
        json!({"species":id,"name":names.get(&id).unwrap_or(&id),"weight":weight,"low":low,"high":high})
    ).collect()
}

fn step_methods(
    data: &GameDataSet,
    source: &WildEncounterData,
    surface: EncounterSurface,
    label: &str,
    condition: &str,
    seasonal: bool,
    dates: &[(String, GameDate)],
    names: &BTreeMap<String, String>,
) -> Result<Vec<Value>> {
    let mut methods = Vec::new();
    // Only the native playable-habitat filter decides whether starter choices
    // replace authored slots. Include a separate scenario when it changes.
    for (weather, date) in dates {
        for (time, hour) in TIMES {
            let mut state = GameState::default();
            state.time.update_server_datetime(*date, hour, 0, 0);
            ensure!(state.time.time_of_day == time);
            let scenarios = [
                ("After the League", "EVENT_MN_LEAGUE_CHAMPION"),
                ("Pouchid chosen", "EVENT_MN_WINONA_CHIKORITA"),
                ("Kindlit chosen", "EVENT_MN_WINONA_CYNDAQUIL"),
                ("Birchit chosen", "EVENT_MN_WINONA_TOTODILE"),
            ];
            let mut alternatives = Vec::new();
            for (starter, flag) in scenarios {
                state.flags.event_flags.clear();
                state.flags.event_flags.insert(flag.into(), true);
                let mut entries = Entries::new();
                let mut threshold = 0;
                if let Some(snapshot) =
                    data.guide_encounter_snapshot(&state, source, surface, seasonal)
                {
                    threshold = encounter_threshold(
                        &snapshot,
                        surface,
                        time,
                        None,
                        &data.encounter_music_modifiers,
                        false,
                    )?;
                    if threshold > 0 {
                        for slot in 1..=100 {
                            let low = select_wild_encounter(
                                &snapshot,
                                &data.encounter_slot_tables,
                                surface,
                                time,
                                slot,
                                0,
                            )?;
                            let high = select_wild_encounter(
                                &snapshot,
                                &data.encounter_slot_tables,
                                surface,
                                time,
                                slot,
                                255,
                            )?;
                            if let (Some(low), Some(high)) = (low, high) {
                                count(&mut entries, &low.encounter.species, low.level, high.level);
                            }
                        }
                    }
                }
                alternatives.push((starter, threshold, entries_json(entries, names)));
            }
            let same = alternatives.iter().all(|(_, rate, entries)| {
                *rate == alternatives[0].1 && *entries == alternatives[0].2
            });
            if same {
                alternatives.truncate(1);
            }
            for (starter, threshold, entries) in alternatives {
                methods.push(json!({
                    "method":label, "condition":condition,
                    "story":if same {"All journeys"} else {starter},
                    "weather":weather,"time":time.as_key(),
                    "forecast":if seasonal {Some(Sky::at(&state.time,&source.map_name).weather.name())} else {None},
                    "chance":threshold,"chanceOutOf":256,"weightOutOf":100,
                    "entries":entries,
                    "scaling":data.wild_challenge.is_some(),
                }));
            }
        }
    }
    Ok(methods)
}

fn fishing_methods(
    data: &GameDataSet,
    map: &str,
    names: &BTreeMap<String, String>,
) -> Result<Vec<Value>> {
    let Some(base) = data
        .map_fishing_group(map)?
        .filter(|id| !id.is_empty() && *id != FISHGROUP_NONE)
    else {
        return Ok(Vec::new());
    };
    let mut groups = vec![(base, "Ordinary fishing".to_owned())];
    groups.extend(
        data.fishing
            .swarm_rules
            .values()
            .filter(|r| r.base_group == base)
            .map(|r| {
                (
                    r.swarm_group.as_str(),
                    format!("Fishing swarm {} active", r.swarm),
                )
            }),
    );
    let mut methods = Vec::new();
    for (group, condition) in groups {
        let table = data
            .fishing
            .groups
            .get(group)
            .with_context(|| format!("fishing group {group}"))?;
        for &rod in FISHING_RODS {
            if !table.rod_tables.contains_key(rod) {
                continue;
            }
            for (time, _) in TIMES {
                let mut entries = Entries::new();
                if table.bite_threshold > 0 {
                    for roll in 0..=255 {
                        let mon = resolve_fishing_slot(&data.fishing, group, rod, time, roll)?;
                        count(&mut entries, &mon.species, mon.level, mon.level);
                    }
                }
                methods.push(json!({
                    "method":match rod {"OLD_ROD"=>"Old Rod","GOOD_ROD"=>"Good Rod",_=>"Super Rod"},
                    "condition":condition,"story":"All journeys","time":time.as_key(),
                    "chance":table.bite_threshold,"chanceOutOf":256,"weightOutOf":256,
                    "entries":entries_json(entries, names),"scaling":data.wild_challenge.is_some(),
                }));
            }
        }
    }
    Ok(methods)
}

fn field_methods(
    table: &FieldEncounterData,
    kind: FieldEncounterKind,
    names: &BTreeMap<String, String>,
) -> Result<Vec<Value>> {
    if table.table(kind).is_none() {
        return Ok(Vec::new());
    }
    let groups = if kind == FieldEncounterKind::Headbutt {
        vec![
            ("Tree score 0 (rare)", 0),
            ("Tree score 1–4 (common)", 9),
            ("Tree score 5–9 (common)", 5),
        ]
    } else {
        vec![("Visible smashable rock", 0)]
    };
    let mut methods = Vec::new();
    for (condition, id) in groups {
        let resolve = |chance, entry| {
            if kind == FieldEncounterKind::Headbutt {
                select_headbutt_encounter(table, 0, 0, id, chance, entry)
            } else {
                select_rock_smash_encounter(table, 0, 0, chance, entry)
            }
        };
        let mut chance = 0u8;
        for roll in 0..10 {
            if resolve(roll, 0)?.resolved.is_some() {
                chance += 1;
            }
        }
        let mut entries = Entries::new();
        for roll in 0..100 {
            if let Some(mon) = resolve(0, roll)?.resolved {
                count(&mut entries, &mon.encounter.species, mon.level, mon.level);
            }
        }
        methods.push(json!({
            "method":if kind==FieldEncounterKind::Headbutt {"Headbutt"} else {"Rock Smash"},
            "condition":condition,"story":"All journeys","chance":chance,"chanceOutOf":10,
            "weightOutOf":100,"entries":entries_json(entries,names),"scaling":false,
        }));
    }
    Ok(methods)
}

// Preserve steps use their own weighted tables throughout the day. Rods
// still use the map's ordinary fishing tables, including at open ice holes.
fn safari_method(
    habitat: &SafariHabitat,
    surface: SafariSurface,
    names: &BTreeMap<String, String>,
) -> Option<Value> {
    let (method, rate, slots) = match surface {
        SafariSurface::Grass => ("Safari grass", habitat.grass_rate, &habitat.grass),
        SafariSurface::Water => ("Safari Surf", habitat.water_rate, &habitat.water),
    };
    if rate == 0 {
        return None;
    }
    // Validated Safari tables contain one weighted slot per species.
    let entries = slots
        .iter()
        .map(|slot| (slot.species.clone(), (u16::from(slot.weight), slot.level, slot.level)))
        .collect();
    Some(json!({
        "method":method, "condition":"Safari permit required", "story":"All journeys",
        "chance":rate, "chanceOutOf":256, "weightOutOf":100,
        "entries":entries_json(entries, names), "scaling":false,
    }))
}

fn room(
    data: &GameDataSet,
    name: &str,
    dates: &[(String, GameDate)],
    names: &BTreeMap<String, String>,
) -> Result<Value> {
    let module = &data.maps[name];
    let map = data.overworld_map(name)?;
    let tileset = data.tileset_collision(&module.attributes.tileset_name)?;
    let width = i16::try_from(module.attributes.width * 2)?;
    let height = i16::try_from(module.attributes.height * 2)?;
    let environment = data.map_environment(name)?;
    let cave = matches!(environment, "CAVE" | "DUNGEON");
    let seasonal = name.starts_with("Mn") && matches!(environment, "ROUTE" | "TOWN");
    let mut session = OverworldSession::with_events_and_objects(
        map,
        module.events.clone(),
        module.objects.clone(),
        tileset,
        TilePosition::new(0, 0),
    );
    let mut groups = vec![json!({"label":"No wild encounter at this tile","methods":[]})];
    let mut indices = BTreeMap::<String, usize>::new();
    let mut layers = Vec::new();
    let wild = data.wild_encounters_for_map(name);
    let safari = data
        .safari_zone
        .as_ref()
        .filter(|zone| zone.maps.contains_key(name));
    let field = data.field_encounters.get(name);
    let mut water_methods = None;
    let mut rod_methods = None;
    let phases = if winter_water::seasonal_water_map(name) {
        vec![Phase::Open, Phase::Frozen]
    } else {
        vec![Phase::Native]
    };
    for phase in phases {
        session.map.seasonal_water = phase;
        let mut rows = Vec::new();
        for y in 0..height {
            let mut row = String::new();
            for x in 0..width {
                let tile = TilePosition::new(x, y);
                session.player.tile = tile;
                let sample =
                    sample_collision(&session.map, &session.tileset, tile).context("collision")?;
                let raw = sample_raw_collision(&session.map, &session.tileset, tile)
                    .context("raw collision")?
                    .permission;
                let terrain = describe_collision(sample.permission).terrain;
                let frozen_surface =
                    matches!(phase, Phase::Frozen) && winter_water::seasonal_raw_at(name, tile, raw);
                let ice_hole = frozen_surface
                    && sample.permission == permissions::WATER
                    && winter_water::ice_hole(name, tile, width as u16, height as u16);
                let zone = wild.and_then(|w| w.zone_at(x, y));
                let walkable = [
                    Direction::Up,
                    Direction::Down,
                    Direction::Left,
                    Direction::Right,
                ]
                .into_iter()
                .any(|dir| {
                    can_enter_tile(
                        &session.map,
                        &session.tileset,
                        tile,
                        dir,
                        PlayerTraversalState::Walk,
                    )
                });
                session.player.mode = MovementMode::Normal;
                let surface = session.current_encounter_surface_checked_with_land_encounters(
                    cave || zone.is_some(),
                )?;
                let grass = !frozen_surface
                    && surface == Some(EncounterSurface::Grass)
                    && walkable
                    && (safari.is_none() || raw == permissions::TALL_GRASS);
                session.player.mode = MovementMode::Surf;
                let water = !frozen_surface
                    && (safari.is_none() || raw == permissions::WATER)
                    && session.current_encounter_surface_checked_with_land_encounters(false)?
                        == Some(EncounterSurface::Water)
                    && (terrain == Terrain::Water || bridge::is_bridge(sample.permission));
                let habitat = match safari {
                    Some(zone) => zone.habitat_at(data, name, tile)?,
                    None => None,
                };
                // Rod casting checks the raw facing collision, unlike Surf's
                // bridge-layer resolution; don't claim fishing on elevated decks.
                let fishable = terrain == Terrain::Water
                    && (!frozen_surface || ice_hole)
                    && (safari.is_none() || habitat.is_some());
                let tree = field.is_some_and(|f| f.table(FieldEncounterKind::Headbutt).is_some())
                    && data
                        .field_moves
                        .headbutt
                        .target_collisions
                        .contains(&sample.permission);
                let rock = field.is_some_and(|f| f.table(FieldEncounterKind::RockSmash).is_some())
                    && module.objects.iter().any(|o| {
                        o.x as i16 == x
                            && o.y as i16 == y
                            && o.spritemovedata == "SPRITEMOVEDATA_SMASHABLE_ROCK"
                    });
                let key = format!(
                    "{grass}:{water}:{fishable}:{tree}:{rock}:{ice_hole}:{}:{}",
                    habitat.map_or("", |h| h.id.as_str()),
                    zone.filter(|_| grass).map_or("", |z| z.id.as_str())
                );
                let index = if let Some(&i) = indices.get(&key) {
                    i
                } else {
                    let mut methods = Vec::new();
                    if let Some(habitat) = habitat {
                        if grass {
                            methods.extend(safari_method(habitat, SafariSurface::Grass, names));
                        }
                        if water {
                            methods.extend(safari_method(habitat, SafariSurface::Water, names));
                        }
                    }
                    if grass && safari.is_none() {
                        if let Some(source) = wild {
                            let mut base = source.clone();
                            if let Some(zone) = zone {
                                base.grass_rates = Some(zone.grass_rates.clone());
                                base.grass = Some(zone.grass.clone());
                            }
                            let label = if cave {
                                "Cave floor"
                            } else if zone.is_some() {
                                "Local habitat"
                            } else {
                                "Grass"
                            };
                            methods.extend(step_methods(
                                data,
                                &base,
                                EncounterSurface::Grass,
                                label,
                                "Ordinary encounters",
                                seasonal,
                                dates,
                                names,
                            )?);
                            // A zone replaces the swarm's grass table at runtime.
                            for (id, swarm) in &source.swarm_overrides {
                                let mut active = base.clone();
                                if zone.is_none() {
                                    active.grass_rates = Some(swarm.grass_rates.clone());
                                    active.grass = Some(swarm.grass.clone());
                                }
                                methods.extend(step_methods(
                                    data,
                                    &active,
                                    EncounterSurface::Grass,
                                    label,
                                    &format!("Swarm {id} active"),
                                    false,
                                    dates,
                                    names,
                                )?);
                            }
                        }
                    }
                    if water && safari.is_none() {
                        if water_methods.is_none() {
                            let mut list = Vec::new();
                            if let Some(source) = wild {
                                list.extend(step_methods(
                                    data,
                                    source,
                                    EncounterSurface::Water,
                                    "Surf",
                                    "Ordinary encounters",
                                    false,
                                    dates,
                                    names,
                                )?);
                            }
                            water_methods = Some(list);
                        }
                        methods.extend(
                            water_methods
                                .as_ref()
                                .expect("water methods")
                                .iter()
                                .cloned(),
                        );
                    }
                    if fishable {
                        if rod_methods.is_none() {
                            rod_methods = Some(fishing_methods(data, name, names)?);
                        }
                        methods.extend(rod_methods.as_ref().expect("rod methods").iter().cloned());
                    }
                    if let Some(field) = field {
                        if tree {
                            methods.extend(field_methods(
                                field,
                                FieldEncounterKind::Headbutt,
                                names,
                            )?);
                        }
                        if rock {
                            methods.extend(field_methods(
                                field,
                                FieldEncounterKind::RockSmash,
                                names,
                            )?);
                        }
                    }
                    let i = if methods
                        .iter()
                        .all(|m| m["entries"].as_array().is_none_or(Vec::is_empty))
                    {
                        0
                    } else {
                        let i = groups.len();
                        ensure!(i <= 255, "too many distinct habitats in {name}");
                        let label = if ice_hole {
                            "Ice fishing hole".to_owned()
                        } else if let Some(habitat) = habitat {
                            habitat.id.replace('_', " ")
                        } else if water && !fishable {
                            "Water beneath bridge".to_owned()
                        } else if water || fishable {
                            "Water".to_owned()
                        } else if cave && grass {
                            "Cave floor".to_owned()
                        } else if grass {
                            zone.map_or_else(
                                || "Grass".to_owned(),
                                |z| z.id.trim_start_matches("MN_HABITAT_").replace('_', " "),
                            )
                        } else if tree {
                            "Headbutt tree".to_owned()
                        } else {
                            "Smashable rock".to_owned()
                        };
                        groups.push(json!({"label":label,"methods":methods}));
                        i
                    };
                    indices.insert(key, i);
                    i
                };
                write!(row, "{index:02x}")?;
            }
            rows.push(row);
        }
        layers.push(rows);
    }
    let snow_rows = if layers.len() == 2 {
        layers.pop()
    } else {
        None
    };
    Ok(
        json!({"width":width,"height":height,"rows":layers.pop().context("warm habitat rows")?,
        "snowRows":snow_rows,"groups":groups}),
    )
}

pub(super) fn export(
    data: &GameDataSet,
    manifest: &Value,
    names: &BTreeMap<String, String>,
    out: &Path,
) -> Result<()> {
    let capture = &manifest["capture"];
    let dates = [
        (
            "green".into(),
            serde_json::from_value::<GameDate>(capture["terrainDates"]["green"].clone())?,
        ),
        (
            "snow".into(),
            serde_json::from_value::<GameDate>(capture["terrainDates"]["snow"].clone())?,
        ),
    ];
    let mut rooms = BTreeMap::new();
    for view in manifest["maps"].as_array().context("guide maps")? {
        for part in view["sections"].as_array().context("guide sections")? {
            let name = part["map"].as_str().context("runtime room")?;
            rooms.insert(
                name.to_owned(),
                room(data, name, &dates, names).with_context(|| format!("habitats for {name}"))?,
            );
        }
    }
    fs::write(
        out.join("encounters.json"),
        serde_json::to_vec(&json!({
            "schema":1,"source":capture["source"],"packSha256":capture["packSha256"],
            "contentSha256":capture["contentSha256"],"catalogSha256":capture["catalogSha256"],
            "version":capture["hostedVersion"],"edition":capture["hostedEdition"],
            "rooms":rooms,
        }))?,
    )?;
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires MN_BADGE_TRAILS_PACK"]
fn mansion_clickable_ghost_habitats() -> Result<()> {
    use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
    use crystal_runtime::CrystalRuntime;
    let path=std::path::PathBuf::from(std::env::var("MN_BADGE_TRAILS_PACK")?);
    let root=AssetRoot::new(path.parent().context("pack parent")?);
    let runtime=CrystalRuntime::from_loaded_compiled_pack(
        &root,read_loaded_verified_compiled_game_pack(&path)?,
    )?;
    let data=runtime.data();
    let dates=[
        ("green".to_owned(),GameDate{year:2026,month:7,day:2}),
        ("snow".to_owned(),GameDate{year:2026,month:12,day:2}),
    ];
    for (name,(x,y)) in [
        ("MnDuluthManorHall",(4usize,12usize)),
        ("MnDuluthManorGallery",(4,12)),
        ("MnDuluthManorAttic",(4,10)),
    ] {
        let result=room(data,name,&dates,&BTreeMap::new())?;
        ensure!(result["width"]==26 && result["height"]==20, "native Guide habitat grid");
        let rows=result["rows"].as_array().context("clickable rows")?;
        ensure!(rows.len()==20 && rows.iter().all(|row|row.as_str().is_some_and(|s|s.len()==52)));
        let group_at=|x:usize,y:usize| -> Result<usize>{
            Ok(usize::from_str_radix(&rows[y].as_str().context("row")?[x*2..x*2+2],16)?)
        };
        ensure!(group_at(12,18)?==0,"safe main corridor must have no encounters");
        let index=group_at(x,y)?;
        ensure!(index>0, "actual walkable haunted tile must be clickable");
        let group=&result["groups"][index];
        let methods=group["methods"].as_array().context("methods")?;
        let mut times=std::collections::BTreeSet::new();
        for method in methods {
            times.insert(method["time"].as_str().context("time")?);
            ensure!(method["chance"].as_u64().is_some_and(|n|n>0));
            let entries=method["entries"].as_array().context("entries")?;
            ensure!(entries.iter().map(|e|e["weight"].as_u64().unwrap_or(0)).sum::<u64>()==100);
            for e in entries {
                let mon=&data.pokemon[e["species"].as_str().context("species")?];
                ensure!(mon.type1=="GHOST"||mon.type2=="GHOST");
            }
        }
        ensure!(times==std::collections::BTreeSet::from(["morning","day","night"]));
        println!("{name} clickable ({x},{y}), {}, {} methods",group["label"],methods.len());
    }
    Ok(())
}

#[cfg(test)]
mod winter_basin_guide_tests {
    use super::*;
    /// Same installed map, rod group, clock and 256 slots as the field cast.
    /// Superior has a single open-water layer; inland snow only exposes holes.
    #[test]
    #[ignore = "requires MN_BADGE_TRAILS_PACK"]
    fn superior_and_inland_rod_guide_use_exact_weather_tiles_and_tables() -> Result<()> {
        use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
        use crystal_runtime::CrystalRuntime;
        let path=std::path::PathBuf::from(std::env::var("MN_BADGE_TRAILS_PACK")?);
        let root=AssetRoot::new(path.parent().context("pack dir")?);
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,read_loaded_verified_compiled_game_pack(&path)?)?;
        let data=runtime.data();
        let dates=[("green".to_owned(),GameDate::new(2026,7,1)),("snow".to_owned(),GameDate::new(2026,1,3))];
        let names=BTreeMap::new();
        let group_at=|v:&Value,layer:&str,(x,y):(usize,usize)| -> Result<Value> {
            let row=v[layer][y].as_str().context("native encoded habitat row")?;
            let i=usize::from_str_radix(&row[x*2..x*2+2],16)?;
            Ok(v["groups"][i].clone())
        };
        let assert_rods=|g:&Value, fish_group:&str| -> Result<()> {
            let table=&data.fishing.groups[fish_group];
            let methods=g["methods"].as_array().context("native methods")?;
            let ordinary=methods.iter().filter(|m|m["condition"]=="Ordinary fishing").collect::<Vec<_>>();
            ensure!(ordinary.len()==9,"{fish_group}: 3 rods x 3 clocks");
            for rod in FISHING_RODS {
                let label=match *rod {"OLD_ROD"=>"Old Rod","GOOD_ROD"=>"Good Rod",_=>"Super Rod"};
                for (clock,_) in TIMES {
                    let method=ordinary.iter().find(|m|m["method"]==label&&m["time"]==clock.as_key()).context("exact clock/rod")?;
                    assert_eq!(method["chance"],table.bite_threshold);
                    assert_eq!(method["chanceOutOf"],256);
                    assert_eq!(method["weightOutOf"],256);
                    let mut entries=Entries::new();
                    for roll in 0..=255 {
                        let slot=resolve_fishing_slot(&data.fishing,fish_group,rod,clock,roll)?;
                        count(&mut entries,&slot.species,slot.level,slot.level);
                    }
                    assert_eq!(method["entries"],json!(entries_json(entries,&names)),"{fish_group}: exact native slot weights and levels {label} {}",clock.as_key());
                }
            }
            Ok(())
        };
        for (map,fish_group,shore,water,deep) in [
            ("MnR10C00R00","FISHGROUP_MN_ECO_MNR10C00R00",(42,33),(42,34),(52,38)),
            ("MnR10C01R00","FISHGROUP_MN_ECO_MNR10C01R00",(9,29),(9,30),(30,38)),
        ] {
            assert_eq!(data.map_fishing_group(map)?,Some(fish_group));
            let v=room(data,map,&dates,&names)?;
            assert!(v["snowRows"].is_null(),"open Superior must use the same rows in both climates");
            for tile in [water,deep] {
                let group=group_at(&v,"rows",tile)?;
                assert_eq!(group["label"],"Water");
                assert_rods(&group,fish_group)?;
            }
            let dry=group_at(&v,"rows",shore)?;
            assert!(!dry["methods"].as_array().unwrap().iter().any(|m|m["condition"]=="Ordinary fishing"));
        }
        let map="MnLeechLake"; let fish_group="FISHGROUP_MN_SHORE";
        assert_eq!(data.map_fishing_group(map)?,Some(fish_group));
        let v=room(data,map,&dates,&names)?;
        let hole=(35,23);let solid=(35,24);
        for tile in [hole,solid] {
            let group=group_at(&v,"rows",tile)?;
            assert_eq!(group["label"],"Water");assert_rods(&group,fish_group)?;
        }
        let frozen_hole=group_at(&v,"snowRows",hole)?;
        assert_eq!(frozen_hole["label"],"Ice fishing hole");assert_rods(&frozen_hole,fish_group)?;
        let frozen_solid=group_at(&v,"snowRows",solid)?;
        assert_eq!(frozen_solid["label"],"No wild encounter at this tile");
        assert!(frozen_solid["methods"].as_array().unwrap().is_empty());
        Ok(())
    }

    #[test]
    #[ignore = "requires MN_BADGE_TRAILS_PACK"]
    fn town_and_mixed_basin_habitats_match_native_water() -> Result<()> {
        use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack};
        use crystal_runtime::CrystalRuntime;
        let path=std::path::PathBuf::from(std::env::var("MN_BADGE_TRAILS_PACK")?);
        let root=AssetRoot::new(path.parent().context("pack dir")?);
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,read_loaded_verified_compiled_game_pack(&path)?)?;
        let dates=[("green".to_owned(),GameDate::new(2026,7,1)),("snow".to_owned(),GameDate::new(2026,1,3))];
        let names=BTreeMap::new();
        let label=|value:&Value, layer:&str, (x,y):(usize,usize)| -> Result<String> {
            let row=value[layer][y].as_str().context("native encoded habitat row")?;
            let index=usize::from_str_radix(&row[x*2..x*2+2],16)?;
            Ok(value["groups"][index]["label"].as_str().context("group label")?.to_owned())
        };
        for (name,hole,solid,flow) in [
            ("MnBrainerd",(40,15),(50,10),None),
            ("MnR09C00R00",(54,24),(55,28),Some((25,25))),
            ("MnR09C01R00",(7,32),(2,30),None),
            ("MnR09C01R00",(54,7),(52,4),None),
            ("MnR09C01R00",(59,31),(58,29),None),
            ("MnR09C01R01",(15,19),(15,16),None),
            ("MnR09C00R00",(15,11),(17,9),Some((25,25))),
            ("MnR14C00R00",(17,12),(9,9),Some((44,8))),
            ("MnR14C00R00",(32,5),(31,3),Some((44,8))),
            ("MnR14C01R00",(24,21),(23,19),None),
            ("MnR14C01R01",(18,5),(17,3),None),
            ("MnR14C01R01",(22,3),(23,4),None),
        ] {
            let value=room(runtime.data(),name,&dates,&names)?;
            for tile in [hole,solid] { assert_eq!(label(&value,"rows",tile)?,"Water"); }
            assert_eq!(label(&value,"snowRows",hole)?,"Ice fishing hole");
            assert_eq!(label(&value,"snowRows",solid)?,"No wild encounter at this tile");
            if let Some(tile)=flow {
                assert_eq!(label(&value,"rows",tile)?,"Water");
                assert_eq!(label(&value,"snowRows",tile)?,"Water");
            }
            eprintln!("{name}: real native Guide summer water, ice fishing hole, solid ice, retained creek/river");
        }
        let park=room(runtime.data(),"MnR04C00R00",&dates,&names)?;
        for p in [(27,9),(27,23)] {
            assert_eq!(label(&park,"snowRows",p)?,"No wild encounter at this tile");
        }
        for p in [(26,10),(31,11)] {
            assert_eq!(label(&park,"snowRows",p)?,"Ice fishing hole");
        }
        Ok(())
    }
}
