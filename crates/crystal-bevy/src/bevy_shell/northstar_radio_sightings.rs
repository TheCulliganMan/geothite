//! Lake Report highlights regular grass encounters on the air. Use the
//! named road's first outdoor map, even when tuning in from a cave or a
//! later stretch of the same road without grass.
use std::collections::BTreeSet;

use crystal_core::world::encounters::{TimeOfDay, WildEncounterData};

use super::RuntimeShellSnapshot;

// Towns, their interiors and nearby branches share a local correspondent.
// Numbered roads take precedence over these listening areas.
pub(in crate::bevy_shell) fn local_road(map: &str) -> Option<u8> {
    if let Some(number) = map
        .strip_prefix("MnR")
        .and_then(|suffix| suffix.get(..2))
        .and_then(|digits| digits.parse::<u8>().ok())
    {
        return (1..=20).contains(&number).then_some(number);
    }
    let places = [
        ("MnWinona", 1),
        ("MnDriftless", 1),
        ("MnRochester", 2),
        ("MnMankato", 3),
        ("MnRiverValley", 3),
        ("MnMinneapolis", 4),
        ("MnStPaulFair", 5),
        ("MnStPaul", 4),
        ("MnStateFair", 5),
        ("MnFair", 5),
        ("MnStCloud", 6),
        ("MnPineCountry", 6),
        ("MnBrainerd", 7),
        ("MnLeechLake", 8),
        ("MnIronRange", 9),
        ("MnGrandRapids", 10),
        ("MnDuluth", 11),
        ("MnMothlight", 11),
        ("MnNorthShore", 11),
        ("MnSplitRock", 11),
        ("MnGrandMarais", 12),
        ("MnEly", 13),
        ("MnLeague", 13),
        ("MnBemidji", 14),
        ("MnLakeItasca", 14),
        ("MnStaples", 15),
        ("MnDetroitLakes", 15),
        ("MnMoorhead", 16),
        ("MnFormerShores", 16),
        ("MnInternationalFalls", 17),
        ("MnMilleLacs", 18),
        ("MnBoundary", 20),
    ];
    places
        .into_iter()
        .find_map(|(prefix, road)| map.starts_with(prefix).then_some(road))
}

pub(super) fn report(s: &RuntimeShellSnapshot) -> Option<String> {
    let road = local_road(&s.overworld.map_name)?;
    let wild = s.encounters.wild.get(&format!("MnR{road:02}C00R00"))?;
    let flags = &s.progression.active_engine_flags;
    if wild
        .swarm_overrides
        .values()
        .any(|entry| flags.contains(&entry.engine_flag))
    {
        return None;
    }
    let caught = flags
        .contains("ENGINE_POKEDEX")
        .then_some(&s.progression.pokedex_caught_species);
    let access = super::super::regional_dex_areas::starter_habitats(s);
    sighting(
        road,
        wild,
        s.progression.time.time_of_day,
        caught,
        |species| {
            !access.locked(species)
                && s.pokemon
                    .iter()
                    .any(|p| p.species_id == species && p.minnesota_dex_number.is_some())
        },
    )
}

fn sighting(
    road: u8,
    wild: &WildEncounterData,
    time: TimeOfDay,
    caught: Option<&BTreeSet<String>>,
    regional: impl Fn(&str) -> bool,
) -> Option<String> {
    if *wild.grass_rates.as_ref()?.get(time.as_key())? == 0 {
        return None;
    }
    let owned = |name: &str| caught.is_some_and(|dex| dex.contains(name));
    let pick = wild
        .grass
        .as_ref()?
        .slots(time)
        .iter()
        .filter(|slot| {
            let name = &slot.species;
            (1..=16).contains(&name.len())
                && name.bytes().all(|ch| ch.is_ascii_uppercase())
                && regional(name)
        })
        .min_by_key(|slot| owned(&slot.species))?;
    let shift = match time {
        TimeOfDay::Morning => "MORNING",
        TimeOfDay::Day => "DAY",
        TimeOfDay::Night => "NIGHT",
    };
    let note = match caught {
        None => "KEEP AN EYE OUT!",
        Some(_) if owned(&pick.species) => "IN YOUR DEX ALREADY.",
        Some(_) => "STILL TO CATCH!",
    };
    Some(format!(
        "ROUTE {road}, {shift}. {} LV.{} IN THE GRASS. {note}",
        pick.species, pick.level
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crystal_core::world::encounters::{WildEncounter, WildEncounterTable};

    use super::*;
    use crate::bevy_shell::northstar_lcd::Screen;

    #[test]
    fn local_road_includes_interiors_and_route_extensions() {
        assert_eq!(local_road("MnWinonaStation"), Some(1));
        assert_eq!(local_road("MnRochesterGym"), Some(2));
        assert_eq!(local_road("MnStPaulFairQuizPavilion"), Some(5));
        assert_eq!(local_road("MnR09Cave1F"), Some(9));
        assert_eq!(local_road("MnR20C01R01"), Some(20));
        assert_eq!(local_road("MnR00"), None);
        assert_eq!(local_road("MnUnlisted"), None);
    }

    fn table() -> WildEncounterData {
        let slot = |name: &str| WildEncounter {
            level: 2,
            species: name.into(),
        };
        WildEncounterData {
            grass_rates: Some(BTreeMap::from([
                ("morning".into(), 0),
                ("day".into(), 10),
                ("night".into(), 10),
            ])),
            grass: Some(WildEncounterTable {
                morning: vec![slot("PODLET")],
                day: vec![slot("NIBBIN"), slot("PODLET")],
                night: vec![slot("DEWDANT")],
            }),
            ..WildEncounterData::default()
        }
    }

    #[test]
    fn sightings_match_time_and_prioritize_missing_regional_catches() {
        let wild = table();
        let caught = BTreeSet::from(["NIBBIN".to_owned()]);
        let preview = |time| sighting(1, &wild, time, Some(&caught), |_| true);
        assert!(preview(TimeOfDay::Morning).is_none(), "zero rate");
        assert!(
            preview(TimeOfDay::Day)
                .expect("day report")
                .contains("PODLET")
        );
        assert!(
            preview(TimeOfDay::Night)
                .expect("night report")
                .contains("DEWDANT")
        );
        let local = sighting(1, &wild, TimeOfDay::Day, Some(&caught), |s| s == "NIBBIN")
            .expect("one regional species");
        assert!(local.contains("NIBBIN") && local.contains("ALREADY"));
        assert!(sighting(1, &wild, TimeOfDay::Day, None, |_| false).is_none());
    }

    #[test]
    fn longest_sighting_fits_the_lcd_with_or_without_a_dex() {
        let mut wild = table();
        let name = "A".repeat(16);
        wild.grass_rates
            .as_mut()
            .expect("rates")
            .insert("morning".into(), 10);
        wild.grass.as_mut().expect("table").morning = vec![WildEncounter {
            level: 100,
            species: name.clone(),
        }];
        let owned = BTreeSet::from([name]);
        for dex in [None, Some(&BTreeSet::new()), Some(&owned)] {
            let text = sighting(20, &wild, TimeOfDay::Morning, dex, |_| true).expect("report");
            Screen::new(false).prose(87, 4, &text).expect("four rows");
        }
    }
}
