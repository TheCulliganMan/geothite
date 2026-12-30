//! Split Rock's low ledges. The last square of gravel is walkable.
//! Paint the exposed face below its lip, before the lake binds moving waves.
use super::super::northern_floor::{contour, hash};
use super::{Field, H, Pen, W, Window};

const EAST: i32 = 56 * 16;
const SOUTH: i32 = 10 * 16;
const WEST: i32 = 46 * 16;
const NORTH: i32 = -6 * 16;

pub(super) fn paint(field: &Field<'_>, window: Window, snow: bool, put: &mut Pen<'_>) {
    if field.tileset.tileset_id != "mn_north_shore" {
        return;
    }
    // Work relative to the lighthouse map even while the camera is on
    // the connected northern trail or over the adjoining water.
    let (ox, oy) = match field.map.map_name.as_str() {
        "MnR11C00R01" => (0, 48 * 16),
        "MnR11C00R02" => (0, 0),
        "MnR11C01R01" => (-64 * 16, 48 * 16),
        "MnR11C01R02" => (-64 * 16, 0),
        _ => return,
    };
    let left = window.left - ox;
    let top = window.top - oy;
    for y in NORTH.max(top)..(SOUTH + 9).min(top + H) {
        let start = if y < SOUTH - 16 { EAST - 16 } else { WEST };
        for x in start.max(left)..(EAST + 9).min(left + W) {
            if let Some((color, opacity)) = ledge(x, y, snow) {
                put(x + ox, y + oy, color, opacity);
            }
        }
    }
}

fn ledge(x: i32, y: i32, snow: bool) -> Option<(u32, u8)> {
    let east = EAST - 1 - x;
    let south = SOUTH - 1 - y;
    // Chamfer the exposed tip. Save a flat patch under the boots even
    // on the last square at (55, 9). The south face shows more height.
    let distance = east.min(south).min((east + south - 5).div_euclid(2));
    let front = south <= east;
    let along = if front { x } else { EAST + south };
    let chip = contour(x, y, 6, 5, 37) as i32;
    let lip = chip / 64 - i32::from(front);
    let grain = hash(x, y);
    let step = distance - lip;
    let foot = (if front { 4 } else { 2 }) + (contour(x, y, 11, 9, 73) / 66) as i32;
    let fade = ((x - WEST + 1).min(y - NORTH + 1) * 24).min(255) as u8;
    let (ink, alpha): (u32, u8) = if step > 0 {
        // Let the original gravel show through the weathered top.
        let shelf = (contour(x, y, 12, 10, 16) / 33) as i32;
        if step > 3 + shelf || step > 2 && grain % 5 == 0 {
            return None;
        }
        match step {
            1 if snow => (0xf6fbff, 255),
            1 if grain % 8 != 0 => (0xf4d6a3, 230),
            2..=3 if grain % 4 == 0 => (0x997764, 170),
            _ if snow => (0xa4b4c3, 92),
            _ if grain % 19 == 0 => (0x806c59, 164),
            _ => (0xbe9276, 110),
        }
    } else if distance >= -foot {
        // Unequal basalt columns with a dark joint and one sunlit facet.
        let split = along + (contour(x, y, 14, 13, 49) / 54) as i32 + step / 4;
        let rift = split.rem_euclid(41);
        let face = match rift {
            0 | 8 | 19 | 24 | 37 => 0x393041,
            1..=2 | 9 | 20 | 25..=26 | 38 => 0xb7795d,
            3..=6 | 10..=14 | 27..=33 => 0x865858,
            _ => 0x58475a,
        };
        let rock = if distance == -foot {
            0x292b40
        } else if step == 0 {
            0x77535a
        } else if distance == 1 - foot || grain % 21 == 0 {
            0x453c50
        } else {
            face
        };
        (rock, 255)
    } else if distance == -foot - 1 && grain % 5 != 0 {
        (0xc0ebea, 230)
    } else if distance >= -foot - 2 {
        (0x124964, 148)
    } else {
        return None;
    };
    Some((ink, alpha.min(fade)))
}
