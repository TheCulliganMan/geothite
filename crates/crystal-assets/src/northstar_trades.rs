//! Northstar resident exchanges use the normal party picker, trade rule
//! and saved completed_trades entry. Place only after indoor map overlays.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use crystal_core::state::GameState;
use crystal_core::world::object_capacity::MAX_MAP_OBJECTS;
use crystal_core::world::session::object_tile_position_checked;
use serde::Deserialize;
use serde_json::json;

use crate::authored_dialogue::{AuthoredDialoguePage, compile};
use crate::trainer_rematches::command;
use crate::{GameDataSet, MapModule, NpcTradeRule, TilesetDefinition};

#[derive(Deserialize)]
struct Offer {
    id: String,
    room: String,
    at: (u16, u16),
    facing: String,
    sprite: String,
    trainer: String,
    ot: u16,
    wants: String,
    offers: String,
    nickname: String,
    greeting: Vec<AuthoredDialoguePage>,
}

fn available(room: &MapModule, tiles: &TilesetDefinition, (x, y): (u16, u16)) -> bool {
    let w = room.attributes.width;
    let block = usize::from(y / 2) * usize::from(w) + usize::from(x / 2);
    let quadrant = usize::from(y % 2 * 2 + x % 2);
    x / 2 < w
        && y / 2 < room.attributes.height
        && room
            .blocks
            .get(block)
            .and_then(|id| tiles.collision.get(&format!("{id:02x}")))
            .and_then(|cells| cells.get(quadrant))
            .is_some_and(|kind| kind == "FLOOR")
        && room.objects.len() < MAX_MAP_OBJECTS
        && !room.objects.iter().any(|o| {
            x.abs_diff(o.x) < o.move_range_x.max(1) && y.abs_diff(o.y) < o.move_range_y.max(1)
        })
        && !room.events.warps.iter().any(|e| (e.x, e.y) == (x, y))
        && !room
            .events
            .coord_events
            .iter()
            .any(|e| (e.x, e.y) == (x, y))
        && !room.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y))
}

