//! Distinguish walkable powder, packed trails, ice, and encounter grass on
//! mixed snowline sheets. Only the named seasonal pigments are replaced.

use super::landscape::{self, Edges, Surface};
use super::{
    BattleTransitionTile, Color, DAWN, DAY, GREEN, NIGHT_GREEN, Palette, seasonal_palette,
};

pub(super) const POWDER: Color = [236, 247, 254];
pub(super) const BANK: Color = [181, 210, 233];
const PACKED: Color = [208, 225, 237];
pub(super) const ROCK: Palette = [POWDER, [154, 164, 185], [109, 123, 154], [62, 73, 103]];
pub(super) const WATER: Palette = [
    [137, 209, 231],
    [81, 174, 207],
    [57, 128, 178],
    [37, 70, 115],
];

// The warm and frost-painted variants on the two sides of Route 10
// represent the same trees. Classify both before assembling whole stands.
const WINTER: [([Color; 3], Surface); 14] = [
    (super::PINE, Surface::Fir),
    (super::CEDAR, Surface::Spruce),
    (super::ORCHARD, Surface::Orchard),
    (super::MAPLE, Surface::Maple),
    (
        [[243, 213, 155], [192, 140, 79], [76, 52, 55]],
        Surface::Snowshoe,
    ),
    (
        [[213, 176, 104], [149, 130, 96], [71, 52, 73]],
        Surface::Snowshoe,
    ),
    (
        [[219, 178, 146], [152, 96, 85], [81, 57, 59]],
        Surface::Wood,
    ),
    (
        [[255, 199, 133], [205, 76, 71], [112, 43, 60]],
        Surface::Berry,
    ),
    (
        [[239, 255, 255], [206, 231, 239], [181, 214, 222]],
        Surface::Snow,
    ),
    (
        [[239, 255, 255], [115, 198, 222], [57, 90, 123]],
        Surface::Ice,
    ),
    (
        [[214, 239, 239], [140, 181, 190], [57, 90, 107]],
        Surface::Rush,
    ),
    (
        [[239, 255, 255], [90, 140, 132], [41, 74, 66]],
        Surface::Spruce,
    ),
    (
        [[219, 242, 244], [114, 164, 179], [39, 80, 100]],
        Surface::Spruce,
    ),
    (
        [[173, 216, 235], [75, 127, 146], [37, 64, 91]],
        Surface::Fir,
    ),
];

