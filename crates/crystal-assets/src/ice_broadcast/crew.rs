//! Native opponents for the pirate radio station. Each has a private trainer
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
        party: &[("WINDHOPPER", 29), ("TRAPNACK", 30)],
        art: include_str!("crew/dax.json"),
    },
    Member {
        name: "TOVA",
        title: "ICE AGENT",
        tactics: "MN_ICE_HQ_OPERATIONS_GUARD",
        party: &[("DEEPULSE", 30), ("CANALARM", 31)],
        art: include_str!("crew/tova.json"),
    },
    Member {
        name: "BELL",
        title: "COMMANDER",
        tactics: "MN_ICE_ENFORCER",
        party: &[("CASTANAKE", 32), ("FENCICLE", 33), ("CROWSCARE", 34), ("SPLITBEAM", 35)],
        art: include_str!("crew/bell.json"),
    },
];

pub(super) fn install(data: &mut GameDataSet, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    for member in CREW {
        // Keep the established ICE battle AI, reward rate and encounter cue.
        let mut trainer = data.trainers.get(member.tactics).context(member.tactics)?.clone();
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
        data.trainer_class_names.insert(class.clone(), member.title.into());
        // Trainer numbers are local to the class. Each new class has one member.
        data.story_event_script_constants.global.insert(id, 1);
        data.sprite_palette_defaults.insert(format!("SPRITE_{class}"), 0);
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
