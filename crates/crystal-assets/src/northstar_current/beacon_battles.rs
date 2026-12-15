//! Beacon's road teams, regional habitats, rematch circuit and training rewards.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::battles;
use super::ecology::{self, Habitat};
use crate::minnesota_runtime_policy::SHORE_TRAINING;
use crate::northstar_battle_balance::AuthoredMember;
use crate::{CompiledGamePack, ModpackAudioManifest, minnesota_music, northstar_score};

const SOURCE: &str = "revisions/beacon-v01";

fn teams(source: &Path) -> Result<BTreeMap<String, Vec<AuthoredMember>>> {
    let plans = fs::read(source.join("battles.json"))?;
    Ok(serde_json::from_slice(&plans)?)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Partner {
    species: String,
    moves: [String; 4],
}

// Replace a repeated partner in place. Keep the original level, held item,
// team order and payout, then check the whole team with the road validator.
fn change_partners(pack: &mut CompiledGamePack, source: &Path) -> Result<()> {
    let changes: BTreeMap<String, BTreeMap<String, Partner>> =
        serde_json::from_slice(&fs::read(source.join("partners.json"))?)?;
    let mut teams = BTreeMap::new();
    for (id, mut changes) in changes {
        let trainer = pack
            .data
            .trainers
            .get(&id)
            .with_context(|| format!("missing {id}"))?;
        let mut party = Vec::new();
        for member in &trainer.party {
            let (species, moves) = match changes.remove(&member.species) {
                Some(next) => (next.species, next.moves.into()),
                None => (
                    member.species.clone(),
                    member.moves.iter().map(|m| m.name.clone()).collect(),
                ),
            };
            party.push(AuthoredMember {
                species,
                moves,
                level: member.level,
                item: member.item.clone(),
            });
        }
        ensure!(changes.is_empty(), "missing partner on {id}");
        teams.insert(id, party);
    }
    battles::install_teams(pack, teams)
}

// Returning Current already contains all six trainer cues. Keep the three
// approach themes and replace only the music that loops during battle.
fn install_battle_music(pack: &mut CompiledGamePack) -> Result<()> {
    for tune in [
        northstar_score::JACKRABBIT,
        northstar_score::WHITECAPS,
        northstar_score::SWITCHBACK,
    ] {
        ensure!(
            pack.data.audio.iter().any(|asset| asset.id == tune.id),
            "missing trainer battle theme {}",
            tune.id
        );
        minnesota_music::install_program(pack, &tune)?;
    }
    pack.audio_manifest =
        ModpackAudioManifest::from_assets(&pack.data.audio, &pack.compiled_audio)?;
    Ok(())
}

pub(super) fn install(pack: &mut CompiledGamePack, root: &Path) -> Result<()> {
    let source = root.join(SOURCE);
    let teams = teams(&source)?;
    let habitats: BTreeMap<String, Habitat> =
        serde_json::from_slice(&fs::read(source.join("ecology.json"))?)?;

    let mut trainers = BTreeSet::new();
    let mut roads = BTreeSet::new();
    for room in pack.data.maps.values() {
        if matches!(
            room.id.as_str(),
            "MnR02C00R00" | "MnR04C00R00" | "MnR05C00R02" | "MnR06C00R00"
        ) || room.id.starts_with("MnR11C00")
        {
            roads.insert(&room.id);
        }
        match room.id.get(..7) {
            Some("MnR08C0" | "MnR09C0" | "MnR10C0") => {
                roads.insert(&room.id);
            }
            // The four opening fights on the south bank keep their original teams.
            _ if room.id == "MnR07C00R00" => {}
            Some("MnR16C0" | "MnR17C0" | "MnR18C0" | "MnR19C0" | "MnR20C0") => {}
            _ => continue,
        }
        trainers.extend(room.trainer_scripts.values().map(|t| &t.trainer_id));
    }
    ensure!(
        roads.into_iter().eq(habitats.keys()),
        "expected prairie, metro, woodland, peatland and North Shore grass tables"
    );
    ensure!(
        trainers.into_iter().eq(teams.keys()),
        "expected the Route 7 north bank and all Route 8–10 and 16–20 road teams"
    );
    battles::install_teams(pack, teams)?;
    change_partners(pack, &source)?;
    ecology::install_habitats(pack, habitats)?;
    ensure!(
        pack.data
            .story_event_script_constants
            .global
            .insert(SHORE_TRAINING.into(), 1)
            .is_none(),
        "North Shore training already installed"
    );
    install_battle_music(pack)
}

#[cfg(test)]
mod tests;
