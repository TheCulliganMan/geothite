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
}