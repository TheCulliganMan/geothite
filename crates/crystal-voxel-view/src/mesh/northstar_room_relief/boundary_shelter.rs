use super::*;
const DARK: Paint = [0.14, 0.12, 0.11];
const OAK: Paint = [0.50, 0.30, 0.16];
const GOLD: Paint = [0.75, 0.48, 0.24];
const PAPER: Paint = [0.90, 0.85, 0.60];
const LAKE: Paint = [0.37, 0.63, 0.70];
const GREEN: Paint = [0.20, 0.41, 0.31];
const BLUE: Paint = [0.24, 0.39, 0.48];
const RED: Paint = [0.68, 0.25, 0.17];
const RECTS: [[usize; 4]; 6] = [
    [2, 0, 2, 1],
    [8, 0, 2, 1],
    [10, 0, 4, 1],
    [12, 2, 2, 2],
    [2, 4, 2, 2],
    [2, 9, 4, 1],
];
fn expected(i: usize, x: usize) -> u16 {
    match i {
        0 => 0x17,
        1 => 0x1a,
        2 => {
            if x < 12 {
                0x18
            } else {
                0x1b
            }
        }
        3 => 6,
        4 => 0x1f,
        _ => {
            if x < 4 {
                0x28
            } else {
                0x29
            }
        }
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnBoundaryWatersSurveyShelter"
        && p.bank == "mn_echo_shelter"
        && (p.width, p.height) == (16, 12)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.71, 0.48, 0.31]);
    true
}
fn wall(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 14.6, 0.4, 3.2], OAK);
    k.block([0., 16., 0., 0.75, 0.35, 4.1], DARK);
    k.block([0., 16., 14.6, 15.15, 0.3, 4.5], GOLD);
}
fn chart(k: &mut Kit<'_>) {
    wall(k);
    k.block([0.65, 15.35, 6.0, 14.1, 3.2, 3.65], GOLD);
    k.block([1.15, 14.85, 6.5, 13.6, 3.65, 3.85], PAPER);
    // The original survey wall map has small blue waterways and a dark
    // marker line, not a fabricated hidden route.
    let pts = [
        (2.0, 12.6),
        (3.4, 11.9),
        (4.7, 12.1),
        (6.0, 10.6),
        (7.4, 9.4),
        (9.1, 9.8),
        (10.3, 8.9),
        (11.7, 7.6),
    ];
    for p in pts.windows(2) {
        let (a, b) = p[0];
        let (c, d) = p[1];
        k.face(
            [
                [a, b - 0.35, 3.89],
                [c, d - 0.35, 3.89],
                [c, d + 0.35, 3.89],
                [a, b + 0.35, 3.89],
            ],
            LAKE,
        );
    }
    for (x, y) in [(2.8, 11.2), (5.6, 10.3), (8.4, 10.9), (11.7, 8.6)] {
        k.block([x - 0.18, x + 0.18, y - 0.18, y + 0.18, 3.85, 4.05], DARK);
    }
    k.block([12.55, 14.2, 8.2, 12.4, 3.85, 4.05], OAK);
    k.block([12.8, 13.95, 8.7, 11.95, 4.05, 4.15], PAPER);
}
fn paddles(k: &mut Kit<'_>) {
    wall(k);
    k.block([0.8, 15.2, 5.95, 14.2, 3.2, 3.5], GREEN);
    k.block([0.55, 15.45, 5.65, 6.05, 3.1, 3.8], GOLD);
    for x in [3.0, 7.4, 11.8] {
        k.block([x - 0.22, x + 0.22, 7.5, 13.6, 3.5, 3.95], GOLD);
        k.block([x - 0.76, x + 0.76, 6.3, 10.0, 3.35, 4.10], OAK);
        k.block([x - 0.49, x + 0.49, 6.7, 9.6, 4.1, 4.18], GOLD);
        k.block([x - 0.45, x + 0.45, 13.5, 14.1, 3.4, 4.1], DARK);
    }
}
fn canoe_wall(k: &mut Kit<'_>) {
    wall(k);
    k.block([0.5, 15.5, 5.6, 14.2, 3.2, 3.7], DARK);
    let xs = [0.9, 2.0, 3.8, 6., 8., 10., 12.2, 14., 15.1];
    let top = [12.7, 11.7, 11.1, 10.8, 10.7, 10.8, 11.1, 11.7, 12.7];
    let bot = [12.4, 9.8, 8.65, 8.1, 8.0, 8.1, 8.65, 9.8, 12.4];
    for i in 0..8 {
        // A slim actual canoe side silhouette in relief on the authentic wall
        // niche; front curves and two mounted cradles, never over the aisle.

        let z = 4.75;
        k.face(
            [
                [xs[i], top[i], 3.7],
                [xs[i], top[i], z],
                [xs[i + 1], top[i + 1], z],
                [xs[i + 1], top[i + 1], 3.7],
            ],
            GOLD,
        );
        k.face(
            [
                [xs[i], bot[i], z],
                [xs[i], bot[i], 3.7],
                [xs[i + 1], bot[i + 1], 3.7],
                [xs[i + 1], bot[i + 1], z],
            ],
            RED,
        );
        k.face(
            [
                [xs[i], bot[i], z],
                [xs[i + 1], bot[i + 1], z],
                [xs[i + 1], top[i + 1], z],
                [xs[i], top[i], z],
            ],
            RED,
        );
        k.face(
            [
                [xs[i], top[i] - 0.22, z + 0.03],
                [xs[i + 1], top[i + 1] - 0.22, z + 0.03],
                [xs[i + 1], top[i + 1], z + 0.03],
                [xs[i], top[i], z + 0.03],
            ],
            GOLD,
        );
        k.face(
            [
                [xs[i], bot[i] + 0.27, z + 0.03],
                [xs[i + 1], bot[i + 1] + 0.27, z + 0.03],
                [xs[i + 1], bot[i + 1] + 0.42, z + 0.03],
                [xs[i], bot[i] + 0.42, z + 0.03],
            ],
            CEDAR_COLOR,
        );
    }
    for x in [4.2, 11.7] {
        k.block([x, x + 0.2, 7.6, 9.1, 3.65, 4.9], DARK);
        k.block([x - 0.2, x + 0.4, 7.6, 7.9, 3.65, 5.0], GOLD);
    }
}
const CEDAR_COLOR: Paint = [0.88, 0.44, 0.23];
fn radio(k: &mut Kit<'_>) {
    k.block([0.6, 15.4, 0., 0.65, 0.75, 15.25], DARK);
    k.block([0.9, 15.1, 0.65, 5.8, 1.0, 15.0], OAK);
    k.block([0.5, 15.5, 5.8, 6.3, 0.5, 15.5], GOLD);
    k.block([0.8, 15.2, 6.3, 13.0, 2.1, 12.8], DARK);
    k.block([1.15, 14.85, 6.65, 12.65, 12.8, 13.1], BLUE);
    k.block([1.9, 7.75, 9.6, 12.0, 13.1, 13.26], GOLD);
    k.block([2.3, 7.35, 9.95, 11.65, 13.26, 13.4], PAPER);
    for i in 0..5 {
        let x = 2.7 + i as f32 * 0.95;
        k.block([x, x + 0.16, 10.2, 11.35, 13.4, 13.51], DARK);
    }
    for x in [2.25, 5.55] {
        k.block([x, x + 1.5, 7.2, 8.65, 13.1, 13.7], GOLD);
    }
    for i in 0..3 {
        let y = 7.45 + i as f32 * 1.24;
        k.block([8.6, 14.05, y, y + 0.36, 13.1, 13.4], DARK);
    }
    k.block([12.6, 12.96, 13., 15.6, 2.7, 3.2], DARK);
    k.block([12.45, 13.1, 15.6, 15.9, 2.5, 3.4], GOLD);
}
fn measuring(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.8, 15.2, 0.65, 5.7, 0.85, 15.15], OAK);
    k.block([0.45, 15.55, 5.7, 6.15, 0.45, 15.55], GOLD);
    k.block([0.85, 15.15, 6.15, 14.6, 1.2, 1.7], GREEN);
    // Native vertical sample rods and horizontal binders / gauge chart.
    for i in 0..3 {
        let x = 2.4 + i as f32 * 2.1;
        k.block([x - 0.12, x + 0.12, 6.15, 14.0, 3.5, 3.85], PAPER);
        for j in 0..3 {
            let y = 8.1 + j as f32 * 1.55;
            k.block([x - 0.37, x + 0.37, y, y + 0.16, 3.85, 4.0], GOLD);
        }
    }
    for j in 0..3 {
        let y = 6.55 + j as f32 * 2.55;
        k.block([9., 14.3, y, y + 2.1, 2.1, 5.0], DARK);
        k.block([9.3, 14., y + 0.2, y + 1.92, 5., 5.2], OAK);
        for i in 0..3 {
            let x = 9.65 + i as f32 * 1.46;
            k.block([x, x + 1.0, y + 0.4, y + 1.7, 5.2, 5.35], PAPER);
        }
    }
}
fn bait(k: &mut Kit<'_>) {
    k.block([0.5, 15.5, 0., 0.58, 0.7, 15.3], DARK);
    k.block([0.7, 15.3, 0.58, 5.8, 0.9, 15.1], OAK);
    k.block([0.38, 15.62, 5.8, 6.25, 0.6, 15.4], GOLD);
    // The authentic front BAIT label plus tins and first-aid cabinet.
    for i in 0..3 {
        let x = 1.0 + i as f32 * 1.05;
        k.block([x, x + 0.85, 6.25, 8.0, 4.2, 10.8], BLUE);
        k.block([x - 0.05, x + 0.90, 8.0, 8.3, 4., 11.0], GOLD);
    }
    k.block([4.25, 9.45, 6.25, 9.15, 3.15, 10.55], GREEN);
    let letters = [
        [6, 5, 6, 5, 6],
        [2, 5, 7, 5, 5],
        [7, 2, 2, 2, 7],
        [7, 2, 2, 2, 2],
    ];
    for (i, l) in letters.iter().enumerate() {
        for (r, row) in l.iter().enumerate() {
            for j in 0..3 {
                if row & (1 << (2 - j)) != 0 {
                    let x = 4.4 + i as f32 * 1.2 + j as f32 * 0.29;
                    let y = 8.86 - r as f32 * 0.48;
                    k.block([x, x + 0.27, y - 0.43, y, 10.55, 10.67], PAPER);
                }
            }
        }
    }
    k.block([9.75, 12.5, 6.25, 7.55, 3.2, 11.2], GOLD);
    k.block([12.7, 15.1, 6.25, 9.9, 3.15, 11.2], RED);
    k.block([13.66, 14.15, 6.95, 9.2, 11.2, 11.36], PAPER);
    k.block([13.05, 14.75, 7.85, 8.35, 11.2, 11.36], PAPER);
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
            0 => chart(&mut k),
            1 => paddles(&mut k),
            2 => canoe_wall(&mut k),
            3 => radio(&mut k),
            4 => measuring(&mut k),
            _ => bait(&mut k),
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
    fn shelter_source_read_faces_and_intake_portal_untouched() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnBoundaryWatersSurveyShelter")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            20
        );
        assert!(owns(p, 3, 0));
        assert!(owns(p, 12, 3));
        for (x, z) in [(8, 11), (9, 11), (8, 9), (13, 8), (12, 7), (12, 8)] {
            assert!(!owns(p, x, z));
        }
    }
}
