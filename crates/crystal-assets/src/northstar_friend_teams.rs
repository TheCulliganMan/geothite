//! Lena's trail portraits and six field teams, keyed to the original Winona choice.

use anyhow::{Context, Result, ensure};
use crystal_core::models::{Dv, TrainerPartyPokemon};

use crate::northstar_battle_balance::{self, AuthoredMember};
use crate::northstar_regional_roster::RegionalRoster;
use crate::{CompiledGamePack, minnesota_native_npc, northstar_friend};

pub(super) const TRAINER_CLASS: &str = "MN_TRAIL_PHOTOGRAPHER";
pub(super) const SPRITE: &str = "SPRITE_MN_TRAIL_PHOTOGRAPHER";
const ART: &str = include_str!(
    "../../../planning/minnesota/npcs/regional-trainers-v01/field-repairs/11-trail-photographer/native-pixels-v2.json"
);

// The original event survives boxing, evolution and research gifts.
pub(super) const CHOICES: [(&str, &str); 3] = [
    ("EVENT_MN_WINONA_CHIKORITA", "KINDLIT"),
    ("EVENT_MN_WINONA_CYNDAQUIL", "BIRCHIT"),
    ("EVENT_MN_WINONA_TOTODILE", "POUCHID"),
];

// Lena keeps every find from the farm through the League.
// Resolve the most advanced eligible form from the active roster.
const FAMILIES: [&str; 5] = ["GREYTAG", "BANKWING", "PADDARRAY", "TRAPNACK", "REVERLOON"];
const LEVELS: [(u8, &[u8]); 6] = [
    (8, &[6]),
    (16, &[14, 13]),
    (28, &[26, 25, 27]),
    (38, &[36, 35, 35, 34]),
    (47, &[45, 44, 44, 44, 45]),
    (60, &[59, 57, 57, 58, 58]),
];

pub(super) fn trainer_id(stage: &str, partner: &str) -> String {
    format!("MN_JOSIE_{}_{partner}", stage.to_ascii_uppercase())
}

/// Adds Lena's private class, matching artwork and starter-specific teams.
/// Rejects occupied identities, missing assets, inactive partners and illegal moves.
pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    ensure!(
        !pack.data.trainer_class_names.contains_key(TRAINER_CLASS)
            && !pack.data.sprite_palette_defaults.contains_key(SPRITE),
        "Lena's trainer class or field sprite is occupied"
    );
    for (path, bytes) in minnesota_native_npc::compile_with_alpha(ART)? {
        ensure!(
            !pack.runtime_files.contains_key(&path),
            "occupied Lena art {path}"
        );
        pack.runtime_files.insert(path, bytes);
    }
    pack.data.sprite_palette_defaults.insert(SPRITE.into(), 0);
    pack.data
        .trainer_class_names
        .insert(TRAINER_CLASS.into(), "FRIEND".into());

    // Reuse native type-aware battle AI and rewards, with no trainer bag.
    let mut template = pack
        .data
        .trainers
        .trainers
        .values()
        .find(|t| t.trainer_class == "COOLTRAINERF")
        .context("native trainer AI for Lena")?
        .clone();
    let dvs = template.party.first().context("trainer DVs")?.dvs;
    template.name = "LENA".into();
    template.trainer_class = TRAINER_CLASS.into();
    template.items.clear();
    template.win_quote.clear();
    template.lose_quote.clear();
    let roster = RegionalRoster::current()?;
    let mut number = 0;
    for (stop, (ace, levels)) in northstar_friend::STOPS[2..].iter().zip(LEVELS) {
        template.party = FAMILIES
            .iter()
            .zip(levels)
            .map(|(family, &level)| member(pack, &roster, family, level, dvs))
            .collect::<Result<_>>()?;
        for (flag, partner) in CHOICES {
            let id = trainer_id(stop.name, partner);
            let constants = &pack.data.story_event_script_constants.global;
            ensure!(
                constants.contains_key(flag) && !constants.contains_key(&id),
                "missing starter choice or occupied trainer {id}"
            );
            let family = match partner {
                "KINDLIT" => "BOREALYNX",
                "BIRCHIT" => "VOYAGEAR",
                "POUCHID" => "CYPRIELLE",
                _ => anyhow::bail!("unknown Winona partner {partner}"),
            };
            let mut trainer = template.clone();
            trainer.trainer_id.clone_from(&id);
            trainer.party.push(member(pack, &roster, family, ace, dvs)?);
            pack.data.trainers.insert(trainer)?;
            number += 1;
            pack.data
                .story_event_script_constants
                .global
                .insert(id, number);
        }
    }
    Ok(())
}

