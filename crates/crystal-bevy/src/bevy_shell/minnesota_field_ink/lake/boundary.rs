//! The preserve's narrow channels and pine islands break the wind.
//! Only open lake glyphs reach this pass. The existing water clock moves
//! the broken sky lines over a reflection anchored to the actual bank.

use crystal_core::northstar::tree_seasons::boundary;

use super::super::landscape::{self, Light};
use super::super::scenery::Field;
use super::super::{Palette, ResolvedRenderSource, northern_floor, world_art_south};
use super::{Ripples, Strokes};

const STILL: Strokes = [
    b"................................",
    b"....:::::..............::.......",
    b".........---....................",
    b"................................",
    b"..............::::++::..........",
    b"...................----.........",
    b"................................",
    b"................................",
];

const CATSPAW: Strokes = [
    b".......................:::......",
    b"......:::++:....................",
    b"........-----...................",
    b"...................::...........",
    b"................::++*+:::.......",
    b"......::...........----.........",
    b"................................",
    b"................................",
];

// Some open-water blocks carry a two-glyph crest on a second blue
// palette. Bind both halves to the same lake, leaving reeds, lilies,
// fish and shoreline drawings on their own sheets.
pub(in crate::bevy_shell::minnesota_field_ink) fn water_glyph(
    source: &ResolvedRenderSource<'_>,
    layout: &[u8],
    block: u16,
    [x, y]: [i32; 2],
    glyph: u8,
) -> bool {
    if glyph == super::GLYPH {
        return true;
    }
    if !matches!(glyph, 0xe4..=0xe7)
        || source.tileset.palette_map.get(usize::from(glyph)) != Some(&11)
    {
        return false;
    }
    let col = x.rem_euclid(4) as usize;
    let back = usize::from(glyph % 2 == 0);
    if col < back || col - back >= 3 {
        return false;
    }
    let left = usize::from(block) * 16 + y.rem_euclid(4) as usize * 4 + col - back;
    layout.get(left..left + 2) == Some(&[glyph | 1, glyph & !1])
}

pub(in crate::bevy_shell::minnesota_field_ink) fn surface(
    source: &ResolvedRenderSource<'_>,
    layout: &[u8],
    [x, y]: [i32; 2],
    light: Light,
) -> (Ripples, Palette) {
    let field = Field {
        map: source.map,
        tileset: source.tileset,
    };
    let map = source.map.map_name.as_str();
    let [left, top] = world_art_south::chart_origin(map);
    let (u, v) = (left + x, top + y);
    let mut wave = Ripples::at([u, v]);
    // Use the full 32 by 16 pixel patch for the wind choice so four
    // neighboring glyphs agree about the same moving crest.
    let patch = u - (wave.left / 8) as i32;
    let wind = northern_floor::contour(patch, v.div_euclid(2), 17, 9, 37);
    wave.strokes = if wind > 159 { &CATSPAW } else { &STILL };
    wave.sparkle = None;

    let (col, row) = (x.div_euclid(2), y.div_euclid(2));
    let bank = (1..=2).find(|&d| field.cell(col, row - d) != Some("WATER"));
    if let Some(d) = bank {
        let north = row - d;
        if field.cell(col, north) == Some("WALL")
            && let Some(block) = field.block(col, north)
        {
            let start = usize::from(block) * 16;
            let trees = field.cell(col, north - 2) == Some("WALL")
                && layout
                .get(start..start + 16)
                .is_some_and(|art| boundary::recipe(block, art))
                && crate::bevy_shell::tileset_collision_tokens(source.tileset, block)
                    .is_some_and(|roles| roles.iter().all(|role| role == "WALL"));
            let distance = (y - (north + 1) * 2) * 8;
            wave.reflected = silhouette(u * 8, distance, top + north * 2, trees);
        }
    }

    // Diffuse blue sky over the long eastern reaches, softer green water
    // on the bog and reed side. Low-contrast bands span the chart joins.
    let sky = northern_floor::contour(u, v, 21, 13, 73) as i32;
    let tint = (sky - 128) / 14;
    // Cedar shadows soften the right angles of the native collision grid.
    let shade = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, -1)]
        .into_iter()
        .filter(|&(dx, dy)| field.cell(col + dx, row + dy) == Some("WALL"))
        .count() as i32;
    let marsh = if map == "MnBoundaryWaters" {
        (v - 44).clamp(0, 24)
    } else {
        (v - 120).clamp(0, 48) * (144 - u).clamp(0, 48) / 96
    };
    let blue = [
        (48 + tint - shade * 2) as u8,
        (108 + tint + marsh / 4 - shade * 3) as u8,
        (151 + tint - marsh - shade * 5) as u8,
    ];
    let palette = light.illuminate([[169, 209, 216], [97, 157, 179], blue, [34, 78, 93]]);
    (wave, palette)
}

// Read the treeline upside down. Short bare trunks lead to tiers of
// branches and wind-bent tips. Gaps admit the animated sky lines.
fn silhouette(left: i32, distance: i32, bank: i32, trees: bool) -> u64 {
    let seed = landscape::variation(left.div_euclid(16), bank);
    let height = if trees { 13 + (seed % 16) as i32 } else { 6 + (seed % 5) as i32 };
    let lean = (seed / 12 % 7) as i32 - 3;
    let mut mask = 0;
    for y in 0..8 {
        let d = distance + y;
        let ripple = landscape::variation(bank + left.div_euclid(32), d);
        if d >= height || d > 3 && ripple % 5 == 0 {
            continue;
        }
        let shift = (ripple % 5) as i32 - 2 + lean * d / height;
        let breadth = if !trees {
            8 - (d - 5).max(0)
        } else if d < 8 {
            1
        } else {
            let tier = (d + (seed % 4) as i32) % 5;
            ((height - d) * 10 / height - tier / 2).max(0)
        };
        for x in 0..8 {
            let across = (left + x).rem_euclid(16) - 8;
            if d < 6 || (across + shift).abs() <= breadth {
                mask |= 1 << (y * 8 + x);
            }
        }
    }
    mask
}
