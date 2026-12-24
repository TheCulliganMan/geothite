//! Overlay the original River Park only. Keep event indices and existing save positions.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::models::TrainerPartyPokemon;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::GameDataSet;
use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::trainer_rematches::command;

const PARK: &str = "MnR04C00R00";
const ORIGINAL: &str = "67c7ff21a8b7bc0a802a1686347bcdf042ce34e08ce67413ca9799fb0195255d";

#[derive(Deserialize)]
struct Garden {
    rows: [String; 18],
    visitors: [Visitor; 4],
}

#[derive(Deserialize)]
struct Visitor {
    number: u8,
    name: String,
    template: String,
    sprite: String,
    tile: [u16; 2],
    facing: String,
    party: Vec<(String, u8)>,
    seen: Vec<AuthoredDialoguePage>,
    won: Vec<AuthoredDialoguePage>,
    lost: Vec<AuthoredDialoguePage>,
    after: Vec<AuthoredDialoguePage>,
}

impl GameDataSet {
    pub(super) fn materialize_rose_walk(
        &mut self,
        portraits: &mut Vec<(String, String)>,
    ) -> Result<()> {
        let Some(room) = self.maps.get(PARK) else {
            return Ok(());
        };
        if room.attributes.tileset_name != "mn_river_park"
            || room.attributes.width != 28
            || room.blocks.len() != 504
        {
            return Ok(());
        }
        let Ok(bytes) = room
            .blocks
            .iter()
            .copied()
            .map(u8::try_from)
            .collect::<Result<Vec<_>, _>>()
        else {
            return Ok(());
        };
        if format!("{:x}", Sha256::digest(bytes)) != ORIGINAL {
            return Ok(());
        }
        let garden: Garden = serde_json::from_str(include_str!(
            "../../../planning/minnesota/revisions/wayfinding-v01/rose-walk.json"
        ))?;
        let Some(model) = room
            .objects
            .iter()
            .find(|a| a.script == "MN_R04_T01")
            .cloned()
        else {
            return Ok(());
        };
        let Some(event) = room
            .map_event_section_commands
            .iter()
            .find(|e| {
                e.command == "object_event" && e.args.len() == 13 && e.args[11] == model.script
            })
            .cloned()
        else {
            return Ok(());
        };
        for v in &garden.visitors {
            let id = format!("MN_R04_T{:02}", v.number);
            if self.trainers.get(&id).is_some()
                || room.scripts.contains_key(&id)
                || room
                    .objects
                    .iter()
                    .any(|a| a.x == v.tile[0] && a.y == v.tile[1])
            {
                return Ok(());
            }
        }
        let mut scripts = BTreeMap::new();
        let mut additions = Vec::new();
        for v in garden.visitors {
            let id = format!("MN_R04_T{:02}", v.number);
            let flag = format!("EVENT_MN_R04_TRAINER_{:02}", v.number);
            let mut team = self
                .trainers
                .get(&v.template)
                .context("park trainer class")?
                .clone();
            team.name = v.name;
            team.trainer_id = id.clone();
            team.items.clear();
            let dvs = team.party.first().context("park trainer DVs")?.dvs;
            team.party = v
                .party
                .into_iter()
                .map(|(species, level)| {
                    let moves = self.create_pokemon(&species, level, dvs)?.moves;
                    Ok(TrainerPartyPokemon {
                        species,
                        level,
                        moves,
                        dvs,
                        item: None,
                    })
                })
                .collect::<Result<_>>()?;
            let seen = format!("{id}Seen");
            let won = format!("{id}Won");
            let lost = format!("{id}Lost");
            let after = format!("{id}After");
            let revisit = format!("{id}ReturnText");
            team.win_quote.clear();
            team.lose_quote.clear();
            scripts.insert(
                id.clone(),
                json!([command(
                    "trainer",
                    &[&team.trainer_class, &id, &flag, &seen, &won, &lost, &after]
                )]),
            );
            scripts.insert(
                after,
                json!([
                    command("endifjustbattled", &[]),
                    command("jumptextfaceplayer", &[&revisit])
                ]),
            );
            for (label, pages) in [
                (seen, v.seen),
                (won, v.won),
                (lost, v.lost),
                (revisit, v.after),
            ] {
                scripts.insert(label, compile(&pages)?);
            }
            let mut actor = model.clone();
            actor.x = v.tile[0];
            actor.y = v.tile[1];
            actor.sprite = v.sprite;
            actor.script = id.clone();
            actor.object_identifier = Some(id.clone());
            actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{}", v.facing);
            actor.sightline_direction_override = Some(v.facing);
            actor.radius = 2;
            let mut row = event.clone();
            row.args[0] = actor.x.to_string();
            row.args[1] = actor.y.to_string();
            row.args[2].clone_from(&actor.sprite);
            row.args[3].clone_from(&actor.spritemovedata);
            row.args[10] = actor.radius.to_string();
            row.args[11].clone_from(&id);
            portraits.push((id, v.template));
            additions.push((team, actor, row));
        }
        let room = self.maps.get_mut(PARK).context("river park")?;
        for (row, blocks) in garden.rows.iter().zip(room.blocks.chunks_exact_mut(28)) {
            ensure!(row.len() == 28, "river park row width");
            for (ch, block) in row.bytes().zip(blocks) {
                *block = match ch {
                    b'-' => continue,
                    b'=' => 1,
                    b'.' => 2,
                    b'+' => 3,
                    b'*' => 5,
                    b'H' => 6,
                    b'~' => 7,
                    b'S' => 0x14,
                    b'B' => 0x19,
                    _ => anyhow::bail!("unknown garden tile"),
                };
            }
        }
        for (team, actor, mut row) in additions {
            self.trainers
                .insert(team)
                .map_err(|err| anyhow::anyhow!("garden trainer: {err:?}"))?;
            room.objects.push(actor);
            row.command_index = room.map_event_section_commands.len();
            room.map_event_section_commands.push(row);
        }
        room.trainer_scripts
            .extend(crate::parse_trainer_scripts(PARK, &scripts)?);
        room.script_object_commands
            .extend(crate::parse_script_object_commands(PARK, &scripts)?);
        room.script_text_commands
            .extend(crate::parse_script_text_commands(PARK, &scripts)?);
        room.script_text_bodies
            .extend(crate::parse_script_text_bodies(PARK, &scripts)?);
        room.script_runtime_commands
            .extend(crate::parse_script_runtime_commands(PARK, &scripts)?);
        room.script_control_commands
            .extend(crate::parse_script_control_commands(PARK, &scripts)?);
        self.map_scripts.extend(scripts.clone());
        room.scripts.extend(scripts);
        Ok(())
    }
}
