//! Native dimensional surface ownership. The fair's painted waymarks do not
//! become raised signs or barriers, and neither path nor NPC contact changes.
use super::*;
#[path = "fair_waymark_art.rs"]
mod art;
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    t: &VisualTile,
    g: &GridGeometry,
    index: usize,
    shape: CellShape,
) -> bool {
    if mesh.authored_cells[index].is_some()
        || t.priority
        || t.source.tileset_id.as_ref() != "mn_state_fair_native"
        || frame.source_map_at(t.column, t.row) != "MnStateFairgrounds"
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let size = frame.source_region_at(t.column, t.row).map_or_else(
        || frame.source_map_size_core_tiles.map(|v| v * 2),
        |r| Some(r.size),
    );
    if size != Some(bevy::prelude::UVec2::new(192, 144)) {
        return false;
    }
    let p = (frame.source_grid_origin_at(t.column, t.row)
        + bevy::prelude::IVec2::new(t.column as i32, t.row as i32))
    .to_array();
    let s = &t.source;
    let Some(mark) = crystal_render_api::fair_surface::waymark_receipt(
        p,
        s.metatile_id,
        s.tile_index,
        [s.subtile_column, s.subtile_row],
    ) else {
        return false;
    };
    let snow = crate::minnesota::frame_snow_cover(
        frame,
        "MnStateFairgrounds",
        [p[0] as f32 + 0.5, p[1] as f32 + 0.5],
    );
    let (w, e, n, d) = g.bounds(index % g.width, index / g.width);
    art::cell(mark, p, snow, |poly, height, color| {
        let point = |p: [f32; 2]| {
            [
                w + (e - w) * p[0],
                height * g.tile_height / 8.,
                n + (d - n) * p[1],
            ]
        };
        for i in 1..poly.len() - 1 {
            let [a, mut b, mut c] = [poly[0], poly[i], poly[i + 1]].map(point);
            let normal = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
            if normal.abs() < 1e-10 {
                continue;
            }
            if normal < 0. {
                std::mem::swap(&mut b, &mut c);
            }
            let first = mesh.solid.positions.len() as u32;
            mesh.solid.positions.extend([a, b, c]);
            mesh.solid.normals.extend([[0., 1., 0.]; 3]);
            mesh.solid.colors.extend([color; 3]);
            mesh.solid.uvs.extend([[0.; 2]; 3]);
            mesh.solid.indices.extend([first, first + 1, first + 2]);
        }
    });
    mesh.authored_cells[index] = Some("northstar/fair-native-waymark");
    true
}
