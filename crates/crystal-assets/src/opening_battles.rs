//! Campaign pacing from Winona through the first League challenge.
//!
//! The campaign pack also supplies the competitive planner. These opponents
//! teach one mechanic at a time before trainers start predicting replies.
use anyhow::{Context, Result};
use crystal_core::models::{Party, Trainer};

use crate::GameDataSet;

pub(crate) struct CampaignBattle {
    floor: u8,
    ceiling: u8,
    lead: u8,
}

/// Highest opponent levels in the current Journal assignments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpeningLevels {
    /// Josie's test at the bluff.
    pub josie: u8,
    /// The next unearned badge's leader, if a first challenge is available.
    pub leader: Option<u8>,
}

impl GameDataSet {
    /// Returns the bluff and next leader levels for the current party.
    /// The three Josie starter variants share a lesson.
    pub fn opening_levels(&self, party: &Party, badges: &[bool; 8]) -> Option<OpeningLevels> {
        let level = |id: &str| {
            let trainer = self.trainers.get(id)?;
            if let Some(team) = self.journey_team(id) {
                team.levels.iter().copied().max()
            } else if let Some(lesson) = self.opening_battle(id) {
                Some(lesson.ace(party))
            } else if self.minnesota_trainer_scaling || self.trainer_rematches {
                None
            } else {
                trainer.party.iter().map(|slot| slot.level).max()
            }
        };
        Some(OpeningLevels {
            josie: level("MN_JOSIE_FARM_BIRCHIT")?,
            leader: badges.iter().position(|&earned| !earned).and_then(|slot| {
                let leaders = [
                    "MN_GYM_1", "MN_GYM_2", "MN_GYM_3", "MN_GYM_4",
                    "MN_GYM_5", "MN_GYM_6", "MN_GYM_7", "MN_GYM_8",
                ];
                level(leaders[slot])
            }),
        })
    }

    // Opening lessons, optional Josie matches and the previous fixed aces.
    // The latter reconstruct in-progress battles saved before journey_teams.
    pub(crate) fn campaign_battle(&self, id: &str) -> Option<CampaignBattle> {
        if !self.competitive_battles || self.minnesota_trainer_scaling || self.trainer_rematches {
            return None;
        }
        // Tapacitor and Silohawk already sit at their evolution thresholds.
        // Ease the approach and offset larger teams at later stops.
        let level = match id {
            "MN_GYM_3_TRAINER_1" => 16,
            "MN_GYM_3_TRAINER_2" => 17,
            "MN_REED_RELAY" => 20,
            "MN_GYM_4" | "MN_GYM_4_WORKSHOP" => 24,
            "MN_REED_STPAUL" => 25,
            "MN_GYM_6" => 33,
            "MN_GYM_7" => 39,
            "MN_REED_MINE" => 39,
            "MN_GYM_8" => 43,
            "MN_REED_BOUNDARY" => 45,
            "MN_LEAGUE_1" => 46,
            "MN_LEAGUE_2" => 47,
            "MN_LEAGUE_3" => 48,
            "MN_HALDEN_FIRST" => 49,
            "MN_CHAMPION" => 50,
            _ if id.starts_with("MN_JOSIE_LAKE_") => 24,
            _ if id.starts_with("MN_JOSIE_HARBOR_") => 36,
            _ if id.starts_with("MN_JOSIE_LEAGUE_") => 43,
            _ => return self.opening_battle(id),
        };
        Some(CampaignBattle {
            floor: level,
            ceiling: level,
            lead: 0,
        })
    }

    pub(crate) fn opening_battle(&self, id: &str) -> Option<CampaignBattle> {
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
            _ if id.starts_with("MN_JOSIE_PRAIRIE_") => (5, 7, 0),
            "MN_GYM_2_TRAINER_1" => (8, 11, 0),
            "MN_GYM_2_TRAINER_2" => (9, 12, 0),
            "MN_GYM_2" => (10, 14, 1),
            "MN_R03_T01" | "MN_R03_T02" | "MN_R03_T03" | "MN_R03_T04" => (10, 12, 1),
            _ if id.starts_with("MN_JOSIE_FARM_") => (5, 7, 0),
            _ => return None,
        };
        Some(CampaignBattle {
            floor,
            ceiling,
            lead,
        })
    }
}

impl CampaignBattle {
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
            "invalid campaign battle level"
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
        // The bridge follows Varel immediately. Keep the original pair
        // and their basic attacks until the player can evolve at level 16.
        if let Some(choice) = id.strip_prefix("MN_JOSIE_PRAIRIE_") {
            let farm = data
                .trainers
                .get(&format!("MN_JOSIE_FARM_{choice}"))
                .context("missing bluff team")?;
            trainer.party.clone_from(&farm.party);
            anyhow::ensure!(trainer.party.len() == 2, "invalid bluff team");
            trainer.party[0].level = ace - 2;
            trainer.party[0].moves.retain(|m| m.name != "QUICK_ATTACK");
            trainer.party[1].level = ace;
            return Ok(());
        }
        for slot in &mut trainer.party {
            slot.level = slot.level.saturating_sub(reduction).max(2);
            if id == "MN_GYM_7" && slot.species == "ZIZALITH" {
                slot.level = slot.level.max(38);
            }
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
