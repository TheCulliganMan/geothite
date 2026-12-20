//! Prairie Farm Road. Long, low-contrast furrows and cut straw leave the
//! dark stalks and seed heads to the actual encounter squares.

use super::landscape::{self, Edges, Surface};
use super::{BattleTransitionTile, DAWN, DAY, GREEN, NIGHT_GREEN, PINE, Palette};

pub(super) const STRAW: [u8; 3] = [243, 211, 136];
pub(super) const MEADOW: Palette = [STRAW, [239, 206, 128], [218, 175, 91], [85, 107, 61]];
const DUST: [u8; 3] = [252, 229, 177];

pub(super) fn surface(glyph: usize, tile: &BattleTransitionTile) -> Surface {
    let [base, a, b, c] = tile.palette;
    match (glyph, [a, b, c]) {
        (0x40 | 0x41 | 0x50 | 0x51, _) if matches!(tile.palette, GREEN | NIGHT_GREEN) => {
            Surface::Orchard
        }
        (0xf7..=0xfe, [[207, 218, 116], [104, 153, 73], [51, 91, 61]]) => Surface::Orchard,
        (0xef..=0xf6, [[232, 184, 78], [185, 100, 53], [95, 54, 50]]) => Surface::Maple,
        // These small plants use the darkest ink as a rectangular backdrop.
        // The birdhouse in the gap between them still needs its dark doorway.
        (
            0xd5..=0xdc | 0xe3..=0xee,
            PINE
            | [[207, 218, 116], [104, 153, 73], [51, 91, 61]]
            | [[232, 184, 78], [185, 100, 53], [95, 54, 50]]
            | [[255, 199, 133], [205, 76, 71], [112, 43, 60]]
            | [[255, 198, 106], [177, 113, 65], [85, 54, 70]]
            | [[219, 178, 146], [152, 96, 85], [81, 57, 59]],
        ) => Surface::Wildflower,
        (0x80..=0x81, _) if base == a && c == [0; 3] => Surface::Stubble,
        (0x82, _) if base == a && c == [0; 3] => Surface::Wheat,
        (
            0x11,
            [[198, 148, 57], [165, 123, 24], [57, 57, 57]]
            | [[99, 74, 123], [66, 33, 41], [0, 0, 0]],
        ) => Surface::Soil,
        (
            0x39 | 0x23,
            [[173, 173, 173], [107, 107, 107], [57, 57, 57]]
            | [[90, 90, 156], [57, 57, 99], [0, 0, 0]],
        ) if matches!(base, DAY | DAWN | [123, 115, 198]) => Surface::Road,
        _ => Surface::Native,
    }
}

// The grain sits above two curving leaves, with the same transparent gaps
// as the packed priority art. Any different blade drawing keeps its own ink.
const GRAIN: [&[u8; 8]; 8] = [
    b"00000000",
    b"01000100",
    b"10201020",
    b"21221120",
    b"02122220",
    b"12222323",
    b"21233222",
    b"02233220",
];

fn wheat(tile: &mut BattleTransitionTile, seed: usize) {
    tile.palette = [STRAW, [255, 236, 140], [220, 149, 51], [154, 82, 39]];
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        if *ink != 0 {
            let color = GRAIN[i / 8][i % 8] - b'0';
            if color != 0 {
                *ink = if seed.is_multiple_of(4) && i == 26 {
                    1
                } else {
                    color
                };
            }
        }
    }
}

// Small groups of cut stems share a baseline, leaving most straw quiet.
const CUT: [&[u8; 8]; 4] = [b"01001000", b"02012010", b"00222020", b"00000000"];

fn field_edge(s: Surface) -> bool {
    s.tree() || matches!(s, Surface::Stubble | Surface::Wildflower | Surface::Wheat)
}

