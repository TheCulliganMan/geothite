//! Decode the same authored color grids for pack publication and legacy clients.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

const POSES: [&str; 6] = [
    "down_idle",
    "up_idle",
    "left_idle",
    "down_step",
    "up_step",
    "left_step",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Portrait {
    id: String,
    palette: Vec<String>,
    battle_rows: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    id: String,
    palette: Vec<String>,
    overworld_frames: [Frame; 6],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    pose: String,
    rows: Vec<String>,
}

fn palette(colors: &[String], limit: usize) -> Result<Vec<[u8; 4]>> {
    ensure!((2..=limit).contains(&colors.len()), "invalid palette size");
    let mut inks = Vec::with_capacity(colors.len());
    for color in colors {
        let hex = color.strip_prefix('#').context("expected #RRGGBB")?;
        ensure!(
            hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid color {color}"
        );
        let [_, r, g, b] = u32::from_str_radix(hex, 16)?.to_be_bytes();
        inks.push([r, g, b, 255]);
    }
    // Reserve index zero for transparency. Opaque white is a valid visible ink.
    inks[0] = [0; 4];
    Ok(inks)
}

fn pixels(rows: &[String], side: usize, inks: &[[u8; 4]]) -> Result<Vec<[u8; 4]>> {
    ensure!(
        rows.len() == side && rows.iter().all(|r| r.len() == side),
        "expected {side}×{side} grid"
    );
    let mut pixels = Vec::with_capacity(side * side);
    for row in rows {
        for ch in row.bytes() {
            let index = match ch {
                b'.' => 0,
                b'1'..=b'9' => ch - b'0',
                b'a'..=b'z' => ch - b'a' + 10,
                _ => anyhow::bail!("invalid pixel {:?}", char::from(ch)),
            };
            pixels.push(
                *inks
                    .get(usize::from(index))
                    .context("unknown palette index")?,
            );
        }
    }
    ensure!(
        pixels.contains(&[0; 4]) && pixels.iter().any(|p| p[3] == 255),
        "expected a visible sprite with a transparent background"
    );
    Ok(pixels)
}

pub(crate) fn portrait(id: &str, source: &[u8]) -> Result<Vec<[u8; 4]>> {
    let art: Portrait = serde_json::from_slice(source)?;
    ensure!(art.id == id, "portrait identity mismatch");
    let colors = palette(&art.palette, 36)?;
    pixels(&art.battle_rows, 56, &colors)
}

pub(crate) fn field(id: &str, source: &[u8]) -> Result<Vec<[u8; 4]>> {
    let art: Field = serde_json::from_slice(source)?;
    ensure!(art.id == id, "field identity mismatch");
    let colors = palette(&art.palette, 16)?;
    let mut sheet = Vec::with_capacity(16 * 96);
    for (frame, pose) in art.overworld_frames.iter().zip(POSES) {
        ensure!(frame.pose == pose, "expected {pose}");
        let tile = pixels(&frame.rows, 16, &colors).with_context(|| pose)?;
        ensure!(
            !sheet
                .as_chunks::<256>()
                .0
                .iter()
                .any(|old| old == tile.as_slice()),
            "duplicate {pose} frame"
        );
        sheet.extend(tile);
    }
    Ok(sheet)
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::{palette, pixels};

    #[test]
    fn transparent_background_and_opaque_white_are_distinct() -> Result<()> {
        let colors = vec!["#ffffff".to_owned(); 36];
        let inks = palette(&colors, 36)?;
        let rows = [".1".to_owned(), "az".to_owned()];
        let tile = pixels(&rows, 2, &inks)?;
        assert_eq!(tile, [[0; 4], [255; 4], [255; 4], [255; 4]]);
        assert!(pixels(&rows, 2, &inks[..16]).is_err());
        assert!(palette(&colors, 16).is_err());
        assert!(pixels(&["01".into(), "..".into()], 2, &inks).is_err());
        Ok(())
    }
}
