//! Classic indoor stairs. A flight belongs to the active warp square, never
//! to its arrival pad, the shelving above it or a locked hatch.

use super::super::tileset_collision_tokens;
use super::{
    BattleTransitionTile, CLASSIC_SCROLL_HALO_TILES, COLUMNS, ROWS, ResolvedRenderSource,
    cave_pixels, pigment,
};

type Color = [u8; 3];
type Finish = [Color; 4];
type Flight = [&'static [u8; 16]; 16];

// The well, its cast shadow, the worn riser and the lit tread. Keep a
// single four-ink ramp across all four quadrants, including transitions.
const OAK: Finish = [[43, 27, 35], [111, 57, 45], [182, 109, 62], [238, 176, 96]];
const MAPLE: Finish = [[48, 27, 39], [128, 65, 46], [205, 128, 74], [255, 203, 128]];
const STEEL: Finish = [
    [23, 32, 54],
    [54, 75, 100],
    [101, 142, 164],
    [185, 217, 218],
];
const TILE: Finish = [
    [30, 40, 65],
    [57, 91, 113],
    [130, 181, 189],
    [214, 224, 201],
];
const STONE: Finish = [[67, 35, 48], [117, 60, 52], [184, 99, 64], [232, 158, 95]];

// In the back wall the first tread spans the entrance. The shadow
// deepens and the ends recede by one pixel at each step.
const UP: Flight = [
    b"0000000000000000",
    b"0000011111110000",
    b"0000222222221000",
    b"0000122222221000",
    b"0000000000000000",
    b"0002333333332100",
    b"0001233333332100",
    b"0000111111111100",
    b"0000000000000000",
    b"0023333333333210",
    b"0012333333333210",
    b"0001222222222210",
    b"0000000000000000",
    b"0233333333333320",
    b"0123333333333320",
    b"0112222222222220",
];

// A closed flight can share the house artwork without adding a warp.
pub(super) fn closed_steps(clinic: bool) -> [[Color; 16]; 16] {
    let finish = if clinic { TILE } else { OAK };
    UP.map(|row| row.map(|ink| finish[usize::from(ink - b'0')]))
}

// Seen from upstairs, only the nearest steps catch the room light.
// Leave the back of the opening dark with a short patch of half-tone.
const DOWN: Flight = [
    b"0000000000000000",
    b"0000000000000000",
    b"0000000000000000",
    b"0000000000000000",
    b"0000010101010000",
    b"0000101010101000",
    b"0000000000000000",
    b"0000111111111000",
    b"0000122222222100",
    b"0000000000000000",
    b"0012222222222210",
    b"0011222222222210",
    b"0000000000000000",
    b"0123333333333332",
    b"0123333333333332",
    b"0112222222222221",
];

// The clinic has no wall behind the stair. Its flight climbs to the
// left along the south edge, opposite the shared link floor's descent.
const CLINIC: Flight = [
    b"3333333333333333",
    b"3333333333333333",
    b"0033333333333333",
    b"2200333333333333",
    b"3300003333333333",
    b"3312220033333333",
    b"3313330000333333",
    b"2213331222003333",
    b"0013331333000033",
    b"0002221333122200",
    b"0000001333133300",
    b"0000000222133300",
    b"0000000000133300",
    b"0000000000022200",
    b"0000000000000000",
    b"0000000000000000",
];

fn floor_number(map: &str) -> Option<i16> {
    if map.ends_with("Roof") || map.ends_with("_ROOF") {
        return Some(i16::MAX);
    }
    let stem = map.strip_suffix('F')?;
    let building = stem.trim_end_matches(|ch: char| ch.is_ascii_digit());
    let floor = stem[building.len()..].parse::<i16>().ok()?;
    Some(if building.ends_with('B') {
        -floor
    } else {
        floor
    })
}

// Department floors alternate the side of the up stair. Use the destination
// floor wherever possible. Some passages have both ends on the same map.
fn flight(map: &str, bank: &str, block: u16, target: &str) -> Option<(&'static Flight, Finish)> {
    // Cabin doors, lift doors and actual ladders share the stair collision
    // tokens. Never decide an opening's direction from collision alone.
    if target.ends_with("ELEVATOR")
        || map.starts_with("FastShip")
        || matches!(bank, "cave" | "ice_path" | "dark_cave" | "ruins_of_alph")
    {
        return None;
    }
    let (up, material) = match (map, target) {
        ("Pokecenter2F", _) => (false, TILE),
        _ if map.ends_with("Pokecenter2FBeta") => (false, TILE),
        (_, "POKECENTER_2F") | ("IndigoPlateauPokecenter1F", "WILLS_ROOM") => {
            return Some((&CLINIC, TILE));
        }
        ("WillsRoom", "INDIGO_PLATEAU_POKECENTER_1F") => (false, STONE),
        ("MnStPaulLowertownExchange", "MN_SPX_LOWERTOWN_EXCHANGE_2F") => (true, MAPLE),
        ("MnStPaulLowertownExchange2F", "MN_SPX_LOWERTOWN_EXCHANGE") => (false, MAPLE),
        ("WiseTriosRoom", "ECRUTEAK_TIN_TOWER_ENTRANCE") => (false, OAK),
        ("EcruteakTinTowerEntrance", "ECRUTEAK_TIN_TOWER_ENTRANCE" | "WISE_TRIOS_ROOM") => {
            (block == 0x03, OAK)
        }
        ("OlivinePortPassage" | "VermilionPortPassage", _) => (block == 0x02, STEEL),
        ("Route5UndergroundPathEntrance" | "Route6UndergroundPathEntrance", "UNDERGROUND_PATH") => {
            (false, STONE)
        }
        (
            "UndergroundPath",
            "ROUTE_5_UNDERGROUND_PATH_ENTRANCE" | "ROUTE_6_UNDERGROUND_PATH_ENTRANCE",
        ) => (true, STONE),
        ("GoldenrodDeptStoreB1F", "GOLDENROD_UNDERGROUND_WAREHOUSE") => (false, STEEL),
        ("GoldenrodUndergroundWarehouse", "GOLDENROD_DEPT_STORE_B1F") => (true, STEEL),
        // The surface entrances and the lower switch room share a map.
        ("GoldenrodUnderground", "GOLDENROD_UNDERGROUND_SWITCH_ROOM_ENTRANCES") => {
            (block == 0x31, STONE)
        }
        ("GoldenrodUndergroundSwitchRoomEntrances", "GOLDENROD_UNDERGROUND") => {
            (block == 0x29, STONE)
        }
        ("MnMothlightLodge", "MN_MOTHLIGHT_LOFT") => (true, OAK),
        ("MnMothlightLoft", "MN_MOTHLIGHT_LODGE") => (false, OAK),
        ("MnStPaulFairExhibitionHall", "MN_ICEMYTH_SERVICE_PASSAGE") => (false, MAPLE),
        ("MnIcemythServicePassage", "MN_SPX_FAIR_EXHIBITION_HALL") => (true, MAPLE),
        ("MnBoundaryWatersSurveyShelter", "MN_BOUNDARY_INTAKE")
        | ("MnMinneapolisDispatchOffice", "MN_ICE_CARGO_BASEMENT")
        | ("MnIceCargoBasement", "MN_ICE_OPERATIONS")
        | ("MnIceOperations", "MN_ICE_RELAY_FLOOR")
        | ("MnIceRecords", "MN_ICE_OPERATIONS")
        | ("MnIceMaintenance", "MN_ICE_RECORDS") => (false, STEEL),
        ("MnBoundaryIntake", "MN_BOUNDARY_WATERS_SURVEY_SHELTER")
        | ("MnIceCargoBasement", "MN_MINNEAPOLIS_DISPATCH_OFFICE")
        | ("MnIceOperations", "MN_ICE_CARGO_BASEMENT" | "MN_ICE_RECORDS")
        | ("MnIceRecords", "MN_ICE_MAINTENANCE")
        | ("MnIceRelayFloor", "MN_ICE_OPERATIONS") => (true, STEEL),
        _ => {
            let here = floor_number(map)?;
            let there = floor_number(target)?;
            if here == there {
                return None;
            }
            let finish = if map.starts_with("MnDuluthOreWarehouse")
                || matches!(bank, "radio_tower" | "underground" | "lighthouse")
                || map.starts_with("TeamRocketBase")
            {
                STEEL
            } else if bank == "mart" || bank.starts_with("mn_shop_") || map.starts_with("MnWinona")
            {
                MAPLE
            } else if bank == "elite_four_room" {
                STONE
            } else {
                OAK
            };
            (there > here, finish)
        }
    };
    Some((if up { &UP } else { &DOWN }, material))
}

struct Surface<'a> {
    col: i32,
    row: i32,
    data: &'a mut [u8],
    tiles: &'a mut [BattleTransitionTile],
}