// Scallop the ends of the furrows. Adjacent sides overlap at a corner,
// leaving a wider tongue of straw than along the middle of a bed.
fn margin(edges: Edges, u: usize, v: usize, seed: usize) -> i32 {
    let profile = [2, 2, 3, 3, 4, 3, 2, 1, 1, 2, 2, 3, 3, 2, 1, 1];
    let inset = |a, b, d: usize, along: usize| {
        let near = if field_edge(a) { d } else { 8 };
        let far = if field_edge(b) { 7 - d } else { 8 };
        near.min(far) as i32 - profile[(along + seed) % 16]
    };
    let dx = inset(edges.west, edges.east, u, v);
    let dy = inset(edges.north, edges.south, v, u);
    dx.min(dy) - i32::from(dx.max(dy) <= 1)
}

pub(super) fn draw(tile: &mut BattleTransitionTile, kind: Surface, x: i32, y: i32, edges: Edges) {
    let seed = landscape::variation(x, y);
    let border = kind == Surface::Soil
        && [edges.north, edges.south, edges.east, edges.west]
            .into_iter()
            .any(field_edge);
    tile.palette = match kind {
        Surface::Wheat => return wheat(tile, seed),
        Surface::Wildflower => {
            let [_, light, dark, _] = tile.palette;
            tile.palette = [[255, 244, 190], light, dark, STRAW];
            return;
        }
        Surface::Stubble => [STRAW, [255, 232, 155], [216, 174, 91], [203, 157, 77]],
        Surface::Soil => [
            [229, 171, 105],
            [217, 152, 87],
            [198, 132, 76],
            if border { STRAW } else { [174, 110, 65] },
        ],
        Surface::Road => [DUST, [236, 207, 152], [209, 165, 108], STRAW],
        _ => return,
    };
    for (i, ink) in tile.indices.iter_mut().enumerate() {
        let (u, v) = (i % 8, i / 8);
        let n = (seed + 13 * u + 7 * v) % 47;
        *ink = match kind {
            Surface::Soil => {
                if border {
                    let depth = margin(edges, u, v, seed);
                    if depth <= 0 {
                        *ink = if depth < 0 || n < 8 { 3 } else { 0 };
                        continue;
                    }
                }
                // Raised beds run across block seams, broken by occasional
                // glints of turned earth along the crests.
                match v {
                    0 if n > 4 => 2,
                    1 if !border && n < 7 => 3,
                    1 => 2,
                    2 if n > 8 => 0,
                    3..=6 if n == 1 => 0,
                    7 if n < 11 => 2,
                    _ => 1,
                }
            }
            Surface::Stubble => {
                let shade = [0, 1, 1, 2, 2, 1, 0, 0][(seed + u + v) % 8];
                if edges.distance(u, v, Surface::tree) < shade && n > 8 {
                    2
                } else if seed.is_multiple_of(5) && (2..6).contains(&v) {
                    CUT[v - 2][u] - b'0'
                } else if (v + seed) % 8 == 2 && (u + seed / 8) % 8 < 3 && seed.is_multiple_of(3) {
                    1
                } else if n == 0 {
                    2
                } else {
                    0
                }
            }
            Surface::Road => {
                let verge = edges.distance(u, v, |s| {
                    matches!(s, Surface::Stubble | Surface::Wheat | Surface::Soil)
                });
                let lip = (seed / 7 + u / 3 + v / 4) % 3;
                if verge < lip {
                    3
                } else if verge == lip {
                    1
                } else if n == 4 && seed.is_multiple_of(3) {
                    2
                } else {
                    u8::from(*ink != 0 && !seed.is_multiple_of(4))
                }
            }
            _ => unreachable!("only field surfaces have prairie ground ink"),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, wheat};

    #[test]
    fn grain_preserves_every_gap_in_the_priority_layer() {
        for seed in 0..4 {
            let indices = std::array::from_fn(|i| ((i + seed) % 4) as u8);
            let mut tile = BattleTransitionTile {
                indices,
                palette: [[0; 3]; 4],
                priority_from_row: Some(4),
            };
            wheat(&mut tile, seed);
            assert_eq!(tile.priority_from_row, Some(4));
            assert_eq!(
                tile.indices.map(|ink| ink == 0),
                indices.map(|ink| ink == 0)
            );
        }
    }
}
