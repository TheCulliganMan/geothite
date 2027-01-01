//! Use the same inventory transitions for native scripts and older Continue
//! checkpoints. No commands are inserted into a suspended script.

use anyhow::{Context, Result, ensure};
use crystal_core::models::Bag;
use crystal_core::northstar::quest_items::ITEMS;
use crystal_core::state::GameState;
use crystal_core::systems::script_flags::ScriptFlagCommand;

use crate::GameDataSet;

impl GameDataSet {
    /// Install the carry-only items after all Northstar quest flags exist.
    ///
    /// # Errors
    /// Returns an error for missing map data, a missing template or a conflicting item ID.
    pub fn materialize_quest_items(&mut self) -> Result<()> {
        // The base archive predates these prop sprites. Keep actor slots,
        // script labels and event rows in the same order for old saves.
        for (map, script, sprite) in [
            ("MnR09Cave1F", "MN_R09_SURVEY_CACHE", "SPRITE_MN_METER_CASE"),
            ("MnWinonaFieldStation", "MN_NSE_EGG_CASE", "SPRITE_MN_EGG_CASE"),
            ("MnDriftlessLampGallery", "MN_LAMP_GALLERY_CACHE", "SPRITE_MN_RARE_CANDY"),
        ] {
            let room = self.maps.get_mut(map).context("field prop map")?;
            let Some(actor) = room.objects.iter_mut()
                .find(|object| object.script == script && object.sprite == "SPRITE_POKE_BALL")
            else {
                continue;
            };
            actor.sprite = sprite.into();
            actor.sprite_has_facings = false;
            self.sprite_palette_defaults.insert(sprite.into(), 0);
            crate::runtime_script_authoring::refresh_event_section(room);
            crate::insert_compiled_map_split_payloads(
                &mut self.map_scripts,
                &mut self.npcs,
                map,
                room.attributes.map_scripts_label.as_deref().context("field prop scripts")?,
                room.attributes.map_events_label.as_deref().context("field prop events")?,
                room,
            )?;
        }
        for quest in ITEMS {
            let mut item = self.items.get("SECRETPOTION").context("quest item template")?.clone();
            ensure!(item.pocket == "KEY_ITEM" && !item.field_usable && !item.battle_usable);
            item.script_name = quest.id.into();
            item.name = quest.name.into();
            item.description = quest.description.into();
            item.effect = quest.id.into();
            item.property = "CANT_SELECT | CANT_TOSS".into();
            item.price = 0;
            item.consumable = false;
            ensure!(self.items.insert(quest.id.into(), item).is_none(), "duplicate {}", quest.id);
        }
        Ok(())
    }

    /// Restore only items still in transit on a validated save. Delivery
    /// receipts always win, even if the original pickup flag is still set.
    ///
    /// # Errors
    /// Returns an error if the bag cannot represent the pending handoffs.
    pub fn restore_quest_items(&self, state: &mut GameState) -> Result<bool> {
        let Some(bag) = self.quest_bag(state, None)? else {
            return Ok(false);
        };
        state.bag = bag;
        Ok(true)
    }

    // Stage the bag before committing the flag. In particular, a full Items
    // pocket branches before KITE_DONE, so the player keeps the kite for retry.
    pub(crate) fn quest_bag(
        &self,
        state: &GameState,
        change: Option<&ScriptFlagCommand>,
    ) -> Result<Option<Bag>> {
        let active = |flag: &str| {
            if let Some(command) = change.filter(|command| command.flag_id == flag) {
                command.command == "setevent"
            } else {
                state.flags.event_flags.get(flag) == Some(&true)
            }
        };
        let mut next = None;
        for quest in ITEMS {
            if change.is_some_and(|c| c.flag_id != quest.received && c.flag_id != quest.delivered) {
                continue;
            }
            let Some(item) = self.items.get(quest.id) else {
                continue;
            };
            let carried = active(quest.received) && !active(quest.delivered);
            if carried == state.bag.has_item(item) {
                continue;
            }
            let bag = next.get_or_insert_with(|| state.bag.clone());
            let changed = if carried {
                bag.add_item(item, 1)
            } else {
                bag.remove_item(item, 1)
            };
            ensure!(changed.map_err(anyhow::Error::msg)?, "quest handoff for {}", item.name);
        }
        Ok(next)
    }
}
