//! Public approaches whose original artwork spans multiple floor materials.
//! Each cell keeps its own walking datum and an independent permission to
//! draw the wayfinding seals over the finished ground.

use bevy::math::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors, marais_boardwalk,
    new_bark::minnesota_mosaic::Inlay,
};
use crate::minnesota;
use crate::scenery_finish::PAVING_GRAIN_BASE;

pub(super) const FLOOR: &str = "northstar/public-court";

#[derive(Clone, Copy)]
enum Surface {
    Capitol,
    Planter,
    Exchange,
    Cedar,
    GateRunner,
}

pub(super) struct Cell {
    index: usize,
    point: IVec2,
    finish: Surface,
}

fn cell(frame: &VisualWorldFrame, tile: &VisualTile, index: usize) -> Option<Cell> {
    if tile.priority || tile.animation_frames.is_some() {
        return None;
    }
    let a = &tile.source;
    if !matches!(a.metatile_id, 1 | 6 | 0x0b | 0x0e | 0x13 | 0x55 | 0x88 | 0xbb) {
        return None;
    }
    let map = frame.scenery_map_at(tile.column, tile.row);
    let point = frame.scenery_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32);
    let [x, z] = point.to_array();
    if a.subtile_column != x.rem_euclid(4) as u8 || a.subtile_row != z.rem_euclid(4) as u8 {
        return None;
    }
    let phase = usize::from(a.subtile_row * 4 + a.subtile_column);
    let bank = a.tileset_id.as_ref();
    // Grand Rapids and the Falls use a pair of cedar boards on each
    // approach. Preserve native tread height, including snow and quay ramps.
    if crystal_render_api::northern_districts::entry_paver(
        bank, a.metatile_id, a.subtile_column, a.subtile_row, a.tile_index,
    ) && matches!(map, "MnGrandRapids" | "MnInternationalFalls")
        || crystal_render_api::northern_districts::landings::harbor_boards(
            map, bank, x, z, a.metatile_id, a.tile_index,
        )
    {
        return Some(Cell { index, point, finish: Surface::Cedar });
    }
    let (finish, glyph) = match (map, bank, x, z, a.metatile_id) {
        // Only the active half of each side door. The passive arrival strip
        // keeps its own trail surface, including the seam along the lake.
        ("MnMaraisCedarApproach", "mn_mothlight_exterior", 38..=39, 28..=31, 0x0e)
        | ("MnMaraisCedarApproach", "mn_mothlight_exterior", 48..=49, 28..=31, 0x0b) => {
            (Surface::GateRunner, 0x12)
        }
        ("MnLakeItasca", "mn_headwaters" | "johto", 86..=87, 48..=51, 0x0e)
        | ("MnR14C00R00", "mn_itasca_thaw" | "johto", 8..=9, 84..=87, 0x0b) => {
            (Surface::GateRunner, 0x40)
        }
        ("MnStPaul", "kanto" | "kanto_glacier_rail", 64..=87, 24..=27 | 32..=35, 0x55) => {
            (Surface::Capitol, 0x5b)
        }
        ("MnStPaul", "kanto" | "kanto_glacier_rail", 64..=87, 24..=27 | 32..=35, 1) => {
            (Surface::Capitol, if matches!(phase, 4 | 14) { 0x39 } else { 0x23 })
        }
        ("MnStPaul", "kanto" | "kanto_glacier_rail", 64..=87, 28..=31, 0x13) => {
            let tile = 0x2a + (phase % 2) + 0x10 * (phase / 4 % 2);
            (Surface::Planter, tile as u16)
        }
        ("MnStPaul", "kanto" | "kanto_glacier_rail", 60..=79, 80..=83, 0x55) => {
            (Surface::Exchange, 0x5b)
        }
        ("MnStPaul", "kanto" | "kanto_glacier_rail", 60..=79, 84..=87, 1) => {
            (Surface::Exchange, if matches!(phase, 4 | 14) { 0x39 } else { 0x23 })
        }
        ("MnMilleLacs", "mn_headwaters", 28..=43, 16..=19, 0x88)
        | ("MnLeechLake", "mn_headwaters", 36..=47, 28..=31, 0x88) => {
            let board = match phase {
                4 | 6 => 0x9d,
                5 | 7 => 0x9e,
                8..=11 => 0xc3,
                _ => 0x9f,
            };
            (Surface::Cedar, board)
        }
        _ => return None,
    };
    (a.tile_index == glyph).then_some(Cell { index, point, finish })
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    reserved: &mut [bool],
) -> Vec<Cell> {
    let mut result = Vec::new();
    for (index, tile) in cells.iter().enumerate() {
        if !reserved[index] && let Some(plot) = cell(frame, tile, index) {
            reserved[index] = true;
            result.push(plot);
        }
    }
    result
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    courts: &[Cell],
    claimed: &mut [bool],
) {
    for &Cell { index, point, finish } in courts {
        if claimed[index] || mesh.authored_cells[index].is_some() {
            continue;
        }
        let tile = cells[index];
        let owner = frame.scenery_map_at(tile.column, tile.row);
        let snow = minnesota::frame_snow_cover(frame, owner, point.as_vec2().to_array()) >= 0.5;
        let bounds = grid.bounds(index % grid.width, index / grid.width).into();
        let base = mesh.footing_heights[index];
        match finish {
            Surface::Capitol => super::capitol_mall::landing(&mut mesh.solid, bounds, base, point, snow),
            Surface::Planter => super::capitol_mall::bed(&mut mesh.solid, bounds, base, point, snow),
            Surface::Exchange => exchange(&mut mesh.solid, bounds, base, point, snow),
            Surface::Cedar => marais_boardwalk::cell(&mut mesh.solid, bounds, base, point, snow),
            Surface::GateRunner => runner(
                &mut mesh.solid, bounds, base, point, snow, owner == "MnMaraisCedarApproach",
            ),
        }
        mesh.authored_cells[index] = Some(FLOOR);
        claimed[index] = true;
    }
}

