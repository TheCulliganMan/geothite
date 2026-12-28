//! Native Rochester Resting House: twin slate gables and cream/cedar porch.
//! Its warp grants Pipulse. Unlike the clerk's flat cornice, the residence
//! uses two visible projecting attic casements and dark wood entrance.
use super::*;
#[path = "rochester_patient_art.rs"]
mod art;
const STONE: Paint = [0.66, 0.59, 0.47];
const CEDAR: Paint = [0.29, 0.13, 0.072];
const LIGHT: Paint = [0.72, 0.56, 0.36];
const DARK: Paint = [0.08, 0.044, 0.035];
const GLASS: Paint = [0.034, 0.20, 0.28];
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnRochester"
        && door == [7, 17]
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
    s: Facade,
    paintings: &mut northstar::Paintings,
    snow: bool,
) {
    let (west, _, _, _) = grid.bounds(s.left, s.top);
    let (x, _, z, south) = grid.bounds(s.left + s.door + 1, s.top + s.height - 1);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    shell(&mut h, s.door as f32 + 1., snow, start);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        grid,
        [s.left, s.top, s.width, s.height],
        "northstar/street-front",
    );
}
fn shell(h: &mut Structure<'_>, door: f32, snow: bool, start: usize) {
    h.block([0.20, 7.80], [0., 0.35], [0.26, 7.74], STONE);
    h.block([0.36, 7.64], [0.35, 3.55], [0.80, 7.47], CEDAR);
    for j in 0..10 {
        let y = 0.45 + j as f32 * 0.30;
        h.block([0.35, 7.65], [y, y + 0.025], [0.78, 0.81], DARK);
        h.block([0.35, 7.65], [y, y + 0.025], [7.46, 7.50], DARK);
        for x in [0.35, 7.65] {
            h.block([x - 0.02, x + 0.02], [y, y + 0.025], [0.81, 7.46], DARK);
        }
    }
    for x in [0.36, 7.64] {
        let mut q = [
            [x, 3.55, 0.40],
            [x, 5.35, 4.],
            [x, 3.55, 7.60],
            [x, 3.55, 4.],
        ];
        if x > 1. {
            q.reverse();
        }
        h.panel(q, CEDAR);
    }
    for (q, k) in art::roof(snow) {
        h.panel(q, k);
    }
    // Each attic volume has real cheeks fitted to the continuous roof,
    // a carved frame, sash, triangular pediment with slate trim.
    for c in art::CENTERS {
        for x in [c - 1.13, c + 1.13] {
            let join = 0.40 + (art::gable_y(x, c) - 3.55) * 2.;
            let mut q = [
                [x, art::roof_y(0.68), 0.68],
                [x, art::gable_y(x, c), 0.68],
                [x, art::gable_y(x, c), join],
                [x, art::roof_y(join), join],
            ];
            if x > c {
                q.reverse();
            }
            h.panel(q, CEDAR);
        }
        h.block([c - 1.10, c + 1.10], [3.74, 4.41], [0.68, 0.86], CEDAR);
        h.panel(
            [
                [c - 1.10, 4.41, 0.68],
                [c + 1.10, 4.41, 0.68],
                [c, 5.57, 0.68],
                [c, 4.41, 0.68],
            ],
            CEDAR,
        );
        for x in [c - 1.08, c + 1.08] {
            let y = art::gable_y(x, c);
            let mut trim = [
                [x, y - 0.095, 0.61],
                [c, 5.47, 0.61],
                [c, 5.57, 0.61],
                [x, y, 0.61],
            ];
            if x > c {
                trim.reverse();
            }
            h.panel(trim, LIGHT);
        }
        window(h, c, 3.87, 4.62, 0.55, 0.61, start);
    }
    // Front porch: blue fascia and supporting cedar piers; no obstruction
    // to the existing warp or the street outside the original eight cells.
    h.block([0.15, 7.85], [0.13, 0.30], [0.10, 0.86], CEDAR);
    for x in [0.53, 4.44, 7.36] {
        h.block([x - 0.08, x + 0.08], [0.30, 2.96], [0.22, 0.38], LIGHT);
        h.block([x - 0.13, x + 0.13], [0.29, 0.43], [0.17, 0.43], STONE);
    }
    h.block([0.13, 7.87], [2.92, 3.12], [0.12, 0.96], DARK);
    h.panel(
        [
            [0.13, 3.12, 0.12],
            [7.87, 3.12, 0.12],
            [7.87, 3.48, 1.06],
            [0.13, 3.48, 1.06],
        ],
        art::SLATE,
    );
    if snow {
        h.panel(
            [
                [0.20, 3.23, 0.28],
                [7.80, 3.23, 0.28],
                [7.80, 3.55, 1.04],
                [0.20, 3.55, 1.04],
            ],
            art::SNOW,
        );
    }
    h.block(
        [door - 0.90, door + 0.90],
        [0.30, 2.75],
        [0.66, 0.87],
        LIGHT,
    );
    h.block([door - 0.75, door + 0.75], [0.36, 2.60], [0.64, 0.70], DARK);
    window(h, door, 1.50, 2.36, 0.55, 0.60, start);
    h.block([door + 0.56, door + 0.65], [0.96, 1.05], [0.55, 0.64], GOLD);
    window(h, 1.12, 1.04, 2.50, 0.47, 0.76, start);
    window(h, 5.80, 1.04, 2.50, 0.79, 0.76, start);
    for y in [0.55, 1.10] {
        h.block([4.70, 7.08], [y, y + 0.07], [0.18, 0.29], LIGHT);
    }
    for i in 0..6 {
        let x = 4.78 + i as f32 * 0.43;
        h.block([x - 0.04, x + 0.04], [0.56, 1.12], [0.20, 0.26], LIGHT);
    }
    for x in [0.36, 7.64] {
        let e = x + if x < 1. { -0.06 } else { 0.06 };
        for d in [2.50, 5.73] {
            h.block(
                [e - 0.05, e + 0.05],
                [1.03, 2.72],
                [d - 0.58, d + 0.58],
                LIGHT,
            );
            h.block(
                [e - 0.06, e + 0.06],
                [1.16, 2.60],
                [d - 0.44, d + 0.44],
                GLASS,
            );
        }
    }
}
fn window(h: &mut Structure<'_>, x: f32, b: f32, t: f32, r: f32, d: f32, start: usize) {
    h.block(
        [x - r - 0.10, x + r + 0.10],
        [b - 0.10, t + 0.10],
        [d - 0.035, d + 0.10],
        LIGHT,
    );
    let first = h.surface.positions.len();
    h.block([x - r, x + r], [b, t], [d - 0.07, d - 0.02], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block([x - 0.045, x + 0.045], [b, t], [d - 0.095, d - 0.055], DARK);
    h.block(
        [x - r, x + r],
        [(b + t) * 0.5 - 0.035, (b + t) * 0.5 + 0.035],
        [d - 0.095, d - 0.055],
        DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_lot_is_exact_and_geometry_bounded() {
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
        assert!(applies("MnRochester", [7, 17], s));
        assert!(!applies("MnRochester", [7, 7], s));
        assert!(!applies("MnRochester", [7, 17], Facade { door: 4, ..s }));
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
            assert!(out.positions.iter().all(|v| v[0] >= 0.
                && v[0] <= 8.
                && v[1] >= 0.
                && v[1] <= 6.
                && v[2] >= 0.
                && v[2] <= 8.));
        }
    }
}
