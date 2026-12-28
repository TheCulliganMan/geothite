//! Mankato Weaver's house, with its exact plum roof and actual draped
//! balcony textile. The entire original 8x8 facade and entrance must have
//! been authenticated upstream before this identity-specific geometry.
use super::*;
#[path = "mankato_weaver_art.rs"]
mod art;
const WALL: Paint = [0.69, 0.57, 0.41];
const CEDAR: Paint = [0.42, 0.20, 0.075];
const BEAM: Paint = [0.11, 0.040, 0.024];
const PLUM: Paint = [0.13, 0.034, 0.13];
const GLASS: Paint = [0.042, 0.23, 0.30];
const SNOW: Paint = [0.87, 0.933, 0.97];

pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [9, 27]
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
    h.block([0.20, 7.80], [0., 0.42], [0.60, 7.61], STONE);
    h.block([0.34, 7.66], [0.42, 4.48], [0.91, 7.5], WALL);
    h.block([0.13, 7.87], [4.36, 4.55], [0.34, 7.66], BEAM);
    // Ivory siding against dark cedar returns, the two story bands remain
    // aligned on each side and the roof end gables are closed.
    for row in 0..12 {
        let y = 0.51 + row as f32 * 0.315;
        h.block([0.32, 7.68], [y, y + 0.023], [0.89, 0.93], CEDAR);
        h.block([0.32, 7.68], [y, y + 0.023], [7.49, 7.52], CEDAR);
        for x in [0.33, 7.67] {
            h.block([x - 0.018, x + 0.018], [y, y + 0.023], [0.91, 7.50], CEDAR);
        }
    }
    for x in [0.37, 7.63] {
        let mut q = [
            [x, 4.48, 0.57],
            [x, 6.03, 4.],
            [x, 4.48, 7.43],
            [x, 4.48, 4.],
        ];
        if x > 1. {
            q.reverse();
        }
        h.panel(q, WALL);
    }
    for (q, k) in art::roof(snow) {
        h.panel(q, k);
    }
    h.block(
        [0.12, 7.88],
        [6.04, 6.13],
        [3.94, 4.06],
        if snow { SNOW } else { PLUM },
    );
    let x = 1.50;
    h.block([x - 0.27, x + 0.27], [4.86, 6.15], [5.84, 6.42], CEDAR);
    for y in [5.02, 5.29, 5.56, 5.83, 6.09] {
        h.block([x - 0.28, x + 0.28], [y, y + 0.025], [5.83, 6.43], BEAM);
    }
    h.block([x - 0.35, x + 0.35], [6.12, 6.25], [5.73, 6.53], STONE);
    h.block([x - 0.20, x + 0.20], [6.25, 6.26], [5.94, 6.32], BEAM);
    if snow {
        for (a, b, d, e) in [
            (x - 0.33, x - 0.20, 5.75, 6.51),
            (x + 0.20, x + 0.33, 5.75, 6.51),
            (x - 0.20, x + 0.20, 5.75, 5.94),
            (x - 0.20, x + 0.20, 6.32, 6.51),
        ] {
            h.block([a, b], [6.25, 6.31], [d, e], SNOW);
        }
    }
    // Cedar upper balcony and rail from the original native front art.
    h.block([0.58, 7.42], [2.62, 2.82], [0.24, 1.05], BEAM);
    h.block([0.64, 7.36], [2.82, 2.92], [0.27, 1.01], CEDAR);
    for i in 0..12 {
        let x = 0.68 + i as f32 * 0.55;
        h.block([x, x + 0.026], [2.92, 2.934], [0.28, 0.99], BEAM);
    }
    for x in [0.70, 7.30] {
        h.block([x - 0.12, x + 0.12], [0.42, 2.72], [0.33, 0.55], CEDAR);
        h.block([x - 0.18, x + 0.18], [2.56, 2.73], [0.29, 0.61], BEAM);
    }
    for x in [0.70, 7.30] {
        h.block([x - 0.065, x + 0.065], [2.91, 3.99], [0.19, 0.34], CEDAR);
    }
    h.block([0.68, 7.32], [3.93, 4.04], [0.16, 0.34], CEDAR);
    h.block([0.68, 7.32], [3.04, 3.12], [0.19, 0.33], BEAM);
    for i in 0..12 {
        let x = 0.85 + i as f32 * 0.55;
        h.block([x - 0.035, x + 0.035], [3.12, 3.95], [0.22, 0.29], CEDAR);
    }
    // Textile hangs in front of rail with a shaped fold, the exact original
    // three-repeat pattern and independently modeled loose fringe.
    for (q, k) in art::cloth() {
        h.panel(q, k);
    }
    if snow {
        h.block([0.70, 3.50], [4.04, 4.08], [0.18, 0.32], SNOW);
        h.block([6.81, 7.30], [4.04, 4.08], [0.18, 0.32], SNOW);
    }
    // Original west-half threshold, clear below the balcony/cloth.
    h.block([door - 1., door + 1.], [0., 2.54], [0.47, 0.89], BEAM);
    h.block(
        [door - 0.82, door + 0.82],
        [0.13, 2.42],
        [0.39, 0.48],
        CEDAR,
    );
    window(
        h,
        [door - 0.55, door + 0.55],
        [1.24, 2.29],
        0.37,
        false,
        start,
    );
    h.block([door + 0.53, door + 0.65], [0.77, 0.94], [0.31, 0.40], GOLD);
    h.block([door - 1.1, door + 1.1], [0., 0.14], [0.17, 0.9], STONE);
    for (l, r) in [(0.59, 1.64), (4.57, 7.10)] {
        window(h, [l, r], [0.79, 2.39], 0.81, false, start);
    }
    for (l, r) in [(1.01, 3.20), (4.72, 6.95)] {
        window(h, [l, r], [3.15, 4.29], 0.81, false, start);
    }
    for (l, r) in [(0.82, 2.45), (3.18, 4.82), (5.48, 7.08)] {
        window(h, [l, r], [0.96, 2.30], 7.60, true, start);
        window(h, [l, r], [3.09, 4.23], 7.60, true, start);
    }
    for x in [0.34, 7.66] {
        let edge = x + if x < 1. { -0.12 } else { 0.12 };
        for d in [2.55, 5.89] {
            h.block(
                [x - 0.10, x + 0.10],
                [1.15, 2.36],
                [d - 0.48, d + 0.48],
                CEDAR,
            );
            h.block(
                [edge - 0.021, edge + 0.021],
                [1.28, 2.22],
                [d - 0.35, d + 0.35],
                GLASS,
            );
            h.block(
                [edge - 0.04, edge + 0.04],
                [1.72, 1.79],
                [d - 0.35, d + 0.35],
                BEAM,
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
        CEDAR,
    );
    let a = if rear {
        [d + 0.12, d + 0.15]
    } else {
        [d - 0.055, d - 0.02]
    };
    let first = h.surface.positions.len();
    h.block([l, r], [y, t], a, GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    let sash = if rear {
        [d + 0.14, d + 0.18]
    } else {
        [d - 0.08, d - 0.04]
    };
    h.block(
        [(l + r) * 0.5 - 0.035, (l + r) * 0.5 + 0.035],
        [y, t],
        sash,
        BEAM,
    );
    h.block(
        [l, r],
        [(t + y) * 0.5 - 0.03, (t + y) * 0.5 + 0.03],
        sash,
        BEAM,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_weaver_has_seasonal_native_bounds() {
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
        assert!(applies("MnMankato", [9, 27], s));
        assert!(!applies("MnMankato", [21, 27], s));
        assert!(!applies("MnMankato", [9, 27], Facade { door: 4, ..s }));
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
                && p[1] < 6.4));
        }
    }
}
