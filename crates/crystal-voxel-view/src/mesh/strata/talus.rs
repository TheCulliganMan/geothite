//! Fractures along dry exposed mountain toes. Keep every fallen slab
//! rooted on one edge and leave a clear center on the adjoining plot.

use bevy::math::{IVec2, Quat, Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, Seat, TerrainMeshData, outdoor_mountains, pigment, specimen};
use crate::mesh::new_bark::{
    GroundMaterial, crevice_plant, ground_material, lattice, meadow_noise, pebble, straw,
};
use crate::mesh::{mountain_flanks, wooded_terraces};
use crate::minnesota;
use crate::minnesota::habitat::{self, Habitat};
use crate::profile::{CellShape, SolidKind};
use crate::scenery_finish::ATLAS_STONE_UV;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Trail,
    Lawn,
    TallGrass,
    Grove,
}

fn surface(tile: &VisualTile, shape: CellShape, claim: Option<&str>) -> Option<Surface> {
    match claim {
        Some("johto/tree" | "winter/pine" | "world-exterior/kanto_canopy" | "forest/ancient_tree") => {
            return Some(Surface::Grove);
        }
        Some("johto/tall_grass") => return Some(Surface::TallGrass),
        // The dry base under the Border Pines erratic meets three wet
        // sides of its peninsula. Carry the gravel past the rock's toe.
        Some("northstar/trail-erratic") if tile.source.metatile_id == 0x28 => {
            return Some(Surface::Lawn);
        }
        Some(_) => return None,
        None => {}
    }
    if shape.solid_kind() == SolidKind::Tree {
        return Some(Surface::Grove);
    }
    if matches!(shape, CellShape::Cutout { solid: SolidKind::Grass, .. }) {
        return Some(Surface::TallGrass);
    }
    if tile.priority || !matches!(shape, CellShape::Flat | CellShape::PlaneAt { height: 0. }) {
        return None;
    }
    match ground_material(&tile.source) {
        Some(GroundMaterial::Lawn) => Some(Surface::Lawn),
        Some(GroundMaterial::Path) => Some(Surface::Trail),
        _ => None,
    }
}

/// A rounded rock foot can reveal a narrow strip of the adjoining ground.
/// Use the same set of ground donors as the loose stones at its base.
pub(in crate::mesh) fn dry_contact(
    tile: &VisualTile,
    shape: CellShape,
    claim: Option<&str>,
) -> bool {
    surface(tile, shape, claim).is_some()
}

pub(super) fn grove(tile: &VisualTile, shape: CellShape, claim: Option<&str>) -> bool {
    surface(tile, shape, claim) == Some(Surface::Grove)
}

fn chip(area: Habitat, snow: f32) -> Vec3 {
    let pigment = match area {
        Habitat::Iron => Vec3::new(0.23, 0.121, 0.095),
        Habitat::Superior => Vec3::new(0.155, 0.162, 0.18),
        _ => Vec3::new(0.28, 0.207, 0.136),
    };
    pigment.lerp(Vec3::new(0.74, 0.83, 0.96), snow * 0.84)
}

