//! League photographs use the Pokémon recorded at induction, including their
//! original markings and colors. No current-party or current-date substitutions.
use anyhow::{Context, Result};
use bevy::prelude::{Assets, Image};
use crystal_assets::AssetRoot;
use crystal_core::models::pokemon::Dv;
use crystal_core::state::HallOfFamePokemon;
use crystal_runtime::RuntimeShellSnapshot;

use super::art;
use crate::bevy_shell::battle_panel::{GOLD, Ink, LAKE, MINT, NIGHT, PAPER, Panel};
use crate::bevy_shell::{
    self as ui, PokemonSpriteSide, RenderedTilesetArt, northstar_lcd, northstar_window,
};

const BRONZE: Ink = [159, 85, 42];

pub(in crate::bevy_shell) fn hall_of_fame(
    snapshot: &RuntimeShellSnapshot,
    index: usize,
    art_cache: &mut RenderedTilesetArt,
    root: &AssetRoot,
    images: &mut Assets<Image>,
) -> Result<Panel> {
    let records = &snapshot.progression.hall_of_fame.entries;
    let record = records.get(index).context("Hall of Fame record missing")?;
    let mut p = art::heading(
        "HALL OF FAME",
        &format!("{:02}/{:02}", index + 1, records.len()),
    );
    stage(&mut p);
    // The entry stores win order but no timestamp.
    art::footer(&mut p, &format!("WIN {:03}", record.win_count), "B BACK");
    if records.len() > 1 {
        p.label(57, 133, "<> TEAMS", PAPER);
    }
    let count = record.team.iter().flatten().count();
    let columns = count.div_ceil(2).max(1);
    let single_row = count <= 3;
    let first = if single_row { count } else { columns };
    for (i, member) in record.team.iter().flatten().enumerate() {
        let (row, col, width) = if i < first {
            (0, i, first)
        } else {
            (1, i - first, count - first)
        };
        let spacing = if width == 2 { 70 } else { 52 };
        let center = 80 + col * spacing - (width - 1) * spacing / 2;
        let floor = if single_row { 89 } else { 52 + row * 56 };
        let height = if single_row { 56 } else { 35 };
        let max_width = if width == 3 { 48 } else { 56 };
        p.rect(center - 22, floor - 1, 44, 3, LAKE);
        p.rect(center - 17, floor - 2, 34, 3, NIGHT);
        let [ad, ss] = member.dvs.to_be_bytes();
        let dvs = Dv::from_non_hp(ad >> 4, ad & 15, ss >> 4, ss & 15);
        let shiny = ui::visible_dvs_are_shiny(dvs);
        let id = ui::pokemon_asset_id_for_dvs(&member.species, dvs);
        if let Some(front) = ui::pokemon_frame_for_art(
            art_cache,
            root,
            &id,
            PokemonSpriteSide::Front,
            shiny,
            images,
        )
        .and_then(|frame| images.get(&frame.handle))
        {
            photograph(&mut p, front, center, floor, max_width, height);
        }
        if shiny {
            northstar_window::star(&mut p, center - 19, floor - height + 4, GOLD);
        }
        plaque(&mut p, member, center, floor + 1);
    }
    Ok(p)
}

fn stage(p: &mut Panel) {
    // Northern lights and gold proscenium over two tiers of polished steps.
    p.rect(0, 15, 160, 114, [27, 36, 78]);
    for x in 0..160 {
        let fold = (x + 5) % 50;
        let rise = fold.min(50 - fold);
        let y = 16 + rise / 2;
        p.rect(x, y, 1, 9 + rise / 2, [39, 81, 123]);
        p.rect(x, y, 1, 5 + rise / 3, [49, 135, 149]);
        p.rect(x, y, 1, 1 + x % 3, [97, 198, 182]);
        if x % 5 == 0 {
            p.rect(x, y, 1, 1, MINT);
        }
    }
    for (x, y) in [(7, 29), (46, 39), (58, 20), (90, 37), (106, 26), (153, 38)] {
        northstar_window::star(p, x, y, GOLD);
    }
    for y in [51, 107] {
        p.rect(0, y, 160, 21, [51, 40, 71]);
        p.rect(0, y, 160, 1, GOLD);
        p.rect(0, y + 1, 160, 2, BRONZE);
        p.rect(0, y + 19, 160, 2, NIGHT);
    }
    for x in [0, 52, 104, 156] {
        p.rect(x, 71, 4, 36, BRONZE);
        p.rect(x + 1, 71, 1, 36, GOLD);
    }
    for x in [3, 55, 107] {
        for i in 0..12 {
            p.rect(x + 2 * i, 72 + i / 3, 50 - i * 4, 1, [108, 47, 80]);
        }
        northstar_window::star(p, x + 25, 76, GOLD);
    }
}

// Ignore the transparent padding, keep the aspect ratio and sample at pixel
// centers. A smaller sprite stays at its native resolution.
fn photograph(p: &mut Panel, front: &Image, cx: usize, floor: usize, w: usize, h: usize) {
    let Some(data) = front.data.as_deref() else {
        return;
    };
    let stride = front.texture_descriptor.size.width as usize;
    let pixels = data.as_chunks::<4>().0;
    let (mut left, mut top, mut right, mut bottom) = (stride, pixels.len(), 0, 0);
    for (i, pixel) in pixels.iter().enumerate() {
        if pixel[3] != 0 {
            left = left.min(i % stride);
            top = top.min(i / stride);
            right = right.max(i % stride + 1);
            bottom = bottom.max(i / stride + 1);
        }
    }
    if bottom <= top || right <= left {
        return;
    }
    let (width, height) = (right - left, bottom - top);
    let cols = width.min(w).min(width * h / height).max(1);
    let rows = height.min(h).min(height * w / width).max(1);
    for y in 0..rows {
        let sy = top + (2 * y + 1) * height / (2 * rows);
        for x in 0..cols {
            let sx = left + (2 * x + 1) * width / (2 * cols);
            let [r, g, b, a] = pixels[sy * stride + sx];
            if a != 0 {
                p.rect(cx - cols / 2 + x, floor - rows + y, 1, 1, [r, g, b]);
            }
        }
    }
}

fn plaque(p: &mut Panel, member: &HallOfFamePokemon, cx: usize, y: usize) {
    let name = if member.nickname.trim().is_empty() {
        &member.species
    } else {
        &member.nickname
    };
    let name = art::name(name, 10);
    p.rect(cx - 26, y, 52, 19, NIGHT);
    p.rect(cx - 25, y + 1, 50, 10, GOLD);
    p.rect(cx - 24, y + 1, 48, 1, PAPER);
    let len = name.chars().count();
    if len <= 8 {
        p.label(cx - len * 3, y + 2, &name, NIGHT);
    } else {
        // Preserve all ten nickname characters with a narrow engraved face.
        for (i, c) in name.chars().enumerate() {
            let x = cx - len * 5 / 2 + i * 5;
            for (row, bits) in northstar_lcd::letter(c).into_iter().enumerate() {
                for (col, mask) in [16, 8, 6, 1].into_iter().enumerate() {
                    if bits & mask != 0 {
                        p.rect(x + col, y + 2 + row, 1, 1, NIGHT);
                    }
                }
            }
        }
    }
    let level = format!("LV {}", member.level);
    p.label(cx - level.len() * 3, y + 12, &level, PAPER);
    for x in [cx - 23, cx + 21] {
        p.rect(x, y + 14, 2, 2, GOLD);
    }
}
