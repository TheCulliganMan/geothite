use crate::systems::time::TimeState;
use crate::world::collision::{PlayerTraversalState, permissions};
use crate::world::map::TilePosition;
use super::weather::{Region, Sky};

/// Icefields are a native sliding puzzle. Other lakes have rough, walkable ice.
/// Rivers, waterfalls, harbors and permanent magical ice retain their authored collision.
pub fn seasonal_water_map(map: &str) -> bool {
    matches!(map, "MnMilleLacs" | "MnLeechLake" | "MnLakeItasca" | "MnDetroitLakes"
        | "MnBoundaryWaters" | "MnRainyRiverIcefields") || map.starts_with("MnR18C") || formerly_frozen(map)
}

fn formerly_frozen(map: &str) -> bool {
    matches!(map, "MnRainyRiverIcefields" | "MnR12C00R00" | "MnR12C00R01" | "MnR13C00R00" | "MnR13C00R01" | "MnR17C00R00" | "MnR17C00R01")
}

pub fn snow_cover(time: &TimeState) -> bool {
    Sky::hours_ahead(time, Region::Superior, 0).depth > 0
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Phase {
    #[default]
    Native,
    Open,
    Frozen,
    /// An icy lake is visible but cannot be used to bypass the Surf badge.
    FrozenLocked,
}

impl Phase {
    pub fn frozen(self) -> bool { matches!(self, Self::Frozen | Self::FrozenLocked) }
}

pub fn seasonal_raw(map: &str, raw: u8) -> bool {
    seasonal_water_map(map) && (raw == permissions::WATER ||
        (formerly_frozen(map) && matches!(raw, permissions::ICE | permissions::ICE_2B)))
}

pub fn ice_fisher(id: &str) -> bool { id.starts_with("MN_ICE_FISHER_") }

/// Intentional one-tile fishing openings. Never open a hole on an actor's tile
/// or across a map seam; native collision is checked before using this mask.
pub fn ice_hole(map: &str, tile: TilePosition, width: u16, height: u16) -> bool {
    let (x, y) = (tile.x, tile.y);
    if x < 2 || y < 2 || x >= width as i16 - 2 || y >= height as i16 - 2 { return false; }
    let (holes, occupied): (&[(i16,i16)], &[(i16,i16)]) = match map {
        "MnMilleLacs" => (&[(30,15),(36,23)], &[(29,15),(35,23)]),
        "MnLeechLake" => (&[(35,23),(51,40)], &[(34,23),(50,40)]),
        "MnLakeItasca" => (&[(26,16)], &[(25,16)]),
        "MnBoundaryWaters" => (&[(14,18),(18,10)], &[(13,18),(17,10)]),
        "MnDetroitLakes" => (&[(12,26)], &[(11,26)]),
        _ => (&[], &[]),
    };
    if holes.contains(&(x,y)) { return true; }
    // Preserve the original Icefields sliding route; its authored obstacle pattern is
    // part of the puzzle. Fishing openings there are restricted to true water.
    !formerly_frozen(map) && !occupied.contains(&(x,y)) && x % 12 == 5 && y % 12 == 7
}

pub fn phase_for(map: &str, snow: bool, surf_badge: bool, position_on_surface: bool,
    traversal: PlayerTraversalState, current: Phase) -> Phase {
    if !seasonal_water_map(map) { return Phase::Native; }
    // Never melt under walking feet or freeze under a surfer. Defer until land.
    if position_on_surface {
        match traversal {
            PlayerTraversalState::Surf => {
                if current.frozen() { return current; }
                return Phase::Open;
            }
            PlayerTraversalState::Walk => return if surf_badge { Phase::Frozen } else { Phase::FrozenLocked },
        }
    }
    if snow {
        if surf_badge { Phase::Frozen } else { Phase::FrozenLocked }
    } else { Phase::Open }
}

pub fn effective_permission(map: &str, phase: Phase, tile: TilePosition,
    width: u16, height: u16, raw: u8) -> u8 {
    if phase == Phase::Native || !seasonal_raw(map, raw) { return raw; }
    if phase == Phase::Open { return permissions::WATER; }
    if ice_hole(map, tile, width, height) { return permissions::WATER; }
    if formerly_frozen(map) && raw != permissions::WATER { return raw; }
    if phase == Phase::FrozenLocked { return permissions::WALL; }
    permissions::FLOOR
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ice_and_thaw_are_safe_at_shore() {
        let map = "MnLeechLake";
        let pos = TilePosition::new(40,40);
        assert_eq!(phase_for(map,true,true,true,PlayerTraversalState::Surf,Phase::Open),Phase::Open);
        assert_eq!(phase_for(map,false,true,true,PlayerTraversalState::Walk,Phase::Frozen),Phase::Frozen);
        assert_eq!(phase_for(map,true,true,false,PlayerTraversalState::Walk,Phase::Open),Phase::Frozen);
        assert_eq!(effective_permission(map,Phase::Frozen,pos,80,80,permissions::WATER),permissions::FLOOR);
        assert_eq!(effective_permission(map,Phase::FrozenLocked,pos,80,80,permissions::WATER),permissions::WALL);
        assert_eq!(effective_permission(map,Phase::Frozen,TilePosition::new(35,23),80,80,permissions::WATER),permissions::WATER);
        assert_eq!(effective_permission("MnRainyRiverIcefields",Phase::Open,pos,80,80,permissions::ICE),permissions::WATER);
        assert_eq!(effective_permission("MnStillrootGrove",Phase::Open,pos,80,80,permissions::ICE),permissions::ICE);
    }
}