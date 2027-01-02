//! Minnesota street elevations are measured in 16px walking squares, relative
//! to the live door. Never use a glyph by itself to identify a building: tree
//! crowns, paving and several indoor sheets reuse the same addresses.

use super::super::{seasonal_palette, tileset_collision_tokens};
use crate::{RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    House,
    Lodge,
    Clinic,
    Hospital,
    Market,
    Shop,
    Arena,
    LeagueSteps,
    Books,
    Station,
    Civic,
    CapitolMall,
    FairEntrance,
    FairReturn,
    FairDirectory,
    Harbor,
    Inn,
    Fair,
    Barn,
    Hall,
    Beacon,
    Pavilion,
    Stall,
    Mothlight,
    Bakery,
    Glasshouse,
    SugarLoaf,
    Headframe,
    GiantWheel,
    LiftBridge,
    Counterweight,
    OreCarrier,
    Manor,
    FlourMill,
    WaterTower,
    ClockTower,
    NelsonFarm,
    LogSled,
    WindPump,
    Paddock,
    Granite,
    Portage,
    Tent,
    FallenCedar,
    PressureRidge,
    HeadwatersPost,
    Crossing,
    ParkGate,
    ShoreGate,
    PrairieGate,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Plot {
    // Map-local bounds in 8px render tiles.
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: i32,
    pub(super) height: i32,
    // Drawing coordinates in pixels, including the off-map part of split sprites.
    pub(super) full_height: i32,
    pub(super) crop: i32,
    // Width of the open northeast corner in the first 32px course, in 8px tiles.
    pub(super) rear_inset: i32,
    pub(super) door: i32,
    pub(super) double: bool,
    pub(super) seed: usize,
    pub(super) snow: bool,
    pub(super) kind: Kind,
}

impl Plot {
    /// This active, fully authenticated scenery occupies forest-donor WALL
    /// cells as a real clearing. Its visual opening must not duplicate the
    /// raw collision donor's crowns. Bridges and tall open scenery that
    /// deliberately preserve water or trees are not covered by this rule.
    pub(super) fn replaces_forest(self) -> bool {
        matches!(self.kind, Kind::Portage | Kind::Tent | Kind::NelsonFarm | Kind::WaterTower
            | Kind::LogSled | Kind::WindPump | Kind::Paddock
            | Kind::Granite | Kind::FallenCedar | Kind::SugarLoaf)
    }

    // A split tower is one elevation with a different crop on each map.
    // Leave its two bottom walk rows at ground level, including the door.
    pub(super) fn overhead(self, row: i32) -> bool {
        if self.kind == Kind::Hospital {
            // The upper storey is silhouetted against the existing treetops.
            return row < 4;
        }
        matches!(self.kind, Kind::Beacon | Kind::ClockTower)
            && self.crop + row * 8 < self.full_height - 32
    }

    /// At a fair stand the vendor and their floor occupy the opening between
    /// the two posts. Leave those tiles in the original scrolling layer.
    pub(super) fn covers(self, x: i32, y: i32) -> bool {
        // Only the eastern half of the upper course belongs to the bluff.
        // Keep the neighboring civic grove continuous down its west side.
        if self.kind == Kind::SugarLoaf && y < self.y + 4 {
            return x >= self.x + 4;
        }
        if self.kind == Kind::Hospital {
            // A planted strip separates the shorter west wing from the Mart.
            return x >= self.x + 8 || y < self.y + 10;
        }
        // Itasca's sole authenticated Crossing owns raw WATER on the two
        // exposed end quarters and BRIDGE_NS_DECK in the middle. In snow,
        // those 16 native water glyphs must retain the actual seasonal
        // renderer instead of being replaced by the old turquoise summer
        // stepping-stone backdrop. The separate bridge layer stays intact.
        if self.kind == Kind::Crossing && self.snow
            && (self.x,self.y,self.width,self.height,self.full_height,self.crop)==(44,48,4,8,64,0)
        {
            return (self.x..self.x+4).contains(&x)&&(self.y+2..self.y+6).contains(&y);
        }
        // The open cedar porch projects over the two side carpets only.
        if self.kind == Kind::ShoreGate && y < self.y + 4 {
            return (4..12).contains(&(x - self.x));
        }
        // Only the ticket windows extend south of the marquee. Keep the
        // passage and the surrounding street on the scrolling map layer.
        if self.kind == Kind::FairEntrance && y >= self.y + 4 {
            return matches!(x - self.x, 4..=7 | 12..=15);
        }
        if y < self.y + 4 && x >= self.x + self.width - self.rear_inset {
            return false;
        }
        self.kind != Kind::Stall
            || y >= self.y + 2
            || x < self.x + 2
            || x >= self.x + self.width - 2
    }
}

// Keep the same design when a door moves or another house is added nearby.
// Only appearance uses the seed. Collision and placement use the map itself.
pub(super) fn facade_seed(target: &str) -> usize {
    target
        .bytes()
        .fold(37u32, |v, c| v.wrapping_mul(31).wrapping_add(u32::from(c))) as usize
}

fn purpose(target: &str) -> Kind {
    use Kind::*;
    if target == "MN_MINNEAPOLIS_PULSE_LAB" || target == "MN_MINNEAPOLIS_DEVICE_WORKS" {
        return Civic;
    }
    if target == "MN_ST_CLOUD_DEPOT_DUPLEX" {
        return House;
    }
    let has = |words: &[&str]| words.iter().any(|word| target.contains(word));
    if matches!(target, "MN_DULUTH_MUSIC_HOUSE" | "MN_MANKATO_MUSIC_HOUSE") {
        House
    } else if has(&["POKECENTER", "CLINIC", "CARE_CABIN"]) {
        Clinic
    } else if has(&["MART", "MARKET", "DEPARTMENT_STORE"]) {
        Market
    } else if has(&["_GYM", "LEAGUE_LOBBY", "ARENA", "BATTLE_CLUB"]) {
        Arena
    } else if target.contains("LIGHTHOUSE") {
        Beacon
    } else if target.contains("MOTHLIGHT") {
        Mothlight
    } else if has(&["RANGER_STATION", "FIELD_STATION"]) || target == "MN_BOUNDARY_VISITOR_CENTER" {
        Lodge
    } else if has(&["STATION", "DEPOT", "DISPATCH_OFFICE"]) {
        Station
    } else if has(&[
        "BOOK",
        "LIBRARY",
        "ARCHIVE",
        "READING",
        "PRESS_HOUSE",
        "MN_MANKATO_PRESS",
        "PRINT_SHOP",
    ]) {
        Books
    } else if has(&["CAPITOL", "MUSEUM", "GRAIN_EXCHANGE", "LOWERTOWN_EXCHANGE"]) {
        Civic
    } else if has(&["BARN", "DAIRY", "Farmhouse"]) {
        Barn
    } else if has(&["GREENHOUSE", "GARDEN_SHOP", "GARDEN_STAND", "PRAIRIE_LAB"]) {
        Glasshouse
    } else if has(&[
        "BAKERY",
        "CAFE",
        "KITCHEN",
        "PIE_SHOP",
        "FAIR_FOOD",
        "BERRY_SNACK",
    ]) {
        Bakery
    } else if target.contains("FAIR_") {
        Fair
    } else if has(&[
        "SUPPL", "SHOP", "OUTFIT", "TOOL", "CRAFTS", "EXCHANGE", "ToolShed",
    ]) {
        Shop
    } else if has(&[
        "FISH",
        "ANGLER",
        "HARBOR",
        "LAKESIDE",
        "BOAT",
        "SAILOR",
        "CANOE",
        "MARITIME",
        "SLIPHOUSE",
        "RIVER_NATURALIST",
    ]) {
        Harbor
    } else if has(&["_INN", "HOSTEL", "LODGE", "ROOT_BEER"]) {
        Inn
    } else if has(&[
        "CABIN",
        "HUT",
        "Hut",
        "Cabin",
        "SHELTER",
        "RANGER",
        "NORTH_HOUSE",
        "RYANS_HOUSE",
        "SMOKEHOUSE",
        "GATE",
    ]) {
        Lodge
    } else if has(&[
        "HALL",
        "WAREHOUSE",
        "OFFICE",
        "STUDY",
        "FOSSIL_LAB",
        "STUDIO",
        "COURIER",
        "MUSIC",
        "COMMUNITY",
        "_CLUB",
        "_SURVEY",
        "_ANNEX",
        "QUARRYPRACTICE",
    ]) {
        Hall
    } else {
        House
    }
}

// (Distance from the west wall to the door, frontage, depth). These are
// dimensions of complete drawings, not connected runs of impassable tiles.
// Joined row houses, stepped hillside blocks and back-to-back roofs touch.
fn elevation(map: &str, door: (i32, i32)) -> (i32, i32, i32) {
    if map == "MnDuluth"
        && let Some(home) = crystal_render_api::duluth_homes::HOMES.iter()
            .find(|home| home.door == [door.0, door.1])
    {
        return (home.offset, home.width, 4);
    }
    match (map, door) {
        ("MnMankato", (39, 5)) | ("MnStCloud", (33, 5)) | ("MnStPaul", (71, 39)) => (3, 6, 4),
        ("MnR13C00R02", (27, 17)) => (5, 12, 8),
        ("MnBemidji", (10, 9))
        | ("MnBrainerd", (12, 35))
        | (
            "MnDuluth",
            (48, 31)
            | (72, 41)
            | (30, 9)
            | (86, 9)
            | (74, 19)
            | (116, 21)
            | (102, 25)
            | (24, 43)
            | (8, 65)
            | (12, 77)
            | (90, 77),
        )
        | ("MnGrandMarais", (6, 7))
        | ("MnMankato", (10, 11))
        | ("MnMankato", (32, 11))
        | ("MnMinneapolis", (24, 17))
        | ("MnR02C00R00", (52, 33))
        | ("MnRochester", (26, 17))
        | ("MnStCloud", (8, 27))
        | ("MnWinona", (18, 19)) => (2, 6, 4),
        ("MnBoundarySafariC01R01", (7, 7))
        | ("MnBoundaryWaters", (43, 19))
        | ("MnDetroitLakes", (41, 27))
        | ("MnLeechLake", (11, 13) | (9, 35))
        | ("MnR02C00R00", (11, 11))
        | ("MnR11C00R00", (23, 21))
        | ("MnR11C00R03", (35, 7)) => (1, 4, 3),
        ("MnBrainerd", (51, 23))
        | ("MnDuluth", (51, 49) | (19, 9) | (53, 15) | (23, 81) | (99, 77) | (97, 83))
        | ("MnR15C00R00", (53, 11))
        | (
            "MnStPaul",
            (5, 11)
            | (17, 13)
            | (17, 25)
            | (25, 19)
            | (11, 9)
            | (11, 13)
            | (21, 19)
            | (5, 39)
            | (11, 63)
            | (45, 61),
        ) => (1, 4, 2),
        ("MnGrandRapids", (15, 11) | (27, 11)) => (3, 8, 6),
        ("MnInternationalFalls", (37, 9)) => (3, 6, 6),
        ("MnInternationalFalls", (43, 21)) => (3, 6, 4),
        ("MnDetroitLakes", (11, 5))
        | ("MnGrandRapids", (21, 23))
        | ("MnStCloud", (37, 5))
        | ("MnStaplesRailJunction", (13, 7)) => (1, 6, 4),
        ("MnDuluth", (8, 9) | (100, 9))
        | ("MnMinneapolis", (64, 33))
        | ("MnStPaul", (34, 9) | (6, 35)) => (2, 6, 6),
        ("MnDuluth", (46, 9) | (72, 9) | (20, 69) | (106, 83))
        | (
            "MnStPaul",
            (22, 27) | (48, 23) | (66, 11) | (38, 23) | (46, 39) | (60, 39) | (30, 61) | (60, 61),
        ) => (2, 8, 6),
        ("MnDuluth", (102, 37) | (6, 51)) => (2, 8, 4),
        ("MnMinneapolis", (50, 43)) => (2, 4, 4),
        ("MnDuluth", (6, 29)) | ("MnStPaul", (18, 9) | (60, 31) | (18, 61)) => (2, 10, 6),
        ("MnDuluth", (18, 37)) | ("MnStPaul", (6, 23)) => (2, 12, 6),
        ("MnDuluth", (106, 57)) => (2, 12, 12),
        ("MnEly", (25, 13)) => (3, 8, 6),
        ("MnGrandMarais", (15, 27)) | ("MnR11C00R02", (51, 3)) => (1, 4, 10),
        ("MnMaraisCedarApproach", (30, 9)) => (8, 16, 8),
        ("MnMinneapolis", (25, 49)) => (5, 8, 4),
        ("MnMinneapolis", (7, 51)) => (5, 8, 4),
        ("MnMinneapolis", (25, 33)) => (3, 6, 6),
        (
            "MnMinneapolis",
            (9, 11) | (47, 9) | (19, 21) | (47, 17) | (7, 45) | (63, 51) | (71, 59),
        )
        | ("MnStCloud", (7, 3)) => (3, 6, 4),
        ("MnStCloud", (19, 5)) => (1, 6, 4),
        ("MnMinneapolis", (22, 9) | (66, 9) | (70, 45)) => (4, 10, 8),
        ("MnMinneapolis", (10, 21)) => (4, 10, 8),
        ("MnMinneapolis", (57, 9) | (9, 29) | (73, 53) | (17, 51) | (53, 59)) => (5, 8, 6),
        ("MnMinneapolis", (74, 9) | (76, 59) | (74, 17) | (44, 51) | (60, 17) | (60, 45)) => {
            (2, 4, 4)
        }
        ("MnMinneapolis", (25, 55)) => (5, 8, 4),
        ("MnMinneapolis", (54, 35)) => (4, 10, 14),
        ("MnMinneapolis", (62, 59)) => (4, 8, 6),
        ("MnMinneapolis", (56, 51)) | ("MnStPaul", (48, 31)) => (4, 6, 4),
        ("MnR12C00R00", (49, 45))
        | ("MnR17C00R01", (45, 1))
        | ("MnRainyRiverIcefields", (9, 27)) => (1, 6, 6),
        ("MnStPaul", (8, 7)) => (6, 14, 6),
        ("MnStPaul", (40, 11)) => (2, 8, 8),
        ("MnStPaul", (50, 11)) => (2, 8, 10),
        ("MnStPaul", (15, 33)) => (1, 2, 2),
        ("MnStPaul", (32, 39)) => (2, 10, 12),
        ("MnStateFairgrounds", (11, 17)) => (1, 14, 4),
        ("MnStateFairgrounds", (7, 51)) => (1, 10, 4),
        ("MnStateFairgrounds", (75, 51)) => (1, 12, 4),
        _ => (1, 4, 4),
    }
}

pub(super) fn build(
    map: &RuntimeMapCatalogSnapshot,
    tileset: &RuntimeTilesetCatalogSnapshot,
) -> Vec<Plot> {
    let id = map.map_name.as_str();
    let environment = map
        .attributes
        .environment
        .as_deref()
        .or_else(|| map.metadata.as_ref().map(|meta| meta.environment.as_str()));
    if !id.starts_with("Mn")
        || !environment.is_some_and(|name| {
            ["town", "route", "forest"]
                .iter()
                .any(|kind| name.eq_ignore_ascii_case(kind))
        })
    {
        return Vec::new();
    }
    let stride = i32::from(map.attributes.width);
    let get = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= stride * 2 {
            return None;
        }
        map.blocks.get(((y / 2) * stride + x / 2) as usize).copied()
    };
    let terrain = |x: i32, y: i32| {
        let cells = tileset_collision_tokens(tileset, get(x, y)?)?;
        Some(cells.get((y % 2 * 2 + x % 2) as usize)?.as_str())
    };
    let snow = seasonal_palette::is_winter(&tileset.tileset_id)
        && !matches!(
            seasonal_palette::Portage::for_map(id, &tileset.tileset_id),
            Some(seasonal_palette::Portage::Lowlands)
        );
    let mut plots = Vec::new();
    for warp in &map.events.warps {
        let x = i32::from(warp.x);
        let y = i32::from(warp.y);
        if terrain(x, y) != Some("DOOR") || terrain(x - 1, y) == Some("DOOR") {
            continue;
        }
        let double = terrain(x + 1, y) == Some("DOOR");
        let (offset, width, height, kind) = match (id, x, y, warp.target_map.as_str()) {
            (_, _, _, target) if !double
                && tileset.tileset_id == "mn_boundary_safari"
                && get(x, y) == Some(crystal_core::northstar::boundary_tents::BOUNDARY_TENT_DOOR)
                && crystal_core::northstar::boundary_tents::campsite(id).is_some_and(|site| {
                    site.constant == target && site.origin.map(i32::from) == [x - 1, y - 1]
                }) => (1, 2, 2, Kind::Tent),
            ("MnMoorhead", 19, 31, "MN_WCN_MOOR_GRAIN_EXCHANGE") if !double => (5, 10, 6, Kind::Civic),
            ("MnBrainerd", 35, 19, "MN_WCN_BRAINERD_LOCKWORKS") if !double => (1, 6, 4, Kind::Hall),
            ("MnGrandMarais", 31, 5, "MN_WCN_MARAIS_HARBOR_COOP") if !double => (1, 6, 4, Kind::Harbor),
            ("MnLeechLake", 19, 13, "MN_WCN_LEECH_HATCHERY_LAB") if !double => (3, 8, 6, Kind::Civic),
            ("MnMilleLacs", 17, 7, "MN_WCN_MILLE_LAKE_OBSERVATORY") if !double => (3, 8, 6, Kind::Civic),
            ("MnDetroitLakes", 7, 17, "MN_WCN_DETROIT_SHORECRAFT") if !double => (5, 6, 4, Kind::Shop),
            ("MnEly", 21, 27, "MN_WCN_ELY_PORTAGE_WORKSHOP") if !double => (1, 6, 4, Kind::Lodge),
            ("MnSoudan", 17, 15, "MN_SOUDAN_DRY_HOUSE") if !double => (5, 10, 8, Kind::Civic),
            ("MnMinneapolis", 17, 15, "MN_MINNEAPOLIS_POTTERY") if !double => {
                (1, 4, 2, Kind::Shop)
            }
            ("MnMinneapolis", 15, 3, "MN_MINNEAPOLIS_FOUND_DESK") if !double => {
                (3, 6, 4, Kind::Shop)
            }
            ("MnMinneapolis", 47, 3, "MN_MINNEAPOLIS_SUPPER_HOUSE") if !double => {
                (3, 6, 4, Kind::Shop)
            }
            ("MnMinneapolis", 51, 3, "MN_MINNEAPOLIS_PIANO_FLAT") if !double => {
                (1, 10, 4, Kind::Shop)
            }
            ("MnMinneapolis", 77, 3, "MN_MINNEAPOLIS_HAT_SHOP") if !double => {
                (5, 8, 4, Kind::Shop)
            }
            ("MnMinneapolis", 44, 43, "MN_MINNEAPOLIS_SODA_WORKS")
            | ("MnMinneapolis", 56, 43, "MN_MINNEAPOLIS_LAMP_REPAIR") if !double => {
                (2, 4, 4, Kind::Shop)
            }
            ("MnMinneapolis", 46, 35, "MN_MINNEAPOLIS_FLOUR_MILL") if !double => {
                (4, 6, 8, Kind::FlourMill)
            }
            ("MnRochester", 11, 25, "MN_ROCHESTER_CHIME_ROOM") if !double => (1, 4, 6, Kind::ClockTower),
            ("MnRochester", 35, 5, "MN_ROCHESTER_MOBILITY_LAB") if !double => {
                (7, 10, 6, Kind::Hospital)
            }
            ("MnR01C00R00", 47, 11, "MN_R01_NELSON_PRESS") if !double => (3, 6, 8, Kind::NelsonFarm),
            ("MnDuluth", 12, 35, "MN_DULUTH_RIGGING_LOFT") if !double => (2, 6, 6, Kind::Hall),
            ("MnDuluth", 33, 85, "MN_DULUTH_ORE_DECK") if !double => (3, 30, 8, Kind::OreCarrier),
            ("MnDuluth", 83, 29, "MN_DULUTH_MANOR_HALL") if !double => (5, 14, 8, Kind::Manor),
            _ => {
                let (offset, width, height) = elevation(id, (x, y));
                (offset, width, height, purpose(&warp.target_map))
            }
        };
        let left = x - offset;
        let height = match (id, x, y, warp.target_map.as_str()) {
            // The Heritage House has a fifth solid course in the native
            // roof rebuild (metatiles 85/86): the lower halves of those
            // blocks form the roof at walk row 33; their upper halves are
            // headbutt trees at row 32. Cover precisely the old roof, not
            // the interactive trees above it. The same footprint is used
            // with green/snow art and day/night illumination.
            ("MnBemidji", 9, 37, "MN_BEMIDJI_HERITAGE_HOUSE")
                if (left..left + width).all(|tx| {
                    terrain(tx, 33) == Some("WALL") && terrain(tx, 32) == Some("HEADBUTT_TREE")
                }) =>
            {
                5
            }
            ("MnStPaul", 40, 11, "MN_ST_PAUL_CAPITOL_HALL") if get(38, 6) == Some(0x0f) => 4,
            // Extend over the solid back course only. Keep the original
            // two-row fronts if a pack has an interactive tree or a lane.
            ("MnDuluth", 19, 9, "MN_DULUTH_X_POTTERYHOUSE")
            | ("MnDuluth", 51, 49, "MN_DULUTH_HISTORY_HOUSE")
                if (y - 3..y - 1)
                    .all(|ty| (left..left + width).all(|tx| terrain(tx, ty) == Some("WALL"))) =>
            {
                4
            }
            _ => height,
        };
        let top = y + 1 - height;
        let split = matches!((id, x, y), ("MnR11C00R02", 51, 3) | ("MnR17C00R01", 45, 1));
        if top < 0 && !split {
            continue;
        }
        let rear_inset = if (id, x, y) == ("MnStPaul", 32, 39)
            && warp.target_map == "MN_SPX_LOWERTOWN_EXCHANGE"
            && terrain(34, 28) == Some("FLOOR")
        {
            6
        } else {
            0
        };
        // Reject a changed footprint as a unit. This also skips the companion
        // floor warps, caves and the headbutt trees behind the log cabins.
        let fits = (top.max(0)..=y).all(|ty| {
            (left..left + width).all(|tx| {
                if ty < top + 2 && tx >= left + width - rear_inset {
                    return terrain(tx, ty) == Some("FLOOR");
                }
                if ty < y - 1 {
                    match (id, x, y, warp.target_map.as_str()) {
                        ("MnRochester", 11, 25, "MN_ROCHESTER_CHIME_ROOM") => {
                            // The dial rises over an open lane behind the two-row tower.
                            return terrain(tx, ty) == Some("FLOOR");
                        }
                        ("MnGrandMarais", 15, 27, "MN_GRAND_MARAIS_LIGHTHOUSE") => {
                            let sand = tx >= 16 && ty >= 24;
                            return terrain(tx, ty) == Some(if sand { "FLOOR" } else { "WATER" });
                        }
                        ("MnR11C00R02", 51, 3, "MN_R11_SPLIT_ROCK_LIGHTHOUSE") => {
                            return terrain(tx, ty) == Some("FLOOR");
                        }
                        _ => {}
                    }
                }
                let entrance = ty == y && (tx == x || double && tx == x + 1);
                terrain(tx, ty) == Some(if entrance { "DOOR" } else { "WALL" })
            })
        });
        if !fits {
            continue;
        }
        let seed = if split {
            0
        } else {
            facade_seed(&warp.target_map)
        };
        plots.push(Plot {
            x: left * 2,
            y: top.max(0) * 2,
            width: width * 2,
            height: height.min(y + 1) * 2,
            full_height: height * 16,
            crop: (-top).max(0) * 16,
            rear_inset: rear_inset * 2,
            door: offset * 16 + if double { 16 } else { 8 },
            double,
            seed,
            snow,
            kind,
        });
    }
    // Blank walls, side gates and fair canopies have no south-facing door.
    // Authenticate these separately, including the north halves of Split
    // Rock Light and the ranger cabin that cross map joins.
    let mut add = |x, y, w, h, first, last, kind, door, full_height| {
        if get(x, y) == Some(first)
            && get(x + w - 1, y + h - 1) == Some(last)
            && (y..y + h).all(|ty| {
                (x..x + w).all(|tx| {
                    let surface = match (kind, tx - x, ty - y) {
                        (Kind::PrairieGate, 1 | 2, 0) => "WARP_CARPET_DOWN",
                        (Kind::ShoreGate, 1, 2..=3) => "WARP_CARPET_RIGHT",
                        (Kind::ShoreGate, 6, 2..=3) => "WARP_CARPET_LEFT",
                        (Kind::ShoreGate, 0..=1 | 6..=7, _) => "FLOOR",
                        (Kind::ParkGate, 1, 4..=5) if x == 42 => "WARP_CARPET_RIGHT",
                        (Kind::ParkGate, 4, 4..=5) if x == 0 => "WARP_CARPET_LEFT",
                        (Kind::ParkGate, 0, 4..=5) if x == 42 => "FLOOR",
                        (Kind::ParkGate, 5, 4..=5) if x == 0 => "FLOOR",
                        (Kind::Beacon, _, _) | (Kind::ClockTower, _, 0..=3) => "FLOOR",
                        (Kind::FairEntrance, 4..=5, 0..=1)
                        | (Kind::FairReturn, 2..=3, _) => "LADDER",
                        (Kind::FairEntrance, 4..=5 | 8..=9, 2..=3) => "FLOOR",
                        (Kind::CapitolMall, 0..=3 | 10..=11, 2..=3) => "WALL",
                        (Kind::CapitolMall, 4..=5, 2..=3) => "LADDER",
                        (Kind::LeagueSteps, 0..=1 | 6..=7, 0..=1) => "WALL",
                        (Kind::LeagueSteps | Kind::CapitolMall, _, _)
                        | (Kind::LiftBridge, _, 1 | 2)
                        | (Kind::HeadwatersPost, _, 0) => "FLOOR",
                        (Kind::Crossing, _, 1 | 2) => "BRIDGE_NS_DECK",
                        (Kind::Crossing, _, _) => "WATER",
                        _ => "WALL",
                    };
                    terrain(tx, ty) == Some(surface)
                })
            })
        {
            plots.push(Plot {
                x: x * 2,
                y: y * 2,
                width: w * 2,
                height: h * 2,
                full_height,
                crop: 0,
                rear_inset: 0,
                door,
                double: false,
                seed: 0,
                snow,
                kind,
            });
        }
    };
    let gate = |x, y, target: &str| {
        [x, x + 1].iter().all(|&lane| {
            map.events.warps.iter().any(|warp| {
                (warp.x, warp.y) == (lane, y) && warp.target_map == target
            })
        })
    };
    // The Itasca lodge surrounds both lanes of a side entrance. Only extend
    // over the new wall courses when the original facade and warps still fit.
    let ranger_gate = |x: i32, y: i32| {
        let (blocks, trigger) = if x == 0 {
            ([[8, 9, 5], [0x10, 0x11, 0x0b]], 4)
        } else {
            ([[5, 8, 9], [0x0e, 0x10, 0x11]], 43)
        };
        [[5; 3], blocks[0], blocks[1], [5; 3]]
            .iter()
            .enumerate()
            .all(|(j, row)| {
                row.iter().enumerate().all(|(i, &block)| {
                    get(x + 2 * i as i32, y + 2 * j as i32) == Some(block)
                })
            })
            && (y + 4..=y + 5).all(|lane| {
                map.events.warps.iter().any(|warp| {
                    warp.x == trigger
                        && i32::from(warp.y) == lane
                        && warp.target_map == "MN_ITASCA_GATEHOUSE"
                })
            })
    };
    if id == "MnStPaul" && gate(28, 1, "MN_STATE_FAIRGROUNDS") {
        add(24, 0, 10, 4, 0x13, 0x01, Kind::FairEntrance, -1, 64);
    }
    if id == "MnStateFairgrounds" && gate(92, 70, "MN_ST_PAUL") {
        add(90, 70, 6, 2, 5, 5, Kind::FairReturn, -1, 32);
        add(94, 66, 2, 2, 5, 5, Kind::FairDirectory, -1, 32);
    }
    match id {
        "MnEly" if gate(25, 13, "MN_LEAGUE_LOBBY") => {
            // Two snow banks either side of a four-square stair. The
            // landing below stays open for the gathering after the run.
            add(22, 14, 8, 4, 0x83, 0x31, Kind::LeagueSteps, -1, 64);
        }
        "MnStPaul" if get(40, 10) == Some(0xad) && get(40, 14) == Some(0x55) => {
            add(32, 12, 12, 6, 1, 1, Kind::CapitolMall, -1, 96);
        }
        "MnBrainerd" => add(54, 32, 4, 6, 5, 5, Kind::WaterTower, -1, 96),
        "MnBemidji" => add(16, 30, 8, 6, 5, 5, Kind::LogSled, -1, 96),
        "MnR02C00R00" => {
            add(12, 36, 6, 6, 0x96, 0x85, Kind::WindPump, -1, 96);
            add(0, 22, 6, 6, 0x85, 0x93, Kind::Paddock, -1, 96);
        }
        "MnR16C01R00" => add(12, 0, 8, 4, 0xeb, 0xea, Kind::Paddock, -1, 64),
        "MnFieldMargin" => add(24, 2, 4, 6, 0xee, 0xee, Kind::Paddock, -1, 96),
        "MnBoundaryWaters" => {
            use crystal_core::northstar::tree_seasons::boundary;
            add(20, 20, 4, 4, 0xc7, 0x90, Kind::Portage, -1, 64);
            if tileset.tileset_id == "mn_boundary_safari" {
                for site in boundary::OUTCROPS {
                    let [x, y] = site.at;
                    if let Some(native) = boundary::half_at(id, x * 2, y * 2) {
                        let raw = native.raw_block;
                        add(x, y, 2, 2, raw, raw, Kind::Granite, -1, 32);
                    }
                }
            }
        }
        "MnBoundarySafariC00R00" => {
            add(30, 16, 6, 4, 0xd8, 0xd4, Kind::FallenCedar, -1, 64);
            add(38, 44, 6, 2, 0xa8, 0xd8, Kind::Portage, -1, 32);
        }
        "MnBoundarySafariC00R01" => {
            add(28, 34, 6, 4, 0x94, 0x95, Kind::Granite, -1, 64);
            add(30, 40, 6, 4, 0x91, 0x91, Kind::FallenCedar, -1, 64);
        }
        "MnBoundarySafariC00R02" => add(34, 4, 4, 4, 0xb4, 0x90, Kind::Portage, -1, 64),
        "MnBoundarySafariC01R00" => {
            add(42, 18, 6, 4, 0xd7, 0xd4, Kind::Granite, -1, 64);
            // Both ledges directly above the fire grate share the solid
            // footprint with the eastern crag in the three-dimensional view.
            if tileset.tileset_id == "mn_boundary_safari" {
                add(52, 36, 4, 2, 0x91, 0xa5, Kind::Granite, -1, 32);
            }
            add(12, 28, 4, 4, 0xd5, 0xa8, Kind::Portage, -1, 64);
            add(46, 44, 8, 2, 0x91, 0xd6, Kind::FallenCedar, -1, 32);
        }
        "MnBoundarySafariC01R01" => {
            add(32, 12, 6, 6, 0xd7, 0xd4, Kind::Granite, -1, 96);
            add(34, 18, 6, 4, 0xd9, 0x0a, Kind::Portage, -1, 64);
            add(10, 2, 6, 2, 0x90, 0x96, Kind::FallenCedar, -1, 32);
        }
        "MnBoundarySafariC01R02" => {
            add(0, 6, 6, 4, 0xd6, 0x90, Kind::Granite, -1, 64);
            add(44, 8, 6, 2, 0xd8, 0xd7, Kind::FallenCedar, -1, 32);
        }
        "MnRainyRiverIcefields" => {
            add(18, 12, 2, 2, 0x28, 0x28, Kind::PressureRidge, -1, 32);
            add(30, 10, 6, 4, 0x57, 0x49, Kind::PressureRidge, -1, 64);
            add(16, 24, 6, 4, 0x56, 0x59, Kind::PressureRidge, -1, 64);
            add(28, 32, 6, 4, 0x4a, 0x56, Kind::PressureRidge, -1, 64);
            add(44, 42, 8, 2, 0x49, 0x49, Kind::PressureRidge, -1, 32);
        }
        "MnR11C00R01" => add(50, 42, 4, 6, 1, 1, Kind::Beacon, 24, 160),
        "MnR17C00R00" => add(44, 44, 6, 4, 0x1d, 0x23, Kind::Lodge, 24, 96),
        "MnDuluth" => {
            add(62, 48, 2, 2, 0x0a, 0x0a, Kind::Counterweight, -1, 32);
            add(72, 50, 2, 2, 0x0a, 0x0a, Kind::Counterweight, -1, 32);
            add(64, 50, 8, 4, 0x41, 0x49, Kind::LiftBridge, -1, 64);
        }
        "MnWinona" if get(2, 8) == Some(0x89) && get(0, 10) == Some(5) => {
            add(0, 8, 4, 10, 5, 0x89, Kind::SugarLoaf, -1, 160);
        }
        "MnR09C00R00" => add(36, 8, 4, 6, 0xa8, 0x91, Kind::Headframe, -1, 96),
        "MnLakeItasca" => {
            if ranger_gate(42, 20) {
                add(42, 20, 6, 8, 5, 5, Kind::ParkGate, -1, 128);
            } else {
                add(44, 22, 4, 4, 8, 0x11, Kind::ParkGate, -1, 64);
            }
            add(19, 20, 1, 2, 0x78, 0x78, Kind::HeadwatersPost, -1, 32);
            add(22, 24, 2, 4, 0x91, 0x92, Kind::Crossing, -1, 64);
        }
        "MnR14C00R00" if ranger_gate(0, 38) => add(0, 38, 6, 8, 5, 5, Kind::ParkGate, -1, 128),
        "MnR14C00R00" => add(0, 40, 4, 4, 8, 0x11, Kind::ParkGate, -1, 64),
        "MnMaraisCedarApproach" => {
            if let Some(first @ (0x01 | 0x83)) = get(18, 12)
                && [19, 24].iter().all(|&x| {
                    (14..=15).all(|y| {
                        map.events.warps.iter().any(|warp| {
                            (warp.x, warp.y) == (x, y)
                                && warp.target_map == "MN_GRAND_MARAIS_SHORE_GATE"
                        })
                    })
                })
            {
                add(18, 12, 8, 4, first, 0x0b, Kind::ShoreGate, -1, 64);
            } else {
                add(20, 12, 4, 4, 8, 0x11, Kind::Lodge, -1, 64);
            }
        }
        "MnR19C00R01"
            if gate(25, 9, "MN_R19_DETROIT_GATE")
                && get(26, 9) == Some(0x0d)
                && get(24, 10) == Some(0x08) =>
        {
            add(24, 9, 4, 3, 0x0c, 0x09, Kind::PrairieGate, -1, 48);
        }
        "MnStateFairgrounds" => {
            // The actual midway wheel occupies the wooded northwest corner,
            // facing the midway walkway. Its entire footprint is already wall.
            // Keep the path and Grandstand door clear rather than cutting off
            // half the ride at the map boundary.
            add(2, 2, 12, 12, 5, 5, Kind::GiantWheel, -1, 192);
            add(54, 8, 32, 2, 0x18, 0x19, Kind::Pavilion, -1, 32);
            add(36, 60, 12, 2, 0x18, 0x19, Kind::Pavilion, -1, 32);
            add(52, 60, 14, 2, 0x18, 0x19, Kind::Pavilion, -1, 32);
            add(28, 14, 16, 2, 0x88, 0x8a, Kind::Pavilion, -1, 32);
        }
        _ => {}
    }
    if id == "MnStateFairgrounds" && tileset.tileset_id == "mn_state_fair_native" {
        for (at, &block) in map.blocks.iter().enumerate() {
            if block != 0x80 || stride == 0 {
                continue;
            }
            let x = (at as i32 % stride) * 2;
            let y = (at as i32 / stride) * 2;
            let mut right = x + 2;
            while get(right, y) == Some(0x82) {
                right += 2;
            }
            if get(right, y) != Some(0x81) {
                continue;
            }
            let width = right + 2 - x;
            if !(x..x + width).all(|tx| {
                let post = tx == x || tx == x + width - 1;
                terrain(tx, y) == Some(if post { "COUNTER" } else { "FLOOR" })
                    && terrain(tx, y + 1) == Some("COUNTER")
            }) {
                continue;
            }
            plots.push(Plot {
                x: x * 2,
                y: y * 2,
                width: width * 2,
                height: 4,
                full_height: 32,
                crop: 0,
                rear_inset: 0,
                door: -1,
                double: false,
                seed: (x / 8 + y / 3) as usize,
                snow: false,
                kind: Kind::Stall,
            });
        }
    }
    plots
}