pub(super) fn surfaces(bank: &str, time: &str, tiles: &[BattleTransitionTile]) -> Vec<Surface> {
    // The old coastal sheets use the neutral clock bank. Inland sheets
    // have a snow-white reference. Reapply the same rounding as the loader.
    let (day, light) = match time {
        "morn" | "morning" => (DAY, DAWN),
        "nite" | "night" => (DAY, [123, 115, 198]),
        _ => (DAY, DAY),
    };
    let reference = if super::super::inland_winter_render::source(bank).is_some() {
        [239, 255, 255]
    } else {
        day
    };
    let current = seasonal_palette::light_color(reference, light, day);
    // Ely replaces the entire green bank, including both the meadow and
    // the shakeable trees. Recover those shapes in clear weather too.
    let ely_green = [[255; 3], [222, 239, 255], [115, 165, 189]]
        .map(|color| seasonal_palette::light_color(color, light, day));
    let foregrounds = WINTER.map(|(colors, kind)| {
        (
            colors.map(|c| seasonal_palette::light_color(c, current, reference)),
            kind,
        )
    });
    tiles
        .iter()
        .enumerate()
        .map(|(glyph, tile)| {
            let [base, a, b, c] = tile.palette;
            if bank == "mn_ely_snow" && [base, a, b] == ely_green {
                return if glyph == 0x2c { Surface::Snow } else { Surface::Rush };
            }
            if let Some((_, kind)) = foregrounds.iter().find(|(colors, _)| *colors == [a, b, c]) {
                return *kind;
            }
            // The stairs sheet retains the old pair of shakeable pines
            // and the lawn at their feet in an otherwise snowy forest.
            if bank == "mn_outdoor_winter_stairs" && matches!(tile.palette, GREEN | NIGHT_GREEN) {
                match glyph {
                    0x05 => return Surface::Snow,
                    0x1e | 0x1f | 0x3e | 0x3f => return Surface::Spruce,
                    _ => {}
                }
            }
            match [a, b, c] {
                [[66, 99, 255], [8, 33, 255], [57, 57, 57]]
                | [[41, 41, 140], [24, 24, 82], [0, 0, 0]] => Surface::Lake,
                [[198, 148, 57], [165, 123, 24], [57, 57, 57]]
                | [[99, 74, 123], [66, 33, 41], [0, 0, 0]] => {
                    if matches!(glyph, 0x3c | 0x2f | 0x60 | 0x61) && !tile.indices.contains(&3) {
                        Surface::Gravel
                    } else {
                        Surface::Rock
                    }
                }
                [[173, 173, 173], [107, 107, 107], [57, 57, 57]]
                | [[90, 90, 156], [57, 57, 99], [0, 0, 0]]
                    if (matches!(glyph, 6 | 0x39 | 0x41) || bank.ends_with("_thaw"))
                        && tile.indices.iter().filter(|&&i| i == 0).count() == 58 =>
                {
                    Surface::Trail
                }
                [[255, 156, 198], [247, 82, 49], [57, 57, 57]]
                | [[115, 57, 140], [107, 0, 66], [0, 0, 0]]
                    if glyph == 0x2f
                        && matches!(bank, "mn_international_falls" | "mn_winter_grand_rapids") =>
                {
                    Surface::Brick
                }
                _ if bank == "mn_ely_snow"
                    && glyph == 0x2c
                    && tile.indices.iter().filter(|&&i| i == 0).count() == 30 =>
                {
                    Surface::Snow
                }
                _ => Surface::Native,
            }
        })
        .collect()
}

const DRIFT: [&[u8; 8]; 4] = [b"00000110", b"00111100", b"11222000", b"00000000"];

#[derive(Clone, Copy)]
pub(super) enum Detail {
    Timber,
    Cones,
    Berries,
    Snowshoes,
}

// Only complete props on blocked squares qualify. A mine cart, for
// example, borrows these wood colours across several adjacent squares.
pub(super) fn detail(square: [Surface; 4]) -> Option<Detail> {
    use Surface::{Berry, Snowshoe, Wood};
    match square {
        [Wood, Wood, Berry, Berry] => Some(Detail::Timber),
        [a, b, Snowshoe, Snowshoe] | [Snowshoe, Snowshoe, a, b] if a.tree() && b.tree() => {
            Some(Detail::Snowshoes)
        }
        [a, b, Wood, Wood] if a.tree() && b.tree() => Some(Detail::Cones),
        [Berry, a, b, c] if a.tree() && b.tree() && c.tree() => Some(Detail::Berries),
        _ => None,
    }
}

const TIMBER: [&[u8; 16]; 16] = [
    b"0000000000000000",
    b"0000000000000000",
    b"0000000033333000",
    b"0000003300000300",
    b"0000330000000130",
    b"0003000000111330",
    b"0030000111333230",
    b"0331111333223330",
    b"0323333223332230",
    b"3222233332222310",
    b"3232232233223100",
    b"3223232323331000",
    b"0322332223110000",
    b"0133113331100000",
    b"0011111110000000",
    b"0000000000000000",
];

