//! A sandy point rounds off more than a sheltered cove. Grade the first
//! dry row above the water, with one height shared by all four dry plots.
use std::collections::BTreeMap;

use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::{VisualTileSource, VisualWorldFrame};

use super::TerraceSourceRegion;
use crate::mesh::new_bark::{self, GroundMaterial};
use crate::mesh::{GridGeometry, SurfaceMeshData, terrace_datum};
use crate::minnesota;
use crate::profile::{JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT};

fn beach(map: &str) -> bool {
    minnesota::chunk(map) == Some("MnR18") || map == "MnR06C00R00"
}

/// At Needle Lake only the headlands below the lookout and the wooded
/// point west of the boathouse recede. Keep the pier and high rim level.
pub(in crate::mesh) fn graded(map: &str, p: IVec2) -> bool {
    if map == "MnR06C00R00" {
        ((24..60).contains(&p.x) && (64..76).contains(&p.y))
            || ((60..72).contains(&p.x) && (68..82).contains(&p.y))
    } else {
        minnesota::chunk(map) == Some("MnR18")
    }
}

pub(super) fn slope(
    native: &BTreeMap<(i32, i32), (usize, &VisualTileSource, bool)>,
    regions: &[TerraceSourceRegion],
    origin: IVec2,
    size: IVec2,
    wet: &[bool],
    levels: &mut [[f32; 4]],
) {
    if !regions.iter().any(|r| beach(&r.map)) {
        return;
    }
    let w = size.x as usize;
    let mut soil = vec![false; levels.len()];
    for (&(y, x), &(owner, source, land)) in native {
        let region = &regions[owner];
        let point = IVec2::new(x, y);
        if !graded(&region.map, point - region.cells[0].0) {
            continue;
        }
        // The grove uses the same fitted lawn beneath the trunks. Its
        // complete tree drawing is blocked, so use its ground even when
        // the source carries no walkable plots.
        let needle = region.map == "MnR06C00R00";
        let grove = needle
            && matches!(source.tileset_id.as_ref(), "johto" | "forest")
            && source.metatile_id == 5
            && matches!(source.tile_index, 0x1e | 0x1f | 0x2e | 0x2f | 0x3e | 0x3f);
        let ground = land && match source.tile_index {
            6 => new_bark::ground_material(source) == Some(GroundMaterial::Path),
            5 if needle => new_bark::ground_material(source) == Some(GroundMaterial::Lawn),
            _ => false,
        };
        if grove || ground {
            let p = point - origin;
            let i = p.y as usize * w + p.x as usize;
            soil[i] = !wet[i];
        }
    }
    for i in 0..soil.len() {
        if !soil[i] {
            continue;
        }
        let (x, z) = (i % w, i / w);
        if x < 2 || z < 2 || x + 1 >= w || z + 1 >= size.y as usize {
            continue;
        }

        // A cut or a change in the height of the shore ends the bevel.
        let shared = [(i, 0), (i - w, 1), (i - w - 1, 2), (i - 1, 3)];
        let high = levels[i][0];
        if high <= 0. || !shared.iter().all(|&(j, c)| {
            soil[j] && (levels[j][c] - high).abs() < 0.002
        }) {
            continue;
        }

        // Look one row past the toe. A straight run has four wet
        // neighbors, a projecting point has seven and a sheltered
        // inlet has one. The shared corner recedes accordingly.
        let mut exposure = 0.;
        for row in z - 2..=z + 1 {
            for col in x - 2..=x + 1 {
                let j = row * w + col;
                if wet[j] {
                    exposure += (high - levels[j][0]).clamp(0., high);
                }
            }
        }
        if exposure == 0. {
            continue;
        }

        let p = origin + IVec2::new(x as i32, z as i32);
        let Some(&(owner, _, _)) = native.get(&(p.y, p.x)) else { continue };
        let region = &regions[owner];
        let chart = (p - region.cells[0].0).as_vec2()
            + Vec2::from_array(minnesota::habitat::origin(&region.map));
        let ripple = new_bark::meadow_noise(chart.x * 0.46 + 7., chart.y * 0.43);
        let level = high - (exposure * (0.071 + ripple * 0.044)).min(high * 0.64);
        for (j, corner) in shared {
            levels[j][corner] = level;
        }
    }
}

/// Use the same sloping sand for the light at the top of the bank and
/// the slope below it. Keep the waterline, ledges and flat path intact.
pub(in crate::mesh) fn light(
    surface: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    grid: &GridGeometry,
) {
    if !frame.source_regions.iter().any(|r| beach(&r.map_id)) && !beach(&frame.map_id) {
        return;
    }
    let Some(datum) = frame.terrace_datum.as_deref() else { return };
    let step = 0.64;
    let scale = JUMP_LEDGE_HEIGHT / (2. * step * SOURCE_TILE_HEIGHT);
    for (i, uv) in surface.uvs.iter().enumerate() {
        // The open strand and the path above it have distinct UV roles.
        // Both sides of the join need the same derivative, including the
        // narrow top of a bank that inherited its sand from the next plot.
        let sand = (-61_000.0..-59_000.0).contains(&uv[1]);
        let shore = (-111_000.0..-109_000.0).contains(&uv[1]);
        let sod = (-91_000.0..-89_000.0).contains(&uv[1])
            || (-101_000.0..-99_000.0).contains(&uv[1]);
        if !(65_000.0..69_000.0).contains(&uv[0]) || !(sand || shore || sod) {
            continue;
        }
        let p = surface.positions[i];
        let cell = Vec2::new(
            (p[0] - grid.origin_x) / grid.tile_width,
            (p[2] - grid.origin_z) / grid.tile_height,
        );
        let coord = cell.floor().as_uvec2();
        if coord.x >= grid.width as u32 || coord.y >= grid.height as u32 {
            continue;
        }
        let map = frame.scenery_map_at(coord.x, coord.y);
        let local = frame.scenery_grid_origin_at(coord.x, coord.y) + coord.as_ivec2();
        if (sod && map != "MnR06C00R00") || !graded(map, local) {
            continue;
        }
        let at = frame.grid_origin.as_vec2() + cell;
        let delta = |axis: Vec2| {
            let a = terrace_datum::sample(Some(datum), at - axis * step)?;
            let b = terrace_datum::sample(Some(datum), at + axis * step)?;
            Some((a - b) * scale)
        };
        let Some((dx, dz)) = delta(Vec2::X).zip(delta(Vec2::Y)) else { continue };
        let n = Vec3::from_array(surface.normals[i]);
        let grade = Vec3::new(dx * grid.tile_height / grid.tile_width, 1., dz).normalize();
        // At the convex tip, the two triangles face different directions.
        // A shared normal keeps the light continuous even at that crossing.
        if n.y > 0.18 && grade.dot(n) > 0.12 {
            surface.normals[i] = grade.to_array();
        }
    }
}
