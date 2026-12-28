use super::*;
const OAK: Paint = [0.48, 0.28, 0.13];
const DARK: Paint = [0.18, 0.11, 0.08];
const HULL: Paint = [0.55, 0.20, 0.15];
const GOLD: Paint = [0.83, 0.57, 0.30];
const PALE: Paint = [0.91, 0.73, 0.48];
const STEEL: Paint = [0.34, 0.43, 0.44];
const BLUE: Paint = [0.16, 0.33, 0.38];
const RECTS: [([usize; 4], u8); 5] = [
    ([2, 2, 6, 4], b'D'),
    ([10, 2, 4, 2], b'D'),
    ([2, 6, 4, 2], b'B'),
    ([12, 6, 2, 2], b'B'),
    ([12, 8, 2, 2], b'D'),
];
fn source(p: &Plan) -> bool {
    p.map == "MnWcnDetroitShorecraftExchange"
        && p.bank == "house"
        && (p.width, p.height) == (16, 12)
        && RECTS.iter().all(|&([x, z, w, h], r)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x0a, r))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.11, 0., 16.], [0.63, 0.43, 0.24]);
    true
}
fn canoe(k: &mut Kit<'_>) {
    // The actual canoe-ribs lesson requires an open hull, visible ends,
    // cross ribs and supporting trestles, not a closed display cabinet.
    for x in [3.2, 11.0] {
        k.block([x, x + 1.8, 0.12, 0.9, 2.7, 13.3], DARK);
        for z in [3.6, 11.6] {
            k.block([x + 0.25, x + 1.55, 0.9, 3.1, z, z + 0.8], OAK);
        }
        k.block([x - 0.15, x + 1.95, 3.1, 3.62, 3.4, 12.6], GOLD);
    }
    let widths = [0.18, 1.9, 3.35, 4.55, 4.6, 4.55, 3.35, 1.9, 0.18];
    let xs = [0.65, 1.65, 3.25, 5.25, 8., 10.75, 12.75, 14.35, 15.35];
    let pt = |i: usize, s: f32, band: usize| {
        let (factor, y) = match band {
            0 => (0.48, 3.6),
            1 => (0.86, 4.4),
            2 => (1., 5.95),
            3 => (0.96, 6.25),
            4 => (0.89, 5.91),
            _ => (0.42, 4.0),
        };
        [
            xs[i],
            y + if i == 0 || i == 8 {
                1.25
            } else if i == 1 || i == 7 {
                0.45
            } else {
                0.
            },
            8. + s * widths[i] * factor,
        ]
    };
    for side in [-1., 1.] {
        for i in 0..8 {
            for (n, col) in [DARK, HULL, GOLD, PALE, OAK].into_iter().enumerate() {
                let q = [
                    pt(i, side, n),
                    pt(i + 1, side, n),
                    pt(i + 1, side, n + 1),
                    pt(i, side, n + 1),
                ];
                k.face(
                    if side > 0. {
                        q
                    } else {
                        [q[3], q[2], q[1], q[0]]
                    },
                    col,
                );
            }
        }
    }
    // Closed keel interior surface, actual wooden ribs and seats.
    for i in 0..8 {
        k.face(
            [
                pt(i, -1., 5),
                pt(i, 1., 5),
                pt(i + 1, 1., 5),
                pt(i + 1, -1., 5),
            ],
            OAK,
        );
    }
    for i in [2, 3, 4, 5, 6] {
        let x = xs[i];
        let w = widths[i];
        k.block(
            [x - 0.14, x + 0.14, 4.03, 4.24, 8. - w * 0.43, 8. + w * 0.43],
            PALE,
        );
        for side in [-1., 1.] {
            let z = 8. + side * w * 0.43;
            let za = 8. + side * w * 0.88;
            k.face(
                [
                    [x - 0.14, 4.24, z],
                    [x + 0.14, 4.24, z],
                    [x + 0.14, 5.92, za],
                    [x - 0.14, 5.92, za],
                ],
                PALE,
            );
        }
    }
    for x in [4.45, 11.55] {
        k.block([x - 0.45, x + 0.45, 5.5, 5.78, 4.25, 11.75], GOLD);
    }
    k.block([7.9, 8.1, 5.74, 6.06, 3.95, 12.05], PALE);
}
fn paddle(k: &mut Kit<'_>, x: f32) {
    k.block([x - 0.10, x + 0.10, 3.8, 10.5, 11.6, 12.05], PALE);
    k.block([x - 0.38, x + 0.38, 10.5, 10.8, 11.47, 12.18], PALE);
    let q = |s: f32, y: f32, z: f32| [x + s, y, z];
    let outline = [
        (-0.10, 4.4),
        (-0.47, 3.5),
        (-0.58, 1.9),
        (-0.39, 1.35),
        (0.39, 1.35),
        (0.58, 1.9),
        (0.47, 3.5),
        (0.10, 4.4),
    ];
    for i in 0..8 {
        let (a, b) = outline[i];
        let (c, d) = outline[(i + 1) % 8];
        k.face(
            [q(a, b, 12.15), q(c, d, 12.15), q(c, d, 11.7), q(a, b, 11.7)],
            OAK,
        );
        k.face(
            [
                q(0., 2.85, 12.15),
                q(a, b, 12.15),
                q(c, d, 12.15),
                q(0., 2.86, 12.15),
            ],
            GOLD,
        );
    }
}
fn rack(k: &mut Kit<'_>) {
    k.block([0.5, 15.5, 0.12, 0.9, 1.4, 14.8], OAK);
    k.block([0.8, 15.2, 0.9, 11.7, 9.1, 10.1], DARK);
    for x in [0.6, 14.7] {
        k.block([x, x + 0.7, 0.9, 12.3, 8.85, 14.2], OAK);
    }
    for y in [0.9, 5.5, 11.4] {
        k.block([0.5, 15.5, y, y + 0.55, 10.1, 12.9], GOLD);
    }
    for i in 0..6 {
        paddle(k, 1.7 + i as f32 * 2.5);
    }
}
fn table(k: &mut Kit<'_>) {
    for x in [0.8, 13.8] {
        for z in [1.5, 13.0] {
            k.block([x, x + 1.2, 0.12, 5.15, z, z + 1.0], DARK);
        }
    }
    k.block([0.5, 15.5, 4.7, 5.8, 0.9, 15.1], OAK);
    k.block([0.35, 15.65, 5.8, 6.25, 0.7, 15.3], GOLD);
}
fn tools(k: &mut Kit<'_>) {
    table(k);
    k.block([1.1, 4.1, 6.25, 6.7, 3.1, 7.2], STEEL);
    k.block([1.4, 3.8, 6.7, 7.9, 3.1, 3.6], BLUE);
    for x in [5.4, 10.9] {
        k.block([x, x + 0.92, 6.25, 10.3, 3.45, 5.2], DARK);
        k.block([x - 0.82, x + 1.75, 9.9, 10.8, 3.1, 5.55], STEEL);
        k.block([x + 1.55, x + 2.0, 6.25, 6.7, 8.3, 12.3], OAK);
        k.block([x + 1.1, x + 2.45, 6.7, 7.2, 10.8, 12.5], STEEL);
    }
}
fn rope(k: &mut Kit<'_>) {
    k.block([0.6, 15.4, 0.12, 3.2, 0.6, 15.4], OAK);
    k.block([0.35, 15.65, 3.2, 3.65, 0.35, 15.65], GOLD);
    for i in 0..5 {
        let r = 4.8 - i as f32 * 0.75;
        let y = 3.7 + i as f32 * 0.24;
        k.ring(
            [8., 7.6],
            &[
                (r - 0.28, y, GOLD),
                (r, y + 0.22, PALE),
                (r - 0.28, y + 0.45, GOLD),
                (r - 0.50, y + 0.22, OAK),
                (r - 0.28, y, GOLD),
            ],
        );
    }
    k.block([7.6, 8.2, 3.67, 4.1, 7.5, 13.8], PALE);
}
fn terminal(k: &mut Kit<'_>) {
    table(k);
    k.block([6.1, 9.9, 6.25, 6.8, 8.0, 12.5], STEEL);
    k.block([7.1, 8.9, 6.8, 8.05, 9.1, 10.7], DARK);
    k.block([3.15, 12.85, 8.0, 12.6, 5.0, 10.6], STEEL);
    k.block([3.6, 12.4, 8.5, 12.12, 10.6, 10.85], DARK);
    k.block([4.1, 11.9, 9.0, 11.7, 10.85, 10.98], BLUE);
    for x in [5.1, 6.4, 7.7, 9., 10.3] {
        k.block([x, x + 0.62, 9.5, 10.1, 10.98, 11.06], PALE);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &(r, role)) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, role, r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => canoe(&mut k),
            1 => rack(&mut k),
            2 => tools(&mut k),
            3 => rope(&mut k),
            _ => terminal(&mut k),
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
    fn exact_shorecraft_has_48_native_fixture_cells_and_unclaimed_drill_marks() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnWcnDetroitShorecraftExchange")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            48
        );
        for (x, z) in [(6, 8), (6, 6), (9, 6), (9, 8)] {
            assert!(!owns(p, x, z));
        }
        assert!(owns(p, 7, 5) && owns(p, 11, 3));
    }
}
