//! Fixed industrial ore-side berth. Its actual original dry rectangle has
//! a heavy timber deck, creosoted vertical piles, steel straps and rubber
//! fenders. Every part except the existing top plane descends below it.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors, modeled_interiors,
};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame, duluth_berth as q};
fn color(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| (v as f32 / 255.).powf(2.2))
}
fn cell(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool, edges: u8) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let palette = q::palette(snow);
    for z in 0..4 {
        for x in 0..4 {
            let a = w + u * x as f32 / 4.;
            let d = w + u * (x + 1) as f32 / 4.;
            let lo = n + v * z as f32 / 4.;
            let hi = n + v * (z + 1) as f32 / 4.;
            let pts = [[a, 0., lo], [a, 0., hi], [d, 0., hi], [d, 0., lo]];
            let px = p.x * 8 + 2 * x + 1;
            let py = p.y * 8 + 2 * z + 1;
            let ink = q::ink(px, py);
            let ink = if snow { q::snow_ink(ink, px, py) } else { ink };
            let c = color(palette[ink as usize]);
            let uv = pts.map(|m| {
                [
                    p.x.rem_euclid(16) as f32 + (m[0] - w) / u,
                    crate::scenery_finish::TOWN_TIMBER_BASE
                        + p.y.rem_euclid(32) as f32
                        + (m[2] - n) / v,
                ]
            });
            append_quad_colors(mesh, pts, [0., 1., 0.], uv, [[c[0], c[1], c[2], 1.]; 4]);
        }
    }
    let wood = [0.16, 0.085, 0.038];
    let oak = [0.29, 0.165, 0.071];
    let iron = [0.083, 0.10, 0.11];
    let fender = [0.045, 0.046, 0.05];
    let mut edge = |x0: f32, x1: f32, z0: f32, z1: f32| {
        modeled_interiors::architecture_box(mesh, [x0, x1, -0.24 * v, -0.009 * v, z0, z1], wood);
        modeled_interiors::architecture_box(mesh, [x0, x1, -0.07 * v, -0.012 * v, z0, z1], oak);
        modeled_interiors::architecture_box(mesh, [x0, x1, -0.22 * v, -0.17 * v, z0, z1], iron);
    };
    if edges & 2 != 0 {
        edge(e - 0.16 * u, e, n, s);
    }
    if edges & 4 != 0 {
        edge(w, e, n, n + 0.16 * v);
    }
    if edges & 8 != 0 {
        edge(w, e, s - 0.16 * v, s);
    }
    // Fenders run entirely under the source edge for safe docking, not a
    // decorative barrier on the fisher's walking and cast surface.
    if edges != 0 && (p.x + p.y).rem_euclid(3) == 0 {
        let x = if edges & 2 != 0 {
            e - 0.18 * u
        } else {
            w + 0.5 * u
        };
        let z = if edges & 4 != 0 {
            n + 0.18 * v
        } else if edges & 8 != 0 {
            s - 0.18 * v
        } else {
            n + 0.5 * v
        };
        modeled_interiors::architecture_box(
            mesh,
            [
                x - 0.115 * u,
                x + 0.115 * u,
                -0.57 * v,
                -0.11 * v,
                z - 0.115 * v,
                z + 0.115 * v,
            ],
            wood,
        );
        modeled_interiors::architecture_box(
            mesh,
            [
                x - 0.13 * u,
                x + 0.13 * u,
                -0.25 * v,
                -0.14 * v,
                z - 0.13 * v,
                z + 0.13 * v,
            ],
            iron,
        );
        modeled_interiors::architecture_box(
            mesh,
            [
                x - 0.14 * u,
                x + 0.14 * u,
                -0.38 * v,
                -0.26 * v,
                z - 0.14 * v,
                z + 0.14 * v,
            ],
            fender,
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
    let snow = crate::minnesota::frame_snow_cover(frame, map, [p.x as f32, p.y as f32]) >= 0.5;
    cell(
        &mut mesh.solid,
        g.bounds(index % g.width, index / g.width).into(),
        p,
        snow,
        edges,
    );
    mesh.authored_cells[index] = Some("northstar/duluth-west-fixed-berth");
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_berth_fenders_do_not_cross_native_plane() {
        let mut m = SurfaceMeshData::default();
        cell(&mut m, [0., 8., 0., 8.], IVec2::new(73, 146), true, 6);
        assert!(m.positions.iter().all(|p| p[0] >= 0.
            && p[0] <= 8.
            && p[2] >= 0.
            && p[2] <= 8.
            && p[1] <= 0.));
        assert!(m.positions.iter().any(|p| p[1] < 0.));
        assert!(m.positions.iter().any(|p| p[1] == 0.));
    }
}
