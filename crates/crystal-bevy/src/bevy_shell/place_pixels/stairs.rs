//! Classic indoor stairs. A flight belongs to the active warp square, never
//! to its arrival pad, the shelving above it or a locked hatch.

use super::super::tileset_collision_tokens;
use super::{BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment};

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

// Straight wall opening. Keep the jambs parallel, with the shadow
// crossing only the edge of each tread. A shop has recessed metal nosing.
const UP: Flight = [
    b"0333333332222210",
    b"0333333333222210",
    b"0333333333322210",
    b"0222222222222210",
    b"0000000000000000",
    b"0333333333322210",
    b"0333333333332210",
    b"0222222222222210",
    b"0000000000000000",
    b"0333333333332210",
    b"0333333333333210",
    b"0222222222222210",
    b"0000000000000000",
    b"0333333333333210",
    b"0333333333333310",
    b"0222222222222210",
];

const STORE: Flight = [
    b"0122222221111110",
    b"0122222222111110",
    b"0133333333322210",
    b"0111111111111110",
    b"0000000000000000",
    b"0122222222211110",
    b"0133333333332210",
    b"0111111111111110",
    b"0000000000000000",
    b"0122222222222110",
    b"0133333333333210",
    b"0111111111111110",
    b"0000000000000000",
    b"0122222222222210",
    b"0133333333333310",
    b"0111111111111110",
];

// The upper floor shows the well and its broad, illuminated threshold.
const DOWN: Flight = [
    b"0000000000000000",
    b"0000000000000000",
    b"0000000000000000",
    b"0001010101010100",
    b"0010101010101010",
    b"0101010101010100",
    b"0000000000000000",
    b"0111111222222220",
    b"0111112222222220",
    b"0111122222222220",
    b"0000000000000000",
    b"0333333333333320",
    b"0333333333333320",
    b"0333333333333320",
    b"0333333333333320",
    b"0222222222222220",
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
        (_, "POKECENTER_2F") => return Some((&CLINIC, TILE)),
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
    if map.starts_with("MnMinneapolisDepartmentStore")
        || map.starts_with("MnStPaulLowertownExchange")
    {
        return Some((if up { &STORE } else { &DOWN }, STEEL));
    }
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
            // Cast the shadow from the nearer jamb for mirrored rooms.
            let mirror =
                x < usize::from(map.attributes.width) && warp.target_map != "POKECENTER_2F";
            surface.draw(x, y, [16, 16], colors, |u, v| {
                usize::from(steps[v][if mirror { 15 - u } else { u }] - b'0')
            });
        }
    }
}
