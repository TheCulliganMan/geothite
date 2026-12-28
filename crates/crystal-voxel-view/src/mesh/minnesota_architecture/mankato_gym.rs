//! Native Mankato Gym: low three-level bronze Art Deco arena, actual
//! championship trophy medallion and double doors, not a generic vault
//! topped with a toy crane. Preserve its original exact native lot.
use super::*;
#[path = "mankato_gym_art.rs"]
mod art;
const BRICK: Paint = [0.37, 0.12, 0.058];
const CORAL: Paint = [0.51, 0.23, 0.11];
const GOLD: Paint = [0.83, 0.46, 0.11];
const IVORY: Paint = [0.88, 0.68, 0.35];
const DARK: Paint = [0.08, 0.038, 0.033];
const GLASS: Paint = [0.041, 0.22, 0.29];
const BLUE: Paint = [0.075, 0.25, 0.46];
const STONE: Paint = [0.51, 0.43, 0.36];
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMankato"
        && door == [10, 11]
        && s.style == Gym
        && s.width == 12
        && s.height == 8
        && s.door == 4
        && s.roof_rows == 4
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
    h.block([0.08, 11.92], [0., 0.30], [0.13, 7.87], STONE);
    h.block([0.31, 11.69], [0.30, 3.60], [0.57, 7.44], BRICK);
    h.block([1.51, 10.49], [3.80, 4.70], [0.92, 7.13], BRICK);
    h.block([3.03, 8.97], [4.86, 5.91], [1.70, 6.43], BRICK);
    for step @ [l, r, b, t, a, e] in art::roof_steps() {
        // Restrained contrast: the trophy retains gold, while the actual
        // wide roof plates are patinated bronze-red. The tiny cream fascia
        // line follows the source's warm masonry/Art-Deco trim.
        h.block([l, r], [b, b + 0.065], [a, e], DARK);
        h.block([l, r], [b + 0.065, t - 0.07], [a, e], art::COPPER_EDGE);
        h.block(
            [l - 0.012, r + 0.012],
            [b + 0.075, b + 0.113],
            [a - 0.012, e + 0.012],
            IVORY,
        );
        h.block(
            [l + 0.04, r - 0.04],
            [t - 0.07, t],
            [a + 0.04, e - 0.04],
            art::COPPER_CAP,
        );
        if !snow {
            for (q, k) in art::copper_panels(step) {
                h.panel(q, k);
            }
        }
    }
    // True exposed terrace surfaces, not snow on vertical trim.
    if snow {
        for [l, r, b, t, a, e] in art::roof_steps() {
            h.block(
                [l + 0.05, r - 0.05],
                [t, t + 0.085],
                [a + 0.05, e - 0.05],
                art::SNOW,
            );
            // Base of the overlying tier intersects the surface; snow remains
            // visible only on the real exposed ledges, not inside windows.
            let _ = b;
        }
    }
    // Lower masonry joints and high bronze eave across source front.
    for i in 0..9 {
        let y = 0.42 + i as f32 * 0.32;
        h.block([0.30, 11.70], [y, y + 0.026], [0.55, 0.59], DARK);
        h.block([0.30, 11.70], [y, y + 0.026], [7.42, 7.46], DARK);
    }
    for x in [0.78, 11.22] {
        h.block([x - 0.41, x + 0.41], [0.33, 3.39], [0.30, 0.59], CORAL);
        for i in 0..4 {
            let l = x - 0.30 + i as f32 * 0.18;
            h.block([l, l + 0.06], [0.52, 3.19], [0.22, 0.32], GOLD);
        }
        for y in [0.33, 3.22] {
            h.block([x - 0.49, x + 0.49], [y, y + 0.14], [0.18, 0.64], IVORY);
        }
        // The original paired small lanterns sit inset in the pillars.
        h.block([x - 0.15, x + 0.15], [1.98, 2.41], [0.145, 0.23], DARK);
        h.block(
            [x - 0.09, x + 0.09],
            [2.07, 2.32],
            [0.10, 0.16],
            [0.96, 0.68, 0.25],
        );
    }
    // Ground glazing divided by actual brass frames. Door remains centered
    // over the native paired source threshold; no plaza geometry outside lot.
    for (l, r) in [(1.40, 3.84), (6.20, 8.35), (8.55, 10.58)] {
        window(h, l, r, 0.86, 2.72, 0.58, start);
    }
    h.block([door - 1.07, door + 1.07], [0.34, 2.90], [0.41, 0.66], GOLD);
    h.block([door - 0.90, door + 0.90], [0.39, 2.72], [0.32, 0.45], BLUE);
    for x in [door - 0.48, door + 0.48] {
        window(h, x - 0.33, x + 0.33, 1.42, 2.53, 0.29, start);
        h.block([x - 0.30, x + 0.30], [0.55, 1.35], [0.22, 0.32], BLUE);
        h.block([x - 0.21, x + 0.21], [0.66, 1.22], [0.19, 0.24], GOLD);
    }
    h.block(
        [door - 0.04, door + 0.04],
        [0.42, 2.67],
        [0.24, 0.34],
        IVORY,
    );
    h.block(
        [door - 1.22, door + 1.22],
        [2.91, 3.06],
        [0.27, 0.67],
        IVORY,
    );
    // Narrow side returns echo the authentic upper glazing, not billboard art.
    for x in [0.31, 11.69] {
        let e = x + if x < 1. { -0.06 } else { 0.06 };
        for d in [2.30, 4.19, 6.20] {
            h.block(
                [e - 0.045, e + 0.045],
                [1.18, 2.85],
                [d - 0.66, d + 0.66],
                GOLD,
            );
            h.block(
                [e - 0.06, e + 0.06],
                [1.30, 2.73],
                [d - 0.54, d + 0.54],
                GLASS,
            );
        }
    }
    // Three actual upper glazed levels separated by stepped gold chevrons.
    for i in 0..9 {
        let x = 1.52 + i as f32 * 1.11;
        if (4.7..=7.3).contains(&x) {
            continue;
        }
        window(h, x - 0.33, x + 0.33, 3.99, 4.61, 0.91, start);
    }
    for i in 0..6 {
        let x = 3.48 + i as f32 * 1.01;
        window(h, x - 0.31, x + 0.31, 5.09, 5.78, 1.69, start);
    }
    for i in 0..3 {
        let x = 1.77 + i as f32 * 0.74;
        for (l, r) in [(x, x + 2.08), (12. - x - 2.08, 12. - x)] {
            let y = 4.70 - i as f32 * 0.27;
            h.block([l, r], [y, y + 0.105], [0.25, 0.94], IVORY);
            h.block([l + 0.02, r - 0.02], [y - 0.06, y], [0.30, 0.94], GOLD);
        }
    }
    // Gold medal sits proud of the front; raised true trophy rather than
    // the unrelated roof-mounted toy ore crane.
    h.block([4.88, 7.12], [3.80, 5.46], [0.30, 0.96], DARK);
    for (q, c) in art::trophy(6., 4.65, 0.26) {
        h.panel(q, c);
    }
    for (l, r) in [(1.31, 4.55), (7.45, 10.69)] {
        h.block([l, r], [3.13, 3.26], [0.27, 0.63], GOLD);
        if snow {
            h.block([l, r], [3.26, 3.31], [0.27, 0.41], art::SNOW);
        }
    }
}
fn window(h: &mut Structure<'_>, l: f32, r: f32, b: f32, t: f32, d: f32, start: usize) {
    h.block(
        [l - 0.07, r + 0.07],
        [b - 0.07, t + 0.07],
        [d - 0.025, d + 0.08],
        GOLD,
    );
    let first = h.surface.positions.len();
    h.block([l, r], [b, t], [d - 0.07, d - 0.02], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block(
        [(l + r) * 0.5 - 0.035, (l + r) * 0.5 + 0.035],
        [b, t],
        [d - 0.09, d - 0.05],
        DARK,
    );
    h.block(
        [l, r],
        [(b + t) * 0.5 - 0.025, (b + t) * 0.5 + 0.025],
        [d - 0.09, d - 0.05],
        DARK,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_original_arena_and_all_parts_inside_lot() {
        let s = Facade {
            left: 0,
            top: 0,
            width: 12,
            height: 8,
            door: 4,
            roof_rows: 4,
            double: false,
            west_sign: false,
            style: Gym,
        };
        assert!(applies("MnMankato", [10, 11], s));
        assert!(!applies("MnMankato", [32, 11], s));
        assert!(!applies("MnMankato", [10, 11], Facade { width: 8, ..s }));
        let g = GridGeometry {
            width: 12,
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
            shell(&mut h, 5., snow, 0);
            assert!(out.positions.iter().all(|v| v[0] >= 0.
                && v[0] <= 12.
                && v[1] >= 0.
                && v[1] < 6.4
                && v[2] >= 0.
                && v[2] <= 8.));
            assert!(out.normals.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
