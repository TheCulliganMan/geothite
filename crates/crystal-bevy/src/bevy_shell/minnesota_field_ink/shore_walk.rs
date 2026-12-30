//! Classic steelspan crossings. A single course has eight boards with
//! staggered cuts. The two halves of the long crossing share a central post.

use crystal_render_api::shore_walk::Course;

use super::landscape::Light;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

struct Row {
    start: [i32; 2],
    course: Course,
}

pub(super) struct Walks {
    rows: Vec<Row>,
    iron: Palette,
    oak: [Palette; 2],
}

impl Walks {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let map = source.map;
        let bank = source.tileset.tileset_id.as_str();
        if bank != "mn_north_shore" || !map.map_name.starts_with("MnR11") {
            return None;
        }
        let width = usize::from(map.attributes.width);
        if width < 3 {
            return None;
        }
        let mut rows = Vec::new();
        for (i, &block) in map.blocks.iter().enumerate() {
            if !matches!(block, 0x85 | 0x48) || i % width + 3 > width {
                continue;
            }
            let x = (i % width * 4) as i32;
            let y = (i / width * 4) as i32;
            let cells = map.blocks.get(i..i + 3)?;
            let at = |u: usize, v: usize| {
                let block = cells[u / 4];
                let glyph = *layout.get(usize::from(block) * 16 + v * 4 + u % 4)?;
                Course::at(&map.map_name, bank, x + u as i32, y + v as i32, block, glyph.into())
            };
            let Some((course, 0)) = at(0, 0) else {
                continue;
            };
            // Leave an edited opening or a partial crossing to its own art.
            if (0..4).all(|v| (0..12).all(|u| at(u, v) == Some((course, u)))) {
                rows.push(Row { start: [x, y], course });
            }
        }
        if rows.is_empty() {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let (iron, oak) = if snow {
            (
                [[248, 251, 255], [145, 201, 211], [55, 114, 122], [34, 53, 72]],
                [
                    [[242, 247, 255], [195, 191, 184], [158, 137, 133], [84, 70, 77]],
                    [[226, 244, 250], [189, 182, 181], [141, 120, 121], [78, 69, 81]],
                ],
            )
        } else {
            (
                [[255, 208, 111], [92, 180, 149], [32, 107, 99], [31, 48, 60]],
                [
                    [[255, 221, 159], [223, 170, 113], [178, 119, 77], [97, 63, 53]],
                    [[250, 210, 144], [217, 157, 96], [161, 103, 71], [91, 59, 54]],
                ],
            )
        };
        Some(Self { rows, iron: light.illuminate(iron), oak: oak.map(|p| light.illuminate(p)) })
    }

    pub(super) fn draw(&self, [x, y]: [i32; 2], frame: &mut BattleTransitionTile) -> bool {
        for &Row { start: [left, top], course } in &self.rows {
            let (u, v) = (x - left, y - top);
            if !(0..12).contains(&u) || !(0..4).contains(&v) {
                continue;
            }
            let front = course == Course::Overlook && v >= 2;
            let side = matches!(u, 0 | 11);
            let dark = (left + top) / 4 % 2 == 0;
            frame.palette = if front || side { self.iron } else { self.oak[usize::from(dark)] };
            frame.indices = std::array::from_fn(|i| {
                let px = u * 8 + (i % 8) as i32;
                let py = v * 8 + (i / 8) as i32;
                if front {
                    balustrade(px, py - 16)
                } else if side {
                    side_rail(px.min(95 - px), py, course)
                } else {
                    plank(px, py, dark)
                }
            });
            return true;
        }
        false
    }
}

fn plank(x: i32, y: i32, dark: bool) -> u8 {
    let inset = x.min(95 - x);
    let board = y / 4;
    let joint = if (board % 3 == 1) ^ dark { 65 } else { 30 };
    let cut = (x - joint).abs();
    match (inset, y % 4) {
        (8 | 14, _) | (11, 2) => 3,
        (_, 2) if cut == 2 => 3,
        (13, _) => 0,
        (_, 3) => 2,
        _ if cut == 0 => 2,
        (_, 0) if (x + board * 11) % 23 < 10 => 0,
        (_, 1) if (x + board * 13) % 29 < 3 => 2,
        _ => 1,
    }
}

const PYLON: [&[u8; 8]; 8] = [
    b"33300333",
    b"31100123",
    b"31111223",
    b"32222223",
    b"33333333",
    b"31200223",
    b"31222223",
    b"33333333",
];

fn side_rail(x: i32, y: i32, course: Course) -> u8 {
    let offset = match course {
        Course::South => y + 32,
        _ => y,
    };
    let cap = match offset {
        0..=7 => Some(offset),
        24..=31 if course == Course::Crossing => Some(y - 24),
        28..=35 if matches!(course, Course::North | Course::South) => Some(offset - 28),
        56..=63 => Some(offset - 56),
        _ => None,
    };
    if let Some(row) = cap {
        return PYLON[row as usize][x as usize] - b'0';
    }
    match x {
        0 | 3 | 7 => 3,
        1 | 4 => 1,
        5 => 0,
        2 if y % 8 == 3 => 0,
        _ => 2,
    }
}

fn balustrade(x: i32, y: i32) -> u8 {
    // The side posts turn onto the apron, flanking three equal trusses.
    let u = (x - 2).rem_euclid(28);
    if u < 8 {
        return match y {
            0..=7 => PYLON[y as usize][u as usize] - b'0',
            8..=12 => [3, 1, 2, 2, 2, 2, 2, 3][u as usize],
            13 => [3, 0, 0, 0, 0, 0, 0, 3][u as usize],
            _ => 3,
        };
    }
    let middle = (u - 17).abs().min((u - 18).abs());
    match y {
        0 | 4 | 12 | 15 => 3,
        1 => 0,
        2 | 13 => 1,
        3 | 14 => 2,
        8..=9 if middle <= 1 => 0,
        _ if middle + (y - 8).abs() == 4 => 1,
        _ if matches!(middle, 5 | 8) => 2,
        _ => 3,
    }
}
