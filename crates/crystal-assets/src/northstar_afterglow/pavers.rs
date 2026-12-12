//! Walkable paving in the Fair's private native tile bank.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use crate::{CompiledGamePack, native_tile_png};

const SHEET: &str = "mn_state_fair_native";
const FIRST_BLOCK: u8 = 0x8e;
const FIRST_GLYPH: u8 = 0xc2;
const MEDALLION: u8 = 0x93;
const WEST: u8 = 0x97;
const MEADOW: u8 = 0x99;

type Inks = [[u8; 3]; 3];

// Index zero picks up the current light from the native outdoor palette.
// Each fallback palette uses the corresponding hue on indexed displays.
fn inks(block: u8) -> (u8, Inks) {
    match block {
        0x8e => (1, [[246, 195, 160], [226, 149, 128], [185, 106, 98]]),
        0x8f => (3, [[250, 237, 197], [145, 214, 201], [76, 168, 171]]),
        0x90 => (5, [[250, 216, 142], [234, 186, 109], [184, 126, 76]]),
        0x91 => (1, [[255, 229, 185], [227, 101, 93], [183, 70, 76]]),
        0x92 => (0, [[199, 216, 220], [168, 191, 207], [129, 159, 179]]),
        MEDALLION..=WEST => (4, [[255, 206, 78], [67, 99, 142], [33, 51, 91]]),
        0x98 => (5, [[248, 224, 177], [232, 204, 158], [199, 164, 121]]),
        MEADOW => (2, [[161, 211, 120], [93, 171, 98], [255, 199, 75]]),
        _ => unreachable!("unknown Fair paver"),
    }
}

// Four eight-pixel glyphs form a repeating square. Stagger mortar joints and
// wood grain across the repeat so a long path reads as one continuous surface.
fn surface(block: u8, x: usize, y: usize) -> u8 {
    match block {
        0x8e => {
            let joint = (x + (y / 4) * 4) % 8;
            match (joint, y % 4) {
                (0, _) | (_, 3) => 1,
                (_, 2) | (7, _) => 3,
                (2..=4, 0) if (x + y) % 11 < 3 => 1,
                _ => 2,
            }
        }
        0x8f => {
            let radius = x.abs_diff(7) + y.abs_diff(7);
            match radius {
                0 | 14.. => 3,
                1..=2 | 12..=13 | 6..=8 => 1,
                5 | 9 => 3,
                _ => 2,
            }
        }
        0x90 => match (x, y % 8) {
            (_, 7) | (0, _) if y < 8 => 3,
            (_, 7) | (8, _) if y >= 8 => 3,
            (_, 0) | (4..=8, 3) | (11..=14, 5) => 1,
            (2 | 14, 2) if y < 8 => 3,
            (6 | 10, 5) if y >= 8 => 3,
            _ => 2,
        },
        0x91 if x / 8 == y / 8 => match (x % 8, y % 8) {
            (_, 7) | (7, _) => 3,
            (1..=3, 0) | (0, 1) => 1,
            _ => 2,
        },
        0x91 => match (x % 8, y % 8) {
            (7, 7) => 3,
            (0, 0) | (6..=7, 6..=7) => 2,
            _ => 1,
        },
        0x92 => match ((x + 8 * (y / 8)) % 16, y % 8) {
            (0, _) | (_, 7) | (15, 6) => 3,
            (_, 0) | (1, 1..=5) | (9..=10, 4) => 1,
            _ => 2,
        },
        0x98 => match (x, y) {
            (3..=4, 2) | (9, 9) | (1, 13) | (14, 5) => 2,
            (4, 3) | (10, 10) => 3,
            (2, 2) | (8, 9) | (12, 14) => 0,
            _ => 1,
        },
        MEADOW => match (x, y) {
            (4, 3 | 5) | (3 | 5, 4) => 0,
            (4, 4) | (11..=12, 11) | (12, 10) => 3,
            (4, 6..=7) | (3, 6) | (12, 12..=13) | (13, 12) => 2,
            (9 | 11, 2) | (10, 3) | (1 | 3, 12) | (2, 13) => 2,
            _ => 1,
        },
        _ => unreachable!("medallions have their own center"),
    }
}

// A brass compass inlaid into a midnight-blue octagon. All five plaques share
// the same outer twelve glyphs, including the four small brass studs.
fn rim(x: usize, y: usize) -> u8 {
    let x = x.min(31 - x);
    let y = y.min(31 - y);
    let edge = x.min(y);
    match (edge, x + y) {
        (2, 4..=5) => 1,
        (0, _) | (_, 0..=8) => 2,
        (1, _) | (_, 9) => 3,
        (2, _) | (_, 10) => 1,
        (4, _) | (_, 12) => 2,
        (5, 20) => 1,
        _ => 3,
    }
}

