//! Dax, Tova and Bell each have a private trainer
//! class so the battle and walking sprite resolve to the same artist's sheet.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::models::TrainerPartyPokemon;

use crate::{GameDataSet, minnesota_native_npc};

struct Member {
    name: &'static str,
    title: &'static str,
    tactics: &'static str,
    party: &'static [(&'static str, u8)],
    art: &'static str,
}

const CREW: &[Member] = &[
    Member {
        name: "DAX",
        title: "ICE AGENT",
        tactics: "MN_ICE_HQ_OPERATIONS_GUARD",
        party: &[("WINDHOPPER", 35), ("TRAPNACK", 36)],
        art: include_str!("crew/dax.json"),
    },
    Member {
        name: "TOVA",
        title: "ICE AGENT",
        tactics: "MN_ICE_HQ_OPERATIONS_GUARD",
        party: &[("DEEPULSE", 36), ("CANALARM", 37)],
        art: include_str!("crew/tova.json"),
    },
    Member {
        name: "BELL",
        title: "COMMANDER",
        tactics: "MN_ICE_ENFORCER",
        party: &[
            ("CASTANAKE", 36),
            ("FENCICLE", 37),
            ("CROWSCARE", 38),
            ("SPLITBEAM", 39),
        ],
        art: include_str!("crew/bell.json"),
    },
];

pub(super) fn install(data: &mut GameDataSet, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    // Keep the shared uniforms and battle lines of the two organizations.
    // Assign the next local numbers after the Basin GRUNTM roster.
    for (id, name, template, party, number) in [
        (
            "MN_RADIO_PAX",
            "PAX",
            "MN_ICE_HQ_OPERATIONS_GUARD",
            [("CINDORE", 34), ("LEECHURGE", 35)],
            65,
        ),
        (
            "MN_RADIO_ROOK",
            "ROOK",
            "MN_ICE_HQ_RELAY_PATROL",
            [("SILOHAWK", 35), ("PLOWZER", 36)],
            66,
        ),
        (
            "MN_BASIN_GUARD",
            "GRIT",
            "MN_LODE_COURIER",
            [("PELLETOR", 36), ("BRACLAW", 37)],
            67,
        ),
        (
            "MN_BASIN_FOREMAN",
            "RUSK",
            "MN_LODE_FOREMAN",
            [("PLOWZER", 37), ("HAULGEIST", 38)],
            68,
        ),
        (
            "MN_RADIO_MOSS",
            "MOSS",
            "MN_ICE_HQ_OPERATIONS_GUARD",
            [("HAULGEIST", 36), ("LATCHQUILL", 37)],
            69,
        ),
        (
            "MN_BASIN_WATCH",
            "WICK",
            "MN_LODE_COURIER",
            [("JIGLET", 37), ("CANALARM", 38)],
            70,
        ),
        (
            "MN_BASIN_KEEPER",
            "VALE",
            "MN_LODE_COURIER",
            [("TRAPNACK", 37), ("DEEPULSE", 38)],
            71,
        ),
    ] {
        let mut trainer = data.trainers.get(template).context(template)?.clone();
        let dvs = trainer.party.first().context("crew DVs")?.dvs;
        trainer.trainer_id = id.into();
        trainer.name = name.into();
        trainer.win_quote.clear();
        trainer.lose_quote.clear();
        trainer.party.clear();
        for (species, level) in party {
            ensure!(
                data.minnesota_dex_members().any(|s| s == species),
                "inactive partner {species}"
            );
            trainer.party.push(TrainerPartyPokemon {
                species: species.into(),
                level,
                item: None,
                dvs,
                moves: data.create_pokemon(species, level, dvs)?.moves,
            });
        }
        data.trainers.insert(trainer)?;
        data.story_event_script_constants
            .global
            .insert(id.into(), number);
    }
    for member in CREW {
        // Keep the established ICE battle AI, reward rate and encounter cue.
        let mut trainer = data
            .trainers
            .get(member.tactics)
            .context(member.tactics)?
            .clone();
        let dvs = trainer.party.first().context("ICE trainer DVs")?.dvs;
        let class = format!("MN_ICE_{}", member.name);
        let id = format!("MN_RADIO_{}", member.name);
        trainer.trainer_class.clone_from(&class);
        trainer.trainer_id.clone_from(&id);
        trainer.name = member.name.into();
        trainer.win_quote.clear();
        trainer.lose_quote.clear();
        trainer.party.clear();
        for &(species, level) in member.party {
            ensure!(
                data.minnesota_dex_members().any(|s| s == species),
                "missing regional partner {species}"
            );
            trainer.party.push(TrainerPartyPokemon {
                species: species.into(),
                level,
                item: None,
                moves: data.create_pokemon(species, level, dvs)?.moves,
                dvs,
            });
        }
        data.trainers.insert(trainer)?;
        data.trainer_class_names
            .insert(class.clone(), member.title.into());
        // Trainer numbers are local to the class. Each new class has one member.
        data.story_event_script_constants.global.insert(id, 1);
        data.sprite_palette_defaults
            .insert(format!("SPRITE_{class}"), 0);
        let art = minnesota_native_npc::compile_with_alpha(member.art).context(member.name)?;
        let stem = class.to_ascii_lowercase();
        ensure!(
            art.contains_key(&format!("gfx/trainers/{stem}.color.png")),
            "incorrect character sheet for {class}"
        );
        files.extend(art);
    }
    Ok(())
}
