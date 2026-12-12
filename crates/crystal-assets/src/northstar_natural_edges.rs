//! Finish the natural surfaces after every mandatory drawing has a slot.
//! A bank can serve a dozen routes as well as town streets. Rank recipes
//! across the entire bank so no single map can crowd out the rest.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;

use super::{Atlas, Motif, Scene, Sheet};
use crate::{CompiledGamePack, MapModule};

type Block = [u8; 16];

type Placements = BTreeMap<(u16, Block), Vec<(usize, usize)>>;

/// Recombine complete native glyphs. The source is the trail *after* the
/// geographic changes, before its drawings are split for classic rendering.
pub(super) fn finish(
    pack: &CompiledGamePack,
    atlas: &Atlas,
    sheet: &mut Sheet,
    rooms: &mut [MapModule],
) -> Result<()> {
    let mut variants = Placements::new();
    let mut gravel = None;
    for (map, room) in rooms.iter().enumerate() {
        let scene = &atlas.rooms[&room.id];
        let is_cavern = scene
            .surfaces
            .values()
            .any(|strip| matches!(strip[0].as_str(), "limestone" | "basalt" | "rime"));
        let is_forest = scene.surfaces.values().any(|strip| {
            matches!(
                strip[0].as_str(),
                "white-pines" | "frost" | "orchard" | "cedars"
            )
        });
        if room.id.contains("Gym") || !(is_cavern || is_forest) {
            continue;
        }
        let source = &pack.data.maps[&room.id];
        let width = usize::from(room.attributes.width);
        let seed = super::landscape_seed(&room.id);
        let reserved = fixed_art(source, scene, atlas);
        let snowline = scene.source.ends_with("_thaw");
        for (index, &id) in source.blocks.iter().enumerate() {
            let x = index % width;
            let y = index / width;
            if reserved.contains(&index)
                || (snowline
                    && (x == 0 || y == 0 || x + 1 == width || index + width >= room.blocks.len()))
            {
                continue;
            }
            let start = usize::from(room.blocks[index]) * 16;
            let original: Block = sheet.layout[start..start + 16].try_into()?;
            let mut drawing = original;
            let grain = super::grain(seed, x, y);
            if let Some(pattern) = scene.surfaces.get(&id) {
                if is_cavern {
                    let pick = super::surface_index(pattern, seed, &source.blocks, width, index);
                    // Preserve complete mineral formations, lamps and ice.
                    if pattern[pick] == pattern[0] {
                        bedding(&mut drawing, grain);
                    }
                } else {
                    canopy(&mut drawing, grain);
                }
            } else if original == [if is_cavern { 1 } else { 0x3c }; 16]
                && sheet.definition.palette_map[usize::from(original[0])] & 7 == 5
                && sheet.definition.collision[&format!("{id:02x}")] == ["FLOOR"; 4]
            {
                // The same weathered golden stone occurs on the high trails
                // and under the drill. Use spare glyph space only on demand.
                let chips = gravel.get_or_insert_with(|| stone_chips(sheet));
                scatter(&mut drawing, chips, grain);
            } else if is_forest {
                ground(&mut drawing, scene, source, index, sheet, grain);
            }
            if drawing != original {
                variants
                    .entry((id, drawing))
                    .or_default()
                    .push((map, index));
            }
        }
    }
    let mut ranked: Vec<_> = variants.into_iter().collect();
    // A stable sort retains source and glyph order for ties. Never evict a
    // border, a script replacement or a landmark to gain a surface variant.
    ranked.sort_by_key(|(_, sites)| std::cmp::Reverse(sites.len()));
    for ((base, drawing), sites) in ranked {
        let Ok(id) = u8::try_from(sheet.layout.len() / 16) else {
            break;
        };
        sheet.set_variant(u16::from(id), base, drawing)?;
        for (map, slot) in sites {
            rooms[map].blocks[slot] = u16::from(id);
        }
    }
    Ok(())
}

fn fixed_art(room: &MapModule, scene: &Scene, atlas: &Atlas) -> BTreeSet<usize> {
    let width = usize::from(room.attributes.width);
    let mut fixed = BTreeSet::new();
    for change in &room.script_block_changes {
        fixed.insert(usize::from(change.y / 2) * width + usize::from(change.x / 2));
    }
    for (x, y, name) in &scene.layers {
        let rows = &atlas.motifs[name].colors;
        for by in y / 4..=(y + rows.len() - 1) / 4 {
            for bx in x / 4..=(x + rows[0].len() - 1) / 4 {
                fixed.insert(by * width + bx);
            }
        }
    }
    fixed
}

