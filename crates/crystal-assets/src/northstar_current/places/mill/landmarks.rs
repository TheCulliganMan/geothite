//! Native bell frame and split flour sack for the ends of the mill trails.
use anyhow::{Context, Result, ensure};

use crate::minnesota_pokemon_pixel_art::bitplanes;
use crate::{CompiledGamePack, native_tile_png};

const BELL: [&[u8; 16]; 16] = [
    b"0000000330000000",
    b"0033333333333300",
    b"0311111211111230",
    b"0032333333332300",
    b"0032303223032300",
    b"0033031112303300",
    b"0030310111230300",
    b"0030310111230300",
    b"0030311112230300",
    b"0033122222223300",
    b"0033333333333300",
    b"0032000323002300",
    b"0032000030002300",
    b"0033000320003300",
    b"0122100220012210",
    b"0011100000001100",
];
const FLOUR: [&[u8; 16]; 16] = [
    b"0000033033000000",
    b"0000311312300000",
    b"0000031123000000",
    b"0000033333000000",
    b"0000310112300000",
    b"0003100111223000",
    b"0031000121122300",
    b"0031012121222300",
    b"0031011222122300",
    b"0031100121233300",
    b"0031111212300300",
    b"0032111123000020",
    b"0033222221000002",
    b"0123333320010010",
    b"0011111100100100",
    b"0000000000000000",
];

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<[u16; 2]> {
    let bank = "mn_winter_grand_rapids";
    let def = pack
        .data
        .tilesets
        .get_mut(bank)
        .context("Grand Rapids tiles")?;
    let files = &mut pack.runtime_files;
    let path = format!("data/tilesets/{bank}_metatiles.bin");
    let mut layout = files.remove(&path).context("mill metatiles")?;
    let graphics = files
        .get_mut(&format!("gfx/tilesets/{bank}.2bpp"))
        .context("mill sheet")?;
    ensure!(
        graphics.len() == 256 * 16 && def.palette_map.len() == 256 && layout.len() == 145 * 16,
        "mill sheet capacity"
    );
    let mut result = [0; 2];
    for (id, (first, art)) in result.iter_mut().zip([(0xeb_u8, BELL), (0xef, FLOUR)]) {
        let start = usize::from(first);
        let blank = &mut graphics[start * 16..(start + 4) * 16];
        ensure!(
            blank.iter().all(|v| *v == 0) && (first..first + 4).all(|g| !layout.contains(&g)),
            "occupied mill glyphs"
        );
        let pixels = art
            .into_iter()
            .flatten()
            .map(|v| v - b'0')
            .collect::<Vec<_>>();
        blank.copy_from_slice(&bitplanes(&pixels, 16, 16));
        def.palette_map[start..start + 4].fill(13);
        // Snow under the artwork. The three remaining quadrants stay open.
        let mut block: [u8; 16] = layout[32..48].try_into()?;
        for (offset, glyph) in [0, 1, 4, 5].into_iter().zip(first..first + 4) {
            block[offset] = glyph;
        }
        *id = u16::from(u8::try_from(layout.len() / 16)?);
        let shape = def
            .collision
            .get("45")
            .context("mill post collision")?
            .clone();
        ensure!(
            def.collision.insert(format!("{id:02x}"), shape).is_none(),
            "occupied mill post"
        );
        layout.extend(block);
    }
    let png = native_tile_png::from_2bpp(graphics)?;
    files.insert(format!("gfx/tilesets/{bank}.png"), png);
    files.insert(path, layout);
    files.insert(
        format!("data/tilesets/{bank}.json"),
        serde_json::to_vec(&def.collision)?,
    );
    files.insert(
        format!("data/tilesets/{bank}_palette_map.json"),
        serde_json::to_vec(&def.palette_map)?,
    );
    Ok(result)
}
