use crate::systems::time::TimeState;
use crate::world::collision::{PlayerTraversalState, permissions};
use crate::world::map::TilePosition;
use super::weather::{Region, Sky};

/// Natural outdoor ice may cause one extra step. Authored indoor puzzles keep native sliding.
/// Rivers, waterfalls, harbors and permanent magical ice retain their authored collision.
pub fn seasonal_water_map(map: &str) -> bool {
    matches!(map, "MnMilleLacs" | "MnLeechLake" | "MnLakeItasca" | "MnDetroitLakes"
        | "MnBoundaryWaters" | "MnRainyRiverIcefields" | "MnLayeredFen"
        | "MnBrainerd" | "MnGrandRapids" | "MnBemidji" | "MnMankato" | "MnRochester" | "MnEly" | "MnMinneapolis"
        | "MnFormerShores" | "MnTallTaleTrail" | "MnR04C00R00"
        | "MnR01C00R00" | "MnR05C00R00" | "MnR05C00R01"
        | "MnR06C00R00" | "MnR06C00R01"
        | "MnR09C00R00" | "MnR09C01R00" | "MnR09C01R01"
        | "MnR14C00R00" | "MnR14C01R00" | "MnR14C01R01")
        || ["MnBoundarySafariC0", "MnR07C0", "MnR08C0", "MnR12C0", "MnR13C0",
            "MnR15C0", "MnR18C0", "MnR19C0", "MnR20C0"]
            .iter().any(|prefix| map.starts_with(*prefix))
        || formerly_frozen(map)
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
        (map == "MnR04C00R00" && raw == permissions::WATER_21) ||
        (formerly_frozen(map) && matches!(raw, permissions::ICE | permissions::ICE_2B)))
}

/// On a mixed watershed, only the separately authored and collision-audited
/// standing basin freezes. Bounds are native 16px movement coordinates.
pub fn seasonal_basin(map: &str, tile: TilePosition) -> bool {
    match map {
        // Exact closed ponds from native 3db3b059 geometry, WATER cells
        // within these bounds form single four-connected components (16,
        // 32, 48, 36, 36 cells). Their other channels touch external map
        // edges; never freeze the west/south flowing water of Route 6.
        // Grand Rapids' authored mill basin is one sealed 280-cell WATER
        // component with no map-edge connection or waterfall. The boardwalk
        // and dry mill shore remain native; no other river is changed.
        "MnGrandRapids" => (6..=41).contains(&tile.x) && (34..=43).contains(&tile.y),
        "MnR01C00R00" => (4..=7).contains(&tile.x) && (4..=7).contains(&tile.y),
        "MnR05C00R00" => (6..=13).contains(&tile.x) && (6..=11).contains(&tile.y),
        "MnR05C00R01" => (48..=57).contains(&tile.x) && (12..=19).contains(&tile.y),
        "MnR06C00R00" => (10..=17).contains(&tile.x) && (4..=9).contains(&tile.y),
        "MnR06C00R01" => (46..=53).contains(&tile.x) && (28..=33).contains(&tile.y),
        // Actual Minneapolis standing-water components in the 2603 city
        // bank: lake neighborhood (80 cells), its enclosed 4-cell dock
        // pocket at 14..15,32..33, and south pond (32). All are
        // physically separate from the 340-cell north/south river system
        // (246 WATER, 16 WATERFALL, 6 buoy and 72 bridge quadrants).
        // Raw WATER gates this mask: dry piers/city streets are unchanged.
        "MnMinneapolis" => ((4..=17).contains(&tile.x) && (34..=43).contains(&tile.y))
            || ((14..=15).contains(&tile.x) && (32..=33).contains(&tile.y))
            || ((20..=27).contains(&tile.x) && (58..=61).contains(&tile.y)),
        // Route 9 quarry excavation: one 284-cell lake spanning the
        // native seam plus four separate, enclosed pits (44,44,36,44).
        // The creek components on the west remain open under its bridge.
        "MnR09C00R00" => ((48..=63).contains(&tile.x) && (24..=39).contains(&tile.y))
            || ((10..=19).contains(&tile.x) && (6..=11).contains(&tile.y)),
        "MnR09C01R00" => ((0..=7).contains(&tile.x) && (24..=39).contains(&tile.y))
            || ((50..=59).contains(&tile.x) && (2..=7).contains(&tile.y))
            || ((54..=61).contains(&tile.x) && (28..=33).contains(&tile.y)),
        "MnR09C01R01" => (10..=19).contains(&tile.x) && (14..=19).contains(&tile.y),
        // Route 14's 172-cell Survey Pond, 16-cell upper pocket and the
        // separate east/fen pools. The 28-cell fen crosses the south seam;
        // don't put a hole on that seam or freeze the young Mississippi.
        "MnR14C00R00" => ((4..=17).contains(&tile.x) && (6..=21).contains(&tile.y))
            || ((30..=33).contains(&tile.x) && (2..=5).contains(&tile.y)),
        "MnR14C01R00" => ((22..=25).contains(&tile.x) && (18..=21).contains(&tile.y))
            || ((16..=19).contains(&tile.x) && (46..=47).contains(&tile.y)),
        "MnR14C01R01" => ((16..=19).contains(&tile.x) && (0..=5).contains(&tile.y))
            || ((22..=23).contains(&tile.x) && (0..=5).contains(&tile.y)),
        _ => seasonal_water_map(map),
    }
}

