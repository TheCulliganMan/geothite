use super::*;
const OAK: Paint = [0.48, 0.28, 0.16];
const DARK: Paint = [0.14, 0.10, 0.09];
const GOLD: Paint = [0.72, 0.48, 0.26];
const PAPER: Paint = [0.91, 0.83, 0.61];
const STONE: Paint = [0.69, 0.57, 0.40];
const RUST: Paint = [0.63, 0.31, 0.18];
const BLUE: Paint = [0.21, 0.47, 0.56];
const GREEN: Paint = [0.32, 0.49, 0.23];
const STEEL: Paint = [0.42, 0.49, 0.47];
const RECTS: [([usize; 4], u16); 6] = [
    ([4, 6, 2, 2], 0x42),
    ([10, 6, 2, 2], 0x54),
    ([16, 2, 2, 2], 0x0a),
    ([18, 2, 2, 2], 0x0a),
    ([16, 6, 2, 2], 0x0a),
    ([18, 6, 4, 2], 0x0a),
];
fn source(p: &Plan) -> bool {
    p.map == "MnMankatoCampusHall"
        && p.bank == "mn_home_house_duluthquarrypractice"
        && (p.width, p.height) == (24, 12)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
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
    k.block(
        [0., 16., 0., 0.08, 0., 16.],
        if k.plot.x < 14 {
            OAK
        } else {
            [0.57, 0.64, 0.58]
        },
    );
    true
}
fn case(k: &mut Kit<'_>) {
    k.block([0.55, 15.45, 0., 0.8, 0.6, 15.4], DARK);
    k.block([0.8, 15.2, 0.8, 5.2, 0.9, 15.1], OAK);
    k.block([0.35, 15.65, 5.2, 5.75, 0.45, 15.55], GOLD);
    k.block([1.0, 15., 5.75, 5.92, 1.1, 14.9], DARK);
    for x in [0.95, 14.65] {
        k.block([x, x + 0.4, 5.92, 7.0, 1.1, 14.9], GOLD);
    }
}
fn strata(k: &mut Kit<'_>) {
    case(k);
    // Irregular river-deposited sediment terraces from the actual
    // strata exhibit; each bed is a thick physical sandstone/clay layer.
    let hs = [
        [0.0, 0.24, -0.10, 0.16, -0.06],
        [0.15, -0.12, 0.25, -0.09, 0.11],
        [0.06, 0.16, -0.10, 0.21, -0.04],
        [0.15, -0.05, 0.17, -0.11, 0.12],
        [0.0, 0.15, -0.14, 0.25, 0.05],
    ];
    let xs = [2.1, 4.8, 8.0, 11.2, 13.9];
    let zs = [2.4, 4.5, 6.8, 9.2, 11.6, 13.5];
    for j in 0..5 {
        let y = 5.92 + j as f32 * 0.68;
        let c = [RUST, STONE, DARK, GOLD, STONE][j];
        for i in 0..4 {
            let a = [xs[i], y + hs[j][i], zs[j]];
            let b = [xs[i + 1], y + hs[j][i + 1], zs[j]];
            let c0 = [xs[i + 1], y + 0.61 + hs[j][i + 1], zs[j + 1]];
            let d = [xs[i], y + 0.61 + hs[j][i], zs[j + 1]];
            k.face([a, b, c0, d], c);
            k.face([[a[0], 5.92, a[2]], [b[0], 5.92, b[2]], b, a], c);
        }
    }
    for j in 0..9 {
        let x = 2.6 + (j * 17 % 10) as f32;
        let z = 5.15 + (j % 3) as f32 * 0.65;
        k.ring(
            [x, z],
            &[
                (0.15, 6.65, DARK),
                (0.30, 6.82, STONE),
                (0.20, 7.03, STONE),
                (0., 7.05, PAPER),
            ],
        );
    }
}
fn fossil(k: &mut Kit<'_>) {
    case(k);
    // The native coiled shell fossil lies in a shallow tray beside a
    // separate angular stone, with an original label at the front.
    let mut last = [5.9, 6.0];
    for i in 0..45 {
        let a = i as f32 * std::f32::consts::TAU / 22.;
        let r = 0.30 + 3.5 * i as f32 / 44.;
        let x = 5.9 + r * a.cos();
        let z = 6.4 + r * a.sin();
        let rad = 0.19 + 0.45 * i as f32 / 44.;
        k.ring(
            [x, z],
            &[
                (rad, 5.92, STONE),
                (rad * 1.12, 6.24, GOLD),
                (rad * 0.83, 6.62, STONE),
                (0., 6.75, PAPER),
            ],
        );
        if i > 0 {
            let dx = x - last[0];
            let dz = z - last[1];
            let l = (dx * dx + dz * dz).sqrt();
            let n = [-dz / l * rad * 0.45, dx / l * rad * 0.45];
            k.face(
                [
                    [last[0] - n[0], 6.36, last[1] - n[1]],
                    [last[0] + n[0], 6.36, last[1] + n[1]],
                    [x + n[0], 6.36, z + n[1]],
                    [x - n[0], 6.36, z - n[1]],
                ],
                STONE,
            );
        }
        last = [x, z];
    }
    let ring = [
        [10., 3.7],
        [12.75, 4.2],
        [14.0, 6.1],
        [13.0, 9.3],
        [10.5, 9.8],
        [9.7, 6.5],
    ];
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        k.face(
            [
                [a[0], 5.92, a[1]],
                [b[0], 5.92, b[1]],
                [12.0, 8.25, 6.6],
                [12.0, 8.25, 6.61],
            ],
            if i % 2 == 0 { STONE } else { RUST },
        );
    }
    k.block([3.4, 12.6, 5.92, 6.18, 12.2, 13.8], PAPER);
    for x in [4.2, 6.5, 8.7, 10.9] {
        k.block([x, x + 1.25, 6.18, 6.23, 12.85, 13.1], DARK);
    }
}
fn chart(k: &mut Kit<'_>) {
    case(k);
    // Original cross section of a river valley, recognizable contours and
    // blue channel under the classroom's existing Geology read face.
    k.block([1.6, 14.4, 5.92, 6.06, 1.65, 14.35], PAPER);
    let pts = [
        [2.0, 8.0],
        [4.5, 7.15],
        [6.8, 10.6],
        [9.1, 11.1],
        [11.4, 7.3],
        [14., 6.5],
    ];
    for i in 0..pts.len() - 1 {
        let a = pts[i];
        let b = pts[i + 1];
        k.face(
            [
                [a[0], 6.13, a[1]],
                [a[0], 6.13, 13.8],
                [b[0], 6.13, 13.8],
                [b[0], 6.13, b[1]],
            ],
            STONE,
        );
        k.face(
            [
                [a[0], 6.17, a[1] + 0.35],
                [b[0], 6.17, b[1] + 0.35],
                [b[0], 6.17, b[1] + 0.60],
                [a[0], 6.17, a[1] + 0.60],
            ],
            GREEN,
        );
    }
    k.block([6.15, 10.15, 6.17, 6.25, 10.82, 11.37], BLUE);
    for (x, z) in [(3.5, 7.0), (8.0, 10.4), (12.6, 7.0)] {
        k.block([x - 0.08, x + 0.08, 6.25, 6.75, z - 0.08, z + 0.08], DARK);
        k.block([x - 0.21, x + 0.21, 6.75, 6.92, z - 0.28, z + 0.28], GOLD);
    }
}
fn files(k: &mut Kit<'_>) {
    k.block([0.7, 15.3, 0., 0.8, 0.8, 15.2], DARK);
    k.block([0.9, 15.1, 0.8, 13.8, 0.95, 14.7], OAK);
    k.block([0.5, 15.5, 13.8, 14.4, 0.65, 15.35], GOLD);
    k.block([1.3, 14.7, 7.1, 13.5, 14.7, 14.93], DARK);
    for i in 0..6 {
        let x = 1.65 + i as f32 * 2.15;
        let c = [BLUE, STONE, GREEN, RUST, GOLD, PAPER][i];
        k.block(
            [x, x + 1.75, 7.4, 12.85 + (i % 2) as f32 * 0.4, 14.93, 15.24],
            c,
        );
        k.block([x + 0.1, x + 1.65, 7.7, 8.0, 15.24, 15.32], PAPER);
    }
    for (a, b) in [(1.3, 7.7), (8.3, 14.7)] {
        k.block([a, b, 1.4, 6.55, 14.7, 14.93], DARK);
        k.block([a + 0.23, b - 0.23, 1.65, 6.3, 14.93, 15.18], OAK);
        let x = (a + b) * 0.5;
        k.block([x - 0.7, x + 0.7, 4.6, 5.1, 15.18, 15.34], GOLD);
    }
}
fn bench(k: &mut Kit<'_>) {
    for x in [1.15, 13.2] {
        for z in [1.7, 13.0] {
            k.block([x, x + 1.05, 0., 4.4, z, z + 0.9], OAK);
        }
    }
    k.block([0.9, 15.1, 4.4, 5.15, 1.3, 14.7], GOLD);
    for x in [1.15, 13.2] {
        k.block([x, x + 0.75, 5.15, 11.7, 1.3, 2.35], OAK);
    }
    for y in [6.6, 8.75, 10.9] {
        k.block([1.0, 15.0, y, y + 0.65, 1.45, 2.48], GOLD);
    }
}
fn lab(k: &mut Kit<'_>) {
    for x in [0.9, 5.2, 10.1, 13.9] {
        for z in [1.4, 13.1] {
            k.block([x, x + 0.72, 0., 6.2, z, z + 0.8], OAK);
        }
    }
    k.block([0.5, 15.5, 6.2, 6.75, 0.8, 15.2], OAK);
    k.block([0.35, 15.65, 6.75, 7.15, 0.55, 15.45], GOLD);
    // Open field-note ledger, two sample trays, and real loupe.
    k.block([0.9, 5.2, 7.15, 7.38, 2.8, 11.7], DARK);
    for side in [-1., 1.] {
        let p = |x: f32, z: f32, d: f32| [3.05 + side * x, 7.38 + 0.12 * x + d, z];
        let mut q = [
            p(0.05, 3.05, 0.),
            p(0.05, 11.45, 0.),
            p(1.92, 11.45, 0.),
            p(1.92, 3.05, 0.),
        ];
        if side < 0. {
            q.reverse();
        }
        k.face(q, PAPER);
        for j in 0..5 {
            let z = 3.7 + j as f32 * 1.4;
            let mut q = [
                p(0.25, z, 0.04),
                p(0.25, z + 0.15, 0.04),
                p(1.65, z + 0.15, 0.04),
                p(1.65, z, 0.04),
            ];
            if side < 0. {
                q.reverse();
            }
            k.face(q, OAK);
        }
    }
    for x in [6.0, 9.45] {
        k.block([x, x + 2.85, 7.15, 7.30, 3.0, 11.6], STEEL);
        for z in [3.0, 11.15] {
            k.block([x, x + 2.85, 7.30, 7.68, z, z + 0.45], DARK);
        }
        for a in [x, x + 2.5] {
            k.block([a, a + 0.35, 7.30, 7.68, 3.0, 11.6], DARK);
        }
        for i in 0..3 {
            k.ring(
                [x + 0.75 + i as f32 * 0.65, 5.0 + i as f32 * 2.1],
                &[
                    (0.3, 7.3, STONE),
                    (0.51, 7.65, RUST),
                    (0.38, 7.95, STONE),
                    (0., 8.0, GOLD),
                ],
            );
        }
    }
    k.ring(
        [13.85, 5.45],
        &[
            (1.05, 7.15, DARK),
            (1.05, 7.45, GOLD),
            (0.78, 7.55, STEEL),
            (0.64, 7.45, BLUE),
            (0., 7.45, BLUE),
        ],
    );
    k.block([13.75, 14.0, 7.15, 7.5, 6.4, 11.55], DARK);
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &(r, _)) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => strata(&mut k),
            1 => fossil(&mut k),
            2 => chart(&mut k),
            3 => files(&mut k),
            4 => bench(&mut k),
            _ => lab(&mut k),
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
    fn campus_geology_has_exact_source_receipts_and_preserved_note_visitor() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMankatoCampusHall")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(owns(p, 16, 3));
        assert!(!owns(p, 18, 4));
    }
}
