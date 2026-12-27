//! First-journey opponent craft. Operates only on the prepared battle copy:
//! stored trainer identities, received prizes, story battles, and previous
//! in-progress teams remain intact.

use anyhow::{Context, Result, ensure};
use crystal_core::models::{LearnedMove, Trainer};

use crate::GameDataSet;

struct Lesson {
    trainer: &'static str,
    species: &'static str,
    level: u8,
    moves: &'static [&'static str],
}

const LESSONS: &[Lesson] = &[
    // Remove learned-later Bide; retain the relay practice role.
    Lesson {
        trainer: "MN_REED_RELAY",
        species: "WRIGGLET",
        level: 14,
        moves: &["BUBBLE", "FURY_CUTTER", "LEECH_LIFE", "DEFENSE_CURL"],
    },
    // Replace learned-later Scary Face with the native opening defense lesson.
    Lesson {
        trainer: "MN_ICE_ENFORCER",
        species: "LEECHIMP",
        level: 13,
        moves: &["LEER", "WATER_GUN", "THIEF", "LEECH_LIFE"],
    },
    // Powder Snow is the available Ice move rather than early Ice Shard.
    Lesson {
        trainer: "MN_ICE_ENFORCER",
        species: "PUCKLET",
        level: 14,
        moves: &["POWDER_SNOW", "HEADBUTT", "RAPID_SPIN", "ROCK_SMASH"],
    },
    // Remove premature Bide and use the existing Bug attack.
    Lesson {
        trainer: "MN_ICE_ENFORCER",
        species: "WRIGGLET",
        level: 15,
        moves: &["WATER_GUN", "DEFENSE_CURL", "HATCH_CLOUD", "LEECH_LIFE"],
    },
    // Keep the prize lesson; Quick Attack is learned later.
    Lesson {
        trainer: "MN_GYM_3",
        species: "PIPULSE",
        level: 16,
        moves: &["THUNDERPUNCH", "POUND", "FOCUS_ENERGY", "ROCK_SMASH"],
    },
    // Steel defense theme without redundant Protect and rain.
    Lesson {
        trainer: "MN_GYM_4",
        species: "TROLLURE",
        level: 24,
        moves: &["METAL_CLAW", "WATER_PULSE", "HARDEN", "SWIFT"],
    },
    // Detect replaces the unavailable Light Screen.
    Lesson {
        trainer: "MN_GYM_5",
        species: "DEEPULSE",
        level: 22,
        moves: &["PSYBEAM", "GUST", "DETECT", "SWIFT"],
    },
    // Ace covers rock and ice with the taught Steel Wing; retain flying and Roar.
    Lesson {
        trainer: "MN_GYM_5",
        species: "SILOHAWK",
        level: 30,
        moves: &["PECK", "FAINT_ATTACK", "STEEL_WING", "ROAR"],
    },
    // Rain lead sets weather; ace silk slows opposing fast partners instead of resetting it.
    Lesson {
        trainer: "MN_GYM_6",
        species: "HATCHRUSH",
        level: 29,
        moves: &["WATER_GUN", "SIGNAL_BEAM", "QUICK_ATTACK", "SILK_STITCH"],
    },
    // Use both of its STAB types and a seed/growth lead without weakening its own Water move.
    Lesson {
        trainer: "MN_GYM_7",
        species: "ZIZALITH",
        level: 38,
        moves: &["MEGA_DRAIN", "BUBBLEBEAM", "LEECH_SEED", "GROWTH"],
    },
    // Modest special Grass STAB plus signature flower dance; no redundant Sweet Scent.
    Lesson {
        trainer: "MN_GYM_7",
        species: "CYPRIELLE",
        level: 36,
        moves: &["MEGA_DRAIN", "SLIPPER_WALTZ", "CONFUSION", "STUN_SPORE"],
    },
    // Legal special defense lesson, not above-level Light Screen.
    Lesson {
        trainer: "MN_GYM_8",
        species: "LUTEBRISK",
        level: 35,
        moves: &["ICY_WIND", "SURF", "BODY_SLAM", "AMNESIA"],
    },
    // Counter is naturally available at this level and matches the guide warning.
    Lesson {
        trainer: "MN_GYM_8",
        species: "RIMEGUARD",
        level: 42,
        moves: &["ICE_PUNCH", "VITAL_THROW", "STRENGTH", "COUNTER"],
    },
    // Keep Reed as a switch punisher using available Pursuit.
    Lesson {
        trainer: "MN_REED_STPAUL",
        species: "VANECHICK",
        level: 18,
        moves: &["PURSUIT", "STEEL_WING", "WING_ATTACK", "ROAR"],
    },
    // Tail Whip before the later Screech lesson.
    Lesson {
        trainer: "MN_REED_MINE",
        species: "CROOKVEIL",
        level: 31,
        moves: &["SLASH", "QUICK_ATTACK", "FAINT_ATTACK", "TAIL_WHIP"],
    },
    // Haze is learned later; Protect is an available tool.
    Lesson {
        trainer: "MN_REED_MINE",
        species: "PUPUMP",
        level: 33,
        moves: &["SIGNAL_BEAM", "BUBBLEBEAM", "ACID", "PROTECT"],
    },
    // Rain team lead with legal Acid
    Lesson {
        trainer: "MN_LODE_CHIEF",
        species: "PUPUMP",
        level: 35,
        moves: &["RAIN_DANCE", "BUBBLEBEAM", "SIGNAL_BEAM", "ACID"],
    },
    // Bite at this level rather than Crunch
    Lesson {
        trainer: "MN_LODE_CHIEF",
        species: "LEECHURGE",
        level: 36,
        moves: &["SURF", "BITE", "HAZE", "SCARY_FACE"],
    },
    // Signature ghost, steel and water flow; no late Wreck Bell.
    Lesson {
        trainer: "MN_LODE_CHIEF",
        species: "WRECKQUIEM",
        level: 38,
        moves: &["WRAITH_HOOK", "IRON_HEAD", "SURF", "RAIN_DANCE"],
    },
    // Signature Decoy Dash with priority and available defense drop.
    Lesson {
        trainer: "MN_REED_BOUNDARY",
        species: "CROOKVEIL",
        level: 36,
        moves: &["TAIL_WHIP", "SLASH", "QUICK_ATTACK", "DECOY_DASH"],
    },
    // Legal Dark STAB; punish switches without premature Crunch.
    Lesson {
        trainer: "MN_REED_BOUNDARY",
        species: "SILOHAWK",
        level: 36,
        moves: &["DRILL_PECK", "FAINT_ATTACK", "PURSUIT", "STEEL_WING"],
    },
    // Disrupt setup instead of learned-later Pain Split.
    Lesson {
        trainer: "MN_REED_BOUNDARY",
        species: "HAULGEIST",
        level: 37,
        moves: &["SHADOW_BALL", "SMOG", "IRON_TAIL", "HAZE"],
    },
    // Lead chip with its own two STAB types; Crunch not yet learned.
    Lesson {
        trainer: "MN_LEAGUE_1",
        species: "BARRICANT",
        level: 38,
        moves: &["PIN_MISSILE", "POISON_JAB", "PROTECT", "TOXIC"],
    },
    // Break a defense wall through Screech, not unavailable Swords Dance and Crabhammer.
    Lesson {
        trainer: "MN_LEAGUE_1",
        species: "TRAPNACK",
        level: 39,
        moves: &["X_SCISSOR", "IRON_HEAD", "SURF", "SCREECH"],
    },
    // Special wing attacker with a legal Gale Arc signature, no unsupported Baton Pass.
    Lesson {
        trainer: "MN_LEAGUE_1",
        species: "DAKOTASKIP",
        level: 40,
        moves: &["SIGNAL_BEAM", "GALE_ARC", "AGILITY", "PROTECT"],
    },
    // Sand/Reflect supports the rock and steel cohort.
    Lesson {
        trainer: "MN_LEAGUE_2",
        species: "BANDRAKE",
        level: 39,
        moves: &["SANDSTORM", "ROCK_SLIDE", "REFLECT", "PSYCHIC_M"],
    },
    // Do not charge Solar Beam under Flint's own sand.
    Lesson {
        trainer: "MN_LEAGUE_2",
        species: "BURROOT",
        level: 40,
        moves: &["GIGA_DRAIN", "SYNTHESIS", "EARTHQUAKE", "GROWTH"],
    },
    // Signature physical ghost, available defense break.
    Lesson {
        trainer: "MN_LEAGUE_3",
        species: "DOUBLEHEX",
        level: 40,
        moves: &["IRON_HEAD", "SHADOW_BALL", "WRAITH_HOOK", "SCREECH"],
    },
    // Ghost/Fairy disruption without learned-later Destiny Bond and Pain Split.
    Lesson {
        trainer: "MN_LEAGUE_3",
        species: "MITWIST",
        level: 41,
        moves: &["SHADOW_BALL", "DEW_CHIME", "CONFUSE_RAY", "PROTECT"],
    },
    // PP pressure without a self-damaging sandstorm.
    Lesson {
        trainer: "MN_LEAGUE_3",
        species: "FLOURGEIST",
        level: 41,
        moves: &["SPITE", "SHADOW_BALL", "BODY_SLAM", "THUNDERPUNCH"],
    },
    // Retain its signature mirror play; use available Wing Attack.
    Lesson {
        trainer: "MN_LEAGUE_3",
        species: "PRAIRONDO",
        level: 42,
        moves: &["BODY_SLAM", "MIRROR_MOVE", "WING_ATTACK", "EARTHQUAKE"],
    },
    // Halden's pike is now Water/Steel throughout the evolved line; use its
    // naturally learned Steel STAB instead of the obsolete Fighting attack.
    Lesson {
        trainer: "MN_HALDEN_FIRST",
        species: "PIKEMAN",
        level: 41,
        moves: &["WATERFALL", "IRON_TAIL", "CRUNCH", "SURF"],
    },
    // Rain finish and native Ridge Coil, not late Outrage.
    Lesson {
        trainer: "MN_HALDEN_FIRST",
        species: "BARBELISK",
        level: 43,
        moves: &["WATERFALL", "DRAGONBREATH", "RIDGE_COIL", "RAIN_DANCE"],
    },
    // Growth/light screen lead; no two-turn Solar Beam without sun.
    Lesson {
        trainer: "MN_CHAMPION",
        species: "BEETYNAMO",
        level: 42,
        moves: &["GIGA_DRAIN", "THUNDERBOLT", "GROWTH", "LIGHT_SCREEN"],
    },
    // Physical breaker with priority-reading Detect and legal Encore.
    Lesson {
        trainer: "MN_CHAMPION",
        species: "GREYTAG",
        level: 43,
        moves: &["DOUBLE_EDGE", "DETECT", "DOUBLE_KICK", "ENCORE"],
    },
    // Both Fire and Water STAB, native Wake Split; no redundant Fire Blast.
    Lesson {
        trainer: "MN_CHAMPION",
        species: "CROSSPOUT",
        level: 43,
        moves: &["COUNTER", "FLAMETHROWER", "WAKE_SPLIT", "FAINT_ATTACK"],
    },
    // Mixed aquatic offense using level-appropriate Water moves.
    Lesson {
        trainer: "MN_CHAMPION",
        species: "MUSKETUNGE",
        level: 44,
        moves: &["CRUNCH", "IRON_HEAD", "WATERFALL", "SURF"],
    },
    // Steel signature and available dragon coverage; no late Outrage.
    Lesson {
        trainer: "MN_CHAMPION",
        species: "TACONARCH",
        level: 48,
        moves: &["EARTHQUAKE", "DRAGONBREATH", "MAGNETIC_RAIL", "ROCK_SLIDE"],
    },
    // Bell opens with speed disruption and strong physical Normal STAB.
    // The poisonous snake no longer learns the wreck-themed Ghost signature;
    // Headbutt pairs with Glare without weakening the story battle.
    Lesson {
        trainer: "MN_RADIO_BELL",
        species: "CASTANAKE",
        level: 36,
        moves: &["PURSUIT", "POISON_JAB", "HEADBUTT", "GLARE"],
    },
    // Ice fighter with its signature and useful fighting coverage.
    Lesson {
        trainer: "MN_RADIO_BELL",
        species: "FENCICLE",
        level: 37,
        moves: &["RINK_CHECK", "ICE_PUNCH", "BARRIER", "VITAL_THROW"],
    },
    // Unnerving ghost without an extra trap in a long required dungeon.
    Lesson {
        trainer: "MN_RADIO_BELL",
        species: "CROWSCARE",
        level: 38,
        moves: &["WRAITH_HOOK", "FAINT_ATTACK", "CONFUSE_RAY", "SHADOW_BALL"],
    },
    // Guard reads like a rock-smelting worker, not two Steel attacks.
    Lesson {
        trainer: "MN_BASIN_GUARD",
        species: "PELLETOR",
        level: 36,
        moves: &["FLAME_WHEEL", "LEER", "ROCK_SLIDE", "IRON_TAIL"],
    },
    // Electric control room with Poison coverage and protection.
    Lesson {
        trainer: "MN_BASIN_WATCH",
        species: "CANALARM",
        level: 38,
        moves: &["LIGHT_SCREEN", "FALLS_VOLT", "SLUDGE", "THUNDERBOLT"],
    },
    // Lock keeper has Water utility rather than repeated Bug/Steel attacks.
    Lesson {
        trainer: "MN_BASIN_KEEPER",
        species: "TRAPNACK",
        level: 37,
        moves: &["X_SCISSOR", "IRON_HEAD", "SURF", "PROTECT"],
    },
    // Industrial Ghost/Poison partner has both STABs and removes setup.
    Lesson {
        trainer: "MN_BASIN_FOREMAN",
        species: "HAULGEIST",
        level: 38,
        moves: &["SLUDGE", "HAZE", "SHADOW_BALL", "IRON_TAIL"],
    },
    // Fair quick-attack lesson and real Fire STAB.
    Lesson {
        trainer: "MN_FAIR_MIDWAY_A_TRAINER",
        species: "PIPCORN",
        level: 23,
        moves: &["EMBER", "QUICK_ATTACK", "ENCORE", "FOCUS_ENERGY"],
    },
    // Smoky midway opponent.
    Lesson {
        trainer: "MN_FAIR_MIDWAY_B_TRAINER",
        species: "PIPCORN",
        level: 23,
        moves: &["COLD_SMOKE", "QUICK_ATTACK", "GROWL", "PROTECT"],
    },
    // Bolder physical fair challenger, no Bide.
    Lesson {
        trainer: "MN_FAIR_PRETZEL_TRAINER",
        species: "PIPCORN",
        level: 23,
        moves: &["EMBER", "HEADBUTT", "FOCUS_ENERGY", "QUICK_ATTACK"],
    },
    // Show-ring weather lesson.
    Lesson {
        trainer: "MN_FAIR_SHOW_TRAINER",
        species: "PIPCORN",
        level: 23,
        moves: &["COLD_SMOKE", "QUICK_ATTACK", "ENCORE", "SUNNY_DAY"],
    },
    // Different fair coverage, no repetitive stall.
    Lesson {
        trainer: "MN_FAIR_WEST_TRAINER",
        species: "PIPCORN",
        level: 23,
        moves: &["EMBER", "QUICK_ATTACK", "ROCK_SMASH", "GROWL"],
    },
    // More than a single attack on the early route.
    Lesson {
        trainer: "MN_R05_T03",
        species: "FLOSSAIL",
        level: 21,
        moves: &["ACID", "TACKLE", "POISONPOWDER", "COTTON_SPORE"],
    },
    // Forager uses wind, pollen and silk.
    Lesson {
        trainer: "MN_R07_T02",
        species: "FLOSSAIL",
        level: 26,
        moves: &["GUST", "ACID", "SILK_STITCH", "COTTON_SPORE"],
    },
    // Alternate woodland set, fewer repeated powders.
    Lesson {
        trainer: "MN_R07_T03",
        species: "FLOSSAIL",
        level: 26,
        moves: &["GUST", "ACID", "POISONPOWDER", "GROWTH"],
    },
    // Late optional route set with real damage.
    Lesson {
        trainer: "MN_R14_T02",
        species: "FLOSSAIL",
        level: 30,
        moves: &["GUST", "ACID", "STUN_SPORE", "GROWTH"],
    },
    // Support can attack now; Future Sight alone was excessively passive.
    Lesson {
        trainer: "MN_DULUTH_X_T06",
        species: "JOTLET",
        level: 42,
        moves: &["PSYBEAM", "REFLECT", "ENCORE", "LIGHT_SCREEN"],
    },
];

