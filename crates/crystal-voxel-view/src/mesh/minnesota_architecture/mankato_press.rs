//! Mankato's real letterpress shop: exact complete native timber donor
//! footprint at the Press address, but brick commercial architecture and
//! a true recessed roof distinguish it from the generic MARKET asset.
use super::*;
#[path = "mankato_press_art.rs"]
mod art;
const BRICK: Paint = [0.34, 0.11, 0.083];
const MORTAR: Paint = [0.18, 0.048, 0.036];
const STONE_COPING: Paint = [0.67, 0.58, 0.45];
const COPPER: Paint = [0.052, 0.29, 0.24];
const FRAME: Paint = [0.035, 0.071, 0.10];
const BRASS: Paint = [0.78, 0.45, 0.12];
const GLASS: Paint = [0.045, 0.236, 0.31];
const SNOW: Paint = [0.87, 0.93, 0.97];

pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [21, 21]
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
    h.block([0.22, 7.78], [0., 0.45], [0.55, 7.65], STONE_COPING);
    h.block([0.31, 7.69], [0.45, 5.10], [0.73, 7.56], BRICK);
    h.block(
        [0.13, 7.87],
        [5.01, art::BACKING_TOP],
        [0.45, 7.79],
        STONE_COPING,
    );
    // Genuine staggered brick mortar courses on front and rear; horizontal
    // side joint lines meet the same physical unit heights at corners.
    for row in 0..14 {
        let y = 0.50 + row as f32 * 0.318;
        h.block([0.29, 7.71], [y, y + 0.025], [0.701, 0.74], MORTAR);
        h.block([0.29, 7.71], [y, y + 0.025], [7.54, 7.59], MORTAR);
        for i in 0..9 {
            let x = 0.40 + i as f32 * 0.83 + if row % 2 == 0 { 0. } else { 0.415 };
            if x > 7.61 {
                continue;
            }
            h.block(
                [x - 0.017, x + 0.017],
                [y, y + 0.318],
                [0.705, 0.74],
                MORTAR,
            );
            h.block(
                [x - 0.017, x + 0.017],
                [y, y + 0.318],
                [7.552, 7.59],
                MORTAR,
            );
        }
        for x in [0.30, 7.70] {
            h.block([x - 0.018, x + 0.018], [y, y + 0.025], [0.73, 7.56], MORTAR);
        }
    }
    // The print-shop's roof is concealed behind its original stepped stone
    // parapet, not a clone of the adjacent shop's dark-blue pitched roof.
    for (q, k) in art::deck(snow) {
        h.panel(q, k);
    }
    for (a, b, d, e) in [
        (0.18, 7.82, 0.50, 0.77),
        (0.18, 7.82, 7.40, 7.68),
        (0.18, 0.47, 0.77, 7.40),
        (7.53, 7.82, 0.77, 7.40),
    ] {
        h.block([a, b], [5.13, 5.48], [d, e], BRICK);
        h.block(
            [a - 0.05, b + 0.05],
            [5.48, 5.60],
            [d - 0.04, e + 0.04],
            STONE_COPING,
        );
        if snow {
            h.block(
                [a - 0.03, b + 0.03],
                [5.60, 5.66],
                [d - 0.025, e + 0.025],
                SNOW,
            );
        }
    }
    h.block([1.87, 6.13], [5.48, 5.90], [0.53, 0.91], BRICK);
    h.block([1.79, 6.21], [5.90, 6.03], [0.45, 0.94], STONE_COPING);
    if snow {
        h.block([1.82, 6.18], [6.03, 6.09], [0.47, 0.92], SNOW);
    }
    // Brick raised vertical pilasters rise into the upper stepped coping.
    for x in [0.42, 7.58] {
        for (y, a, b) in [(0.42, 0.61, 0.17), (3.58, 3.74, 0.18), (4.92, 5.12, 0.20)] {
            h.block([x - b, x + b], [y, a], [0.62, 0.82], STONE_COPING);
        }
        h.block([x - 0.11, x + 0.11], [0.58, 4.93], [0.67, 0.83], BRICK);
    }
    // Copper sign fascia with actual cut-out PRESS brass letters and finials.
    h.block([0.22, 7.78], [2.91, 3.79], [0.34, 0.76], FRAME);
    h.block([0.31, 7.69], [3.0, 3.70], [0.25, 0.35], COPPER);
    h.block([0.25, 7.75], [2.92, 3.01], [0.21, 0.37], BRASS);
    h.block([0.25, 7.75], [3.70, 3.79], [0.21, 0.37], BRASS);
    let q = 0.097;
    let qx = 0.126;
    let left = 4. - 29. * qx * 0.5;
    for (a, b, row) in art::letter_runs() {
        let y = 3.68 - (row + 1) as f32 * q;
        h.block(
            [left + a as f32 * qx, left + b as f32 * qx],
            [y, y + q * 0.88],
            [0.19, 0.26],
            BRASS,
        );
    }
    for x in [1.02, 6.98] {
        h.block([x - 0.095, x + 0.095], [3.20, 3.43], [0.19, 0.27], BRASS);
        h.block([x - 0.042, x + 0.042], [3.27, 3.36], [0.15, 0.20], CREAM);
    }
    // Same native west-half entry. Long shop glazing covers only blocked
    // wall bays, and the upper print-room windows look over the street.
    h.block([door - 1.0, door + 1.0], [0., 2.78], [0.39, 0.72], FRAME);
    h.block(
        [door - 0.82, door + 0.82],
        [0.12, 2.63],
        [0.33, 0.41],
        BRICK,
    );
    window(
        h,
        [door - 0.63, door + 0.63],
        [1.40, 2.49],
        0.30,
        false,
        start,
    );
    h.block(
        [door + 0.55, door + 0.65],
        [0.84, 1.06],
        [0.24, 0.35],
        BRASS,
    );
    h.block(
        [door - 1.12, door + 1.12],
        [0., 0.14],
        [0.17, 0.78],
        STONE_COPING,
    );
    for (l, r, y, h_) in [
        (0.63, 1.65, 0.80, 2.64),
        (4.37, 7.1, 0.80, 2.64),
        (1.1, 3.2, 4.04, 4.82),
        (4.73, 6.88, 4.04, 4.82),
    ] {
        window(h, [l, r], [y, h_], 0.57, false, start);
    }
    for (l, r) in [(0.80, 2.47), (3.18, 4.83), (5.49, 7.18)] {
        window(h, [l, r], [1.20, 3.25], 7.70, true, start);
        window(h, [l, r], [3.68, 4.74], 7.70, true, start);
    }
    for x in [0.31, 7.69] {
        for d in [2.09, 4.60, 6.46] {
            h.block(
                [x - 0.11, x + 0.11],
                [1.44, 3.76],
                [d - 0.43, d + 0.43],
                STONE_COPING,
            );
            let edge = x + if x < 1. { -0.13 } else { 0.13 };
            h.block(
                [edge - 0.018, edge + 0.018],
                [1.58, 3.59],
                [d - 0.31, d + 0.31],
                GLASS,
            );
            h.block(
                [edge - 0.035, edge + 0.035],
                [2.60, 2.66],
                [d - 0.31, d + 0.31],
                FRAME,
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
    let frame = [d - 0.025, d + 0.10];
    h.block(
        [l - 0.10, r + 0.10],
        [y - 0.10, t + 0.10],
        frame,
        STONE_COPING,
    );
    let front = if rear {
        [d + 0.10, d + 0.13]
    } else {
        [d - 0.055, d - 0.020]
    };
    let first = h.surface.positions.len();
    h.block([l, r], [y, t], front, GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    let sash = if rear {
        [d + 0.12, d + 0.16]
    } else {
        [d - 0.08, d - 0.04]
    };
    h.block(
        [(l + r) * 0.5 - 0.038, (l + r) * 0.5 + 0.038],
        [y, t],
        sash,
        FRAME,
    );
    h.block(
        [l, r],
        [(y + t) * 0.5 - 0.03, (y + t) * 0.5 + 0.03],
        sash,
        FRAME,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_exact_press_is_rebuilt() {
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
        assert!(applies("MnMankato", [21, 21], s));
        assert!(!applies("MnMankato", [29, 21], s));
        assert!(!applies("MnMankato", [21, 21], Facade { width: 12, ..s }));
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
