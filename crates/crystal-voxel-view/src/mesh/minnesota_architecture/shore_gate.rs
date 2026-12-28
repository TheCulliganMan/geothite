//! Native Mothlight shore gate: the four solid central blocks support the
//! shelter, not the two external warp lanes. Both seasons share the model.
use super::*;
use crate::mesh::{append_quad_colors, modeled_exteriors::bridge_craft_block};
use bevy::prelude::IVec2;
use crystal_core::northstar::winter_scenery::cedar_shore_gate_source;

const MAP: &str = "MnMaraisCedarApproach";
fn origin(frame: &VisualWorldFrame, cells: &[&VisualTile], g: &GridGeometry) -> Option<[usize; 2]> {
    let local = |t: &VisualTile| {
        frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
    };
    let t = cells
        .iter()
        .find(|t| frame.scenery_map_at(t.column, t.row) == MAP && local(t) == IVec2::new(40, 24))?;
    let (left, top) = (t.column as usize, t.row as usize);
    if left + 8 > g.width || top + 8 > g.height {
        return None;
    }
    (0..8)
        .all(|y| {
            (0..8).all(|x| {
                let t = cells[(top + y) * g.width + left + x];
                let s = &t.source;
                let p = local(t);
                frame.scenery_map_at(t.column, t.row) == MAP
                    && p == IVec2::new(40 + x as i32, 24 + y as i32)
                    && s.subtile_column == p.x.rem_euclid(4) as u8
                    && s.subtile_row == p.y.rem_euclid(4) as u8
                    && cedar_shore_gate_source(
                        MAP,
                        &s.tileset_id,
                        p.x,
                        p.y,
                        s.metatile_id,
                        s.tile_index,
                    )
            })
        })
        .then_some([left, top])
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    if let Some([left, top]) = origin(frame, cells, g) {
        for y in top..top + 8 {
            claimed[y * g.width + left..y * g.width + left + 8].fill(true);
        }
    }
}
fn face(m: &mut SurfaceMeshData, p: [Vec3; 4], color: [f32; 3]) {
    let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
    append_quad_colors(
        m,
        p.map(|v| v.to_array()),
        normal.to_array(),
        [[0.; 2]; 4],
        [[color[0], color[1], color[2], 1.]; 4],
    );
}
fn shelter(m: &mut SurfaceMeshData, b: [f32; 4], base: f32, snow: bool) {
    let [w, e, n, s] = b;
    let u = (e - w) / 8.;
    let v = (s - n) / 8.;
    let unit = u.min(v);
    let cedar = [0.38, 0.20, 0.092];
    let shadow = [0.15, 0.075, 0.04];
    let brass = [0.68, 0.43, 0.13];
    let glass = [0.13, 0.37, 0.48];
    let block =
        |m: &mut SurfaceMeshData, x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, c| {
            bridge_craft_block(
                m,
                [
                    w + x0 * u,
                    w + x1 * u,
                    base + y0 * unit,
                    base + y1 * unit,
                    n + z0 * v,
                    n + z1 * v,
                ],
                0.035 * unit,
                c,
                4.,
                unit,
            )
        };
    // Original blocked core only; neither side walkway nor warp extends here.
    block(m, 0.15, 7.85, 0., 0.15, 0.15, 7.85, [0.36, 0.29, 0.22]);
    for x in [0.45, 3.82, 7.15] {
        for z in [0.55, 7.0] {
            block(m, x, x + 0.40, 0.15, 3.52, z, z + 0.40, cedar);
            block(
                m,
                x - 0.08,
                x + 0.48,
                0.15,
                0.38,
                z - 0.08,
                z + 0.48,
                shadow,
            );
        }
    }
    // Two real glazed counter bays with individual trim, mullions, brass and
    // timber apron. Open sides are bounded by the native impassable plot.
    block(m, 0.6, 7.4, 0.2, 1.20, 3.20, 6.48, cedar);
    block(m, 0.55, 7.45, 1.20, 1.42, 3.1, 6.6, shadow);
    block(m, 0.8, 7.2, 1.42, 3.25, 3.28, 3.48, shadow);
    for x in [1.1, 4.25] {
        block(m, x, x + 2.65, 1.62, 3.08, 3.24, 3.48, glass);
        block(m, x + 1.27, x + 1.38, 1.62, 3.08, 3.16, 3.28, cedar);
        block(m, x, x + 2.65, 2.30, 2.43, 3.16, 3.28, cedar);
    }
    for x in [0.92, 7.08] {
        block(m, x - 0.12, x + 0.12, 2.75, 3.10, 6.80, 7.03, brass);
    }
    block(m, 0.18, 7.82, 3.40, 3.62, 0.18, 0.50, shadow);
    block(m, 0.18, 7.82, 3.40, 3.62, 7.50, 7.82, shadow);
    // Standing-seam hip roof, strongly copper in clear weather; powder on
    // the true upward surfaces only. Dark valleys and flashing stay legible.
    let north = base + 3.72 * unit;
    let ridge = base + 4.95 * unit;
    let roof = [0.055, 0.25, 0.29];
    let point = |x: f32, y: f32, z: f32| Vec3::new(w + x * u, y, n + z * v);
    for i in 0..10 {
        let a = 0.08 + 7.84 * i as f32 / 10.;
        let b = 0.08 + 7.84 * (i + 1) as f32 / 10.;
        let c = if snow {
            if i % 3 == 0 {
                [0.63, 0.75, 0.81]
            } else {
                [0.77, 0.85, 0.88]
            }
        } else {
            roof
        };
        face(
            m,
            [
                point(a, north, 0.1),
                point(a, ridge, 4.),
                point(b, ridge, 4.),
                point(b, north, 0.1),
            ],
            c,
        );
        face(
            m,
            [
                point(a, ridge, 4.),
                point(a, north, 7.9),
                point(b, north, 7.9),
                point(b, ridge, 4.),
            ],
            c,
        );
        let seam = if snow {
            [0.35, 0.47, 0.50]
        } else {
            [0.08, 0.36, 0.39]
        };
        for (z0, z1, y0, y1) in [(0.1, 4., north, ridge), (4., 7.9, ridge, north)] {
            face(
                m,
                [
                    point(a, y0 + 0.018 * unit, z0),
                    point(a, y1 + 0.018 * unit, z1),
                    point(a + 0.035, y1 + 0.018 * unit, z1),
                    point(a + 0.035, y0 + 0.018 * unit, z0),
                ],
                seam,
            );
        }
    }
    // Close the two gables without extending beyond the authenticated wall.
    for east in [false, true] {
        let x = if east { 7.92 } else { 0.08 };
        let mut p = [
            point(x, north, 0.1),
            point(x, ridge, 4.),
            point(x, north, 7.9),
        ];
        if !east {
            p.reverse();
        }
        let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
        let start = m.positions.len() as u32;
        for v in p {
            m.positions.push(v.to_array());
            m.normals.push(normal.to_array());
            m.uvs.push([0.; 2]);
            m.colors.push([cedar[0], cedar[1], cedar[2], 1.]);
        }
        m.indices.extend([start, start + 1, start + 2]);
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    let Some([left, top]) = origin(frame, cells, g) else {
        return;
    };
    if (top..top + 8).any(|y| {
        (left..left + 8)
            .any(|x| claimed[y * g.width + x] || mesh.authored_cells[y * g.width + x].is_some())
    }) {
        return;
    }
    let (w, _, n, _) = g.bounds(left, top);
    let (_, e, _, s) = g.bounds(left + 7, top + 7);
    let base = mesh.footing_heights[top * g.width + left];
    let snow = crate::minnesota::frame_snow_cover(frame, MAP, [44., 28.]) >= 0.5;
    let start = mesh.solid.positions.len();
    shelter(&mut mesh.solid, [w, e, n, s], base, snow);
    mesh.solid
        .cutaway_ranges
        .push(start..mesh.solid.positions.len());
    for y in top..top + 8 {
        for x in left..left + 8 {
            claimed[y * g.width + x] = true;
            mesh.authored_cells[y * g.width + x] = Some("northstar/cedar-shore-gate");
        }
    }
}
#[cfg(test)]
#[test]
fn shore_gate_snow_keeps_native_source_footprint_and_copper_geometry() {
    let (mut green, mut snow) = (SurfaceMeshData::default(), SurfaceMeshData::default());
    shelter(&mut green, [0., 64., 0., 64.], 0., false);
    shelter(&mut snow, [0., 64., 0., 64.], 0., true);
    assert_eq!(green.positions, snow.positions);
    assert_eq!(green.indices, snow.indices);
    assert_ne!(green.colors, snow.colors);
    assert!(snow.normals.iter().all(|n| n.iter().all(|v| v.is_finite())));
    assert!(
        snow.positions
            .iter()
            .all(|p| (0. ..=64.).contains(&p[0]) && (0. ..=64.).contains(&p[2]))
    );
}
