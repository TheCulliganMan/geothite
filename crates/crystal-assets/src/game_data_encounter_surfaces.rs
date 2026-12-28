//! Keep optional land and water tables independent at the native boundary.
use crystal_core::world::encounters::{EncounterSurface, WildEncounterData};

/// An absent component with no positive rate behaves like a map with no wilds.
/// Passing `None` lets the native chooser retain its zero-rate RNG behavior.
/// Inconsistent positive rates remain visible to ordinary validation/preflight.
pub(crate) fn for_surface(
    data: Option<&WildEncounterData>,
    surface: Option<EncounterSurface>,
) -> Option<&WildEncounterData> {
    let data = data?;
    let absent = match surface {
        Some(EncounterSurface::Water) => {
            data.water.is_none() && data.water_rate.is_none_or(|rate| rate == 0)
        }
        Some(EncounterSurface::Grass | EncounterSurface::Rock) => {
            data.grass.is_none()
                && data
                    .grass_rates
                    .as_ref()
                    .is_none_or(|rates| rates.values().all(|rate| *rate == 0))
        }
        None => false,
    };
    (!absent).then_some(data)
}

// The weather projection is shared by native steps and the public Guide.
// Do not change water/rod tables, local positive rates or RNG slot count.
#[path = "northstar_seasonal_ecology.rs"]
mod northstar_seasonal_ecology;
// A single authenticated late Route 17 table. The other two Route 17
// sections keep their common Pitchwick, and this section still has it at
// dawn and on snowy days. Pathfang originally had seven northern Headbutt
// origins but no walking encounter; the route's open pine trail is a natural
// place for this path-scouting, middle-stage canine, just before its Lv36
// evolution. Match the entire native day preimage, permitting only the
// existing forecast's slot reordering.
const ROUTE17_TRAIL: &str = "MnR17C00R02";
const ROUTE17_DAY: [(&str,u8);7] = [
    ("OWLETCH",34),("PITCHWICK",35),("FLURRIT",36),("BITTERRY",37),
    ("SNOWPIP",38),("SKIMNYMPH",39),("HARESKIFT",40),
];
fn route17_day_preimage(table:&[crystal_core::world::encounters::WildEncounter]) -> bool {
    table.len()==ROUTE17_DAY.len() && ROUTE17_DAY.iter().all(|&(id,level)|
        table.iter().any(|slot| slot.species==id && slot.level==level))
}

/// A saved ordinary wild fight may outlive this particular green forecast.
/// Accept only the actual authored summer-day replacement, not arbitrary
/// species, levels, locations or other seasonal candidates.
pub(crate) fn route17_pathfang_origin(
    source:Option<&WildEncounterData>,map:&str,species:&str,level:u8,
) -> bool {
    map==ROUTE17_TRAIL && species=="PATHFANG" && level==35 &&
        source.is_some_and(|data|data.map_name==ROUTE17_TRAIL &&
            data.grass.as_ref().is_some_and(|table|route17_day_preimage(&table.day)))
}

pub(crate) fn seasonal(
    data: &WildEncounterData,
    map: &str,
    time: &crystal_core::systems::time::TimeState,
    species: &std::collections::BTreeMap<String,crystal_core::models::pokemon::PokemonSpecies>,
) -> Option<WildEncounterData> {
    use crystal_core::northstar::{weather::Sky,winter_water::snow_cover};
    use crystal_core::world::encounters::TimeOfDay;
    let sky=Sky::at(time,map);
    let mut adjusted=data.clone();
    let grass=adjusted.grass.as_mut()?;
    let table=match time.time_of_day {
        TimeOfDay::Morning=>&mut grass.morning,
        TimeOfDay::Day=>&mut grass.day,
        TimeOfDay::Night=>&mut grass.night,
    };
    let snow=snow_cover(time);
    let mut changed=northstar_seasonal_ecology::curate(table,map,sky.region,time.time_of_day,snow,species);
    // Snow selects the actual winter ecology, not merely a swap among
    // green-season residents. A clear-season sky may still favor a local
    // resident, but cannot undo the curated rarity of caddis larvae.
    if !snow && table.len()>=5 {
        let types=sky.active_types();
        let active=|i:usize| table.get(i).filter(|s|s.species!="TESSLARV")
            .and_then(|s|species.get(&s.species))
            .is_some_and(|p|types.contains(&p.type1.as_str())||types.contains(&p.type2.as_str()));
        if !active(1) && let Some(source)=(2..5).find(|&i|active(i)) {
            table.swap(1,source);
            changed=true;
        }
    }
    // Apply after the existing active-type forecast swap: preserve the
    // original weighted slot even on dates whose weather moved Pitchwick
    // out of its usual 30% position. Green day is the only affected phase.
    if !snow && map==ROUTE17_TRAIL && time.time_of_day==TimeOfDay::Day
        && species.contains_key("PATHFANG") && route17_day_preimage(table)
    {
        if let Some(slot)=table.iter_mut().find(|slot|slot.species=="PITCHWICK" && slot.level==35) {
            slot.species="PATHFANG".into();
            changed=true;
        }
    }
    changed.then_some(adjusted)
}

