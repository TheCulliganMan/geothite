use super::*;
const STONE: Paint = [0.75, 0.66, 0.49];
const PALE: Paint = [0.89, 0.83, 0.65];
const DARK: Paint = [0.17, 0.10, 0.075];
const OAK: Paint = [0.49, 0.28, 0.13];
const GOLD: Paint = [0.82, 0.57, 0.26];
const BLUE: Paint = [0.23, 0.46, 0.58];
const TEAL: Paint = [0.17, 0.38, 0.36];
const PAPER: Paint = [0.95, 0.85, 0.64];
const RECTS: [[usize; 4]; 12] = [
    [30, 2, 4, 2],
    [18, 6, 4, 2],
    [24, 6, 4, 2],
    [32, 6, 2, 2],
    [4, 10, 4, 2],
    [10, 10, 4, 2],
    [18, 10, 4, 2],
    [32, 10, 2, 2],
    [4, 18, 4, 2],
    [30, 18, 4, 2],
    [16, 20, 6, 4],
    [32, 22, 4, 2],
];
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulCapitolHall"
        && p.bank == "facility"
        && (p.width, p.height) == (40, 26)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((2, b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], STONE);
    true
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !source(p) || p.cell(k.plot.x, k.plot.z) != Some((2, b'W')) {
        return false;
    }
    let x = k.plot.x;
    let z = k.plot.z;
    if z >= 2 {
        let h = if z >= 24 { 2.6 } else { 6.5 };
        k.block([0., 16., 0., h - 0.62, 0., 16.], STONE);
        k.block([0., 16., h - 0.62, h, 0., 16.], GOLD);
        return true;
    }
    let h = if z == 0 { 32.5 } else { 26.3 };
    k.block([0., 16., 0., h, 0., 15.2], STONE);
    k.block([0., 16., h - 0.82, h, 0., 16.], GOLD);
    if z == 1 {
        k.block([0.55, 15.45, 4.2, 24.15, 15.2, 15.48], DARK);
        k.block([0.85, 15.15, 4.55, 23.8, 15.48, 15.65], OAK);
        if (18..22).contains(&x) || (24..28).contains(&x) || (34..38).contains(&x) {
            let a = [
                [2.1, 5.5],
                [2.1, 19.3],
                [5.5, 23.],
                [10.5, 23.],
                [13.9, 19.3],
                [13.9, 5.5],
            ];
            for i in 0..a.len() {
                let j = (i + 1) % a.len();
                let p = |i: usize| [a[i][0], a[i][1], 15.76];
                k.face([[8., 13., 15.76], p(j), p(i), [8., 13.01, 15.76]], BLUE);
            }
            k.block([7.72, 8.28, 5.5, 22.8, 15.76, 15.92], DARK);
            k.block([2.2, 13.8, 13.2, 13.55, 15.76, 15.92], OAK);
        } else {
            k.front([1.1, 14.9, 4.9, 23.35, 15.73]);
        }
        k.block([0.6, 15.4, 3.5, 4.2, 15.2, 15.98], GOLD);
    }
    true
}
fn bench(k: &mut Kit<'_>, double: bool) {
    let zs: Vec<(f32, f32)> = if double {
        vec![(0.9, 7.3), (8.9, 15.3)]
    } else {
        vec![(1.2, 14.8)]
    };
    for (a, b) in zs {
        for x in [0.9, 7.5, 13.8] {
            k.block([x, x + 1.15, 0., 4.6, a + 0.45, a + 1.4], OAK);
            k.block([x, x + 1.15, 0., 4.6, b - 1.4, b - 0.45], OAK);
        }
        k.block([0.7, 15.3, 4.6, 5.25, a + 0.3, b - 0.3], GOLD);
        for (x, y) in [(1.0, 7.78), (8.22, 15.)] {
            k.block([x, y, 5.25, 6.2, a + 0.5, b - 0.55], BLUE);
            k.block([x + 0.12, y - 0.12, 6.2, 6.35, a + 0.68, b - 0.75], TEAL);
            k.block([x, y, 6.35, 8.2, a + 0.3, a + 0.9], OAK);
            k.block([x + 0.11, y - 0.11, 6.5, 8.0, a + 0.9, a + 1.05], BLUE);
        }
    }
}
fn desk(k: &mut Kit<'_>, kind: usize) {
    k.block([0.55, 15.45, 0., 0.9, 0.65, 15.35], DARK);
    k.block([0.8, 15.2, 0.9, 6.4, 0.9, 14.8], OAK);
    k.block([0.4, 15.6, 6.4, 7.05, 0.55, 15.45], GOLD);
    for (a, b) in [(1.1, 7.7), (8.3, 14.9)] {
        k.block([a, b, 1.3, 5.9, 14.8, 14.99], DARK);
        k.block([a + 0.22, b - 0.22, 1.55, 5.65, 14.99, 15.2], OAK);
        let x = (a + b) * 0.5;
        k.block([x - 0.8, x + 0.8, 4.55, 4.95, 15.2, 15.39], GOLD);
    }
    for i in 0..5 {
        let x = 1.6 + i as f32 * 1.0;
        let c = [OAK, BLUE, TEAL, GOLD, PAPER][i];
        k.block(
            [x, x + 0.82, 7.05, 10.0 + (i % 2) as f32 * 0.4, 2.35, 5.3],
            c,
        );
        k.block([x + 0.08, x + 0.74, 7.3, 7.6, 5.3, 5.4], PAPER);
    }
    let x = 11.;
    k.block([x - 2.9, x + 2.9, 7.05, 7.35, 6.35, 11.9], DARK);
    for side in [-1., 1.] {
        let p = |a: f32, z: f32, d: f32| [x + side * a, 7.35 + 0.12 * a + d, z];
        let mut q = [
            p(0.06, 6.55, 0.),
            p(0.06, 11.6, 0.),
            p(2.6, 11.6, 0.),
            p(2.6, 6.55, 0.),
        ];
        if side < 0. {
            q.reverse();
        }
        k.face(q, PAPER);
        for i in 0..5 {
            let z = 7.0 + i as f32 * 0.85;
            let mut q = [
                p(0.32, z, 0.05),
                p(0.32, z + 0.13, 0.05),
                p(2.2, z + 0.13, 0.05),
                p(2.2, z, 0.05),
            ];
            if side < 0. {
                q.reverse();
            }
            k.face(q, OAK);
        }
    }
    if kind == 0 || kind == 4 {
        k.ring(
            [12., 3.1],
            &[
                (0.7, 7.05, DARK),
                (0.7, 7.4, GOLD),
                (0.2, 7.65, GOLD),
                (0.16, 10.9, GOLD),
                (1.1, 11.1, PAPER),
                (0.52, 12.2, GOLD),
                (0., 12.2, PAPER),
            ],
        );
    }
    if kind == 11 {
        for x in [3.0, 6.0] {
            k.ring(
                [x, 11.1],
                &[
                    (0.75, 7.05, DARK),
                    (0.9, 7.3, BLUE),
                    (0.95, 8.5, TEAL),
                    (0.55, 9.2, BLUE),
                    (0.34, 9.5, BLUE),
                    (0., 9.5, DARK),
                ],
            );
        }
    }
}
fn chamber(k: &mut Kit<'_>) {
    // The large source COUNCIL CHAMBER exhibit is a scale model of the
    // Capitol's domed central rotunda and two wings, not giant generic
    // pillars in the hall. Its real footprint is the 6×4 blocked source.
    k.block([0.35, 15.65, 0., 1.1, 0.45, 15.55], DARK);
    k.block([0.6, 15.4, 1.1, 6.0, 0.8, 15.2], OAK);
    k.block([0.35, 15.65, 6.0, 6.65, 0.45, 15.55], GOLD);
    k.block([0.85, 15.15, 6.65, 7.3, 1.3, 13.5], STONE);
    k.block([1.12, 14.88, 7.3, 7.8, 1.6, 13.15], PALE);
    for (a, b) in [(1.35, 5.25), (10.75, 14.65)] {
        k.block([a, b, 7.8, 13.2, 3.1, 10.6], STONE);
        k.block([a - 0.12, b + 0.12, 13.2, 13.55, 2.9, 10.8], PALE);
        let c = (a + b) * 0.5;
        let top = 15.25;
        k.face(
            [
                [a - 0.12, 13.55, 2.9],
                [a - 0.12, 13.55, 10.8],
                [c, top, 10.8],
                [c, top, 2.9],
            ],
            OAK,
        );
        k.face(
            [
                [c, top, 2.9],
                [c, top, 10.8],
                [b + 0.12, 13.55, 10.8],
                [b + 0.12, 13.55, 2.9],
            ],
            OAK,
        );
        for i in 0..5 {
            let x = a + 0.25 + i as f32 * (b - a - 0.5) / 5.;
            k.block([x, x + 0.28, 9.0, 12.4, 10.6, 10.75], DARK);
            k.block([x + 0.04, x + 0.24, 9.1, 12.3, 10.75, 10.8], BLUE);
        }
    }
    k.block([5.0, 11.0, 7.8, 14.4, 2.6, 11.4], STONE);
    k.block([4.85, 11.15, 14.4, 14.9, 2.4, 11.6], PALE);
    // The dome's true elliptical shape compensates for the group width.
    let profile = [
        (2.45, 14.9),
        (2.45, 15.45),
        (2.28, 16.4),
        (1.91, 18.0),
        (1.5, 19.35),
        (1.05, 20.4),
        (0.45, 21.0),
        (0.0, 21.2),
    ];
    for p in profile.windows(2) {
        let at = |r: f32, y: f32, i: usize| {
            let a = i as f32 * std::f32::consts::TAU / 40.;
            [8. + r * a.cos(), y, 7. + r * 1.38 * a.sin()]
        };
        for i in 0..40 {
            let mut q = [
                at(p[0].0, p[0].1, i),
                at(p[1].0, p[1].1, i),
                at(p[1].0, p[1].1, i + 1),
                at(p[0].0, p[0].1, i + 1),
            ];
            if p[1].0 == 0. {
                q.rotate_right(1);
            }
            k.face(q, if i % 5 == 0 { STONE } else { PALE });
        }
    }
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.;
        let x = 8. + 2.42 * a.cos();
        let z = 7. + 3.36 * a.sin();
        k.block([x - 0.14, x + 0.14, 14.9, 15.45, z - 0.17, z + 0.17], GOLD);
    }
    k.block([7.88, 8.12, 21.2, 22., 6.78, 7.22], GOLD);
    for i in 0..7 {
        let x = 5.55 + i as f32 * 0.7;
        k.block([x, x + 0.19, 8.05, 13.34, 11.2, 11.48], PALE);
    }
    k.block([1., 15., 2.0, 5.4, 15.2, 15.45], DARK);
    k.block([1.3, 14.7, 2.3, 5.1, 15.45, 15.58], GOLD);
    k.block([1.55, 14.45, 2.52, 4.88, 15.58, 15.64], DARK);
    for (i, c) in "COUNCIL CHAMBER".chars().enumerate() {
        let rows = match c {
            'C' => [7, 4, 4, 4, 7],
            'O' => [7, 5, 5, 5, 7],
            'U' => [5, 5, 5, 5, 7],
            'N' => [5, 7, 7, 7, 5],
            'I' => [7, 2, 2, 2, 7],
            'L' => [4, 4, 4, 4, 7],
            'H' => [5, 5, 7, 5, 5],
            'A' => [2, 5, 7, 5, 5],
            'M' => [5, 7, 7, 5, 5],
            'B' => [6, 5, 6, 5, 6],
            'E' => [7, 4, 6, 4, 7],
            'R' => [6, 5, 6, 5, 5],
            _ => [0; 5],
        };
        for (r, m) in rows.into_iter().enumerate() {
            for j in 0..3 {
                if m & (1 << (2 - j)) != 0 {
                    let x = 1.9 + i as f32 * 0.82 + j as f32 * 0.22;
                    let y = 4.62 - r as f32 * 0.39;
                    k.block([x, x + 0.18, y - 0.32, y, 15.64, 15.72], PAPER);
                }
            }
        }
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
            1 | 3 | 6 => bench(&mut k, false),
            8 | 9 => bench(&mut k, true),
            10 => chamber(&mut k),
            _ => desk(&mut k, i),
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
    fn capitol_hall_actual_public_furniture_and_model_keep_original_visitors_clear() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulCapitolHall")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            104
        );
        for (x, z) in [(18, 5), (24, 12), (33, 5), (22, 19), (29, 19), (31, 17)] {
            assert!(!owns(p, x, z));
        }
    }
}
