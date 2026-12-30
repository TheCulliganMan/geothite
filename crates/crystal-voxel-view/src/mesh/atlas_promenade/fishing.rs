//! The two Headwaters fishing piers. Measure timber in 8px cells and keep
//! both fishing edges clear of railings. Only the fascia overhangs the end.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::prelude::Vec3;
use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, Panel, SurfaceMeshData, TerrainMeshData, atlas_art};
use crate::mesh::{append_quad_colors, outdoor_water};
use crate::scenery_finish::{ATLAS_PAINT_UV, timber_grain};

const IRON: [f32; 3] = [0.068, 0.088, 0.094];
// On Leech Lake the terrace drops a full ledge below deck level before
// the submerged bank. Keep the entire return and post below that seam.
const PILE_BOTTOM: f32 = -2.25;
/// Walking datum is the actual dressed board crest, not a nail head or bevel.
pub(super) const PLANK_TOP: f32 = 0.094;

pub(super) fn face(
    panel: &Panel,
    out: &mut SurfaceMeshData,
    corners: [[f32; 3]; 4],
    color: [f32; 3],
    value: [f32; 4],
) {
    let points = corners.map(|[x, y, z]| panel.point(x, y, z));
    let [a, b, c, _] = points.map(Vec3::from_array);
    let normal = (b - a).cross(c - a).normalize();
    let [r, g, b] = color;
    append_quad_colors(
        out,
        points,
        normal.to_array(),
        [ATLAS_PAINT_UV; 4],
        value.map(|t| [r * t, g * t, b * t, 1.]),
    );
}

// Each dressed board has a shallow bevel on both long edges. Bend the
// growth lines through the top surface itself to avoid coplanar overlays.
// Grain coordinates belong to the source board, independent of camera crops.
pub(super) fn plank(panel: &Panel, out: &mut SurfaceMeshData, x: i32, index: usize) {
    let seed = (x * 3 + index as i32) as f32;
    let start = index as f32 * (4. / 6.);
    let tint = [0.49, 0.246, 0.119].map(|t| t * (1. + 0.13 * (seed * 2.34).sin()));
    let row = |z: f32| {
        let bend = (seed + z * 1.72).sin() * 0.021;
        let lanes = [
            0.009,
            0.034,
            0.17 + bend,
            0.234 + bend,
            0.42 - bend,
            0.632,
            0.657,
        ];
        std::array::from_fn::<_, 7, _>(|i| {
            let edge = matches!(i, 0 | 6);
            let height = if edge { 0.045 } else { PLANK_TOP };
            let grain = timber_grain([lanes[i] + seed, z * 0.41, seed]);
            let tone = if edge { 0.63 } else { 1. + grain * 0.105 };
            ([start + lanes[i], height, z], tone)
        })
    };
    let mut north = row(0.134);
    for z in [1.26, 2.57, 3.866] {
        let south = row(z);
        for i in 0..north.len() - 1 {
            let strip = [north[i], south[i], south[i + 1], north[i + 1]];
            face(panel, out, strip.map(|p| p.0), tint, strip.map(|p| p.1));
        }
        north = south;
    }
    for z in [0.31, 3.69] {
        let m = start + 1. / 3.;
        face(
            panel,
            out,
            [
                [m - 0.041, 0.101, z],
                [m, 0.101, z + 0.045],
                [m + 0.041, 0.101, z],
                [m, 0.101, z - 0.045],
            ],
            IRON,
            [0.6, 0.7, 1.4, 2.1],
        );
    }
}