impl crate::GameDataSet {
    /// Resolve a read-only habitat preview through the same weather and starter
    /// policies used by an ordinary step encounter. The supplied source can be
    /// a map table, its local zone, or an explicitly selected swarm; the caller
    /// labels that scenario. No RNG or player save is changed.
    pub fn guide_encounter_snapshot(
        &self,
        state: &crystal_core::state::GameState,
        source: &WildEncounterData,
        surface: EncounterSurface,
        moving_weather: bool,
    ) -> Option<WildEncounterData> {
        let source = for_surface(Some(source), Some(surface))?;
        let adjusted = moving_weather.then(|| seasonal(
            source, &source.map_name, &state.time, &self.pokemon,
        )).flatten();
        self.playable_habitat(state, adjusted.as_ref().or(Some(source)), Some(surface))
            .map(std::borrow::Cow::into_owned)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crystal_core::world::encounters::{
        EncounterSurface, WildEncounterData, WildEncounterTable,
    };

    use super::for_surface;

    #[test]
    fn surf_only_cave_keeps_water_and_has_no_land_transaction() {
        let mut data = WildEncounterData {
            water: Some(WildEncounterTable::default()),
            water_rate: Some(5),
            ..Default::default()
        };
        assert_eq!(
            for_surface(Some(&data), Some(EncounterSurface::Water)),
            Some(&data)
        );
        for surface in [EncounterSurface::Grass, EncounterSurface::Rock] {
            assert!(for_surface(Some(&data), Some(surface)).is_none());
        }
        data.grass_rates = Some(BTreeMap::from([("day".into(), 0)]));
        assert!(for_surface(Some(&data), Some(EncounterSurface::Grass)).is_none());
    }

    #[test]
    fn land_only_cave_keeps_its_table_and_has_no_water_transaction() {
        let mut data = WildEncounterData {
            grass: Some(WildEncounterTable::default()),
            grass_rates: Some(BTreeMap::from([("day".into(), 10)])),
            ..Default::default()
        };
        assert_eq!(
            for_surface(Some(&data), Some(EncounterSurface::Grass)),
            Some(&data)
        );
        assert!(for_surface(Some(&data), Some(EncounterSurface::Water)).is_none());
        data.water_rate = Some(0);
        assert!(for_surface(Some(&data), Some(EncounterSurface::Water)).is_none());
    }

    #[test]
    fn missing_tables_with_positive_rates_still_reach_strict_validation() {
        let data = WildEncounterData {
            water_rate: Some(5),
            grass_rates: Some(BTreeMap::from([("day".into(), 0), ("night".into(), 10)])),
            ..Default::default()
        };
        assert_eq!(
            for_surface(Some(&data), Some(EncounterSurface::Grass)),
            Some(&data)
        );
        assert_eq!(
            for_surface(Some(&data), Some(EncounterSurface::Water)),
            Some(&data)
        );
    }

    #[test]
    fn no_data_or_nonencounter_surface_keeps_existing_semantics() {
        let data = WildEncounterData::default();
        assert!(for_surface(None, Some(EncounterSurface::Grass)).is_none());
        assert_eq!(for_surface(Some(&data), None), Some(&data));
    }
}

#[cfg(test)]
mod regional_ecology_pack_tests {
    use super::*;
    use crystal_core::{state::GameState,systems::time::GameDate,world::encounters::TimeOfDay};

