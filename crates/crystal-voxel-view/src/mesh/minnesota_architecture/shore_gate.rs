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
    let ink = [0.083, 0.102, 0.138];
    let pine = [0.025, 0.225, 0.245];
    let red = [0.475, 0.118, 0.058];
    let amber = [1., 0.669, 0.239];
    let sky = [0.348, 0.665, 0.722];
    block(m, 0.15, 7.85, 0., 0.18, 0.15, 7.85, [0.38, 0.31, 0.25]);
    block(m, 0.55, 7.45, 0.17, 3.71, 0.55, 7.45, shadow);
    for j in 0..10 {
        let y = 0.35 + j as f32 * 0.302;
        let timber = if j % 3 == 0 { [0.51, 0.225, 0.11] } else { cedar };
        block(m, 0.51, 7.49, y, y + 0.293, 0.51, 7.49, timber);
    }
    for x in [0.37, 7.24] {
        for z in [0.37, 7.24] {
            block(m, x, x + 0.39, 0.18, 3.57, z, z + 0.39, red);
            block(m, x - 0.05, x + 0.44, 0.16, 0.48, z - 0.05, z + 0.44, ink);
            block(m, x - 0.04, x + 0.43, 3.07, 3.18, z - 0.04, z + 0.43, brass);
        }
    }

    // Build the same divided lights from either approach. Depth increases
    // outwards from the centre of the room. The long south and north walls
    // have continuous sills, the short east and west bays face the warps.
    for (side, positive) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut trim = |a, b, low, high, inner: f32, outer: f32, paint| {
            let (near, far) = if positive {
                (4. + inner, 4. + outer)
            } else {
                (4. - outer, 4. - inner)
            };
            if side {
                block(m, near, far, low, high, a, b, paint);
            } else {
                block(m, a, b, low, high, near, far, paint);
            }
        };
        let centres: &[f32] = if side { &[2.22] } else { &[2.38, 5.62] };
        for &c in centres {
            trim(c - 1.40, c + 1.40, 1.11, 2.97, 3.43, 3.62, ink);
            for dx in [-0.61, 0.61] {
                trim(c + dx - 0.535, c + dx + 0.535, 1.32, 2.78, 3.57, 3.64, glass);
                trim(c + dx - 0.535, c + dx + 0.535, 2.27, 2.78, 3.63, 3.65, sky);
                trim(c + dx - 0.035, c + dx + 0.035, 1.30, 2.79, 3.61, 3.71, shadow);
            }
            trim(c - 1.21, c + 1.21, 2.19, 2.29, 3.64, 3.72, shadow);
            trim(c - 0.07, c + 0.07, 1.17, 2.96, 3.59, 3.74, red);
            trim(c - 1.48, c + 1.48, 1.03, 1.18, 3.43, 3.81, brass);
            trim(c - 1.45, c + 1.45, 2.96, 3.10, 3.45, 3.72, red);
            trim(c - 1.36, c + 1.36, 0.45, 0.94, 3.47, 3.56, pine);
            for offset in [-1.17, -0.88, 0.88, 1.17] {
                trim(c + offset - 0.051, c + offset + 0.051, 0.48, 0.91, 3.54, 3.59, brass);
            }
        }
        if side {
            // Two lanes enter the gate from the side. The brass hardware,
            // light and sill stay on the wall side of the collision line.
            trim(4.39, 7.15, 0.18, 3.33, 3.46, 3.65, ink);
            for c in [5.17, 6.37] {
                trim(c - 0.56, c + 0.56, 0.24, 3.12, 3.62, 3.72, pine);
                trim(c - 0.41, c + 0.41, 1.51, 2.81, 3.70, 3.74, glass);
                trim(c - 0.43, c + 0.43, 2.24, 2.34, 3.71, 3.78, ink);
                trim(c - 0.04, c + 0.04, 1.51, 2.81, 3.73, 3.79, ink);
                trim(c - 0.40, c + 0.40, 0.39, 0.49, 3.70, 3.76, brass);
            }
            for c in [5.54, 6.0] {
                trim(c - 0.05, c + 0.05, 1.04, 1.43, 3.69, 3.86, brass);
            }
            trim(4.40, 7.15, 0.09, 0.24, 3.45, 3.98, [0.53, 0.47, 0.36]);
            trim(4.34, 7.22, 3.13, 3.24, 3.59, 3.82, brass);
            // The slatted vent follows the roof peak, above the entry lamp.
            for i in 0..4 {
                let mid = 3.96 + i as f32 * 0.16;
                let extent = 0.99 - i as f32 * 0.205;
                trim(4. - extent, 4. + extent, mid, mid + 0.105, 3.88, 3.966, pine);
            }
        } else {
            trim(3.86, 4.14, 0.19, 3.51, 3.45, 3.62, red);
        }
        for y in [1.98, 2.75] {
            trim(3.71, 4.29, y, y + 0.11, 3.52, 3.94, ink);
        }
        trim(3.956, 4.044, 2.06, 2.77, 3.88, 3.92, brass);
        trim(0.18, 7.82, 3.39, 3.62, 3.40, 3.82, shadow);
        trim(0.14, 7.86, 3.59, 3.72, 3.64, 3.87, brass);
        let wick = m.positions.len();
        let [a, b] = if positive { [7.59, 7.89] } else { [0.11, 0.41] };
        if side {
            block(m, a, b, 2.05, 2.78, 3.78, 4.22, amber);
        } else {
            block(m, 3.78, 4.22, 2.05, 2.78, a, b, amber);
        }
        m.uvs[wick..].fill([crate::scenery_finish::ATLAS_LIGHT_UV[0], 0.53]);
    }
    // Copper standing seams remain visible through the light snow cover.
    let north = base + 3.72 * unit;
    let ridge = base + 4.95 * unit;
    let roof = [0.047, 0.255, 0.295];
    let point = |x: f32, y: f32, z: f32| Vec3::new(w + x * u, y, n + z * v);
    block(m, 0.03, 7.97, 4.89, 5.04, 3.83, 4.17, pine);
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
            let patina = (i as f32 * 2.75 + 0.73).cos() * 0.07;
            roof.map(|channel| channel * (1. + patina))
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
