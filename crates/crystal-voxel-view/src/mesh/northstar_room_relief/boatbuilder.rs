use super::*;
const DARK: Paint = [0.15, 0.13, 0.11];
const OAK: Paint = [0.52, 0.31, 0.17];
const CEDAR: Paint = [0.73, 0.49, 0.26];
const GOLD: Paint = [0.83, 0.58, 0.30];
const STEEL: Paint = [0.35, 0.43, 0.46];
const BLUE: Paint = [0.31, 0.56, 0.63];
const PAPER: Paint = [0.87, 0.87, 0.69];
const GREEN: Paint = [0.24, 0.40, 0.28];
const RECTS: [[usize; 4]; 4] = [[3, 7, 4, 1], [16, 2, 4, 2], [20, 2, 2, 2], [18, 6, 4, 2]];
fn expected(i: usize, x: usize) -> u16 {
    if i == 0 {
        match x {
            3 => 0x24,
            4 | 5 => 0x26,
            _ => 0x25,
        }
    } else {
        2
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthBoatBuilder"
        && p.bank == "facility"
        && (p.width, p.height) == (26, 12)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i), b'D'))))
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
    k.block(
        [0., 16., 0., 0.08, 0., 16.],
        if k.plot.x < 8 {
            [0.73, 0.49, 0.29]
        } else {
            [0.63, 0.67, 0.63]
        },
    );
    true
}
fn hull(k: &mut Kit<'_>) {
    // The old hull has two walkable tip cells; the real 3D hull is contained
    // entirely in the four solid middle source quarters. No new collision.
    for x in [3.6, 12.0] {
        k.block([x - 0.28, x + 0.28, 0., 3.0, 5.3, 10.7], DARK);
        k.block([x - 0.45, x + 0.45, 2.4, 3.0, 4.5, 11.5], OAK);
    }
    let xs = [
        0.45, 1.15, 2.4, 4.1, 6.1, 8.0, 9.9, 11.9, 13.6, 14.85, 15.55,
    ];
    let width = [
        0.09, 1.05, 2.15, 3.2, 3.65, 3.8, 3.65, 3.2, 2.15, 1.05, 0.09,
    ];
    let rim = [7.7, 6.75, 6.2, 5.9, 5.75, 5.7, 5.75, 5.9, 6.2, 6.75, 7.7];
    let keel = [7.48, 5.5, 4.25, 3.05, 2.8, 2.75, 2.8, 3.05, 4.25, 5.5, 7.48];
    let arc = [
        (-1., 1.),
        (-0.88, 0.58),
        (-0.57, 0.19),
        (0., 0.),
        (0.57, 0.19),
        (0.88, 0.58),
        (1., 1.),
    ];
    let pt = |i: usize, j: usize, inside: bool| {
        let (a, b) = arc[j];
        let w = width[i] * if inside { 0.91 } else { 1. };
        let y = keel[i] + (rim[i] - keel[i]) * b + if inside { 0.16 } else { 0. };
        [xs[i], y, 8. + a * w]
    };
    for i in 0..xs.len() - 1 {
        for j in 0..arc.len() - 1 {
            k.face(
                [
                    pt(i, j, false),
                    pt(i + 1, j, false),
                    pt(i + 1, j + 1, false),
                    pt(i, j + 1, false),
                ],
                if j == 2 || j == 3 { OAK } else { CEDAR },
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
            let mut f = [
                pt(i, j, false),
                pt(i + 1, j, false),
                pt(i + 1, j, true),
                pt(i, j, true),
            ];
            if j == 0 {
                f.reverse();
            }
            k.face(f, GOLD);
        }
    }
    // Visible framework, open interior and seams of the cedar hull.
    for i in [2, 3, 4, 5, 6, 7, 8] {
        for j in 0..6 {
            let a = pt(i, j, true);
            let b = pt(i, j + 1, true);
            let r = 0.07;
            k.face(
                [
                    [a[0] - r, a[1] + 0.08, a[2]],
                    [b[0] - r, b[1] + 0.08, b[2]],
                    [b[0] + r, b[1] + 0.08, b[2]],
                    [a[0] + r, a[1] + 0.08, a[2]],
                ],
                GOLD,
            );
        }
    }
    for i in [3, 5, 7] {
        let x = xs[i];
        let r = width[i] * 0.85;
        k.block(
            [
                x - 0.15,
                x + 0.15,
                rim[i] - 0.4,
                rim[i] - 0.20,
                8. - r,
                8. + r,
            ],
            DARK,
        );
    }
}
fn blueprint(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.65, 0.8, 15.2], DARK);
    k.block([0.8, 15.2, 0.65, 4.7, 0.9, 15.1], OAK);
    k.block([0.45, 15.55, 4.7, 5.25, 0.5, 15.5], GOLD);
    k.block([0.65, 15.35, 5.25, 14.4, 1.2, 2.65], STEEL);
    k.block([0.95, 15.05, 5.55, 14.1, 2.65, 2.95], BLUE);
    k.block([1.35, 14.65, 6.0, 13.65, 2.95, 3.14], PAPER);
    // Original hull section diagram: curved hull ends, deck line, central
    // stern profile and station ribs rather than a generic map decal.
    let xs = [2., 3.0, 4.9, 7.8, 10.7, 12.8, 14.0];
    let top = [10.7, 11.35, 11.45, 11.45, 11.45, 11.35, 10.7];
    let bot = [10.7, 8.85, 8.2, 8.0, 8.2, 8.85, 10.7];
    for i in 0..6 {
        let a = xs[i];
        let b = xs[i + 1];
        k.face(
            [
                [a, bot[i], 3.17],
                [b, bot[i + 1], 3.17],
                [b, top[i + 1], 3.17],
                [a, top[i], 3.17],
            ],
            BLUE,
        );
        k.face(
            [
                [a, top[i] - 0.13, 3.2],
                [b, top[i + 1] - 0.13, 3.2],
                [b, top[i + 1] + 0.08, 3.2],
                [a, top[i] + 0.08, 3.2],
            ],
            DARK,
        );
    }
    for x in [4.9, 6.35, 7.8, 9.3, 10.7] {
        k.block([x - 0.09, x + 0.09, 8.25, 11.25, 3.2, 3.27], DARK);
    }
    k.block([7.72, 7.92, 11.35, 13.05, 3.17, 3.27], DARK);
    k.face(
        [
            [7.8, 11.7, 3.28],
            [9.45, 11.7, 3.28],
            [7.8, 12.8, 3.28],
            [7.8, 12.8, 3.28],
        ],
        BLUE,
    );
}
fn kits(k: &mut Kit<'_>) {
    k.block([0.7, 15.3, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.9, 15.1, 0.65, 6.4, 0.9, 15.1], OAK);
    k.block([0.5, 15.5, 6.4, 6.9, 0.5, 15.5], GOLD);
    k.block([0.9, 15.1, 6.9, 14.1, 1.0, 1.65], DARK);
    for x in [0.85, 7.7, 14.7] {
        k.block([x, x + 0.5, 6.9, 14.1, 1.65, 14.8], OAK);
    }
    k.block([0.5, 15.5, 14.1, 14.65, 0.6, 15.1], GOLD);
    for (i, c) in [GREEN, OAK].iter().enumerate() {
        let x = 1.5 + i as f32 * 7.0;
        k.block([x, x + 6.0, 1.5, 5.85, 2., 14.8], *c);
        k.block([x + 2.0, x + 4., 4.3, 4.65, 14.8, 15.1], PAPER);
    }
    for x in [4., 11.0] {
        k.block([x - 0.26, x + 0.26, 12.8, 13.6, 2.0, 5.1], GOLD);
        k.face(
            [
                [x - 2.1, 7.05, 5.35],
                [x + 2.1, 7.05, 5.35],
                [x + 1.5, 12.7, 5.35],
                [x - 1.5, 12.7, 5.35],
            ],
            CEDAR,
        );
        k.face(
            [
                [x - 2.9, 7.65, 5.4],
                [x - 1.2, 7.25, 5.4],
                [x - 1.1, 12.2, 5.4],
                [x - 2.1, 12.25, 5.4],
            ],
            OAK,
        );
        k.face(
            [
                [x + 1.2, 7.25, 5.4],
                [x + 2.9, 7.65, 5.4],
                [x + 2.1, 12.25, 5.4],
                [x + 1.1, 12.2, 5.4],
            ],
            OAK,
        );
    }
}
fn tools(k: &mut Kit<'_>) {
    k.block([0.55, 15.45, 0., 0.65, 0.6, 15.4], DARK);
    for x in [0.9, 14.4] {
        k.block([x, x + 0.6, 0.65, 5.8, 0.9, 15.1], OAK);
    }
    k.block([0.5, 15.5, 5.8, 6.35, 0.5, 15.5], CEDAR);
    // Source grey vise, two actual slender hand tools and right tool chest.
    k.block([0.95, 3.7, 6.35, 8.4, 3.0, 11.9], STEEL);
    k.block([1.2, 2.0, 8.4, 9.4, 3.1, 11.8], DARK);
    k.block([2.65, 3.45, 8.4, 9.4, 3.1, 11.8], DARK);
    k.block([0.8, 3.8, 7.0, 7.3, 12.0, 12.4], GOLD);
    k.block([4.4, 8.0, 6.35, 6.5, 2.4, 13.2], PAPER);
    k.face(
        [
            [4.65, 6.51, 10.9],
            [4.96, 6.51, 11.5],
            [7.55, 6.51, 4.2],
            [7.2, 6.51, 3.6],
        ],
        STEEL,
    );
    k.block([4.35, 4.95, 6.51, 6.8, 9.9, 12.6], OAK);
    k.face(
        [
            [8.3, 6.51, 11.9],
            [8.6, 6.51, 12.25],
            [10.75, 6.51, 4.15],
            [10.45, 6.51, 3.8],
        ],
        GOLD,
    );
    k.block([10.1, 11.25, 6.35, 7.0, 3.2, 4.8], DARK);
    k.block([11.65, 15.0, 6.35, 10.05, 2.1, 13.85], STEEL);
    for i in 0..3 {
        let y = 6.8 + i as f32 * 1.03;
        k.block([11.85, 14.8, y, y + 0.76, 13.85, 14.06], DARK);
        k.block([12.4, 14.2, y + 0.3, y + 0.44, 14.06, 14.2], PAPER);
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
            0 => hull(&mut k),
            1 => blueprint(&mut k),
            2 => kits(&mut k),
            _ => tools(&mut k),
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
    fn boatbuilder_keeps_cedar_read_and_original_walkable_tips() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthBoatBuilder")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            24
        );
        assert!(owns(p, 5, 7));
        assert!(owns(p, 16, 3));
        for (x, z) in [(2, 7), (7, 7), (4, 6), (5, 8), (8, 9), (8, 11), (9, 11)] {
            assert!(!owns(p, x, z));
        }
    }
}
