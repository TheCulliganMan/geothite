//! First journey on the Headwaters pack. Keep badge demonstrations, named
//! partners and evolution minimums while allowing players to skip side roads.
use anyhow::{Context, Result};
use crystal_core::models::Trainer;

use crate::GameDataSet;

#[derive(Clone, Copy)]
pub(crate) enum Tactics {
    Practice,
    Regional,
    Final,
    League,
}

pub(crate) struct JourneyTeam {
    pub(crate) levels: &'static [u8],
    tactics: Tactics,
}

impl GameDataSet {
    pub(crate) fn journey_team(&self, id: &str) -> Option<JourneyTeam> {
        if !self.competitive_battles || self.minnesota_trainer_scaling || self.trainer_rematches {
            return None;
        }
        use Tactics::{Final, League, Practice, Regional};
        // Route 1 requires only two wins. No optional road or expedition
        // opponents are included in the EXP budget for these teams.
        let (tactics, levels): (Tactics, &[u8]) = match id {
            // Both opposing slots act every round. Teach targeting before
            // introducing spread Ground attacks or electric coverage.
            "MN_MP_CLUB_COACH_INEZ" if matches!(
                self.trainers.get(id)?.party.as_slice(),
                [a, b] if a.species == "SODCALF" && b.species == "VANECHICK"
                    && a.level == 23 && b.level == 23
            ) => (Practice, &[12, 12]),
            // The new trainers between Mankato and Minneapolis use
            // ordinary turns, even with a high-level lead in the party.
            "MN_R03_T06" => (Practice, &[10]),
            "MN_R03_T07" => (Practice, &[10, 10]),
            "MN_R03_T08" => (Practice, &[10, 11]),
            "MN_R03_T09" => (Practice, &[11]),
            "MN_R03_T10" => (Practice, &[11, 11]),
            "MN_R03_T11" => (Practice, &[11, 12]),
            "MN_R03_T12" => (Practice, &[12]),
            "MN_REED_RELAY" => (Practice, &[12, 13, 14]),
            "MN_ICE_CARGO_GUARD"
            | "MN_ICE_HQ_CARGO_MANIFEST"
            | "MN_ICE_HQ_CARGO_SEARCH"
            | "MN_ICE_HQ_MAINTENANCE_GUARD"
            | "MN_ICE_HQ_OPERATIONS_GUARD"
            | "MN_ICE_HQ_OPERATIONS_PATROL" => (Practice, &[12, 13]),
            "MN_ICE_RELAY_GUARD"
            | "MN_ICE_HQ_ARCHIVE"
            | "MN_ICE_HQ_DISPATCH"
            | "MN_ICE_HQ_ESCORT"
            | "MN_ICE_HQ_RECORDS_GUARD"
            | "MN_ICE_HQ_RELAY_PATROL"
            | "MN_ICE_HQ_TRANSFER_GUARD"
            | "MN_ICE_HQ_WORKSHOP" => (Practice, &[13, 14]),
            "MN_ICE_ENFORCER" => (Practice, &[13, 14, 13, 15]),
            "MN_GYM_3_TRAINER_1" => (Regional, &[15, 14]),
            "MN_GYM_3_TRAINER_2" => (Regional, &[16, 16]),
            "MN_GYM_3" => (Regional, &[16, 17, 22]),
            "MN_LODE_COURIER" => (Regional, &[18, 17]),
            "MN_REED_STPAUL" => (Regional, &[19, 18, 20]),
            "MN_GYM_4_TRAINER_1" => (Regional, &[17, 19]),
            "MN_GYM_4_TRAINER_2" => (Regional, &[22, 19]),
            "MN_GYM_4" => (Regional, &[19, 22, 24]),
            "MN_GYM_4_WORKSHOP" => (Regional, &[22, 19, 24]),
            "MN_GYM_5_TRAINER_1" => (Regional, &[22, 20]),
            "MN_GYM_5_TRAINER_2" => (Regional, &[22, 23]),
            "MN_GYM_5" => (Regional, &[22, 28, 30]),
            "MN_GYM_6_TRAINER_1" => (Regional, &[24, 28]),
            "MN_GYM_6_TRAINER_2" => (Regional, &[25, 25]),
            "MN_GYM_6" => (Regional, &[28, 32, 29]),
            "MN_GYM_7_TRAINER_1" => (Regional, &[30, 26]),
            "MN_GYM_7_TRAINER_3" => (Regional, &[28, 27]),
            "MN_GYM_7_TRAINER_2" => (Regional, &[29, 28, 36]),
            "MN_GYM_7" => (Regional, &[38, 30, 32, 36]),
            "MN_LODE_FOREMAN" => (Regional, &[30, 31, 36]),
            "MN_REED_MINE" => (Regional, &[31, 32, 31, 33]),
            "MN_GYM_8_TRAINER_1" => (Final, &[36, 33]),
            "MN_GYM_8_TRAINER_2" => (Final, &[34, 32, 33]),
            "MN_GYM_8_TRAINER_3" => (Final, &[35, 33]),
            "MN_GYM_8" => (Final, &[35, 35, 42, 40]),
            "MN_LODE_CHIEF" => (Final, &[35, 36, 36, 38]),
            "MN_REED_BOUNDARY" => (Final, &[36, 36, 37, 39]),
            "MN_LEAGUE_1" => (League, &[38, 39, 39, 40]),
            "MN_LEAGUE_2" => (League, &[39, 39, 40, 42]),
            "MN_LEAGUE_3" => (League, &[40, 41, 41, 42]),
            "MN_HALDEN_FIRST" => (League, &[44, 41, 41, 43]),
            "MN_CHAMPION" => (League, &[42, 42, 43, 43, 44, 48]),
            "MN_LODE_ARC_ACCESS"
            | "MN_LODE_ARC_CONVEYOR"
            | "MN_LODE_ARC_DRAIN"
            | "MN_LODE_ARC_INTAKE"
            | "MN_LODE_ARC_SPOIL"
            | "MN_LODE_ARC_WEIGH" => (Regional, &[30, 31]),
            "MN_LODE_ARC_CORE_EAST"
            | "MN_LODE_ARC_PUMP"
            | "MN_LODE_ARC_SHIFT"
            | "MN_LODE_ARC_SUMP"
            | "MN_LODE_ARC_VENT" => (Regional, &[31, 32]),
            "MN_LODE_ARC_CORE_WEST" => (Regional, &[32, 32]),
            "MN_LODE_ARC_INTAKE_CONTROL" | "MN_ICE_ARC_INTAKE_RECORDS" => (Final, &[35, 36, 37]),
            "MN_LODE_ARC_INTAKE_EAST" | "MN_ICE_ARC_INTAKE_WEST" => (Final, &[35, 36]),
            // Keep side roads below the next boss where evolution permits.
            "MN_R05_T01" | "MN_R05_T03" => (Regional, &[21, 22]),
            "MN_R05_T02" | "MN_R05_T04" | "MN_R05_T05" => (Regional, &[21]),
            "MN_R06_T01" | "MN_R06_T04" => (Regional, &[24, 24]),
            "MN_R06_T02" => (Regional, &[24, 25]),
            "MN_R06_T03" | "MN_R06_T05" => (Regional, &[24]),
            "MN_R07_T01" | "MN_R07_T02" | "MN_R07_T03" | "MN_R07_T04" => (Regional, &[26, 26]),
            "MN_R07_T05" | "MN_R07_T06" | "MN_R08_T01" | "MN_R08_T08" => (Regional, &[27, 28]),
            "MN_R07_T07" | "MN_R07_T08" | "MN_R08_T02" | "MN_R08_T03" => (Regional, &[28, 29]),
            "MN_R08_T04" | "MN_R08_T06" => (Regional, &[30, 31]),
            "MN_R08_T05" => (Regional, &[29, 30]),
            "MN_R08_T07" => (Regional, &[31, 32]),
            "MN_R09_T01" => (Regional, &[30, 31, 31]),
            "MN_R09_T02" | "MN_R09_T04" => (Regional, &[31, 31, 32]),
            "MN_R09_T03" => (Regional, &[30, 31, 32]),
            "MN_R09_T05" => (Regional, &[31, 32, 32]),
            "MN_R09_T06" | "MN_R09_T07" | "MN_R09_T08" => (Regional, &[31, 32, 33]),
            "MN_R10_T01" | "MN_R10_T03" => (Final, &[33, 34]),
            "MN_R10_T02" => (Final, &[32, 34]),
            "MN_R10_T04" => (Final, &[33, 35]),
            "MN_R10_T05" | "MN_R10_T06" => (Final, &[34, 35]),
            // The optional woodland pair can use Duluth's full tactics.
            // Keep the short roadside battles at the previous road's pace.
            "MN_R10_T09" => (Regional, &[31, 32]),
            "MN_R10_T10" => (Regional, &[32, 32]),
            "MN_R10_T11" | "MN_R10_T12" | "MN_R10_T13" => (Regional, &[33]),
            "MN_R10_T14" | "MN_R10_T16" => (Regional, &[34]),
            "MN_R10_T15" => (Final, &[34, 35]),
            "MN_R11_T01" => (Final, &[37, 38]),
            "MN_R11_T02" => (Final, &[38, 38]),
            "MN_R11_T03" | "MN_R11_T04" | "MN_R11_T05" | "MN_R11_T06" => (Final, &[38, 39]),
            "MN_R11_T07" => (Final, &[39, 39]),
            "MN_R11_T08" | "MN_R11_T09" | "MN_R11_T10" | "MN_R12_T02" | "MN_R12_T03"
            | "MN_R12_T05" => (Final, &[39, 40]),
            "MN_R12_T01" | "MN_R12_T07" => (Final, &[38, 39, 39]),
            "MN_R12_T04" => (Final, &[42, 40]),
            "MN_R12_T06" => (Final, &[40, 40]),
            "MN_R12_T08" => (Final, &[39, 39, 40]),
            "MN_R12_T09" | "MN_R13_T03" => (Final, &[40, 41]),
            "MN_R12_T10" => (Final, &[40, 40, 41]),
            "MN_R13_T01" => (Final, &[42, 41]),
            "MN_R13_T02" => (Final, &[40, 41, 42]),
            "MN_R13_T04" => (Final, &[41, 42]),
            "MN_R13_T05" => (Final, &[44, 42]),
            "MN_R13_T07" => (Final, &[42, 42]),
            "MN_R13_T10" => (Final, &[41, 42, 43]),
            _ => return None,
        };
        // Leave packs with different lineups or earlier starting levels alone.
        let original = &self.trainers.get(id)?.party;
        if original.len() != levels.len()
            || original.iter().zip(levels).any(|(slot, l)| slot.level < *l)
        {
            return None;
        }
        Some(JourneyTeam { levels, tactics })
    }

