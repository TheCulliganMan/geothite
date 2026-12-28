//! Rochester's three effective neighborhood homes are not the stock modern
//! house drawing. Admit the original materialized banks at their actual
//! local warp thresholds, and retain distinct source architecture.
use super::*;
#[path = "rochester_neighbors_art.rs"]
mod art;
use art::Kind;
const BRICK: Paint = [0.43, 0.21, 0.11];
const CREAM: Paint = [0.74, 0.61, 0.40];
const DARK: Paint = [0.09, 0.049, 0.039];
const GLASS: Paint = [0.045, 0.21, 0.29];
const STONE: Paint = [0.61, 0.53, 0.45];
pub(super) fn locate(
    cells: &[&VisualTile],
    g: &GridGeometry,
    t: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    if owner != "MnRochester"
        || t.source.tileset_id.as_ref() != art::BANK
        || t.source.metatile_id != 8
    {
        return None;
    }
    let left = t.column as usize;
    let top = t.row as usize;
    if left + 8 > g.width || top + 8 > g.height {
        return None;
    }
    for y in 0..8 {
        for x in 0..8 {
            let s = &cells[(top + y) * g.width + left + x].source;
            let (b, g) = art::source(x, y);
            if s.tileset_id.as_ref() != art::BANK
                || s.metatile_id != b
                || s.tile_index != g
                || s.subtile_column as usize != x % 4
                || s.subtile_row as usize != y % 4
            {
                return None;
            }
        }
    }
    Some(Facade {
        left,
        top,
        width: 8,
        height: 8,
        roof_rows: 4,
        door: 2,
        double: false,
        west_sign: false,
        style: Timber,
    })
}
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnRochester"
        && art::kind(door).is_some()
        && s.style == Timber
        && s.width == 8
        && s.height == 8
        && s.roof_rows == 4
        && s.door == 2
        && !s.double
        && !s.west_sign
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    s: Facade,
    paintings: &mut northstar::Paintings,
    door: [i32; 2],
    snow: bool,
) {
    let Some(k) = art::kind(door) else {
        return;
    };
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
    shell(&mut h, k, s.door as f32 + 1., snow, start);
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        g,
        [s.left, s.top, s.width, s.height],
        "northstar/street-front",
    );
}
fn shell(h: &mut Structure<'_>, k: Kind, door: f32, snow: bool, start: usize) {
    let siding = if k == Kind::Camera {
        BRICK
    } else if k == Kind::Tea {
        [0.43, 0.27, 0.15]
    } else {
        [0.64, 0.48, 0.31]
    };
    h.block([0.22, 7.78], [0., 0.33], [0.20, 7.80], STONE);
    h.block([0.35, 7.65], [0.33, 3.47], [0.69, 7.41], siding);
    for j in 0..10 {
        let y = 0.42 + j as f32 * 0.29;
        h.block([0.34, 7.66], [y, y + 0.024], [0.67, 0.70], DARK);
        h.block([0.34, 7.66], [y, y + 0.024], [7.40, 7.44], DARK);
        for x in [0.35, 7.65] {
            h.block([x - 0.016, x + 0.016], [y, y + 0.024], [0.71, 7.40], DARK);
        }
    }
    let peak = match k {
        Kind::Camera => 3.9,
        Kind::Tea => 4.,
        Kind::Bike => 3.15,
    };
    for x in [0.35, 7.65] {
        let mut q = [
            [x, 3.47, 0.4],
            [x, art::y(k, peak), peak],
            [x, 3.47, 7.6],
            [x, 3.47, peak],
        ];
        if x > 1. {
            q.reverse();
        }
        h.panel(q, siding);
    }
    for (q, c) in art::roof(k, snow) {
        h.panel(q, c);
    }
    h.block([0.12, 7.88], [3.29, 3.46], [0.11, 0.72], DARK);
    for x in [0.50, 4.43, 7.50] {
        h.block([x - 0.09, x + 0.09], [0.33, 3.29], [0.33, 0.57], CREAM);
    }
    h.block(
        [door - 0.90, door + 0.90],
        [0.33, 2.78],
        [0.51, 0.74],
        CREAM,
    );
    h.block(
        [door - 0.76, door + 0.76],
        [0.39, 2.64],
        [0.46, 0.57],
        [0.065, 0.26, 0.23],
    );
    window(h, door, 1.49, 2.39, 0.55, 0.43, start);
    h.block([door + 0.54, door + 0.64], [0.91, 1.02], [0.39, 0.47], GOLD);
    window(h, 1.07, 0.98, 2.52, 0.49, 0.67, start);
    window(h, 5.91, 0.98, 2.52, 0.86, 0.67, start);
    for x in [0.35, 7.65] {
        let e = x + if x < 1. { -0.06 } else { 0.06 };
        for d in [2.25, 5.50] {
            h.block(
                [e - 0.05, e + 0.05],
                [1.05, 2.75],
                [d - 0.57, d + 0.57],
                CREAM,
            );
            h.block(
                [e - 0.06, e + 0.06],
                [1.19, 2.61],
                [d - 0.43, d + 0.43],
                GLASS,
            );
        }
    }
    match k {
        Kind::Camera => {
            // Tall center-front brick gable and broad blue casement matching the
            // native photographer's 2D house, with actual perpendicular roof.
            let c = 4.;
            h.block([2.45, 5.55], [3.50, 4.45], [0.63, 2.66], BRICK);
            h.panel(
                [
                    [2.45, 4.45, 0.60],
                    [5.55, 4.45, 0.60],
                    [4., 5.65, 0.60],
                    [4., 4.45, 0.60],
                ],
                BRICK,
            );
            for (l, r) in [(2.34, c), (c, 5.66)] {
                let y = |x: f32| 5.68 - (x - c).abs() * 0.74;
                h.panel(
                    [
                        [l, y(l), 0.53],
                        [r, y(r), 0.53],
                        [r, y(r), 2.73],
                        [l, y(l), 2.73],
                    ],
                    art::colour(k),
                );
                if snow {
                    h.panel(
                        [
                            [l, y(l) + 0.075, 0.65],
                            [r, y(r) + 0.075, 0.65],
                            [r, y(r) + 0.075, 2.64],
                            [l, y(l) + 0.075, 2.64],
                        ],
                        art::SNOW,
                    );
                }
            }
            window(h, 4., 3.72, 4.66, 0.92, 0.58, start);
        }
        Kind::Tea => {
            // Tea house has a low navy roof with a broad raised, glazed shed.
            h.block([1.54, 5.33], [3.80, 4.86], [0.78, 2.78], siding);
            for x in [2.15, 3.43, 4.71] {
                window(h, x, 4.03, 4.68, 0.48, 0.75, start);
            }
            for x in [1.45, 5.42] {
                let mut q = [
                    [x, 3.87, 0.72],
                    [x, 4.87, 0.72],
                    [x, 5.06, 2.82],
                    [x, 4.10, 2.82],
                ];
                if x > 3. {
                    q.reverse();
                }
                h.panel(q, siding);
            }
            h.panel(
                [
                    [1.42, 4.86, 0.69],
                    [5.45, 4.86, 0.69],
                    [5.45, 5.10, 2.88],
                    [1.42, 5.10, 2.88],
                ],
                art::colour(k),
            );
            if snow {
                h.panel(
                    [
                        [1.52, 4.96, 0.84],
                        [5.35, 4.96, 0.84],
                        [5.35, 5.18, 2.81],
                        [1.52, 5.18, 2.81],
                    ],
                    art::SNOW,
                );
            }
        }
        Kind::Bike => {
            // Clay asymmetrical roof, tall single front dormer, and actual
            // two-wheel bicycle leaning on the porch, never in the road.
            h.block([0.93, 2.96], [3.55, 4.69], [0.70, 2.55], siding);
            h.panel(
                [
                    [0.81, 4.69, 0.67],
                    [3.07, 4.69, 0.67],
                    [1.95, 5.56, 0.67],
                    [1.95, 4.69, 0.67],
                ],
                siding,
            );
            for (l, r, ly, ry) in [(0.81, 1.95, 4.69, 5.56), (1.95, 3.07, 5.56, 4.69)] {
                h.panel(
                    [[l, ly, 0.60], [r, ry, 0.60], [r, ry, 2.61], [l, ly, 2.61]],
                    art::colour(k),
                );
                if snow {
                    h.panel(
                        [
                            [l, ly + 0.075, 0.75],
                            [r, ry + 0.075, 0.75],
                            [r, ry + 0.075, 2.52],
                            [l, ly + 0.075, 2.52],
                        ],
                        art::SNOW,
                    );
                }
            }
            window(h, 1.95, 3.84, 4.66, 0.49, 0.65, start);
            for x in [5.30, 6.50] {
                for q in art::wheel(x, 0.85, 0.46, 0.21) {
                    h.panel(q, DARK);
                }
                for i in 0..8 {
                    let a = std::f32::consts::TAU * i as f32 / 8.;
                    line(
                        h,
                        [x, 0.85],
                        [x + 0.39 * a.cos(), 0.85 + 0.39 * a.sin()],
                        0.20,
                        0.018,
                        STONE,
                    );
                }
            }
            for (a, b) in [
                ([5.30, 0.85], [5.75, 1.43]),
                ([5.75, 1.43], [6.08, 0.84]),
                ([6.08, 0.84], [5.30, 0.85]),
                ([6.08, 0.84], [6.36, 1.39]),
                ([6.36, 1.39], [5.75, 1.43]),
                ([6.36, 1.39], [6.50, 0.85]),
            ] {
                line(h, a, b, 0.16, 0.043, [0.38, 0.18, 0.08]);
            }
            line(h, [6.36, 1.39], [6.24, 1.67], 0.16, 0.04, STONE);
            h.block([5.58, 5.92], [1.44, 1.51], [0.13, 0.20], DARK);
            h.block([6.13, 6.45], [1.67, 1.72], [0.13, 0.20], DARK);
        }
    }
    h.block([6.62, 7.13], [3.95, 5.05], [5.64, 6.27], BRICK);
    h.block([6.54, 7.21], [5.01, 5.18], [5.54, 6.37], STONE);
    if snow {
        h.block([6.58, 7.17], [5.18, 5.25], [5.58, 6.33], art::SNOW);
    }
}
fn line(h: &mut Structure<'_>, a: [f32; 2], b: [f32; 2], d: f32, w: f32, k: Paint) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = (dx * dx + dy * dy).sqrt();
    let x = -dy * w / len;
    let y = dx * w / len;
    h.panel(
        [
            [a[0] - x, a[1] - y, d],
            [b[0] - x, b[1] - y, d],
            [b[0] + x, b[1] + y, d],
            [a[0] + x, a[1] + y, d],
        ],
        k,
    );
}
fn window(h: &mut Structure<'_>, x: f32, b: f32, t: f32, r: f32, d: f32, start: usize) {
    h.block(
        [x - r - 0.08, x + r + 0.08],
        [b - 0.08, t + 0.08],
        [d - 0.02, d + 0.09],
        CREAM,
    );
    let first = h.surface.positions.len();
    h.block([x - r, x + r], [b, t], [d - 0.065, d - 0.018], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, first..end, start, false);
    h.block([x - 0.04, x + 0.04], [b, t], [d - 0.09, d - 0.05], DARK);
    h.block(
        [x - r, x + r],
        [(b + t) * 0.5 - 0.03, (b + t) * 0.5 + 0.03],
        [d - 0.09, d - 0.05],
        DARK,
    );
}