// Each course laps over the next. Share the depth profile around the
// miter and leave intermediate bays open where the next panel continues.
fn cedar_siding(panel: &Panel, out: &mut SurfaceMeshData, end: bool) {
    let profile = |y: f32, radius: f32| {
        let far = if end { 4. + radius } else { 4. };
        [
            [0., y, 4. + radius],
            [far, y, 4. + radius],
            [far, y, -radius],
            [0., y, -radius],
        ]
    };
    let courses = [
        [0.226, 0.118, 0.062],
        [0.185, 0.095, 0.054],
        [0.141, 0.078, 0.049],
        [0.094, 0.063, 0.052],
    ];
    let start = -0.50;
    let drop = (start - PILE_BOTTOM) / courses.len() as f32;
    let mut upper = profile(start, 0.031);
    for (i, paint) in courses.into_iter().enumerate() {
        let bottom = start - (i + 1) as f32 * drop;
        for (height, depth, light, shade) in [
            (bottom + drop - 0.055, 0.051, 0.43, 0.81),
            (bottom + 0.034, 0.068, 0.81, 1.08),
            (bottom, 0.031, 1.08, 0.43),
        ] {
            let lower = profile(height, depth);
            for a in 0..3 {
                if a == 1 && !end {
                    continue;
                }
                let b = a + 1;
                face(
                    panel,
                    out,
                    [upper[a], lower[a], lower[b], upper[b]],
                    paint,
                    [light, shade, shade, light],
                );
            }
            upper = lower;
        }
    }
}

// A continuous backing seals the slope of the illustrated deck behind
// the boards, even where the terrace drops below the waterline.
fn fascia(panel: &Panel, out: &mut SurfaceMeshData, end: bool) {
    cedar_siding(panel, out, end);
    for (inner, outer, bottom, top, paint) in [
        (0.08, 0.018, PILE_BOTTOM, -0.31, [0.088, 0.053, 0.037]),
        (0.03, 0.072, -0.51, -0.365, [0.18, 0.086, 0.049]),
        (0.06, 0.087, -0.338, 0.052, [0.31, 0.134, 0.061]),
        (0.125, 0.102, -0.062, 0.085, [0.44, 0.216, 0.099]),
    ] {
        panel.timber(out, [0., 4., bottom, top, -outer, inner], paint);
        panel.timber(out, [0., 4., bottom, top, 4. - inner, 4. + outer], paint);
        if end {
            panel.timber(
                out,
                [4., 4. + outer, bottom, top, -outer, 4. + outer],
                paint,
            );
        }
    }
}

// Octagonal posts have a tarred foot, an iron collar and a chamfered
// end-grain cap. Build consecutive faces from the same rings.
fn pile(panel: &Panel, out: &mut SurfaceMeshData, z: f32) {
    let ring = |radius: f32, y| {
        std::array::from_fn::<_, 8, _>(|i| {
            let (sin, cos) = ((i as f32 + 0.5) * FRAC_PI_4).sin_cos();
            [2. + cos * radius, y, z + sin * radius]
        })
    };
    let mut lower = ring(0.194, PILE_BOTTOM);
    for (radius, top, color, shade) in [
        (0.190, -1.22, [0.135, 0.074, 0.052], 0.53),
        (0.188, -0.96, [0.241, 0.115, 0.059], 0.55),
        (0.185, 0.19, [0.32, 0.15, 0.069], 0.75),
        (0.203, 0.21, IRON, 0.86),
        (0.203, 0.284, IRON, 0.96),
        (0.185, 0.297, [0.16, 0.18, 0.16], 0.93),
        (0.185, 0.346, [0.35, 0.16, 0.065], 0.93),
        (0.151, 0.375, [0.58, 0.31, 0.126], 0.93),
    ] {
        let upper = ring(radius, top);
        for i in 0..8 {
            let j = (i + 1) % 8;
            face(
                panel,
                out,
                [lower[i], upper[i], upper[j], lower[j]],
                color,
                [shade, 1., 1., shade],
            );
        }
        lower = upper;
    }
    for i in [1, 3, 5] {
        face(
            panel,
            out,
            [lower[0], lower[i + 2], lower[i + 1], lower[i]],
            [0.56, 0.297, 0.138],
            [1., 0.94, 1., 1.06],
        );
    }
}

pub(super) fn append(panel: &Panel, out: &mut SurfaceMeshData, x: i32, end: bool) {
    panel.timber(out, [0., 4., -0.12, 0.046, 0., 4.], [0.144, 0.075, 0.043]);
    for index in 0..6 {
        plank(panel, out, x, index);
    }
    fascia(panel, out, end);
    for z in [-0.06, 4.06] {
        pile(panel, out, z);
    }
}

