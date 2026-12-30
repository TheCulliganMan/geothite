//! The exact Detroit gate supports the elevated passenger alignment. Keep
//! the front entry below the rail and maintain a deep, real arched recess.
use super::{Facade, GOLD, GridGeometry, IRON, Structure, SurfaceMeshData, TerrainMeshData};
use super::street_model::{self, Front};
use crate::mesh::{housewares, northstar};
use crate::model_storage::include_model;
use bevy::math::{Quat, Vec2, Vec3};

static NORTHBOUND: Front = Front::new(
    include_model!("models/northstar_furnishings/northbound.glb"),
    [64., 64.],
);

const STONE: [f32; 3] = [0.29, 0.35, 0.41];
const JOINT: [f32; 3] = [0.15, 0.21, 0.26];
const TRIM: [f32; 3] = [0.55, 0.63, 0.64];
const SNOW: [f32; 3] = [0.88, 0.94, 0.96];
const ICE: [f32; 3] = [0.65, 0.82, 0.88];

fn masonry(h: &mut Structure<'_>, snow: bool) {
    let c = 3.0;
    let spring = 2.55;
    let r = 1.38;
    let outer = 1.83;
    // Lower arch is a continuous open passage; the main rail bearings are
    // deliberately set back into its blocked rear course. The footprint is
    // 8x8 source glyphs, and the 9.125-unit rail clearance is untouched.
    h.block([0.16, 1.22], [0., 4.4], [0.15, 4.25], STONE);
    h.block([4.83, 7.84], [0., 4.4], [0.15, 4.25], STONE);
    h.block([1.22, 4.83], [4.4, 4.85], [0.48, 7.92], STONE);
    // Floor is open all the way to its ordinary native warp plane.
    let lining = [0.067, 0.11, 0.144];
    h.block([1.22, 1.62], [0., spring], [0.23, 7.92], lining);
    h.block([4.38, 4.83], [0., spring], [0.23, 7.92], lining);
    // Fade the tread into the tunnel. The rails and two inset lines stay
    // outside the player's center line, including at the warp threshold.
    for i in 0..13 {
        let z = 0.09 + 0.596 * i as f32;
        let shade = 0.016 + 0.264 * (1. - i as f32 / 13.).powi(3);
        h.block(
            [1.62, 4.38],
            [0., 0.057],
            [z, z + 0.596],
            [shade * 0.86, shade, shade * 1.15],
        );
        for x in [1.906, 4.094] {
            h.block([x, x + 0.083], [0.057, 0.071], [z, z + 0.436], GOLD);
        }
    }
    for i in 0..12 {
        let a = std::f32::consts::PI * i as f32 / 12.;
        let b = std::f32::consts::PI * (i + 1) as f32 / 12.;
        let p = |r: f32, t: f32, d: f32| [c + r * t.cos(), spring + r * t.sin(), d];
        let ink = if i % 3 == 0 { [0.53, 0.61, 0.63] } else { TRIM };
        // Front and tunnel barrel: each voussoir is a separate radial block.
        h.panel(
            [
                p(r, a, 0.25),
                p(outer, a, 0.25),
                p(outer, b, 0.25),
                p(r, b, 0.25),
            ],
            ink,
        );
        h.panel(
            [p(r, b, 0.25), p(r, b, 7.88), p(r, a, 7.88), p(r, a, 0.25)],
            lining,
        );
        // Solid fill extends upward to the deck seating, above each arch segment.
        let a = p(outer, a, 0.42);
        let b = p(outer, b, 0.42);
        h.panel([a, [a[0], 4.4, 0.42], [b[0], 4.4, 0.42], b], STONE);
    }
    // Backwall is dark at depth 7.8 instead of an exposed exterior roof.
    h.block([1.22, 4.83], [0., 4.4], [7.80, 7.95], [0.008, 0.011, 0.026]);
    // Deep fixed rail-bearing abutment and horizontal corbels.
    h.block([0.16, 7.84], [4.85, 5.06], [0.15, 7.92], TRIM);
    h.block([0.26, 7.74], [5.06, 5.30], [0.27, 4.2], JOINT);
    // Mortar seams and varied block courses are actual relief, not atlas stamps.
    for y in [0.65, 1.28, 1.91, 2.55, 3.18, 3.82] {
        let depth = 0.13;
        for span in [[0.16, 1.18], [4.85, 7.84]] {
            h.block(span, [y, y + 0.035], [depth, depth + 0.06], JOINT);
        }
    }
    for x in [0.24, 6.88] {
        h.block([x, x + 0.95], [0., 0.28], [0.08, 0.74], TRIM);
        h.block([x + 0.10, x + 0.85], [0.28, 4.45], [0.10, 0.60], STONE);
        h.block([x, x + 0.95], [4.45, 4.72], [0.06, 0.78], TRIM);
    }
    // The original side service bay remains recognizable, with a recessed
    // blue window and brass gate plate rather than an extra doorway.
    h.block([5.30, 6.62], [1.65, 3.45], [0.07, 0.13], JOINT);
    h.block(
        [5.40, 6.52],
        [1.78, 3.32],
        [0.045, 0.07],
        [0.10, 0.29, 0.35],
    );
    // A lit ticket window in four panes. Sampling the old building sheet
    // here put a cropped door halfway up the wall beside the real doors.
    let glass = h.surface.positions.len();
    for [left, right] in [[5.42, 5.91], [6.01, 6.50]] {
        h.block([left, right], [2.61, 3.30], [0.052, 0.067], [0.97, 0.72, 0.36]);
        h.block([left, right], [1.81, 2.52], [0.052, 0.067], [0.34, 0.67, 0.68]);
    }
    let end = h.surface.positions.len();
    crate::city_lights::mark_window(h.surface, glass..end, glass, false);
    h.block([5.92, 6.00], [1.78, 3.32], [0.025, 0.045], TRIM);
    h.block([5.40, 6.52], [2.53, 2.60], [0.025, 0.045], TRIM);
    h.block([5.24, 6.68], [1.58, 1.72], [0., 0.25], TRIM);
    h.block([4.91, 6.80], [0.55, 1.02], [0.06, 0.13], IRON);
    h.block([5.05, 6.66], [0.65, 0.92], [0.025, 0.06], GOLD);
    for x in [1.02, 4.98] {
        h.block([x - 0.10, x + 0.10], [2.48, 2.91], [0.05, 0.18], IRON);
        let first = h.surface.positions.len();
        h.block([x - 0.065, x + 0.065], [2.58, 2.81], [0., 0.05], GOLD);
        let end = h.surface.positions.len();
        crate::city_lights::mark_window(h.surface, first..end, first, false);
    }
    if snow {
        for (x, y, d) in [
            ([0.16, 7.84], 5.06, [0.15, 4.16]),
            ([0.24, 1.19], 4.72, [0.06, 0.78]),
            ([6.88, 7.83], 4.72, [0.06, 0.78]),
            ([5.24, 6.68], 1.72, [0., 0.25]),
        ] {
            h.block(x, [y, y + 0.05], d, ICE);
            h.block(x, [y + 0.05, y + 0.09], d, SNOW);
        }
    }
}

