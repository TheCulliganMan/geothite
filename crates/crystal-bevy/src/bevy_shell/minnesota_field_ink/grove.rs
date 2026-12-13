//! Draw whole short trees at exposed edges. Inside a grove their crowns
//! overlap, with one continuous palette across the source block seams.

use super::BattleTransitionTile;
use super::landscape;

type Tree = [&'static [u8; 16]; 16];

const OAK: Tree = [
    b"......3333......",
    b"....33111133....",
    b"...3111111123...",
    b"..311111211123..",
    b".31112111222223.",
    b".31121112212223.",
    b"3111111222222233",
    b"3112112222112223",
    b"3122222111122223",
    b".32112221222233.",
    b".32222222223323.",
    b"..333223333233..",
    b"....33322333....",
    b".....33223......",
    b"......3233......",
    b".......33.......",
];

const MAPLE: Tree = [
    b".......33.......",
    b"....3331133.....",
    b"...3111111133...",
    b"...31112111123..",
    b"..311111112223..",
    b".31111221121223.",
    b".31122212222223.",
    b"3111211112222223",
    b"3111111222122223",
    b".32221222212223.",
    b".31222222222323.",
    b"..322233322233..",
    b"...333223333....",
    b"......3223......",
    b"......3323......",
    b".......33.......",
];

const SPRUCE: Tree = [
    b".......33.......",
    b"......3003......",
    b"......3013......",
    b".....300013.....",
    b"....30011123....",
    b"...3011222233...",
    b"....33200333....",
    b"...3000001123...",
    b"..300111112223..",
    b".30112222222233.",
    b"..33220001133...",
    b".3000000111123..",
    b"300011111122223.",
    b"3111222222222233",
    b".33333322333333.",
    b"......3333......",
];

const FIR: Tree = [
    b"................",
    b"......33........",
    b".....3003.......",
    b"....300013......",
    b"....3011123.....",
    b"...301122223....",
    b"..300000113.....",
    b".30001111223....",
    b"..11112222223...",
    b"...232200113....",
    b"..30000001123...",
    b".3000011111223..",
    b"300111221122223.",
    b"311222222222233.",
    b".333333223333...",
    b"......3333......",
];

// The ink set is shared across the entire grove. Gold belongs to an
// individual crown, even when part of it overlaps the next source block.
fn stamp(
    tile: &mut BattleTransitionTile,
    origin: [i32; 2],
    tree: &Tree,
    size: i32,
    seed: usize,
    inks: [u8; 4],
) {
    let [left, top] = origin;
    if left >= 8 || top >= 8 || left + size <= 0 || top + size <= 0 {
        return;
    }
    for y in top.max(0)..(top + size).min(8) {
        let row = tree[((y - top) * 16 / size) as usize];
        for x in left.max(0)..(left + size).min(8) {
            let u = ((x - left) * 16 / size) as usize;
            let pixel = row[if seed & 8 == 0 { u } else { 15 - u }];
            if pixel != b'.' {
                tile.indices[(y * 8 + x) as usize] = inks[(pixel - b'0') as usize];
            }
        }
    }
}

pub(super) fn headbutt(tile: &mut BattleTransitionTile, x: i32, y: i32) {
    // A round, isolated crown and exposed trunk distinguish an interactive tree.
    tile.palette = [
        [236, 247, 254],
        [180, 220, 223],
        [77, 144, 140],
        [46, 74, 84],
    ];
    tile.indices.fill(0);
    stamp(
        tile,
        [-(x & 1) * 8, -(y & 1) * 8],
        &OAK,
        16,
        0,
        [0, 1, 2, 3],
    );
}

// Group trees around offset centres a few squares apart. The original
// sheet alternates colours by column, even through the middle of a crown.
fn cluster(x: i32, y: i32) -> bool {
    let seed = landscape::variation(x.div_euclid(8), y.div_euclid(7));
    let dx = x.rem_euclid(8) - 2 - (seed % 4) as i32;
    let dy = y.rem_euclid(7) - 2 - ((seed >> 4) % 3) as i32;
    dx * dx + dy * dy <= 5
}

// An anchor may grow up and to the left only into other tree squares.
// This lets rows overlap while every tree on the perimeter stays whole.
pub(super) fn draw(
    tile: &mut BattleTransitionTile,
    snowy: bool,
    x: i32,
    y: i32,
    tree_at: impl Fn(i32, i32) -> bool,
) {
    tile.palette = if snowy {
        [
            [236, 247, 254],
            [164, 207, 221],
            [66, 123, 132],
            [39, 75, 94],
        ]
    } else {
        [[246, 197, 99], [173, 194, 90], [97, 146, 71], [46, 87, 59]]
    };
    let (gx, gy) = (x.div_euclid(2), y.div_euclid(2));
    let (left, top) = ((x & 1) * 8, (y & 1) * 8);
    // Exposed corners open directly onto snow or straw. Keep the deep
    // shade under the smaller trees that fill a four-way junction.
    let (cx, cy) = (gx + (x & 1), gy + (y & 1));
    let interior = [(0, 0), (-1, 0), (0, -1), (-1, -1)]
        .iter()
        .all(|(dx, dy)| tree_at(cx + dx, cy + dy));
    tile.indices.fill(if interior { 2 } else { 0 });
    if snowy && !interior && !tree_at(gx, gy + 1) {
        for (i, ink) in tile.indices.iter_mut().enumerate() {
            let u = left + i as i32 % 8;
            let v = top + i as i32 / 8;
            if v >= 13 && (2 * u - 15).abs() <= 12 - (v - 14).abs() * 3 {
                *ink = 1;
            }
        }
    }
    if interior {
        let seed = landscape::variation(cx, cy);
        let size = 13 + (seed % 4) as i32;
        stamp(
            tile,
            [(cx - gx) * 16 - left - 8, (cy - gy) * 16 - top - 8],
            if snowy { &FIR } else { &OAK },
            size,
            seed,
            [1, 2, 2, 3],
        );
    }
    for row in gy..=gy + 1 {
        for col in gx..=gx + 1 {
            if !tree_at(col, row) {
                continue;
            }
            let seed = landscape::variation(col, row);
            let north = tree_at(col, row - 1);
            let west = tree_at(col - 1, row);
            let east = tree_at(col + 1, row);
            let south = tree_at(col, row + 1);
            let corner = tree_at(col - 1, row - 1);
            let shift = if west && (!north || corner) {
                let stagger = if row & 1 == 0 || !east { 0 } else { 5 };
                stagger + (seed % 5) as i32
            } else {
                0
            };
            let rise = if north { ((seed >> 4) % 8) as i32 } else { 0 };
            let size = 16 + shift.min(rise);
            let dx = if east { shift } else { size - 16 };
            let dy = if south { rise } else { size - 16 };
            let origin = [(col - gx) * 16 - left - dx, (row - gy) * 16 - top - dy];
            let (tree, inks) = if snowy {
                (
                    if seed & 2 == 0 { &SPRUCE } else { &FIR },
                    [u8::from(cluster(col, row)), 1, 2, 3],
                )
            } else {
                let gold = cluster(col, row);
                (
                    if seed & 2 == 0 { &OAK } else { &MAPLE },
                    [0, u8::from(!gold), 2, 3],
                )
            };
            stamp(tile, origin, tree, size, seed, inks);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, cluster, draw};

    #[test]
    fn an_isolated_tree_has_one_complete_crown_and_trunk() {
        for snowy in [false, true] {
            for col in 0..8 {
                let mut square = [[0; 16]; 16];
                for y in 0..2 {
                    for x in 0..2 {
                        let mut tile = BattleTransitionTile {
                            indices: [0; 64],
                            palette: [[0; 3]; 4],
                            priority_from_row: None,
                        };
                        draw(&mut tile, snowy, col * 2 + x, y, |u, v| (u, v) == (col, 0));
                        for (i, ink) in tile.indices.iter().enumerate() {
                            square[y as usize * 8 + i / 8][x as usize * 8 + i % 8] = *ink;
                        }
                    }
                }
                assert_eq!(square[0][0], 0);
                assert_eq!(square[0][15], 0);
                assert!(square[..2].iter().any(|row| row[5..11].contains(&3)));
                assert_eq!(square[15][7..=8], [3, 3]);
                assert_eq!(square[15][0], 0);
                assert_eq!(square[15][15], 0);
            }
        }
    }

    #[test]
    fn accent_colours_form_groups_in_both_directions() {
        for y in 0..32 {
            for x in 0..64 {
                if cluster(x, y) {
                    assert!(cluster(x - 1, y) || cluster(x + 1, y));
                    assert!(cluster(x, y - 1) || cluster(x, y + 1));
                }
            }
        }
    }
}