// The two columns are independent 16px crowns. Lower one into the dark
// understory by a glyph row, retaining both its point and its full root.
fn canopy(block: &mut Block, grain: usize) {
    let original = *block;
    for x in [0, 2] {
        if grain >> (x + 4) & 1 == 0 {
            continue;
        }
        block[x..x + 2].copy_from_slice(&original[12 + x..14 + x]);
        block[4 + x..6 + x].copy_from_slice(&original[x..x + 2]);
    }
}

// Continue the rock beds at unequal heights with quiet pockets of unbroken
// stone. Shift entire horizontal strata, never scramble individual pixels.
fn bedding(block: &mut Block, grain: usize) {
    let rows = match grain % 5 {
        0 => [0, 1, 2, 3],
        1 => [1, 2, 3, 0],
        2 => [2, 3, 0, 1],
        3 => [3, 0, 1, 2],
        _ => [2, 2, 2, 2],
    };
    let original = *block;
    for (row, from) in rows.into_iter().enumerate() {
        block[row * 4..row * 4 + 4].copy_from_slice(&original[from * 4..from * 4 + 4]);
    }
}

// Eight rows of four-shade pixels per stone. Palette 5 follows the native
// time-of-day bank. The first is matte dust, the others are split flakes.
const GRAVEL: [[&str; 8]; 3] = [
    [
        "11111111", "11112111", "11111111", "12111111", "11111111", "11111121", "11111111",
        "11111111",
    ],
    [
        "11111111", "11111111", "11100111", "11011211", "11222111", "11111111", "11111211",
        "11111111",
    ],
    [
        "11121111", "11111111", "11111011", "11111221", "11111111", "10111111", "11211111",
        "11111111",
    ],
];

fn stone_chips(sheet: &mut Sheet) -> Vec<u8> {
    let mut result = Vec::new();
    for rows in GRAVEL {
        let Some(id) = sheet.available.pop() else {
            break;
        };
        let i = usize::from(id);
        sheet.definition.palette_map[i] = 5 | if id >= 128 { 8 } else { 0 };
        let chip = Motif {
            colors: vec![String::from("5")],
            pixels: rows.into_iter().map(String::from).collect(),
        };
        sheet.graphics[i * 16..i * 16 + 16].copy_from_slice(&chip.glyph(0, 0));
        result.push(id);
    }
    result
}

fn scatter(block: &mut Block, chips: &[u8], grain: usize) {
    if chips.is_empty() {
        return;
    }
    let pattern = match grain % 3 {
        0 => [1, 1, 0, 1, 1, 2, 1, 1, 0, 1, 1, 3, 1, 1, 1, 0],
        1 => [1, 0, 1, 1, 1, 1, 1, 3, 1, 1, 0, 1, 2, 1, 1, 1],
        _ => [0, 1, 2, 1, 1, 1, 1, 1, 1, 3, 1, 1, 1, 1, 0, 1],
    };
    for (tile, pick) in block.iter_mut().zip(pattern) {
        if pick > 0 {
            *tile = chips[(pick - 1) % chips.len()];
        }
    }
}

// The meadow and tall stems of each climate use their own native palette.
// In a thaw the same sheet holds two sets. Yellow stubble stays yellow.
fn meadow(sheet: &str, block: u16) -> (u16, u16, u16) {
    match sheet {
        "mn_prairie_kanto" => (49, 128, 129),
        "mn_prairie_headwaters" if matches!(block, 131 | 132) => (1, 131, 132),
        "mn_river_park" => (2, 4, 3),
        "mn_shiner_narrows" => (49, 10, 11),
        "mn_winter_border_pines_south" => (54, 1, 55),
        "mn_winter_gunflint" | "mn_winter_border_pines" | "mn_winter_outdoor" => (54, 60, 61),
        "mn_winter_north_shore" | "mn_outdoor_winter_stairs" if block >= 131 => (1, 131, 132),
        _ if sheet.ends_with("_thaw") && (134..=136).contains(&block) => (134, 135, 136),
        _ => (1, 2, 3),
    }
}

