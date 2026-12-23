//! Extend the Mothlight frontage onto an actual, navigable Superior shoreline.
//! Keep every existing map coordinate and event index fixed; only add landward
//! viewpoints and an eastward water strip outside the original footprint.
use anyhow::{Context, Result, ensure};
use std::collections::BTreeSet;

use crate::{CompiledGamePack, TilesetDefinition, authored_town_publication, native_tile_png};

const ROOM: &str = "MnMaraisCedarApproach";
const BANK: &str = "mn_mothlight_exterior";
const DONOR: &str = "mn_north_shore";
const OLD_WIDTH: usize = 20;
const WIDTH: usize = 25;
const HEIGHT: usize = 12;
// Native rock corners/edge, open lake, and outer boundary buoys. These were
// present (but visually blank) in the private lodge bank's retained prefix.
const COAST: [u8; 11] = [
    0x30, 0x31, 0x32, 0x35, 0x36, 0x38, 0x39, 0x3a, 0x54, 0x58, 0x79,
];

/// Apply the lakefront to the current published lodge map. The caller owns the
/// release manifest, final pack identity and exact save compatibility policy.
/// All old walkable squares and event locations remain at their old coordinates.
/// The closed, surfable lake edge adds no new map transition.
///
/// # Errors
/// Requires the existing compact lodge bank and matching native shore donors.
/// Rejects a changed shore reservation, unrelated shared atlas or occupied land.
pub fn install_marais_coast(pack: &mut CompiledGamePack) -> Result<()> {
    let mut room = pack.data.maps.get(ROOM).context(ROOM)?.clone();
    ensure!(
        room.attributes.tileset_name == BANK
            && usize::from(room.attributes.width) == OLD_WIDTH
            && usize::from(room.attributes.height) == HEIGHT
            && room.blocks.len() == OLD_WIDTH * HEIGHT
            && room.events.warps.len() == 12
            && pack
                .data
                .maps
                .values()
                .filter(|r| r.attributes.tileset_name == BANK)
                .count()
                == 1,
        "expected the private Mothlight frontage"
    );
    ensure!(
        room.attributes.connections.len() == 2
            && room
                .attributes
                .connections
                .iter()
                .any(|c| c.direction == "west" && c.target_map == "MnR12C00R01" && c.offset == 4)
            && room
                .attributes
                .connections
                .iter()
                .any(|c| c.direction == "south"
                    && c.target_map == "MnGrandMarais"
                    && c.offset == 4),
        "unexpected Cedar connections"
    );
    // The lodge, stairs, signs, all path/grass and existing warp positions
    // stay exactly where they are. Widen only the eastern water side.
    let old = room.blocks.clone();
    let mut next = vec![0x35; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        next[y * WIDTH..y * WIDTH + OLD_WIDTH]
            .copy_from_slice(&old[y * OLD_WIDTH..(y + 1) * OLD_WIDTH]);
        next[y * WIDTH + WIDTH - 1] = 0x36;
    }
    let edits = [
        (19, 1, 0x54),
        (19, 2, 0x58),
        (19, 3, 0x58),
        (19, 4, 0x58),
        (19, 5, 0x58),
        (19, 6, 0x58),
        (19, 7, 0x58),
        (18, 8, 0x54),
        (19, 8, 0x79),
        (17, 8, 0x01),
        (17, 9, 0x54),
        (18, 9, 0x79),
        (19, 9, 0x35),
        (17, 10, 0x58),
        (18, 10, 0x35),
        (19, 10, 0x35),
        (17, 11, 0x38),
        (18, 11, 0x39),
        (19, 11, 0x39),
    ];
    for (x, y, block) in edits {
        ensure!(
            old[y * OLD_WIDTH + x] == 5,
            "lakefront would change existing non-forest at {x},{y}"
        );
        next[y * WIDTH + x] = block;
    }
    for x in OLD_WIDTH..WIDTH {
        next[x] = match x {
            OLD_WIDTH => 0x30,
            24 => 0x32,
            _ => 0x31,
        };
        next[(HEIGHT - 1) * WIDTH + x] = if x == WIDTH - 1 { 0x3a } else { 0x39 };
    }
    // All changed original cells were solid pine. Validate that no NPC,
    // interaction, warp or scripted scene was occupying any of those squares.
    for y in 0..HEIGHT {
        for x in 0..OLD_WIDTH {
            if next[y * WIDTH + x] == old[y * OLD_WIDTH + x] {
                continue;
            }
            let cell = |tx: u16, ty: u16| usize::from(tx) / 2 == x && usize::from(ty) / 2 == y;
            ensure!(
                !room.events.warps.iter().any(|w| cell(w.x, w.y))
                    && !room.events.bg_events.iter().any(|e| cell(e.x, e.y))
                    && !room.events.coord_events.iter().any(|e| cell(e.x, e.y))
                    && !room.objects.iter().any(|o| cell(o.x, o.y)),
                "occupied Cedar forest at {x},{y}"
            );
        }
    }
    restore_coast_art(pack)?;
    room.attributes.width = WIDTH.try_into()?;
    room.blocks = next;
    authored_town_publication::replace(pack, room)?;
    // Check real global placement rather than moving a neighboring map or
    // altering the offset of an existing seam to hide an overlap.
    crate::compact_superior_geography_validation::validate_outdoor_placements(pack)
}

