use super::*;
const DARK: Paint = [0.14, 0.16, 0.17];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const LAKE: Paint = [0.46, 0.72, 0.76];
const GREEN: Paint = [0.32, 0.49, 0.29];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 7] = [
    [0, 0, 2, 2],
    [10, 0, 2, 2],
    [10, 2, 2, 2],
    [1, 3, 2, 2],
    [12, 2, 4, 2],
    [16, 2, 2, 2],
    [14, 6, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 2,
        1 => 0x1a,
        2 => 0x42,
        3 => match (x, z) {
            (1, 3) => 0x1b,
            (2, 3) => 0x1c,
            (1, 4) => 0x18,
            _ => 0x19,
        },
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisFieldClub"
        && p.bank == "mn_home_traditional_house_minneapolisfieldclub"
        && (p.width, p.height) == (20, 10)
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
fn records(k: &mut Kit<'_>, camera: bool) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.9, 0.85, 1.65], WOOD);
    for i in 0..7 {
        let x = 7.9 + i as f32 * 0.95;
        k.block(
            [x, x + 0.75, 7.1, 10.8 - (i % 3) as f32 * 0.32, 2.4, 5.3],
            if i % 2 == 0 { BLUE } else { RED },
        );
        k.block([x + 0.12, x + 0.63, 7.7, 7.92, 5.3, 5.37], PAPER);
    }
    if camera {
        k.block([1.2, 6.9, 6.3, 9.4, 2.3, 7.2], DARK);
        k.block([2.8, 5.2, 9.4, 10.25, 3.0, 5.8], GREEN);
        let x = 4.05;
        let y = 7.85;
        for i in 0..16 {
            let a = i as f32 * std::f32::consts::TAU / 16.;
            let b = (i + 1) as f32 * std::f32::consts::TAU / 16.;
            let p = |a: f32, r: f32, z: f32| [x + r * a.cos(), y + r * a.sin(), z];
            k.face(
                [
                    p(a, 1.05, 7.2),
                    p(b, 1.05, 7.2),
                    p(b, 0.95, 8.4),
                    p(a, 0.95, 8.4),
                ],
                GREEN,
            );
            k.face(
                [
                    p(a, 0.95, 8.4),
                    p(b, 0.95, 8.4),
                    p(b, 0.60, 8.45),
                    p(a, 0.60, 8.45),
                ],
                DARK,
            );
            k.face(
                [
                    p(a, 0.60, 8.45),
                    p(b, 0.60, 8.45),
                    [x, y, 8.55],
                    [x, y, 8.55],
                ],
                LAKE,
            );
        }
    } else {
        k.block([1.35, 6.9, 6.3, 10.5, 2.3, 5.9], BLUE);
        k.block([1.7, 6.55, 6.7, 10.1, 5.9, 6.02], PAPER);
        for y in [7.4, 8.25, 9.1] {
            k.block([2.0, 6.2, y, y + 0.15, 6.02, 6.09], WOOD);
        }
    }
}
fn kits(k: &mut Kit<'_>) {
    cabinet(k);
    // The actual tent-shaped pack and pair of boots from the 2D display.
    let a = [1.2, 6.3, 6.7];
    let b = [7.3, 6.3, 6.7];
    let c = [4.25, 11.4, 6.7];
    let d = [1.2, 6.3, 2.2];
    let e = [7.3, 6.3, 2.2];
    let f = [4.25, 11.4, 2.2];
    k.face([a, d, f, c], GREEN);
    k.face([e, b, c, f], [0.21, 0.34, 0.22]);
    k.face([a, b, c, c], GREEN);
    k.face([d, f, e, e], GREEN);
    k.face(
        [
            [3.05, 6.3, 6.73],
            [5.45, 6.3, 6.73],
            [4.25, 9.3, 6.73],
            [4.25, 9.3, 6.73],
        ],
        DARK,
    );
    for x in [10.0, 13.0] {
        k.block([x - 1.05, x + 1.05, 6.3, 7.25, 3.2, 9.5], DARK);
        k.block([x - 1.05, x + 1.05, 7.25, 10.9, 3.2, 6.7], WOOD);
        k.block([x - 1.15, x + 1.15, 10.9, 11.15, 3.15, 6.8], GOLD);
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
fn specimen(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.9, 15.1, 6.3, 6.48, 0.9, 15.1], PAPER);
    // Real leaf silhouette and magnifier hoop with glass inset.
    k.face(
        [
            [1.6, 6.52, 11.5],
            [3.8, 6.52, 6.8],
            [7.0, 6.52, 3.0],
            [5.5, 6.52, 8.0],
        ],
        GREEN,
    );
    k.face(
        [
            [1.6, 6.52, 11.5],
            [5.5, 6.52, 8.0],
            [4.8, 6.52, 10.8],
            [3.0, 6.52, 12.2],
        ],
        GREEN,
    );
    k.face(
        [
            [1.55, 6.55, 12.0],
            [1.8, 6.55, 12.1],
            [6.2, 6.55, 4.5],
            [6.0, 6.55, 4.4],
        ],
        WOOD,
    );
    k.ring(
        [11.8, 5.0],
        &[
            (2.45, 6.48, DARK),
            (2.45, 6.76, GOLD),
            (1.95, 6.76, LAKE),
            (1.75, 6.65, LAKE),
            (0., 6.65, LAKE),
        ],
    );
    k.face(
        [
            [12.65, 6.55, 6.9],
            [13.15, 6.55, 6.65],
            [15.0, 6.55, 11.5],
            [14.5, 6.55, 11.72],
        ],
        WOOD,
    );
}
fn chart(k: &mut Kit<'_>) {
    table(k);
    k.block([0.7, 15.3, 5.5, 7.7, 0.8, 1.2], WOOD);
    let y = |z: f32| 5.55 + (15.2 - z) * 2.2 / 14.2;
    let draw = |x: f32, z: f32, d: f32| [x, y(z) + d, z];
    k.face(
        [
            draw(0.6, 15.2, 0.),
            draw(15.4, 15.2, 0.),
            draw(15.4, 1., 0.),
            draw(0.6, 1., 0.),
        ],
        GOLD,
    );
    k.face(
        [
            draw(1.25, 14.55, 0.02),
            draw(14.75, 14.55, 0.02),
            draw(14.75, 1.65, 0.02),
            draw(1.25, 1.65, 0.02),
        ],
        LAKE,
    );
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
                draw(b[0], b[1], 0.035),
                draw(a[0], a[1], 0.035),
                draw(7.9, 7.6, 0.035),
                draw(7.9, 7.6, 0.035),
            ],
            PAPER,
        );
    }
    // The actual source route mark from northwest to east.
    for (a, b) in [
        ([2.3, 6.0], [7.0, 9.2]),
        ([7.0, 9.2], [10.8, 7.0]),
        ([10.8, 7.0], [13.0, 10.6]),
    ] {
        let p = |v: [f32; 2], d: f32| draw(v[0] + d, v[1], 0.05);
        let mut line = [p(a, -0.08), p(a, 0.08), p(b, 0.08), p(b, -0.08)];
        if b[1] > a[1] {
            line.reverse();
        }
        k.face(line, DARK);
    }
}
fn outerwear(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.0, 15.0, 6.3, 12.8, 0.9, 1.7], WOOD);
    k.block([0.8, 15.2, 12.4, 12.9, 1.3, 2.3], GOLD);
    for x in [4.3, 11.7] {
        k.block([x - 1.4, x + 1.4, 7.25, 11.55, 2.1, 3.1], RED);
        for d in [-1., 1.] {
            k.face(
                [
                    [x + d * 1.05, 11.4, 3.12],
                    [x + d * 1.9, 11.1, 3.12],
                    [x + d * 2.65, 8.3, 3.12],
                    [x + d * 1.65, 8.1, 3.12],
                ],
                GOLD,
            );
        }
        k.face(
            [
                [x - 0.6, 11.5, 3.13],
                [x + 0.6, 11.5, 3.13],
                [x, 10.55, 3.13],
                [x, 10.55, 3.13],
            ],
            PAPER,
        );
    }
    for (x, c) in [(4.3, GREEN), (11.7, WOOD)] {
        k.block([x - 2.55, x + 2.55, 1.2, 5.2, 15.05, 15.45], c);
        k.block([x - 1., x + 1., 3.2, 3.6, 15.45, 15.65], GOLD);
    }
}
fn study(k: &mut Kit<'_>) {
    table(k);
    for x in [1.2, 4.65, 8.1, 11.55] {
        k.block([x, x + 3.05, 5.5, 5.77, 2.0, 8.7], BLUE);
        k.block([x + 0.15, x + 2.9, 5.77, 5.93, 2.2, 8.5], PAPER);
        for z in [3.4, 4.55, 5.7, 6.85] {
            k.block([x + 0.37, x + 2.68, 5.93, 5.97, z, z + 0.15], WOOD);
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
            0 => records(&mut k, true),
            1 => records(&mut k, false),
            2 => kits(&mut k),
            3 => specimen(&mut k),
            4 => chart(&mut k),
            5 => outerwear(&mut k),
            _ => study(&mut k),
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
    fn original_field_school_chart_and_routes() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisFieldClub")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            36
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(12, 4), (16, 4), (5, 9), (6, 9), (13, 4), (14, 8), (1, 5)] {
            assert!(!owns(p, x, z));
        }
    }
}
