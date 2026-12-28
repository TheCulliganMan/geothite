//! Four real closed industrial compounds in the Minneapolis north skyline.
//! Native 2D uses $05 WALL donor blocks for this city-specific roof art;
//! render opaque architectural geometry instead of unrelated forest cards.
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_solid_quad};
use bevy::prelude::IVec2;
use crystal_core::northstar::winter_scenery::{metro_roof_lot, metro_roof_source};
use crystal_render_api::{VisualTile, VisualWorldFrame};

#[derive(Clone, Copy)]
pub(super) struct RoofCell {
    i: usize,
    p: IVec2,
    lot: (i32, i32, i32, i32),
    snow: bool,
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    tiles: &[&VisualTile],
    reserved: &mut [bool],
) -> Vec<RoofCell> {
    let mut found = Vec::new();
    for (i, t) in tiles.iter().enumerate() {
        let map = frame.scenery_map_at(t.column, t.row);
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let source = &t.source;
        if reserved[i]
            || source.subtile_column != p.x.rem_euclid(4) as u8
            || source.subtile_row != p.y.rem_euclid(4) as u8
            || !metro_roof_source(
                map,
                &source.tileset_id,
                p.x,
                p.y,
                source.metatile_id,
                source.tile_index,
            )
        {
            continue;
        }
        let Some(lot) = metro_roof_lot(p.x.div_euclid(4), p.y.div_euclid(4)) else {
            continue;
        };
        reserved[i] = true;
        found.push(RoofCell {
            i,
            p,
            lot,
            snow: crate::minnesota::frame_snow_cover(frame, map, [p.x as f32, p.y as f32]) >= 0.5,
        });
    }
    found
}

