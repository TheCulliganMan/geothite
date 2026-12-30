//! The dry river crossings use the same source spans as the modeled bridges.
//! Their outer movement rows are solid. The rails never intrude on the walk.

use crystal_core::northstar::trestles::{self, Span};

use super::landscape::Light;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

pub(super) struct Art<'a> {
    span: Option<Span>,
    map: &'a str,
    cedar: Palette,
    bank: &'a str,
    rail: Palette,
    grain: [Palette; 3],
    snow: bool,
}

impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let map = source.map;
        let bank = source.tileset.tileset_id.as_str();
        let span = Span::on(&map.map_name, bank);
        if let Some(bridge) = span {
            let [left, top] = bridge.corner;
            let width = i32::from(map.attributes.width);
            // Keep any edited openings onto the water and any missing bays.
            for y in top..top + bridge.depth {
                for x in left..left + bridge.sections * 4 {
                    let block = *map.blocks.get((y / 4 * width + x / 4) as usize)?;
                    let index = usize::from(block) * 16 + (y % 4 * 4 + x % 4) as usize;
                    if !bridge.matches(x, y, block, u16::from(*layout.get(index)?)) {
                        return None;
                    }
                }
            }
        } else if !matches!(
            (map.map_name.as_str(), bank),
            ("MnR06C00R00", "mn_outdoor_headwaters_stairs")
                | ("MnR02C00R00", "mn_prairie_kanto")
        ) {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let mut rail = match map.map_name.as_str() {
            "MnR06C00R01" => [[255, 211, 137], [130, 177, 128], [56, 103, 76], [32, 55, 55]],
            "MnR07C00R00" | "MnR07C00R01" => {
                [[255, 225, 154], [213, 156, 88], [147, 80, 53], [77, 45, 47]]
            }
            "MnR09C00R00" => [[255, 205, 107], [228, 113, 65], [160, 58, 47], [71, 38, 45]],
            "MnR14C00R00" => [[255, 213, 116], [134, 186, 151], [48, 111, 91], [34, 62, 60]],
            "MnR20C00R00" => [[255, 226, 159], [227, 177, 111], [148, 92, 65], [47, 69, 63]],
            _ => [[255, 212, 122], [109, 177, 182], [53, 101, 126], [30, 49, 70]],
        };
        if snow {
            rail[0] = [240, 249, 255];
            rail[1] = [175, 206, 223];
        }
        let mut grain = [
            [[252, 217, 159], [220, 170, 113], [177, 118, 77], [107, 68, 60]],
            [[252, 216, 150], [214, 155, 97], [165, 104, 68], [105, 65, 53]],
            [[255, 222, 161], [230, 180, 128], [192, 132, 84], [119, 76, 64]],
        ];
        if snow {
            for colors in &mut grain {
                colors[0] = [230, 243, 248];
                colors[1] = [172, 185, 191];
                colors[2] = [142, 141, 145];
                colors[3] = [89, 85, 102];
            }
        }
        let cedar = if snow {
            [[233, 246, 249], [174, 207, 222], [139, 104, 90], [71, 59, 70]]
        } else {
            [[255, 242, 207], [231, 178, 105], [162, 102, 65], [85, 55, 53]]
        };
        Some(Self {
            span,
            map: &map.map_name,
            cedar: light.illuminate(cedar),
            bank,
            rail: light.illuminate(rail),
            grain: grain.map(|colors| light.illuminate(colors)),
            snow,
        })
    }

    /// The downstream beam casts a broken reflection into the moving water.
    pub(super) fn channel(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
        water: Palette,
    ) -> Option<super::lake::WaterMask> {
        if !trestles::channel(self.map, self.bank, [x, y], block, glyph) {
            return None;
        }
        if y % 4 == 1 {
            tile.palette = water;
            tile.indices.fill(2);
            return Some(super::lake::WaterMask::OPEN);
        }
        tile.palette = self.grain[0];
        let mut wet = 0_u64;
        for (i, pixel) in tile.indices.iter_mut().enumerate() {
            let u = (x * 8 + (i % 8) as i32) % 32;
            let v = i / 8;
            *pixel = match (u, v) {
                (13..=18, 0..=3) => 3,
                (15..=16, 4) | (_, 1) => 2,
                (_, 0 | 2) => 3,
                _ => {
                    wet |= 1 << i;
                    2
                }
            };
        }
        Some(super::lake::WaterMask::shoreline(wet, water))
    }

    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        if block == 0x44
            && trestles::pine_rail(self.map, self.bank, [x, y], block, glyph.into()).is_some()
        {
            let col = x.rem_euclid(2) as usize * 8;
            let row = y.rem_euclid(2) as usize * 8;
            tile.palette = self.cedar;
            tile.indices = std::array::from_fn(|i| CEDAR[row + i / 8][col + i % 8] - b'0');
            return true;
        }
        let Some(span) = self.span else {
            return false;
        };
        if matches!(glyph, 0x4a | 0x59 | 0x5a)
            && trestles::return_rail(span.map, self.bank, x, y, block, glyph.into())
        {
            if span.map == "MnR20C01R00" {
                // The last bay terminates at the bridge's own newel.
                tile.palette = self.rail;
                tile.indices = std::array::from_fn(|i| {
                    let u = (x - 40) * 8 + (i % 8) as i32;
                    let v = (y - 68) * 8 + (i / 8) as i32;
                    guard(u, v, (3 + span.sections) * 32, span.map)
                });
                return true;
            }
            tile.palette = self.rail;
            tile.indices = std::array::from_fn(|i| {
                let along = y * 8 + (i / 8) as i32;
                let across = (i % 8) as i32;
                if along % 16 < 7 {
                    post(across, along % 16)
                } else {
                    [0, 3, 1, 2, 2, 3, 0, 0][i % 8]
                }
            });
            return true;
        }
        if !span.matches(x, y, block, glyph.into()) {
            return false;
        }
        let u = x - span.corner[0];
        let v = y - span.corner[1];
        let width = span.sections * 32;
        let height = span.depth * 8;
        let rail = v < 2 || v >= span.depth - 2;
        tile.palette = if rail {
            self.rail
        } else {
            self.grain[((u * 13 + u / 3) % 3) as usize]
        };
        tile.indices = std::array::from_fn(|i| {
            let px = u * 8 + (i % 8) as i32;
            let py = v * 8 + (i / 8) as i32;
            if rail {
                guard(px, py % 16, width, span.map)
            } else {
                board(px, py - 16, width, height - 32, self.snow)
            }
        });
        true
    }
}

