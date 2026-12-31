use crate::systems::time::TimeState;
use crate::world::collision::{PlayerTraversalState, permissions};
use crate::world::map::TilePosition;
use super::weather::{Region, Sky};

/// Both Iron Descent chunks contain the same open Superior shoreline.
/// The source labels this one connected south-edge component "Superior
/// glimpse below the road". No inland standing water exists on these maps.
/// Kept explicit for restoring old saves from the formerly frozen shore.
pub fn superior_descent(map: &str) -> bool {
    matches!(map, "MnR10C00R00" | "MnR10C01R00")
}

/// Natural outdoor ice may cause one extra step. Authored indoor puzzles keep native sliding.
/// Standing lakes freeze, including inland waters on routes near Superior.
/// Waterfalls, open Superior and permanent magical ice keep authored collision.
pub fn seasonal_water_map(map: &str) -> bool {
    matches!(map, "MnMilleLacs" | "MnLeechLake" | "MnLakeItasca" | "MnDetroitLakes"
        | "MnBoundaryWaters" | "MnRainyRiverIcefields" | "MnLayeredFen"
        | "MnBrainerd" | "MnGrandRapids" | "MnBemidji" | "MnMankato" | "MnRochester"
        | "MnEly" | "MnSoudan" | "MnMinneapolis"
        | "MnFormerShores" | "MnTallTaleTrail" | "MnR04C00R00"
        | "MnR11C00R01" | "MnR11C00R02"
        | "MnR01C00R00" | "MnR03C00R01" | "MnR05C00R00" | "MnR05C00R01"
        | "MnR06C00R00" | "MnR06C00R01"
        | "MnR09C00R00" | "MnR09C01R00" | "MnR09C01R01"
        | "MnR14C00R00" | "MnR14C01R00" | "MnR14C01R01")
        || ["MnBoundarySafariC0", "MnR07C0", "MnR08C0", "MnR12C0", "MnR13C0",
            "MnR15C0", "MnR18C0", "MnR19C0", "MnR20C0"]
            .iter().any(|prefix| map.starts_with(*prefix))
        || formerly_frozen(map) || river_ice_map(map) || map=="MnElyShorePass"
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

/// The fenced ornamental pond on Route 3's south approach occupies 38
/// original WATER cells. Its full north/east/west WALL perimeter and
/// southern BUOY chain have no entry or fishing access. It freezes
/// visually like the park sculpture pond, not as a new traversable lake.
pub fn r3_ornamental_pond(tile: TilePosition)->bool {
    ((28..=35).contains(&tile.x) && (10..=13).contains(&tile.y))
        || ((29..=34).contains(&tile.x) && tile.y==14)
}

/// On a mixed watershed, only the separately authored and collision-audited
/// standing basin freezes. Bounds are native 16px movement coordinates.
pub fn standing_basin(map: &str, tile: TilePosition) -> bool {
    match map {
        // Exact closed ponds from native 3db3b059 geometry, WATER cells
        // of the early creek routes. Route 6 has an additional real lake,
        // Needle Lake, crossing the native seam north of its separate outlet.
        // Grand Rapids' authored mill basin is one sealed 280-cell WATER
        // component with no map-edge connection or waterfall. The boardwalk
        // and dry mill shore remain native; no other river is changed.
        "MnGrandRapids" => (6..=41).contains(&tile.x) && (34..=43).contains(&tile.y),
        "MnR03C00R01" => r3_ornamental_pond(tile),
        "MnR01C00R00" => (4..=7).contains(&tile.x) && (4..=7).contains(&tile.y),
        "MnR05C00R00" => (6..=13).contains(&tile.x) && (6..=11).contains(&tile.y),
        "MnR05C00R01" => (48..=57).contains(&tile.x) && (12..=19).contains(&tile.y),
        "MnR06C00R00" => ((10..=17).contains(&tile.x) && (4..=9).contains(&tile.y))
            || ((1..=39).contains(&tile.x) && (26..=47).contains(&tile.y)),
        "MnR06C00R01" => ((46..=53).contains(&tile.x) && (28..=33).contains(&tile.y))
            || ((2..=39).contains(&tile.x) && (0..=15).contains(&tile.y)),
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
        // Three enclosed freshwater kettle ponds west of the North Shore.
        // Exact raw WATER components: 36 and 44 on the basalt trail, 48
        // in the wooded Split Rock approach. Superior is east of these
        // bounds; separate waterfalls, outlet channels and coves stay wet.
        "MnR11C00R01" => ((4..=11).contains(&tile.x) && (16..=21).contains(&tile.y))
            || ((6..=15).contains(&tile.x) && (34..=39).contains(&tile.y)),
        "MnR11C00R02" => (6..=15).contains(&tile.x) && (8..=15).contains(&tile.y),
        _ => seasonal_water_map(map) && !river_ice_map(map),
    }
}

/// River ice has its own explicit authoring contract. It is never inferred
/// from a map name like North Shore or from a water pixel. A profile leaves
/// a continuous two-or-more-tile flowing channel. Alternating notches cut
/// into the shelves so walking is a short-step maze, not another flat lake.
/// Adjacent source chunks use the same chart coordinates.
pub fn river_ice_map(map: &str) -> bool {
    matches!(map, "MnR16C00R00" | "MnR16C01R00"
        | "MnMoorhead" | "MnStCloud" | "MnWinona" | "MnStPaul"
        | "MnR01C00R00"
        | "MnR06C00R01" | "MnR09C00R00" | "MnR09C00R01"
        | "MnR14C00R00" | "MnR14C00R01" | "MnMinneapolis")
}

/// A continuous channel, with staggered open cuts near its bank edges.
/// Four-phase triangular bends move the channel at most one cell per step.
fn shelf(along: i16, across: i16, center: i16, half_channel: i16) -> bool {
    let bend = match along.rem_euclid(12) { 0..=2 => -1, 3..=5 => 0, 6..=8 => 1, _ => 0 };
    let offset = across - (center + bend);
    let distance = offset.abs();
    // Adjacent rows' channels overlap. Never form an ice dam.
    if distance <= half_channel { return false; }
    // Pocket leads alternate from each bank; they leave the outermost edge
    // intact on wide shelves, rather than filling the whole river at random.
    let phase = (along + if offset > 0 { 5 } else { 0 }).rem_euclid(10);
    !(phase == 0 || phase == 1) || distance > half_channel + 2
}

pub fn river_ice_at(map: &str, tile: TilePosition) -> bool {
    let (x,y)=(tile.x,tile.y);
    match map {
        // The Red River proper and the separate drainage channel. Both
        // offsets use one route-wide coordinate system across x63/64.
        "MnR16C00R00" if x < 40 => shelf(y,x, if y < 18 {18} else {19},1),
        "MnR16C00R00" => x <= 61 && shelf(y,x,63,1),
        "MnR16C01R00" => x >= 2 && shelf(y,x+64,63,1),
        // The Red River through Moorhead, and Winona's narrow river edge.
        "MnMoorhead" => shelf(y,x,5,1),
        "MnWinona" => shelf(y,x,28,1),
        // St Cloud has a horizontal broad channel and a tight right-angle
        // southward branch. Keep their shared elbow wet.
        "MnStCloud" if x >= 43 && y >= 19 => shelf(y,x,45,1),
        "MnStCloud" => shelf(x,y,18,1),
        // St Paul river bends across both necessary land bridges.
        "MnStPaul" if x >= 74 && y >= 54 => shelf(y,x,76,1),
        "MnStPaul" => shelf(x,y, if x < 30 {51} else if x < 60 {52} else {53},1),
        // Mixed standing ponds and distinct authored channels.
        "MnR01C00R00" if y >= 30 => shelf(x,y,34,1),
        "MnR06C00R01" if (26..=37).contains(&x) && y >= 22 => shelf(y,x,32,1),
        // The quarry and young Mississippi are distinct from their lakes.
        "MnR09C00R00" if (22..=33).contains(&x) && y >= 20 => shelf(y,x,28,1),
        "MnR09C00R01" => shelf(y+48,x,28,1),
        "MnR14C00R00" if x >= 36 => shelf(y,x,48,2),
        "MnR14C00R01" => shelf(y+48,x,48,1),
        "MnMinneapolis" if (30..=37).contains(&x) => shelf(y,x,34,1),
        _ => false,
    }
}

/// The runtime, Guide encounter atlas, and both renderers consume this
/// same region mask. Lake holes and retained river channels stay WATER.
pub fn seasonal_basin(map: &str, tile: TilePosition) -> bool {
    standing_basin(map,tile) || river_ice_at(map,tile)
}

pub fn seasonal_raw_at(map: &str, tile: TilePosition, raw: u8) -> bool {
    seasonal_basin(map, tile) && seasonal_raw(map, raw)
}

pub fn ice_fisher(id: &str) -> bool { id.starts_with("MN_ICE_FISHER_") }

/// Extra interior fishing openings were individually selected from the real
/// connected native standing-water components. Each lies in a complete
/// water ring, at least three cells from a seam, and leaves the original
/// ice component connected; no raw actor/event/warp overlaps.
pub fn interior_ice_holes(map:&str)->&'static [(i16,i16)] {
    match map {
        "MnBemidji" => &[(41,40),(44,30)],
        // The separate 220-cell west pond has its own two deep openings,
        // not just the existing shack and eight holes on the 1033-cell lake.
        "MnBoundarySafariC00R00" => &[(43,33),(46,19),(51,39),(60,44),(13,21),(18,23)],
        "MnBoundarySafariC00R01" => &[(50,32),(22,24),(54,20),(12,29),(44,41),(40,30),(17,43)],
        "MnBoundarySafariC00R02" => &[(35,9)],
        "MnBoundarySafariC01R00" => &[(9,40),(48,11),(32,43),(8,12)],
        "MnBoundarySafariC01R01" => &[(12,34),(7,25),(20,28),(19,41),(35,6),(49,13)],
        "MnBoundarySafariC01R02" => &[(25,6),(14,5),(50,4)],
        "MnBoundaryWaters" => &[(8,12),(12,8)],
        "MnBrainerd" => &[(52,10),(55,14)],
        "MnGrandRapids" => &[(14,39),(36,39)],
        "MnDetroitLakes" => &[(4,31)],
        "MnEly" => &[(7,12)],
        "MnLakeItasca" => &[(37,14),(26,40)],
        "MnLayeredFen" => &[(14,19),(9,6)],
        "MnLeechLake" => &[(47,16),(40,33),(53,13)],
        "MnMankato" => &[(35,26),(40,10)],
        "MnMilleLacs" => &[(28,31),(41,33),(42,13)],
        "MnMinneapolis" => &[(10,40),(26,60)],
        "MnR05C00R00" => &[(9,7)],
        "MnR05C00R01" => &[(51,14)],
        "MnR06C00R00" => &[(9,37),(18,41),(16,5)],
        "MnR06C00R01" => &[(33,4),(20,3),(52,29)],
        "MnR07C00R00" => &[(36,26),(44,19),(57,26),(27,43),(8,9)],
        "MnR07C00R01" => &[(40,31),(54,27),(35,7),(41,14),(10,23)],
        "MnR08C00R00" => &[(20,22),(49,20),(60,32)],
        "MnR08C00R01" => &[(45,20),(52,29),(41,12),(40,31)],
        "MnR08C01R01" => &[(3,20),(3,27)],
        "MnR09C00R00" => &[(57,31),(13,7)],
        "MnR09C01R00" => &[(3,31),(56,4),(55,32)],
        "MnR09C01R01" => &[(13,15)],
        "MnR11C00R01" => &[(8,18),(11,36)],
        "MnR11C00R02" => &[(11,12)],
        "MnR12C00R00" => &[(31,26),(50,15),(26,10)],
        "MnR12C00R01" => &[(13,3)],
        "MnR13C00R00" => &[(11,15),(47,43)],
        "MnR13C00R01" => &[(52,16),(54,5)],
        "MnR13C00R02" => &[(50,18),(11,18)],
        "MnR14C00R00" => &[(7,9)],
        "MnR15C00R00" => &[(33,8),(37,21),(39,32)],
        "MnR17C00R00" => &[(33,29),(18,12)],
        "MnR17C00R01" => &[(28,25),(22,10)],
        "MnR18C00R00" => &[(38,39),(45,47),(19,51),(28,44),(50,57),(44,31),(44,74),(30,32),(52,40),(23,71),(37,24)],
        "MnR18C01R00" => &[(7,47),(6,59),(7,27)],
        "MnR19C00R00" => &[(50,36),(11,18),(27,13)],
        "MnR20C00R00" => &[(10,17),(44,20),(24,16),(32,23),(39,7)],
        "MnR20C01R00" => &[(43,12),(6,9),(30,20),(38,17),(30,40)],
        "MnR20C01R01" => &[(30,10)],
        "MnRainyRiverIcefields" => &[(25,18),(38,28),(45,33)],
        "MnTallTaleTrail" => &[(14,14)],
        _=>&[],
    }
}

