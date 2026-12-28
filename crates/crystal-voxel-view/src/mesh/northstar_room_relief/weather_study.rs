use super::*;
const DARK: Paint = [0.14, 0.16, 0.15];
const OAK: Paint = [0.51, 0.30, 0.17];
const GOLD: Paint = [0.76, 0.52, 0.28];
const PAPER: Paint = [0.91, 0.87, 0.68];
const STEEL: Paint = [0.37, 0.48, 0.50];
const BLUE: Paint = [0.25, 0.44, 0.57];
const LAKE: Paint = [0.33, 0.65, 0.76];
const RED: Paint = [0.66, 0.27, 0.18];
const FIRST: [([usize; 4], u16); 5] = [
    ([16, 2, 2, 2], 0x0a),
    ([18, 2, 4, 2], 0x0a),
    ([18, 6, 4, 2], 0x0a),
    ([12, 6, 2, 2], 0x1a),
    ([12, 8, 2, 2], 0x4c),
];
const SECOND: [([usize; 4], u16); 5] = [
    ([2, 12, 4, 2], 0x0a),
    ([10, 12, 2, 2], 0x0a),
    ([6, 14, 4, 2], 0x0a),
    ([12, 4, 2, 2], 0x1a),
    ([12, 6, 2, 2], 0x46),
];
fn rects(p: &Plan) -> Option<&'static [([usize; 4], u16)]> {
    let r = match (p.map.as_str(), p.bank.as_str(), p.width, p.height) {
        ("MnDuluthWeatherStudy1F", "mn_home_house_duluthweatherstudy1f", 24, 12) => &FIRST[..],
        ("MnDuluthWeatherStudy2F", "mn_home_house_duluthweatherstudy2f", 16, 20) => &SECOND[..],
        _ => return None,
    };
    r.iter()
        .all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
        .then_some(r)
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    rects(p).is_some_and(|rs| {
        rs.iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
    })
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block(
        [0., 16., 0., 0.08, 0., 16.],
        if (p.map.ends_with("1F") && k.plot.x >= 16) || (p.map.ends_with("2F") && k.plot.z >= 12) {
            [0.62, 0.67, 0.63]
        } else {
            [0.72, 0.49, 0.29]
        },
    );
    true
}
fn cabinet(k: &mut Kit<'_>, c: Paint) {
    k.block([0.6, 15.4, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.65, 5.75, 0.9, 15.1], c);
    k.block([0.45, 15.55, 5.75, 6.25, 0.55, 15.45], GOLD);
    for x in [1.5, 8.1] {
        k.block([x, x + 6.2, 1.3, 5., 15.1, 15.35], DARK);
        k.block([x + 0.28, x + 5.92, 1.6, 4.7, 15.35, 15.55], c);
        k.block([x + 2.1, x + 4.1, 3.35, 3.65, 15.55, 15.78], GOLD);
    }
}
fn analog(k: &mut Kit<'_>, c: [f32; 2], r: f32, z: f32, angle: f32) {
    let n = 28;
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
        let p = |rad: f32, t: f32, zz: f32| [c[0] + rad * t.cos(), c[1] + rad * t.sin(), zz];
        k.face(
            [
                p(r, a, z),
                p(r, b, z),
                p(0.86 * r, b, z + 0.14),
                p(0.86 * r, a, z + 0.14),
            ],
            DARK,
        );
        k.face(
            [
                p(0.86 * r, a, z + 0.14),
                p(0.86 * r, b, z + 0.14),
                [c[0], c[1], z + 0.15],
                [c[0], c[1], z + 0.15],
            ],
            PAPER,
        );
        if i % 4 == 0 {
            k.face(
                [
                    p(r * 0.69, a, z + 0.17),
                    p(r * 0.82, a, z + 0.17),
                    p(r * 0.82, a + 0.07, z + 0.17),
                    p(r * 0.69, a + 0.07, z + 0.17),
                ],
                BLUE,
            );
        }
    }
    let p = [
        c[0] + angle.cos() * r * 0.7,
        c[1] + angle.sin() * r * 0.7,
        z + 0.2,
    ];
    k.face(
        [
            [c[0] - 0.10, c[1] - 0.08, z + 0.2],
            [p[0] - 0.04, p[1] - 0.07, p[2]],
            [p[0] + 0.04, p[1] + 0.07, p[2]],
            [c[0] + 0.10, c[1] + 0.08, z + 0.2],
        ],
        RED,
    );
}
fn buoy_chart(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    k.block([0.65, 15.35, 6.25, 14.1, 1.15, 2.6], DARK);
    k.block([1.0, 15.0, 6.6, 13.75, 2.6, 2.92], GOLD);
    k.block([1.5, 14.5, 7.1, 13.25, 2.92, 3.15], LAKE);
    let pts = [
        (1.6, 11.65),
        (3.55, 10.85),
        (5.3, 10.35),
        (7.25, 8.9),
        (9.1, 9.8),
        (11.0, 8.7),
        (14.35, 11.1),
    ];
    for p in pts.windows(2) {
        let (a, b) = p[0];
        let (c, d) = p[1];
        k.face(
            [[a, 7.15, 3.19], [c, 7.15, 3.19], [c, d, 3.19], [a, b, 3.19]],
            PAPER,
        );
    }
    for (x, y) in [(4.6, 11.85), (8.8, 11.45), (12.15, 12.0)] {
        k.block([x - 0.2, x + 0.2, y - 0.2, y + 0.2, 3.19, 3.34], RED);
    }
}
fn buoy_gauges(k: &mut Kit<'_>) {
    cabinet(k, STEEL);
    k.block([0.6, 15.4, 6.25, 13.95, 1.35, 3.0], DARK);
    k.block([0.85, 15.15, 6.6, 13.65, 3., 3.25], STEEL);
    for (x, a) in [(3.15, 0.6), (8., 1.55), (12.85, 2.25)] {
        analog(k, [x, 10.15], 2.3, 3.25, a);
        k.block([x - 0.35, x + 0.35, 7.05, 7.48, 3.25, 3.6], BLUE);
    }
}
fn log_table(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    for i in 0..4 {
        let x = 0.9 + i as f32 * 3.55;
        k.block([x, x + 3.25, 6.25, 6.5, 3., 12.85], DARK);
        k.block([x + 0.25, x + 3., 6.5, 6.65, 3.25, 12.6], PAPER);
        for j in 0..4 {
            let z = 4.1 + j as f32 * 1.8;
            k.block([x + 0.55, x + 2.7, 6.65, 6.72, z, z + 0.12], DARK);
        }
    }
}
fn dual_log(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    k.block([0.85, 15.15, 6.25, 14.2, 1.2, 2.4], DARK);
    k.block([1.15, 14.85, 6.65, 13.8, 2.4, 2.7], OAK);
    analog(k, [4.25, 10.2], 3.0, 2.7, 1.25);
    analog(k, [11.75, 10.2], 3.0, 2.7, 2.35);
    // Existing weather column reading faces south on the lower cabinet.
    k.block([2.0, 7.3, 6.25, 6.46, 7.7, 12.7], PAPER);
    for i in 0..3 {
        let z = 8.4 + i as f32 * 1.2;
        k.block([2.45, 6.85, 6.46, 6.51, z, z + 0.13], DARK);
    }
}
fn forecast(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    for i in 0..6 {
        let x = 1.45 + i as f32 * 2.18;
        let h = 3.4 + (i % 3) as f32 * 0.55;
        k.block(
            [x, x + 1.9, 6.25, 6.25 + h, 5.0, 14.55],
            if i % 2 == 0 { BLUE } else { RED },
        );
        k.block([x + 0.28, x + 1.62, 5.75 + h, 6.0 + h, 14.55, 14.7], PAPER);
    }
    k.block([0.85, 15.15, 10.9, 14.2, 1.05, 2.0], OAK);
    k.block([1.2, 7.5, 11.15, 13.95, 2.0, 2.3], LAKE);
    k.block([8.0, 14.75, 11.15, 13.95, 2.0, 2.3], RED);
    k.block([8.4, 14.35, 11.45, 13.65, 2.3, 2.47], PAPER);
    for i in 0..4 {
        for j in 0..3 {
            let x = 8.7 + i as f32 * 1.35;
            let y = 11.65 + j as f32 * 0.56;
            k.block([x, x + 0.72, y, y + 0.26, 2.47, 2.58], RED);
        }
    }
}
fn gear(k: &mut Kit<'_>, c: [f32; 2], r: f32, z: f32, n: usize) {
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
        let p = |rad: f32, t: f32, zz: f32| [c[0] + rad * t.cos(), c[1] + rad * t.sin(), zz];
        k.face(
            [
                p(r * 0.86, a, z),
                p(r * 0.86, b, z),
                p(r * 0.86, b, z + 0.55),
                p(r * 0.86, a, z + 0.55),
            ],
            DARK,
        );
        k.face(
            [
                p(r, a, z + 0.55),
                p(r, b, z + 0.55),
                p(r * 0.36, b, z + 0.63),
                p(r * 0.36, a, z + 0.63),
            ],
            STEEL,
        );
        if i % 2 == 0 {
            k.face(
                [
                    p(r * 0.85, a, z + 0.55),
                    p(r * 1.04, a, z + 0.55),
                    p(r * 1.04, b, z + 0.55),
                    p(r * 0.85, b, z + 0.55),
                ],
                GOLD,
            );
        }
    }
}
fn wind_bench(k: &mut Kit<'_>) {
    cabinet(k, STEEL);
    k.block([0.5, 15.5, 6.25, 14.3, 1.1, 2.25], DARK);
    k.block([0.85, 15.15, 6.65, 13.95, 2.25, 2.6], STEEL);
    gear(k, [4.2, 10.5], 3.0, 2.6, 24);
    gear(k, [8.2, 9.1], 1.8, 2.6, 16);
    k.block([10.2, 14.75, 7.0, 13.3, 2.6, 2.9], GOLD);
    analog(k, [12.45, 10.1], 2.0, 2.9, 1.4);
    // Actual connected instrument assemblies above the source bench,
    // entirely within its blocked coordinates.
    k.block([4.0, 4.4, 6.25, 7.6, 2.6, 9.4], DARK);
    k.block([8.0, 8.4, 6.25, 7.3, 2.6, 7.9], DARK);
}
fn locker(k: &mut Kit<'_>) {
    k.block([0.55, 15.45, 0., 0.65, 0.75, 15.25], DARK);
    k.block([0.75, 15.25, 0.65, 12.65, 0.95, 15.05], STEEL);
    for row in 0..2 {
        for i in 0..4 {
            let x = 1.2 + i as f32 * 3.52;
            let y = 3.2 + row as f32 * 4.4;
            k.block([x, x + 3.12, y, y + 3.8, 15.05, 15.32], DARK);
            k.block([x + 0.28, x + 2.84, y + 0.3, y + 3.5, 15.32, 15.5], BLUE);
            k.block([x + 0.98, x + 2.14, y + 2.8, y + 3.1, 15.5, 15.72], PAPER);
        }
    }
    k.block([0.5, 15.5, 12.65, 13.15, 0.55, 15.45], GOLD);
}
fn calibration(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    k.block([0.9, 3.6, 6.25, 8.5, 2.7, 12.0], STEEL);
    k.block([1.15, 1.9, 8.5, 9.35, 2.8, 11.9], DARK);
    k.block([2.6, 3.35, 8.5, 9.35, 2.8, 11.9], DARK);
    k.block([0.7, 3.8, 7.2, 7.5, 12., 12.4], GOLD);
    k.face(
        [
            [4.5, 6.33, 10.6],
            [4.9, 6.33, 11.3],
            [7.6, 6.33, 4.3],
            [7.2, 6.33, 3.6],
        ],
        STEEL,
    );
    k.block([4.3, 4.95, 6.25, 6.6, 9.9, 12.45], OAK);
    k.face(
        [
            [8.25, 6.33, 12.0],
            [8.55, 6.33, 12.35],
            [10.8, 6.33, 4.2],
            [10.5, 6.33, 3.85],
        ],
        GOLD,
    );
    k.block([10.1, 11.25, 6.25, 6.95, 3.2, 4.85], DARK);
    k.block([11.65, 15.0, 6.25, 10.1, 2.1, 13.85], STEEL);
    for j in 0..3 {
        let y = 6.75 + j as f32 * 1.03;
        k.block([11.85, 14.8, y, y + 0.75, 13.85, 14.08], DARK);
        k.block([12.4, 14.2, y + 0.3, y + 0.45, 14.08, 14.23], PAPER);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    let Some(rs) = rects(p) else {
        return;
    };
    let first = p.map.ends_with("1F");
    for (i, &(r, _)) in rs.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match (first, i) {
            (true, 0) => buoy_chart(&mut k),
            (true, 1) => buoy_gauges(&mut k),
            (true, 2) => log_table(&mut k),
            (false, 0) => wind_bench(&mut k),
            (false, 1) => locker(&mut k),
            (false, 2) => calibration(&mut k),
            (_, 3) => dual_log(&mut k),
            _ => forecast(&mut k),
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
    fn both_weather_floors_read_faces_and_stair_routes_preserved() {
        for (name, n, read, exits) in [
            (
                "MnDuluthWeatherStudy1F",
                28,
                (12, 7),
                vec![(8, 10), (8, 11), (9, 11), (12, 2), (12, 3)],
            ),
            (
                "MnDuluthWeatherStudy2F",
                28,
                (12, 5),
                vec![(2, 2), (2, 3), (2, 14), (6, 13)],
            ),
        ] {
            let p = plans().iter().find(|p| p.map == name).unwrap();
            assert!(rects(p).is_some());
            assert_eq!(
                (0..p.height)
                    .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                    .filter(|&(x, z)| owns(p, x, z))
                    .count(),
                n
            );
            assert!(owns(p, read.0, read.1));
            for (x, z) in exits {
                assert!(!owns(p, x, z));
            }
        }
    }
}
