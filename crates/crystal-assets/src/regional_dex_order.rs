//! Canonical regional display ordering for runtime builds and pack authoring.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use crate::GameDataSet;

const PREFIX: &str = "MN_DEX_MEMBER_";

impl GameDataSet {
    /// Re-number only stable regional display markers. Never reorder or replace
    /// Pokémon records, encounter IDs, saved Pokédex ownership, or party members.
    pub fn materialize_regional_dex_order(&mut self) -> Result<()> {
        let numbers = self.authored_regional_dex_numbers()?;
        for (species, number) in numbers {
            let key = format!("{PREFIX}{species}");
            *self
                .story_event_script_constants
                .global
                .get_mut(&key)
                .context("missing regional marker")? = i64::from(number);
        }
        Ok(())
    }

    /// Canonical effective display order for the native runtime and web publisher.
    pub fn authored_regional_dex_numbers(&self) -> Result<BTreeMap<String, u16>> {
        #[derive(serde::Deserialize)]
        struct Entry {
            id: String,
            number: u16,
        }
        #[derive(serde::Deserialize)]
        struct Order {
            species: Vec<Entry>,
        }
        let order: Order = serde_json::from_str(include_str!(
            "../../../planning/minnesota/pokemon/pokedex-order.json"
        ))?;
        let source_numbers: BTreeMap<_, _> = order
            .species
            .into_iter()
            .map(|e| (e.id, e.number))
            .collect();
        // The runtime reads only the stable family membership fields; the full
        // species profile authoring module is intentionally not linked here.
        #[derive(serde::Deserialize)]
        struct Roster {
            families: Vec<Family>,
        }
        #[derive(serde::Deserialize)]
        struct Family {
            members: Vec<Member>,
        }
        #[derive(serde::Deserialize)]
        struct Member {
            id: String,
            name: String,
        }
        let roster: Roster = serde_json::from_str(
            include_str!("../../../planning/minnesota/pokemon/roster.json"),
        )?;
        let mut families = BTreeMap::new();
        for family in roster.families {
            let first = family.members.first().context("empty regional family")?;
            let number = source_numbers
                .get(&first.id)
                .context("unlisted regional family")?;
            ensure!(
                families.insert(*number, family.members).is_none(),
                "duplicate family order"
            );
        }
        let expected = self.minnesota_dex_members().count();
        let mut numbers = BTreeMap::new();
        for member in families.into_values().flatten() {
            let species = member.name.to_ascii_uppercase();
            let key = format!("{PREFIX}{species}");
            if self.story_event_script_constants.global.contains_key(&key) {
                let number = u16::try_from(numbers.len() + 1)?;
                ensure!(
                    numbers.insert(species, number).is_none(),
                    "duplicate active species"
                );
            }
        }
        ensure!(
            numbers.len() == expected && !numbers.is_empty(),
            "regional numbering omitted an active species"
        );
        Ok(numbers)
    }
}

