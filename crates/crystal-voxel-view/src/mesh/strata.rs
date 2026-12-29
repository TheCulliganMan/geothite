//! Regional rock assemblies. The large pieces grow out of the final sculpted
//! mineral surface. Wave-cut pieces stay in one existing shoreline cell.

use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, UVec2, Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::new_bark::{lattice, meadow_noise};
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, outdoor_mountains, shore_ecology};
use crate::minnesota;
use crate::minnesota::habitat::{self, Habitat};
use crate::model_storage::{Source, include_model, pieces};
use crate::profile::CellShape;
use crate::scenery_finish::{ATLAS_LIGHT_UV, ATLAS_PAINT_UV, ATLAS_STONE_UV, SOURCE_STONE_UV};

mod blazes;
pub(super) mod winona;

fn geology(
    source: Source<'_>,
    limit: usize,
    is_rock: impl Fn(&str) -> bool,
) -> Option<pieces::Collection> {
    let mut parts = pieces::read(source, limit)?;
    for (name, piece) in &mut parts {
        if is_rock(name) {
            piece.soften_stone();
        }
    }
    Some(parts)
}

fn specimen(habitat: Habitat, small: bool) -> Option<&'static pieces::Piece> {
    static LIBRARY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let pair = match habitat {
        Habitat::Superior => ["SplitBasalt", "BasaltSkerries"],
        Habitat::Bluffs | Habitat::Bottomland => ["LimestoneBench", "LimestoneShingle"],
        Habitat::Iron => ["JasperFold", "IronFlake"],
        _ => ["ShieldGranite", "GlacialThrow"],
    };
    LIBRARY
        .get_or_init(|| {
            geology(include_model!("models/northstar_geology/strata.glb"), 48_000, |_| true)
        })
        .as_ref()?
        .get(pair[usize::from(small)])
}

fn pigment(rgb: Vec3, normal: Vec3, height: f32, snow: f32) -> Vec3 {
    let sky = ((normal.y - 0.32) * 1.68).clamp(0., 1.);
    let cap = sky * sky * snow * (height * 4.1).clamp(0., 1.);
    let shade = 0.54 + 0.47 * (height * 1.8).clamp(0., 1.);
    rgb.lerp(Vec3::new(0.74, 0.85, 0.94), cap * 0.95) * shade
}

/// Match the intrados of the signed, recessed opening after relief fitting.
/// Only flanking rock can carry a broad outer face. At an exposed corner
/// squeeze the outer courses into the jamb, keeping the opening full size.
pub(super) fn threshold(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    [x, z]: [usize; 2],
    map: &str,
    local: IVec2,
    clearance: f32,
    shoulders: [bool; 2],
) {
    static LIBRARY: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    let Some(kit) = LIBRARY
        .get_or_init(|| {
            geology(
                include_model!("models/northstar_geology/thresholds.glb"),
                180_000,
                |name| matches!(name, "Shield" | "Hollow"),
            )
        })
        .as_ref()
    else {
        return;
    };
    let point = (local.as_vec2() + Vec2::ONE).to_array();
    let name = match Habitat::at(map, point) {
        Habitat::Bluffs | Habitat::Bottomland => "Hollow",
        Habitat::Iron => "Crib",
        _ => "Shield",
    };
    let snow = minnesota::snow_at(mesh.snow_ground, map, point);
    let (center, _, _, south) = g.bounds(x + 1, z + 1);
    let root = Vec3::new(center, 0., south);
    let scale = Vec3::new(g.tile_width, clearance / 3.3, g.tile_height);
    let start = mesh.solid.positions.len();
    let mut place = |piece: &pieces::Piece, frost: bool| {
        piece.append(&mut mesh.solid, root, scale, Quat::IDENTITY, |p, n, rgb, light| {
            if light.max_element() > 0. {
                return (rgb, ATLAS_LIGHT_UV);
            }
            let at = p / scale;
            let sun = (1. + at.z / 1.94).clamp(0., 1.);
            let damp = 0.71 + 0.29 * (at.y * 1.52).clamp(0., 1.);
            let dust = (n.y * 2.4 - 1.25).clamp(0., 1.)
                * snow * sun * (at.y * 3.).clamp(0., 1.);
            let stone = !frost && name != "Crib" && rgb.y <= rgb.x.max(rgb.z);
            let uv = if stone { ATLAS_STONE_UV } else { ATLAS_PAINT_UV };
            let mut color = rgb.lerp(Vec3::new(0.75, 0.86, 0.97), dust * 0.86);
            if name == "Crib" {
                let delta = Vec3::new(at.x.abs() - 1.293, at.y - 2.096, at.z - 0.531);
                let gain = (1. - delta.length() * 0.78).max(0.);
                color *= Vec3::ONE + Vec3::new(1.6, 0.69, 0.17) * gain * gain;
            }
            (color * (0.016 + 0.984 * sun * sun) * damp, uv)
        });
    };
    if let Some(piece) = kit.get(name) {
        place(piece, false);
        if snow >= 0.5 && let Some(ice) = kit.get("Frost") {
            place(ice, true);
        }
    }
    if shoulders == [true, true] {
        return;
    }
    for i in start..mesh.solid.positions.len() {
        let position = &mut mesh.solid.positions[i];
        let dx = (position[0] - center) / g.tile_width;
        if dx.abs() <= 0.85 || shoulders[usize::from(dx > 0.)] {
            continue;
        }
        let inset = 0.12;
        position[0] = center + dx.signum() * (0.85 + (dx.abs() - 0.85) * inset) * g.tile_width;
        let mut normal = Vec3::from_array(mesh.solid.normals[i]);
        normal.x /= inset;
        mesh.solid.normals[i] = normal.normalize_or_zero().to_array();
    }
}

