//! Runtime rules shared with Minnesota pack authoring.

pub(crate) mod field_partner;

use crystal_core::models::Item;
use crystal_core::state::GameState;
use crystal_core::systems::battle_rewards::TrainerExperience;
use crystal_core::systems::field_moves;

use crate::GameDataSet;

pub(crate) const DEX_MEMBER_PREFIX: &str = "MN_DEX_MEMBER_";
pub(crate) const DEX_CAUGHT_VARIABLE: &str = "VAR_MINNESOTA_DEX_CAUGHT";
pub(crate) const SHORE_TRAINING: &str = "MN_NORTH_SHORE_TRAINING";
pub(crate) const EXPEDITION_TRAINING: &str = "MN_EXPEDITION_TRAINING";
pub(crate) const FIELD_TRAINING: &str = "MN_FIELD_TRAINING";
pub(crate) const CYCLE_TRAINING: &str = "MN_MINNEAPOLIS_CYCLE_TRAINING";
pub(crate) const CUT_MANUAL: &str = "MN_FIELD_CUT_MANUAL";
pub(crate) const POSTGAME_STARTERS: &str = "MN_POSTGAME_STARTERS";

impl GameDataSet {
    pub(crate) fn cut_manual(&self, map: &str) -> Option<&Item> {
        if map.starts_with("Mn")
            && self.story_event_script_constants.global.get(CUT_MANUAL) == Some(&1)
        {
            self.items.get("HM_CUT")
        } else {
            None
        }
    }

    /// Returns the first healthy partner who can follow the Cut manual
    /// in the Pack. The contextual prompt also checks the badge and terrain.
    pub fn cut_manual_helper(&self, state: &GameState, map: &str) -> Option<usize> {
        let manual = self.cut_manual(map)?;
        state.storage.party.pokemon.iter().position(|slot| {
            slot.as_ref().is_some_and(|partner| {
                field_moves::can_follow_cut_manual(state, partner, Some(manual))
            })
        })
    }

    pub(crate) fn trainer_experience(&self, map: &str, trainer: &str) -> TrainerExperience {
        let road = matches!(
            (map.get(..7), trainer.get(..8)),
            (Some("MnR11C0"), Some("MN_R11_T"))
                | (Some("MnR12C0"), Some("MN_R12_T"))
                | (Some("MnR13C0"), Some("MN_R13_T"))
        );
        let training = &self.story_event_script_constants.global;
        if (road && training.get(SHORE_TRAINING) == Some(&1))
            || (training.get(EXPEDITION_TRAINING) == Some(&1) && expedition_trainer(map, trainer))
            || (training.get(FIELD_TRAINING) == Some(&1) && field_trainer(map, trainer))
            || (map == "MnMinneapolis"
                && trainer.starts_with("MN_EXTRA_MPLS_CYCLE_")
                && training.get(CYCLE_TRAINING) == Some(&1))
        {
            TrainerExperience::Diminishing
        } else {
            TrainerExperience::Standard
        }
    }

    fn minnesota_dex_markers(&self) -> impl Iterator<Item = (&str, i64)> {
        self.story_event_script_constants
            .global
            .range(DEX_MEMBER_PREFIX.to_owned()..)
            .map_while(|(key, value)| Some((key.strip_prefix(DEX_MEMBER_PREFIX)?, *value)))
    }

    /// Lists active Minnesota species in this pack, excluding other regions and retired families.
    pub fn minnesota_dex_members(&self) -> impl Iterator<Item = &str> {
        self.minnesota_dex_markers().map(|(name, _)| name)
    }

    /// Returns displayed regional numbers. Older packs mark every member with one,
    /// so they receive consecutive numbers in their installed species order.
    pub fn minnesota_dex_numbers(&self) -> std::collections::BTreeMap<&str, u16> {
        let mut markers: Vec<_> = self.minnesota_dex_markers().collect();
        if markers.iter().all(|(_, value)| *value == 1) {
            markers.sort_by_key(|&(name, _)| self.pokemon.get(name).map(|s| s.int_id));
            return markers
                .into_iter()
                .zip(1..=u16::MAX)
                .map(|((name, _), number)| (name, number))
                .collect();
        }
        markers
            .into_iter()
            .filter_map(|(name, value)| Some((name, u16::try_from(value).ok()?)))
            .collect()
    }
}

// Only the fairground and the two wooded reaches have large optional groups.
// Keep the confluence, the river mouths and any scripted challenges separate.
fn field_trainer(map: &str, trainer: &str) -> bool {
    if map == "MnStateFairgrounds" {
        return trainer.starts_with("MN_FAIR_") && trainer.ends_with("_TRAINER");
    }
    if map.starts_with("MnMississippiLowerWoodsC") {
        return trainer.starts_with("MN_RIVER_FUN_LOWER_")
            || matches!(
                trainer,
                "MN_RIVER_LOWER_BANK_FISHER" | "MN_RIVER_LOWER_PINE_KEEPER"
            );
    }
    map.starts_with("MnMississippiUpstreamWoodsC")
        && (trainer.starts_with("MN_RIVER_FUN_UPSTREAM_")
            || matches!(
                trainer,
                "MN_RIVER_UPSTREAM_BANK_FISHER" | "MN_RIVER_UPSTREAM_WOODS_KEEPER"
            ))
}

// The same buildings also host scripted bosses. Only ordinary opponents
// earn diminishing returns, even if Reed is fought on a guard's floor.
fn expedition_trainer(map: &str, trainer: &str) -> bool {
    match map {
        "MnIceCargoBasement" | "MnIceOperations" | "MnIceRecords" | "MnIceMaintenance"
        | "MnIceTransfer" | "MnIceRelayFloor" => {
            trainer.starts_with("MN_ICE_HQ_")
                || matches!(trainer, "MN_ICE_CARGO_GUARD" | "MN_ICE_RELAY_GUARD")
        }
        "MnIronDrillApproach"
        | "MnIronHaulage"
        | "MnIronPumpGallery"
        | "MnIronSump"
        | "MnIronVentilation"
        | "MnIronDrillCore" => trainer.starts_with("MN_LODE_ARC_"),
        _ => matches!(
            (map.get(..7), trainer.get(..8)),
            (Some("MnR16C0"), Some("MN_R16_T"))
                | (Some("MnR17C0"), Some("MN_R17_T"))
                | (Some("MnR18C0"), Some("MN_R18_T"))
                | (Some("MnR19C0"), Some("MN_R19_T"))
                | (Some("MnR20C0"), Some("MN_R20_T"))
        ),
    }
}

/// Native city-note encounters retain their authored level, even with scaling.
pub(crate) fn preserves_city_note_level(map: &str, script: &str) -> bool {
    matches!(map, "MnMinneapolis" | "MnStPaul" | "MnDuluth")
        && script.starts_with("MnCityNote")
        && script.ends_with("Native")
}

/// Counts caught active regional members from the pack, never a save variable.
pub(crate) fn caught_count(data: &GameDataSet, state: &GameState) -> usize {
    data.minnesota_dex_members()
        .filter(|species| state.pokedex.has_caught(species))
        .count()
}