fn member(
    pack: &CompiledGamePack,
    roster: &RegionalRoster,
    family: &str,
    level: u8,
    dvs: Dv,
) -> Result<TrainerPartyPokemon> {
    let species = roster.target(pack, family, Some(level))?;
    // Keep the opening priority lesson and the ace's elemental attack even
    // after they would have fallen out of the four most recent level moves.
    let (item, moves) = match species.as_str() {
        "GREYTAG" => {
            let dash = if level >= 50 {
                "EXTREMESPEED"
            } else {
                "QUICK_ATTACK"
            };
            let hit = if level >= 37 { "DOUBLE_EDGE" } else { "SLAM" };
            ("PINK_BOW", [dash, "ENCORE", "LOW_KICK", hit])
        }
        "PADDARRAY" => {
            let spark = if level >= 42 { "THUNDERBOLT" } else { "SPARK" };
            let beam = if level >= 51 { "PSYCHIC_M" } else { "PSYBEAM" };
            ("MAGNET", ["THUNDER_WAVE", "WATER_GUN", beam, spark])
        }
        "TRAPNACK" if level >= 42 => {
            let setup = if level >= 47 {
                "SWORDS_DANCE"
            } else {
                "SCREECH"
            };
            (
                "SILVERPOWDER",
                [setup, "IRON_TAIL", "CRABHAMMER", "X_SCISSOR"],
            )
        }
        "REVERLOON" => {
            let water = if level >= 48 {
                "HYDRO_PUMP"
            } else {
                "BUBBLEBEAM"
            };
            ("SPELL_TAG", ["SING", "CONFUSE_RAY", "SHADOW_BALL", water])
        }
        "BOREALYNX" => {
            let fire = if level >= 40 {
                "FLAMETHROWER"
            } else {
                "FLAME_WHEEL"
            };
            ("CHARCOAL", ["QUICK_ATTACK", "SLASH", "ICE_BEAM", fire])
        }
        "VOYAGEAR" => {
            let bite = if level >= 40 { "CRUNCH" } else { "BITE" };
            (
                "MYSTIC_WATER",
                ["AQUA_JET", bite, "DRAIN_PUNCH", "WATERFALL"],
            )
        }
        "CYPRIELLE" => (
            "MIRACLE_SEED",
            ["STUN_SPORE", "SYNTHESIS", "SLIPPER_WALTZ", "ENERGY_BALL"],
        ),
        _ => {
            return Ok(TrainerPartyPokemon {
                moves: pack.data.create_pokemon(&species, level, dvs)?.moves,
                species,
                level,
                item: None,
                dvs,
            });
        }
    };
    let plan = AuthoredMember {
        species,
        level,
        moves: moves.map(String::from).into(),
        item: Some(item.into()),
    };
    northstar_battle_balance::build_member(pack, roster, &plan, dvs)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::northstar_friend_reserves;

    #[test]
    fn photographer_has_matching_field_and_battle_art() -> Result<()> {
        let art = minnesota_native_npc::compile_with_alpha(ART)?;
        let stem = crate::trainer_class_portrait(TRAINER_CLASS);
        assert_eq!(SPRITE, format!("SPRITE_{TRAINER_CLASS}"));
        for (folder, dimensions) in [("sprites", (16, 96)), ("trainers", (56, 56))] {
            let path = format!("gfx/{folder}/{stem}.color.png");
            let image = image::load_from_memory(&art[&path])?.into_rgba8();
            assert_eq!(image.dimensions(), dimensions);
            assert!(image.pixels().any(|p| p[3] == 0));
            assert!(image.pixels().any(|p| p[3] == 255));
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires the revised external pack in MN_FRIEND_PACK"]
    fn installed_friend_teams_preserve_choice_and_grow() -> Result<()> {
        let path = PathBuf::from(std::env::var_os("MN_FRIEND_PACK").context("friend pack")?);
        let mut pack = crate::read_verified_compiled_game_pack(path)?;
        pack.data.materialize_trail_names();
        pack.data.minnesota_trainer_scaling = true;
        let data = pack.data();
        let roster = RegionalRoster::current()?;
        for (event, line, element) in [
            (
                "EVENT_MN_WINONA_CHIKORITA",
                ["KINDLIT", "RIMEPELT", "BOREALYNX"],
                "FIRE",
            ),
            (
                "EVENT_MN_WINONA_CYNDAQUIL",
                ["BIRCHIT", "PORTABEAU", "VOYAGEAR"],
                "WATER",
            ),
            (
                "EVENT_MN_WINONA_TOTODILE",
                ["POUCHID", "SLIPPERINA", "CYPRIELLE"],
                "GRASS",
            ),
        ] {
            assert!(CHOICES.contains(&(event, line[0])));
            for (index, stop) in northstar_friend::STOPS[2..].iter().enumerate() {
                let id = trainer_id(stop.name, line[0]);
                let trainer = data.trainers.get(&id).with_context(|| id.clone())?;
                assert_eq!(trainer.name, "LENA");
                assert_eq!(trainer.trainer_class, TRAINER_CLASS);
                assert_eq!(trainer.party.len(), (index + 2).min(6));
                let ace = trainer.party.last().context("counter starter")?;
                assert_eq!(ace.level, [8, 16, 28, 38, 47, 60][index]);
                let form = match ace.level {
                    1..=15 => line[0],
                    16..=35 => line[1],
                    _ => line[2],
                };
                assert_eq!(ace.species, form);
                assert!(
                    ace.moves.iter().any(|m| {
                        let attack = &data.moves[&m.name];
                        attack.power > 1 && attack.move_type == element && m.current_pp > 0
                    }),
                    "{id} lost its {element} attack"
                );
                for level in ace.level..=100 {
                    let mut scaled = data.rematch_trainer_at_ace(trainer, level)?;
                    for member in &scaled.party {
                        assert!(roster.allowed.contains(&member.species));
                        assert!(!matches!(member.species.as_str(), "CROOKIT" | "CROOKVEIL"));
                    }
                    assert!(matches!(
                        scaled.party[0].species.as_str(),
                        "TAPDUCK" | "DARTDUCK" | "GREYTAG"
                    ));
                    let scaled_ace = scaled.party.last_mut().context("scaled counter starter")?;
                    northstar_friend_reserves::ensure_starter_attack(data, scaled_ace)?;
                    assert!(line.contains(&scaled_ace.species.as_str()));
                    assert!(scaled_ace.moves.len() <= 4);
                    assert!(
                        scaled_ace.moves.iter().any(|m| {
                            let attack = &data.moves[&m.name];
                            attack.power > 1 && attack.move_type == element && m.current_pp > 0
                        }),
                        "{id} lost its {element} attack at level {level}"
                    );
                }
            }
        }
        Ok(())
    }
}
