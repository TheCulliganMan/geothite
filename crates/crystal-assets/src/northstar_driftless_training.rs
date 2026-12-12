//! A gradual first-route training curve and a free rest at Nelson Farm.

use anyhow::{Context, Result, ensure};
use crystal_core::models::LearnedMove;
use crystal_core::world::encounters::{WildEncounter, WildEncounterTable, WildEncounterZone};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::CompiledGamePack;
use crate::authored_dialogue::{self, AuthoredDialoguePage};
use crate::authored_town_geometry::kind;
use crate::grand_marais_modpack::authoring::command;
use crate::northstar_regional_roster::RegionalRoster;

const ROUTE: &str = "MnR01C00R00";
const MEADOW: &str = "MN_HABITAT_DRIFTLESS_BLUFF";
const FARM: &str = "MnR01Farmhouse";
const FARMER: &str = "MN_R01_FARMER";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DriftlessTraining {
    bounds: [u16; 4],
    grass: [WildEncounter; 7],
    trainers: [TrainerPractice; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TrainerPractice {
    id: String,
    party: Vec<PracticePartner>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PracticePartner {
    species: String,
    before: u8,
    level: u8,
    learn: Option<String>,
}

pub(crate) fn install(pack: &mut CompiledGamePack, story: &Value) -> Result<()> {
    let plan: DriftlessTraining = serde_json::from_str(include_str!(
        "../../../planning/minnesota/revisions/fieldwork-v01/driftless.json"
    ))?;
    let roster = RegionalRoster::current()?;
    install_meadow(pack, &roster, plan.bounds, plan.grass)?;
    install_trainers(pack, &roster, plan.trainers)?;
    install_farm_rest(pack, &story["fieldwork_farm_dialogue"])
}

fn install_meadow(
    pack: &mut CompiledGamePack,
    roster: &RegionalRoster,
    [min_x, min_y, max_x, max_y]: [u16; 4],
    grass: [WildEncounter; 7],
) -> Result<()> {
    let route = pack.data.maps.get(ROUTE).context(ROUTE)?;
    let encounter = pack.data.wild_encounters.get(ROUTE).context(ROUTE)?;
    let dry_warps: Vec<_> = route
        .events
        .warps
        .iter()
        .map(|warp| [warp.x, warp.y])
        .collect();
    let mut outside_meadow = dry_warps.clone();
    let [start, end] = [[63, 24], [0, 24]];
    let stops = crate::northstar_cave_geometry::resting_tiles_avoiding(
        pack, route, start, false, &dry_warps,
    )?;
    let mut practice_grass = 0;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let x_core = i16::try_from(x)?;
            let y_core = i16::try_from(y)?;
            ensure!(
                encounter
                    .zones
                    .iter()
                    .all(|zone| !zone.contains(x_core, y_core)),
                "Driftless practice area overlaps an installed encounter zone"
            );
            if kind(pack, route, [x, y])? == "TALL_GRASS" {
                practice_grass += usize::from(stops.contains(&[x, y]));
                outside_meadow.push([x, y]);
            }
        }
    }
    ensure!(
        practice_grass >= 8,
        "practice area needs reachable tall grass"
    );
    let bypass = crate::northstar_cave_geometry::resting_tiles_avoiding(
        pack,
        route,
        start,
        false,
        &outside_meadow,
    )?;
    ensure!(
        bypass.contains(&end),
        "practice area must have a road bypass"
    );
    for slot in &grass {
        ensure!(
            (5..=7).contains(&slot.level),
            "Driftless training partners should lead into Rochester's level-eight fights"
        );
        crate::minnesota_biome_ecology::validate_species(pack, roster, &slot.species, slot.level)?;
    }

    let meadow = WildEncounterZone {
        id: MEADOW.into(),
        min_x: i16::try_from(min_x)?,
        min_y: i16::try_from(min_y)?,
        max_x: i16::try_from(max_x)?,
        max_y: i16::try_from(max_y)?,
        grass_rates: encounter
            .grass_rates
            .clone()
            .context("Route 01 grass rates")?,
        grass: WildEncounterTable {
            morning: grass.to_vec(),
            day: grass.to_vec(),
            night: grass.into(),
        },
    };
    pack.data
        .wild_encounters
        .get_mut(ROUTE)
        .context(ROUTE)?
        .zones
        .push(meadow);
    Ok(())
}

fn install_trainers(
    pack: &mut CompiledGamePack,
    roster: &RegionalRoster,
    trainers: [TrainerPractice; 3],
) -> Result<()> {
    for trainer in trainers {
        let route = pack.data.maps.get(ROUTE).context(ROUTE)?;
        ensure!(
            route.trainer_scripts.contains_key(&trainer.id)
                && route.objects.iter().any(|actor| actor.script == trainer.id),
            "missing Route 01 actor {}",
            trainer.id
        );
        let installed = pack
            .data
            .trainers
            .get(&trainer.id)
            .context("Route 01 trainer")?;
        ensure!(
            installed.party.len() == trainer.party.len(),
            "Route 01 party size changed"
        );
        let mut party = installed.party.clone();
        for (member, plan) in party.iter_mut().zip(trainer.party) {
            ensure!(
                member.level == plan.before
                    && member.species == plan.species
                    && plan.before < plan.level,
                "Route 01 trainer preimage changed for {}",
                trainer.id
            );
            crate::minnesota_biome_ecology::validate_species(
                pack,
                roster,
                &plan.species,
                plan.level,
            )?;
            member.level = plan.level;
            if let Some(name) = plan.learn {
                ensure!(
                    member.moves.len() < 4
                        && member.moves.iter().all(|move_| move_.name != name)
                        && pack.data.learnsets[&plan.species]
                            .iter()
                            .any(|entry| entry.0 <= plan.level && entry.1 == name),
                    "unavailable practice move {name} for {}",
                    plan.species
                );
                let definition = pack
                    .data
                    .moves
                    .get(&name)
                    .context("compiled practice move")?;
                member.moves.push(LearnedMove {
                    name,
                    current_pp: definition.pp,
                    pp_ups: 0,
                });
            }
        }
        pack.data
            .trainers
            .trainers
            .get_mut(&trainer.id)
            .context("Route 01 trainer")?
            .party = party;
    }
    Ok(())
}

fn install_farm_rest(pack: &mut CompiledGamePack, texts: &Value) -> Result<()> {
    let mut room = pack.data.maps.get(FARM).context(FARM)?.clone();
    ensure!(
        room.objects.iter().any(|actor| actor.script == FARMER)
            && room.scripts.get(FARMER)
                == Some(&json!([command(
                    "jumptextfaceplayer",
                    &["MN_R01_FARMERText"]
                )])),
        "expected the farmer's original welcome"
    );
    for label in ["MnFieldworkFarmRestedText", "MnFieldworkFarmDeclinedText"] {
        let pages: Vec<AuthoredDialoguePage> = serde_json::from_value(texts[label].clone())
            .with_context(|| format!("Nelson Farm dialogue {label}"))?;
        ensure!(
            room.scripts
                .insert(label.into(), authored_dialogue::compile(&pages)?)
                .is_none(),
            "existing farm text {label}"
        );
    }
    room.scripts.insert(
        FARMER.into(),
        json!([
            command("faceplayer", &[]),
            command("opentext", &[]),
            command("writetext", &["MN_R01_FARMERText"]),
            command("yesorno", &[]),
            command("iffalse", &["MnFieldworkFarmDecline"]),
            command("special", &["HealParty"]),
            command("writetext", &["MnFieldworkFarmRestedText"]),
            command("promptbutton", &[]),
            command("closetext", &[]),
            command("end", &[]),
        ]),
    );
    ensure!(
        room.scripts
            .insert(
                "MnFieldworkFarmDecline".into(),
                json!([
                    command("writetext", &["MnFieldworkFarmDeclinedText"]),
                    command("promptbutton", &[]),
                    command("closetext", &[]),
                    command("end", &[]),
                ])
            )
            .is_none(),
        "existing farm rest branch"
    );
    crate::northstar_story_revision::publish(pack, room)
}
