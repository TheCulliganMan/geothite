use super::*;
const DARK: Paint = [0.14, 0.13, 0.12];
const WOOD: Paint = [0.49, 0.29, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.24, 0.47, 0.64];
const STEEL: Paint = [0.65, 0.69, 0.65];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RED: Paint = [0.65, 0.29, 0.23];
const RECTS: [[usize; 4]; 9] = [
    [2, 2, 2, 2],
    [4, 2, 2, 2],
    [8, 2, 2, 2],
    [2, 6, 4, 2],
    [9, 7, 2, 2],
    [12, 6, 2, 2],
    [16, 2, 4, 2],
    [18, 6, 2, 2],
    [20, 6, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 | 3 => 7,
        1 => 0x0f,
        2 => 0x1b,
        4 => match (x, z) {
            (9, 7) => 8,
            (10, 7) => 9,
            (9, 8) => 0x0c,
            _ => 0x0d,
        },
        5 => 0x49,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMankatoBakery"
        && p.bank == "mn_home_players_house_duluthcommunitykitchen"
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
fn loaf(k: &mut Kit<'_>, x: f32, y: f32, z: f32, rx: f32, rz: f32) {
    // A faceted raised loaf with crust and scored crown, not a decal.
    let pts = [
        [-1.0, -0.6],
        [-0.55, -1.0],
        [0.55, -1.0],
        [1.0, -0.6],
        [1.0, 0.6],
        [0.55, 1.0],
        [-0.55, 1.0],
        [-1.0, 0.6],
    ];
    let p = |a: [f32; 2], r: f32, h: f32| [x + a[0] * rx * r, y + h, z + a[1] * rz * r];
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        k.face(
            [p(b, 0.8, 0.), p(a, 0.8, 0.), p(a, 1.0, 0.6), p(b, 1.0, 0.6)],
            WOOD,
        );
        k.face(
            [
                p(b, 1.0, 0.6),
                p(a, 1.0, 0.6),
                p(a, 0.72, 1.65),
                p(b, 0.72, 1.65),
            ],
            GOLD,
        );
        k.face(
            [
                p(b, 0.72, 1.65),
                p(a, 0.72, 1.65),
                [x, y + 1.95, z],
                [x, y + 1.95, z],
            ],
            GOLD,
        );
    }
    for d in [-0.40, 0., 0.40] {
        let zz = z + rz * d;
        k.face(
            [
                [x - rx * 0.48, y + 1.75, zz],
                [x + rx * 0.48, y + 1.75, zz + 0.20],
                [x + rx * 0.48, y + 1.83, zz + 0.36],
                [x - rx * 0.48, y + 1.83, zz + 0.16],
            ],
            PAPER,
        );
    }
}
fn oven(k: &mut Kit<'_>) {
    k.block([0.5, 15.5, 0., 0.8, 0.5, 15.5], DARK);
    k.block([0.75, 15.25, 0.8, 11.6, 0.75, 14.7], GREEN);
    k.block([0.45, 15.55, 11.6, 12.2, 0.45, 15.55], GOLD);
    k.block([2.2, 13.8, 2.1, 9.8, 14.7, 15.15], STEEL);
    k.block([2.85, 13.15, 2.7, 9.2, 15.15, 15.45], DARK);
    k.block([3.4, 12.6, 3.3, 8.4, 15.45, 15.62], [0.46, 0.22, 0.14]);
    k.block([4.0, 12., 5.75, 6.12, 15.62, 15.76], GOLD);
    k.block([5.1, 10.9, 9.65, 10.15, 15.15, 15.65], DARK);
}
fn supplies(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.8, 0.85, 1.65], WOOD);
    k.block([1.2, 5.6, 6.3, 12.45, 2.0, 6.3], PAPER);
    for y in [7.3, 8.6, 9.9, 11.2] {
        k.block([1.55, 5.25, y, y + 0.16, 6.3, 6.45], RED);
    }
    loaf(k, 9.6, 6.3, 6.0, 3.25, 2.75);
}
fn rear(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 13.7, 0.9, 1.7], WOOD);
    for i in 0..5 {
        let x = 1.45 + i as f32 * 1.35;
        k.block(
            [x, x + 1.13, 7.1, 10.4, 2.4, 5.1],
            if i % 2 == 0 { BLUE } else { PAPER },
        );
    }
    for y in [6.5, 8.2] {
        k.block([8.4, 14.8, y, y + 1.1, 1.9, 5.4], GOLD);
        k.block([10.45, 12.75, y + 0.35, y + 0.65, 5.4, 5.7], DARK);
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
fn bread_display(k: &mut Kit<'_>) {
    table(k);
    for (x, r) in [(2.5, 1.55), (7.0, 2.0), (11.7, 2.5)] {
        loaf(k, x, 5.5, 3.8, r, 2.1);
    }
    for (x, c) in [(2.8, BLUE), (6.8, GREEN), (11.1, RED), (13.8, BLUE)] {
        k.ring(
            [x, 11.7],
            &[
                (1.05, 5.5, DARK),
                (1.05, 5.75, c),
                (1.05, 7.0, c),
                (0.85, 7.1, PAPER),
                (0., 7.1, PAPER),
            ],
        );
    }
}
fn tea(k: &mut Kit<'_>) {
    table(k);
    loaf(k, 4.3, 5.5, 4.0, 2.5, 2.4);
    k.ring(
        [11.3, 4.2],
        &[
            (1.3, 5.5, BLUE),
            (2.1, 5.9, BLUE),
            (2.0, 7.4, BLUE),
            (1.2, 7.9, BLUE),
            (0.5, 8.15, GOLD),
            (0., 8.15, GOLD),
        ],
    );
    for x in [4.2, 11.4] {
        k.ring(
            [x, 11.4],
            &[
                (2.0, 5.5, WOOD),
                (2., 5.69, PAPER),
                (1.2, 5.69, GOLD),
                (1.15, 7.2, PAPER),
                (0.75, 7.2, DARK),
                (0., 6.95, DARK),
            ],
        );
    }
}
fn sink(k: &mut Kit<'_>) {
    // The authentic four-position bread prep station retains its
    // sink, board, double cooktop and recipe sheet, all dimensional.
    k.block([0.5, 15.5, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.75, 15.25, 0.6, 5.5, 0.9, 15.1], WOOD);
    for x in [1.0, 4.7, 8.4, 12.1] {
        k.block([x, x + 2.95, 1.2, 4.8, 15.1, 15.4], GOLD);
        k.block([x + 0.7, x + 2.3, 3.0, 3.28, 15.4, 15.6], DARK);
    }
    // counter top wraps the recessed sink rather than obscuring it.
    k.block([4.15, 15.5, 5.5, 5.95, 0.6, 15.4], GOLD);
    k.block([0.5, 4.15, 5.5, 5.95, 0.6, 4.0], STEEL);
    k.block([0.5, 4.15, 5.5, 5.95, 12.2, 15.4], STEEL);
    k.block([0.5, 1.0, 5.5, 5.95, 4.0, 12.2], STEEL);
    k.block([3.65, 4.15, 5.5, 5.95, 4.0, 12.2], STEEL);
    k.block([1.0, 3.65, 5.51, 5.54, 4.0, 12.2], DARK);
    k.block([2.1, 2.65, 5.95, 8.6, 2.4, 3.0], STEEL);
    k.block([2.1, 2.65, 8.35, 8.65, 3.0, 5.9], STEEL);
    k.block([4.5, 7.65, 5.95, 6.35, 1.4, 13.7], PAPER);
    loaf(k, 6.1, 6.35, 5.9, 1.05, 2.3);
    k.block([5.0, 5.35, 6.35, 6.52, 10.0, 13.3], STEEL);
    k.block([5.0, 5.35, 6.52, 6.66, 12.5, 14.2], WOOD);
    k.block([8.0, 11.6, 5.95, 6.25, 1.2, 14.6], DARK);
    for z in [4.2, 10.5] {
        k.ring(
            [9.8, z],
            &[
                (1.35, 6.25, STEEL),
                (1.35, 6.42, STEEL),
                (0.97, 6.42, DARK),
                (0., 6.42, DARK),
            ],
        );
    }
    k.block([12.15, 14.9, 5.95, 6.09, 2.6, 12.4], PAPER);
    for z in [4.1, 5.9, 7.7, 9.5, 11.3] {
        k.block([12.45, 14.6, 6.09, 6.13, z, z + 0.14], WOOD);
    }
}
fn jars(k: &mut Kit<'_>) {
    cabinet(k);
    for (x, c) in [(2.6, RED), (6.2, GREEN), (9.8, BLUE), (13.4, RED)] {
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
fn service(k: &mut Kit<'_>) {
    table(k);
    for (x, z) in [(4.5, 4.2), (11.5, 4.2), (4.5, 11.6), (11.5, 11.6)] {
        k.ring(
            [x, z],
            &[
                (2.4, 5.5, WOOD),
                (2.3, 5.72, PAPER),
                (1.7, 5.72, GOLD),
                (1.2, 5.55, PAPER),
                (0., 5.55, PAPER),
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
            0 => oven(&mut k),
            1 => supplies(&mut k),
            2 | 5 => rear(&mut k),
            3 => bread_display(&mut k),
            4 => tea(&mut k),
            6 => sink(&mut k),
            7 => jars(&mut k),
            _ => service(&mut k),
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
    fn exact_bread_station_and_bakery_access() {
        let p = plans().iter().find(|p| p.map == "MnMankatoBakery").unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            44
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [(16, 4), (17, 4), (8, 11), (9, 11), (18, 8), (20, 8), (9, 9)] {
            assert!(!owns(p, x, z));
        }
    }
}