impl GameDataSet {
    /// Add the resident offers to the installed Shores maps. Preserve earlier
    /// slots, script offsets, classic trades and any custom occupied post.
    ///
    /// Returns an error for invalid authored dialogue or a malformed program.
    pub fn materialize_northstar_trades(&mut self) -> Result<()> {
        let offers: Vec<Offer> = serde_json::from_str(include_str!(
            "../../../planning/minnesota/towns/trades.json"
        ))?;
        // Use a stock, always-present visitor for the paired event and
        // object records. Never copy a nurse, a moving NPC or a story gate.
        let Some(clinic) = self.maps.get("MnWinonaPokecenter1F") else {
            return Ok(());
        };
        let Some(model) = clinic
            .objects
            .iter()
            .find(|o| {
                o.script == "MN_W_PATIENT"
                    && o.object_type == "OBJECTTYPE_SCRIPT"
                    && o.event_flag == "-1"
                    && o.move_range_x == 0
                    && o.move_range_y == 0
                    && o.hram_x == -1
                    && o.hram_y == -1
            })
            .cloned()
        else {
            return Ok(());
        };
        let Some(template) = clinic
            .map_event_section_commands
            .iter()
            .find(|e| {
                e.command == "object_event" && e.args.len() == 13 && e.args[11] == model.script
            })
            .cloned()
        else {
            return Ok(());
        };

        for offer in offers {
            let name = offer.room.as_str();
            let script = format!("MN_TRADE_{}", offer.id);
            let trade = format!("NPC_TRADE_MN_{}", offer.id);
            let text = format!("{script}Text");
            ensure!(
                offer.wants != offer.offers
                    && (1..=7).contains(&offer.trainer.len())
                    && (1..=10).contains(&offer.nickname.len()),
                "invalid resident offer {trade}"
            );
            if self.npc_trades.contains_key(&trade)
                || self.map_scripts.contains_key(&script)
                || self.map_scripts.contains_key(&text)
                || ![&offer.wants, &offer.offers].iter().all(|id| {
                    self.pokemon.contains_key(id.as_str())
                        && self
                            .minnesota_dex_members()
                            .any(|member| member == id.as_str())
                })
            {
                continue;
            }
            let Some(room) = self.maps.get_mut(name) else {
                continue;
            };
            if room.scripts.contains_key(&script)
                || room.scripts.contains_key(&text)
                || !self
                    .tilesets
                    .get(&room.attributes.tileset_name)
                    .is_some_and(|tiles| available(room, tiles, offer.at))
            {
                continue;
            }

            // The greeting also works on a return visit. The native trade
            // command chooses the offer or the completed conversation.
            let programs = BTreeMap::from([
                (
                    script.clone(),
                    json!([
                        command("faceplayer", &[]),
                        command("opentext", &[]),
                        command("writetext", &[&text]),
                        command("waitbutton", &[]),
                        command("trade", &[&trade]),
                        command("closetext", &[]),
                        command("end", &[]),
                    ]),
                ),
                (
                    text,
                    compile(&offer.greeting).with_context(|| format!("trade greeting {name}"))?,
                ),
            ]);
            room.script_object_commands
                .extend(crate::parse_script_object_commands(name, &programs)?);
            room.script_text_commands
                .extend(crate::parse_script_text_commands(name, &programs)?);
            room.script_text_bodies
                .extend(crate::parse_script_text_bodies(name, &programs)?);
            room.script_runtime_commands
                .extend(crate::parse_script_runtime_commands(name, &programs)?);
            room.script_control_commands
                .extend(crate::parse_script_control_commands(name, &programs)?);
            self.map_scripts.extend(programs.clone());
            room.scripts.extend(programs);

            let mut actor = model.clone();
            (actor.x, actor.y) = offer.at;
            actor.sprite = offer.sprite;
            actor.spritemovedata = format!("SPRITEMOVEDATA_STANDING_{}", offer.facing);
            actor.script = script.clone();
            actor.object_identifier = Some(script.clone());
            let mut row = template.clone();
            row.command_index = room.map_event_section_commands.len();
            row.args[0] = actor.x.to_string();
            row.args[1] = actor.y.to_string();
            row.args[2].clone_from(&actor.sprite);
            row.args[3].clone_from(&actor.spritemovedata);
            row.args[11] = script;
            room.objects.push(actor);
            room.map_event_section_commands.push(row);

            self.npc_trades.insert(
                trade,
                NpcTradeRule {
                    dialog_set: "TRADE_DIALOGSET_HAPPY".into(),
                    requested_species: offer.wants,
                    offered_species: offer.offers,
                    nickname: offer.nickname,
                    dvs: vec![0x98, 0x88],
                    held_item: String::new(),
                    original_trainer_id: offer.ot,
                    original_trainer_name: offer.trainer,
                    gender_requirement: "TRADE_GENDER_EITHER".into(),
                },
            );
        }
        Ok(())
    }

    /// A save from before traders were added can occupy a new post. Leave
    /// that post empty for this visit instead of moving the saved party.
    pub fn restore_northstar_trade_post(&self, state: &mut GameState) {
        let Some((map, tile, _, _)) = state.overworld.snapshot_identity() else {
            return;
        };
        let Some(room) = self.maps.get(map) else {
            return;
        };
        for o in &room.objects {
            if !o.script.starts_with("MN_TRADE_") {
                continue;
            }
            let Some(post) = object_tile_position_checked(o) else {
                continue;
            };
            let saved = state.map_object_overrides.get(map);
            if saved.is_some_and(|m| m.objects.contains_key(&o.script)) {
                continue;
            }
            if post == tile
                || saved
                    .is_some_and(|m| m.object_structs.structs.iter().any(|s| s.live_tile == post))
            {
                state
                    .map_object_overrides
                    .entry(map.to_owned())
                    .or_default()
                    .hidden_object_identifiers
                    .insert(o.script.clone());
            }
        }
    }
}
