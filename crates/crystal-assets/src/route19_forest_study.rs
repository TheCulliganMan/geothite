//! The south end of Prairie Forest Link had a large empty eastern pocket:
//! a real red-mushroom TM cache but no trainer or reason to explore it.
//! A local Ranger's optional field exercise makes the existing excursion
//! readable without moving a single old route actor, seam, warp or block.
use anyhow::{Context, Result, ensure};
use crystal_core::models::TrainerPartyPokemon;
use serde_json::json;
use crate::{GameDataSet, TrainerPortraitOverrides};
use crate::runtime_script_authoring::{command as c, refresh_event_section, text};

const MAP: &str = "MnR19C00R01";
const BASE: &str = "MN_R17_T04";
const BASE_MAP: &str = "MnR17C00R00";
pub const RANGER: &str = "MN_R19_RANGER_TOVA";
pub const WON: &str = "EVENT_MN_R19_RANGER_TOVA_WON";
pub const CACHE: &str = "MN_OFFSHOOT_NORTH_RED_MUSHROOMS";
pub const CACHE_FLAG: &str = "EVENT_MN_OFFSHOOT_NORTH_RED_MUSHROOMS";
const SIGN: &str = "MN_R19_SOUTH_SIGN";
pub const SCOUT: &str = "MN_R19_FIELD_SCOUT";
const PARTY: [(&str, u8); 3] = [("CROWSCARE", 30), ("STEMBOLT", 33), ("PENDULOP", 35)];

