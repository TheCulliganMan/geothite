//! Mankato Seed House. Its attached nursery is an actual source-specific
//! building identity, distinct from the larger Prairie Lab conservatory.
use super::*;
#[path = "mankato_seed_art.rs"]
mod art;
const WALL: Paint = [0.68, 0.57, 0.39];
const CEDAR: Paint = [0.35, 0.18, 0.079];
const BEAM: Paint = [0.095, 0.043, 0.024];
const GLASS: Paint = [0.039, 0.25, 0.29];
const CLAY: Paint = [0.49, 0.166, 0.069];
const LEAF: Paint = [0.19, 0.48, 0.075];

pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [21, 27]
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
    h.block([0.21, 7.79], [0., 0.42], [0.62, 7.60], STONE);
    h.block([0.33, 4.69], [0.42, 3.70], [0.89, 7.51], WALL);
    h.block([0.14, 4.77], [3.61, 3.76], [0.37, 7.81], BEAM);
    for row in 0..10 {
        let y = 0.49 + row as f32 * 0.31;
        h.block([0.31, 4.71], [y, y + 0.023], [0.87, 0.91], CEDAR);
        h.block([0.31, 4.71], [y, y + 0.023], [7.49, 7.53], CEDAR);
        h.block([0.31, 0.35], [y, y + 0.023], [0.89, 7.51], CEDAR);
    }
    // Front and rear pine gables are closed real timber surfaces.
    for (d, rear) in [(0.89, false), (7.51, true)] {
        let mut q = [
            [0.33, 3.69, d],
            [4.69, 3.69, d],
            [2.44, 5.61, d],
            [2.44, 3.69, d],
        ];
        if rear {
            q.reverse();
        }
        h.panel(q, WALL);
        let off = if rear { 0.028 } else { -0.028 };
        for row in 0..5 {
            let y = 3.86 + row as f32 * 0.32;
            let span = (5.61 - y) * 1.19;
            let mut q = [
                [2.44 - span, y, d + off],
                [2.44 + span, y, d + off],
                [2.44 + span - 0.04, y + 0.03, d + off],
                [2.44 - span + 0.04, y + 0.03, d + off],
            ];
            if rear {
                q.reverse();
            }
            h.panel(q, BEAM);
        }
    }
    for (q, k) in art::main_roof(snow) {
        h.panel(q, k);
    }
    h.block(
        [2.38, 2.50],
        [5.64, 5.72],
        [0.36, 7.79],
        if snow { art::SNOW } else { art::GREEN },
    );
    // Original west-half entry remains exactly aligned relative to the
    // greenhouse annex; no nursery fixture projects beyond native walls.
    h.block([door - 1., door + 1.], [0., 2.72], [0.49, 0.89], BEAM);
    h.block(
        [door - 0.82, door + 0.82],
        [0.13, 2.56],
        [0.42, 0.51],
        CEDAR,
    );
    glazing(
        h,
        [door - 0.58, door + 0.58],
        [1.38, 2.41],
        0.39,
        false,
        start,
    );
    h.block([door + 0.55, door + 0.65], [0.84, 1.01], [0.35, 0.42], GOLD);
    h.block([door - 1.11, door + 1.11], [0., 0.15], [0.22, 0.91], STONE);
    glazing(h, [0.61, 1.62], [0.93, 2.66], 0.79, false, start);
    for (l, r) in [(0.67, 2.07), (2.72, 4.30)] {
        glazing(h, [l, r], [1.14, 3.03], 7.60, true, start);
    }
    // Structural nursery lean-to has its own slope, low sill and pane bays.
    h.block([4.50, 7.69], [0.42, 0.75], [0.91, 7.45], CEDAR);
    h.block([4.52, 7.63], [0.75, 3.12], [0.91, 7.43], GLASS);
    // Front and rear framed glass bays. The actual native artwork uses a
    // distinct low glass house and two terra-cotta seedling displays.
    for (z, rear) in [(0.82, false), (7.43, true)] {
        for i in 0..4 {
            let a = 4.51 + i as f32 * 0.79;
            let b = a + 0.79;
            let y0 = 4.61 - (a - 4.43) * 0.45;
            let y1 = 4.61 - (b - 4.43) * 0.45;
            let mut q = [[a, 3.12, z], [b, 3.12, z], [b, y1, z], [a, y0, z]];
            if rear {
                q.reverse();
            }
            h.panel(q, GLASS);
            let first = h.surface.positions.len();
            h.block(
                [a + 0.07, b - 0.08],
                [1.04, 2.93],
                [z - 0.035, z + 0.035],
                GLASS,
            );
            let end = h.surface.positions.len();
            city_lights::mark_window(h.surface, first..end, start, false);
            h.block(
                [a - 0.03, a + 0.04],
                [0.76, y0],
                [z - 0.06, z + 0.07],
                art::COPPER,
            );
            h.block([a, b], [2.05, 2.13], [z - 0.06, z + 0.07], art::COPPER);
        }
        h.block(
            [7.63, 7.71],
            [0.75, 3.14],
            [z - 0.06, z + 0.07],
            art::COPPER,
        );
    }
    for i in 0..8 {
        let d = 0.86 + i as f32 * 0.91;
        h.block(
            [7.61, 7.70],
            [0.75, 3.13],
            [d - 0.034, d + 0.034],
            art::COPPER,
        );
    }
    h.block([7.60, 7.71], [1.91, 2.00], [0.80, 7.48], art::COPPER);
    h.block([4.45, 7.75], [0.75, 0.84], [0.78, 7.55], BEAM);
    // A real cedar abutment supports the high glazing edge above the
    // main house eave; both roof systems meet through copper flashing.
    h.block([4.39, 4.55], [3.69, 4.58], [0.61, 7.25], CEDAR);
    h.block([4.35, 4.58], [4.57, 4.66], [0.53, 7.25], art::COPPER);
    if snow {
        h.block([4.37, 4.56], [4.66, 4.71], [0.56, 7.22], art::SNOW);
    }
    for (q, k) in art::annex_roof(snow) {
        h.panel(q, k);
    }
    // Terracotta nursery trays and stylized sprout sculptures reproduce the
    // exact two native pot displays, raised above original blocked facade.
    for x in [5.24, 6.65] {
        h.block([x - 0.42, x + 0.42], [0.43, 0.62], [0.26, 0.82], CLAY);
        h.block([x - 0.33, x + 0.33], [0.62, 0.69], [0.29, 0.79], BEAM);
        h.block([x - 0.055, x + 0.055], [0.69, 1.24], [0.48, 0.57], LEAF);
        for side in [-1., 1.] {
            let out = x + side * 0.32;
            let lo = x + side * 0.05;
            let mut q = [
                [lo, 0.92, 0.52],
                [out, 1.07, 0.44],
                [out, 1.22, 0.52],
                [lo, 1.07, 0.56],
            ];
            if side < 0. {
                q.reverse();
            }
            h.panel(q, LEAF);
        }
        // Sprout plaque physically attached to the mullion of each bay.
        h.block([x - 0.27, x + 0.27], [1.82, 2.28], [0.71, 0.83], WALL);
        h.block([x - 0.035, x + 0.035], [1.88, 2.21], [0.65, 0.72], LEAF);
        for side in [-1., 1.] {
            let a = x + side * 0.055;
            let b = x + side * 0.17;
            h.block([a.min(b), a.max(b)], [2.08, 2.18], [0.66, 0.73], LEAF);
        }
    }
    if snow {
        h.block([4.55, 7.62], [3.17, 3.21], [0.78, 0.94], art::SNOW);
    }
}
fn glazing(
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
        BEAM,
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
        [d - 0.085, d - 0.04]
    };
    h.block(
        [(l + r) * 0.5 - 0.038, (l + r) * 0.5 + 0.038],
        [y, t],
        sash,
        BEAM,
    );
    h.block(
        [l, r],
        [(y + t) * 0.5 - 0.03, (y + t) * 0.5 + 0.03],
        sash,
        BEAM,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_seed_house_does_not_replace_prairie_lab_or_weaver() {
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
        assert!(applies("MnMankato", [21, 27], s));
        assert!(!applies("MnMankato", [15, 27], s));
        assert!(!applies("MnMankato", [9, 27], s));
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
                && p[1] < 5.9));
        }
    }
}
