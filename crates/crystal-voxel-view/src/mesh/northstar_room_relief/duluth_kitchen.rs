use super::*;
const DARK: Paint = [0.15, 0.15, 0.16];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const STEEL: Paint = [0.53, 0.65, 0.66];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RED: Paint = [0.65, 0.29, 0.23];
const WALNUT: Paint = [0.30, 0.15, 0.09];
const HONEY: Paint = [0.67, 0.39, 0.20];
const OAK_TOP: Paint = [0.56, 0.32, 0.17];
const BRASS: Paint = [0.88, 0.64, 0.28];
const CHROME: Paint = [0.76, 0.84, 0.83];
const STEEL_DARK: Paint = [0.31, 0.42, 0.44];
const CERAMIC: Paint = [0.98, 0.93, 0.80];
const RECTS: [[usize; 4]; 10] = [
    [2, 2, 2, 2],
    [4, 2, 2, 2],
    [8, 2, 2, 2],
    [7, 7, 2, 2],
    [12, 6, 2, 2],
    [16, 2, 4, 2],
    [20, 2, 2, 2],
    [22, 2, 2, 2],
    [16, 6, 4, 2],
    [20, 6, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 7,
        1 => 0x0f,
        2 => 0x1b,
        3 => match (x, z) {
            (7, 7) => 8,
            (8, 7) => 9,
            (7, 8) => 0x0c,
            _ => 0x0d,
        },
        4 => 0x49,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthCommunityKitchen"
        && p.bank == "mn_home_players_house_duluthcommunitykitchen"
        && (p.width, p.height) == (26, 12)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i, j), b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.43, 0.25]);
    true
}
const SILL: Paint = [0.34, 0.49, 0.48];
const PALE: Paint = [0.69, 0.76, 0.68];
const PANEL: Paint = [0.49, 0.60, 0.56];
const GLASS: Paint = [0.35, 0.46, 0.57];
fn shell_coord(x: usize, z: usize) -> bool {
    (z == 1 && (1..25).contains(&x))
        || ((x == 1 || x == 24) && (2..10).contains(&z))
        || (z == 10 && ((1..8).contains(&x) || (10..25).contains(&x)))
        || (z == 2 && [6, 7, 10, 11, 12, 13].contains(&x))
}
fn wall_id(x: usize, z: usize) -> u16 {
    if z == 2 {
        match x {
            6 | 7 => 1,
            10 | 11 => 0x40,
            12 | 13 => 5,
            _ => 0,
        }
    } else {
        0
    }
}
fn shell_source(p: &Plan) -> bool {
    source(p)
        && (0..p.height).all(|z| {
            (0..p.width).all(|x| !shell_coord(x, z) || p.cell(x, z) == Some((wall_id(x, z), b'W')))
        })
}
fn rear_wall(k: &mut Kit<'_>) {
    // Source row one is a blocked continuous framed rear perimeter.
    // Raise the actual architectural wall behind (not over) the
    // refrigerator, shelves and prep stations. Front/side cutaway
    // heights remain independent and unchanged.
    k.block([0., 16., 0., 2.1, 4.5, 15.9], SILL);
    k.block([0., 16., 2.1, 8.0, 4.5, 15.2], PANEL);
    k.block([0., 16., 8.0, 29.45, 4.5, 15.2], PANEL);
    k.block([0., 16., 29.45, 31.2, 4.0, 15.8], SILL);
    k.block([0., 16., 31.2, 31.7, 4.0, 15.85], PALE);
    k.block([0., 16., 7.35, 8.0, 15.2, 15.75], PALE);
    k.block([0., 16., 2.1, 2.65, 15.2, 15.8], PALE);
    for x in [1.0, 8.0, 15.0] {
        k.block([x - 0.26, x + 0.26, 2.65, 7.35, 15.2, 15.58], SILL);
    }
    // Tall framed upper panel: actual quiet pale plaster, with
    // restrained rails and no oversized raster or added signage.
    k.block([0.65, 15.35, 8.55, 28.95, 15.2, 15.33], SILL);
    k.block([1.2, 14.8, 9.1, 28.4, 15.33, 15.42], PALE);
    k.block([1.72, 14.28, 9.65, 27.85, 15.42, 15.52], PANEL);
    // Thin crown course, continuous across all original blocks.
    k.block([0., 16., 28.95, 29.45, 15.2, 15.75], PALE);
}
fn side_wall(k: &mut Kit<'_>, west: bool) {
    let (a, b) = if west { (11.3, 16.) } else { (0., 4.7) };
    k.block([a, b, 0., 0.9, 0., 16.], SILL);
    k.block([a, b, 0.9, 4.15, 0., 16.], PANEL);
    k.block([a, b, 4.15, 4.74, 0., 16.], PALE);
    let (i, j) = if west { (15.45, 16.) } else { (0., 0.55) };
    for z in [1.5, 7.75, 14.0] {
        k.block([i, j, 1.1, 4.15, z, z + 0.38], SILL);
    }
}
fn front_wall(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 0.85, 0., 4.9], SILL);
    k.block([0., 16., 0.85, 2.7, 0., 4.9], PANEL);
    k.block([0., 16., 2.7, 3.25, 0., 5.3], PALE);
    for x in [1.4, 7.8, 14.2] {
        k.block([x, x + 0.4, 0.85, 2.7, 4.9, 5.2], SILL);
    }
}
fn window_wall(k: &mut Kit<'_>, x: usize) {
    // The lavender scenic picture/window motifs formerly extruded as giant
    // cabinet banners are now thin framed glazing and carved wall ornaments.
    // All six authentic wall/window cells have explicit individual owners.
    k.block([0., 16., 0., 18.4, 0.1, 2.2], PANEL);
    if [6, 7, 10, 11].contains(&x) {
        k.block([0.65, 15.35, 9.3, 17.6, 2.2, 2.9], WOOD);
        k.block([1.15, 14.85, 9.8, 17.1, 2.9, 3.08], GLASS);
        k.block([1.35, 14.65, 12.05, 12.21, 3.08, 3.15], PALE);
        for a in [1.35, 7.75, 14.15] {
            k.block([a, a + 0.5, 9.8, 17.1, 3.08, 3.53], PALE);
        }
        k.block([0.5, 15.5, 9.0, 9.5, 2.2, 3.65], SILL);
        for a in [2.0, 8.45] {
            k.face(
                [
                    [a, 10.15, 3.18],
                    [a + 5.9, 10.15, 3.18],
                    [a + 3.0, 13.8, 3.18],
                    [a + 3.0, 13.8, 3.18],
                ],
                [0.27, 0.36, 0.45],
            );
        }
        k.block([0.65, 15.35, 17.1, 17.65, 2.2, 3.5], PALE);
    } else {
        k.block([2.4, 13.6, 9.35, 17.15, 2.2, 2.8], WOOD);
        k.block([2.85, 13.15, 9.8, 16.7, 2.8, 2.95], RED);
        if x == 12 {
            k.block([7.7, 8.3, 10.6, 15.85, 2.95, 3.18], GOLD);
            for a in [4.25, 7.75, 11.25] {
                k.block([a, a + 0.55, 12.25, 14.55, 2.95, 3.2], GOLD);
                k.block([a - 0.5, a + 1.05, 14.55, 15.2, 2.95, 3.22], PAPER);
            }
            k.block([4.25, 11.8, 12.0, 12.55, 2.95, 3.25], GOLD);
        } else {
            k.block([5.25, 10.2, 11.05, 14.55, 2.95, 3.2], GOLD);
            k.block([10.2, 12.05, 12.0, 14.0, 2.95, 3.18], GOLD);
            k.block([10.2, 11.45, 12.4, 13.6, 3.18, 3.27], RED);
        }
    }
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !shell_source(p) || !shell_coord(k.plot.x, k.plot.z) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    match (k.plot.x, k.plot.z) {
        (x, 2) if [6, 7, 10, 11, 12, 13].contains(&x) => window_wall(k, x),
        (_, 1) => rear_wall(k),
        (_, 10) => front_wall(k),
        (x, _) => side_wall(k, x == 1),
    }
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    // Deep walnut case with actual inset drawer fronts and brass
    // pulls, rather than the generic pale instrument cabinet.
    for x in [1.05, 14.15] {
        for z in [1.1, 14.15] {
            k.block([x, x + 0.75, 0., 0.72, z, z + 0.75], WALNUT);
        }
    }
    k.block([0.85, 15.15, 0.7, 5.7, 0.95, 14.9], WALNUT);
    k.block([1.1, 14.9, 1.0, 5.45, 1.1, 14.95], WOOD);
    k.block([0.48, 15.52, 5.7, 6.07, 0.55, 15.45], WALNUT);
    k.block([0.66, 15.34, 6.07, 6.3, 0.72, 15.28], OAK_TOP);
    for x in [1.22, 8.35] {
        k.block([x, x + 6.43, 1.12, 5.25, 14.95, 15.12], DARK);
        k.block([x + 0.21, x + 6.22, 1.33, 5.04, 15.12, 15.28], HONEY);
        k.block([x + 0.53, x + 5.90, 1.68, 4.70, 15.28, 15.35], WOOD);
        for a in [x + 2.05, x + 4.37] {
            k.block([a, a + 0.32, 3.05, 3.52, 15.35, 15.58], WALNUT);
        }
        k.block([x + 2.08, x + 4.68, 3.14, 3.42, 15.58, 15.78], BRASS);
        // Fine inset grain stays inside the raised drawer panel.
        for y in [2.1, 4.18] {
            k.block([x + 0.7, x + 5.7, y, y + 0.055, 15.35, 15.38], HONEY);
        }
    }
    for z in [3.6, 7.9, 12.2] {
        k.block([0.8, 15.2, 6.30, 6.32, z, z + 0.052], HONEY);
    }
}
fn cooler(k: &mut Kit<'_>) {
    // Blue/red enamel appliance pair from native art. Overlapping
    // rolled corners, dark gasket, chrome handle and compressor
    // grille read as appliance doors, not flat colored crates.
    for (a, b, c, light) in [
        (0.8, 7.5, [0.19, 0.40, 0.58], [0.30, 0.53, 0.68]),
        (8.0, 15.2, [0.61, 0.20, 0.18], [0.74, 0.31, 0.23]),
    ] {
        k.block([a, b, 0., 0.65, 0.7, 15.3], DARK);
        k.block([a + 0.15, b - 0.15, 0.65, 13.9, 0.9, 14.9], c);
        k.block([a + 0.2, b - 0.2, 13.9, 14.3, 1.04, 15.15], c);
        k.block([a + 0.45, b - 0.45, 14.3, 14.55, 1.35, 14.8], light);
        for (y0, y1) in [(1.75, 6.4), (6.8, 13.45)] {
            k.block([a + 0.35, b - 0.35, y0, y1, 14.9, 15.15], DARK);
            k.block([a + 0.57, b - 0.57, y0 + 0.19, y1 - 0.19, 15.15, 15.38], c);
            k.block(
                [a + 0.72, b - 0.72, y1 - 0.50, y1 - 0.20, 15.38, 15.44],
                light,
            );
            let hx = b - 1.25;
            for y in [y0 + 1.0, y1 - 0.65] {
                k.block(
                    [hx - 0.25, hx + 0.25, y, y + 0.34, 15.38, 15.60],
                    STEEL_DARK,
                );
            }
            k.block(
                [hx - 0.17, hx + 0.17, y0 + 1.04, y1 - 0.31, 15.6, 15.79],
                CHROME,
            );
        }
        k.block([a + 0.58, b - 0.58, 0.82, 1.55, 14.9, 15.18], STEEL_DARK);
        for i in 0..5 {
            let x = a + 0.92 + i as f32 * (b - a - 1.8) / 5.;
            k.block([x, x + 0.48, 0.97, 1.4, 15.18, 15.24], DARK);
        }
    }
}
fn rear(k: &mut Kit<'_>, pantry: bool) {
    cabinet(k);
    // Timber upright and two real shelving rails keep the existing
    // food/ledger display visibly vertical without raising a billboard.
    for x in [0.8, 14.5] {
        k.block([x, x + 0.7, 6.3, 13.8, 0.85, 9.1], WALNUT);
    }
    k.block([0.8, 15.2, 6.3, 13.8, 0.85, 1.65], WOOD);
    k.block([0.65, 15.35, 13.3, 13.8, 0.75, 9.15], HONEY);
    if pantry {
        // Actual sheet/food list sits on a narrow shelf beside ceramic bowl.
        k.block([1.4, 7.3, 6.31, 6.65, 2.0, 7.8], WALNUT);
        for y in [6.65, 7.13, 7.61, 8.09] {
            k.block([1.6, 7.1, y, y + 0.34, 2.2, 7.6], PAPER);
            k.block([1.85, 6.85, y + 0.34, y + 0.44, 2.4, 7.4], CERAMIC);
            k.block([1.85, 6.85, y + 0.08, y + 0.16, 7.6, 7.66], RED);
        }
        k.ring(
            [11.3, 5.2],
            &[
                (1.8, 6.3, DARK),
                (2.25, 6.6, GREEN),
                (2.6, 7.4, GREEN),
                (2.68, 7.72, CERAMIC),
                (2.3, 7.72, GREEN),
                (1.8, 6.65, GREEN),
                (0., 6.65, GREEN),
            ],
        );
    } else {
        k.block([0.8, 15.2, 10.95, 11.28, 1.6, 9.2], HONEY);
        for y in [6.3, 11.28] {
            for i in 0..6 {
                let x = 1.55 + i as f32 * 2.17;
                let col = if i % 2 == 0 { BLUE } else { RED };
                k.block(
                    [x, x + 1.65, y, y + 1.7 - (i % 3) as f32 * 0.14, 2.0, 6.25],
                    col,
                );
                k.block([x + 0.15, x + 1.50, y + 0.35, y + 0.46, 6.25, 6.36], PAPER);
                k.block([x + 0.16, x + 1.49, y + 1.18, y + 1.29, 6.25, 6.36], BRASS);
            }
        }
    }
}
fn table(k: &mut Kit<'_>) {
    for x in [1.05, 14.95] {
        for z in [1.2, 14.8] {
            k.block([x - 0.38, x + 0.38, 0., 0.68, z - 0.38, z + 0.38], WALNUT);
            k.block([x - 0.29, x + 0.29, 0.68, 4.6, z - 0.29, z + 0.29], WOOD);
            k.block([x - 0.46, x + 0.46, 3.9, 4.6, z - 0.46, z + 0.46], HONEY);
        }
    }
    for z in [1.0, 14.45] {
        k.block([1.05, 14.95, 3.55, 4.6, z, z + 0.55], WALNUT);
    }
    for x in [1.0, 14.45] {
        k.block([x, x + 0.55, 3.55, 4.6, 1.55, 14.45], WALNUT);
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WALNUT);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], OAK_TOP);
    for z in [4.25, 7.9, 11.55] {
        k.block([0.8, 15.2, 5.50, 5.53, z, z + 0.06], HONEY);
    }
    // Narrow edge trim and four recessed end-plug details.
    k.block([0.7, 15.3, 5.15, 5.37, 15.3, 15.44], HONEY);
    for x in [1.25, 14.75] {
        for z in [1.1, 14.9] {
            k.block([x - 0.15, x + 0.15, 5.50, 5.56, z - 0.15, z + 0.15], WALNUT);
        }
    }
}
// Rounded bent tube following an actual vessel handle/spout. The
// local normal plane is perpendicular to the XY path; both sides
// are modeled so cups read with a real negative-space handle.
fn tube(k: &mut Kit<'_>, path: &[(f32, f32, f32, f32)], paint: Paint) {
    for j in 0..path.len() - 1 {
        let (a, b) = (path[j], path[j + 1]);
        let ax = if j == 0 { a } else { path[j - 1] };
        let bx = if j + 2 == path.len() { b } else { path[j + 2] };
        let tangent = |v: (f32, f32, f32, f32), w: (f32, f32, f32, f32)| {
            let dx = w.0 - v.0;
            let dy = w.1 - v.1;
            let len = dx.hypot(dy).max(0.0001);
            [-dy / len, dx / len]
        };
        let na = tangent(ax, b);
        let nb = tangent(a, bx);
        let point = |p: (f32, f32, f32, f32), n: [f32; 2], a: f32| {
            [
                p.0 + n[0] * p.3 * a.cos(),
                p.1 + n[1] * p.3 * a.cos(),
                p.2 + p.3 * a.sin(),
            ]
        };
        for i in 0..8 {
            let a0 = std::f32::consts::TAU * i as f32 / 8.;
            let a1 = std::f32::consts::TAU * (i + 1) as f32 / 8.;
            k.face(
                [
                    point(a, na, a0),
                    point(a, na, a1),
                    point(b, nb, a1),
                    point(b, nb, a0),
                ],
                paint,
            );
        }
    }
}
fn cup(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    k.ring(
        [x, z],
        &[
            (1.6, y, WALNUT),
            (1.65, y + 0.12, CERAMIC),
            (1.82, y + 0.22, CERAMIC),
            (1.65, y + 0.30, BRASS),
            (1.1, y + 0.30, BLUE),
            (1.05, y + 0.48, CERAMIC),
            (1.18, y + 1.30, CERAMIC),
            (1.20, y + 1.51, BRASS),
            (0.93, y + 1.51, CERAMIC),
            (0.84, y + 1.19, DARK),
            (0., y + 1.18, DARK),
        ],
    );
    let path = [
        (x + 1.03, y + 0.56, z, 0.17),
        (x + 1.57, y + 0.62, z, 0.17),
        (x + 1.78, y + 1.0, z, 0.17),
        (x + 1.57, y + 1.37, z, 0.17),
        (x + 1.03, y + 1.40, z, 0.17),
    ];
    tube(k, &path, CERAMIC);
}
fn tea(k: &mut Kit<'_>) {
    table(k);
    // Native kettle with round belly, separate rolled lid and
    // chromed spout/handle. The actual two cups share its material.
    k.ring(
        [8., 5.8],
        &[
            (1.75, 5.5, WALNUT),
            (2.35, 5.8, CERAMIC),
            (2.65, 6.42, CERAMIC),
            (2.82, 7.4, CERAMIC),
            (2.7, 8.45, CERAMIC),
            (2.20, 9.08, BRASS),
            (1.82, 9.18, CERAMIC),
            (1.7, 9.35, CERAMIC),
            (1.20, 9.60, CERAMIC),
            (0.45, 9.72, BRASS),
            (0.40, 10.03, BRASS),
            (0., 10.10, BRASS),
        ],
    );
    tube(
        k,
        &[
            (10.15, 6.65, 5.8, 0.47),
            (11.10, 7.05, 5.8, 0.44),
            (11.80, 7.85, 5.8, 0.34),
            (12.60, 8.69, 5.8, 0.29),
            (13.0, 8.88, 5.8, 0.30),
        ],
        CERAMIC,
    );
    tube(
        k,
        &[
            (5.45, 6.65, 5.8, 0.28),
            (4.20, 6.85, 5.8, 0.25),
            (3.75, 7.83, 5.8, 0.25),
            (4.15, 8.68, 5.8, 0.25),
            (5.60, 8.95, 5.8, 0.28),
        ],
        BRASS,
    );
    cup(k, 3.5, 11.5, 5.5);
    cup(k, 11.75, 11.5, 5.5);
}
fn bowls(k: &mut Kit<'_>) {
    cabinet(k);
    // Real serving station: two distinct silver vessels with hollow
    // sides, a visible rolled rim, contrasting dark inner basin and
    // joined handles. This is never a legacy full-height cupboard.
    for x in [4.2, 11.7] {
        k.ring(
            [x, 5.2],
            &[
                (1.7, 6.3, STEEL_DARK),
                (2.15, 6.55, STEEL),
                (2.48, 7.20, STEEL),
                (2.40, 8.46, CHROME),
                (2.50, 8.60, CHROME),
                (2.12, 8.60, STEEL_DARK),
                (2.0, 8.40, STEEL),
                (1.68, 6.82, STEEL_DARK),
                (0., 6.82, STEEL),
            ],
        );
        for d in [-1., 1.] {
            let a = x + d * 2.20;
            let b = x + d * 3.10;
            k.block([a.min(b), a.max(b), 7.75, 8.02, 4.65, 4.97], STEEL_DARK);
            k.block([a.min(b), a.max(b), 7.75, 8.02, 5.42, 5.74], STEEL_DARK);
            k.block([b - 0.13, b + 0.13, 7.75, 8.02, 4.97, 5.42], CHROME);
        }
    }
}
fn prep(k: &mut Kit<'_>) {
    // Genuine deep sink, chopping board, two-ring cooker and recipe.
    // Under-counter cabinets remain distinct walnut panels; no bright
    // yellow flat rectangles or additional work area.
    k.block([0.5, 15.5, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.75, 15.25, 0.6, 3.55, 0.9, 15.1], WALNUT);
    k.block([4.15, 15.25, 3.55, 5.5, 0.9, 15.1], WALNUT);
    for x in [0.75, 3.65] {
        k.block([x, x + 0.50, 3.55, 5.5, 0.9, 15.1], WALNUT);
    }
    for z in [0.9, 12.2] {
        k.block(
            [1.25, 3.65, 3.55, 5.5, z, z + if z < 2. { 3.1 } else { 2.9 }],
            WALNUT,
        );
    }
    // Deep reflective cutout and sloped stainless bowl walls.
    k.block([1.25, 3.65, 3.56, 3.63, 4.2, 12.0], STEEL_DARK);
    let s = |x: f32, y: f32, z: f32| [x, y, z];
    for q in [
        [
            s(0.95, 5.5, 4.0),
            s(1.25, 3.63, 4.2),
            s(1.25, 3.63, 12.0),
            s(0.95, 5.5, 12.2),
        ],
        [
            s(3.65, 5.5, 12.2),
            s(3.45, 3.63, 12.0),
            s(3.45, 3.63, 4.2),
            s(3.65, 5.5, 4.0),
        ],
        [
            s(3.65, 5.5, 4.0),
            s(3.45, 3.63, 4.2),
            s(1.25, 3.63, 4.2),
            s(0.95, 5.5, 4.0),
        ],
        [
            s(0.95, 5.5, 12.2),
            s(1.25, 3.63, 12.0),
            s(3.45, 3.63, 12.0),
            s(3.65, 5.5, 12.2),
        ],
    ] {
        k.face([q[3], q[2], q[1], q[0]], STEEL);
    }
    for x in [0.98, 4.45, 8.18, 11.88] {
        k.block([x, x + 3.12, 1.0, 5.22, 15.1, 15.28], WOOD);
        k.block([x + 0.20, x + 2.92, 1.22, 5.0, 15.28, 15.42], HONEY);
        k.block([x + 0.42, x + 2.7, 1.44, 4.78, 15.42, 15.5], WOOD);
        k.block([x + 0.8, x + 2.31, 3.0, 3.27, 15.5, 15.73], BRASS);
    }
    k.block([4.15, 15.5, 5.5, 5.95, 0.6, 15.4], OAK_TOP);
    k.block([0.5, 4.15, 5.5, 5.95, 0.6, 4.0], CHROME);
    k.block([0.5, 4.15, 5.5, 5.95, 12.2, 15.4], CHROME);
    k.block([0.5, 1.0, 5.5, 5.95, 4.0, 12.2], CHROME);
    k.block([3.65, 4.15, 5.5, 5.95, 4.0, 12.2], CHROME);
    k.ring(
        [2.32, 8.1],
        &[
            (0.45, 3.63, DARK),
            (0.49, 3.71, CHROME),
            (0.35, 3.74, STEEL_DARK),
            (0., 3.74, DARK),
        ],
    );
    // Upright brushed faucet with rounded arch above the actual sink.
    tube(
        k,
        &[
            (2.30, 5.95, 2.5, 0.24),
            (2.30, 7.6, 2.5, 0.24),
            (2.75, 8.2, 2.5, 0.24),
            (3.32, 8.2, 2.5, 0.24),
            (3.52, 7.6, 2.5, 0.24),
        ],
        CHROME,
    );
    k.block([2.0, 2.60, 8.05, 8.37, 2.55, 5.9], CHROME);
    k.block([1.95, 2.65, 7.68, 8.05, 5.65, 5.96], CHROME);
    k.block([4.5, 7.65, 5.95, 6.30, 1.4, 13.7], HONEY);
    for z in [3.25, 6.9, 10.5] {
        k.block([4.72, 7.42, 6.30, 6.33, z, z + 0.05], OAK_TOP);
    }
    k.block([5.0, 5.35, 6.3, 6.52, 3.0, 10.6], CHROME);
    k.block([4.95, 5.40, 6.52, 6.72, 9.9, 12.0], WALNUT);
    // Two actual raised burner collars, dark concentric cook rings
    // and visible individual knobs, all inside same native stove.
    k.block([8.0, 11.6, 5.95, 6.24, 1.2, 14.6], STEEL_DARK);
    for z in [4.5, 10.15] {
        k.ring(
            [9.8, z],
            &[
                (1.45, 6.24, CHROME),
                (1.45, 6.42, DARK),
                (1.12, 6.43, STEEL),
                (0.95, 6.44, DARK),
                (0.66, 6.45, STEEL),
                (0.48, 6.45, DARK),
                (0., 6.45, DARK),
            ],
        );
    }
    for z in [12.15, 13.55] {
        k.ring(
            [10.25, z],
            &[
                (0.37, 6.24, DARK),
                (0.40, 6.42, CHROME),
                (0.36, 6.56, STEEL_DARK),
                (0., 6.56, STEEL_DARK),
            ],
        );
    }
    k.block([12.15, 14.9, 5.95, 6.09, 2.6, 12.4], PAPER);
    for z in [4.1, 5.9, 7.7, 9.5, 11.3] {
        k.block([12.45, 14.6, 6.09, 6.13, z, z + 0.14], WOOD);
    }
}
fn jars(k: &mut Kit<'_>) {
    cabinet(k);
    for (x, c) in [(2.6, RED), (6.2, GREEN), (9.8, BLUE), (13.4, RED)] {
        k.ring(
            [x, 4.8],
            &[
                (1.25, 6.3, DARK),
                (1.3, 6.55, c),
                (1.25, 9.45, c),
                (0.9, 9.75, GOLD),
                (1.0, 10.05, GOLD),
                (0., 10.05, GOLD),
            ],
        );
    }
}
fn service(k: &mut Kit<'_>) {
    table(k);
    for (x, z, h) in [
        (4.4, 4.2, 2.1),
        (11.6, 4.2, 1.25),
        (4.4, 11.6, 0.6),
        (11.6, 11.6, 0.6),
    ] {
        k.ring(
            [x, z],
            &[
                (2.4, 5.5, WOOD),
                (2.3, 5.72, PAPER),
                (1.7, 5.72, GOLD),
                (1.7, 5.72 + h, PAPER),
                (1.25, 5.72 + h, DARK),
                (0., 5.5 + h, DARK),
            ],
        );
    }
}
fn dining(k: &mut Kit<'_>) {
    table(k);
    // Exactly four place settings per original long dining table.
    for x in [2.15, 6.05, 9.95, 13.85] {
        k.ring(
            [x, 4.5],
            &[
                (1.5, 5.5, DARK),
                (1.45, 5.68, CERAMIC),
                (1.05, 5.69, GOLD),
                (0.82, 5.56, PAPER),
                (0., 5.56, PAPER),
            ],
        );
        k.block([x + 1.4, x + 1.48, 5.5, 5.6, 3.2, 5.7], PAPER);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &r) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => cooler(&mut k),
            1 => rear(&mut k, true),
            2 => rear(&mut k, false),
            3 => tea(&mut k),
            4 => bowls(&mut k),
            5 => prep(&mut k),
            6 => jars(&mut k),
            7 => service(&mut k),
            _ => dining(&mut k),
        }
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_shared_kitchen_and_volunteer_access() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthCommunityKitchen")
            .unwrap();
        assert!(source(p));
        assert!(shell_source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| shell_coord(x, z))
                .count(),
            68
        );
        assert!(
            !shell_coord(8, 10)
                && !shell_coord(9, 10)
                && !shell_coord(8, 11)
                && !shell_coord(9, 11)
                && !shell_coord(14, 2)
                && !shell_coord(15, 2)
        );
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            52
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [(16, 4), (20, 4), (8, 11), (9, 11), (17, 8), (22, 8), (7, 9)] {
            assert!(!owns(p, x, z));
        }
    }
}
