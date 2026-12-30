//! Town-local ground materials below sprites and facades. Each bounded
//! district is anchored in map pixels, never a camera-relative fill. Only
//! genuine FLOOR quadrants are painted: no waterfall, stair, tree or warp.
use super::{
    BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels, pigment,
    source_block_at, tileset_collision_tokens,
};
#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Clinic,
    Boardwalk,
    SeedBeds,
    Quarry,
    Tech,
    Archive,
    Fair,
}
fn surface(map: &str, x: i32, y: i32, b: u16) -> Option<Surface> {
    use Surface::*;
    match map {
        // Existing bright pink brick route becomes a proper limestone care
        // campus. Keep the route connections and all distinct garden blocks.
        "MnRochester" if b == 0x06 => Some(Clinic),
        "MnRochester"
            if matches!((x, y), (16..=17, 3..=4) | (15..=17, 5)) && matches!(b, 1 | 2 | 4) =>
        {
            Some(Clinic)
        }
        // Old Winona river walk uses the installed timber wharf and only its
        // lower walkway. No change to river edge, rail, field station or docks.
        "MnWinona" if matches!((x, y), (10..=12, 4..=10)) && matches!(b, 0xad | 0xbc | 0xbd) => {
            Some(Boardwalk)
        }
        // Teaching beds behind Campus Hall. The south court also has
        // grass in its source blocks, but already carries the split geode.
        "MnMankato"
            if matches!((x, y), (14..=16, 2..=3)) && matches!(b, 2 | 4) =>
        {
            Some(SeedBeds)
        }
        "MnStCloud" if matches!((x, y), (17..=20, 12..=14)) && matches!(b, 0x71 | 0x72 | 0x83) => {
            Some(Quarry)
        }
        // Existing medtech facades on the west bank, linked by floor only.
        "MnMinneapolis"
            if matches!((x, y), (2..=13, 23..=26) | (4..=9, 27..=28)) && matches!(b, 1 | 0x45) =>
        {
            Some(Tech)
        }
        // Sandstone archive forecourt and its riverfront continuation.
        "MnStPaul"
            if matches!((x, y), (32..=37, 20..=21) | (33..=36, 22)) && matches!(b, 1 | 0x55) =>
        {
            Some(Archive)
        }
        // Short inlaid fair pennant walks at the two actual avenue junctions.
        // Preserve all native game pads, festival vendors and crowd lanes.
        "MnStateFairgrounds"
            if matches!((x, y), (24, 17..=19) | (24, 30..=31) | (23, 32)) && b == 0x71 =>
        {
            Some(Fair)
        }
        _ => None,
    }
}
fn palette(d: Surface, snow: bool, time: &str) -> [[u8; 3]; 4] {
    use Surface::*;
    let p = match (d, snow) {
        (Clinic, false) => [
            [112, 119, 130],
            [165, 179, 182],
            [205, 211, 203],
            [240, 237, 220],
        ],
        (Boardwalk, false) => [
            [107, 68, 54],
            [167, 119, 75],
            [207, 162, 103],
            [238, 202, 136],
        ],
        (SeedBeds, false) => [[98, 65, 42], [147, 103, 62], [192, 149, 89], [96, 141, 78]],
        (Quarry, false) => [
            [98, 79, 84],
            [148, 131, 134],
            [183, 167, 159],
            [218, 202, 183],
        ],
        (Tech, false) => [
            [80, 105, 116],
            [118, 151, 155],
            [167, 190, 190],
            [218, 233, 217],
        ],
        (Archive, false) => [
            [126, 93, 76],
            [178, 141, 108],
            [220, 187, 142],
            [245, 223, 177],
        ],
        (Fair, false) => [
            [151, 86, 76],
            [199, 139, 118],
            [228, 178, 137],
            [255, 224, 160],
        ],
        (SeedBeds, true) => [
            [123, 111, 99],
            [178, 183, 182],
            [223, 234, 237],
            [246, 250, 249],
        ],
        (Boardwalk, true) => [
            [132, 149, 167],
            [175, 190, 200],
            [214, 225, 230],
            [239, 248, 251],
        ],
        (_, true) => [
            [116, 143, 165],
            [167, 185, 202],
            [207, 222, 234],
            [243, 249, 251],
        ],
    };
    p.map(|c| pigment(c, time))
}
// Low-relief regional details: ceramic courses, timber nail rows, farm furrows,
// granite saw marks, tech-courtyard pulse inlay, and traditional herringbone.
fn pattern(d: Surface, bx: i32, by: i32, x: i32, y: i32, snow: bool) -> usize {
    use Surface::*;
    let u = x.rem_euclid(32);
    let v = y.rem_euclid(32);
    let fleck = (x * 13 + y * 31 + x * y).rem_euclid(79);
    if snow && (u < 2 || v < 2 || u > 29 || v > 29) && (x / 7 + y / 9).rem_euclid(3) != 0 {
        return 3;
    }
    match d {
        Clinic => {
            let joint = (x + (y / 12).rem_euclid(2) * 12).rem_euclid(24);
            if joint == 0 || y.rem_euclid(12) == 0 {
                1
            } else if joint == 1 || y.rem_euclid(12) == 1 {
                3
            } else if (u == 2 || u == 29) && (bx == 7 || bx >= 15) {
                0
            } else if fleck == 1 {
                1
            } else {
                2
            }
        }
        Boardwalk => {
            if u % 8 == 0 {
                0
            } else if u % 8 == 1 {
                3
            } else if (v == 5 || v == 24) && u % 8 == 5 {
                0
            } else if fleck == 1 || fleck == 3 {
                1
            } else {
                2
            }
        }
        SeedBeds => {
            // Flat cultivated earth, low seedlings and small irrigation bands.
            if u % 8 == 0 || u % 8 == 1 || v < 3 || v > 28 {
                1
            } else if !snow && u % 8 == 4 && (v % 8 == 4 || v % 8 == 5 || (u + v) % 8 == 0) {
                3
            } else if u % 8 == 6 || fleck == 1 {
                0
            } else if snow {
                2
            } else {
                2
            }
        }
        Quarry => {
            let joint = (x + (y / 16).rem_euclid(2) * 12).rem_euclid(24);
            if joint == 0 || v % 16 == 0 {
                0
            } else if joint == 1 || v % 16 == 1 {
                3
            } else if fleck == 1 || fleck == 2 {
                1
            } else {
                2
            }
        }
        Tech => {
            // Single pulse/rhythm path marking along the bank, not a physical
            // obstruction or a second route/quest indicator.
            let phase = (x % 32).max(0);
            let pulse = match phase {
                11..=13 => 15 - (phase - 10) * 3,
                14..=17 => 6 + (phase - 13) * 5,
                18..=20 => 26 - (phase - 17) * 4,
                _ => 15,
            };
            if by == 25 && bx >= 6 && bx <= 10 && v == pulse {
                0
            } else if u % 16 == 0 || v % 16 == 0 {
                1
            } else if u % 16 == 1 || v % 16 == 1 {
                3
            } else {
                2
            }
        }
        Archive => {
            let stripe = (x + y).rem_euclid(16);
            let seam = (x - y).rem_euclid(16);
            if stripe == 0 || seam == 0 {
                1
            } else if stripe == 1 || seam == 1 {
                3
            } else if fleck == 1 {
                1
            } else {
                2
            }
        }
        Fair => {
            // A painted pennant ribbon across actual brick junctions.
            if (v == 8 || v == 24) && (u % 12 < 8) {
                3
            } else if v % 8 == 0 || (u + v / 8 * 8) % 16 == 0 {
                1
            } else if fleck == 1 {
                0
            } else {
                2
            }
        }
    }
}
#[cfg(test)]
#[test]
fn mankato_seed_rows_stop_behind_campus_hall() {
    use crystal_render_api::mankato::{boardwalk_block, campus_block};

    for y in 0..36 {
        for x in 0..48 {
            if let Some(block) = campus_block(x, y).or_else(|| boardwalk_block(x, y)) {
                assert!(surface("MnMankato", x / 2, y / 2, block).is_none());
            }
        }
    }
    assert!(matches!(surface("MnMankato", 16, 3, 4), Some(Surface::SeedBeds)));
}

