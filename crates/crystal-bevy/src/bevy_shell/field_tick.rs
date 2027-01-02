//! Minimal presentation evidence kept across a single authoritative field tick.

use std::collections::BTreeMap;

use anyhow::Result;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::{DEFAULT_RUNTIME_TILE_STRIDE, StepOptions, checked_move_by_stride};
use crystal_core::world::session::{OverworldSession, warp_tile_position_checked};

fn outside(tile: TilePosition, (width, height): (u16, u16)) -> bool {
    tile.x < 0
        || tile.y < 0
        || i32::from(tile.x) >= i32::from(width)
        || i32::from(tile.y) >= i32::from(height)
}

/// Retain the source for an underfoot carpet, a step into a warp or an
/// outbound connection. Only a ledge can reach the second square. Leave
/// collision, admission, dispatch and the actual move to the core tick.
pub(super) fn needs_source_scene(world: &OverworldSession, direction: Direction) -> bool {
    let tile = world.player.tile;
    let Some(step) = checked_move_by_stride(tile, direction, DEFAULT_RUNTIME_TILE_STRIDE) else {
        return true;
    };
    let Some(landing) = checked_move_by_stride(step, direction, DEFAULT_RUNTIME_TILE_STRIDE) else {
        return true;
    };
    let mut needs_jump = false;
    if !world.map.connections().is_empty() {
        let Some(bounds) = world.map.checked_tile_bounds() else { return true };
        if outside(step, bounds) {
            return true;
        }
        needs_jump = outside(landing, bounds);
    }
    for warp in &world.map_events.warps {
        let Some(at) = warp_tile_position_checked(warp) else { return true };
        if at == tile || at == step {
            return true;
        }
        needs_jump |= at == landing;
    }
    needs_jump
        && world
            .can_jump_ledge_checked(direction, StepOptions::default())
            .unwrap_or(true)
}

// The roster usually has the same order and identifiers between ticks.
// Retain their storage, but read every coordinate and facing from live state.
#[derive(Default)]
pub(super) struct Objects {
    tiles: Vec<(String, TilePosition)>,
    facings: Vec<(String, Direction)>,
}

fn store<T>(slots: &mut Vec<(String, T)>, index: usize, id: &str, value: T) {
    if let Some((key, old)) = slots.get_mut(index) {
        if key.as_str() != id {
            id.clone_into(key);
        }
        *old = value;
    } else {
        slots.push((id.to_owned(), value));
    }
}

impl Objects {
    pub(super) fn capture(&mut self, world: &OverworldSession) -> Result<()> {
        let mut count = 0;
        for (index, object) in world.objects.iter().enumerate() {
            if !world.object_has_loaded_struct(index) || !world.is_object_visible(object) {
                continue;
            }
            if let Some(id) = &object.object_identifier {
                let tile = world.object_runtime_tile_checked(index, object)?;
                store(&mut self.tiles, count, id, tile);
                count += 1;
            }
        }
        self.tiles.truncate(count);
        // BTreeMap iteration gives us a sorted index for the comparison below.
        for (index, (id, &facing)) in world.object_facings.iter().enumerate() {
            store(&mut self.facings, index, id, facing);
        }
        self.facings.truncate(world.object_facings.len());
        Ok(())
    }

    pub(super) fn moved(&self, world: &OverworldSession) -> BTreeMap<String, TilePosition> {
        self.tiles.iter().filter_map(|(id, from)| {
            let to = world.object_runtime_tiles.get(id)?;
            (from != to).then(|| (id.clone(), *from))
        }).collect()
    }

    pub(super) fn facing_changes(
        &self,
        world: &OverworldSession,
        walking: &BTreeMap<String, TilePosition>,
    ) -> Vec<(String, Direction, bool)> {
        let mut changes = Vec::new();
        let mut before = self.facings.iter().peekable();
        for (id, &direction) in &world.object_facings {
            while before.peek().is_some_and(|(key, _)| key < id) {
                before.next();
            }
            let moved = walking.contains_key(id);
            if moved || before.peek().is_none_or(|(key, old)| key != id || *old != direction) {
                changes.push((id.clone(), direction, moved));
            }
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use crystal_core::map::WarpEvent;
    use crystal_core::world::collision::{MetatileCollision, TilesetCollision, permissions};
    use crystal_core::world::map::{Direction, OverworldMapData, TilePosition};
    use crystal_core::world::session::OverworldSession;

    use super::needs_source_scene;

    #[test]
    fn walking_past_a_door_skips_the_snapshot_but_landings_keep_it() {
        let mut world = OverworldSession::new(
            OverworldMapData {
                seasonal_water: Default::default(),
                name: "test".into(),
                width: 2,
                height: 2,
                border_block: 0,
                connections: Vec::new(),
                metatile_ids: vec![0; 4],
            },
            TilesetCollision {
                metatiles: vec![MetatileCollision { collision: [permissions::FLOOR; 4] }],
            },
            TilePosition::new(1, 2),
        );
        world.map_events.warps.push(WarpEvent {
            index: 1,
            x: 1,
            y: 3,
            target_map_constant: "ROOM".into(),
            target_map: "Room".into(),
            target_warp_id: 1,
        });
        assert!(!needs_source_scene(&world, Direction::Right));
        assert!(!needs_source_scene(&world, Direction::Up));
        assert!(needs_source_scene(&world, Direction::Down));
        world.player.tile = TilePosition::new(1, 3);
        assert!(needs_source_scene(&world, Direction::Down));
        world.player.tile = TilePosition::new(1, 1);
        assert!(!needs_source_scene(&world, Direction::Down));
        world.tileset.metatiles[0].collision[2..].fill(permissions::HOP_DOWN);
        assert!(needs_source_scene(&world, Direction::Down));
    }
}