/// Fit small flakes at joints in the weathered plateau. Keep the
/// centers of walking squares, drop markings and stairs unobstructed.
pub(super) fn grit(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    i: usize,
    seat: Seat,
    local: IVec2,
    chart: IVec2,
    noise: f32,
    area: Habitat,
) -> bool {
    if seat.offset > 0.19 || i < g.width || i % g.width == 0 {
        return false;
    }
    let map = frame.scenery_map_at(cells[i].column, cells[i].row);
    for j in [i - g.width - 1, i - g.width, i - 1, i] {
        let t = cells[j];
        if t.priority
            || !matches!(t.source.tileset_id.as_ref(), "johto" | "johto_modern")
            || t.source.metatile_id != 0x71
            || t.source.tile_index != 0x3c
            || frame.scenery_map_at(t.column, t.row) != map
            || !matches!(mesh.authored_cells[j], None | Some("dungeon:connected-rock-terrain"))
            || !outdoor_mountains::walking_surface(frame, bevy::math::UVec2::new(t.column, t.row))
        {
            return false;
        }
    }
    let at = local.as_vec2().to_array();
    let snow = minnesota::frame_snow_cover(frame, map, at);
    let IVec2 { x, y: z } = chart;
    let age = lattice(x + 31, z - 56);
    if age < 0.84 * snow {
        return true;
    }
    let pigment = chip(area, snow);
    let yaw = 0.41 + 2.73 * noise + 1.12 * lattice(z + 13, x - 12);
    let axis = Vec3::new(yaw.cos(), 0., yaw.sin());
    let radius = g.tile_width.min(g.tile_height) * (0.088 + 0.119 * age);
    let first = mesh.solid.positions.len();
    // Thin ironstone shatters in a fan. Most of the larger chip
    // stays intact, with smaller flakes settling along its edges.
    let split = area == Habitat::Iron;
    let count = if split {
        2 + (lattice(x + 33, z - 12) * 4.) as i32
    } else if age > 0.59 {
        4
    } else {
        2
    };
    for n in 0..count {
        let drift = lattice(z + 13 * n, x + 21 * n) - 0.5;
        let roll = lattice(x + 57 - n, z + n);
        let (span, offset, tint) = if split {
            let t = n as f32;
            let r = if n == 0 { 0. } else { 1.14 + 0.32 * t + drift * 0.69 };
            let (sn, cs) = (t * 2.4 + drift * 0.91).sin_cos();
            let arc = axis * cs + axis.cross(Vec3::Y) * (sn * 0.82);
            let oxide = Vec3::new(1.64, 1.14, 0.73);
            let slate = Vec3::new(0.49, 0.85, 1.23);
            let mixture = oxide.lerp(slate, lattice(x - 23 * n, z + 37 * n));
            let extent = if n == 0 { 1.06 } else { 0.68 - 0.078 * t };
            (radius * extent, arc * r, Vec3::ONE.lerp(mixture, 1. - snow))
        } else {
            let run = (n as f32 - 0.74) * (1.15 + 0.53 * roll);
            let line = axis * run + axis.cross(Vec3::Y) * (drift * 2.1);
            (radius * (1. - 0.22 * n as f32), line, Vec3::ONE)
        };
        let root = seat.point + radius * offset - Vec3::Y * (span * 0.074);
        let color = pigment * tint * (0.72 + 0.89 * roll);
        pebble(&mut mesh.solid, root, span, yaw + drift * 1.4, color);
    }
    let turn = Quat::from_rotation_arc(Vec3::Y, seat.up.normalize());
    for k in first..mesh.solid.positions.len() {
        let offset = Vec3::from_array(mesh.solid.positions[k]) - seat.point;
        mesh.solid.positions[k] = (seat.point + turn * offset).to_array();
        mesh.solid.normals[k] = (turn * Vec3::from_array(mesh.solid.normals[k])).to_array();
    }
    true
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
) {
    let mut sod = super::sod::Margin::default();
    let unit = g.tile_width.min(g.tile_height);
    for (i, tile) in cells.iter().enumerate() {
        if !outdoor_mountains::permanent(&tile.source, shapes[i])
            || !matches!(mesh.authored_cells[i], None | Some("dungeon:connected-rock-terrain"))
        {
            continue;
        }
        let map = frame.scenery_map_at(tile.column, tile.row);
        let grid = IVec2::new(tile.column as i32, tile.row as i32);
        let local = grid + frame.scenery_grid_origin_at(tile.column, tile.row);
        let garden = map == "MnDuluth" && wooded_terraces::duluth_garden(local);
        if !garden && !minnesota::route(map) && !wooded_terraces::plaza_rim(map, local, &tile.source) {
            continue;
        }
        let chart = local + Vec2::from_array(habitat::origin(map)).as_ivec2();
        let erratic = tile.source.metatile_id == 0x0a
            && mountain_flanks::mapped_erratic(
                map,
                &tile.source.tileset_id,
                [
                    local.x - i32::from(tile.source.subtile_column),
                    local.y - i32::from(tile.source.subtile_row),
                ],
            );
        for delta in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let q = grid + delta;
            if q.x < 0 || q.y < 0 || q.x >= g.width as i32 || q.y >= g.height as i32 {
                continue;
            }
            let j = q.y as usize * g.width + q.x as usize;
            let dry = cells[j];
            if frame.scenery_map_at(dry.column, dry.row) != map {
                continue;
            }
            let Some(ground) = surface(dry, shapes[j], mesh.authored_cells[j]) else {
                // A free-standing erratic can touch the dry sand of
                // a mixed bank. Deposit sand on the boulder side only.
                if erratic && mesh.authored_cells[j] == Some("outdoor/johto-shore") {
                    let point = local.as_vec2() + Vec2::splat(0.5) + delta.as_vec2() * 0.5;
                    let snow = minnesota::frame_snow_cover(frame, map, point.to_array());
                    sod.join(g, grid, delta, None, 0.92, snow);
                }
                continue;
            };
            let forest = ground == Surface::Grove;
            let lawn = ground != Surface::Trail;
            let upper = outdoor_mountains::walking_surface(frame, grid.as_uvec2())
                || wooded_terraces::planted_edge(map, local, local + delta);
            // Sample the midpoint on a doubled grid. Neighboring stones
            // share a fracture zone but have their own lean and scale.
            let IVec2 { x, y: z } = chart * 2 + delta;
            let scatter = lattice(x + 37, z - 88);
            let seam = meadow_noise(x as f32 * 0.083 + 1.4, z as f32 * 0.083 - 9.8);
            let contact = Vec2::splat(0.5) + delta.as_vec2() * 0.5;
            let point = local.as_vec2() + contact;
            let snow = minnesota::frame_snow_cover(frame, map, point.to_array());
            let shield = garden || matches!(minnesota::chunk(map), Some("MnR11" | "MnBoundarySafari"));
            let meadow = !forest && lawn && upper && !erratic;
            if shield && (forest || meadow) {
                // Vegetation reaches across the rim in pockets between
                // two exposed ribs. Follow the cap instead of laying a
                // horizontal strip over a sloping rock walk.
                let fold = meadow_noise(x as f32 * 0.049 - 17., z as f32 * 0.068);
                let bias = if forest { 0.52 } else { 0.61 };
                let reach = (bias + 0.85 * fold + 0.32 * seam).clamp(0.10, 0.92);
                sod.join(g, grid, delta, Some(0.9 + scatter * 0.09), reach, snow);
                let back = grid - delta;
                if back.min_element() >= 0 && back.x < g.width as i32 && back.y < g.height as i32 {
                    let k = back.y as usize * g.width + back.x as usize;
                    if outdoor_mountains::permanent(&cells[k].source, shapes[k])
                        && frame.scenery_map_at(cells[k].column, cells[k].row) == map
                        && (meadow || !outdoor_mountains::walking_surface(frame, back.as_uvec2()))
                    {
                        sod.join(g, back, delta, Some(reach), 0.61 * reach * reach, snow);
                    }
                }
            }
            let wet = crate::mesh::terrace_regions::north_shore::exposure(map, point.to_array());
            if wet > 0. {
                // The stone walk can touch a steep cross-slope at the
                // spillway. Soil and loose pebbles cannot cling to it.
                let at = grid.as_vec2() + contact;
                let along = delta.as_vec2().perp() * 0.5;
                let level = |p| outdoor_mountains::datum_offset(
                    g, frame.grid_origin.to_array(), frame.terrace_datum.as_deref(), p,
                );
                let grade = (level(at + along) - level(at - along)).abs() / unit;
                if grade > 0.38 {
                    continue;
                }
                if !upper && lawn && !forest {
                    let moss = wet * (1. - grade / 0.38) * (0.7 + 0.22 * seam);
                    sod.join(g, grid, delta, Some(moss), moss * 0.37, snow * moss);
                }
            }
            if erratic || (upper && !forest) {
                let turf = lawn.then_some(if ground == Surface::TallGrass { 1. } else { 0.94 });
                // Carry the surrounding meadow in to the foot of the
                // boulder. Paths and the higher shelf retain their worn lip.
                let spread = if erratic && lawn {
                    (0.64 + seam * 0.46 + scatter * 0.24).min(0.96)
                } else {
                    0.21 + seam * 0.35 + scatter * 0.17
                };
                sod.join(g, grid, delta, turf, spread, snow);
            }
            let stone = scatter < if upper { 0.23 + seam * 0.56 } else { 0.59 + seam * 0.87 };
            let tuft_density = if upper { 0.82 } else { 0.68 };
            let tuft = lawn && lattice(z + 47, x - 72) < tuft_density - seam * 0.63;
            let pocket = !upper && matches!(ground, Surface::Grove | Surface::Lawn)
                && lattice(z - 14, x + 86) < 0.13 + 0.28 * seam;
            if !stone && !tuft && !pocket {
                continue;
            }
            // Tree support describes the crown. Fallen rock belongs on
            // the understory, including where a terrace crosses a grove.
            let floor = if forest {
                outdoor_mountains::datum_offset(
                    g,
                    frame.grid_origin.to_array(),
                    frame.terrace_datum.as_deref(),
                    grid.as_vec2() + contact,
                )
            } else if let Some(&height) = mesh.footing_heights.get(j).filter(|y| y.is_finite()) {
                height
            } else {
                continue;
            };
            let out = Vec3::new(delta.x as f32, 0., delta.y as f32);
            let along = Vec3::Y.cross(out);
            let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
            let edge = Vec3::new((w + e) * 0.5, floor, (n + s) * 0.5) + out * (0.5 * unit);
            let growth = lattice(x + 2, z - 71);
            let roll = lattice(z - 3, x + 64) - 0.5;
            if pocket && snow < 0.62 {
                // Keep ferns rooted on shaded soil at the foot of a
                // fallen slab, even where a tree has its own support.
                let at = grid.as_vec2() + contact;
                let ground = outdoor_mountains::datum_offset(
                    g,
                    frame.grid_origin.to_array(),
                    frame.terrace_datum.as_deref(),
                    at,
                );
                if (floor - ground).abs() < unit * 0.065 {
                    let root = edge + unit * (out * 0.15 - along * roll * 0.46);
                    let area = Habitat::at(map, point.to_array());
                    let width = unit * (0.28 + 0.13 * growth);
                    crevice_plant(
                        &mut mesh.solid, area, root, Vec3::Y, width, roll + 0.5, snow,
                    );
                }
            } else if tuft && growth > snow {
                // Bend blades across the dry shoulder and fan them out
                // away from the wall at the foot of the bank.
                let tint = Vec3::new(0.072, 0.182, 0.039)
                    .lerp(Vec3::new(0.34, 0.35, 0.081), (0.48 + seam - roll * 0.4).clamp(0., 1.));
                let bank = if upper { out } else { -out };
                let reach = unit * (0.12 + 0.12 * growth);
                let root = edge + unit * (out * 0.055 + along * roll * 0.70 - Vec3::Y * 0.024);
                straw(&mut mesh.solid, root, bank, reach, tint);
                if upper || forest {
                    let drift = root - along * roll.signum() * reach * 1.31;
                    straw(&mut mesh.solid, drift, bank, reach * 0.67, tint * 1.13);
                }
            }
            if !stone {
                continue;
            }
            let area = Habitat::at(map, point.to_array());
            let angle = out.x.atan2(out.z) + roll * 1.86;
            // Loose grit washes onto the tread. Full slabs stay down
            // against the exposed wall, well away from walking feet.
            if upper || growth < 0.48 {
                let radius = unit * if upper { 0.07 + 0.11 * growth } else { 0.14 + 0.34 * growth };
                let root = edge + unit * (out * (0.028 + 0.063 * scatter) + along * roll * 0.66);
                let color = chip(area, snow);
                pebble(&mut mesh.solid, root, radius, angle, color);
                let neighbor = root - along * radius * 1.33 + out * radius * 0.37;
                pebble(&mut mesh.solid, neighbor, radius * 0.57, angle + 1.4, color * 0.78);
                continue;
            }
            let large = lawn && growth > 0.77;
            let Some(piece) = specimen(area, !large) else {
                continue;
            };
            let (lift, depth, tone) = match area {
                Habitat::Iron => (1.33, 0.78, Vec3::new(1.03, 0.80, 0.65)),
                Habitat::Superior => (1.54, 0.72, Vec3::new(0.79, 0.86, 0.93)),
                Habitat::Bluffs | Habitat::Bottomland => {
                    (0.79, 0.93, Vec3::new(0.76, 0.71, 0.68))
                }
                _ => (1.17, 0.89, Vec3::new(0.94, 0.91, 0.89)),
            };
            let radius = if large { 0.54 + roll * 0.21 } else { 0.21 + growth * 0.22 };
            let shift = (0.63 - radius) * roll * 1.49;
            let root = edge + unit * (along * shift - out * (radius * 0.29) - Vec3::Y * 0.032);
            let size = unit * radius / piece.radius();
            let scale = Vec3::new(1., lift * (0.68 + 0.58 * scatter), depth) * size;
            let turn = Quat::from_rotation_y(angle) * Quat::from_rotation_z(roll * 0.58);
            let stain = tone * (0.83 + 0.25 * roll);
            piece.append(&mut mesh.solid, root, scale, turn, |p, n, rgb, _| {
                (pigment(rgb * stain, n, p.y / scale.y, snow), ATLAS_STONE_UV)
            });
        }
    }
    sod.paint(mesh, g);
}
