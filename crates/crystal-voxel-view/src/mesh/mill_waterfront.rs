//! Oak civic walks on the Minneapolis mill canal, not generic paving.
//! Replaces only the original dry support plane; piers and fascia descend
//! on actual water-facing edges without altering swimming or actor support.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors, modeled_interiors,
};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame, mill_waterfront as q};
const OAK: [[u8; 3]; 4] = [
    [255, 213, 141],
    [218, 164, 101],
    [194, 139, 88],
    [138, 90, 69],
];
fn cell(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: f32, edges: u8) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let vertical = q::vertical(p.x, p.y);
    let color = |i: usize| {
        let rgb = OAK[i].map(|c| (c as f32 / 255.).powf(2.2));
        let cover = snow.clamp(0., 1.)
            * if matches!(p.x.rem_euclid(4), 1 | 2) {
                0.61
            } else {
                0.88
            };
        let frost = [0.79, 0.86, 0.89];
        [0, 1, 2].map(|ch| rgb[ch] * (1. - cover) + frost[ch] * cover)
    };
    for z in 0..4 {
        for x in 0..4 {
            let a = w + u * x as f32 / 4.;
            let d = w + u * (x + 1) as f32 / 4.;
            let lo = n + v * z as f32 / 4.;
            let hi = n + v * (z + 1) as f32 / 4.;
            let pts = [[a, 0., lo], [a, 0., hi], [d, 0., hi], [d, 0., lo]];
            let c = color(q::ink(p.x * 8 + 2 * x + 1, p.y * 8 + 2 * z + 1) as usize);
            let uv = pts.map(|m| {
                let px = p.x as f32 + (m[0] - w) / u;
                let py = p.y as f32 + (m[2] - n) / v;
                let (along, cross) = if vertical { (py, px) } else { (px, py) };
                [
                    cross.rem_euclid(16.),
                    crate::scenery_finish::TOWN_TIMBER_BASE + along.rem_euclid(32.),
                ]
            });
            append_quad_colors(mesh, pts, [0., 1., 0.], uv, [[c[0], c[1], c[2], 1.]; 4]);
        }
    }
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
