//! Oak civic walks on the Minneapolis mill canal, not generic paving.
//! Replaces only the original dry support plane; piers and fascia descend
//! on actual water-facing edges without altering swimming or actor support.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, modeled_interiors,
    timber_walk::{Grain, Planks},
};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame, mill_waterfront as q};
fn cell(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: f32, edges: u8) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let grain = if q::vertical(p.x, p.y) { Grain::NorthSouth } else { Grain::EastWest };
    let wear = if matches!(p.x.rem_euclid(4), 1 | 2) { 0.66 } else { 0.96 };
    Planks {
        grain,
        wood: [218., 164., 101.].map(|c: f32| (c / 255.).powf(2.2)),
        snow: snow * wear,
    }
    .append(mesh, b, 0., p);
    let timber = [0.20, 0.105, 0.047];
    let steel = [0.10, 0.12, 0.13];
    let mut rim = |x0: f32, x1: f32, z0: f32, z1: f32| {
        modeled_interiors::architecture_box(mesh, [x0, x1, -0.16 * v, -0.006 * v, z0, z1], timber);
        modeled_interiors::architecture_box(mesh, [x0, x1, -0.14 * v, -0.10 * v, z0, z1], steel);
    };
    if edges & 1 != 0 {
        rim(w, w + 0.10 * u, n, s);
    }
    if edges & 2 != 0 {
        rim(e - 0.10 * u, e, n, s);
    }
    if edges & 4 != 0 {
        rim(w, e, n, n + 0.10 * v);
    }
    if edges & 8 != 0 {
        rim(w, e, s - 0.10 * v, s);
    }
    // Actual water-face posts alternate along the shoreline, never above the
    // support plane or outside its dry source footprint. No railing obstructs
    // the fisher or the original boardwalk crossings.
    if edges != 0 && (p.x + p.y).rem_euclid(4) == 0 {
        let x = if edges & 1 != 0 {
            w + 0.17 * u
        } else if edges & 2 != 0 {
            e - 0.17 * u
        } else {
            w + 0.5 * u
        };
        let z = if edges & 4 != 0 {
            n + 0.17 * v
        } else if edges & 8 != 0 {
            s - 0.17 * v
        } else {
            n + 0.5 * v
        };
        modeled_interiors::architecture_box(
            mesh,
            [
                x - 0.105 * u,
                x + 0.105 * u,
                -0.55 * v,
                -0.11 * v,
                z - 0.105 * v,
                z + 0.105 * v,
            ],
            timber,
        );
    }
}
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
        || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. })
    {
        return false;
    }
    let map = frame.scenery_map_at(t.column, t.row);
    let p =
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32);
    let a = &t.source;
    if a.subtile_column != p.x.rem_euclid(4) as u8 || a.subtile_row != p.y.rem_euclid(4) as u8 {
        return false;
    }
    let Some(edges) = q::site(map, &a.tileset_id, p.x, p.y, a.metatile_id, a.tile_index) else {
        return false;
    };
    let snow = crate::minnesota::frame_snow_cover(frame, map, [p.x as f32, p.y as f32]);
    cell(
        &mut mesh.solid,
        g.bounds(index % g.width, index / g.width).into(),
        p,
        snow,
        edges,
    );
    mesh.authored_cells[index] = Some("northstar/minneapolis-oak-waterfront");
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_dry_plane_and_wet_edge_supports() {
        let mut m = SurfaceMeshData::default();
        cell(&mut m, [0., 8., 0., 8.], IVec2::new(4, 64), 0., 0);
        assert!(m.positions.iter().all(|p| p[1] == 0.));
        let mut e = SurfaceMeshData::default();
        cell(&mut e, [0., 8., 0., 8.], IVec2::new(4, 64), 1., 1);
        assert!(e.positions.iter().all(|p| p[0] >= 0.
            && p[0] <= 8.
            && p[2] >= 0.
            && p[2] <= 8.
            && p[1] <= 0.));
        assert!(e.positions.iter().any(|p| p[1] < 0.));
    }
}
