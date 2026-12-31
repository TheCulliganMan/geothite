//! Local exposed rock in the four authentic Ely overlooks, native LCD/Guide only.
//! Exact authored cells, original sheet layout, collision role, source ownership,
//! retained priority and actual native RGB all have to agree. No shared bank,
//! encounter, event, block, traversal or 3D shape is modified.
use super::{
    BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, cave_pixels,
    resolved_render_source_at, source_block_at, stone, tileset_collision_tokens,
};
use crystal_render_api::ely_shore_rim::{BANK, MAP};

const CELLS: [(i32, i32, u16); 65] = [
    (12, 5, 0x71),
    (13, 5, 0x71),
    (11, 6, 0x6a),
    (12, 6, 0xab),
    (13, 6, 0x70),
    (14, 6, 0x70),
    (15, 6, 0x6b),
    (11, 7, 0x68),
    (12, 7, 0xad),
    (13, 7, 0x6f),
    (14, 7, 0x72),
    (15, 7, 0x6d),
    (11, 8, 0x68),
    (12, 8, 0xad),
    (13, 8, 0x69),
    (11, 9, 0x6c),
    (12, 9, 0x72),
    (13, 9, 0x6d),
    (28, 9, 0x6a),
    (29, 9, 0x70),
    (30, 9, 0x70),
    (31, 9, 0xab),
    (32, 9, 0x6b),
    (28, 10, 0x68),
    (29, 10, 0xad),
    (31, 10, 0xad),
    (32, 10, 0x69),
    (28, 11, 0x68),
    (31, 11, 0x72),
    (32, 11, 0x6d),
    (28, 12, 0x6c),
    (29, 12, 0x72),
    (30, 12, 0x6d),
    (17, 19, 0x6a),
    (18, 19, 0x70),
    (19, 19, 0x70),
    (20, 19, 0x6b),
    (17, 20, 0x68),
    (19, 20, 0xab),
    (20, 20, 0x69),
    (17, 21, 0x6c),
    (18, 21, 0x6e),
    (19, 21, 0xab),
    (20, 21, 0x69),
    (18, 22, 0x6c),
    (19, 22, 0xad),
    (20, 22, 0x6d),
    (12, 27, 0x6a),
    (13, 27, 0x70),
    (14, 27, 0x70),
    (15, 27, 0x70),
    (16, 27, 0x6b),
    (12, 28, 0x68),
    (16, 28, 0x69),
    (12, 29, 0xab),
    (13, 29, 0xad),
    (14, 29, 0x6f),
    (15, 29, 0x72),
    (16, 29, 0x6d),
    (12, 30, 0x68),
    (13, 30, 0xac),
    (14, 30, 0x69),
    (12, 31, 0x6c),
    (13, 31, 0x72),
    (14, 31, 0x6d),
];
const SHORE: [[u8; 39]; 38] =
    include!("../../../../../../planning/minnesota/regions/arrowhead/ely.rs");