    #[test]
    #[ignore = "requires the exact external Northstar candidate pack"]
    fn weather_projects_all_outdoor_tables_without_changing_native_rates() -> anyhow::Result<()> {
        let path=std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").expect("native pack path");
        let pack=crate::read_verified_compiled_game_pack(path)?;
        let data=pack.data();
        let members=data.authored_regional_dex_numbers()?;
        assert_eq!(members.len(),225);
        let (mut outdoor,mut winter_replaced,mut summer_tesslarv)=(0,0,0);
        let mut before_tesslarv=0;
        for (map,source) in &data.wild_encounters {
            if !map.starts_with("Mn") || !matches!(data.runtime_map_metadata_for_name(map)?.environment.as_str(),"ROUTE"|"TOWN") {continue;}
            let mut habitats=vec![source.clone()];
            for zone in &source.zones {
                let mut z=source.clone(); z.grass=Some(zone.grass.clone());
                z.grass_rates=Some(zone.grass_rates.clone()); z.zones.clear(); habitats.push(z);
            }
            for habitat in &habitats {
                let Some(grass)=&habitat.grass else {continue};
                for (time,hour) in [(TimeOfDay::Morning,7),(TimeOfDay::Day,12),(TimeOfDay::Night,22)] {
                    let slots=grass.slots(time);
                    if slots.len()!=7 {continue;}
                    outdoor+=1;
                    before_tesslarv+=slots.iter().filter(|s|s.species=="TESSLARV").count();
                    for (date,winter) in [(GameDate::new(2026,7,1),false),(GameDate::new(2026,1,3),true)] {
                        let mut state=GameState::default();state.time.update_server_datetime(date,hour,0,0);
                        assert_eq!(state.time.time_of_day,time);
                        assert_eq!(crystal_core::northstar::winter_water::snow_cover(&state.time),winter);
                        let adjusted=seasonal(habitat,map,&state.time,&data.pokemon);
                        let adjusted=adjusted.as_ref().unwrap_or(habitat);
                        assert_eq!(adjusted.water,habitat.water);
                        assert_eq!(adjusted.water_rate,habitat.water_rate);
                        assert_eq!(adjusted.grass_rates,habitat.grass_rates);
                        let next=adjusted.grass.as_ref().unwrap().slots(time);
                        assert_eq!(next.len(),slots.len());
                        let levels=|list:&[crystal_core::world::encounters::WildEncounter]| {
                            let mut v=list.iter().map(|s|s.level).collect::<Vec<_>>();v.sort_unstable();v
                        };
                        assert_eq!(levels(next),levels(slots));
                        assert!(next.iter().all(|s|members.contains_key(&s.species)),"unlisted encounter {map}");
                        if winter {
                            assert!(!next.iter().any(|s|s.species=="TESSLARV"),"caddis on snowy ground {map}");
                            winter_replaced+=slots.iter().zip(next).filter(|(a,b)|a.species!=b.species).count();
                        } else {summer_tesslarv+=next.iter().filter(|s|s.species=="TESSLARV").count();
                            assert!(!next[..3].iter().any(|s|s.species=="TESSLARV"),"common caddis on {map}");
                        }
                    }
                }
            }
        }
        assert!(outdoor>=200);
        assert!(winter_replaced>=100);
        assert!(summer_tesslarv>0&&summer_tesslarv<before_tesslarv/2);
        Ok(())
    }

