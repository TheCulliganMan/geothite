//! A sandy point rounds off more than a sheltered cove. Grade the first
//! dry rows above the water, with one height shared by all four dry plots.
use std::collections::BTreeMap;

use bevy::math::{IVec2, Vec2, Vec3};
use crystal_render_api::{VisualTileSource, VisualWorldFrame};

use super::TerraceSourceRegion;
use crate::mesh::new_bark::{self, GroundMaterial};
use crate::mesh::{GridGeometry, SurfaceMeshData, terrace_datum};
use crate::minnesota;
use crate::profile::{CellShape, JUMP_LEDGE_HEIGHT, SOURCE_TILE_HEIGHT, SolidKind, shape_for_source};

fn beach(map: &str) -> bool {
    beach_lawn(map) || minnesota::chunk(map) == Some("MnR18")
}

fn beach_lawn(map: &str) -> bool {
    matches!(map, "MnR06C00R00" | "MnR07C00R00") || minnesota::chunk(map) == Some("MnR11")
        || inlet(map)
}

// Small northern basins set into a higher grass terrace. On Birch
// Island the inlet continues over the seam into the short east section.
fn inlet(map: &str) -> bool {
    matches!(map, "MnR08C00R00" | "MnR08C01R00" | "MnR17C00R00" | "MnR17C00R01")
}

