use super::*;
const DARK: Paint = [0.15, 0.12, 0.15];
const WOOD: Paint = [0.47, 0.26, 0.17];
const GOLD: Paint = [0.83, 0.57, 0.27];
const PAPER: Paint = [0.94, 0.83, 0.64];
const BLUE: Paint = [0.25, 0.42, 0.59];
const LAKE: Paint = [0.47, 0.72, 0.78];
const ROSE: Paint = [0.66, 0.36, 0.44];
const GREEN: Paint = [0.31, 0.48, 0.30];
const RECTS: [[usize; 4]; 9] = [
    [0, 0, 2, 2],
    [12, 0, 2, 2],
    [11, 3, 2, 2],
    [4, 6, 2, 1],
    [0, 10, 1, 2],
    [8, 10, 2, 2],
    [16, 2, 4, 2],
    [20, 2, 2, 2],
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
        4 => 6,
        5 => 0x1a,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulSummitExhibitionClub"
        && p.bank == "mn_home_house_stpaulsummitexhibitionclub"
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
fn table(k: &mut Kit<'_>) {
    for x in [1., 15.] {
        for z in [1., 15.] {
            k.block([x - 0.33, x + 0.33, 0., 4.6, z - 0.33, z + 0.33], WOOD);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.1, 0.45, 15.55], WOOD);
    k.block([0.7, 15.3, 5.1, 5.5, 0.7, 15.3], GOLD);
}
fn award(k: &mut Kit<'_>, x: f32, y: f32, z: f32, r: f32) {
    k.block([x - r, x + r, y, y + 0.45, z - r, z + r], WOOD);
    k.ring(
        [x, z],
        &[
            (r * 0.75, y + 0.45, DARK),
            (r * 0.75, y + 0.7, GOLD),
            (r * 0.3, y + 0.8, GOLD),
            (r * 0.3, y + 1.5, GOLD),
            (r * 0.9, y + 1.7, GOLD),
            (r * 1.05, y + 3.15, GOLD),
            (r * 0.8, y + 3.15, PAPER),
            (r * 0.55, y + 1.9, WOOD),
            (0., y + 1.8, WOOD),
        ],
    );
    for d in [-1., 1.] {
        let a = x + d * r * 0.8;
        let b = x + d * r * 1.35;
        let lo = a.min(b);
        let hi = a.max(b);
        k.block([lo, hi, y + 2.9, y + 3.07, z - 0.11, z + 0.11], GOLD);
        k.block(
            [b - 0.09, b + 0.09, y + 2.0, y + 3.07, z - 0.11, z + 0.11],
            GOLD,
        );
        k.block([lo, hi, y + 2.0, y + 2.17, z - 0.11, z + 0.11], GOLD);
    }
}
fn trophy_cabinet(k: &mut Kit<'_>) {
    cabinet(k);
    award(k, 8., 6.3, 7.0, 3.0);
}
fn rear(k: &mut Kit<'_>, trophy: bool) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 14.0, 0.85, 1.65], WOOD);
    for i in 0..6 {
        let x = 1.2 + i as f32 * 2.2;
        k.block(
            [x, x + 1.8, 1.2, 4.55 - (i % 3) as f32 * 0.35, 15.4, 15.6],
            if i % 2 == 0 { BLUE } else { ROSE },
        );
    }
    if trophy {
        award(k, 4.1, 8.0, 3.5, 1.3);
    } else {
        k.ring(
            [12., 3.7],
            &[
                (1.35, 10.2, DARK),
                (1.65, 10.4, GOLD),
                (0.95, 12.2, PAPER),
                (1.2, 12.5, GOLD),
                (0., 12.5, GOLD),
            ],
        );
    }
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
fn kits(k: &mut Kit<'_>) {
    cabinet(k);
    for (x, c) in [(4.0, GREEN), (11.8, WOOD)] {
        k.block([x - 2.7, x + 2.7, 6.3, 9.4, 2.2, 9.8], c);
        k.block([x - 1.0, x + 1.0, 9.4, 9.75, 5.2, 6.8], GOLD);
        k.block([x - 0.9, x + 0.9, 7.45, 7.75, 9.8, 10.0], PAPER);
    }
}
fn book_stand(k: &mut Kit<'_>) {
    cabinet(k);
    for x in [2.7, 6.1, 9.5, 12.9] {
        k.block([x - 1.25, x + 1.25, 6.3, 10.3, 3.2, 9.2], GREEN);
        k.block([x - 0.32, x + 0.32, 6.8, 9.85, 9.2, 9.34], PAPER);
    }
}
fn paintings(k: &mut Kit<'_>) {
    table(k);
    // Four actual framed, angled original pink-toned landscape
    // paintings. Retain the river-at-sunset exhibit as real art.
    for i in 0..4 {
        let x = 0.8 + i as f32 * 3.65;
        let z0 = 2.0;
        let z1 = 11.9;
        let y = |z: f32| 5.55 + (z1 - z) * 4.4 / (z1 - z0);
        let quad = |a: f32, b: f32, c: f32, d: f32, h: f32| {
            [
                [a, y(d) + h, d],
                [b, y(d) + h, d],
                [b, y(c) + h, c],
                [a, y(c) + h, c],
            ]
        };
        k.block([x, x + 3.25, 5.5, 9.95, 1.7, 2.0], WOOD);
        k.face(quad(x, x + 3.25, z0, z1, 0.), GOLD);
        k.face(quad(x + 0.20, x + 3.05, z0 + 0.48, z1 - 0.48, 0.025), ROSE);
        k.face(quad(x + 0.24, x + 3.01, 8.3, z1 - 0.52, 0.043), PAPER);
        let p = |a: f32, z: f32| [a, y(z) + 0.05, z];
        k.face(
            [
                p(x + 0.30, 8.4),
                p(x + 1.6, 8.4),
                p(x + 0.95, 4.65),
                p(x + 0.95, 4.65),
            ],
            [0.42, 0.25, 0.32],
        );
        k.face(
            [
                p(x + 1.35, 8.4),
                p(x + 2.95, 8.4),
                p(x + 2.25, 5.0),
                p(x + 2.25, 5.0),
            ],
            [0.52, 0.31, 0.36],
        );
    }
}
fn sailboat(k: &mut Kit<'_>) {
    table(k);
    k.block([2.9, 13.1, 5.5, 5.9, 5.5, 10.5], BLUE);
    let shape = [
        [1.5, 8.0],
        [3.4, 4.9],
        [12.6, 4.9],
        [14.5, 8.0],
        [12.6, 11.1],
        [3.4, 11.1],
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
    k.block([7.8, 8.1, 6.4, 14.0, 7.8, 8.1], DARK);
    let a = [8.06, 13.7, 8.0];
    let b = [8.06, 7.6, 8.0];
    let c = [2.95, 7.6, 9.0];
    k.face([a, b, c, c], PAPER);
    k.face([b, a, c, c], PAPER);
    let d = [8.13, 12.4, 8.0];
    let e = [8.13, 7.6, 8.0];
    let f = [12.4, 7.6, 8.9];
    k.face([d, f, e, e], PAPER);
    k.face([d, e, f, f], PAPER);
}
fn trophy_table(k: &mut Kit<'_>) {
    table(k);
    for x in [2.15, 6.05, 9.95, 13.85] {
        award(k, x, 5.5, 6.2, 1.3);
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
            0 => rear(&mut k, true),
            1 => rear(&mut k, false),
            2 => trophy_cabinet(&mut k),
            3 => bench(&mut k),
            4 => book_stand(&mut k),
            5 => kits(&mut k),
            6 => paintings(&mut k),
            7 => sailboat(&mut k),
            _ => trophy_table(&mut k),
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
    fn exact_summit_exhibition_painting_read_and_routes() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulSummitExhibitionClub")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            40
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (16, 4),
            (20, 4),
            (2, 11),
            (3, 11),
            (15, 3),
            (15, 5),
            (15, 7),
            (18, 8),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
