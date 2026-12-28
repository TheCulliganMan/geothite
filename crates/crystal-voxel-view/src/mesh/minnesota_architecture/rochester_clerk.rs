//! The native Clerk House is a two-storey limestone cornice house with
//! three upstairs arched windows, not the shared suburban bungalow.
use super::*;
const BRICK: Paint = [0.43, 0.28, 0.16];
const CREAM: Paint = [0.80, 0.70, 0.49];
const TRIM: Paint = [0.60, 0.44, 0.26];
const DARK: Paint = [0.105, 0.071, 0.045];
const GLASS: Paint = [0.055, 0.21, 0.29];
const ROOF: Paint = [0.13, 0.19, 0.22];
const SNOW: Paint = [0.88, 0.944, 0.98];
#[path = "rochester_clerk_art.rs"]
mod art;
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnRochester"
        && door == [7, 7]
        && s.style == Timber
        && s.width == 8
        && s.height == 8
        && s.door == 2
        && s.roof_rows == 4
        && !s.double
        && !s.west_sign
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
    snow: bool,
) {
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let (x, _, z, south) = grid.bounds(site.left + site.door + 1, site.top + site.height - 1);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    shell(&mut h, site.door as f32 + 1., snow, start);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/street-front",
    );
}
fn shell(h: &mut Structure<'_>, door: f32, snow: bool, start: usize) {
    h.block([0.23, 7.77], [0., 0.40], [0.20, 7.80], TRIM);
    h.block([0.36, 7.64], [0.40, 5.85], [0.53, 7.47], BRICK);
    for (i, (y, t, m)) in [
        (3.20, 3.29, 0.10),
        (3.29, 3.49, 0.17),
        (5.76, 5.89, 0.11),
        (5.89, 6.02, 0.05),
        (6.02, 6.13, 0.24),
        (6.13, 6.24, 0.08),
    ]
    .into_iter()
    .enumerate()
    {
        // Middle cornice is solid; roof edges are rings around a recessed deck.
        let col = if i % 2 == 0 { CREAM } else { TRIM };
        if i < 2 {
            h.block([m, 8. - m], [y, t], [m, 8. - m], col);
        } else {
            for [l, r, a, b] in art::rim(m, 0.36) {
                h.block([l, r], [y, t], [a, b], col);
            }
        }
    }
    h.block([0.36, 7.64], [5.85, 5.96], [0.36, 7.64], ROOF);
    if snow {
        h.block([0.48, 7.52], [5.96, 6.04], [0.48, 7.52], SNOW);
        for [l, r, a, b] in art::rim(0.09, 0.33) {
            h.block([l, r], [6.24, 6.31], [a, b], SNOW);
        }
    }
    for i in 0..15 {
        let y = 0.5 + i as f32 * 0.34;
        h.block([0.35, 7.65], [y, y + 0.022], [0.50, 0.535], DARK);
        h.block([0.35, 7.65], [y, y + 0.022], [7.465, 7.50], DARK);
        for x in [0.35, 7.65] {
            h.block([x - 0.016, x + 0.016], [y, y + 0.022], [0.54, 7.46], DARK);
        }
    }
    for x in [0.62, 2.65, 5.28, 7.38] {
        h.block([x - 0.14, x + 0.14], [3.47, 5.75], [0.34, 0.56], CREAM);
        h.block([x - 0.22, x + 0.22], [5.52, 5.72], [0.27, 0.56], TRIM);
        h.block([x - 0.20, x + 0.20], [3.49, 3.63], [0.28, 0.56], TRIM);
    }
    for x in [1.47, 3.98, 6.43] {
        arched(h, x, 3.75, 4.88, 0.51, 0.48, start);
        h.block([x - 0.72, x + 0.72], [3.64, 3.76], [0.25, 0.52], CREAM);
        if snow {
            h.block([x - 0.69, x + 0.69], [3.76, 3.80], [0.25, 0.35], SNOW);
        }
    }
    h.block([door - 0.92, door + 0.92], [0.36, 2.15], [0.47, 0.55], DARK);
    h.block([door - 0.76, door + 0.76], [0.40, 1.94], [0.39, 0.48], TRIM);
    arched(h, door, 1.22, 2.14, 0.80, 0.38, start);
    h.block([door + 0.54, door + 0.63], [0.82, 0.90], [0.30, 0.40], GOLD);
    for x in [0.99, 5.77] {
        arched(h, x, 1.00, 2.27, 0.41, 0.46, start);
    }
    for (l, r) in [(0.4, 1.70), (4.55, 7.52)] {
        h.block([l, r], [0.31, 0.60], [0.16, 0.63], DARK);
        h.block([l, r], [0.60, 0.66], [0.16, 0.63], TRIM);
        if snow {
            h.block([l, r], [0.66, 0.72], [0.16, 0.28], SNOW);
        }
    }
    for x in [1.48, 4., 6.43] {
        h.block([x - 0.48, x + 0.48], [3.78, 5.34], [7.47, 7.55], CREAM);
        h.block([x - 0.37, x + 0.37], [3.89, 5.23], [7.54, 7.58], GLASS);
    }
    for x in [0.36, 7.64] {
        let edge = x + if x < 1. { -0.06 } else { 0.06 };
        for d in [2.04, 4.38, 6.12] {
            h.block(
                [edge - 0.048, edge + 0.048],
                [3.80, 5.33],
                [d - 0.53, d + 0.53],
                CREAM,
            );
            h.block(
                [edge - 0.06, edge + 0.06],
                [3.94, 5.19],
                [d - 0.40, d + 0.40],
                GLASS,
            );
        }
    }
}
fn arched(h: &mut Structure<'_>, x: f32, bottom: f32, center: f32, r: f32, d: f32, start: usize) {
    for a in [x - r - 0.06, x + r + 0.06] {
        h.block(
            [a - 0.07, a + 0.07],
            [bottom, center],
            [d - 0.13, d + 0.09],
            CREAM,
        );
    }
    let first = h.surface.positions.len();
    h.block(
        [x - r, x + r],
        [bottom, center],
        [d - 0.045, d - 0.015],
        GLASS,
    );
    // Quads split into two nondegenerate half-sectors so normals are finite.
    for q in art::fan(x, center, r, d - 0.048) {
        h.panel(q, GLASS);
    }
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    for (i, q) in art::arch(x, center, r, d - 0.14).into_iter().enumerate() {
        h.panel(q, if i == 9 || i == 10 { TRIM } else { CREAM });
        let back = |v: [f32; 3]| [v[0], v[1], d + 0.015];
        h.panel([q[1], q[0], back(q[0]), back(q[1])], TRIM);
        h.panel([q[3], q[2], back(q[2]), back(q[3])], TRIM);
    }
    h.block(
        [x - 0.032, x + 0.032],
        [bottom, center + r * 0.91],
        [d - 0.085, d - 0.05],
        DARK,
    );
    let cross = bottom + (center - bottom) * 0.59;
    h.block(
        [x - r, x + r],
        [cross, cross + 0.055],
        [d - 0.085, d - 0.05],
        DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_original_clerk_lot_and_no_geometry_outside() {
        let s = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            door: 2,
            roof_rows: 4,
            double: false,
            west_sign: false,
            style: Timber,
        };
        assert!(applies("MnRochester", [7, 7], s));
        assert!(!applies("MnRochester", [7, 17], s));
        assert!(!applies("MnRochester", [7, 7], Facade { width: 12, ..s }));
        let grid = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for snow in [false, true] {
            let mut out = SurfaceMeshData::default();
            let mut h = Structure {
                surface: &mut out,
                grid: &grid,
                west: 0.,
                south: 8.,
            };
            shell(&mut h, 3., snow, 0);
            assert!(out.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] <= 6.4
                && p[2] >= 0.
                && p[2] <= 8.));
        }
    }
}
