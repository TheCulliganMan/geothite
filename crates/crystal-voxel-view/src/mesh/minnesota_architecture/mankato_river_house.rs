//! Authentic Mankato River House: lake-blue dormer roof, carved cedar
//! porch and small eastern veranda, not the generic boathouse model.
use super::*;
#[path = "mankato_river_house_art.rs"]
mod art;
const CEDAR: Paint = [0.37, 0.18, 0.085];
const DARK: Paint = [0.11, 0.052, 0.025];
const IVORY: Paint = [0.74, 0.63, 0.44];
const STONE_TRIM: Paint = [0.59, 0.53, 0.44];
const GLASS: Paint = [0.043, 0.24, 0.30];

pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [41, 15]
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
    h.block([0.25, 7.75], [0., 0.44], [0.58, 7.65], STONE_TRIM);
    h.block([0.36, 7.64], [0.44, 3.83], [1.12, 7.49], CEDAR);
    h.block([0.15, 7.85], [3.71, 3.88], [0.37, 7.63], DARK);
    for row in 0..10 {
        let y = 0.50 + row as f32 * 0.325;
        h.block([0.34, 7.66], [y, y + 0.032], [1.09, 1.14], DARK);
        h.block([0.34, 7.66], [y, y + 0.032], [7.47, 7.51], DARK);
        for x in [0.35, 7.65] {
            h.block([x - 0.017, x + 0.017], [y, y + 0.032], [1.12, 7.49], DARK);
        }
    }
    for x in [0.36, 7.64] {
        let mut q = [
            [x, 3.83, 0.63],
            [x, 5.64, 4.],
            [x, 3.83, 7.39],
            [x, 3.83, 4.],
        ];
        if x > 1. {
            q.reverse();
        }
        h.panel(q, CEDAR);
        let off = if x < 1. { -0.02 } else { 0.02 };
        for i in 0..5 {
            let y = 3.95 + i as f32 * 0.30;
            let span = (5.64 - y) * 1.78;
            let mut p = [
                [x + off, y, 4. - span],
                [x + off, y + 0.028, 4. - span + 0.05],
                [x + off, y + 0.028, 4. + span - 0.05],
                [x + off, y, 4. + span],
            ];
            if x > 1. {
                p.reverse();
            }
            h.panel(p, DARK);
        }
    }
    for (q, k) in art::roof(snow) {
        h.panel(q, k);
    }
    // Dormer cheeks fit the true front roof. Its front casement rises from
    // the slate rather than projecting a flat window image over the roof.
    for x in [2.24, 4.24] {
        let mut q = [
            [x, art::y(1.10), 1.10],
            [x, 4.84, 1.10],
            [x, 5.56, 3.10],
            [x, art::y(3.10), 3.10],
        ];
        if x > 3. {
            q.reverse();
        }
        h.panel(q, CEDAR);
    }
    h.block([2.24, 4.24], [4.21, 4.86], [1.10, 1.27], CEDAR);
    h.block([2.32, 4.16], [4.27, 4.79], [1.06, 1.11], IVORY);
    let first = h.surface.positions.len();
    h.block([2.44, 4.04], [4.36, 4.72], [1.02, 1.07], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block([3.20, 3.28], [4.36, 4.72], [0.99, 1.04], DARK);
    h.block([2.36, 4.12], [4.21, 4.29], [0.98, 1.13], IVORY);
    // Original right-hand chimney: rough stone cap and open chimney throat.
    let x = 6.61;
    h.block([x - 0.27, x + 0.27], [4.38, 5.97], [5.64, 6.28], CEDAR);
    for y in [4.55, 4.85, 5.14, 5.43, 5.73] {
        h.block([x - 0.28, x + 0.28], [y, y + 0.025], [5.63, 6.29], DARK);
    }
    h.block([x - 0.36, x + 0.36], [5.94, 6.09], [5.54, 6.38], STONE_TRIM);
    h.block([x - 0.20, x + 0.20], [6.09, 6.10], [5.70, 6.22], DARK);
    if snow {
        for (a, b, d, e) in [
            (x - 0.34, x - 0.20, 5.56, 6.36),
            (x + 0.20, x + 0.34, 5.56, 6.36),
            (x - 0.20, x + 0.20, 5.56, 5.70),
            (x - 0.20, x + 0.20, 6.22, 6.36),
        ] {
            h.block([a, b], [6.09, 6.16], [d, e], art::SNOW);
        }
    }
    // Covered veranda and the original east-side porch railing stay inside
    // the building; no new fence or collision on the adjoining boardwalk.
    h.block([0.26, 7.74], [0.06, 0.27], [0.12, 1.15], CEDAR);
    for i in 0..14 {
        let x = 0.26 + i as f32 * 0.54;
        h.block([x, x + 0.025], [0.27, 0.285], [0.15, 1.14], DARK);
    }
    for x in [0.65, 4.50, 7.03] {
        h.block([x - 0.075, x + 0.075], [0.29, 3.02], [0.20, 0.36], IVORY);
        h.block([x - 0.13, x + 0.13], [0.29, 0.42], [0.15, 0.41], STONE_TRIM);
        h.block([x - 0.13, x + 0.13], [2.89, 3.06], [0.16, 0.40], DARK);
    }
    for (q, k) in [
        (
            [
                [0.16, 3.00, 0.11],
                [7.84, 3.00, 0.11],
                [7.84, 3.59, 1.18],
                [0.16, 3.59, 1.18],
            ],
            art::BLUE,
        ),
        (
            [
                [0.16, 2.85, 0.10],
                [7.84, 2.85, 0.10],
                [7.84, 3.00, 0.10],
                [0.16, 3.00, 0.10],
            ],
            IVORY,
        ),
    ] {
        h.panel(q, k);
    }
    if snow {
        h.panel(
            [
                [0.23, 3.16, 0.29],
                [7.77, 3.16, 0.29],
                [7.77, 3.66, 1.15],
                [0.23, 3.66, 1.15],
            ],
            art::SNOW,
        );
    }
    for y in [0.46, 1.16] {
        h.block([4.68, 7.10], [y, y + 0.085], [0.19, 0.31], IVORY);
    }
    for i in 0..7 {
        let x = 4.76 + i as f32 * 0.36;
        h.block([x - 0.035, x + 0.035], [0.49, 1.17], [0.22, 0.28], IVORY);
    }
    h.block([door - 1., door + 1.], [0.26, 2.79], [0.89, 1.10], DARK);
    h.block(
        [door - 0.81, door + 0.81],
        [0.37, 2.61],
        [0.81, 0.92],
        CEDAR,
    );
    window(
        h,
        [door - 0.55, door + 0.55],
        [1.51, 2.45],
        0.76,
        false,
        start,
    );
    h.block([door + 0.55, door + 0.65], [0.96, 1.04], [0.75, 0.82], GOLD);
    for (l, r) in [(0.72, 1.64), (4.66, 6.99)] {
        window(h, [l, r], [0.85, 2.69], 1.01, false, start);
    }
    for (l, r) in [(0.81, 2.66), (3.19, 4.81), (5.43, 7.20)] {
        window(h, [l, r], [0.92, 3.04], 7.58, true, start);
    }
    for x in [0.36, 7.64] {
        for d in [3.0, 5.93] {
            h.block(
                [x - 0.10, x + 0.10],
                [1.05, 3.12],
                [d - 0.52, d + 0.52],
                IVORY,
            );
            let edge = x + if x < 1. { -0.11 } else { 0.11 };
            h.block(
                [edge - 0.022, edge + 0.022],
                [1.19, 2.99],
                [d - 0.38, d + 0.38],
                GLASS,
            );
            h.block(
                [edge - 0.04, edge + 0.04],
                [2.08, 2.13],
                [d - 0.38, d + 0.38],
                DARK,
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
        [l - 0.09, r + 0.09],
        [y - 0.09, t + 0.09],
        [d - 0.025, d + 0.12],
        IVORY,
    );
    let a = if rear {
        [d + 0.12, d + 0.15]
    } else {
        [d - 0.06, d - 0.02]
    };
    let first = h.surface.positions.len();
    h.block([l, r], [y, t], a, GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    let sash = if rear {
        [d + 0.14, d + 0.18]
    } else {
        [d - 0.085, d - 0.04]
    };
    h.block(
        [(l + r) * 0.5 - 0.035, (l + r) * 0.5 + 0.035],
        [y, t],
        sash,
        DARK,
    );
    h.block(
        [l, r],
        [(y + t) * 0.5 - 0.03, (y + t) * 0.5 + 0.03],
        sash,
        DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_original_river_house_uses_veranda_and_dormer() {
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
        assert!(applies("MnMankato", [41, 15], s));
        assert!(!applies("MnMankato", [29, 31], s));
        assert!(!applies("MnMankato", [41, 15], Facade { width: 12, ..s }));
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
                && p[1] < 6.2));
        }
    }
}