/// Seasonal two-by-two ice fishing houses. Each originates at an aligned
/// metatile and has a navigable ring of real ice. No collision/art persists
/// after thaw; they are small closed shelters, not new warp destinations.
pub fn ice_shack_origins(map:&str)->&'static [(i16,i16)] {
    match map {
        "MnBemidji" => &[(40,42)],
        "MnBoundarySafariC00R00" => &[(42,30),(16,18)],
        "MnBoundarySafariC00R01" => &[(52,32),(24,24)],
        "MnBoundarySafariC01R00" => &[(8,42)],
        "MnBoundarySafariC01R01" => &[(14,34),(6,22)],
        "MnBoundarySafariC01R02" => &[(24,8)],
        "MnBoundaryWaters" => &[(10,12)],
        "MnBrainerd" => &[(54,10)],
        "MnGrandRapids" => &[(16,40)],
        "MnDetroitLakes" => &[(4,28)],
        "MnLakeItasca" => &[(38,10)],
        "MnLeechLake" => &[(46,18)],
        "MnMilleLacs" => &[(28,28)],
        "MnR06C00R00" => &[(8,34)],
        "MnR06C00R01" => &[(32,6)],
        "MnR07C00R00" => &[(38,26)],
        "MnR07C00R01" => &[(40,28)],
        "MnR08C00R00" => &[(20,18)],
        "MnR08C00R01" => &[(44,22)],
        "MnR09C00R00" => &[(56,28)],
        "MnR12C00R00" => &[(30,28)],
        "MnR13C00R00" => &[(10,12)],
        "MnR13C00R01" => &[(54,16)],
        "MnR15C00R00" => &[(32,10)],
        "MnR18C00R00" => &[(38,36),(44,44),(18,48)],
        "MnR18C01R00" => &[(6,44)],
        "MnR20C00R00" => &[(10,14)],
        "MnR20C01R00" => &[(42,14)],
        "MnRainyRiverIcefields" => &[(24,20)],
        _=>&[],
    }
}

