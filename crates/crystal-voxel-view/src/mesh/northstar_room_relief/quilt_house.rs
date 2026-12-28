use super::*;
const DARK: Paint = [0.18, 0.12, 0.09];
const WOOD: Paint = [0.52, 0.29, 0.13];
const GOLD: Paint = [0.82, 0.53, 0.23];
const CREAM: Paint = [0.94, 0.82, 0.55];
const BLUE: Paint = [0.22, 0.53, 0.72];
const TEAL: Paint = [0.15, 0.37, 0.37];
const RED: Paint = [0.73, 0.24, 0.21];
const RECTS: [[usize; 4]; 6] = [
    [0, 0, 2, 2],
    [6, 0, 6, 2],
    [0, 2, 1, 2],
    [9, 3, 2, 2],
    [0, 6, 1, 2],
    [11, 6, 1, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 | 1 => 4,
        2 | 4 => 6,
        3 => match (x, z) {
            (9, 3) => 1,
            (10, 3) => 2,
            (9, 4) => 0x0c,
            _ => 0x0d,
        },
        _ => 7,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnWinonaQuiltHouse"
        && p.bank == "mn_home_house_stpaulfaircrafthouse"
        && (p.width, p.height) == (12, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.72, 0.49, 0.30]);
    true
}
fn shelf(k: &mut Kit<'_>, wide: bool) {
    k.block([0.4, 15.6, 0., 0.5, 0.5, 15.5], DARK);
    k.block([0.55, 15.45, 0.5, 5.8, 0.65, 15.35], WOOD);
    k.block([0.25, 15.75, 5.8, 6.25, 0.4, 15.6], GOLD);
    let count = if wide { 12 } else { 4 };
    for i in 0..count {
        let x = 0.85 + 14.3 * i as f32 / count as f32;
        let end = x + 14.3 / count as f32 - 0.14;
        k.block(
            [x, end, 1.1, 5.5, 15.35, 15.5],
            if i % 3 == 0 { RED } else { TEAL },
        );
        k.block([x + 0.08, end - 0.08, 3.8, 4.3, 15.5, 15.65], CREAM);
    }
    k.block([0.55, 15.45, 6.25, 13.85, 0.65, 1.45], WOOD);
    k.block([0.25, 15.75, 13.85, 14.25, 0.4, 1.75], GOLD);
}
fn portrait(k: &mut Kit<'_>) {
    shelf(k, false);
    k.block([1.2, 8.15, 7.3, 13., 1.45, 2.25], GOLD);
    k.block([1.8, 7.55, 7.85, 12.45, 2.25, 2.41], RED);
    k.block([3.3, 6.0, 8.35, 10.4, 2.41, 2.52], CREAM);
    k.ring(
        [12., 3.4],
        &[
            (1.3, 10.2, DARK),
            (1.65, 10.45, GOLD),
            (0.9, 12.2, CREAM),
            (1.2, 12.5, GOLD),
            (0., 12.5, GOLD),
        ],
    );
}
fn textile_rack(k: &mut Kit<'_>) {
    shelf(k, true);
    // Actual wall-mounted shears, checked fabric, thread spools and lamp.
    for x in [3.1, 4.25] {
        k.face(
            [
                [x - 0.18, 8.1, 1.7],
                [x + 0.18, 8.1, 1.7],
                [x + 0.75, 12.25, 1.7],
                [x + 0.43, 12.25, 1.7],
            ],
            CREAM,
        );
        k.block([x - 0.28, x + 0.28, 7.5, 8.22, 1.45, 1.94], TEAL);
    }
    for (x, c) in [(6., BLUE), (8.7, RED)] {
        k.block([x, x + 2.0, 7.4, 12.8, 1.45, 1.8], GOLD);
        k.block([x + 0.14, x + 1.86, 7.75, 12.45, 1.8, 2.05], c);
        for j in 0..4 {
            k.block(
                [
                    x + 0.15,
                    x + 1.85,
                    8.0 + j as f32,
                    8.16 + j as f32,
                    2.05,
                    2.10,
                ],
                CREAM,
            );
        }
    }
    for (x, c) in [(11.1, RED), (12.35, CREAM), (13.6, BLUE)] {
        k.ring(
            [x, 3.2],
            &[
                (0.48, 8.1, GOLD),
                (0.49, 8.3, GOLD),
                (0.32, 8.3, c),
                (0.32, 9.9, c),
                (0.48, 9.9, GOLD),
                (0.48, 10.15, GOLD),
                (0., 10.15, GOLD),
            ],
        );
    }
}
fn berth(k: &mut Kit<'_>) {
    k.block([0.5, 15.5, 0., 0.55, 0.65, 15.35], DARK);
    k.block([0.7, 15.3, 0.55, 3.7, 0.85, 15.15], WOOD);
    k.block([0.8, 15.2, 3.7, 5.05, 0.95, 14.95], CREAM);
    k.block([1.1, 14.9, 5.05, 5.5, 1.1, 5.25], BLUE);
    k.block([1.1, 14.9, 5.05, 5.45, 5.3, 14.7], RED);
    for iz in 0..3 {
        for ix in 0..3 {
            let x = 1.3 + ix as f32 * 4.5;
            let z = 5.6 + iz as f32 * 2.9;
            k.block(
                [x, x + 4.1, 5.45, 5.56, z, z + 2.55],
                if (ix + iz) % 2 == 0 { GOLD } else { CREAM },
            );
        }
    }
}
fn checked(k: &mut Kit<'_>, x: f32, z: f32, w: f32, h: f32, y: f32) {
    k.block([x, x + w, y, y + 0.14, z, z + h], BLUE);
    for i in 0..5 {
        for j in 0..5 {
            if (i + j) % 2 == 0 {
                let a = x + w * i as f32 / 5.;
                let b = z + h * j as f32 / 5.;
                k.block([a, a + w / 5., y + 0.14, y + 0.17, b, b + h / 5.], CREAM);
            }
        }
    }
}
fn cutting_table(k: &mut Kit<'_>) {
    for x in [1.2, 14.8] {
        for z in [1.2, 14.8] {
            k.block([x - 0.32, x + 0.32, 0., 5.1, z - 0.32, z + 0.32], WOOD);
        }
    }
    k.block([0.4, 15.6, 5.1, 5.65, 0.4, 15.6], GOLD);
    k.block([0.8, 15.2, 5.65, 5.95, 0.8, 15.2], CREAM);
    checked(k, 8.7, 1.7, 5.2, 5.15, 5.95);
    checked(k, 8.7, 9.0, 5.2, 5.15, 5.95);
    k.ring(
        [4.0, 4.1],
        &[
            (1.7, 5.95, GOLD),
            (1.7, 6.25, GOLD),
            (1.14, 6.25, RED),
            (1.14, 7.95, RED),
            (1.7, 7.95, GOLD),
            (1.7, 8.25, GOLD),
            (0., 8.25, GOLD),
        ],
    );
    // The actual lower-left loom is an open framed weave, not merely a flat block.
    for x in [1.55, 6.35] {
        k.block([x - 0.25, x + 0.25, 5.95, 9.5, 8.75, 14.0], WOOD);
    }
    for z in [9.0, 13.75] {
        k.block([1.3, 6.6, 9.25, 9.56, z - 0.25, z + 0.25], GOLD);
    }
    for i in 0..11 {
        let x = 1.75 + i as f32 * 0.44;
        k.block([x, x + 0.10, 9.36, 9.46, 9.2, 13.55], CREAM);
    }
    for i in 0..6 {
        let z = 10.5 + i as f32 * 0.45;
        k.block(
            [1.8, 6.3, 9.47, 9.55, z, z + 0.15],
            if i % 2 == 0 { RED } else { TEAL },
        );
    }
}
fn drawer(k: &mut Kit<'_>, flower: bool) {
    k.block([1., 15., 0., 0.6, 1., 15.], DARK);
    k.block([1.15, 14.85, 0.6, 6.2, 1.2, 14.8], WOOD);
    k.block([0.8, 15.2, 6.2, 6.7, 0.85, 15.15], GOLD);
    for y in [1.25, 3.8] {
        k.block([2., 14., y, y + 2.05, 14.8, 15.2], GOLD);
        k.block([6.0, 10., y + 0.8, y + 1.05, 15.2, 15.5], DARK);
    }
    if flower {
        k.ring(
            [8., 5.],
            &[
                (2.1, 6.7, WOOD),
                (2.65, 8.25, RED),
                (2.65, 8.6, GOLD),
                (2.22, 8.6, DARK),
                (0., 8.6, DARK),
            ],
        );
        for (x, z, h) in [(7., 4., 12.), (9., 6., 11.5), (7., 7., 10.75)] {
            k.block([x - 0.13, x + 0.13, 8.6, h, z - 0.13, z + 0.13], TEAL);
            k.ring(
                [x, z],
                &[
                    (0.5, h - 0.15, RED),
                    (1.2, h + 0.13, RED),
                    (0.25, h + 0.4, CREAM),
                    (0., h + 0.4, CREAM),
                ],
            );
        }
    } else {
        k.ring(
            [8., 4.5],
            &[
                (1.8, 6.7, DARK),
                (1.8, 6.95, GOLD),
                (0.3, 7.05, GOLD),
                (0.3, 10.4, GOLD),
                (2.4, 10.4, GOLD),
                (1.15, 13.0, CREAM),
                (0., 13.0, CREAM),
            ],
        );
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
            0 => portrait(&mut k),
            1 => textile_rack(&mut k),
            2 => berth(&mut k),
            3 => cutting_table(&mut k),
            4 => drawer(&mut k, false),
            _ => drawer(&mut k, true),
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
    fn quilt_house_real_blocked_workstations_and_walkable_quilt() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnWinonaQuiltHouse")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            26
        );
        for z in 2..5 {
            for x in 4..8 {
                assert!(!owns(p, x, z));
            }
        }
        for (x, z) in [(8, 4), (3, 3), (2, 7), (3, 7), (9, 5), (10, 5)] {
            assert!(!owns(p, x, z));
        }
    }
}
