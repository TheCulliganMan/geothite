//! Native Mankato Mart: cobalt store, circular shopping crest, scalloped
//! blue and gold awning, display windows and the original produce planter.
use super::*;
#[path = "mankato_mart_art.rs"]
mod art;
const OAK: Paint = [0.47, 0.24, 0.105];
const GOLD: Paint = [0.83, 0.43, 0.10];
const DARK: Paint = [0.067, 0.043, 0.051];
const GLASS: Paint = [0.044, 0.24, 0.29];
const LEAF: Paint = [0.06, 0.32, 0.15];
const CORAL: Paint = [0.84, 0.22, 0.11];
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [33, 21]
        && s.style == Market
        && s.width == 8
        && s.height == 8
        && s.door == 2
        && s.roof_rows == 4
        && !s.double
        && !s.west_sign
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    s: Facade,
    paintings: &mut northstar::Paintings,
    snow: bool,
) {
    let (west, _, _, _) = g.bounds(s.left, s.top);
    let (x, _, z, south) = g.bounds(s.left + s.door + 1, s.top + s.height - 1);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid: g,
        west,
        south,
    };
    shell(&mut h, s.door as f32 + 1., snow, start);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        g,
        [s.left, s.top, s.width, s.height],
        "northstar/street-front",
    );
}
fn shell(h: &mut Structure<'_>, door: f32, snow: bool, start: usize) {
    h.block([0.15, 7.85], [0., 0.28], [0.15, 7.85], DARK);
    h.block([0.33, 7.67], [0.28, 3.31], [0.77, 7.44], OAK);
    h.block([0.33, 7.67], [3.30, 4.69], [0.65, 7.44], art::BLUE);
    h.block([0.17, 7.83], [4.68, 4.92], [0.42, 7.67], DARK);
    h.block([0.24, 7.76], [4.92, 5.04], [0.46, 7.63], art::COBALT);
    h.block([0.20, 7.80], [4.89, 4.94], [0.45, 7.64], art::COBALT_EDGE);
    if snow {
        h.block([0.31, 7.69], [5.04, 5.12], [0.51, 7.58], art::SNOW);
    }
    // Real stepped crest structure behind the original circular bag.
    h.block([2.25, 5.75], [4.55, 5.20], [0.56, 2.53], art::BLUE);
    h.block([2.60, 5.40], [5.15, 5.47], [0.69, 2.32], art::BLUE);
    h.block([3.10, 4.90], [5.45, 5.69], [0.78, 2.13], art::COBALT);
    h.block([3.07, 4.93], [5.45, 5.50], [0.77, 2.14], art::CREAM);
    if !snow {
        for plate in art::ROOF_PLATES {
            for (q, k) in art::roof_panels(plate) {
                h.panel(q, k);
            }
        }
    }
    if snow {
        h.block([2.29, 5.71], [5.20, 5.27], [0.58, 2.49], art::SNOW);
        h.block([2.64, 5.36], [5.47, 5.54], [0.71, 2.29], art::SNOW);
        h.block([3.14, 4.86], [5.69, 5.77], [0.80, 2.10], art::SNOW);
    }
    for (q, c) in art::crest(4., 4.45, 0.25) {
        h.panel(q, c);
    }
    // Painted blue upper fascia and paired inset lanterns actually visible
    // on the 2D signboard, not an unrelated clock or generic emblem.
    for x in [0.77, 7.23] {
        h.block([x - 0.30, x + 0.30], [3.36, 4.89], [0.39, 0.70], DARK);
        h.block([x - 0.21, x + 0.21], [3.44, 4.80], [0.29, 0.40], art::BLUE);
        h.block([x - 0.12, x + 0.12], [3.75, 4.24], [0.17, 0.32], GOLD);
        h.block(
            [x - 0.078, x + 0.078],
            [3.83, 4.16],
            [0.115, 0.17],
            art::CREAM,
        );
        h.block([x - 0.36, x + 0.36], [4.74, 4.89], [0.25, 0.74], GOLD);
    }
    h.block([0.17, 7.83], [3.13, 3.32], [0.14, 0.98], DARK);
    h.block([0.18, 7.82], [3.20, 3.32], [0.16, 0.75], GOLD);
    for (q, c) in art::canopy(snow) {
        h.panel(q, c);
    }
    // Small hanging produce pieces hang under the source blue and cream
    // textile. Each stays above the existing safe shop entrance.
    for x in [0.72, 2.04, 5.63, 7.12] {
        h.block([x - 0.04, x + 0.04], [2.64, 2.90], [0.20, 0.28], DARK);
        h.block([x - 0.14, x + 0.14], [2.45, 2.66], [0.13, 0.35], CORAL);
        h.block([x - 0.075, x + 0.075], [2.61, 2.72], [0.18, 0.28], LEAF);
    }
    // Actual blue paired entry and large storefront display.
    h.block([door - 1.02, door + 1.02], [0.28, 2.61], [0.47, 0.79], DARK);
    h.block(
        [door - 0.87, door + 0.87],
        [0.36, 2.51],
        [0.40, 0.50],
        art::BLUE,
    );
    for x in [door - 0.42, door + 0.42] {
        window(h, x - 0.33, x + 0.33, 1.00, 2.34, 0.39, start);
        h.block([x - 0.29, x + 0.29], [0.50, 0.89], [0.30, 0.40], art::BLUE);
        h.block([x - 0.18, x + 0.18], [0.58, 0.70], [0.23, 0.31], art::SKY);
    }
    h.block(
        [door - 0.045, door + 0.045],
        [0.37, 2.53],
        [0.27, 0.41],
        GOLD,
    );
    window(h, 1.02, 1.82, 0.66, 2.40, 0.75, start);
    window(h, 4.44, 6.78, 0.66, 2.38, 0.75, start);
    for x in [0.50, 4.18, 7.50] {
        h.block([x - 0.08, x + 0.08], [0.29, 3.12], [0.29, 0.55], GOLD);
    }
    // The right display/flowerbox is part of the original facade.
    h.block([6.02, 7.52], [0.29, 0.72], [0.15, 0.67], OAK);
    h.block([5.97, 7.57], [0.67, 0.83], [0.13, 0.70], GOLD);
    if snow {
        h.block([6.04, 7.50], [0.83, 0.91], [0.17, 0.66], art::SNOW);
    }
    for i in 0..6 {
        let x = 6.14 + i as f32 * 0.22;
        let y = 0.96 + 0.12 * (i % 3) as f32;
        h.block([x - 0.065, x + 0.065], [0.80, y], [0.29, 0.50], LEAF);
        h.block(
            [x - 0.095, x + 0.095],
            [y - 0.02, y + 0.075],
            [0.26, 0.54],
            if snow { art::SNOW } else { CORAL },
        );
    }
    for x in [0.33, 7.67] {
        let e = x + if x < 1. { -0.06 } else { 0.06 };
        for d in [2.22, 5.34] {
            h.block(
                [e - 0.05, e + 0.05],
                [0.96, 2.63],
                [d - 0.58, d + 0.58],
                GOLD,
            );
            h.block(
                [e - 0.06, e + 0.06],
                [1.09, 2.5],
                [d - 0.46, d + 0.46],
                GLASS,
            );
        }
    }
}
fn window(h: &mut Structure<'_>, l: f32, r: f32, b: f32, t: f32, d: f32, start: usize) {
    h.block(
        [l - 0.07, r + 0.07],
        [b - 0.07, t + 0.07],
        [d - 0.025, d + 0.09],
        GOLD,
    );
    let first = h.surface.positions.len();
    h.block([l, r], [b, t], [d - 0.065, d - 0.018], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block(
        [(l + r) * 0.5 - 0.04, (l + r) * 0.5 + 0.04],
        [b, t],
        [d - 0.09, d - 0.05],
        DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_market_has_no_parts_outside_its_lot() {
        let s = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style: Market,
        };
        assert!(applies("MnMankato", [33, 21], s));
        assert!(!applies("MnMankato", [21, 11], s));
        assert!(!applies("MnRochester", [33, 21], s));
        let g = GridGeometry {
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
                grid: &g,
                west: 0.,
                south: 8.,
            };
            shell(&mut h, 3., snow, 0);
            assert!(out.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] < 6.0
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(out.normals.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
