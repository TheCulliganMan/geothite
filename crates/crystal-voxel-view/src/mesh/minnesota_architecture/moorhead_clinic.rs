//! Moorhead's original red heart tower and pair of cream barrel roofs.
//! The native 88/89/8a/8b repaint projects to Modern 18/19/1a/1b;
//! preserve the 64-cell parcel and actual paired 17,7 clinic doorway.
use super::*;
#[path = "mankato_clinic_art.rs"]
mod badge;
const RED: Paint = [0.61, 0.065, 0.080];
const RED_METAL: Paint = [0.79, 0.13, 0.12];
const CREAM: Paint = [0.84, 0.74, 0.53];
const IVORY: Paint = [0.91, 0.86, 0.69];
const COPING: Paint = [0.58, 0.33, 0.16];
const BRICK: Paint = [0.35, 0.13, 0.095];
const DARK: Paint = [0.105, 0.047, 0.058];
const GLASS: Paint = [0.075, 0.30, 0.35];
const SKY: Paint = [0.37, 0.68, 0.73];
const SNOW: Paint = [0.89, 0.95, 0.98];
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnMoorhead"
        && door == [17, 7]
        && (s.width, s.height, s.door, s.roof_rows) == (8, 8, 2, 4)
        && s.style == Clinic
        && !s.double
        && !s.west_sign
}
// Source state before local weather recolor: the host reconstructs these
// canonical phases from the genuine repaint's same collision and parent.
const BLOCKS: [u16; 4] = [0x18, 0x19, 0x1a, 0x1b];
const GLYPHS: [[u16; 16]; 4] = [
    [
        16, 17, 17, 17, 13, 14, 14, 14, 13, 14, 14, 14, 10, 11, 11, 11,
    ],
    [
        17, 17, 17, 18, 14, 14, 14, 15, 14, 14, 14, 15, 11, 11, 11, 12,
    ],
    [26, 7, 7, 7, 26, 7, 7, 7, 26, 7, 55, 56, 1, 2, 57, 58],
    [7, 7, 7, 28, 7, 7, 7, 28, 8, 9, 7, 28, 23, 23, 2, 22],
];
fn native_cell(s: &VisualTileSource, x: usize, y: usize) -> bool {
    if x >= 8 || y >= 8 {
        return false;
    }
    let b = (y / 4) * 2 + x / 4;
    s.tileset_id.as_ref() == "johto_modern"
        && s.metatile_id == BLOCKS[b]
        && usize::from(s.subtile_column) == x % 4
        && usize::from(s.subtile_row) == y % 4
        && s.tile_index == GLYPHS[b][(y % 4) * 4 + x % 4]
}
pub(super) fn preimage(
    owner: &str,
    door: [i32; 2],
    s: Facade,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> bool {
    if owner != "MnMoorhead" || door != [17, 7] {
        return true;
    }
    applies(owner, door, s)
        && (0..8).all(|y| {
            (0..8).all(|x| {
                cells
                    .get((s.top + y) * g.width + s.left + x)
                    .is_some_and(|c| native_cell(&c.source, x, y))
            })
        })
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
    let first = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut h = Structure {
        surface: &mut mesh.solid,
        grid: g,
        west,
        south,
    };
    shell(&mut h, snow, first);
    paintings.link_reveal(mesh, first, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        g,
        [s.left, s.top, s.width, s.height],
        "northstar/street-front",
    );
}
fn shell(h: &mut Structure<'_>, snow: bool, first: usize) {
    // The original door is the left-middle paired source (x2..4).
    // The other three bays are enclosed, while the glass entry is recessed.
    h.block([0.09, 7.91], [0., 0.20], [0.16, 7.87], DARK);
    h.block([0.27, 7.73], [0.20, 3.55], [0.66, 7.72], CREAM);
    h.block([0.30, 7.70], [3.55, 4.15], [0.66, 7.60], RED);
    for (l, r) in [(0.29, 1.91), (4.03, 7.71)] {
        h.block([l, r], [0.34, 3.28], [0.34, 0.68], BRICK);
    }
    for x in [0.42, 1.86, 4.14, 7.58] {
        h.block([x - 0.12, x + 0.12], [0.25, 3.42], [0.23, 0.59], RED);
        h.block([x - 0.16, x + 0.16], [0.25, 0.43], [0.17, 0.62], COPING);
    }
    for (l, r) in [(0.60, 1.65), (4.43, 5.65), (6.15, 7.25)] {
        window(h, l, r, 0.67, 2.64, 0.31, first);
    }
    h.block([2.00, 4.00], [0.20, 2.82], [0.41, 0.69], DARK);
    for (l, r) in [(2.10, 2.96), (3.04, 3.90)] {
        window(h, l, r, 0.30, 2.67, 0.40, first);
        h.block([l + 0.07, r - 0.07], [0.52, 0.67], [0.32, 0.38], SKY);
    }
    h.block([2.955, 3.045], [0.25, 2.76], [0.31, 0.43], COPING);
    h.block([1.87, 4.13], [2.72, 2.92], [0.20, 0.70], RED_METAL);
    h.block([1.90, 4.10], [2.92, 3.04], [0.25, 0.68], IVORY);
    // Continuous red street cornice with thin cream lip. Exposed front
    // edge snow is a separate weather layer; the red vertical fascia stays.
    h.block([0.09, 7.91], [3.27, 3.45], [0.15, 7.82], COPING);
    h.block([0.12, 7.88], [3.45, 3.65], [0.12, 7.77], RED_METAL);
    h.block([0.16, 7.84], [3.65, 3.75], [0.13, 7.75], IVORY);
    // Left tower is the one distinctive source heart sign, no duplicate
    // heart badge near the door and no generic POKE text card.
    h.block([0.24, 3.94], [3.75, 6.23], [0.25, 4.90], RED);
    h.block([0.37, 3.80], [3.94, 6.03], [0.19, 0.26], RED_METAL);
    h.block([0.10, 4.08], [6.22, 6.42], [0.13, 5.03], RED_METAL);
    h.block([0.17, 4.01], [6.42, 6.55], [0.18, 4.97], COPING);
    for (q, k) in badge::heart(2.08, 5.08, 0.13) {
        // Same anatomical red heart enamel, fitted to the wider left tower.
        h.panel(q, k);
    }
    // Original paired light cream barrels to the right, with real curved
    // roofs and warm copper/brown framing. They are not a single greenhouse.
    for center in [4.91, 6.79] {
        barrel(h, center, snow);
    }
    // Small separate white first-aid cross on the genuine right facade.
    let x = 6.76;
    let y = 2.00;
    h.block(
        [x - 0.59, x + 0.59],
        [y - 0.59, y + 0.59],
        [0.085, 0.19],
        DARK,
    );
    h.block(
        [x - 0.52, x + 0.52],
        [y - 0.52, y + 0.52],
        [0.055, 0.09],
        IVORY,
    );
    h.block(
        [x - 0.145, x + 0.145],
        [y - 0.38, y + 0.38],
        [0.028, 0.056],
        RED,
    );
    for (a, b) in [(-0.38, -0.145), (0.145, 0.38)] {
        h.block([x + a, x + b], [y - 0.145, y + 0.145], [0.028, 0.056], RED);
    }
    // Side returns: same cream facade and brick sill, no new plot extension.
    for (edge, outward) in [(0.27, -1.), (7.73, 1.)] {
        for d in [2.20, 5.90] {
            let x = edge + outward * 0.03;
            h.block(
                [x - 0.055, x + 0.055],
                [0.87, 2.62],
                [d - 0.57, d + 0.57],
                COPING,
            );
            let x = x + outward * 0.035;
            h.block(
                [x - 0.035, x + 0.035],
                [1.00, 2.47],
                [d - 0.45, d + 0.45],
                GLASS,
            );
        }
    }
    if snow {
        // Roof, exposed cornice and actual awning; no blanket over seal,
        // front windows, entry threshold or vertical painted red faces.
        for (x, y, z) in [
            ([0.20, 3.98], 6.55, [0.22, 4.94]),
            ([0.19, 7.81], 3.75, [0.15, 0.23]),
            ([0.19, 7.81], 3.75, [7.55, 7.72]),
            ([0.19, 0.25], 3.75, [0.30, 7.52]),
            ([7.74, 7.81], 3.75, [0.30, 7.52]),
            ([0.30, 4.03], 4.15, [5.05, 7.52]),
            ([4.08, 7.69], 4.15, [5.84, 7.54]),
            ([1.96, 4.04], 3.04, [0.30, 0.64]),
        ] {
            h.block(x, [y, y + 0.075], z, SNOW);
        }
    }
}
fn window(h: &mut Structure<'_>, l: f32, r: f32, lo: f32, hi: f32, d: f32, first: usize) {
    h.block(
        [l - 0.055, r + 0.055],
        [lo - 0.06, hi + 0.06],
        [d, d + 0.10],
        COPING,
    );
    let start = h.surface.positions.len();
    h.block([l, r], [lo, hi], [d - 0.045, d + 0.015], GLASS);
    let end = h.surface.positions.len();
    city_lights::mark_window(h.surface, start..end, first, false);
    let mid = (l + r) * 0.5;
    h.block(
        [mid - 0.027, mid + 0.027],
        [lo, hi],
        [d - 0.08, d - 0.04],
        CREAM,
    );
    h.block(
        [l + 0.045, r - 0.045],
        [hi - 0.29, hi - 0.21],
        [d - 0.077, d - 0.045],
        SKY,
    );
}
fn barrel(h: &mut Structure<'_>, x: f32, snow: bool) {
    let base = 4.15;
    let near = 0.32;
    let far = 5.73;
    h.block([x - 0.82, x + 0.82], [base, 5.17], [near, far], CREAM);
    // Pierced warm dark front band and upper curved opaque shell.
    let arch = [
        (-0.82, 5.17),
        (-0.63, 5.62),
        (-0.33, 5.89),
        (0., 5.99),
        (0.33, 5.89),
        (0.63, 5.62),
        (0.82, 5.17),
    ];
    for (i, edge) in arch.windows(2).enumerate() {
        let [(a, h0), (b, h1)] = [edge[0], edge[1]];
        for d in [near, far] {
            let mut q = [
                [x + a, 5.17, d],
                [x + b, 5.17, d],
                [x + b, h1, d],
                [x + a, h0, d],
            ];
            // Avoid the zero-width end triangle only in the first three
            // vertices; retain two triangles with an authentic end profile.
            if i == 0 {
                q = [
                    [x + a, h0, d],
                    [x + b, 5.17, d],
                    [x + b, h1, d],
                    [x + a, h0, d],
                ];
            }
            if i == 5 {
                q = [
                    [x + a, 5.17, d],
                    [x + b, 5.17, d],
                    [x + a, h0, d],
                    [x + a, 5.17, d],
                ];
            }
            if d == far {
                if i == 0 || i == 5 {
                    q.swap(1, 2);
                } else {
                    q.reverse();
                }
            }
            h.panel(q, IVORY);
        }
        let roof = |a0: f32, a1: f32, n: f32, s: f32, lift: f32| {
            let point = |u: f32, d: f32| [x + a + (b - a) * u, h0 + (h1 - h0) * u + lift, d];
            [point(a0, n), point(a1, n), point(a1, s), point(a0, s)]
        };
        h.panel(
            roof(0., 1., near, far, 0.),
            if i < 3 { IVORY } else { CREAM },
        );
        for d in [near + 0.02, 2.04, 3.80, far - 0.10] {
            h.panel(roof(0., 1., d, d + 0.075, 0.023), COPING);
        }
        if snow && (1..=4).contains(&i) {
            let (l, r) = if i == 1 {
                (0.55, 1.)
            } else if i == 4 {
                (0., 0.45)
            } else {
                (0., 1.)
            };
            h.panel(roof(l, r, near + 0.09, far - 0.09, 0.045), SNOW);
        }
    }
    h.block(
        [x - 0.85, x + 0.85],
        [4.14, 4.28],
        [near - 0.02, far + 0.02],
        COPING,
    );
    for y in [4.72, 5.12] {
        h.block(
            [x - 0.79, x + 0.79],
            [y, y + 0.07],
            [near - 0.021, near + 0.016],
            COPING,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_moorhead_clinic_parcel_and_season() {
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
        assert!(applies("MnMoorhead", [17, 7], s));
        assert!(!applies("MnMoorhead", [25, 11], s));
        assert!(!applies("MnMankato", [17, 7], s));
        let sources = (0..64)
            .map(|i| {
                let (x, y) = (i % 8, i / 8);
                let b = y / 4 * 2 + x / 4;
                let mut t = super::super::super::tests::source_with_tile(
                    BLOCKS[b],
                    (x % 4) as u8,
                    (y % 4) as u8,
                    GLYPHS[b][y % 4 * 4 + x % 4],
                );
                t.tileset_id = "johto_modern".into();
                t
            })
            .collect();
        let mut frame = super::super::super::tests::frame(8, 8, sources);
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        assert!(preimage(
            "MnMoorhead",
            [17, 7],
            s,
            &frame.tiles.iter().collect::<Vec<_>>(),
            &g
        ));
        frame.tiles[63].source.tile_index ^= 1;
        assert!(!preimage(
            "MnMoorhead",
            [17, 7],
            s,
            &frame.tiles.iter().collect::<Vec<_>>(),
            &g
        ));
        for snow in [false, true] {
            let mut mesh = SurfaceMeshData::default();
            let mut house = Structure {
                surface: &mut mesh,
                grid: &g,
                west: 0.,
                south: 8.,
            };
            shell(&mut house, snow, 0);
            assert!(mesh.positions.iter().all(|p| p[0] >= 0.
                && p[0] <= 8.
                && p[1] >= 0.
                && p[1] < 6.7
                && p[2] >= 0.
                && p[2] <= 8.));
            assert!(mesh.normals.iter().flatten().all(|v| v.is_finite()));
            assert!(
                mesh.positions
                    .iter()
                    .zip(&mesh.colors)
                    .any(|(p, k)| p[0] < 4. && p[1] > 4. && k[..3] == badge::RED)
            );
            assert!(
                mesh.positions
                    .iter()
                    .zip(&mesh.colors)
                    .any(|(p, k)| p[0] > 4. && p[1] > 5.5 && k[..3] == IVORY)
            );
            assert_eq!(mesh.colors.iter().any(|c| c[..3] == SNOW), snow);
        }
    }
}
