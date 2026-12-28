//! Mankato pie bakery. Entire exact timber donor and entrance are matched
//! before this local brick shop replaces the generic blue/teal BAKERY asset.
use super::*;
#[path = "mankato_bakery_art.rs"]
mod art;
const BRICK: Paint = [0.37, 0.12, 0.085];
const MORTAR: Paint = [0.19, 0.054, 0.04];
const STONE_COPING: Paint = [0.66, 0.54, 0.38];
const TIMBER_DARK: Paint = [0.095, 0.038, 0.022];
const PLUM: Paint = [0.17, 0.027, 0.044];
const GLASS: Paint = [0.043, 0.239, 0.30];
const BRASS: Paint = [0.74, 0.43, 0.11];

pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [29, 21]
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
    h.block([0.20, 7.80], [0., 0.41], [0.64, 7.60], STONE_COPING);
    h.block([0.35, 7.65], [0.41, 3.82], [0.87, 7.48], BRICK);
    h.block([0.14, 7.86], [3.69, 3.85], [0.33, 7.67], TIMBER_DARK);
    for row in 0..10 {
        let y = 0.48 + row as f32 * 0.32;
        h.block([0.33, 7.67], [y, y + 0.022], [0.84, 0.88], MORTAR);
        h.block([0.33, 7.67], [y, y + 0.022], [7.47, 7.51], MORTAR);
        for i in 0..10 {
            let x = 0.42 + i as f32 * 0.78 + if row % 2 == 0 { 0. } else { 0.39 };
            if x > 7.6 {
                continue;
            }
            h.block(
                [x - 0.016, x + 0.016],
                [y + 0.022, y + 0.32],
                [0.84, 0.88],
                MORTAR,
            );
            h.block(
                [x - 0.016, x + 0.016],
                [y + 0.022, y + 0.32],
                [7.47, 7.51],
                MORTAR,
            );
        }
        for x in [0.34, 7.66] {
            h.block([x - 0.016, x + 0.016], [y, y + 0.022], [0.87, 7.48], MORTAR);
        }
    }
    // Clay tile slopes are continuous across both sides; real masonry
    // end walls keep the roof from appearing like a thin hollow shell.
    for x in [0.34, 7.66] {
        let mut q = [
            [x, 3.81, 0.49],
            [x, 5.63, 4.],
            [x, 3.81, 7.53],
            [x, 3.81, 4.],
        ];
        if x > 1. {
            q.reverse();
        }
        h.panel(q, BRICK);
    }
    for (q, k) in art::roof(snow) {
        h.panel(q, k);
    }
    for x in [1.63, 6.25] {
        h.block([x - 0.29, x + 0.29], [4.29, 6.12], [5.78, 6.46], BRICK);
        for y in [4.52, 4.84, 5.16, 5.48, 5.80, 6.07] {
            h.block([x - 0.30, x + 0.30], [y, y + 0.022], [5.77, 6.47], MORTAR);
        }
        h.block(
            [x - 0.36, x + 0.36],
            [6.08, 6.20],
            [5.70, 6.54],
            STONE_COPING,
        );
        // Actual open flue and thin snow-coated rim; no plugged chimney.
        h.block(
            [x - 0.23, x + 0.23],
            [6.20, 6.21],
            [5.86, 6.38],
            TIMBER_DARK,
        );
        if snow {
            for (a, b, d, e) in [
                (x - 0.34, x - 0.23, 5.72, 6.52),
                (x + 0.23, x + 0.34, 5.72, 6.52),
                (x - 0.23, x + 0.23, 5.72, 5.86),
                (x - 0.23, x + 0.23, 6.38, 6.52),
            ] {
                h.block([a, b], [6.20, 6.27], [d, e], art::SNOW);
            }
        }
    }
    // The authentic raised pie plaque projects from the center of the roof
    // fascia as a separate piece of enamel and baked crust.
    h.block([2.30, 5.70], [3.59, 5.57], [0.33, 1.27], PLUM);
    h.block([2.23, 5.77], [5.53, 5.65], [0.27, 1.32], BRASS);
    if snow {
        h.block([2.26, 5.74], [5.65, 5.71], [0.29, 1.30], art::SNOW);
    }
    for (q, k) in art::pie(4., 4.47, 0.26) {
        h.panel(q, k);
    }
    // Same west-half entry, genuine side glazing and scalloped striped
    // canopy overhead all original blocked front wall cells.
    for (q, k) in art::awning() {
        h.panel(q, k);
    }
    for x in [0.22, 7.78] {
        h.block(
            [x - 0.035, x + 0.035],
            [3.02, 3.58],
            [0.09, 0.92],
            TIMBER_DARK,
        );
    }
    if snow {
        // Light accumulated snow follows the upper fabric slopes in a single
        // shallow drift; the original red/ivory hanging valance stays visible.
        h.panel(
            [
                [0.28, 3.24, 0.25],
                [7.72, 3.24, 0.25],
                [7.72, 3.60, 0.88],
                [0.28, 3.60, 0.88],
            ],
            art::SNOW,
        );
    }
    h.block(
        [door - 1., door + 1.],
        [0., 2.68],
        [0.55, 0.88],
        TIMBER_DARK,
    );
    h.block(
        [door - 0.82, door + 0.82],
        [0.13, 2.54],
        [0.48, 0.56],
        BRICK,
    );
    window(
        h,
        [door - 0.55, door + 0.55],
        [1.37, 2.39],
        0.46,
        false,
        start,
    );
    h.block(
        [door + 0.56, door + 0.66],
        [0.82, 0.96],
        [0.39, 0.48],
        BRASS,
    );
    h.block(
        [door - 1.1, door + 1.1],
        [0., 0.14],
        [0.21, 0.89],
        STONE_COPING,
    );
    for (l, r) in [(0.60, 1.65), (4.54, 7.12)] {
        window(h, [l, r], [0.78, 2.55], 0.75, false, start);
    }
    for (l, r) in [(0.82, 2.45), (3.12, 4.85), (5.49, 7.08)] {
        window(h, [l, r], [1.12, 3.17], 7.59, true, start);
    }
    for x in [0.35, 7.65] {
        for d in [2.65, 5.74] {
            h.block(
                [x - 0.12, x + 0.12],
                [1.14, 3.09],
                [d - 0.47, d + 0.47],
                TIMBER_DARK,
            );
            let edge = x + if x < 1. { -0.14 } else { 0.14 };
            h.block(
                [edge - 0.021, edge + 0.021],
                [1.27, 2.95],
                [d - 0.36, d + 0.36],
                GLASS,
            );
            h.block(
                [edge - 0.04, edge + 0.04],
                [2.04, 2.10],
                [d - 0.36, d + 0.36],
                TIMBER_DARK,
            );
        }
    }
}
fn window(
    h: &mut Structure<'_>,
    [l, r]: [f32; 2],
    [y, t]: [f32; 2],
    d: f32,
    rear: bool,
    start: usize,
) {
    h.block(
        [l - 0.10, r + 0.10],
        [y - 0.09, t + 0.09],
        [d - 0.025, d + 0.14],
        TIMBER_DARK,
    );
    let a = if rear {
        [d + 0.14, d + 0.17]
    } else {
        [d - 0.055, d - 0.020]
    };
    let first = h.surface.positions.len();
    h.block([l, r], [y, t], a, GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    let sash = if rear {
        [d + 0.16, d + 0.20]
    } else {
        [d - 0.085, d - 0.045]
    };
    h.block(
        [(l + r) * 0.5 - 0.038, (l + r) * 0.5 + 0.038],
        [y, t],
        sash,
        TIMBER_DARK,
    );
    h.block(
        [l, r],
        [(y + t) * 0.5 - 0.03, (y + t) * 0.5 + 0.03],
        sash,
        TIMBER_DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_bakery_guard_and_seasonal_shell() {
        let s = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style: Timber,
        };
        assert!(applies("MnMankato", [29, 21], s));
        assert!(!applies("MnMankato", [21, 21], s));
        assert!(!applies("MnMankato", [29, 21], Facade { door: 4, ..s }));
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
                && p[2] >= 0.
                && p[2] <= 8.
                && p[1] >= 0.
                && p[1] < 6.3));
        }
    }
}
