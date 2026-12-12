//! Original, palette-limited lodge art assembled into private native tile banks.
use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::{CompiledGamePack, CompiledTilesetExtension, TilesetDefinition, native_tile_png};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Atlas {
    tileset: String,
    source: String,
    retained: Vec<u8>,
    stamps: Vec<Stamp>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stamp {
    name: String,
    rows: Vec<String>,
    palettes: [String; 4],
    collision: [String; 4],
}

fn atlases() -> Result<[Atlas; 3]> {
    let sheets: [Atlas; 3] = serde_json::from_slice(include_bytes!(
        "../../../planning/minnesota/landmarks/mothlight-lodge/art.json"
    ))?;
    for name in ["mn_mothlight", "mn_mothlight_loft", "mn_mothlight_exterior"] {
        ensure!(sheets.iter().any(|s| s.tileset == name), "missing {name}");
    }
    Ok(sheets)
}

fn install_palettes(pack: &mut CompiledGamePack) {
    let palette = include_str!("../../../planning/minnesota/landmarks/mothlight-lodge/hall.pal")
        .replace("\r\n", "\n");
    for name in ["mn_mothlight", "mn_mothlight_loft"] {
        pack.runtime_files.insert(
            format!("gfx/tilesets/{name}.pal"),
            palette.as_bytes().to_vec(),
        );
    }
}

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    for atlas in atlases()? {
        let sheet = compile_atlas(pack, &atlas, &atlas.source)?;
        crate::insert_compiled_tileset_extension(pack, sheet)?;
    }
    install_palettes(pack);
    Ok(())
}

/// Rebuild the existing private banks from their own retained terrain. The
/// shared shore and house banks have grown since the original lodge release.
pub(super) fn refresh(pack: &mut CompiledGamePack) -> Result<()> {
    for atlas in atlases()? {
        let name = &atlas.tileset;
        let sheet = compile_atlas(pack, &atlas, name).with_context(|| format!("rebuild {name}"))?;
        for (path, bytes) in [
            (
                format!("data/tilesets/{name}.json"),
                serde_json::to_vec(&sheet.definition.collision)?,
            ),
            (
                format!("data/tilesets/{name}_palette_map.json"),
                serde_json::to_vec(&sheet.definition.palette_map)?,
            ),
            (
                format!("data/tilesets/{name}_metatiles.bin"),
                sheet.metatiles,
            ),
            (format!("gfx/tilesets/{name}.png"), sheet.tile_graphics_png),
            (
                format!("gfx/tilesets/{name}.2bpp"),
                sheet.tile_graphics_2bpp,
            ),
        ] {
            pack.runtime_files.insert(path, bytes);
        }
        pack.data
            .tilesets
            .insert(sheet.tileset_id, sheet.definition);
    }
    install_palettes(pack);
    Ok(())
}

fn compile_atlas(
    pack: &CompiledGamePack,
    atlas: &Atlas,
    source: &str,
) -> Result<CompiledTilesetExtension> {
    // These are native block addresses in layout.json, independent of the
    // number of authored stamps following each retained prefix.
    let first_stamp = if atlas.tileset == "mn_mothlight_exterior" {
        0x88
    } else {
        0x40
    };
    let files = &pack.runtime_files;
    let old = files
        .get(&format!("data/tilesets/{source}_metatiles.bin"))
        .and_then(|bytes| bytes.get(..first_stamp * 16))
        .context("lodge source metatiles")?;
    let gfx = files
        .get(&format!("gfx/tilesets/{source}.2bpp"))
        .context("lodge source glyphs")?;
    let original = pack
        .data
        .tilesets
        .get(source)
        .context("lodge source collision")?;
    let mut collision = BTreeMap::new();
    for block in 0..first_stamp {
        let key = format!("{block:02x}");
        let cells = original
            .collision
            .get(&key)
            .context("lodge terrain collision")?;
        collision.insert(key, cells.clone());
    }
    let mut glyphs = BTreeMap::<(Vec<u8>, u8), u8>::new();
    let mut graphics = Vec::new();
    let mut palettes = vec![0; 256];
    let mut intern = |bytes: Vec<u8>, palette: u8| -> Result<u8> {
        let key = (bytes, palette);
        if let Some(&id) = glyphs.get(&key) {
            return Ok(id);
        }
        let id = u8::try_from(glyphs.len()).context("lodge exceeds 256 native glyphs")?;
        graphics.extend(&key.0);
        palettes[usize::from(id)] = palette | if id >= 128 { 8 } else { 0 };
        glyphs.insert(key, id);
        Ok(id)
    };
    // Unused blocks are solid shadow, including indoor camera borders.
    let blank = intern(vec![255; 16], 0)?;
    let mut metatiles = vec![blank; old.len()];
    for &block in &atlas.retained {
        ensure!(
            usize::from(block) < first_stamp,
            "invalid retained lodge block"
        );
        for i in 0..16 {
            let id = usize::from(old[usize::from(block) * 16 + i]);
            let p = *original
                .palette_map
                .get(id)
                .context("lodge source palette")?;
            let slot = if p & 8 != 0 {
                (id & 127) + gfx.len() / 32
            } else {
                id
            };
            let glyph = gfx
                .get(slot * 16..slot * 16 + 16)
                .context("lodge source glyph")?;
            metatiles[usize::from(block) * 16 + i] = intern(glyph.to_vec(), p & 7)?;
        }
    }
    for stamp in &atlas.stamps {
        ensure!(
            stamp.rows.len() == 32
                && stamp.rows.iter().all(|r| r.len() == 32)
                && stamp.palettes.iter().all(|r| r.len() == 4),
            "invalid stamp {}",
            stamp.name
        );
        let block = metatiles.len() / 16;
        ensure!(block < 256, "lodge exceeds native metatiles");
        for cell in 0..16 {
            let mut bytes = vec![0_u8; 16];
            for y in 0..8 {
                for x in 0..8 {
                    let shade = stamp.rows[cell / 4 * 8 + y].as_bytes()[cell % 4 * 8 + x];
                    ensure!((b'0'..=b'3').contains(&shade), "invalid lodge pigment");
                    bytes[2 * y] |= ((shade - b'0') & 1) << (7 - x);
                    bytes[2 * y + 1] |= ((shade - b'0') >> 1) << (7 - x);
                }
            }
            let pigment = stamp.palettes[cell / 4].as_bytes()[cell % 4];
            ensure!((b'0'..=b'7').contains(&pigment), "invalid lodge palette");
            let p = pigment - b'0';
            metatiles.push(intern(bytes, p)?);
        }
        collision.insert(format!("{block:02x}"), stamp.collision.to_vec());
    }
    graphics.resize(4096, 0);
    Ok(CompiledTilesetExtension {
        manifest_id: format!("mothlight-{}-v2", atlas.tileset),
        tileset_id: atlas.tileset.clone(),
        behavior_source_tileset_id: None,
        definition: TilesetDefinition {
            collision,
            palette_map: palettes,
        },
        metatiles,
        tile_graphics_png: native_tile_png::from_2bpp(&graphics)?,
        tile_graphics_2bpp: graphics,
    })
}