fn recipe(block: u16) -> Option<([u8; 16], [&'static str; 4])> {
    Some(match block {
        0x68 => (
            [
                59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60,
            ],
            ["WALL", "FLOOR", "WALL", "FLOOR"],
        ),
        0x69 => (
            [
                60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61, 60, 60, 61, 61,
            ],
            ["FLOOR", "WALL", "FLOOR", "WALL"],
        ),
        0x6a => (
            [
                60, 43, 44, 44, 43, 59, 60, 60, 59, 59, 60, 60, 59, 59, 60, 60,
            ],
            ["WALL", "UP_WALL", "WALL", "FLOOR"],
        ),
        0x6b => (
            [
                44, 44, 45, 60, 60, 60, 61, 45, 60, 60, 61, 61, 60, 60, 61, 61,
            ],
            ["UP_WALL", "WALL", "FLOOR", "WALL"],
        ),
        0x6c => (
            [
                59, 59, 60, 60, 59, 59, 60, 60, 59, 75, 76, 76, 75, 76, 76, 76,
            ],
            ["WALL", "FLOOR", "WALL", "WALL"],
        ),
        0x6d => (
            [
                60, 60, 61, 61, 60, 60, 61, 61, 76, 76, 77, 61, 76, 76, 76, 77,
            ],
            ["FLOOR", "WALL", "WALL", "WALL"],
        ),
        0x6e => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 60, 60, 76, 59, 60, 60,
            ],
            ["FLOOR", "FLOOR", "WALL", "FLOOR"],
        ),
        0x6f => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 60, 60, 61, 76,
            ],
            ["FLOOR", "FLOOR", "FLOOR", "WALL"],
        ),
        0x70 => (
            [
                44, 44, 44, 44, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
            ],
            ["UP_WALL", "UP_WALL", "FLOOR", "FLOOR"],
        ),
        0x71 => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
            ],
            ["FLOOR", "FLOOR", "FLOOR", "FLOOR"],
        ),
        0x72 => (
            [
                60, 60, 60, 60, 60, 60, 60, 60, 76, 76, 76, 76, 76, 76, 76, 76,
            ],
            ["FLOOR", "FLOOR", "WALL", "WALL"],
        ),
        0xab => (
            [
                60, 96, 96, 96, 96, 96, 96, 96, 96, 96, 96, 96, 96, 96, 60, 96,
            ],
            ["FLOOR", "FLOOR", "FLOOR", "FLOOR"],
        ),
        0xac => (
            [
                96, 60, 96, 96, 96, 96, 96, 96, 96, 96, 60, 96, 96, 96, 96, 96,
            ],
            ["FLOOR", "FLOOR", "FLOOR", "FLOOR"],
        ),
        0xad => (
            [
                96, 96, 60, 96, 96, 96, 96, 96, 60, 96, 96, 96, 96, 96, 96, 60,
            ],
            ["FLOOR", "FLOOR", "FLOOR", "FLOOR"],
        ),
        _ => return None,
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Cap,
    Face,
}
fn part(glyph: u8, role: &str) -> Option<Part> {
    if matches!(glyph, 60 | 96) && matches!(role, "FLOOR" | "UP_WALL") {
        Some(Part::Cap)
    } else if matches!(glyph, 43 | 44 | 45 | 59 | 61 | 75 | 76 | 77)
        && matches!(role, "FLOOR" | "UP_WALL" | "WALL")
    {
        Some(Part::Face)
    } else {
        None
    }
}
const CAP_INKS: [&[[u8; 3]]; 4] = [
    &[[163, 136, 112], [198, 169, 131], [220, 199, 160]],
    &[
        [137, 157, 170],
        [144, 157, 181],
        [147, 173, 198],
        [173, 184, 202],
        [183, 203, 220],
        [202, 210, 221],
        [205, 222, 230],
        [232, 246, 252],
    ],
    &[[79, 71, 120], [95, 86, 137], [105, 99, 158]],
    &[
        [67, 80, 151],
        [70, 80, 159],
        [72, 87, 170],
        [83, 92, 176],
        [88, 101, 188],
        [96, 104, 191],
        [98, 109, 197],
        [110, 120, 215],
    ],
];
const FACE_INKS: [&[[u8; 3]]; 4] = [
    &[
        [78, 64, 67],
        [136, 110, 97],
        [163, 136, 112],
        [182, 158, 128],
        [198, 169, 131],
        [220, 199, 160],
        [241, 221, 174],
    ],
    &[
        [73, 91, 108],
        [82, 104, 125],
        [126, 133, 137],
        [137, 157, 170],
        [166, 168, 165],
        [197, 205, 204],
        [205, 222, 230],
        [232, 246, 252],
    ],
    &[
        [41, 38, 80],
        [67, 59, 107],
        [79, 71, 120],
        [87, 81, 133],
        [95, 86, 137],
        [105, 99, 158],
        [114, 109, 169],
    ],
    &[
        [38, 50, 104],
        [42, 56, 116],
        [62, 69, 130],
        [67, 80, 151],
        [80, 85, 152],
        [94, 102, 180],
        [98, 109, 197],
        [110, 120, 215],
    ],
];
fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b) ^ seed;
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