pub fn seasonal_raw_at(map: &str, tile: TilePosition, raw: u8) -> bool {
    seasonal_basin(map, tile) && seasonal_raw(map, raw)
}

pub fn ice_fisher(id: &str) -> bool { id.starts_with("MN_ICE_FISHER_") }

/// Intentional one-tile fishing openings. Never open a hole on an actor's tile
/// or across a map seam; native collision is checked before using this mask.
pub fn ice_hole(map: &str, tile: TilePosition, width: u16, height: u16) -> bool {
    let (x, y) = (tile.x, tile.y);
    if x < 2 || y < 2 || x >= width as i16 - 2 || y >= height as i16 - 2 { return false; }
    let holes: &[(i16,i16)] = match map {
        "MnBoundarySafariC00R00" => &[(32,23),(35,43),(57,32),(48,6)], // 1253 water/ice
        "MnBoundarySafariC00R01" => &[(59,7),(37,20),(2,41),(25,2)], // 1697 water/ice
        "MnBoundarySafariC00R02" => &[(23,5)], // 154 water/ice
        "MnBoundarySafariC01R00" => &[(4,30),(37,33),(56,43)], // 1033 water/ice
        "MnBoundarySafariC01R01" => &[(18,16),(4,2),(25,2),(46,2)], // 1622 water/ice
        "MnBoundarySafariC01R02" => &[(4,2)], // 396 water/ice
        // Native town basins, including the Brainerd public lake and Lake
        // Bemidji. The Headwaters design classifies the other three as ponds.
        // Each mouth has verified raw WATER, a dry FLOOR neighbour and no
        // event/actor/warp overlap in the current installed map.
        "MnBrainerd" => &[(40,15),(56,21)],
        "MnGrandRapids" => &[(19,36),(28,36)], // dry bank at (19,35), dock at (27,36)
        "MnBemidji" => &[(32,28),(30,42)],
        "MnMankato" => &[(36,8),(39,29)],
        "MnRochester" => &[(32,24)],
        "MnEly" => &[(11,10)],
        // Two public lake-neighborhood pier holes and one south pond hole.
        // Native FLOOR on (6,36), (15,42), (23,57) permits ordinary bank fishing.
        "MnMinneapolis" => &[(5,36),(15,41),(23,58)],
        // Verified WATER with adjacent ordinary FLOOR and no event or
        // actor overlap; anglers can use the holes without entering ice.
        "MnR01C00R00" => &[(6,7)],
        "MnR05C00R00" => &[(10,11)],
        "MnR05C00R01" => &[(52,19)],
        "MnR06C00R00" => &[(12,9)],
        "MnR06C00R01" => &[(49,33)],
        "MnR04C00R00" => &[(26,10),(31,11)], // upper fishing pond, verified public piers
        "MnFormerShores" => &[(30,7)], // documented side fishing pond
        "MnTallTaleTrail" => &[(6,9)], // Babehemoth pool, separate from rare encounter

        "MnBoundaryWaters" => &[(14,18),(18,10),(5,4)], // 376 water/ice
        "MnDetroitLakes" => &[(12,26),(27,31)], // 277 water/ice
        "MnLayeredFen" => &[(15,7),(23,17),(32,16)], // two standing ponds, dry-bank access
        "MnLakeItasca" => &[(26,16),(23,33)], // 380 water/ice
        // The mainland shore opening (32,22), reachable from dry
        // (31,22) or (32,21), supports rods before the Surf badge.
        // Retain the four native offshore holes and both angler sites.
        "MnLeechLake" => &[(35,23),(51,40),(55,6),(57,24),(32,22)], // 783 water/ice
        "MnMilleLacs" => &[(30,15),(36,23),(17,29)], // 567 water/ice
        "MnR07C00R00" => &[(6,6),(31,7)], // 880 water/ice
        "MnR07C00R01" => &[(47,4),(27,13),(60,16)], // 927 water/ice
        "MnR08C00R00" => &[(15,10)], // 364 water/ice
        "MnR08C00R01" => &[(34,6),(57,10),(30,26)], // 928 water/ice
        "MnR08C01R00" => &[(7,22)], // 16 water/ice
        "MnR08C01R01" => &[(7,15)], // 136 water/ice
        "MnR12C00R00" => &[(21,8)], // 474 water/ice
        "MnR12C00R01" => &[(26,4)], // 100 water/ice
        "MnR13C00R00" => &[(47,11)], // 364 water/ice
        "MnR13C00R01" => &[(42,8)], // 503 water/ice
        "MnR13C00R02" => &[(45,14)], // 80 water/ice
        "MnR09C00R00" => &[(54,24),(55,39),(15,11)],
        "MnR09C01R00" => &[(7,32),(54,7),(59,31)],
        "MnR09C01R01" => &[(15,19)],
        "MnR14C00R00" => &[(17,12),(14,21),(32,5)],
        "MnR14C01R00" => &[(24,21)],
        "MnR14C01R01" => &[(18,5),(22,3)],
        "MnR15C00R00" => &[(25,2)], // 416 water/ice
        "MnR17C00R00" => &[(17,7)], // 172 water/ice
        "MnR17C00R01" => &[(19,4)], // 184 water/ice
        "MnR18C00R00" => &[(25,16),(48,20),(60,30),(7,36)], // 3046 water/ice
        "MnR18C01R00" => &[(13,20),(3,35)], // 726 water/ice
        "MnR19C00R00" => &[(29,10)], // 228 water/ice
        "MnR20C00R00" => &[(49,29),(18,24),(61,21),(29,3)], // 1267 water/ice
        "MnR20C00R01" => &[(46,2)], // 116 water/ice
        "MnR20C01R00" => &[(12,18),(52,21),(37,27)], // 982 water/ice
        "MnR20C01R01" => &[(32,2)], // 76 water/ice
        "MnRainyRiverIcefields" => &[(14,8),(53,37)], // 692 water/ice
        _ => &[],
    };
    holes.contains(&(x,y))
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
    if phase == Phase::Native || !seasonal_raw_at(map, tile, raw) { return raw; }
    if phase == Phase::Open {
        return if matches!(raw, permissions::WATER | permissions::WATER_21) { raw } else { permissions::WATER };
    }
    // The lower sculpture pond is ornamental and enclosed. The actual
    // Rose Walk runtime overlay adds the upper pond's public piers; that
    // separate natural/fishing pond uses the ordinary seasonal rules.
    if map == "MnR04C00R00" && raw == permissions::WATER_21 && tile.y >= 20 { return permissions::WALL; }
    if ice_hole(map, tile, width, height) { return permissions::WATER; }
    // Formerly permanent outdoor ice remains passable before Surf.
    if formerly_frozen(map) && raw != permissions::WATER { return permissions::FLOOR; }
    if phase == Phase::FrozenLocked { return permissions::WALL; }
    permissions::FLOOR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earlier_closed_ponds_freeze_without_opening_a_pre_surf_shortcut() {
        for (map, water, hole, outside) in [
            ("MnR01C00R00", (5,5), (6,7), (12,33)),
            ("MnR05C00R00", (10,9), (10,11), (44,0)),
            ("MnR05C00R01", (52,15), (52,19), (52,36)),
            ("MnR06C00R00", (14,6), (12,9), (6,26)),
            ("MnR06C00R01", (49,30), (49,33), (26,23)),
        ] {
            let pos = |(x,y)| TilePosition::new(x,y);
            let phase=phase_for(map,true,false,false,PlayerTraversalState::Walk,Phase::Native);
            assert_eq!(phase,Phase::FrozenLocked);
            assert_eq!(effective_permission(map,phase,pos(water),64,48,permissions::WATER),permissions::WALL);
            assert_eq!(effective_permission(map,phase,pos(hole),64,48,permissions::WATER),permissions::WATER);
            assert_eq!(effective_permission(map,phase,pos(outside),64,48,permissions::WATER),permissions::WATER);
            assert_eq!(effective_permission(map,Phase::Frozen,pos(water),64,48,permissions::WATER),permissions::FLOOR);
            assert_eq!(effective_permission(map,Phase::Open,pos(water),64,48,permissions::WATER),permissions::WATER);
            assert_eq!(effective_permission(map,Phase::Frozen,pos(outside),64,48,permissions::WATER),permissions::WATER);
            assert_eq!(effective_permission(map,Phase::Frozen,pos(water),64,48,permissions::WALL),permissions::WALL);
        }
    }

    #[test]
    fn minneapolis_only_standing_water_freezes_around_its_flows() {
        let map="MnMinneapolis";
        let pos=|(x,y)|TilePosition::new(x,y);
        for p in [(10,40),(23,60),(14,32),(15,32),(14,33),(15,33)] {
            assert_eq!(effective_permission(map,Phase::Frozen,pos(p),80,64,permissions::WATER),permissions::FLOOR);
            assert_eq!(effective_permission(map,Phase::FrozenLocked,pos(p),80,64,permissions::WATER),permissions::WALL);
            assert_eq!(effective_permission(map,Phase::Open,pos(p),80,64,permissions::WATER),permissions::WATER);
        }
        for p in [(5,36),(15,41),(23,58),(34,30)] {
            for phase in [Phase::Frozen,Phase::FrozenLocked,Phase::Open] {
                assert_eq!(effective_permission(map,phase,pos(p),80,64,permissions::WATER),permissions::WATER);
            }
        }
        for phase in [Phase::Frozen,Phase::FrozenLocked,Phase::Open] {
            assert_eq!(effective_permission(map,phase,pos((34,8)),80,64,permissions::WATERFALL),permissions::WATERFALL);
        }
    }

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
#[cfg(test)]
mod grand_rapids_basin_tests {
    use super::*;
    #[test]
    fn enclosed_mill_basin_freezes_without_surrounding_land_or_new_holes() {
        for p in [TilePosition::new(6,34),TilePosition::new(41,41),TilePosition::new(19,36),TilePosition::new(28,36)] {
            assert!(seasonal_raw_at("MnGrandRapids",p,permissions::WATER));
            assert!(!seasonal_raw_at("MnGrandRapids",p,permissions::FLOOR));
        }
        assert!(!seasonal_raw_at("MnGrandRapids",TilePosition::new(23,33),permissions::WATER));
        assert!(!seasonal_raw_at("MnGrandRapids",TilePosition::new(42,42),permissions::WATER));
        assert!(ice_hole("MnGrandRapids",TilePosition::new(19,36),48,48));
        assert!(ice_hole("MnGrandRapids",TilePosition::new(28,36),48,48));
        assert!(!ice_hole("MnGrandRapids",TilePosition::new(20,36),48,48));
    }
}