#[cfg(test)]
mod tests {
    use super::{
        Kind, RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot, build, purpose,
        tileset_collision_tokens,
    };

    #[test]
    #[ignore = "set CRYSTAL_INTERIOR_PACK to a locally installed Minnesota pack"]
    fn all_five_native_portage_racks_have_exact_blocked_art_owners() -> anyhow::Result<()> {
        use crystal_assets::AssetRoot;
        use crystal_runtime::CrystalRuntime;
        use crystal_core::world::{collision::{permissions,sample_raw_collision},map::{OverworldMapData,TilePosition}};
        let path=std::path::PathBuf::from(std::env::var("CRYSTAL_INTERIOR_PACK")?);
        let root=AssetRoot::new(path.parent().expect("pack directory"));
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,crystal_assets::read_loaded_verified_compiled_game_pack(&path)?)?;
        let mut count=0;
        for (name,x,y,w,h,recipe) in [
            ("MnBoundaryWaters",20,20,4,4,&[0xc7,0xd4,0xd6,0x90][..]),
            ("MnBoundarySafariC00R00",38,44,6,2,&[0xa8,0xa9,0xd8][..]),
            ("MnBoundarySafariC00R02",34,4,4,4,&[0xb4,0x91,0x91,0x90][..]),
            ("MnBoundarySafariC01R00",12,28,4,4,&[0xd5,0xa1,0x91,0xa8][..]),
            ("MnBoundarySafariC01R01",34,18,6,4,&[0xd9,0xd9,0x90,0xd5,0x90,0x0a][..]),
        ] {
            let source=&runtime.data().maps[name];assert_eq!(source.attributes.tileset_name,"mn_boundary_safari");
            let raw=OverworldMapData::from_attributes(name,&source.attributes,source.blocks.clone());
            let collision=runtime.data().tileset_collision(&source.attributes.tileset_name)?;
            let mut n=0;
            for row in y/2..(y+h)/2 { for col in x/2..(x+w)/2 {
                assert_eq!(source.blocks[(row*i32::from(source.attributes.width)+col)as usize],recipe[n]);n+=1;
            }}
            assert_eq!(n,recipe.len());
            for row in y..y+h {for col in x..x+w {
                assert_eq!(sample_raw_collision(&raw,&collision,TilePosition::new(col as i16,row as i16)).unwrap().permission,permissions::WALL);count+=1;
            }}
            let sheet=&runtime.data().tilesets[&source.attributes.tileset_name];
            let tileset=RuntimeTilesetCatalogSnapshot{tileset_id:source.attributes.tileset_name.clone(),collision:sheet.collision.clone(),palette_map:sheet.palette_map.clone()};
            let map=RuntimeMapCatalogSnapshot{map_name:name.into(),id:name.into(),attributes:source.attributes.clone(),metadata:None,scenes:Default::default(),events:source.events.clone(),objects:Vec::new(),blocks:source.blocks.clone()};
            let plot=build(&map,&tileset).into_iter().find(|p|p.kind==Kind::Portage&&p.x==x*2&&p.y==y*2).expect("authentic inverted portage art");
            assert_eq!((plot.width,plot.height,plot.full_height),(w*2,h*2,h*16));
            for light in ["day","nite"] {
                let clear=super::super::art::draw(super::Plot{snow:false,..plot},light);
                let snow=super::super::art::draw(super::Plot{snow:true,..plot},light);
                assert_eq!(clear.len(),(w*h*256)as usize);assert_eq!(clear.len(),snow.len());
                assert_ne!(clear,snow);
            }
        }
        assert_eq!(count,84);Ok(())
    }

    #[test]
    #[ignore="set CRYSTAL_INTERIOR_PACK to exact native Minnesota content"]
    fn grand_marais_five_roof_masks_keep_exact_original_native_streetfronts() -> anyhow::Result<()> {
        use crystal_assets::AssetRoot;
        use crystal_runtime::CrystalRuntime;
        use crystal_core::world::{collision::{permissions,sample_raw_collision},map::{OverworldMapData,TilePosition}};
        let path=std::path::PathBuf::from(std::env::var("CRYSTAL_INTERIOR_PACK")?);
        let root=AssetRoot::new(path.parent().expect("pack directory"));
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,crystal_assets::read_loaded_verified_compiled_game_pack(&path)?)?;
        let source=&runtime.data().maps["MnGrandMarais"];assert_eq!((source.attributes.width,source.attributes.height),(20,19));assert_eq!(source.attributes.tileset_name,"mn_marais_shore");
        let sheet=&runtime.data().tilesets["mn_marais_shore"];
        let tileset=RuntimeTilesetCatalogSnapshot{tileset_id:source.attributes.tileset_name.clone(),collision:sheet.collision.clone(),palette_map:sheet.palette_map.clone()};
        let map=RuntimeMapCatalogSnapshot{map_name:source.id.clone(),id:source.id.clone(),attributes:source.attributes.clone(),metadata:None,scenes:Default::default(),events:source.events.clone(),objects:Vec::new(),blocks:source.blocks.clone()};
        let raw=OverworldMapData::from_attributes("MnGrandMarais",&source.attributes,source.blocks.clone());let collision=runtime.data().tileset_collision("mn_marais_shore")?;
        let plots=build(&map,&tileset);let mut owned=0;
        for (target,x,y,w,offset,kind,recipe,min) in [
            ("MN_GRAND_MARAIS_FIELD_STATION",4,4,6,2,Kind::Lodge,&[0x8e,0x8f,0x90,0x91,0x92,0x93][..],300),
            ("MN_GRAND_MARAIS_POKECENTER",14,6,4,1,Kind::Clinic,&[0x94,0x95,0x97,0x98][..],260),
            ("MN_GRAND_MARAIS_MART",20,6,4,1,Kind::Market,&[0x96,0x95,0x99,0x9a][..],110),
            ("MN_GRAND_MARAIS_ARTIST_HOUSE",8,12,4,1,Kind::House,&[0x9b,0x9c,0x9e,0x9f][..],150),
            ("MN_GRAND_MARAIS_FISHER_HOUSE",26,12,4,1,Kind::Harbor,&[0x9d,0x95,0xa0,0xa1][..],115),
        ] {
            let mut i=0;for by in y/2..y/2+2{for bx in x/2..(x+w)/2{assert_eq!(source.blocks[(by*20+bx)as usize],recipe[i]);i+=1;}}
            assert_eq!(i,recipe.len());let door=(x+offset,y+3);
            assert!(source.events.warps.iter().any(|e|(i32::from(e.x),i32::from(e.y))==door&&e.target_map==target));
            for ty in y..y+4{for tx in x..x+w{assert_eq!(sample_raw_collision(&raw,&collision,TilePosition::new(tx as i16,ty as i16)).unwrap().permission,if (tx,ty)==door{permissions::DOOR}else{permissions::WALL});owned+=1;}}
            let p=plots.iter().find(|p|p.seed==super::facade_seed(target)).expect("original Grand Marais waterfront plot");
            assert_eq!((p.x,p.y,p.width,p.height,p.full_height,p.door,p.kind),(x*2,y*2,w*2,8,64,offset*16+8,kind));
            for light in ["day","nite"]{
                let clear=super::super::art::draw(super::Plot{snow:false,..*p},light);
                let winter=super::super::art::draw(super::Plot{snow:true,..*p},light);
                assert_eq!(clear.len(),(w*16*64)as usize);assert_eq!(clear.len(),winter.len());
                let changed=clear[..(w*16*25)as usize].iter().zip(winter.iter()).filter(|(a,b)|a!=b).count();
                assert!(changed>=min,"{target} exposed native roof {changed}");
            }
        }assert_eq!(owned,88);Ok(())
    }


    #[test]
    #[ignore="set CRYSTAL_INTERIOR_PACK to the exact native Minnesota pack"]
    fn duluth_three_working_roofs_match_native_addresses_recipes_and_four_climates() -> anyhow::Result<()> {
        use crystal_assets::AssetRoot;
        use crystal_runtime::CrystalRuntime;
        use crystal_core::world::{collision::{permissions,sample_raw_collision},map::{OverworldMapData,TilePosition}};
        let path=std::path::PathBuf::from(std::env::var("CRYSTAL_INTERIOR_PACK")?);
        let root=AssetRoot::new(path.parent().expect("pack directory"));
        let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,crystal_assets::read_loaded_verified_compiled_game_pack(&path)?)?;
        let source=&runtime.data().maps["MnDuluth"];assert_eq!((source.attributes.width,source.attributes.height),(64,46));assert_eq!(source.attributes.tileset_name,"mn_duluth_expanded");
        let sheet=&runtime.data().tilesets["mn_duluth_expanded"];
        let tileset=RuntimeTilesetCatalogSnapshot{tileset_id:source.attributes.tileset_name.clone(),collision:sheet.collision.clone(),palette_map:sheet.palette_map.clone()};
        let map=RuntimeMapCatalogSnapshot{map_name:source.id.clone(),id:source.id.clone(),attributes:source.attributes.clone(),metadata:None,scenes:Default::default(),events:source.events.clone(),objects:Vec::new(),blocks:source.blocks.clone()};
        let raw=OverworldMapData::from_attributes("MnDuluth",&source.attributes,source.blocks.clone());
        let collision=runtime.data().tileset_collision("mn_duluth_expanded")?;
        let plots=build(&map,&tileset);let mut owned=0;
        for (target,x,y,w,h,kind,recipe) in [
            ("MN_DULUTH_X_OREWAREHOUSE_1F",16,32,12,6,Kind::Hall,&[0xc7,0xc8,0xc8,0xc8,0xc8,0xc9,0xcd,0xce,0xce,0xce,0xce,0xcf,0xd0,0xd1,0xd2,0xd2,0xd2,0xd3][..]),
            ("MN_DULUTH_X_CARGOOFFICE",6,62,6,4,Kind::Hall,&[0xc7,0xf7,0xc9,0xf8,0xf9,0xfa][..]),
            ("MN_DULUTH_X_BOATBUILDER",100,34,8,4,Kind::Harbor,&[0xc7,0xc8,0xc8,0xc9,0xd0,0xe0,0xd2,0xd3][..]),
        ] {
            let mut i=0;
            for by in y/2..(y+h)/2{for bx in x/2..(x+w)/2{assert_eq!(source.blocks[(by*64+bx)as usize],recipe[i]);i+=1;}}
            assert_eq!(i,recipe.len());let door=(x+2,y+h-1);
            assert!(source.events.warps.iter().any(|e|(i32::from(e.x),i32::from(e.y))==door&&e.target_map==target));
            for ty in y..y+h{for tx in x..x+w{assert_eq!(sample_raw_collision(&raw,&collision,TilePosition::new(tx as i16,ty as i16)).unwrap().permission,if (tx,ty)==door{permissions::DOOR}else{permissions::WALL});owned+=1;}}
            let p=plots.iter().find(|p|p.seed==super::facade_seed(target)).expect("actual named working facade");
            assert_eq!((p.x,p.y,p.width,p.height,p.full_height,p.door,p.kind),(x*2,y*2,w*2,h*2,h*16,40,kind));
            for light in ["day","nite"] {
                let clear=super::super::art::draw(super::Plot{snow:false,..*p},light);
                let winter=super::super::art::draw(super::Plot{snow:true,..*p},light);
                assert_eq!(clear.len(),(w*h*256)as usize);assert_eq!(clear.len(),winter.len());
                let changed=clear[..(w*16*25)as usize].iter().zip(winter.iter()).filter(|(a,b)|a!=b).count();
                assert!(changed>300,"{target} {light} authentic visible roof change {changed}");
            }
        }assert_eq!(owned,128);Ok(())
    }

    #[test]
    fn itasca_crossing_snow_mask_keeps_only_the_native_deck_quarters(){
        let p=super::Plot{x:44,y:48,width:4,height:8,full_height:64,crop:0,rear_inset:0,door:-1,double:false,seed:0,snow:false,kind:Kind::Crossing};
        let mut warm=0;let mut winter=0;
        for y in 48..56{for x in 44..48{
            assert!(p.covers(x,y));warm+=1;
            let wanted=(50..54).contains(&y);
            assert_eq!(super::Plot{snow:true,..p}.covers(x,y),wanted);
            if wanted{winter+=1;}
            // A different source plot must never be mistaken for this crossing.
            assert!(super::Plot{x:40,snow:true,..p}.covers(x-4,y));
        }}assert_eq!((warm,winter),(32,16));
    }

    #[test]
    fn duluth_manor_winter_has_real_slate_drift_and_keeps_glowing_quatrefoil() {
        // The effective native Duluth source address is (83,29) and the
        // original $05 blocked 14x8-movement footprint owns this painter.
        let plot=super::Plot{x:156,y:44,width:28,height:16,full_height:128,crop:0,rear_inset:0,door:88,double:false,seed:super::facade_seed("MN_DULUTH_MANOR_HALL"),snow:false,kind:Kind::Manor};
        for light in ["day","nite"] {
            let clear=super::super::art::draw(plot,light);
            let snow=super::super::art::draw(super::Plot{snow:true,..plot},light);
            assert_eq!(clear.len(),224*128);assert_eq!(snow.len(),clear.len());
            let roof=(0..64).flat_map(|y|(0..224).map(move |x|y*224+x)).filter(|&i|clear[i]!=snow[i]).count();
            assert!(roof>1000,"{light} did not receive meaningful roof accumulation: {roof}");
            for y in 37..=41 {for x in 86..=90 {assert_eq!(clear[y*224+x],snow[y*224+x],"haunted organ quatrefoil must retain its exact glow");}}
        }
    }

    #[test]
    fn prairie_lab_has_glass_roofs_and_a_lit_porch_at_the_live_door() {
        let door = (15, 27);
        let (offset, width, height) = super::elevation("MnMankato", door);
        let destination = "MN_MANKATO_PRAIRIE_LAB";
        let plot = super::Plot {
            x: (door.0 - offset) * 2,
            y: (door.1 + 1 - height) * 2,
            door: offset * 16 + 8,
            width: width * 2,
            height: height * 2,
            full_height: height * 16,
            crop: 0,
            rear_inset: 0,
            double: false,
            snow: false,
            seed: super::facade_seed(destination),
            kind: purpose(destination),
        };
        assert_eq!(plot.kind, Kind::Glasshouse);
        assert_eq!((plot.x, plot.y, plot.width, plot.height), (28, 48, 8, 8));
        let draw = super::super::art::draw;
        let day = draw(plot, "day");
        let night = draw(plot, "nite");
        assert_eq!(day.len(), 64 * 64);
        assert_ne!(day, night);
        assert_ne!(
            day,
            draw(
                super::Plot {
                    kind: Kind::House,
                    ..plot
                },
                "day"
            )
        );
        // The familiar four-pixel threshold sits one square left of centre.
        assert_eq!(&night[62 * 64 + 22..62 * 64 + 26], &[[255, 207, 96]; 4]);
    }

    #[test]
    fn services_follow_the_destination_instead_of_the_city_prefix() {
        for (destination, kind) in [
            ("MN_MINNEAPOLIS_CEDAR_HOME", Kind::House),
            ("MN_MINNEAPOLIS_RIVER_INN", Kind::Inn),
            ("MN_MINNEAPOLIS_LAKE_CABIN", Kind::Lodge),
            ("MN_LEAGUE_LOBBY", Kind::Arena),
            ("MN_LEECH_LAKE_CARE_CABIN", Kind::Clinic),
            ("MN_MOTHLIGHT_LODGE", Kind::Mothlight),
            ("MN_ST_PAUL_UNION_DEPOT", Kind::Station),
            ("MN_BRAINERD_MART", Kind::Market),
            ("MN_GRAND_MARAIS_FIELD_STATION", Kind::Lodge),
            ("MN_MINNEAPOLIS_GARDEN_SHOP", Kind::Glasshouse),
            ("MN_NORTH_SHORE_PIE_SHOP", Kind::Bakery),
            ("MN_MINNEAPOLIS_MILL_WORKERS_HOUSE", Kind::House),
        ] {
            assert_eq!(purpose(destination), kind, "{destination}");
        }
    }

    #[test]
    #[ignore = "set CRYSTAL_INTERIOR_PACK to a locally installed Minnesota pack"]
    fn outdoor_entries_match_their_painted_thresholds() -> anyhow::Result<()> {
        use crystal_assets::{self, AssetRoot};
        use crystal_runtime::CrystalRuntime;
        use std::path::PathBuf;

        let path = PathBuf::from(std::env::var("CRYSTAL_INTERIOR_PACK")?);
        let root = AssetRoot::new(path.parent().expect("directory of local pack"));
        let pack = crystal_assets::read_loaded_verified_compiled_game_pack(&path)?;
        let runtime = CrystalRuntime::from_loaded_compiled_pack(&root, pack)?;
        let mut count = 0;
        for source in runtime.data().maps.values() {
            if !source.id.starts_with("Mn")
                || !matches!(
                    source.attributes.environment.as_deref(),
                    Some("TOWN" | "ROUTE" | "FOREST")
                )
            {
                continue;
            }
            let name = &source.attributes.tileset_name;
            let sheet = &runtime.data().tilesets[name];
            let tileset = RuntimeTilesetCatalogSnapshot {
                tileset_id: name.clone(),
                collision: sheet.collision.clone(),
                palette_map: sheet.palette_map.clone(),
            };
            let map = RuntimeMapCatalogSnapshot {
                map_name: source.id.clone(),
                id: source.id.clone(),
                attributes: source.attributes.clone(),
                metadata: None,
                scenes: Default::default(),
                events: source.events.clone(),
                objects: Vec::new(),
                blocks: source.blocks.clone(),
            };
            let plots = build(&map, &tileset);
            let clearings = super::super::canopy_clearings(&map,&tileset);
            for (name,kind,x,y,w,h) in [
                ("MnBoundaryWaters",Kind::Portage,20,20,4,4),
                ("MnR01C00R00",Kind::NelsonFarm,44,4,6,8),
                ("MnBrainerd",Kind::WaterTower,54,32,4,6),
            ] {
                if source.id != name {continue;}
                let exact = plots.iter().any(|p|p.kind==kind && p.x==2*x && p.y==2*y);
                assert!(exact,"required active canopy clearing missing for {name}");
                for b in y..y+h { for a in x..x+w {
                    assert!(clearings.contains(&(a,b)),"{name} missing plot movement square {a},{b}");
                }}
                assert!(!clearings.contains(&(x,y-1)),"{name} clearing must not spread into surrounding grove");
            }
            if source.id == "MnBemidji"
                && source.attributes.width == 24
                && source.blocks.get(16 * 24 + 4..16 * 24 + 6) == Some(&[0x85, 0x86])
            {
                let heritage = plots
                    .iter()
                    .find(|plot| plot.seed == super::facade_seed("MN_BEMIDJI_HERITAGE_HOUSE"))
                    .expect("Heritage House elevation");
                // Entire solid roof row, no coverage of the headbutt trees.
                assert_eq!(
                    (heritage.x, heritage.y, heritage.width, heritage.height),
                    (16, 66, 8, 10)
                );
                assert_eq!(heritage.door, 24);
                assert_eq!(heritage.full_height, 80);
                for light in ["day", "nite"] {
                    let normal = super::super::art::draw(*heritage, light);
                    let snow = super::super::art::draw(
                        super::Plot {
                            snow: true,
                            ..*heritage
                        },
                        light,
                    );
                    assert_eq!(normal.len(), 64 * 80);
                    assert_eq!(snow.len(), normal.len());
                }
            }
            let mut occupied = std::collections::BTreeSet::new();
            for plot in &plots {
                // Exercise the actual art for every extent, including short
                // kiosks, very wide tents, and clipped cross-map buildings.
                for light in ["morn", "day", "nite"] {
                    let pixels = super::super::art::draw(*plot, light);
                    assert_eq!(pixels.len(), (plot.width * plot.height * 64) as usize);
                }
                for y in plot.y..plot.y + plot.height {
                    for x in plot.x..plot.x + plot.width {
                        assert!(
                            occupied.insert((x, y)),
                            "{} overlapping sprites at {x},{y}",
                            source.id
                        );
                    }
                }
            }
            for warp in &map.events.warps {
                let (x, y) = (warp.x, warp.y);
                let block = map.blocks
                    [usize::from(y / 2) * usize::from(map.attributes.width) + usize::from(x / 2)];
                let cells = tileset_collision_tokens(&tileset, block).expect("door collision");
                if cells[usize::from(y % 2 * 2 + x % 2)] != "DOOR" {
                    continue;
                }
                let matches = plots
                    .iter()
                    .filter(|plot| {
                        let dx = (plot.x * 8 + plot.door - (i32::from(x) * 16 + 8)).abs();
                        plot.y + plot.height == i32::from(y + 1) * 2
                            && dx == if plot.double { 8 } else { 0 }
                    })
                    .count();
                assert_eq!(matches, 1, "{} door at {x},{y}", source.id);
                count += 1;
            }
        }
        assert!(count > 0, "expected Minnesota outdoor doors");
        Ok(())
    }
}
