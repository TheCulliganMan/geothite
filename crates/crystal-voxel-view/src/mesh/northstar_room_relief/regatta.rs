use super::*;
const DARK: Paint = [0.14, 0.15, 0.15];
const OAK: Paint = [0.47, 0.29, 0.17];
const GOLD: Paint = [0.78, 0.52, 0.22];
const PAPER: Paint = [0.94, 0.86, 0.66];
const BLUE: Paint = [0.21, 0.42, 0.58];
const LAKE: Paint = [0.47, 0.72, 0.78];
const ROSE: Paint = [0.64, 0.36, 0.44];
const GREEN: Paint = [0.28, 0.46, 0.28];
const RECTS: [[usize; 4]; 7] = [
    [10, 2, 4, 2],
    [7, 5, 2, 1],
    [7, 6, 2, 2],
    [7, 8, 2, 1],
    [2, 12, 4, 2],
    [10, 12, 2, 2],
    [6, 14, 4, 2],
];
fn expected(n: usize, x: usize) -> u16 {
    match n {
        0 => {
            if x < 12 {
                4
            } else {
                0x42
            }
        }
        1 => {
            if x == 7 {
                1
            } else {
                2
            }
        }
        2 => {
            if x == 7 {
                0x21
            } else {
                0x22
            }
        }
        3 => {
            if x == 7 {
                0x0c
            } else {
                0x0d
            }
        }
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthBoatClub2F"
        && p.bank == "mn_home_house_duluthboatclub2f"
        && (p.width, p.height) == (16, 20)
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
fn cupboard(k: &mut Kit<'_>) {
    k.block([0.7, 15.3, 0., 0.6, 0.75, 15.25], DARK);
    k.block([0.9, 15.1, 0.6, 5.8, 0.95, 15.05], OAK);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for x in [1.2, 8.3] {
        k.block([x, x + 6.5, 1.1, 5.25, 15.05, 15.4], GOLD);
        k.block([x + 2., x + 4.5, 3.1, 3.45, 15.4, 15.6], DARK);
    }
}
fn gallery(k: &mut Kit<'_>) {
    cupboard(k);
    k.block([0.8, 15.2, 6.3, 14.0, 0.85, 1.65], OAK);
    k.block([0.5, 15.5, 14., 14.4, 0.55, 2.0], GOLD);
    for x in [2.2, 3.6, 5.0, 6.4] {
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
    k.block([10.2, 14.5, 7.7, 13.3, 1.65, 2.15], ROSE);
    k.block([10.7, 14.0, 8.15, 12.8, 2.15, 2.25], PAPER);
    for j in 0..5 {
        let y = 8.5 + j as f32 * 0.85;
        k.block([11., 13.7, y, y + 0.14, 2.25, 2.30], BLUE);
    }
}
fn workbench(k: &mut Kit<'_>) {
    cupboard(k);
    for i in 0..3 {
        let y = 6.3 + i as f32 * 0.35;
        k.block(
            [1.4, 6.5, y, y + 0.28, 2.0, 11.5],
            if i % 2 == 0 { BLUE } else { PAPER },
        );
    }
    k.ring(
        [11., 6.6],
        &[
            (2.8, 6.3, GOLD),
            (2.55, 6.55, GOLD),
            (1.85, 6.55, DARK),
            (1.65, 6.72, LAKE),
            (0., 6.72, LAKE),
        ],
    );
}
fn bookcloth(k: &mut Kit<'_>) {
    cupboard(k);
    for (x, c) in [(3.4, ROSE), (7.0, PAPER)] {
        k.ring(
            [x, 4.2],
            &[
                (1.25, 6.3, GOLD),
                (1.25, 6.55, GOLD),
                (0.85, 6.55, c),
                (0.85, 9.0, c),
                (1.25, 9.0, GOLD),
                (1.25, 9.3, GOLD),
                (0., 9.3, GOLD),
            ],
        );
    }
    k.block([9.6, 14.4, 6.3, 10.6, 2.0, 5.4], BLUE);
    k.block([10., 14., 6.8, 10.2, 5.4, 5.55], PAPER);
    for y in [7.2, 8.0, 8.8, 9.6] {
        k.block([10.25, 13.75, y, y + 0.14, 5.55, 5.6], BLUE);
    }
}
fn jacket_chest(k: &mut Kit<'_>) {
    cupboard(k);
    for x in [4.2, 11.7] {
        k.block([x - 1.6, x + 1.6, 6.3, 10.6, 2.0, 3.5], GREEN);
        k.face(
            [
                [x - 0.8, 10.6, 3.51],
                [x + 0.8, 10.6, 3.51],
                [x, 9.25, 3.51],
                [x, 9.25, 3.51],
            ],
            PAPER,
        );
        for d in [-1., 1.] {
            k.face(
                [
                    [x + d * 1.35, 10.6, 3.6],
                    [x + d * 2.35, 10.15, 3.6],
                    [x + d * 2.9, 7.0, 3.6],
                    [x + d * 1.65, 7.0, 3.6],
                ],
                GOLD,
            );
        }
    }
}
fn table(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], OAK);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], OAK);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
}
fn trophies(k: &mut Kit<'_>) {
    table(k);
    // Exactly four original cups, each a hollow bowl with open
    // handles, a real foot and individual display plinth.
    for x in [2.1, 6.05, 10.0, 13.9] {
        k.block([x - 1.2, x + 1.2, 5.5, 6.0, 4.0, 9.1], OAK);
        k.block([x - 0.65, x + 0.65, 5.74, 5.94, 9.1, 9.24], GOLD);
        k.ring(
            [x, 6.5],
            &[
                (0.85, 6.0, DARK),
                (0.85, 6.3, GOLD),
                (0.35, 6.4, GOLD),
                (0.35, 7.1, GOLD),
                (1.05, 7.3, GOLD),
                (1.25, 8.65, GOLD),
                (1.0, 8.65, PAPER),
                (0.75, 7.5, OAK),
                (0., 7.4, OAK),
            ],
        );
        for side in [-1., 1.] {
            let a = x + side * 1.03;
            let b = x + side * 1.6;
            let lo = a.min(b);
            let hi = a.max(b);
            k.block([lo, hi, 8.35, 8.52, 6.37, 6.63], GOLD);
            k.block([b - 0.09, b + 0.09, 7.55, 8.52, 6.37, 6.63], GOLD);
            k.block([lo, hi, 7.55, 7.72, 6.37, 6.63], GOLD);
        }
    }
}
fn boat(k: &mut Kit<'_>) {
    table(k);
    k.block([2.8, 13.2, 5.5, 5.9, 5.5, 10.5], BLUE);
    // Small rigged sailboat on a stand, distinct from downstairs
    // elongated Keelwing launch. A true hull and two pitched sails.
    let shape = [
        [1.3, 8.0],
        [3.2, 4.8],
        [12.8, 4.8],
        [14.7, 8.0],
        [12.8, 11.2],
        [3.2, 11.2],
    ];
    let p = |a: [f32; 2], r: f32, y: f32| [8. + (a[0] - 8.) * r, y, 8. + (a[1] - 8.) * r];
    for i in 0..shape.len() {
        let a = shape[i];
        let b = shape[(i + 1) % shape.len()];
        k.face(
            [
                p(b, 0.72, 5.9),
                p(a, 0.72, 5.9),
                p(a, 1.0, 7.35),
                p(b, 1.0, 7.35),
            ],
            BLUE,
        );
        k.face(
            [
                p(b, 1.0, 7.35),
                p(a, 1.0, 7.35),
                p(a, 0.85, 7.44),
                p(b, 0.85, 7.44),
            ],
            PAPER,
        );
        k.face(
            [
                p(b, 0.85, 7.44),
                p(a, 0.85, 7.44),
                p(a, 0.72, 6.4),
                p(b, 0.72, 6.4),
            ],
            LAKE,
        );
        k.face(
            [
                p(b, 0.72, 6.4),
                p(a, 0.72, 6.4),
                [8., 6.4, 8.],
                [8., 6.4, 8.],
            ],
            PAPER,
        );
    }
    k.block([7.8, 8.1, 6.4, 14.5, 7.8, 8.1], DARK);
    let a = [8.06, 14.2, 8.0];
    let b = [8.06, 7.6, 8.0];
    let c = [2.95, 7.6, 9.0];
    k.face([a, b, c, c], PAPER);
    k.face([b, a, c, c], PAPER);
    let d = [8.13, 13.0, 8.0];
    let e = [8.13, 7.6, 8.0];
    let f = [12.4, 7.6, 8.9];
    k.face([d, f, e, e], PAPER);
    k.face([d, e, f, f], PAPER);
}
fn records(k: &mut Kit<'_>) {
    table(k);
    for x in [1.2, 4.65, 8.1, 11.55] {
        k.block([x, x + 3.05, 5.5, 5.77, 2.0, 8.7], BLUE);
        k.block([x + 0.15, x + 2.9, 5.77, 5.93, 2.2, 8.5], PAPER);
        for z in [3.4, 4.55, 5.7, 6.85] {
            k.block([x + 0.37, x + 2.68, 5.93, 5.97, z, z + 0.15], OAK);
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
            0 => gallery(&mut k),
            1 => workbench(&mut k),
            2 => bookcloth(&mut k),
            3 => jacket_chest(&mut k),
            4 => trophies(&mut k),
            5 => boat(&mut k),
            _ => records(&mut k),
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
    fn exact_regatta_exhibits_and_access() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthBoatClub2F")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            36
        );
        assert!(owns(p, 2, 13));
        for (x, z) in [(2, 14), (10, 14), (2, 2), (3, 2), (6, 12), (9, 13), (7, 9)] {
            assert!(!owns(p, x, z));
        }
    }
}
