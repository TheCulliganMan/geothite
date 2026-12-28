//! Minneapolis garden shop directly south of Pulse Lab. Its low twin glazed
//! spans replace the generic timber bungalow/ornamental rooftop conservatory.
//! Every component remains within the actual 16x8 plot and native entrance.
use super::super::mark_authored_rect;
use super::{Facade, GridGeometry, Paint, Structure, TerrainMeshData, northstar};
use bevy::prelude::Vec2;

const BRICK: Paint = [0.46, 0.23, 0.13];
const SILL: Paint = [0.64, 0.62, 0.49];
const FRAME: Paint = [0.075, 0.25, 0.22];
const GLASS: Paint = [0.12, 0.48, 0.48];
const LIT: Paint = [0.32, 0.65, 0.59];
const PLANT: Paint = [0.20, 0.35, 0.12];

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
) {
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let bottom = site.top + site.height - 1;
    let (x, _, z, south) = grid.bounds(site.left + site.door + 1, bottom);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    let entry = site.door as f32 + 1.;
    // A low masonry plinth, set back from the native door access, rather
    // than an opaque house obscuring the medical plaza.
    h.block([0.12, 15.88], [0., 0.24], [0.14, 7.88], SILL);
    h.block([0.27, 15.73], [0.24, 0.70], [0.88, 7.73], BRICK);
    h.block([0.20, 15.8], [0.70, 0.83], [0.82, 7.8], SILL);
    for depth in [0.9, 7.72] {
        for x0 in [0.27, 4.18, 8.0, 11.86, 15.73] {
            if depth < 1. && (entry - 1.10..=entry + 1.10).contains(&x0) {
                continue;
            }
            h.block(
                [x0 - 0.08, x0 + 0.08],
                [0.82, 2.20],
                [depth - 0.06, depth + 0.06],
                FRAME,
            );
        }
        for i in 0..8 {
            let l = 0.36 + i as f32 * 1.91;
            let r = l + 1.79;
            if depth < 1. && l < entry + 1. && r > entry - 1. {
                continue;
            }
            h.block(
                [l, r],
                [0.92, 2.12],
                [depth - 0.025, depth + 0.025],
                if i % 3 == 1 { LIT } else { GLASS },
            );
        }
        h.block(
            [0.23, 15.77],
            [2.12, 2.22],
            [depth - 0.09, depth + 0.09],
            FRAME,
        );
    }
    for x0 in [0.28, 15.72] {
        h.block([x0 - 0.035, x0 + 0.035], [0.84, 2.12], [1., 7.65], GLASS);
        for d in [2.6, 4.3, 6.] {
            h.block(
                [x0 - 0.07, x0 + 0.07],
                [0.82, 2.22],
                [d - 0.06, d + 0.06],
                FRAME,
            );
        }
    }
    // Two long shallow garden-house spans; the actual full roof reads as
    // glass and iron ribs, not a roof ornament perched on house shingles.
    for (l, m, r) in [(0.20, 4.10, 8.0), (8.0, 11.90, 15.80)] {
        for (a, b, ya, yb) in [(l, m, 2.20, 3.09), (m, r, 3.09, 2.20)] {
            h.panel(
                [[a, ya, 0.82], [b, yb, 0.82], [b, yb, 7.82], [a, ya, 7.82]],
                GLASS,
            );
            for d in [0.8, 2.54, 4.30, 6.06, 7.72] {
                h.panel(
                    [
                        [a, ya + 0.035, d],
                        [b, yb + 0.035, d],
                        [b, yb + 0.035, d + 0.09],
                        [a, ya + 0.035, d + 0.09],
                    ],
                    FRAME,
                );
            }
            for fraction in [0.28, 0.63] {
                let u = a + (b - a) * fraction;
                let y = ya + (yb - ya) * fraction + 0.03;
                h.block([u - 0.025, u + 0.025], [y, y + 0.045], [0.84, 7.80], LIT);
            }
        }
        h.block([m - 0.065, m + 0.065], [3.08, 3.16], [0.80, 7.84], FRAME);
    }
    // Entrance is the exact existing paired painted threshold. Garden
    // benches flanking it remain inside the source block, never on the road.
    h.trade_sign(
        &mut paintings.surface,
        [site.left + site.door, bottom - 1],
        [entry - 1., entry + 1.],
        [0., 2.04],
        0.80,
    );
    for x0 in [entry - 1.12, entry + 1.12] {
        h.block([x0 - 0.075, x0 + 0.075], [0.24, 2.24], [0.56, 0.92], FRAME);
    }
    h.block(
        [entry - 1.26, entry + 1.26],
        [2.22, 2.35],
        [0.38, 1.05],
        SILL,
    );
    for p in [1.5, 3.6, 5.9, 13.8] {
        if (p - entry).abs() < 1.75 {
            continue;
        }
        h.block([p - 0.56, p + 0.56], [0.25, 0.53], [0.31, 0.72], BRICK);
        h.block([p - 0.49, p + 0.49], [0.53, 0.75], [0.36, 0.67], PLANT);
    }
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/street-front",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_house_stays_below_campus_sign_and_within_native_lot() {
        let grid = GridGeometry {
            width: 16,
            height: 8,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let site = Facade {
            left: 0,
            top: 0,
            width: 16,
            height: 8,
            roof_rows: 4,
            door: 10,
            double: false,
            west_sign: false,
            style: super::super::Style::Timber,
        };
        let mut mesh = TerrainMeshData::default();
        let mut paint = northstar::Paintings::default();
        append(&mut mesh, &grid, site, &mut paint);
        paint.finish(&mut mesh);
        assert_eq!(mesh.rigid_buildings.len(), 1);
        assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(88., 56.));
        assert_eq!(mesh.rigid_paint[0].doorway, mesh.rigid_buildings[0].doorway);
        assert_eq!(mesh.cutaway_links.len(), 1);
        assert!(!mesh.solid.positions.is_empty());
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| (0. ..=128.).contains(&p[0])
                    && (0. ..=26.).contains(&p[1])
                    && (0. ..=64.).contains(&p[2]))
        );
        assert!(mesh.solid.positions.iter().any(|p| p[1] > 24.));
    }
}