/// Permanent rear bearings stay in the scene even during the ordinary
/// front-door cutaway. The train never becomes a floating deck.
fn bearings(h: &mut Structure<'_>, snow: bool) {
    for span in [[0.16, 1.22], [4.83, 7.84]] {
        h.block(span, [0., 4.85], [4.25, 7.92], STONE);
    }
    h.block([0.16, 7.84], [4.85, 8.65], [4.25, 7.92], STONE);
    h.block([0.08, 7.92], [8.65, 8.86], [4.16, 7.98], TRIM);
    for y in [5.65, 6.30, 6.95, 7.60, 8.25] {
        h.block([0.16, 7.84], [y, y + 0.035], [4.22, 4.25], JOINT);
    }
    if snow {
        h.block([0.08, 7.92], [8.86, 8.91], [4.16, 7.98], ICE);
        h.block([0.08, 7.92], [8.91, 8.95], [4.16, 7.98], SNOW);
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
    snow: bool,
) {
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let (_, _, _, south) = grid.bounds(site.left + site.width - 1, site.top + site.height - 1);
    bearings(
        &mut Structure {
            surface: &mut mesh.solid,
            grid,
            west,
            south,
        },
        snow,
    );
    let anchor = Vec3::new(west, 0., south);
    let unit = housewares::unit(grid);
    let kit = NORTHBOUND.parts();
    if let Some(beam) = kit.and_then(|parts| parts.get("Girder")) {
        housewares::place(&mut mesh.solid, beam, anchor, unit, Quat::IDENTITY, false);
    }
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    masonry(&mut h, snow);
    if let Some(parts) = kit {
        street_model::shell(h.surface, parts, anchor, unit, snow, ["Street", "StreetSnow"]);
    }
    let (x, _, z, _) = grid.bounds(site.left + site.door + 1, site.top + site.height - 1);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/detroit-rail-underpass",
    );
}

#[cfg(test)]
#[test]
fn physical_arch_recess_is_open_and_sits_below_native_rail() {
    let grid = GridGeometry {
        width: 8,
        height: 8,
        tile_width: 8.,
        tile_height: 8.,
        origin_x: 0.,
        origin_z: 0.,
    };
    let mut dry = SurfaceMeshData::default();
    let mut cold = SurfaceMeshData::default();
    for (out, snow) in [(&mut dry, false), (&mut cold, true)] {
        bearings(
            &mut Structure {
                surface: out,
                grid: &grid,
                west: 0.,
                south: 64.,
            },
            snow,
        );
        masonry(
            &mut Structure {
                surface: out,
                grid: &grid,
                west: 0.,
                south: 64.,
            },
            snow,
        );
        assert!(out.positions.iter().all(|p| p[0] >= 0.
            && p[0] <= 64.
            && p[1] >= 0.
            && p[1] < 73.
            && p[2] >= 0.
            && p[2] <= 64.));
        assert!(out.positions.iter().all(|p| !(p[0] > 14.
            && p[0] < 34.
            && p[1] > 1.
            && p[1] < 20.
            && p[2] > 2.
            && p[2] < 63.)));
    }
    assert!(cold.positions.len() > dry.positions.len());
}
