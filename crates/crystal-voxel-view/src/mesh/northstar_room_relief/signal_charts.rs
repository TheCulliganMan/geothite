use super::*;
const DARK: Paint = [0.14, 0.12, 0.09];
const OAK: Paint = [0.47, 0.30, 0.17];
const GOLD: Paint = [0.78, 0.51, 0.26];
const PAPER: Paint = [0.95, 0.86, 0.63];
const BLUE: Paint = [0.26, 0.48, 0.63];
const LAKE: Paint = [0.46, 0.71, 0.77];
const RED: Paint = [0.66, 0.25, 0.19];
const RECTS: [[usize; 4]; 7] = [
    [10, 2, 2, 2],
    [2, 6, 2, 2],
    [2, 8, 1, 2],
    [9, 7, 2, 2],
    [2, 12, 4, 2],
    [10, 12, 2, 2],
    [6, 14, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 4,
        1 => 0x48,
        2 => 6,
        3 => match (x, z) {
            (9, 7) => 1,
            (10, 7) => 2,
            (9, 8) => 0x0c,
            _ => 0x0d,
        },
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthSailorClub2F"
        && p.bank == "mn_home_house_duluthsailorclub2f"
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
fn shelf(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.75, 15.25], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], OAK);
    k.block([0.45, 15.55, 5.8, 6.3, 0.6, 15.4], GOLD);
    for i in 0..8 {
        let x = 1.4 + i as f32 * 1.57;
        k.block(
            [x, x + 1.35, 1.1, 4.7 - (i % 3) as f32 * 0.3, 15.05, 15.4],
            if i % 2 == 0 { BLUE } else { RED },
        );
    }
    k.block([0.8, 15.2, 6.3, 13.9, 0.85, 1.65], OAK);
    k.block([0.5, 15.5, 13.9, 14.3, 0.55, 2.0], GOLD);
}
fn rope_shelf(k: &mut Kit<'_>) {
    shelf(k);
    for x in [3.0, 5.5, 8.0, 10.5, 13.0] {
        k.face(
            [
                [x - 0.12, 7.3, 1.7],
                [x + 0.12, 7.3, 1.7],
                [x + 0.7, 12.8, 1.7],
                [x + 0.5, 12.8, 1.7],
            ],
            GOLD,
        );
        k.face(
            [
                [x - 0.12, 7.3, 1.72],
                [x + 0.12, 7.3, 1.72],
                [x - 0.5, 12.8, 1.72],
                [x - 0.7, 12.8, 1.72],
            ],
            PAPER,
        );
    }
}
fn signal_shelf(k: &mut Kit<'_>) {
    shelf(k);
    k.block([1.35, 6.65, 8.15, 8.5, 1.65, 3.45], GOLD);
    k.ring(
        [4.0, 2.7],
        &[
            (0.9, 8.5, DARK),
            (1.25, 8.8, GOLD),
            (1.0, 11.35, GOLD),
            (1.15, 11.5, CREAM),
            (0., 11.5, CREAM),
        ],
    );
    k.block([7.7, 14.6, 7.0, 13.2, 1.65, 2.2], GOLD);
    for x in [8.4, 10.35, 12.3] {
        k.block(
            [x, x + 1.6, 7.65, 12.5, 2.2, 2.32],
            if x < 10. { BLUE } else { PAPER },
        );
    }
}
const CREAM: Paint = PAPER;
fn clock(k: &mut Kit<'_>) {
    k.block([0.75, 15.25, 0., 0.6, 0.75, 15.25], DARK);
    k.block([0.95, 15.05, 0.6, 5.8, 0.95, 15.05], OAK);
    k.block([0.5, 15.5, 5.8, 6.3, 0.6, 15.4], GOLD);
    k.block([1.2, 14.8, 6.3, 14.0, 1.1, 2.0], RED);
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 16.;
        let p = |a: f32, r: f32| [8. + r * a.cos(), 10.1 + r * a.sin(), 2.2];
        k.face([p(a, 3.2), p(b, 3.2), p(b, 2.7), p(a, 2.7)], GOLD);
        k.face(
            [p(a, 2.7), p(b, 2.7), [8., 10.1, 2.2], [8., 10.1, 2.2]],
            PAPER,
        );
    }
    k.block([7.85, 8.15, 10.1, 12.2, 2.2, 2.35], DARK);
    k.block([8., 9.55, 9.92, 10.18, 2.2, 2.35], DARK);
}
fn table(k: &mut Kit<'_>) {
    for x in [1.0, 15.0] {
        for z in [1.0, 15.0] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], OAK);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], OAK);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
}
fn folio(k: &mut Kit<'_>, x: f32, z: f32, w: f32, h: f32) {
    k.block([x, x + w, 5.5, 5.72, z, z + h], BLUE);
    k.block(
        [x + 0.15, x + w - 0.15, 5.72, 5.9, z + 0.15, z + h - 0.15],
        PAPER,
    );
    for j in 0..4 {
        let b = z + h * (j as f32 + 1.) / 5.;
        k.block([x + 0.3, x + w - 0.3, 5.9, 5.94, b, b + 0.12], OAK);
    }
}
fn desk(k: &mut Kit<'_>) {
    table(k);
    for (x, z) in [(2.0, 9.3), (8.8, 9.3), (8.8, 1.8)] {
        folio(k, x, z, 5.3, 4.8);
    }
    k.ring(
        [4.6, 4.4],
        &[
            (1.0, 5.5, DARK),
            (1.35, 5.7, GOLD),
            (0.55, 5.8, GOLD),
            (0.45, 7.2, GOLD),
            (1.1, 7.2, GOLD),
            (0.9, 8.7, PAPER),
            (0., 8.7, PAPER),
        ],
    );
}
fn slope(k: &mut Kit<'_>) {
    table(k);
    k.block([0.7, 15.3, 5.5, 7.7, 0.8, 1.2], OAK);
    k.face(
        [
            [0.6, 5.6, 15.2],
            [15.4, 5.6, 15.2],
            [15.4, 7.8, 1.0],
            [0.6, 7.8, 1.0],
        ],
        GOLD,
    );
}
fn chart(k: &mut Kit<'_>, weather: bool) {
    slope(k);
    let y = |z: f32| 5.64 + (15.2 - z) * 2.2 / 14.2;
    k.face(
        [
            [1.1, y(14.65), 14.65],
            [14.9, y(14.65), 14.65],
            [14.9, y(1.55), 1.55],
            [1.1, y(1.55), 1.55],
        ],
        LAKE,
    );
    if weather {
        k.face(
            [
                [14.3, y(5.0) + 0.025, 5.0],
                [1.65, y(5.0) + 0.025, 5.0],
                [8.0, y(13.6) + 0.025, 13.6],
                [8.0, y(13.6) + 0.025, 13.6],
            ],
            PAPER,
        );
        k.face(
            [
                [4.3, y(3.9) + 0.027, 3.9],
                [8.2, y(2.1) + 0.027, 2.1],
                [8.9, y(5.0) + 0.027, 5.0],
                [5.7, y(7.1) + 0.027, 7.1],
            ],
            BLUE,
        );
    } else {
        // The source signal chart is a white irregular drawing with dark
        // cable-like linework on pale blue, not a new clue or a puzzle code.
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
            let c = [7.9, 7.6];
            let p = |v: [f32; 2]| [v[0], y(v[1]) + 0.025, v[1]];
            k.face([p(b), p(a), p(c), p(c)], PAPER);
        }
        for (a, b) in [
            ([2.3, 6.0], [7.0, 9.2]),
            ([7.0, 9.2], [10.8, 7.0]),
            ([10.8, 7.0], [13.0, 10.6]),
        ] {
            let p = |v: [f32; 2], d: f32| [v[0] + d, y(v[1]) + 0.04, v[1]];
            let mut line = [p(a, -0.08), p(a, 0.08), p(b, 0.08), p(b, -0.08)];
            if b[1] > a[1] {
                line.reverse();
            }
            k.face(line, DARK);
        }
    }
}
fn dispatch_table(k: &mut Kit<'_>) {
    table(k);
    for x in [1.2, 4.7, 8.2, 11.7] {
        folio(k, x, 2., 3.0, 8.4);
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
            0 => rope_shelf(&mut k),
            1 => signal_shelf(&mut k),
            2 => clock(&mut k),
            3 => desk(&mut k),
            4 => chart(&mut k, false),
            5 => chart(&mut k, true),
            _ => dispatch_table(&mut k),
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
    fn exact_signal_charts_room_and_read_approaches() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthSailorClub2F")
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
        for (x, z) in [(2, 2), (2, 14), (6, 12), (8, 13), (10, 14), (3, 8)] {
            assert!(!owns(p, x, z));
        }
    }
}
