//! Classic water shows the same swim lines as the modeled routes.
//! Partial rock banks and open water never complete a section of rope.

use std::collections::HashMap;

use crystal_render_api::swim_lines::{self, Float};

use super::super::tileset_collision_tokens;
use super::lake::WaterMask;
use super::landscape::Light;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

pub(super) struct Course {
    posts: HashMap<[i32; 2], u16>,
    paint: Palette,
}

impl Course {
    pub(super) fn new(source: &ResolvedRenderSource<'_>, layout: &[u8]) -> Option<Self> {
        let map = source.map;
        if !swim_lines::has_course(&map.map_name) {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let mut posts = HashMap::new();
        let width = i32::from(map.attributes.width);
        if width == 0 {
            return None;
        }
        for (index, &block) in map.blocks.iter().enumerate() {
            let Some(glyphs) = layout.get(usize::from(block) * 16..).and_then(|art| art.get(..16)) else {
                continue;
            };
            if !glyphs.contains(&0x58) {
                continue;
            }
            let Some(roles) = tileset_collision_tokens(source.tileset, block) else {
                continue;
            };
            for (quad, offset) in [0, 2, 8, 10].into_iter().enumerate() {
                if !roles.get(quad).is_some_and(|role| role == "BUOY")
                    || glyphs[offset..offset + 2] != [0x58; 2]
                    || glyphs[offset + 4..offset + 6] != [0x58; 2]
                {
                    continue;
                }
                let u = index as i32 % width * 2 + quad as i32 % 2;
                let v = index as i32 / width * 2 + quad as i32 / 2;
                posts.insert([u, v], block);
            }
        }
        (!posts.is_empty()).then(|| Self {
            posts,
            paint: light.illuminate([[65, 142, 189], [255, 243, 203], [218, 66, 45], [37, 54, 73]]),
        })
    }

    pub(super) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        tile: &mut BattleTransitionTile,
        water: Palette,
    ) -> Option<WaterMask> {
        let (u, v) = (x.div_euclid(2), y.div_euclid(2));
        if self.posts.get(&[u, v]) != Some(&block) {
            return None;
        }
        let links = [[u - 1, v], [u + 1, v], [u, v - 1], [u, v + 1]]
            .map(|point| self.posts.contains_key(&point));
        let kind = Float::at([u, v], links);
        let side = links[x.rem_euclid(2) as usize];
        let end = links[2 + y.rem_euclid(2) as usize];
        let mut wet = 0_u64;
        tile.palette = self.paint;
        for (at, ink) in tile.indices.iter_mut().enumerate() {
            let a = x.rem_euclid(2) as usize * 8 + at % 8;
            let b = y.rem_euclid(2) as usize * 8 + at / 8;
            let paint = match kind {
                Float::Marker => MARKER[b][a] - b'0',
                Float::EastWest => cork(a, b),
                Float::NorthSouth => cork(b, a),
            };
            *ink = match paint {
                0 if (side && b == 8) || (end && a == 8) => 3,
                0 => {
                    wet |= 1_u64 << at;
                    0
                }
                paint => paint,
            };
        }
        Some(WaterMask::shoreline(wet, water))
    }
}

fn cork(along: usize, across: usize) -> u8 {
    match (along, across) {
        (5..=10, 5 | 10) | (3..=4 | 11..=12, 7..=8) => 3,
        (6..=9, 6..=9) | (5 | 10, 6) => 1,
        (5 | 10, 7..=9) => 2,
        _ => 0,
    }
}

const MARKER: [&[u8; 16]; 16] = [
    b"0000000330000000",
    b"0000003003000000",
    b"0000000330000000",
    b"0000003223000000",
    b"0000003123000000",
    b"0000031111300000",
    b"0000031222300000",
    b"0000312222230000",
    b"0000311111130000",
    b"0000032222300000",
    b"0000003333000000",
    b"0000000000000000",
    b"0000110000110000",
    b"0000000110000000",
    b"0000000000000000",
    b"0000000000000000",
];
