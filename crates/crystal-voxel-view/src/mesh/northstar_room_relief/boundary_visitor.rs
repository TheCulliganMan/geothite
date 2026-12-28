use super::*;
const DARK: Paint = [0.14, 0.12, 0.10];
const CEDAR: Paint = [0.53, 0.33, 0.18];
const GOLD: Paint = [0.74, 0.52, 0.26];
const PAPER: Paint = [0.90, 0.89, 0.67];
const LAKE: Paint = [0.33, 0.65, 0.75];
const GREEN: Paint = [0.24, 0.47, 0.35];
const BLUE: Paint = [0.19, 0.40, 0.49];
const RED: Paint = [0.66, 0.25, 0.18];
const RECTS: [[usize; 4]; 2] = [[2, 10, 6, 2], [16, 10, 6, 2]];
fn source(p: &Plan) -> bool {
    p.map == "MnBoundaryVisitorCenter"
        && p.bank == "mn_echo_league"
        && (p.width, p.height) == (24, 18)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x49, b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.73, 0.54, 0.32]);
    true
}
fn plinth(k: &mut Kit<'_>) {
    k.block([0.4, 15.6, 0., 0.65, 0.55, 15.45], DARK);
    k.block([0.55, 15.45, 0.65, 3.6, 0.7, 15.3], CEDAR);
    k.block([0.3, 15.7, 3.6, 4.05, 0.4, 15.6], GOLD);
    for x in [1.0, 14.8] {
        k.block([x, x + 0.2, 0.9, 3.35, 15.3, 15.48], GOLD);
    }
    k.block([6.65, 9.35, 1.2, 2.65, 15.3, 15.55], DARK);
    k.block([6.9, 9.1, 1.4, 2.43, 15.55, 15.68], GOLD);
}
fn chart_height(z: f32) -> f32 {
    4.2 + (14.5 - z) * 0.47
}
fn chart(k: &mut Kit<'_>) {
    plinth(k);
    // Angled oak-framed cartographic exhibit from the actual 96×32 panel.
    // Four distinct lake outlines, islands, three portages and north arrow.
    let lift = |x: f32, z: f32, offset: f32| [x, chart_height(z) + offset, z];
    k.block([0.6, 15.4, 4.05, 10.4, 1.1, 2.5], CEDAR);
    k.face(
        [
            lift(0.5, 1.1, 0.),
            lift(0.5, 14.5, 0.),
            lift(15.5, 14.5, 0.),
            lift(15.5, 1.1, 0.),
        ],
        GOLD,
    );
    k.face(
        [
            lift(0.8, 1.65, 0.12),
            lift(0.8, 13.95, 0.12),
            lift(15.2, 13.95, 0.12),
            lift(15.2, 1.65, 0.12),
        ],
        PAPER,
    );
    let lakes = [
        [
            (1.35, 5.8),
            (2.1, 3.7),
            (3.0, 3.6),
            (3.4, 5.3),
            (2.9, 7.1),
            (3.85, 8.7),
            (3.2, 11.0),
            (2.1, 10.2),
            (1.55, 11.4),
            (1.05, 9.0),
        ],
        [
            (5.0, 4.5),
            (6., 3.45),
            (6.85, 4.7),
            (6.5, 6.25),
            (7.25, 8.55),
            (6.55, 10.6),
            (5.85, 9.8),
            (4.95, 10.7),
            (4.7, 8.2),
            (5.1, 6.55),
        ],
        [
            (8.1, 3.5),
            (9.2, 3.2),
            (9.95, 5.3),
            (9.5, 6.7),
            (10.5, 8.6),
            (9.7, 10.9),
            (8.85, 10.4),
            (8.25, 12.0),
            (7.7, 10.1),
            (8.15, 7.0),
        ],
        [
            (11.45, 4.6),
            (12.5, 3.55),
            (13.7, 4.9),
            (13.35, 6.65),
            (14.6, 9.2),
            (13.55, 11.2),
            (12.55, 10.35),
            (11.75, 11.7),
            (11.2, 9.6),
            (11.8, 6.9),
        ],
    ];
    let centers = [(2.35, 8.0), (5.88, 7.6), (8.95, 8.1), (12.9, 8.15)];
    for (poly, (x, z)) in lakes.iter().zip(centers) {
        for i in 0..poly.len() {
            let (a, b) = poly[i];
            let (c, d) = poly[(i + 1) % poly.len()];
            // Native source polygon clockwise in x/z; reverse if required for top.
            let mut tri = [
                lift(a, b, 0.18),
                lift(c, d, 0.18),
                lift(x, z, 0.18),
                lift(x, z, 0.18),
            ];
            if ((c - a) * (z - b) - (d - b) * (x - a)) > 0. {
                tri.swap(0, 1);
            }
            k.face(tri, LAKE);
        }
        k.face(
            [
                lift(x - 0.22, z, 0.22),
                lift(x, z + 0.4, 0.22),
                lift(x + 0.22, z, 0.22),
                lift(x, z - 0.4, 0.22),
            ],
            PAPER,
        );
    }
    // Dashed overland portages between the lakes, tiny pine stands and
    // actual cartographic orientation. All are surface-level, not obstacles.
    for (a, b) in [(3.92, 7.6), (7.35, 8.2), (10.65, 7.9)] {
        for i in 0..3 {
            let x = a + i as f32 * 0.19;
            let z = b + i as f32 * 0.21;
            k.face(
                [
                    lift(x, z, 0.23),
                    lift(x, z + 0.12, 0.23),
                    lift(x + 0.10, z + 0.12, 0.23),
                    lift(x + 0.10, z, 0.23),
                ],
                DARK,
            );
        }
    }
    for (x, z) in [
        (1.8, 2.5),
        (3.9, 3.1),
        (5.1, 2.6),
        (7.5, 12.0),
        (10.7, 3.0),
        (14.5, 3.5),
        (12.5, 12.7),
    ] {
        k.face(
            [
                lift(x, z - 0.42, 0.23),
                lift(x - 0.15, z + 0.36, 0.23),
                lift(x + 0.15, z + 0.36, 0.23),
                lift(x + 0.15, z + 0.36, 0.23),
            ],
            GREEN,
        );
    }
    k.face(
        [
            lift(14.2, 2.3, 0.25),
            lift(13.95, 3.2, 0.25),
            lift(14.45, 3.2, 0.25),
            lift(14.45, 3.2, 0.25),
        ],
        DARK,
    );
    k.face(
        [
            lift(14.15, 3.05, 0.25),
            lift(14.15, 4.45, 0.25),
            lift(14.25, 4.45, 0.25),
            lift(14.25, 3.05, 0.25),
        ],
        DARK,
    );
}
fn canoe(k: &mut Kit<'_>) {
    plinth(k);
    // A genuine open cedar canoe, supported by two exhibit cradles.
    // Its tall red end curves, low sheer amidships, tapered hull, ribs,
    // gunwales and three thwarts reproduce the 2D display's silhouette.
    let xs = [0.95, 1.5, 2.5, 4.0, 6.0, 8.0, 10.0, 12.0, 13.5, 14.5, 15.05];
    let width = [0.12, 1.3, 2.6, 3.55, 4.0, 4.1, 4.0, 3.55, 2.6, 1.3, 0.12];
    let rim = [10.7, 9.5, 8.8, 8.3, 8.1, 8.0, 8.1, 8.3, 8.8, 9.5, 10.7];
    let keel = [
        10.45, 8.4, 6.65, 5.7, 5.35, 5.3, 5.35, 5.7, 6.65, 8.4, 10.45,
    ];
    let arc = [
        (-1.0, 1.0),
        (-0.88, 0.58),
        (-0.58, 0.2),
        (0.0, 0.0),
        (0.58, 0.2),
        (0.88, 0.58),
        (1.0, 1.0),
    ];
    let pt = |i: usize, j: usize, inside: bool| {
        let (a, b) = arc[j];
        let w = width[i] * if inside { 0.92 } else { 1. };
        let y = keel[i] + (rim[i] - keel[i]) * b + if inside { 0.18 } else { 0. };
        [xs[i], y, 8. + a * w]
    };
    for i in 0..xs.len() - 1 {
        for j in 0..arc.len() - 1 {
            let col = if j == 2 || j == 3 { CEDAR } else { RED };
            k.face(
                [
                    pt(i, j, false),
                    pt(i + 1, j, false),
                    pt(i + 1, j + 1, false),
                    pt(i, j + 1, false),
                ],
                col,
            );
            k.face(
                [
                    pt(i, j, true),
                    pt(i, j + 1, true),
                    pt(i + 1, j + 1, true),
                    pt(i + 1, j, true),
                ],
                if j == 0 || j == 5 { GOLD } else { CEDAR },
            );
        }
        for j in [0, 6] {
            let a = pt(i, j, false);
            let b = pt(i + 1, j, false);
            let c = pt(i + 1, j, true);
            let d = pt(i, j, true);
            let mut f = [a, b, c, d];
            if j == 0 {
                f.reverse();
            }
            k.face(f, GOLD);
        }
    }
    // Real inner ribs run crosswise along the open hull. No solid cap.
    for i in [2, 3, 4, 5, 6, 7, 8] {
        for j in 0..6 {
            let a = pt(i, j, true);
            let b = pt(i, j + 1, true);
            let r = 0.063;
            k.face(
                [
                    [a[0] - r, a[1] + 0.09, a[2]],
                    [b[0] - r, b[1] + 0.09, b[2]],
                    [b[0] + r, b[1] + 0.09, b[2]],
                    [a[0] + r, a[1] + 0.09, a[2]],
                ],
                GOLD,
            );
        }
    }
    for i in [3, 5, 7] {
        let x = xs[i];
        let r = width[i] * 0.88;
        let yy = rim[i] - 0.45;
        k.block([x - 0.15, x + 0.15, yy, yy + 0.23, 8. - r, 8. + r], DARK);
    }
    for x in [4.0, 12.0] {
        k.block([x - 0.18, x + 0.18, 4.05, 5.7, 6., 10.], DARK);
        k.block([x - 0.23, x + 0.23, 5.45, 5.7, 5.4, 10.6], GOLD);
    }
    // Two source paddles behind the exhibit: blade plus shaft, no walkable protrusion.
    for (x, z) in [(3.0, 2.1), (9.0, 2.65)] {
        k.block([x, x + 3.75, 4.15, 4.34, z, z + 0.19], CEDAR);
        k.block([x - 0.58, x + 0.25, 4.15, 4.39, z - 0.65, z + 0.85], GOLD);
        k.block([x + 3.57, x + 3.82, 4.15, 4.39, z - 0.25, z + 0.38], DARK);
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
        if i == 0 {
            chart(&mut k)
        } else {
            canoe(&mut k)
        };
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_two_boundary_exhibits_no_runner_claim() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnBoundaryVisitorCenter")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            24
        );
        for z in 8..18 {
            for x in 8..16 {
                assert!(!owns(p, x, z));
            }
        }
        assert!(!owns(p, 5, 12));
        assert!(!owns(p, 18, 12));
    }
}
