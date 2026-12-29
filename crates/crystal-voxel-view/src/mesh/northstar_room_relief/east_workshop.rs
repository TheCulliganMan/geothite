use super::*;
const DARK: Paint = [0.14, 0.18, 0.20];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const STEEL: Paint = [0.62, 0.70, 0.71];
const BLUE: Paint = [0.26, 0.42, 0.52];
const GREEN: Paint = [0.32, 0.47, 0.29];
const PAPER: Paint = [0.93, 0.86, 0.68];
const RED: Paint = [0.63, 0.29, 0.24];
const RECTS: [[usize; 4]; 11] = [
    [0, 0, 2, 2],
    [8, 0, 2, 2],
    [10, 0, 2, 2],
    [12, 0, 2, 2],
    [10, 2, 2, 1],
    [12, 2, 2, 1],
    [16, 2, 2, 2],
    [18, 2, 2, 2],
    [4, 6, 2, 1],
    [18, 6, 4, 2],
    [11, 9, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 4,
        1 => 0x42,
        2 => 0x43,
        3 => 0x44,
        4 => 0x2d,
        5 => 0x4a,
        6 | 7 | 9 => 0x0a,
        8 => 0x55,
        _ => match (x, z) {
            (11, 9) => 0x14,
            (12, 9) => 0x15,
            (11, 10) => 0x18,
            _ => 0x19,
        },
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulEastWorkshop"
        && p.bank == "mn_home_house_stpauleastworkshop"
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.45, 0.28]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.75, 15.25, 0., 0.6, 0.8, 15.2], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.9, 15.1], WOOD);
    k.block([0.45, 15.55, 5.8, 6.35, 0.5, 15.5], GOLD);
    for x in [1.1, 8.25] {
        k.block([x, x + 6.6, 1.0, 5.15, 15.1, 15.4], GOLD);
        k.block([x + 0.5, x + 6.1, 1.45, 4.7, 15.4, 15.48], WOOD);
        k.block([x + 2.15, x + 4.45, 2.85, 3.25, 15.48, 15.68], DARK);
    }
}
fn rear(k: &mut Kit<'_>, emblem: bool) {
    cabinet(k);
    k.block([0.65, 15.35, 6.35, 14.1, 0.85, 1.8], WOOD);
    for x in [1.05, 8.05] {
        k.block([x, x + 6.7, 7.2, 13.3, 1.8, 2.15], GOLD);
        k.block(
            [x + 0.45, x + 6.25, 7.75, 12.75, 2.15, 2.25],
            if emblem { GREEN } else { DARK },
        );
        if emblem {
            k.block([x + 2.8, x + 3.45, 8.35, 11.75, 2.25, 2.58], STEEL);
            k.block([x + 1.35, x + 4.95, 11.6, 12.2, 2.25, 2.65], STEEL);
        } else {
            for i in 0..3 {
                let j = x + 0.9 + i as f32 * 1.55;
                k.block(
                    [j, j + 1.0, 8.35, 11.5 - (i % 2) as f32 * 0.8, 2.25, 2.6],
                    RED,
                );
                k.block([j, j + 1., 8.6, 8.85, 2.6, 2.7], GOLD);
            }
        }
    }
}
fn case(k: &mut Kit<'_>, x: f32, z: f32, c: Paint) {
    k.block([x, x + 5.4, 0., 3.9, z, z + 6.0], DARK);
    k.block([x + 0.2, x + 5.2, 0.5, 3.7, z + 0.2, z + 5.8], c);
    k.block([x - 0.13, x + 5.53, 3.7, 4.35, z - 0.12, z + 6.12], c);
    k.block([x + 1.6, x + 3.8, 4.35, 4.7, z + 2.65, z + 3.35], DARK);
    for a in [x + 0.8, x + 4.25] {
        k.block([a, a + 0.48, 3.25, 4.1, z + 6.0, z + 6.2], GOLD);
    }
}
fn cases(k: &mut Kit<'_>) {
    case(k, 1.7, 4.0, GREEN);
    case(k, 8.9, 4.0, WOOD);
}
fn small_rack(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.35, 12.7, 0.85, 1.65], WOOD);
    for x in [3.7, 8., 12.2] {
        k.block([x - 0.25, x + 0.25, 7.1, 11.75, 1.7, 2.05], STEEL);
        k.block([x - 1.0, x + 1.0, 7.1, 7.65, 1.65, 2.2], GOLD);
        k.block([x - 0.8, x + 0.8, 11.65, 12.2, 1.65, 2.35], STEEL);
    }
}
fn supply(k: &mut Kit<'_>) {
    for x in [0.65, 14.65] {
        k.block([x, x + 0.7, 0., 12.4, 0.7, 15.2], WOOD);
    }
    k.block([1.35, 14.65, 0., 12.4, 0.85, 1.55], WOOD);
    for y in [0.65, 5.8, 11.7] {
        k.block([0.65, 15.35, y, y + 0.55, 0.7, 15.3], GOLD);
    }
    for (x, c) in [(4.0, GREEN), (11.0, RED)] {
        k.block([x - 2.5, x + 2.5, 1.20, 4.8, 1.8, 13.2], c);
        k.block([x - 1.2, x + 1.2, 3.1, 3.45, 13.2, 13.4], PAPER);
        k.ring(
            [x, 7.8],
            &[
                (2.05, 6.35, WOOD),
                (2.28, 6.7, GOLD),
                (2.1, 9.1, PAPER),
                (1.1, 9.55, PAPER),
                (1.05, 10.1, GOLD),
                (0., 10.1, GOLD),
            ],
        );
    }
}
fn lockers(k: &mut Kit<'_>) {
    k.block([0.75, 15.25, 0., 0.9, 0.75, 15.25], DARK);
    k.block([0.95, 15.05, 0.9, 13.25, 1.0, 14.8], BLUE);
    for x in [1.35, 4.8, 8.25, 11.7] {
        for y in [1.25, 7.35] {
            k.block([x, x + 3.0, y, y + 5.4, 14.8, 15.15], STEEL);
            k.block([x + 0.23, x + 2.77, y + 0.33, y + 5.06, 15.15, 15.24], BLUE);
            for dy in [3.6, 4.0, 4.4] {
                k.block(
                    [x + 0.45, x + 2.55, y + dy, y + dy + 0.12, 15.24, 15.35],
                    DARK,
                );
            }
            k.block([x + 2.1, x + 2.5, y + 1.0, y + 1.7, 15.24, 15.55], GOLD);
        }
    }
    k.block([0.65, 15.35, 13.25, 13.75, 0.7, 15.3], DARK);
}
fn table(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1.3, 14.7] {
            k.block([x - 0.4, x + 0.4, 0., 4.6, z - 0.4, z + 0.4], WOOD);
        }
    }
    k.block([0.55, 15.45, 4.6, 5.0, 0.55, 15.45], WOOD);
    k.block([0.7, 15.3, 5.0, 5.5, 0.7, 15.3], GOLD);
}
fn wrench(k: &mut Kit<'_>, x: f32, z: f32) {
    let p = |a: f32, b: f32| [x + a, 5.62, z + b];
    k.face(
        [p(-0.35, 4.), p(0.35, 4.), p(1.0, -2.3), p(0.35, -2.3)],
        STEEL,
    );
    k.block([x + 0.05, x + 0.75, 5.5, 5.7, z - 2.3, z + 0.3], STEEL);
    for a in [-0.5, 1.25] {
        k.block([x + a, x + a + 0.55, 5.5, 5.82, z - 3.55, z - 2.0], STEEL);
    }
    k.block([x - 0.5, x + 1.80, 5.5, 5.73, z - 2.35, z - 1.8], STEEL);
}
fn mallet(k: &mut Kit<'_>, x: f32, z: f32) {
    k.block([x - 0.23, x + 0.23, 5.5, 5.96, z - 2.1, z + 3.4], WOOD);
    k.block([x - 1.35, x + 1.35, 5.5, 6.45, z - 2.55, z - 1.35], STEEL);
    k.block([x - 0.95, x + 0.95, 6.45, 6.55, z - 2.45, z - 1.45], DARK);
}
fn workbench(k: &mut Kit<'_>) {
    table(k);
    // Actual bench has blue vise, loose wrench, small hammer and
    // slatted steel tool tray. Sculpt open jaws and visible screw.
    k.block([1.1, 4.5, 5.5, 6.1, 2.0, 10.0], DARK);
    k.block([1.25, 4.35, 6.1, 6.65, 3.0, 8.9], STEEL);
    for z in [3.0, 8.3] {
        k.block([1.4, 4.2, 6.65, 8.4, z, z + 0.85], BLUE);
        k.block([1.45, 4.15, 8.4, 8.65, z, z + 0.85], STEEL);
    }
    k.block([2.7, 3.05, 6.95, 7.3, 8.9, 11.6], STEEL);
    k.block([1.5, 4.15, 6.9, 7.35, 11.35, 11.65], STEEL);
    wrench(k, 6.0, 7.25);
    mallet(k, 10.05, 7.3);
    k.block([12.35, 15.0, 5.5, 5.8, 2.0, 14.0], DARK);
    for x in [12.35, 14.73] {
        k.block([x, x + 0.27, 5.8, 6.25, 2.0, 14.0], BLUE);
    }
    for z in [2., 4.7, 7.35, 10., 13.73] {
        k.block([12.62, 14.73, 5.8, 6.2, z, z + 0.27], STEEL);
    }
}
fn small_tools(k: &mut Kit<'_>) {
    cabinet(k);
    // Small original pair of upright mallet/screwdriver tools on
    // the separate neighborhood workbench.
    for (x, c) in [(4.3, BLUE), (11.3, WOOD)] {
        k.block([x - 0.33, x + 0.33, 6.35, 10.1, 7.0, 7.65], c);
        k.block([x - 1.42, x + 1.42, 10.1, 10.85, 6.75, 7.9], STEEL);
        k.block([x - 1.4, x + 1.4, 10.85, 10.98, 6.9, 7.75], DARK);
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
            0 | 3 | 5 => cabinet(&mut k),
            1 => rear(&mut k, true),
            2 => rear(&mut k, false),
            4 => small_rack(&mut k),
            6 => supply(&mut k),
            7 => lockers(&mut k),
            8 => cases(&mut k),
            9 => workbench(&mut k),
            _ => small_tools(&mut k),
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
    fn exact_shared_workshop_footprints() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulEastWorkshop")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            42
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (2, 11),
            (3, 11),
            (16, 4),
            (17, 4),
            (15, 2),
            (15, 4),
            (15, 6),
            (10, 3),
            (11, 3),
            (14, 0),
            (15, 0),
            (11, 8),
            (4, 7),
            (5, 7),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
