//! Headwaters keeps unchosen starter families out of the wild until the Ely title.

use std::borrow::Cow;
use std::collections::BTreeSet;

use crystal_core::state::GameState;
use crystal_core::world::encounters::{
    EncounterSurface, TimeOfDay, WildEncounter, WildEncounterData, WildEncounterTable,
};

use crate::GameDataSet;
use crate::minnesota_runtime_policy::POSTGAME_STARTERS;
use crate::northstar_friend::HEADWATERS;

const CHAMPION: &str = "EVENT_MN_LEAGUE_CHAMPION";
const CHOICES: [&str; 3] = [
    "EVENT_MN_WINONA_CHIKORITA",
    "EVENT_MN_WINONA_CYNDAQUIL",
    "EVENT_MN_WINONA_TOTODILE",
];

fn family(species: &str) -> Option<usize> {
    match species {
        "POUCHID" | "SLIPPERINA" | "CYPRIELLE" => Some(0),
        "KINDLIT" | "RIMEPELT" | "BOREALYNX" => Some(1),
        "BIRCHIT" | "PORTABEAU" | "VOYAGEAR" => Some(2),
        _ => None,
    }
}

/// Wild starter access for a Minnesota journey. By default all habitats are open.
#[derive(Clone, Copy, Debug, Default)]
pub struct StarterHabitats {
    locked: [bool; 3],
}

impl StarterHabitats {
    fn from_flags(has: impl Fn(&str) -> bool) -> Self {
        if has(CHAMPION) {
            return Self::default();
        }
        Self {
            locked: CHOICES.map(|flag| !has(flag)),
        }
    }

    /// Mirrors the installed encounter policy for guides that use a player snapshot.
    pub fn for_journey(pack: &str, flags: &BTreeSet<String>) -> Self {
        if pack.split('+').any(|id| id == HEADWATERS) {
            Self::from_flags(|flag| flags.contains(flag))
        } else {
            Self::default()
        }
    }

    /// Identifies the Winona choice that opens this family's wild sites early.
    pub fn starter(species: &str) -> Option<&'static str> {
        family(species).map(|index| ["Pouchid", "Kindlit", "Birchit"][index])
    }

    /// Whether the player must first become Champion to encounter this species.
    pub fn locked(self, species: &str) -> bool {
        family(species).is_some_and(|index| self.locked[index])
    }

    /// Preserve slot weights and authored species/level pairs. Borrow unchanged
    /// tables and use the nearest-level local nonstarter for a locked slot.
    /// A table with no eligible resident yields no encounters.
    pub fn slots(self, slots: &[WildEncounter]) -> Cow<'_, [WildEncounter]> {
        if !self.locked.contains(&true) || !slots.iter().any(|slot| self.locked(&slot.species)) {
            return Cow::Borrowed(slots);
        }
        let mut adjusted = slots.to_vec();
        for slot in &mut adjusted {
            if self.locked(&slot.species) {
                let Some(other) = slots
                    .iter()
                    .filter(|other| family(&other.species).is_none())
                    .min_by_key(|other| other.level.abs_diff(slot.level))
                    .or_else(|| slots.iter().find(|other| !self.locked(&other.species)))
                else {
                    return Cow::Borrowed(&[]);
                };
                slot.clone_from(other);
            }
        }
        Cow::Owned(adjusted)
    }
}