    pub(crate) fn holds_battle_order(&self, id: &str) -> bool {
        self.opening_battle(id).is_some()
            || self
                .journey_team(id)
                .is_some_and(|t| matches!(t.tactics, Tactics::Practice | Tactics::Regional))
    }
}

impl JourneyTeam {
    // The planning frequency rises from zero at the relay to three
    // turns in four at the League. Ordinary turns still obey PP and locks.
    pub(crate) fn plans(&self, rng: &mut dyn crystal_core::random::BattleRandomSource) -> bool {
        match self.tactics {
            Tactics::Practice => false,
            Tactics::Regional => rng.battle_random_byte() < 64,
            Tactics::Final => rng.battle_random_byte() < 128,
            Tactics::League => rng.battle_random_byte() < 192,
        }
    }

    pub(crate) fn prepare(&self, data: &GameDataSet, trainer: &Trainer) -> Result<Trainer> {
        let mut team = trainer.clone();
        for (partner, &level) in team.party.iter_mut().zip(self.levels) {
            partner.level = level;
            if trainer.trainer_id == "MN_MP_CLUB_COACH_INEZ" {
                // Take each partner's first lessons, as for a local catch.
                partner.moves.clear();
                continue;
            }
            // At evolution floors, trade early coverage or repeat healing
            // for a move the same species has already learned. Keep the
            // leader's prize TM and the story's Dig and sunshine cues.
            for m in &mut partner.moves {
                let replacement = match (
                    trainer.trainer_id.as_str(),
                    partner.species.as_str(),
                    m.name.as_str(),
                ) {
                    ("MN_REED_RELAY", "CROOKIT", "HEADBUTT") => "SCRATCH",
                    ("MN_REED_RELAY", "CROOKIT", "PURSUIT") => "TAIL_WHIP",
                    ("MN_REED_RELAY", "VANECHICK", "SKY_FERRY") => "WING_ATTACK",
                    ("MN_REED_RELAY", "VANECHICK", "THIEF") => "PECK",
                    ("MN_REED_RELAY", "VANECHICK", "PURSUIT") => "SAND_ATTACK",
                    ("MN_ICE_ENFORCER", "WRIGGLET", "GIGA_DRAIN") => "DEFENSE_CURL",
                    ("MN_GYM_3", "TAPACITOR", "THUNDERBOLT") => "THUNDERSHOCK",
                    ("MN_GYM_3", "TAPACITOR", "MEGA_DRAIN") => "ABSORB",
                    ("MN_REED_STPAUL", "CROOKIT", "SLASH") => "BITE",
                    ("MN_REED_STPAUL", "WRIGGLET", "GIGA_DRAIN") => "BUBBLE",
                    ("MN_GYM_4" | "MN_GYM_4_WORKSHOP", "TROLLURE", "IRON_TAIL") => "METAL_CLAW",
                    ("MN_GYM_5", "DEEPULSE", "WING_ATTACK") => "GUST",
                    ("MN_GYM_5", "BANKWING", "WING_ATTACK") => "GUST",
                    ("MN_GYM_5", "SILOHAWK", "FLY") => "PECK",
                    ("MN_GYM_6_TRAINER_1", "TORROUT", "WATERFALL") => "WATER_GUN",
                    ("MN_GYM_6_TRAINER_2", "PIKEMAN", "WATERFALL") => "WATER_GUN",
                    ("MN_GYM_6_TRAINER_2", "LEECHURGE", "SURF") => "BUBBLEBEAM",
                    ("MN_GYM_7_TRAINER_2", "CIDERMAW", "SOUR_PRESS") => "GROWTH",
                    ("MN_LODE_FOREMAN", "MESABLAST", "IRON_HEAD") => "METAL_CLAW",
                    ("MN_LODE_FOREMAN", "MESABLAST", "ORE_GLINT") => "SMOKESCREEN",
                    ("MN_REED_MINE", "SILOHAWK", "DRILL_PECK") => "WING_ATTACK",
                    ("MN_GYM_8_TRAINER_1", "WHITEWHIRL", "ICE_BEAM") => "POWDER_SNOW",
                    ("MN_LODE_CHIEF", "CANALARM", "SLUDGE_BOMB") => "ACID",
                    ("MN_REED_BOUNDARY", "HAULGEIST", "SLUDGE_BOMB") => "SMOG",
                    ("MN_REED_BOUNDARY", "PUPUMP", "SLUDGE_BOMB") => "ACID",
                    ("MN_GYM_6", "TORROUT", "WATERFALL") => "WATER_PULSE",
                    ("MN_GYM_6", "BANKMAW", "WATERFALL") => "BUBBLEBEAM",
                    ("MN_GYM_6", "BANKMAW", "MAGNITUDE") => "MUD_SLAP",
                    ("MN_GYM_6", "HATCHRUSH", "SURF") => "WATER_GUN",
                    ("MN_GYM_7_TRAINER_2", "CYPRIELLE", "DAZZLING_GLEAM") => "FAIRY_WIND",
                    ("MN_GYM_7_TRAINER_2", "CYPRIELLE", "GIGA_DRAIN") => "MEGA_DRAIN",
                    ("MN_GYM_7_TRAINER_2", "CYPRIELLE", "SYNTHESIS") => "GROWL",
                    ("MN_GYM_7", "ZIZALITH", "ENERGY_BALL") => "VINE_WHIP",
                    ("MN_GYM_7", "ZIZALITH", "SURF") => "SWEET_SCENT",
                    ("MN_GYM_7", "BURROOT", "EARTHQUAKE") => "MUD_SLAP",
                    ("MN_GYM_7", "CYPRIELLE", "ENERGY_BALL") => "RAZOR_LEAF",
                    ("MN_GYM_7", "CYPRIELLE", "PSYCHIC_M") => "CONFUSION",
                    ("MN_GYM_7", "CYPRIELLE", "SYNTHESIS") => "SWEET_SCENT",
                    ("MN_GYM_8", "PLOWZER", "EARTHQUAKE") => "MUD_SLAP",
                    ("MN_GYM_8", "RIMEGUARD", "COUNTER") => "BARRIER",
                    ("MN_GYM_8", "VERNACAPE", "GIGA_DRAIN") => "MIST",
                    ("MN_LODE_CHIEF", "WRECKQUIEM", "HYDRO_PUMP") => "METAL_CLAW",
                    ("MN_HALDEN_FIRST", "KNOTITAN", "OUTRAGE") => "DRAGONBREATH",
                    ("MN_CHAMPION", "BEETYNAMO", "SYNTHESIS") => "GROWTH",
                    _ => continue,
                };
                m.name = replacement.into();
                m.current_pp = data
                    .moves
                    .get(replacement)
                    .context("missing campaign move")?
                    .pp;
            }
        }
        Ok(team)
    }
}
