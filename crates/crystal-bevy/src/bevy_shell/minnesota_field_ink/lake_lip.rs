//! The two pine lakes use a half-width row of rocks on a full BUOY square.
//! Draw its other eight pixels as the adjoining water, leaving the entire
//! barrier, including its wet half, in the original collision table.

use crystal_core::northstar::winter_water;
use crystal_core::world::{collision::permissions, map::TilePosition};

use super::landscape::{self, Light};
use super::{BattleTransitionTile, ResolvedRenderSource, dynamic_ice, world_art_south};
use crate::bevy_shell::tileset_collision_tokens;

#[derive(Clone, Copy)]
pub(super) enum Bank {
    North,
    West,
    NorthWest,
    NorthEast,
}

impl Bank {
    fn rock(self, x: usize, y: usize) -> u8 {
        match (self, x, y) {
            (Self::NorthWest, 0, 0) => 0x5c,
            (Self::NorthEast, 3, 0) => 0x5d,
            (Self::West | Self::NorthWest, 0, _) => 0x3d,
            (Self::NorthEast, 3, _) => 0x3b,
            (Self::North | Self::NorthWest | Self::NorthEast, _, 0) => 0x4c,
            _ => 0x14,
        }
    }

    /// Only fit the original two lake banks. Both the collision pattern
    /// and the glyphs have to agree, including the submerged quadrants.
    pub(super) fn at(
        source: &ResolvedRenderSource<'_>,
        layout: &[u8],
        block: u16,
    ) -> Option<Self> {
        if source.tileset.tileset_id != "mn_outdoor_headwaters_stairs" {
            return None;
        }
        let (bank, cells) = match (source.map.map_name.as_str(), block) {
            ("MnR07C00R00", 0x89) => (Self::West, ["BUOY", "WATER", "BUOY", "WATER"]),
            ("MnR06C00R00" | "MnR07C00R00", 0x8b) => {
                (Self::North, ["BUOY", "BUOY", "WATER", "WATER"])
            }
            ("MnR07C00R00", 0x8c) => (Self::NorthWest, ["BUOY", "BUOY", "BUOY", "WATER"]),
            ("MnR06C00R00", 0x8d) => (Self::NorthEast, ["BUOY", "BUOY", "WATER", "BUOY"]),
            _ => return None,
        };
        let start = usize::from(block) * 16;
        let art = layout.get(start..start + 16)?;
        let palette = &source.tileset.palette_map;
        let roles = tileset_collision_tokens(source.tileset, block)?;
        (roles.iter().map(String::as_str).eq(cells)
            && art.iter().enumerate().all(|(i, &g)| {
                let ink = if g == 0x14 { 3 } else { 5 };
                g == bank.rock(i % 4, i / 4) && palette.get(usize::from(g)) == Some(&ink)
            }))
        .then_some(bank)
    }

    /// At an inside corner the nearest true water cell is diagonal.
    pub(super) fn meets_lake(self, name: &str, [x, y]: [i32; 2], glyph: u8) -> bool {
        if self.rock(x.rem_euclid(4) as usize, y.rem_euclid(4) as usize) != glyph {
            return false;
        }
        let tx = match self {
            Self::West | Self::NorthWest => x.div_euclid(4) * 2 + 1,
            Self::NorthEast => x.div_euclid(4) * 2,
            Self::North => x.div_euclid(2),
        };
        let ty = if matches!(self, Self::West) {
            y.div_euclid(2)
        } else {
            y.div_euclid(4) * 2 + 1
        };
        let tile = TilePosition::new(tx as i16, ty as i16);
        winter_water::seasonal_raw_at(name, tile, permissions::WATER)
    }

    /// Wind-packed snow and the pressure field meet at the drawn stone
    /// edge, eight pixels closer to the bank than the collision boundary.
    pub(super) fn ice(self, name: &str, [x, y]: [i32; 2], tile: &mut BattleTransitionTile) {
        let [ox, oy] = world_art_south::chart_origin(name);
        for (i, p) in tile.indices.iter_mut().enumerate() {
            let u = x.rem_euclid(4) * 8 + (i % 8) as i32;
            let v = y.rem_euclid(4) * 8 + (i / 8) as i32;
            let gx = (x + ox) * 8 + (i % 8) as i32;
            let gy = (y + oy) * 8 + (i / 8) as i32;
            *p = dynamic_ice::ink(gx, gy);
            if !matches!(self, Self::West) {
                world_art_south::shore_rime(p, v - 8, gx);
            }
            match self {
                Self::West | Self::NorthWest => world_art_south::shore_rime(p, u - 8, gy),
                Self::NorthEast => world_art_south::shore_rime(p, 23 - u, gy),
                Self::North => {}
            }
        }
    }
}

// Four interlocking sections of ledge. The fault lines lean into the next
// section and finish in a broken, dark waterline under the exposed stone.
const LEDGE: [[&[u8; 8]; 8]; 4] = [
    [
        b"00000100", b"01111100", b"12221110", b"11002111",
        b"11011222", b"22112311", b"23223222", b"33333223",
    ],
    [
        b"00000000", b"00000110", b"11112221", b"00221111",
        b"11132101", b"11232211", b"22323222", b"33333332",
    ],
    [
        b"00111000", b"01121000", b"12001110", b"21111111",
        b"22221112", b"11123222", b"22112321", b"23323332",
    ],
    [
        b"00000000", b"11000011", b"21100122", b"10111210",
        b"11112211", b"12223211", b"22332221", b"23333223",
    ],
];

const TURN: [&[u8; 8]; 8] = [
    b"00000000", b"00100011", b"00111122", b"01012211",
    b"01121101", b"01221111", b"01111222", b"01112233",
];

pub(super) fn stone(
    tile: &mut BattleTransitionTile,
    glyph: u8,
    [x, y]: [i32; 2],
    light: Light,
    snow: bool,
) {
    tile.palette = light.illuminate(if snow {
        [[224, 237, 242], [170, 191, 205], [116, 144, 164], [65, 92, 113]]
    } else {
        [[204, 187, 148], [166, 143, 113], [116, 104, 92], [72, 75, 76]]
    });
    let section = if glyph == 0x4c { x } else { y };
    let start = landscape::variation(section.div_euclid(4), 37) % LEDGE.len();
    let ledge = &LEDGE[(start + section.rem_euclid(4) as usize) % LEDGE.len()];
    for (i, p) in tile.indices.iter_mut().enumerate() {
        let (u, v) = (i % 8, i / 8);
        let ink = match glyph {
            0x5c => TURN[v][u],
            0x5d => TURN[v][7 - u],
            0x3d => ledge[u][v],
            0x3b => ledge[7 - u][v],
            _ => ledge[v][u],
        };
        *p = ink - b'0';
    }
}