fn emblem(block: u8, mut x: usize, mut y: usize) -> u8 {
    if block == MEDALLION {
        let dx = x.min(15 - x);
        let dy = y.min(15 - y);
        let (near, far) = (dx.max(dy), dx.min(dy));
        return match (near, far) {
            (_, 6..=7) => 0,
            (7, _) | (6, 3..) | (5, 4..) | (4, 4) | (3, 3) => 1,
            (6, _) | (5, 3) | (4, 3) => 2,
            _ => 3,
        };
    }
    for _ in 0..block - (MEDALLION + 1) {
        (x, y) = (y, 15 - x);
    }
    // The upper bevel faces the destination. Rotate the entire chevron so its
    // point, highlight and drop shadow agree in every direction.
    let tip = 9 - x.min(15 - x);
    match y.checked_sub(tip) {
        Some(0) => 0,
        Some(1..=4) => 1,
        Some(5) => 2,
        _ => 3,
    }
}

fn glyph(pixel: impl Fn(usize, usize) -> u8) -> [u8; 16] {
    let mut bytes = [0; 16];
    for y in 0..8 {
        for x in 0..8 {
            let color = pixel(x, y);
            bytes[y * 2] |= (color & 1) << (7 - x);
            bytes[y * 2 + 1] |= (color >> 1) << (7 - x);
        }
    }
    bytes
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    let bank = pack
        .data
        .tilesets
        .get_mut(SHEET)
        .context("private fair tileset")?;
    let layout_path = format!("data/tilesets/{SHEET}_metatiles.bin");
    let pixels_path = format!("gfx/tilesets/{SHEET}.2bpp");
    let inks_path = format!("data/tilesets/{SHEET}_foregrounds.json");
    let mut layout = pack
        .runtime_files
        .get(&layout_path)
        .context("fair metatiles")?
        .clone();
    let mut pixels = pack
        .runtime_files
        .get(&pixels_path)
        .context("fair graphics")?
        .clone();
    ensure!(
        layout.len() == usize::from(FIRST_BLOCK) * 16
            && layout.iter().all(|g| *g < FIRST_GLYPH)
            && pixels.len() == 256 * 16
            && pixels[usize::from(FIRST_GLYPH) * 16..]
                .iter()
                .all(|&b| b == 0)
            && bank.palette_map.len() == 224
            && !pack.runtime_files.contains_key(&inks_path),
        "the Grandstand paving slots are no longer available"
    );
    bank.palette_map.resize(256, 0);
    let mut colors = BTreeMap::new();
    let mut next = FIRST_GLYPH;
    let mut draw = |block: u8, bytes: [u8; 16]| {
        let id = next;
        next += 1;
        let slot = usize::from(id);
        let (palette, foreground) = inks(block);
        bank.palette_map[slot] = 8 | palette;
        colors.insert(id, foreground);
        pixels[slot * 16..slot * 16 + 16].copy_from_slice(&bytes);
        id
    };
    let mut frame = [0; 16];
    for (i, slot) in frame.iter_mut().enumerate() {
        if !matches!(i, 5 | 6 | 9 | 10) {
            *slot = draw(MEDALLION, glyph(|x, y| rim(i % 4 * 8 + x, i / 4 * 8 + y)));
        }
    }
    for block in FIRST_BLOCK..=MEADOW {
        let plaque = (MEDALLION..=WEST).contains(&block);
        let mut center = [0; 4];
        for (i, slot) in center.iter_mut().enumerate() {
            *slot = draw(
                block,
                glyph(|x, y| {
                    let (x, y) = (i % 2 * 8 + x, i / 2 * 8 + y);
                    if plaque {
                        emblem(block, x, y)
                    } else {
                        surface(block, x, y)
                    }
                }),
            );
        }
        for (i, border) in frame.iter().enumerate() {
            layout.push(if plaque && *border != 0 {
                *border
            } else if plaque {
                center[(i / 4 - 1) * 2 + i % 4 - 1]
            } else {
                center[(i / 4 % 2) * 2 + i % 2]
            });
        }
        ensure!(
            bank.collision
                .insert(format!("{block:02x}"), vec!["FLOOR".into(); 4])
                .is_none(),
            "occupied Fair paving block {block:02x}"
        );
    }
    pack.runtime_files.insert(layout_path, layout);
    pack.runtime_files.insert(
        format!("gfx/tilesets/{SHEET}.png"),
        native_tile_png::from_2bpp(&pixels)?,
    );
    pack.runtime_files.insert(pixels_path, pixels);
    pack.runtime_files
        .insert(inks_path, serde_json::to_vec(&colors)?);
    pack.runtime_files.insert(
        format!("data/tilesets/{SHEET}_palette_map.json"),
        serde_json::to_vec(&bank.palette_map)?,
    );
    pack.runtime_files.insert(
        format!("data/tilesets/{SHEET}.json"),
        serde_json::to_vec(&bank.collision)?,
    );
    Ok(())
}
