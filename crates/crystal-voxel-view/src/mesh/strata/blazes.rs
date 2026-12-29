//! Two strokes of trail paint on the actual top of a one-way rock shelf.
//! Use the final triangulation, including relief and terrace fitting.

use std::ops::Range;

use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::super::minnesota_route_art::clip_course;
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData};
use crate::minnesota;
use crate::scenery_finish::ATLAS_STONE_UV;

fn caps(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> Vec<Vec2> {
    let mut tips = Vec::new();
    for edge in frame.jump_ledges.iter().filter(|e| e.descent == IVec2::Y) {
        let start = edge.start - frame.grid_origin;
        let end = edge.end - frame.grid_origin;
        let Ok(row) = usize::try_from(start.y - 1) else { continue };
        if row >= g.height {
            continue;
        }
        for col in (start.x..end.x).step_by(4) {
            let Ok(x) = usize::try_from(col) else { continue };
            if x + 4 > g.width || col + 4 > end.x {
                continue;
            }
            let i = row * g.width + x;
            let owner = frame.scenery_map_at(cells[i].column, cells[i].row);
            if minnesota::route(owner)
                && cells[i..i + 4].iter().enumerate().all(|(j, cell)| {
                    let source = &cell.source;
                    source.tileset_id.as_ref() == "johto"
                        && source.metatile_id == 0x72
                        && usize::from(source.subtile_column) == j
                        && source.subtile_row == 3
                        && source.tile_index == 0x4c
                })
            {
                tips.push(Vec2::new(
                    g.origin_x + (col + 2) as f32 * g.tile_width,
                    g.origin_z + start.y as f32 * g.tile_height,
                ));
            }
        }
    }
    tips
}

fn section(
    mesh: &mut SurfaceMeshData,
    polygon: &[Vec3],
    normal: Vec3,
    lift: f32,
    color: [f32; 4],
) {
    if polygon.len() < 3 {
        return;
    }
    let base = mesh.positions.len() as u32;
    for &p in polygon {
        mesh.positions.push((p + Vec3::Y * lift).to_array());
        mesh.uvs.push(ATLAS_STONE_UV);
        mesh.colors.push(color);
        mesh.normals.push(normal.to_array());
    }
    for j in 1..polygon.len() - 1 {
        let a = polygon[j] - polygon[0];
        let b = polygon[j + 1] - polygon[0];
        if a.cross(b).length_squared() > 1e-8 {
            mesh.indices.extend([base, base + j as u32, base + j as u32 + 1]);
        }
    }
}

fn paint(mesh: &mut SurfaceMeshData, points: [Vec3; 3], tip: Vec2, g: &GridGeometry) {
    let normal = (points[1] - points[0]).cross(points[2] - points[0]).normalize_or_zero();
    if normal.y < 0.24 {
        return;
    }
    let unit = g.tile_height;
    for sign in [-1., 1.] {
        let across = |p: Vec3| sign * (p.x - tip.x) / g.tile_width;
        let depth = |p: Vec3| (tip.y - p.z) / unit - across(p) * 0.52;
        let half = clip_course(&points, across, 0., true);
        for stroke in [0.38, 1.10] {
            for (from, to, width, tint) in [
                (-0.096, 0.29, 1.12, [0.139, 0.066, 0.034, 1.]),
                (0., 0.222, 1.03, [0.99, 0.74, 0.32, 1.]),
            ] {
                let part = clip_course(&half, across, width, false);
                let part = clip_course(&part, depth, stroke + from, true);
                let part = clip_course(&part, depth, stroke + to, false);
                let lift = if from < 0. { 0.009 } else { 0.017 };
                section(mesh, &part, normal, lift * unit, tint);
            }
        }
    }
}

pub(super) fn mark(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    let tips = caps(frame, cells, g);
    if tips.is_empty() {
        return;
    }
    let Some(ranges) = &mesh.mineral_cap_ranges else { return };
    let (Some(first), Some(last)) = (ranges.first(), ranges.last()) else { return };
    let extent = Range { start: first.start, end: last.end };
    let surface = &mut mesh.solid;
    let start = surface.indices.len();
    for i in (0..start).step_by(3) {
        let a = surface.indices[i] as usize;
        if !extent.contains(&a) {
            continue;
        }
        let indices = [a, surface.indices[i + 1] as usize, surface.indices[i + 2] as usize];
        let cap = ranges.get(ranges.partition_point(|range| range.end <= a));
        if !cap.is_some_and(|r| indices.iter().all(|idx| r.contains(idx))) {
            continue;
        }
        let points = indices.map(|j| Vec3::from_array(surface.positions[j]));
        for &tip in &tips {
            if points.iter().all(|p| p.z > tip.y)
                || points.iter().all(|p| p.z < tip.y - 2. * g.tile_height)
                || points.iter().all(|p| p.x - tip.x > 1.13 * g.tile_width)
                || points.iter().all(|p| p.x - tip.x < -1.13 * g.tile_width)
            {
                continue;
            }
            paint(surface, points, tip, g);
        }
    }
}
