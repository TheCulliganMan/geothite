use super::*;
const DARK: Paint = [0.14, 0.14, 0.11];
const OAK: Paint = [0.54, 0.33, 0.17];
const GOLD: Paint = [0.76, 0.53, 0.28];
const PAPER: Paint = [0.91, 0.87, 0.65];
const STEEL: Paint = [0.40, 0.54, 0.56];
const BLUE: Paint = [0.24, 0.43, 0.56];
const GREEN: Paint = [0.32, 0.49, 0.20];
const LEAF: Paint = [0.24, 0.39, 0.16];
const PINK: Paint = [0.79, 0.39, 0.50];
const RECTS: [([usize; 4], u16); 6] = [
    ([12, 2, 4, 2], 0x0a),
    ([16, 2, 2, 2], 0x0a),
    ([14, 6, 4, 2], 0x0a),
    ([4, 4, 2, 1], 0x2d),
    ([2, 8, 2, 1], 0x2d),
    ([8, 8, 2, 1], 0x2d),
];
fn source(p: &Plan) -> bool {
    p.map == "MnMankatoPrairieLab"
        && p.bank == "mn_home_house_minneapolisgreenhouse"
        && (p.width, p.height) == (20, 12)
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
        if k.plot.x >= 12 {
            [0.60, 0.66, 0.60]
        } else {
            [0.75, 0.59, 0.33]
        },
    );
    true
}
fn bench(k: &mut Kit<'_>, c: Paint) {
    k.block([0.5, 15.5, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.75, 15.25, 0.65, 5.6, 0.9, 15.1], c);
    k.block([0.35, 15.65, 5.6, 6.1, 0.45, 15.55], GOLD);
    for x in [0.95, 4.7, 8.45, 12.2] {
        k.block([x, x + 2.85, 1.4, 4.8, 15.1, 15.35], DARK);
        k.block([x + 0.18, x + 2.67, 1.65, 4.55, 15.35, 15.5], c);
        k.block([x + 0.82, x + 2.03, 3.35, 3.65, 15.5, 15.75], PAPER);
    }
}
fn gauges(k: &mut Kit<'_>) {
    // Three original pale climate gauges, not identical generic terminals.
    // Distinct needle orientations and raised bezels for the real seed lab.
    bench(k, STEEL);
    // The console spans four tiles. Give the three gauge faces room
    // above their controls, keeping the bank entirely on the worktop.
    let start = k.mesh.solid.positions.len();
    k.block([0.55, 15.45, 6.1, 13.6, 1.2, 2.85], BLUE);
    k.block([0.8, 15.2, 6.4, 13.3, 2.85, 3.15], STEEL);
    for (cx, angle) in [(3.1, 0.65f32), (8., 1.7), (12.9, 2.5)] {
        let c = [cx, 10.0];
        let z = 3.15;
        let n = 24;
        for i in 0..n {
            let a = i as f32 * std::f32::consts::TAU / n as f32;
            let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
            let p = |r: f32, t: f32, zz: f32| [c[0] + r * t.cos(), c[1] + r * t.sin(), zz];
            k.face(
                [
                    p(2.15, a, z),
                    p(2.15, b, z),
                    p(1.85, b, z + 0.16),
                    p(1.85, a, z + 0.16),
                ],
                DARK,
            );
            k.face(
                [
                    p(1.85, a, z + 0.16),
                    p(1.85, b, z + 0.16),
                    [c[0], c[1], z + 0.17],
                    [c[0], c[1], z + 0.17],
                ],
                PAPER,
            );
            if i % 4 == 0 {
                k.face(
                    [
                        p(1.4, a, z + 0.2),
                        p(1.76, a, z + 0.2),
                        p(1.76, a + 0.09, z + 0.2),
                        p(1.4, a + 0.09, z + 0.2),
                    ],
                    BLUE,
                );
            }
        }
        // Face the lens. Use perpendicular offsets so vertical needles
        // and diagonal ones have the same width at the room camera.
        let tip = [cx + angle.cos() * 1.44, c[1] + angle.sin() * 1.44];
        let (dx, dy) = (-angle.sin() * 0.14, angle.cos() * 0.14);
        k.face(
            [
                [cx - dx, c[1] - dy, z + 0.28],
                [tip[0] - dx, tip[1] - dy, z + 0.28],
                [tip[0] + dx, tip[1] + dy, z + 0.28],
                [cx + dx, c[1] + dy, z + 0.28],
            ],
            [0.68, 0.06, 0.02],
        );
        k.block([cx - 0.23, cx + 0.23, 9.77, 10.23, z + 0.2, z + 0.34], DARK);
        k.block([cx - 0.42, cx + 0.42, 7.0, 7.55, 3.15, 3.6], DARK);
    }
    let base = k.point([0., 6.1, 0.])[1];
    for [_, y, _] in &mut k.mesh.solid.positions[start..] {
        *y = base + (*y - base) * 2.75;
    }
    for (x, tint) in [(3.1, GREEN), (8., GOLD), (12.9, BLUE)] {
        k.block([x - 2.1, x + 2.1, 6.1, 6.8, 4.3, 12.9], DARK);
        k.block([x - 1.86, x + 1.86, 6.8, 7., 4.8, 9.1], tint);
        for i in 0..3 {
            let a = x - 1.58 + i as f32 * 1.21;
            k.block([a, a + 0.81, 6.8, 7.12, 10.3, 12.], PAPER);
        }
    }
}
fn region_map(k: &mut Kit<'_>) {
    bench(k, OAK);
    let start = k.mesh.solid.positions.len();
    k.block([0.65, 15.35, 6.1, 14.4, 1.25, 2.6], DARK);
    k.block([0.9, 15.1, 6.4, 14.1, 2.6, 2.95], GOLD);
    k.block([1.45, 14.55, 6.95, 13.55, 2.95, 3.15], [0.40, 0.65, 0.71]);
    let valley = [
        (2.3, 11.8),
        (4.5, 10.55),
        (6.8, 9.3),
        (8.8, 8.1),
        (10.9, 9.9),
        (13.9, 11.6),
    ];
    for pair in valley.windows(2) {
        let (a, b) = pair[0];
        let (c, d) = pair[1];
        k.face(
            [[a, 7.03, 3.18], [c, 7.03, 3.18], [c, d, 3.18], [a, b, 3.18]],
            PAPER,
        );
    }
    for (x, y) in [
        (3.1, 12.7),
        (4.8, 11.1),
        (7., 10.),
        (10.8, 10.7),
        (12.2, 12.5),
    ] {
        k.block([x - 0.2, x + 0.2, y - 0.2, y + 0.2, 3.15, 3.37], DARK);
    }
    let base = k.point([0., 6.1, 0.])[1];
    for [_, y, _] in &mut k.mesh.solid.positions[start..] {
        *y = base + (*y - base) * 2.;
    }
    k.block([2., 11., 6.1, 6.47, 5., 13.], PAPER);
    for z in [6., 8., 10.] {
        k.block([3., 9., 6.47, 6.57, z, z + 0.3], BLUE);
    }
    k.block([12., 12.6, 6.1, 6.6, 5., 12.], OAK);
}
fn sample_table(k: &mut Kit<'_>) {
    bench(k, OAK);
    for i in 0..4 {
        let x = 0.75 + i as f32 * 3.7;
        k.block([x, x + 3.35, 6.1, 6.37, 2.8, 13.0], DARK);
        k.block([x + 0.12, x + 3.23, 6.37, 6.57, 3.0, 12.8], GOLD);
        k.block([x + 0.35, x + 3., 6.57, 6.72, 3.35, 12.45], PAPER);
        for j in 0..4 {
            let z = 4.1 + j as f32 * 1.75;
            k.block([x + 0.65, x + 2.7, 6.72, 6.77, z, z + 0.13], DARK);
        }
    }
}
fn flower(k: &mut Kit<'_>) {
    // The actual pink plant at the right of each seed/press station.
    k.ring(
        [12., 8.2],
        &[
            (2.25, 0., DARK),
            (2.4, 0.55, OAK),
            (2.75, 2.85, OAK),
            (2.85, 3.2, GOLD),
            (2.25, 3.25, DARK),
            (0., 3.25, DARK),
        ],
    );
    k.block([11.9, 12.1, 3.25, 6.3, 8.1, 8.3], LEAF);
    for (x, z) in [(10.7, 7.4), (13.4, 8.9), (12.6, 6.8)] {
        k.face(
            [
                [12., 4.35, 8.2],
                [x - 0.35, 3.95, z - 0.15],
                [x, 4.55, z],
                [x + 0.35, 4.0, z + 0.15],
            ],
            GREEN,
        );
    }
    for (x, z) in [(11.5, 7.8), (12.5, 7.7), (11.3, 8.7), (12.55, 8.75)] {
        k.ring(
            [x, z],
            &[
                (0.62, 5.9, PINK),
                (0.82, 6.25, PINK),
                (0.73, 6.55, PINK),
                (0.35, 6.7, PINK),
                (0., 6.7, PINK),
            ],
        );
    }
    k.ring(
        [12., 8.2],
        &[(0.38, 6.55, GOLD), (0.43, 6.78, GOLD), (0., 6.78, GOLD)],
    );
}
fn specimen(k: &mut Kit<'_>, kind: usize) {
    // Three exact story samples: the press, dry sand and wet mud. Source
    // right-hand flower is preserved as a real plant on its own half.
    k.block([0.7, 7.8, 0., 0.6, 2.0, 14.0], DARK);
    k.block([0.95, 7.55, 0.6, 5.4, 2.2, 13.8], OAK);
    k.block([0.55, 7.95, 5.4, 5.9, 1.9, 14.1], GOLD);
    k.block([1.35, 7.15, 1.4, 4.5, 13.8, 14.0], DARK);
    k.block([1.6, 6.9, 1.65, 4.25, 14.0, 14.2], OAK);
    k.block([3.4, 5.15, 3.0, 3.3, 14.2, 14.45], GOLD);
    if kind == 0 {
        // A shallow herbarium press with oak slats and its pale leaf paper.
        k.block([1.25, 7.35, 5.9, 6.25, 3.1, 12.9], DARK);
        k.block([1.5, 7.1, 6.25, 6.47, 3.4, 12.6], PAPER);
        k.face(
            [
                [2.5, 6.49, 6.],
                [3.55, 6.49, 10.],
                [5.8, 6.49, 9.0],
                [5.1, 6.49, 5.2],
            ],
            GREEN,
        );
        for z in [3.2, 11.95] {
            k.block([1.2, 7.4, 6.47, 6.7, z, z + 0.9], OAK);
        }
    } else {
        let c = if kind == 1 {
            [0.76, 0.65, 0.39]
        } else {
            [0.32, 0.25, 0.20]
        };
        k.block([1.18, 7.38, 5.9, 6.2, 3.2, 12.8], DARK);
        k.block([1.4, 7.15, 6.2, 6.55, 3.5, 12.5], c);
        for i in 0..9 {
            let x = 1.8 + (i * 7 % 8) as f32 * 0.62;
            let z = 4.15 + i as f32 * 0.83;
            k.ring(
                [x, z],
                &[
                    (0.18, 6.55, c),
                    (0.30, 6.64, if kind == 1 { GOLD } else { DARK }),
                    (0., 6.72, c),
                ],
            );
        }
    }
    flower(k);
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
            0 => gauges(&mut k),
            1 => region_map(&mut k),
            2 => sample_table(&mut k),
            _ => specimen(&mut k, i - 3),
        }
        // Lift the old low drawers to counter height. Keep instruments
        // at the same size on top of the work surface.
        let height = k.scale[1];
        for [_, y, _] in &mut k.mesh.solid.positions[start..] {
            *y += (*y * 0.69).min(4.2 * height);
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
    fn prairie_lab_preserves_all_three_story_sample_faces_and_tutor() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMankatoPrairieLab")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            26
        );
        for (x, z) in [(2, 8), (3, 8), (8, 8), (9, 8), (4, 4), (5, 4), (12, 3)] {
            assert!(owns(p, x, z));
        }
        for (x, z) in [(5, 5), (4, 11), (5, 11), (4, 10), (3, 9), (8, 9)] {
            assert!(!owns(p, x, z));
        }
    }
}