#[cfg(test)]
mod tests {
    use super::super::tests::render;
    use super::*;
    use crate::mesh::tests as fixture;
    #[test]
    fn only_complete_native_rochester_neighborhood_lots_claim() {
        let (width, height) = (80usize, 64usize);
        let n = width * height;
        let mut blank = fixture::source_with_tile(1, 0, 0, 6);
        blank.tileset_id = art::BANK.into();
        let mut sources = vec![blank; n];
        for [x, y] in [[15usize, 25usize], [25, 25], [11, 17]] {
            let (l, t) = (2 * x - 2, 2 * y - 6);
            for j in 0..8 {
                for i in 0..8 {
                    let (b, g) = art::source(i, j);
                    let mut s = fixture::source_with_tile(b, (i % 4) as u8, (j % 4) as u8, g);
                    s.tileset_id = art::BANK.into();
                    sources[(t + j) * width + l + i] = s;
                }
            }
        }
        let mut frame = fixture::frame(width as u32, height as u32, sources);
        frame.map_id = "MnRochester".into();
        let reserved = vec![false; n];
        let (mesh, claimed) = render(&frame, &reserved);
        assert_eq!(claimed.iter().filter(|&&v| v).count(), 192);
        assert_eq!(mesh.rigid_buildings.len(), 3);
        frame.tiles[(2 * 25 - 6) * width + 2 * 15 - 2]
            .source
            .tile_index = 0;
        assert_eq!(
            render(&frame, &reserved).1.iter().filter(|&&v| v).count(),
            128
        );
        frame.map_id = "MnWinona".into();
        assert!(!render(&frame, &reserved).1.contains(&true));
    }
}