pub(super) fn paint(
    source: &ResolvedRenderSource<'_>,
    col: i32,
    row: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
    snow: bool,
) {
    for sy in row.max(0)..(row + source.height).min(ROWS as i32) {
        for sx in col.max(0)..(col + source.width).min(COLUMNS as i32) {
            let (u, v) = (sx - col, sy - row);
            let b = source_block_at(source, u, v);
            let (bx, by) = (u / 4, v / 4);
            let Some(d) = surface(&source.map.map_name, bx, by, b) else {
                continue;
            };
            let quadrant = (v % 4 / 2 * 2 + u % 4 / 2) as usize;
            if !tileset_collision_tokens(source.tileset, b)
                .is_some_and(|cells| cells.get(quadrant).is_some_and(|s| s == "FLOOR"))
            {
                continue;
            }
            let tile = &mut tiles[sy as usize * COLUMNS + sx as usize];
            if tile.priority_from_row.is_some() || tile.palette == [[0; 3]; 4] {
                continue;
            }
            let pal = palette(d, snow, &source.art_key.time_of_day);
            let mut colors = [[0; 3]; 64];
            for (i, c) in colors.iter_mut().enumerate() {
                let x = u * 8 + (i % 8) as i32;
                let y = v * 8 + (i / 8) as i32;
                *c = pal[pattern(d, bx, by, x, y, snow)];
                let at = ((sy as usize * 8 + i / 8) * COLUMNS * 8 + sx as usize * 8 + i % 8) * 4;
                data[at..at + 3].copy_from_slice(c);
            }
            cave_pixels::reduce(&colors, tile);
        }
    }
}