fn cell(out: &mut SurfaceMeshData, b: [f32; 4], plot: RoofCell) {
    let [w, e, n, s] = b;
    let unit = (e - w).min(s - n);
    let (l, t, r, b) = plot.lot;
    let (x, z) = (plot.p.x - l * 4, plot.p.y - t * 4);
    let (width, depth) = ((r - l) * 4, (b - t) * 4);
    let masonry = if l == 6 || l == 36 {
        [0.40, 0.21, 0.16]
    } else {
        [0.20, 0.30, 0.34]
    };
    let steel = if l == 6 || l == 36 {
        [0.43, 0.25, 0.20]
    } else {
        [0.17, 0.28, 0.34]
    };
    let dark = [0.09, 0.12, 0.15];
    let trim = [0.54, 0.44, 0.34];
    let h = if depth == 8 { 3.8 } else { 4.5 };
    let y = |z: f32| unit * (h + 0.53 * (1. - (2. * z / depth as f32 - 1.).abs()));
    let (lo, hi) = (y(z as f32), y(z as f32 + 1.));
    let quad = |mesh: &mut SurfaceMeshData,
                mut pts: [[f32; 3]; 4],
                normal: [f32; 3],
                c: [f32; 3]| {
        let a = bevy::prelude::Vec3::from_array(pts[1]) - bevy::prelude::Vec3::from_array(pts[0]);
        let b = bevy::prelude::Vec3::from_array(pts[2]) - bevy::prelude::Vec3::from_array(pts[0]);
        if a.cross(b).dot(bevy::prelude::Vec3::from_array(normal)) < 0. {
            pts.swap(1, 3);
        }
        append_solid_quad(mesh, pts, normal, [c[0], c[1], c[2], 1.])
    };
    // Standing seam courses, with dark joints still visible through snow.
    let mut ribbon = |a: f32, d: f32, color: [f32; 3]| {
        let normal = bevy::prelude::Vec3::new(0., s - n, lo - hi)
            .normalize_or_zero()
            .to_array();
        quad(
            out,
            [
                [w + (e - w) * a, lo, n],
                [w + (e - w) * a, hi, s],
                [w + (e - w) * d, hi, s],
                [w + (e - w) * d, lo, n],
            ],
            normal,
            color,
        );
    };
    let skylight = (x - width / 4).abs() <= 1 || (x - width * 3 / 4).abs() <= 1;
    let glazed = skylight && (1..=2).contains(&z);
    let snow = plot.snow;
    let panel = if glazed {
        [0.12, 0.22, 0.28]
    } else if snow {
        [0.79, 0.87, 0.92]
    } else {
        steel
    };
    let seam = if glazed {
        dark
    } else if snow {
        [0.47, 0.58, 0.65]
    } else {
        [0.12, 0.15, 0.17]
    };
    ribbon(0., 0.07, seam);
    ribbon(0.07, 0.93, panel);
    ribbon(0.93, 1., seam);
    // Solid lower masonry closes the actual bank-side boundary; no invented
    // doors, collision changes or facade outside the source footprint.
    for (edge, from, to, norm, top) in [
        (x == 0, [w, n], [w, s], [-1., 0., 0.], [lo, hi]),
        (x == width - 1, [e, s], [e, n], [1., 0., 0.], [hi, lo]),
        (z == 0, [e, n], [w, n], [0., 0., -1.], [lo, lo]),
        (z == depth - 1, [w, s], [e, s], [0., 0., 1.], [hi, hi]),
    ] {
        if !edge {
            continue;
        }
        let [a, c] = from;
        let [d, f] = to;
        let cap = 0.24 * unit;
        // Dark plinth, masonry, continuous clerestory inset and snow coping.
        let band = |out: &mut SurfaceMeshData, lower: f32, upper: [f32; 2], ink| {
            quad(
                out,
                [
                    [a, lower, c],
                    [a, upper[0], c],
                    [d, upper[1], f],
                    [d, lower, f],
                ],
                norm,
                ink,
            );
        };
        band(out, 0., [0.30 * unit; 2], dark);
        band(out, 0.30 * unit, [2.1 * unit; 2], masonry);
        let glass = (x + z) % 3 != 0;
        band(
            out,
            2.1 * unit,
            [top[0] - cap, top[1] - cap],
            if glass { [0.085, 0.14, 0.17] } else { masonry },
        );
        band(out, top[0].min(top[1]) - cap, top, trim);
        // Roof shell is level at horizontal boundaries and slopes coherently
        // along side walls. Narrow coping top stays on the blocked cell.
        let (iw, ie, inn, is) = if norm[0] < 0. {
            (w, w + 0.11 * unit, n, s)
        } else if norm[0] > 0. {
            (e - 0.11 * unit, e, n, s)
        } else if norm[2] < 0. {
            (w, e, n, n + 0.11 * unit)
        } else {
            (w, e, s - 0.11 * unit, s)
        };
        let yy = |z0: f32| lo + (hi - lo) * (z0 - n) / (s - n) + 0.035 * unit;
        quad(
            out,
            [
                [iw, yy(inn), inn],
                [iw, yy(is), is],
                [ie, yy(is), is],
                [ie, yy(inn), inn],
            ],
            [0., 1., 0.],
            if snow { [0.90, 0.95, 0.97] } else { trim },
        );
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    cells: &[RoofCell],
    claimed: &mut [bool],
) {
    for lot in crystal_core::northstar::winter_scenery::METRO_ROOF_LOTS {
        let first = mesh.solid.positions.len();
        for &plot in cells.iter().filter(|p| p.lot == lot) {
            if claimed[plot.i] || mesh.authored_cells[plot.i].is_some() {
                continue;
            }
            cell(
                &mut mesh.solid,
                g.bounds(plot.i % g.width, plot.i / g.width).into(),
                plot,
            );
            claimed[plot.i] = true;
            mesh.authored_cells[plot.i] = Some("northstar/minneapolis-closed-roof");
        }
        if mesh.solid.positions.len() > first {
            let range = first..mesh.solid.positions.len();
            // Four coherent buildings, not hundreds of independently fading
            // roof tiles. Terrain partitioning retains the one owning group.
            mesh.solid.cutaway_ranges.push(range.clone());
            mesh.coverage_fade_ranges.push(range.clone());
            mesh.depth_coverage_solid_ranges.push(range);
        }
    }
}

#[cfg(test)]
#[test]
fn winter_roof_keeps_exact_opaque_structure_and_recessed_lights() {
    for p in [
        IVec2::new(24, 0),
        IVec2::new(25, 4),
        IVec2::new(27, 1),
        IVec2::new(24, 11),
    ] {
        let mut c = SurfaceMeshData::default();
        let mut s = SurfaceMeshData::default();
        let a = RoofCell {
            i: 0,
            p,
            lot: (6, 0, 9, 3),
            snow: false,
        };
        cell(&mut c, [0., 1., 0., 1.], a);
        cell(&mut s, [0., 1., 0., 1.], RoofCell { snow: true, ..a });
        assert_eq!(c.positions, s.positions);
        assert_eq!(c.indices, s.indices);
        assert_eq!(c.normals, s.normals);
        assert!(
            s.positions
                .iter()
                .all(|p| p[0] >= 0. && p[0] <= 1. && p[2] >= 0. && p[2] <= 1.)
        );
        if p.y == 1 && p.x == 27 {
            assert_eq!(c.colors, s.colors);
        } else {
            assert_ne!(c.colors, s.colors);
        }
    }
}
