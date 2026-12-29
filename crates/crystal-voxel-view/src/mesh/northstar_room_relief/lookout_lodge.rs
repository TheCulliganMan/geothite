use super::*;
const DARK: Paint = [0.15, 0.15, 0.16];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const LAKE: Paint = [0.47, 0.72, 0.78];
const NAVY: Paint = [0.20, 0.31, 0.46];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 7] = [
    [2, 6, 1, 2],
    [6, 6, 2, 2],
    [6, 8, 2, 2],
    [11, 7, 2, 2],
    [2, 12, 4, 2],
    [10, 12, 2, 2],
    [6, 14, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 6,
        1 => 4,
        2 => 0x4d,
        3 => match (x, z) {
            (11, 7) => 1,
            (12, 7) => 2,
            (11, 8) => 0x0c,
            _ => 0x0d,
        },
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthLookoutLodge2F"
        && p.bank == "mn_home_house_duluthlookoutlodge2f"
        && (p.width, p.height) == (16, 20)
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
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], WOOD);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.1, 5.25, 15.05, 15.4], GOLD);
        k.block([x + 2., x + 4.5, 3.1, 3.45, 15.4, 15.6], DARK);
    }
}
fn books(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.9, 0.85, 1.65], WOOD);
    for i in 0..5 {
        let x = 1.2 + i as f32 * 1.75;
        k.block(
            [x, x + 1.45, 7.1, 11.55 - (i % 3) as f32 * 0.32, 1.7, 3.5],
            if i % 2 == 0 { BLUE } else { NAVY },
        );
        k.block([x + 0.3, x + 1.2, 8.0, 8.25, 3.5, 3.6], PAPER);
    }
    k.block([10.3, 14.8, 7.3, 10.3, 1.75, 3.75], RED);
    k.block([10.65, 14.45, 7.65, 9.95, 3.75, 3.9], GOLD);
}
fn gauge(k: &mut Kit<'_>, x: f32, y: f32, z: f32, angle: f32) {
    // Two original navigation/weather gauges: a geometric bezel,
    // inset face, dark tick marks and individually angled needles.
    let v = |a: f32, r: f32, d: f32| [x + r * a.cos(), y + r * a.sin(), z + d];
    for i in 0..24 {
        let a = i as f32 * std::f32::consts::TAU / 24.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 24.;
        k.face(
            [
                v(a, 2.7, 0.),
                v(b, 2.7, 0.),
                v(b, 2.7, 0.45),
                v(a, 2.7, 0.45),
            ],
            WOOD,
        );
        k.face(
            [
                v(a, 2.35, 0.45),
                v(a, 2.7, 0.45),
                v(b, 2.7, 0.45),
                v(b, 2.35, 0.45),
            ],
            GOLD,
        );
        k.face(
            [
                [x, y, z + 0.39],
                v(a, 2.33, 0.39),
                v(b, 2.33, 0.39),
                [x, y, z + 0.39],
            ],
            PAPER,
        );
        if i % 3 == 0 {
            k.face(
                [
                    v(a, 1.85, 0.47),
                    v(a, 2.18, 0.47),
                    v(b, 2.18, 0.47),
                    v(b, 1.85, 0.47),
                ],
                DARK,
            );
        }
    }
    let p = |r: f32, d: f32| {
        [
            x + r * angle.cos() - d * angle.sin(),
            y + r * angle.sin() + d * angle.cos(),
            z + 0.49,
        ]
    };
    k.face(
        [p(0., -0.10), p(1.9, -0.08), p(1.9, 0.08), p(0., 0.10)],
        RED,
    );
    k.block(
        [x - 0.20, x + 0.20, y - 0.20, y + 0.20, z + 0.48, z + 0.64],
        GOLD,
    );
}
fn gauges(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.0, 15.0, 6.3, 13.6, 1.1, 2.0], WOOD);
    gauge(k, 4.1, 10.25, 2.0, 1.05);
    gauge(k, 11.8, 10.25, 2.0, 2.35);
}
fn lantern_shelf(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.9, 0.85, 1.65], WOOD);
    k.ring(
        [4.1, 3.5],
        &[
            (1.15, 6.3, DARK),
            (1.45, 6.65, GOLD),
            (0.85, 6.95, RED),
            (0.85, 9.6, PAPER),
            (1.15, 9.7, GOLD),
            (0., 9.7, GOLD),
        ],
    );
    for x in [7.8, 10.0, 12.2] {
        k.block([x, x + 1.8, 6.3, 11.8, 1.7, 2.3], GOLD);
        k.block([x + 0.2, x + 1.6, 6.65, 11.45, 2.3, 2.42], NAVY);
    }
}
fn table(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
}
fn map(k: &mut Kit<'_>, large: bool) {
    table(k);
    k.block([0.7, 15.3, 5.5, 7.7, 0.8, 1.2], WOOD);
    let y = |z: f32| 5.55 + (15.2 - z) * 2.2 / 14.2;
    let p = |x: f32, z: f32, d: f32| [x, y(z) + d, z];
    k.face(
        [
            p(0.6, 15.2, 0.),
            p(15.4, 15.2, 0.),
            p(15.4, 1., 0.),
            p(0.6, 1., 0.),
        ],
        GOLD,
    );
    k.face(
        [
            p(1.25, 14.55, 0.02),
            p(14.75, 14.55, 0.02),
            p(14.75, 1.65, 0.02),
            p(1.25, 1.65, 0.02),
        ],
        LAKE,
    );
    if large {
        let pts = [
            [1.65, 5.8],
            [4.7, 2.45],
            [8.1, 4.2],
            [14.2, 5.5],
            [13.0, 12.5],
            [8.8, 10.9],
            [5.4, 13.9],
            [2.0, 9.8],
        ];
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            k.face(
                [
                    p(b[0], b[1], 0.035),
                    p(a[0], a[1], 0.035),
                    p(7.9, 7.6, 0.035),
                    p(7.9, 7.6, 0.035),
                ],
                PAPER,
            );
        }
        for (a, b) in [
            ([2.3, 6.0], [7.0, 9.2]),
            ([7.0, 9.2], [10.8, 7.0]),
            ([10.8, 7.0], [13.0, 10.6]),
        ] {
            let d = |v: [f32; 2], x: f32| p(v[0] + x, v[1], 0.05);
            let mut line = [d(a, -0.08), d(a, 0.08), d(b, 0.08), d(b, -0.08)];
            if b[1] > a[1] {
                line.reverse();
            }
            k.face(line, DARK);
        }
    } else {
        k.face(
            [
                p(3., 13.9, 0.035),
                p(13., 13.9, 0.035),
                p(14., 3.0, 0.035),
                p(2.0, 3.0, 0.035),
            ],
            PAPER,
        );
        k.face(
            [
                p(4.0, 4.0, 0.05),
                p(8.2, 2.8, 0.05),
                p(8.9, 6.3, 0.05),
                p(5.7, 8.8, 0.05),
            ],
            LAKE,
        );
    }
}
fn journal(k: &mut Kit<'_>) {
    table(k);
    for x in [1.7, 8.8] {
        k.block([x, x + 5.5, 5.5, 5.77, 2.0, 9.8], BLUE);
        k.block([x + 0.18, x + 5.32, 5.77, 5.93, 2.2, 9.6], PAPER);
        for z in [3.5, 5.05, 6.6, 8.15] {
            k.block([x + 0.4, x + 5.1, 5.93, 5.97, z, z + 0.15], WOOD);
        }
    }
}
fn couches(k: &mut Kit<'_>) {
    // Two distinct original settees with actual separation in one
    // authentic footprint; a gap remains visual, not new movement.
    for (a, b) in [(0.5, 7.75), (8.25, 15.5)] {
        for x in [a + 0.45, b - 0.45] {
            for z in [1.9, 13.8] {
                k.block([x - 0.18, x + 0.18, 0., 1.5, z - 0.4, z + 0.4], WOOD);
            }
        }
        k.block([a, b, 1.5, 3.0, 0.7, 15.3], WOOD);
        k.block([a + 0.1, b - 0.1, 3.0, 4.5, 1.3, 14.7], BLUE);
        k.block([a + 0.1, b - 0.1, 4.5, 8.2, 1.2, 3.65], NAVY);
        k.block([a + 0.1, b - 0.1, 5.0, 8.35, 3.65, 4.65], BLUE);
        let x = (a + b) * 0.5;
        k.block([x - 0.08, x + 0.08, 4.5, 4.57, 4.7, 14.6], NAVY);
        for x in [a, b - 0.55] {
            k.block([x, x + 0.55, 3.0, 6.15, 3.8, 14.8], GOLD);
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
            0 => books(&mut k),
            1 => gauges(&mut k),
            2 => lantern_shelf(&mut k),
            3 => map(&mut k, false),
            4 => map(&mut k, true),
            5 => journal(&mut k),
            _ => couches(&mut k),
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
    fn exact_lookout_lounge_and_ship_chart_access() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthLookoutLodge2F")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            34
        );
        assert!(owns(p, 2, 13));
        for (x, z) in [(2, 14), (2, 2), (3, 2), (6, 12), (10, 14), (11, 9), (2, 16)] {
            assert!(!owns(p, x, z));
        }
    }
}
