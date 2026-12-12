//! Native shore, decking and changeable fixtures for the rescue maps.
//! The new banks reuse animated water and the existing pier planks.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};

use super::{Atlas, Sheet};
use crate::{CompiledGamePack, MapModule};

/// Carry the room materials into both sides of a scripted block swap.
/// Reuse glyphs already allocated in that room. Keeping the original IDs
/// lets Continue and physical re-entry select exactly the same drawings.
pub(super) fn fixtures(
    pack: &CompiledGamePack,
    name: &str,
    atlas: &Atlas,
    sheet: &mut Sheet,
) -> Result<()> {
    let owner = match name {
        "mn_verdigrim_intake" => "MnBoundaryIntake",
        "mn_echo_shelter" => "MnBoundaryWatersSurveyShelter",
        _ => return Ok(()),
    };
    ensure!(
        pack.data
            .maps
            .values()
            .all(|map| map.attributes.tileset_name != name || map.id == owner),
        "rescue fixtures need a private sheet"
    );
    // A quadrant is one 16px walking cell. Keep the radio indicators, the
    // hatch ladder, the broken line and every live control face intact.
    let mut quadrant = |id: usize, q: usize, key: &str| -> Result<()> {
        let tile = atlas.motifs.get(key).context("missing fixture art")?;
        let start = 16 * id + 8 * (q / 2) + 2 * (q % 2);
        let width = tile.colors.first().context("empty fixture")?.len();
        ensure!(width > 0, "empty fixture row");
        for y in 0..2 {
            for x in 0..2 {
                // A single conduit repeats across the radio backboard.
                let col = x % width;
                let ink = tile
                    .colors
                    .get(y)
                    .and_then(|row| row.chars().nth(col))
                    .context("incomplete fixture")?;
                let glyph = sheet
                    .added
                    .get(&(tile.glyph(col, y), ink))
                    .context("fixture missing from room")?;
                *sheet
                    .layout
                    .get_mut(start + 4 * y + x)
                    .context("missing fixture block")? = *glyph;
            }
        }
        Ok(())
    };
    if name == "mn_verdigrim_intake" {
        // The pen opens west through the barred face, then south into
        // the bypass. Block 7 is also restored under the retreating actor.
        for q in 0..4 {
            quadrant(7, q, "seafoam")?;
            quadrant(0x19, q, if q < 2 { "screen" } else { "tread" })?;
        }
        quadrant(0x46, 3, "seafoam")?;
    } else {
        for q in [0, 1] {
            quadrant(6, q, "conduit")?;
            quadrant(9, q, "conduit")?;
            quadrant(11, q, "tread")?;
            quadrant(11, 2 + q, "survey-case")?;
        }
        for q in [0, 2, 3] {
            quadrant(10, q, "cedar-sill")?;
        }
    }
    Ok(())
}