fn slot(glyph: u8, definition: &TilesetDefinition, sheet: &[u8]) -> Result<(usize, u8)> {
    let p = *definition
        .palette_map
        .get(usize::from(glyph))
        .context("coastal palette")?;
    let i = if p & 8 != 0 {
        usize::from(glyph & 127) + sheet.len() / 32
    } else {
        usize::from(glyph)
    };
    ensure!(
        (i + 1) * 16 <= sheet.len(),
        "coastal glyph bank outside sheet"
    );
    Ok((i, p & 7))
}

fn restore_coast_art(pack: &mut CompiledGamePack) -> Result<()> {
    // Copy actual native pixels and palette indices from the warm coast, not
    // hard-coded RGB art. Thus morning/day/night and runtime water animation
    // see the same art family, while existing lodge pixels remain untouched.
    let atlas_path = format!("data/tilesets/{BANK}_metatiles.bin");
    let graphics_path = format!("gfx/tilesets/{BANK}.2bpp");
    let mut atlas = pack
        .runtime_files
        .get(&atlas_path)
        .context("private Cedar atlas")?
        .clone();
    let mut graphics = pack
        .runtime_files
        .get(&graphics_path)
        .context("private Cedar glyphs")?
        .clone();
    let mut tiles = pack.data.tilesets[BANK].clone();
    let donor_atlas = &pack.runtime_files[&format!("data/tilesets/{DONOR}_metatiles.bin")];
    let donor_graphics = &pack.runtime_files[&format!("gfx/tilesets/{DONOR}.2bpp")];
    let donor = &pack.data.tilesets[DONOR];
    ensure!(
        graphics.len() == 256 * 16 && tiles.palette_map.len() == 256,
        "private Cedar bank size"
    );
    let mut used: BTreeSet<u8> = atlas.iter().copied().collect();
    for b in COAST {
        let start = usize::from(b) * 16;
        ensure!(
            atlas[start..start + 16].iter().all(|&g| g == atlas[0]),
            "coast art already occupies private block {b:02x}"
        );
        let key = format!("{b:02x}");
        ensure!(
            tiles.collision.get(&key) == donor.collision.get(&key),
            "shore collision differs at {b:02x}"
        );
        for i in start..start + 16 {
            let (from, p) = slot(donor_atlas[i], donor, donor_graphics)?;
            let pixels = &donor_graphics[from * 16..(from + 1) * 16];
            let mut found = None;
            for &g in &used {
                let (to, c) = slot(g, &tiles, &graphics)?;
                if c == p && &graphics[to * 16..(to + 1) * 16] == pixels {
                    found = Some(g);
                    break;
                }
            }
            let g = match found {
                Some(g) => g,
                None => {
                    let g = (0..=255u8)
                        .find(|g| !used.contains(g))
                        .context("private Cedar glyph capacity")?;
                    let to = usize::from(g);
                    graphics[to * 16..(to + 1) * 16].copy_from_slice(pixels);
                    tiles.palette_map[to] = p | if g >= 128 { 8 } else { 0 };
                    used.insert(g);
                    g
                }
            };
            atlas[i] = g;
        }
    }
    let png = native_tile_png::from_2bpp(&graphics)?;
    pack.runtime_files.insert(atlas_path, atlas);
    pack.runtime_files.insert(graphics_path, graphics);
    pack.runtime_files
        .insert(format!("gfx/tilesets/{BANK}.png"), png);
    pack.runtime_files.insert(
        format!("data/tilesets/{BANK}_palette_map.json"),
        serde_json::to_vec(&tiles.palette_map)?,
    );
    pack.data.tilesets.insert(BANK.into(), tiles);
    Ok(())
}