fn ground(
    block: &mut Block,
    scene: &Scene,
    room: &MapModule,
    index: usize,
    sheet: &Sheet,
    grain: usize,
) {
    let id = room.blocks[index];
    let (trail, grass, stems) = meadow(&scene.source, id);
    let layout = &sheet.layout;
    let permissions = &sheet.definition.collision[&format!("{id:02x}")];
    if id != stems && id != trail {
        if permissions == &["WATER"; 4] {
            shore(block, layout, id, grain);
        }
        return;
    }
    let expected = if id == stems { "TALL_GRASS" } else { "FLOOR" };
    if permissions != &[expected; 4]
        || sheet.definition.collision[&format!("{grass:02x}")] != ["FLOOR"; 4]
    {
        return;
    }
    let base = usize::from(grass) * 16;
    let lawn = &layout[base..base + 16];
    if id == stems {
        // Leave three stems in every walking square, including at the edge.
        let gaps = match grain % 4 {
            0 => [0, 7, 9, 14],
            1 => [4, 3, 10, 12],
            2 => [1, 6, 12, 15],
            _ => return,
        };
        for cell in gaps {
            block[cell] = lawn[cell];
        }
        return;
    }
    let width = usize::from(room.attributes.width);
    let x = index % width;
    let neighbors = [
        (x > 0).then(|| index - 1),
        (x + 1 < width).then_some(index + 1),
        index.checked_sub(width),
        Some(index + width),
    ];
    // Change at most one shoulder per trail block. A narrow path keeps a
    // clear centre even between two grass beds or at a turn.
    let shoulders = [
        [0, 4, 8, 9, 12, 13],
        [2, 3, 7, 10, 11, 15],
        [0, 1, 2, 3, 5, 6],
        [8, 11, 12, 13, 14, 15],
    ];
    for offset in 0..4 {
        let side = (grain % 4 + offset) % 4;
        let Some(&other) = neighbors[side].and_then(|i| room.blocks.get(i)) else {
            continue;
        };
        if other == grass || other == stems {
            for cell in shoulders[side] {
                block[cell] = lawn[cell];
            }
            return;
        }
    }
}

// Match only complete native rock banks along the water, never a dock,
// entrance, current, launch tile or waterfall. Each row keeps at least
// half of its water glyphs animated and each quadrant visibly navigable.
fn shore(block: &mut Block, layout: &[u8], id: u16, grain: usize) {
    if !matches!(id, 0x58 | 0x59 | 0x76)
        || grain.is_multiple_of(3)
        || layout.len() < 0x7b * 16
        || layout[0x35 * 16..0x36 * 16] != [0x14; 16]
    {
        return;
    }
    let chips = layout[10 * 16 + 5];
    let lip = layout[0x76 * 16];
    let west = layout[0x54 * 16 + 4];
    let east = layout[0x55 * 16 + 7];
    let side = 1 + grain % 2;
    let water = 0x14;
    let (rows, _) = block.as_chunks::<4>();
    match id {
        0x58 if rows == [[west, water, water, water]; 4] => {
            block[side * 4] = chips;
            block[side * 4 + 1] = west;
        }
        0x59 if rows == [[water, water, water, east]; 4] => {
            block[side * 4 + 3] = chips;
            block[side * 4 + 2] = east;
        }
        0x76 if block[..4] == [lip; 4] && block[4..] == [water; 12] => {
            block[side] = chips;
            block[side + 4] = lip;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{bedding, canopy, meadow, scatter};

    #[test]
    fn lowered_pines_keep_whole_crowns_and_roots() {
        let original = std::array::from_fn(|i| i as u8);
        let mut pair = original;
        canopy(&mut pair, 16);
        assert_eq!(pair[..2], original[12..14]);
        assert_eq!(pair[4..6], original[..2]);
        assert_eq!(pair[8..], original[8..]);
        for row in 0..4 {
            assert_eq!(
                pair[4 * row + 2..4 * row + 4],
                original[4 * row + 2..4 * row + 4]
            );
        }
    }

    #[test]
    fn fields_keep_their_home_palette_across_the_snowline() {
        assert_eq!(meadow("mn_tamarack_thaw", 3), (1, 2, 3));
        assert_eq!(meadow("mn_tamarack_thaw", 136), (134, 135, 136));
        assert_eq!(meadow("mn_prairie_kanto", 129), (49, 128, 129));
    }

    #[test]
    fn stone_details_only_use_available_glyphs() {
        for seed in 0..24 {
            let mut cliff = [60; 16];
            scatter(&mut cliff, &[], seed);
            assert_eq!(cliff, [60; 16]);
            scatter(&mut cliff, &[220], seed);
            assert!(cliff.contains(&60) && cliff.contains(&220));
            bedding(&mut cliff, seed);
            assert!(cliff.into_iter().all(|n| matches!(n, 60 | 220)));
        }
    }
}
