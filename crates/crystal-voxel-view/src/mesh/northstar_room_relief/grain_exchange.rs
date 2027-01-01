use super::*;
const OAK: Paint = [0.49, 0.27, 0.12];
const DARK: Paint = [0.14, 0.09, 0.065];
const GOLD: Paint = [0.81, 0.54, 0.23];
const PAPER: Paint = [0.91, 0.83, 0.57];
const BLUE: Paint = [0.18, 0.40, 0.55];
const STEEL: Paint = [0.40, 0.52, 0.55];
const GREEN: Paint = [0.25, 0.45, 0.22];
const RECTS: [[usize; 4]; 9] = [
    [26, 2, 4, 2],
    [12, 6, 4, 2],
    [20, 6, 4, 2],
    [30, 6, 4, 2],
    [4, 10, 4, 2],
    [12, 10, 4, 2],
    [4, 18, 6, 2],
    [14, 18, 6, 4],
    [26, 20, 4, 2],
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisGrainExchange"
        && p.bank == "mn_home_traditional_house_minneapolisgrainexchange"
        && (p.width, p.height) == (36, 24)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x09, b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], OAK);
    true
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !source(p) || p.cell(k.plot.x, k.plot.z) != Some((0x09, b'W')) {
        return false;
    }
    let x = k.plot.x;
    let z = k.plot.z;
    if z >= 2 {
        let h = if z >= 22 { 2.4 } else { 6.2 };
        k.block([0., 16., 0., h - 0.6, 0., 16.], OAK);
        k.block([0., 16., h - 0.6, h, 0., 16.], GOLD);
        return true;
    }
    let h = if z == 0 { 31.4 } else { 24.5 };
    k.block([0., 16., 0., h, 0., 15.2], OAK);
    k.block([0., 16., h - 0.8, h, 0., 16.], GOLD);
    if z == 1 {
        // Authentic rear panes and market ledger relief. Recessed dark
        // panels physically retain the original detailed price chart.
        k.block([1., 15., 4.3, 21.9, 15.2, 15.5], DARK);
        k.block([1.3, 14.7, 4.6, 21.6, 15.5, 15.68], GOLD);
        if (26..30).contains(&x) || (16..20).contains(&x) {
            k.front([1.8, 14.2, 5.0, 21.2, 15.72]);
        } else if (12..16).contains(&x) || (20..24).contains(&x) || (30..34).contains(&x) {
            k.block([1.9, 14.1, 5.1, 21.1, 15.68, 15.78], BLUE);
            k.block([7.7, 8.3, 5.1, 21.1, 15.78, 15.88], DARK);
            k.block([1.9, 14.1, 12.8, 13.25, 15.78, 15.88], DARK);
        } else {
            k.block([1.9, 14.1, 5.1, 21.1, 15.68, 15.78], OAK);
        }
        k.block([0.65, 15.35, 3.85, 4.45, 15.2, 15.96], GOLD);
    }
    true
}
fn base(k: &mut Kit<'_>, h: f32) {
    k.block([0.45, 15.55, 0., 0.8, 0.75, 15.25], DARK);
    k.block([0.7, 15.3, 0.8, h - 0.65, 1.0, 14.85], OAK);
    k.block([0.38, 15.62, h - 0.65, h, 0.55, 15.45], GOLD);
    for (a, b) in [(1.15, 7.6), (8.4, 14.85)] {
        k.block([a, b, 1.2, h - 1.25, 14.85, 15.04], DARK);
        k.block([a + 0.18, b - 0.18, 1.4, h - 1.45, 15.04, 15.22], OAK);
        let x = (a + b) / 2.;
        k.block([x - 0.75, x + 0.75, h - 2.43, h - 2., 15.22, 15.42], GOLD);
    }
}
fn sack(k: &mut Kit<'_>, x: f32, z: f32, h: f32, s: f32, light: bool) {
    let col = if light {
        [0.75, 0.53, 0.28]
    } else {
        [0.46, 0.24, 0.12]
    };
    k.ring(
        [x, z],
        &[
            (0.95 * s, h, DARK),
            (1.45 * s, h + 0.28 * s, col),
            (1.8 * s, h + 1.55 * s, col),
            (1.65 * s, h + 2.65 * s, col),
            (0.85 * s, h + 3.35 * s, col),
            (0.64 * s, h + 3.55 * s, GOLD),
            (0.92 * s, h + 3.7 * s, col),
            (0., h + 3.28 * s, DARK),
        ],
    );
    for i in 0..3 {
        let xx = x - 0.45 * s + i as f32 * 0.42 * s;
        k.block(
            [
                xx,
                xx + 0.18 * s,
                h + 1.05 * s,
                h + 1.45 * s,
                z + 1.75 * s,
                z + 1.80 * s,
            ],
            GOLD,
        );
    }
}
fn bowl(k: &mut Kit<'_>, x: f32, z: f32, h: f32, col: Paint) {
    k.ring(
        [x, z],
        &[
            (0.7, h, DARK),
            (1.15, h + 0.22, STEEL),
            (1.8, h + 0.88, STEEL),
            (1.85, h + 1.08, GOLD),
            (1.6, h + 1.12, BLUE),
            (1.45, h + 0.9, col),
            (0., h + 1.18, col),
        ],
    );
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.;
        let x = x + 0.7 * a.cos();
        let z = z + 0.7 * a.sin();
        k.ring(
            [x, z],
            &[
                (0.22, h + 1.14, col),
                (0.25, h + 1.36, PAPER),
                (0., h + 1.36, col),
            ],
        );
    }
}
fn scale(k: &mut Kit<'_>, x: f32, z: f32, h: f32, s: f32) {
    // The source iconic ivory-faced weigh scale with needle, graduated
    // rim and a real silver sample pan above.
    k.block(
        [
            x - 2.45 * s,
            x + 2.45 * s,
            h,
            h + 0.58 * s,
            z - 2.65 * s,
            z + 2.65 * s,
        ],
        STEEL,
    );
    k.block(
        [
            x - 1.75 * s,
            x + 1.75 * s,
            h + 0.58 * s,
            h + 5.15 * s,
            z - 1.7 * s,
            z + 1.85 * s,
        ],
        BLUE,
    );
    let cy = h + 2.95 * s;
    let p = |i: usize, r: f32, d: f32| {
        let a = i as f32 * std::f32::consts::TAU / 32.;
        [x + r * s * a.cos(), cy + r * s * a.sin(), z + d * s]
    };
    for i in 0..32 {
        k.face(
            [
                p(i, 1.60, 1.93),
                p(i + 1, 1.60, 1.93),
                p(i + 1, 1.39, 2.08),
                p(i, 1.39, 2.08),
            ],
            GOLD,
        );
        k.face(
            [
                p(i, 1.39, 2.08),
                p(i + 1, 1.39, 2.08),
                [x, cy, z + 2.08 * s],
                [x, cy, z + 2.08 * s],
            ],
            PAPER,
        );
        if i % 4 == 0 {
            k.face(
                [
                    p(i, 1.05, 2.1),
                    p(i + 1, 1.05, 2.1),
                    p(i + 1, 1.34, 2.1),
                    p(i, 1.34, 2.1),
                ],
                DARK,
            );
        }
    }
    k.face(
        [
            [x - 0.1 * s, cy - 0.1 * s, z + 2.1 * s],
            [x + 0.1 * s, cy - 0.1 * s, z + 2.1 * s],
            p(5, 1.2, 2.1),
            p(5, 1.08, 2.1),
        ],
        DARK,
    );
    k.ring(
        [x, z],
        &[
            (0.75 * s, h + 5.15 * s, STEEL),
            (1.6 * s, h + 5.6 * s, STEEL),
            (2.15 * s, h + 6.05 * s, EDGE),
            (2.05 * s, h + 6.18 * s, BLUE),
            (0., h + 5.82 * s, DARK),
        ],
    );
}
const EDGE: Paint = [0.60, 0.68, 0.65];
fn ledger(k: &mut Kit<'_>, x: f32, z: f32, h: f32) {
    k.block([x - 2.35, x + 2.35, h, h + 0.25, z - 2.15, z + 2.15], DARK);
    for side in [-1., 1.] {
        let p = |a: f32, b: f32, d: f32| [x + side * a, h + 0.27 + 0.15 * a + d, z + b];
        let mut q = [
            p(0.07, -2., 0.),
            p(0.07, 2., 0.),
            p(2.2, 2., 0.),
            p(2.2, -2., 0.),
        ];
        if side < 0. {
            q.reverse();
        }
        k.face(q, PAPER);
        for row in 0..5 {
            let z = -1.45 + row as f32 * 0.64;
            let mut q = [
                p(0.3, z, 0.045),
                p(0.3, z + 0.1, 0.045),
                p(1.85, z + 0.1, 0.045),
                p(1.85, z, 0.045),
            ];
            if side < 0. {
                q.reverse();
            }
            k.face(q, OAK);
        }
    }
}
fn terminal(k: &mut Kit<'_>, x: f32, z: f32, h: f32) {
    k.block([x - 1.55, x + 1.55, h, h + 0.3, z - 1.55, z + 1.55], DARK);
    k.block(
        [x - 1.4, x + 1.4, h + 0.3, h + 2.3, z - 1.35, z + 1.35],
        STEEL,
    );
    k.block(
        [x - 1.1, x + 1.1, h + 1.0, h + 2.05, z + 1.35, z + 1.45],
        GREEN,
    );
    for j in 0..3 {
        k.block(
            [
                x - 0.88 + j as f32 * 0.7,
                x - 0.5 + j as f32 * 0.7,
                h + 0.55,
                h + 0.87,
                z + 1.45,
                z + 1.52,
            ],
            PAPER,
        );
    }
}
fn station(k: &mut Kit<'_>, kind: usize) {
    base(k, 6.2);
    let h = 6.2;
    match kind {
        0 => {
            terminal(k, 3.8, 7.0, h);
            scale(k, 11.3, 8.2, h, 1.05);
        }
        1 => {
            ledger(k, 4.1, 7.5, h);
            ledger(k, 11.3, 7.5, h);
        }
        2 => {
            bowl(k, 3.1, 7., h, [0.79, 0.58, 0.29]);
            bowl(k, 6.4, 7., h, GOLD);
            ledger(k, 11.5, 8.4, h);
        }
        3 => {
            scale(k, 3.5, 7., h, 0.78);
            sack(k, 8., 8., h, 1., false);
            bowl(k, 12.4, 8.5, h, GOLD);
        }
        4 => {
            bowl(k, 2.8, 6.8, h, GOLD);
            sack(k, 6.45, 7.8, h, 0.95, false);
            ledger(k, 11.6, 8.4, h);
        }
        5 => {
            scale(k, 4.2, 8.1, h, 1.0);
            sack(k, 11.4, 8.2, h, 1.16, false);
        }
        6 => {
            scale(k, 3.0, 8.1, h, 0.94);
            terminal(k, 7.2, 6.5, h);
            sack(k, 10.6, 8.9, h, 0.87, false);
            bowl(k, 13.65, 9.0, h, GOLD);
        }
        _ => {
            bowl(k, 3.55, 7.0, h, BLUE);
            sack(k, 8.0, 8.3, h, 1.1, true);
            sack(k, 12.5, 8.2, h, 1.09, false);
        }
    }
}
fn marquee(k: &mut Kit<'_>) {
    base(k, 6.2);
    // Native central Millstone Exchange quotation board and rising grain
    // tally, source two panes and paper tickets underneath.
    k.block([0.45, 15.55, 6.2, 18.65, 1.25, 5.3], DARK);
    k.block([0.72, 15.28, 18.65, 19.3, 1., 5.55], GOLD);
    k.block([0.85, 15.15, 7.0, 18.1, 5.3, 5.54], OAK);
    k.block([1.25, 10.2, 9.1, 17.6, 5.54, 5.72], BLUE);
    k.block([10.45, 14.75, 9.1, 17.6, 5.54, 5.72], GOLD);
    for i in 0..5 {
        let y = 10.1 + i as f32 * 1.31;
        for (a, b) in [(1.65, 3.7), (4.3, 6.1), (6.65, 8.55)] {
            k.block(
                [a, b, y, y + 0.2, 5.72, 5.83],
                if i % 2 == 0 { PAPER } else { EDGE },
            );
        }
        k.block([8.9, 9.65, y, y + 0.2, 5.72, 5.83], PAPER);
    }
    for i in 0..4 {
        let x = 10.95 + i as f32 * 0.83;
        let y = 10.0 + i as f32 * 1.1;
        k.block([x, x + 0.53, 9.75, y + 1.3, 5.72, 5.83], PAPER);
    }
    for x in [2.0, 6.0, 10.0, 13.6] {
        k.block([x - 0.88, x + 0.88, 6.2, 6.53, 8.1, 10.3], PAPER);
        k.block([x - 0.65, x + 0.65, 6.53, 6.6, 8.5, 8.8], OAK);
    }
    k.block([1.0, 15.0, 2.0, 5.4, 15.42, 15.58], DARK);
    k.block([1.25, 14.75, 2.25, 5.15, 15.58, 15.67], GOLD);
    k.block([1.5, 14.5, 2.5, 4.9, 15.67, 15.72], DARK);
    let name = "MILLSTONE EXCHANGE";
    let pitch = 12.2 / (name.len() * 4 - 1) as f32;
    for (i, c) in name.chars().enumerate() {
        let rows = match c {
            'M' => [5, 7, 7, 5, 5],
            'L' => [4, 4, 4, 4, 7],
            'S' => [3, 4, 2, 1, 6],
            'T' => [7, 2, 2, 2, 2],
            'O' => [2, 5, 5, 5, 2],
            'G' => [7, 4, 5, 5, 7],
            'A' => [2, 5, 7, 5, 5],
            'I' => [7, 2, 2, 2, 7],
            'N' => [5, 7, 7, 7, 5],
            'E' => [7, 4, 6, 4, 7],
            'X' => [5, 5, 2, 5, 5],
            'C' => [7, 4, 4, 4, 7],
            'H' => [5, 5, 7, 5, 5],
            _ => [0; 5],
        };
        for (r, m) in rows.into_iter().enumerate() {
            for j in 0..3 {
                if m & (1 << (2 - j)) != 0 {
                    let x = 1.9 + (i * 4 + j) as f32 * pitch;
                    let y = 4.65 - r as f32 * 0.40;
                    k.block([x, x + pitch * 0.85, y - 0.33, y, 15.72, 15.81], PAPER);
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
        if i == 7 {
            marquee(&mut k)
        } else {
            station(&mut k, i);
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
    fn grain_exchange_fixtures_are_actual_expanded_source_untouched_visitors() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisGrainExchange")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            92
        );
        for (x, z) in [(15, 5), (20, 9), (28, 5), (20, 17), (26, 12), (25, 20)] {
            assert!(!owns(p, x, z));
        }
    }
}
