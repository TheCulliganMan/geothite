//! Source-owned Grand Rapids quay and T pier. The top matches the original
//! datum; broad timbers, slab joints, crossmembers and piles are real meshes.
use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors, modeled_interiors,
};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualWorldFrame, rapids_quay as q};
fn paint(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| (v as f32 / 255.).powf(2.2))
}
fn cell(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, deck: q::Deck, snow: bool) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let palette = q::palette(deck, snow);
    let stone = deck == q::Deck::Granite;
    // Four closely spaced courses, with the same chart-space pigmented joints
    // as 2D. Adjacent cells always meet exactly at their original floor plane.
    for z in 0..4 {
        for x in 0..4 {
            let a = w + u * x as f32 / 4.;
            let d = w + u * (x + 1) as f32 / 4.;
            let lo = n + v * z as f32 / 4.;
            let hi = n + v * (z + 1) as f32 / 4.;
            let i = q::ink(deck, p.x * 8 + 2 * x + 1, p.y * 8 + 2 * z + 1) as usize;
            let c = paint(palette[i]);
            let uv = if stone {
                [[0., 0.]; 4]
            } else {
                [
                    [
                        p.x as f32 + x as f32 / 4.,
                        crate::scenery_finish::TOWN_TIMBER_BASE + p.y as f32 + z as f32 / 4.,
                    ],
                    [
                        p.x as f32 + x as f32 / 4.,
                        crate::scenery_finish::TOWN_TIMBER_BASE + p.y as f32 + (z + 1) as f32 / 4.,
                    ],
                    [
                        p.x as f32 + (x + 1) as f32 / 4.,
                        crate::scenery_finish::TOWN_TIMBER_BASE + p.y as f32 + (z + 1) as f32 / 4.,
                    ],
                    [
                        p.x as f32 + (x + 1) as f32 / 4.,
                        crate::scenery_finish::TOWN_TIMBER_BASE + p.y as f32 + z as f32 / 4.,
                    ],
                ]
            };
            append_quad_colors(
                mesh,
                [[a, 0., lo], [a, 0., hi], [d, 0., hi], [d, 0., lo]],
                [0., 1., 0.],
                uv,
                [[c[0], c[1], c[2], 1.]; 4],
            );
        }
    }
    let shade = if stone {
        [0.20, 0.23, 0.24]
    } else {
        [0.17, 0.095, 0.046]
    };
    let cap = paint(palette[1]);
    // No north-facing fascia at the connected plaza. Each structural edge is
    // inside its authenticated cell, and the actual neighbouring channel remains
    // entirely water. Frozen surface may naturally cover submerged supports.
    let west = stone && !q::granite(p.x - 1, p.y);
    let east = stone && !q::granite(p.x + 1, p.y);
    let north = stone && p.y > 68 && !q::granite(p.x, p.y - 1);
    let south = if stone {
        !q::granite(p.x, p.y + 1)
    } else {
        p.y == 71
    };
    let mut edge = |x0, x1, z0, z1| {
        modeled_interiors::architecture_box(mesh, [x0, x1, -0.16 * v, -0.005 * v, z0, z1], shade);
        modeled_interiors::architecture_box(mesh, [x0, x1, -0.035 * v, -0.004 * v, z0, z1], cap);
    };
    if west {
        edge(w, w + 0.11 * u, n, s);
    }
    if east {
        edge(e - 0.11 * u, e, n, s);
    }
    if north {
        edge(w, e, n, n + 0.11 * v);
    }
    if south {
        edge(w, e, s - 0.11 * v, s);
    }
    // A restrained repeating set of genuine pile footings, never floating on
    // top of the actor plane. Granite landing reads as a weight-bearing pier.
    if (stone && (west || east) && p.y.rem_euclid(3) == 0)
        || (stone && south && p.x.rem_euclid(3) == 0)
        || (!stone && south && p.x.rem_euclid(4) == 0)
    {
        let x = if west {
            w + 0.18 * u
        } else if east {
            e - 0.18 * u
        } else {
            w + 0.5 * u
        };
        let z = if south { s - 0.16 * v } else { n + 0.5 * v };
        modeled_interiors::architecture_box(
            mesh,
            [
                x - 0.095 * u,
                x + 0.095 * u,
                -0.52 * v,
                -0.12 * v,
                z - 0.095 * v,
                z + 0.095 * v,
            ],
            shade,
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
    let Some(deck) = q::site(map, &a.tileset_id, p.x, p.y, a.metatile_id, a.tile_index) else {
        return false;
    };
    let snow = crate::minnesota::frame_snow_cover(frame, map, [p.x as f32, p.y as f32]) >= 0.5;
    cell(
        &mut mesh.solid,
        g.bounds(index % g.width, index / g.width).into(),
        p,
        deck,
        snow,
    );
    mesh.authored_cells[index] = Some("northstar/grand-rapids-quay");
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_support_is_below_and_inside_existing_plane() {
        let mut s = SurfaceMeshData::default();
        cell(
            &mut s,
            [0., 8., 0., 8.],
            IVec2::new(50, 75),
            q::Deck::Granite,
            false,
        );
        assert!(s.positions.iter().all(|p| p[0] >= 0.
            && p[0] <= 8.
            && p[2] >= 0.
            && p[2] <= 8.
            && p[1] <= 0.));
        assert!(s.positions.iter().any(|p| p[1] < 0.));
        assert!(s.positions.iter().any(|p| p[1] == 0.));
    }
}
