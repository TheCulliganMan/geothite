//! First lessons between Winona and the far side of Rochester.
//!
//! The campaign pack also supplies the competitive planner. These opponents
//! teach one mechanic at a time before trainers start predicting replies.
use anyhow::{Context, Result};
use crystal_core::models::{Party, Trainer};

use crate::GameDataSet;

pub(crate) struct OpeningBattle {
    floor: u8,
    ceiling: u8,
    lead: u8,
}

/// Highest opponent levels used in the introductory Journal assignments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpeningLevels {
    /// Josie's test at the bluff.
    pub josie: u8,
    /// Varel's first badge challenge.
    pub varel: u8,
}

impl GameDataSet {
    /// Returns the actual opening levels for this party, when the pack contains
    /// both Minnesota opponents. The three starter variants share a lesson.
    pub fn opening_levels(&self, party: &Party) -> Option<OpeningLevels> {
        let level = |id: &str| {
            let trainer = self.trainers.get(id)?;
            if let Some(lesson) = self.opening_battle(id) {
                Some(lesson.ace(party))
            } else if self.minnesota_trainer_scaling || self.trainer_rematches {
                None
            } else {
                trainer.party.iter().map(|slot| slot.level).max()
            }
        };
        Some(OpeningLevels {
            josie: level("MN_JOSIE_FARM_BIRCHIT")?,
            varel: level("MN_GYM_1")?,
        })
    }

    pub(crate) fn opening_battle(&self, id: &str) -> Option<OpeningBattle> {
        // The optional collection-scaling mod has its own level and evolution
        // contract. Neither it nor a rematch should become a practice fight.
        if !self.competitive_battles || self.minnesota_trainer_scaling || self.trainer_rematches {
            return None;
        }
        let (floor, ceiling, lead) = match id {
            "MN_REED_WINONA" => (3, 3, 0),
            "MN_R01_T01" => (2, 2, 0),
            "MN_R01_T02" => (3, 3, 0),
            "MN_R01_T03" | "MN_CAVE_DRIFTLESS_ROOKIE" => (4, 4, 0),
            "MN_REED_ROCHESTER" | "MN_GYM_1_TRAINER_1" => (5, 6, 0),
            "MN_GYM_1_TRAINER_2" => (5, 7, 0),
            "MN_GYM_1" => (6, 10, 1),
            "MN_R02_T01" | "MN_R02_T02" | "MN_R02_T03" => (6, 9, 1),
            _ if id.starts_with("MN_JOSIE_FARM_") => (5, 7, 0),
            _ => return None,
        };
        Some(OpeningBattle {
            floor,
            ceiling,
            lead,
        })
    }
}

impl OpeningBattle {
    pub(crate) fn ace(&self, party: &Party) -> u8 {
        party
            .pokemon
            .iter()
            .flatten()
            .filter(|partner| !partner.is_egg)
            .map(|partner| partner.level)
            .max()
            .unwrap_or_default()
            .saturating_add(self.lead)
            .clamp(self.floor, self.ceiling)
    }

    /// Adjust a fresh copy only. Save validation calls this with the recorded
    /// ace, since the player may already have leveled up during the battle.
    pub(crate) fn prepare(&self, data: &GameDataSet, trainer: &mut Trainer, ace: u8) -> Result<()> {
        anyhow::ensure!(
            (self.floor..=self.ceiling).contains(&ace),
            "invalid opening battle level"
        );
        let original = trainer
            .party
            .iter()
            .map(|p| p.level)
            .max()
            .context("empty team")?;
        let reduction = original.saturating_sub(ace);
        if reduction == 0 {
            return Ok(());
        }
        let id = trainer.trainer_id.as_str();
        for slot in &mut trainer.party {
            slot.level = slot.level.saturating_sub(reduction).max(2);
            if id == "MN_R01_T02" && slot.species == "DEWDANT" {
                // Its only starting attack poisons a new trainer far from
                // the clinic. Teach its next, low-power native attack early.
                for learned in &mut slot.moves {
                    if learned.name == "POISON_STING" {
                        learned.name = "ABSORB".into();
                        learned.current_pp = data.moves.get("ABSORB").context("Absorb")?.pp;
                    }
                }
            }
            // Do not strand an alternate authored team with only support
            // moves. Keep its original attack if it has no gentler option.
            let gentle = |name: &str| {
                !matches!(
                    name,
                    "QUICK_ATTACK" | "SMOG" | "POISON_STING" | "HEADBUTT" | "STOMP" | "BITE"
                )
            };
            if slot.level <= 6
                && slot.moves.iter().any(|m| {
                    gentle(&m.name)
                        && data
                            .moves
                            .get(&m.name)
                            .is_some_and(|attack| attack.power > 1)
                })
            {
                slot.moves.retain(|m| gentle(&m.name));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "opening_battles_tests.rs"]
mod tests;
