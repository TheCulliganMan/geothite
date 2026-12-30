//! The compass, ironwork and two casting gaps beside the Duluth glassworks.

use crystal_core::northstar::harbor_props::{LAKEWALK, lakewalk_glyph};

use super::landscape::Light;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

pub(super) struct Overlook {
    paving: Palette,
    compass: Palette,
    guard: Palette,
    ring: Palette,
}

impl Overlook {
    pub(super) fn new(
        source: &ResolvedRenderSource<'_>,
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let map = source.map;
        if map.map_name != "MnDuluth" || source.tileset.tileset_id != "mn_duluth_expanded" {
            return None;
        }
        let [west, north, width, depth] = LAKEWALK;
        for y in north..north + depth {
            for x in west..west + width {
                let index = y / 4 * i32::from(map.attributes.width) + x / 4;
                let block = *map.blocks.get(index as usize)?;
                let (col, row) = ((x % 4) as usize, (y % 4) as usize);
                let glyph = *layout.get(usize::from(block) * 16 + 4 * row + col)?;
                if !lakewalk_glyph(x, y, block, col, row, glyph.into()) {
                    return None;
                }
            }
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let stone = if snow { [206, 225, 235] } else { [185, 202, 205] };
        let mut guard = light.illuminate([
            [255, 219, 132], [99, 171, 166], [44, 94, 110], [26, 47, 65],
        ]);
        if snow {
            guard[1] = light.illuminate([[217, 235, 249]; 4])[0];
        }
        if matches!(light, Light::Night) {
            guard[0] = [255, 218, 127];
        }
        Some(Self {
            paving: light.illuminate([[230, 234, 220], stone, [143, 164, 180], [77, 97, 114]]),
            compass: light.illuminate([[255, 221, 137], stone, [62, 127, 136], [35, 62, 84]]),
            guard,
            ring: light.illuminate([[255, 237, 191], [233, 83, 44], [150, 48, 43], [29, 45, 62]]),
        })
    }

    pub(super) fn draw(&self, [x, y]: [i32; 2], tile: &mut BattleTransitionTile) -> bool {
        let [west, north, width, depth] = LAKEWALK;
        let (u, v) = (x - west, y - north);
        if !(0..width).contains(&u) || !(0..depth).contains(&v) {
            return false;
        }
        tile.palette = match (u, v) {
            (10..=11, 0..=1) => self.ring,
            (_, 0..=1 | 10..=11) | (14..=15, 4..=7) => self.guard,
            (2..=5, 4..=7) => self.compass,
            _ => self.paving,
        };
        tile.indices = std::array::from_fn(|i| {
            let px = u * 8 + (i % 8) as i32;
            let py = v * 8 + (i / 8) as i32;
            match (px, py) {
                (80..=95, 0..=15) => lifering(px - 88, py - 8),
                (_, 0..=15 | 80..=95) => rail(px, py % 16, 128),
                (112..=127, 32..=63) => rail(py - 32, 127 - px, 32),
                (16..=47, 32..=63) => compass(px - 32, py - 48),
                _ => granite(px, py),
            }
        });
        true
    }
}

fn lifering(x: i32, y: i32) -> u8 {
    match x * x + y * y {
        0..=10 => 3,
        11..=31 if x.abs().min(y.abs()) <= 1 => 0,
        11..=27 => 1,
        28..=36 => 2,
        _ if matches!(y, -6 | 4) => 0,
        _ => 3,
    }
}

fn rail(x: i32, y: i32, width: i32) -> u8 {
    let post = (x % 24 - 4).abs();
    if post < 4 {
        return match (post, y) {
            (0..=2, 1 | 6 | 12) | (0, 8) => 0,
            (0..=1, 3..=4) if width == 128 && x >= 120 => 0,
            (0..=2, 2..=4 | 13) => 2,
            (1, 7..=11) => 1,
            _ => 3,
        };
    }
    match y {
        0 | 3 | 11 | 14 => 3,
        1 | 12 => 0,
        2 | 13 => 2,
        4..=10 if x % 4 == 0 => 3,
        4..=10 if x % 4 == 1 => 2,
        _ => 1,
    }
}

fn compass(x: i32, y: i32) -> u8 {
    let a = x.abs().max(y.abs());
    let b = x.abs().min(y.abs());
    match x * x + y * y {
        0..=2 => 0,
        3..=151 if a + 4 * b <= 12 || 2 * a - b <= 6 => {
            if (x.abs() > y.abs()) ^ (x < 0) ^ (y < 0) { 0 } else { 3 }
        }
        3..=151 => 1,
        152..=167 | 206..=235 => 3,
        168..=205 if a % 4 == 1 || b % 4 == 1 => 0,
        168..=205 => 2,
        _ => 1,
    }
}

fn granite(x: i32, y: i32) -> u8 {
    let edge = y.min(95 - y);
    let joint = (x + 11 * ((y - 4) / 11)) % 22;
    match edge {
        16..=17 => 2,
        18 => 3,
        19 => 0,
        20..=22 if (x % 10 - 5).abs() + (edge - 21).abs() < 2 => 3,
        _ if x == 124 || joint == 0 || y % 11 == 4 => 2,
        _ if y % 11 == 5 || x == 125 => 0,
        _ if (x * 43 + y * 11) % 131 == 0 => 2,
        _ if (x * 23 + y * 71) % 127 == 1 => 0,
        _ => 1,
    }
}