/// Apply the last eight-pixel details before the sheet allocates new blocks.
/// Every patch retains the four collision quadrants of the underlying block.
pub(super) fn trim(
    room: &MapModule,
    layout: &[u8],
    edits: &mut BTreeMap<usize, [u8; 16]>,
) -> Result<()> {
    let camp = room.id == "MnBoundaryWaters";
    if !camp && room.id != "MnGrandMarais" {
        return Ok(());
    }
    let width = usize::from(room.attributes.width);
    let blocks = layout.as_chunks::<16>().0;
    ensure!(
        blocks.len() > if camp { 0x86 } else { 0x7a },
        "incomplete shoreline sheet"
    );
    let mut patch = |x: usize, y: usize, expected: u16, rows: [&str; 4]| -> Result<()> {
        let index = y * width + x;
        ensure!(
            x < width && room.blocks.get(index) == Some(&expected),
            "moved shoreline drawing at {x},{y}"
        );
        let original = blocks
            .get(usize::from(expected))
            .context("missing shoreline source")?;
        let block = edits.entry(index).or_insert(*original);
        for (j, row) in rows.iter().enumerate() {
            ensure!(row.len() == 4, "shoreline trim width");
            for (i, mark) in row.bytes().enumerate() {
                block[j * 4 + i] = match mark {
                    b'.' => continue,
                    b'~' => blocks[0x35][0],
                    b'-' => blocks[0x76][0],
                    b'<' => blocks[0x54][4],
                    b'>' => blocks[0x55][7],
                    b'(' => blocks[0x54][0],
                    b')' => blocks[0x55][3],
                    b'/' => blocks[0x79][0],
                    b'\\' => blocks[0x7a][3],
                    b'o' => blocks[10][5],
                    b'a'..=b'd' if camp => blocks[0x86][4 + usize::from(mark - b'a')],
                    b'e' | b'f' if camp => blocks[0x86][8 + usize::from(mark - b'e')],
                    _ => anyhow::bail!("unknown shore detail"),
                };
            }
        }
        if rows.iter().any(|row| row.contains('~')) {
            let water = blocks[0x35][0];
            for q in [0, 2, 8, 10] {
                ensure!(
                    [q, q + 1, q + 4, q + 5].iter().any(|&i| block[i] == water),
                    "shore covers a swimming cell at {x},{y}"
                );
            }
        }
        Ok(())
    };
    if camp {
        // Clasp the landing to the real door (43,19). The left half of the
        // block below is a sign, so the boardwalk bends around it on the right.
        patch(21, 10, 1, ["..ab", "..ef", "..ab", "..ef"])?;
        patch(22, 10, 1, ["....", "....", "cd..", "ef.."])?;
        patch(21, 11, 0x45, ["..ab", "..ef", "..ab", "..ef"])?;
        patch(22, 11, 1, ["cd..", "ef..", "cd..", "ef.."])?;
        patch(21, 12, 0x85, ["..ab", "..ef", "....", "...."])?;
        patch(22, 12, 0x86, ["cd..", "ef..", "....", "...."])?;
        // Distinct coves flanking the long dock. Lower banks tuck under the
        // trees and the dockhead retains an unbroken strip of open water.
        patch(2, 2, 0x54, ["o(--", "<~~~", "<~~~", "<~~~"])?;
        patch(3, 2, 0x7a, ["--\\~", "~~~~", "~~~~", "~~~~"])?;
        patch(8, 2, 0x76, ["-oo-", "~/\\~", "~~~~", "~~~~"])?;
        patch(11, 2, 0x55, ["--)o", "~~~>", "~~~>", "~~~>"])?;
        patch(12, 3, 0x55, ["--)o", "~~~>", "~~~>", "~~~>"])?;
        patch(1, 4, 0x54, ["o(--", "<~~~", "<~~~", "<~~~"])?;
        patch(1, 6, 0x58, ["<~~~", "<~~~", "<~~~", "o<~~"])?;
        patch(2, 9, 0x58, ["<~~~", "<~~~", "<~~~", "o<~~"])?;
        patch(5, 10, 0x35, ["~~~~", "~~~~", "~~~>", "~~>o"])?;
    } else {
        // Two reef tips, a flared western cove and the stone sill below the light.
        patch(4, 10, 0x54, ["o(--", "<~~~", "<~~~", "<~~~"])?;
        patch(6, 9, 0x79, ["</~~", "/~~~", "~~~~", "~~~~"])?;
        patch(6, 8, 0x54, ["o(--", "<~~~", "<~~~", "<~~~"])?;
        patch(11, 8, 0x76, ["---o", "~~~\\", "~~~~", "~~~~"])?;
        patch(12, 8, 0x55, ["--)o", "~~~>", "~~~>", "~~~>"])?;
        patch(12, 9, 0x59, ["~~~>", "~~~>", "~~~>", "~~>o"])?;
        patch(6, 15, 0x7a, ["~~\\-", "~~~~", "~~~~", "~~~~"])?;
        patch(7, 15, 0x76, ["---o", "~~~\\", "~~~~", "~~~~"])?;
        patch(8, 15, 0x76, ["o---", "/~~~", "~~~~", "~~~~"])?;
        patch(9, 15, 0x76, ["---o", "~~~\\", "~~~~", "~~~~"])?;
        patch(10, 15, 0x76, ["-oo-", "~/\\~", "~~~~", "~~~~"])?;
        patch(11, 15, 0x76, ["---o", "~~~\\", "~~~~", "~~~~"])?;
        patch(13, 16, 0x76, ["o---", "/~~~", "~~~~", "~~~~"])?;
        patch(17, 16, 0x76, ["-oo-", "~/\\~", "~~~~", "~~~~"])?;
    }
    Ok(())
}
