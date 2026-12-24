//! The team sheet uses the 2D client's white-ink masks for Pokémon fronts.
use std::path::Path;

use anyhow::{Context, Result, ensure};
use crystal_assets::sprite_mask;
use crystal_runtime::CrystalRuntime;
use image::{RgbaImage, imageops};

pub(super) const CELL: u32 = 56;
pub(super) const COLUMNS: u32 = 10;

pub(super) fn teams(runtime: &CrystalRuntime, names: &[String], path: &Path) -> Result<()> {
    let rows = u32::try_from(names.len())?.div_ceil(COLUMNS);
    let mut sheet = RgbaImage::new(CELL * COLUMNS, CELL * rows);
    for (i, name) in names.iter().enumerate() {
        let frame = portrait(runtime, name).with_context(|| format!("portrait {name}"))?;
        let i = u32::try_from(i)?;
        let x = CELL * (i % COLUMNS) + (CELL - frame.width()) / 2;
        let y = CELL * (i / COLUMNS) + CELL - frame.height();
        imageops::replace(&mut sheet, &frame, x.into(), y.into());
    }
    sheet.save(path)?;
    Ok(())
}

fn portrait(runtime: &CrystalRuntime, name: &str) -> Result<RgbaImage> {
    let stem = name.to_ascii_lowercase();
    let png = format!("gfx/pokemon/{stem}/front.png");
    let pal = format!("gfx/pokemon/{stem}/normal.gbcpal");
    let raw = runtime.runtime_file(&pal).context("missing palette")?;
    ensure!(raw.len() >= 8);
    let palette: [[u8; 3]; 4] = std::array::from_fn(|i| {
        let rgb = u16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]]);
        [0, 5, 10].map(|shift| {
            let v = ((rgb >> shift) & 31) as u8;
            (v << 3) | (v >> 2)
        })
    });
    let src = image::load_from_memory(runtime.runtime_file(&png).context("missing pixels")?)?
        .into_rgba8();
    let w = src.width();
    ensure!(w <= CELL && src.height() >= w);
    let mut frame = imageops::crop_imm(&src, 0, 0, w, w).to_image();
    let mut ink: Vec<_> = frame
        .pixels()
        .map(|p| {
            palette
                .iter()
                .position(|rgb| p.0[..3] == rgb[..])
                .unwrap_or(match p[0] {
                    213.. => 0,
                    128.. => 1,
                    43.. => 2,
                    _ => 3,
                })
        })
        .collect();
    let w = w as usize;
    let clear = if frame.pixels().any(|p| p[3] < 255) {
        vec![false; ink.len()]
    } else {
        let mut mask = sprite_mask::background(w, w, Some(&stem), |i| ink[i] == 0);
        sprite_mask::finish_portrait(&stem, &mut ink, [0, 1, 2, 3], Some(&mut mask));
        mask
    };
    for (i, pixel) in frame.pixels_mut().enumerate() {
        pixel.0[..3].copy_from_slice(&palette[ink[i]]);
        if clear[i] {
            pixel[3] = 0;
        }
    }
    Ok(frame)
}