// The top and side of one split cedar post, a pair of spiked rails and
// the shadow on the gravel. Each post stays within its single blocked step.
const CEDAR: [&[u8; 16]; 16] = [
    b"0000031232300000",
    b"0000031232300000",
    b"0000333333330000",
    b"0003100000113000",
    b"0003101211113000",
    b"0003111121223000",
    b"0000333333332000",
    b"0000311223232000",
    b"0000313022232000",
    b"0000312221232000",
    b"0000311222232000",
    b"0000312122232000",
    b"0000331232332000",
    b"0000031232320000",
    b"0000031232300000",
    b"0000031232300000",
];

// Capped posts use the same brass collar on both sides of a corner.
fn post(x: i32, y: i32) -> u8 {
    match (x, y) {
        (0 | 7, 1..=5) | (1..=6, 0 | 6) => 3,
        (1..=6, 1) | (1, 2..=4) | (3..=4, 3) => 0,
        (2..=5, 2..=4) => 1,
        _ => 2,
    }
}

fn guard(x: i32, y: i32, width: i32, map: &str) -> u8 {
    let bay = x % 32;
    let end = x.min(width - 1 - x);
    if end < 8 || (12..20).contains(&bay) {
        let u = if end < 8 { end } else { bay - 12 };
        return match y {
            0..=6 => post(u, y),
            7..=12 if (1..7).contains(&u) => match (u, y) {
                (1 | 6, _) | (_, 12) => 3,
                (_, 7) | (3..=4, 10) => 0,
                (2, _) => 1,
                _ => 2,
            },
            13..=14 => 3,
            _ => 2,
        };
    }
    let d = (bay - 16).abs();
    if matches!(map, "MnR07C00R00" | "MnR07C00R01") {
        let sag = (d * (32 - d) / 67).min(3);
        return match y - sag {
            2 | 7 => 0,
            3 | 8 => 2,
            4 | 9 => 3,
            _ if y >= 13 => 2,
            _ => 1,
        };
    }
    match y {
        1 | 5 | 10 | 13 | 15 => 3,
        2 | 11 => 0,
        3 | 14 => 1,
        4 | 12 => 2,
        6..=9 if map == "MnR14C00R00" => {
            match (d - 8).abs() + (2 * y - 15).abs() {
                0..=1 => 0,
                3..=4 => 3,
                _ => 1,
            }
        }
        6..=9 if matches!(map, "MnR09C00R00" | "MnR20C00R00" | "MnR20C01R00") => {
            let diagonal = (d - 10).abs();
            if (diagonal - (y - 6) * 2).abs() <= 1 { 2 } else { 1 }
        }
        6..=9 if d % 4 == 0 => 3,
        6..=9 if d % 4 == 1 => 2,
        _ => 1,
    }
}

fn board(x: i32, y: i32, width: i32, height: i32, snow: bool) -> u8 {
    let end = x.min(width - 1 - x);
    let edge = y.min(height - 1 - y);
    let plank = x / 8;
    let seam = height / 2 + (plank * 7 % 13) - 6;
    let grain = (x * 37 + plank * 41 + y / 5 * 11).rem_euclid(43);
    if end == 0 || end == 4 || edge == 0 {
        return 3;
    }
    if snow && edge < 2 + (x / 4 + plank * 7 + y / 13) % 4 {
        return 0;
    }
    match (end, x % 8) {
        (2, _) if y % 12 == 5 => 3,
        (1..=3, _) => 2,
        (_, 0) => 3,
        (_, 1) if edge > 3 => 0,
        (_, 4) if edge == 3 => 3,
        _ if y == seam || edge <= 2 || grain < 3 => 2,
        _ if y == seam + 1 || grain == 4 => 0,
        _ => 1,
    }
}
