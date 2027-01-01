//! Babehemoth's gift uses the ordinary bag and the shared seasonal water rules.
pub mod attacks;

use anyhow::{Context, Result, ensure};
use crystal_core::models::bag::BLUE_BELL;
use crystal_core::northstar::winter_water;
use crystal_core::state::{BattleMemory, GameState};
use crystal_core::systems::time::BellSeason;
use crystal_core::world::collision::{self, PlayerTraversalState, Terrain};
use crystal_core::world::session::OverworldSession;

use crate::GameDataSet;

pub(crate) const FROST: &str = "EVENT_MN_BLUE_BELL_FROST";
pub(crate) const THAW: &str = "EVENT_MN_BLUE_BELL_THAW";

/// Outcome of the field action, including safe refusals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Winter,
    Summer,
    Calendar,
    Shore,
    Sheltered,
    Stillroot,
}

impl Ring {
    /// At a dry shoreline the same ring exposes a different part of the story.
    /// The observations never award a badge, skip a rescue or set a quest flag.
    ///
    /// # Errors
    /// Returns an error if a referenced field observation is missing.
    pub fn observation(self, map: &str, state: &GameState) -> Result<Option<String>> {
        if state.flags.event_flags.get("EVENT_MN_SURVEY_RESTORED") == Some(&true) {
            return Ok(None);
        }
        let label = match (map, self) {
            ("MnMankato", Self::Summer) => "MnBellPipeText",
            ("MnMinneapolis", Self::Winter) => "MnBellChannelText",
            ("MnBrainerd", Self::Winter) => "MnBellIceLineText",
            ("MnBrainerd", Self::Summer) => "MnBellWaterLineText",
            ("MnBoundaryWaters", Self::Summer) => "MnBellIntakeText",
            _ => return Ok(None),
        };
        let commands = crate::runtime_script_authoring::scene_pages(label)?;
        let lines = commands.as_array().context("Blue Bell field observation")?
            .iter().filter_map(|op| op["args"][0].as_str())
            .map(|line| line.trim_matches('"')).collect::<Vec<_>>();
        Ok(Some(lines.join("\n")))
    }
}

impl GameDataSet {
    /// Add the gift to the verified Basin catalog before snapshots are built.
    ///
    /// # Errors
    /// Returns an error for missing item templates, event space or story programs.
    pub fn materialize_blue_bell(&mut self) -> Result<()> {
        attacks::install(self)?;
        let mut item = self.items.get("BICYCLE")
            .context("Blue Bell key item template")?
            .clone();
        item.name = "BLUE BELL".into();
        item.script_name = BLUE_BELL.into();
        item.effect = BLUE_BELL.into();
        item.description = "Calls winter or\nsummer. AUTO uses\nthe calendar.".into();
        item.property = "CANT_TOSS".into();
        item.price = 0;
        ensure!(item.pocket == "KEY_ITEM" && item.field_usable && !item.consumable && !item.battle_usable);
        ensure!(self.items.insert(BLUE_BELL.into(), item).is_none(), "occupied Blue Bell ID");
        let constants = &mut self.story_event_script_constants;
        let last = constants.global.iter().chain(constants.maps.values().flatten())
            .filter(|(name, _)| name.starts_with("EVENT_"))
            .map(|(_, id)| *id).max().context("story event IDs")?;
        for (offset, flag) in [(1, FROST), (2, THAW)] {
            let id = u16::try_from(last + offset)?;
            ensure!(constants.global.insert(flag.into(), i64::from(id)).is_none());
        }
        Ok(())
    }

    /// Give returning players their missed gift without changing the clock,
    /// registered shortcut, party or any pending story or battle commands.
    ///
    /// # Errors
    /// Returns an error if the reserved key-item slot cannot accept the gift.
    pub fn restore_blue_bell(&self, state: &mut GameState) -> Result<bool> {
        let Some(item) = self.items.get(BLUE_BELL) else { return Ok(false) };
        let has = |name: &str| state.flags.event_flags.get(name) == Some(&true);
        // Before Ivy's return trip was introduced, her parcel receipt alone
        // completed this chapter. Those players cannot trigger the new trip.
        let past_return = state.badges.johto[0]
            || has("EVENT_MN_N2_TAMARACK_DEBRIEF")
            || (has("EVENT_MN_DELIVERED_ROCHESTER_PARCEL") && !has("EVENT_MN_N2_IVY_REPORT_SENT"));
        if !past_return || state.bag.has_item(item) {
            return Ok(false);
        }
        ensure!(state.bag.add_item(item, 1).map_err(anyhow::Error::msg)?, "Blue Bell gift slot");
        Ok(true)
    }

    pub(crate) fn ring_blue_bell(
        &self,
        state: &mut GameState,
        session: &OverworldSession,
        natural: bool,
    ) -> Result<Ring> {
        let item = self.items.get(BLUE_BELL).context("Blue Bell is unavailable")?;
        ensure!(state.bag.has_item(item) && item.field_usable, "Blue Bell is not carried");
        ensure!(matches!(state.battle, BattleMemory::Inactive), "cannot ring during battle");
        let map = session.map.name.as_str();
        if map == "MnStillrootGrove" {
            return Ok(Ring::Stillroot);
        }
        if !map.starts_with("Mn") || !matches!(
            self.runtime_map_metadata_for_name(map)?.environment.as_str(),
            "ROUTE" | "TOWN" | "FOREST"
        ) {
            return Ok(Ring::Sheltered);
        }
        let tile = session.player.tile;
        if session.player.mode.traversal_state() == PlayerTraversalState::Surf
            || !collision::sample_raw_collision(&session.map, &session.tileset, tile)
                .is_some_and(|sample| {
                    !winter_water::seasonal_raw_at(map, tile, sample.permission)
                        && collision::describe_collision(sample.permission).terrain == Terrain::Land
                })
        {
            return Ok(Ring::Shore);
        }
        if natural {
            state.time.bell_season = None;
            Ok(Ring::Calendar)
        } else if winter_water::snow_cover(&state.time) {
            state.time.bell_season = Some(BellSeason::Summer);
            Ok(Ring::Summer)
        } else {
            state.time.bell_season = Some(BellSeason::Winter);
            Ok(Ring::Winter)
        }
    }
}
