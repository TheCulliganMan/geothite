//! Actual Rochester western native $05 evergreen floor. The Modern stock
//! crown models require a path donor $06 because this town has no plain lawn
//! sample in the viewport. That donor is valid paint support, but assigning
//! its civic limestone material to the full tree footprint is wrong.
const GLYPHS: [[u16; 4]; 4] = [
    [30, 31, 30, 31],
    [19, 21, 19, 21],
    [19, 21, 19, 21],
    [62, 63, 62, 63],
];
fn exact_phase(bank: &str, block: u16, x: u8, y: u8, glyph: u16, label: Option<&str>) -> bool {
    bank == "johto_modern"
        && block == 5
        && x < 4
        && y < 4
        && GLYPHS[y as usize][x as usize] == glyph
        && matches!(label, Some("johto/tree" | "winter/pine"))
}
use super::{GridGeometry, VisualTile, VisualWorldFrame};
pub(super) fn complete(
    map: &str,
    origin: [i32; 2],
    i: usize,
    cells: &[&VisualTile],
    g: &GridGeometry,
    labels: &[Option<&str>],
    frame: Option<&VisualWorldFrame>,
) -> bool {
    if map != "MnRochester" || i >= cells.len() || i >= labels.len() {
        return false;
    }
    let t = cells[i];
    let s = &t.source;
    if !exact_phase(
        &s.tileset_id,
        s.metatile_id,
        s.subtile_column,
        s.subtile_row,
        s.tile_index,
        labels[i],
    ) {
        return false;
    }
    let local = [origin[0] + t.column as i32, origin[1] + t.row as i32];
    if [local[0].rem_euclid(4) as u8, local[1].rem_euclid(4) as u8]
        != [s.subtile_column, s.subtile_row]
    {
        return false;
    }
    let dx = (s.subtile_column % 2) as usize;
    let dy = s.subtile_row as usize;
    let half = [local[0] - dx as i32, local[1] - dy as i32];
    if !crystal_core::northstar::tree_seasons::native_windbreak(map, half)
        .is_some_and(|r| r.raw_block == 5)
    {
        return false;
    }
    let (x, y) = (i % g.width, i / g.width);
    let (Some(x), Some(y)) = (x.checked_sub(dx), y.checked_sub(dy)) else {
        return false;
    };
    if x + 2 > g.width || y + 4 > g.height {
        return false;
    }
    (0..4).all(|yy| {
        (0..2).all(|xx| {
            let j = (y + yy) * g.width + x + xx;
            let v = cells[j];
            let s = &v.source;
            frame.is_none_or(|f| {
                let o = f.scenery_grid_origin_at(v.column, v.row);
                f.scenery_map_at(v.column, v.row) == map
                    && [o.x + v.column as i32, o.y + v.row as i32]
                        == [half[0] + xx as i32, half[1] + yy as i32]
            }) && s.subtile_column == (half[0].rem_euclid(4) as usize + xx) as u8
                && s.subtile_row == yy as u8
                && exact_phase(
                    &s.tileset_id,
                    s.metatile_id,
                    s.subtile_column,
                    s.subtile_row,
                    s.tile_index,
                    labels.get(j).copied().flatten(),
                )
        })
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_modern_stock_canopy_blocks_reject_paths_and_bad_phases() {
        for y in 0..4 {
            for x in 0..4 {
                let a = GLYPHS[y][x];
                for label in [Some("johto/tree"), Some("winter/pine")] {
                    assert!(exact_phase("johto_modern", 5, x as u8, y as u8, a, label));
                    assert!(!exact_phase("johto_modern", 6, x as u8, y as u8, a, label));
                    assert!(!exact_phase(
                        "johto_modern",
                        5,
                        x as u8,
                        y as u8,
                        a ^ 1,
                        label
                    ));
                }
                assert!(!exact_phase("johto_modern", 5, x as u8, y as u8, a, None));
            }
        }
    }
}
