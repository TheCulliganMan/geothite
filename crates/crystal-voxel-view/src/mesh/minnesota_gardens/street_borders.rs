//! Low groundcover in drifts along sidewalks and the Duluth Lakewalk.

use std::f32::consts::TAU;

use bevy::math::{IVec2, Vec3};
use crystal_render_api::{CanopyStage, VisualTile, VisualWorldFrame};

use super::{Paint, colors, planting, radial};
use crate::mesh::new_bark::{GroundMaterial, lattice, meadow_noise, outdoor_material};
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};
use crate::minnesota;

#[derive(Clone, Copy)]
enum Edge {
    Pavement,
    Lake,
}

// A lawn meets a path either directly or across a second row of lawn.
// Don't follow a path across an intervening claim, step or map boundary.
fn border(
    frame: &VisualWorldFrame,
    mesh: &TerrainMeshData,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    owner: &str,
    index: usize,
) -> Option<(Edge, Vec3, bool)> {
    let height = mesh.footing_heights.get(index)?;
    let x = index % grid.width;
    let y = index / grid.width;
    let mut inset = None;
    for (dx, dy, out) in [(0, 1, Vec3::Z), (0, -1, Vec3::NEG_Z), (1, 0, Vec3::X), (-1, 0, Vec3::NEG_X)] {
        for distance in [1, 2] {
            let (Some(u), Some(v)) = (x.checked_add_signed(distance * dx), y.checked_add_signed(distance * dy))
            else {
                break;
            };
            if u >= grid.width || v >= grid.height {
                break;
            }
            let j = v * grid.width + u;
            let t = cells[j];
            if t.priority || mesh.authored_cells[j].is_some()
                || frame.scenery_map_at(t.column, t.row) != owner
            {
                break;
            }
            let source = &t.source;
            let edge = if owner == "MnDuluth"
                && source.metatile_id == 0x35 && source.tile_index == 0x14
                && matches!(source.tileset_id.as_ref(), "johto_modern" | "mn_duluth_expanded")
            {
                Edge::Lake
            } else {
                if mesh.footing_heights.get(j) != Some(height) {
                    break;
                }
                match (source.metatile_id, outdoor_material(owner, source)) {
                    (1 | 6 | 0x31 | 0x55, Some(GroundMaterial::Path | GroundMaterial::Pavers)) => Edge::Pavement,
                    (0 | 2 | 0x0a | 0x80, Some(GroundMaterial::Lawn)) => continue,
                    _ => break,
                }
            };
            if distance == 1 {
                return Some((edge, out, false));
            }
            inset = Some((edge, out, true));
        }
    }
    inset
}

