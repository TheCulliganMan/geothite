//! Relief for the small floor drawings installed by beacon_streets.
//! The registered ground under each mark still receives the local street
//! finish, lighting and weather, including after a winter sheet thaws.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors,
    housewares::{self, Suite},
    new_bark::{GroundMaterial, ground_material},
};
use crate::minnesota;
use crate::scenery_finish::ATLAS_PAINT_UV;

#[derive(Clone, Copy)]
enum Trace {
    Hooves,
    Skis,
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    for (i, tile) in cells.iter().enumerate() {
        let s = &tile.source;
        let trace = match (s.tileset_id.as_ref(), s.metatile_id) {
            ("mn_winter_grand_rapids", 7) => Trace::Hooves,
            ("mn_international_falls", 7) => Trace::Skis,
            _ => continue,
        };
        let map = frame.scenery_map_at(tile.column, tile.row);
        let x = i % g.width;
        let z = i / g.width;
        if s.subtile_column != 0 || s.subtile_row != 0 || x + 4 > g.width || z + 4 > g.height {
            continue;
        }
        let at = frame.scenery_grid_origin_at(tile.column, tile.row)
            + IVec2::new(tile.column as i32, tile.row as i32);
        let Some(&base) = mesh.footing_heights.get(i) else { continue };
        // Never bridge a cropped plot, step, replacement or scripted object.
        if !base.is_finite() || !(0..16).all(|n| {
            let j = i + n / 4 * g.width + n % 4;
            let t = cells[j];
            let a = &t.source;
            !t.priority && t.animation_frames.is_none()
                && a.tileset_id == s.tileset_id && a.metatile_id == s.metatile_id
                && a.subtile_column == (n % 4) as u8 && a.subtile_row == (n / 4) as u8
                && frame.scenery_map_at(t.column, t.row) == map
                && mesh.authored_cells.get(j) == Some(&None)
                && mesh.footing_heights.get(j).is_some_and(|h| (*h - base).abs() < 0.001)
                && ground_material(a) == Some(GroundMaterial::Lawn)
        }) {
            continue;
        }
        let unit = housewares::unit(g);
        let (w, _, n, _) = g.bounds(x, z);
        let root = Vec3::new(w, base, n);
        let snow = minnesota::frame_snow_cover(frame, map, at.as_vec2().to_array()) >= 0.5;
        match (trace, map) {
            (Trace::Hooves, "MnGrandRapids") => {
                let name = if snow { "VelvawnSnow" } else { "VelvawnDirt" };
                // The two-toe marks run north in the southwest quadrant.
                let yaw = FRAC_PI_2 - 0.36 + (at.y as f32 * 0.41).sin() * 0.105;
                Suite::Frostprint.attach(
                    &mut mesh.solid, name, root + unit * Vec3::new(8., 0.06, 24.),
                    unit * Vec3::new(0.54, 0.87, 0.68), Quat::from_rotation_y(yaw),
                );
            }
            (Trace::Skis, "MnInternationalFalls") => {
                groom(&mut mesh.solid, root, unit, at.x, snow);
            }
            _ => {}
        }
    }
}

// Tracks run through neighboring panels. Use one cross-section with a
// shaded inner furrow and a thin raised lip catching light on either side.
fn groom(out: &mut SurfaceMeshData, root: Vec3, unit: Vec3, x: i32, snow: bool) {
    let (lip, bed) = if snow {
        (Vec3::new(0.96, 0.99, 1.), Vec3::new(0.42, 0.56, 0.65))
    } else {
        (Vec3::new(0.42, 0.49, 0.21), Vec3::new(0.16, 0.22, 0.096))
    };
    let section = [(-1.13, 0.02, lip), (-0.66, 0.22, lip), (-0.46, 0.055, bed),
        (0.47, 0.055, bed), (0.71, 0.19, lip), (1.1, 0.02, lip)];
    for z in [11.5, 19.5] {
        let point = |u: f32, (offset, height, _): (f32, f32, Vec3)| {
            let wave = ((x as f32 * 8. + u) * 0.083).sin() * 0.21;
            root + unit * Vec3::new(u, height, z + offset + wave)
        };
        for i in 0..4 {
            let a = i as f32 * 8.;
            let b = a + 8.;
            for pair in section.windows(2) {
                let (p, q) = (pair[0], pair[1]);
                let points = [point(a, p), point(a, q), point(b, q), point(b, p)];
                let normal = (points[1] - points[0]).cross(points[3] - points[0]).normalize();
                let colors = [p.2, q.2, q.2, p.2].map(|c| c.extend(1.).to_array());
                append_quad_colors(
                    out, points.map(|p| p.to_array()), normal.to_array(), [ATLAS_PAINT_UV; 4], colors,
                );
            }
        }
    }
}
