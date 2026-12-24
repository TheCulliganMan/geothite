//! Sandstone walks on the hillside and a slate course by the docks.
//! Keep the stairs, rail crossing, beach and planted verges exposed.
use super::{
    BattleTransitionTile, COLUMNS, ROWS, ResolvedRenderSource, open_surface, paint_tile, pigment,
};

const FLAGS: [&str; 8] = [
    "11111111111111111111111111111111",
    "13333223333213333333322233333333",
    "12222222222212222222222222222222",
    "12222222222212222222222222222222",
    "12232222222212222222222222222232",
    "12222222222212222222232222222222",
    "12222222222212222222222222222222",
    "12222222122212222222222222222222",
];

const LIP: [&str; 8] = [
    "22222222222212222222222222222222",
    "22222222222212222222222222222222",
    "22222222222212222222222222222222",
    "11111111111111111111111111111111",
    "33333331333333333333333133333333",
    "22222221222222222222222122222222",
    "11111110111111111111111011111111",
    "................................",
];

fn district(x: i32, y: i32) -> Option<usize> {
    match (x, y) {
        (6..=55 | 70..=94 | 98..=122, 10..=13)
        | (14..=29, 24..=25)
        | (28..=29, 20..=23)
        | (96..=99, 24..=27)
        | (100..=107, 26..=27)
        | (74..=77, 32..=41)
        | (64..=83, 40..=43)
        | (108..=115, 36..=39) => Some(0),
        (0..=25, 44..=45)
        | (18..=25, 56..=59)
        | (38..=57, 54..=55)
        | (44..=45, 52..=53)
        | (100..=113, 58..=59)
        | (86..=103, 78..=79) => Some(1),
        _ => None,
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
    if !map
        .events
        .warps
        .iter()
        .any(|w| w.target_map == "MN_DULUTH_WEAVER_HOME")
    {
        return;
    }
    let palette = [
        [
            [156, 114, 97],
            [203, 159, 127],
            [227, 190, 158],
            [252, 225, 196],
        ],
        [
            [102, 101, 120],
            [148, 151, 161],
            [182, 183, 183],
            [227, 217, 203],
        ],
    ]
    .map(|p| p.map(|c| pigment(c, &source.art_key.time_of_day)));
    let paved = |u: i32, v: i32| {
        let index = (v / 4) * i32::from(map.attributes.width) + u / 4;
        if map.blocks.get(index as usize) == Some(&1) {
            district(u / 2, v / 2)
        } else {
            None
        }
    };
    for sy in row.max(0)..(row + source.height).min(ROWS as i32) {
        for sx in col.max(0)..(col + source.width).min(COLUMNS as i32) {
            let (u, v) = (sx - col, sy - row);
            let Some(stone) = paved(u, v) else {
                continue;
            };
            if !open_surface(source, u, v) {
                continue;
            }
            let slot = sy as usize * COLUMNS + sx as usize;
            let rows = if paved(u, v + 1).is_none() {
                &LIP
            } else {
                &FLAGS
            };
            // Offset successive courses through the intersections.
            let offset = ((u + v % 2 * 2) % 4) as usize * 8;
            paint_tile(data, slot, &mut tiles[slot], rows, offset, &palette[stone]);
        }
    }
}
