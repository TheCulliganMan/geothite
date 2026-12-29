use super::*;
const DARK: Paint = [0.15, 0.12, 0.15];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const CREAM: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const ROSE: Paint = [0.63, 0.30, 0.46];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 11] = [
    [0, 0, 2, 2],
    [12, 0, 2, 2],
    [11, 3, 2, 2],
    [2, 4, 2, 1],
    [14, 4, 2, 2],
    [14, 6, 2, 2],
    [7, 9, 2, 2],
    [0, 10, 1, 2],
    [16, 2, 2, 2],
    [18, 2, 4, 2],
    [18, 6, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 4,
        1 => 0x44,
        2 => match (x, z) {
            (11, 3) => 1,
            (12, 3) => 2,
            (11, 4) => 0x0c,
            _ => 0x0d,
        },
        3 => 0x2d,
        4 => 0x1a,
        5 => 0x55,
        6 => match (x, z) {
            (7, 9) => 0x14,
            (8, 9) => 0x15,
            (7, 10) => 0x18,
            _ => 0x19,
        },
        7 => 6,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulWestsideCommunity"
        && p.bank == "mn_home_house_stpaulwestsidecommunity"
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
fn records(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 10.8, 0.85, 1.65], WOOD);
    k.block([0.9, 15.1, 10.8, 11.25, 0.55, 15.45], GOLD);
    for i in 0..8 {
        let x = 1.2 + i as f32 * 1.65;
        k.block(
            [x, x + 1.40, 6.3, 9.8 - (i % 3) as f32 * 0.32, 11.0, 14.9],
            [BLUE, ROSE, RED, GREEN][i % 4],
        );
        k.block([x + 0.12, x + 1.28, 7.05, 7.28, 14.9, 15.0], CREAM);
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
fn kettle(k: &mut Kit<'_>) {
    cabinet(k);
    k.ring(
        [4.6, 5.4],
        &[
            (1.6, 6.3, DARK),
            (2.2, 6.65, BLUE),
            (2.6, 7.5, BLUE),
            (2.35, 9.1, BLUE),
            (1.85, 9.1, CREAM),
            (1.3, 8.5, DARK),
            (0., 8.5, DARK),
        ],
    );
    k.ring(
        [11.6, 5.8],
        &[
            (2.3, 6.3, WOOD),
            (2.2, 6.5, CREAM),
            (1.2, 6.5, RED),
            (1.15, 7.7, CREAM),
            (0.85, 7.7, DARK),
            (0., 7.5, DARK),
        ],
    );
    for y in [6.7, 7.5] {
        k.block([12.7, 13.7, y, y + 0.17, 5.65, 5.95], CREAM);
    }
    k.block([13.55, 13.7, 6.7, 7.67, 5.65, 5.95], CREAM);
}
fn bench(k: &mut Kit<'_>) {
    for x in [1.0, 15.0] {
        for z in [1.3, 14.4] {
            k.block([x - 0.33, x + 0.33, 0., 2.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.65, 15.35, 2.6, 3.2, 0.7, 15.3], WOOD);
    k.block([0.8, 15.2, 3.2, 4.5, 1.0, 15.0], BLUE);
    k.block([7.8, 8.0, 4.5, 4.58, 1.1, 14.9], DARK);
}
fn jars(k: &mut Kit<'_>) {
    cabinet(k);
    for (x, c) in [(2.6, RED), (6.2, GREEN), (9.8, BLUE), (13.4, ROSE)] {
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
fn couch(k: &mut Kit<'_>) {
    for x in [1.5, 14.5] {
        for z in [1.9, 13.8] {
            k.block([x - 0.4, x + 0.4, 0., 1.5, z - 0.4, z + 0.4], WOOD);
        }
    }
    k.block([0.8, 15.2, 1.5, 3.0, 0.7, 15.3], WOOD);
    k.block([1.0, 15.0, 3.0, 4.5, 1.3, 14.7], GREEN);
    k.block([1.0, 15.0, 4.5, 8.2, 1.2, 3.65], DARK);
    k.block([1.0, 15.0, 5.0, 8.35, 3.65, 4.65], GREEN);
    for x in [0.65, 14.35] {
        k.block([x, x + 1., 3.0, 6.15, 3.8, 14.8], GOLD);
    }
    // Actual pair of purple/green square throw cushions, with
    // beveled raised silhouettes and contrasting front piping.
    for (x, col) in [(5.0, ROSE), (10.7, GREEN)] {
        k.block([x - 2.0, x + 2.0, 4.55, 7.3, 4.95, 8.55], col);
        k.block([x - 1.77, x + 1.77, 7.3, 7.55, 5.15, 8.35], CREAM);
        k.block([x - 1.72, x + 1.72, 4.80, 7.1, 8.55, 8.72], CREAM);
        k.block([x - 1.45, x + 1.45, 5.05, 6.85, 8.72, 8.82], col);
    }
}
fn cups(k: &mut Kit<'_>) {
    cabinet(k);
    for x in [4.3, 11.7] {
        k.ring(
            [x, 5.7],
            &[
                (2.5, 6.3, WOOD),
                (2.35, 6.53, CREAM),
                (1.2, 6.53, RED),
                (1.2, 8.2, CREAM),
                (0.85, 8.2, DARK),
                (0., 7.95, DARK),
            ],
        );
        for y in [6.85, 7.9] {
            k.block([x + 1.2, x + 2.1, y, y + 0.18, 5.55, 5.85], CREAM);
        }
        k.block([x + 1.92, x + 2.1, 6.85, 8.08, 5.55, 5.85], CREAM);
    }
    k.ring(
        [8., 10.1],
        &[
            (1.0, 6.3, DARK),
            (1.0, 6.6, GOLD),
            (0.8, 7.8, CREAM),
            (0., 7.8, CREAM),
        ],
    );
}
fn lamp(k: &mut Kit<'_>) {
    cabinet(k);
    k.ring(
        [8., 4.2],
        &[
            (1.7, 6.3, DARK),
            (1.7, 6.6, GOLD),
            (0.3, 6.8, GOLD),
            (0.3, 10.3, GOLD),
            (2.7, 10.3, GOLD),
            (1.3, 13., CREAM),
            (0., 13., CREAM),
        ],
    );
}
fn trophy(k: &mut Kit<'_>, x: f32) {
    k.block([x - 1.05, x + 1.05, 5.5, 6.0, 4.2, 8.6], WOOD);
    k.ring(
        [x, 6.4],
        &[
            (0.75, 6.0, DARK),
            (0.75, 6.25, GOLD),
            (0.3, 6.4, GOLD),
            (0.3, 7.0, GOLD),
            (1.0, 7.3, GOLD),
            (1.2, 8.6, GOLD),
            (0.95, 8.6, CREAM),
            (0.68, 7.5, WOOD),
            (0., 7.4, WOOD),
        ],
    );
    for side in [-1., 1.] {
        let a = x + side * 1.03;
        let b = x + side * 1.55;
        let lo = a.min(b);
        let hi = a.max(b);
        k.block([lo, hi, 8.25, 8.42, 6.27, 6.53], GOLD);
        k.block([b - 0.09, b + 0.09, 7.55, 8.42, 6.27, 6.53], GOLD);
        k.block([lo, hi, 7.55, 7.72, 6.27, 6.53], GOLD);
    }
}
fn awards(k: &mut Kit<'_>) {
    table(k);
    for x in [2.15, 6.05, 9.95, 13.85] {
        trophy(k, x);
    }
}
fn supper(k: &mut Kit<'_>) {
    table(k);
    for x in [2.15, 6.05, 9.95, 13.85] {
        k.ring(
            [x, 4.5],
            &[
                (1.5, 5.5, DARK),
                (1.45, 5.68, CREAM),
                (1.05, 5.69, GOLD),
                (0.82, 5.56, CREAM),
                (0., 5.56, CREAM),
            ],
        );
        k.block([x + 1.4, x + 1.48, 5.5, 5.6, 3.2, 5.7], CREAM);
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
            0 => cabinet(&mut k),
            1 | 8 => records(&mut k),
            2 => kettle(&mut k),
            3 => bench(&mut k),
            4 => jars(&mut k),
            5 => couch(&mut k),
            6 => cups(&mut k),
            7 => lamp(&mut k),
            9 => awards(&mut k),
            _ => supper(&mut k),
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
    fn original_activity_hall_award_and_access() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulWestsideCommunity")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            48
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (16, 4),
            (18, 4),
            (2, 11),
            (3, 11),
            (14, 8),
            (20, 8),
            (15, 1),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