// A pair of woven compass stars spans the two walking lanes at the park
// station. One tile holds a quarter of a star. The outline follows the same
// shape on either side of the crossing, even when the camera turns around.
fn runner(
    out: &mut SurfaceMeshData,
    [w, e, n, s]: [f32; 4],
    base: f32,
    at: IVec2,
    snow: bool,
    cedar_gate: bool,
) {
    let across = at.x.rem_euclid(2);
    let lane = at.y.rem_euclid(4);
    let flip = (across == 0) != (lane % 2 == 0);
    let mut piece = |mut shape: [[f32; 2]; 4], color: [f32; 4]| {
        if flip {
            shape.reverse();
        }
        let uv = shape.map(|[x, z]| [
            if across == 0 { 1. - x } else { x },
            if lane % 2 == 0 { 1. - z } else { z },
        ]);
        let pts = uv.map(|[u, v]| [w + (e - w) * u, base, n + (s - n) * v]);
        let tex = uv.map(|[u, v]| [
            crate::scenery_finish::SOURCE_FABRIC_SIDE_BASE[0] + (across as f32 + u) * 8.,
            crate::scenery_finish::SOURCE_FABRIC_SIDE_BASE[1] + (lane as f32 + v) * 8.,
        ]);
        append_quad_colors(out, pts, [0., 1., 0.], tex, [color; 4]);
    };
    let pine = [0.034, 0.134, 0.128, 1.];
    let ochre = [0.85, 0.46, 0.105, 1.];
    let linen = [0.97, 0.828, 0.545, 1.];
    let dye = if cedar_gate { [0.023, 0.238, 0.244, 1.] } else { [0.41, 0.066, 0.043, 1.] };
    let hem = if snow { [0.55, 0.61, 0.63, 1.] } else { [0.15, 0.065, 0.042, 1.] };
    // Each course shares the exact outline of the next one. The runner
    // replaces the old floor face, so feet and snow keep the same height.
    let mut inner = [[0., 0.]; 3];
    for (edge, corner, tint) in [
        (0.26, 0.14, if cedar_gate { dye } else { ochre }),
        (0.68, 0.22, if cedar_gate { ochre } else { linen }),
        (0.80, 0.31, if cedar_gate { linen } else { pine }),
        (0.85, 0.85, dye),
        (0.89, 0.89, ochre),
        (0.97, 0.97, pine),
        (1., 1., hem),
    ] {
        let outer = [[0., edge], [corner, corner], [edge, 0.]];
        for j in 0..2 {
            piece([inner[j], outer[j], outer[j + 1], inner[j + 1]], tint);
        }
        inner = outer;
    }
}

// The rose is centered on (35, 42), precisely the source seam between
// brick and limestone. Set the four polished quadrants into the same bed.
fn exchange(
    out: &mut SurfaceMeshData,
    bounds: [f32; 4],
    base: f32,
    at: IVec2,
    snow: bool,
) {
    let [x, z] = (at - IVec2::new(70, 84)).to_array();
    if (-2..2).contains(&x) && (-2..2).contains(&z) {
        let first = out.positions.len();
        Inlay::compass_section(out, bounds, x, z, snow);
        for p in &mut out.positions[first..] {
            p[1] += base;
        }
        return;
    }
    let [w, e, n, s] = bounds;
    let ink = if matches!(x, -10 | 9) || matches!(z, -4 | 3) {
        [0.31, 0.392, 0.432]
    } else if (-3..3).contains(&x) && (-3..3).contains(&z) {
        [0.71, 0.519, 0.262]
    } else {
        [0.735, 0.684, 0.539]
    };
    let grain = ((x * 5 + z * 11 + x * z).rem_euclid(7) as f32 - 3.) * 0.009;
    // Split each stone along the flush diamond grout. The bevel and field
    // are disjoint faces, so there is no second skin over the street.
    let mut face = |uv: [[f32; 2]; 4], tone: f32| {
        let p = uv.map(|[a, b]| [w + (e - w) * a, base, n + (s - n) * b]);
        let tex = uv.map(|[a, b]| [
            PAVING_GRAIN_BASE[0] + at.x as f32 + a,
            PAVING_GRAIN_BASE[1] - at.y as f32 - b,
        ]);
        let rgb = ink.map(|component| (component + grain) * tone);
        let color = if snow {
            [0.65 + 0.21 * rgb[0], 0.694 + 0.21 * rgb[1], 0.75 + 0.21 * rgb[2], 1.]
        } else {
            [rgb[0], rgb[1], rgb[2], 1.]
        };
        append_quad_colors(out, p, [0., 1., 0.], tex, [color; 4]);
    };
    let slash = (x + z).rem_euclid(2) == 0;
    // A hairline dark groove breaks into dots at the walking camera.
    // Use a wider band of warm mortar with a subtle chamfer on each side.
    let (a, b) = if slash { (0.05, 0.95) } else { (0.95, 0.05) };
    let (u, v) = (a - 0.047, b - 0.047);
    let (s, t) = (a + 0.047, b + 0.047);
    face([[0., 0.], [0., u], [1., v], [1., 0.]], 0.975);
    face([[0., u], [0., s], [1., t], [1., v]], 0.817);
    face([[0., s], [0., 1.], [1., 1.], [1., t]], 1.);
}