// Each curved blade has a dark sheath, a folded middle and a sunlit tip.
// Spread the blades lengthwise along the curb so the rim stays visible.
fn tuft(surface: &mut SurfaceMeshData, root: Vec3, size: f32, turn: f32, dry: bool) {
    let tip: Paint = if dry { [0.70, 0.47, 0.16, 1.] } else { [0.29, 0.52, 0.13, 1.] };
    let base: Paint = if dry { [0.16, 0.069, 0.02, 1.] } else { [0.023, 0.096, 0.044, 1.] };
    let mid = std::array::from_fn(|i| base[i] * 0.45 + tip[i] * 0.55);
    let rise = Vec3::Y * size;
    for i in 0..8 {
        let axis = radial(turn + i as f32 * 2.4);
        let spread = axis * size;
        let reach = (turn + i as f32 * 0.382).fract();
        let wide = Vec3::Y.cross(spread) * (0.043 + reach * 0.027);
        let foot = root + spread * 0.052;
        let joint = root + spread * 0.17 + rise * (0.18 + 0.21 * reach);
        let end = root + spread * (0.414 - 0.13 * reach) + rise * (0.087 + 0.43 * reach);
        let normal = (Vec3::Y - axis * 0.76).normalize().to_array();
        for (points, paint) in [
            ([foot - wide * 0.4, joint - wide, joint + wide, foot + wide * 0.4], [base, mid, mid, base]),
            ([joint - wide, end - wide * 0.10, end + wide * 0.10, joint + wide], [mid, tip, tip, mid]),
        ] {
            append_quad_colors(surface, points.map(|v| v.to_array()), normal, [[0.; 2]; 4], paint);
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
) {
    if colors(&frame.map_id).is_none()
        && !frame.source_regions.iter().any(|r| colors(&r.map_id).is_some())
    {
        return;
    }
    let unit = grid.tile_height.min(grid.tile_width);
    for (i, t) in cells.iter().enumerate() {
        if t.priority || mesh.authored_cells[i].is_some()
            || !matches!(t.source.metatile_id, 0 | 2 | 0x0a | 0x80)
        {
            continue;
        }
        let map = frame.scenery_map_at(t.column, t.row);
        let Some([main, accent]) = colors(map) else { continue };
        if outdoor_material(map, &t.source) != Some(GroundMaterial::Lawn) {
            continue;
        }
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let turn = lattice(p.y - 219, p.x + 117);
        let vigor = lattice(p.x + 133, p.y + 22);
        let [x, z] = p.as_vec2().to_array();
        let patch = meadow_noise(x * 0.193 + 3.7, z * 0.193 + 6.8) + (vigor - 0.5) * 0.17;
        if patch < -0.068 {
            continue;
        }
        let Some((edge, out, inset)) = border(frame, mesh, cells, grid, map, i) else { continue };
        let water = matches!(edge, Edge::Lake);
        let threshold = if water { -0.068 } else { 0.029 };
        if patch < threshold + if inset { 0.19 } else { 0. } {
            continue;
        }
        let frost = minnesota::frame_snow_cover(frame, map, [x, z]) >= 0.5;
        if frost && (inset || patch < 0.16 || vigor < 0.39) {
            continue;
        }
        let dry = frost || frame.canopy_stage == CanopyStage::Bare;
        let (w, e, n, s) = grid.bounds(i % grid.width, i / grid.width);
        let height = mesh.footing_heights[i];
        let side = Vec3::Y.cross(out);
        let center = Vec3::new((w + e) * 0.5, height, (n + s) * 0.5);
        // Leave gaps in the street planting and let smaller shoots stray
        // further from the centre. Even the longest leaf stays on the lawn.
        let (root, size) = if water {
            (center + (side * (turn - 0.5) * 0.21 - out * 0.086) * unit, unit * (0.67 + vigor * 0.235))
        } else {
            let drift = lattice(p.x - 41, p.y + 227);
            if drift < (0.35 - patch).max(0.09) {
                continue;
            }
            let size = unit * (0.42 + vigor * 0.41 + patch.min(0.32) * 0.36);
            let room = unit * 0.48 - size * 0.43;
            let offset = side * (turn * 2. - 1.) + out * (drift * 2. - 1.);
            (center + offset * room, size)
        };
        let first = mesh.solid.positions.len();
        if (!frost && dry) || turn < if water { 0.58 } else { 0.28 } {
            tuft(&mut mesh.solid, root, size, turn * TAU, dry);
        } else {
            let flower = if dry || vigor < 0.24 {
                None
            } else if meadow_noise(z * 0.23, x * 0.23 + 13.) < -0.083 {
                Some(accent)
            } else {
                Some(main)
            };
            let scale = Vec3::new(1., 0.73 + 0.21 * turn, 1.) * size;
            planting::groundcover(&mut mesh.solid, root, scale, TAU * turn, flower, frost);
        }
        // A short companion tuft at the curb gives the fullest patches a
        // second tier. Keep the solitary winter silhouettes and lake reeds.
        if !water && !dry && !inset && patch > 0.13 && vigor < 0.67 {
            let tangent = if turn < 0.5 { side } else { -side };
            let foot = center + (tangent * 0.32 + out * 0.32) * unit;
            tuft(&mut mesh.solid, foot, unit * 0.36, TAU * vigor, false);
        }
        if !frost {
            crate::flower::mark_sway(&mut mesh.solid, first, height);
        }
    }
}
