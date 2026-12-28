//! The upper limestone and brick shopping streets in the original Mankato
//! LCD painter have physical material in the dimensional view as well.
use super::*;
#[path = "mankato_civic_material.rs"]
mod material;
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
        || t.source.tileset_id.as_ref() != "johto"
        || frame.source_map_at(t.column, t.row) != "MnMankato"
        || !matches!(
            shape,
            CellShape::Flat
                | CellShape::PlaneAt { height: 0. }
                | CellShape::Cutout {
                    solid: SolidKind::Flower,
                    ..
                }
        )
    {
        return false;
    }
    let size = frame.source_region_at(t.column, t.row).map_or_else(
        || frame.source_map_size_core_tiles.map(|v| v * 2),
        |r| Some(r.size),
    );
    if size != Some(bevy::prelude::UVec2::new(96, 72)) {
        return false;
    }
    let p = (frame.source_grid_origin_at(t.column, t.row)
        + bevy::prelude::IVec2::new(t.column as i32, t.row as i32))
    .to_array();
    let s = &t.source;
    let Some(mat) = material::receipt(
        p,
        s.metatile_id,
        s.tile_index,
        [s.subtile_column, s.subtile_row],
    ) else {
        return false;
    };
    let snow = crate::minnesota::frame_snow_cover(
        frame,
        "MnMankato",
        [p[0] as f32 + 0.5, p[1] as f32 + 0.5],
    );
    let (w, e, n, d) = g.bounds(index % g.width, index / g.width);
    material::patches(p, mat, snow, |[a, b, c, f], color| {
        let [a, b, c, f] = [
            w + (e - w) * a,
            w + (e - w) * b,
            n + (d - n) * c,
            n + (d - n) * f,
        ];
        append_quad_colors(
            &mut mesh.solid,
            [[a, 0., c], [a, 0., f], [b, 0., f], [b, 0., c]],
            [0., 1., 0.],
            [[0.; 2]; 4],
            [color; 4],
        );
    });
    mesh.authored_cells[index] = Some("northstar/mankato-civic-courses");
    true
}
