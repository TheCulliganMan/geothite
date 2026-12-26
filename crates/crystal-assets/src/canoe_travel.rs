//! Shore launch preparation. The ordinary movement transaction owns collision,
//! occupancy, encounters, connections, dismount and rollback.
use anyhow::Result;
use crystal_core::state::GameState;
use crystal_core::systems::field_moves::{CANOE_ACTIVE_MEMORY, CANOE_ITEM};
use crystal_core::world::collision::{
    Terrain, TilesetCollision, describe_collision, is_direction_blocked_leaving, sample_collision,
};
use crystal_core::world::map::{Direction, OverworldMapData};
use crystal_core::world::movement::{
    MovementMode, PlayerMovementState, StepOptions, checked_move_by_stride,
};

use crate::GameDataSet;

impl GameDataSet {
    /// Returns whether the player is paddling an owned Minnesota canoe.
    /// Surfing on a party member uses the same movement mode.
    pub fn is_canoe_mounted(&self, state: &GameState, map_name: &str, mode: MovementMode) -> bool {
        mode == MovementMode::Surf
            && map_name.starts_with("Mn")
            && state
                .script_runtime
                .memory
                .get(CANOE_ACTIVE_MEMORY)
                .map(String::as_str)
                == Some("1")
            && self
                .items
                .get(CANOE_ITEM)
                .is_some_and(|item| state.bag.has_item(item))
    }

    /// Checks launch eligibility at a bank, including projected positions used
    /// by continuous movement. The caller still checks turning and resolves
    /// the step against terrain and occupied tiles before mounting the canoe.
    ///
    /// # Errors
    /// Returns an error if the mandatory bike flag cannot be read.
    pub fn can_launch_canoe(
        &self,
        state: &GameState,
        map: &OverworldMapData,
        tileset: &TilesetCollision,
        player: PlayerMovementState,
        direction: Direction,
    ) -> Result<bool> {
        if player.mode != MovementMode::Normal || !map.name.starts_with("Mn") {
            return Ok(false);
        }
        let Some(target) =
            checked_move_by_stride(player.tile, direction, StepOptions::default().stride_tiles)
        else {
            return Ok(false);
        };
        // A one-tile ice fishing opening is not a navigable canoe channel.
        if map.seasonal_water.frozen() && crystal_core::northstar::winter_water::ice_hole(
            &map.name,target,map.width.saturating_mul(2),map.height.saturating_mul(2),
        ) { return Ok(false); }
        let Some(sample) = sample_collision(map, tileset, target) else {
            return Ok(false);
        };
        // A bridge deck is land to a walker. Do not launch underneath it.
        let walking_permission = crystal_core::world::bridge::layer_permission(
            sample.permission,
            player.mode.traversal_state(),
        );
        if describe_collision(walking_permission).terrain != Terrain::Water
            || self
                .field_moves
                .surf
                .blocked_collisions
                .contains(&sample.permission)
        {
            return Ok(false);
        }
        let Some(current) = sample_collision(map, tileset, player.tile) else {
            return Ok(false);
        };
        if crystal_core::world::bridge::is_bridge(current.permission)
            || describe_collision(current.permission).terrain != Terrain::Land
            || is_direction_blocked_leaving(current.permission, direction)
            || crystal_core::world::bridge::blocks_exit(
                current.permission,
                direction,
                player.mode.traversal_state(),
            )
        {
            return Ok(false);
        }
        Ok(self
            .items
            .get(CANOE_ITEM)
            .is_some_and(|item| state.bag.has_item(item))
            && !state.flags.is_engine_flag_set("ENGINE_ALWAYS_ON_BIKE")?)
    }
}
