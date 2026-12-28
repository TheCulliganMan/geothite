//! Native Mankato Pokecenter: cream and brass medical pavilion with
//! large enamel heart, red parapet crown, glazed double entrance and a
//! separate medical cross plaque. Exact original lot and door remain.
use super::*;
#[path = "mankato_clinic_art.rs"]
mod art;
const CREAM: Paint = [0.78, 0.66, 0.42];
const GOLD: Paint = [0.83, 0.49, 0.13];
const BRICK: Paint = [0.40, 0.13, 0.075];
const DARK: Paint = [0.095, 0.044, 0.041];
const GLASS: Paint = [0.044, 0.25, 0.29];
const SKY: Paint = [0.32, 0.66, 0.69];
const RED: Paint = [0.61, 0.066, 0.07];
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [21, 11]
        && s.style == Clinic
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
    h.block([0.12, 7.88], [0., 0.28], [0.16, 7.84], DARK);
    h.block([0.30, 7.70], [0.28, 3.38], [0.60, 7.45], CREAM);
    h.block([0.52, 7.48], [3.42, 4.95], [0.88, 7.15], BRICK);
    h.block([2.23, 5.77], [4.94, 5.94], [1.44, 6.69], RED);
    // Architectural cornices close the actual roof without obscuring three
    // upper windows. Each exposed horizontal ledger receives live snow.
    for (l, r, b, t, d, e, col) in [
        (0.17, 7.83, 3.20, 3.42, 0.25, 7.68, GOLD),
        (0.36, 7.64, 4.90, 5.16, 0.52, 7.48, CREAM),
        (2.08, 5.92, 5.92, 6.17, 1.31, 6.82, RED),
    ] {
        h.block([l, r], [b, b + 0.08], [d, e], DARK);
        h.block([l, r], [b + 0.08, t], [d, e], col);
        if snow {
            h.block(
                [l + 0.045, r - 0.045],
                [t, t + 0.08],
                [d + 0.05, e - 0.05],
                art::SNOW,
            );
        }
    }
    for x in [0.67, 7.33] {
        h.block([x - 0.25, x + 0.25], [0.30, 3.17], [0.33, 0.61], BRICK);
        h.block([x - 0.16, x + 0.16], [0.39, 3.05], [0.26, 0.35], GOLD);
        for y in [0.33, 3.03] {
            h.block([x - 0.30, x + 0.30], [y, y + 0.14], [0.20, 0.62], CREAM);
        }
    }
    for x in [1.08, 6.92] {
        h.block([x - 0.24, x + 0.24], [3.46, 4.80], [0.55, 0.93], CREAM);
        for i in 0..3 {
            let a = x - 0.17 + i as f32 * 0.16;
            h.block([a, a + 0.055], [3.53, 4.73], [0.47, 0.57], GOLD);
        }
    }
    for (l, r) in [(1.44, 2.23), (5.77, 6.56)] {
        window(h, l, r, 3.62, 4.74, 0.88, start);
        h.block([l - 0.20, r + 0.20], [4.80, 4.90], [0.45, 0.92], RED);
    }
    for x in [2.95, 4., 5.05] {
        window(h, x - 0.30, x + 0.30, 5.28, 5.79, 1.43, start);
    }
    // Medical heart sign is the central source emblem, on a raised circular
    // white and cyan plaque. The lower cross is a separate sign at right.
    h.block([2.60, 5.0], [3.36, 5.39], [0.37, 0.91], DARK);
    for (q, c) in art::heart(3.80, 4.43, 0.30) {
        h.panel(q, c);
    }
    // Exactly paired glazed door and low red/cream awning above it.
    h.block([door - 1.03, door + 1.03], [0.28, 2.68], [0.35, 0.61], DARK);
    h.block(
        [door - 0.86, door + 0.86],
        [0.37, 2.57],
        [0.30, 0.39],
        GLASS,
    );
    for x in [door - 0.42, door + 0.42] {
        window(h, x - 0.33, x + 0.33, 0.66, 2.41, 0.29, start);
        h.block([x - 0.30, x + 0.30], [0.83, 1.00], [0.17, 0.22], SKY);
    }
    h.block(
        [door - 0.045, door + 0.045],
        [0.38, 2.65],
        [0.18, 0.31],
        CREAM,
    );
    h.block([door - 1.20, door + 1.20], [2.66, 2.91], [0.22, 0.95], RED);
    h.block(
        [door - 1.14, door + 1.14],
        [2.68, 2.75],
        [0.14, 0.26],
        art::WHITE,
    );
    if snow {
        h.block(
            [door - 1.08, door + 1.08],
            [2.91, 2.99],
            [0.26, 0.93],
            art::SNOW,
        );
    }
    window(h, 0.98, 1.75, 0.73, 2.37, 0.60, start);
    window(h, 4.38, 6.83, 0.72, 2.37, 0.60, start);
    h.block([6.43, 7.43], [0.92, 2.04], [0.22, 0.69], DARK);
    h.block([6.52, 7.34], [1.02, 1.94], [0.15, 0.23], art::WHITE);
    h.block([6.82, 7.04], [1.16, 1.80], [0.08, 0.16], art::RED);
    h.block([6.64, 7.22], [1.37, 1.59], [0.07, 0.15], art::RED);
    for x in [1.36, 5.62] {
        h.block([x - 0.43, x + 0.43], [0.37, 0.53], [0.18, 0.65], BRICK);
        if snow {
            h.block([x - 0.40, x + 0.40], [0.53, 0.59], [0.18, 0.64], art::SNOW);
        } else {
            for i in 0..4 {
                let a = x - 0.28 + i as f32 * 0.18;
                h.block(
                    [a - 0.07, a + 0.07],
                    [0.53, 0.72],
                    [0.29, 0.48],
                    [0.09, 0.35, 0.18],
                );
            }
        }
    }
    for x in [0.30, 7.70] {
        let e = x + if x < 1. { -0.06 } else { 0.06 };
        for d in [2.15, 5.49] {
            h.block(
                [e - 0.05, e + 0.05],
                [0.92, 2.56],
                [d - 0.64, d + 0.64],
                GOLD,
            );
            h.block(
                [e - 0.06, e + 0.06],
                [1.04, 2.43],
                [d - 0.52, d + 0.52],
                GLASS,
            );
        }
    }
}
fn window(h: &mut Structure<'_>, l: f32, r: f32, b: f32, t: f32, d: f32, start: usize) {
    h.block(
        [l - 0.065, r + 0.065],
        [b - 0.07, t + 0.07],
        [d - 0.025, d + 0.08],
        GOLD,
    );
    let first = h.surface.positions.len();
    h.block([l, r], [b, t], [d - 0.065, d - 0.018], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block(
        [(l + r) * 0.5 - 0.03, (l + r) * 0.5 + 0.03],
        [b, t],
        [d - 0.09, d - 0.05],
        DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_clinic_and_geometry_stays_in_lot() {
        let s = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style: Clinic,
        };
        assert!(applies("MnMankato", [21, 11], s));
        assert!(!applies("MnMankato", [33, 21], s));
        assert!(!applies("MnWinona", [21, 11], s));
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
                && p[1] < 6.4
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(out.normals.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
