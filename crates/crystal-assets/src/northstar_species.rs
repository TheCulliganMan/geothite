//! Apply the current original Northstar evolution typing to known earlier packs.
use crate::{GameDataSet, PokemonSpecies};

impl GameDataSet {
    /// Repair only precise installed regional identities and legacy type pairs.
    /// The 225 active species were reconciled to the canonical roster; do not
    /// overwrite third-party species, stats, IDs, or already revised profiles.
    pub fn normalize_northstar_species_record(species: &mut PokemonSpecies) -> bool {
        let stats_changed = Self::quality_creature_record(species);
        let updated = match (
            species.id.as_str(),
            species.int_id,
            species.type1.as_str(),
            species.type2.as_str(),
        ) {
            ("PELLETOR", 256, "FIRE", "ROCK") => ("FIRE", "FIRE"),
            ("PORTABEAU", 262, "WATER", "NORMAL") => ("WATER", "WATER"),
            ("MILLIMP", 280, "NORMAL", "GROUND") => ("NORMAL", "NORMAL"),
            ("CASTOROCK", 300, "ROCK", "NORMAL") => ("ROCK", "ROCK"),
            ("BABEHEMOTH", 346, "GROUND", "FAIRY") => ("ICE", "FAIRY"),
            ("TACONIB", 352, "ROCK", "DRAGON") => ("STEEL", "DRAGON"),
            ("SILKSOD", 359, "BUG", "GROUND") => ("BUG", "BUG"),
            ("CACHEEK", 362, "DARK", "GROUND") => ("NORMAL", "DARK"),
            ("FURROWBANK", 363, "DARK", "GROUND") => ("NORMAL", "DARK"),
            ("PRAIRONDO", 366, "GROUND", "FLYING") => ("NORMAL", "FLYING"),
            ("CHORIP", 390, "WATER", "PSYCHIC_TYPE") => ("WATER", "WATER"),
            ("CHOIRBOG", 391, "POISON", "FAIRY") => ("WATER", "POISON"),
            ("CARTICK", 396, "STEEL", "POISON") => ("STEEL", "STEEL"),
            ("HAULGEIST", 397, "POISON", "GHOST") => ("STEEL", "GHOST"),
            ("SHAWLTER", 416, "FAIRY", "FLYING") => ("GHOST", "FAIRY"),
            ("TESSLARV", 466, "BUG", "ROCK") => ("BUG", "BUG"),
            ("ZAPSAP", 469, "ELECTRIC", "ELECTRIC") => ("ELECTRIC", "GRASS"),
            ("SMOULDEN", 473, "FIRE", "POISON") => ("FIRE", "FIRE"),
            ("PIKEMAN", 515, "WATER", "FIGHTING" | "WATER") => ("WATER", "STEEL"),
            ("CROOKVEIL", 560, "DARK", "DARK") => ("NORMAL", "DARK"),
            _ => return stats_changed,
        };
        species.type1 = updated.0.into();
        species.type2 = updated.1.into();
        true
    }

    /// Update natural lessons in the catalog without rewriting moves already
    /// learned by partners in a saved game.
    pub fn northstar_species_lesson<'a>(species: &str, level: u8, move_id: &'a str) -> &'a str {
        match (species, level, move_id) {
            ("BABEHEMOTH", 5, "MUD_SLAP") => "ICE_SHARD",
            ("PIKEMAN", 25, "LOW_KICK") => "METAL_CLAW",
            _ => move_id,
        }
    }

    pub fn normalize_northstar_species(&mut self) {
        for species in self.pokemon.values_mut() {
            Self::normalize_northstar_species_record(species);
        }
        if self.pokemon.get("BABEHEMOTH").is_some_and(|s| s.int_id == 346 && s.type1 == "ICE") {
            if let Some(entry) = self.pokedex_entries.get_mut("BABEHEMOTH") {
                entry.pages = vec![
                    "Rain filled its @ hoofprints to @ make our lakes.".into(),
                    "Its breath turns @ them to ice. Its @ bell calls summer.".into(),
                ];
            }
            if self.moves.contains_key("ICE_SHARD")
                && let Some(rows) = self.learnsets.get_mut("BABEHEMOTH")
            {
                for row in rows {
                    row.1 = Self::northstar_species_lesson("BABEHEMOTH", row.0, &row.1).to_owned();
                }
            }
        }
        // Earlier Minnesota packs describe the intake spill as a constant leak.
        if self
            .pokemon
            .get("VERDIGRIM")
            .is_some_and(|p| p.type1 == "STEEL" && p.type2 == "POISON")
            && let Some(entry) = self.pokedex_entries.get_mut("VERDIGRIM")
            && entry.classification == "Copper Howl"
            && entry.pages
                == [
                    "Its copper coat @ leaks poison that @ turns water green.",
                    "It seals currents @ with its wide tail @ before it sleeps.",
                ]
        {
            entry.pages = vec![
                "Poison lies under @ the green crust of @ its copper coat.".into(),
                "Its howl guides @ lost miners back @ to daylight.".into(),
            ];
        }
        if self
            .pokemon
            .get("PIKEMAN")
            .is_some_and(|p| p.int_id == 515 && p.type1 == "WATER" && p.type2 == "STEEL")
            && self
                .moves
                .get("METAL_CLAW")
                .is_some_and(|m| m.source_index == 232 && m.move_type == "STEEL")
            && let Some(rows) = self.learnsets.get_mut("PIKEMAN")
        {
            for row in rows {
                row.1 = Self::northstar_species_lesson("PIKEMAN", row.0, &row.1).to_owned();
            }
        }
        if self
            .pokemon
            .get("PIKEMAN")
            .is_some_and(|p| p.int_id == 515 && p.type1 == "WATER" && p.type2 == "STEEL")
            && let Some(entry) = self.pokedex_entries.get_mut("PIKEMAN")
            && entry.classification == "Lance Jaw"
            && let Some(page) = entry.pages.first_mut()
            && *page == "It braces its @ fins before a @ straight charge."
        {
            *page = "Its fins stiffen @ like steel before @ a straight charge.".into();
        }
        // The restored Fire/Water turtle retained the retired Fire/Dark notes.
        if let Some(entry) = self.pokedex_entries.get_mut("CONTRAKETT")
            && entry.classification == "False Trail"
            && self
                .pokemon
                .get("CONTRAKETT")
                .is_some_and(|species| species.type1 == "FIRE" && species.type2 == "WATER")
        {
            entry.classification = "Steam Shell".into();
            entry.pages = vec![
                "Warm folds around @ its soft shell @ release steam.".into(),
                "It hides in river @ sand, leaving @ its nose exposed.".into(),
            ];
        }
    }
}
