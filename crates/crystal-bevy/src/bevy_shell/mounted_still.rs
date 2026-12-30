//! Disposable location captures. Both renderers see the same field item, sprite
//! and facing after entry callbacks and seasonal collision changes.

use anyhow::{Context, Result, ensure};
use crystal_core::systems::field_moves::{CANOE_ACTIVE_MEMORY, CANOE_ITEM};
use crystal_core::systems::map_context::SpawnMemoryUpdate;
use crystal_core::world::collision::{permissions, sample_collision};
use crystal_core::world::map::{Direction, TilePosition};

use super::{MovementMode, RuntimeGameShell};

/// Mounted North Star player in an isolated location screenshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewMount {
    /// Use the field bicycle on a legal cycling tile.
    Bike(Direction),
    /// Seat the rider on an unoccupied open-water tile.
    Canoe(Direction),
}

impl PreviewMount {
    pub(super) fn place(self, shell: &mut RuntimeGameShell, tile: TilePosition) -> Result<()> {
        let runtime = shell.runtime().clone();
        let data = runtime.data();
        let (state, world) = shell.session_mut().state_and_overworld_mut();
        ensure!(
            world.map.name.starts_with("Mn")
                && !world.objects.iter().enumerate().any(|(index, object)| {
                    world.object_runtime_tile_checked(index, object).is_ok_and(|t| t == tile)
                }),
            "mount preview needs an unoccupied Minnesota tile at {tile:?}"
        );
        let (id, facing) = match self {
            Self::Bike(facing) => ("BICYCLE", facing),
            Self::Canoe(facing) => (CANOE_ITEM, facing),
        };
        let item = data.items.get(id).with_context(|| format!("{id} missing from pack"))?;
        ensure!(
            state.bag.has_item(item) || state.bag.add_item(item, 1).map_err(anyhow::Error::msg)?,
            "no room for preview {id}"
        );
        world.set_player_facing(facing);
        match self {
            Self::Bike(_) => {
                ensure!(world.player.tile == tile, "wrong cycling tile after entry");
                if world.player.mode != MovementMode::Bike {
                    data.use_bag_bicycle_in_field(state, world, id)?;
                }
            }
            Self::Canoe(_) => {
                ensure!(
                    sample_collision(&world.map, &world.tileset, tile).is_some_and(|s| {
                        matches!(s.permission, permissions::WATER | permissions::WATER_21)
                    }),
                    "canoe preview needs open water at {tile:?}"
                );
                world.player.tile = tile;
                world.player.mode = MovementMode::Surf;
                state.script_runtime.memory.insert(CANOE_ACTIVE_MEMORY.into(), "1".into());
            }
        }
        data.commit_overworld_snapshot(state, world, SpawnMemoryUpdate::Preserve);
        Ok(())
    }
}
