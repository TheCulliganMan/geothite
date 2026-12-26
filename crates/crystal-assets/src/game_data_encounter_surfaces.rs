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

/// A favorable forecast moves one of the middle grass slots up to the second
/// most common slot. Never alter the species pool, its levels, the rare tail,
/// the water table, the encounter roll, or the number of random draws.
pub(crate) fn seasonal(
    data: &WildEncounterData,
    map: &str,
    time: &crystal_core::systems::time::TimeState,
    species: &std::collections::BTreeMap<String,crystal_core::models::pokemon::PokemonSpecies>,
) -> Option<WildEncounterData> {
    use crystal_core::northstar::weather::Sky;
    use crystal_core::world::encounters::TimeOfDay;
    let types = Sky::at(time,map).active_types();
    let slots=data.grass.as_ref()?.slots(time.time_of_day);
    let active=|index:usize| slots.get(index)
        .and_then(|s|species.get(&s.species))
        .is_some_and(|p| types.contains(&p.type1.as_str()) || types.contains(&p.type2.as_str()));
    if slots.len()<5 || active(1) {return None;}
    let source=(2..5).find(|&i|active(i))?;
    let mut adjusted=data.clone();
    let grass=adjusted.grass.as_mut()?;
    let table=match time.time_of_day {
        TimeOfDay::Morning=>&mut grass.morning,
        TimeOfDay::Day=>&mut grass.day,
        TimeOfDay::Night=>&mut grass.night,
    };
    table.swap(1,source);
    Some(adjusted)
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