fn color(old: [u8; 3], part: Part, phase: usize, x: i32, y: i32) -> [u8; 3] {
    let snow = phase % 2 == 1;
    match part {
        Part::Cap if CAP_INKS[phase].contains(&old) => {
            // Reuse the reviewed angular grain mathematically, not its map
            // ownership or palette override. Blend only these local native inks.
            let v = stone::pixel(
                stone::Stone::Shield,
                stone::Shape::Flat,
                snow,
                [198, 169, 131],
                "day",
                x + 617,
                y + 191,
            );
            let adjustment = if snow { [-3, -5, -4] } else { [3, 0, -4] };
            let mut target: [u8; 3] =
                std::array::from_fn(|i| (i32::from(v[i]) + adjustment[i]).clamp(0, 255) as u8);
            if phase >= 2 {
                target =
                    std::array::from_fn(|i| (u16::from(target[i]) * [47, 50, 86][i] / 100) as u8);
            }
            let mut strength = if snow { 12 } else { 13 };
            if matches!((x.div_euclid(32), y.div_euclid(32)), (12, 5) | (13, 5)) {
                strength = strength.min(2 + y.rem_euclid(32) / 2);
            }
            std::array::from_fn(|i| {
                ((i32::from(old[i]) * (16 - strength) + i32::from(target[i]) * strength + 8) / 16)
                    as u8
            })
        }
        Part::Face if FACE_INKS[phase].contains(&old) => {
            // Retain native high/low relief instead of inventing a walkable lip.
            let h = hash(
                (x + y.div_euclid(5)).div_euclid(11),
                (y + x.div_euclid(7)).div_euclid(9),
                0x77c6aacc,
            );
            let grain = hash(x, y, 0x2c3633dd) % 100;
            let shift = ((h >> 8) % 15) as i32 - 7
                + if grain < 7 {
                    8
                } else if grain > 93 {
                    -7
                } else {
                    0
                };
            let delta = if snow {
                [shift - 3, shift + 1, shift + 4]
            } else {
                [shift - 3, shift, shift + 3]
            };
            std::array::from_fn(|i| (i32::from(old[i]) + delta[i]).clamp(0, 255) as u8)
        }
        _ => old,
    }
}

