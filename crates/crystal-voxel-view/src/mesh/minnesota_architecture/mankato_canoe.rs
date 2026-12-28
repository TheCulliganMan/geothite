//! Mankato Boat House / Canoe Works. Exact runtime address and complete
//! native timber parcel; it is a cedar canoe workshop, not the generic
//! boathouse shared by the nearby River House.
use super::*;
#[path = "mankato_canoe_art.rs"]
mod art;
const CEDAR: Paint = [0.34, 0.17, 0.078];
const BEAM: Paint = [0.105, 0.043, 0.019];
const COPPER: Paint = [0.049, 0.26, 0.21];
const BRASS: Paint = [0.68, 0.37, 0.10];
const GLASS: Paint = [0.045, 0.245, 0.31];
const SNOW: Paint = [0.87, 0.93, 0.97];

pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [29, 31]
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
    h.block([0.21, 7.79], [0., 0.35], [0.68, 7.73], STONE);
    h.block([0.34, 7.66], [0.35, 3.8], [0.91, 7.58], CEDAR);
    h.block([0.18, 7.82], [3.71, 3.85], [0.49, 7.78], BEAM);
    // Clean fitted horizontal cedar lap joints on every genuine wall.
    for row in 0..10 {
        let y = 0.45 + row as f32 * 0.31;
        h.block([0.32, 7.68], [y, y + 0.036], [0.89, 0.92], BEAM);
        h.block([0.32, 7.68], [y, y + 0.036], [7.57, 7.61], BEAM);
        for x in [0.33, 7.67] {
            h.block([x - 0.018, x + 0.018], [y, y + 0.036], [0.91, 7.58], BEAM);
        }
    }
    for x in [0.39, 7.61] {
        h.block([x - 0.1, x + 0.1], [0.33, 3.82], [0.82, 0.99], BEAM);
        h.block([x - 0.1, x + 0.1], [0.33, 3.82], [7.49, 7.66], BEAM);
    }
    // Close timber front and rear gable with real recessed silhouette.
    for (d, rear) in [(0.92, false), (7.58, true)] {
        let mut q = [
            [0.34, 3.80, d],
            [7.66, 3.80, d],
            [4., 5.93, d],
            [4., 3.80, d],
        ];
        if rear {
            q.reverse();
        }
        h.panel(q, CEDAR);
        for row in 0..6 {
            let y = 3.92 + row as f32 * 0.31;
            let span = (5.93 - y) * 1.68;
            let depth = d + if rear { 0.025 } else { -0.025 };
            let mut p = [
                [4. - span, y, depth],
                [4. + span, y, depth],
                [4. + span - 0.05, y + 0.035, depth],
                [4. - span + 0.05, y + 0.035, depth],
            ];
            if rear {
                p.reverse();
            }
            h.panel(p, BEAM);
        }
    }
    for (q, k) in art::roof(snow) {
        h.panel(q, k);
    }
    h.block(
        [3.94, 4.06],
        [5.97, 6.04],
        [0.28, 7.82],
        if snow { SNOW } else { COPPER },
    );
    // Native actual entry stays at west-half door2; other window occupies
    // the remaining broad eastern working bay.
    h.block([door - 0.99, door + 0.99], [0., 2.72], [0.35, 0.89], BEAM);
    h.block(
        [door - 0.83, door + 0.83],
        [0.13, 2.56],
        [0.28, 0.37],
        CEDAR,
    );
    let first = h.surface.positions.len();
    h.block(
        [door - 0.54, door + 0.54],
        [1.47, 2.44],
        [0.25, 0.31],
        GLASS,
    );
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block([door - 0.04, door + 0.04], [1.47, 2.44], [0.21, 0.27], BEAM);
    h.block(
        [door + 0.50, door + 0.60],
        [0.80, 0.95],
        [0.21, 0.29],
        BRASS,
    );
    h.block([door - 1.12, door + 1.12], [0., 0.14], [0.12, 0.97], STONE);
    for (l, r, d0, d1) in [
        (0.55, 1.57, 0.76, 0.91),
        (4.57, 7.12, 0.76, 0.91),
        (1.0, 3.14, 7.59, 7.74),
        (4.73, 6.98, 7.59, 7.74),
    ] {
        h.block([l, r], [1.08, 3.07], [d0, d1], BEAM);
        let first = h.surface.positions.len();
        let glass_d = if d0 < 1. {
            [d0 - 0.055, d0]
        } else {
            [d1, d1 + 0.055]
        };
        h.block([l + 0.10, r - 0.10], [1.20, 2.94], glass_d, GLASS);
        let end = h.surface.positions.len();
        city_lights::mark_window(h.surface, first..end, start, false);
        for x in [(l + r) * 0.5] {
            h.block([x - 0.04, x + 0.04], [1.20, 2.94], glass_d, BEAM);
        }
        h.block(
            [l - 0.07, r + 0.07],
            [1.01, 1.13],
            [d0 - 0.035, d1 + 0.035],
            BRASS,
        );
    }
    for x in [0.34, 7.66] {
        for d in [2.6, 5.9] {
            h.block(
                [x - 0.13, x + 0.13],
                [1.05, 3.15],
                [d - 0.56, d + 0.56],
                BEAM,
            );
            let edge = if x < 1. { x - 0.15 } else { x + 0.15 };
            h.block(
                [edge - 0.03, edge + 0.03],
                [1.19, 2.99],
                [d - 0.42, d + 0.42],
                GLASS,
            );
            h.block(
                [edge - 0.055, edge + 0.055],
                [2.08, 2.13],
                [d - 0.42, d + 0.42],
                BEAM,
            );
        }
    }
    // Crossed paddles, hollow red canoe and two actual brackets are mounted
    // to the upper gable, never cutting across the player's doorway.
    for (q, k) in art::paddles() {
        h.panel(q, k);
    }
    for x in [2.48, 5.52] {
        h.block([x - 0.04, x + 0.04], [4.13, 4.85], [0.55, 0.91], BEAM);
        h.block([x - 0.14, x + 0.14], [4.09, 4.17], [0.55, 0.96], BRASS);
    }
    for (q, k) in art::canoe() {
        h.panel(q, k);
    }
    // Inset sill and porch cap receive snow without repainting side glass.
    if snow {
        h.block([door - 1.04, door + 1.04], [2.74, 2.80], [0.29, 0.90], SNOW);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canoe_works_cannot_replace_river_house_or_a_partial_plot() {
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
        assert!(applies("MnMankato", [29, 31], s));
        assert!(!applies("MnMankato", [41, 15], s));
        assert!(!applies("MnMankato", [29, 31], Facade { height: 6, ..s }));
        let grid = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for snow in [false, true] {
            let mut solid = SurfaceMeshData::default();
            let mut h = Structure {
                surface: &mut solid,
                grid: &grid,
                west: 0.,
                south: 8.,
            };
            shell(&mut h, 3., snow, 0);
            assert!(solid.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] < 6.3
                && p[2] >= 0.
                && p[2] <= 8.));
        }
    }
}
