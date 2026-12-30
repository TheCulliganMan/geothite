//! Complete residential plots that share the donor art of a tree or a clinic.
//! The projection identifies these only after validating collision and the warp.

use crystal_render_api::VisualTile;
use crystal_render_api::duluth_homes::HOMES;

use super::{Facade, Style};
use crate::mesh::GridGeometry;

pub(in crate::mesh::minnesota_architecture) fn locate(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
) -> Option<Facade> {
    let id = tile.source.tileset_id.as_ref();
    if !id.starts_with("MN_DULUTH_") {
        return None;
    }
    let home = HOMES.iter().find(|h| h.destination == id)?;
    let left = tile.column as usize;
    let top = tile.row as usize;
    let width = home.width as usize * 2;
    let height = 8;
    if left + width > grid.width || top + height > grid.height {
        return None;
    }
    let door = home.offset as usize * 2;
    for y in 0..height {
        for x in 0..width {
            let s = &cells[(top + y) * grid.width + left + x].source;
            if s.tileset_id.as_ref() != id
                || usize::from(s.subtile_column) != x % 4
                || usize::from(s.subtile_row) != y % 4
            {
                return None;
            }
            let corner = (top + y - y % 4) * grid.width + left + x - x % 4;
            if s.metatile_id != cells[corner].source.metatile_id {
                return None;
            }
        }
    }
    // A completed neighborhood overlay uses the original door. Homes in
    // the repacked sheet have a different four-glyph sill. Compare whole
    // sills so two halves of unrelated art cannot create an entrance.
    let start = (top + height - 2) * grid.width + left + door;
    let sill = [0, 1, grid.width, grid.width + 1].map(|i| cells[start + i].source.tile_index);
    match (cells[start].source.metatile_id, sill) {
        (0x1a, [0x37, 0x38, 0x39, 0x3a])
        | (0xad | 0xc3 | 0xd9 | 0xe7, [0x6e, 0x6f, 0x70, 0x71]) => {}
        _ => return None,
    }
    Some(Facade {
        left,
        top,
        width,
        height,
        roof_rows: 4,
        door,
        double: false,
        west_sign: false,
        style: if width == 12 { Style::Harbor } else { Style::Timber },
    })
}