impl Surface<'_> {
    fn draw(
        &mut self,
        x: usize,
        y: usize,
        size: [usize; 2],
        finish: Finish,
        shade: impl Fn(usize, usize) -> usize,
    ) {
        let left = self.col + x as i32 * 2;
        let top = self.row + y as i32 * 2;
        for dy in 0..size[1] / 8 {
            let sy = top + dy as i32;
            if !(0..ROWS as i32).contains(&sy) {
                continue;
            }
            for dx in 0..size[0] / 8 {
                let sx = left + dx as i32;
                if !(0..COLUMNS as i32).contains(&sx) {
                    continue;
                }
                let tile = &mut self.tiles[sy as usize * COLUMNS + sx as usize];
                if tile.priority_from_row.is_some() || tile.palette == [[0; 3]; 4] {
                    continue;
                }
                let colors = std::array::from_fn(|i| {
                    let color = finish[shade(dx * 8 + i % 8, dy * 8 + i / 8)];
                    let u = sx as usize * 8 + i % 8;
                    let v = sy as usize * 8 + i / 8;
                    let offset = (v * COLUMNS * 8 + u) * 4;
                    self.data[offset..offset + 3].copy_from_slice(&color);
                    color
                });
                cave_pixels::reduce(&colors, tile);
            }
        }
    }
}

