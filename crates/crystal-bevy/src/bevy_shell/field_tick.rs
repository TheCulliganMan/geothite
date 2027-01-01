//! Minimal presentation evidence kept across a single authoritative field tick.

use std::collections::BTreeMap;

use anyhow::Result;
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::DEFAULT_RUNTIME_TILE_STRIDE;
use crystal_core::world::session::{OverworldSession, warp_tile_position_checked};

/// A warp can start underfoot, on a step, or at a ledge landing. A
/// connection requires leaving the source bounds. Keep the full source
/// scene for every possible heading, including forced movement.
pub(super) fn needs_source_scene(world: &OverworldSession) -> bool {
    let reach = 2 * i32::from(DEFAULT_RUNTIME_TILE_STRIDE);
    let tile = world.player.tile;
    let (x, y) = (i32::from(tile.x), i32::from(tile.y));
    if !world.map.connections().is_empty()
        && world.map.checked_tile_bounds().is_none_or(|(width, height)| {
            x < reach || y < reach || x + reach >= i32::from(width) || y + reach >= i32::from(height)
        })
    {
        return true;
    }
    world.map_events.warps.iter().any(|warp| {
        warp_tile_position_checked(warp).is_none_or(|at| {
            (x - i32::from(at.x)).abs() + (y - i32::from(at.y)).abs() <= reach
        })
    })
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