pub fn ice_shack_origin(map:&str,tile:TilePosition)->Option<TilePosition> {
    ice_shack_origins(map).iter().find_map(|&(x,y)|
        ((x..=x+1).contains(&tile.x)&&(y..=y+1).contains(&tile.y))
            .then_some(TilePosition::new(x,y)))
}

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
        "MnR06C00R00" => &[(12,9),(29,43)],
        "MnR06C00R01" => &[(49,33),(28,12)],
        "MnR04C00R00" => &[(26,10),(31,11)], // upper fishing pond, verified public piers
        "MnElyShorePass" => &[(6,26),(7,35),(44,30),(51,9),(15,60)],
        "MnFormerShores" => &[(30,7)], // documented side fishing pond
        "MnTallTaleTrail" => &[(6,9)], // Babehemoth pool, separate from rare encounter

        "MnBoundaryWaters" => &[(14,18),(18,10),(5,4),(87,6),(106,32)],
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
        "MnR11C00R01" => &[(4,18),(15,37)],
        "MnR11C00R02" => &[(15,11)],
        "MnR12C00R00" => &[(21,8)], // 474 water/ice
        "MnR12C00R01" => &[(26,4)], // 100 water/ice
        "MnR13C00R00" => &[(47,11),(84,16),(77,34)],
        "MnR13C00R01" => &[(42,8),(80,13),(114,12)],
        "MnR13C00R02" => &[(45,14),(76,10),(108,17)],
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
    holes.contains(&(x,y)) || interior_ice_holes(map).contains(&(x,y))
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
    // The Soudan view of Lake Vermilion sits behind a continuous
    // breakwater. Ice follows Ely's calendar but never opens a shortcut.
    if map == "MnSoudan" || (map == "MnR03C00R01" && r3_ornamental_pond(tile)) {
        return permissions::WALL;
    }
    if ice_shack_origin(map,tile).is_some() { return permissions::WALL; }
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
    fn iron_descent_superior_never_changes_raw_water_or_creates_ice_props() {
        for (map,w,h) in [("MnR10C00R00",64,40),("MnR10C01R00",32,40)] {
            assert!(superior_descent(map));assert!(!seasonal_water_map(map));
            assert!(interior_ice_holes(map).is_empty()&&ice_shack_origins(map).is_empty());
            for snow in [false,true] { for badge in [false,true] { for surface in [false,true] {
                for traversal in [PlayerTraversalState::Walk,PlayerTraversalState::Surf] {
                    assert_eq!(phase_for(map,snow,badge,surface,traversal,Phase::Frozen),Phase::Native);
                }
            }}}
            for y in 0..h as i16 { for x in 0..w as i16 {
                let p=TilePosition::new(x,y);
                assert!(!seasonal_basin(map,p));assert!(!ice_hole(map,p,w,h));
                assert!(ice_shack_origin(map,p).is_none());
                for raw in [permissions::WATER,permissions::WALL,permissions::FLOOR,permissions::WATERFALL] {
                    assert_eq!(effective_permission(map,Phase::Frozen,p,w,h,raw),raw);
                    assert_eq!(effective_permission(map,Phase::FrozenLocked,p,w,h,raw),raw);
                    assert_eq!(effective_permission(map,Phase::Open,p,w,h,raw),raw);
                }
            }}
        }
        // FAY's inland pond is a separate frozen basin, with an existing hole.
        let name="MnR11C00R01";let pos=TilePosition::new(7,18);let hole=TilePosition::new(8,18);
        assert!(!superior_descent(name));assert!(standing_basin(name,pos));
        assert_eq!(effective_permission(name,Phase::Frozen,pos,64,48,permissions::WATER),permissions::FLOOR);
        assert!(ice_hole(name,hole,64,48));
        assert_eq!(effective_permission(name,Phase::Frozen,hole,64,48,permissions::WATER),permissions::WATER);
    }

    #[test]
    fn earlier_closed_ponds_freeze_without_opening_a_pre_surf_shortcut() {
        for (map, water, hole, outside) in [
            ("MnR01C00R00", (5,5), (6,7), (12,34)),
            ("MnR05C00R00", (10,9), (10,11), (54,0)),
            ("MnR05C00R01", (52,15), (52,19), (57,36)),
            ("MnR06C00R00", (14,6), (12,9), (6,25)),
            ("MnR06C00R01", (49,30), (49,33), (32,23)),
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
        for p in [(11,40),(23,60),(14,32),(15,32),(14,33),(15,33)] {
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
    #[test]
    fn river_maze_retains_open_spine_and_badge_with_safe_phase() {
        let map="MnR16C00R00";
        let p=|x,y|TilePosition::new(x,y);
        for y in 3..45 {
            // Nothing freezes the route seam, and the meander retains at least
            // three adjacent open cells in the Red River's wide central reach.
            for x in [62,63] {
                assert_eq!(effective_permission(map,Phase::Frozen,p(x,y),64,48,permissions::WATER),permissions::WATER);
            }
            for x in [0,1] {
                assert_eq!(effective_permission("MnR16C01R00",Phase::Frozen,p(x,y),32,48,permissions::WATER),permissions::WATER);
            }
            assert!((15..=22).filter(|&x| !river_ice_at(map,p(x,y))).count()>=3);
        }
        let ice=p(15,6);
        assert!(river_ice_at(map,ice));
        assert_eq!(effective_permission(map,Phase::Frozen,ice,64,48,permissions::WATER),permissions::FLOOR);
        assert_eq!(effective_permission(map,Phase::FrozenLocked,ice,64,48,permissions::WATER),permissions::WALL);
        assert_eq!(phase_for(map,false,true,true,PlayerTraversalState::Walk,Phase::Frozen),Phase::Frozen);
        assert_eq!(phase_for(map,true,true,true,PlayerTraversalState::Surf,Phase::Open),Phase::Open);
        assert_eq!(effective_permission(map,Phase::Frozen,ice,64,48,permissions::WATERFALL),permissions::WATERFALL);
        for map in ["MnR10C00R00","MnR10C01R00","MnDuluth","MnGrandMarais","MnR11C01R00","MnR11C01R01","MnR11C01R02","MnR11C01R03"] {
            assert!(!seasonal_water_map(map));
            assert_eq!(effective_permission(map,Phase::Frozen,p(24,24),64,48,permissions::WATER),permissions::WATER);
        }
    }

    #[test]
    fn middle_ice_openings_and_shacks_obey_live_snow_only_collision() {
        for (map,p,origin) in [
            ("MnLeechLake",(47,16),(46,18)),
            ("MnMilleLacs",(28,31),(28,28)),
            ("MnR18C00R00",(38,39),(38,36)),
            ("MnRainyRiverIcefields",(25,18),(24,20)),
        ] {
            let hole=TilePosition::new(p.0,p.1);
            assert!(interior_ice_holes(map).contains(&p));
            assert!(ice_hole(map,hole,128,128));
            for dx in 0..=1{ for dy in 0..=1{
                let at=TilePosition::new(origin.0+dx,origin.1+dy);
                assert_eq!(ice_shack_origin(map,at),Some(TilePosition::new(origin.0,origin.1)));
                assert!(!ice_hole(map,at,128,128));
                assert_eq!(effective_permission(map,Phase::Frozen,at,128,128,permissions::WATER),permissions::WALL);
                assert_eq!(effective_permission(map,Phase::FrozenLocked,at,128,128,permissions::WATER),permissions::WALL);
                assert_eq!(effective_permission(map,Phase::Open,at,128,128,permissions::WATER),permissions::WATER);
            }}
            assert_eq!(effective_permission(map,Phase::Frozen,hole,128,128,permissions::WATER),permissions::WATER);
        }
        for map in ["MnR10C00R00","MnR10C01R00","MnDuluth","MnGrandMarais","MnR11C01R00","MnR11C01R01","MnR11C01R02","MnR11C01R03"] {
            assert!(ice_shack_origins(map).is_empty());
            assert!(interior_ice_holes(map).is_empty());
        }
    }

}

#[cfg(test)]
mod grand_rapids_basin_tests {
    use super::*;
    #[test]
    fn enclosed_mill_basin_freezes_with_four_fishing_holes_and_native_shack() {
        for p in [TilePosition::new(6,34),TilePosition::new(41,41),TilePosition::new(19,36),TilePosition::new(28,36)] {
            assert!(seasonal_raw_at("MnGrandRapids",p,permissions::WATER));
            assert!(!seasonal_raw_at("MnGrandRapids",p,permissions::FLOOR));
        }
        assert!(!seasonal_raw_at("MnGrandRapids",TilePosition::new(23,33),permissions::WATER));
        assert!(!seasonal_raw_at("MnGrandRapids",TilePosition::new(42,42),permissions::WATER));
        assert!(ice_hole("MnGrandRapids",TilePosition::new(19,36),48,48));
        assert!(ice_hole("MnGrandRapids",TilePosition::new(28,36),48,48));
        assert!(!ice_hole("MnGrandRapids",TilePosition::new(20,36),48,48));
        assert!(ice_hole("MnGrandRapids",TilePosition::new(14,39),48,48));
        assert!(ice_hole("MnGrandRapids",TilePosition::new(36,39),48,48));
        assert_eq!(ice_shack_origin("MnGrandRapids",TilePosition::new(16,40)),Some(TilePosition::new(16,40)));
        assert!(!river_ice_map("MnGrandRapids"));
    }
}

#[cfg(test)]
#[test]
fn north_shore_ponds_freeze_without_superior_or_waterfalls() {
    for (map,ice,bank,center,coast,falls) in [
        ("MnR11C00R01",(8,17),(4,18),(8,18),(58,30),(25,24)),
        ("MnR11C00R02",(10,9),(15,11),(11,12),(60,30),(25,24)),
    ] {
        let p=|(x,y)|TilePosition::new(x,y);
        assert!(seasonal_raw_at(map,p(ice),permissions::WATER));
        for phase in [Phase::Frozen,Phase::FrozenLocked,Phase::Open] {
            for position in [bank,center,coast] {
                assert_eq!(effective_permission(map,phase,p(position),64,48,permissions::WATER),permissions::WATER);
            }
            assert_eq!(effective_permission(map,phase,p(falls),64,48,permissions::WATERFALL),permissions::WATERFALL);
        }
        assert_eq!(effective_permission(map,Phase::Frozen,p(ice),64,48,permissions::WATER),permissions::FLOOR);
        assert_eq!(effective_permission(map,Phase::FrozenLocked,p(ice),64,48,permissions::WATER),permissions::WALL);
        assert_eq!(effective_permission(map,Phase::Open,p(ice),64,48,permissions::WATER),permissions::WATER);
    }
}


#[cfg(test)]
#[test]
fn r3_fenced_pond_freezes_as_blocked_ornament_not_a_new_fishing_or_route_access() {
    let map="MnR03C00R01";
    let mut count=0;
    for y in 0..16 {for x in 0..42 {
        let p=TilePosition::new(x,y);
        let inside=r3_ornamental_pond(p);
        if inside {count+=1;}
        assert_eq!(seasonal_raw_at(map,p,permissions::WATER),inside);
        for phase in [Phase::Frozen,Phase::FrozenLocked] {
            assert_eq!(effective_permission(map,phase,p,42,16,permissions::WATER),
                if inside {permissions::WALL}else{permissions::WATER});
        }
        assert_eq!(effective_permission(map,Phase::Open,p,42,16,permissions::WATER),permissions::WATER);
        assert_eq!(effective_permission(map,Phase::Frozen,p,42,16,permissions::FLOOR),permissions::FLOOR);
        assert!(!ice_hole(map,p,42,16));assert!(ice_shack_origin(map,p).is_none());
    }}
    assert_eq!(count,38);
    assert!(!seasonal_water_map("MnR03C00R00"));
}

#[cfg(test)]
#[test]
fn pine_camp_west_pond_house_and_second_hole_preserve_seasonal_permissions() {
    let map = "MnBoundarySafariC00R00";
    let p = |(x,y)| TilePosition::new(x,y);
    assert_eq!(ice_shack_origins(map), &[(42,30),(16,18)]);
    for at in [(13,21),(18,23)] {
        assert!(interior_ice_holes(map).contains(&at));
        assert!(ice_hole(map,p(at),64,48));
        for phase in [Phase::Open,Phase::Frozen,Phase::FrozenLocked] {
            assert_eq!(effective_permission(map,phase,p(at),64,48,permissions::WATER),permissions::WATER);
        }
    }
    for y in 17..=20 { for x in 15..=18 {
        let at=p((x,y));
        let footprint=(16..=17).contains(&x)&&(18..=19).contains(&y);
        assert!(!ice_hole(map,at,64,48));
        assert_eq!(ice_shack_origin(map,at),footprint.then_some(p((16,18))));
        assert_eq!(effective_permission(map,Phase::Open,at,64,48,permissions::WATER),permissions::WATER);
        assert_eq!(effective_permission(map,Phase::FrozenLocked,at,64,48,permissions::WATER),permissions::WALL);
        assert_eq!(effective_permission(map,Phase::Frozen,at,64,48,permissions::WATER),
            if footprint {permissions::WALL} else {permissions::FLOOR});
        assert_eq!(effective_permission(map,Phase::Frozen,at,64,48,permissions::FLOOR),permissions::FLOOR);
    }}
}