    #[test]
    #[ignore = "requires exact external Northstar candidate; Route 17 native and Guide slot parity"]
    fn route17_green_day_pathfang_preserves_weight_weather_and_native_capture_origins() -> anyhow::Result<()> {
        use crystal_core::{
            northstar::{weather::Sky,winter_water::snow_cover},
            world::encounters::select_wild_encounter,
        };
        use anyhow::Context;
        let path=std::env::var_os("CRYSTAL_CINEMATIC_STORY_PACK").context("native pack path")?;
        let pack=crate::read_verified_compiled_game_pack(path)?;
        let mut data=pack.data().clone();
        let mut files=pack.runtime_files().clone();
        data.materialize_late_routes(&mut files)?;
        data.normalize_northstar_species();
        data.materialize_quality_creature_progression()?;
        data.materialize_local_habitat_variety()?;
        let source=&data.wild_encounters[ROUTE17_TRAIL];
        let original=source.grass.as_ref().context("Route 17 grass")?;
        assert!(route17_day_preimage(&original.day));
        assert!(source.zones.is_empty(),"reviewed change affects only the single base grass area");
        assert!(original.morning.iter().any(|e|e.species=="PITCHWICK" && e.level==35));
        let p=&data.pokemon["PATHFANG"];
        assert_eq!((p.type1.as_str(),p.type2.as_str()),("GROUND","FAIRY"));
        assert!(data.evolutions.0["TRAILPUP"].iter().any(|e|e.level==Some(18)));
        assert!(data.evolutions.0["PATHFANG"].iter().any(|e|e.level==Some(36)));
        let lessons=data.learnsets.get("PATHFANG").context("actual Pathfang learnset")?;
        assert!(lessons.iter().any(|e|(e.0,e.1.as_str())==(21,"DIG")));
        assert!(lessons.iter().any(|e|(e.0,e.1.as_str())==(35,"PLAY_ROUGH")));
        assert!(data.create_pokemon("PATHFANG",35,crystal_core::models::Dv::default())?
            .moves.iter().any(|m|m.name=="PLAY_ROUGH"));
        assert_eq!(data.authored_regional_dex_numbers()?.len(),225);
        let mut saw_clear_day=false;
        for (date,winter) in [(GameDate::new(2026,7,1),false),(GameDate::new(2026,7,2),false),
            (GameDate::new(2026,7,3),false),(GameDate::new(2026,1,3),true)] {
            for (period,hour) in [(TimeOfDay::Morning,7),(TimeOfDay::Day,12),(TimeOfDay::Night,22)] {
                let mut state=GameState::reset_wram_for_new_game();
                state.time.update_server_datetime(date,hour,0,0);
                assert_eq!(snow_cover(&state.time),winter);
                assert_eq!(state.time.time_of_day,period);
                // Reconstruct the previous weather projection with the
                // original curator and active-type swap, before applying the
                // one new terminal identity. Compare every real weighted
                // percentile through the exact native selector and Guide.
                let mut baseline=source.clone();
                let table=match period {
                    TimeOfDay::Morning=>&mut baseline.grass.as_mut().unwrap().morning,
                    TimeOfDay::Day=>&mut baseline.grass.as_mut().unwrap().day,
                    TimeOfDay::Night=>&mut baseline.grass.as_mut().unwrap().night,
                };
                let sky=Sky::at(&state.time,ROUTE17_TRAIL);
                northstar_seasonal_ecology::curate(table,ROUTE17_TRAIL,sky.region,period,winter,&data.pokemon);
                if !winter {
                    let types=sky.active_types();
                    let active=|i:usize|table.get(i).filter(|s|s.species!="TESSLARV")
                        .and_then(|s|data.pokemon.get(&s.species)).is_some_and(|p|
                            types.contains(&p.type1.as_str())||types.contains(&p.type2.as_str()));
                    if !active(1) && let Some(i)=(2..5).find(|&i|active(i)) {table.swap(1,i);}
                }
                let prior=data.guide_encounter_snapshot(&state,&baseline,EncounterSurface::Grass,false)
                    .context("previous forecast and native habitat policy")?;
                let actual=data.guide_encounter_snapshot(&state,source,EncounterSurface::Grass,true)
                    .context("current real Guide walking habitat")?;
                assert_eq!(actual.grass_rates,prior.grass_rates);
                assert_eq!(actual.water,prior.water);
                assert_eq!(actual.water_rate,prior.water_rate);
                let apply=!winter && period==TimeOfDay::Day;
                let (mut old_resin,mut new_resin,mut new_canine)=(0,0,0);
                for roll in 1..=100 {
                    let a=select_wild_encounter(&prior,&data.encounter_slot_tables,EncounterSurface::Grass,period,roll,0)?
                        .context("old weighted slot")?;
                    let b=select_wild_encounter(&actual,&data.encounter_slot_tables,EncounterSurface::Grass,period,roll,0)?
                        .context("actual weighted slot")?;
                    let replacement=apply && a.encounter.species=="PITCHWICK" && a.level==35;
                    assert_eq!(b.slot,a.slot);
                    assert_eq!(b.level,a.level);
                    assert_eq!(b.encounter.species.as_str(),if replacement {"PATHFANG"}else{a.encounter.species.as_str()});
                    if a.encounter.species=="PITCHWICK" {old_resin+=1;}
                    if b.encounter.species=="PITCHWICK" {new_resin+=1;}
                    if b.encounter.species=="PATHFANG" {new_canine+=1;}
                }
                if apply {
                    assert_eq!(new_canine,old_resin);
                    assert_eq!(new_resin,0);
                    if date==GameDate::new(2026,7,1) {
                        assert_eq!(new_canine,30,"reviewed green day native table's exact 30% slot");
                        saw_clear_day=true;
                    }
                } else {
                    assert_eq!(new_canine,0);assert_eq!(new_resin,old_resin);
                }
            }
        }
        assert!(saw_clear_day);
        assert!(data.saved_wild_encounter_exists(ROUTE17_TRAIL,"PITCHWICK",35));
        assert!(data.saved_wild_encounter_exists(ROUTE17_TRAIL,"PATHFANG",35));
        assert!(route17_pathfang_origin(Some(source),ROUTE17_TRAIL,"PATHFANG",35));
        for (map,id,level) in [(ROUTE17_TRAIL,"PATHFANG",34),(ROUTE17_TRAIL,"PATHFANG",36),
            ("MnR17C00R01","PATHFANG",35),(ROUTE17_TRAIL,"WAYWOLF",35)] {
            assert!(!route17_pathfang_origin(Some(source),map,id,level));
        }
        let mut altered=source.clone();
        altered.grass.as_mut().unwrap().day[0].level=99;
        assert!(!route17_pathfang_origin(Some(&altered),ROUTE17_TRAIL,"PATHFANG",35),
            "save validator must not authorize unrelated or changed source tables");
        Ok(())
    }
}
