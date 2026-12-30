//! The Grandstand uses the existing wheel and its swinging carriages.
//! Both the original and the canonical source drawing use one Street model.

use bevy::math::Vec3;

use super::{Facade, Fair, GridGeometry, R, VisualTile, course};
use crate::mesh::{SurfaceMeshData, minnesota_skyline};

/// The native fair atlas uses original 8e..97 courses, rather than the
/// historical johto-normalized facade. Authenticate every source cell.
pub(super) fn locate(
    cells: &[&VisualTile],
    grid: &GridGeometry,
    tile: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    if owner != "MnStateFairgrounds" || tile.source.metatile_id != 0x8e {
        return None;
    }
    let left = tile.column as usize;
    let top = tile.row as usize;
    let roof = [
        R(0x8e),
        R(0x8f),
        R(0x90),
        R(0x91),
        R(0x92),
        R(0x8f),
        R(0x93),
    ];
    let front = [
        R(0x94),
        R(0x95),
        R(0x95),
        R(0x95),
        R(0x95),
        R(0x96),
        R(0x97),
    ];
    if !course(cells, grid, owner, left, top, &roof)
        || !course(cells, grid, owner, left, top + 4, &front)
    {
        return None;
    }
    let i = (top + 6) * grid.width + left + 2;
    let glyphs =
        [0, 1, grid.width, grid.width + 1].map(|offset| cells[i + offset].source.tile_index);
    if glyphs != [0xca, 0xcb, 0xcc, 0xcd] {
        return None;
    }
    Some(Facade {
        left,
        top,
        width: 28,
        height: 8,
        roof_rows: 4,
        door: 2,
        double: false,
        west_sign: false,
        style: Fair,
    })
}

/// Set the rotating wheel and pennants into the 51px high roof deck.
pub(super) fn wheel(mesh: &mut SurfaceMeshData, origin: Vec3, unit: Vec3) {
    let ridge = origin + Vec3::new(112., 51.35, -35.) * unit;
    minnesota_skyline::append(mesh, "MnStateFairgrounds", [11, 17], ridge.to_array(), unit.y * 8.);
}
