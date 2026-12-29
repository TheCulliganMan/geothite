//! Only the depot scripts select these additional station blocks.
//! Existing blocks keep the same artwork, numbering and movement permissions.
use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};

use super::Files;
use super::pixels::{Block, FLOOR, LADDER, Sheet, WALL};
use crate::GameDataSet;

pub(super) fn install(data: &mut GameDataSet, files: &mut Files) -> Result<()> {
    let source = data
        .tilesets
        .get("train_station")
        .context("station artwork")?;
    let mut sheet = Sheet {
        layout: files
            .get("data/tilesets/train_station_metatiles.bin")
            .context("station metatiles")?
            .clone(),
        graphics: files
            .get("gfx/tilesets/train_station.2bpp")
            .context("station pixels")?
            .clone(),
        colors: source.palette_map.clone(),
        collision: source.collision.clone(),
        ..Sheet::default()
    };
    ensure!(
        sheet.layout.len() == 115 * 16
            && sheet.colors.len() == 256
            && sheet.graphics.len() == 256 * 16,
        "expected Basin station atlas"
    );

    // Some station glyphs have per-address colours in addition to their
    // palette. Keep every such address, even for identical bitplanes.
    let custom: BTreeMap<u8, [[u8; 3]; 3]> = serde_json::from_slice(
        files
            .get("data/tilesets/train_station_foregrounds.json")
            .context("station foregrounds")?,
    )?;
    let mut used: BTreeSet<u8> = custom.keys().copied().collect();
    for tile in &mut sheet.layout {
        if custom.contains_key(tile) {
            continue;
        }
        let slot = usize::from(*tile);
        let attr = sheet.colors[slot];
        ensure!((attr & 8 != 0) == (slot >= 128), "unexpected station bank");
        let bytes = sheet.graphics[slot * 16..slot * 16 + 16].try_into()?;
        *tile = *sheet.known.entry((attr & 7, bytes)).or_insert(*tile);
        used.insert(*tile);
    }
    sheet.free = (0..=255).rev().filter(|t| !used.contains(t)).collect();

    for block in [hatch(), banner(0), banner(32)] {
        sheet.append(&block)?;
    }
    // Retain the original approach at (5,11) and the entire strip of
    // walkable concourse under the sign, even in the classic view.
    for i in [10, 11, 14, 15] {
        sheet.layout[115 * 16 + i] = sheet.layout[0x24 * 16 + i];
    }
    for id in [116, 117] {
        for i in 8..16 {
            sheet.layout[id * 16 + i] = sheet.layout[0x5f * 16 + i];
        }
    }
    // Attach the cordon and luggage to the existing bench footprint.
    // The lower aisle stays walkable and the original bench remains the
    // fallback in clients that don't draw the concourse detailing.
    for id in [118, 119] {
        sheet.layout.extend_from_within(0x60 * 16..0x61 * 16);
        sheet
            .collision
            .insert(format!("{id:02x}"), source.collision["60"].clone());
    }
    // Retain the STUDIO nameplate above the closed mail hatch. Reuse
    // the existing ironwork for the two lower rows of the shutter.
    sheet.layout.extend_from_within(115 * 16..116 * 16);
    for (i, from) in [(8, 0), (9, 3), (12, 4), (13, 7)] {
        sheet.layout[120 * 16 + i] = sheet.layout[115 * 16 + from];
    }
    sheet.collision.insert(
        "78".into(),
        [WALL, WALL, WALL, FLOOR].map(str::to_owned).into(),
    );
    sheet.publish(data, files, "train_station")
}

fn hatch() -> Block {
    let mut b = Block::solid(3, 3);
    b.collision = [WALL, WALL, LADDER, FLOOR];
    b.ink[8..].fill(1);
    for i in [8, 9, 12, 13] {
        b.ink[i] = 4;
    }
    b.rim(0, 0, 32, 15, 3);
    b.word(5, 5, "STUDIO", 0);
    for x in [2, 29] {
        b.fill(x, 4, 1, 7, 2);
        b.dot(x, 7, 0);
    }
    b.rim(0, 16, 16, 16, 3);
    for i in 0..4 {
        b.fill(3 + i, 28 - i * 3, 10 - i * 2, 2, 2);
        b.fill(3 + i, 28 - i * 3, 10 - i * 2, 1, 0);
    }
    b
}

/// Recognize the depot's broadcast drawings even when the compiler has
/// shared a glyph with another block. Compare the same dies used for
/// export, including the whole clear aisle below the banner.
pub fn depot_drawing<'a>(
    block: u16,
    layout: &[u8],
    tile: impl Fn(u8) -> Option<&'a [u8; 64]>,
) -> bool {
    let drawing = |b: usize| layout.get(b * 16..(b + 1) * 16);
    let Some(cells) = drawing(usize::from(block)) else { return false };
    let Some(board) = drawing(0x5f) else { return false };
    let Some(seat) = drawing(0x60) else { return false };
    if board[..8] != [0x50, 0x51, 0x50, 0x51, 0x54, 0x55, 0x54, 0x55]
        || seat[..8] != [0x40, 0x41, 0x40, 0x41, 0x42, 0x43, 0x42, 0x43]
    {
        return false;
    }
    let artwork = match block {
        0x5f => return true,
        0x73 | 0x78 => hatch(),
        0x74 | 0x75 => banner(if block == 0x74 { 0 } else { 32 }),
        0x76 | 0x77 => return cells == seat,
        _ => return false,
    };
    let Some(aisle) = drawing(0x24) else { return false };
    cells.iter().enumerate().all(|(i, &glyph)| {
        let index = match (block, i) {
            (0x73 | 0x78, 10 | 11 | 14 | 15) => return glyph == aisle[i],
            (0x74 | 0x75, 8..) => return glyph == board[i],
            (0x78, 8) => 0,
            (0x78, 9) => 3,
            (0x78, 12) => 4,
            (0x78, 13) => 7,
            _ => i,
        };
        tile(glyph).is_some_and(|raw| artwork.matches(index, raw))
    })
}

fn banner(offset: usize) -> Block {
    let mut b = Block::solid(1, 3);
    b.collision = [WALL, WALL, FLOOR, FLOOR];
    for y in [1, 14] {
        b.fill(0, y, 32, 1, 2);
    }
    // Identical 16px end caps keep the sign and hatch within 25 glyphs.
    // The two blocks meet inside the C.
    for x in 0..32 {
        let world = x + offset;
        let cap = !(16..48).contains(&world);
        let side = world % 16;
        if cap && (side == 0 || side == 15) {
            b.fill(x, 1, 1, 14, 1);
            b.dot(x, 3, 0);
        }
        for y in 0..10 {
            let dy = y.min(9 - y);
            let white = match world {
                20..=25 => dy < 2 || matches!(world, 22 | 23),
                28..=35 => (world <= 29 && dy > 0) || (dy < 2 && world >= 29),
                38..=44 => world < 40 || dy < 2 || (dy == 4 && world < 43),
                _ if cap => {
                    let d = side.abs_diff(8);
                    (d == 0 && y > 2)
                        || (d < 2 && (2..5).contains(&y))
                        || (d == 3 && (2..5).contains(&y))
                        || (d == 5 && y < 7 && y > 0)
                        || (d == 4 && (y == 0 || y == 7))
                }
                _ => false,
            };
            if white {
                b.dot(x, y + 3, 0);
            }
        }
    }
    b
}