impl GameDataSet {
    // The caller has already chosen the active swarm, terrain and local zone.
    // Only the current period is read during this roll, including preflight.
    pub(crate) fn playable_habitat<'a>(
        &self,
        state: &GameState,
        source: Option<&'a WildEncounterData>,
        surface: Option<EncounterSurface>,
    ) -> Option<Cow<'a, WildEncounterData>> {
        let data = source?;
        if !matches!(surface, Some(EncounterSurface::Grass | EncounterSurface::Rock))
            || !data.map_name.starts_with("Mn")
            || self.story_event_script_constants.global.get(POSTGAME_STARTERS) != Some(&1)
        {
            return Some(Cow::Borrowed(data));
        }
        let Some(grass) = &data.grass else {
            return Some(Cow::Borrowed(data));
        };
        let time = state.time.time_of_day;
        let slots = grass.slots(time);
        if !slots.iter().any(|slot| family(&slot.species).is_some()) {
            return Some(Cow::Borrowed(data));
        }
        let access =
            StarterHabitats::from_flags(|flag| state.flags.event_flags.get(flag) == Some(&true));
        match access.slots(slots) {
            Cow::Borrowed([]) => None,
            Cow::Borrowed(_) => Some(Cow::Borrowed(data)),
            Cow::Owned(slots) => {
                let mut grass = WildEncounterTable::default();
                match time {
                    TimeOfDay::Morning => grass.morning = slots,
                    TimeOfDay::Day => grass.day = slots,
                    TimeOfDay::Night => grass.night = slots,
                }
                Some(Cow::Owned(WildEncounterData {
                    map_name: data.map_name.clone(),
                    grass_rates: data.grass_rates.clone(),
                    grass: Some(grass),
                    ..Default::default()
                }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::collections::BTreeSet;

    use crystal_core::state::GameState;
    use crystal_core::world::encounters::{
        EncounterSurface, TimeOfDay, WildEncounter, WildEncounterData, WildEncounterTable,
    };

    use super::{CHAMPION, CHOICES, HEADWATERS, POSTGAME_STARTERS, StarterHabitats};
    use crate::GameDataSet;

    #[test]
    fn starter_sites_follow_the_original_choice_and_first_title() {
        for (index, choice) in CHOICES.iter().enumerate() {
            let mut flags = BTreeSet::from([choice.to_string()]);
            let access = StarterHabitats::for_journey(HEADWATERS, &flags);
            for (line, family) in [
                ["POUCHID", "SLIPPERINA", "CYPRIELLE"],
                ["KINDLIT", "RIMEPELT", "BOREALYNX"],
                ["BIRCHIT", "PORTABEAU", "VOYAGEAR"],
            ]
            .iter()
            .enumerate()
            {
                for species in family {
                    assert_eq!(access.locked(species), line != index);
                }
            }
            flags.insert(CHAMPION.into());
            let access = StarterHabitats::for_journey(HEADWATERS, &flags);
            for species in ["POUCHID", "SLIPPERINA", "RIMEPELT"] {
                assert!(!access.locked(species));
            }
        }
    }

    #[test]
    fn local_replacement_keeps_the_authored_species_and_level_together() -> anyhow::Result<()> {
        let mut data = GameDataSet::default();
        let mut state = GameState::default();
        state.time.time_of_day = TimeOfDay::Day;
        state.flags.set_event_flag(CHOICES[1], true)?;
        let slot = |species: &str, level| WildEncounter {
            species: species.to_owned(),
            level,
        };
        let mut wild = WildEncounterData {
            map_name: "MnR03C00R00".into(),
            grass: Some(WildEncounterTable {
                day: vec![
                    slot("NIBBIN", 6),
                    slot("POUCHID", 12),
                    slot("RIMEPELT", 12),
                    slot("TAPDUCK", 11),
                ],
                ..Default::default()
            }),
            ..Default::default()
        };
        let surface = Some(EncounterSurface::Grass);
        assert!(matches!(
            data.playable_habitat(&state, Some(&wild), surface),
            Some(Cow::Borrowed(_))
        ));
        data.story_event_script_constants
            .global
            .insert(POSTGAME_STARTERS.into(), 1);
        let selected = data
            .playable_habitat(&state, Some(&wild), surface)
            .expect("daytime encounter table");
        let day = &selected.grass.as_ref().expect("land surface").day;
        assert_eq!(day[1], slot("TAPDUCK", 11));
        assert_eq!(day[2], slot("RIMEPELT", 12));
        state.flags.set_event_flag(CHAMPION, true)?;
        assert_eq!(
            data.playable_habitat(&state, Some(&wild), surface).as_deref(),
            Some(&wild)
        );
        state.flags.clear_event_flag(CHAMPION)?;
        wild.map_name = "Route29".into();
        assert_eq!(
            data.playable_habitat(&state, Some(&wild), surface).as_deref(),
            Some(&wild)
        );
        Ok(())
    }
}
