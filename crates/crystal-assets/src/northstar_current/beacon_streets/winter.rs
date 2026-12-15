//! Native winter ground on two private town sheets. Preserve the original
//! medallions, signposts, roofs, animation slots and 3D terrain addresses.

use anyhow::{Context, Result, ensure};

use crate::northstar_echoes_art::{self, Sheet};
use crate::{CompiledGamePack, minnesota_pokemon_pixel_art};

type Drawing = [&'static [u8; 16]; 16];

const PLANKS: Drawing = [
    b"1111111311111111",
    b"2222222322222222",
    b"1222212312222222",
    b"2222222322122222",
    b"2222222322222222",
    b"2222222222222222",
    b"2222222322222222",
    b"3333333333333333",
    b"1111111111111113",
    b"2222222222222223",
    b"2222222222222213",
    b"2222222222222223",
    b"2211122222212223",
    b"2222222222222223",
    b"2222222222222223",
    b"3333333333333333",
];

// Two tiny paw prints in a drift. The other three quarters are bare snow.
const TRACKS: Drawing = [
    b"1111111111111111",
    b"1111111111111111",
    b"1111111111111111",
    b"1111111111121111",
    b"1111111111212111",
    b"1111111111131111",
    b"1111111111333111",
    b"1111111111111111",
    b"1111111111111111",
    b"1111211111111111",
    b"1112121111111111",
    b"1111311111111111",
    b"1113331111111111",
    b"1111111111111111",
    b"1111111111111111",
    b"1111111111111111",
];

// Paired grooves on the way to the ski guide.
const SKI_RUN: Drawing = [
    b"1111111111111111",
    b"1111111121111111",
    b"1111111111111111",
    b"2222222212222222",
    b"1121111111111111",
    b"1111111111111111",
    b"1111111111111111",
    b"1111111111111111",
    b"1111111111111111",
    b"1111111111111111",
    b"1111111111111121",
    b"2221222222222222",
    b"1111111111111111",
    b"1111111111211111",
    b"1111111111111111",
    b"1111111111111111",
];

const SNOW: [[u8; 3]; 3] = [[235, 246, 253], [158, 192, 211], [77, 121, 144]];
const CEDAR: [[u8; 3]; 3] = [[222, 194, 161], [194, 154, 117], [149, 114, 91]];

pub(super) fn install(pack: &mut CompiledGamePack) -> Result<()> {
    for (id, bank) in [
        ("MnGrandRapids", "mn_winter_grand_rapids"),
        ("MnInternationalFalls", "mn_international_falls"),
    ] {
        let town = pack.data.maps.get(id).context(id)?;
        ensure!(town.attributes.tileset_name == bank, "winter sheet in {id}");
        let mut sheet = Sheet::private_room(pack, town)?;
        let planks = quadrant(&mut sheet, PLANKS, CEDAR)?;
        sheet.set_variant(6, 6, repeat(planks))?;
        let path = format!("data/tilesets/{bank}_metatiles.bin");
        let layout = pack.runtime_files.get(&path).context("winter snow")?;
        let snow_id = if id == "MnGrandRapids" { 2 } else { 0x80 };
        let mut snow = *layout
            .as_chunks::<16>()
            .0
            .get(snow_id)
            .context("snow block")?;
        if id == "MnGrandRapids" {
            let [a, b, c, d] = quadrant(&mut sheet, TRACKS, SNOW)?;
            [snow[8], snow[9], snow[12], snow[13]] = [a, b, c, d];
        } else {
            let [a, b, c, d] = quadrant(&mut sheet, SKI_RUN, SNOW)?;
            snow[4..12].copy_from_slice(&[a, b, a, b, c, d, c, d]);
        }
        sheet.set_variant(7, 7, snow)?;
        northstar_echoes_art::write_sheet(pack, bank, sheet)?;
    }
    Ok(())
}

fn quadrant(sheet: &mut Sheet, drawing: Drawing, colors: [[u8; 3]; 3]) -> Result<[u8; 4]> {
    let pixels = drawing
        .into_iter()
        .flatten()
        .map(|v| v - b'0')
        .collect::<Vec<_>>();
    let bytes = minnesota_pokemon_pixel_art::bitplanes(&pixels, 16, 16);
    let mut glyphs = [0; 4];
    for (glyph, tile) in glyphs.iter_mut().zip(bytes.as_chunks::<16>().0) {
        *glyph = sheet.colored_glyph(*tile, colors)?;
    }
    Ok(glyphs)
}

fn repeat([a, b, c, d]: [u8; 4]) -> [u8; 16] {
    [a, b, a, b, c, d, c, d, a, b, a, b, c, d, c, d]
}