pub(super) fn draw_detail(tile: &mut BattleTransitionTile, detail: Detail, x: i32, y: i32) {
    let warm = [224, 145, 84];
    let bark = [112, 66, 55];
    match detail {
        Detail::Timber => {
            tile.palette = [POWDER, BANK, warm, bark];
            for (i, ink) in tile.indices.iter_mut().enumerate() {
                let u = (x & 1) as usize * 8 + i % 8;
                let v = (y & 1) as usize * 8 + i / 8;
                *ink = TIMBER[v][u] - b'0';
            }
        }
        // The pair takes up three rows of a four-row block. Replace the
        // orphaned tip of a tall fir above it with a small snow drift.
        Detail::Snowshoes if y & 3 == 0 => {
            tile.palette = [POWDER, [255; 3], BANK, POWDER];
            tile.indices.fill(0);
            for (row, drawing) in tile.indices[24..]
                .as_chunks_mut::<8>()
                .0
                .iter_mut()
                .zip(DRIFT)
            {
                *row = drawing.map(|ink| ink - b'0');
            }
        }
        Detail::Snowshoes if y & 3 != 3 => tile.palette = [POWDER, warm, bark, POWDER],
        // The cone and berry drawings use ink three as their backdrop.
        Detail::Cones if y & 1 != 0 => tile.palette = [POWDER, warm, bark, POWDER],
        Detail::Berries if x & 1 == 0 && y & 1 == 0 => {
            tile.palette = [POWDER, [251, 141, 89], [179, 56, 64], POWDER]
        }
        _ => tile.palette = [POWDER, [145, 194, 201], [56, 120, 126], POWDER],
    }
}

fn snow(tile: &mut BattleTransitionTile, seed: usize, edges: Edges) {
    tile.palette = [POWDER, [255, 255, 255], [215, 233, 247], BANK];
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let (u, v) = (i % 8, i / 8);
        let shade = edges.distance(u, v, Surface::tree);
        let lip = (seed / 3 + u / 3 + v / 3) % 3;
        *ink = if shade <= lip {
            3
        } else if shade <= lip + 2 {
            2
        } else if seed.is_multiple_of(9) && (2..6).contains(&v) {
            DRIFT[v - 2][u] - b'0'
        } else if *ink == 3 && !seed.is_multiple_of(3) {
            2
        } else {
            0
        };
    }
}

fn ice(tile: &mut BattleTransitionTile, x: i32, y: i32, edges: Edges) {
    tile.palette = [
        [238, 254, 255],
        [171, 225, 242],
        [136, 206, 232],
        [82, 153, 194],
    ];
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let (u, v) = (i % 8, i / 8);
        let px = x * 8 + u as i32;
        let py = y * 8 + v as i32;
        let shore = edges.distance(u, v, |s| s != Surface::Ice);
        // Break up the reflections over open ice. Each patch has its own
        // centre and length, continuous across the 8px drawing boundaries.
        let seed = landscape::variation(px.div_euclid(46), py.div_euclid(31));
        let dx = px.rem_euclid(46) - 16 - (seed % 14) as i32;
        let dy = py.rem_euclid(31) - 9 - ((seed >> 4) % 13) as i32;
        let span = 5 + ((seed >> 9) % 11) as i32;
        let line = dx.div_euclid(2) + dy;
        *ink = match shore {
            0 => 3,
            1 if (px + py).rem_euclid(13) < 8 => 1,
            _ if seed.is_multiple_of(4) => 2,
            _ if line == 0 && dx.abs() < span / 2 && seed & 8 == 0 => 0,
            _ if (0..=2).contains(&line) && dx.abs() < span => 1,
            _ if line == -3 && (-5..=2).contains(&dx) => 1,
            _ if seed & 2 == 0 && matches!((dx, dy), (8, 3) | (11, 4) | (11, 5)) => 0,
            _ => 2,
        };
    }
}

