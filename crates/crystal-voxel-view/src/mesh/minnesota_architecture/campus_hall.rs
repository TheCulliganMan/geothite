//! Authentic Mankato geology campus, distinct from the gym that donated its
//! native source tiles. This owner is chosen only after the full original
//! 12x8 source facade and exact actual entrance have been matched.
use super::*;
#[path = "campus_hall_art.rs"]
mod art;
const BRICK: Paint = [0.36, 0.125, 0.085];
const MORTAR: Paint = [0.21, 0.068, 0.047];
const LIMESTONE: Paint = [0.66, 0.57, 0.43];
const SLATE: Paint = [0.055, 0.11, 0.17];
const GLASS: Paint = [0.048, 0.245, 0.32];
const SNOW: Paint = [0.87, 0.93, 0.97];

pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [32, 11]
        && s.style == Gym
        && s.width == 12
        && s.height == 8
        && s.door == 4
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

fn shell(h: &mut Structure<'_>, c: f32, snow: bool, start: usize) {
    h.block([0.18, 11.82], [0., 0.45], [0.67, 7.82], LIMESTONE);
    h.block([0.34, 11.66], [0.45, 4.15], [0.83, 7.65], BRICK);
    h.block([0.14, 11.86], [4.05, 4.18], [0.56, 7.87], LIMESTONE);
    // Brick courses show actual staggered joints on each visible wall.
    for row in 0..11 {
        let y = 0.52 + row as f32 * 0.30;
        h.block([0.32, 11.68], [y, y + 0.025], [0.79, 0.84], MORTAR);
        h.block([0.32, 11.68], [y, y + 0.025], [7.63, 7.69], MORTAR);
        for col in 0..12 {
            let x = 0.40 + col as f32 * 0.93 + if row % 2 == 0 { 0. } else { 0.465 };
            if x > 11.60 {
                continue;
            }
            h.block(
                [x - 0.015, x + 0.015],
                [y + 0.025, y + 0.30],
                [0.80, 0.835],
                MORTAR,
            );
            h.block(
                [x - 0.015, x + 0.015],
                [y + 0.025, y + 0.30],
                [7.65, 7.685],
                MORTAR,
            );
        }
        for x in [0.33, 11.67] {
            h.block([x - 0.025, x + 0.025], [y, y + 0.025], [0.83, 7.65], MORTAR);
        }
    }
    for (q, color) in art::roof(snow) {
        h.panel(q, color);
    }
    // Slate wings are closed brick gables with cut-stone coping. No open
    // void appears beneath the roof in a low orbit or a connected view.
    for x in [0.33, 11.67] {
        let mut q = [
            [x, 4.12, 0.64],
            [x, 5.87, 4.22],
            [x, 4.12, 7.83],
            [x, 4.12, 4.22],
        ];
        if x > 1. {
            q.reverse();
        }
        h.panel(q, BRICK);
        let off = if x < 1. { -0.025 } else { 0.025 };
        for row in 0..5 {
            let y = 4.28 + row as f32 * 0.30;
            let span = (5.87 - y) * 1.96;
            let mut band = [
                [x + off, y, 4.22 - span],
                [x + off, y + 0.028, 4.22 - span + 0.06],
                [x + off, y + 0.028, 4.22 + span - 0.06],
                [x + off, y, 4.22 + span],
            ];
            if x > 1. {
                band.reverse();
            }
            h.panel(band, MORTAR);
        }
    }
    // Exact west-half entrance and three tall arched teaching hall windows.
    for x in [1.48, 8.52, 10.50] {
        front_window(h, x, 1.00, 3.28, 0.72, start);
    }
    // Back wall looks equally finished in northbound gameplay and survey.
    for x in [1.48, 4.50, 7.50, 10.50] {
        rear_window(h, x, start);
    }
    for x in [0.43, 11.57] {
        for d in [2.46, 5.82] {
            h.block(
                [x - 0.12, x + 0.12],
                [1.03, 3.32],
                [d - 0.66, d + 0.66],
                LIMESTONE,
            );
            let lo = if x < 1. { x - 0.18 } else { x + 0.11 };
            let first = h.surface.positions.len();
            h.block([lo, lo + 0.07], [1.19, 3.14], [d - 0.49, d + 0.49], GLASS);
            let end = h.surface.positions.len();
            city_lights::mark_window(h.surface, first..end, start, false);
            h.block(
                [lo - 0.025, lo + 0.095],
                [1.9, 1.98],
                [d - 0.49, d + 0.49],
                SLATE,
            );
        }
    }
    // Central brick clock tower replaces the generic gym's black ridge
    // beam and crest. Stepped stone coping follows the 2D landmark.
    let tower_x = [c - 2.03, c + 2.03];
    h.block(tower_x, [0.45, 6.38], [0.22, 3.53], BRICK);
    for row in 0..19 {
        let y = 0.58 + row as f32 * 0.30;
        h.block(
            [tower_x[0] + 0.04, tower_x[1] - 0.04],
            [y, y + 0.027],
            [0.197, 0.225],
            MORTAR,
        );
        for i in 0..4 {
            let x = tower_x[0] + 0.32 + i as f32 * 0.94 + if row % 2 == 0 { 0. } else { 0.45 };
            if x < tower_x[1] - 0.05 {
                h.block([x - 0.014, x + 0.014], [y, y + 0.29], [0.197, 0.23], MORTAR);
            }
        }
    }
    for side in [-1., 1.] {
        let x = c + side * 1.77;
        h.block([x - 0.20, x + 0.20], [0.42, 5.43], [0.12, 0.40], LIMESTONE);
        h.block([x - 0.27, x + 0.27], [0.46, 0.68], [0.08, 0.44], STONE);
        h.block([x - 0.24, x + 0.24], [5.31, 5.48], [0.08, 0.44], STONE);
    }
    // Stepped parapet and cap courses; winter snow belongs only on top.
    for (half, y0, y1) in [(2.12, 6.28, 6.48), (1.62, 6.48, 6.77), (1.14, 6.77, 7.06)] {
        h.block([c - half, c + half], [y0, y1], [0.15, 3.61], BRICK);
        h.block(
            [c - half - 0.06, c + half + 0.06],
            [y1, y1 + 0.11],
            [0.09, 3.67],
            LIMESTONE,
        );
        if snow {
            // Only the exposed shoulders are capped where the next step
            // continues through the middle.
            let next = if half > 1.2 { half - 0.44 } else { 0. };
            h.block(
                [c - half - 0.035, c - next],
                [y1 + 0.11, y1 + 0.17],
                [0.11, 3.65],
                SNOW,
            );
            h.block(
                [c + next, c + half + 0.035],
                [y1 + 0.11, y1 + 0.17],
                [0.11, 3.65],
                SNOW,
            );
        }
    }
    // The clock is built from relief rings, twelve ticks and two hands.
    let dial = art::clock(c, 5.75, 0.17);
    for (i, (q, k)) in dial.into_iter().enumerate() {
        let first = h.surface.positions.len();
        h.panel(q, k);
        if i < 96 && i % 3 == 2 {
            let end = h.surface.positions.len();
            city_lights::mark_window(h.surface, first..end, start, false);
        }
    }
    // Same two native movement glyphs lead directly through the entrance.
    h.block([c - 1., c + 1.], [0., 2.85], [0.09, 0.19], SLATE);
    for u in [-0.5, 0.5] {
        let f = h.surface.positions.len();
        h.block(
            [c + u - 0.39, c + u + 0.39],
            [0.45, 2.57],
            [0.06, 0.10],
            GLASS,
        );
        let end = h.surface.positions.len();
        city_lights::mark_window(h.surface, f..end, start, false);
        h.block(
            [c + u * 0.43 - 0.028, c + u * 0.43 + 0.028],
            [0.82, 1.28],
            [0.035, 0.067],
            GOLD,
        );
    }
    h.block([c - 1.16, c + 1.16], [2.85, 3.05], [0.04, 0.40], LIMESTONE);
    h.block([c - 1.20, c + 1.20], [0.0, 0.14], [0.02, 0.67], STONE);
    if snow {
        h.block([c - 1.13, c + 1.13], [3.05, 3.10], [0.05, 0.38], SNOW);
    }
}