pub(in crate::bevy_shell::place_pixels) fn paint(
    sources: &[ResolvedRenderSource<'_>],
    source: &ResolvedRenderSource<'_>,
    layout: &[u8],
    col: i32,
    row: i32,
    west: i32,
    north: i32,
    data: &mut [u8],
    tiles: &mut [BattleTransitionTile],
    snow: bool,
) {
    if source.map.map_name != MAP
        || source.tileset.tileset_id != BANK
        || (source.map.attributes.width, source.map.attributes.height) != (39, 38)
        || source.map.blocks.len() != 39 * 38
    {
        return;
    }
    // Only the four authenticated native period palettes are repainted;
    // an unreviewed morning/custom palette falls through to original art.
    let phase = match source.art_key.time_of_day.as_str() {
        "day" => 0,
        "nite" | "night" => 2,
        _ => return,
    } + usize::from(snow);
    // Iterate just the bounded authored parcels, then actual viewport glyphs.
    for &(bx, by, block) in &CELLS {
        if SHORE[by as usize][bx as usize] as u16 != block
            || source.map.blocks[(by * 39 + bx) as usize] != block
        {
            continue;
        }
        let Some((glyphs, roles)) = recipe(block) else {
            continue;
        };
        if layout.get(block as usize * 16..block as usize * 16 + 16) != Some(glyphs.as_slice()) {
            continue;
        }
        if !tileset_collision_tokens(source.tileset, block)
            .is_some_and(|r| r.iter().map(String::as_str).eq(roles))
        {
            continue;
        }
        for v in 0..4 {
            for u in 0..4 {
                let x = bx * 4 + u;
                let y = by * 4 + v;
                let sx = col + x;
                let sy = row + y;
                if !(0..COLUMNS as i32).contains(&sx) || !(0..ROWS as i32).contains(&sy) {
                    continue;
                }
                let (owner, _, _) = resolved_render_source_at(sources, west + sx, north + sy);
                if !std::ptr::eq(owner, source) || source_block_at(source, x, y) != block {
                    continue;
                }
                let Some(part) = part(
                    glyphs[(v * 4 + u) as usize],
                    roles[(v / 2 * 2 + u / 2) as usize],
                ) else {
                    continue;
                };
                let slot = sy as usize * COLUMNS + sx as usize;
                let Some(tile) = tiles.get_mut(slot) else {
                    continue;
                };
                if tile.priority_from_row.is_some() || tile.palette == [[0; 3]; 4] {
                    continue;
                }
                let mut colors = [[0; 3]; 64];
                let mut changed = false;
                for dy in 0..8 {
                    let start = ((sy as usize * 8 + dy) * COLUMNS * 8 + sx as usize * 8) * 4;
                    let Some(pixels) = data.get_mut(start..start + 32) else {
                        continue;
                    };
                    for (dx, pixel) in pixels.chunks_exact_mut(4).enumerate() {
                        let old = [pixel[0], pixel[1], pixel[2]];
                        let new = if pixel[3] == 255 {
                            color(old, part, phase, x * 8 + dx as i32, y * 8 + dy as i32)
                        } else {
                            old
                        };
                        changed |= old != new;
                        pixel[..3].copy_from_slice(&new);
                        colors[dy * 8 + dx] = new;
                    }
                }
                if changed {
                    cave_pixels::reduce(&colors, tile);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fold(h: u64, b: u8) -> u64 {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    }
    #[test]
    fn ely_overlook_exact_cells_ink_and_four_phase_fingerprints() {
        let mut cap = Vec::new();
        let mut face = Vec::new();
        for &(bx, by, b) in &CELLS {
            assert_eq!(u16::from(SHORE[by as usize][bx as usize]), b);
            let (glyphs, roles) = recipe(b).unwrap();
            for v in 0..4 {
                for u in 0..4 {
                    let Some(part) = part(
                        glyphs[(v * 4 + u) as usize],
                        roles[(v / 2 * 2 + u / 2) as usize],
                    ) else {
                        continue;
                    };
                    let vec = match part {
                        Part::Cap => &mut cap,
                        Part::Face => &mut face,
                    };
                    for dy in 0..8 {
                        for dx in 0..8 {
                            vec.push((by * 32 + v * 8 + dy, bx * 32 + u * 8 + dx));
                        }
                    }
                }
            }
        }
        cap.sort_unstable();
        face.sort_unstable();
        assert_eq!((cap.len(), face.len()), (616 * 64, 416 * 64));
        assert!(cap.windows(2).all(|p| p[0] != p[1]) && face.windows(2).all(|p| p[0] != p[1]));
        assert_eq!(part(88, "BUOY"), None);
        assert_eq!(part(60, "WALL"), None);
        assert_eq!(part(96, "WATER"), None);
        let base_caps = [
            [198, 169, 131],
            [205, 222, 230],
            [95, 86, 137],
            [98, 109, 197],
        ];
        let base_faces = [
            [136, 110, 97],
            [126, 133, 137],
            [67, 59, 107],
            [62, 69, 130],
        ];
        let expected = [
            (0x87eb11ee310f3a08, 0x76b63c5e6acdf687),
            (0x82e254d2aaaeac04, 0xe8003d9f966ac903),
            (0x46e3f133ca11dabb, 0x440e7586b3c6ccc3),
            (0xd22bd2f6f5db8a91, 0x270c5cdbcb5d3427),
        ];
        for phase in 0..4 {
            let c = cap
                .iter()
                .flat_map(|&(y, x)| color(base_caps[phase], Part::Cap, phase, x, y))
                .fold(0xcbf29ce484222325, fold);
            let f = face
                .iter()
                .flat_map(|&(y, x)| color(base_faces[phase], Part::Face, phase, x, y))
                .fold(0xcbf29ce484222325, fold);
            assert_eq!((c, f), expected[phase]);
            for p in [Part::Cap, Part::Face] {
                let untouched = [12, 255, 7];
                assert_eq!(color(untouched, p, phase, 400, 200), untouched);
            }
        }
    }
}
