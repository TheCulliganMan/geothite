use super::*;
const DARK: Paint = [0.15, 0.12, 0.15];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const CREAM: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const LAKE: Paint = [0.47, 0.72, 0.78];
const ROSE: Paint = [0.63, 0.30, 0.46];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RECTS: [[usize; 4]; 5] = [
    [6, 0, 6, 2],
    [3, 3, 2, 1],
    [9, 4, 1, 2],
    [12, 2, 4, 2],
    [16, 2, 2, 2],
];
fn expected(n: usize, x: usize) -> u16 {
    match n {
        0 => {
            if x < 8 {
                0x29
            } else {
                9
            }
        }
        1 => {
            if x == 3 {
                0x1b
            } else {
                0x1c
            }
        }
        2 => 0x0a,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisPatternStudio"
        && p.bank == "mn_home_traditional_house_minneapolispatternstudio"
        && (p.width, p.height) == (20, 8)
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
fn spool(k: &mut Kit<'_>, x: f32, y: f32, z: f32, r: f32, c: Paint) {
    k.ring(
        [x, z],
        &[
            (r, y, GOLD),
            (r, y + 0.24, GOLD),
            (r * 0.62, y + 0.24, c),
            (r * 0.62, y + 1.5, c),
            (r, y + 1.5, GOLD),
            (r, y + 1.75, GOLD),
            (0., y + 1.75, GOLD),
        ],
    );
}
fn rear(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 14., 0.85, 1.65], WOOD);
    // Source four differently colored thread spools and sample panels
    // sit above the actual joinery cabinet.
    for (i, c) in [ROSE, BLUE, CREAM, GREEN, ROSE, BLUE]
        .into_iter()
        .enumerate()
    {
        spool(k, 2.1 + i as f32 * 2.3, 6.3, 4.4, 0.95, c);
    }
    for x in [1.4, 5.8, 10.2] {
        k.block([x, x + 3.9, 9.1, 13.1, 1.65, 1.95], GOLD);
        k.block([x + 0.25, x + 3.65, 9.35, 12.85, 1.95, 2.05], ROSE);
        let c = x + 1.95;
        for i in 0..4 {
            let a = std::f32::consts::TAU * i as f32 / 4.;
            let b = std::f32::consts::TAU * (i + 1) as f32 / 4.;
            let p = |a: f32, r: f32| [c + r * a.cos(), 11.1 + r * a.sin(), 2.09];
            k.face([p(a, 1.5), p(b, 1.5), p(b, 1.05), p(a, 1.05)], CREAM);
        }
    }
}
fn pattern_table(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.2, 7.1, 6.3, 6.55, 2.0, 11.5], ROSE);
    for i in 0..4 {
        let x = 1.6 + i as f32 * 1.2;
        k.block([x, x + 0.45, 6.55, 6.64, 2.35, 11.15], CREAM);
    }
    for (x, c) in [(9.8, ROSE), (13.2, BLUE)] {
        spool(k, x, 6.3, 5.0, 1.3, c);
    }
}
fn sample(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.2, 14.8, 6.3, 14.3, 1.8, 2.3], GOLD);
    k.block([1.75, 14.25, 6.9, 13.7, 2.3, 2.45], CREAM);
    for i in 0..5 {
        let x = 4.0 + i as f32 * 1.5;
        k.block([x, x + 0.45, 8.0, 12.5, 2.45, 2.55], ROSE);
    }
    for y in [8.0, 10.2, 12.4] {
        k.block([4., 10.5, y, y + 0.42, 2.56, 2.65], BLUE);
    }
}
fn loom(k: &mut Kit<'_>) {
    // Four original blocked textile-workstation cells across a full
    // wooden floor loom; open frame, upper warp beam and lower treadles.
    for x in [1.0, 15.0] {
        for z in [1.2, 14.8] {
            k.block([x - 0.38, x + 0.38, 0., 11.8, z - 0.55, z + 0.55], WOOD);
        }
        k.block([x - 0.38, x + 0.38, 1.1, 1.65, 1.2, 14.8], GOLD);
        k.block([x - 0.45, x + 0.45, 10.8, 11.4, 1.2, 14.8], GOLD);
    }
    for z in [1.15, 14.85] {
        k.block([0.65, 15.35, 0.65, 1.25, z - 0.55, z + 0.55], WOOD);
    }
    k.block([0.65, 15.35, 11.0, 11.8, 1.05, 2.0], GOLD);
    k.block([0.65, 15.35, 7.2, 7.9, 13.75, 14.8], WOOD);
    k.block([1.15, 14.85, 8.20, 8.85, 6.0, 6.6], GOLD);
    k.block([1.15, 14.85, 7.1, 7.65, 12.1, 12.7], GOLD);
    // Visible taut warp strands cross the reed, then become fabric.
    for i in 0..30 {
        let x = 1.5 + i as f32 * 0.445;
        k.face(
            [
                [x - 0.035, 11.25, 1.95],
                [x + 0.035, 11.25, 1.95],
                [x + 0.035, 8.55, 6.4],
                [x - 0.035, 8.55, 6.4],
            ],
            CREAM,
        );
        k.face(
            [
                [x - 0.035, 8.55, 6.4],
                [x + 0.035, 8.55, 6.4],
                [x + 0.035, 7.48, 12.3],
                [x - 0.035, 7.48, 12.3],
            ],
            CREAM,
        );
    }
    let y = |z: f32| 8.55 - (z - 6.4) * 1.07 / 5.9;
    let cloth = |a: f32, b: f32, c: f32, d: f32, h: f32| {
        [
            [a, y(d) + h, d],
            [b, y(d) + h, d],
            [b, y(c) + h, c],
            [a, y(c) + h, c],
        ]
    };
    k.face(cloth(1.35, 14.65, 7.2, 12.3, 0.08), BLUE);
    // Authentic zig-zag woven motif keyed to the blue 2D cloth.
    for row in 0..3 {
        let z = 7.45 + row as f32 * 1.45;
        for i in 0..6 {
            let x = 1.55 + i as f32 * 2.15;
            let p = |a: f32, b: f32| [a, y(b) + 0.12, b];
            k.face(
                [
                    p(x, z + 0.8),
                    p(x + 0.26, z + 0.8),
                    p(x + 1.20, z),
                    p(x + 0.93, z),
                ],
                CREAM,
            );
            k.face(
                [
                    p(x + 0.93, z),
                    p(x + 1.20, z),
                    p(x + 2.05, z + 0.8),
                    p(x + 1.78, z + 0.8),
                ],
                LAKE,
            );
        }
    }
    for x in [4., 8., 12.] {
        k.block([x - 0.22, x + 0.22, 0.8, 1.18, 7.0, 13.7], WOOD);
    }
}
fn thread_drawers(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 12.2, 1.15, 1.95], WOOD);
    for y in [6.45, 9.1] {
        k.block([0.9, 15.1, y, y + 0.3, 1.8, 15.0], GOLD);
        for (i, c) in [BLUE, LAKE, ROSE, GREEN].into_iter().enumerate() {
            let x = 1.25 + i as f32 * 3.45;
            k.block([x, x + 3.15, y + 0.3, y + 0.95, 2.2, 14.6], c);
            k.block([x + 0.26, x + 2.9, y + 0.95, y + 1.08, 2.4, 14.4], CREAM);
        }
    }
    k.block([0.5, 15.5, 12.2, 12.65, 0.85, 15.15], GOLD);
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
            0 => rear(&mut k),
            1 => pattern_table(&mut k),
            2 => sample(&mut k),
            3 => loom(&mut k),
            _ => thread_drawers(&mut k),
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
    fn original_pattern_library_and_loom_paths() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisPatternStudio")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [
            (12, 4),
            (13, 4),
            (3, 7),
            (4, 7),
            (11, 3),
            (16, 4),
            (0, 1),
            (2, 1),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