/// Ease the headlands below the lookout, the bends at the boathouse
/// and the wooded bank opposite the long pier. Keep the high rim,
/// stairs and the actual decks level.
pub(in crate::mesh) fn graded(map: &str, p: IVec2) -> bool {
    if map == "MnR06C00R00" {
        ((24..60).contains(&p.x) && (64..76).contains(&p.y))
            || ((60..72).contains(&p.x) && (68..82).contains(&p.y))
            || ((75..84).contains(&p.x) && (88..95).contains(&p.y))
    } else if map == "MnR07C00R00" {
        (64..104).contains(&p.x) && (20..26).contains(&p.y)
    } else {
        match map {
            "MnR08C00R00" => (108..128).contains(&p.x) && (52..78).contains(&p.y),
            "MnR08C01R00" => (0..17).contains(&p.x) && (52..78).contains(&p.y),
            "MnR17C00R00" => (35..85).contains(&p.x) && (41..78).contains(&p.y),
            "MnR17C00R01" => (2..60).contains(&p.x) && (0..33).contains(&p.y),
            _ => minnesota::chunk(map) == Some("MnR18") || super::north_shore::outlet(map, p),
        }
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
        let lawn = beach_lawn(&region.map);
        let grove = lawn
            && matches!(source.tileset_id.as_ref(), "johto" | "forest")
            && source.metatile_id == 5
            && matches!(source.tile_index, 0x1e | 0x1f | 0x2e | 0x2f | 0x3e | 0x3f);
        let ground = land && match source.tile_index {
            6 => new_bark::ground_material(source) == Some(GroundMaterial::Path),
            5 if lawn => new_bark::ground_material(source) == Some(GroundMaterial::Lawn),
            _ => false,
        };
        // In the bends a drawn tree can include a flower, stump or
        // sign at ground level. The whole wooded plot follows the bank.
        let shape = shape_for_source(source);
        let wooded = (minnesota::chunk(&region.map) == Some("MnR11") || inlet(&region.map))
            && !crate::mesh::outdoor_mountains::permanent(source, shape);
        // A blocked strip can still be the first dry cell that shares
        // the grade. Excluding it forced the whole descent onto a single
        // vertical face at the edge of the trail.
        let bank = matches!(region.map.as_str(), "MnR06C00R00" | "MnR07C00R00")
            && (shape == CellShape::ShoreBand || shape.solid_kind() == SolidKind::Tree);
        if grove || ground || wooded || bank {
            let p = point - origin;
            let i = p.y as usize * w + p.x as usize;
            soil[i] = !wet[i];
        }
    }
    for i in 0..soil.len() {
        if !soil[i] && !wet[i] {
            continue;
        }
        let (x, z) = (i % w, i / w);
        if x < 2 || z < 2 || x + 1 >= w || z + 1 >= size.y as usize {
            continue;
        }

        // A cut or a change in the height of the shore ends the bevel.
        let shared = [(i, 0), (i - w, 1), (i - w - 1, 2), (i - 1, 3)];
        let Some((dry, corner)) = shared.into_iter().find(|&(j, _)| soil[j]) else {
            continue;
        };
        let p = origin + IVec2::new(x as i32, z as i32);
        let Some(&(owner, _, _)) = native.get(&(p.y, p.x)) else { continue };
        let region = &regions[owner];
        let basin = inlet(&region.map);
        let high = levels[dry][corner];
        if (!basin && high <= 0.) || !shared.iter().all(|&(j, c)| {
            (basin && wet[j]) || (soil[j] && (levels[j][c] - high).abs() < 0.002)
        }) {
            continue;
        }
        let chart = (p - region.cells[0].0).as_vec2()
            + Vec2::from_array(minnesota::habitat::origin(&region.map));
        let ripple = new_bark::meadow_noise(chart.x * 0.46 + 7., chart.y * 0.43);

        if beach_lawn(&region.map) {
            // A tree-lined bend may be two full courses above the pool.
            // Share the descent over the last few dry cells. At Needle
            // Point the sand is only two walking tiles deep, so use a
            // shorter run there than on the wooded North Shore.
            // Keep the last dry vertex just above the water. Otherwise
            // the last row of the slope climbs back up to the full height
            // of the turf and exposes a vertical green face.
            let (reach, lip) = if basin {
                (3.95 + ripple * 0.74, 0.19)
            } else if minnesota::chunk(&region.map) == Some("MnR11") {
                (3.68 + ripple * 0.92, 0.23)
            } else {
                (3.09 + ripple * 0.53, 0.42)
            };
            let mut cut = 0_f32;
            for row in z.saturating_sub(5)..(z + 5).min(size.y as usize) {
                for col in x.saturating_sub(5)..(x + 5).min(w) {
                    let j = row * w + col;
                    if !wet[j] || levels[j][0] >= high {
                        continue;
                    }
                    let dx = x.abs_diff(x.clamp(col, col + 1)) as f32;
                    let dz = z.abs_diff(z.clamp(row, row + 1)) as f32;
                    let t = ((dx.hypot(dz) + lip) / reach).min(1.);
                    let weight = (1. - t) * (1. - t) * (1. + 2. * t);
                    cut = cut.max(weight * (high - levels[j][0]));
                }
            }
            for (j, c) in shared {
                if soil[j] {
                    levels[j][c] = high - cut;
                }
            }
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
    let graded_bank = |map: &str| map == "MnDevilsKettle" || beach(map);
    if !frame.source_regions.iter().any(|r| graded_bank(&r.map_id)) && !graded_bank(&frame.map_id) {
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
        let river = (minnesota::chunk(map) == Some("MnR11") || map == "MnDevilsKettle")
            && super::north_shore::flowing(map, local);
        if !river && ((sod && !beach_lawn(map)) || !graded(map, local)) {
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
            if river && (sod || sand) && grade.y < 0.95 {
                // Turf and dirt trails both run to the lip. Expose damp
                // basalt only where the bank steepens beside the rapids.
                let point = local.as_vec2() + cell.fract();
                let wet = super::north_shore::exposure(map, point.to_array());
                if wet > 0. {
                    let seep = new_bark::meadow_noise(point.x * 0.71 + 4., point.y * 0.49);
                    let shade = Vec3::new(0.154, 0.178, 0.186) * (0.96 + 0.47 * seep);
                    let [r, g, b, a] = surface.colors[i];
                    let grade = ((0.95 - grade.y) * 3.1).clamp(0., 1.);
                    let deposit = wet * grade * (0.87 - 0.34 * seep).min(1.);
                    let bare = (1. - 1.5 * (b - 0.27).max(0.)).max(0.);
                    let color = Vec3::new(r, g, b).lerp(shade, bare * deposit);
                    surface.colors[i] = color.extend(a).to_array();
                }
            }
        }
    }
}
