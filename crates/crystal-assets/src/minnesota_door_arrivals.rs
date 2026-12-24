//! Walk-in placement at Minnesota building entrances.

use anyhow::Result;
use crystal_core::state::GameState;
use crystal_core::systems::fair_food::FAIR_MAP;
use crystal_core::world::collision::{self, permissions};
use crystal_core::world::map::{Direction, TilePosition};
use crystal_core::world::movement::{self, PlayerMovementState};
use crystal_core::world::session::{self, WarpTransition};

use crate::{GameDataSet, MapModule};

impl GameDataSet {
    /// Resolves where a walking player lands and faces, preserving the indexed
    /// destination for scripts and return links. A paired entrance can place
    /// the player on the exit mat instead of the indexed floor anchor.
    ///
    /// # Errors
    ///
    /// Returns an error if the transition's maps or collision data cannot be loaded.
    pub fn player_warp_arrival(
        &self,
        state: &GameState,
        transition: &WarpTransition,
    ) -> Result<PlayerMovementState> {
        let trigger = &transition.trigger;
        let destination = &transition.destination;
        let authored = PlayerMovementState::new(destination.tile);
        // The northbound Gate 5 lane continues into the open plaza. Face
        // away from the return pad, as on the southbound walk back to town.
        if trigger.map_name == "MnStPaul"
            && destination.map_name == FAIR_MAP
            && trigger.permission == permissions::LADDER
            && matches!((destination.tile.x, destination.tile.y), (92 | 93, 69))
        {
            return Ok(PlayerMovementState {
                facing: Direction::Up,
                ..authored
            });
        }
        let approach = match trigger.permission {
            permissions::DOOR | permissions::DOOR_79 => Some(Direction::Up),
            permission => collision::directional_warp_facing(permission),
        };
        let Some(approach) = approach else {
            return Ok(authored);
        };
        if trigger.warp.target_warp_id <= 0
            || !trigger.map_name.starts_with("Mn")
            || !destination.map_name.starts_with("Mn")
            || !matches!(
                self.map_environment(&trigger.map_name)?,
                "TOWN" | "ROUTE" | "OUTDOOR"
            )
            || !matches!(
                self.map_environment(&destination.map_name)?,
                "INDOOR" | "GATE" | "DUNGEON"
            )
        {
            return Ok(authored);
        }

        let outside = self.map_module(&trigger.map_name)?;
        let room = self.map_module(&destination.map_name)?;
        let map = self.overworld_map(&room.id)?;
        let Some((width, height)) = map.checked_tile_bounds() else {
            return Ok(authored);
        };
        let tileset = self.tileset_collision(&room.attributes.tileset_name)?;
        let permission =
            |tile| collision::sample_collision(&map, &tileset, tile).map(|s| s.permission);
        let doorstep = movement::checked_move_by_stride(trigger.tile, approach, -1);

        // Passive floor anchors may point back into the room. Identify the
        // entrance by its active return to this particular street door.
        let entrances = room.events.warps.iter().filter_map(|exit| {
            if Some(&exit.target_map_constant) != outside.attributes.map_constant.as_ref() {
                return None;
            }
            let mat = session::warp_tile_position_checked(exit)?;
            let facing = match permission(mat)? {
                permissions::WARP_CARPET_DOWN
                    if exit.y + 1 == height
                        || (matches!(
                            room.id.as_str(),
                            "MnMinneapolisGrainExchange"
                                | "MnMinneapolisFoundryMuseum"
                                | "MnMinneapolisCommunityLibrary"
                                | "MnStPaulCapitolHall"
                        ) && permission(movement::checked_move_by_stride(
                            mat,
                            Direction::Down,
                            1,
                        )?) == Some(permissions::WALL)) =>
                {
                    Direction::Up
                }
                permissions::WARP_CARPET_UP if exit.y == 0 => Direction::Down,
                permissions::WARP_CARPET_LEFT if exit.x == 0 => Direction::Right,
                permissions::WARP_CARPET_RIGHT if exit.x + 1 == width => Direction::Left,
                _ => return None,
            };
            let index = u16::try_from(exit.target_warp_id).ok()?;
            // Some doors already target the mat and return directly to the
            // facade instead of a separate street tile.
            let direct = mat == authored.tile && index == trigger.warp.index;
            if !direct {
                let back = outside
                    .events
                    .warps
                    .iter()
                    .find(|warp| warp.index == index)?;
                if session::warp_tile_position_checked(back)? != doorstep? {
                    return None;
                }
            }
            let inside = movement::checked_move_by_stride(mat, facing, 1)?;
            // The anchor is on the mat, just inside it, or one step farther.
            let distance = inside.x.abs_diff(authored.tile.x) + inside.y.abs_diff(authored.tile.y);
            if distance > 1 || permission(inside) != Some(permissions::FLOOR) {
                return None;
            }
            if mat != authored.tile
                && (permission(authored.tile) != Some(permissions::FLOOR)
                    || !clear_entrance(room, state, mat, inside, authored.tile))
            {
                return None;
            }
            // Prefer the same lane. A split entrance can have a floor anchor
            // between two equally close mats, in which case use authored order.
            let player = PlayerMovementState {
                tile: mat,
                facing,
                ..authored
            };
            Some(((distance, exit.index), player))
        });
        Ok(entrances
            .min_by_key(|(key, _)| *key)
            .map_or(authored, |(_, player)| player))
    }
}

fn clear_entrance(
    room: &MapModule,
    state: &GameState,
    mat: TilePosition,
    inside: TilePosition,
    anchor: TilePosition,
) -> bool {
    // The edge mat and first interior step share a metatile. Map callbacks
    // can replace saved edits, so leave dynamic entrances alone.
    let block = (mat.x as u16 / 2, mat.y as u16 / 2);
    if state
        .map_block_overrides
        .get(&room.id)
        .is_some_and(|edits| edits.contains_key(&block))
        || room
            .script_block_changes
            .iter()
            .any(|edit| (edit.x / 2, edit.y / 2) == block)
    {
        return false;
    }
    if room.objects.iter().any(|object| {
        [mat, inside].iter().any(|tile| {
            object.x.abs_diff(tile.x as u16) <= object.move_range_x
                && object.y.abs_diff(tile.y as u16) <= object.move_range_y
        })
    }) {
        return false;
    }
    // Moving the landing must not put an unrelated event between the mat
    // and the original arrival. The anchor itself is a passive warp event.
    let at_inside = |x, y| (x, y) == (inside.x as u16, inside.y as u16);
    inside == anchor
        || !(room.events.warps.iter().any(|w| at_inside(w.x, w.y))
            || room.events.coord_events.iter().any(|e| at_inside(e.x, e.y))
            || room.events.bg_events.iter().any(|e| at_inside(e.x, e.y)))
}