// Long pale fractures run under the reflective surface of the skating field.
// Keep the darkest blue reserved for the actual edge and the raised ridges.
pub(super) fn river_ice(tile: &mut BattleTransitionTile, x: i32, y: i32, edges: Edges) {
    ice(tile, x, y, edges);
    tile.palette = [
        [241, 255, 253],
        [157, 231, 243],
        [98, 186, 224],
        [49, 109, 165],
    ];
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let (u, v) = (i % 8, i / 8);
        if edges.distance(u, v, |s| s != Surface::Ice) <= 1 {
            continue;
        }
        let px = x * 8 + u as i32;
        let py = y * 8 + v as i32;
        // A staggered lattice of glacial seams. The faint branch fades out
        // before the next cell instead of surrounding a rectangular patch.
        let row = py.div_euclid(83);
        let across = px + row * 53;
        let seed = landscape::variation(across.div_euclid(111), row);
        let mut dx = across.rem_euclid(111) - 55;
        if seed & 1 != 0 {
            dx = -dx;
        }
        let length = 24 + (seed % 26) as i32;
        if dx.abs() > length {
            continue;
        }
        let dy = py.rem_euclid(83) - 35 - (seed % 12) as i32;
        let line = match dx {
            ..=-21 => (dx + 21) / 3 - 6,
            -20..=-9 => -6 - (dx + 21) / 4,
            -8..=9 => dx,
            10..=22 => 9 + (dx - 9) / 4,
            _ => 12 + (dx - 22) / 2,
        };
        let branch = -(dx * 5 / 4) - (dx / 6) % 2;
        *ink = match dy - line {
            0 if dx.abs() < length - 7 => 0,
            -1 | 0 | 1 => 1,
            _ if dx > 0 && dx < 20 && dy == branch => 1,
            _ if (-9..=4).contains(&dx) && dy == 12 - dx / 2 => 1,
            _ => *ink,
        };
    }
}

pub(super) fn draw(tile: &mut BattleTransitionTile, kind: Surface, x: i32, y: i32, edges: Edges) {
    let seed = landscape::variation(x, y);
    match kind {
        Surface::Ice => ice(tile, x, y, edges),
        Surface::Snow => snow(tile, seed, edges),
        Surface::Rush => {
            tile.palette = [POWDER, [154, 203, 209], [69, 133, 151], [48, 87, 111]];
        }
        Surface::Rock => tile.palette = ROCK,
        Surface::Gravel => {
            tile.palette = [
                [202, 210, 221],
                [173, 184, 202],
                [144, 157, 181],
                [95, 103, 138],
            ];
            for ink in &mut tile.indices {
                if *ink == 2 && !seed.is_multiple_of(3) {
                    *ink = 1;
                }
            }
        }
        Surface::Trail => {
            tile.palette = [PACKED, [177, 201, 222], [193, 216, 235], POWDER];
            for (i, ink) in tile.indices.iter_mut().enumerate() {
                let (u, v) = (i % 8, i / 8);
                let verge = edges.distance(u, v, |s| s == Surface::Snow);
                let lip = (seed / 8 + u / 3 + v / 4) % 3;
                *ink = if verge < lip {
                    3
                } else if verge == lip {
                    1
                } else if *ink > 0 {
                    2
                } else {
                    0
                };
            }
        }
        Surface::Brick => {
            tile.palette = [
                [227, 224, 225],
                [186, 161, 162],
                [131, 117, 139],
                [79, 69, 94],
            ];
        }
        _ => unreachable!("only winter surfaces have snow ink"),
    }
}

#[cfg(test)]
mod tests {
    use super::Surface::{Berry, Wood};
    use super::{BattleTransitionTile, POWDER, detail, draw_detail};

    #[test]
    fn stacked_logs_have_snow_above_and_below_both_halves() {
        let logs = detail([Wood, Wood, Berry, Berry]).expect("log pile");
        assert!(detail([Wood, Wood, Wood, Wood]).is_none());
        for x in 0..2 {
            for y in 0..2 {
                let mut tile = BattleTransitionTile {
                    indices: [3; 64],
                    palette: [[0; 3]; 4],
                    priority_from_row: None,
                };
                draw_detail(&mut tile, logs, x, y);
                let edge = if y == 0 { 0 } else { 56 };
                assert!(
                    tile.indices[edge..edge + 8]
                        .iter()
                        .all(|&ink| tile.palette[usize::from(ink)] == POWDER)
                );
                assert!(tile.indices.contains(&3));
                assert!(tile.indices.contains(&1));
            }
        }
    }
}