/// Size the water-worn fragments for the largest possible bank inset.
pub(super) fn shallows(
    mesh: &mut SurfaceMeshData,
    root: Vec3,
    along: Vec3,
    out: Vec3,
    variation: f32,
    habitat: Habitat,
    winter: bool,
) {
    let Some(model) = specimen(habitat, true) else { return };
    let size = along.length() * (0.266 + 0.058 * variation);
    let width = size / model.radius();
    let scale = Vec3::new(width, size * (0.87 + 0.46 * variation), width);
    let yaw = out.x.atan2(out.z) + (variation - 0.5) * 1.42;
    let turn = Quat::from_rotation_y(yaw);
    let snow = if winter { 1. } else { 0. };
    let uv = [shore_ecology::ROOTED_WATER_UV, SOURCE_STONE_UV[1]];
    model.append(mesh, root, scale, turn, |p, n, rgb, _| {
        let h = p.y / size;
        let wet = 0.46 + 0.54 * (h * 3.3).clamp(0., 1.);
        (pigment(rgb, n, h, snow) * wet, uv)
    });
}

#[derive(Clone, Copy)]
struct Seat {
    point: Vec3,
    offset: f32,
    slope: f32,
}

/// A cap need not be flat or aligned with the unsculpted cliff beneath it.
/// Select its real, most nearly level vertex close to each interior joint.
fn seats(mesh: &TerrainMeshData, g: &GridGeometry) -> Vec<Option<Seat>> {
    let Some(ranges) = &mesh.mineral_cap_ranges else { return Vec::new() };
    if ranges.is_empty() {
        return Vec::new();
    }
    let mut result = vec![None::<Seat>; g.width * g.height];
    for i in ranges.iter().flat_map(|range| range.clone()) {
        let point = Vec3::from_array(mesh.solid.positions[i]);
        let slope = 1. - mesh.solid.normals[i][1];
        if slope > 0.21 {
            continue;
        }
        let at = Vec2::new(
            (point.x - g.origin_x) / g.tile_width,
            (point.z - g.origin_z) / g.tile_height,
        );
        let joint = at.round();
        let offset = at.distance(joint);
        if offset > 0.24 || joint.min_element() < 1.
            || joint.x >= g.width as f32 || joint.y >= g.height as f32
        {
            continue;
        }
        let index = joint.y as usize * g.width + joint.x as usize;
        let slot = &mut result[index];
        if slot.is_none_or(|s| offset + slope < s.offset + s.slope) {
            *slot = Some(Seat { point, offset, slope });
        }
    }
    result
}

/// Leave paths, terrace edges, portals, occupied cells and all walkable
/// mineral untouched, including when a cliff belongs to a connected map.
pub(super) fn escarpments(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
) {
    if !minnesota::route(&frame.map_id)
        && !frame.source_regions.iter().any(|r| minnesota::route(&r.map_id))
    {
        return;
    }
    blazes::mark(mesh, frame, cells, g);
    let unit = g.tile_width.min(g.tile_height);
    for (i, seat) in seats(mesh, g).into_iter().enumerate() {
        let Some(seat) = seat else { continue };
        let tile = cells[i];
        let map = frame.scenery_map_at(tile.column, tile.row);
        if !minnesota::route(map) {
            continue;
        }
        let local = frame.scenery_grid_origin_at(tile.column, tile.row)
            + IVec2::new(tile.column as i32, tile.row as i32);
        let chart = local + Vec2::from_array(habitat::origin(map)).as_ivec2();
        let (x, z) = (chart.x, chart.y);
        if x.rem_euclid(2) != 0 || z.rem_euclid(2) != 0 {
            continue;
        }
        let noise = meadow_noise(x as f32 * 0.081, z as f32 * 0.081);
        let sample = lattice(x - 43, z + 83);
        if sample > 0.16 + noise * 0.34 {
            continue;
        }
        let clear = |width: usize| {
            let (col, row) = (i % g.width, i / g.width);
            col >= width && row >= width && col + width <= g.width && row + width <= g.height
                && (row-width..row+width).all(|b| {
                    (col-width..col+width).all(|a| {
                        let j = b * g.width + a;
                        let t = cells[j];
                        mesh.authored_cells[j].is_none()
                            && !t.priority
                            && frame.scenery_map_at(t.column, t.row) == map
                            && outdoor_mountains::permanent(&t.source, shapes[j])
                            && !outdoor_mountains::walking_surface(
                                frame, UVec2::new(a as u32, b as u32),
                            )
                    })
                })
        };
        if !clear(1) {
            continue;
        }
        let broad = sample < 0.072 && clear(2);
        let area = Habitat::at(map, local.as_vec2().to_array());
        let Some(model) = specimen(area, !broad) else { continue };
        let age = lattice(x + 19, z - 32);
        let radius = if broad { 1.08 + 0.55 * age } else { 0.53 + 0.21 * age };
        let width = radius * unit / model.radius();
        let rise = width * (0.62 + 0.37 * lattice(x, z));
        let yaw = noise * 1.64 + (lattice(z + 82, x) - 0.5) * 3.67;
        let turn = Quat::from_rotation_y(yaw);
        let scale = Vec3::new(width, rise, width);
        let at = seat.point - Vec3::Y * (0.13 + 1.03 * seat.slope) * width;
        let snow = minnesota::frame_snow_cover(frame, map, local.as_vec2().to_array());
        model.append(&mut mesh.solid, at, scale, turn, |p, n, rgb, _| {
            let color = pigment(rgb, n, p.y / rise, snow);
            (color * (0.87 + 0.18 * age), ATLAS_STONE_UV)
        });
    }
}