impl GameDataSet {
    /// Install the optional east-meadow Ranger after all prior event receipts.
    /// The terrain and every original event/actor identity remain unchanged.
    pub fn materialize_route19_forest_study(&mut self, portraits: &mut TrainerPortraitOverrides) -> Result<()> {
        if self.story_event_script_constants.global.contains_key(WON) {
            ensure!(self.trainers.get(RANGER).is_some()
                && self.maps[MAP].objects.iter().any(|actor| actor.script == RANGER),
                "partial forest study receipt");
            return Ok(());
        }
        let mut room = self.maps.get(MAP).context("Prairie Forest Link south")?.clone();
        let before = room.clone();
        ensure!((room.attributes.width, room.attributes.height) == (32, 6),
            "forest study map extent");
        ensure!(room.events.bg_events.iter().any(|e| e.script == CACHE && (e.x, e.y) == (37,7))
            && room.script_field_pickups.iter().any(|p| p.source_script == CACHE
                && p.item_id.as_deref() == Some("TM_CURSE")
                && p.event_flag.as_deref() == Some(CACHE_FLAG)),
            "forest study must preserve the actual existing mushroom TM");
        ensure!(self.trainers.get(RANGER).is_none() && !room.scripts.contains_key(RANGER)
            && !self.story_event_script_constants.global.contains_key(RANGER),
            "forest study identity occupied");
        // East of the single main trunk (x22..27). Its two fixed sight squares
        // never touch the main road or the south gate. All three squares must
        // really be floor with no event or actor; no decorative movement cuts.
        for (x,y) in [(50u16,6u16),(49,6),(48,6),(38,7),(32,4),(32,5)] {
            let block = room.blocks[usize::from(y/2)*usize::from(room.attributes.width)+usize::from(x/2)];
            let collision = &self.tilesets[&room.attributes.tileset_name].collision[&format!("{block:02x}")];
            ensure!(collision[usize::from(2*(y%2)+x%2)] == "FLOOR"
                && !room.objects.iter().any(|a| (a.x,a.y)==(x,y))
                && !room.events.bg_events.iter().any(|a| (a.x,a.y)==(x,y))
                && !room.events.coord_events.iter().any(|a| (a.x,a.y)==(x,y))
                && !room.events.warps.iter().any(|a| (a.x,a.y)==(x,y)),
                "forest study occupied or non-floor at {x},{y}");
        }
        let grass = self.wild_encounters_for_map(MAP)
            .and_then(|encounters| encounters.grass.as_ref()).context("local forest meadow habitat")?;
        for (species, level) in PARTY {
            ensure!(grass.morning.iter().chain(&grass.day).chain(&grass.night)
                .any(|slot| slot.species == species && slot.level == level),
                "forest ranger requires an exact local catch {species}:{level}");
        }

        // Use the already authored Northwoods Ranger class, legitimate native
        // sprite and portrait template, rather than copying a generic Red.
        let mut team = self.trainers.get(BASE).context("native ranger template")?.clone();
        let mut actor = self.maps[BASE_MAP].objects.iter().find(|a| a.script == BASE
            && a.object_type == "OBJECTTYPE_TRAINER").context("native ranger actor")?.clone();
        let class = team.trainer_class.clone();
        ensure!(class == "MN_VAR_WILDLIFE_RANGER", "native Northwoods Ranger class");
        let dvs = team.party.first().context("native ranger DVs")?.dvs;
        team.trainer_id = RANGER.into();
        team.name = "TOVA".into();
        team.items.clear();
        team.win_quote.clear();
        team.lose_quote.clear();
        team.party = PARTY.into_iter().map(|(id, level)| {
            let moves = self.create_pokemon(id, level, dvs)?.moves;
            Ok(TrainerPartyPokemon { species: id.into(), level, moves, dvs, item: None })
        }).collect::<Result<Vec<_>>>()?;
        let id = self.trainers.trainers.values().filter(|t| t.trainer_class == class)
            .filter_map(|t| self.story_event_script_constants.global.get(&t.trainer_id))
            .copied().max().unwrap_or_default().checked_add(1).context("ranger class index")?;
        let flag = self.story_event_script_constants.global.iter()
            .chain(self.story_event_script_constants.maps.values().flatten())
            .filter(|(key, _)| key.starts_with("EVENT_")).map(|(_, value)| *value)
            .max().context("existing event ids")?.checked_add(1).context("forest study flag")?;
        u16::try_from(flag)?;
        self.trainers.insert(team)?;
        self.story_event_script_constants.global.insert(RANGER.into(), id);
        self.story_event_script_constants.global.insert(WON.into(), flag);
        portraits.inherit(&self.trainers, RANGER, BASE);

        actor.x = 50;
        actor.y = 6;
        actor.object_identifier = Some(RANGER.into());
        actor.script = RANGER.into();
        actor.event_flag = "-1".into();
        actor.spritemovedata = "SPRITEMOVEDATA_STANDING_LEFT".into();
        actor.sightline_direction_override = Some("LEFT".into());
        actor.move_range_x = 0;
        actor.move_range_y = 0;
        actor.radius = 2;
        room.objects.push(actor);
        // A visible field scout at the meadow entrance is an unmistakable
        // optional invitation even on an older pack without the south sign.
        // Both the scout and Ranger are well outside the gate's main lane.
        let scout_sprite = "SPRITE_MN_VAR_BACKCOUNTRY_GUIDE";
        ensure!(self.sprite_palette_defaults.contains_key(scout_sprite), "native scout wardrobe");
        let (scout, _) = crate::minnesota_talk::street_homes::resident(
            SCOUT, scout_sprite, (32,4), "DOWN",
        );
        room.objects.push(scout);
        room.scripts.insert(SCOUT.into(), json!([c("jumptextfaceplayer", &["MnR19ScoutText"])]));
        text(&mut room, "MnR19ScoutText", &[
            "This is the east", "forest study walk.",
            "Keep east to", "RANGER TOVA. She",
            "knows the grove", "and its red caps.",
            "The gate south", "is the way to town.",
        ]);
        room.scripts.insert(RANGER.into(), json!([c("trainer", &[
            &class, RANGER, WON, "MnR19TovaSeen", "MnR19TovaWon",
            "MnR19TovaLost", "MnR19TovaAfter",
        ])]));
        room.scripts.insert("MnR19TovaAfter".into(), json!([
            c("endifjustbattled", &[]),
            c("jumptextfaceplayer", &["MnR19TovaTrailText"]),
        ]));
        text(&mut room, "MnR19TovaSeen", &[
            "TOVA: Field work", "is wet and muddy.",
            "CROWSCARE lives", "here after dark.",
            "Let's see what", "you've learned!",
        ]);
        text(&mut room, "MnR19TovaWon", &[
            "Good field work!", "Walk west to the",
            "red mushrooms at", "the glade's edge.",
            "Face them from", "the path east.",
        ]);
        text(&mut room, "MnR19TovaLost", &[
            "Come back when", "you're ready.",
        ]);
        text(&mut room, "MnR19TovaTrailText", &[
            "Just west of this", "meadow, red caps",
            "grow beside the", "woods. Check them",
            "from their east.", "There's a TM.",
        ]);

        // The existing main-path south sign is a physical, already navigable
        // cue. Append page(s) to its original text instead of replacing the
        // old Detroit direction or installing an invisible coordinate event.
        if let Some(sign) = room.events.bg_events.iter().find(|e| e.script == SIGN) {
            let sign_label = format!("{}Text", sign.script);
            if let Some(body) = room.scripts.get_mut(&sign_label).and_then(|v| v.as_array_mut()) {
                let done = body.pop().context("empty south fork text")?;
                ensure!(done["command"] == "done", "south fork sign terminal");
                for (command, line) in [
                    ("para", "FIELD STUDY"),
                    ("line", "East through grass"),
                    ("para", "RANGER TOVA"),
                    ("line", "knows the grove."),
                ] {
                    body.push(c(command, &[&format!("\"{line}\"")]));
                }
                body.push(done);
            }
        }
        refresh_event_section(&mut room);
        crate::insert_compiled_map_split_payloads(&mut self.map_scripts, &mut self.npcs, MAP,
            room.attributes.map_scripts_label.as_deref().context("forest study scripts")?,
            room.attributes.map_events_label.as_deref().context("forest study events")?, &room)?;
        self.maps.remove(MAP);
        let mut revised = self.assemble_map_module_from_compiled_payloads(MAP)?;
        revised.blocks = room.blocks;
        revised.attributes = room.attributes;
        ensure!(revised.blocks == before.blocks && revised.attributes == before.attributes
            && revised.events == before.events && revised.objects.starts_with(&before.objects)
            && revised.objects.len() == before.objects.len()+2
            && revised.trainer_scripts[RANGER].event_flag == WON
            && revised.objects.iter().any(|o| o.script == RANGER && o.radius == 2
                && o.sightline_direction_override.as_deref() == Some("LEFT")),
            "forest study changed a historical route event or native geometry");
        self.maps.insert(MAP.into(), revised);
        Ok(())
    }
}