fn front_window(h: &mut Structure<'_>, x: f32, base: f32, top: f32, d: f32, start: usize) {
    let arch = top - 0.48;
    h.block(
        [x - 0.65, x + 0.65],
        [base - 0.09, arch],
        [d - 0.02, d + 0.13],
        LIMESTONE,
    );
    let first = h.surface.positions.len();
    h.block(
        [x - 0.46, x + 0.46],
        [base + 0.08, arch],
        [d - 0.06, d],
        GLASS,
    );
    for i in 0..10 {
        let a = i as f32 * std::f32::consts::PI / 10.;
        let b = (i + 1) as f32 * std::f32::consts::PI / 10.;
        let p = |r: f32, t: f32, depth: f32| [x + r * t.cos(), arch + r * t.sin(), depth];
        h.panel(
            [
                p(0.46, a, d - 0.065),
                p(0.46, b, d - 0.065),
                [x, arch, d - 0.065],
                [x, arch, d - 0.065],
            ],
            GLASS,
        );
    }
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    for i in 0..10 {
        let a = i as f32 * std::f32::consts::PI / 10.;
        let b = (i + 1) as f32 * std::f32::consts::PI / 10.;
        let p = |r: f32, t: f32| [x + r * t.cos(), arch + r * t.sin(), d - 0.086];
        h.panel(
            [p(0.67, a), p(0.67, b), p(0.47, b), p(0.47, a)],
            if i % 2 == 0 { LIMESTONE } else { STONE },
        );
    }
    h.block(
        [x - 0.045, x + 0.045],
        [base + 0.08, arch + 0.40],
        [d - 0.09, d - 0.055],
        SLATE,
    );
    h.block(
        [x - 0.46, x + 0.46],
        [base + 0.77, base + 0.83],
        [d - 0.09, d - 0.055],
        SLATE,
    );
    h.block(
        [x - 0.75, x + 0.75],
        [base - 0.10, base],
        [d - 0.13, d + 0.14],
        STONE,
    );
}

