//! Two hand-drawn 16×16 menu poses for each species without a walking bank.
//! A second column replaces that scanline in pose two. The shared one-pixel
//! contour leaves the remaining border transparent, even on the widest art.

use anyhow::{Context, Result, ensure};

use crate::CompiledGamePack;
use crate::minnesota_pokemon_pixel_art;
use crate::northstar_field_sprites;
use crate::northstar_regional_roster::RegionalRoster;

const DRAWINGS: &str =
    include_str!("../../../planning/minnesota/pokemon/sprites/northstar-v01/party-icons.txt");

pub(crate) fn apply(pack: &mut CompiledGamePack) -> Result<()> {
    let files = &mut pack.runtime_files;
    let mut missing = RegionalRoster::current()?.allowed;
    missing.retain(|id| {
        let token = id.to_ascii_lowercase();
        !files.contains_key(&format!("gfx/pokemon/{token}/overworld.2bpp"))
    });
    for block in DRAWINGS.replace("\r\n", "\n").trim().split("\n\n") {
        let (id, rows) = block.split_once('\n').context("party icon heading")?;
        ensure!(missing.remove(id), "unexpected party icon {id}");
        let root = format!("gfx/pokemon/{}", id.to_ascii_lowercase());
        let normal = files
            .get(&format!("{root}/normal.gbcpal"))
            .context("normal inks")?;
        let shiny = files
            .get(&format!("{root}/shiny.pal"))
            .context("shiny inks")?;
        let assets = [
            (
                "party.2bpp",
                draw(rows).with_context(|| format!("icon {id}"))?,
            ),
            (
                "party.gbcpal",
                northstar_field_sprites::field_palette(normal)?,
            ),
            ("party-shiny.gbcpal", shiny_palette(shiny)?),
        ];
        for (file, bytes) in assets {
            ensure!(
                files.insert(format!("{root}/{file}"), bytes).is_none(),
                "duplicate icon {id}"
            );
        }
    }
    ensure!(missing.is_empty(), "missing party icons for {missing:?}");
    Ok(())
}

fn shiny_palette(text: &[u8]) -> Result<Vec<u8>> {
    let mut bytes = 0x7fff_u16.to_le_bytes().to_vec();
    for row in std::str::from_utf8(text)?.lines() {
        let values = row
            .strip_prefix("RGB ")
            .context("expected RGB")?
            .split(',')
            .map(|value| value.trim().parse::<u16>())
            .collect::<Result<Vec<_>, _>>()?;
        ensure!(
            values.len() == 3 && values.iter().all(|v| *v < 32),
            "expected RGB555 triple"
        );
        let word = values[0] | (values[1] << 5) | (values[2] << 10);
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend([0, 0]);
    northstar_field_sprites::field_palette(&bytes)
}

fn draw(rows: &str) -> Result<Vec<u8>> {
    let height = rows.lines().count();
    let width = rows
        .split_whitespace()
        .map(str::len)
        .max()
        .context("empty icon")?;
    ensure!(height <= 12 && width <= 12, "icon exceeds 12×12 interior");
    let mut pixels = [0; 512];
    for (y, line) in rows.lines().enumerate() {
        let mut poses = line.split_whitespace();
        let first = poses.next().context("missing row")?;
        let second = poses.next().unwrap_or(first);
        ensure!(poses.next().is_none(), "expected at most two poses");
        for (index, row) in [first, second].into_iter().enumerate() {
            let offset = index * 256 + (14 - height + y) * 16 + (16 - width) / 2;
            for (x, ink) in row.bytes().enumerate() {
                pixels[offset + x] = match ink {
                    b'.' => 0,
                    b'1' => 1,
                    b'2' => 2,
                    b'#' => 3,
                    _ => anyhow::bail!("unknown party ink"),
                };
            }
        }
    }
    for (i, ink) in pixels.into_iter().enumerate() {
        if ink != 0 {
            for j in [i - 16, i - 1, i + 1, i + 16] {
                if pixels[j] == 0 {
                    pixels[j] = 3;
                }
            }
        }
    }
    ensure!(pixels[..256] != pixels[256..], "identical party poses");
    Ok(minnesota_pokemon_pixel_art::bitplanes(&pixels, 16, 32))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{DRAWINGS, draw};

    #[test]
    fn party_drawings_have_unique_native_poses() {
        let mut poses = BTreeSet::new();
        for block in DRAWINGS.replace("\r\n", "\n").trim().split("\n\n") {
            let (name, rows) = block.split_once('\n').expect("icon source");
            let bytes = draw(rows).expect("two frames");
            assert_eq!(bytes.len(), 128);
            for &pose in bytes.as_chunks::<64>().0 {
                assert!(poses.insert(pose), "duplicate pose for {name}");
            }
        }
        assert_eq!(poses.len(), 86);
    }
}
