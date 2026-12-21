//! Apply active regional profiles to earlier campaign packs.
use crate::GameDataSet;

impl GameDataSet {
    /// Update only known legacy values after pack identity verification.
    pub fn normalize_northstar_species(&mut self) {
        // Portabeau stays pure Water until Voyagear adds Fighting.
        // Crystal represents a single type by repeating it in both slots.
        if let Some(species) = self.pokemon.get_mut("PORTABEAU")
            && species.type1 == "WATER"
            && species.type2 == "NORMAL"
        {
            species.type2.clone_from(&species.type1);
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
