use super::*;
const DARK: Paint = [0.14, 0.18, 0.22];
const WOOD: Paint = [0.48, 0.28, 0.18];
const GOLD: Paint = [0.84, 0.58, 0.27];
const PAPER: Paint = [0.96, 0.88, 0.65];
const BLUE: Paint = [0.32, 0.54, 0.67];
const NAVY: Paint = [0.22, 0.33, 0.49];
const RED: Paint = [0.64, 0.28, 0.24];
const RECTS: [[usize; 4]; 7] = [
    [2, 2, 2, 2],
    [16, 2, 2, 2],
    [20, 2, 2, 2],
    [5, 7, 2, 2],
    [12, 6, 1, 2],
    [18, 6, 2, 2],
    [20, 6, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 0x1b,
        3 => match (x, z) {
            (5, 7) => 8,
            (6, 7) => 9,
            (5, 8) => 0x0c,
            _ => 0x0d,
        },
        4 => 0x1c,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulSouthLandingInn"
        && p.bank == "mn_home_players_house_stpaulsouthlandinginn"
        && (p.width, p.height) == (24, 12)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.69, 0.44, 0.28]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 5.6, 0.95, 15.05], WOOD);
    k.block([0.45, 15.55, 5.6, 6.15, 0.55, 15.45], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.1, 5.15, 15.05, 15.4], GOLD);
        k.block([x + 0.35, x + 6.15, 1.45, 4.8, 15.4, 15.48], WOOD);
        k.block([x + 2., x + 4.5, 3.1, 3.45, 15.48, 15.68], DARK);
    }
}
fn shelf(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.15, 13.4, 0.85, 1.65], WOOD);
    for x in [0.85, 14.35] {
        k.block([x, x + 0.8, 6.15, 13.4, 1.65, 10.0], WOOD);
    }
    for y in [9.15, 13.0] {
        k.block([0.8, 15.2, y, y + 0.4, 1.65, 10.0], GOLD);
    }
    for y in [6.15, 9.55] {
        for i in 0..6 {
            let x = 1.8 + i as f32 * 2.1;
            let color = [BLUE, RED, GOLD, NAVY][i % 4];
            k.block(
                [x, x + 1.65, y, y + 2.7 - (i % 3) as f32 * 0.22, 1.9, 6.35],
                color,
            );
            k.block([x + 0.14, x + 1.51, y + 0.62, y + 0.78, 6.35, 6.46], PAPER);
        }
    }
}
fn table(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.4, x + 0.4, 0., 4.7, z - 0.4, z + 0.4], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.7, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.55, 0.7, 15.3], GOLD);
}
fn notice(k: &mut Kit<'_>, blue: bool) {
    table(k);
    // Original paired noticeboards (blue sailing information vs
    // parchment guest sheets), angled for the exact south read face.
    k.block([0.7, 15.3, 5.55, 8.8, 0.85, 1.5], WOOD);
    let y = |z: f32| 5.6 + (15.3 - z) * 3.05 / 14.4;
    let p = |x: f32, z: f32, d: f32| [x, y(z) + d, z];
    k.face(
        [
            p(0.65, 15.3, 0.),
            p(15.35, 15.3, 0.),
            p(15.35, 0.9, 0.),
            p(0.65, 0.9, 0.),
        ],
        if blue { BLUE } else { GOLD },
    );
    for x in [1.8, 9.0] {
        k.face(
            [
                p(x, 11.6, 0.07),
                p(x + 5.2, 11.6, 0.07),
                p(x + 5.2, 2.4, 0.07),
                p(x, 2.4, 0.07),
            ],
            NAVY,
        );
        k.face(
            [
                p(x + 0.38, 11.05, 0.11),
                p(x + 4.82, 11.05, 0.11),
                p(x + 4.82, 2.95, 0.11),
                p(x + 0.38, 2.95, 0.11),
            ],
            PAPER,
        );
        for z in [4.35, 5.75, 7.15, 9.45] {
            k.face(
                [
                    p(x + 0.85, z + 0.18, 0.15),
                    p(x + 4.35, z + 0.18, 0.15),
                    p(x + 4.35, z, 0.15),
                    p(x + 0.85, z, 0.15),
                ],
                if blue { BLUE } else { WOOD },
            );
        }
    }
}
fn register(k: &mut Kit<'_>) {
    cabinet(k);
    // The actual golden service bell and open register at the
    // front desk. A hollow bell rim and raised striker are modeled.
    k.block([1.5, 7.7, 6.15, 6.42, 2.6, 11.9], RED);
    for x in [1.7, 4.7] {
        k.block([x, x + 2.8, 6.42, 6.63, 2.8, 11.6], PAPER);
        for z in [4.0, 5.7, 7.4, 9.1] {
            k.block([x + 0.35, x + 2.45, 6.63, 6.67, z, z + 0.16], WOOD);
        }
    }
    k.block([4.46, 4.65, 6.4, 6.75, 2.8, 11.6], WOOD);
    k.ring(
        [11.75, 7.7],
        &[
            (2.85, 6.15, DARK),
            (2.85, 6.48, GOLD),
            (2.15, 6.7, GOLD),
            (1.87, 8.1, GOLD),
            (1.1, 8.65, GOLD),
            (0.38, 8.75, GOLD),
            (0.34, 9.2, DARK),
            (0.7, 9.27, GOLD),
            (0., 9.43, GOLD),
        ],
    );
}
fn berth(k: &mut Kit<'_>) {
    for x in [1.2, 14.8] {
        for z in [1.1, 14.9] {
            k.block([x - 0.45, x + 0.45, 0., 4.4, z - 0.4, z + 0.4], WOOD);
        }
    }
    k.block([0.85, 15.15, 1.5, 3.0, 0.65, 15.35], WOOD);
    k.block([1.2, 14.8, 3.0, 4.2, 1.05, 14.95], PAPER);
    k.block([0.75, 15.25, 3.0, 7.6, 0.65, 1.7], NAVY);
    k.block([0.85, 15.15, 7.6, 8.1, 0.65, 1.7], GOLD);
    k.block([2.1, 13.9, 4.2, 4.85, 1.95, 5.3], PAPER);
    k.block([2.55, 13.45, 4.85, 5.05, 2.45, 4.85], [1., 0.95, 0.83]);
    k.block([1.2, 14.8, 4.2, 4.75, 5.85, 14.85], BLUE);
    for z in [6.0, 13.95] {
        k.block([1.25, 14.75, 4.75, 4.92, z, z + 0.6], PAPER);
    }
    for x in [5.4, 10.6] {
        for z in [8.7, 11.75] {
            k.face(
                [
                    [x - 1.3, 4.80, z],
                    [x, 4.80, z + 1.2],
                    [x + 1.3, 4.80, z],
                    [x, 4.80, z - 1.2],
                ],
                PAPER,
            );
            k.face(
                [
                    [x - 0.58, 4.81, z],
                    [x, 4.81, z + 0.55],
                    [x + 0.58, 4.81, z],
                    [x, 4.81, z - 0.55],
                ],
                BLUE,
            );
        }
    }
}
fn sofa(k: &mut Kit<'_>) {
    for x in [1.65, 14.35] {
        for z in [1.8, 13.9] {
            k.block([x - 0.48, x + 0.48, 0., 1.45, z - 0.48, z + 0.48], WOOD);
        }
    }
    k.block([0.8, 15.2, 1.45, 3.1, 0.8, 15.2], WOOD);
    k.block([0.85, 15.15, 3.1, 8.25, 0.85, 3.3], GOLD);
    k.block([1.25, 14.75, 3.1, 7.7, 3.3, 4.65], NAVY);
    for x in [1.7, 8.15] {
        k.block([x, x + 6.15, 3.1, 4.55, 4.75, 14.2], BLUE);
        k.block([x + 0.25, x + 5.9, 4.55, 4.83, 5.0, 13.95], BLUE);
        k.block([x, x + 6.15, 4.65, 7.38, 4.65, 5.5], BLUE);
        k.block([x + 0.2, x + 5.95, 7.38, 7.55, 4.72, 5.4], NAVY);
    }
    for x in [0.8, 14.2] {
        k.block([x, x + 1.0, 3.1, 6.0, 3.25, 14.75], GOLD);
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
            0 => shelf(&mut k),
            1 => notice(&mut k, true),
            2 => notice(&mut k, false),
            3 => register(&mut k),
            4 => berth(&mut k),
            _ => sofa(&mut k),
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
    fn actual_landing_inn_berth_and_river_read() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulSouthLandingInn")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            26
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (2, 11),
            (3, 11),
            (20, 4),
            (16, 4),
            (17, 4),
            (4, 2),
            (8, 2),
            (12, 2),
            (13, 6),
            (13, 7),
            (5, 9),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
