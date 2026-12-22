//! Classic indoor stairs. A flight belongs to the active warp square, never
//! to its arrival pad, the shelving above it or a locked hatch.

use super::super::tileset_collision_tokens;
use super::{BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment};

type Color = [u8; 3];
type Finish = [Color; 6];

// Deep recess, stringer, riser, tread, worn front edge and newel cap.
const OAK: Finish = [
    [60, 36, 40],
    [105, 57, 43],
    [150, 85, 51],
    [189, 121, 70],
    [221, 157, 96],
    [246, 207, 136],
];
const MAPLE: Finish = [
    [64, 40, 52],
    [104, 57, 51],
    [153, 87, 65],
    [194, 126, 86],
    [226, 166, 112],
    [255, 215, 151],
];
const STEEL: Finish = [
    [25, 37, 61],
    [47, 65, 94],
    [70, 95, 122],
    [106, 139, 160],
    [155, 188, 198],
    [210, 228, 212],
];
const TILE: Finish = [
    [38, 48, 76],
    [66, 88, 110],
    [91, 127, 144],
    [135, 169, 177],
    [181, 203, 198],
    [249, 241, 203],
];

// A staggered flight exposes the risers and the cut edge of each tread.
// On descent the far steps disappear under the floor-level sill.
type Flight = [&'static [u8; 16]; 16];

const UP: Flight = [
    b"0000000000000000",
    b"0111110333333150",
    b"0122104555554140",
    b"0122102222222030",
    b"0121044444443030",
    b"0120455555542030",
    b"0101222222210140",
    b"0004444444321401",
    b"0545555554214021",
    b"0412222220140121",
    b"0344444431401221",
    b"0455555415012221",
    b"0222222142012221",
    b"0111111130011111",
    b"2333333332222222",
    b"3344433333333333",
];
const DOWN: Flight = [
    b"2222222222222222",
    b"3554444444444453",
    b"3400000000000043",
    b"2400000000000042",
    b"2410000000000142",
    b"2411001111110142",
    b"2411022222210142",
    b"2410111111101242",
    b"2413333332201242",
    b"2422222221012242",
    b"2401111110122242",
    b"2444444330122242",
    b"2433333321222242",
    b"1533333213444451",
    b"1444444444444441",
    b"2222222222222222",
];

fn floor_number(map: &str) -> u8 {
    map.strip_suffix('F')
        .and_then(|stem| stem.as_bytes().last().copied())
        .filter(u8::is_ascii_digit)
        .map_or(1, |digit| digit - b'0')
}

// Department floors alternate the side of the up stair. The elevator has
// STAIRCASE collision too, so use the destination, not block IDs or facing.
fn flight(map: &str, target: &str) -> Option<(&'static Flight, Finish)> {
    let (up, material) = match (map, target) {
        (_, "POKECENTER_2F") => (true, TILE),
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
        (_, "MN_MINNEAPOLIS_STORE_ELEVATOR") => return None,
        _ => {
            let here = floor_number(map);
            let there = floor_number(target);
            if here.abs_diff(there) != 1 {
                return None;
            }
            let finish = if map.starts_with("MnDuluthOreWarehouse") {
                STEEL
            } else if map.starts_with("MnWinona") || map.starts_with("MnMinneapolis") {
                MAPLE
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

// The two courts have broad walk-through steps instead of warp squares.
// Keep the half-block shoulders and only draw a gate's open replacement.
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
                        let edge = u.min(31 - u);
                        let inset = (15 - v) / 5;
                        match (edge, v) {
                            (0, _) | (_, 0) => 1,
                            (1 | 2, 1..=2 | 12..=13) => 5,
                            (1, _) => 3,
                            (_, 15) => 3,
                            _ if edge <= inset + 1 => 1,
                            _ if edge == inset + 2 => 2,
                            _ => [4, 4, 5, 2, 1][(v - 1) % 5],
                        }
                    });
                }
            }
        }
        ("MnMankatoGym", "mn_gym_2_spotlight", 10) => {
            let stone = [
                [74, 41, 53],
                [104, 55, 55],
                [133, 71, 58],
                [168, 96, 65],
                [202, 132, 84],
                [235, 174, 110],
            ];
            for (x, y, id) in [(2, 6, 0x10), (2, 10, 0x10), (2, 14, 0x12), (12, 6, 0x10)] {
                if blocks.get(y / 2 * width + x / 2) != Some(&id) {
                    continue;
                }
                surface.draw(x, y, [32, 32], stone.map(|c| pigment(c, time)), |u, v| {
                    let edge = u.min(31 - u);
                    let inset = (30usize.saturating_sub(v)) / 6;
                    match (edge, v) {
                        (0, _) => 1,
                        (1..=2, 0 | 30) => 5,
                        (1..=2, _) if v % 6 == 1 => 2,
                        (1, _) => 4,
                        (2, _) => 3,
                        (_, 0 | 31) => 3,
                        _ if edge <= 3 + inset => 1,
                        _ if edge == 4 + inset => 2,
                        _ => [3, 4, 4, 5, 2, 1][(v - 1) % 6],
                    }
                });
            }
        }
        _ => {}
    }
}

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
) {
    let map = source.map;
    let name = map.map_name.as_str();
    if !name.starts_with("Mn")
        || !(map.attributes.environment.as_deref() == Some("INDOOR")
            || crystal_assets::timber_interiors::headquarters(name)
            || name == "MnBoundaryIntake")
    {
        return;
    }
    let mut surface = Surface {
        col,
        row,
        data,
        tiles,
    };
    court(&mut surface, source);
    for warp in &map.events.warps {
        let (x, y) = (usize::from(warp.x), usize::from(warp.y));
        let index = y / 2 * usize::from(map.attributes.width) + x / 2;
        let kind = map
            .blocks
            .get(index)
            .and_then(|&id| tileset_collision_tokens(source.tileset, id))
            .and_then(|cells| cells.get(2 * (y % 2) + x % 2));
        if !kind.is_some_and(|k| matches!(k.as_str(), "LADDER" | "STAIRCASE" | "STAIRCASE_73")) {
            continue;
        }
        if let Some((steps, finish)) = flight(name, &warp.target_map) {
            let colors = finish.map(|c| pigment(c, &source.art_key.time_of_day));
            surface.draw(x, y, [16, 16], colors, |u, v| {
                usize::from(steps[v][u] - b'0')
            });
        }
    }
}