// Both walk-through flights connect two open floor planes. End the run
// at a landing on each side. In the quarry, break the long stone faces
// into offset slabs, with joints confined to the side of the riser.
fn broad_step(u: usize, v: usize, height: usize) -> usize {
    let stone = height == 32;
    let landing = if stone { 4 } else { 2 };
    if v < landing || v >= height - landing {
        return if v == landing - 1 { 1 } else { 2 };
    }
    let step = (v - landing) / 4;
    let row = (v - landing) % 4;
    let inset = 1 + (height - landing - v - 1) / 6;
    let edge = u.min(31 - u);
    if edge < inset {
        return 0;
    }
    if edge == inset || (edge == inset + 1 && row == 1) {
        return 1;
    }
    if stone && row == 2 && (u + step * 6) % 13 == 3 {
        return 1;
    }
    [3, 3, 2, 0][row]
}

// Draw only the floor's active steps. The unopened gates, railings and
// upper halves of the Rochester blocks keep their own illustrations.
fn court(surface: &mut Surface<'_>, source: &ResolvedRenderSource<'_>) {
    let map = source.map;
    let (width, blocks) = (usize::from(map.attributes.width), &map.blocks);
    let time = &source.art_key.time_of_day;
    match (
        map.map_name.as_str(),
        map.attributes.tileset_name.as_str(),
        width,
    ) {
        ("MnRochesterGym", "mn_gym_1_spotlight", 10) => {
            for (x, id) in [(4, 0x19), (14, 0x1a)] {
                if blocks.get(3 * width + x / 2) == Some(&id) {
                    surface.draw(x, 7, [32, 16], MAPLE.map(|c| pigment(c, time)), |u, v| {
                        broad_step(u, v, 16)
                    });
                }
            }
        }
        ("MnMankatoGym", "mn_gym_2_spotlight", 10) => {
            for (x, y, id) in [(2, 6, 0x10), (2, 10, 0x10), (2, 14, 0x12), (12, 6, 0x10)] {
                if blocks.get(y / 2 * width + x / 2) == Some(&id) {
                    surface.draw(x, y, [32, 32], STONE.map(|c| pigment(c, time)), |u, v| {
                        broad_step(u, v, 32)
                    });
                }
            }
        }
        _ => {}
    }
}

pub(in super::super) fn paint(
    source: &ResolvedRenderSource<'_>,
    [west, north]: [i16; 2],
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    let map = source.map;
    let name = map.map_name.as_str();
    if source.art_key.time_of_day.as_str() == "dark"
        || !(matches!(
            map.attributes.environment.as_deref(),
            Some("INDOOR" | "GATE" | "DUNGEON")
        ) || name == "MnBoundaryIntake")
    {
        return;
    }
    let mut surface = Surface {
        col: source.origin_x - i32::from(west) + i32::from(CLASSIC_SCROLL_HALO_TILES),
        row: source.origin_y - i32::from(north) + i32::from(CLASSIC_SCROLL_HALO_TILES),
        data,
        tiles,
    };
    court(&mut surface, source);
    for warp in &map.events.warps {
        let (x, y) = (usize::from(warp.x), usize::from(warp.y));
        let index = y / 2 * usize::from(map.attributes.width) + x / 2;
        let Some(&block) = map.blocks.get(index) else {
            continue;
        };
        let kind = tileset_collision_tokens(source.tileset, block)
            .and_then(|cells| cells.get(2 * (y % 2) + x % 2));
        if !kind.is_some_and(|k| matches!(k.as_str(), "LADDER" | "STAIRCASE" | "STAIRCASE_73")) {
            continue;
        }
        if let Some((steps, finish)) =
            flight(name, &map.attributes.tileset_name, block, &warp.target_map)
        {
            let colors = finish.map(|c| pigment(c, &source.art_key.time_of_day));
            // Cast the shadow from the nearer jamb for mirrored rooms.
            let mirror =
                x < usize::from(map.attributes.width) && warp.target_map != "POKECENTER_2F";
            surface.draw(x, y, [16, 16], colors, |u, v| {
                usize::from(steps[v][if mirror { 15 - u } else { u }] - b'0')
            });
        }
    }
}