fn rear_window(h: &mut Structure<'_>, x: f32, start: usize) {
    h.block([x - 0.64, x + 0.64], [0.94, 3.34], [7.64, 7.78], LIMESTONE);
    let first = h.surface.positions.len();
    h.block([x - 0.46, x + 0.46], [1.10, 3.17], [7.77, 7.83], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block([x - 0.045, x + 0.045], [1.10, 3.17], [7.82, 7.87], SLATE);
    h.block([x - 0.46, x + 0.46], [1.88, 1.96], [7.82, 7.87], SLATE);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hall_address_cannot_replace_gym_or_modified_plot() {
        let s = Facade {
            left: 0,
            top: 0,
            width: 12,
            height: 8,
            roof_rows: 4,
            door: 4,
            double: false,
            west_sign: false,
            style: Gym,
        };
        assert!(applies("MnMankato", [32, 11], s));
        assert!(!applies("MnMankato", [10, 11], s));
        assert!(!applies("MnMankato", [32, 11], Facade { width: 8, ..s }));
        assert!(!applies("MnMankato", [32, 11], Facade { door: 8, ..s }));
        let grid = GridGeometry {
            width: 12,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let render = |snow| {
            let mut solid = SurfaceMeshData::default();
            let mut h = Structure {
                surface: &mut solid,
                grid: &grid,
                west: 0.,
                south: 8.,
            };
            shell(&mut h, 5., snow, 0);
            solid
        };
        let a = render(false);
        let b = render(true);
        assert!(b.positions.len() > a.positions.len());
        for p in a.positions.iter().chain(&b.positions) {
            assert!(
                p[0] >= 0. && p[0] <= 12. && p[2] >= 0. && p[2] <= 8. && p[1] >= 0. && p[1] < 7.5
            );
        }
    }
}