/// The upgrade is intentionally scoped to the Basin campaign. It does not
/// alter collection-scaling or rematch rules, or any starter-choice party.
/// Every new move must be available at the actual lowered Journey level,
/// or in the species' native machine lessons (not just the authored level).
pub(crate) fn applies(data: &GameDataSet, id: &str) -> bool {
    data.competitive_battles
        && !data.minnesota_trainer_scaling
        && !data.trainer_rematches
        && data.maps.contains_key("MnBoundaryIntake")
        && (id == "MN_GYM_1" || LESSONS.iter().any(|lesson| lesson.trainer == id))
}

pub(crate) fn prepare(data: &GameDataSet, team: &mut Trainer) -> Result<bool> {
    if !applies(data, &team.trainer_id) {
        return Ok(false);
    }
    let mut changed = false;
    for slot in &mut team.party {
        let Some(lesson) = LESSONS.iter().find(|lesson| {
            lesson.trainer == team.trainer_id
                && lesson.species == slot.species
                && lesson.level == slot.level
        }) else {
            continue;
        };
        let learned = data
            .learnsets
            .get(&slot.species)
            .context("battle lesson learnset")?;
        let profile = data
            .pokemon
            .get(&slot.species)
            .context("battle lesson species")?;
        let mut moves = Vec::new();
        for &name in lesson.moves {
            ensure!(
                learned
                    .iter()
                    .any(|row| row.0 <= slot.level && row.1 == name)
                    || profile.tmhm_learnset.iter().any(|m| m == name),
                "unavailable battle lesson {}/{name} at {}",
                slot.species,
                slot.level
            );
            let definition = data.moves.get(name).context("battle lesson move")?;
            moves.push(LearnedMove {
                name: name.into(),
                current_pp: definition.pp,
                pp_ups: 0,
            });
        }
        slot.moves = moves;
        changed = true;
    }
    // A fixed 10 HP berry is disproportionately large at level six.
    // Keep Varel's item lesson at level eight and above; beginners who arrive
    // with a small party don't have to drain an extra half-health bar.
    if team.trainer_id == "MN_GYM_1" {
        if let Some(ace) = team.party.last_mut() {
            if ace.species == "CROOKIT" && ace.level <= 7 && ace.item.as_deref() == Some("BERRY") {
                ace.item = None;
                changed = true;
            }
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::{
        battle::{
            start::{TrainerBattleStartStatus, materialize_trainer_party},
            turn::BattleCombatState,
        },
        models::{Dv, LearnedMove},
        random::BattleRandomSource,
        state::GameState,
    };

    struct Seed(u32);
    impl BattleRandomSource for Seed {
        fn battle_random_byte(&mut self) -> u8 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 24) as u8
        }
    }

    #[test]
    #[ignore = "requires CRYSTAL_MINNESOTA_BATTLE_TEST_PACK"]
    fn all_explicit_battle_lessons_match_active_dex_and_installed_trainers() -> Result<()> {
        let path =
            std::env::var_os("CRYSTAL_MINNESOTA_BATTLE_TEST_PACK").context("Northstar pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        // The compiled source pack does not include script-only runtime
        // trainer overlays (such as Radio Bell). Validate every explicit
        // move against the same effective species projection as native play,
        // regardless of whether that trainer exists in the raw dictionary.
        let mut data = pack.data().clone();
        crate::lakecountry_lessons::apply(&mut data);
        data.normalize_northstar_species();
        data.materialize_quality_creature_progression()?;
        data.materialize_dex_balance()?;
        let mut checked = 0;
        let mut keys = std::collections::BTreeSet::new();
        for lesson in LESSONS {
            ensure!(
                keys.insert((lesson.trainer, lesson.species, lesson.level)),
                "duplicate explicit battle lesson {} / {} / {}",
                lesson.trainer,
                lesson.species,
                lesson.level
            );
            let learned = data
                .learnsets
                .get(lesson.species)
                .with_context(|| format!("lesson learnset {}", lesson.species))?;
            let profile = data
                .pokemon
                .get(lesson.species)
                .with_context(|| format!("lesson species {}", lesson.species))?;
            ensure!(
                lesson.moves.len() == 4,
                "missing explicit battle moves {}",
                lesson.trainer
            );
            let mut move_ids = std::collections::BTreeSet::new();
            for &name in lesson.moves {
                ensure!(
                    move_ids.insert(name) && data.moves.contains_key(name),
                    "missing or duplicate move {}/{name}",
                    lesson.trainer
                );
                ensure!(
                    learned
                        .iter()
                        .any(|row| row.0 <= lesson.level && row.1 == name)
                        || profile.tmhm_learnset.iter().any(|m| m == name),
                    "unavailable explicit battle lesson {} / {} / {name} at {}",
                    lesson.trainer,
                    lesson.species,
                    lesson.level
                );
                checked += 1;
            }
        }
        assert_eq!(checked, LESSONS.len() * 4);
        eprintln!(
            "validated {} explicit lessons / {checked} moves against the active Dex",
            LESSONS.len()
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires CRYSTAL_MINNESOTA_BATTLE_TEST_PACK"]
    fn northstar_battle_quality_effective_teams_and_legacy_saves() -> Result<()> {
        let path =
            std::env::var_os("CRYSTAL_MINNESOTA_BATTLE_TEST_PACK").context("Northstar pack")?;
        let pack = crate::read_verified_compiled_game_pack(path)?;
        let data = pack.data();
        let mut state = GameState::reset_wram_for_new_game();
        assert!(state.storage.party.add_pokemon(data.create_pokemon(
            "BIRCHIT",
            5,
            Dv::default(),
        )?));
        state.sync_party_from_storage();
        let mut checked = 0;
        for id in [
            "MN_GYM_1",
            "MN_GYM_3",
            "MN_GYM_4",
            "MN_GYM_5",
            "MN_GYM_6",
            "MN_GYM_7",
            "MN_GYM_8",
            "MN_REED_MINE",
            "MN_REED_BOUNDARY",
            "MN_LEAGUE_1",
            "MN_LEAGUE_2",
            "MN_LEAGUE_3",
            "MN_HALDEN_FIRST",
            "MN_CHAMPION",
        ] {
            let old = data.trainers.get(id).context(id)?;
            let mut legacy = old.clone();
            if let Some(journey) = data.journey_team(id) {
                legacy = journey.prepare(data, old)?;
                crate::journey_lessons::adjust(data, old, &mut legacy);
            } else if let Some(lesson) = data.opening_battle(id) {
                lesson.prepare(data, &mut legacy, lesson.ace(&state.storage.party))?;
            }
            crate::gym_specialties::prepare(data, &mut legacy)?;
            let mut revised = legacy.clone();
            assert!(prepare(data, &mut revised)?, "{id} was unchanged");
            let make = |trainer: &Trainer| {
                materialize_trainer_party(
                    trainer,
                    &data.pokemon,
                    &data.learnsets,
                    &data.moves,
                    &data.growth_rates,
                )
                .map_err(|e| anyhow::anyhow!("{e}"))
            };
            let old_party = make(&legacy)?;
            let new_party = make(&revised)?;
            let request = data
                .maps
                .values()
                .flat_map(|room| &room.scripted_trainer_battles)
                .find(|entry| entry.request.trainer_id == id)
                .with_context(|| format!("missing trainer script {id}"))?
                .request
                .clone();
            let TrainerBattleStartStatus::Started(native) =
                data.trainer_battle_start(&state, request.clone())?
            else {
                anyhow::bail!("battle did not start {id}")
            };
            assert_eq!(
                native
                    .enemy_party
                    .iter()
                    .map(|p| (&p.species.id, p.level, &p.moves))
                    .collect::<Vec<_>>(),
                new_party
                    .iter()
                    .map(|p| (&p.species.id, p.level, &p.moves))
                    .collect::<Vec<_>>()
            );
            for expected in [&old_party, &new_party] {
                data.validate_saved_trainer_enemy_party_for_player(
                    old,
                    expected,
                    &expected[0],
                    &request.source_script,
                    &state.storage.party,
                )?;
            }
            for (before, after) in old_party.iter().zip(&new_party) {
                assert_eq!(
                    (&before.species.id, before.level, before.dvs),
                    (&after.species.id, after.level, after.dvs)
                );
                if id != "MN_GYM_1" {
                    assert_eq!(before.item, after.item);
                }
            }
            if id == "MN_GYM_1" {
                assert!(legacy.party.last().unwrap().item.is_some());
                assert!(revised.party.last().unwrap().item.is_none());
            }
            if id == "MN_CHAMPION" {
                // Against a visible Fire weakness, the actual champion's
                // Crosspout has a legal Water attack and uses it. The planner
                // gets only Tackle in the player's observed move list.
                let cross = new_party
                    .iter()
                    .find(|p| p.species.id == "CROSSPOUT")
                    .unwrap();
                let mut opponent = data.create_pokemon("PELLETOR", 43, Dv::default())?;
                opponent.moves = vec![LearnedMove {
                    name: "TACKLE".into(),
                    current_pp: data.moves["TACKLE"].pp,
                    pp_ups: 0,
                }];
                opponent.hp = 45.min(opponent.max_hp);
                let mut combat = BattleCombatState::new(opponent, cross.clone());
                combat.player_used_moves = vec!["TACKLE".into()];
                let before = combat.clone();
                for seed in [1, 13, 42, 157] {
                    let selected = data.select_trainer_enemy_move_for_class(
                        &combat,
                        "CHAMPION",
                        0,
                        &mut Seed(seed),
                    )?;
                    assert_eq!(combat.enemy.moves[selected.slot].name, "WAKE_SPLIT");
                }
                assert_eq!(combat, before, "planning must not mutate the live turn");
            }
            checked += 1;
        }
        println!(
            "battle quality: {checked} effective trainers rebuilt through native start; both complete save variants accepted"
        );
        Ok(())
    }

    #[test]
    fn northstar_battle_quality_distinct_specialist_profiles() {
        use crate::TrainerBattleProfile::{self, *};
        for (class, expected) in [
            ("MN_ELITE_FERN", Setup),
            ("MN_ELITE_HALDEN", Offensive),
            ("MN_ICE_BELL", Disruption),
            ("MN_RIVAL_REED", Switching),
            ("MN_VAR_FIELD_RANGER", Switching),
            ("MN_VAR_TUNNEL_ENGINEER", Setup),
            ("MN_VAR_ICE_ANGLER", Endurance),
            ("MN_VAR_SMELTER", Offensive),
            ("MN_VAR_BEEKEEPER", Disruption),
        ] {
            assert_eq!(TrainerBattleProfile::for_class(class), expected);
        }
    }
}
