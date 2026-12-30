//! Glacial erratics in raised terrain. The local stone collection is
//! seated on the same fitted cap as the path and its stairs.

use std::f32::consts::TAU;

use bevy::math::{IVec2, Quat, UVec2, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, Habitat, Seat, TerrainMeshData, lattice, pigment, specimen};
use crate::mesh::new_bark::{pebble, straw};
use crate::mesh::{mountain_flanks, outdoor_mountains, wooded_terraces};
use crate::minnesota;
use crate::profile::CellShape;
use crate::scenery_finish::ATLAS_STONE_UV;

/// Claim only a complete, nonwalkable four-by-four stone drawing.
/// A center joint has a single owner even when its cap is tessellated.
pub(super) fn place(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
    index: usize,
    joints: &[Option<Seat>],
) -> bool {
    let tile = cells[index];
    let source = &tile.source;
    if source.metatile_id != 0x0a || source.subtile_column != 2 || source.subtile_row != 2 {
        return false;
    }
    let map = frame.scenery_map_at(tile.column, tile.row);
    let cell = IVec2::new(tile.column as i32, tile.row as i32);
    let p = cell + frame.scenery_grid_origin_at(tile.column, tile.row);
    // Mankato's ravines have the same isolated four-by-four drawing
    // between the trees. Keep its native height and seasonal base.
    let ravine = map == "MnMankato" && source.tileset_id.as_ref() == "johto";
    let mapped = mountain_flanks::mapped_erratic(map, &source.tileset_id, [p.x - 2, p.y - 2]);
    if !ravine && !mapped && !wooded_terraces::erratic_site(map, p) {
        return false;
    }
    let (x, z) = (index % g.width, index / g.width);
    if x < 2 || z < 2 || x + 2 > g.width || z + 2 > g.height {
        return false;
    }
    for row in z - 2..z + 2 {
        for col in x - 2..x + 2 {
            let j = row * g.width + col;
            let part = cells[j];
            if part.source.metatile_id != 0x0a
                || part.source.tileset_id != source.tileset_id
                || frame.scenery_map_at(part.column, part.row) != map
                || usize::from(part.source.subtile_column) != col + 2 - x
                || usize::from(part.source.subtile_row) != row + 2 - z
                || !outdoor_mountains::permanent(&part.source, shapes[j])
                || !matches!(mesh.authored_cells[j], None | Some("dungeon:connected-rock-terrain"))
                || outdoor_mountains::walking_surface(frame, UVec2::new(part.column, part.row))
            {
                return false;
            }
        }
    }

    let Some(seat) = joints[index] else { return false };
    let area = Habitat::at(map, p.as_vec2().to_array());
    let snow = minnesota::frame_snow_cover(frame, map, p.as_vec2().to_array());
    let unit = g.tile_width.min(g.tile_height);
    let variation = lattice(p.x + 11, p.y - 31);
    let turn = lattice(p.y - 29, p.x + 85);
    let tilt = lattice(p.x, p.y + 17) - 0.5;
    let iron = area == Habitat::Iron && wooded_terraces::erratic_site(map, p);
    // The descent runs diagonally. The lower quarry pair runs along a
    // single bed. Neither can use the alternating parity of the plains.
    let broad = if iron && map == "MnR09C00R00" && p.y / 4 == 19 {
        p.x / 4 == 21
    } else if iron {
        p.y / 4 % 3 != 1
    } else {
        (p.x / 4 + p.y / 4) % 2 == 0
    };
    let color = match area {
        Habitat::Iron => Vec3::new(0.81, 0.62, 0.56),
        Habitat::Superior => Vec3::new(0.72, 0.81, 0.86),
        Habitat::Bluffs | Habitat::Bottomland => Vec3::new(1.11, 0.91, 0.79),
        _ => Vec3::new(0.93, 0.91, 0.92),
    };
    // Leave room for the rotated body and lean even at its widest
    // point. Burial hides the underside on the slight grade of the walk.
    let material = if ravine || map == "MnFieldMargin" {
        Habitat::Bluffs
    } else if mapped && area == Habitat::Superior {
        Habitat::Superior
    } else if iron || mapped && map == "MnGrandRapids" {
        Habitat::Iron
    } else {
        Habitat::Granite
    };
    let Some(piece) = specimen(material, !broad) else { return false };
    let radius = (1.68 + 0.15 * turn).min(1.90 - seat.offset);
    let width = radius * unit / piece.radius();
    let scale = Vec3::new(1., 0.88 + 0.38 * variation, 0.73 + 0.25 * turn) * width;
    let yaw = Quat::from_rotation_y(turn * TAU);
    let lean = Quat::from_rotation_z(tilt * 0.15);
    let root = seat.point - Vec3::Y * (0.19 + 0.26 * seat.slope) * unit;
    piece.append(&mut mesh.solid, root, scale, yaw * lean, |v, normal, rgb, _| {
        let h = v.y / scale.y;
        let base = Vec3::new(0.65, 0.68, 0.74).lerp(Vec3::ONE, (2.8 * h).clamp(0., 1.));
        let paint = pigment(rgb * color, normal, h, snow);
        (base * paint, ATLAS_STONE_UV)
    });
    if ravine || mapped || iron {
        scree(mesh, g, joints, index, p, snow);
    }
    true
}

// The low fragments settle on their own measured joint, which can be
// below the main block on the wooded slope. Keep a full cell between
// each of these joints and the nearest edge of the blocked drawing.
fn scree(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    joints: &[Option<Seat>],
    center: usize,
    local: IVec2,
    snow: f32,
) {
    let unit = g.tile_width.min(g.tile_height);
    for dz in [-1, 1] {
        for dx in [-1, 1] {
            let x = local.x + dx;
            let z = local.y + dz;
            let i = center.wrapping_add_signed(dz as isize * g.width as isize + dx as isize);
            let Some(seat) = joints[i] else { continue };
            let fall = lattice(x - 61, z + 113);
            if seat.slope > 0.23 || fall < 0.16 {
                continue;
            }
            let angle = lattice(z + 21, x - 35) * TAU;
            let edge = Vec3::new(dx as f32, 0., dz as f32).normalize();
            let side = edge.cross(Vec3::Y);
            let span = unit * (0.96 - seat.offset);
            let root = seat.point - Vec3::Y * span * (0.054 + 0.31 * seat.slope);
            let leaf = lattice(x + 52, z - 37);
            let hue = Vec3::new(0.37, 0.255, 0.147).lerp(Vec3::new(0.145, 0.191, 0.061), leaf);
            let tint = hue.lerp(Vec3::new(0.69, 0.79, 0.91), snow * 0.92);
            pebble(&mut mesh.solid, root, span * (0.4 + 0.37 * fall), angle, tint);
            let chip = root + span * (edge * 0.34 + side * 0.45);
            pebble(&mut mesh.solid, chip, span * 0.24, angle + 0.79, tint * 1.12);
            if leaf > snow {
                let tuft = root + span * (edge * 0.24 - side * 0.38);
                let grass = Vec3::new(0.19, 0.29, 0.052) * (0.6 + leaf * 0.66);
                straw(&mut mesh.solid, tuft, -edge, span * 0.28, grass);
            }
        }
    }
}