// At the shoreward abutment fit stone only along a confirmed dry-to-water
// edge. A cropped view or a continuous inlet must never acquire a new bank.
pub(super) fn landing(
    panel: &Panel,
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    [col, row]: [usize; 2],
) {
    if col == 0 {
        return;
    }
    for (offset, size) in [(-4, 1.32), (-2, 1.17), (4, 1.24), (6, 1.47)] {
        let Some(r) = row.checked_add_signed(offset) else {
            continue;
        };
        if r + 2 > grid.height {
            continue;
        }
        let edge = r * grid.width + col;
        if [edge, edge + grid.width].into_iter().any(|i| {
            let land = cells[i - 1];
            let lake = cells[i];
            frame.source_map_at(land.column, land.row) != frame.map_id.as_ref()
                || frame.source_map_at(lake.column, lake.row) != frame.map_id.as_ref()
                || crate::cave_water::standing_water_source(&land.source)
                || !crate::cave_water::standing_water_source(&lake.source)
        }) {
            continue;
        }
        let water = outdoor_water::level(grid.tile_height);
        let level = (water - panel.base) / panel.v;
        if level >= 0. {
            continue;
        }
        let z = offset as f32;
        panel.timber(
            &mut mesh.solid,
            [-0.08, 0.065, level - 0.15, 0.012, z, z + 2.],
            [0.23, 0.213, 0.172],
        );
        atlas_art::append(
            &mut mesh.solid,
            "boulders",
            panel.point(0.091, level, z + 1.),
            [size * panel.v, 1.14 * panel.v, 0.84 * panel.u],
            FRAC_PI_2,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(west: f32) -> Panel {
        Panel {
            west,
            north: 0.,
            base: 0.,
            u: 1.,
            v: 1.,
        }
    }

    #[test]
    fn valance_hides_the_whole_native_bank_from_each_water_side() {
        let mut mesh = SurfaceMeshData::default();
        append(&panel(0.), &mut mesh, 28, true);
        // The old beam stopped at -0.42 cells. Require continuous coverage
        // down to the piling foot, including the returns at the outer end.
        for (axis, edge, outward) in [(2, 0., -1.), (2, 4., 1.), (0, 4., 1.)] {
            for step in 0..=225 {
                let y = -(step as f32) * 0.01;
                assert!(
                    mesh.positions.as_chunks::<4>().0.iter().any(|p| {
                        let along = 2 - axis;
                        p.iter().all(|v| (v[axis] - edge) * outward > 0.)
                            && p.iter().any(|v| v[along] <= 0.)
                            && p.iter().any(|v| v[along] >= 4.)
                            && p.iter().any(|v| v[1] <= y)
                            && p.iter().any(|v| v[1] >= y)
                    }),
                    "uncovered native edge at axis {axis}, edge {edge}, y {y}"
                );
            }
        }
    }

    #[test]
    fn cedar_grain_follows_the_board_across_crops_and_faces_point_out() {
        let mut first = SurfaceMeshData::default();
        let mut shifted = SurfaceMeshData::default();
        append(&panel(0.), &mut first, 34, false);
        append(&panel(17.), &mut shifted, 34, false);
        assert_eq!(first.colors, shifted.colors);
        assert!(first.uvs.iter().all(|&uv| uv == ATLAS_PAINT_UV));
        assert!(first.positions.len() < 1200);
        for tri in first.indices.as_chunks::<3>().0 {
            let p = |i: usize| Vec3::from_array(first.positions[tri[i] as usize]);
            let n = Vec3::from_array(first.normals[tri[0] as usize]);
            assert!((p(1) - p(0)).cross(p(2) - p(0)).dot(n) > 0.);
        }
        let mut next = SurfaceMeshData::default();
        append(&panel(0.), &mut next, 36, false);
        assert_ne!(first.colors, next.colors);
    }
}
